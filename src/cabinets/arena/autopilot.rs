//! A stand-in autopilot for `?autopilot`, the demo and the tests, until
//! slice E's (`docs/cabinets/3-arena.md`, "Attract Mode demo and
//! Practice"). It goes for the nearest free Stray, or holds the floor a
//! little above the cage pad; backs away from any enemy that gets close;
//! fires at the nearest enemy it can see (through the aim, as a right stick
//! would); sets the Blowout off when crowded; and walks onto the pad once
//! the wave is clear.

use bevy::math::Vec2;

use super::enemies::heading;
use super::grid::cell_of;
use super::sim::{Input, Phase, Sim};
use super::tuning::ArenaTuning;

/// Where it stands while the wave runs: this far above the pad.
const POST_ABOVE_PAD: f32 = 40.0;
/// Enemies closer than this make it back off.
const TOO_CLOSE: f32 = 44.0;
/// Close enough to its post to stand still.
const AT_POST: f32 = 3.0;
/// Sets the Blowout off with this many enemies inside its radius, or one
/// this close.
const CROWD: usize = 3;
const POINT_BLANK: f32 = 18.0;

pub fn input(sim: &Sim, t: &ArenaTuning) -> Input {
    let layout = sim.layout();
    let hero = sim.hero.pos;
    let pad = layout.pad_center();
    let dart = Vec2::new(t.dart.hitbox.0, t.dart.hitbox.1) / 2.0;
    let target = sim
        .enemies
        .iter()
        .filter(|e| e.is_out() && layout.clear_line(hero, e.pos, dart))
        .min_by(|a, b| a.pos.distance(hero).total_cmp(&b.pos.distance(hero)));
    let aim = target.map(|e| super::sim::Aim::Stick(e.pos - hero));
    let stray = sim
        .strays
        .iter()
        .filter(|s| s.is_free())
        .min_by(|a, b| a.pos.distance(hero).total_cmp(&b.pos.distance(hero)));
    let goal = match (sim.phase, stray) {
        (Phase::Play, Some(s)) => s.pos,
        (Phase::Play, None) => pad + Vec2::Y * POST_ABOVE_PAD,
        _ => pad,
    };
    let out = || sim.enemies.iter().filter(|e| e.is_out());
    let crowd = out()
        .filter(|e| e.pos.distance(hero) <= t.blowout.radius)
        .count();
    let blowout = sim.blowout.is_full()
        && (crowd >= CROWD || out().any(|e| e.pos.distance(hero) < POINT_BLANK));
    let near = sim
        .enemies
        .iter()
        .filter(|e| e.is_out() && e.pos.distance(hero) < TOO_CLOSE)
        .min_by(|a, b| a.pos.distance(hero).total_cmp(&b.pos.distance(hero)));
    let stick = match near {
        Some(e) => (hero - e.pos).try_normalize().unwrap_or(Vec2::NEG_Y),
        None if hero.distance(goal) > AT_POST => {
            let body = Vec2::new(t.hero.body.0, t.hero.body.1) / 2.0;
            let dist = layout.distances_to(cell_of(goal));
            heading(layout, &dist, hero, goal, body)
        }
        None => Vec2::ZERO,
    };
    Input {
        stick,
        fire: false,
        blowout,
        aim,
    }
}
