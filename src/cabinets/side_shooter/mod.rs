//! Cabinet 1: STATIC TIDE, the side-scrolling shooter.
//! Design: `docs/cabinets/1-side-shooter.md`.
//!
//! This module owns the Hero's ship (the Wren), its Power-ups and the Stage
//! set-up. Enemies and Formations live in `enemies/` (#8),
//! the Stages, backgrounds and terrain in `stages/` (#9).

use bevy::prelude::*;

use super::cabinet_is;
use crate::flow::Screen;
use crate::kit::{KitSet, SpawnRequested, StageRun, StageTimeline, stage_live};
use crate::run::Session;
use crate::screens::hud::PowerUpReadout;
use crate::sprites::Sprites;
use crate::tuning::Tuning;

pub mod autopilot;
pub mod bomblets;
pub mod enemies;
pub mod hero;
pub mod palette;
pub mod power_ups;
pub mod sound;
pub mod stages;
pub mod tuning;

use power_ups::{PowerUp, PowerUps};

/// This Cabinet's place in the Run.
pub const CABINET: usize = 0;

/// The debug enemy gallery when it is switched on, else the Stage's own
/// timeline (`assets/stages/1-1.ron` or `1-2.ron`).
fn stage_timeline(tuning: &Tuning, session: &Session) -> StageTimeline {
    enemies::gallery_timeline(tuning).unwrap_or_else(|| stages::timeline(session.stage))
}

fn spawn_stage(
    mut commands: Commands,
    tuning: Res<Tuning>,
    session: Res<Session>,
    sprites: Res<Sprites>,
) {
    let t = &tuning.side_shooter;
    let power = PowerUps::from_session(&session.power_ups, t);
    commands.insert_resource(StageRun::new(stage_timeline(&tuning, &session)));
    hero::spawn_wren(&mut commands, &sprites, t, &power);
    bomblets::spawn_hint(&mut commands, t);
    commands.insert_resource(power);
}

/// Spawns the kinds this module owns: Power-up capsules (`power_up:<letter>`).
fn spawn_requested(
    mut commands: Commands,
    tuning: Res<Tuning>,
    mut requests: MessageReader<SpawnRequested>,
    sprites: Res<Sprites>,
) {
    for request in requests.read() {
        if let Some(power_up) = PowerUp::from_kind(&request.kind) {
            power_ups::spawn_capsule(
                &mut commands,
                &sprites,
                tuning.kit.capsule_frame_seconds,
                power_up,
                request.pos,
                &tuning.side_shooter,
            );
        }
    }
}

/// Keeps `Session.power_ups` up to date, so a Save at the Stage clear
/// records the Power-ups, and the HUD's Power-up readout
/// (when there is a HUD) in step with them.
fn save_power_ups(
    power: Res<PowerUps>,
    tuning: Res<Tuning>,
    mut session: ResMut<Session>,
    readout: Option<ResMut<PowerUpReadout>>,
) {
    if power.is_changed() {
        session.power_ups = power.to_json();
        if let Some(mut readout) = readout {
            readout.set_if_neq(power.readout(&tuning.side_shooter));
        }
    }
}

/// Where the Wren was last seen in a Stage, so the 1 → 2 Cabinet Transition
/// can start from the same spot.
#[derive(Resource, Clone, Copy, Debug)]
pub struct WrenLastSeen(pub Vec2);

impl Default for WrenLastSeen {
    fn default() -> Self {
        Self(tuning::vec2(tuning::HeroTuning::default().start))
    }
}

fn remember_wren(wren: Query<&Transform, With<hero::Wren>>, mut last: ResMut<WrenLastSeen>) {
    if let Ok(transform) = wren.single() {
        last.0 = transform.translation.truncate();
    }
}

pub struct SideShooterPlugin;

impl Plugin for SideShooterPlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins((
            enemies::EnemiesPlugin,
            sound::SoundPlugin,
            stages::StagesPlugin,
        ))
        .init_resource::<WrenLastSeen>()
        .add_systems(
            PostUpdate,
            remember_wren
                .run_if(in_state(Screen::Playing))
                .run_if(cabinet_is(CABINET)),
        )
        .add_systems(
            OnEnter(Screen::Playing),
            spawn_stage.run_if(cabinet_is(CABINET)),
        )
        .add_systems(
            Update,
            (
                spawn_requested.after(KitSet::Timeline),
                (
                    autopilot::fly.run_if(|t: Res<Tuning>| t.side_shooter.debug_autopilot),
                    hero::fly_in,
                    hero::steer,
                    hero::pose,
                    hero::fire,
                    hero::bomb,
                    bomblets::drop_bomblets,
                    bomblets::fall,
                    hero::sync_equipment,
                    power_ups::move_capsules,
                )
                    .chain()
                    .after(spawn_requested)
                    .before(KitSet::Move),
                bomblets::burst
                    .after(KitSet::Collide)
                    .before(KitSet::Resolve),
                (
                    hero::grow_undertow,
                    power_ups::collect_capsules,
                    hero::ward_absorbed,
                    hero::after_restart,
                )
                    .chain()
                    .after(KitSet::Resolve)
                    .before(KitSet::Effects),
                (hero::drones_blink, hero::show_bombs, save_power_ups).after(KitSet::Effects),
            )
                .run_if(cabinet_is(CABINET))
                .run_if(stage_live),
        )
        .add_systems(OnExit(Screen::Playing), |mut commands: Commands| {
            commands.remove_resource::<PowerUps>();
        });
    }
}

#[cfg(test)]
mod stage_checks;
#[cfg(test)]
mod tests;
