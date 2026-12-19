//! The Static's hunters (`docs/cabinets/2-maze.md`, "The Coil and the
//! hunters"), as plain data so every rule is unit-tested: the [`Pack`] of a
//! maze's hunters, their release from the Coil, the rules every hunter
//! keeps, and each one's own rule (Hob chases, Skulk cuts ahead, Warden
//! charges, Mites swarm). Only one hunter at a time hunts the Hero by its
//! rule, the chaser; the others patrol the maze's corners and turn away
//! from the Hero when it is near, so they never box it in (#269). A killed hunter runs home as a spark and forms
//! again; a killed Mite is spent. Pressure (`pressure.rs`) speeds the pack
//! up and sends more hunters out of the Coil. `play.rs` runs the pack.

use bevy::prelude::*;

use super::grid::{HunterKind, Maze, Mover, STEPS, TILE, Tile, cell_center};
use super::tuning::MazeTuning;

/// What a hunter is, as the Hero's touch sees it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HunterMode {
    /// In the Coil or its doorway, waiting to step out.
    InCoil,
    /// Out in the maze, dangerous.
    Out,
    /// Killed: a spark running home, or forming again in the Coil.
    Killed,
    /// A killed Mite: gone for the rest of the maze.
    Spent,
}

/// What a hunter is doing now.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Doing {
    /// In the Coil until its release clock runs out.
    Wait,
    /// Standing in the Coil's doorway before stepping out.
    Door { left: f32 },
    /// Walking by its rule (Warden: its beat, or back to it).
    Walk,
    /// Warden stopped, its eye flaring, before it charges along `way`.
    Flare { left: f32, way: IVec2 },
    /// Warden charging along `way` until something stops it.
    Charge { way: IVec2 },
    /// Warden dazed after a charge.
    Daze { left: f32 },
    /// Killed: a spark running home to the Coil.
    Spark,
    /// Killed and home: forming again in the Coil.
    Reform { left: f32 },
    /// A killed Mite, which doesn't come back.
    Spent,
}

/// One of the Static's hunters.
#[derive(Clone, Debug, PartialEq)]
pub struct Hunter {
    pub kind: HunterKind,
    /// Where it starts and goes back to after a lost life: a Coil tile, or
    /// the first tile of Warden's beat.
    pub home: IVec2,
    /// Seconds after the Hero's first move before it steps out.
    pub release_seconds: f32,
    /// The cell it is in, or leaving.
    pub cell: IVec2,
    /// The cell it is moving into, if any.
    pub target: Option<IVec2>,
    /// How far from `cell` to `target`, 0 to 1.
    pub progress: f32,
    /// The way it last moved; it never turns straight back.
    pub heading: IVec2,
    pub doing: Doing,
    /// Sent out by a Pressure step (1 to 3), or 0 for the maze's opening
    /// hunters.
    pub from_step: usize,
    /// The maze corner (0 to 3) it patrols toward while it isn't the
    /// chaser.
    pub corner: usize,
}

impl Hunter {
    /// Where `kind` starts in `maze`: Hob and Skulk in the Coil (the `nth`
    /// of them on the `nth` Coil tile), Warden on the first tile of its
    /// beat.
    pub fn starting(maze: &Maze, kind: HunterKind, release_seconds: f32, nth: usize) -> Self {
        let (home, doing) = match kind {
            HunterKind::Warden => (maze.beat[0], Doing::Walk),
            HunterKind::Hob | HunterKind::Skulk | HunterKind::Mite => {
                (maze.coil[nth % maze.coil.len()], Doing::Wait)
            }
        };
        Self {
            kind,
            home,
            release_seconds,
            cell: home,
            target: None,
            progress: 0.0,
            heading: IVec2::ZERO,
            doing,
            from_step: 0,
            corner: nth % 4,
        }
    }

    /// Every hunter of `maze`, as it starts.
    pub fn all_starting(maze: &Maze) -> Vec<Self> {
        let mut in_coil = 0;
        maze.hunters
            .iter()
            .map(|&(kind, release)| {
                let h = Self::starting(maze, kind, release, in_coil);
                if h.doing == Doing::Wait {
                    in_coil += 1;
                }
                h
            })
            .collect()
    }

    pub fn mode(&self) -> HunterMode {
        match self.doing {
            Doing::Wait | Doing::Door { .. } => HunterMode::InCoil,
            Doing::Spark | Doing::Reform { .. } => HunterMode::Killed,
            Doing::Spent => HunterMode::Spent,
            _ => HunterMode::Out,
        }
    }

    pub fn position(&self) -> Vec2 {
        let from = cell_center(self.cell);
        match self.target {
            Some(to) => from.lerp(cell_center(to), self.progress),
            None => from,
        }
    }

    /// The way it faces: the way it moves, or up while it hasn't.
    pub fn facing(&self) -> IVec2 {
        match self.doing {
            Doing::Flare { way, .. } | Doing::Charge { way } => way,
            _ if self.heading != IVec2::ZERO => self.heading,
            _ => super::grid::UP,
        }
    }
}

/// Something a hunter did that has a sound or a look.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Cue {
    /// It stepped into the Coil's doorway.
    Door(usize),
    /// Warden's eye flared.
    Flare(usize),
    /// Warden charged.
    Charge(usize),
}

/// Where the Hero is, as the hunters see it.
#[derive(Clone, Debug)]
pub struct HeroSeen {
    /// The cell its centre is nearest.
    pub cell: IVec2,
    /// The way it runs (zero while it stands): Skulk heads it off.
    pub heading: IVec2,
}

/// A walking hunter's speed at Pressure `step` (0 to 3): its own times the
/// step's factor, capped at `maze.hunters.max_speed`, which is below the
/// Hero's speed (doc: "The Coil and the hunters").
pub fn walk_speed(t: &MazeTuning, kind: HunterKind, step: usize) -> f32 {
    let factors = &t.pressure.speed_factors;
    let factor = factors[step.min(factors.len() - 1)];
    let base = match kind {
        HunterKind::Hob => t.hob.speed,
        HunterKind::Warden => t.warden.speed,
        HunterKind::Skulk => t.skulk.speed,
        HunterKind::Mite => t.mite.speed,
    };
    (base * factor).min(t.hunters.max_speed)
}

/// Warden's charge speed, under the same cap.
pub fn charge_speed(t: &MazeTuning) -> f32 {
    t.warden.charge_speed.min(t.hunters.max_speed)
}

/// A hunter's hitbox: a Mite's is smaller.
pub fn hitbox(t: &MazeTuning, kind: HunterKind) -> Vec2 {
    match kind {
        HunterKind::Mite => Vec2::from(t.mite.hitbox),
        _ => Vec2::from(t.hunters.hitbox),
    }
}

/// Small seeded dice for the Mites' wobble (xorshift), so a maze plays the
/// same way every time from the same moves.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Dice(u32);

impl Dice {
    pub fn new(seed: u32) -> Self {
        // xorshift needs a non-zero state.
        Self(seed.wrapping_mul(0x9E37_79B9) | 1)
    }

    /// A number in [0, 1).
    pub fn next(&mut self) -> f32 {
        let mut x = self.0;
        x ^= x << 13;
        x ^= x >> 17;
        x ^= x << 5;
        self.0 = x;
        (x >> 8) as f32 / (1u32 << 24) as f32
    }
}

/// Where Skulk heads to cut the Hero off: `lead` tiles ahead of it along
/// its heading, or the furthest open tile short of that. The Hero's own
/// cell while it stands.
pub fn lead_cell(maze: &Maze, hero: &HeroSeen, lead: u32) -> IVec2 {
    let mut at = hero.cell;
    if hero.heading == IVec2::ZERO {
        return at;
    }
    for _ in 0..lead {
        if !maze.can_step(at, hero.heading, Mover::Hero) {
            break;
        }
        at += hero.heading;
    }
    at
}

/// The way along a row or column from `from` to `to`, if it is a straight,
/// clear line no more than `tiles` long (Warden's sight).
pub fn line_of_sight(maze: &Maze, from: IVec2, to: IVec2, tiles: u32) -> Option<IVec2> {
    let d = to - from;
    if (d.x == 0) == (d.y == 0) {
        return None;
    }
    let way = d.signum();
    let n = d.abs().max_element();
    if n as u32 > tiles {
        return None;
    }
    let mut at = from;
    for _ in 0..n {
        if !maze.can_step(at, way, Mover::Hunter) {
            return None;
        }
        at += way;
    }
    Some(way)
}

/// A maze's hunters as they play.
#[derive(Resource, Clone, Debug)]
pub struct Pack {
    /// Which maze of the Stage they belong to.
    pub maze_index: usize,
    pub hunters: Vec<Hunter>,
    /// Seconds since the Hero's first move in this maze, or since its first
    /// move after a lost life: the release clocks and Warden's grace.
    pub clock: f32,
    /// The Pressure step the maze is at (0 to 3), which sets the speeds.
    pub step: usize,
    /// The Mites' wobble.
    pub dice: Dice,
    /// Mites don't wobble: the autopilot's play-outs, which can't know the
    /// dice ahead, play every Mite as coming straight for the Hero.
    pub steady: bool,
    /// The one hunter that hunts the Hero by its rule (#269). It stays the
    /// chaser until it is killed or the pack resets; then the nearest
    /// walking hunter takes over. Warden is never the chaser: it keeps its
    /// beat and its telegraphed charge.
    pub chaser: Option<usize>,
}

/// The floor cell nearest each corner of the maze, the patrollers' goals:
/// top left, top right, bottom right, bottom left.
pub fn corners(maze: &Maze) -> [IVec2; 4] {
    use super::grid::{COLS, ROWS, cells};
    let ends = [
        IVec2::new(0, 0),
        IVec2::new(COLS - 1, 0),
        IVec2::new(COLS - 1, ROWS - 1),
        IVec2::new(0, ROWS - 1),
    ];
    ends.map(|end| {
        cells()
            .filter(|&c| maze.is_floorish(c))
            .min_by_key(|&c| (c - end).abs().element_sum())
            .unwrap_or(maze.start)
    })
}

impl Pack {
    pub fn new(maze: &Maze, maze_index: usize) -> Self {
        Self {
            maze_index,
            hunters: Hunter::all_starting(maze),
            clock: 0.0,
            step: 0,
            dice: Dice::new(0x5EED + maze_index as u32),
            steady: false,
            chaser: None,
        }
    }

    /// Hunter `i` can be the chaser: out in the maze, walking, not Warden.
    fn can_chase(&self, i: usize) -> bool {
        let h = &self.hunters[i];
        h.kind != HunterKind::Warden && h.doing == Doing::Walk
    }

    /// Keeps one chaser: the one there is, while it can chase, or else the
    /// walking hunter nearest the Hero by path.
    fn pick_chaser(&mut self, maze: &Maze, hero: &HeroSeen) {
        if self
            .chaser
            .is_some_and(|i| i < self.hunters.len() && self.can_chase(i))
        {
            return;
        }
        let dist = maze.distances_to(hero.cell, Mover::Hunter);
        self.chaser = (0..self.hunters.len())
            .filter(|&i| self.can_chase(i))
            .min_by_key(|&i| dist[super::grid::index(self.hunters[i].cell)].unwrap_or(u32::MAX));
    }

    /// Whether hunter `i` is a Warden still asleep on its beat: the maze
    /// wakes it at a Pressure step it hasn't reached.
    pub fn asleep(&self, i: usize, maze: &Maze) -> bool {
        let h = &self.hunters[i];
        h.kind == HunterKind::Warden
            && h.doing == Doing::Walk
            && maze.warden_wakes_at.is_some_and(|k| self.step < k)
    }

    /// A walking hunter's speed at the pack's Pressure step.
    pub fn speed(&self, t: &MazeTuning, kind: HunterKind) -> f32 {
        walk_speed(t, kind, self.step)
    }

    /// Pressure step `step` (1 to 3) sends its hunters out of the Coil:
    /// each starts its doorway wait in turn, `door_seconds` apart, the
    /// first at once.
    pub fn send_out(&mut self, maze: &Maze, step: usize, t: &MazeTuning) {
        let Some(list) = step.checked_sub(1).and_then(|k| maze.steps.get(k)) else {
            return;
        };
        let mut n = 0;
        for &(kind, count) in list {
            for _ in 0..count {
                let nth = self.hunters.len();
                let release = self.clock + n as f32 * t.hunters.door_seconds;
                let mut h = Hunter::starting(maze, kind, release, nth);
                h.from_step = step;
                self.hunters.push(h);
                n += 1;
            }
        }
    }

    /// A lost life: every hunter goes back where it started and the clocks
    /// from zero. The Pressure stays, so the hunters its steps sent out come
    /// back too, `door_seconds` apart after the last opening hunter; killed
    /// Mites stay spent.
    pub fn reset(&mut self, maze: &Maze, t: &MazeTuning) {
        let fresh = Self::new(maze, self.maze_index);
        let opening = fresh.hunters.len();
        let last = maze.hunters.iter().map(|&(_, r)| r).fold(0.0, f32::max);
        let mut later = Vec::new();
        let mut n = 0;
        for (i, h) in self.hunters.iter().enumerate().skip(opening) {
            if h.doing == Doing::Spent {
                later.push(h.clone());
                continue;
            }
            n += 1;
            let release = last + n as f32 * t.hunters.door_seconds;
            let mut back = Hunter::starting(maze, h.kind, release, i);
            back.from_step = h.from_step;
            later.push(back);
        }
        let spent: Vec<bool> = self
            .hunters
            .iter()
            .take(opening)
            .map(|h| h.doing == Doing::Spent)
            .collect();
        let (step, dice, steady) = (self.step, self.dice, self.steady);
        *self = fresh;
        self.steady = steady;
        for (h, spent) in self.hunters.iter_mut().zip(spent) {
            if spent {
                h.doing = Doing::Spent;
            }
        }
        self.hunters.extend(later);
        self.step = step;
        self.dice = dice;
    }

    /// The first hunter out in the maze whose hitbox overlaps the Hero's at
    /// `hero`.
    pub fn touching(&self, hero: Vec2, t: &MazeTuning) -> Option<usize> {
        self.touching_in(HunterMode::Out, hero, t)
    }

    /// The first hunter in `mode` whose hitbox overlaps the Hero's.
    pub fn touching_in(&self, mode: HunterMode, hero: Vec2, t: &MazeTuning) -> Option<usize> {
        self.hunters.iter().position(|h| {
            let reach = (hitbox(t, h.kind) + Vec2::from(t.hero.hitbox)) / 2.0;
            let d = (h.position() - hero).abs();
            h.mode() == mode && d.x < reach.x && d.y < reach.y
        })
    }

    /// Hunter `i` is killed (by the Shield, a falling floor, and from slice
    /// B the Arc): a spark that runs home to form again, or, for a Mite,
    /// spent.
    pub fn kill(&mut self, i: usize) {
        let h = &mut self.hunters[i];
        if h.kind == HunterKind::Mite {
            h.doing = Doing::Spent;
            h.target = None;
            h.progress = 0.0;
        } else {
            h.doing = Doing::Spark;
        }
    }

    /// The station closes `cell` (a seal shuts, or the floor falls): who
    /// was on it. A hunter on a falling tile falls and is killed; on a
    /// seal's tile it is pushed back to the tile it came from. Returns the
    /// hunters that fell.
    pub fn tile_closed(&mut self, maze: &Maze, cell: IVec2, falls: bool) -> Vec<usize> {
        let mut fell = Vec::new();
        for i in 0..self.hunters.len() {
            let h = &self.hunters[i];
            if h.mode() != HunterMode::Out || (h.cell != cell && h.target != Some(cell)) {
                continue;
            }
            if falls {
                self.kill(i);
                fell.push(i);
                continue;
            }
            let h = &mut self.hunters[i];
            if h.target == Some(cell) {
                // Stepping in: back to the centre it left, facing away.
                h.target = None;
                h.progress = 0.0;
                h.heading = -h.heading;
            } else if let Some(to) = h.target {
                // Stepping out: on to where it was going.
                h.cell = to;
                h.target = None;
                h.progress = 0.0;
            } else {
                // Standing on it: back the way it came, or any way open.
                let back = -h.heading;
                let way = std::iter::once(back)
                    .chain(STEPS)
                    .find(|&s| s != IVec2::ZERO && maze.can_step(cell, s, Mover::Hunter));
                if let Some(way) = way {
                    h.cell = cell + way;
                    h.heading = way;
                }
            }
            if matches!(h.doing, Doing::Charge { .. } | Doing::Flare { .. }) {
                h.doing = Doing::Daze { left: 0.0 };
            }
        }
        fell
    }

    /// One frame of the hunters, once the Hero has moved.
    pub fn step(&mut self, maze: &Maze, hero: &HeroSeen, dt: f32, t: &MazeTuning) -> Vec<Cue> {
        self.clock += dt;
        self.pick_chaser(maze, hero);
        let mut cues = Vec::new();
        for i in 0..self.hunters.len() {
            self.tick(i, maze, hero, dt, t, &mut cues);
        }
        cues
    }

    fn tick(
        &mut self,
        i: usize,
        maze: &Maze,
        hero: &HeroSeen,
        dt: f32,
        t: &MazeTuning,
        cues: &mut Vec<Cue>,
    ) {
        let clock = self.clock;
        let h = &mut self.hunters[i];
        match h.doing {
            Doing::Wait => {
                if clock >= h.release_seconds {
                    h.cell = maze.coil_door;
                    h.doing = Doing::Door {
                        left: t.hunters.door_seconds,
                    };
                    cues.push(Cue::Door(i));
                }
            }
            Doing::Door { left } => {
                h.doing = if left - dt > 0.0 {
                    Doing::Door { left: left - dt }
                } else {
                    Doing::Walk
                };
            }
            Doing::Flare { left, way } => {
                if left - dt > 0.0 {
                    h.doing = Doing::Flare {
                        left: left - dt,
                        way,
                    };
                } else {
                    h.doing = Doing::Charge { way };
                    cues.push(Cue::Charge(i));
                }
            }
            Doing::Daze { left } => {
                h.doing = if left - dt > 0.0 {
                    Doing::Daze { left: left - dt }
                } else {
                    Doing::Walk
                };
            }
            Doing::Reform { left } => {
                if left - dt > 0.0 {
                    h.doing = Doing::Reform { left: left - dt };
                } else {
                    // Formed again: out through the doorway.
                    h.cell = maze.coil_door;
                    h.target = None;
                    h.progress = 0.0;
                    h.heading = IVec2::ZERO;
                    h.doing = Doing::Door {
                        left: t.hunters.door_seconds,
                    };
                    cues.push(Cue::Door(i));
                }
            }
            Doing::Walk | Doing::Charge { .. } | Doing::Spark => {
                self.walk(i, maze, hero, dt, t, cues);
            }
            Doing::Spent => {}
        }
    }

    /// Moves a hunter along tile centres at its speed, choosing a way at
    /// each centre.
    fn walk(
        &mut self,
        i: usize,
        maze: &Maze,
        hero: &HeroSeen,
        dt: f32,
        t: &MazeTuning,
        cues: &mut Vec<Cue>,
    ) {
        if self.asleep(i, maze) {
            return;
        }
        let h = &self.hunters[i];
        let speed = match h.doing {
            Doing::Charge { .. } => charge_speed(t),
            Doing::Spark => t.hunters.spark_speed,
            _ => self.speed(t, h.kind),
        };
        let mut travel = speed * dt / TILE;
        // A few centres a frame at most, even at a crawl of a frame rate.
        for _ in 0..4 {
            if self.hunters[i].target.is_none() {
                let Some(step) = self.decide(i, maze, hero, t, cues) else {
                    return;
                };
                let h = &mut self.hunters[i];
                h.heading = step;
                h.target = Some(h.cell + step);
            }
            let h = &mut self.hunters[i];
            let need = 1.0 - h.progress;
            if travel < need {
                h.progress += travel;
                return;
            }
            travel -= need;
            h.cell = h.target.take().expect("moving");
            h.progress = 0.0;
            if h.doing == Doing::Spark && maze.tile(h.cell) == Tile::Coil {
                h.heading = IVec2::ZERO;
                h.doing = Doing::Reform {
                    left: t.hunters.reform_seconds,
                };
                return;
            }
        }
    }

    /// A hunter that isn't the chaser (#269): within
    /// `hunters.keep_away_tiles` of the Hero by path it takes the way that
    /// gets furthest from it, turning back if it must, so it never closes
    /// the Hero's way out; otherwise it walks to its corner of the maze, and
    /// on to the next corner once there.
    fn patrol(&mut self, i: usize, maze: &Maze, hero: &HeroSeen, t: &MazeTuning) -> Option<IVec2> {
        let (cell, heading, corner) = {
            let h = &self.hunters[i];
            (h.cell, h.heading, h.corner)
        };
        let back = (heading != IVec2::ZERO).then_some(-heading);
        let open = |s: IVec2| maze.can_step(cell, s, Mover::Hunter);
        let dist = maze.distances_to(hero.cell, Mover::Hunter);
        let far = |c: IVec2| dist[super::grid::index(c)].unwrap_or(u32::MAX);
        if far(cell) <= t.hunters.keep_away_tiles {
            // Away from the Hero: straight on or a turn first, back last.
            return STEPS
                .into_iter()
                .filter(|&s| open(s))
                .max_by_key(|&s| (far(cell + s), Some(s) != back));
        }
        let goals = corners(maze);
        let mut corner = corner % 4;
        if (goals[corner] - cell).abs().element_sum() <= 1 {
            corner = (corner + 1) % 4;
            self.hunters[i].corner = corner;
        }
        // Toward the corner, but never into the Hero's keep-away.
        let near = |s: IVec2| far(cell + s) <= t.hunters.keep_away_tiles;
        maze.step_toward(cell, goals[corner], Mover::Hunter, back)
            .filter(|&s| !near(s))
            .or_else(|| {
                STEPS
                    .into_iter()
                    .find(|&s| Some(s) != back && open(s) && !near(s))
            })
            .or_else(|| back.filter(|&b| open(b) && !near(b)))
            .or_else(|| STEPS.into_iter().find(|&s| Some(s) != back && open(s)))
            .or_else(|| back.filter(|&b| open(b)))
    }

    /// The way a hunter at a centre goes next, or `None` to stand. It never
    /// turns straight back unless it must.
    fn decide(
        &mut self,
        i: usize,
        maze: &Maze,
        hero: &HeroSeen,
        t: &MazeTuning,
        cues: &mut Vec<Cue>,
    ) -> Option<IVec2> {
        let clock = self.clock;
        let h = &self.hunters[i];
        let back = (h.heading != IVec2::ZERO).then_some(-h.heading);
        let open = |s: IVec2| maze.can_step(h.cell, s, Mover::Hunter);
        // The step toward `goal`, never back unless that's the only way.
        // With no way there, any way on.
        let toward = |goal: IVec2| {
            maze.step_toward(h.cell, goal, Mover::Hunter, back)
                .or_else(|| STEPS.into_iter().find(|&s| Some(s) != back && open(s)))
                .or_else(|| back.filter(|&b| open(b)))
        };
        if h.doing == Doing::Spark {
            // Home by the shortest way into the Coil.
            return maze
                .nearest(h.cell, Mover::Spark, |c| maze.tile(c) == Tile::Coil)
                .map(|(_, s, _)| s);
        }
        match (h.kind, h.doing) {
            (HunterKind::Warden, Doing::Charge { way }) => {
                if open(way) {
                    return Some(way);
                }
                self.hunters[i].doing = Doing::Daze {
                    left: t.warden.daze_seconds,
                };
                None
            }
            (HunterKind::Warden, Doing::Walk) => {
                if clock >= t.warden.start_grace_seconds
                    && let Some(way) = line_of_sight(maze, h.cell, hero.cell, t.warden.sight_tiles)
                {
                    self.hunters[i].doing = Doing::Flare {
                        left: t.warden.warn_seconds,
                        way,
                    };
                    cues.push(Cue::Flare(i));
                    return None;
                }
                // Along its beat, or back to the nearest tile of it.
                let beat = &maze.beat;
                let goal = match beat.iter().position(|&c| c == h.cell) {
                    Some(k) => beat[(k + 1) % beat.len()],
                    None => {
                        maze.nearest(h.cell, Mover::Hunter, |c| beat.contains(&c))?
                            .0
                    }
                };
                maze.step_toward(h.cell, goal, Mover::Hunter, None)
            }
            (HunterKind::Hob | HunterKind::Skulk | HunterKind::Mite, Doing::Walk)
                if self.chaser != Some(i) =>
            {
                self.patrol(i, maze, hero, t)
            }
            (HunterKind::Skulk, Doing::Walk) => {
                // Heads the Hero off, or chases it once close.
                let near = (hero.cell - h.cell).abs().element_sum() as u32;
                let goal = if near <= t.skulk.close_tiles {
                    hero.cell
                } else {
                    lead_cell(maze, hero, t.skulk.lead_tiles)
                };
                toward(if goal == h.cell { hero.cell } else { goal })
            }
            (HunterKind::Mite, Doing::Walk) => {
                // Toward the Hero, but now and then the second-best way.
                let wobble = !self.steady && self.dice.next() < t.mite.wobble;
                let best = toward(hero.cell)?;
                if !wobble {
                    return Some(best);
                }
                let dist = maze.distances_to(hero.cell, Mover::Hunter);
                let mut ways: Vec<(u32, IVec2)> = STEPS
                    .into_iter()
                    .filter(|&s| Some(s) != back && open(s))
                    .map(|s| (dist[super::grid::index(h.cell + s)].unwrap_or(u32::MAX), s))
                    .collect();
                ways.sort_by_key(|&(d, _)| d);
                Some(ways.get(1).map_or(best, |&(_, s)| s))
            }
            _ => toward(hero.cell),
        }
    }
}

#[cfg(test)]
mod tests;
