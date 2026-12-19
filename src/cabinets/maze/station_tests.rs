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
    tuning.maze = super::tuning::rules();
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

// The Arc (#257 slice B).

use super::arc::Arc;

/// A long corridor, the start at its left end, and one hunter of `kind`
/// (released late, so the tests place it); Warden walks the corridor's
/// right end.
fn line_maze(kind: &str) -> Maze {
    let mut s = spec(&[
        "#",
        "#S.......................#",
        "#=####################P#",
        "#C#",
    ]);
    s.hunters.push(super::grid::HunterSpec {
        kind: kind.into(),
        release_seconds: 60.0,
    });
    if kind == "warden" {
        s.beats.insert("warden".into(), vec![(23, 1), (24, 1)]);
    }
    Maze::parse(&s).unwrap()
}

fn arc(app: &App) -> &Arc {
    app.world().resource::<Arc>()
}

/// Starts the Hero running right and lets it get going.
fn start_running(app: &mut App) {
    press(app, &[Button::Right]);
    press(app, &[]);
    for _ in 0..6 {
        app.update();
    }
}

#[test]
fn a_press_fires_down_the_corridor_and_kills_for_points() {
    let mut app = build(line_maze("hob"), PowerUps::default());
    start_running(&mut app);
    let at = station(&app).runner.cell;
    place_hob(&mut app, at + IVec2::new(6, 0));
    press(&mut app, &[Button::A]);
    assert_eq!(pack(&app).hunters[0].mode(), HunterMode::Killed);
    let kill = Tuning::default().maze.score.kill;
    assert!(log(&app).score.contains(&kill), "{:?}", log(&app).score);
    assert!(log(&app).sfx.contains(&Sfx::ArcCrack));
    assert!(log(&app).sfx.contains(&Sfx::Kill1));
    assert!(!arc(&app).is_ready(), "it recharges");
    let bolt = arc(&app).bolt.clone().expect("the bolt shows");
    assert_eq!(bolt.way, IVec2::X, "the way the Hero faces");
    assert_eq!(bolt.cells.len(), 8);
    assert_eq!(log(&app).lives_lost, 0);
}

#[test]
fn it_misses_beyond_its_range_and_long_arc_reaches_further() {
    let mut app = build(line_maze("hob"), PowerUps::default());
    start_running(&mut app);
    let at = station(&app).runner.cell;
    place_hob(&mut app, at + IVec2::new(11, 0));
    press(&mut app, &[Button::A]);
    assert_eq!(
        pack(&app).hunters[0].mode(),
        HunterMode::Out,
        "out of reach"
    );

    let power = PowerUps {
        long_arc: 2,
        ..PowerUps::default()
    };
    let mut app = build(line_maze("hob"), power);
    start_running(&mut app);
    let at = station(&app).runner.cell;
    place_hob(&mut app, at + IVec2::new(11, 0));
    press(&mut app, &[Button::A]);
    assert_eq!(pack(&app).hunters[0].mode(), HunterMode::Killed, "12 tiles");
}

#[test]
fn while_it_recharges_a_press_clicks_dry_and_then_it_is_ready_again() {
    let mut app = build(line_maze("hob"), PowerUps::default());
    start_running(&mut app);
    press(&mut app, &[Button::A]);
    press(&mut app, &[]);
    let at = station(&app).runner.cell;
    place_hob(&mut app, at + IVec2::new(4, 0));
    press(&mut app, &[Button::B]);
    assert!(log(&app).sfx.contains(&Sfx::ArcDry));
    assert_eq!(pack(&app).hunters[0].mode(), HunterMode::Out, "no shot");
    assert_eq!(arc(&app).shots, 1);
    // Out of the way, and ready again after its 1.2 s.
    place_hob(&mut app, IVec2::new(1, 3));
    app.world_mut().resource_mut::<Pack>().hunters[0].doing = Doing::Wait;
    let mut frames = 0;
    while !arc(&app).is_ready() && frames < 200 {
        app.update();
        frames += 1;
    }
    let seconds = frames as f32 * DT;
    assert!((seconds - 1.2).abs() < 0.1, "ready after {seconds:.2} s");
    app.update();
    assert!(log(&app).sfx.contains(&Sfx::ArcReady));
}

#[test]
fn fast_charge_recharges_sooner() {
    let power = PowerUps {
        fast_charge: 2,
        ..PowerUps::default()
    };
    let mut app = build(line_maze("hob"), power);
    start_running(&mut app);
    press(&mut app, &[Button::A]);
    assert!((arc(&app).recharge_full - 0.7).abs() < 1e-4);
}

#[test]
fn before_the_first_move_a_press_only_clicks() {
    let mut app = build(line_maze("hob"), PowerUps::default());
    press(&mut app, &[Button::A]);
    assert!(log(&app).sfx.contains(&Sfx::ArcDry));
    assert!(arc(&app).is_ready());
    assert_eq!(arc(&app).shots, 0);
}

#[test]
fn a_warden_caught_charging_is_a_counter_for_triple() {
    let mut app = build(line_maze("warden"), PowerUps::default());
    start_running(&mut app);
    let at = station(&app).runner.cell;
    place_hob(&mut app, at + IVec2::new(5, 0));
    app.world_mut().resource_mut::<Pack>().hunters[0].doing = Doing::Charge { way: -IVec2::X };
    press(&mut app, &[Button::A]);
    let counter = Tuning::default().maze.score.counter;
    assert!(log(&app).score.contains(&counter), "{:?}", log(&app).score);
    assert!(log(&app).sfx.contains(&Sfx::WardenCounter));
}

#[test]
fn a_lost_life_leaves_the_arc_ready() {
    let mut app = build(line_maze("hob"), PowerUps::default());
    start_running(&mut app);
    press(&mut app, &[Button::A]);
    assert!(!arc(&app).is_ready());
    app.world_mut().write_message(HeroStruck { from: None });
    app.update();
    app.update();
    assert_eq!(log(&app).lives_lost, 1);
    assert!(arc(&app).is_ready());
    assert!(arc(&app).bolt.is_none());
}

#[test]
fn a_kill_scores_at_the_chain_and_steps_it_up() {
    let mut app = build(line_maze("hob"), PowerUps::default());
    start_running(&mut app);
    let t = Tuning::default().maze;
    let mut c = super::chain::Chain::default();
    c.on_kill(&t.chain);
    c.on_kill(&t.chain);
    app.insert_resource(c);
    let at = station(&app).runner.cell;
    place_hob(&mut app, at + IVec2::new(6, 0));
    press(&mut app, &[Button::A]);
    assert_eq!(pack(&app).hunters[0].mode(), HunterMode::Killed);
    assert!(
        log(&app).score.contains(&(t.score.kill * 3)),
        "{:?}",
        log(&app).score
    );
    assert!(
        log(&app).sfx.contains(&Sfx::Kill3),
        "the burst rises with the Chain"
    );
    assert!(log(&app).sfx.contains(&Sfx::ChainUp));
    assert_eq!(
        app.world().resource::<super::chain::Chain>().multiplier(),
        4
    );
}
