//! The station's parts in a headless App (#233 slice C): Slam, Breakers and
//! the surge, the capsule and its Power-ups, the Shield and the lockdown
//! klaxon.

use std::time::Duration;

use bevy::state::app::StatesPlugin;
use bevy::time::TimeUpdateStrategy;

use super::grid::tests::{corridor, spec};
use super::hunters::Surge;
use super::power::PowerUps;
use super::station::Station;
use super::*;
use crate::audio::maze::SurgeCue;
use crate::audio::{PlaySfx, Sfx};
use crate::display::GameCamera;
use crate::flow::Paused;
use crate::input::{Button, Controls};
use crate::kit::{HeroStruck, KitPlugin};
use crate::sprites::Sprites;

const DT: f32 = 1.0 / 60.0;

#[derive(Resource, Default)]
struct Log {
    lives_lost: usize,
    score: Vec<u64>,
    sfx: Vec<Sfx>,
}

fn collect(
    mut log: ResMut<Log>,
    mut lost: MessageReader<LifeLost>,
    mut score: MessageReader<ScoreGained>,
    mut sfx: MessageReader<PlaySfx>,
) {
    log.sfx.extend(sfx.read().map(|s| s.0));
    log.lives_lost += lost.read().count();
    log.score.extend(score.read().map(|s| s.0));
}

fn build(maze: Maze, power: PowerUps) -> App {
    let mut tuning = Tuning {
        debug_keys: true,
        ..Tuning::default()
    };
    tuning.maze.enabled = true;
    tuning.maze.hero.hit_stop_seconds = 0.0;
    let mut session = Session::new_run(&tuning);
    session.cabinet = CABINET;
    session.power_ups = power.to_json();
    let mut app = App::new();
    app.add_plugins((MinimalPlugins, StatesPlugin))
        .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_secs_f32(
            DT,
        )))
        .insert_resource(tuning)
        .insert_resource(session)
        .insert_resource(MazesOverride(vec![maze]))
        .init_resource::<Paused>()
        .init_resource::<Sprites>()
        .init_resource::<Controls>()
        .init_resource::<Log>()
        .init_resource::<ButtonInput<KeyCode>>()
        .init_resource::<crate::screens::hud::PowerUpReadout>()
        .init_state::<Screen>()
        .add_message::<ScoreGained>()
        .add_message::<LifeLost>()
        .add_message::<StageCleared>()
        .add_message::<PlaySfx>()
        .add_plugins((KitPlugin, MazePlugin))
        .add_systems(Last, collect);
    app.world_mut().spawn((GameCamera, Transform::default()));
    app.world_mut()
        .resource_mut::<NextState<Screen>>()
        .set(Screen::Playing);
    app.update();
    app
}

fn station(app: &App) -> &Station {
    app.world().resource::<Station>()
}

fn log(app: &App) -> &Log {
    app.world().resource::<Log>()
}

fn press(app: &mut App, buttons: &[Button]) {
    app.world_mut().resource_mut::<Controls>().script(buttons);
    app.update();
}

/// Presses `way` once, then runs until the Hero reaches column `x` (or
/// two seconds pass).
fn run_to(app: &mut App, way: Button, x: i32) {
    press(app, &[way]);
    press(app, &[]);
    for _ in 0..120 {
        if station(app).runner.cell.x == x {
            break;
        }
        app.update();
    }
}

#[test]
fn a_slam_shuts_the_door_just_run_through_for_a_pip() {
    // The far wall stops the Hero three tiles past the door at 5; a Node
    // behind the start keeps the maze from clearing.
    let mut app = build(corridor("#.SP.D...#"), PowerUps::default());
    run_to(&mut app, Button::Right, 8);
    app.update();
    let door = IVec2::new(5, 1);
    assert!(!station(&app).maze().shutter(door).unwrap().shut);
    press(&mut app, &[Button::A, Button::B]);
    assert!(
        station(&app).maze().shutter(door).unwrap().shut,
        "A+B at once is one Slam"
    );
    assert_eq!(station(&app).slams_left, 2);
    assert_eq!(
        log(&app)
            .sfx
            .iter()
            .filter(|s| **s == Sfx::SlamClang)
            .count(),
        1
    );
    // Again at once: the door is shut already, so nothing in reach.
    press(&mut app, &[]);
    press(&mut app, &[Button::B]);
    assert_eq!(station(&app).slams_left, 2, "a dud costs nothing");
    assert!(log(&app).sfx.contains(&Sfx::SlamDud));
    // It opens after its 4 s.
    press(&mut app, &[]);
    for _ in 0..(4.1 / DT) as usize {
        app.update();
    }
    assert!(!station(&app).maze().shutter(door).unwrap().shut);
}

#[test]
fn a_breaker_starts_a_surge_that_a_lost_life_ends() {
    let mut app = build(corridor("#.S.o.P...#"), PowerUps::default());
    run_to(&mut app, Button::Right, 5);
    let surge = *app.world().resource::<Surge>();
    assert!(surge.is_on(), "the Breaker threw");
    assert!(station(&app).maze().breakers.is_empty());
    assert!(log(&app).score.contains(&50));
    assert!(log(&app).sfx.contains(&Sfx::BreakerThrow));
    assert_eq!(*app.world().resource::<SurgeCue>(), SurgeCue::On);
    app.world_mut().write_message(HeroStruck { from: None });
    app.update();
    app.update();
    assert_eq!(log(&app).lives_lost, 1);
    assert!(!app.world().resource::<Surge>().is_on());
    assert_eq!(*app.world().resource::<SurgeCue>(), SurgeCue::Off);
}

#[test]
fn long_surge_lengthens_the_surge() {
    let power = PowerUps {
        long_surge: 2,
        ..PowerUps::default()
    };
    let mut app = build(corridor("#So.P......#"), power);
    press(&mut app, &[Button::Right]);
    press(&mut app, &[]);
    for _ in 0..30 {
        app.update();
    }
    let left = app.world().resource::<Surge>().left;
    // 6 s, plus 2 × 1.5 s, less the half second or so since the throw.
    assert!((8.0..9.0).contains(&left), "{left}");
}

#[test]
fn the_capsule_appears_at_half_the_nodes_and_gives_its_power_up() {
    // Nodes at 2 and 4, the capsule spot between them.
    let mut app = build(corridor("#S.P.#"), PowerUps::default());
    run_to(&mut app, Button::Right, 3);
    app.update();
    let sfx = &log(&app).sfx;
    assert!(sfx.contains(&Sfx::CapsuleAppear));
    assert!(sfx.contains(&Sfx::PowerUpSpeed), "F taken: {sfx:?}");
    let power = *app.world().resource::<PowerUps>();
    assert_eq!(power.fleet, 1);
    let session = app.world().resource::<Session>();
    assert_eq!(
        PowerUps::from_session(&session.power_ups, &Default::default()),
        power
    );
    let readout = app
        .world()
        .resource::<crate::screens::hud::PowerUpReadout>();
    assert_eq!(readout.0[0].level, 1, "the HUD shows F at level 1");
}

#[test]
fn a_maxed_power_up_scores_instead() {
    let power = PowerUps {
        fleet: 2,
        ..PowerUps::default()
    };
    let mut app = build(corridor("#S.P.#"), power);
    run_to(&mut app, Button::Right, 3);
    app.update();
    assert!(log(&app).score.contains(&1000));
    assert!(log(&app).sfx.contains(&Sfx::Medal));
}

#[test]
fn fleet_runs_faster() {
    let power = PowerUps {
        fleet: 2,
        ..PowerUps::default()
    };
    let mut app = build(corridor("#S......................P#"), power);
    let x0 = station(&app).runner.position().x;
    press(&mut app, &[Button::Right]);
    press(&mut app, &[]);
    for _ in 0..58 {
        app.update();
    }
    let ran = station(&app).runner.position().x - x0;
    assert!((66.0..=70.0).contains(&ran), "68 px in a second, ran {ran}");
}

#[test]
fn the_shield_absorbs_a_touch_and_is_spent() {
    let power = PowerUps {
        shield: true,
        ..PowerUps::default()
    };
    let mut app = build(corridor("#S.P......#"), power);
    press(&mut app, &[Button::Right]);
    press(&mut app, &[]);
    app.world_mut().write_message(HeroStruck { from: None });
    app.update();
    app.update();
    assert_eq!(log(&app).lives_lost, 0, "the Shield took it");
    assert!(!app.world().resource::<PowerUps>().shield);
    assert!(log(&app).sfx.contains(&Sfx::ShieldBreak));
}

#[test]
fn lockdown_sounds_its_klaxon_and_swaps() {
    let mut s = spec(&["#", "#S.P.a.b.......#", "#=#", "#C#"]);
    s.lockdown_seconds = Some(9.0);
    s.lockdown_first_seconds = Some(1.5);
    let mut app = build(Maze::parse(&s).unwrap(), PowerUps::default());
    press(&mut app, &[Button::Right]);
    press(&mut app, &[]);
    for _ in 0..(1.6 / DT) as usize {
        app.update();
    }
    let sfx = &log(&app).sfx;
    assert!(sfx.contains(&Sfx::Klaxon));
    let m = station(&app).maze();
    assert!(!m.shutter(IVec2::new(5, 1)).unwrap().shut, "a opened");
    assert!(m.shutter(IVec2::new(7, 1)).unwrap().shut, "b shut");
    assert!(sfx.contains(&Sfx::ShutterThud));
}
