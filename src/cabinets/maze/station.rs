//! The Stage as it plays (`docs/cabinets/2-maze.md`, "Losing a life and
//! clearing a maze"): the current maze, the Hero running it, Nodes going
//! out, the clear's flash and the wipe to the next maze, and restarts.
//!
//! The kit runs the Stage on a timeline as long as the Stage's Nodes, so
//! its progress is Nodes out ÷ the Stage's Nodes. Its cursor follows
//! [`Station::mark`] (through [`DrivenScroll`]), and each maze's start is a
//! Restart Point at the Nodes before it. So the kit rewinds a lost life to
//! the current maze's start, and clears the Stage when the last maze's
//! flash ends.

use bevy::prelude::*;

use super::autopilot;
use super::doors::Lockdown;
use super::grid::{Maze, TILE, cell_center};
use super::hunters::{Pack, Surge};
use super::power::{Capsule, PowerUps};
use super::runner::{Moved, Runner};
use super::tuning::MazeTuning;
use crate::audio::{PlaySfx, Sfx, maze as sound};
use crate::cabinets::ScoreGained;
use crate::input::Controls;
use crate::kit::timeline::{RestartPoint, SpeedKey};
use crate::kit::{DrivenScroll, Hero, Invulnerable, StageRestarted, StageRun, StageTimeline};
use crate::tuning::Tuning;

/// How fast the timeline runs to the mark once driven.
const DRIVE_SPEED: f32 = 1000.0;

/// Where the Stage is between mazes.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Phase {
    Play,
    /// The last Node went out: the bulkheads flash.
    Flash {
        left: f32,
    },
    /// The view wipes down to the next maze, which swaps in half way.
    Wipe {
        left: f32,
        swapped: bool,
    },
    /// The last maze is clear; the kit ends the Stage.
    Done,
}

/// The Stage underway.
#[derive(Resource, Clone, Debug)]
pub struct Station {
    pub mazes: Vec<Maze>,
    /// Which maze is playing.
    pub index: usize,
    pub runner: Runner,
    /// The Hero has moved since the maze began or the last restart. Until
    /// it does, nothing moves (hunters' release clocks included).
    pub started: bool,
    pub slams_left: u32,
    pub phase: Phase,
    /// Seconds until the Hero stands at the start again after a lost life.
    pub respawn: Option<f32>,
    /// The cells the Hero arrived in lately, oldest first (a Slam's reach).
    pub trail: Vec<IVec2>,
    /// The cells the Hero arrived in this frame, for Breakers.
    pub arrivals: Vec<IVec2>,
    /// The maze's lockdown cycle.
    pub lockdown: Lockdown,
    /// The maze's Power-up capsule.
    pub capsule: Capsule,
    /// The autopilot wants a Slam this frame (`doors::slam` takes it).
    pub auto_slam: bool,
    /// The cell the autopilot last turned round for.
    pub auto_turned: Option<IVec2>,
}

/// Cells of the Hero's trail kept for a Slam (more than its reach).
const TRAIL_CELLS: usize = 8;

impl Station {
    pub fn new(mazes: Vec<Maze>, t: &MazeTuning) -> Self {
        let runner = Runner::at(mazes[0].start);
        let lockdown = Lockdown::new(&mazes[0]);
        Self {
            mazes,
            index: 0,
            runner,
            started: false,
            slams_left: t.slam.slams_per_maze,
            phase: Phase::Play,
            respawn: None,
            trail: Vec::new(),
            arrivals: Vec::new(),
            lockdown,
            capsule: Capsule::Waiting,
            auto_slam: false,
            auto_turned: None,
        }
    }

    /// The maze is running: the Hero has moved, isn't waiting to respawn,
    /// and the maze isn't clearing.
    pub fn is_running(&self) -> bool {
        self.started && self.respawn.is_none() && self.phase == Phase::Play
    }

    /// Notes that the Hero arrived in `cell`.
    fn arrived(&mut self, cell: IVec2) {
        self.arrivals.push(cell);
        self.trail.push(cell);
        if self.trail.len() > TRAIL_CELLS {
            self.trail.remove(0);
        }
    }

    pub fn maze(&self) -> &Maze {
        &self.mazes[self.index]
    }

    pub fn maze_mut(&mut self) -> &mut Maze {
        &mut self.mazes[self.index]
    }

    pub fn is_last(&self) -> bool {
        self.index + 1 >= self.mazes.len()
    }

    /// Nodes in the mazes before maze `i`.
    fn nodes_before(mazes: &[Maze], i: usize) -> u32 {
        mazes[..i].iter().map(|m| m.nodes_total).sum()
    }

    /// Where the kit's timeline should be: the Nodes out so far, held just
    /// short of the next maze's Restart Point until the flash and wipe are
    /// over, and at the end once the last maze's flash is.
    pub fn mark(&self) -> f32 {
        let before = Self::nodes_before(&self.mazes, self.index) as f32;
        let maze = self.maze();
        match self.phase {
            Phase::Done => Self::nodes_before(&self.mazes, self.mazes.len()) as f32,
            _ if maze.is_cleared() => before + maze.nodes_total as f32 - 0.5,
            _ => before + maze.nodes_out() as f32,
        }
    }

    /// The kit's timeline: one unit per Node, with each maze's start as a
    /// Restart Point where its Nodes begin.
    pub fn timeline(mazes: &[Maze]) -> StageTimeline {
        StageTimeline {
            length: Self::nodes_before(mazes, mazes.len()) as f32,
            speed: vec![SpeedKey {
                from: 0.0,
                speed: DRIVE_SPEED,
            }],
            restart_points: mazes
                .iter()
                .enumerate()
                .map(|(i, m)| {
                    let at = cell_center(m.start);
                    RestartPoint {
                        at: Self::nodes_before(mazes, i) as f32,
                        hero: (at.x, at.y),
                    }
                })
                .collect(),
            spawns: Vec::new(),
        }
    }

    /// Seconds the Stage takes at pace: each maze's greedy tour at the
    /// Hero's speed, over the reference efficiency, plus the clears.
    pub fn pace_seconds(mazes: &[Maze], stage: usize, t: &MazeTuning) -> f32 {
        let (first, later) = t.stage.reference_efficiency;
        let efficiency = if stage == 0 { first } else { later };
        mazes
            .iter()
            .map(|m| {
                let tiles = m.greedy_tour_tiles().unwrap_or(m.nodes_total) as f32;
                tiles * TILE / t.hero.speed / efficiency
                    + t.stage.per_maze_seconds
            })
            .sum()
    }

    /// The Hero, back at the maze's start and standing.
    fn back_to_start(&mut self) {
        self.runner = Runner::at(self.maze().start);
        self.started = false;
        self.trail.clear();
    }

    /// The next maze begins: the Hero at its start, the Slams refilled.
    fn next_maze(&mut self, t: &MazeTuning) {
        self.index += 1;
        self.back_to_start();
        self.slams_left = t.slam.slams_per_maze;
        self.lockdown = Lockdown::new(self.maze());
        self.capsule = Capsule::Waiting;
    }
}

/// Lets the kit's timeline move only as far as the mark. Runs before the
/// kit's timeline step.
pub(super) fn drive_timeline(
    station: Res<Station>,
    stage: Res<StageRun>,
    mut driven: ResMut<DrivenScroll>,
) {
    driven.0 = (station.mark() - stage.cursor.position).max(0.0);
}

/// A grid step from the stick or keys: the stronger axis wins.
pub fn wish_from(direction: Vec2) -> IVec2 {
    if direction == Vec2::ZERO {
        IVec2::ZERO
    } else if direction.x.abs() >= direction.y.abs() {
        IVec2::new(direction.x.signum() as i32, 0)
    } else {
        IVec2::new(0, -direction.y.signum() as i32)
    }
}

/// Runs the Hero and puts out the Nodes it reaches, each with its click.
/// The last one starts the clear.
#[allow(clippy::too_many_arguments)]
pub(super) fn run_hero(
    time: Res<Time>,
    tuning: Res<Tuning>,
    controls: Res<Controls>,
    demo: Option<Res<crate::demo::Demo>>,
    power: Option<Res<PowerUps>>,
    pack: Option<Res<Pack>>,
    surge: Option<Res<Surge>>,
    mut station: ResMut<Station>,
    mut hero: Single<&mut Transform, With<Hero>>,
    mut score: MessageWriter<ScoreGained>,
    mut sfx: MessageWriter<PlaySfx>,
) {
    station.arrivals.clear();
    if station.phase != Phase::Play || station.respawn.is_some() {
        return;
    }
    let t = &tuning.maze;
    let speed = power.map_or(t.hero.speed, |p| p.run_speed(t));
    let auto = demo.is_some() || (tuning.debug_keys && t.debug_autopilot);
    let wish = if auto {
        let pack = pack.filter(|p| p.maze_index == station.index);
        let plan = autopilot::plan(&autopilot::View {
            maze: station.maze(),
            runner: &station.runner,
            pack: pack.as_deref(),
            surge_left: surge.map_or(0.0, |s| s.left),
            lockdown: &station.lockdown,
            trail: &station.trail,
            slams_left: station.slams_left,
            committed: station.auto_turned,
            hero_speed: speed,
            t,
        });
        station.auto_slam = plan.slam;
        if plan.turned_to.is_some() {
            station.auto_turned = plan.turned_to;
        }
        plan.wish
    } else {
        wish_from(controls.direction())
    };
    if !station.started {
        if wish == IVec2::ZERO {
            return;
        }
        station.started = true;
    }
    let Station {
        mazes,
        index,
        runner,
        ..
    } = &mut *station;
    let maze = &mut mazes[*index];
    let moved = runner.advance(
        maze,
        wish,
        time.delta_secs(),
        speed,
        &t.hero,
        t.duct.crawl_seconds,
    );
    let mut arrived = Vec::new();
    for m in moved {
        if let Moved::Arrived(cell) = m {
            arrived.push(cell);
        }
        match m {
            Moved::Arrived(cell) if maze.put_out(cell) => {
                score.write(ScoreGained(t.score.node));
                sfx.write(PlaySfx(sound::node_click(
                    maze.nodes_out(),
                    maze.nodes_total,
                )));
            }
            Moved::DuctIn(_) => {
                sfx.write(PlaySfx(Sfx::DuctCrawl));
            }
            _ => {}
        }
    }
    let at = runner.position();
    let cleared = maze.is_cleared();
    let crawling = runner.crawl.is_some();
    if crawling {
        station.trail.clear();
    }
    for cell in arrived {
        station.arrived(cell);
    }
    hero.translation.x = at.x;
    hero.translation.y = at.y;
    if cleared {
        score.write(ScoreGained(t.score.maze_clear));
        sfx.write(PlaySfx(Sfx::MazeClear));
        station.phase = Phase::Flash {
            left: t.clear.flash_seconds,
        };
    }
}

/// The clear: the flash, then (unless it was the last maze) the wipe, with
/// the next maze swapped in half way.
pub(super) fn run_clear(
    time: Res<Time>,
    tuning: Res<Tuning>,
    mut station: ResMut<Station>,
    mut hero: Single<&mut Transform, With<Hero>>,
) {
    let t = &tuning.maze;
    let dt = time.delta_secs();
    match station.phase {
        Phase::Flash { left } if left - dt > 0.0 => {
            station.phase = Phase::Flash { left: left - dt };
        }
        Phase::Flash { .. } if station.is_last() => station.phase = Phase::Done,
        Phase::Flash { .. } => {
            station.phase = Phase::Wipe {
                left: t.clear.wipe_seconds,
                swapped: false,
            };
        }
        Phase::Wipe { left, swapped } => {
            let left = left - dt;
            let mut swapped = swapped;
            if !swapped && left <= t.clear.wipe_seconds / 2.0 {
                station.next_maze(t);
                let at = station.runner.position();
                hero.translation.x = at.x;
                hero.translation.y = at.y;
                swapped = true;
            }
            station.phase = if left > 0.0 {
                Phase::Wipe { left, swapped }
            } else {
                Phase::Play
            };
        }
        Phase::Play | Phase::Done => {}
    }
}

/// After a lost life the Hero is back at the maze's start, hidden for the
/// respawn delay, and nothing moves until its first move. Nodes stay out;
/// door shutters open.
pub(super) fn after_restart(
    tuning: Res<Tuning>,
    mut restarted: MessageReader<StageRestarted>,
    mut station: ResMut<Station>,
    mut hero: Single<&mut Transform, With<Hero>>,
) {
    if restarted.read().last().is_none() {
        return;
    }
    station.back_to_start();
    station.maze_mut().open_doors();
    station.respawn = Some(tuning.maze.hero.respawn_delay_seconds);
    let at = station.runner.position();
    hero.translation.x = at.x;
    hero.translation.y = at.y;
}

/// Counts down the respawn delay; the Hero then appears, blinking.
pub(super) fn tick_respawn(
    time: Res<Time>,
    tuning: Res<Tuning>,
    mut station: ResMut<Station>,
    mut hero: Single<&mut Invulnerable, With<Hero>>,
) {
    let Some(left) = station.respawn else { return };
    let left = left - time.delta_secs();
    if left > 0.0 {
        station.respawn = Some(left);
    } else {
        station.respawn = None;
        hero.0 = tuning.kit.invulnerable_seconds;
    }
}

/// Keeps the Stage music's run-out in step: the Sumps' last maze is down
/// to its last Nodes.
pub(super) fn cue_run_out(
    session: Res<crate::run::Session>,
    station: Res<Station>,
    mut music: ResMut<sound::MazeMusic>,
) {
    let run_out = sound::run_out(
        session.stage,
        station.index,
        station.mazes.len(),
        station.maze().nodes_left,
    );
    if music.run_out != run_out {
        music.run_out = run_out;
    }
}

#[cfg(test)]
mod tests {
    use super::super::grid::tests::{corridor, spec};
    use super::*;

    fn two_mazes() -> Vec<Maze> {
        vec![corridor("#S..P#"), corridor("#S...P#")]
    }

    #[test]
    fn the_timeline_counts_nodes_with_a_restart_point_at_each_maze() {
        let mazes = two_mazes();
        let timeline = Station::timeline(&mazes);
        assert_eq!(timeline.length, 5.0);
        let points: Vec<f32> = timeline.restart_points.iter().map(|r| r.at).collect();
        assert_eq!(points, vec![0.0, 2.0]);
        assert_eq!(
            timeline.restart_points[1].hero_pos(),
            cell_center(mazes[1].start)
        );
    }

    #[test]
    fn the_mark_follows_nodes_and_waits_for_the_clear() {
        let t = MazeTuning::default();
        let mut s = Station::new(two_mazes(), &t);
        assert_eq!(s.mark(), 0.0);
        s.maze_mut().put_out(IVec2::new(2, 1));
        assert_eq!(s.mark(), 1.0);
        s.maze_mut().put_out(IVec2::new(3, 1));
        assert_eq!(s.mark(), 1.5, "held short of maze 2's Restart Point");
        s.next_maze(&t);
        assert_eq!(s.mark(), 2.0);
        for x in 2..5 {
            s.maze_mut().put_out(IVec2::new(x, 1));
        }
        assert_eq!(s.mark(), 4.5, "held short of the end until the flash");
        s.phase = Phase::Done;
        assert_eq!(s.mark(), 5.0);
    }

    #[test]
    fn a_new_maze_refills_the_slams_and_waits_for_a_press() {
        let t = MazeTuning::default();
        let mut s = Station::new(two_mazes(), &t);
        s.slams_left = 0;
        s.started = true;
        s.runner.heading = IVec2::X;
        s.next_maze(&t);
        assert_eq!(s.index, 1);
        assert_eq!(s.slams_left, 3);
        assert!(!s.started);
        assert_eq!(s.runner, Runner::at(s.maze().start));
    }

    #[test]
    fn pace_is_the_greedy_tour_over_the_efficiency_plus_the_clear() {
        let t = MazeTuning::default();
        let maze = Maze::parse(&spec(&["#", "#S....P#", "#=#", "#C#"])).unwrap();
        // 4 tiles of 12 px at 60 px/s is 0.8 s; over 0.8 is 1 s; plus 4 s.
        let pace = Station::pace_seconds(&[maze], 0, &t);
        assert!((pace - 5.0).abs() < 1e-4, "{pace}");
    }

    #[test]
    fn the_strongest_axis_of_the_stick_wins() {
        assert_eq!(wish_from(Vec2::ZERO), IVec2::ZERO);
        assert_eq!(wish_from(Vec2::new(1.0, 0.5)), IVec2::X);
        assert_eq!(
            wish_from(Vec2::new(0.2, 1.0)),
            IVec2::new(0, -1),
            "up is row - 1"
        );
        assert_eq!(wish_from(Vec2::new(0.0, -1.0)), IVec2::new(0, 1));
    }
}
