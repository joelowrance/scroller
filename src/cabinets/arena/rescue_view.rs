//! Drawing the rescue and the Blowout (`docs/cabinets/3-arena.md`,
//! "Screen", "Strays", "The Blowout" and "Art"), with slice F's sprites:
//! the Strays (`c3_stray`: their look, standing, waving now and then,
//! running) and the "!" over them (`c3_bang`: Sprout, Ice when a Reeler is
//! after them), the Blowout's growing ring (`c3_blowout`) and the Hero's
//! Foam flash, and the strip's Stray counter (`c3_strip_stray`) and
//! Blowout meter.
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
use crate::sprites::Sprites;
use crate::sprites::palette::{BRIGHT, PALETTES, SHADE, WARM};
use crate::tuning::Tuning;

const STRAY_Z: f32 = 3.5;
const BANG_Z: f32 = 10.0;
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
/// `c3_blowout`'s frames: the ring growing out to its radius.
const RING_FRAMES: usize = 4;
/// Seconds the ring fades after it has grown.
const RING_FADE: f32 = 0.15;
/// The "!" sits this far over a Stray's middle, and bobs this far, this
/// many times a second. `c3_bang`'s frames: Sprout, then Ice.
const BANG_ABOVE: f32 = 10.0;
const BANG_BOB: f32 = 1.0;
const BANG_HZ: f32 = 2.0;
const BANG_CHASED: usize = 1;
/// `c3_stray`'s frames: four looks × (stand, wave, run).
const STRAY_POSES: usize = 3;
const STRAY_LOOKS: usize = 4;
const WAVE: usize = 1;
const RUN: usize = 2;
/// A wandering Stray waves for this long every this many seconds (each at
/// its own point in the cycle).
const WAVE_SECONDS: f32 = 0.5;
const WAVE_EVERY: f32 = 2.5;

fn color(role: u8) -> Color {
    PALETTES[CABINET].color(role)
}

fn shown(on: bool) -> Visibility {
    if on {
        Visibility::Inherited
    } else {
        Visibility::Hidden
    }
}

/// The Stray with this id, and where it was last frame (to face its way).
#[derive(Component)]
pub struct StrayView {
    id: u32,
    last_x: f32,
    left: bool,
}

/// The "!" over the Stray with this id.
#[derive(Component)]
pub struct StrayBang(u32);

/// A Blowout's ring, growing where it went off.
#[derive(Component)]
pub struct RingView {
    pub(super) age: f32,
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
    /// Seconds since the Stage began, for bobbing and waving.
    elapsed: f32,
    /// The arena the Strays were drawn for.
    drawn: Option<usize>,
}

/// The strip's Stray counter and Blowout meter.
pub fn spawn_strip(commands: &mut Commands, sprites: &Sprites) {
    let screen = DespawnOnExit(Screen::Playing);
    commands.spawn((
        StrayIcon,
        sprites.frame("c3_strip_stray", CABINET, 0),
        Transform::from_xyz(STRAY_ICON_X, STRIP_Y, 10.0),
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
    sprites: Res<Sprites>,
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
                commands.spawn((
                    RingView { age: 0.0 },
                    sprites.frame("c3_blowout", CABINET, 0),
                    Transform::from_translation(at.round().extend(RING_Z)),
                    DespawnOnExit(Screen::Playing),
                ));
            }
            Event::BlowoutReady => juice.meter_flash = t.meter_flash_seconds,
            _ => {}
        }
    }
}

/// The ring grows to the Blowout's radius over its four frames, then
/// fades.
pub(super) fn draw_ring(
    mut commands: Commands,
    time: Res<Time>,
    tuning: Res<Tuning>,
    mut rings: Query<(Entity, &mut RingView, &mut Sprite)>,
) {
    let grow = tuning.arena.blowout.grow_seconds.max(1e-3);
    for (e, mut ring, mut s) in &mut rings {
        ring.age += time.delta_secs();
        if ring.age > grow + RING_FADE {
            commands.entity(e).despawn();
            continue;
        }
        let frame = ((ring.age / grow * RING_FRAMES as f32) as usize).min(RING_FRAMES - 1);
        if let Some(atlas) = s.texture_atlas.as_mut()
            && atlas.index != frame
        {
            atlas.index = frame;
        }
        let fade = 1.0 - ((ring.age - grow).max(0.0) / RING_FADE);
        s.color = Color::WHITE.with_alpha(fade);
    }
}

/// A Stray's frame: its look (by its id), and running once saved, waving
/// now and then while it wanders, otherwise standing (being dragged too).
fn stray_frame(id: u32, state: StrayState, elapsed: f32) -> usize {
    let look = id as usize % STRAY_LOOKS;
    let pose = match state {
        StrayState::Running { .. } => RUN,
        StrayState::Wandering => {
            let phase = (elapsed + id as f32 * 0.9).rem_euclid(WAVE_EVERY);
            if phase < WAVE_SECONDS { WAVE } else { 0 }
        }
        _ => 0,
    };
    look * STRAY_POSES + pose
}

/// The Strays and the "!" bobbing over a free one, Ice while a Reeler is
/// after it or has it. Saved ones run with no "!", facing the way they go;
/// ones in the cage or lost are gone.
#[allow(clippy::type_complexity)]
pub(super) fn draw_strays(
    mut commands: Commands,
    sprites: Res<Sprites>,
    arena: Res<Arena>,
    mut juice: ResMut<RescueJuice>,
    mut views: Query<
        (
            Entity,
            &mut StrayView,
            &mut Transform,
            &mut Visibility,
            &mut Sprite,
        ),
        Without<StrayBang>,
    >,
    mut bangs: Query<
        (
            Entity,
            &StrayBang,
            &mut Transform,
            &mut Visibility,
            &mut Sprite,
        ),
        Without<StrayView>,
    >,
) {
    let sim = &arena.0;
    if juice.drawn != Some(sim.index) {
        juice.drawn = Some(sim.index);
        for (e, ..) in &views {
            commands.entity(e).despawn();
        }
        for (e, ..) in &bangs {
            commands.entity(e).despawn();
        }
        for s in &sim.strays {
            let screen = DespawnOnExit(Screen::Playing);
            let at = s.pos.round();
            let frame = stray_frame(s.id, s.state, juice.elapsed);
            commands.spawn((
                StrayView {
                    id: s.id,
                    last_x: at.x,
                    left: false,
                },
                sprites.frame("c3_stray", CABINET, frame),
                Transform::from_translation(at.extend(STRAY_Z)),
                screen.clone(),
            ));
            commands.spawn((
                StrayBang(s.id),
                sprites.frame("c3_bang", CABINET, 0),
                Transform::from_xyz(at.x, at.y + BANG_ABOVE, BANG_Z),
                screen,
            ));
        }
        return;
    }
    let bob = (juice.elapsed * BANG_HZ * std::f32::consts::TAU).sin() * BANG_BOB;
    for (_, mut view, mut t, mut vis, mut sprite) in &mut views {
        let Some(s) = sim.strays.iter().find(|s| s.id == view.id) else {
            continue;
        };
        let on_floor = !matches!(s.state, StrayState::Aboard | StrayState::Lost);
        vis.set_if_neq(shown(on_floor));
        let at = s.pos.round();
        // Facing the way it last moved (the sprite faces right).
        if (at.x - view.last_x).abs() >= 1.0 {
            view.left = at.x < view.last_x;
            view.last_x = at.x;
        }
        sprite.flip_x = view.left;
        let frame = stray_frame(s.id, s.state, juice.elapsed);
        if let Some(atlas) = sprite.texture_atlas.as_mut()
            && atlas.index != frame
        {
            atlas.index = frame;
        }
        t.translation.x = at.x;
        t.translation.y = at.y;
    }
    for (_, bang, mut t, mut vis, mut sprite) in &mut bangs {
        let Some(s) = sim.strays.iter().find(|s| s.id == bang.0) else {
            continue;
        };
        let show = matches!(s.state, StrayState::Wandering | StrayState::Hooked(_));
        vis.set_if_neq(shown(show));
        let chased = matches!(s.state, StrayState::Hooked(_))
            || sim.enemies.iter().any(|e| e.target == Some(s.id));
        let frame = if chased { BANG_CHASED } else { 0 };
        if let Some(atlas) = sprite.texture_atlas.as_mut()
            && atlas.index != frame
        {
            atlas.index = frame;
        }
        let at = (s.pos + Vec2::Y * (BANG_ABOVE + bob)).round();
        t.translation.x = at.x;
        t.translation.y = at.y;
    }
}

/// The strip's Stray counter ("2/3", saved of the wave's total; hidden in
/// an arena with no Strays) and the Blowout meter, filling Ember and
/// flashing Foam as it fills; and the Hero's Foam flash at a Blowout.
#[allow(clippy::type_complexity)]
pub(super) fn draw_strip(
    arena: Res<Arena>,
    sprites: Res<Sprites>,
    mut juice: ResMut<RescueJuice>,
    mut icons: Query<&mut Visibility, With<StrayIcon>>,
    mut count: Single<&mut PixelText, With<StrayCount>>,
    mut fill: Single<(&mut Sprite, &mut Transform), (With<MeterFill>, Without<HeroBody>)>,
    mut hero: Query<&mut Sprite, (With<HeroBody>, Without<MeterFill>)>,
) {
    let sim = &arena.0;
    let total = sim.strays.len();
    for mut v in &mut icons {
        v.set_if_neq(shown(total > 0));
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_stray_runs_once_saved_and_waves_now_and_then_while_it_wanders() {
        for id in 0..8 {
            let look = id as usize % STRAY_LOOKS;
            let run = stray_frame(id, StrayState::Running { scored: true }, 0.0);
            assert_eq!(run, look * STRAY_POSES + RUN);
            let mut waved = false;
            let mut stood = false;
            for k in 0..100 {
                let f = stray_frame(id, StrayState::Wandering, k as f32 * 0.05);
                waved |= f == look * STRAY_POSES + WAVE;
                stood |= f == look * STRAY_POSES;
            }
            assert!(waved && stood, "Stray {id}");
            assert_eq!(
                stray_frame(id, StrayState::Hooked(1), 0.0),
                look * STRAY_POSES
            );
        }
    }
}
