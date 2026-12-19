//! Drawing the rescue and the Blowout (`docs/cabinets/3-arena.md`,
//! "Screen", "Strays" and "The Blowout"), with placeholder boxes until the
//! art swap: the Strays and the "!" over them (Sprout, Ice when a Reeler is
//! after them), the Blowout's Ember ring and the Hero's Foam flash, and the
//! strip's Stray counter and Blowout meter. (The Hero and the enemies use
//! slice F's sprites already; these parts swap to theirs in a follow-up.)
//!
//! Every part is its own entity, positioned each frame (see the enemies'
//! eyes in `view.rs`).

use bevy::prelude::*;

use super::CABINET;
use super::play::{Arena, Happened};
use super::sim::Event;
use super::strays::StrayState;
use super::view::HeroBody;
use crate::flow::Screen;
use crate::font::{Align, PixelText, text_at};
use crate::sprites::palette::{ACCENT, BRIGHT, DANGER, PALETTES, SHADE, WARM};
use crate::tuning::Tuning;

const STRAY_Z: f32 = 3.5;
/// The Hero's sprite sheet (as `view.rs` draws it).
const HERO_SPRITE: &str = "c3_hero_top";
const RING_Z: f32 = 6.0;
/// The strip's centre line (as `view.rs`).
const STRIP_Y: f32 = -114.0;
/// The Stray counter's icon and digits in the strip.
const STRAY_ICON_X: f32 = 40.0;
const STRAY_COUNT_X: f32 = 46.0;
/// The Blowout meter: its left edge and size in the strip.
const METER_X: f32 = 118.0;
const METER: Vec2 = Vec2::new(32.0, 4.0);
/// Dots drawn round the Blowout's ring.
const RING_DOTS: usize = 24;
/// Seconds the ring fades after it has grown.
const RING_FADE: f32 = 0.15;
/// The "!" bobs this far, this many times a second.
const BANG_BOB: f32 = 1.0;
const BANG_HZ: f32 = 2.0;

fn color(role: u8) -> Color {
    PALETTES[CABINET].color(role)
}

/// What part of a Stray an entity draws.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Part {
    Body,
    Head,
    Bang,
}

/// A part of the Stray with this id.
#[derive(Component)]
pub struct StrayPart {
    id: u32,
    part: Part,
}

/// One dot of a Blowout's ring.
#[derive(Component)]
pub struct RingDot {
    at: Vec2,
    angle: f32,
    age: f32,
}

#[derive(Component)]
pub struct StrayIcon;

#[derive(Component)]
pub struct StrayCount;

#[derive(Component)]
pub struct MeterFill;

/// The timers this file's juice runs on.
#[derive(Resource, Default)]
pub struct RescueJuice {
    /// Seconds left of the meter's Foam flash.
    meter_flash: f32,
    /// Seconds left of the Hero's Foam flash, and whether its sprite is
    /// the Foam silhouette now.
    hero_flash: f32,
    hero_flashing: bool,
    /// Seconds since the Stage began, for bobbing.
    elapsed: f32,
    /// The arena the Strays were drawn for.
    drawn: Option<usize>,
}

/// The strip's Stray counter and Blowout meter.
pub fn spawn_strip(commands: &mut Commands) {
    let screen = DespawnOnExit(Screen::Playing);
    commands.spawn((
        StrayIcon,
        Sprite::from_color(color(ACCENT), Vec2::new(4.0, 4.0)),
        Transform::from_xyz(STRAY_ICON_X, STRIP_Y - 1.0, 10.0),
        screen.clone(),
    ));
    commands.spawn((
        StrayIcon,
        Sprite::from_color(color(BRIGHT), Vec2::new(4.0, 2.0)),
        Transform::from_xyz(STRAY_ICON_X, STRIP_Y + 2.0, 10.0),
        screen.clone(),
    ));
    commands.spawn((
        StrayIcon,
        StrayCount,
        text_at(
            PixelText::new("", color(BRIGHT)).aligned(Align::Left),
            STRAY_COUNT_X,
            STRIP_Y,
            1,
        ),
        screen.clone(),
    ));
    commands.spawn((
        Sprite::from_color(color(SHADE), METER),
        Transform::from_xyz(METER_X + METER.x / 2.0, STRIP_Y, 10.0),
        screen.clone(),
    ));
    commands.spawn((
        MeterFill,
        Sprite::from_color(color(WARM), METER),
        Transform::from_xyz(METER_X + METER.x / 2.0, STRIP_Y, 10.1),
        screen,
    ));
}

/// Reads the sim's events: the ring, the Hero's flash, the meter's flash.
pub(super) fn take_events(
    mut commands: Commands,
    time: Res<Time>,
    tuning: Res<Tuning>,
    mut juice: ResMut<RescueJuice>,
    mut happened: MessageReader<Happened>,
) {
    let t = &tuning.arena.juice;
    let dt = time.delta_secs();
    juice.elapsed += dt;
    juice.meter_flash = (juice.meter_flash - dt).max(0.0);
    juice.hero_flash = (juice.hero_flash - dt).max(0.0);
    for Happened(event) in happened.read() {
        match event {
            Event::Blowout { at } => {
                juice.hero_flash = t.blowout_flash_seconds;
                for k in 0..RING_DOTS {
                    commands.spawn((
                        RingDot {
                            at: *at,
                            angle: k as f32 / RING_DOTS as f32 * std::f32::consts::TAU,
                            age: 0.0,
                        },
                        Sprite::from_color(color(WARM), Vec2::splat(3.0)),
                        Transform::from_translation(at.extend(RING_Z)),
                        DespawnOnExit(Screen::Playing),
                    ));
                }
            }
            Event::BlowoutReady => juice.meter_flash = t.meter_flash_seconds,
            _ => {}
        }
    }
}

/// The ring grows to the Blowout's radius in its time, then fades.
pub(super) fn draw_ring(
    mut commands: Commands,
    time: Res<Time>,
    tuning: Res<Tuning>,
    mut dots: Query<(Entity, &mut RingDot, &mut Transform, &mut Sprite)>,
) {
    let b = &tuning.arena.blowout;
    let grow = b.grow_seconds.max(1e-3);
    for (e, mut dot, mut t, mut s) in &mut dots {
        dot.age += time.delta_secs();
        if dot.age > grow + RING_FADE {
            commands.entity(e).despawn();
            continue;
        }
        let r = b.radius * (dot.age / grow).min(1.0);
        let at = dot.at + Vec2::from_angle(dot.angle) * r;
        t.translation.x = at.x.round();
        t.translation.y = at.y.round();
        let fade = 1.0 - ((dot.age - grow).max(0.0) / RING_FADE);
        s.color = color(WARM).with_alpha(fade);
    }
}

/// The Strays: a Sprout body with a Foam face, and the "!" bobbing over a
/// free one, Ice while a Reeler is after it or has it. Saved ones run with
/// no "!"; ones in the cage or lost are gone.
pub(super) fn draw_strays(
    mut commands: Commands,
    arena: Res<Arena>,
    mut juice: ResMut<RescueJuice>,
    mut parts: Query<(
        Entity,
        &StrayPart,
        &mut Transform,
        &mut Visibility,
        Option<&mut PixelText>,
    )>,
) {
    let sim = &arena.0;
    if juice.drawn != Some(sim.index) {
        juice.drawn = Some(sim.index);
        for (e, ..) in &parts {
            commands.entity(e).despawn();
        }
        for s in &sim.strays {
            let screen = DespawnOnExit(Screen::Playing);
            let at = s.pos.extend(STRAY_Z);
            commands.spawn((
                StrayPart {
                    id: s.id,
                    part: Part::Body,
                },
                Sprite::from_color(color(ACCENT), Vec2::new(6.0, 7.0)),
                Transform::from_translation(at),
                screen.clone(),
            ));
            commands.spawn((
                StrayPart {
                    id: s.id,
                    part: Part::Head,
                },
                Sprite::from_color(color(BRIGHT), Vec2::new(4.0, 3.0)),
                Transform::from_translation(at),
                screen.clone(),
            ));
            commands.spawn((
                StrayPart {
                    id: s.id,
                    part: Part::Bang,
                },
                text_at(PixelText::new("!", color(ACCENT)), at.x, at.y, 1),
                screen,
            ));
        }
        return;
    }
    let bob = (juice.elapsed * BANG_HZ * std::f32::consts::TAU).sin() * BANG_BOB;
    for (_, part, mut t, mut vis, text) in &mut parts {
        let Some(s) = sim.strays.iter().find(|s| s.id == part.id) else {
            continue;
        };
        let on_floor = !matches!(s.state, StrayState::Aboard | StrayState::Lost);
        let (offset, show) = match part.part {
            Part::Body => (Vec2::new(0.0, -1.5), on_floor),
            Part::Head => (Vec2::new(0.0, 3.5), on_floor),
            Part::Bang => (
                Vec2::new(0.0, 11.0 + bob),
                matches!(s.state, StrayState::Wandering | StrayState::Hooked(_)),
            ),
        };
        let at = (s.pos + offset).round();
        t.translation.x = at.x;
        t.translation.y = at.y;
        t.translation.z = if part.part == Part::Bang {
            10.0
        } else {
            STRAY_Z
        };
        vis.set_if_neq(if show {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        });
        if let Some(mut text) = text {
            let chased = matches!(s.state, StrayState::Hooked(_))
                || sim.enemies.iter().any(|e| e.target == Some(s.id));
            let c = color(if chased { DANGER } else { ACCENT });
            if text.color != c {
                text.color = c;
            }
        }
    }
}

/// The strip's Stray counter ("2/3", saved of the wave's total; hidden in
/// an arena with no Strays) and the Blowout meter, filling Ember and
/// flashing Foam as it fills; and the Hero's Foam flash at a Blowout.
#[allow(clippy::type_complexity)]
pub(super) fn draw_strip(
    arena: Res<Arena>,
    sprites: Res<crate::sprites::Sprites>,
    mut juice: ResMut<RescueJuice>,
    mut icons: Query<&mut Visibility, With<StrayIcon>>,
    mut count: Single<&mut PixelText, With<StrayCount>>,
    mut fill: Single<(&mut Sprite, &mut Transform), (With<MeterFill>, Without<HeroBody>)>,
    mut hero: Query<&mut Sprite, (With<HeroBody>, Without<MeterFill>)>,
) {
    let sim = &arena.0;
    let total = sim.strays.len();
    for mut v in &mut icons {
        v.set_if_neq(if total > 0 {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        });
    }
    let text = format!("{}/{}", sim.saved, total);
    if count.text != text {
        count.text = text;
    }
    let (sprite, t) = &mut *fill;
    let width = (METER.x * sim.blowout.meter).round().max(0.0);
    sprite.custom_size = Some(Vec2::new(width, METER.y));
    t.translation.x = METER_X + width / 2.0;
    sprite.color = color(if juice.meter_flash > 0.0 {
        BRIGHT
    } else {
        WARM
    });
    // The Hero's flash: its Foam silhouette, on the frame it shows.
    let flashing = juice.hero_flash > 0.0;
    if flashing != juice.hero_flashing {
        juice.hero_flashing = flashing;
        for mut s in &mut hero {
            let frame = s.texture_atlas.as_ref().map_or(0, |a| a.index);
            *s = if flashing {
                sprites.shadow(HERO_SPRITE, frame, color(BRIGHT))
            } else {
                sprites.frame(HERO_SPRITE, CABINET, frame)
            };
        }
    }
}
