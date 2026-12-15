//! The station's parts in a headless App: the capsule and its Power-ups,
//! and the Shield.

use std::time::Duration;

use bevy::state::app::StatesPlugin;
use bevy::time::TimeUpdateStrategy;

use super::grid::tests::{corridor, spec};
use super::power::PowerUps;
use super::station::Station;
use super::*;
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
fn the_capsule_appears_at_half_the_nodes_and_gives_its_power_up() {
    // Nodes at 2 and 4, the capsule spot between them.
    let mut app = build(corridor("#S.P.#"), PowerUps::default());
    run_to(&mut app, Button::Right, 3);
    app.update();
    let sfx = &log(&app).sfx;
    assert!(sfx.contains(&Sfx::CapsuleAppear));
    assert!(sfx.contains(&Sfx::PowerUpCharge), "F taken: {sfx:?}");
    let power = *app.world().resource::<PowerUps>();
    assert_eq!(power.fast_charge, 1);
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
        fast_charge: 2,
        ..PowerUps::default()
    };
    let mut app = build(corridor("#S.P.#"), power);
    run_to(&mut app, Button::Right, 3);
    app.update();
    assert!(log(&app).score.contains(&1000));
    assert!(log(&app).sfx.contains(&Sfx::Medal));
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

// The Shield meets the hunters.

use super::hunters::{Doing, HunterMode, Pack};

/// A corridor with Hob in the Coil (released late, so the tests place it).
fn hob_maze() -> Maze {
    let mut s = spec(&["#", "#.S..........P#", "#=#", "#C#"]);
    s.hunters.push(super::grid::HunterSpec {
        kind: "hob".into(),
        release_seconds: 60.0,
    });
    Maze::parse(&s).unwrap()
}

fn pack(app: &App) -> &Pack {
    app.world().resource::<Pack>()
}

/// Puts Hob out in the maze at `cell`, walking.
fn place_hob(app: &mut App, cell: IVec2) {
    let mut pack = app.world_mut().resource_mut::<Pack>();
    let h = &mut pack.hunters[0];
    h.doing = Doing::Walk;
    h.cell = cell;
    h.target = None;
    h.progress = 0.0;
    h.heading = IVec2::ZERO;
}

#[test]
fn the_shield_kills_the_hunter_that_touched_the_hero() {
    let power = PowerUps {
        shield: true,
        ..PowerUps::default()
    };
    let mut app = build(hob_maze(), power);
    press(&mut app, &[Button::Left]);
    press(&mut app, &[]);
    for _ in 0..30 {
        app.update();
    }
    let at = station(&app).runner.cell;
    place_hob(&mut app, at + IVec2::X);
    for _ in 0..30 {
        app.update();
    }
    assert_eq!(log(&app).lives_lost, 0, "the Shield took it");
    assert!(log(&app).sfx.contains(&Sfx::ShieldBreak));
    assert_eq!(pack(&app).hunters[0].mode(), HunterMode::Killed);
    let node = Tuning::default().maze.score.node;
    assert!(
        log(&app).score.iter().all(|&p| p == node),
        "no score for a Shield: {:?}",
        log(&app).score
    );
}

#[test]
fn a_capsule_out_at_a_lost_life_stays_with_its_time() {
    // Two Nodes behind the start keep the maze from clearing; the capsule
    // shows once four are out, after the Hero has passed its tile.
    let mut app = build(corridor("#..S.P....#"), PowerUps::default());
    press(&mut app, &[Button::Right]);
    press(&mut app, &[]);
    for _ in 0..120 {
        if matches!(station(&app).capsule, super::power::Capsule::Out { .. }) {
            break;
        }
        app.update();
    }
    // Back off the capsule's tile so it isn't taken: stand at the far end.
    for _ in 0..120 {
        app.update();
    }
    let super::power::Capsule::Out { left } = station(&app).capsule else {
        panic!("the capsule should be out: {:?}", station(&app).capsule);
    };
    app.world_mut().write_message(HeroStruck { from: None });
    app.update();
    app.update();
    assert_eq!(log(&app).lives_lost, 1);
    for _ in 0..60 {
        app.update();
    }
    let super::power::Capsule::Out { left: after } = station(&app).capsule else {
        panic!("still out after the lost life");
    };
    assert!(
        (left - after).abs() < 0.1,
        "its clock waits for the Hero: {left} then {after}"
    );
}
