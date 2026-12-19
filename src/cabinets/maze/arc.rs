//! The Arc, the Hero's one weapon (`docs/cabinets/2-maze.md`, "The Arc"):
//! an instant bolt from the Hero's tile down the corridor, aimed the way the
//! player presses (or the way the Hero faces), that kills every hunter whose
//! hitbox it crosses, then recharges. The rules are plain data so they are
//! unit-tested; the systems at the bottom run them. `arc_view.rs` draws the
//! bolt, the sparks, the pop-ups and the strip's Arc pip.

use bevy::prelude::*;

use super::chain::Chain;
use super::grid::{HunterKind, Maze, Mover, STEPS, TILE, cell_center};
use super::hunters::{Doing, HunterMode, Pack};
use super::power::PowerUps;
use super::station::{Phase, Station, hero_cells, wish_from};
use super::tuning::MazeTuning;
use crate::audio::maze::kill_burst;
use crate::audio::{PlaySfx, Sfx};
use crate::cabinets::ScoreGained;
use crate::input::{Button, Controls};
use crate::kit::{ImpactFreeze, Shake, StageRestarted};
use crate::tuning::Tuning;

/// The Arc's range in tiles, with Long arc.
pub fn range_tiles(power: PowerUps, t: &MazeTuning) -> u32 {
    t.arc.range_tiles + power.long_arc * t.power_ups.long_arc_step
}

/// Seconds the Arc takes to recharge, with Fast charge.
pub fn recharge_seconds(power: PowerUps, t: &MazeTuning) -> f32 {
    (t.arc.recharge_seconds - power.fast_charge as f32 * t.power_ups.fast_charge_step).max(0.1)
}

/// The way the Arc fires from `from`: the way pressed if that way is open
/// there. Otherwise auto-aim (#269): with no way pressed (or a wall
/// pressed), it fires the way the Hero faces if a hunter is in that line, and
/// otherwise down any other corridor from `from` with a hunter in it,
/// before falling back to the way the Hero faces. `lined_up` says whether
/// a bolt along a way would strike anyone.
pub fn auto_aim(
    maze: &Maze,
    from: IVec2,
    wish: IVec2,
    facing: IVec2,
    lined_up: impl Fn(IVec2) -> bool,
) -> IVec2 {
    if wish != IVec2::ZERO && maze.can_step(from, wish, Mover::Hero) {
        return wish;
    }
    std::iter::once(facing)
        .chain(STEPS.into_iter().filter(|&s| s != facing))
        .filter(|&s| s != IVec2::ZERO && maze.can_step(from, s, Mover::Hero))
        .find(|&s| lined_up(s))
        .unwrap_or(facing)
}

/// The tiles the bolt crosses beyond the Hero's own, along `way`, up to
/// `range` of them: it stops at anything the Hero can't step onto (a
/// bulkhead, the Coil's door).
pub fn reach(maze: &Maze, from: IVec2, way: IVec2, range: u32) -> Vec<IVec2> {
    let mut cells = Vec::new();
    let mut at = from;
    while (cells.len() as u32) < range && maze.can_step(at, way, Mover::Hero) {
        at += way;
        cells.push(at);
    }
    cells
}

/// The hunters out in the maze the bolt reaches: any whose centre is on
/// the tiles it crosses (forgiving: the whole tile, not the hunter's small
/// contact hitbox), from the Hero's tile `from` to the far edge of the last
/// tile it reached.
pub fn struck(pack: &Pack, from: IVec2, way: IVec2, tiles: usize, _t: &MazeTuning) -> Vec<usize> {
    let half = Vec2::splat(TILE / 2.0);
    let origin = cell_center(from);
    // Rows count down the screen, so a step's y is flipped in world space.
    let dir = Vec2::new(way.x as f32, -way.y as f32);
    let length = (tiles as f32 + 0.5) * TILE;
    pack.hunters
        .iter()
        .enumerate()
        .filter(|(_, h)| h.mode() == HunterMode::Out)
        .filter(|(_, h)| {
            let d = h.position() - origin;
            let along = d.dot(dir);
            let across = (d - dir * along).abs();
            let reach = if dir.x != 0.0 { half.y } else { half.x };
            across.max_element() < reach
                && along > -half.x.max(half.y)
                && along < length + half.x.max(half.y)
        })
        .map(|(i, _)| i)
        .collect()
}

/// A Warden caught flaring or charging: a counter, worth triple.
pub fn is_counter(pack: &Pack, i: usize) -> bool {
    let h = &pack.hunters[i];
    h.kind == HunterKind::Warden && matches!(h.doing, Doing::Flare { .. } | Doing::Charge { .. })
}

/// A bolt on screen: from the Hero's tile, along `way`, over `cells`.
#[derive(Clone, Debug, PartialEq)]
pub struct Bolt {
    pub from: IVec2,
    pub way: IVec2,
    pub cells: Vec<IVec2>,
    /// Seconds it still shows.
    pub left: f32,
}

/// The Arc as it plays.
#[derive(Resource, Clone, Debug, Default, PartialEq)]
pub struct Arc {
    /// Seconds until it can fire again; 0 when ready.
    pub recharge: f32,
    /// How long the recharge it is counting down lasts (for the pip).
    pub recharge_full: f32,
    pub bolt: Option<Bolt>,
    /// Bumped every time it fires, so the view knows a new bolt is out.
    pub shots: u32,
    /// Seconds left of the pip's flash as it comes ready again.
    pub ready_flash: f32,
}

/// Seconds the Arc pip flashes as the Arc comes ready (#269).
pub const READY_FLASH_SECONDS: f32 = 0.25;

impl Arc {
    pub fn is_ready(&self) -> bool {
        self.recharge <= 0.0
    }

    /// How far through its recharge it is, 0 (just fired) to 1 (ready).
    pub fn charged(&self) -> f32 {
        if self.is_ready() || self.recharge_full <= 0.0 {
            1.0
        } else {
            (1.0 - self.recharge / self.recharge_full).clamp(0.0, 1.0)
        }
    }

    /// Ready again at once (a lost life, a new maze), with no bolt showing.
    pub fn reset(&mut self) {
        let shots = self.shots;
        *self = Self {
            shots,
            ..Self::default()
        };
    }

    /// Runs the clocks for `dt` seconds; true on the frame it is ready again.
    pub fn tick(&mut self, dt: f32) -> bool {
        if let Some(bolt) = &mut self.bolt {
            bolt.left -= dt;
            if bolt.left <= 0.0 {
                self.bolt = None;
            }
        }
        self.ready_flash = (self.ready_flash - dt).max(0.0);
        if self.recharge <= 0.0 {
            return false;
        }
        self.recharge = (self.recharge - dt).max(0.0);
        let ready = self.recharge == 0.0;
        if ready {
            self.ready_flash = READY_FLASH_SECONDS;
        }
        ready
    }
}

/// A hunter the Arc killed (or that fell with the floor), for the view's
/// sparks and score pop-up.
#[derive(Message, Clone, Copy, Debug, PartialEq)]
pub struct Killed {
    pub at: Vec2,
    pub points: u64,
    pub counter: bool,
    /// The Chain's multiplier it scored at.
    pub multiplier: u32,
    /// How many died to this bolt (the pop-ups stack from 2 up).
    pub of: usize,
}

/// A or B (or both at once) fires the Arc when it is ready: the bolt, the
/// kills with their points, freeze and shake, and the recharge. While it
/// recharges a press clicks dry, and so does one before the first move.
#[allow(clippy::too_many_arguments)]
pub(super) fn fire_arc(
    tuning: Res<Tuning>,
    controls: Res<Controls>,
    power: Res<PowerUps>,
    mut station: ResMut<Station>,
    mut arc: ResMut<Arc>,
    mut chain: ResMut<Chain>,
    mut pack: ResMut<Pack>,
    mut freeze: ResMut<ImpactFreeze>,
    mut shake: MessageWriter<Shake>,
    mut killed: MessageWriter<Killed>,
    mut score: MessageWriter<ScoreGained>,
    mut sfx: MessageWriter<PlaySfx>,
) {
    let auto = station.auto_fire.take();
    let pressed = controls.just_pressed(Button::A) || controls.just_pressed(Button::B);
    if !pressed && auto.is_none() {
        return;
    }
    if !station.is_running() {
        // A press before the first move clicks, so a player who tries A
        // first hears it register (not while respawning or clearing).
        if station.phase == Phase::Play && station.respawn.is_none() {
            sfx.write(PlaySfx(Sfx::ArcDry));
        }
        return;
    }
    if !arc.is_ready() || pack.maze_index != station.index {
        sfx.write(PlaySfx(Sfx::ArcDry));
        return;
    }
    let t = &tuning.maze;
    let (_, from) = hero_cells(&station);
    let maze = station.maze();
    let range = range_tiles(*power, t);
    let way = auto.unwrap_or_else(|| {
        auto_aim(
            maze,
            from,
            wish_from(controls.direction()),
            station.runner.facing,
            |w| !struck(&pack, from, w, reach(maze, from, w, range).len(), t).is_empty(),
        )
    });
    let cells = reach(maze, from, way, range);
    let hit = struck(&pack, from, way, cells.len(), t);
    let full = recharge_seconds(*power, t);
    arc.recharge = full;
    arc.recharge_full = full;
    arc.shots += 1;
    arc.bolt = Some(Bolt {
        from,
        way,
        cells,
        left: t.arc.bolt_seconds,
    });
    sfx.write(PlaySfx(Sfx::ArcCrack));
    let j = &t.juice;
    let mut hold = 0.0f32;
    let mut jolt = 0.0f32;
    for &i in &hit {
        let counter = is_counter(&pack, i);
        let at = pack.hunters[i].position();
        let mite = pack.hunters[i].kind == HunterKind::Mite;
        let base = if counter {
            t.score.counter
        } else if mite {
            t.score.mite
        } else {
            t.score.kill
        };
        // Scored at the Chain's multiplier, then the kill steps it up.
        let multiplier = chain.multiplier();
        let points = chain.points(base);
        pack.kill(i);
        score.write(ScoreGained(points));
        killed.write(Killed {
            at,
            points,
            counter,
            multiplier,
            of: hit.len(),
        });
        sfx.write(PlaySfx(if counter {
            Sfx::WardenCounter
        } else if mite {
            Sfx::MiteKill
        } else {
            kill_burst(multiplier)
        }));
        if chain.on_kill(&t.chain) {
            sfx.write(PlaySfx(Sfx::ChainUp));
        }
        let (f, s) = if counter {
            (j.counter_freeze, j.counter_shake)
        } else if hit.len() > 1 {
            (j.multi_kill_freeze, j.multi_kill_shake)
        } else {
            (j.kill_freeze, j.kill_shake)
        };
        hold = hold.max(f);
        jolt = jolt.max(s);
    }
    if hold > 0.0 {
        freeze.0 = freeze.0.max(hold);
        shake.write(Shake(jolt));
    }
}

/// Runs the Arc's recharge and bolt while the maze runs, with a quiet blip
/// when it is ready again.
pub(super) fn run_arc(
    time: Res<Time>,
    station: Res<Station>,
    mut arc: ResMut<Arc>,
    mut sfx: MessageWriter<PlaySfx>,
) {
    if station.is_running() && arc.tick(time.delta_secs()) {
        sfx.write(PlaySfx(Sfx::ArcReady));
    }
}

/// The Arc is ready, with no bolt, after a lost life and at a new maze.
pub(super) fn reset_arc(
    mut restarted: MessageReader<StageRestarted>,
    station: Res<Station>,
    mut arc: ResMut<Arc>,
    mut index: Local<Option<usize>>,
) {
    let new_maze = *index != Some(station.index);
    *index = Some(station.index);
    if restarted.read().last().is_some() || new_maze {
        arc.reset();
    }
}

#[cfg(test)]
mod tests {
    use super::super::grid::tests::spec;
    use super::super::grid::{DOWN, HunterSpec, LEFT, RIGHT, UP};
    use super::*;

    fn t() -> MazeTuning {
        super::super::tuning::rules()
    }

    /// A corridor along row 1 from the start at (1, 1), a side corridor
    /// down from (4, 1), and Hob in the Coil.
    fn maze() -> Maze {
        let mut s = spec(&["#", "#S..............P#", "####.#=#", "####.#C#", "####.#"]);
        s.hunters.push(HunterSpec {
            kind: "hob".into(),
            release_seconds: 0.0,
        });
        Maze::parse(&s).unwrap()
    }

    fn hob_at(maze: &Maze, cell: IVec2) -> Pack {
        let mut pack = Pack::new(maze, 0);
        let h = &mut pack.hunters[0];
        h.cell = cell;
        h.doing = Doing::Walk;
        pack
    }

    #[test]
    fn it_fires_the_way_pressed_if_open_else_the_way_faced() {
        let m = maze();
        let junction = IVec2::new(4, 1);
        assert_eq!(
            auto_aim(&m, junction, DOWN, RIGHT, |_| false),
            DOWN,
            "down the side way"
        );
        assert_eq!(
            auto_aim(&m, junction, LEFT, RIGHT, |_| false),
            LEFT,
            "back behind"
        );
        assert_eq!(
            auto_aim(&m, IVec2::new(2, 1), DOWN, RIGHT, |_| false),
            RIGHT,
            "a wall there"
        );
        assert_eq!(
            auto_aim(&m, junction, IVec2::ZERO, UP, |_| false),
            UP,
            "nothing pressed"
        );
    }

    #[test]
    fn with_nothing_pressed_it_auto_aims_down_a_corridor_with_a_hunter_in_it() {
        let m = maze();
        let junction = IVec2::new(4, 1);
        let only = |way: IVec2| move |w: IVec2| w == way;
        assert_eq!(
            auto_aim(&m, junction, DOWN, RIGHT, only(LEFT)),
            DOWN,
            "pressed"
        );
        assert_eq!(auto_aim(&m, junction, IVec2::ZERO, RIGHT, only(DOWN)), DOWN);
        assert_eq!(auto_aim(&m, junction, IVec2::ZERO, RIGHT, only(LEFT)), LEFT);
        assert_eq!(
            auto_aim(&m, junction, IVec2::ZERO, RIGHT, |_| true),
            RIGHT,
            "the way faced first"
        );
        assert_eq!(
            auto_aim(&m, junction, IVec2::ZERO, RIGHT, |_| false),
            RIGHT,
            "nobody lined up"
        );
        assert_eq!(
            auto_aim(&m, junction, IVec2::ZERO, RIGHT, only(UP)),
            RIGHT,
            "a wall"
        );
    }

    #[test]
    fn it_flashes_as_it_comes_ready() {
        let mut arc = Arc {
            recharge: 0.1,
            recharge_full: 0.6,
            ..Arc::default()
        };
        assert!(arc.tick(0.2));
        assert_eq!(arc.ready_flash, READY_FLASH_SECONDS);
        arc.tick(READY_FLASH_SECONDS);
        assert_eq!(arc.ready_flash, 0.0);
    }

    #[test]
    fn it_reaches_its_range_or_the_first_wall() {
        let m = maze();
        let from = IVec2::new(1, 1);
        assert_eq!(reach(&m, from, RIGHT, 8).len(), 8);
        assert_eq!(reach(&m, from, RIGHT, 8)[7], IVec2::new(9, 1));
        assert_eq!(reach(&m, IVec2::new(4, 1), DOWN, 8).len(), 3, "to the wall");
        assert!(reach(&m, from, UP, 8).is_empty());
        // It never goes into the Coil's door.
        assert_eq!(
            reach(&m, IVec2::new(5, 1), RIGHT, 1),
            vec![IVec2::new(6, 1)]
        );
        assert!(reach(&m, IVec2::new(6, 1), DOWN, 8).is_empty());
    }

    #[test]
    fn it_kills_a_hunter_in_its_line_and_none_out_of_it() {
        let m = maze();
        let from = IVec2::new(1, 1);
        let tiles = reach(&m, from, RIGHT, 8).len();
        assert_eq!(
            struck(&hob_at(&m, IVec2::new(9, 1)), from, RIGHT, tiles, &t()),
            vec![0]
        );
        assert!(struck(&hob_at(&m, IVec2::new(11, 1)), from, RIGHT, tiles, &t()).is_empty());
        assert!(
            struck(&hob_at(&m, IVec2::new(4, 2)), from, RIGHT, tiles, &t()).is_empty(),
            "down the side corridor"
        );
        assert!(
            struck(&hob_at(&m, IVec2::new(4, 2)), from, LEFT, 0, &t()).is_empty(),
            "behind the bolt"
        );
        // Over half way into the row from the side corridor: its centre is
        // on the bolt's tile, so it is struck (forgiving, #269); under half
        // way, it isn't yet.
        let mut pack = hob_at(&m, IVec2::new(4, 2));
        pack.hunters[0].target = Some(IVec2::new(4, 1));
        pack.hunters[0].progress = 0.6;
        assert_eq!(struck(&pack, from, RIGHT, tiles, &t()), vec![0]);
        pack.hunters[0].progress = 0.4;
        assert!(struck(&pack, from, RIGHT, tiles, &t()).is_empty());
        // One in the Coil, or already killed, isn't struck.
        let mut pack = hob_at(&m, IVec2::new(5, 1));
        pack.hunters[0].doing = Doing::Spark;
        assert!(struck(&pack, from, RIGHT, tiles, &t()).is_empty());
    }

    #[test]
    fn it_goes_through_every_hunter_in_its_line() {
        let mut s = spec(&["#", "#S..............P#", "####=#", "####C#"]);
        for _ in 0..3 {
            s.hunters.push(HunterSpec {
                kind: "hob".into(),
                release_seconds: 0.0,
            });
        }
        let m = Maze::parse(&s).unwrap();
        let mut pack = Pack::new(&m, 0);
        for (i, x) in [3, 5, 8].into_iter().enumerate() {
            pack.hunters[i].cell = IVec2::new(x, 1);
            pack.hunters[i].doing = Doing::Walk;
        }
        assert_eq!(struck(&pack, m.start, RIGHT, 8, &t()), vec![0, 1, 2]);
    }

    #[test]
    fn a_warden_flaring_or_charging_is_a_counter() {
        let mut s = spec(&["#", "#S.......P#", "##=#", "##C#"]);
        s.hunters.push(HunterSpec {
            kind: "warden".into(),
            release_seconds: 0.0,
        });
        s.beats.insert("warden".into(), vec![(4, 1), (5, 1)]);
        let m = Maze::parse(&s).unwrap();
        let mut pack = Pack::new(&m, 0);
        assert!(!is_counter(&pack, 0));
        pack.hunters[0].doing = Doing::Flare {
            left: 0.2,
            way: LEFT,
        };
        assert!(is_counter(&pack, 0));
        pack.hunters[0].doing = Doing::Charge { way: LEFT };
        assert!(is_counter(&pack, 0));
    }

    #[test]
    fn the_power_ups_lengthen_its_range_and_shorten_its_recharge() {
        let t = t();
        let p = PowerUps {
            fast_charge: 2,
            long_arc: 2,
            shield: false,
        };
        assert_eq!(range_tiles(PowerUps::default(), &t), 8);
        assert_eq!(range_tiles(p, &t), 12);
        assert!((recharge_seconds(PowerUps::default(), &t) - 1.2).abs() < 1e-5);
        assert!((recharge_seconds(p, &t) - 0.7).abs() < 1e-5);
    }

    #[test]
    fn it_recharges_and_the_bolt_fades() {
        let mut arc = Arc {
            recharge: 1.2,
            recharge_full: 1.2,
            bolt: Some(Bolt {
                from: IVec2::ZERO,
                way: RIGHT,
                cells: Vec::new(),
                left: 0.12,
            }),
            shots: 1,
            ready_flash: 0.0,
        };
        assert!(!arc.is_ready());
        assert!(!arc.tick(0.1));
        assert!(arc.bolt.is_some());
        assert!(!arc.tick(0.1));
        assert!(arc.bolt.is_none(), "gone after 0.12 s");
        assert!((arc.charged() - 0.2 / 1.2).abs() < 1e-4);
        assert!(arc.tick(1.0), "ready this frame");
        assert!(arc.is_ready());
        assert!(!arc.tick(0.1), "only once");
        arc.recharge = 0.5;
        arc.reset();
        assert!(arc.is_ready());
        assert_eq!(arc.shots, 1);
    }
}
