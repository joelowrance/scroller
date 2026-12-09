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

/// Road travelled per step of the tyres' tread, px.
const TREAD_STEP: f32 = 8.0;
/// The Charged glow's flicker, s a frame.
const GLOW_SECONDS: f32 = 0.05;

/// `c2_kestrel`'s lean for a sideways speed: 2 is straight, and it leans up
/// to two steps either way (0–4).
pub fn lean_frame(vx: f32, steer_speed: f32) -> usize {
    let lean = (vx / steer_speed.max(1.0) * 2.0).round().clamp(-2.0, 2.0);
    (2.0 + lean) as usize
}

/// Which way up a tyre's tread is after `distance` of road: it steps every
/// [`TREAD_STEP`], so the wheels turn with the car's speed.
pub fn tread_step(distance: f32) -> bool {
    (distance / TREAD_STEP).floor().rem_euclid(2.0) == 1.0
}

/// How the Kestrel looks this frame, beyond its lean.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Look {
    pub charged: bool,
    pub braking: bool,
    /// The tread's step ([`tread_step`]).
    pub tread: bool,
    /// The Charged glow's flicker is on.
    pub glow: bool,
}

/// `c2_kestrel`'s frame: `lean` (0–4) plus five for each look. Looks 0 and
/// 2 roll, 1 and 3 are Charged (3 with the outline glowing), 4 and 5 brake.
/// Charged wins over braking; the tread isn't drawn while Charged, as the
/// wheels are a blur.
pub fn body_frame(lean: usize, look: Look) -> usize {
    let row = match look {
        Look {
            charged: true,
            glow,
            ..
        } => 1 + 2 * glow as usize,
        Look {
            braking: true,
            tread,
            ..
        } => 4 + tread as usize,
        Look { tread, .. } => 2 * tread as usize,
    };
    lean + 5 * row
}

/// When the Charged glow is on: it flickers every [`GLOW_SECONDS`].
pub fn glow_on(seconds: f32) -> bool {
    ((seconds / GLOW_SECONDS) as u32).is_multiple_of(2)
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
        let look = Look {
            charged,
            braking: wants.brake,
            tread: tread_step(car.distance),
            glow: glow_on(time.elapsed_secs()),
        };
        atlas.index = body_frame(lean_frame(car.vx, t.kestrel.steer_speed), look);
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
