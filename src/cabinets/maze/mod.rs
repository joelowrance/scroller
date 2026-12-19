//! Cabinet 2: GROUND FAULT, the maze chase. Design:
//! `docs/cabinets/2-maze.md`.
//!
//! - `grid.rs`: a maze as plain data, parsed from the Stage file: tiles,
//!   Nodes, the Coil and shortest paths.
//! - `runner.rs`: how the Hero runs, as plain data.
//! - `arc.rs` and `arc_view.rs`: the Arc, the Hero's weapon, and how it
//!   looks.
//! - `station.rs`: the Stage in play: Nodes going out, the clear and the
//!   wipe to the next maze, restarts, and the kit's timeline.
//! - `hunters.rs`: the hunters' rules as plain data (the [`Pack`]).
//! - `play.rs`: the hunters in play: running, touching the Hero, going home.
//! - `chain.rs`: the Chain, the score multiplier.
//! - `power.rs`: the capsule and the F, L and S Power-ups.
//! - `pressure.rs`: Pressure's steps, their hunters and the closing tiles.
//! - `station_view.rs`: the capsule.
//! - `autopilot.rs`: plays for `?autopilot`, the Stage checks and the demo.
//! - `stage_checks.rs` (tests): the six mazes held to the doc.
//! - `view.rs`: drawing it all with slice F1's sprites.
//!
//! **The kit.** Lives, hit-stop, the Shield and the restart are the kit's:
//! a hunter's touch will be a [`HeroStruck`](crate::kit::HeroStruck). The
//! kit's timeline is the Stage's Nodes (see `station.rs`).

use bevy::prelude::*;

use super::cabinet_is;
use crate::cabinets::{LifeLost, ScoreGained, StageCleared};
use crate::flow::Screen;
use crate::kit::{DrivenScroll, KitSet, StageRun, stage_live};
use crate::run::Session;
use crate::tuning::Tuning;

pub mod arc;
pub mod arc_view;
pub mod autopilot;
pub mod blackout;
pub mod chain;
pub mod grid;
pub mod hunters;
pub mod juice;
pub mod play;
pub mod power;
pub mod pressure;
pub mod runner;
pub mod snaps;
pub mod station;
pub mod station_view;
pub mod tuning;
pub mod view;

use grid::{Maze, StageSpec};
use hunters::Pack;
use power::PowerUps;
use station::Station;

/// This Cabinet's place in the Run.
pub const CABINET: usize = 1;

/// The Stage files: the Pumphall and the Sumps.
pub const STAGES: [&str; 2] = [
    include_str!("../../../assets/stages/maze-1.ron"),
    include_str!("../../../assets/stages/maze-2.ron"),
];

/// The debug gallery: one maze with one of each hunter, played instead of the Stage with `?debug&gallery`.
pub const GALLERY: &str = include_str!("../../../assets/stages/maze-gallery.ron");

/// A Stage's mazes.
pub fn stage(index: usize) -> Vec<Maze> {
    StageSpec::parse(STAGES[index.min(1)])
        .and_then(|s| s.mazes())
        .expect("Cabinet 2 Stage files are checked by the tests")
}

/// The mazes to play: the Stage's, or the gallery's when it is switched on.
fn stage_to_play(index: usize, tuning: &Tuning) -> Vec<Maze> {
    if tuning.debug_keys && tuning.maze.enemy_gallery {
        StageSpec::parse(GALLERY)
            .and_then(|s| s.mazes())
            .expect("the gallery file is checked by the tests")
    } else {
        stage(index)
    }
}

/// Where the Hero was last drawn in a maze, for the 2 → 3 Transition to
/// start from (`None` before any maze has been played).
#[derive(Resource, Default, Clone, Copy, Debug)]
pub struct HeroLastSeen(pub Option<Vec2>);

fn remember_hero(station: Res<Station>, mut last: ResMut<HeroLastSeen>) {
    last.0 = Some(station.runner.position());
}

/// When present, the Stage plays these mazes instead of its own (the
/// headless tests' small mazes).
#[derive(Resource, Clone, Debug)]
pub struct MazesOverride(pub Vec<Maze>);

fn spawn_stage(
    mut commands: Commands,
    tuning: Res<Tuning>,
    session: Res<Session>,
    sprites: Res<crate::sprites::Sprites>,
    over: Option<Res<MazesOverride>>,
    bank: Option<ResMut<crate::audio::AudioBank>>,
) {
    let mazes = over.map_or_else(|| stage_to_play(session.stage, &tuning), |o| o.0.clone());
    commands.insert_resource(StageRun::new(Station::timeline(&mazes)));
    commands.insert_resource(DrivenScroll(0.0));
    let mut station = Station::new(mazes);
    station.falls = session.stage == 1;
    view::spawn_view(&mut commands, &sprites, &station, &tuning);
    commands.insert_resource(Pack::new(station.maze(), 0));
    commands.insert_resource(station);
    commands.insert_resource(arc::Arc::default());
    commands.insert_resource(blackout::ArcLight::default());
    blackout::spawn(&mut commands);
    commands.insert_resource(arc_view::DrawnBolt::default());
    arc_view::spawn_pip(&mut commands, &sprites);
    commands.insert_resource(PowerUps::from_session(
        &session.power_ups,
        &tuning.maze.power_ups,
    ));
    commands.insert_resource(Misses::default());
    commands.insert_resource(chain::Chain::default());
    commands.insert_resource(crate::audio::maze::MazeMusic::default());
    if let Some(mut bank) = bank {
        let step = tuning.maze.pressure.tempo_step;
        for (song, tempo) in crate::audio::maze::tempos_to_prepare(session.stage, step) {
            bank.prepare(song, tempo);
        }
    }
}

/// The Stage's designed length is its pace time. Runs in `PostUpdate`,
/// after the kit has started the clock for the new Stage.
fn clock_counts_pace(
    tuning: Res<Tuning>,
    session: Res<Session>,
    stage: Res<StageRun>,
    station: Res<Station>,
    mut clock: ResMut<crate::kit::StageClock>,
) {
    if stage.is_added() {
        clock.designed = Station::pace_seconds(&station.mazes, session.stage, &tuning.maze);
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
pub fn stage_bonus_points(t: &tuning::MazeTuning, misses: u32) -> u64 {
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
        score.write(ScoreGained(stage_bonus_points(&tuning.maze, misses.0)));
    }
}

fn end_stage(mut commands: Commands) {
    commands.remove_resource::<Station>();
    commands.remove_resource::<arc::Arc>();
    commands.remove_resource::<blackout::ArcLight>();
    commands.remove_resource::<arc_view::DrawnBolt>();
    commands.remove_resource::<Pack>();
    commands.remove_resource::<PowerUps>();
    commands.remove_resource::<Misses>();
    commands.remove_resource::<chain::Chain>();
    commands.remove_resource::<DrivenScroll>();
    commands.remove_resource::<crate::audio::maze::MazeMusic>();
}

pub struct MazePlugin;

impl Plugin for MazePlugin {
    fn build(&self, app: &mut App) {
        app.add_message::<arc::Killed>()
            .add_message::<pressure::TileClosed>()
            .init_resource::<snaps::Snaps>();
        // The Pressure sets it; the audio plugin owns it, when there is one.
        app.init_resource::<crate::audio::MusicTempo>();
        app.init_resource::<HeroLastSeen>().add_systems(
            Update,
            remember_hero
                .run_if(cabinet_is(CABINET))
                .run_if(resource_exists::<Station>)
                .run_if(in_state(Screen::Playing)),
        );
        app.add_systems(
            OnEnter(Screen::Playing),
            spawn_stage.run_if(cabinet_is(CABINET)),
        )
        .add_systems(
            Update,
            station::drive_timeline
                .before(KitSet::Timeline)
                .run_if(cabinet_is(CABINET))
                .run_if(in_state(Screen::Playing))
                .run_if(resource_exists::<Station>)
                .run_if(resource_exists::<StageRun>)
                .run_if(resource_exists::<DrivenScroll>),
        )
        .add_systems(
            Update,
            (
                (
                    station::tick_respawn,
                    station::hold_grace,
                    chain::run_chain,
                    station::run_hero,
                    pressure::run_pressure,
                    play::run_hunters,
                    play::hit_the_hero,
                    station::run_clear,
                    play::follow_maze,
                )
                    .chain()
                    .after(KitSet::Timeline)
                    .before(KitSet::Move),
                (station::after_restart, play::send_home)
                    .chain()
                    .after(KitSet::Resolve)
                    .before(KitSet::Effects),
            )
                .run_if(cabinet_is(CABINET))
                // The Session can move to this Cabinet a frame before the
                // last one's Stage ends; wait for this Cabinet's own.
                .run_if(resource_exists::<Station>)
                .run_if(resource_exists::<Pack>)
                .run_if(resource_exists::<chain::Chain>)
                .run_if(stage_live),
        )
        .add_systems(
            Update,
            (
                (
                    arc::fire_arc,
                    snaps::catch_snaps,
                    arc::run_arc,
                    power::run_capsule,
                )
                    .chain()
                    .after(pressure::run_pressure)
                    .before(play::run_hunters),
                (power::shield_broke, arc::reset_arc)
                    .after(KitSet::Resolve)
                    .before(KitSet::Effects),
                (power::sync_shield, power::save_power_ups).after(KitSet::Effects),
            )
                .run_if(cabinet_is(CABINET))
                .run_if(resource_exists::<Station>)
                .run_if(resource_exists::<PowerUps>)
                .run_if(resource_exists::<Pack>)
                .run_if(resource_exists::<arc::Arc>)
                .run_if(resource_exists::<chain::Chain>)
                .run_if(stage_live),
        )
        .add_systems(
            Update,
            (
                arc_view::draw_bolt,
                arc_view::spawn_kill_fx,
                arc_view::run_kill_fx,
                arc_view::draw_pip,
            )
                .chain()
                .after(KitSet::Effects)
                .run_if(cabinet_is(CABINET))
                .run_if(resource_exists::<Station>)
                .run_if(resource_exists::<arc::Arc>)
                .run_if(resource_exists::<arc_view::DrawnBolt>)
                .run_if(in_state(Screen::Playing)),
        )
        .add_systems(
            Update,
            (
                juice::flash_on_fire,
                juice::spawn_motes,
                juice::run_motes,
                juice::draw_cracks,
                juice::shake_on_life_lost.before(KitSet::Effects),
                snaps::hold_for_snaps.after(KitSet::Effects),
            )
                .after(KitSet::Resolve)
                .run_if(cabinet_is(CABINET))
                .run_if(resource_exists::<Station>)
                .run_if(resource_exists::<arc::Arc>)
                .run_if(in_state(Screen::Playing)),
        )
        .add_systems(
            Update,
            (station_view::rebuild_overlay, station_view::draw_overlay)
                .chain()
                .after(KitSet::Effects)
                .run_if(cabinet_is(CABINET))
                .run_if(resource_exists::<Station>)
                .run_if(in_state(Screen::Playing)),
        )
        .add_systems(
            Update,
            (
                view::rebuild,
                view::spawn_hunter_views,
                view::sync_maze,
                view::draw_closing,
                view::draw_pressure,
                view::draw_hero,
                view::draw_hunters,
                blackout::spawn_eyes,
                blackout::tint_specks,
                blackout::draw_blackout,
                view::draw_strip,
                view::draw_chain,
                view::draw_wipe,
            )
                .chain()
                .after(KitSet::Effects)
                .run_if(cabinet_is(CABINET))
                .run_if(resource_exists::<Station>)
                .run_if(resource_exists::<Pack>)
                .run_if(resource_exists::<chain::Chain>)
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
            station::cue_music
                .run_if(cabinet_is(CABINET))
                .run_if(resource_exists::<Station>)
                .run_if(resource_exists::<crate::audio::maze::MazeMusic>)
                .run_if(in_state(Screen::Playing)),
        )
        .add_systems(
            PostUpdate,
            clock_counts_pace
                .run_if(cabinet_is(CABINET))
                .run_if(in_state(Screen::Playing))
                .run_if(resource_exists::<StageRun>)
                .run_if(resource_exists::<Station>),
        )
        .add_systems(OnExit(Screen::Playing), end_stage);
    }
}

#[cfg(test)]
pub(crate) mod play_tests;
#[cfg(test)]
mod stage_checks;
#[cfg(test)]
mod station_tests;
