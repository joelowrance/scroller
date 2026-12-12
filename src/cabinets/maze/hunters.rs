//! The Static's hunters (`docs/cabinets/2-maze.md`, "The Coil and the
//! hunters"), as plain data so every rule is unit-tested: the [`Pack`] of a
//! maze's hunters, their release from the Coil, the rules every hunter
//! keeps, and each one's own rule (Hob's trail, Warden's charge, Latch's
//! doors, Skulk's ducts). `play.rs` runs the pack and draws it.
//!
//! Slice C adds the surge: it grounds the hunters that are
//! [`HunterMode::Out`], and earths them. [`Surge`] is its resource.

use bevy::prelude::*;

use super::grid::{HunterKind, Maze, Mover, STEPS, TILE, Tile, cell_center, in_bounds};
use super::tuning::MazeTuning;

/// What a hunter is, as the surge and the Hero's touch see it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HunterMode {
    /// In the Coil or its doorway, waiting to step out.
    InCoil,
    /// Out in the maze, dangerous.
    Out,
    /// Out during a surge: slow, fleeing, earthed by a touch (slice C).
    Grounded,
    /// A spark running home to re-form (slice C).
    Earthed,
    /// Skulk under the floor, unseen and harmless.
    InDucts,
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
    /// Skulk in the ducts until it next surfaces.
    Under { left: f32 },
    /// Skulk's grille rattling before it climbs out at `at`.
    Rattle { at: IVec2, left: f32 },
    /// Skulk out and chasing.
    Hunt { left: f32 },
    /// Skulk heading for the nearest grille to drop back in.
    Dive,
    /// Earthed: a spark running home to the Coil.
    Spark,
    /// Earthed and home: forming again in the Coil.
    Reform { left: f32 },
}

/// One of the Static's hunters.
#[derive(Clone, Debug, PartialEq)]
pub struct Hunter {
    pub kind: HunterKind,
    /// Where it starts and goes back to after a lost life: a Coil tile,
    /// the first tile of Warden's beat, or Skulk's first grille.
    pub home: IVec2,
    /// Seconds after the Hero's first move before it steps out (Skulk:
    /// before it first surfaces).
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
    /// Grounded by a surge: slow, fleeing, earthed by a touch.
    pub grounded: bool,
}

impl Hunter {
    /// Where `kind` starts in `maze`: Hob and Latch in the Coil (the `nth`
    /// of them on the `nth` Coil tile), Warden on the first tile of its
    /// beat, Skulk in the ducts.
    pub fn starting(maze: &Maze, kind: HunterKind, release_seconds: f32, nth: usize) -> Self {
        let (home, doing) = match kind {
            HunterKind::Warden => (maze.beat[0], Doing::Walk),
            HunterKind::Skulk => (
                maze.grilles.first().map_or(maze.coil[0], |(_, at)| *at),
                Doing::Under {
                    left: release_seconds,
                },
            ),
            HunterKind::Hob | HunterKind::Latch => (maze.coil[nth % maze.coil.len()], Doing::Wait),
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
            grounded: false,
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
            Doing::Under { .. } | Doing::Rattle { .. } => HunterMode::InDucts,
            Doing::Spark | Doing::Reform { .. } => HunterMode::Earthed,
            _ if self.grounded => HunterMode::Grounded,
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

    /// Turns round where it is, mid-step or at a centre.
    fn turn_round(&mut self) {
        if let Some(to) = self.target {
            self.target = Some(self.cell);
            self.cell = to;
            self.progress = 1.0 - self.progress;
        }
        self.heading = -self.heading;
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
    /// Latch shut the door at this cell behind it.
    Clank(IVec2),
    /// Skulk's grille at this cell started to rattle.
    Rattle(IVec2),
}

/// Where the Hero is, as the hunters see it.
#[derive(Clone, Debug)]
pub struct HeroSeen {
    /// The cell its centre is nearest.
    pub cell: IVec2,
    /// The cells it is in (one, or two while between centres), which a
    /// door never shuts on.
    pub cells: Vec<IVec2>,
}

/// A walking hunter's speed in this maze: its own, times the maze's
/// `speed_factor`, times the last-Nodes factor near the end, capped at
/// `maze.hunters.max_speed` (doc: "The speed cap").
pub fn walk_speed(t: &MazeTuning, kind: HunterKind, maze: &Maze) -> f32 {
    let base = match kind {
        HunterKind::Hob => t.hob.speed,
        HunterKind::Warden => t.warden.speed,
        HunterKind::Latch => t.latch.speed,
        HunterKind::Skulk => t.skulk.speed,
    };
    let late = if maze.nodes_left <= t.hunters.last_nodes {
        t.hunters.last_nodes_factor
    } else {
        1.0
    };
    (base * maze.speed_factor * late).min(t.hunters.max_speed)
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
    /// When the Hero was last in each cell, on `clock` (Hob's trail).
    scent: Vec<Option<f32>>,
}

impl Pack {
    pub fn new(maze: &Maze, maze_index: usize) -> Self {
        Self {
            maze_index,
            hunters: Hunter::all_starting(maze),
            clock: 0.0,
            scent: vec![None; (super::grid::COLS * super::grid::ROWS) as usize],
        }
    }

    /// Every hunter back where it started and the clocks from zero (a lost
    /// life). The trail goes cold.
    pub fn reset(&mut self, maze: &Maze) {
        *self = Self::new(maze, self.maze_index);
    }

    /// When the Hero was last in `cell`, on the pack's clock (Hob's trail).
    pub fn scent_at(&self, cell: IVec2) -> Option<f32> {
        if in_bounds(cell) {
            self.scent[(cell.y * super::grid::COLS + cell.x) as usize]
        } else {
            None
        }
    }

    /// Marks the Hero's trail: it is in `cell` now.
    pub fn mark(&mut self, cell: IVec2) {
        if in_bounds(cell) {
            self.scent[(cell.y * super::grid::COLS + cell.x) as usize] = Some(self.clock);
        }
    }

    /// The first hunter out in the maze whose hitbox overlaps the Hero's at
    /// `hero`.
    pub fn touching(&self, hero: Vec2, t: &MazeTuning) -> Option<usize> {
        self.touching_in(HunterMode::Out, hero, t)
    }

    /// The first hunter in `mode` whose hitbox overlaps the Hero's.
    pub fn touching_in(&self, mode: HunterMode, hero: Vec2, t: &MazeTuning) -> Option<usize> {
        let reach = (Vec2::from(t.hunters.hitbox) + Vec2::from(t.hero.hitbox)) / 2.0;
        self.hunters.iter().position(|h| {
            let d = (h.position() - hero).abs();
            h.mode() == mode && d.x < reach.x && d.y < reach.y
        })
    }

    /// A surge starts (or starts again): every hunter out in the maze is
    /// grounded and turns round. Warden stops flaring, charging or reeling
    /// and walks.
    pub fn ground(&mut self) {
        for h in &mut self.hunters {
            if !matches!(h.mode(), HunterMode::Out | HunterMode::Grounded) {
                continue;
            }
            if matches!(
                h.doing,
                Doing::Flare { .. } | Doing::Charge { .. } | Doing::Daze { .. }
            ) {
                h.doing = Doing::Walk;
            }
            h.grounded = true;
            h.turn_round();
        }
    }

    /// The surge ends: the grounded hunters turn round and hunt again.
    pub fn unground(&mut self) {
        for h in &mut self.hunters {
            if std::mem::take(&mut h.grounded) {
                h.turn_round();
            }
        }
    }

    /// Hunter `i` is earthed (by the Hero's touch in a surge, or the
    /// Shield): a spark that runs home to re-form, or for Skulk, straight
    /// back into the ducts.
    pub fn earth(&mut self, i: usize, t: &MazeTuning) {
        let h = &mut self.hunters[i];
        h.grounded = false;
        if h.kind == HunterKind::Skulk {
            h.target = None;
            h.progress = 0.0;
            h.heading = IVec2::ZERO;
            h.doing = Doing::Under {
                left: t.skulk.surface_seconds,
            };
        } else {
            h.doing = Doing::Spark;
        }
    }

    /// One frame of the hunters, once the Hero has moved. Doors they shut
    /// never shut on the Hero's `cells`.
    pub fn step(&mut self, maze: &mut Maze, hero: &HeroSeen, dt: f32, t: &MazeTuning) -> Vec<Cue> {
        self.clock += dt;
        self.mark(hero.cell);
        let mut cues = Vec::new();
        for i in 0..self.hunters.len() {
            self.push_back_from_shut_door(i, maze);
            self.tick(i, maze, hero, dt, t, &mut cues);
        }
        cues
    }

    /// A hunter standing on a door's tile when it shuts goes back to the
    /// tile it came from, and chooses again. (One moving into a door that
    /// shuts turns round as it moves; one moving off it carries on.)
    fn push_back_from_shut_door(&mut self, i: usize, maze: &Maze) {
        let h = &mut self.hunters[i];
        if !matches!(h.mode(), HunterMode::Out | HunterMode::Grounded)
            || h.target.is_some()
            || !maze.shutter(h.cell).is_some_and(|s| s.shut)
        {
            return;
        }
        let back = h.cell - h.heading;
        if h.heading != IVec2::ZERO && maze.is_floorish(back) {
            h.cell = back;
        }
        h.progress = 0.0;
        h.heading = IVec2::ZERO;
    }

    fn tick(
        &mut self,
        i: usize,
        maze: &mut Maze,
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
            Doing::Under { left } => {
                if left - dt > 0.0 {
                    h.doing = Doing::Under { left: left - dt };
                } else if let Some(at) = surfacing_grille(maze, hero.cell, t.skulk.min_tiles) {
                    h.cell = at;
                    h.doing = Doing::Rattle {
                        at,
                        left: t.skulk.warn_seconds,
                    };
                    cues.push(Cue::Rattle(at));
                } else {
                    h.doing = Doing::Under {
                        left: t.skulk.surface_seconds,
                    };
                }
            }
            Doing::Rattle { at, left } => {
                h.doing = if left - dt > 0.0 {
                    Doing::Rattle {
                        at,
                        left: left - dt,
                    }
                } else {
                    h.heading = IVec2::ZERO;
                    Doing::Hunt {
                        left: t.skulk.hunt_seconds,
                    }
                };
            }
            Doing::Hunt { left } => {
                h.doing = if left - dt > 0.0 {
                    Doing::Hunt { left: left - dt }
                } else {
                    Doing::Dive
                };
                self.walk(i, maze, hero, dt, t, cues);
            }
            Doing::Reform { left } => {
                if left - dt > 0.0 {
                    h.doing = Doing::Reform { left: left - dt };
                } else {
                    // Formed again: out through the doorway, un-grounded.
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
            Doing::Walk | Doing::Charge { .. } | Doing::Dive | Doing::Spark => {
                self.walk(i, maze, hero, dt, t, cues);
            }
        }
    }

    /// Moves a hunter along tile centres at its speed, choosing a way at
    /// each centre.
    fn walk(
        &mut self,
        i: usize,
        maze: &mut Maze,
        hero: &HeroSeen,
        dt: f32,
        t: &MazeTuning,
        cues: &mut Vec<Cue>,
    ) {
        let h = &self.hunters[i];
        let speed = match h.doing {
            Doing::Charge { .. } => t.warden.charge_speed,
            Doing::Spark => t.surge.spark_speed,
            _ if h.grounded => t.surge.grounded_speed,
            _ => walk_speed(t, h.kind, maze),
        };
        let who = if h.doing == Doing::Spark {
            Mover::Spark
        } else {
            Mover::Hunter
        };
        let mut travel = speed * dt / TILE;
        // A few centres a frame at most, even at a crawl of a frame rate.
        for _ in 0..4 {
            let h = &mut self.hunters[i];
            match h.target {
                None => {
                    let Some(step) = self.decide(i, maze, hero, t, cues) else {
                        return;
                    };
                    let h = &mut self.hunters[i];
                    h.heading = step;
                    h.target = Some(h.cell + step);
                }
                // A door shut in its face: back to the centre it left.
                Some(to) if !maze.can_step(h.cell, to - h.cell, who) => {
                    h.target = Some(h.cell);
                    h.cell = to;
                    h.progress = 1.0 - h.progress;
                    h.heading = -h.heading;
                }
                Some(_) => {}
            }
            let h = &mut self.hunters[i];
            let need = 1.0 - h.progress;
            if travel < need {
                h.progress += travel;
                return;
            }
            travel -= need;
            let from = h.cell;
            h.cell = h.target.take().expect("moving");
            h.progress = 0.0;
            self.arrived(i, from, maze, hero, t, cues);
        }
    }

    /// What happens as a hunter reaches a centre: Latch shuts the door it
    /// left; a diving Skulk drops into its grille.
    fn arrived(
        &mut self,
        i: usize,
        from: IVec2,
        maze: &mut Maze,
        hero: &HeroSeen,
        t: &MazeTuning,
        cues: &mut Vec<Cue>,
    ) {
        let h = &mut self.hunters[i];
        if h.doing == Doing::Spark && maze.tile(h.cell) == Tile::Coil {
            h.heading = IVec2::ZERO;
            h.doing = Doing::Reform {
                left: t.surge.reform_seconds,
            };
            return;
        }
        match (h.kind, h.doing) {
            // A grounded Latch is fleeing, not pulling doors.
            (HunterKind::Latch, Doing::Walk) if !h.grounded => {
                if maze.shut_door(from, t.latch.shut_seconds, &hero.cells) {
                    cues.push(Cue::Clank(from));
                }
            }
            (HunterKind::Skulk, Doing::Dive) if matches!(maze.tile(h.cell), Tile::Grille(_)) => {
                h.doing = Doing::Under {
                    left: t.skulk.surface_seconds,
                };
                h.heading = IVec2::ZERO;
                h.grounded = false;
            }
            _ => {}
        }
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
        // With no way there (doors shut), any way on.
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
        if h.grounded {
            return flee(maze, h.cell, hero.cell, back);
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
            (HunterKind::Hob, Doing::Walk) => {
                // The open way with the freshest trail, while it is fresh.
                let trail = STEPS
                    .into_iter()
                    .filter(|&s| Some(s) != back && open(s))
                    .filter_map(|s| self.scent_at(h.cell + s).map(|at| (at, s)))
                    .filter(|&(at, _)| clock - at < t.hob.scent_seconds)
                    .max_by(|a, b| a.0.total_cmp(&b.0))
                    .map(|(_, s)| s);
                trail.or_else(|| toward(hero.cell))
            }
            (HunterKind::Skulk, Doing::Dive) => maze
                .nearest(h.cell, Mover::Hunter, |c| {
                    matches!(maze.tile(c), Tile::Grille(_))
                })
                .map(|(_, s, _)| s),
            _ => toward(hero.cell),
        }
    }
}

/// A grounded hunter's step: the open way (never straight back unless it
/// must) that leaves it furthest from the Hero by path, ties broken up,
/// left, down, right.
pub fn flee(maze: &Maze, from: IVec2, hero: IVec2, back: Option<IVec2>) -> Option<IVec2> {
    let dist = maze.distances_to(hero, Mover::Hunter);
    let far = |s: IVec2| {
        let to = from + s;
        if in_bounds(to) {
            dist[(to.y * super::grid::COLS + to.x) as usize].unwrap_or(u32::MAX)
        } else {
            0
        }
    };
    let mut best: Option<(u32, IVec2)> = None;
    for s in STEPS {
        if Some(s) == back || !maze.can_step(from, s, Mover::Hunter) {
            continue;
        }
        let d = far(s);
        if best.is_none_or(|(bd, _)| d > bd) {
            best = Some((d, s));
        }
    }
    best.map(|(_, s)| s)
        .or_else(|| back.filter(|&b| maze.can_step(from, b, Mover::Hunter)))
}

/// The grille Skulk comes up at: the one nearest the Hero by path that is
/// at least `min_tiles` from it. `None` if no grille will do.
pub fn surfacing_grille(maze: &Maze, hero: IVec2, min_tiles: u32) -> Option<IVec2> {
    let dist = maze.distances_to(hero, Mover::Hunter);
    maze.grilles
        .iter()
        .filter_map(|&(_, at)| {
            in_bounds(at)
                .then(|| dist[(at.y * super::grid::COLS + at.x) as usize])
                .flatten()
                .map(|d| (d, at))
        })
        .filter(|&(d, _)| d >= min_tiles)
        .min_by_key(|&(d, _)| d)
        .map(|(_, at)| at)
}

/// The surge after a Breaker is thrown (slice C runs it).
#[derive(Resource, Clone, Copy, Debug, Default, PartialEq)]
pub struct Surge {
    /// Seconds left; 0 when no surge is running.
    pub left: f32,
    /// Hunters earthed in this surge so far (the score's multiplier).
    pub earthed: u32,
}

impl Surge {
    pub fn is_on(&self) -> bool {
        self.left > 0.0
    }
}

#[cfg(test)]
mod tests;
