//! The Kestrel in play: reading the controls, driving it, crashing, and
//! crossing the finish.

use bevy::prelude::*;

use super::drive::{Car, Touch, Wants};
use super::road::Road;
use super::{CABINET, RoadCamera};
use crate::cabinets::StageCleared;
use crate::flow::Screen;
use crate::input::{Button, Controls};
use crate::kit::collision::{Hitbox, Layer};
use crate::kit::combat::hero_invincible;
use crate::kit::{HeroStruck, HitStop, Invulnerable, Shield, StageRestarted, StageRun};
use crate::sprites::palette::{ACCENT, BRIGHT, PALETTES, WARM};
use crate::tuning::Tuning;

/// The Kestrel, and its driving state.
#[derive(Component, Clone, Copy, Debug)]
pub struct Kestrel(pub Car);

/// What the Kestrel touched on its last frame of driving (for its sounds).
#[derive(Component, Clone, Copy, Debug, Default)]
pub struct Touching(pub Touch);

/// What the player's controls ask for: Up or A is the gas.
pub fn wants_from(controls: &Controls) -> Wants {
    Wants {
        steer: controls.held(Button::Right) as i8 - controls.held(Button::Left) as i8,
        gas: controls.held(Button::Up) || controls.held(Button::A),
        brake: controls.held(Button::Down),
    }
}

pub(super) fn spawn_kestrel(commands: &mut Commands, tuning: &Tuning, car: Car) {
    let t = &tuning.driver;
    let colour = |role| PALETTES[CABINET].color(role);
    let (w, h) = t.kestrel.hitbox;
    commands.spawn((
        (Kestrel(car), crate::kit::Hero, Layer::Hero),
        (Touching::default(), super::sound::KestrelSounds::default()),
        Transform::from_xyz(car.x, car.screen_y, 5.0),
        Visibility::default(),
        Hitbox::new(w, h),
        Invulnerable(0.0),
        Shield {
            charges: 0,
            invulnerable_seconds: t.power_ups.shield_blink_seconds,
        },
        HitStop(t.kestrel.hit_stop_seconds),
        DespawnOnExit(Screen::Playing),
        // Flat colours until the art lands: a Foam body, an Orchid stripe
        // and Ember tail lights.
        children![
            Sprite::from_color(colour(BRIGHT), Vec2::new(12.0, 20.0)),
            (
                Sprite::from_color(colour(ACCENT), Vec2::new(4.0, 20.0)),
                Transform::from_xyz(0.0, 0.0, 0.1),
            ),
            (
                Sprite::from_color(colour(WARM), Vec2::new(10.0, 2.0)),
                Transform::from_xyz(0.0, -9.0, 0.1),
            ),
        ],
    ));
}

/// Drives the Kestrel one frame, moves the camera with it, and reports a
/// crash or the finish.
#[allow(clippy::too_many_arguments)]
pub(super) fn drive(
    time: Res<Time>,
    tuning: Res<Tuning>,
    controls: Res<Controls>,
    road: Res<Road>,
    mut camera: ResMut<RoadCamera>,
    mut stage: ResMut<StageRun>,
    mut kestrel: Single<(&mut Kestrel, &mut Transform, &mut Touching)>,
    mut struck: MessageWriter<HeroStruck>,
    mut cleared: MessageWriter<StageCleared>,
) {
    let t = &tuning.driver;
    let (kestrel, transform, touching) = &mut *kestrel;
    let car = &mut kestrel.0;
    let touch = car.step(wants_from(&controls), &road, t, time.delta_secs());
    touching.0 = touch;
    if touch.crashed {
        if hero_invincible(&tuning) {
            car.speed = t.kestrel.crawl_speed;
        } else {
            struck.write(HeroStruck { from: None });
        }
    }
    transform.translation.x = car.x;
    transform.translation.y = car.screen_y;
    *camera = RoadCamera {
        distance: car.distance,
        screen_y: car.screen_y,
    };
    if stage.cursor.is_cleared() {
        return;
    }
    stage.cursor.position = car.distance.min(stage.timeline.length);
    if car.distance >= road.finish && stage.cursor.force_clear() {
        cleared.write_default();
    }
}

/// After a lost life the kit has put the Kestrel at the Restart Point's
/// spot and the timeline at its distance: drive on from there at cruise.
pub(super) fn after_restart(
    tuning: Res<Tuning>,
    stage: Res<StageRun>,
    mut restarted: MessageReader<StageRestarted>,
    mut camera: ResMut<RoadCamera>,
    mut kestrel: Single<(&mut Kestrel, &mut Transform)>,
) {
    let Some(at) = restarted.read().last().map(|r| r.hero) else {
        return;
    };
    let (kestrel, transform) = &mut *kestrel;
    kestrel.0 = Car::new(stage.cursor.position, at.x, &tuning.driver);
    transform.translation.x = at.x;
    transform.translation.y = kestrel.0.screen_y;
    *camera = RoadCamera {
        distance: kestrel.0.distance,
        screen_y: kestrel.0.screen_y,
    };
}
