//! Cabinet 3: BREACH LINE, the twin-stick arena. Design:
//! `docs/cabinets/3-arena.md`.
//!
//! - `grid.rs`: an arena as plain data, parsed from the Stage file: tiles,
//!   the cage pad, Breaches and surges, sliding, clear lines and shortest
//!   paths.
//! - `sim.rs`: the arena in play as plain data with a step function: the
//!   Hero and its darts, surges and Breaches, the enemies, lost lives, the
//!   clear and the cage ride.
//! - `enemies/`: what every enemy has, and each kind's rule.
//! - `play.rs`: the Bevy side: feeding the sim the controls, and turning
//!   its events into score, sounds, the kit's lost lives and juice.
//! - `power_ups.rs`: Spread, Rapid and the Ward, and the capsules, as plain
//!   data the sim steps; `power_view.rs` draws them.
//! - `view.rs`: drawing it all with slice F's sprites,
//!   the arena strip, pop-ups and banners.
//! - `autopilot.rs`: a stand-in that plays for `?autopilot`, the demo and
//!   the tests (slice E replaces it).
//!
//! **Cabinet 3 for everyone since #272's step 4.** `arena.enabled` off
//! (`?arena=0`) still plays UNDERFIELD, until step 5 removes it.
//!
//! **The kit.** Lives, hit-stop and the restart are the kit's: a touch is a
//! [`HeroStruck`](crate::kit::HeroStruck). The kit's timeline is the
//! Stage's arenas, one unit each (see [`sim::Sim::mark`]).

use bevy::prelude::*;

use super::cabinet_is;
use crate::cabinets::{LifeLost, ScoreGained, StageCleared};
use crate::flow::Screen;
use crate::kit::{DrivenScroll, KitSet, StageRun, stage_live};
use crate::run::Session;
use crate::tuning::Tuning;

pub mod autopilot;
pub mod blowout;
pub mod enemies;
pub mod grid;
pub mod play;
pub mod power_ups;
pub mod power_view;
pub mod rescue_view;
pub mod sim;
pub mod strays;
pub mod tuning;
pub mod view;

use grid::{Layout, StageSpec};
use play::Arena;

/// This Cabinet's place in the Run.
pub const CABINET: usize = 2;

/// The Stage files: the Holding Pits and the Root Halls.
pub const STAGES: [&str; 2] = [
    include_str!("../../../assets/stages/arena-1.ron"),
    include_str!("../../../assets/stages/arena-2.ron"),
];

/// The debug gallery: one arena with every enemy kind, played instead of
/// the Stage with `?debug&gallery&arena`.
pub const GALLERY: &str = include_str!("../../../assets/stages/arena-gallery.ron");

/// Run condition: Cabinet 3 is BREACH LINE, not UNDERFIELD.
pub fn arena_on(tuning: Res<Tuning>) -> bool {
    tuning.arena.enabled
}

/// Run condition: Cabinet 3 is still UNDERFIELD.
pub fn tunneler_on(tuning: Res<Tuning>) -> bool {
    !tuning.arena.enabled
}

/// A Stage's arenas.
pub fn stage(index: usize) -> Vec<Layout> {
    StageSpec::parse(STAGES[index.min(1)])
        .and_then(|s| s.layouts())
        .expect("Cabinet 3 Stage files are checked by the tests")
}

/// The arenas to play: the Stage's, or the gallery's when it's switched on.
fn stage_to_play(index: usize, tuning: &Tuning) -> Vec<Layout> {
    if tuning.debug_keys && tuning.arena.enemy_gallery {
        StageSpec::parse(GALLERY)
            .and_then(|s| s.layouts())
            .expect("the gallery file is checked by the tests")
    } else {
        stage(index)
    }
}

/// When present, the Stage plays these arenas instead of its own (the
/// headless tests' small arenas).
#[derive(Resource, Clone, Debug)]
pub struct ArenasOverride(pub Vec<Layout>);

fn spawn_stage(
    mut commands: Commands,
    tuning: Res<Tuning>,
    sprites: Res<crate::sprites::Sprites>,
    session: Res<Session>,
    over: Option<Res<ArenasOverride>>,
) {
    let t = &tuning.arena;
    let arenas = over.map_or_else(|| stage_to_play(session.stage, &tuning), |o| o.0.clone());
    let factor = t.stage.speed_factor(session.stage);
    commands.insert_resource(StageRun::new(play::timeline(&arenas)));
    commands.insert_resource(DrivenScroll(0.0));
    let power = power_ups::PowerUps::from_session(&session.power_ups, &t.power_ups);
    let arena = Arena(sim::Sim::new(arenas, factor).with_power(power));
    view::spawn_view(&mut commands, &sprites, &arena.0, &tuning);
    commands.insert_resource(arena);
    commands.insert_resource(view::Juice::default());
    commands.insert_resource(rescue_view::RescueJuice::default());
    rescue_view::spawn_strip(&mut commands, &sprites);
    commands.insert_resource(Misses::default());
    commands.insert_resource(StraysCarried::default());
    commands.insert_resource(crate::audio::arena::ArenaMusic);
    commands.insert_resource(crate::input::FreeAim);
    commands.insert_resource(crate::audio::RunOutCue::default());
}

/// The Stage's designed length is its pace time: the pars plus each
/// arena's clear, ride and walk to the cage. Runs in `PostUpdate`, after
/// the kit has started the clock for the new Stage.
fn clock_counts_pace(
    tuning: Res<Tuning>,
    stage: Res<StageRun>,
    arena: Res<Arena>,
    mut clock: ResMut<crate::kit::StageClock>,
) {
    if stage.is_added() {
        clock.designed = pace_seconds(&arena.0.arenas, &tuning.arena);
    }
}

/// Seconds a Stage takes at pace (the doc's Stage tables).
pub fn pace_seconds(arenas: &[Layout], t: &tuning::ArenaTuning) -> f32 {
    let per_arena = t.clear.banner_seconds + t.clear.ride_seconds + t.stage.walk_seconds;
    arenas.iter().map(|a| a.par + per_arena).sum()
}

/// The Strays the cages have carried out in the Stage being played (or
/// last played): the 3 → 4 Transition shows Stage 2's coming out at the
/// Spire's foot. Counted as each cage goes, so it holds every Stray in it,
/// the ones that walked in by themselves after a clear too.
#[derive(Resource, Default, Clone, Copy, Debug, PartialEq, Eq)]
pub struct StraysCarried(pub u32);

/// Each cage's Strays, as it goes.
fn count_carried(
    arena: Res<Arena>,
    mut happened: MessageReader<play::Happened>,
    mut carried: ResMut<StraysCarried>,
) {
    for play::Happened(event) in happened.read() {
        if *event == sim::Event::RideStarted {
            let aboard = arena
                .0
                .strays
                .iter()
                .filter(|s| s.state == strays::StrayState::Aboard)
                .count();
            carried.0 += aboard as u32;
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
pub fn stage_bonus_points(t: &tuning::ArenaTuning, misses: u32) -> u64 {
    t.score.stage_clear + if misses == 0 { t.score.no_miss } else { 0 }
}

/// The Stage clear and no-miss bonuses, paid as the Stage clears (before
/// the flow saves the score and shows the Stage Card).
fn stage_bonus(
    tuning: Res<Tuning>,
    misses: Res<Misses>,
    mut cleared: MessageReader<StageCleared>,
    mut score: MessageWriter<ScoreGained>,
) {
    if cleared.read().count() > 0 {
        score.write(ScoreGained(stage_bonus_points(&tuning.arena, misses.0)));
    }
}

fn end_stage(mut commands: Commands) {
    commands.remove_resource::<Arena>();
    commands.remove_resource::<view::Juice>();
    commands.remove_resource::<rescue_view::RescueJuice>();
    commands.remove_resource::<Misses>();
    commands.remove_resource::<DrivenScroll>();
    commands.remove_resource::<crate::audio::arena::ArenaMusic>();
    commands.remove_resource::<crate::input::FreeAim>();
    commands.remove_resource::<crate::audio::RunOutCue>();
}

pub struct ArenaPlugin;

impl Plugin for ArenaPlugin {
    fn build(&self, app: &mut App) {
        app.add_message::<play::Happened>()
            .init_resource::<StraysCarried>()
            .add_systems(
                Update,
                count_carried
                    .run_if(cabinet_is(CABINET))
                    .run_if(resource_exists::<Arena>)
                    .run_if(in_state(Screen::Playing)),
            )
            .add_systems(
                OnEnter(Screen::Playing),
                spawn_stage.run_if(cabinet_is(CABINET)).run_if(arena_on),
            )
            .add_systems(
                Update,
                play::drive_timeline
                    .before(KitSet::Timeline)
                    .run_if(cabinet_is(CABINET))
                    .run_if(in_state(Screen::Playing))
                    .run_if(resource_exists::<Arena>)
                    .run_if(resource_exists::<StageRun>)
                    .run_if(resource_exists::<DrivenScroll>),
            )
            .add_systems(
                Update,
                (
                    play::run_arena.after(KitSet::Timeline).before(KitSet::Move),
                    (play::after_restart, play::hold_grace, play::save_power_ups)
                        .chain()
                        .after(KitSet::Resolve)
                        .before(KitSet::Effects),
                )
                    .run_if(cabinet_is(CABINET))
                    // The Session can move to this Cabinet a frame before the
                    // last one's Stage ends; wait for this Cabinet's own.
                    .run_if(resource_exists::<Arena>)
                    .run_if(stage_live),
            )
            .add_systems(
                Update,
                (
                    play::shake_on_life_lost,
                    play::cue_music,
                    view::rebuild,
                    view::draw_arena,
                    view::draw_hero,
                    view::draw_enemies,
                    view::draw_darts,
                    view::draw_globs,
                    view::draw_wires,
                    view::draw_strip,
                    view::spawn_pop_ups,
                    view::run_pop_ups,
                    view::draw_banners,
                    view::draw_curtain,
                    view::draw_crosshair,
                    rescue_view::take_events,
                    rescue_view::draw_ring,
                    rescue_view::draw_strays,
                    rescue_view::draw_strip,
                )
                    .chain()
                    .after(KitSet::Effects)
                    .run_if(cabinet_is(CABINET))
                    .run_if(resource_exists::<Arena>)
                    .run_if(resource_exists::<view::Juice>)
                    .run_if(resource_exists::<rescue_view::RescueJuice>)
                    .run_if(in_state(Screen::Playing)),
            )
            .add_systems(
                Update,
                (
                    power_view::draw_capsules,
                    power_view::draw_carriers,
                    power_view::draw_ward,
                    power_view::medal_pop_ups,
                )
                    .after(view::draw_enemies)
                    .run_if(cabinet_is(CABINET))
                    .run_if(resource_exists::<Arena>)
                    .run_if(resource_exists::<view::Juice>)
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
                PostUpdate,
                clock_counts_pace
                    .run_if(cabinet_is(CABINET))
                    .run_if(in_state(Screen::Playing))
                    .run_if(resource_exists::<StageRun>)
                    .run_if(resource_exists::<Arena>),
            )
            .add_systems(OnExit(Screen::Playing), end_stage);
    }
}

#[cfg(test)]
mod art_tests;
#[cfg(test)]
mod play_tests;
#[cfg(test)]
mod power_tests;
#[cfg(test)]
mod sim_tests;
#[cfg(test)]
mod stage_checks;
