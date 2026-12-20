//! The Static's machines as plain data (`docs/cabinets/3-arena.md`,
//! "Enemies"): what every enemy has, each kind's numbers, and the rules
//! they all keep (steering by shortest path, keeping apart, never faster
//! than their speed). Each kind's own rule lives in its own file; slice A
//! has the Lurcher, slice C2 the Skitter, Spitter, Plodder and Tether, and
//! slice C1 the Reeler.

use std::collections::HashMap;

use bevy::math::{IVec2, Vec2};

#[cfg(test)]
use super::grid::TILE;
use super::grid::{Kind, Layout, cell_center, cell_of};
use super::tuning::ArenaTuning;

pub mod lurcher;
pub mod plodder;
pub mod reeler;
pub mod skitter;
pub mod spitter;
pub mod tether;

impl Kind {
    /// Base speed in pixels per second, before the Stage's factor.
    pub fn speed(self, t: &ArenaTuning) -> f32 {
        match self {
            Kind::Lurcher => t.lurcher.speed,
            Kind::Skitter => t.skitter.speed,
            Kind::Spitter => t.spitter.speed,
            Kind::Plodder => t.plodder.speed,
            Kind::Tether => 0.0,
            Kind::Reeler => t.reeler.speed,
        }
    }

    pub fn hp(self, t: &ArenaTuning) -> u32 {
        match self {
            Kind::Lurcher => t.lurcher.hp,
            Kind::Skitter => t.skitter.hp,
            Kind::Spitter => t.spitter.hp,
            Kind::Plodder => t.plodder.hp,
            Kind::Tether => t.tether.hp,
            Kind::Reeler => t.reeler.hp,
        }
    }

    pub fn score(self, t: &ArenaTuning) -> u64 {
        match self {
            Kind::Lurcher => t.lurcher.score,
            Kind::Skitter => t.skitter.score,
            Kind::Spitter => t.spitter.score,
            Kind::Plodder => t.plodder.score,
            Kind::Tether => t.tether.score,
            Kind::Reeler => t.reeler.score,
        }
    }

    /// The sprite's size in pixels (the doc's Art table).
    pub fn size(self) -> Vec2 {
        match self {
            Kind::Lurcher | Kind::Tether => Vec2::new(12.0, 12.0),
            Kind::Skitter => Vec2::new(10.0, 10.0),
            Kind::Spitter => Vec2::new(14.0, 14.0),
            Kind::Plodder => Vec2::new(20.0, 20.0),
            Kind::Reeler => Vec2::new(14.0, 12.0),
        }
    }

    /// A big one: its kill freezes and shakes (the doc's Juice table).
    pub fn big(self) -> bool {
        matches!(self, Kind::Plodder | Kind::Tether)
    }

    /// What a dart or the Hero has to touch: a third smaller each way than
    /// the sprite.
    pub fn hitbox(self) -> Vec2 {
        self.size() * (2.0 / 3.0)
    }
}

/// What an enemy of a kind with a rule of its own is in the middle of.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum Mind {
    /// Nothing to remember (the Lurcher).
    #[default]
    Plain,
    Skitter(skitter::Skitter),
    Spitter(spitter::Spitter),
    /// A pylon, by its index in the arena's `t` tiles.
    Tether(usize),
}

impl Mind {
    fn of(kind: Kind) -> Self {
        match kind {
            Kind::Skitter => Mind::Skitter(skitter::Skitter::default()),
            Kind::Spitter => Mind::Spitter(spitter::Spitter::default()),
            Kind::Tether => Mind::Tether(0),
            Kind::Lurcher | Kind::Plodder | Kind::Reeler => Mind::Plain,
        }
    }
}

/// The Stage's seeded random stream (xorshift), so a Stage plays the same
/// way for the same inputs, and the Stage checks are repeatable.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Rng(u32);

impl Rng {
    /// A stream seeded from `text` (the Stage's arena names).
    pub fn seeded(text: &str) -> Self {
        // FNV-1a, never zero (xorshift sticks at zero).
        let hash = text.bytes().fold(0x811c_9dc5_u32, |h, b| {
            (h ^ b as u32).wrapping_mul(0x0100_0193)
        });
        Self(hash.max(1))
    }

    /// The next number, from 0 up to 1.
    pub fn next(&mut self) -> f32 {
        let mut x = self.0;
        x ^= x << 13;
        x ^= x >> 17;
        x ^= x << 5;
        self.0 = x;
        (x >> 8) as f32 / (1u32 << 24) as f32
    }

    /// The next number from -1 up to 1.
    pub fn signed(&mut self) -> f32 {
        self.next() * 2.0 - 1.0
    }
}

/// One enemy in the arena.
#[derive(Clone, Debug, PartialEq)]
pub struct Enemy {
    /// Unique within the Stage, for the view.
    pub id: u32,
    pub kind: Kind,
    pub pos: Vec2,
    pub hp: u32,
    /// The Breach it came out of, and goes back to while the Hero respawns.
    pub breach: usize,
    /// The surge it belongs to.
    pub surge: usize,
    /// Seconds left climbing out of its Breach: it can't be hit or hurt
    /// the Hero meanwhile.
    pub emerge: f32,
    /// Where it climbs out from and to.
    pub from: Vec2,
    pub to: Vec2,
    /// The way it's heading, for its sprite.
    pub facing: Vec2,
    /// Seconds it shows white after a hit.
    pub flash: f32,
    /// Seconds since it came out, for its walk frames.
    pub age: f32,
    /// Its own rule's state.
    pub mind: Mind,
    /// It drops a capsule when it dies (the Stage file's carrier).
    pub carrier: bool,
    /// A Reeler's Stray: the one it's going for, and the one it has hooked
    /// (by the Stray's id).
    pub target: Option<u32>,
    pub hooked: Option<u32>,
}

impl Enemy {
    pub fn new(id: u32, kind: Kind, from: Vec2, to: Vec2, t: &ArenaTuning) -> Self {
        Self {
            id,
            kind,
            pos: from,
            hp: kind.hp(t),
            breach: 0,
            surge: 0,
            emerge: t.breach.emerge_seconds,
            from,
            to,
            facing: (to - from).try_normalize().unwrap_or(Vec2::NEG_Y),
            flash: 0.0,
            age: 0.0,
            mind: Mind::of(kind),
            carrier: false,
            target: None,
            hooked: None,
        }
    }

    /// Its speed now, before the Stage's factor: a Reeler dragging a Stray
    /// is slower.
    pub fn speed(&self, t: &ArenaTuning) -> f32 {
        if self.hooked.is_some() {
            t.reeler.drag_speed
        } else {
            self.kind.speed(t)
        }
    }

    /// Standing dazed (a Skitter just split from a Plodder): it can be shot
    /// but can't hurt the Hero yet.
    pub fn dazed(&self) -> bool {
        matches!(self.mind, Mind::Skitter(s) if s.dazed)
    }

    /// It can hurt the Hero by touch: out of its Breach and not dazed.
    pub fn harmful(&self) -> bool {
        self.is_out() && !self.dazed()
    }

    /// Out of its Breach: it can be hit and can hurt the Hero.
    pub fn is_out(&self) -> bool {
        self.emerge <= 0.0
    }

    /// Whether its hitbox overlaps a box at `at` of half size `half`.
    pub fn touches(&self, at: Vec2, half: Vec2) -> bool {
        let reach = self.kind.hitbox() / 2.0 + half;
        let d = (self.pos - at).abs();
        d.x < reach.x && d.y < reach.y
    }
}

/// Shortest-path distances to the cells targets stand in (the Hero, the
/// Strays, the Breaches, the pad), kept for the arena until it changes.
#[derive(Clone, Debug, Default)]
pub struct Flow {
    index: Option<usize>,
    dist: HashMap<IVec2, Vec<u32>>,
}

/// More goals than this and the cache starts again (Strays wander, so the
/// cells they've stood in pile up).
const MAX_GOALS: usize = 64;

impl Flow {
    /// The distances to `target` in arena `index`.
    pub fn toward(&mut self, layout: &Layout, index: usize, target: Vec2) -> &[u32] {
        if self.index != Some(index) || self.dist.len() > MAX_GOALS {
            self.dist.clear();
            self.index = Some(index);
        }
        let goal = cell_of(target);
        self.dist
            .entry(goal)
            .or_insert_with(|| layout.distances_to(goal))
    }
}

/// The way to head from `from` to reach `target`: straight at it when a
/// box of half size `half` can go straight there, otherwise toward the next
/// cell of the shortest path, so nothing gets stuck on a pillar.
pub fn heading(layout: &Layout, dist: &[u32], from: Vec2, target: Vec2, half: Vec2) -> Vec2 {
    let straight = (target - from).try_normalize().unwrap_or(Vec2::ZERO);
    if layout.clear_line(from, target, half) {
        return straight;
    }
    match layout.next_step(dist, cell_of(from)) {
        Some(next) => (cell_center(next) - from)
            .try_normalize()
            .unwrap_or(straight),
        None => straight,
    }
}

/// Each enemy's push away from the others closer than `spacing`, as a
/// fraction of its speed (0 to about 1 each).
pub fn spacing_pushes(enemies: &[Enemy], spacing: f32) -> Vec<Vec2> {
    enemies
        .iter()
        .map(|e| {
            enemies
                .iter()
                .filter(|o| o.id != e.id)
                .map(|o| {
                    let d = e.pos - o.pos;
                    let length = d.length();
                    if length >= spacing {
                        return Vec2::ZERO;
                    }
                    // Two on the same spot split by their ids.
                    let away = d.try_normalize().unwrap_or_else(|| {
                        let a = (e.id as f32 - o.id as f32) * 1.3;
                        Vec2::new(a.cos(), a.sin())
                    });
                    away * (spacing - length) / spacing
                })
                .sum()
        })
        .collect()
}

/// How far to each side, pixels, a stuck enemy looks for a way through.
const UNSTICK_REACH: u32 = 8;

/// Moves an enemy's box by `delta`, sliding along walls; if that gets it
/// almost nowhere (a big enemy at a narrow gap, its box clipping the corner
/// above or below), it steps sideways instead when that frees the way, so
/// nothing sticks at a gap it fits through. The step is never longer than
/// `delta`.
pub fn step_round(layout: &Layout, pos: Vec2, half: Vec2, delta: Vec2) -> Vec2 {
    let moved = layout.slide(pos, half, delta);
    let want = delta.length();
    if want <= 0.0 || moved.distance(pos) >= want * 0.3 {
        return moved;
    }
    // The nearer side, within a few pixels, where a step forward is free.
    let way = delta / want;
    let side = way.perp();
    let mut best: Option<(u32, Vec2)> = None;
    for s in [side, -side] {
        for k in 1..=UNSTICK_REACH {
            let p = pos + s * k as f32;
            if layout.box_blocked(p, half) {
                break;
            }
            if !layout.box_blocked(p + way, half) {
                if best.is_none_or(|(b, _)| k < b) {
                    best = Some((k, s));
                }
                break;
            }
        }
    }
    best.map_or(moved, |(_, s)| layout.slide(pos, half, s * want))
}

/// A velocity no faster than `speed`, from the way an enemy wants to go
/// (a unit vector) and its spacing push (#269: no enemy is ever faster
/// than its speed, pushes included).
pub fn capped(wish: Vec2, push: Vec2, speed: f32) -> Vec2 {
    (wish + push).clamp_length_max(1.0) * speed
}

#[cfg(test)]
mod tests {
    use super::super::grid::tests::{ONE_SURGE, arena};
    use super::*;

    #[test]
    fn every_enemy_and_every_shot_is_slower_than_the_hero() {
        // #269's hard rule: every base speed times the top Stage factor,
        // and every enemy shot, is below the Hero's speed.
        let t = ArenaTuning::default();
        let top = t.stage.speed_factors.iter().copied().fold(0.0, f32::max);
        let hero = t.hero.speed;
        let speeds = [
            ("lurcher", t.lurcher.speed),
            ("skitter", t.skitter.speed),
            ("reeler", t.reeler.speed),
            ("reeler dragging", t.reeler.drag_speed),
            ("spitter", t.spitter.speed),
            ("plodder", t.plodder.speed),
            ("stray running", t.stray.run_speed),
        ];
        for (name, speed) in speeds {
            assert!(speed * top < hero, "{name}: {speed} × {top} ≥ {hero}");
        }
        assert!(t.spitter.shot_speed < hero, "the Spitter's glob");
        // And the shipped file keeps it.
        let shipped = crate::tuning::Tuning::parse(include_str!("../../../../assets/tuning.ron"))
            .unwrap()
            .arena;
        let top = shipped
            .stage
            .speed_factors
            .iter()
            .copied()
            .fold(0.0, f32::max);
        for speed in [
            shipped.lurcher.speed,
            shipped.skitter.speed,
            shipped.reeler.speed,
            shipped.reeler.drag_speed,
            shipped.spitter.speed,
            shipped.plodder.speed,
            shipped.spitter.shot_speed,
        ] {
            assert!(speed * top < shipped.hero.speed, "{speed}");
        }
    }

    #[test]
    fn hitboxes_are_a_third_smaller_than_the_sprite() {
        assert_eq!(Kind::Lurcher.hitbox(), Vec2::splat(8.0));
        assert!((Kind::Plodder.hitbox() - Vec2::splat(40.0 / 3.0)).length() < 1e-4);
    }

    #[test]
    fn the_random_stream_is_seeded_and_in_range() {
        let mut a = Rng::seeded("WRECK FLOOR");
        let mut b = Rng::seeded("WRECK FLOOR");
        let mut c = Rng::seeded("SORTING PIT");
        let xs: Vec<f32> = (0..100).map(|_| a.next()).collect();
        assert!(xs.iter().all(|x| (0.0..1.0).contains(x)));
        assert_eq!(xs, (0..100).map(|_| b.next()).collect::<Vec<_>>());
        assert_ne!(xs[..4], (0..4).map(|_| c.next()).collect::<Vec<_>>()[..]);
        assert!(xs.iter().any(|&x| x < 0.2) && xs.iter().any(|&x| x > 0.8));
    }

    #[test]
    fn a_push_never_makes_an_enemy_faster_than_its_speed() {
        let v = capped(Vec2::X, Vec2::new(0.9, 0.1), 30.0);
        assert!(v.length() <= 30.0 + 1e-4);
        let v = capped(Vec2::X, -Vec2::X * 0.5, 30.0);
        assert!((v.length() - 15.0).abs() < 1e-4, "a push can slow it");
    }

    #[test]
    fn enemies_on_top_of_each_other_are_pushed_apart() {
        let t = ArenaTuning::default();
        let mut a = Enemy::new(1, Kind::Lurcher, Vec2::ZERO, Vec2::ZERO, &t);
        let mut b = a.clone();
        b.id = 2;
        a.pos = Vec2::new(-2.0, 0.0);
        b.pos = Vec2::new(2.0, 0.0);
        let far = Enemy {
            id: 3,
            pos: Vec2::new(50.0, 0.0),
            ..a.clone()
        };
        let pushes = spacing_pushes(&[a.clone(), b.clone(), far], 10.0);
        assert!(pushes[0].x < 0.0 && pushes[1].x > 0.0);
        assert_eq!(pushes[2], Vec2::ZERO);
        b.pos = a.pos;
        let pushes = spacing_pushes(&[a, b], 10.0);
        assert!(pushes[0].length() > 0.5, "the same spot still splits");
    }

    #[test]
    fn heading_goes_straight_in_the_open_and_round_cover() {
        let a = arena(&["", "", "", "", "", "     ooo"], ONE_SURGE);
        let mut flow = Flow::default();
        let half = Vec2::splat(4.0);
        let target = cell_center(IVec2::new(7, 8));
        let dist = flow.toward(&a, 0, target).to_vec();
        let open = cell_center(IVec2::new(2, 8));
        assert_eq!(heading(&a, &dist, open, target, half), Vec2::X);
        // Straight above the cover: the path goes round it, not into it.
        let above = cell_center(IVec2::new(7, 3));
        let way = heading(&a, &dist, above, target, half);
        assert!(way.x.abs() > 0.5, "steps off to the side: {way}");
    }

    #[test]
    fn a_big_enemy_steps_sideways_into_a_gap_it_clips() {
        // A wall down column 10 with a 2-tile gap at rows 7 and 8.
        let mut rows = vec![String::new(); 16];
        for (y, row) in rows.iter_mut().enumerate() {
            let line: String = (0..10)
                .map(|x| {
                    if x == 9 && !(6..=7).contains(&y) {
                        'o'
                    } else {
                        ' '
                    }
                })
                .collect();
            *row = line;
        }
        let rows: Vec<&str> = rows.iter().map(String::as_str).collect();
        let a = arena(&rows, ONE_SURGE);
        let half = Kind::Plodder.hitbox() / 2.0;
        // Against the wall, level with the gap's top tile's centre.
        let wall_left = super::super::grid::LEFT + 10.0 * TILE;
        let at = Vec2::new(wall_left - half.x - 0.01, cell_center(IVec2::new(9, 7)).y);
        let slid = a.slide(at, half, Vec2::new(0.5, 0.0));
        assert!(slid.distance(at) < 0.05, "stuck by sliding alone: {slid}");
        let mut p = at;
        for _ in 0..60 {
            p = step_round(&a, p, half, Vec2::new(0.5, 0.0));
        }
        assert!(p.x > wall_left + TILE, "through the gap: {p}");
    }
}

#[cfg(test)]
mod sim_tests;
