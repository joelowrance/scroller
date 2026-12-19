//! The autopilot that plays the demo, `?autopilot` and `scripts/stages-web.sh`
//! (`docs/cabinets/retired/3-tunneler.md`, "Transitions, Practice, Demo and
//! Attract"): head for the nearest core by the cheapest route, then for the
//! Gate; spring a strut when an enemy is in its span and the Hero isn't.

use bevy::math::IVec2;

use super::enemies::{Enemies, stir};
use super::field::{EnemyKind, Field, Ground, TILE};
use super::hero::jolt_cells;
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

/// What the autopilot did in one Field: [`play_field`]'s result.
#[cfg_attr(not(test), allow(dead_code))]
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Played {
    /// Seconds from the entry to stepping into the Gate.
    pub seconds: f32,
    /// The kinds buried by each cave-in that buried anything.
    pub burials: Vec<Vec<EnemyKind>>,
}

/// Longest step of the enemies' clock while the Hero walks one tile.
const SIM_STEP: f32 = 1.0 / 60.0;

/// Plays a Field from the entry through the Gate at drill level 0, with its
/// enemies live and the Hero invincible, as `scripts/stages-web.sh` plays it:
/// the autopilot's route, Jolts and sprung struts, the enemies' brains, the
/// Stir and cave-ins. `None` if it got stuck or ran past `limit` seconds.
/// The Stage checks use it.
#[cfg_attr(not(test), allow(dead_code))]
pub fn play_field(field: &Field, t: &TunnelerTuning, limit: f32) -> Option<Played> {
    let mut field = field.clone();
    let mut enemies = Enemies::from_field(&field);
    let mut hero = field.entry;
    let mut facing = IVec2::Y;
    let mut played = Played::default();
    let mut cooldown = 0.0;
    let mut stirred = false;
    while played.seconds <= limit {
        // At a tile centre: Jolt an enemy ahead, or spring a strut.
        if cooldown <= 0.0 {
            let foes: Vec<IVec2> = enemies
                .list
                .iter()
                .filter(|e| !e.in_soil())
                .map(|e| e.tile())
                .collect();
            let cells = jolt_cells(&field, hero, facing, t.jolt.reach);
            let strut = strut_to_spring(&field, hero, facing, &foes, t);
            if cells.iter().any(|c| foes.contains(c)) || strut.is_some() {
                enemies.jolt(&cells, facing, &field, t);
                if let Some(at) = strut {
                    field.knock_out(at, t.strut.rumble_seconds);
                }
                cooldown = t.jolt.cooldown_seconds;
            }
        }
        let path = route(&field, hero)?;
        let &next = path.first()?;
        let ground = field.hero_ground(next)?;
        facing = next - hero;
        let mut left = TILE / t.hero.speed_into(ground, 0, t.power_up.drill_step);
        while left > 0.0 {
            let dt = left.min(SIM_STEP);
            left -= dt;
            played.seconds += dt;
            cooldown -= dt;
            if !stirred && stir::stirred(played.seconds, &t.field) {
                stirred = true;
                enemies.stir(t);
            }
            let speed = stir::speed_factor(played.seconds, &t.field);
            enemies.tick(&mut field, hero, true, speed, dt, t);
            for cave in field.tick(dt, t.strut.reach_tiles) {
                let buried = enemies.bury(&cave, &field);
                if !buried.is_empty() {
                    played.burials.push(buried);
                }
            }
        }
        // The Hero's next tile may have caved in or been bored meanwhile;
        // digging it is the same either way.
        if field.hero_ground(next).is_none() {
            continue;
        }
        let was_open = field.is_open(next);
        field.dig(next);
        if !was_open {
            enemies.dug(next, t);
        }
        hero = next;
        if hero == field.gate {
            return Some(played);
        }
    }
    None
}
