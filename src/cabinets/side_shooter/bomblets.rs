//! Bomblets: the Wren's ground bombs, dropped while B is held (#231).
//! Design: `docs/cabinets/1-side-shooter.md`, "B: bomblets".
//!
//! A bomblet has no collision [`Layer`] of its own, so the kit's contacts
//! never see it. It checks for enemies and terrain itself here, because its
//! burst hurts everything near the impact, not just what it touched.

use bevy::prelude::*;

use super::hero::{Entry, Wren};
use super::palette;
use super::tuning::{SideShooterTuning, vec2};
use crate::audio::{PlaySfx, Sfx};
use crate::display::HALF_H;
use crate::flow::Screen;
use crate::font::{PixelText, text_at};
use crate::input::{Button, Controls};
use crate::kit::{Blast, BlastSize, DespawnOffscreen, Hitbox, Hurt, Layer, Lifetime, Velocity};
use crate::tuning::Tuning;

/// The Wren's bomb release: the time until the next bomblet may drop.
#[derive(Component, Default)]
pub(super) struct Bombsight {
    cooldown: f32,
}

#[derive(Component)]
pub(super) struct Bomblet;

/// The controls hint shown at the start of each Stage.
#[derive(Component)]
pub(super) struct ControlsHint;

pub const HINT: &str = "A: FIRE   B: BOMB   A+B: UNDERTOW";

/// Seconds a bomblet may live; it leaves the screen long before.
const BOMBLET_LIFETIME: f32 = 4.0;

/// The release keeps its leftover time, like the gun, so holding B drops
/// one bomblet every `drop_interval` at any frame rate and tapping is never
/// faster. Returns whether a bomblet drops this frame.
pub(super) fn release(sight: &mut Bombsight, dt: f32, held: bool, interval: f32) -> bool {
    sight.cooldown -= dt;
    if !held {
        sight.cooldown = sight.cooldown.max(0.0);
        return false;
    }
    if sight.cooldown > 0.0 {
        return false;
    }
    sight.cooldown = (sight.cooldown + interval).max(0.0);
    true
}

pub(super) fn drop_bomblets(
    mut commands: Commands,
    time: Res<Time>,
    tuning: Res<Tuning>,
    controls: Res<Controls>,
    mut wren: Single<(&mut Bombsight, &Transform, Has<Entry>), With<Wren>>,
    mut sfx: MessageWriter<PlaySfx>,
) {
    let t = &tuning.side_shooter;
    let (sight, transform, entering) = &mut *wren;
    let held = controls.held(Button::B) && !*entering;
    if !release(sight, time.delta_secs(), held, t.bomblet.drop_interval) {
        return;
    }
    sfx.write(PlaySfx(Sfx::Bomblet));
    let at = transform.translation.truncate() + vec2(t.bomblet.drop_offset);
    let size = vec2(t.bomblet.size);
    commands
        .spawn((
            Bomblet,
            Sprite::from_color(palette::EMBER, size),
            Transform::from_translation(at.extend(8.0)),
            Hitbox::new(size.x, size.y),
            Velocity(vec2(t.bomblet.launch)),
            Lifetime(BOMBLET_LIFETIME),
            DespawnOffscreen::new(4.0),
            DespawnOnExit(Screen::Playing),
        ))
        .with_child((
            Sprite::from_color(palette::FOAM, size / 2.0),
            Transform::from_xyz(0.0, 0.0, 0.1),
        ));
}

/// Gravity, before the kit moves things.
pub(super) fn fall(
    time: Res<Time>,
    tuning: Res<Tuning>,
    mut bomblets: Query<&mut Velocity, With<Bomblet>>,
) {
    let g = tuning.side_shooter.bomblet.gravity * time.delta_secs();
    for mut velocity in &mut bomblets {
        velocity.0.y -= g;
    }
}

/// The distance from `centre` to the nearest point of a box.
fn distance_to_box(centre: Vec2, at: Vec2, half: Vec2) -> f32 {
    centre.distance(centre.clamp(at - half, at + half))
}

/// A bomblet that touches an enemy or terrain bursts: every enemy within
/// `blast_radius` of it takes the damage once, the one it touched included.
#[allow(clippy::type_complexity)]
pub(super) fn burst(
    mut commands: Commands,
    tuning: Res<Tuning>,
    bomblets: Query<(Entity, &Transform, &Hitbox), With<Bomblet>>,
    things: Query<(Entity, &Layer, &Transform, &Hitbox), Without<Bomblet>>,
    mut hurt: MessageWriter<Hurt>,
    mut blast: MessageWriter<Blast>,
    mut sfx: MessageWriter<PlaySfx>,
) {
    let b = &tuning.side_shooter.bomblet;
    for (bomblet, transform, hitbox) in &bomblets {
        let at = transform.translation.truncate();
        let aabb = hitbox.aabb(at);
        let struck = things.iter().any(|(_, layer, t, h)| {
            matches!(layer, Layer::Enemy | Layer::Terrain)
                && h.aabb(t.translation.truncate()).overlaps(&aabb)
        });
        if !struck {
            continue;
        }
        commands.entity(bomblet).despawn();
        sfx.write(PlaySfx(Sfx::BombletBurst));
        blast.write(Blast {
            at,
            size: BlastSize::Small,
        });
        for (target, layer, t, h) in &things {
            let box_at = h.aabb(t.translation.truncate());
            let (centre, half) = (
                (box_at.min + box_at.max) / 2.0,
                (box_at.max - box_at.min) / 2.0,
            );
            if *layer == Layer::Enemy && distance_to_box(at, centre, half) <= b.blast_radius {
                hurt.write(Hurt {
                    target,
                    damage: b.damage,
                });
            }
        }
    }
}

/// One line of the controls along the bottom of the play area, for the
/// first `hint_seconds` of each Stage (not after a lost life).
pub(super) fn spawn_hint(commands: &mut Commands, t: &SideShooterTuning) {
    commands.spawn((
        ControlsHint,
        text_at(
            PixelText::new(HINT, Color::srgb(0.6, 0.6, 0.6)).shadowed(palette::NIGHT),
            0.0,
            -HALF_H + 14.0,
            1,
        ),
        Lifetime(t.hint_seconds),
        DespawnOnExit(Screen::Playing),
    ));
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Where a bomblet dropped from `from` is after `seconds`, on screen.
    pub fn bomblet_path(from: Vec2, seconds: f32, t: &SideShooterTuning) -> Vec2 {
        let b = &t.bomblet;
        from + vec2(b.launch) * seconds - Vec2::new(0.0, 0.5 * b.gravity * seconds * seconds)
    }

    #[test]
    fn holding_b_drops_one_bomblet_per_interval_at_any_frame_rate() {
        let interval = SideShooterTuning::default().bomblet.drop_interval;
        for fps in [30.0, 60.0, 144.0] {
            let mut sight = Bombsight::default();
            let dt = 1.0 / fps;
            // Just under 2 s: drops at 0, 0.5, 1.0 and 1.5 s.
            let frames = (1.9 * fps) as usize;
            let dropped = (0..frames)
                .filter(|_| release(&mut sight, dt, true, interval))
                .count();
            assert_eq!(dropped, 4, "at {fps} fps");
        }
    }

    #[test]
    fn tapping_b_is_never_faster_than_holding() {
        let interval = SideShooterTuning::default().bomblet.drop_interval;
        let mut sight = Bombsight::default();
        let dt = 1.0 / 60.0;
        // Tap every other frame for 2 s.
        let dropped = (0..120)
            .filter(|i| release(&mut sight, dt, i % 2 == 0, interval))
            .count();
        assert!(dropped <= 4, "{dropped}");
    }

    #[test]
    fn a_bomblet_from_mid_screen_lands_about_40_px_ahead_in_0_8_s() {
        let t = SideShooterTuning::default();
        let from = Vec2::new(-110.0, 0.0) + vec2(t.bomblet.drop_offset);
        // The Stage 2 floor at its lowest is y = -104.
        let landed = (1..200)
            .map(|i| i as f32 * 0.005)
            .find(|&s| bomblet_path(from, s, &t).y <= -104.0)
            .unwrap();
        let at = bomblet_path(from, landed, &t);
        assert!((0.7..=0.85).contains(&landed), "{landed}");
        assert!(
            (35.0..=45.0).contains(&(at.x - from.x)),
            "{}",
            at.x - from.x
        );
    }

    #[test]
    fn the_hint_fits_the_screen() {
        assert!(HINT.len() * 6 <= 300);
    }
}
