//! The Reeler, the snatcher (`docs/cabinets/3-arena.md`, "Enemies"): it
//! goes for the nearest Stray no other Reeler is after, hooks it, and drags
//! it to its nearest Breach. With no Strays left to take it walks at the
//! Hero like a Lurcher. The hooking, dragging and the drop into the Breach
//! are the sim's (`sim.rs`), since they change the Strays.

use bevy::math::Vec2;

use super::{Enemy, Flow, heading};
use crate::cabinets::arena::grid::{Kind, Layout, cell_of};
use crate::cabinets::arena::strays::Stray;

/// Close enough to a Breach's mouth to drop into it with its Stray.
pub const INTO_BREACH: f32 = 4.0;

/// Gives every Reeler without a Stray the nearest free one no other Reeler
/// is after (one Reeler a Stray), and drops targets that were saved or
/// taken.
pub fn choose_targets(enemies: &mut [Enemy], strays: &[Stray]) {
    let free = |id: u32| strays.iter().any(|s| s.id == id && s.is_free());
    let mut claimed: Vec<u32> = Vec::new();
    for e in enemies.iter_mut().filter(|e| e.kind == Kind::Reeler) {
        if e.hooked.is_some() {
            e.target = None;
            continue;
        }
        e.target = e.target.filter(|&id| free(id) && !claimed.contains(&id));
        if let Some(id) = e.target {
            claimed.push(id);
        }
    }
    for e in enemies.iter_mut().filter(|e| e.kind == Kind::Reeler) {
        if e.hooked.is_some() || e.target.is_some() {
            continue;
        }
        let pos = e.pos;
        e.target = strays
            .iter()
            .filter(|s| s.is_free() && !claimed.contains(&s.id))
            .min_by(|a, b| a.pos.distance(pos).total_cmp(&b.pos.distance(pos)))
            .map(|s| s.id);
        if let Some(id) = e.target {
            claimed.push(id);
        }
    }
}

/// The mouth of the Breach nearest `from` by path.
pub fn nearest_mouth(layout: &Layout, flow: &mut Flow, index: usize, from: Vec2) -> Option<Vec2> {
    let cell = cell_of(from);
    let at = (cell.y * crate::cabinets::arena::grid::COLS + cell.x) as usize;
    layout
        .breaches
        .iter()
        .map(|b| {
            (
                flow.toward(layout, index, b.mouth).get(at).copied(),
                b.mouth,
            )
        })
        .filter_map(|(d, m)| d.filter(|&d| d != u32::MAX).map(|d| (d, m)))
        .min_by_key(|&(d, _)| d)
        .map(|(_, m)| m)
}

/// The way a Reeler wants to go this step: to its Breach with a Stray in
/// tow, to the Stray it's after, or at the Hero.
pub fn wish(
    layout: &Layout,
    flow: &mut Flow,
    index: usize,
    reeler: &Enemy,
    strays: &[Stray],
    hero: Vec2,
) -> Vec2 {
    let half = reeler.kind.hitbox() / 2.0;
    let goal = if reeler.hooked.is_some() {
        nearest_mouth(layout, flow, index, reeler.pos)
    } else {
        reeler
            .target
            .and_then(|id| strays.iter().find(|s| s.id == id))
            .map(|s| s.pos)
    }
    .unwrap_or(hero);
    let dist = flow.toward(layout, index, goal);
    heading(layout, dist, reeler.pos, goal, half)
}

#[cfg(test)]
mod tests {
    use super::super::super::grid::tests::{ONE_SURGE, arena};
    use super::super::super::tuning::ArenaTuning;
    use super::*;

    fn reeler(id: u32, at: Vec2) -> Enemy {
        let mut e = Enemy::new(id, Kind::Reeler, at, at, &ArenaTuning::default());
        e.emerge = 0.0;
        e
    }

    #[test]
    fn each_reeler_goes_for_the_nearest_stray_nobody_else_is_after() {
        let strays = vec![
            Stray::new(0, Vec2::new(-100.0, 0.0)),
            Stray::new(1, Vec2::new(100.0, 0.0)),
        ];
        let mut enemies = vec![
            reeler(1, Vec2::new(-90.0, 50.0)),
            reeler(2, Vec2::new(-80.0, 50.0)),
            reeler(3, Vec2::new(0.0, 50.0)),
        ];
        choose_targets(&mut enemies, &strays);
        assert_eq!(enemies[0].target, Some(0));
        assert_eq!(enemies[1].target, Some(1), "Stray 0 is taken");
        assert_eq!(enemies[2].target, None, "no Stray left");
    }

    #[test]
    fn a_saved_stray_sends_its_reeler_to_the_next() {
        let mut strays = vec![
            Stray::new(0, Vec2::new(-100.0, 0.0)),
            Stray::new(1, Vec2::new(100.0, 0.0)),
        ];
        let mut enemies = vec![reeler(1, Vec2::new(-90.0, 50.0))];
        choose_targets(&mut enemies, &strays);
        assert_eq!(enemies[0].target, Some(0));
        strays[0].state = crate::cabinets::arena::strays::StrayState::Running { scored: true };
        choose_targets(&mut enemies, &strays);
        assert_eq!(enemies[0].target, Some(1));
    }

    #[test]
    fn a_reeler_with_a_stray_heads_for_the_nearest_breach() {
        let a = arena(&[], ONE_SURGE);
        let mut flow = Flow::default();
        let mut e = reeler(1, Vec2::new(0.0, 0.0));
        e.hooked = Some(0);
        let way = wish(&a, &mut flow, 0, &e, &[], Vec2::new(0.0, -90.0));
        assert!(way.y > 0.9, "up to the top Breach: {way}");
        assert_eq!(
            nearest_mouth(&a, &mut flow, 0, e.pos),
            Some(Vec2::new(0.0, 90.0))
        );
    }
}
