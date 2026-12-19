//! Drawing the arena's Power-ups (`docs/cabinets/3-arena.md`, "Power-ups"):
//! the kit's capsules on the floor, blinking before they go; carriers
//! flashing Sprout; the Ward's Foam ring round the Hero; and the maxed
//! capsule's medal points rising where it was taken.

use bevy::prelude::*;

use super::CABINET;
use super::play::{Arena, Happened};
use super::sim::Event;
use super::view::EnemyView;
use crate::flow::Screen;
use crate::font::{PixelText, text_at};
use crate::kit::Hero;
use crate::kit::capsule::capsule_visual;
use crate::sprites::Sprites;
use crate::sprites::palette::{ACCENT, BRIGHT, PALETTES};
use crate::tuning::Tuning;

const CAPSULE_Z: f32 = 3.5;
const MEDAL_Z: f32 = 9.0;
/// The capsule's glint steps this often.
const GLINT_SECONDS: f32 = 0.08;
/// Carriers flash Sprout this many times a second.
const CARRIER_HZ: f32 = 4.0;
/// The Ward's ring: this many Foam dots, this far out, turning this many
/// times a second.
const WARD_DOTS: usize = 8;
const WARD_RADIUS: f32 = 9.0;
const WARD_TURNS: f32 = 0.5;
/// The medal's points rise this far over the pop-up time.
const MEDAL_RISE: f32 = 8.0;

fn color(role: u8) -> Color {
    PALETTES[CABINET].color(role)
}

/// A capsule on the floor, by its id in the sim.
#[derive(Component)]
pub struct CapsuleView(pub u32);

/// One dot of the Ward's ring.
#[derive(Component)]
pub struct WardDot(usize);

/// The medal's points: seconds left, and where it started.
#[derive(Component)]
pub struct MedalPopUp {
    left: f32,
    from: Vec2,
}

/// Capsules appear where they drop, blink for their last seconds, and go
/// when taken or timed out.
pub(super) fn draw_capsules(
    mut commands: Commands,
    sprites: Res<Sprites>,
    tuning: Res<Tuning>,
    arena: Res<Arena>,
    mut views: Query<(Entity, &CapsuleView, &mut Visibility)>,
) {
    let capsules = &arena.0.capsules;
    let blink = tuning.arena.capsule.blink_seconds;
    for (e, view, mut vis) in &mut views {
        match capsules.iter().find(|c| c.id == view.0) {
            Some(c) => {
                vis.set_if_neq(if c.shown(blink) {
                    Visibility::Inherited
                } else {
                    Visibility::Hidden
                });
            }
            None => commands.entity(e).despawn(),
        }
    }
    for c in capsules {
        if views.iter().any(|(_, v, _)| v.0 == c.id) {
            continue;
        }
        let at = c.pos.round();
        commands.spawn((
            CapsuleView(c.id),
            capsule_visual(&sprites, CABINET, c.letter, GLINT_SECONDS),
            Transform::from_xyz(at.x, at.y, CAPSULE_Z),
            Visibility::Inherited,
            DespawnOnExit(Screen::Playing),
        ));
    }
}

/// A carrier flashes Sprout, so the player knows which one to hunt.
pub(super) fn draw_carriers(
    time: Res<Time>,
    arena: Res<Arena>,
    mut views: Query<(&EnemyView, &mut Sprite)>,
) {
    let on = ((time.elapsed_secs() * CARRIER_HZ * 2.0) as u32).is_multiple_of(2);
    for (view, mut sprite) in &mut views {
        let carrier = arena.0.enemies.iter().any(|e| e.id == view.id && e.carrier);
        let want = if carrier && on {
            color(ACCENT)
        } else {
            Color::WHITE
        };
        if sprite.color != want {
            sprite.color = want;
        }
    }
}

/// The Ward: a ring of Foam dots turning round the Hero while it holds.
pub(super) fn draw_ward(
    mut commands: Commands,
    time: Res<Time>,
    arena: Res<Arena>,
    hero: Single<Entity, With<Hero>>,
    mut dots: Query<(&WardDot, &mut Transform, &mut Visibility)>,
) {
    if dots.is_empty() {
        for k in 0..WARD_DOTS {
            commands.entity(*hero).with_child((
                WardDot(k),
                Sprite::from_color(color(BRIGHT), Vec2::splat(2.0)),
                Transform::from_xyz(0.0, 0.0, 0.2),
                Visibility::Hidden,
            ));
        }
        return;
    }
    let sim = &arena.0;
    let on = sim.power.ward && sim.hero_shown();
    let turn = time.elapsed_secs() * WARD_TURNS * std::f32::consts::TAU;
    for (dot, mut t, mut vis) in &mut dots {
        vis.set_if_neq(if on {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        });
        let a = turn + dot.0 as f32 / WARD_DOTS as f32 * std::f32::consts::TAU;
        let at = (Vec2::from_angle(a) * WARD_RADIUS).round();
        t.translation.x = at.x;
        t.translation.y = at.y;
    }
}

/// A maxed capsule's medal points rise from where it was taken.
pub(super) fn medal_pop_ups(
    mut commands: Commands,
    time: Res<Time>,
    tuning: Res<Tuning>,
    mut happened: MessageReader<Happened>,
    mut pops: Query<(Entity, &mut MedalPopUp, &mut Transform)>,
) {
    let total = tuning.arena.juice.pop_up_seconds.max(1e-3);
    for Happened(event) in happened.read() {
        if let Event::CapsuleTaken { at, points, .. } = event
            && *points > 0
        {
            commands.spawn((
                MedalPopUp {
                    left: total,
                    from: *at,
                },
                text_at(
                    PixelText::new(points.to_string(), color(BRIGHT)),
                    at.x,
                    at.y,
                    1,
                ),
                DespawnOnExit(Screen::Playing),
            ));
        }
    }
    for (e, mut pop, mut t) in &mut pops {
        pop.left -= time.delta_secs();
        if pop.left <= 0.0 {
            commands.entity(e).despawn();
            continue;
        }
        let rise = (1.0 - pop.left / total) * MEDAL_RISE;
        t.translation = Vec3::new(pop.from.x.round(), (pop.from.y + rise).round(), MEDAL_Z);
    }
}
