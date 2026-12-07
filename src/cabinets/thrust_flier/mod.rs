//! Cabinet 2: UPDRAFT, the thrust-and-gravity flier.
//! Design: `docs/cabinets/2-thrust-flier.md`.
//!
//! - `cavern.rs`: the Stage file's cavern, its geometry and the camera.
//! - `flight.rs`: the flight model (no Bevy), and `autopilot.rs`, which
//!   flies a Stage's route by it.
//! - `wren.rs`: the Wren in play; `view.rs`: drawing the cavern and the
//!   fuel gauge.
//! - `power_ups.rs`: F, T and S, kept in the Save; `miners.rs`: Miners and
//!   the Stage's points.
//! - `stage_checks.rs`: tests that hold The Flue and The Sink to the doc.
//! - `enemies/`: the Static.
//!
//! The kit still runs lives, hit-stop, the Shield and the restart: a crash
//! is a [`HeroStruck`](crate::kit::HeroStruck), and on
//! [`StageRestarted`](crate::kit::StageRestarted) the Wren goes back to its
//! Restart Pad. The kit's timeline does not scroll here ([`DrivenScroll`]
//! is 0); its position is set to how far the Wren has got, for the Stage
//! clock, and the Stage clears by landing on the Exit Pad.
//!
//! **Screen space and cavern space.** The cavern and anything placed in it
//! for good (Pads, Miners, vents) are children of the `CavernView` root and
//! use cavern space. Things the kit moves with a `Velocity` (shots, the
//! Static) live in screen space like every other Cabinet's, and carry
//! [`InCavern`] so the camera shifts them as it moves.

use bevy::prelude::*;

use super::cabinet_is;
use crate::flow::Screen;
use crate::kit::timeline::{RestartPoint, SpeedKey};
use crate::kit::{
    DrivenScroll, KitSet, SpawnRequested, StageRestarted, StageRun, StageTimeline, stage_live,
};
use crate::run::Session;
use crate::sprites::Sprites;
use crate::tuning::Tuning;

pub mod autopilot;
pub mod cavern;
pub mod enemies;
pub mod flight;
pub mod miners;
pub mod palette;
pub mod power_ups;
mod rock_art;
pub mod sound;
#[cfg(test)]
mod stage_checks;
pub mod tuning;
pub mod view;
pub mod wren;

#[cfg(test)]
mod tests;

use cavern::{Cavern, CavernCamera};
use miners::StageScore;
use power_ups::{PowerUps, Taken};
use wren::{WrenEngine, WrenLanded};

/// This Cabinet's place in the Run.
pub const CABINET: usize = 1;

/// The Stage files: The Flue (the climb) and The Sink (the descent).
const STAGES: [&str; 2] = [
    include_str!("../../../assets/stages/2-1.ron"),
    include_str!("../../../assets/stages/2-2.ron"),
];

/// A small cavern with one of everything, quick to fly: the headless tests
/// play it instead of a Stage.
#[cfg(test)]
const TEST_CAVERN: &str = include_str!("../../../assets/stages/2-flight.ron");

/// The reference pace the Stage clock is designed against (doc, "Stage
/// files"): 30 px/s along the route, plus this long for each landing.
pub const PACE_SPEED: f32 = 30.0;
pub const PACE_LANDING_SECONDS: f32 = 4.0;

/// Kept in screen space but placed in the cavern: the camera shifts it.
#[derive(Component, Clone, Copy, Debug, Default)]
pub struct InCavern;

/// The debug enemy gallery: every kind of the Static along one climb.
pub(crate) const GALLERY: &str = include_str!("../../../assets/stages/2-static.ron");

/// How the Stage last looked, for the 2 → 3 Transition, which starts from
/// it: the camera, and the Wren in cavern space.
#[derive(Resource, Clone, Copy, Debug, Default, PartialEq)]
pub struct WrenLastSeen {
    pub camera: f32,
    pub at: Vec2,
}

/// How a Stage starts: the camera, and the Wren landed on the Launch Pad
/// (cavern space), as play first shows it. The 1 → 2 Transition ends on it.
pub fn launch_view(cavern: &Cavern, t: &tuning::ThrustFlierTuning) -> (CavernCamera, Vec2) {
    let pad = cavern.pads[cavern.launch_pad()];
    let at = Vec2::new(pad.centre(), pad.top + t.wren.underside);
    (
        CavernCamera(CavernCamera::clamped(at.y, cavern.height())),
        at,
    )
}

pub fn stage_cavern(stage: usize) -> Cavern {
    Cavern::parse(stage_text(stage)).expect("Cabinet 2 Stage files must be valid")
}

/// A Stage's cavern file, for the 2 → 3 Transition, which draws the Sink
/// with its walls carried on below.
pub fn stage_text(stage: usize) -> &'static str {
    STAGES[stage.min(1)]
}

#[cfg(test)]
pub fn test_cavern() -> Cavern {
    Cavern::parse(TEST_CAVERN).expect("the test cavern must be valid")
}

/// When present, the Stage is flown in this cavern instead of its own: the
/// test cavern in the headless tests. The enemy gallery, when it is
/// switched on, still wins.
#[derive(Resource, Clone, Debug)]
pub struct CavernOverride(pub Cavern);

/// The enemy gallery when it is switched on (`?debug&gallery`), else the
/// override if there is one, else the Session's Stage.
pub fn cavern_for(stage: usize, tuning: &Tuning, over: Option<&CavernOverride>) -> Cavern {
    if tuning.debug_keys && tuning.thrust_flier.enemy_gallery {
        Cavern::parse(GALLERY).expect("Cabinet 2 enemy gallery must be valid")
    } else if let Some(o) = over {
        o.0.clone()
    } else {
        stage_cavern(stage)
    }
}

/// Seconds a Stage should take at the reference pace.
pub fn designed_seconds(cavern: &Cavern) -> f32 {
    let landings = cavern
        .route
        .iter()
        .filter(|&&p| autopilot::landing_pad(cavern, p).is_some())
        .count();
    cavern.route_length() / PACE_SPEED + landings as f32 * PACE_LANDING_SECONDS
}

/// A timeline that never scrolls by itself, as long as the route, so the
/// kit's Stage clock reads the Wren's progress and the designed time.
fn timeline(cavern: &Cavern) -> StageTimeline {
    let length = cavern.route_length().max(1.0);
    StageTimeline {
        length,
        speed: vec![SpeedKey {
            from: 0.0,
            speed: length / designed_seconds(cavern).max(1.0),
        }],
        restart_points: vec![RestartPoint {
            at: 0.0,
            hero: (0.0, 0.0),
        }],
        spawns: Vec::new(),
    }
}

fn spawn_stage(
    mut commands: Commands,
    tuning: Res<Tuning>,
    session: Res<Session>,
    sprites: Res<Sprites>,
    mut images: ResMut<Assets<Image>>,
    cavern_override: Option<Res<CavernOverride>>,
    mut spawns: MessageWriter<SpawnRequested>,
) {
    let cavern = cavern_for(session.stage, &tuning, cavern_override.as_deref());
    let power = PowerUps::from_session(&session.power_ups, &tuning.thrust_flier);
    let engine = power.engine(&tuning.thrust_flier);
    let launch = cavern.pads[cavern.launch_pad()];
    let camera = CavernCamera(CavernCamera::clamped(launch.top, cavern.height()));
    commands.insert_resource(StageRun::new(timeline(&cavern)));
    commands.insert_resource(DrivenScroll(0.0));
    commands.insert_resource(WrenEngine(engine));
    view::spawn_cavern(&mut commands, &sprites, &mut images, &cavern);
    view::spawn_gauge(&mut commands);
    wren::spawn_wren(&mut commands, &sprites, &cavern, &tuning, engine);
    request_spawns(&cavern, camera, &mut spawns);
    let taken = Taken(vec![false; cavern.spawns.len()]);
    power_ups::spawn_capsules(
        &mut commands,
        &sprites,
        tuning.kit.capsule_frame_seconds,
        &cavern,
        camera,
        &taken,
    );
    miners::spawn_miners(&mut commands, &sprites, &cavern);
    commands.insert_resource(StageScore::new(&cavern));
    commands.insert_resource(taken);
    commands.insert_resource(power);
    commands.insert_resource(camera);
    commands.insert_resource(cavern);
}

/// Asks for everything the Stage file places, at its screen position under
/// the camera: at the start, and again after a lost life (the kit clears
/// enemies and pickups then). Each kind's owner spawns it with [`InCavern`].
/// Power-up capsules are `power_ups.rs`'s own, since a taken one stays taken.
fn request_spawns(cavern: &Cavern, camera: CavernCamera, out: &mut MessageWriter<SpawnRequested>) {
    let capsule = |kind: &str| kind.starts_with(power_ups::KIND_PREFIX);
    for s in cavern.spawns.iter().filter(|s| !capsule(&s.kind)) {
        let at = camera.to_screen(cavern.corner(s.at.0, s.at.1));
        out.write(SpawnRequested {
            kind: s.kind.clone(),
            pos: at,
            params: s.params.clone(),
        });
    }
}

fn respawn_after_restart(
    cavern: Res<Cavern>,
    camera: Res<CavernCamera>,
    mut restarted: MessageReader<StageRestarted>,
    mut spawns: MessageWriter<SpawnRequested>,
) {
    if restarted.read().count() > 0 {
        request_spawns(&cavern, *camera, &mut spawns);
    }
}

fn end_stage(mut commands: Commands) {
    commands.remove_resource::<Cavern>();
    commands.remove_resource::<CavernCamera>();
    commands.remove_resource::<WrenEngine>();
    commands.remove_resource::<DrivenScroll>();
    commands.remove_resource::<PowerUps>();
    commands.remove_resource::<Taken>();
    commands.remove_resource::<StageScore>();
}

pub struct ThrustFlierPlugin;

impl Plugin for ThrustFlierPlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins(enemies::StaticPlugin)
            .add_message::<WrenLanded>()
            .init_resource::<WrenLastSeen>()
            // Any screen: the Cabinet Transitions draw caverns too.
            .add_systems(
                PostUpdate,
                view::place_far_rock.before(bevy::transform::TransformSystems::Propagate),
            )
            .add_systems(
                OnEnter(Screen::Playing),
                spawn_stage
                    .run_if(cabinet_is(CABINET))
                    .run_if(crate::cabinets::driver::flier_on),
            )
            .add_systems(
                Update,
                (
                    (wren::fly, wren::follow, view::place_cavern)
                        .chain()
                        .after(KitSet::Timeline)
                        .before(KitSet::Move),
                    wren::stop_shots_at_rock
                        .after(KitSet::Move)
                        .before(KitSet::Collide),
                    (
                        power_ups::collect,
                        power_ups::shield_spent,
                        wren::after_resolve,
                        respawn_after_restart,
                        power_ups::respawn_after_restart,
                    )
                        .chain()
                        .after(KitSet::Resolve)
                        .before(KitSet::Effects),
                    (view::animate, view::show_fuel, power_ups::apply).after(KitSet::Effects),
                    // Before the Static's dust drifts and is placed.
                    wren::pad_dust.after(wren::follow).before(KitSet::Move),
                    sound::wren_sounds.after(wren::fly).before(KitSet::Move),
                    power_ups::bob.after(wren::follow).before(KitSet::Move),
                )
                    .run_if(cabinet_is(CABINET))
                    .run_if(crate::cabinets::driver::flier_on)
                    // The Session moves to this Cabinet one frame before
                    // Cabinet 1's Stage ends; wait for this Cabinet's own.
                    .run_if(resource_exists::<Cavern>)
                    .run_if(stage_live),
            )
            .add_systems(
                Update,
                // Before the flow, which saves the score when the Stage clears.
                miners::score
                    .after(wren::follow)
                    .before(crate::flow::FlowSet)
                    .run_if(cabinet_is(CABINET))
                    .run_if(crate::cabinets::driver::flier_on)
                    .run_if(resource_exists::<StageScore>)
                    .run_if(stage_live),
            )
            .add_systems(
                Update,
                miners::count_misses
                    .before(miners::score)
                    .run_if(cabinet_is(CABINET))
                    .run_if(crate::cabinets::driver::flier_on)
                    .run_if(resource_exists::<StageScore>)
                    .run_if(in_state(Screen::Playing)),
            )
            .add_systems(OnExit(Screen::Playing), end_stage);
    }
}
