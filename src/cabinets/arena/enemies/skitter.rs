//! The Skitter, the flock (`docs/cabinets/3-arena.md`, "Enemies"): it moves
//! in dashes toward the Hero with a pause between, and each dash's heading
//! is turned by up to the wobble either way from the Stage's seeded random
//! stream, so a flock spreads and comes in from a fan of angles.

use bevy::math::Vec2;

use super::{Enemy, Mind, Rng, heading};
use crate::cabinets::arena::grid::Layout;
use crate::cabinets::arena::tuning::ArenaTuning;

/// Where a Skitter is in its dash and pause.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Skitter {
    /// Dashing (otherwise paused).
    pub dashing: bool,
    /// Seconds left of the dash or the pause. A new Skitter starts at 0, so
    /// it dashes as soon as it's out.
    pub left: f32,
    /// This dash's heading, unit length.
    pub heading: Vec2,
    /// Standing dazed after a Plodder's split: harmless until its first
    /// dash.
    pub dazed: bool,
}

impl Skitter {
    /// A Skitter just split from a Plodder: it stands dazed for `seconds`.
    pub fn dazed(seconds: f32) -> Self {
        Self {
            dashing: false,
            left: seconds,
            heading: Vec2::ZERO,
            dazed: true,
        }
    }
}

/// The way a Skitter wants to go this step (zero while it pauses), after
/// `h` seconds.
pub fn wish(
    layout: &Layout,
    dist: &[u32],
    skitter: &mut Enemy,
    hero: Vec2,
    rng: &mut Rng,
    h: f32,
    t: &ArenaTuning,
) -> Vec2 {
    let pos = skitter.pos;
    let half = skitter.kind.hitbox() / 2.0;
    let Mind::Skitter(s) = &mut skitter.mind else {
        return Vec2::ZERO;
    };
    s.left -= h;
    if s.left <= 0.0 {
        if s.dashing {
            s.dashing = false;
            s.left += t.skitter.pause_seconds;
        } else {
            let toward = heading(layout, dist, pos, hero, half);
            let turn = (rng.signed() * t.skitter.wobble_degrees).to_radians();
            s.heading = Vec2::from_angle(turn).rotate(toward);
            s.dashing = true;
            s.dazed = false;
            s.left += t.skitter.dash_seconds;
        }
        s.left = s.left.max(0.0);
    }
    if s.dashing { s.heading } else { Vec2::ZERO }
}

#[cfg(test)]
mod tests {
    use super::super::super::grid::Kind;
    use super::super::super::grid::tests::{ONE_SURGE, arena};
    use super::*;

    fn run(layout: &Layout, e: &mut Enemy, hero: Vec2, rng: &mut Rng, seconds: f32) -> Vec<Vec2> {
        let t = ArenaTuning::default();
        let dist = layout.distances_to(crate::cabinets::arena::grid::cell_of(hero));
        let h = 1.0 / 120.0;
        (0..(seconds / h).round() as usize)
            .map(|_| wish(layout, &dist, e, hero, rng, h, &t))
            .collect()
    }

    #[test]
    fn it_dashes_then_pauses() {
        let t = ArenaTuning::default();
        let layout = arena(&[], ONE_SURGE);
        let mut e = Enemy::new(0, Kind::Skitter, Vec2::ZERO, Vec2::ZERO, &t);
        let mut rng = Rng::seeded("test");
        let wishes = run(&layout, &mut e, Vec2::new(0.0, -80.0), &mut rng, 1.5);
        let moving = |w: &[Vec2]| w.iter().filter(|v| **v != Vec2::ZERO).count() as f32 / 120.0;
        // 0.5 s dash, 0.25 s pause, twice.
        assert!((moving(&wishes[..60]) - 0.5).abs() < 0.02);
        assert_eq!(moving(&wishes[61..89]), 0.0, "the pause");
        assert!((moving(&wishes) - 1.0).abs() < 0.03);
        // Each dash keeps one heading, roughly at the Hero.
        assert!(wishes[1..59].iter().all(|w| *w == wishes[0]));
        let wobble = t.skitter.wobble_degrees.to_radians().cos();
        assert!(wishes[0].dot(Vec2::NEG_Y) >= wobble - 1e-4, "{}", wishes[0]);
    }

    #[test]
    fn a_flock_fans_out() {
        let t = ArenaTuning::default();
        let layout = arena(&[], ONE_SURGE);
        let mut rng = Rng::seeded("flock");
        let headings: Vec<Vec2> = (0..6)
            .map(|i| {
                let mut e = Enemy::new(i, Kind::Skitter, Vec2::ZERO, Vec2::ZERO, &t);
                run(&layout, &mut e, Vec2::new(0.0, -80.0), &mut rng, 0.1)[0]
            })
            .collect();
        let spread = headings
            .iter()
            .map(|h| h.x)
            .fold((f32::MAX, f32::MIN), |(lo, hi), x| (lo.min(x), hi.max(x)));
        assert!(spread.1 - spread.0 > 0.3, "{headings:?}");
    }

    #[test]
    fn a_dazed_skitter_stands_then_dashes() {
        let t = ArenaTuning::default();
        let layout = arena(&[], ONE_SURGE);
        let mut e = Enemy::new(0, Kind::Skitter, Vec2::ZERO, Vec2::ZERO, &t);
        e.mind = Mind::Skitter(Skitter::dazed(t.plodder.split_daze_seconds));
        e.emerge = 0.0;
        assert!(e.dazed() && !e.harmful());
        let mut rng = Rng::seeded("daze");
        let wishes = run(&layout, &mut e, Vec2::new(0.0, -80.0), &mut rng, 0.6);
        assert!(wishes[..59].iter().all(|w| *w == Vec2::ZERO));
        assert_ne!(*wishes.last().unwrap(), Vec2::ZERO);
        assert!(!e.dazed() && e.harmful());
    }
}
