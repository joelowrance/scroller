//! The Static's rules with no Bevy in them, so they can be tested alone.
//! Everything here works in cavern space (see `cavern.rs`).

use bevy::math::Vec2;

use super::super::cavern::{Cavern, TILE};
use super::super::tuning::{BloomTuning, DrifterTuning, SpitterTuning};

/// A Pulse Bloom's look at a moment of its cycle.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Pulse {
    /// Swollen by `pulse_grow` px.
    pub big: bool,
    /// In the warning flicker before it swells.
    pub flicker: bool,
}

/// A Pulse Bloom swells every `pulse_seconds` and shrinks back after the
/// same time, flickering for `pulse_warn_seconds` before each swell
/// (doc, The Static: "swell by 6 px every 2.5 s, flickering 0.5 s first").
pub fn pulse(clock: f32, t: &BloomTuning) -> Pulse {
    let period = t.pulse_seconds.max(0.1);
    let at = clock.rem_euclid(2.0 * period);
    let big = at >= period;
    Pulse {
        big,
        flicker: !big && at >= period - t.pulse_warn_seconds,
    }
}

/// The side of a square hitbox for a Bloom of this look.
pub fn bloom_size(big: bool, base: f32, t: &BloomTuning) -> f32 {
    if big { base + t.pulse_grow } else { base }
}

/// A Drifter's radius against rock.
pub const DRIFTER_RADIUS: f32 = 4.0;

/// Moves a Drifter one step: once the Wren has come within `wake_range` it
/// is awake for good and floats toward it at `speed`, but never into rock
/// (it slides along a wall, or stops in a corner). Returns the new position
/// and whether it is awake.
pub fn drifter_step(
    pos: Vec2,
    awake: bool,
    wren: Vec2,
    dt: f32,
    cavern: &Cavern,
    t: &DrifterTuning,
) -> (Vec2, bool) {
    let to = wren - pos;
    let awake = awake || to.length() <= t.wake_range;
    if !awake || to.length() < 1.0 {
        return (pos, awake);
    }
    let step = to.normalize() * t.speed * dt;
    let free = |p: Vec2| cavern.touch(p, DRIFTER_RADIUS).is_none();
    for candidate in [
        pos + step,
        pos + Vec2::new(step.x, 0.0),
        pos + Vec2::new(0.0, step.y),
    ] {
        if candidate != pos && free(candidate) {
            return (candidate, true);
        }
    }
    (pos, true)
}

/// Whether the straight line from `from` to `to` crosses only air (vents
/// count as air). Sampled every half tile.
pub fn line_of_sight(cavern: &Cavern, from: Vec2, to: Vec2) -> bool {
    let steps = (from.distance(to) / (TILE / 2.0)).ceil().max(1.0) as usize;
    (1..steps).all(|i| {
        let p = from.lerp(to, i as f32 / steps as f32);
        !cavern.tile_at(p).solid()
    })
}

/// What a Spitter is doing.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum SpitterState {
    /// Waiting: `wait` seconds until it may glow again.
    Idle { wait: f32 },
    /// Glowing, `left` seconds before it spits.
    Glow { left: f32 },
}

/// What a Spitter did this step.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SpitterEvent {
    None,
    /// It saw the Wren and began to glow.
    Glowed,
    /// It spat a bolt.
    Spat,
}

/// Runs a Spitter one step. When it can see the Wren and has waited long
/// enough, it glows for `glow_seconds`, then spits; one spit every
/// `interval_seconds` at most. A glow that has started always ends in a
/// spit, at wherever the Wren is then.
pub fn spitter_step(
    state: SpitterState,
    sees: bool,
    dt: f32,
    t: &SpitterTuning,
) -> (SpitterState, SpitterEvent) {
    match state {
        SpitterState::Idle { wait } => {
            let wait = (wait - dt).max(0.0);
            if wait <= 0.0 && sees {
                (
                    SpitterState::Glow {
                        left: t.glow_seconds,
                    },
                    SpitterEvent::Glowed,
                )
            } else {
                (SpitterState::Idle { wait }, SpitterEvent::None)
            }
        }
        SpitterState::Glow { left } => {
            let left = left - dt;
            if left <= 0.0 {
                let wait = (t.interval_seconds - t.glow_seconds).max(0.0);
                (SpitterState::Idle { wait }, SpitterEvent::Spat)
            } else {
                (SpitterState::Glow { left }, SpitterEvent::None)
            }
        }
    }
}

/// A Spitter's bolt speed in this Stage (0 is the Flue, 1 the Sink).
pub fn bolt_speed(stage: usize, t: &SpitterTuning) -> f32 {
    if stage == 0 {
        t.bolt_speed.0
    } else {
        t.bolt_speed.1
    }
}

/// The air tiles a Veil's sheet covers: from the tile next to its core,
/// along `dir` (a unit step in tiles: right is `(1, 0)`, up is `(0, -1)`),
/// until the next solid tile. Returned as tile (column, row) pairs.
pub fn veil_span(cavern: &Cavern, core: (i32, i32), dir: (i32, i32)) -> Vec<(i32, i32)> {
    let mut tiles = Vec::new();
    let (mut c, mut r) = (core.0 + dir.0, core.1 + dir.1);
    // A passage is at most a screen wide; stop there whatever the file says.
    while !cavern.tile(c, r).solid() && tiles.len() < 40 {
        tiles.push((c, r));
        c += dir.0;
        r += dir.1;
    }
    tiles
}

/// A direction named in a Stage file: `"up"`, `"down"`, `"left"` or
/// `"right"`, as a unit vector in cavern space (y up).
pub fn named_dir(name: &str) -> Option<Vec2> {
    Some(match name {
        "up" => Vec2::Y,
        "down" => Vec2::NEG_Y,
        "left" => Vec2::NEG_X,
        "right" => Vec2::X,
        _ => return None,
    })
}
