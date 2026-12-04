//! Retired: Cabinet 2 as a vertical shooter, replaced by `thrust_flier`
//! (#135). It is no longer registered; its palette and `WrenLastSeen` still
//! serve the Cabinet Transitions until slice G moves them, and slice H
//! deletes it. Design: `docs/cabinets/retired/2-vertical-shooter.md`.

#![allow(dead_code)]
//!
//! This module owns the Wren nose up, its Power-ups and the Stage set-up.
//! Enemies, the air and ground layers and Formations live in `enemies/`.
//! The Stages and scenery (`assets/stages/2-*.ron`) are #15's.

use bevy::prelude::*;

use super::{LifeLost, ScoreGained, StageCleared, cabinet_is};
use crate::flow::{FlowSet, Screen};
use crate::kit::{KitSet, SpawnRequested, StageRun, StageTimeline, stage_live};
use crate::run::Session;
use crate::screens::hud::PowerUpReadout;
use crate::sprites::Sprites;
use crate::tuning::Tuning;

pub mod enemies;
pub mod hero;
pub mod palette;
pub mod power_ups;
pub mod sound;
pub mod tuning;

use power_ups::{PowerUp, PowerUps};

/// This Cabinet's place in the Run.
pub const CABINET: usize = 1;

/// The Stage files (#15): Cloudline and The Outer Yard.
const STAGES: [&str; 2] = [
    include_str!("../../../assets/stages/2-1-shooter.ron"),
    include_str!("../../../assets/stages/2-2-shooter.ron"),
];

/// The debug enemy gallery when it is switched on, else the Session's Stage.
fn stage_timeline(tuning: &Tuning, stage: usize) -> StageTimeline {
    enemies::gallery_timeline(tuning).unwrap_or_else(|| {
        StageTimeline::parse(STAGES[stage.min(1)]).expect("Cabinet 2 Stage files must be valid")
    })
}

fn spawn_stage(
    mut commands: Commands,
    tuning: Res<Tuning>,
    session: Res<Session>,
    sprites: Res<Sprites>,
) {
    let t = &tuning.vertical_shooter;
    let power = PowerUps::from_session(&session.power_ups, t);
    commands.insert_resource(StageRun::new(stage_timeline(&tuning, session.stage)));
    hero::spawn_wren(&mut commands, &sprites, t, &power);
    commands.insert_resource(power);
    commands.insert_resource(Misses::default());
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
                &tuning.vertical_shooter,
            );
        }
    }
}

/// Lives lost so far in this Stage, for the no-miss bonus.
#[derive(Resource, Default)]
struct Misses(u32);

fn count_misses(mut lost: MessageReader<LifeLost>, misses: Option<ResMut<Misses>>) {
    let n = lost.read().count() as u32;
    if let Some(mut misses) = misses {
        misses.0 += n;
    }
}

/// The Stage clear bonus, plus the no-miss bonus if no life was lost.
pub fn stage_bonus_points(t: &tuning::VerticalShooterTuning, misses: u32) -> u64 {
    t.score.stage_clear + if misses == 0 { t.score.no_miss } else { 0 }
}

/// The Stage clear and no-miss bonuses, paid as the scroll ends (before the
/// flow saves the score and shows the Stage Card), as in Cabinet 1.
fn stage_bonus(
    tuning: Res<Tuning>,
    misses: Res<Misses>,
    mut cleared: MessageReader<StageCleared>,
    mut score: MessageWriter<ScoreGained>,
) {
    if cleared.read().count() > 0 {
        score.write(ScoreGained(stage_bonus_points(
            &tuning.vertical_shooter,
            misses.0,
        )));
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
            readout.set_if_neq(power.readout(&tuning.vertical_shooter));
        }
    }
}

/// Where the Wren was last seen in a Stage, so the 2 → 3 Cabinet Transition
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

pub struct VerticalShooterPlugin;

impl Plugin for VerticalShooterPlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins((enemies::EnemiesPlugin, sound::SoundPlugin))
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
                        hero::fly_in,
                        hero::steer,
                        hero::pose,
                        hero::fire,
                        hero::steer_rockets,
                        hero::bomb,
                        hero::sync_equipment,
                        power_ups::move_capsules,
                    )
                        .chain()
                        .after(spawn_requested)
                        .before(KitSet::Move),
                    (
                        hero::sweep_squall,
                        power_ups::collect_capsules,
                        hero::ward_absorbed,
                        hero::after_restart,
                    )
                        .chain()
                        .after(KitSet::Resolve)
                        .before(KitSet::Effects),
                    (hero::pods_blink, hero::show_bombs, save_power_ups).after(KitSet::Effects),
                    stage_bonus.after(KitSet::Timeline).before(FlowSet),
                )
                    .run_if(cabinet_is(CABINET))
                    // The Session moves to this Cabinet one frame before
                    // Cabinet 1's Stage ends; wait for this Cabinet's own.
                    .run_if(resource_exists::<PowerUps>)
                    .run_if(stage_live),
            )
            // Lives can be lost during the hit-stop, so this one always listens.
            .add_systems(
                Update,
                count_misses
                    .run_if(in_state(Screen::Playing))
                    .run_if(cabinet_is(CABINET)),
            )
            .add_systems(OnExit(Screen::Playing), |mut commands: Commands| {
                commands.remove_resource::<PowerUps>();
                commands.remove_resource::<Misses>();
            });
    }
}

#[cfg(test)]
mod balance;
#[cfg(test)]
mod tests;
