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
use super::chain::Chain;
use super::grid::{Maze, TILE, cell_center};
use super::hunters::Pack;
use super::power::Capsule;
use super::pressure::Pressure;
use super::runner::Runner;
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
    pub phase: Phase,
    /// Seconds until the Hero stands at the start again after a lost life.
    pub respawn: Option<f32>,
    /// The maze's Power-up capsule.
    pub capsule: Capsule,
    /// The cell the autopilot last turned round for.
    pub auto_turned: Option<IVec2>,
    /// The way the autopilot fires the Arc this frame (`arc::fire_arc`
    /// takes it).
    pub auto_fire: Option<IVec2>,
    /// The maze's Pressure. It stays after a lost life; a new maze starts
    /// at step 0.
    pub pressure: Pressure,
    /// The closing tiles fall (Stage 2, the Sumps) rather than seal.
    pub falls: bool,
}

impl Station {
    pub fn new(mazes: Vec<Maze>) -> Self {
        let runner = Runner::at(mazes[0].start);
        let pressure = Pressure::new(&mazes[0]);
        Self {
            mazes,
            index: 0,
            runner,
            started: false,
            phase: Phase::Play,
            respawn: None,
            capsule: Capsule::Waiting,
            auto_turned: None,
            auto_fire: None,
            pressure,
            falls: false,
        }
    }

    /// The maze is running: the Hero has moved, isn't waiting to respawn,
    /// and the maze isn't clearing.
    pub fn is_running(&self) -> bool {
        self.started && self.respawn.is_none() && self.phase == Phase::Play
    }

    /// The lights have failed: a Blackout maze at MELTDOWN. It stays after
    /// a lost life, as the Pressure does; the next maze starts lit.
    pub fn dark(&self) -> bool {
        self.maze().blackout && self.pressure.step >= super::grid::PRESSURE_STEPS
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

    /// Seconds the Stage takes at pace: each maze's.
    pub fn pace_seconds(mazes: &[Maze], stage: usize, t: &MazeTuning) -> f32 {
        mazes.iter().map(|m| Self::maze_pace(m, stage, t)).sum()
    }

    /// Seconds a maze takes at pace: its greedy tour at the Hero's speed,
    /// over the Stage's reference efficiency, plus its clear.
    pub fn maze_pace(maze: &Maze, stage: usize, t: &MazeTuning) -> f32 {
        let (first, later) = t.stage.reference_efficiency;
        let efficiency = if stage == 0 { first } else { later };
        let tiles = maze.greedy_tour_tiles().unwrap_or(maze.nodes_total) as f32;
        tiles * TILE / t.hero.speed / efficiency + t.stage.per_maze_seconds
    }

    /// The Hero, back at the maze's start and standing.
    fn back_to_start(&mut self) {
        self.runner = Runner::at(self.maze().start);
        self.started = false;
    }

    /// The next maze begins: the Hero at its start.
    fn next_maze(&mut self) {
        self.index += 1;
        self.back_to_start();
        self.capsule = Capsule::Waiting;
        self.pressure = Pressure::new(self.maze());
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

/// The cells the Hero is in (one, or two between centres), and the one its
/// centre is nearest.
pub fn hero_cells(station: &Station) -> (Vec<IVec2>, IVec2) {
    let r = &station.runner;
    let near = match r.target {
        Some(to) if r.progress >= 0.5 => to,
        _ => r.cell,
    };
    let mut cells = vec![r.cell];
    cells.extend(r.target);
    (cells, near)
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
    pack: Option<Res<Pack>>,
    arc: Option<Res<super::arc::Arc>>,
    power: Option<Res<super::power::PowerUps>>,
    handicap: Option<ResMut<autopilot::Handicap>>,
    mut station: ResMut<Station>,
    mut chain: ResMut<Chain>,
    mut hero: Single<&mut Transform, With<Hero>>,
    mut score: MessageWriter<ScoreGained>,
    mut sfx: MessageWriter<PlaySfx>,
) {
    if station.phase != Phase::Play || station.respawn.is_some() {
        return;
    }
    let t = &tuning.maze;
    let speed = t.hero.speed;
    let auto = demo.is_some() || (tuning.debug_keys && t.debug_autopilot);
    let wish = if auto {
        let pack = pack.filter(|p| p.maze_index == station.index);
        // A slow player looks ahead to where the Hero will be when the
        // press lands: its last press carried on for the reaction time.
        let runner = match handicap.as_deref() {
            Some(h) if station.started => {
                let mut ahead = station.runner.clone();
                ahead.advance(
                    station.maze(),
                    h.planned(),
                    h.reaction_seconds,
                    speed,
                    &t.hero,
                );
                ahead
            }
            _ => station.runner.clone(),
        };
        let plan = autopilot::plan(&autopilot::View {
            maze: station.maze(),
            runner: &runner,
            pack: pack.as_deref(),
            arc: arc.map(|a| {
                let power = power.as_deref().copied().unwrap_or_default();
                autopilot::ArcSeen {
                    range: super::arc::range_tiles(power, t),
                    left: a.recharge.max(0.0),
                    full: super::arc::recharge_seconds(power, t),
                }
            }),
            committed: station.auto_turned,
            hero_speed: speed,
            lag: handicap.as_ref().map_or(0.0, |h| h.lag()),
            t,
        });
        if plan.turned_to.is_some() {
            station.auto_turned = plan.turned_to;
        }
        let (wish, fire) = match handicap {
            Some(mut h) => h.delay(time.delta_secs(), plan.wish, plan.fire),
            None => (plan.wish, plan.fire),
        };
        station.auto_fire = fire.filter(|_| station.started);
        wish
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
    let moved = runner.advance(maze, wish, time.delta_secs(), speed, &t.hero);
    for cell in moved {
        if maze.put_out(cell) {
            score.write(ScoreGained(chain.points(t.score.node)));
            sfx.write(PlaySfx(sound::node_click(
                maze.nodes_out(),
                maze.nodes_total,
            )));
            if chain.on_node(&t.chain) {
                sfx.write(PlaySfx(Sfx::ChainUp));
            }
        }
    }
    let at = runner.position();
    let cleared = maze.is_cleared();
    hero.translation.x = at.x;
    hero.translation.y = at.y;
    if cleared {
        // The clear isn't multiplied, and the next maze starts at ×1.
        chain.end();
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
                station.next_maze();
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
/// respawn delay, and nothing moves until its first move. Nodes stay out.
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

/// Every hunter's start grace (#269): until the Hero's first move in a maze
/// or after a respawn, its blinking stays full, so it runs
/// `maze.hero.grace_seconds` untouchable from that move.
pub(super) fn hold_grace(
    tuning: Res<Tuning>,
    station: Res<Station>,
    mut hero: Single<&mut Invulnerable, With<Hero>>,
) {
    if !station.started && station.respawn.is_none() && station.phase == Phase::Play {
        let grace = tuning.maze.hero.grace_seconds;
        if hero.0 < grace {
            hero.0 = grace;
        }
    }
}

/// Keeps the Stage music in step with the Pressure: each step plays the
/// Stage song `maze.pressure.tempo_step` faster, and MELTDOWN switches to
/// the run-out song. A new maze is back at step 0, so its song is too.
pub(super) fn cue_music(
    tuning: Res<Tuning>,
    station: Res<Station>,
    mut music: ResMut<sound::MazeMusic>,
    mut tempo: ResMut<crate::audio::MusicTempo>,
) {
    let step = station.pressure.step;
    music.set_if_neq(sound::MazeMusic {
        run_out: sound::run_out(step),
    });
    tempo.set_if_neq(crate::audio::MusicTempo(sound::pressure_tempo(
        step,
        tuning.maze.pressure.tempo_step,
    )));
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
        let mut s = Station::new(two_mazes());
        assert_eq!(s.mark(), 0.0);
        s.maze_mut().put_out(IVec2::new(2, 1));
        assert_eq!(s.mark(), 1.0);
        s.maze_mut().put_out(IVec2::new(3, 1));
        assert_eq!(s.mark(), 1.5, "held short of maze 2's Restart Point");
        s.next_maze();
        assert_eq!(s.mark(), 2.0);
        for x in 2..5 {
            s.maze_mut().put_out(IVec2::new(x, 1));
        }
        assert_eq!(s.mark(), 4.5, "held short of the end until the flash");
        s.phase = Phase::Done;
        assert_eq!(s.mark(), 5.0);
    }

    #[test]
    fn a_new_maze_waits_for_a_press() {
        let mut s = Station::new(two_mazes());
        s.started = true;
        s.runner.heading = IVec2::X;
        s.next_maze();
        assert_eq!(s.index, 1);
        assert!(!s.started);
        assert_eq!(s.runner, Runner::at(s.maze().start));
    }

    #[test]
    fn pace_is_the_greedy_tour_over_the_efficiency_plus_the_clear() {
        let t = super::super::tuning::rules();
        let maze = Maze::parse(&spec(&["#", "#S....P#", "#=#", "#C#"])).unwrap();
        // 4 tiles of 12 px at 96 px/s is 0.5 s; over 0.6 is 0.83 s; plus 3 s.
        let pace = Station::pace_seconds(&[maze], 0, &t);
        assert!((pace - (0.5 / 0.6 + 3.0)).abs() < 1e-4, "{pace}");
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
