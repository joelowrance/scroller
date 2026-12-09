//! Cabinet 2: HEADLONG, the top-down driver. Design:
//! `docs/cabinets/2-driver.md`.
//!
//! Until the thrust flier is removed (#206), this plays as Cabinet 2 only
//! when `driver.enabled` is set (`?driver` on the web URL); see
//! [`driver_on`].
//!
//! - `road.rs`: a Stage file's road and its shape at any distance.
//! - `drive.rs`: how the Kestrel drives (no Bevy).
//! - `kestrel.rs`: the Kestrel in play: controls, crashes, the finish.
//! - `view.rs`: drawing the road with slice F1's art.
//! - `sound.rs`: the Kestrel's engine and driving sounds.
//! - `traffic.rs`: Runabouts, Haulers and Swervers.
//! - `contact.rs`: the Kestrel touching a car.
//! - `shave.rs`: Shaves and their chain.
//! - `boost.rs`: Boost cells and Charged.
//! - `supplies.rs`: the tank, Boost cells, Power-ups and score sums (no
//!   Bevy); `pickups.rs`: fuel, pickups, Power-ups, the Relay refill and
//!   scoring in play; `hud.rs`: the fuel gauge, Boost pips and chain popup.
//! - `hazards.rs`: the Static that stands on the road: Sparks, Arcs, Roots
//!   and Snarls, and a Charged Kestrel smashing them.
//! - `static_cars.rs`: the Static's cars, Hounds and Sowers, and wrecking
//!   them.
//! - `autopilot.rs`: drives for `?autopilot`, the Stage tests and the demo.
//!
//! **Placing things on the road.** Anything that sits on or drives along
//! the road carries a [`RoadPos`]: its distance along the road and its
//! screen x. [`view::place_on_road`] sets its `Transform` from the
//! [`RoadCamera`] every frame, so the slices that add traffic, the Static
//! and pickups only move `RoadPos`.
//!
//! **The kit.** Lives, hit-stop, the Shield and the restart are the kit's:
//! a crash is a [`HeroStruck`](crate::kit::HeroStruck). The kit's timeline
//! doesn't scroll by itself here ([`DrivenScroll`] is 0); its position is
//! set to the Kestrel's distance, for the Stage clock and the Relays, which
//! are its Restart Points.

use bevy::prelude::*;

use super::cabinet_is;
use crate::flow::Screen;
use crate::kit::timeline::{RestartPoint, SpeedKey};
use crate::kit::{DrivenScroll, KitSet, StageRun, StageTimeline, stage_live};
use crate::run::Session;
use crate::sprites::Sprites;
use crate::tuning::Tuning;

pub mod autopilot;
pub mod boost;
pub mod contact;
pub mod drive;
pub mod hazards;
pub mod hud;
pub mod kestrel;
pub mod pickups;
pub mod road;
pub mod shave;
pub mod sound;
pub mod static_cars;
pub mod supplies;
pub mod traffic;
pub mod tuning;
pub mod view;

#[cfg(test)]
mod stage_checks;
#[cfg(test)]
mod tests;

use road::Road;

/// This Cabinet's place in the Run.
pub const CABINET: usize = 1;

/// The Stage files: The Salt and The Spire Road.
const STAGES: [&str; 2] = [
    include_str!("../../../assets/stages/road-1.ron"),
    include_str!("../../../assets/stages/road-2.ron"),
];

/// The debug gallery road: one of each kind of the Static.
const GALLERY: &str = include_str!("../../../assets/stages/road-gallery.ron");

/// Whether Cabinet 2 is the driver rather than the thrust flier.
pub fn driver_on(tuning: Option<Res<Tuning>>) -> bool {
    tuning.is_some_and(|t| t.driver.enabled)
}

/// Whether Cabinet 2 is the thrust flier (the default until #206 swaps).
pub fn flier_on(tuning: Option<Res<Tuning>>) -> bool {
    !driver_on(tuning)
}

/// The Stage's road, or the gallery road when `?debug&gallery` is on.
pub fn stage_road(stage: usize, tuning: &Tuning) -> Road {
    let r = &tuning.driver.road;
    let file = if tuning.debug_keys && tuning.driver.enemy_gallery {
        GALLERY
    } else {
        STAGES[stage.min(1)]
    };
    Road::parse(file, r.lane_width, r.min_taper).expect("Cabinet 2 road files must be valid")
}

/// When present, the Stage is driven on this road instead of its own (the
/// headless tests' short road).
#[derive(Resource, Clone, Debug)]
pub struct RoadOverride(pub Road);

/// Where the camera is: the Kestrel's distance along the road and its
/// height on screen. Screen y of a road distance `d` is
/// `screen_y + (d - distance)`.
#[derive(Resource, Clone, Copy, Debug, Default, PartialEq)]
pub struct RoadCamera {
    pub distance: f32,
    pub screen_y: f32,
}

impl RoadCamera {
    pub fn screen_y_of(&self, distance: f32) -> f32 {
        self.screen_y + (distance - self.distance)
    }
}

/// A thing on the road: how far along, and its screen x.
#[derive(Component, Clone, Copy, Debug, Default, PartialEq)]
pub struct RoadPos {
    pub distance: f32,
    pub x: f32,
}

/// Where the Kestrel comes back after a lost life with the Restart Point
/// at `point`: `relay.respawn_offset` past a Relay, or the start line itself.
pub fn respawn_distance(point: f32, road: &Road, tuning: &Tuning) -> f32 {
    if point <= 0.0 {
        0.0
    } else {
        (point + tuning.driver.relay.respawn_offset).min(road.finish)
    }
}

/// The kit's timeline for a road: as long as the finish, its speed the
/// reference speed so the Stage clock knows the designed time, and a
/// Restart Point at each Relay, so passing under one makes it the Restart
/// Point. The Kestrel comes back in the middle lane, a little past it
/// ([`respawn_distance`]).
pub fn timeline(road: &Road, tuning: &Tuning) -> StageTimeline {
    let t = &tuning.driver;
    let point = |at: f32| RestartPoint {
        at,
        hero: (
            road.middle_lane_x(respawn_distance(at, road, tuning)),
            t.camera.y_cruise,
        ),
    };
    let mut restart_points = vec![point(0.0)];
    restart_points.extend(road.relays.iter().map(|&r| point(r.min(road.finish))));
    StageTimeline {
        length: road.finish,
        speed: vec![SpeedKey {
            from: 0.0,
            speed: t.road.reference_speed,
        }],
        restart_points,
        spawns: Vec::new(),
    }
}

fn spawn_stage(
    mut commands: Commands,
    tuning: Res<Tuning>,
    session: Res<Session>,
    sprites: Res<Sprites>,
    mut images: ResMut<Assets<Image>>,
    over: Option<Res<RoadOverride>>,
) {
    let road = over.map_or_else(|| stage_road(session.stage, &tuning), |o| o.0.clone());
    commands.insert_resource(StageRun::new(timeline(&road, &tuning)));
    commands.insert_resource(DrivenScroll(0.0));
    let supplies = pickups::Supplies::new(&session, &tuning);
    let max_cells = supplies.power.max_cells(&tuning.driver);
    commands.insert_resource(boost::Boost::holding(&tuning.driver, max_cells));
    commands.insert_resource(shave::Chain::default());
    commands.insert_resource(traffic::TrafficCursor::default());
    commands.insert_resource(autopilot::AutoWants::default());
    commands.insert_resource(static_cars::HoundCursor::default());
    let car = drive::Car::new(0.0, road.middle_lane_x(0.0), &tuning.driver);
    commands.insert_resource(RoadCamera {
        distance: car.distance,
        screen_y: car.screen_y,
    });
    kestrel::spawn_kestrel(&mut commands, &tuning, &sprites, car);
    view::spawn_road(
        &mut commands,
        &road,
        session.stage,
        &sprites,
        &mut images,
        &tuning,
        Screen::Playing,
    );
    hazards::spawn_hazards(&mut commands, &sprites, &road);
    pickups::spawn_pickups(&mut commands, &sprites, &road, &tuning);
    hud::spawn_hud(&mut commands);
    commands.insert_resource(supplies);
    commands.insert_resource(road);
}

/// The Kestrel as last seen in play, so the 2 → 3 Cabinet Transition can
/// start from the same spot. `None` before any driving.
#[derive(Resource, Clone, Copy, Debug, Default)]
pub struct KestrelLastSeen(pub Option<drive::Car>);

fn remember_kestrel(kestrel: Query<&kestrel::Kestrel>, mut last: ResMut<KestrelLastSeen>) {
    if let Ok(kestrel) = kestrel.single() {
        last.0 = Some(kestrel.0);
    }
}

fn end_stage(mut commands: Commands) {
    commands.remove_resource::<Road>();
    commands.remove_resource::<RoadCamera>();
    commands.remove_resource::<view::RoadArt>();
    commands.remove_resource::<DrivenScroll>();
    commands.remove_resource::<boost::Boost>();
    commands.remove_resource::<shave::Chain>();
    commands.remove_resource::<traffic::TrafficCursor>();
    commands.remove_resource::<static_cars::HoundCursor>();
    commands.remove_resource::<pickups::Supplies>();
    commands.remove_resource::<autopilot::AutoWants>();
}

/// Play's [`view::place_on_road`]. The 2 → 3 Transition runs that system
/// too, so play orders against this set rather than the function, which
/// would be ambiguous.
#[derive(SystemSet, Clone, Debug, PartialEq, Eq, Hash)]
struct PlaceOnRoad;

pub struct DriverPlugin;

impl Plugin for DriverPlugin {
    fn build(&self, app: &mut App) {
        app.add_message::<hud::Shaved>()
            .init_resource::<KestrelLastSeen>()
            .add_message::<static_cars::Wreck>()
            .add_systems(
                OnEnter(Screen::Playing),
                spawn_stage.run_if(cabinet_is(CABINET)).run_if(driver_on),
            )
            .add_systems(
                PostUpdate,
                remember_kestrel
                    .run_if(in_state(Screen::Playing))
                    .run_if(cabinet_is(CABINET)),
            )
            .add_systems(
                Update,
                (
                    (
                        autopilot::drive,
                        boost::burn,
                        kestrel::drive,
                        static_cars::hunt,
                        static_cars::hounds,
                        traffic::wake,
                        traffic::drive,
                        static_cars::sowers,
                        static_cars::animate,
                        contact::touch_cars,
                        static_cars::shoved_into,
                        static_cars::wreck,
                        shave::shaves,
                        view::place_on_road.in_set(PlaceOnRoad),
                        view::draw_road,
                    )
                        .chain()
                        .after(KitSet::Timeline)
                        .before(KitSet::Move),
                    (
                        kestrel::after_restart,
                        view::reset_after_restart,
                        traffic::reset_after_restart,
                        static_cars::reset_after_restart,
                        shave::reset_after_restart,
                    )
                        .chain()
                        .after(KitSet::Resolve)
                        .before(KitSet::Effects),
                    view::knock_cones.after(kestrel::drive).before(PlaceOnRoad),
                    hazards::smash
                        .after(KitSet::Collide)
                        .before(KitSet::Effects),
                    (
                        hazards::age_sparks,
                        hazards::cycle_arcs,
                        hazards::grow_roots,
                        static_cars::hulks,
                    )
                        .after(kestrel::drive)
                        .before(PlaceOnRoad),
                    (hazards::reset_after_restart, pickups::after_restart)
                        .after(KitSet::Resolve)
                        .before(KitSet::Effects),
                    (
                        pickups::burn_fuel,
                        pickups::collect,
                        pickups::score_distance,
                        pickups::score_finish,
                    )
                        .after(kestrel::drive)
                        .before(PlaceOnRoad),
                    (pickups::shield_spent, pickups::spin)
                        .chain()
                        .after(KitSet::Resolve)
                        .before(KitSet::Effects),
                    (
                        pickups::sync_power_ups,
                        hud::show_supplies,
                        hud::spawn_popups,
                        hud::rise_popups,
                    )
                        .after(KitSet::Effects),
                    sound::kestrel_sounds
                        .after(view::knock_cones)
                        .after(kestrel::after_restart),
                    (view::relay_lamps, view::hide_fallen_cones).after(PlaceOnRoad),
                )
                    .run_if(cabinet_is(CABINET))
                    .run_if(driver_on)
                    // The Session moves to this Cabinet one frame before
                    // Cabinet 1's Stage ends; wait for this Cabinet's own.
                    .run_if(resource_exists::<Road>)
                    .run_if(stage_live),
            )
            .add_systems(OnExit(Screen::Playing), end_stage);
    }
}
