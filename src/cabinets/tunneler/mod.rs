//! Cabinet 3: UNDERFIELD, the dig-and-trap tunneler.
//! Design: `docs/cabinets/retired/3-tunneler.md`.
//!
//! A Stage is three Fields (`field.rs`, plain data) played in order
//! (`underground.rs`). The Hero digs on the grid and uses Prop and Jolt
//! (`hero.rs`); the Field is drawn by `view.rs`. The kit runs collisions,
//! the Ward, hit-stops, restarts and the Stage clear (see `underground.rs`
//! for how its timeline maps onto Fields). The enemies and the Stir are
//! `enemies/` (brains as plain data, `enemies/play.rs` in play). Sounds
//! and the music cue are `sound.rs`. The tiles still use stand-in art.

use bevy::prelude::*;

use super::cabinet_is;
use crate::cabinets::{LifeLost, ScoreGained, StageCleared};
use crate::flow::Screen;
use crate::kit::{DrivenScroll, KitSet, StageRun, stage_live};
use crate::run::Session;
use crate::screens::hud::PowerUpReadout;
use crate::sprites::Sprites;
use crate::tuning::Tuning;

pub mod autopilot;
pub mod crumbs;
pub mod enemies;
pub mod field;
pub mod hero;
pub mod impact;
pub mod palette;
pub mod power_ups;
pub mod sound;
pub mod tuning;
pub mod underground;
pub mod view;

use field::StageSpec;
use power_ups::PowerUps;
use underground::Underground;

/// This Cabinet's place in the Run.
pub const CABINET: usize = 2;

/// Cabinet 3's two Stage files.
pub const STAGES: [&str; 2] = [
    include_str!("../../../assets/stages/3-1.ron"),
    include_str!("../../../assets/stages/3-2.ron"),
];

/// The debug enemy gallery: one Field that replaces the Stage.
pub const GALLERY: &str = include_str!("../../../assets/stages/3-gallery.ron");

/// A Stage file's Fields.
pub fn stage(index: usize) -> StageSpec {
    StageSpec::parse(STAGES[index.min(1)]).expect("Cabinet 3 Stage files are checked by the tests")
}

/// The Fields to play: the Stage's, or the gallery's when it is switched on.
fn stage_to_play(index: usize, tuning: &Tuning) -> StageSpec {
    if tuning.debug_keys && tuning.tunneler.enemy_gallery {
        StageSpec::parse(GALLERY).expect("the gallery file is checked by the tests")
    } else {
        stage(index)
    }
}

fn spawn_stage(
    mut commands: Commands,
    tuning: Res<Tuning>,
    session: Res<Session>,
    sprites: Res<Sprites>,
) {
    let t = &tuning.tunneler;
    let fields = stage_to_play(session.stage, &tuning).fields;
    let power = PowerUps::from_session(&session.power_ups, t);
    let under = Underground::new(fields, &power, t);
    view::spawn_field(
        &mut commands,
        &sprites,
        &tuning,
        &under.field,
        0,
        Vec2::ZERO,
    );
    hero::spawn_hero(&mut commands, t, &sprites, &power, under.field.entry);
    commands.insert_resource(StageRun::new(Underground::timeline(&under.fields)));
    commands.insert_resource(DrivenScroll(0.0));
    commands.insert_resource(enemies::play::FieldEnemies::new(&under.field, 0));
    commands.insert_resource(under);
    commands.insert_resource(power);
    commands.insert_resource(Misses::default());
    commands.insert_resource(crate::audio::RunOutCue::default());
}

/// The Stage's designed length is its pace time (pars plus pans). Runs in
/// `PostUpdate`, after the kit has started the clock for the new Stage.
fn clock_counts_pars(
    tuning: Res<Tuning>,
    stage: Res<StageRun>,
    under: Res<Underground>,
    mut clock: ResMut<crate::kit::StageClock>,
) {
    if stage.is_added() {
        clock.designed = Underground::pace_seconds(&under.fields, &tuning.tunneler);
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
pub fn stage_bonus_points(t: &tuning::TunnelerTuning, misses: u32) -> u64 {
    t.score.stage_clear + if misses == 0 { t.score.no_miss } else { 0 }
}

/// The Stage clear and no-miss bonuses, paid as the Stage clears (before
/// the flow saves the score and shows the Stage Card), as in Cabinet 1.
fn stage_bonus(
    tuning: Res<Tuning>,
    misses: Res<Misses>,
    mut cleared: MessageReader<StageCleared>,
    mut score: MessageWriter<ScoreGained>,
) {
    if cleared.read().count() > 0 {
        score.write(ScoreGained(stage_bonus_points(&tuning.tunneler, misses.0)));
    }
}

/// Keeps `Session.power_ups` up to date, so a Save at the Stage clear
/// records the Power-ups, and the HUD's Power-up readout in step with them.
fn save_power_ups(
    power: Res<PowerUps>,
    tuning: Res<Tuning>,
    mut session: ResMut<Session>,
    readout: Option<ResMut<PowerUpReadout>>,
) {
    if power.is_changed() {
        session.power_ups = power.to_json();
        if let Some(mut readout) = readout {
            readout.set_if_neq(power.readout(&tuning.tunneler));
        }
    }
}

fn end_stage(mut commands: Commands) {
    commands.remove_resource::<PowerUps>();
    commands.remove_resource::<Underground>();
    commands.remove_resource::<enemies::play::FieldEnemies>();
    commands.remove_resource::<DrivenScroll>();
    commands.remove_resource::<Misses>();
    commands.remove_resource::<crate::audio::RunOutCue>();
}

pub struct TunnelerPlugin;

impl Plugin for TunnelerPlugin {
    fn build(&self, app: &mut App) {
        app.add_message::<underground::Jolted>()
            .add_message::<underground::CaveInFell>()
            .add_systems(
                OnEnter(Screen::Playing),
                spawn_stage
                    .run_if(cabinet_is(CABINET))
                    .run_if(super::arena::tunneler_on),
            )
            .add_systems(
                Update,
                underground::drive_timeline
                    .before(KitSet::Timeline)
                    .run_if(cabinet_is(CABINET))
                    .run_if(in_state(Screen::Playing))
                    .run_if(resource_exists::<Underground>)
                    .run_if(resource_exists::<StageRun>)
                    .run_if(resource_exists::<DrivenScroll>),
            )
            .add_systems(
                Update,
                (
                    (
                        hero::drive,
                        enemies::play::take_jolts,
                        enemies::play::run_enemies,
                        underground::run_field,
                        enemies::play::bury_enemies,
                        enemies::play::hit_the_hero,
                        underground::leave_through_gate,
                        underground::run_pan,
                        enemies::play::follow_field,
                    )
                        .chain()
                        .after(KitSet::Timeline)
                        .before(KitSet::Move),
                    (
                        underground::ward_absorbed,
                        underground::after_restart,
                        enemies::play::send_home,
                    )
                        .chain()
                        .after(KitSet::Resolve)
                        .before(KitSet::Effects),
                    (crumbs::spray, crumbs::fall)
                        .chain()
                        .after(hero::drive)
                        .before(KitSet::Move),
                    impact::cave_in_impact
                        .after(underground::run_field)
                        .before(KitSet::Move),
                    (underground::sync_shield, save_power_ups).after(KitSet::Effects),
                )
                    .run_if(cabinet_is(CABINET))
                    // The Session can move to this Cabinet a frame before the
                    // last one's Stage ends; wait for this Cabinet's own.
                    .run_if(resource_exists::<Underground>)
                    .run_if(resource_exists::<enemies::play::FieldEnemies>)
                    .run_if(resource_exists::<PowerUps>)
                    .run_if(stage_live),
            )
            .add_systems(
                Update,
                (
                    view::follow_pan,
                    view::sync_field,
                    view::show_cave_ins,
                    view::show_props_left,
                    hero::fade_jolts,
                    hero::draw_digger,
                    enemies::play::draw_enemies,
                    enemies::play::fade_effects,
                )
                    .chain()
                    .after(KitSet::Effects)
                    .run_if(cabinet_is(CABINET))
                    .run_if(resource_exists::<Underground>)
                    .run_if(resource_exists::<enemies::play::FieldEnemies>)
                    .run_if(in_state(Screen::Playing)),
            )
            .add_systems(
                Update,
                (
                    count_misses,
                    stage_bonus
                        .after(KitSet::Timeline)
                        .before(crate::flow::FlowSet),
                )
                    .run_if(cabinet_is(CABINET))
                    .run_if(resource_exists::<Misses>)
                    .run_if(in_state(Screen::Playing)),
            )
            .add_systems(
                Update,
                sound::cue_run_out
                    .run_if(cabinet_is(CABINET))
                    .run_if(resource_exists::<Underground>)
                    .run_if(resource_exists::<crate::audio::RunOutCue>)
                    .run_if(in_state(Screen::Playing)),
            )
            .add_systems(
                PostUpdate,
                clock_counts_pars
                    .run_if(cabinet_is(CABINET))
                    .run_if(in_state(Screen::Playing))
                    .run_if(resource_exists::<StageRun>)
                    .run_if(resource_exists::<Underground>),
            )
            .add_systems(OnExit(Screen::Playing), end_stage);
    }
}

#[cfg(test)]
mod art_tests;
#[cfg(test)]
mod play_tests;
#[cfg(test)]
mod stage_checks;
#[cfg(test)]
mod tests;
