//! The Spitter, the gunner (`docs/cabinets/3-arena.md`, "Enemies"): it
//! walks to keep inside its range band from the Hero, and with a clear
//! line from inside the band it stops, swells (the warning), and spits one
//! slow glob at where the Hero is then. Then it reloads.

use bevy::math::Vec2;

use super::{Enemy, Mind, heading};
use crate::cabinets::arena::grid::Layout;
use crate::cabinets::arena::tuning::ArenaTuning;

/// The glob's sprite (the doc's Art table); its hitbox is a third smaller.
pub const GLOB_SIZE: f32 = 6.0;

pub fn glob_half() -> Vec2 {
    Vec2::splat(GLOB_SIZE * 2.0 / 3.0 / 2.0)
}

/// A Spitter's reload and swell.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Spitter {
    /// Seconds until it can swell again.
    pub reload: f32,
    /// Seconds left of the swell, while it swells.
    pub swell: Option<f32>,
}

/// What a Spitter does this step, besides moving.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Act {
    /// It starts to swell.
    Swell,
    /// It spits a glob this way (unit length).
    Spit(Vec2),
}

/// The way a Spitter wants to go this step, and what it does, after `h`
/// seconds. `globs` is how many of its globs are in the air.
pub fn think(
    layout: &Layout,
    dist: &[u32],
    spitter: &mut Enemy,
    hero: Vec2,
    globs: usize,
    h: f32,
    t: &ArenaTuning,
) -> (Vec2, Option<Act>) {
    let pos = spitter.pos;
    let half = spitter.kind.hitbox() / 2.0;
    let Mind::Spitter(s) = &mut spitter.mind else {
        return (Vec2::ZERO, None);
    };
    let st = &t.spitter;
    s.reload = (s.reload - h).max(0.0);
    if let Some(left) = s.swell {
        let left = left - h;
        if left > 0.0 {
            s.swell = Some(left);
            return (Vec2::ZERO, None);
        }
        s.swell = None;
        s.reload = st.reload_seconds;
        let way = (hero - pos).try_normalize().unwrap_or(Vec2::NEG_Y);
        return (Vec2::ZERO, Some(Act::Spit(way)));
    }
    let d = pos.distance(hero);
    let line = layout.clear_line(pos, hero, glob_half());
    let (near, far) = st.range;
    if line && d >= near && d <= far {
        if s.reload <= 0.0 && globs < st.max_shots as usize {
            s.swell = Some(st.warn_seconds);
            return (Vec2::ZERO, Some(Act::Swell));
        }
        return (Vec2::ZERO, None);
    }
    if line && d < near {
        // Too close: back straight off (sliding round walls).
        return ((pos - hero).try_normalize().unwrap_or(Vec2::ZERO), None);
    }
    // Too far, or no line: walk its path toward the Hero until it has one.
    (heading(layout, dist, pos, hero, half), None)
}

#[cfg(test)]
mod tests {
    use super::super::super::grid::tests::{ONE_SURGE, arena};
    use super::super::super::grid::{Kind, cell_of};
    use super::*;

    fn spitter(at: Vec2) -> Enemy {
        let t = ArenaTuning::default();
        let mut e = Enemy::new(0, Kind::Spitter, at, at, &t);
        e.emerge = 0.0;
        e
    }

    fn step(
        layout: &Layout,
        e: &mut Enemy,
        hero: Vec2,
        globs: usize,
        h: f32,
    ) -> (Vec2, Option<Act>) {
        let dist = layout.distances_to(cell_of(hero));
        think(layout, &dist, e, hero, globs, h, &ArenaTuning::default())
    }

    #[test]
    fn it_closes_in_backs_off_and_stands_in_its_band() {
        let layout = arena(&[], ONE_SURGE);
        let hero = Vec2::new(0.0, -60.0);
        let mut far = spitter(Vec2::new(0.0, 84.0));
        assert!(
            step(&layout, &mut far, hero, 0, 0.01).0.y < -0.9,
            "144 px: closes in"
        );
        let mut near = spitter(Vec2::new(0.0, 0.0));
        assert!(
            step(&layout, &mut near, hero, 0, 0.01).0.y > 0.9,
            "60 px: backs off"
        );
        let mut band = spitter(Vec2::new(0.0, 60.0));
        let (way, act) = step(&layout, &mut band, hero, 0, 0.01);
        assert_eq!((way, act), (Vec2::ZERO, Some(Act::Swell)), "120 px: swells");
    }

    #[test]
    fn it_swells_then_spits_at_the_hero_then_reloads() {
        let t = ArenaTuning::default();
        let layout = arena(&[], ONE_SURGE);
        let mut e = spitter(Vec2::new(0.0, 60.0));
        let hero = Vec2::new(0.0, -60.0);
        assert_eq!(step(&layout, &mut e, hero, 0, 0.01).1, Some(Act::Swell));
        // The Hero steps aside during the swell: the glob goes where it is
        // when it spits.
        let moved = Vec2::new(60.0, -60.0);
        let h = 0.01;
        let mut spat = None;
        let mut swell = 0.0;
        while spat.is_none() {
            let (way, act) = step(&layout, &mut e, moved, 0, h);
            assert_eq!(way, Vec2::ZERO, "stands still while it swells");
            swell += h;
            spat = act;
            assert!(swell < 1.0);
        }
        assert!((swell - t.spitter.warn_seconds).abs() < 0.02);
        let Some(Act::Spit(way)) = spat else { panic!() };
        assert!((way - (moved - e.pos).normalize()).length() < 1e-4);
        // Reloading: no swell for 2 s.
        let mut again = 0.0;
        while step(&layout, &mut e, moved, 1, h).1.is_none() {
            again += h;
            assert!(again < 3.0);
        }
        assert!((again - t.spitter.reload_seconds).abs() < 0.03);
    }

    #[test]
    fn it_holds_fire_with_two_globs_out_or_no_line() {
        let layout = arena(
            &["", "", "", "", "", "", "", "", "", "", "", "     ooo"],
            ONE_SURGE,
        );
        let mut e = spitter(Vec2::new(0.0, 60.0));
        let hero = Vec2::new(0.0, -60.0);
        let t = ArenaTuning::default();
        assert_eq!(
            step(&layout, &mut e, hero, t.spitter.max_shots as usize, 0.01).1,
            None
        );
        // Cover between them: it walks its path instead.
        let cover = crate::cabinets::arena::grid::cell_center(bevy::math::IVec2::new(7, 12));
        let mut behind = spitter(cover + Vec2::new(0.0, 100.0));
        let (way, act) = step(&layout, &mut behind, cover + Vec2::new(0.0, -24.0), 0, 0.01);
        assert_eq!(act, None);
        assert_ne!(way, Vec2::ZERO);
    }
}
