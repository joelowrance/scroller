//! The Static's hunters (`docs/cabinets/2-maze.md`, "The Coil and the
//! hunters"), as plain data so every rule is unit-tested: the [`Pack`] of a
//! maze's hunters, their release from the Coil, the rules every hunter
//! keeps, and each one's own rule (Hob chases, Skulk cuts ahead, Warden
//! charges). A killed hunter runs home as a spark and forms again.
//! `play.rs` runs the pack.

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
}

impl Hunter {
    /// Where `kind` starts in `maze`: Hob and Skulk in the Coil (the `nth`
    /// of them on the `nth` Coil tile), Warden on the first tile of its
    /// beat.
    pub fn starting(maze: &Maze, kind: HunterKind, release_seconds: f32, nth: usize) -> Self {
        let (home, doing) = match kind {
            HunterKind::Warden => (maze.beat[0], Doing::Walk),
            HunterKind::Hob | HunterKind::Skulk => (maze.coil[nth % maze.coil.len()], Doing::Wait),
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

/// A walking hunter's speed: its own, capped at `maze.hunters.max_speed`,
/// the Hero's base speed (doc: "The Coil and the hunters").
pub fn walk_speed(t: &MazeTuning, kind: HunterKind) -> f32 {
    let base = match kind {
        HunterKind::Hob => t.hob.speed,
        HunterKind::Warden => t.warden.speed,
        HunterKind::Skulk => t.skulk.speed,
    };
    base.min(t.hunters.max_speed)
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
}

impl Pack {
    pub fn new(maze: &Maze, maze_index: usize) -> Self {
        Self {
            maze_index,
            hunters: Hunter::all_starting(maze),
            clock: 0.0,
        }
    }

    /// Every hunter back where it started and the clocks from zero (a lost
    /// life).
    pub fn reset(&mut self, maze: &Maze) {
        *self = Self::new(maze, self.maze_index);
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

    /// Hunter `i` is killed (by the Shield, and from slice B by the Arc):
    /// a spark that runs home to form again.
    pub fn kill(&mut self, i: usize) {
        self.hunters[i].doing = Doing::Spark;
    }

    /// One frame of the hunters, once the Hero has moved.
    pub fn step(&mut self, maze: &Maze, hero: &HeroSeen, dt: f32, t: &MazeTuning) -> Vec<Cue> {
        self.clock += dt;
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
        let h = &self.hunters[i];
        let speed = match h.doing {
            Doing::Charge { .. } => t.warden.charge_speed,
            Doing::Spark => t.hunters.spark_speed,
            _ => walk_speed(t, h.kind),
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
            _ => toward(hero.cell),
        }
    }
}

#[cfg(test)]
mod tests;
