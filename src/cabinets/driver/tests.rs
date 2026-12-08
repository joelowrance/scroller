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
    score: u64,
}

fn log(
    mut log: ResMut<Log>,
    mut cleared: MessageReader<StageCleared>,
    mut lost: MessageReader<LifeLost>,
    mut score: MessageReader<ScoreGained>,
) {
    log.cleared += cleared.read().count();
    log.lost += lost.read().count();
    log.score += score.read().map(|s| s.0).sum::<u64>();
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

/// A three-lane road with one car on it, `at` px ahead in `lane`.
fn road_with(kind: &str, at: f32, lane: u32) -> Road {
    short_road(&format!(
        "(finish: 6000.0, sections: [(length: 6000.0, lanes: 3)], spawns: [(at: {at}, kind: \"{kind}\", lane: {lane})])"
    ))
}

fn set_x(app: &mut App, x: f32) {
    let mut q = app.world_mut().query::<&mut Kestrel>();
    q.single_mut(app.world_mut()).unwrap().0.x = x;
}

#[test]
fn flat_out_into_a_cars_tail_costs_a_life() {
    // A Hauler in the Kestrel's lane, met at top speed: closing at 140.
    let mut app = app_on(Some(road_with("hauler", 700.0, 1)));
    press(&mut app, &[Button::A]);
    seconds(&mut app, 8.0);
    assert!(app.world().resource::<Log>().lost >= 1);
}

#[test]
fn at_cruise_a_tail_is_only_a_bump() {
    // A Runabout at 120 px/s: closing at 20.
    use crate::audio::Sfx;
    let road = short_road(
        "(finish: 6000.0, sections: [(length: 6000.0, lanes: 3)], spawns: [(at: 400.0, kind: \"runabout\", lane: 1, params: {\"speed\": 120.0})])",
    );
    let mut app = app_on(Some(road));
    listen(&mut app);
    seconds(&mut app, 25.0);
    assert_eq!(app.world().resource::<Log>().lost, 0);
    assert!(sounds(&mut app).contains(&Sfx::Bump));
    let d = car(&mut app).distance;
    let mut q = app.world_mut().query::<&traffic::Vehicle>();
    assert!(
        d < q.single(app.world()).unwrap().distance,
        "still behind it"
    );
}

#[test]
fn passing_close_and_fast_is_a_shave() {
    use crate::audio::Sfx;
    let road = road_with("runabout", 900.0, 2);
    let mut app = app_on(Some(road.clone()));
    listen(&mut app);
    press(&mut app, &[Button::A]);
    // Kestrel half-width 4, Runabout 3: a 3 px gap.
    let x = road.lane_x(0.0, 2) - 10.0;
    for _ in 0..(8.0 / DT) as usize {
        set_x(&mut app, x);
        app.update();
    }
    assert_eq!(app.world().resource::<Log>().lost, 0);
    assert_eq!(app.world().resource::<Log>().score, 50);
    assert!(sounds(&mut app).contains(&Sfx::Shave1));
    let boost = app.world().resource::<boost::Boost>();
    assert_eq!(boost.cells, 1.25);
}

#[test]
fn charged_the_kestrel_knocks_traffic_aside() {
    use crate::audio::Sfx;
    let mut app = app_on(Some(road_with("hauler", 700.0, 1)));
    listen(&mut app);
    press(&mut app, &[Button::A]);
    // Up to speed, then B just as the Hauler nears.
    let mut frames = 0;
    while car(&mut app).distance < 640.0 && frames < 1200 {
        app.update();
        frames += 1;
        let d = car(&mut app).distance;
        let mut q = app.world_mut().query::<&traffic::Vehicle>();
        let gap = q.iter(app.world()).map(|v| v.distance - d).next();
        if gap.is_some_and(|g| g < 100.0) {
            break;
        }
    }
    press(&mut app, &[Button::A, Button::B]);
    app.update();
    press(&mut app, &[Button::A]);
    assert!(sounds(&mut app).contains(&Sfx::BoostIgnite));
    assert_eq!(car(&mut app).speed, tuning().driver.boost.speed);
    seconds(&mut app, 0.9);
    assert_eq!(app.world().resource::<Log>().lost, 0);
    let d = car(&mut app).distance;
    let mut q = app.world_mut().query::<&traffic::Vehicle>();
    let hauler = *q.single(app.world()).unwrap();
    assert!(d > hauler.distance, "went by it");
    assert!(hauler.nudge.abs() > 10.0, "{hauler:?}");
}

/// A three-lane road with `spawns` on it; the Kestrel drives the middle lane.
fn static_road(spawns: &str) -> Road {
    short_road(&format!(
        "(finish: 5000.0, sections: [(length: 5000.0, lanes: 3)], spawns: [{spawns}])"
    ))
}

fn lost(app: &App) -> usize {
    app.world().resource::<Log>().lost
}

#[test]
fn a_snarl_in_the_lane_crashes_the_kestrel_and_one_beside_it_does_not() {
    let mut app = app_on(Some(static_road(
        r#"(at: 400.0, kind: "snarl", lane: 1, params: {"lanes": 1})"#,
    )));
    seconds(&mut app, 4.0);
    assert_eq!(lost(&app), 1);
    let mut app = app_on(Some(static_road(
        r#"(at: 400.0, kind: "snarl", lane: 0, params: {"lanes": 1})"#,
    )));
    seconds(&mut app, 4.0);
    assert_eq!(lost(&app), 0);
    // Two lanes from the left reach the middle lane.
    let mut app = app_on(Some(static_road(
        r#"(at: 400.0, kind: "snarl", lane: 0, params: {"lanes": 2})"#,
    )));
    seconds(&mut app, 4.0);
    assert_eq!(lost(&app), 1);
}

#[test]
fn a_root_cracks_then_bursts_in_front_of_the_kestrel_and_lies_down_after_a_crash() {
    use super::hazards::{Root, RootState};
    use crate::audio::Sfx;
    let mut app = app_on(Some(static_road(r#"(at: 600.0, kind: "root", lane: 1)"#)));
    listen(&mut app);
    // At 140 px/s it triggers 190 px out (2.9 s) and bursts 0.8 s later.
    seconds(&mut app, 4.0);
    let heard = sounds(&mut app);
    assert!(heard.contains(&Sfx::RootRumble), "{heard:?}");
    assert!(heard.contains(&Sfx::RootBurst), "{heard:?}");
    seconds(&mut app, 1.5);
    assert_eq!(lost(&app), 1, "drove into the Root");
    seconds(&mut app, 0.2);
    let mut q = app.world_mut().query::<&Root>();
    let root = q.single(app.world()).unwrap();
    assert_ne!(root.0, RootState::Up, "a lost life lays it back down");
}

#[test]
fn an_arc_hurts_only_while_its_beam_is_live() {
    use super::hazards::{Arc, ArcState, arc_state};
    use crate::kit::collision::Hitbox;
    let t = tuning().driver.enemies.arc;
    // Phase 1.0 starts it Live: it is drawn and hurts from the first frame.
    for phase in [0.0, 1.0, 2.0] {
        let mut app = app_on(Some(static_road(&format!(
            r#"(at: 3000.0, kind: "arc", params: {{"phase": {phase:.1}}})"#
        ))));
        for frame in 0..240 {
            app.update();
            let mut q = app
                .world_mut()
                .query::<(&Arc, Option<&Hitbox>, &Visibility)>();
            let (arc, hitbox, visibility) = q.single(app.world()).unwrap();
            let live = arc_state(arc.clock, t.period_seconds, t.warn_seconds, t.live_seconds)
                == ArcState::Live;
            if phase == 1.0 && frame == 0 {
                assert!(live, "phase 1.0 starts Live");
            }
            let at = format!("phase {phase}, at {} s", arc.clock);
            assert_eq!(hitbox.is_some(), live, "{at}");
            assert_eq!(*visibility != Visibility::Hidden, live, "{at}");
        }
    }
}

#[test]
fn a_spark_fizzles_and_one_in_the_lane_crashes_the_kestrel() {
    use super::hazards::Spark;
    let mut app = app_on(Some(static_road(r#"(at: 3000.0, kind: "spark", lane: 1)"#)));
    let life = tuning().driver.enemies.spark.life_seconds;
    seconds(&mut app, life + 0.5);
    let mut q = app.world_mut().query::<&Spark>();
    assert_eq!(q.iter(app.world()).count(), 0, "fizzled");
    let mut app = app_on(Some(static_road(r#"(at: 300.0, kind: "spark", lane: 1)"#)));
    seconds(&mut app, 3.0);
    assert_eq!(lost(&app), 1);
}

#[test]
fn the_gallery_road_has_one_of_each_kind_of_the_standing_static() {
    let mut t = tuning();
    t.apply_query("?debug&gallery");
    let road = stage_road(0, &t);
    for kind in ["spark", "arc", "root", "snarl"] {
        assert!(road.spawns.iter().any(|s| s.kind == kind), "{kind}");
    }
    // Without the debug keys it is the Stage's own road.
    t.debug_keys = false;
    assert!(!stage_road(0, &t).spawns.iter().any(|s| s.kind == "arc"));
}
