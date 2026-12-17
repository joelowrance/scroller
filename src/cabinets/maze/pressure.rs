//! Pressure (`docs/cabinets/2-maze.md`, "Pressure" and "Closing in"): a
//! maze's four steps, counted in Nodes out. Each step after the first is
//! announced (the klaxon, its stinger, the banner, an Ember flash and a
//! shake) and then happens: the hunters speed up, the step's hunters come
//! out of the Coil, and its closing tiles blink and then close for good,
//! as seals in Stage 1 and as falling floor in Stage 2. The station never
//! closes a tile on the Hero, and the Pressure stays after a lost life.
//!
//! [`Pressure`] is plain data with a step function, unit-tested without
//! Bevy; [`run_pressure`] plays it.

use bevy::prelude::*;

use super::arc::Killed;
use super::chain::Chain;
use super::grid::{HunterKind, Maze, PRESSURE_STEPS};
use super::hunters::Pack;
use super::station::{Phase, Station, hero_cells};
use super::tuning::MazeTuning;
use crate::audio::{PlaySfx, Sfx, maze as sound};
use crate::cabinets::ScoreGained;
use crate::kit::Shake;
use crate::tuning::Tuning;

/// The words the steps put on screen: ALARM, LOCKDOWN, MELTDOWN.
pub const BANNERS: [&str; PRESSURE_STEPS] = ["ALARM", "LOCKDOWN", "MELTDOWN"];

/// Where a closing tile is.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Closing {
    /// Floor, until its step.
    Open,
    /// Its step has come: it blinks for `left` more seconds.
    Warn { left: f32 },
    /// Its blink is over but the Hero is on it: it closes as the Hero
    /// leaves.
    Held,
    /// Closed for good, `age` seconds ago (for the slam or the fall).
    Closed { age: f32 },
}

/// A closing tile and the step it closes at.
#[derive(Clone, Debug, PartialEq)]
pub struct ClosingTile {
    pub cell: IVec2,
    pub step: usize,
    pub state: Closing,
}

/// A maze's Pressure.
#[derive(Clone, Debug, PartialEq)]
pub struct Pressure {
    /// The step reached: 0 at the first move, then 1 ALARM, 2 LOCKDOWN and
    /// 3 MELTDOWN.
    pub step: usize,
    /// The banner on screen: the step it names and the seconds it has left.
    pub banner: Option<(usize, f32)>,
    /// Seconds left of the Ember flash over the bulkheads.
    pub flash: f32,
    pub tiles: Vec<ClosingTile>,
}

/// The step the maze is due at with `out` of `total` Nodes out.
pub fn due(out: u32, total: u32, thresholds: &[f32; PRESSURE_STEPS]) -> usize {
    thresholds
        .iter()
        .filter(|&&th| out as f32 >= th * total as f32)
        .count()
}

impl Pressure {
    /// A maze at step 0, every closing tile open.
    pub fn new(maze: &Maze) -> Self {
        Self {
            step: 0,
            banner: None,
            flash: 0.0,
            tiles: maze
                .closing_tiles()
                .map(|(cell, step)| ClosingTile {
                    cell,
                    step,
                    state: Closing::Open,
                })
                .collect(),
        }
    }

    /// Raises the Pressure to step `to`, one step at a time: each starts
    /// its banner and flash and sets its closing tiles blinking. Returns
    /// the steps started.
    pub fn raise(&mut self, to: usize, t: &MazeTuning) -> Vec<usize> {
        let to = to.min(PRESSURE_STEPS);
        let started: Vec<usize> = (self.step + 1..=to).collect();
        for &step in &started {
            self.step = step;
            self.banner = Some((step, t.pressure.banner_seconds));
            self.flash = t.pressure.flash_seconds;
            for tile in self.tiles.iter_mut().filter(|c| c.step == step) {
                if tile.state == Closing::Open {
                    tile.state = Closing::Warn {
                        left: t.closing.warn_seconds,
                    };
                }
            }
        }
        started
    }

    /// The banner and the flash fade, whether or not the maze runs.
    pub fn fade(&mut self, dt: f32) {
        self.flash = (self.flash - dt).max(0.0);
        self.banner = self
            .banner
            .and_then(|(step, left)| (left - dt > 0.0).then_some((step, left - dt)));
    }

    /// One frame of the closing tiles, the Hero in `hero` (the cells it is
    /// in or moving into). Returns the tiles that close now.
    pub fn tick(&mut self, dt: f32, hero: &[IVec2]) -> Vec<IVec2> {
        let mut closing = Vec::new();
        for tile in &mut self.tiles {
            tile.state = match tile.state {
                Closing::Warn { left } if left - dt > 0.0 => Closing::Warn { left: left - dt },
                Closing::Warn { .. } | Closing::Held => {
                    if hero.contains(&tile.cell) {
                        Closing::Held
                    } else {
                        closing.push(tile.cell);
                        Closing::Closed { age: 0.0 }
                    }
                }
                Closing::Closed { age } => Closing::Closed { age: age + dt },
                Closing::Open => Closing::Open,
            };
        }
        closing
    }

    /// The state of the closing tile at `cell`, if it is one.
    pub fn at(&self, cell: IVec2) -> Option<Closing> {
        self.tiles.iter().find(|c| c.cell == cell).map(|c| c.state)
    }
}

/// A closing tile shut this frame, for the view's dust or falling grating
/// (doc: "Juice").
#[derive(Message, Clone, Copy, Debug, PartialEq)]
pub struct TileClosed {
    pub cell: IVec2,
    pub falls: bool,
}

/// The developer keys that force each step.
const FORCE_KEYS: [KeyCode; PRESSURE_STEPS] = [KeyCode::Digit1, KeyCode::Digit2, KeyCode::Digit3];

/// Raises the Pressure as the Nodes go out (or by the developer keys `1` to
/// `3`), with each step's announcement and hunters, and closes the closing
/// tiles once their blink is over: a hunter on a falling tile falls and
/// scores as a kill, at the Chain's multiplier, and steps the Chain up.
/// Runs after the Hero, before the hunters.
#[allow(clippy::too_many_arguments)]
pub(super) fn run_pressure(
    time: Res<Time>,
    tuning: Res<Tuning>,
    keys: Res<ButtonInput<KeyCode>>,
    mut station: ResMut<Station>,
    mut pack: ResMut<Pack>,
    mut score: MessageWriter<ScoreGained>,
    mut sfx: MessageWriter<PlaySfx>,
    mut shake: MessageWriter<Shake>,
    mut killed: MessageWriter<Killed>,
    mut closed: MessageWriter<TileClosed>,
    mut chain: Option<ResMut<Chain>>,
) {
    if station.phase != Phase::Play || pack.maze_index != station.index {
        return;
    }
    let t = &tuning.maze;
    let dt = time.delta_secs();
    let mut to = station.pressure.step;
    if station.is_running() {
        let maze = station.maze();
        to = to.max(due(
            maze.nodes_out(),
            maze.nodes_total,
            &t.pressure.thresholds,
        ));
    }
    if tuning.debug_keys {
        for (k, key) in FORCE_KEYS.into_iter().enumerate() {
            if keys.just_pressed(key) {
                to = to.max(k + 1);
            }
        }
    }
    for step in station.pressure.raise(to, t) {
        sfx.write(PlaySfx(Sfx::Klaxon));
        if let Some(stinger) = sound::pressure_stinger(step) {
            sfx.write(PlaySfx(stinger));
        }
        if step == PRESSURE_STEPS && station.maze().blackout {
            sfx.write(PlaySfx(Sfx::PowerDown));
        }
        shake.write(Shake(t.pressure.shake));
        let maze = station.maze();
        pack.send_out(maze, step, t);
        if maze.steps[step - 1]
            .iter()
            .any(|&(k, _)| k == HunterKind::Mite)
        {
            sfx.write(PlaySfx(Sfx::MiteSkitter));
        }
    }
    pack.step = station.pressure.step;
    station.pressure.fade(dt);
    if !station.is_running() {
        return;
    }
    let (hero, _) = hero_cells(&station);
    let falls = station.falls;
    for cell in station.pressure.tick(dt, &hero) {
        station.maze_mut().close(cell);
        sfx.write(PlaySfx(if falls {
            Sfx::FloorFall
        } else {
            Sfx::SealClang
        }));
        shake.write(Shake(t.closing.shake));
        closed.write(TileClosed { cell, falls });
        let fell = pack.tile_closed(station.maze(), cell, falls);
        for &i in &fell {
            let base = match pack.hunters[i].kind {
                HunterKind::Mite => t.score.mite,
                _ => t.score.kill,
            };
            let multiplier = chain.as_ref().map_or(1, |c| c.multiplier());
            let points = base * u64::from(multiplier);
            score.write(ScoreGained(points));
            killed.write(Killed {
                at: super::grid::cell_center(cell),
                points,
                counter: false,
                multiplier,
                of: fell.len(),
            });
            sfx.write(PlaySfx(Sfx::HunterFall));
            if let Some(chain) = chain.as_mut()
                && chain.on_kill(&t.chain)
            {
                sfx.write(PlaySfx(Sfx::ChainUp));
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::super::grid::tests::spec;
    use super::*;

    fn t() -> MazeTuning {
        MazeTuning::default()
    }

    fn maze() -> Maze {
        Maze::parse(&spec(&["#", "#S..1..2..3P#", "#=#", "#C#"])).unwrap()
    }

    #[test]
    fn the_steps_come_at_a_quarter_a_half_and_three_quarters_of_the_nodes() {
        let th = t().pressure.thresholds;
        assert_eq!(due(0, 100, &th), 0);
        assert_eq!(due(24, 100, &th), 0);
        assert_eq!(due(25, 100, &th), 1);
        assert_eq!(due(49, 100, &th), 1);
        assert_eq!(due(50, 100, &th), 2);
        assert_eq!(due(75, 100, &th), 3);
        assert_eq!(due(100, 100, &th), 3);
        // An odd count rounds up: 130 Nodes reach ALARM at 33 (32.5).
        assert_eq!(due(32, 130, &th), 0);
        assert_eq!(due(33, 130, &th), 1);
    }

    #[test]
    fn a_step_announces_itself_and_sets_its_tiles_blinking() {
        let m = maze();
        let mut p = Pressure::new(&m);
        assert_eq!(p.tiles.len(), 3);
        assert_eq!(p.raise(0, &t()), Vec::<usize>::new());
        assert_eq!(p.raise(1, &t()), vec![1]);
        assert_eq!(p.step, 1);
        assert_eq!(p.banner, Some((1, t().pressure.banner_seconds)));
        assert!(p.flash > 0.0);
        assert!(matches!(p.at(IVec2::new(4, 1)), Some(Closing::Warn { .. })));
        assert_eq!(p.at(IVec2::new(7, 1)), Some(Closing::Open));
        assert_eq!(p.raise(1, &t()), Vec::<usize>::new(), "once");
        // Two steps at once come one after the other.
        assert_eq!(p.raise(3, &t()), vec![2, 3]);
        assert_eq!(p.banner.map(|b| b.0), Some(3));
        assert_eq!(p.raise(9, &t()), Vec::<usize>::new(), "three steps at most");
        p.fade(2.0);
        assert_eq!((p.banner, p.flash), (None, 0.0));
    }

    #[test]
    fn a_tile_closes_after_its_blink_but_never_on_the_hero() {
        let m = maze();
        let mut p = Pressure::new(&m);
        let (one, two) = (IVec2::new(4, 1), IVec2::new(7, 1));
        p.raise(2, &t());
        let warn = t().closing.warn_seconds;
        assert!(p.tick(warn * 0.5, &[]).is_empty(), "still blinking");
        // The Hero stands on the second: only the first closes.
        assert_eq!(p.tick(warn * 0.6, &[two]), vec![one]);
        assert_eq!(p.at(two), Some(Closing::Held));
        assert!(p.tick(0.1, &[IVec2::new(6, 1), two]).is_empty());
        // The moment it leaves, it closes.
        assert_eq!(p.tick(0.1, &[IVec2::new(6, 1)]), vec![two]);
        assert!(matches!(p.at(one), Some(Closing::Closed { age }) if age > 0.0));
        assert!(p.tick(5.0, &[]).is_empty(), "closed once");
        assert_eq!(p.at(IVec2::new(10, 1)), Some(Closing::Open));
    }
}
