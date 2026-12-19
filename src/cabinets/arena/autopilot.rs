//! A stand-in autopilot for `?autopilot`, the demo and the tests, until
//! slice E's (`docs/cabinets/3-arena.md`, "Attract Mode demo and
//! Practice"). It holds the floor a little above the cage pad, backs away
//! from any enemy that gets close, fires at the nearest enemy it can see
//! (through the aim, as a right stick would), and walks onto the pad once
//! the wave is clear.

use bevy::math::Vec2;

use super::sim::{Input, Phase, Sim};
use super::tuning::ArenaTuning;

/// Where it stands while the wave runs: this far above the pad.
const POST_ABOVE_PAD: f32 = 40.0;
/// Enemies closer than this make it back off.
const TOO_CLOSE: f32 = 44.0;
/// Close enough to its post to stand still.
const AT_POST: f32 = 3.0;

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
    let goal = match sim.phase {
        Phase::Play => pad + Vec2::Y * POST_ABOVE_PAD,
        _ => pad,
    };
    let near = sim
        .enemies
        .iter()
        .filter(|e| e.is_out() && e.pos.distance(hero) < TOO_CLOSE)
        .min_by(|a, b| a.pos.distance(hero).total_cmp(&b.pos.distance(hero)));
    let stick = match near {
        Some(e) => (hero - e.pos).try_normalize().unwrap_or(Vec2::NEG_Y),
        None if hero.distance(goal) > AT_POST => (goal - hero).normalize(),
        None => Vec2::ZERO,
    };
    Input {
        stick,
        fire: false,
        blowout: false,
        aim,
    }
}
