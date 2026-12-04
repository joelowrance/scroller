//! The autopilot that plays the demo, `?autopilot` and `scripts/stages-web.sh`
//! (`docs/cabinets/3-tunneler.md`, "Transitions, Practice, Demo and
//! Attract"): head for the nearest core by the cheapest route, then for the
//! Gate; spring a strut when an enemy is in its span and the Hero isn't.

use bevy::math::IVec2;

use super::field::{Field, Ground, TILE};
use super::tuning::TunnelerTuning;

/// The autopilot's costs per tile: tunnel 1, rubble 1.5, soil and seam 2,
/// clay 4. These are for choosing a route, not for timing it.
pub fn route_cost(ground: Ground) -> f32 {
    match ground {
        Ground::Open => 1.0,
        Ground::Rubble => 1.5,
        Ground::Soil => 2.0,
        Ground::Clay => 4.0,
    }
}

/// The route from `hero` to the nearest core, or to the Gate once it's open.
pub fn route(field: &Field, hero: IVec2) -> Option<Vec<IVec2>> {
    if field.gate_open() {
        let gate = field.gate;
        field.hero_route(hero, |at| at == gate, route_cost)
    } else {
        field.hero_route(
            hero,
            |at| field.tile(at) == super::field::Tile::Core,
            route_cost,
        )
    }
}

/// Share of the rumble the Hero may spend walking out of the span.
const ESCAPE_SHARE: f32 = 0.75;

/// A strut to Jolt now, if one stands within the Jolt's reach ahead of the
/// Hero, an enemy is in its span, and the Hero is outside the span or can
/// walk back out of it in well under the rumble. The Jolt reaches 2 tiles
/// and a span 2 each side, so springing a strut along your own tunnel always
/// means stepping back out during the rumble.
pub fn strut_to_spring(
    field: &Field,
    hero: IVec2,
    facing: IVec2,
    enemies: &[IVec2],
    t: &TunnelerTuning,
) -> Option<IVec2> {
    // The arc starts at the Hero's front edge, half a tile from its centre.
    let cells_ahead = ((t.jolt.reach + TILE / 2.0) / TILE).floor() as i32;
    let mut at = hero;
    for _ in 0..cells_ahead {
        at += facing;
        if !field.is_open(at) {
            return None;
        }
        if let Some(strut) = field.strut_at(at).filter(|s| s.rumble.is_none()) {
            let span = field.span(strut, t.strut.reach_tiles);
            let catches = enemies.iter().any(|e| span.contains(e));
            return (catches && escape_tiles(field, hero, -facing, &span, t).is_some())
                .then_some(at);
        }
    }
    None
}

/// Tiles the Hero walks along `back` to leave `span` onto an open tile, if
/// that fits in the escape share of the rumble (0 if already outside).
pub fn escape_tiles(
    field: &Field,
    hero: IVec2,
    back: IVec2,
    span: &[IVec2],
    t: &TunnelerTuning,
) -> Option<u32> {
    let mut at = hero;
    let mut tiles = 0;
    while span.contains(&at) {
        at += back;
        tiles += 1;
        if !field.is_open(at) {
            return None;
        }
    }
    let seconds = tiles as f32 * TILE / t.hero.walk_speed;
    (seconds <= t.strut.rumble_seconds * ESCAPE_SHARE).then_some(tiles)
}

/// Plays a Field with no enemies, from the entry through the Gate, at drill
/// level 0. Returns the seconds it took, or `None` if it got stuck. The
/// Stage checks use it.
#[cfg_attr(not(test), allow(dead_code))]
pub fn clear_time(field: &Field, t: &TunnelerTuning) -> Option<f32> {
    let mut field = field.clone();
    let mut hero = field.entry;
    let mut seconds = 0.0;
    // Every cell is visited at most a few times on any sane layout.
    for _ in 0..4 * (super::field::COLS * super::field::ROWS) {
        let path = route(&field, hero)?;
        let &next = path.first()?;
        let ground = field.hero_ground(next)?;
        seconds += TILE / t.hero.speed_into(ground, 0, t.power_up.drill_step);
        field.dig(next);
        hero = next;
        if hero == field.gate {
            return Some(seconds);
        }
    }
    None
}
