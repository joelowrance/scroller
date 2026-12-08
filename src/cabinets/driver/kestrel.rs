//! The Kestrel in play: reading the controls, driving it, crashing, and
//! crossing the finish.

use bevy::prelude::*;

use super::autopilot::AutoWants;
use super::boost::Boost;
use super::drive::{Car, Touch, Wants};
use super::road::Road;
use super::{CABINET, RoadCamera};
use crate::cabinets::StageCleared;
use crate::flow::Screen;
use crate::input::{Button, Controls};
use crate::kit::collision::{Hitbox, Layer};
use crate::kit::combat::hero_invincible;
use crate::kit::{HeroStruck, HitStop, Invulnerable, Shield, StageRestarted, StageRun};
use crate::sprites::Sprites;
use crate::tuning::Tuning;

/// The Kestrel, and its driving state.
#[derive(Component, Clone, Copy, Debug)]
pub struct Kestrel(pub Car);

/// What the Kestrel touched on its last frame of driving (for its sounds).
#[derive(Component, Clone, Copy, Debug, Default)]
pub struct Touching(pub Touch);

/// What the player's controls ask for: Up or A is the gas.
/// `charged` is the Boost's, not a control: B spends a cell in `boost.rs`.
pub fn wants_from(controls: &Controls, charged: bool) -> Wants {
    Wants {
        steer: controls.held(Button::Right) as i8 - controls.held(Button::Left) as i8,
        gas: controls.held(Button::Up) || controls.held(Button::A),
        brake: controls.held(Button::Down),
        charged,
    }
}

/// `c2_kestrel`'s frame for a sideways speed: frame 2 is straight, and it
/// leans up to two steps either way (frames 0–4). Frames 5–9 are the same
/// while Charged, the stripe glowing.
pub fn lean_frame(vx: f32, steer_speed: f32, charged: bool) -> usize {
    let lean = (vx / steer_speed.max(1.0) * 2.0).round().clamp(-2.0, 2.0);
    (2.0 + lean) as usize + if charged { 5 } else { 0 }
}

pub(super) fn spawn_kestrel(commands: &mut Commands, tuning: &Tuning, sprites: &Sprites, car: Car) {
    let t = &tuning.driver;
    let (w, h) = t.kestrel.hitbox;
    let kestrel = commands.spawn((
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
        sprites.frame("c2_kestrel", CABINET, 2),
    ));
    let kestrel = kestrel.id();
    super::boost::spawn_flame(commands, kestrel, sprites);
}

/// Drives the Kestrel one frame, moves the camera with it, and reports a
/// crash or the finish.
#[allow(clippy::too_many_arguments)]
pub(super) fn drive(
    time: Res<Time>,
    tuning: Res<Tuning>,
    controls: Res<Controls>,
    road: Res<Road>,
    boost: Res<Boost>,
    auto: Res<AutoWants>,
    mut camera: ResMut<RoadCamera>,
    mut stage: ResMut<StageRun>,
    supplies: Res<super::pickups::Supplies>,
    mut kestrel: Single<(&mut Kestrel, &mut Transform, &mut Touching, &mut Sprite)>,
    mut struck: MessageWriter<HeroStruck>,
    mut cleared: MessageWriter<StageCleared>,
) {
    let t = &tuning.driver;
    let (kestrel, transform, touching, sprite) = &mut *kestrel;
    let car = &mut kestrel.0;
    let charged = boost.is_charged();
    // Grip and an empty tank change how it drives.
    let handling = super::supplies::handling(t, &supplies.power, &supplies.tank);
    let wants = auto
        .0
        .map_or_else(|| wants_from(&controls, charged), |d| d.wants);
    let touch = car.step(wants, &road, &handling, time.delta_secs());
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
    if let Some(atlas) = sprite.texture_atlas.as_mut() {
        atlas.index = lean_frame(car.vx, t.kestrel.steer_speed, charged);
    }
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

/// After a lost life the kit has put the timeline back at the Restart
/// Point (the Relay) and the Kestrel at its lane: drive on at cruise from
/// `relay.respawn_offset` past it.
pub(super) fn after_restart(
    tuning: Res<Tuning>,
    road: Res<Road>,
    stage: Res<StageRun>,
    mut restarted: MessageReader<StageRestarted>,
    mut camera: ResMut<RoadCamera>,
    mut kestrel: Single<(&mut Kestrel, &mut Transform)>,
) {
    let Some(at) = restarted.read().last().map(|r| r.hero) else {
        return;
    };
    let (kestrel, transform) = &mut *kestrel;
    let distance = super::respawn_distance(stage.cursor.position, &road, &tuning);
    kestrel.0 = Car::new(distance, at.x, &tuning.driver);
    transform.translation.x = at.x;
    transform.translation.y = kestrel.0.screen_y;
    *camera = RoadCamera {
        distance: kestrel.0.distance,
        screen_y: kestrel.0.screen_y,
    };
}
