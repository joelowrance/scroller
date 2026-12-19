//! The Tether, the wire (`docs/cabinets/3-arena.md`, "Enemies"): pylons
//! that stand on `t` tiles from the start of the wave, in pairs. Every
//! cycle a pair's wire flickers (the warning), then is live; a live wire
//! costs the Hero a life on touch. Killing either pylon breaks the wire for
//! good. Pylons don't move or shoot.

use bevy::math::Vec2;

use super::{Enemy, Mind};
use crate::cabinets::arena::grid::{Kind, Layout, cell_center};
use crate::cabinets::arena::tuning::ArenaTuning;

/// Where every pair's wire is in its cycle (all pairs keep one clock).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WireState {
    Off,
    /// Flickering: live soon.
    Warning,
    Live,
}

/// The wires' state `clock` seconds into the wave: each cycle is off
/// first, then the warning, then live, so the first live wire always comes
/// after a full warning.
pub fn state_at(clock: f32, t: &ArenaTuning) -> WireState {
    let tt = &t.tether;
    let into = clock.rem_euclid(tt.cycle_seconds.max(1e-3));
    let off = tt.cycle_seconds - tt.warn_seconds - tt.live_seconds;
    if into < off {
        WireState::Off
    } else if into < off + tt.warn_seconds {
        WireState::Warning
    } else {
        WireState::Live
    }
}

/// A wire between two standing pylons.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Wire {
    pub from: Vec2,
    pub to: Vec2,
}

impl Wire {
    /// Whether a box at `at` of half size `half` touches a wire `width`
    /// thick.
    pub fn touches(&self, at: Vec2, half: Vec2, width: f32) -> bool {
        let along = self.to - self.from;
        let u = ((at - self.from).dot(along) / along.length_squared().max(1e-6)).clamp(0.0, 1.0);
        let d = (at - (self.from + along * u)).abs();
        let reach = half + Vec2::splat(width / 2.0);
        d.x < reach.x && d.y < reach.y
    }
}

/// The arena's pylons, standing from the start of the wave, with the ids
/// from `first_id` on.
pub fn stand(layout: &Layout, first_id: u32, t: &ArenaTuning) -> Vec<Enemy> {
    layout
        .tethers
        .iter()
        .enumerate()
        .map(|(i, &cell)| {
            let at = cell_center(cell);
            let mut e = Enemy::new(first_id + i as u32, Kind::Tether, at, at, t);
            e.emerge = 0.0;
            e.facing = Vec2::Y;
            // In no surge, so they never hold up the next one.
            e.surge = usize::MAX;
            e.mind = Mind::Tether(i);
            e
        })
        .collect()
}

/// The wires still strung: every pair whose pylons both stand.
pub fn wires(layout: &Layout, enemies: &[Enemy]) -> Vec<Wire> {
    let at = |index: usize| {
        enemies
            .iter()
            .find(|e| e.mind == Mind::Tether(index))
            .map(|e| e.pos)
    };
    layout
        .tether_pairs
        .iter()
        .filter_map(|&(a, b)| {
            Some(Wire {
                from: at(a)?,
                to: at(b)?,
            })
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::super::super::grid::tests::{ONE_SURGE, spec};
    use super::*;

    fn pylons() -> Layout {
        let mut s = spec(
            &["", "", "", "", "", " t         t", "", "", " t"],
            ONE_SURGE,
        );
        s.tethers = vec![(0, 1)];
        Layout::from_spec(&s).unwrap()
    }

    #[test]
    fn the_cycle_is_off_then_warning_then_live() {
        let t = ArenaTuning::default();
        // 3.0 s: 1.0 off, 0.8 warning, 1.2 live.
        assert_eq!(state_at(0.0, &t), WireState::Off);
        assert_eq!(state_at(0.99, &t), WireState::Off);
        assert_eq!(state_at(1.0, &t), WireState::Warning);
        assert_eq!(state_at(1.79, &t), WireState::Warning);
        assert_eq!(state_at(1.8, &t), WireState::Live);
        assert_eq!(state_at(2.99, &t), WireState::Live);
        assert_eq!(state_at(3.0, &t), WireState::Off);
        assert_eq!(state_at(4.5, &t), WireState::Warning);
    }

    #[test]
    fn pairs_wire_until_a_pylon_falls() {
        let t = ArenaTuning::default();
        let layout = pylons();
        let mut standing = stand(&layout, 10, &t);
        assert_eq!(standing.len(), 3);
        assert!(
            standing
                .iter()
                .all(|e| e.is_out() && e.kind == Kind::Tether)
        );
        let w = wires(&layout, &standing);
        assert_eq!(w.len(), 1, "only the listed pair");
        assert_eq!(w[0].from, cell_center(bevy::math::IVec2::new(2, 6)));
        assert_eq!(w[0].to, cell_center(bevy::math::IVec2::new(12, 6)));
        standing.remove(1);
        assert!(wires(&layout, &standing).is_empty(), "broken for good");
    }

    #[test]
    fn a_wire_touches_what_crosses_it() {
        let w = Wire {
            from: Vec2::new(-50.0, 0.0),
            to: Vec2::new(50.0, 0.0),
        };
        let hero = Vec2::splat(2.5);
        assert!(w.touches(Vec2::new(10.0, 3.0), hero, 2.0));
        assert!(!w.touches(Vec2::new(10.0, 4.0), hero, 2.0));
        assert!(
            !w.touches(Vec2::new(54.0, 0.0), hero, 2.0),
            "past the pylon"
        );
        let diagonal = Wire {
            from: Vec2::ZERO,
            to: Vec2::new(40.0, 40.0),
        };
        assert!(diagonal.touches(Vec2::new(20.0, 20.0), hero, 2.0));
        assert!(!diagonal.touches(Vec2::new(30.0, 10.0), hero, 2.0));
    }
}
