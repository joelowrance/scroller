//! UNDERFIELD's enemies as plain data (`docs/cabinets/retired/3-tunneler.md`,
//! "Enemies", "Seams" and "The Stir"): the Creep, Seeper, Auger and Sleeper
//! brains, seams and surfacing, the Jolt's stun, burial and the trip back to
//! the dens. No Bevy here, so every rule is unit-tested; the Cabinet's
//! systems feed [`Enemies::tick`] the Hero's cell and draw [`Enemy::position`].
//!
//! Enemies move from tile centre to tile centre. Each one is *in* the tile
//! it is nearer to ([`Enemy::tile`]): that is the tile a cave-in buries it
//! in and a Jolt finds it in.

pub mod play;
pub mod stir;

#[cfg(test)]
mod tests;

use bevy::math::{IVec2, Vec2};

use super::field::{
    COLS, CaveIn, EnemyKind, Field, ROWS, STEPS, TILE, Tile, cell_center, cheapest_path, manhattan,
};
use super::tuning::TunnelerTuning;
use crate::kit::BlastSize;
use crate::tuning::Tuning;

/// Tiles from the Hero an enemy in a seam may not surface within.
pub const SURFACE_GAP: i32 = 2;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum State {
    /// A Sleeper lying in the soil.
    Asleep,
    /// A Sleeper's eye is open; it digs itself out when this runs out.
    Waking { left: f32 },
    /// Moving by its brain.
    Active,
    /// In a seam, about to come out into the tunnel `to` (the bulge).
    Surfacing { left: f32, to: IVec2 },
    /// Frozen, flashing and harmless.
    Stunned { left: f32 },
    /// Back in its den after a lost life, until the Hero moves or this runs out.
    DenWait { left: f32 },
}

#[derive(Clone, Debug, PartialEq)]
pub struct Enemy {
    pub kind: EnemyKind,
    pub den: IVec2,
    /// The tile centre it last stood on.
    pub cell: IVec2,
    /// The tile it is moving into, if it is moving.
    pub target: Option<IVec2>,
    /// How far from `cell` to `target` it is, 0 to 1.
    pub progress: f32,
    pub facing: IVec2,
    pub state: State,
    /// A Seeper's tiles left until its next puddle.
    pub until_puddle: u32,
    /// Boring (an Auger) or digging out (a Sleeper) the tile it is moving
    /// into, so it moves at digging speed.
    pub digging: bool,
    rng: u64,
}

/// What the enemies did this tick, for sound and effects.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum EnemyEvent {
    /// A Sleeper's eye opened.
    Woke(IVec2),
    /// A seam enemy started to surface into this tunnel tile.
    Bulge(IVec2),
    /// A Seeper left a puddle here.
    Puddle(IVec2),
    /// An Auger bored this soil tile into tunnel.
    Bored(IVec2),
    /// An Auger drove into this strut and knocked it out.
    StrutKnocked(IVec2),
}

/// What a Jolt did to an enemy.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum JoltHit {
    /// Stunned and knocked back: the enemy at this index.
    Stunned(usize),
    /// It took nothing: an Auger hit from the front, or an enemy in a seam.
    Spark(usize),
}

/// The enemies of one Field.
#[derive(Clone, Debug, Default)]
pub struct Enemies {
    pub list: Vec<Enemy>,
}

impl Enemy {
    pub fn new(kind: EnemyKind, den: IVec2, seed: u64) -> Self {
        Self {
            kind,
            den,
            cell: den,
            target: None,
            progress: 0.0,
            facing: IVec2::X,
            state: if kind == EnemyKind::Sleeper {
                State::Asleep
            } else {
                State::Active
            },
            until_puddle: 0,
            digging: false,
            // xorshift needs a non-zero state.
            rng: seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1,
        }
    }

    /// The tile it is in: the nearer of the two it is between.
    pub fn tile(&self) -> IVec2 {
        match self.target {
            Some(to) if self.progress >= 0.5 => to,
            _ => self.cell,
        }
    }

    /// Its centre in world coordinates.
    pub fn position(&self) -> Vec2 {
        let from = cell_center(self.cell);
        match self.target {
            Some(to) => from.lerp(cell_center(to), self.progress),
            None => from,
        }
    }

    /// In a seam, or bulging out of one: it can't touch or be touched.
    pub fn in_seam(&self, field: &Field) -> bool {
        matches!(self.state, State::Surfacing { .. }) || field.tile(self.tile()) == Tile::Seam
    }

    /// Still in the soil: a Sleeper asleep or waking.
    pub fn in_soil(&self) -> bool {
        matches!(self.state, State::Asleep | State::Waking { .. })
    }

    /// Touching it costs the Hero a life.
    pub fn harmful(&self, field: &Field) -> bool {
        matches!(self.state, State::Active | State::DenWait { .. }) && !self.in_seam(field)
    }

    /// Whether a cave-in over `cells` buries it: anything in the span, but
    /// not an enemy in a seam (or bulging out of one) or a Sleeper still in
    /// the soil.
    pub fn buried_by(&self, cells: &[IVec2], field: &Field) -> bool {
        cells.contains(&self.tile()) && !self.in_soil() && !self.in_seam(field)
    }

    fn random(&mut self) -> u64 {
        let mut x = self.rng;
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        self.rng = x;
        x
    }

    /// Whether this enemy can move into `at` (an Auger: or bore into it).
    fn can_enter(&self, field: &Field, at: IVec2) -> bool {
        match self.kind {
            EnemyKind::Creep | EnemyKind::Sleeper => field.creep_can_enter(at),
            EnemyKind::Seeper => walkable(field, at),
            EnemyKind::Auger => walkable(field, at) || field.tile(at) == Tile::Soil,
        }
    }

    /// Pixels per second into `to`, before the Stir.
    fn speed_into(&self, field: &Field, to: IVec2, t: &TunnelerTuning) -> f32 {
        let e = &t.enemies;
        match self.kind {
            EnemyKind::Creep | EnemyKind::Sleeper => {
                // A Sleeper digs itself out as slowly as it moves in a seam.
                if self.digging || field.tile(to) == Tile::Seam {
                    t.seam.speed
                } else {
                    e.creep.speed
                }
            }
            EnemyKind::Seeper => e.seeper.speed,
            EnemyKind::Auger => {
                if self.digging || field.tile(to) == Tile::Soil {
                    e.auger.dig_speed
                } else {
                    e.auger.tunnel_speed
                }
            }
        }
    }

    /// Stops between tiles, back at the one it is in.
    fn settle(&mut self) {
        self.cell = self.tile();
        self.target = None;
        self.progress = 0.0;
        self.digging = false;
    }
}

/// Open and not the Gate: a tunnel or the shaft floor.
fn walkable(field: &Field, at: IVec2) -> bool {
    field.is_open(at) && field.tile(at) != Tile::Gate
}

impl Enemies {
    /// The Field's enemies in their dens. Each one's wandering is seeded from
    /// the Field's seed and its place in the list, so a replay is the same.
    pub fn from_field(field: &Field) -> Self {
        let list = field
            .dens
            .iter()
            .enumerate()
            .map(|(i, den)| Enemy::new(den.kind, den.at, field.seed ^ (i as u64 + 1)))
            .collect();
        Self { list }
    }

    /// Runs every enemy on by `dt`. `hero` is the Hero's tile; `hero_moved`
    /// ends the wait in the dens after a lost life; `speed` is the Stir's
    /// factor (1 before it).
    pub fn tick(
        &mut self,
        field: &mut Field,
        hero: IVec2,
        hero_moved: bool,
        speed: f32,
        dt: f32,
        t: &TunnelerTuning,
    ) -> Vec<EnemyEvent> {
        let mut events = Vec::new();
        for enemy in &mut self.list {
            tick_one(enemy, field, hero, hero_moved, speed, dt, t, &mut events);
        }
        events
    }

    /// The Field stirred: every Sleeper wakes.
    pub fn stir(&mut self, t: &TunnelerTuning) -> Vec<EnemyEvent> {
        let mut events = Vec::new();
        for e in &mut self.list {
            if e.state == State::Asleep {
                e.state = State::Waking {
                    left: t.enemies.sleeper.wake_seconds,
                };
                events.push(EnemyEvent::Woke(e.cell));
            }
        }
        events
    }

    /// The Hero dug `at`. An enemy in that seam tile is pushed out into the
    /// new tunnel after the bulge; a Sleeper in it wakes at once.
    pub fn dug(&mut self, at: IVec2, t: &TunnelerTuning) -> Vec<EnemyEvent> {
        let mut events = Vec::new();
        for e in &mut self.list {
            if e.tile() != at {
                continue;
            }
            match e.state {
                State::Asleep | State::Waking { .. } => {
                    e.state = State::Active;
                    e.settle();
                    events.push(EnemyEvent::Woke(at));
                }
                State::Active => {
                    // The Hero only digs closed tiles, so it was in the seam
                    // the Hero just opened.
                    e.settle();
                    e.state = State::Surfacing {
                        left: t.seam.surface_seconds,
                        to: at,
                    };
                    events.push(EnemyEvent::Bulge(at));
                }
                _ => {}
            }
        }
        events
    }

    /// A Jolt covered `cells` (nearest first), going along `facing`. The
    /// first enemy in them is stunned and knocked a tile back if that tile is
    /// open, unless it is an Auger hit from the front or is in a seam, which
    /// only sparks. Call before the Field changes this frame.
    pub fn jolt(
        &mut self,
        cells: &[IVec2],
        facing: IVec2,
        field: &Field,
        t: &TunnelerTuning,
    ) -> Option<JoltHit> {
        let (i, _) = cells
            .iter()
            .enumerate()
            .flat_map(|(n, &c)| {
                self.list
                    .iter()
                    .enumerate()
                    .filter(move |(_, e)| e.tile() == c && !e.in_soil())
                    .map(move |(i, _)| (i, n))
            })
            .min_by_key(|&(_, n)| n)?;
        let e = &mut self.list[i];
        let armoured = e.kind == EnemyKind::Auger && e.facing == -facing;
        if armoured || e.in_seam(field) {
            return Some(JoltHit::Spark(i));
        }
        e.settle();
        let back = e.cell + facing;
        if walkable(field, back) {
            e.cell = back;
        }
        e.state = State::Stunned {
            left: t.jolt.stun_seconds,
        };
        Some(JoltHit::Stunned(i))
    }

    /// A span fell in: removes the enemies it buried and returns their kinds,
    /// for [`burial_points`]. Spans only cover open tiles, so a seam is never
    /// in one, before or after the fall.
    pub fn bury(&mut self, cave: &CaveIn, field: &Field) -> Vec<EnemyKind> {
        let mut buried = Vec::new();
        self.list.retain(|e| {
            let hit = e.buried_by(&cave.cells, field);
            if hit {
                buried.push(e.kind);
            }
            !hit
        });
        buried
    }

    /// The Hero lost a life: every living enemy goes back to its den (in a
    /// puff) and waits there. Sleepers still in the soil stay put.
    pub fn send_home(&mut self, t: &TunnelerTuning) {
        for e in &mut self.list {
            if e.in_soil() {
                continue;
            }
            e.cell = e.den;
            e.target = None;
            e.progress = 0.0;
            e.state = State::DenWait {
                left: t.enemy.den_wait_seconds,
            };
        }
    }

    /// Whether any harmful enemy's hitbox overlaps the Hero's.
    pub fn touching(&self, field: &Field, hero: Vec2, hero_box: Vec2, t: &TunnelerTuning) -> bool {
        let reach = (hero_box + Vec2::from(t.enemy.hitbox)) / 2.0;
        self.list.iter().any(|e| {
            let gap = (e.position() - hero).abs();
            e.harmful(field) && gap.x < reach.x && gap.y < reach.y
        })
    }
}

/// Points for one cave-in: each buried enemy's base × how many it buried.
pub fn burial_points(buried: &[EnemyKind], t: &TunnelerTuning) -> u64 {
    let base: u64 = buried.iter().map(|&k| burial_base(k, t)).sum();
    base * buried.len() as u64
}

/// What one enemy of `kind` is worth before the crowd multiplier.
pub fn burial_base(kind: EnemyKind, t: &TunnelerTuning) -> u64 {
    let e = &t.enemies;
    match kind {
        EnemyKind::Creep => e.creep.score,
        EnemyKind::Seeper => e.seeper.score,
        EnemyKind::Auger => e.auger.score,
        EnemyKind::Sleeper => e.sleeper.score,
    }
}

/// How big the blast is for one enemy buried with `crowd` in all: sized by
/// what it paid (its base × the crowd), as the kit sizes any enemy's blast.
pub fn burial_blast(kind: EnemyKind, crowd: usize, t: &Tuning) -> BlastSize {
    BlastSize::for_score(burial_base(kind, &t.tunneler) * crowd as u64, &t.kit)
}

#[allow(clippy::too_many_arguments)]
fn tick_one(
    e: &mut Enemy,
    field: &mut Field,
    hero: IVec2,
    hero_moved: bool,
    speed: f32,
    dt: f32,
    t: &TunnelerTuning,
    events: &mut Vec<EnemyEvent>,
) {
    match &mut e.state {
        State::Asleep => {
            if STEPS.iter().any(|&s| field.is_open(e.cell + s)) {
                e.state = State::Waking {
                    left: t.enemies.sleeper.wake_seconds,
                };
                events.push(EnemyEvent::Woke(e.cell));
            }
            return;
        }
        State::Waking { left } | State::Stunned { left } => {
            *left -= dt;
            if *left > 0.0 {
                return;
            }
            e.state = State::Active;
        }
        State::DenWait { left } => {
            *left -= dt;
            if *left > 0.0 && !hero_moved {
                return;
            }
            e.state = State::Active;
        }
        State::Surfacing { left, to } => {
            *left -= dt;
            if *left > 0.0 {
                return;
            }
            let to = *to;
            e.state = State::Active;
            if to != e.cell {
                e.target = Some(to);
                e.progress = 0.0;
                e.facing = to - e.cell;
            }
        }
        State::Active => {}
    }
    walk(e, field, hero, speed, dt, t, events);
}

/// Moves an active enemy, choosing a new step at each tile centre.
fn walk(
    e: &mut Enemy,
    field: &mut Field,
    hero: IVec2,
    speed: f32,
    dt: f32,
    t: &TunnelerTuning,
    events: &mut Vec<EnemyEvent>,
) {
    let mut left = dt;
    // A few steps at most per tick; the bound guards a zero speed.
    for _ in 0..4 {
        if e.state != State::Active {
            return;
        }
        let Some(to) = e.target.or_else(|| begin_step(e, field, hero, t, events)) else {
            return;
        };
        if e.target.is_none() {
            // `begin_step` started a surfacing instead of a move.
            return;
        }
        // The way ahead closed (a cave-in): turn back to the tile it left.
        if !e.can_enter(field, to) {
            e.target = Some(e.cell);
            e.cell = to;
            e.progress = 1.0 - e.progress;
            e.facing = -e.facing;
            continue;
        }
        let per_second = e.speed_into(field, to, t) * speed / TILE;
        if per_second <= 0.0 {
            return;
        }
        let need = (1.0 - e.progress) / per_second;
        if left < need {
            e.progress += left * per_second;
            return;
        }
        left -= need;
        let from = e.cell;
        e.cell = to;
        e.target = None;
        e.progress = 0.0;
        arrived(e, field, from, t, events);
    }
}

/// An enemy reached the centre of a tile, having left `from`.
fn arrived(
    e: &mut Enemy,
    field: &mut Field,
    from: IVec2,
    t: &TunnelerTuning,
    events: &mut Vec<EnemyEvent>,
) {
    if e.kind == EnemyKind::Seeper {
        let every = t.enemies.seeper.puddle_every_tiles.max(1);
        if e.until_puddle <= 1 {
            e.until_puddle = every;
            field.add_puddle(from, t.enemies.seeper.puddle_seconds);
            events.push(EnemyEvent::Puddle(from));
        } else {
            e.until_puddle -= 1;
        }
    }
}

/// Chooses and starts the next step at a tile centre. Returns the tile it is
/// now moving into, or `None` if it stays (or begins to surface).
fn begin_step(
    e: &mut Enemy,
    field: &mut Field,
    hero: IVec2,
    t: &TunnelerTuning,
    events: &mut Vec<EnemyEvent>,
) -> Option<IVec2> {
    if e.kind == EnemyKind::Seeper && e.until_puddle == 0 {
        e.until_puddle = t.enemies.seeper.puddle_every_tiles.max(1);
    }
    let next = match e.kind {
        EnemyKind::Creep => creep_next(field, e.cell, hero),
        EnemyKind::Sleeper => {
            if field.creep_can_enter(e.cell) {
                creep_next(field, e.cell, hero)
            } else {
                dig_out_next(field, e.cell)
            }
        }
        EnemyKind::Seeper => seeper_next(e, field, hero, t),
        EnemyKind::Auger => auger_next(field, e.cell, hero),
    }?;

    // Coming out of a seam into a tunnel: the bulge first, never near the Hero.
    let from_seam = field.tile(e.cell) == Tile::Seam;
    if from_seam && field.tile(next) != Tile::Seam {
        if manhattan(next, hero) <= SURFACE_GAP {
            return None;
        }
        e.state = State::Surfacing {
            left: t.seam.surface_seconds,
            to: next,
        };
        events.push(EnemyEvent::Bulge(next));
        return None;
    }

    e.digging = false;
    match e.kind {
        EnemyKind::Auger => {
            if field.tile(next) == Tile::Soil {
                e.digging = true;
                field.bore(next);
                events.push(EnemyEvent::Bored(next));
            }
            if field.knock_out(next, t.strut.rumble_seconds) {
                events.push(EnemyEvent::StrutKnocked(next));
            }
        }
        EnemyKind::Sleeper if !field.creep_can_enter(e.cell) => {
            // Digging itself out: its own tile and the next become tunnel.
            field.dig(e.cell);
            if !field.creep_can_enter(next) {
                e.digging = true;
                field.dig(next);
            }
        }
        _ => {}
    }
    e.facing = next - e.cell;
    e.target = Some(next);
    e.progress = 0.0;
    Some(next)
}

/// A Creep's step: the shortest way to the Hero through tunnels and seams.
/// With no way through, it heads for the tile it can reach that is nearest
/// the Hero, and waits there.
fn creep_next(field: &Field, from: IVec2, hero: IVec2) -> Option<IVec2> {
    if let Some(step) = field.creep_step(from, hero) {
        return Some(step);
    }
    let enter = |at: IVec2| field.creep_can_enter(at).then_some(1.0);
    let reach = flood(from, enter);
    let index = |at: IVec2| (at.y * COLS + at.x) as usize;
    let goal = Field::cells()
        .filter(|&at| reach[index(at)].is_some())
        .min_by_key(|&at| (manhattan(at, hero), reach[index(at)], at.y, at.x))?;
    cheapest_path(from, |at| at == goal, enter).and_then(|p| p.first().copied())
}

/// Steps from `from` to every cell it can reach, where `enter` says which
/// cells can be entered.
fn flood(from: IVec2, enter: impl Fn(IVec2) -> Option<f32>) -> Vec<Option<u32>> {
    let index = |at: IVec2| (at.y * COLS + at.x) as usize;
    let mut dist = vec![None; (COLS * ROWS) as usize];
    if !Field::in_bounds(from) {
        return dist;
    }
    let mut queue = std::collections::VecDeque::from([from]);
    dist[index(from)] = Some(0);
    while let Some(at) = queue.pop_front() {
        let d = dist[index(at)].unwrap_or(0);
        for s in STEPS {
            let next = at + s;
            if Field::in_bounds(next) && enter(next).is_some() && dist[index(next)].is_none() {
                dist[index(next)] = Some(d + 1);
                queue.push_back(next);
            }
        }
    }
    dist
}

/// A woken Sleeper's way out: toward the nearest tunnel, through anything but
/// bedrock, cores and Power-ups.
fn dig_out_next(field: &Field, from: IVec2) -> Option<IVec2> {
    cheapest_path(
        from,
        |at| at != from && field.creep_can_enter(at),
        |at| {
            matches!(
                field.tile(at),
                Tile::Tunnel | Tile::Shaft | Tile::Soil | Tile::Clay | Tile::Seam | Tile::Rubble
            )
            .then_some(1.0)
        },
    )
    .and_then(|p| p.first().copied())
}

/// An Auger's step: straight at the Hero along the axis with the bigger gap
/// (the other axis if that is blocked), boring soil. With both blocked it
/// takes the cheapest way through tunnels and soil.
fn auger_next(field: &Field, from: IVec2, hero: IVec2) -> Option<IVec2> {
    let gap = hero - from;
    if gap == IVec2::ZERO {
        return None;
    }
    let along_x = IVec2::new(gap.x.signum(), 0);
    let along_y = IVec2::new(0, gap.y.signum());
    let axes = if gap.x.abs() >= gap.y.abs() {
        [along_x, along_y]
    } else {
        [along_y, along_x]
    };
    let enter = |at: IVec2| walkable(field, at) || field.tile(at) == Tile::Soil;
    for step in axes {
        if step != IVec2::ZERO && enter(from + step) {
            return Some(from + step);
        }
    }
    cheapest_path(
        from,
        |at| at == hero,
        |at| {
            if walkable(field, at) {
                Some(1.0)
            } else {
                (field.tile(at) == Tile::Soil).then_some(2.5)
            }
        },
    )
    .and_then(|p| p.first().copied())
}

/// Tiles from `hero` to every tunnel tile, walking tunnels only.
fn tunnel_distances(field: &Field, hero: IVec2) -> Vec<Option<u32>> {
    flood(hero, |at| walkable(field, at).then_some(1.0))
}

/// A Seeper's step: wander the tunnels, a random open turn at junctions,
/// never reversing unless stuck. With the Hero within `shy_tiles` along the
/// tunnels it turns away instead: the step that takes it furthest from him.
fn seeper_next(e: &mut Enemy, field: &Field, hero: IVec2, t: &TunnelerTuning) -> Option<IVec2> {
    let from = e.cell;
    let options: Vec<IVec2> = STEPS
        .iter()
        .map(|&s| from + s)
        .filter(|&at| walkable(field, at))
        .collect();
    if options.is_empty() {
        return None;
    }
    let dist = tunnel_distances(field, hero);
    let index = |at: IVec2| (at.y * COLS + at.x) as usize;
    let near = dist[index(from)].is_some_and(|d| d <= t.enemies.seeper.shy_tiles);
    if near {
        // Unreachable tiles count as furthest of all.
        let far = |at: &IVec2| dist[index(*at)].unwrap_or(u32::MAX);
        let best = options.iter().map(far).max()?;
        let ties: Vec<IVec2> = options.into_iter().filter(|a| far(a) == best).collect();
        let pick = (e.random() % ties.len() as u64) as usize;
        return Some(ties[pick]);
    }
    let back = from - e.facing;
    let forward: Vec<IVec2> = options.iter().copied().filter(|&a| a != back).collect();
    let pool = if forward.is_empty() { options } else { forward };
    let pick = (e.random() % pool.len() as u64) as usize;
    Some(pool[pick])
}
