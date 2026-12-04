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

fn app_with(tuning: Tuning) -> App {
    app_stepping(tuning, DT)
}

/// The App stepping `step` seconds per frame.
fn app_stepping(tuning: Tuning, step: f32) -> App {
    let mut session = Session::new_run(&tuning);
    session.cabinet = CABINET;
    let mut app = App::new();
    app.add_plugins((MinimalPlugins, StatesPlugin))
        .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_secs_f32(
            step,
        )))
        .insert_resource(tuning)
        .insert_resource(session)
        .init_resource::<Paused>()
        .init_resource::<Sprites>()
        .init_resource::<Controls>()
        .init_resource::<ButtonInput<KeyCode>>()
        .init_resource::<Log>()
        .init_state::<Screen>()
        .add_message::<ScoreGained>()
        .add_message::<LifeLost>()
        .add_message::<StageCleared>()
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

fn pilot(app: &mut App) -> Pilot {
    let mut q = app.world_mut().query_filtered::<&Pilot, With<Wren>>();
    q.single(app.world()).unwrap().clone()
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
fn both_stage_files_parse_and_have_a_route_ending_on_the_exit_pad() {
    for stage in 0..2 {
        let cavern = stage_cavern(stage);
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
