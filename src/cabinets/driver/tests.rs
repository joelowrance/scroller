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
pub(super) struct Log {
    pub cleared: usize,
    pub lost: usize,
    pub score: u64,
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

pub(super) fn tuning() -> Tuning {
    let mut t = Tuning {
        debug_keys: false,
        ..Tuning::default()
    };
    t.driver.kestrel.hit_stop_seconds = 0.0;
    t
}

pub(super) fn app_on(road: Option<Road>) -> App {
    let mut session = Session::new_run(&tuning());
    session.cabinet = CABINET;
    app_with(road, session)
}

/// [`app_on`] with the player's own Session (its Power-ups, say).
fn app_with(road: Option<Road>, session: Session) -> App {
    let tuning = tuning();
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

pub(super) fn car(app: &mut App) -> drive::Car {
    let mut q = app.world_mut().query::<&Kestrel>();
    q.single(app.world()).unwrap().0
}

fn press(app: &mut App, buttons: &[Button]) {
    *app.world_mut().resource_mut::<Controls>() = Controls::pressing(buttons);
}

pub(super) fn seconds(app: &mut App, s: f32) {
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
    assert_eq!(lean_frame(0.0, top), 2);
    assert_eq!(lean_frame(-top, top), 0);
    assert_eq!(lean_frame(top / 2.0, top), 3);
    assert_eq!(lean_frame(top * 3.0, top), 4);
}

#[test]
fn the_kestrel_rolls_glows_when_charged_and_shows_its_brake_lights() {
    use super::kestrel::{Look, body_frame, tread_step};
    let frames = crate::sprites::sprite_pixels("c2_kestrel", CABINET)
        .unwrap()
        .frames as usize;
    let rolling = Look::default();
    assert_eq!(body_frame(2, rolling), 2, "straight, at rest, is frame 2");
    // The tread steps on with the road, so the wheels turn.
    let stepped = Look {
        tread: true,
        ..rolling
    };
    assert_eq!(body_frame(2, stepped), 12);
    assert_ne!(tread_step(0.0), tread_step(8.0));
    assert_eq!(tread_step(0.0), tread_step(16.0));
    assert_eq!(tread_step(-1.0), tread_step(15.0), "steps below 0 too");
    // Charged: the stripe glows, and the outline flickers; the tread and
    // the brake don't show.
    let charged = Look {
        charged: true,
        braking: true,
        tread: true,
        glow: false,
    };
    assert_eq!(body_frame(0, charged), 5);
    assert_eq!(
        body_frame(
            0,
            Look {
                glow: true,
                ..charged
            }
        ),
        15
    );
    // Braking lights the tail, and still rolls.
    let braking = Look {
        braking: true,
        ..rolling
    };
    assert_eq!(body_frame(4, braking), 24);
    assert_eq!(
        body_frame(
            4,
            Look {
                tread: true,
                ..braking
            }
        ),
        29
    );
    assert_eq!(frames, 30, "every look's five leans are drawn");
}

#[test]
fn traffic_blinks_the_indicator_on_its_own_side_and_rolls() {
    use super::traffic::{Kind, traffic_frame};
    assert_eq!(traffic_frame(Kind::Runabout, None, false), 0);
    assert_eq!(traffic_frame(Kind::Swerver, Some(-1), false), 1);
    assert_eq!(traffic_frame(Kind::Swerver, Some(1), false), 2);
    assert_eq!(traffic_frame(Kind::Swerver, Some(1), true), 5);
    assert_eq!(traffic_frame(Kind::Hauler, None, true), 1);
    for (kind, most) in [(Kind::Runabout, 5), (Kind::Swerver, 5), (Kind::Hauler, 1)] {
        let frames = crate::sprites::sprite_pixels(kind.sprite(), CABINET)
            .unwrap()
            .frames as usize;
        assert_eq!(frames, most + 1, "{kind:?}");
    }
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
    // 50 for the Shave, on top of the distance points.
    let distance = (car(&mut app).distance / 100.0) as u64 * 10;
    assert_eq!(app.world().resource::<Log>().score, distance + 50);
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
    for kind in ["spark", "arc", "root", "snarl", "hound", "sower"] {
        assert!(road.spawns.iter().any(|s| s.kind == kind), "{kind}");
    }
    // Without the debug keys it is the Stage's own road.
    t.debug_keys = false;
    assert!(!stage_road(0, &t).spawns.iter().any(|s| s.kind == "arc"));
}

fn supplies(app: &App) -> &super::pickups::Supplies {
    app.world().resource::<super::pickups::Supplies>()
}

fn set_fuel(app: &mut App, fuel: f32) {
    app.world_mut()
        .resource_mut::<super::pickups::Supplies>()
        .tank
        .fuel = fuel;
}

/// Every point scored since the App started.
#[derive(Resource, Default)]
struct Points(u64);

fn count_points(app: &mut App) {
    app.init_resource::<Points>().add_systems(
        Last,
        |mut points: ResMut<Points>, mut scored: MessageReader<ScoreGained>| {
            points.0 += scored.read().map(|s| s.0).sum::<u64>();
        },
    );
}

#[test]
fn fuel_burns_with_time_and_an_empty_tank_slows_the_kestrel() {
    let mut app = app_on(Some(static_road("")));
    seconds(&mut app, 2.0);
    let fuel = supplies(&app).tank.fuel;
    assert!((fuel - 58.0).abs() < 0.1, "{fuel}");
    set_fuel(&mut app, 0.5);
    press(&mut app, &[Button::A]);
    seconds(&mut app, 3.0);
    let empty = tuning().driver.fuel.empty_speed;
    assert_eq!(car(&mut app).speed, empty, "gas held, but dry");
}

#[test]
fn the_low_fuel_beep_sounds_once_a_second_while_low() {
    use crate::audio::Sfx;
    let mut app = app_on(Some(static_road("")));
    listen(&mut app);
    set_fuel(&mut app, 11.0);
    seconds(&mut app, 2.5);
    let beeps = sounds(&mut app)
        .iter()
        .filter(|s| **s == Sfx::LowFuel)
        .count();
    assert_eq!(beeps, 3);
}

#[test]
fn driving_over_a_can_a_cell_and_power_ups_takes_them() {
    use crate::audio::Sfx;
    let mut app = app_on(Some(static_road(
        r#"(at: 200.0, kind: "fuel_can", lane: 1),
           (at: 300.0, kind: "boost_cell", lane: 1),
           (at: 400.0, kind: "power_up:G", lane: 1),
           (at: 500.0, kind: "power_up:S", lane: 1),
           (at: 600.0, kind: "power_up:S", lane: 1),
           (at: 700.0, kind: "fuel_can", lane: 0)"#,
    )));
    listen(&mut app);
    count_points(&mut app);
    set_fuel(&mut app, 10.0);
    seconds(&mut app, 5.0);
    let s = supplies(&app).clone();
    assert!(s.tank.fuel > 40.0, "one can: {}", s.tank.fuel);
    assert!(s.tank.fuel < 60.0, "not the can in the next lane");
    assert_eq!(app.world().resource::<boost::Boost>().full_cells(), 2);
    assert_eq!(s.power.grip, 1);
    assert!(s.power.shield);
    let heard = sounds(&mut app);
    for sound in [
        Sfx::FuelCan,
        Sfx::CellCharged,
        Sfx::PowerUpGrip,
        Sfx::PowerUpShield,
        Sfx::Medal,
    ] {
        assert!(heard.contains(&sound), "{sound:?} in {heard:?}");
    }
    // The second S was a medal, on top of the distance points.
    let distance = (car(&mut app).distance / 100.0) as u64 * 10;
    assert_eq!(app.world().resource::<Points>().0, distance + 1000);
    // The Save holds the Power-ups, and the shield is the kit's.
    let saved = &app.world().resource::<Session>().power_ups;
    assert_eq!(saved["grip"], 1);
    assert_eq!(saved["shield"], true);
    let mut q = app.world_mut().query::<&crate::kit::Shield>();
    assert_eq!(q.single(app.world()).unwrap().charges, 1);
}

#[test]
fn the_power_ups_come_from_the_save_and_cell_raises_the_cell_max() {
    let tuning = tuning();
    let mut session = Session::new_run(&tuning);
    session.cabinet = CABINET;
    session.power_ups = serde_json::json!({ "grip": 2, "cell": 1, "shield": false });
    let s = super::pickups::Supplies::new(&session, &tuning);
    assert_eq!(s.power.grip, 2);
    assert_eq!(s.power.max_cells(&tuning.driver), 4);
    let app = app_with(None, session);
    let boost = app.world().resource::<boost::Boost>();
    assert_eq!(
        (boost.full_cells(), boost.max),
        (1, 4),
        "one cell, room for four"
    );
}

#[test]
fn the_shield_takes_a_crash_and_the_kestrel_drives_on_slower() {
    let mut app = app_on(Some(static_road(
        r#"(at: 400.0, kind: "snarl", lane: 1, params: {"lanes": 1})"#,
    )));
    app.world_mut()
        .resource_mut::<super::pickups::Supplies>()
        .power
        .shield = true;
    seconds(&mut app, 4.0);
    assert_eq!(lost(&app), 0, "the Shield took it");
    assert!(!supplies(&app).power.shield, "spent");
    assert!(car(&mut app).distance > 450.0, "drove on through");
}

#[test]
fn a_crash_just_past_a_relay_comes_back_to_it_with_fuel_refilled() {
    // A Relay at 300 and a Snarl at 400, inside the 200 px respawn
    // offset: the Relay is already the Restart Point.
    let road = short_road(
        r#"(finish: 5000.0, relays: [300.0], sections: [(length: 5000.0, lanes: 3)],
            spawns: [(at: 400.0, kind: "snarl", lane: 1, params: {"lanes": 1})])"#,
    );
    let mut app = app_on(Some(road));
    set_fuel(&mut app, 5.0);
    let mut frames = 0;
    while lost(&app) == 0 && frames < 400 {
        app.update();
        frames += 1;
    }
    assert_eq!(lost(&app), 1);
    let c = car(&mut app);
    let back = 300.0 + tuning().driver.relay.respawn_offset;
    assert!(c.distance >= back && c.distance < back + 5.0, "{c:?}");
    let fuel = supplies(&app).tank.fuel;
    assert!(fuel > 29.0 && fuel <= 30.0, "refilled to half: {fuel}");
}

#[test]
fn the_finish_pays_the_clear_no_miss_and_the_fuel_left() {
    let road = short_road("(finish: 600.0, sections: [(length: 1000.0, lanes: 3)])");
    let mut app = app_on(Some(road));
    count_points(&mut app);
    press(&mut app, &[Button::A]);
    seconds(&mut app, 4.0);
    assert_eq!(app.world().resource::<Log>().cleared, 1);
    let t = tuning().driver;
    let points = app.world().resource::<Points>().0;
    // About 3.5 s of fuel burned by the finish (57 left, 1,140 points),
    // and the distance to the finish line (60 points) and a little past it.
    let bonus = t.score.stage_clear + t.score.no_miss;
    assert!(
        (bonus + 56 * 20 + 60..=bonus + 57 * 20 + 80).contains(&points),
        "{points}"
    );
}

#[test]
fn each_stage_has_its_three_fuel_cans_and_the_gallery_has_every_pickup() {
    let mut t = Tuning::default();
    for stage in 0..2 {
        let cans = stage_road(stage, &t)
            .spawns
            .iter()
            .filter(|s| s.kind == super::pickups::FUEL_CAN)
            .count();
        assert_eq!(cans, 3, "Stage {stage}");
    }
    t.apply_query("?debug&gallery");
    let road = stage_road(0, &t);
    for kind in [
        "fuel_can",
        "boost_cell",
        "power_up:G",
        "power_up:C",
        "power_up:S",
    ] {
        assert!(road.spawns.iter().any(|s| s.kind == kind), "{kind}");
    }
}

/// Points scored past the distance points.
fn points_past_distance(app: &mut App) -> u64 {
    let distance = (car(app).distance / 100.0) as u64 * 10;
    app.world().resource::<Log>().score - distance
}

fn count<C: Component>(app: &mut App) -> usize {
    let mut q = app.world_mut().query_filtered::<(), With<C>>();
    q.iter(app.world()).count()
}

#[test]
fn a_hound_blinks_its_chevron_then_hunts_beside_the_kestrel_and_gives_up() {
    use super::static_cars::{Chevron, Hound};
    use crate::audio::Sfx;
    let mut app = app_on(Some(static_road(r#"(at: 100.0, kind: "hound", lane: 0)"#)));
    listen(&mut app);
    // The Kestrel reaches 100 px at 0.7 s; the chevron blinks for 1.0 s.
    seconds(&mut app, 1.0);
    assert_eq!(count::<Chevron>(&mut app), 1);
    assert_eq!(count::<Hound>(&mut app), 0, "not yet");
    assert!(sounds(&mut app).contains(&Sfx::HoundPing));
    seconds(&mut app, 2.0);
    assert_eq!(count::<Chevron>(&mut app), 0);
    let d = car(&mut app).distance;
    let mut q = app
        .world_mut()
        .query_filtered::<&traffic::Vehicle, With<Hound>>();
    let hound = *q.single(app.world()).unwrap();
    assert!((hound.distance - d).abs() < 30.0, "beside the Kestrel");
    assert!(sounds(&mut app).contains(&Sfx::HoundLunge));
    // Its lunges shove; they don't kill. After 10 s beside the Kestrel it
    // speeds off, out of sight ahead.
    seconds(&mut app, 16.0);
    assert_eq!(count::<Hound>(&mut app), 0, "gave up and sped off");
    assert_eq!(lost(&app), 0);
}

#[test]
fn shoving_a_hound_into_the_rail_wrecks_it_for_its_score() {
    use super::static_cars::{Hound, Hulk};
    let mut app = app_on(Some(static_road(r#"(at: 100.0, kind: "hound", lane: 0)"#)));
    // It comes up in lane 0, by the left rail.
    seconds(&mut app, 2.6);
    assert_eq!(count::<Hound>(&mut app), 1);
    press(&mut app, &[Button::Left]);
    seconds(&mut app, 1.5);
    assert_eq!(count::<Hound>(&mut app), 0, "wrecked");
    assert_eq!(count::<Hulk>(&mut app), 1, "its hulk lies on the road");
    assert_eq!(points_past_distance(&mut app), 500);
    assert_eq!(lost(&app), 0);
}

#[test]
fn a_sower_lays_sparks_behind_it() {
    use super::hazards::Spark;
    use crate::audio::Sfx;
    let mut app = app_on(Some(static_road(r#"(at: 250.0, kind: "sower", lane: 2)"#)));
    listen(&mut app);
    seconds(&mut app, 2.2);
    assert!(count::<Spark>(&mut app) >= 3, "one every 0.7 s");
    assert!(sounds(&mut app).contains(&Sfx::SowerDrop));
}

#[test]
fn charged_the_kestrel_wrecks_a_sower_it_rams() {
    use super::static_cars::{Hulk, Sower};
    let mut app = app_on(Some(static_road(r#"(at: 150.0, kind: "sower", lane: 1)"#)));
    press(&mut app, &[Button::A, Button::B]);
    app.update();
    press(&mut app, &[Button::A]);
    seconds(&mut app, 1.0);
    assert_eq!(count::<Sower>(&mut app), 0);
    assert_eq!(count::<Hulk>(&mut app), 1);
    assert_eq!(lost(&app), 0);
    assert!(points_past_distance(&mut app) >= 600);
}

#[test]
fn charged_the_kestrel_smashes_a_snarl_and_a_spark() {
    use super::hazards::{Snarl, Spark};
    use crate::audio::Sfx;
    let mut app = app_on(Some(static_road(
        r#"(at: 150.0, kind: "spark", lane: 1),
           (at: 250.0, kind: "snarl", lane: 1, params: {"lanes": 1})"#,
    )));
    listen(&mut app);
    press(&mut app, &[Button::A, Button::B]);
    app.update();
    press(&mut app, &[Button::A]);
    seconds(&mut app, 1.0);
    assert_eq!(lost(&app), 0);
    assert_eq!(count::<Snarl>(&mut app), 0);
    assert_eq!(count::<Spark>(&mut app), 0);
    assert!(sounds(&mut app).contains(&Sfx::SnarlSmash));
    assert_eq!(points_past_distance(&mut app), 800 + 50);
}

#[derive(Resource, Default)]
struct Chains(Vec<u32>);

fn log_shaves(mut shaved: MessageReader<hud::Shaved>, mut log: ResMut<Chains>) {
    log.0.extend(shaved.read().map(|s| s.chain));
}

/// Attract Mode's demo, as `demo::start` sets it up: Stage 1 on its own
/// road, no debug keys, and the autopilot driving because a
/// [`crate::demo::Demo`] is on. Over the first 20 s of The Salt (doc,
/// "Attract Mode demo and Practice") it keeps up the pace, Shaves traffic
/// into a chain, and loses no life.
#[test]
fn the_attract_demo_drives_the_salt_shaving_without_losing_a_life() {
    let t = tuning();
    let mut app = app_with(None, Session::new_demo(CABINET, &t));
    app.insert_resource(crate::demo::Demo::default())
        .init_resource::<Chains>()
        .add_systems(Update, log_shaves);
    assert_eq!(
        app.world().resource::<Road>().finish,
        stage_road(0, &t).finish,
        "The Salt"
    );
    let start = car(&mut app).distance;
    seconds(&mut app, 20.0);
    let gone = car(&mut app).distance - start;
    assert!(
        gone > 20.0 * t.driver.road.reference_speed * 0.9,
        "kept up the pace: {gone}"
    );
    let chains = &app.world().resource::<Chains>().0;
    assert!(chains.iter().any(|&c| c >= 2), "built a chain: {chains:?}");
    assert_eq!(
        app.world().resource::<Log>().lost,
        0,
        "the demo lost a life"
    );
}

/// Without a demo or `?autopilot`, the autopilot leaves the Kestrel to
/// the player.
#[test]
fn the_autopilot_stays_off_outside_the_demo() {
    let mut app = app_on(None);
    seconds(&mut app, 0.5);
    assert!(app.world().resource::<autopilot::AutoWants>().0.is_none());
}

/// Practice starts The Salt with fresh lives, a full tank, the starting
/// Boost cells and no carried Power-ups (doc: "Practice starts Stage 1
/// with fresh lives").
#[test]
fn practice_starts_the_salt_fresh() {
    let t = tuning();
    let session = Session::new_practice(CABINET, &t);
    assert_eq!((session.stage, session.lives), (0, t.starting_lives));
    let mut app = app_with(None, session);
    assert_eq!(
        app.world().resource::<Road>().finish,
        stage_road(0, &t).finish,
        "The Salt"
    );
    let supplies = app.world().resource::<pickups::Supplies>();
    assert_eq!(supplies.power, supplies::PowerUps::default());
    assert!(supplies.tank.fuel > t.driver.fuel.tank - 1.0, "a full tank");
    let car = car(&mut app);
    assert!(car.distance < 50.0, "on the start line: {}", car.distance);
}
