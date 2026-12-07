//! Cabinet 2 running in a headless App: the Wren on its Pads, crashing and
//! coming back, and the autopilot flying a Stage to its Exit Pad.

use std::time::Duration;

use bevy::state::app::StatesPlugin;
use bevy::time::TimeUpdateStrategy;

use super::flight::State;
use super::wren::{Pilot, Wren};
use super::*;
use crate::cabinets::{LifeLost, ScoreGained, StageCleared};
use crate::display::GameCamera;
use crate::flow::Paused;
use crate::input::{Button, Controls};
use crate::kit::{KitPlugin, StageClock};

pub(super) const DT: f32 = 1.0 / 60.0;

#[derive(Resource, Default)]
pub(super) struct Log {
    pub cleared: usize,
    pub lost: usize,
    pub points: u64,
}

fn log(
    mut log: ResMut<Log>,
    mut cleared: MessageReader<StageCleared>,
    mut lost: MessageReader<LifeLost>,
    mut points: MessageReader<ScoreGained>,
) {
    log.points += points.read().map(|p| p.0).sum::<u64>();
    log.cleared += cleared.read().count();
    log.lost += lost.read().count();
}

pub(super) fn app_with(tuning: Tuning) -> App {
    app_stepping(tuning, DT)
}

/// The App with the Session's Power-ups set before the Stage starts.
fn app_with_power_ups(tuning: Tuning, power_ups: PowerUps) -> App {
    let mut session = Session::new_run(&tuning);
    session.cabinet = CABINET;
    session.power_ups = power_ups.to_json();
    build_app(tuning, session, DT)
}

/// The App stepping `step` seconds per frame.
fn app_stepping(tuning: Tuning, step: f32) -> App {
    let mut session = Session::new_run(&tuning);
    session.cabinet = CABINET;
    build_app(tuning, session, step)
}

/// The App flying the small test cavern.
fn build_app(tuning: Tuning, session: Session, step: f32) -> App {
    build_app_in(tuning, session, step, Some(test_cavern()))
}

/// The App flying `cavern`, or the Session's own Stage when `None`.
fn build_app_in(tuning: Tuning, session: Session, step: f32, cavern: Option<Cavern>) -> App {
    let mut app = App::new();
    if let Some(cavern) = cavern {
        app.insert_resource(CavernOverride(cavern));
    }
    app.add_plugins((MinimalPlugins, StatesPlugin))
        .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_secs_f32(
            step,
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
        .add_plugins((KitPlugin, ThrustFlierPlugin))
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

fn app() -> App {
    let mut t = Tuning {
        debug_keys: false,
        ..Tuning::default()
    };
    t.thrust_flier.wren.hit_stop_seconds = 0.0;
    app_with(t)
}

pub(super) fn pilot(app: &mut App) -> Pilot {
    let mut q = app.world_mut().query_filtered::<&Pilot, With<Wren>>();
    q.single(app.world()).unwrap().clone()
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
fn every_cavern_parses_and_has_a_route_ending_on_the_exit_pad() {
    for cavern in [stage_cavern(0), stage_cavern(1), test_cavern()] {
        let last = *cavern.route.last().expect("a route");
        assert_eq!(
            autopilot::landing_pad(&cavern, last),
            Some(cavern.exit_pad())
        );
    }
}

#[test]
fn the_wren_starts_landed_on_the_launch_pad_and_the_camera_on_it() {
    let mut app = app();
    let cavern = app.world().resource::<Cavern>().clone();
    let p = pilot(&mut app);
    assert_eq!(p.flight.state, State::Landed(cavern.launch_pad()));
    assert_eq!(p.flight.fuel, Tuning::default().thrust_flier.fuel.tank);
    let mut q = app.world_mut().query_filtered::<&Transform, With<Wren>>();
    let on_screen = q.single(app.world()).unwrap().translation.truncate();
    let camera = *app.world().resource::<CavernCamera>();
    assert_eq!(camera.to_cavern(on_screen), p.flight.pos);
    assert!(on_screen.y > -120.0 && on_screen.y < 108.0, "{on_screen}");
}

#[test]
fn thrust_lifts_it_and_a_crash_costs_a_life_and_puts_it_back_on_its_pad() {
    let mut app = app();
    let cavern = app.world().resource::<Cavern>().clone();
    press(&mut app, &[Button::A, Button::Right]);
    seconds(&mut app, 0.3);
    let p = pilot(&mut app);
    assert_eq!(p.flight.state, State::Flying);
    // Three steps right and thrust: into the right-hand rock.
    press(&mut app, &[Button::A]);
    let mut crashed = false;
    for _ in 0..(8.0 / DT) as usize {
        app.update();
        // With no hit-stop, the crash and the restart are one frame.
        if pilot(&mut app).awaiting_takeoff {
            crashed = true;
            break;
        }
    }
    assert!(crashed, "{:?}", pilot(&mut app).flight);
    press(&mut app, &[]);
    seconds(&mut app, 0.2);
    assert_eq!(app.world().resource::<Log>().lost, 1);
    let p = pilot(&mut app);
    assert_eq!(p.flight.state, State::Landed(cavern.launch_pad()));
    assert_eq!(p.flight.fuel, Tuning::default().thrust_flier.fuel.tank);
    assert!(p.awaiting_takeoff);
}

/// A sped-up browser run gives frames of a second or more; the Wren flies
/// them in short steps, so the autopilot still lands.
#[test]
fn the_autopilot_still_lands_when_frames_are_long() {
    let mut t = Tuning {
        debug_keys: true,
        ..Tuning::default()
    };
    t.thrust_flier.debug_autopilot = true;
    let mut app = app_stepping(t, 0.25);
    for _ in 0..(150.0 / 0.25) as usize {
        app.update();
        if app.world().resource::<Log>().cleared > 0 {
            break;
        }
    }
    let flight = pilot(&mut app).flight;
    assert_eq!(app.world().resource::<Log>().cleared, 1, "at {flight:?}");
}

#[test]
fn the_autopilot_flies_the_test_cavern_to_the_exit_pad() {
    let mut t = Tuning {
        debug_keys: true,
        ..Tuning::default()
    };
    t.thrust_flier.debug_autopilot = true;
    let mut app = app_with(t);
    let mut steps = 0;
    while steps < (150.0 / DT) as usize && app.world().resource::<Log>().cleared == 0 {
        app.update();
        steps += 1;
    }
    let flight = pilot(&mut app).flight;
    let log = app.world().resource::<Log>();
    assert_eq!(log.cleared, 1, "at {flight:?}");
    assert_eq!(log.lost, 0, "the autopilot crashed");
    let clock = *app.world().resource::<StageClock>();
    assert_eq!(clock.progress, 1.0);
    let cavern = app.world().resource::<Cavern>().clone();
    assert_eq!(
        pilot(&mut app).flight.state,
        State::Landed(cavern.exit_pad())
    );
}

#[test]
fn every_heading_is_a_drawn_step_turned_by_quarter_turns() {
    use super::flight::HEADINGS;
    use super::wren::heading_look;
    for h in 0..HEADINGS {
        let (frame, quarters) = heading_look(h);
        assert!(frame < 4);
        // 22.5° per step: the drawn step plus the quarter turns is the heading.
        assert_eq!(frame as f32 * 22.5 + quarters * 90.0, h as f32 * 22.5);
    }
}

/// Each drawn heading has its own flame frames in `c2_wren_flame` (20
/// frames, held by the sprite tests): three at full thrust and two of a dry
/// tank's sputter, none shared.
#[test]
fn each_heading_has_its_own_full_and_sputtering_flame() {
    use super::wren::flame_frames;
    let mut seen = Vec::new();
    for frame in 0..4 {
        let full = flame_frames(frame, false);
        let dry = flame_frames(frame, true);
        assert_eq!((full.len(), dry.len()), (3, 2));
        for f in full.into_iter().chain(dry) {
            assert!(f < 20 && !seen.contains(&f), "{frame}: {f}");
            seen.push(f);
        }
    }
    assert_eq!(seen.len(), 20);
}

/// The Wren's body (#172): each drawn heading rests, glints for an instant
/// every few seconds, and shows its glowing nozzle while thrusting; the
/// nozzle frames really glow Ember, and only they do.
#[test]
fn the_wren_rests_glints_now_and_then_and_glows_while_thrusting() {
    use super::wren::body_frame;
    for frame in 0..4 {
        assert_eq!(body_frame(frame, false, 1.0), frame);
        assert_eq!(body_frame(frame, false, 2.4 + 0.05), frame + 5);
        assert_eq!(body_frame(frame, true, 2.4 + 0.05), frame + 10);
        assert_eq!(body_frame(frame, true, 1.0), frame + 10);
    }
    let glinting = (0..240)
        .filter(|i| body_frame(0, false, *i as f32 * 0.05) == 5)
        .count();
    // 12 s holds five glints of three samples each: brief, not a blink.
    assert!((1..=20).contains(&glinting), "{glinting} of 240");
    let art = crate::sprites::sprite_pixels("c2_wren_heading", super::CABINET).unwrap();
    assert_eq!(art.frames, 15);
    let ember = crate::sprites::palette::PALETTES[super::CABINET]
        .color(crate::sprites::palette::WARM)
        .to_srgba()
        .to_u8_array();
    for f in 0..15 {
        let glows = (0..16).any(|y| (0..16).any(|x| art.pixel(f, x, y) == ember));
        assert_eq!(glows, f >= 10, "frame {f}");
    }
}

fn dust_count(app: &mut App) -> usize {
    let mut q = app
        .world_mut()
        .query_filtered::<(), With<enemies::rock::Dust>>();
    q.iter(app.world()).count()
}

/// Thrusting low over a Pad blows dust off it and high above one doesn't;
/// a touchdown kicks up a puff either side. Looks only.
#[test]
fn thrust_low_over_a_pad_and_a_touchdown_raise_dust() {
    let mut app = app();
    app.update();
    assert_eq!(dust_count(&mut app), 0, "landed and idle");
    press(&mut app, &[Button::A]);
    seconds(&mut app, 0.15);
    assert!(dust_count(&mut app) > 0, "the take-off wash");
    // Climb well clear, and the wash's dust is gone.
    seconds(&mut app, 1.0);
    let cavern = app.world().resource::<Cavern>().clone();
    let pad = cavern.pads[cavern.launch_pad()];
    let p = pilot(&mut app);
    assert!(
        p.flight.thrusting && p.flight.pos.y - pad.top > 30.0,
        "{:?}",
        p.flight
    );
    assert_eq!(dust_count(&mut app), 0, "high over the Pad");
    press(&mut app, &[]);
    app.world_mut().write_message(WrenLanded {
        pad: cavern.launch_pad(),
        speed: 10.0,
    });
    app.update();
    assert_eq!(dust_count(&mut app), 2, "the touchdown puff");
}

fn autopilot_tuning() -> Tuning {
    let mut t = Tuning {
        debug_keys: true,
        ..Tuning::default()
    };
    t.thrust_flier.debug_autopilot = true;
    t
}

/// The test cavern flown cleanly: its Miner boards, both capsules are taken,
/// and the Exit Pad pays the fuel, clear and no-miss bonuses.
#[test]
fn a_clean_flight_rescues_the_miner_takes_the_power_ups_and_scores() {
    let mut app = app_with(autopilot_tuning());
    let mut steps = 0;
    while steps < (150.0 / DT) as usize && app.world().resource::<Log>().cleared == 0 {
        app.update();
        steps += 1;
    }
    let t = Tuning::default().thrust_flier;
    let cavern = app.world().resource::<Cavern>().clone();
    let score = app.world().resource::<StageScore>().clone();
    assert_eq!(score.aboard(), miners::miner_count(&cavern));
    assert_eq!(score.misses, 0);
    let power = *app.world().resource::<PowerUps>();
    assert_eq!((power.thrust, power.tank, power.shield), (1, 0, true));
    assert_eq!(app.world().resource::<Session>().power_ups, power.to_json());
    let fuel = pilot(&mut app).flight.fuel;
    let soft = score.soft_paid.iter().filter(|&&p| p).count() as u64;
    let log = app.world().resource::<Log>();
    assert_eq!(log.cleared, 1);
    // The fuel is read a frame after the landing paid for it, and the tank
    // refills on the Pad meanwhile: allow that one unit.
    let rest = log.points - 2000 - 5000 - soft * t.score.soft_landing;
    let paid = miners::exit_points(fuel, 0, &t);
    assert!(
        rest == paid || rest + t.score.fuel_per_unit == paid,
        "paid {rest}, fuel {fuel} would pay {paid}"
    );
}

#[test]
fn the_shield_takes_a_crash_and_is_gone() {
    let shield = PowerUps {
        shield: true,
        ..PowerUps::default()
    };
    let mut app = app_with_power_ups(app().world().resource::<Tuning>().clone(), shield);
    app.update();
    press(&mut app, &[Button::A, Button::Right]);
    seconds(&mut app, 0.3);
    press(&mut app, &[Button::A]);
    for _ in 0..(4.0 / DT) as usize {
        app.update();
        if !app.world().resource::<PowerUps>().shield {
            break;
        }
    }
    assert!(!app.world().resource::<PowerUps>().shield, "never crashed");
    seconds(&mut app, 0.1);
    assert_eq!(app.world().resource::<Log>().lost, 0);
    assert_eq!(pilot(&mut app).flight.state, State::Flying);
    let mut q = app
        .world_mut()
        .query_filtered::<&crate::kit::Shield, With<Wren>>();
    assert_eq!(q.single(app.world()).unwrap().charges, 0);
}

#[test]
fn fuel_and_thrust_power_ups_set_the_engine_from_the_save() {
    let full = PowerUps {
        tank: 2,
        thrust: 2,
        shield: false,
    };
    let mut app = app_with_power_ups(app().world().resource::<Tuning>().clone(), full);
    let engine = app.world().resource::<wren::WrenEngine>().0;
    assert_eq!((engine.tank, engine.thrust), (150.0, 150.0));
    assert_eq!(pilot(&mut app).flight.fuel, 150.0);
}

#[test]
fn a_taken_capsule_stays_taken_after_a_lost_life_and_the_rest_come_back() {
    let mut app = app();
    let capsules = |app: &mut App| {
        let mut q = app.world_mut().query::<&power_ups::Capsule>();
        q.iter(app.world()).count()
    };
    assert_eq!(capsules(&mut app), 2);
    // Take the first capsule by hand, then crash.
    let first = app
        .world()
        .resource::<Cavern>()
        .spawns
        .iter()
        .position(|s| s.kind.starts_with("power_up:"))
        .unwrap();
    app.world_mut().resource_mut::<Taken>().0[first] = true;
    press(&mut app, &[Button::A, Button::Right]);
    seconds(&mut app, 0.3);
    press(&mut app, &[Button::A]);
    for _ in 0..(8.0 / DT) as usize {
        app.update();
        if app.world().resource::<Log>().lost > 0 {
            break;
        }
    }
    press(&mut app, &[]);
    seconds(&mut app, 0.2);
    assert_eq!(app.world().resource::<Log>().lost, 1);
    assert_eq!(capsules(&mut app), 1);
    assert_eq!(app.world().resource::<StageScore>().misses, 1);
}

/// Stage 2 starts with what Stage 1 picked up: the autopilot still flies it
/// with full thrust and a Shield, in short and long frames.
#[test]
fn the_autopilot_clears_with_every_power_up() {
    let full = PowerUps {
        tank: 2,
        thrust: 2,
        shield: true,
    };
    for step in [DT, 0.25] {
        let mut session = Session::new_run(&autopilot_tuning());
        session.cabinet = CABINET;
        session.stage = 1;
        session.power_ups = full.to_json();
        let mut app = build_app(autopilot_tuning(), session, step);
        for _ in 0..(150.0 / step) as usize {
            app.update();
            if app.world().resource::<Log>().cleared > 0 {
                break;
            }
        }
        let flight = pilot(&mut app).flight;
        assert_eq!(
            app.world().resource::<Log>().cleared,
            1,
            "step {step}: {flight:?}"
        );
    }
}

/// Despawns the Static as soon as it appears.
fn clear_the_static(mut commands: Commands, statics: Query<Entity, With<enemies::Static>>) {
    for e in &statics {
        commands.entity(e).despawn();
    }
}

/// The autopilot flies The Flue and The Sink from the Launch Pad to the
/// Exit Pad within the doc's 2:30 without losing a life, in short frames
/// and in the long ones of a sped-up browser run; in short frames it also
/// rescues every Miner and takes every Power-up. The autopilot doesn't
/// shoot, so the Static is cleared as it spawns: this holds the caverns
/// themselves to the doc. The enemies are flown past in their own tests.
#[test]
fn the_autopilot_flies_both_stages_cleanly() {
    for stage in 0..2 {
        for step in [DT, 0.25] {
            let mut session = Session::new_run(&autopilot_tuning());
            session.cabinet = CABINET;
            session.stage = stage;
            let mut app = build_app_in(autopilot_tuning(), session, step, None);
            app.add_systems(PostUpdate, clear_the_static);
            let mut seconds = 0.0;
            while seconds < 150.0 && app.world().resource::<Log>().cleared == 0 {
                app.update();
                seconds += step;
            }
            let Pilot {
                flight, autopilot, ..
            } = pilot(&mut app);
            let log = app.world().resource::<Log>();
            let at = format!(
                "Stage {}, step {step}: at {flight:?}, flying to route point {}",
                stage + 1,
                autopilot.next
            );
            assert_eq!(log.cleared, 1, "{at}");
            assert_eq!(log.lost, 0, "{at}");
            if step > DT {
                // Quarter-second frames make the waits on Pads coarse: only
                // the clean clear is held to.
                continue;
            }
            let cavern = app.world().resource::<Cavern>().clone();
            let score = app.world().resource::<StageScore>();
            assert_eq!(score.aboard(), miners::miner_count(&cavern), "{at}");
            let taken = &app.world().resource::<Taken>().0;
            let missed: Vec<&str> = cavern
                .spawns
                .iter()
                .zip(taken)
                .filter(|(s, t)| s.kind.starts_with(power_ups::KIND_PREFIX) && !**t)
                .map(|(s, _)| s.kind.as_str())
                .collect();
            assert!(missed.is_empty(), "{at}: missed {missed:?}");
        }
    }
}

#[derive(Resource, Default)]
struct Landings(Vec<usize>);

fn log_landings(mut landed: MessageReader<WrenLanded>, mut log: ResMut<Landings>) {
    log.0.extend(landed.read().map(|l| l.pad));
}

/// Attract Mode's demo, as `demo::start` sets it up: The Flue with no
/// debug keys, the Static live, and the autopilot flying because a
/// [`crate::demo::Demo`] is on. In its seconds the Wren takes off, climbs
/// and lands on another Pad without losing a life (doc, "Attract Mode demo
/// and Practice").
#[test]
fn the_attract_demo_takes_off_and_lands_on_the_next_pad_safely() {
    let tuning = Tuning::default();
    let session = Session::new_demo(CABINET, &tuning);
    let mut app = build_app_in(tuning.clone(), session, DT, None);
    app.insert_resource(crate::demo::Demo::default())
        .init_resource::<Landings>()
        .add_systems(Update, log_landings);
    let launch = {
        let cavern = app.world().resource::<Cavern>();
        assert_eq!(cavern.pads.len(), stage_cavern(0).pads.len(), "The Flue");
        cavern.launch_pad()
    };
    let start = pilot(&mut app).flight.pos;
    let mut seconds = 0.0;
    while seconds < tuning.attract_demo_seconds {
        app.update();
        seconds += DT;
    }
    let landings = &app.world().resource::<Landings>().0;
    assert!(
        landings.iter().any(|&p| p != launch),
        "never landed on another Pad: {landings:?}"
    );
    assert!(
        pilot(&mut app).flight.pos.y > start.y + 2.0 * cavern::TILE,
        "climbed"
    );
    assert_eq!(
        app.world().resource::<Log>().lost,
        0,
        "the demo lost a life"
    );
}

/// Practice starts The Flue with fresh lives and no carried Power-ups, the
/// Wren on its Launch Pad (doc: "Practice: unchanged").
#[test]
fn practice_starts_the_flue_fresh_on_its_launch_pad() {
    let tuning = Tuning::default();
    let session = Session::new_practice(CABINET, &tuning);
    assert_eq!((session.stage, session.lives), (0, tuning.starting_lives));
    let mut app = build_app_in(tuning.clone(), session, DT, None);
    let cavern = app.world().resource::<Cavern>().clone();
    assert_eq!(cavern.pads.len(), stage_cavern(0).pads.len(), "The Flue");
    let launch = cavern.launch_pad();
    let Pilot { flight, .. } = pilot(&mut app);
    assert!(cavern.pads[launch].spans(flight.pos.x));
    assert!(
        matches!(flight.state, State::Landed(p) if p == launch),
        "{:?}",
        flight.state
    );
    assert_eq!(*app.world().resource::<PowerUps>(), PowerUps::default());
}

#[derive(Resource, Default)]
struct Flashes(Vec<crate::kit::MuzzleFlash>);

fn log_flashes(mut log: ResMut<Flashes>, mut flashes: MessageReader<crate::kit::MuzzleFlash>) {
    log.0.extend(flashes.read().copied());
}

#[test]
fn a_shot_flashes_at_the_nose_and_trails_along_its_path() {
    let mut app = app();
    app.init_resource::<Flashes>()
        .add_systems(Update, log_flashes);
    press(&mut app, &[Button::A]);
    seconds(&mut app, 0.3);
    assert_eq!(pilot(&mut app).flight.state, State::Flying);
    press(&mut app, &[Button::A, Button::B]);
    app.update();
    let nose = pilot(&mut app).flight.nose();
    // One more frame for the flash to reach the log; no new press, so no
    // second shot.
    press(&mut app, &[]);
    app.update();

    let flashes = app.world().resource::<Flashes>().0.clone();
    assert_eq!(flashes.len(), 1, "one shot, one flash");
    assert_eq!(flashes[0].direction, nose);
    assert_eq!(flashes[0].offset, nose * 9.0);
    let mut wren = app.world_mut().query_filtered::<Entity, With<Wren>>();
    assert_eq!(flashes[0].on, wren.single(app.world()).unwrap());

    let mut shots = app.world_mut().query_filtered::<(
        &Transform,
        &crate::kit::Velocity,
        Has<crate::kit::Trail>,
    ), With<wren::WrenShot>>();
    let (transform, velocity, trail) = shots.single(app.world()).unwrap();
    assert!(trail);
    // Drawn along its path, so the trail behind it points back the way it came.
    let along = transform.rotation * Vec3::X;
    assert!(along.truncate().angle_to(velocity.0).abs() < 1e-4);

    // Once the shot is clear of the gun, its whole trail shows.
    seconds(&mut app, 0.1);
    let mut shots = app
        .world_mut()
        .query_filtered::<&Children, With<wren::WrenShot>>();
    let trail: Vec<Entity> = shots.single(app.world()).unwrap().iter().collect();
    assert_eq!(
        trail.len(),
        Tuning::default().kit.shot_fx.trail_segments as usize
    );
    for segment in trail {
        assert_eq!(
            app.world().get::<Visibility>(segment),
            Some(&Visibility::Inherited)
        );
    }
}

/// How the autopilot paces each Stage: every landing's time, fuel on
/// arrival and Miner, the lowest fuel between Pads and the clear time.
/// `cargo test flight_report -- --ignored --nocapture`.
#[test]
#[ignore]
fn flight_report() {
    for stage in 0..2 {
        let mut session = Session::new_run(&autopilot_tuning());
        session.cabinet = CABINET;
        session.stage = stage;
        let mut app = build_app_in(autopilot_tuning(), session, DT, None);
        app.add_systems(PostUpdate, clear_the_static)
            .init_resource::<Landings>()
            .add_systems(Update, log_landings);
        let cavern = app.world().resource::<Cavern>().clone();
        let tank = pilot(&mut app).flight.fuel;
        let (mut seconds, mut low, mut seen) = (0.0f32, f32::INFINITY, 0);
        println!("Stage 2-{}: tank {tank}", stage + 1);
        while seconds < 200.0 && app.world().resource::<Log>().cleared == 0 {
            app.update();
            seconds += DT;
            let f = pilot(&mut app).flight;
            low = low.min(f.fuel);
            let landings = app.world().resource::<Landings>().0.clone();
            for &pad in &landings[seen..] {
                let p = cavern.pads[pad];
                println!(
                    "  {seconds:6.1}s pad {pad:2} {:?}{} fuel {:5.1}, lowest since last {low:5.1}",
                    p.kind,
                    if p.miner { " (Miner)" } else { "" },
                    f.fuel
                );
                low = f32::INFINITY;
            }
            seen = landings.len();
        }
        println!("  cleared after {seconds:.1}s");
    }
}

/// The sounds sent over `s` seconds of play.
fn heard(app: &mut App, s: f32) -> Vec<crate::audio::Sfx> {
    let mut all = Vec::new();
    for _ in 0..(s / DT).round() as usize {
        app.update();
        let mut messages = app
            .world_mut()
            .resource_mut::<Messages<crate::audio::PlaySfx>>();
        all.extend(messages.drain().map(|m| m.0));
    }
    all
}

#[test]
fn the_wren_rumbles_while_thrusting_ticks_as_it_turns_and_sounds_its_shot() {
    use crate::audio::Sfx;
    let mut app = app();
    press(&mut app, &[]);
    assert!(
        !heard(&mut app, 0.5).contains(&Sfx::Engine),
        "silent on the Pad"
    );
    press(&mut app, &[Button::A]);
    let thrust = heard(&mut app, 0.5);
    let engine = thrust.iter().filter(|s| **s == Sfx::Engine).count();
    assert!((4..=6).contains(&engine), "{thrust:?}");
    press(&mut app, &[Button::A, Button::Right]);
    assert!(heard(&mut app, 0.3).contains(&Sfx::TurnTick));
    press(&mut app, &[Button::B]);
    assert!(heard(&mut app, 0.1).contains(&Sfx::FlierShot));
}
