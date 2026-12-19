//! The Plodder, the tank (`docs/cabinets/3-arena.md`, "Enemies"): it walks
//! at the Hero like a Lurcher, slower, takes six hits, and when it dies it
//! bursts into two Skitters that stand dazed before they dart.

use bevy::math::Vec2;

use super::skitter::Skitter;
use super::{Enemy, Mind, heading};
use crate::cabinets::arena::grid::{Kind, Layout};
use crate::cabinets::arena::tuning::ArenaTuning;

/// How far apart the split's two Skitters land, either side of where the
/// Plodder died, pixels.
const SPLIT_GAP: f32 = 5.0;

/// The way a Plodder wants to go this step: at the Hero.
pub fn wish(layout: &Layout, dist: &[u32], plodder: &Enemy, hero: Vec2) -> Vec2 {
    heading(layout, dist, plodder.pos, hero, plodder.kind.hitbox() / 2.0)
}

/// Whether its cracks show: 3 hits or fewer left.
pub fn cracked(plodder: &Enemy) -> bool {
    plodder.hp <= 3
}

/// The two dazed Skitters a dead Plodder bursts into, side by side across
/// the way it was heading (on its spot if a wall is in the way), from its
/// Breach and surge. `ids` are theirs.
pub fn split(layout: &Layout, plodder: &Enemy, ids: [u32; 2], t: &ArenaTuning) -> [Enemy; 2] {
    let across = plodder.facing.perp().try_normalize().unwrap_or(Vec2::X);
    let half = Kind::Skitter.hitbox() / 2.0;
    [1.0, -1.0].map(|side| {
        let mut at = plodder.pos + across * SPLIT_GAP * side;
        if layout.box_blocked(at, half) {
            at = plodder.pos;
        }
        let mut s = Enemy::new(ids[(side < 0.0) as usize], Kind::Skitter, at, at, t);
        s.emerge = 0.0;
        s.breach = plodder.breach;
        s.surge = plodder.surge;
        s.facing = plodder.facing;
        s.mind = Mind::Skitter(Skitter::dazed(t.plodder.split_daze_seconds));
        s
    })
}

#[cfg(test)]
mod tests {
    use super::super::super::grid::tests::{ONE_SURGE, arena};
    use super::*;

    #[test]
    fn it_splits_into_two_dazed_skitters_from_its_surge() {
        let t = ArenaTuning::default();
        let layout = arena(&[], ONE_SURGE);
        let mut p = Enemy::new(4, Kind::Plodder, Vec2::ZERO, Vec2::ZERO, &t);
        p.breach = 0;
        p.surge = 1;
        p.facing = Vec2::Y;
        let [a, b] = split(&layout, &p, [7, 8], &t);
        assert_eq!((a.id, b.id), (7, 8));
        for s in [&a, &b] {
            assert_eq!(s.kind, Kind::Skitter);
            assert_eq!(s.surge, 1);
            assert!(s.is_out() && s.dazed() && !s.harmful());
        }
        assert_eq!(a.pos, Vec2::new(-SPLIT_GAP, 0.0));
        assert_eq!(b.pos, Vec2::new(SPLIT_GAP, 0.0));
    }

    #[test]
    fn its_cracks_show_from_three_hits_left() {
        let t = ArenaTuning::default();
        let mut p = Enemy::new(0, Kind::Plodder, Vec2::ZERO, Vec2::ZERO, &t);
        assert_eq!(p.hp, 6);
        assert!(!cracked(&p));
        p.hp = 3;
        assert!(cracked(&p));
    }
}
