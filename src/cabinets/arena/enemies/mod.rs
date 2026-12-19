//! The Static's machines as plain data (`docs/cabinets/3-arena.md`,
//! "Enemies"): what every enemy has, each kind's numbers, and the rules
//! they all keep (steering by shortest path, keeping apart, never faster
//! than their speed). Each kind's own rule lives in its own file; slice A
//! has the Lurcher, and slices C1 and C2 add the rest.

use bevy::math::{IVec2, Vec2};

use super::grid::{Kind, Layout, cell_center, cell_of};
use super::tuning::ArenaTuning;

pub mod lurcher;

impl Kind {
    /// Base speed in pixels per second, before the Stage's factor.
    pub fn speed(self, t: &ArenaTuning) -> f32 {
        match self {
            Kind::Lurcher => t.lurcher.speed,
        }
    }

    pub fn hp(self, t: &ArenaTuning) -> u32 {
        match self {
            Kind::Lurcher => t.lurcher.hp,
        }
    }

    pub fn score(self, t: &ArenaTuning) -> u64 {
        match self {
            Kind::Lurcher => t.lurcher.score,
        }
    }

    /// The sprite's size in pixels (the doc's Art table).
    pub fn size(self) -> Vec2 {
        match self {
            Kind::Lurcher => Vec2::new(12.0, 12.0),
        }
    }

    /// What a dart or the Hero has to touch: a third smaller each way than
    /// the sprite.
    pub fn hitbox(self) -> Vec2 {
        self.size() * (2.0 / 3.0)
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
        }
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

/// The shortest-path distances to the cell a target stands in, kept until
/// the target moves to another cell.
#[derive(Clone, Debug, Default)]
pub struct Flow {
    goal: Option<(usize, IVec2)>,
    dist: Vec<u32>,
}

impl Flow {
    /// The distances to `target` in arena `index`.
    pub fn toward(&mut self, layout: &Layout, index: usize, target: Vec2) -> &[u32] {
        let goal = (index, cell_of(target));
        if self.goal != Some(goal) {
            self.dist = layout.distances_to(goal.1);
            self.goal = Some(goal);
        }
        &self.dist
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
}
