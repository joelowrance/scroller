//! The driver in a headless App: starting a Stage, crashing into the
//! median's point and coming back at the Relay, and crossing the finish.

use std::time::Duration;

use bevy::state::app::StatesPlugin;
use bevy::time::TimeUpdateStrategy;

use super::kestrel::Kestrel;
use super::*;
use crate::cabinets::{LifeLost, ScoreGained, StageCleared};
use crate::display::GameCamera;
use crate::flow::Paused;
use crate::input::{Button, Controls};
use crate::kit::KitPlugin;
use crate::sprites::Sprites;

const DT: f32 = 1.0 / 60.0;

#[derive(Resource, Default)]
struct Log {
    cleared: usize,
    lost: usize,
}

fn log(
    mut log: ResMut<Log>,
    mut cleared: MessageReader<StageCleared>,
    mut lost: MessageReader<LifeLost>,
) {
    log.cleared += cleared.read().count();
    log.lost += lost.read().count();
}

fn tuning() -> Tuning {
    let mut t = Tuning {
        debug_keys: false,
        ..Tuning::default()
    };
    t.driver.enabled = true;
    t.driver.kestrel.hit_stop_seconds = 0.0;
    t
}

fn app_on(road: Option<Road>) -> App {
    let tuning = tuning();
    let mut session = Session::new_run(&tuning);
    session.cabinet = CABINET;
    let mut app = App::new();
    if let Some(road) = road {
        app.insert_resource(RoadOverride(road));
    }
    app.add_plugins((MinimalPlugins, StatesPlugin))
        .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_secs_f32(
            DT,
        )))
        .insert_resource(tuning)
        .insert_resource(session)
        .init_resource::<Paused>()
        .init_resource::<Sprites>()
        .init_resource::<Assets<Image>>()
        .init_resource::<Controls>()
        .init_resource::<ButtonInput<KeyCode>>()
        .init_resource::<Log>()
        .init_state::<Screen>()
        .add_message::<ScoreGained>()
        .add_message::<LifeLost>()
        .add_message::<StageCleared>()
        .add_message::<crate::audio::PlaySfx>()
        .add_plugins((KitPlugin, DriverPlugin))
        .add_systems(Update, log);
    app.world_mut().spawn((GameCamera, Transform::default()));
    app.world_mut()
        .resource_mut::<NextState<Screen>>()
        .set(Screen::Playing);
    for _ in 0..3 {
        app.update();
    }
    app
}

fn short_road(text: &str) -> Road {
    let t = Tuning::default();
    Road::parse(text, t.driver.road.lane_width, t.driver.road.min_taper).unwrap()
}

fn car(app: &mut App) -> drive::Car {
    let mut q = app.world_mut().query::<&Kestrel>();
    q.single(app.world()).unwrap().0
}

fn press(app: &mut App, buttons: &[Button]) {
    *app.world_mut().resource_mut::<Controls>() = Controls::pressing(buttons);
}

fn seconds(app: &mut App, s: f32) {
    for _ in 0..(s / DT).round() as usize {
        app.update();
    }
}

#[test]
fn both_stage_roads_parse_and_take_their_designed_time() {
    let t = Tuning::default();
    for stage in 0..2 {
        let road = stage_road(stage, &t);
        let seconds = road.finish / t.driver.road.reference_speed;
        assert!(
            (120.0..=150.0).contains(&seconds),
            "Stage {stage}: {seconds} s"
        );
        assert!(road.max_slope() <= t.driver.road.max_slope, "Stage {stage}");
    }
}

#[test]
fn the_kestrel_starts_in_the_middle_lane_at_cruise_and_drives_the_clock() {
    let mut app = app_on(None);
    let c = car(&mut app);
    let road = stage_road(0, &tuning());
    assert_eq!(c.x, road.middle_lane_x(0.0));
    assert_eq!(c.speed, tuning().driver.kestrel.cruise_speed);
    seconds(&mut app, 1.0);
    let position = app.world().resource::<StageRun>().cursor.position;
    assert!((position - car(&mut app).distance).abs() < 0.01);
    assert!(position > 100.0);
}

#[test]
fn the_thrust_flier_stays_out_of_the_way() {
    let app = app_on(None);
    assert!(
        !app.world()
            .contains_resource::<crate::cabinets::thrust_flier::cavern::Cavern>()
    );
}

#[test]
fn crossing_the_finish_clears_the_stage() {
    let road = short_road("(finish: 600.0, sections: [(length: 1000.0, lanes: 3)])");
    let mut app = app_on(Some(road));
    press(&mut app, &[Button::A]);
    seconds(&mut app, 4.0);
    assert_eq!(app.world().resource::<Log>().cleared, 1);
}

#[test]
fn the_median_point_costs_a_life_and_the_kestrel_comes_back_past_the_relay() {
    // A Relay at 50, then a fork whose point is dead ahead of a Kestrel on
    // the centre line of a two-lane road.
    let road = short_road(
        "(finish: 3000.0, relays: [50.0], sections: [(length: 300.0, lanes: 2), (length: 3000.0, kind: Fork(left: 1, right: 1, median: 32.0))])",
    );
    let mut app = app_on(Some(road.clone()));
    {
        let mut q = app.world_mut().query::<&mut Kestrel>();
        q.single_mut(app.world_mut()).unwrap().0.x = 0.0;
    }
    let mut frames = 0;
    while app.world().resource::<Log>().lost == 0 && frames < 300 {
        app.update();
        frames += 1;
    }
    assert_eq!(
        app.world().resource::<Log>().lost,
        1,
        "crashed into the point"
    );
    let c = car(&mut app);
    let back = 50.0 + tuning().driver.relay.respawn_offset;
    // The log hears of the lost life a frame late, so allow a frame's drive.
    assert!(c.distance >= back && c.distance < back + 5.0, "{c:?}");
    assert_eq!(c.x, road.middle_lane_x(back));
    assert_eq!(c.speed, tuning().driver.kestrel.cruise_speed);
    seconds(&mut app, 2.0);
    assert_eq!(app.world().resource::<Log>().lost, 1, "one life, not two");
}

#[test]
fn the_driver_switch_reads_the_url() {
    let mut t = Tuning::default();
    assert!(!t.driver.enabled);
    t.apply_query("?debug&driver");
    assert!(t.driver.enabled);
}

/// Every sound sent since the last [`sounds`] call.
#[derive(Resource, Default)]
struct Heard(Vec<crate::audio::Sfx>);

fn listen(app: &mut App) {
    app.init_resource::<Heard>().add_systems(
        Last,
        |mut heard: ResMut<Heard>, mut sfx: MessageReader<crate::audio::PlaySfx>| {
            heard.0.extend(sfx.read().map(|s| s.0));
        },
    );
}

fn sounds(app: &mut App) -> Vec<crate::audio::Sfx> {
    std::mem::take(&mut app.world_mut().resource_mut::<Heard>().0)
}

#[test]
fn the_engine_runs_and_climbs_with_the_gas() {
    use crate::audio::Sfx;
    let mut app = app_on(None);
    listen(&mut app);
    seconds(&mut app, 1.0);
    let cruising = sounds(&mut app);
    assert!(cruising.contains(&Sfx::Motor3), "{cruising:?}");
    press(&mut app, &[Button::A]);
    seconds(&mut app, 3.0);
    sounds(&mut app);
    seconds(&mut app, 0.5);
    let flat_out = sounds(&mut app);
    assert!(flat_out.contains(&Sfx::Motor6), "{flat_out:?}");
    assert!(!flat_out.contains(&Sfx::Motor3), "{flat_out:?}");
}

#[test]
fn a_rail_scrapes_and_a_relay_chimes() {
    use crate::audio::Sfx;
    let road =
        short_road("(finish: 3000.0, relays: [300.0], sections: [(length: 3000.0, lanes: 2)])");
    let mut app = app_on(Some(road));
    listen(&mut app);
    press(&mut app, &[Button::Left]);
    seconds(&mut app, 2.5);
    let heard = sounds(&mut app);
    assert!(heard.contains(&Sfx::RailScrape), "{heard:?}");
    assert!(heard.contains(&Sfx::RelayChime), "{heard:?}");
}

#[test]
fn a_cone_knocks() {
    use crate::audio::Sfx;
    // The Kestrel starts in the middle lane, which roadworks close.
    let road = short_road(
        "(finish: 3000.0, sections: [(length: 200.0, lanes: 3), (length: 3000.0, lanes: 3, kind: Roadworks(lane: 1))])",
    );
    let mut app = app_on(Some(road));
    listen(&mut app);
    seconds(&mut app, 4.0);
    let heard = sounds(&mut app);
    assert!(heard.contains(&Sfx::ConeKnock), "{heard:?}");
}

#[test]
fn the_kestrel_leans_with_its_sideways_speed() {
    use super::kestrel::lean_frame;
    let top = Tuning::default().driver.kestrel.steer_speed;
    assert_eq!(lean_frame(0.0, top, false), 2);
    assert_eq!(lean_frame(-top, top, false), 0);
    assert_eq!(lean_frame(top / 2.0, top, false), 3);
    assert_eq!(lean_frame(top * 3.0, top, false), 4);
    assert_eq!(lean_frame(-top, top, true), 5, "Charged glows");
}

#[test]
fn every_sprite_the_road_draws_exists() {
    for name in [
        "c2_salt",
        "c2_verge_night",
        "c2_asphalt",
        "c2_sand",
        "c2_bridge_drop",
        "c2_rail",
        "c2_bridge_edge",
        "c2_lane_dash",
        "c2_gantry_beam",
        "c2_finish_banner",
        "c2_gantry_post",
        "c2_relay_lamp",
        "c2_cone",
        "c2_chevron_board",
        "c2_rail_nose",
        "c2_fork_sign",
        "c2_kestrel",
    ] {
        assert!(
            crate::sprites::sprite_pixels(name, CABINET).is_some(),
            "{name}"
        );
    }
}
