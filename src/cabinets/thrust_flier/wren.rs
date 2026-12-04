//! The Wren in play: reading the controls (or the autopilot), flying it,
//! landing and crashing, refuelling, the shot, and coming back on the
//! Restart Pad after a lost life.

use std::f32::consts::FRAC_PI_2;

use bevy::prelude::*;

use super::autopilot::Autopilot;
use super::cavern::{Cavern, CavernCamera, PadKind};
use super::flight::{Engine, Flight, HEADINGS, Outcome, State, Wants};
use super::{CABINET, InCavern};
use crate::demo::Demo;
use crate::flow::Screen;
use crate::input::{Button, Controls};
use crate::kit::combat::hero_invincible;
use crate::kit::{
    Damage, HeroStruck, HitStop, Hitbox, Invulnerable, Layer, MuzzleFlash, Shield, ShieldAbsorbed,
    StageRestarted, StageRun, Trail, projectile,
};
use crate::sprites::{SpriteAnimation, Sprites};
use crate::tuning::Tuning;

use super::palette;

/// The Wren's engine and tank after Power-ups (`power_ups.rs` sets it).
#[derive(Resource, Clone, Copy, Debug)]
pub struct WrenEngine(pub Engine);

/// The Wren touched down on a Pad: `speed` is how fast it was falling.
/// Soft landings and the Exit Pad's points read it.
#[derive(Message, Clone, Copy, Debug)]
pub struct WrenLanded {
    pub pad: usize,
    pub speed: f32,
}

#[derive(Component)]
pub struct Wren;

/// The Wren's sprites (body and flame), children turned to the heading.
#[derive(Component)]
pub struct WrenLook;

/// The flame under the Wren's body, shown while thrusting.
#[derive(Component)]
pub struct WrenFlame;

/// Seconds per flame flicker frame.
const FLICKER_SECONDS: f32 = 0.06;

/// How a heading is drawn: which of the drawn steps (`c2_wren_heading`
/// frames 0-3: 0°, 22.5°, 45°, 67.5°) and how many quarter turns clockwise.
/// Frame 4 (90°) is frame 0 turned once, so it is not needed here.
pub fn heading_look(heading: u8) -> (usize, f32) {
    let h = heading % HEADINGS;
    ((h % 4) as usize, (h / 4) as f32)
}

/// A shot from the Wren.
#[derive(Component)]
pub struct WrenShot;

#[derive(Component, Clone, Debug)]
pub struct Pilot {
    pub flight: Flight,
    /// The Restart Point: the last Pad landed on.
    pub restart_pad: usize,
    /// Pads landed on in this Stage.
    pub visited: Vec<bool>,
    /// Back on the Restart Pad after a lost life, not yet taken off: the
    /// invulnerability waits for the first thrust.
    pub awaiting_takeoff: bool,
    pub autopilot: Autopilot,
    shot_wait: f32,
    /// The camera should jump to the Wren rather than follow it.
    pub snap_camera: bool,
}

impl Pilot {
    pub fn new(
        cavern: &Cavern,
        pad: usize,
        t: &crate::cabinets::thrust_flier::tuning::ThrustFlierTuning,
        engine: Engine,
    ) -> Self {
        let p = cavern.pads[pad];
        let mut visited = vec![false; cavern.pads.len()];
        visited[pad] = true;
        Self {
            flight: Flight::landed(pad, p.centre(), p.top, t, engine),
            restart_pad: pad,
            visited,
            awaiting_takeoff: false,
            autopilot: Autopilot::resume_from(cavern, pad),
            shot_wait: 0.0,
            snap_camera: true,
        }
    }
}

pub(super) fn spawn_wren(
    commands: &mut Commands,
    sprites: &Sprites,
    cavern: &Cavern,
    tuning: &Tuning,
    engine: Engine,
) {
    let t = &tuning.thrust_flier;
    let r = t.wren.bolt_hitbox_radius * 2.0;
    commands.spawn((
        (Wren, crate::kit::Hero, Layer::Hero),
        Pilot::new(cavern, cavern.launch_pad(), t, engine),
        Transform::from_xyz(0.0, 0.0, 5.0),
        Visibility::default(),
        Hitbox::new(r, r),
        Invulnerable(0.0),
        Shield {
            charges: 0,
            invulnerable_seconds: t.power_ups.shield_blink_seconds,
        },
        HitStop(t.wren.hit_stop_seconds),
        DespawnOnExit(Screen::Playing),
        children![
            (
                WrenLook,
                WrenFlame,
                sprites.sprite("c2_wren_flame", CABINET),
                SpriteAnimation::looping([0, 1], FLICKER_SECONDS),
                Transform::from_xyz(0.0, 0.0, -0.1),
                Visibility::Hidden,
            ),
            (
                WrenLook,
                sprites.sprite("c2_wren_heading", CABINET),
                Transform::default(),
            ),
        ],
    ));
}

/// What the player's controls ask for.
pub fn wants_from(controls: &Controls) -> Wants {
    let turn = controls.held(Button::Right) as i8 - controls.held(Button::Left) as i8;
    Wants {
        turn,
        level: controls.held(Button::Down) && turn == 0,
        thrust: controls.held(Button::A) || controls.held(Button::Up),
        fire: controls.just_pressed(Button::B),
    }
}

/// The longest flight step, seconds.
const MAX_STEP: f32 = 1.0 / 120.0;

/// Flies the Wren one frame: controls, flight, landing or crash, refuel and
/// the shot.
#[allow(clippy::too_many_arguments)]
pub(super) fn fly(
    mut commands: Commands,
    time: Res<Time>,
    tuning: Res<Tuning>,
    controls: Res<Controls>,
    demo: Option<Res<Demo>>,
    cavern: Res<Cavern>,
    camera: Res<CavernCamera>,
    engine: Res<WrenEngine>,
    mut stage: ResMut<StageRun>,
    mut wren: Single<(Entity, &mut Pilot, &mut Invulnerable), With<Wren>>,
    shots: Query<(), With<WrenShot>>,
    mut flashes: MessageWriter<MuzzleFlash>,
    mut struck: MessageWriter<HeroStruck>,
    mut landed: MessageWriter<WrenLanded>,
    mut cleared: MessageWriter<crate::cabinets::StageCleared>,
) {
    let t = &tuning.thrust_flier;
    let dt = time.delta_secs();
    let engine = engine.0;
    let (wren_id, pilot, invulnerable) = &mut *wren;
    let wren_id = *wren_id;
    let pilot: &mut Pilot = pilot;
    let auto = demo.is_some() || (tuning.debug_keys && t.debug_autopilot);
    // Fly in short steps however long the frame was: a sped-up debug run
    // (`time_scale`) or a slow browser can give frames of a second or more.
    let steps = (dt / MAX_STEP).ceil().max(1.0);
    let step = dt / steps;
    let mut fire = false;
    for _ in 0..steps as usize {
        let wants = if auto {
            let flight = pilot.flight;
            pilot.autopilot.wants(&flight, &cavern, step, t, engine)
        } else {
            wants_from(&controls)
        };
        fire |= wants.fire;
        let f = &mut pilot.flight;
        f.turn(wants, step, t);
        let was_landed = matches!(f.state, State::Landed(_));
        let from = f.fly(wants, cavern.wind_at(f.pos), step, t, engine);
        if was_landed && f.state == State::Flying {
            pilot.awaiting_takeoff = false;
        }
        let outcome = f.resolve(from, &cavern, t);
        f.refuel(step, t, engine);
        match outcome {
            Outcome::Landed { pad, speed } => {
                pilot.restart_pad = pad;
                pilot.visited[pad] = true;
                landed.write(WrenLanded { pad, speed });
                if cavern.pads[pad].kind == PadKind::Exit && !stage.cursor.is_cleared() {
                    stage.cursor.position = stage.timeline.length;
                    stage.cursor.force_clear();
                    cleared.write_default();
                    break;
                }
            }
            Outcome::Crashed => {
                if hero_invincible(&tuning) {
                    f.bounce(t.wren.debug_bounce_speed);
                } else {
                    // Rock counts even while blinking after a restart.
                    invulnerable.0 = 0.0;
                    struck.write(HeroStruck { from: None });
                    break;
                }
            }
            Outcome::Nothing => {}
        }
    }
    if pilot.awaiting_takeoff {
        invulnerable.0 = t.wren.respawn_invulnerable_seconds;
    }
    let wants = Wants {
        fire,
        ..Wants::default()
    };

    pilot.shot_wait -= dt;
    let f = &mut pilot.flight;
    if wants.fire
        && f.state == State::Flying
        && pilot.shot_wait <= 0.0
        && shots.is_empty()
        && f.fuel >= t.fuel.shot_cost
    {
        f.fuel -= t.fuel.shot_cost;
        pilot.shot_wait = t.shot.cooldown_seconds;
        let gun = f.nose() * 9.0;
        let at = camera.to_screen(f.pos + gun);
        let velocity = f.nose() * t.shot.speed + f.vel;
        // The Wren's root isn't turned (only its look is), so the flash's
        // offset is the nose in screen axes.
        flashes.write(MuzzleFlash {
            on: wren_id,
            offset: gun,
            direction: f.nose(),
        });
        commands
            .spawn(projectile(
                Layer::HeroShot,
                at,
                velocity,
                Vec2::splat(2.0),
                palette::EMBER,
                t.shot.life_seconds,
            ))
            .insert((
                // Drawn along its path so the trail streams out behind it.
                // The shot is square, so turning it changes nothing it hits.
                Transform::from_translation(at.extend(8.0))
                    .with_rotation(Quat::from_rotation_z(velocity.to_angle())),
                Damage(t.shot.damage),
                Trail::default(),
                WrenShot,
                InCavern,
            ));
    }

    // How far through the Stage, for the Stage clock and the browser test.
    if !stage.cursor.is_cleared() {
        let reached = cavern.progress(pilot.flight.pos.y) * stage.timeline.length * 0.999;
        stage.cursor.position = stage.cursor.position.max(reached);
    }
}

/// Shots stop at rock.
pub(super) fn stop_shots_at_rock(
    mut commands: Commands,
    cavern: Res<Cavern>,
    camera: Res<CavernCamera>,
    shots: Query<(Entity, &Transform), With<WrenShot>>,
) {
    for (entity, transform) in &shots {
        let at = camera.to_cavern(transform.translation.truncate());
        if cavern.tile_at(at).solid() {
            commands.entity(entity).despawn();
        }
    }
}

/// After the kit has judged a crash: the Shield bounces the Wren off, and a
/// lost life puts it back on the Restart Pad with a full tank.
pub(super) fn after_resolve(
    tuning: Res<Tuning>,
    cavern: Res<Cavern>,
    engine: Res<WrenEngine>,
    mut absorbed: MessageReader<ShieldAbsorbed>,
    mut restarted: MessageReader<StageRestarted>,
    mut wren: Single<&mut Pilot, With<Wren>>,
) {
    let t = &tuning.thrust_flier;
    if absorbed.read().count() > 0 {
        wren.flight.bounce(t.power_ups.shield_bounce_speed);
    }
    if restarted.read().count() > 0 {
        let pad = wren.restart_pad;
        let p = cavern.pads[pad];
        wren.flight = Flight::landed(pad, p.centre(), p.top, t, engine.0);
        wren.awaiting_takeoff = true;
        wren.autopilot = Autopilot::resume_from(&cavern, pad);
        wren.snap_camera = true;
    }
}

/// Moves the camera after the Wren, shifts everything kept in screen space
/// to match, and places the Wren and turns its sprite.
#[allow(clippy::type_complexity)]
pub(super) fn follow(
    tuning: Res<Tuning>,
    cavern: Res<Cavern>,
    mut camera: ResMut<CavernCamera>,
    mut wren: Single<(&mut Pilot, &mut Transform), With<Wren>>,
    mut look: Query<
        (
            &mut Transform,
            &mut Sprite,
            &mut Visibility,
            Option<&mut SpriteAnimation>,
        ),
        (With<WrenLook>, Without<Wren>),
    >,
    mut shifted: Query<&mut Transform, (With<InCavern>, Without<Wren>, Without<WrenLook>)>,
    mut last: ResMut<super::WrenLastSeen>,
) {
    let (pilot, transform) = &mut *wren;
    let f = pilot.flight;
    let next = if pilot.snap_camera {
        pilot.snap_camera = false;
        CavernCamera(CavernCamera::clamped(f.pos.y, cavern.height()))
    } else {
        camera.follow(
            f.pos.y,
            f.vel.y,
            cavern.height(),
            &tuning.thrust_flier.camera,
        )
    };
    let dy = next.0 - camera.0;
    if dy != 0.0 {
        for mut t in &mut shifted {
            t.translation.y -= dy;
        }
        *camera = next;
    }
    let at = camera.to_screen(f.pos);
    transform.translation.x = at.x;
    transform.translation.y = at.y;
    *last = super::WrenLastSeen {
        camera: camera.0,
        at: f.pos,
    };
    let (frame, quarters) = heading_look(f.heading);
    let rotation = Quat::from_rotation_z(-quarters * FRAC_PI_2);
    for (mut t, mut sprite, mut visibility, animation) in &mut look {
        t.rotation = rotation;
        if let Some(mut animation) = animation {
            // The flame: this heading's two flicker frames, while thrusting.
            let frames = [frame * 2, frame * 2 + 1];
            if animation.frames != frames {
                animation.frames = frames.to_vec();
            }
            visibility.set_if_neq(if f.thrusting {
                Visibility::Inherited
            } else {
                Visibility::Hidden
            });
        } else if let Some(atlas) = &mut sprite.texture_atlas
            && atlas.index != frame
        {
            atlas.index = frame;
        }
    }
}
