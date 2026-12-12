//! Cabinet 2's maze chase running in a headless App: the switch, the Hero
//! waiting for the first press, the autopilot clearing a Stage through the
//! clear's flash and wipe, a lost life, and the bonuses.

use std::time::Duration;

use bevy::state::app::StatesPlugin;
use bevy::time::TimeUpdateStrategy;

use super::grid::tests::{corridor, spec};
use super::station::{Phase, Station};
use super::*;
use crate::audio::PlaySfx;
use crate::display::GameCamera;
use crate::flow::Paused;
use crate::input::{Button, Controls};
use crate::kit::{Hero, HeroStruck, KitPlugin, StageClock};
use crate::sprites::Sprites;

pub(super) const DT: f32 = 1.0 / 60.0;

#[derive(Resource, Default)]
pub(super) struct Log {
    pub lives_lost: usize,
    pub cleared: usize,
    pub score: Vec<u64>,
    pub sfx: Vec<crate::audio::Sfx>,
}

fn collect(
    mut log: ResMut<Log>,
    mut lost: MessageReader<LifeLost>,
    mut cleared: MessageReader<StageCleared>,
    mut score: MessageReader<ScoreGained>,
    mut sfx: MessageReader<PlaySfx>,
) {
    log.sfx.extend(sfx.read().map(|s| s.0));
    log.lives_lost += lost.read().count();
    log.cleared += cleared.read().count();
    log.score.extend(score.read().map(|s| s.0));
}

pub(super) fn tuning(maze: bool, autopilot: bool) -> Tuning {
    let mut t = Tuning {
        debug_keys: true,
        ..Tuning::default()
    };
    t.maze.enabled = maze;
    t.maze.debug_autopilot = autopilot;
    t
}

pub(super) fn build(tuning: Tuning, stage: usize, mazes: Option<Vec<Maze>>) -> App {
    let mut session = Session::new_run(&tuning);
    session.cabinet = CABINET;
    session.stage = stage;
    build_session(tuning, session, mazes)
}

/// The App on this Cabinet's Stage for `session` (a Run, Practice or a
/// demo).
fn build_session(tuning: Tuning, session: Session, mazes: Option<Vec<Maze>>) -> App {
    let mut app = App::new();
    app.add_plugins((MinimalPlugins, StatesPlugin))
        .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_secs_f32(
            DT,
        )))
        .insert_resource(tuning)
        .insert_resource(session)
        .init_resource::<Paused>()
        .init_resource::<Sprites>()
        .init_resource::<Controls>()
        .init_resource::<Log>()
        .init_resource::<ButtonInput<KeyCode>>()
        .init_state::<Screen>()
        .add_message::<ScoreGained>()
        .add_message::<LifeLost>()
        .add_message::<StageCleared>()
        .add_message::<PlaySfx>()
        .add_plugins((KitPlugin, MazePlugin))
        .add_systems(Last, collect);
    if let Some(mazes) = mazes {
        app.insert_resource(MazesOverride(mazes));
    }
    app.world_mut().spawn((GameCamera, Transform::default()));
    app.world_mut()
        .resource_mut::<NextState<Screen>>()
        .set(Screen::Playing);
    app.update();
    app
}

/// Runs until `done` or `limit` game seconds; returns the seconds run.
fn run_until(app: &mut App, limit: f32, done: impl Fn(&App) -> bool) -> f32 {
    let mut t = 0.0;
    while t < limit && !done(app) {
        app.update();
        t += DT;
    }
    t
}

pub(super) fn station(app: &App) -> &Station {
    app.world().resource::<Station>()
}

fn hero_at(app: &mut App) -> Vec2 {
    let mut q = app.world_mut().query_filtered::<&Transform, With<Hero>>();
    q.single(app.world()).unwrap().translation.truncate()
}

fn press(app: &mut App, buttons: &[Button]) {
    app.world_mut().resource_mut::<Controls>().script(buttons);
}

#[test]
fn headlong_plays_unless_the_maze_is_switched_on() {
    let app = build(tuning(false, false), 0, None);
    assert!(app.world().get_resource::<Station>().is_none());
    let app = build(tuning(true, false), 0, None);
    let s = station(&app);
    assert_eq!(s.maze().name, "INTAKE");
    assert!(
        app.world()
            .get_resource::<crate::cabinets::driver::road::Road>()
            .is_none(),
        "HEADLONG's road isn't built"
    );
}

#[test]
fn nothing_moves_until_the_first_press_then_the_hero_keeps_running() {
    let mut app = build(tuning(true, false), 0, None);
    let start = super::grid::cell_center(station(&app).maze().start);
    run_until(&mut app, 2.0, |_| false);
    assert_eq!(hero_at(&mut app), start);
    assert!(!station(&app).started);
    press(&mut app, &[Button::Up]);
    app.update();
    press(&mut app, &[]);
    run_until(&mut app, 1.0, |_| false);
    assert!(station(&app).started);
    let moved = hero_at(&mut app).y - start.y;
    assert!(
        (55.0..=65.0).contains(&moved),
        "about 60 px up the spine in a second, ran {moved}"
    );
    let maze = station(&app).maze();
    assert!(
        maze.nodes_left < maze.nodes_total,
        "Nodes went out on the way"
    );
}

#[test]
fn the_autopilot_clears_maze_1_1_and_the_stage() {
    // Invincible, as `stages-web.sh` plays it: this checks the Stage's flow
    // and its score, not the dodging (the Stage checks hold that).
    let mut tuning = tuning(true, true);
    tuning.invincible_hero = true;
    // Maze 1-1 as a Stage of its own.
    let mut app = build(tuning, 0, Some(vec![stage(0)[0].clone()]));
    let nodes = station(&app).maze().nodes_total as u64;
    let breakers = station(&app).maze().breakers.len() as u64;
    let seconds = run_until(&mut app, 120.0, |a| a.world().resource::<Log>().cleared > 0);
    let thrown = breakers - station(&app).maze().breakers.len() as u64;
    let log = app.world().resource::<Log>();
    assert_eq!(log.cleared, 1, "no Stage clear in {seconds:.0} s");
    assert!(seconds > 15.0, "implausibly quick: {seconds:.1} s");
    let t = &Tuning::default().maze.score;
    let total: u64 = log.score.iter().sum();
    assert_eq!(
        total,
        nodes * t.node + thrown * t.breaker + t.maze_clear + t.stage_clear + t.no_miss
    );
    let clock = app.world().resource::<StageClock>();
    assert_eq!(clock.progress, 1.0);
    assert!(clock.designed > 20.0, "designed {:.1} s", clock.designed);
}

#[test]
fn a_clear_flashes_wipes_to_the_next_maze_and_the_last_clears_the_stage() {
    let mazes = vec![corridor("#S..P#"), corridor("#S...P#")];
    let mut app = build(tuning(true, true), 0, Some(mazes));
    run_until(&mut app, 5.0, |a| {
        matches!(station(a).phase, Phase::Flash { .. })
    });
    assert_eq!(station(&app).index, 0);
    let flash = run_until(&mut app, 5.0, |a| {
        matches!(station(a).phase, Phase::Wipe { .. })
    });
    assert!((flash - 1.2).abs() < 0.05, "flashed {flash:.2} s");
    let wipe = run_until(&mut app, 5.0, |a| station(a).phase == Phase::Play);
    assert!((wipe - 0.8).abs() < 0.05, "wiped {wipe:.2} s");
    let s = station(&app);
    assert_eq!(s.index, 1);
    assert!(!s.started, "the next maze waits for a press");
    assert_eq!(app.world().resource::<Log>().cleared, 0);
    run_until(&mut app, 10.0, |a| a.world().resource::<Log>().cleared > 0);
    assert_eq!(app.world().resource::<Log>().cleared, 1);
    assert_eq!(station(&app).index, 1);
}

#[test]
fn a_lost_life_puts_the_hero_back_at_the_start_and_keeps_the_nodes_out() {
    let maze = Maze::parse(&spec(&["#", "#S.........P#", "#=#", "#C#"])).unwrap();
    let mut tuning = tuning(true, true);
    tuning.maze.hero.hit_stop_seconds = 0.0;
    let mut app = build(tuning, 0, Some(vec![maze]));
    run_until(&mut app, 0.7, |_| false);
    let out = station(&app).maze().nodes_out();
    assert!(out >= 2, "{out} Nodes out");
    app.world_mut().write_message(HeroStruck { from: None });
    app.update();
    app.update();
    assert_eq!(app.world().resource::<Log>().lives_lost, 1);
    let s = station(&app);
    assert_eq!(s.runner.cell, s.maze().start);
    assert!(s.respawn.is_some() && !s.started);
    assert_eq!(s.maze().nodes_out(), out, "Nodes put out stay out");
    let respawn = run_until(&mut app, 3.0, |a| station(a).respawn.is_none());
    assert!(
        (respawn - 1.0).abs() < 0.05,
        "respawned after {respawn:.2} s"
    );
    app.update();
    assert!(station(&app).started, "the autopilot runs again");
    run_until(&mut app, 5.0, |a| a.world().resource::<Log>().cleared > 0);
    let log = app.world().resource::<Log>();
    assert_eq!(log.cleared, 1);
    let t = &Tuning::default().maze.score;
    assert!(
        !log.score.contains(&t.no_miss),
        "no no-miss bonus after a lost life"
    );
}

#[test]
fn the_bulkheads_flash_foam_when_a_maze_clears() {
    let mazes = vec![corridor("#S..P#"), corridor("#S...P#")];
    let mut app = build(tuning(true, true), 0, Some(mazes));
    app.update();
    let lit = |app: &mut App| {
        let mut q = app
            .world_mut()
            .query_filtered::<&Visibility, With<super::view::FlashPlate>>();
        q.iter(app.world())
            .map(|v| *v == Visibility::Inherited)
            .collect::<Vec<_>>()
    };
    assert!(lit(&mut app).iter().all(|&on| !on));
    run_until(&mut app, 5.0, |a| {
        matches!(station(a).phase, Phase::Flash { .. })
    });
    let mut seen = Vec::new();
    while matches!(station(&app).phase, Phase::Flash { .. }) {
        app.update();
        let w = lit(&mut app);
        assert!(!w.is_empty());
        seen.push(w[0]);
    }
    let flashes = seen.windows(2).filter(|p| !p[0] && p[1]).count() + usize::from(seen[0]);
    assert_eq!(flashes, 3, "three Foam flashes: {seen:?}");
}

#[test]
fn nodes_click_up_the_scale_the_clear_sounds_and_the_maze_has_its_music() {
    use crate::audio::Sfx;
    use crate::audio::maze::MazeMusic;
    let app = build(tuning(false, false), 0, None);
    assert!(app.world().get_resource::<MazeMusic>().is_none());
    let mut app = build(tuning(true, true), 0, Some(vec![stage(0)[0].clone()]));
    assert!(app.world().get_resource::<MazeMusic>().is_some());
    run_until(&mut app, 120.0, |a| a.world().resource::<Log>().cleared > 0);
    let sfx = &app.world().resource::<Log>().sfx;
    let clicks = sfx
        .iter()
        .filter(|s| format!("{s:?}").starts_with("NodeClick"))
        .count();
    assert_eq!(clicks, station(&app).maze().nodes_total as usize);
    assert_eq!(sfx.first(), Some(&Sfx::NodeClick1));
    let last_click = sfx.iter().rposition(|s| *s == Sfx::NodeClick10).unwrap();
    assert_eq!(sfx.get(last_click + 1), Some(&Sfx::MazeClear));
    assert!(
        !app.world().resource::<MazeMusic>().run_out,
        "Stage 1 has none"
    );
}

#[test]
fn the_sumps_run_out_starts_in_the_last_mazes_last_nodes() {
    use crate::audio::maze::{MazeMusic, RUN_OUT_NODES};
    // Maze 2-3, the Sumps' last, as a Stage of its own.
    let mut app = build(tuning(true, true), 1, Some(vec![stage(1)[2].clone()]));
    let total = station(&app).maze().nodes_total;
    assert!(total > RUN_OUT_NODES);
    app.update();
    assert!(!app.world().resource::<MazeMusic>().run_out);
    run_until(&mut app, 120.0, |a| {
        station(a).maze().nodes_left <= RUN_OUT_NODES
    });
    app.update();
    assert!(app.world().resource::<MazeMusic>().run_out);
}

/// A corridor with the Coil's door above its middle: Hob comes out right
/// next to the Hero.
fn ambush() -> Maze {
    let mut s = spec(&["#", "#####C#", "#####=#", "#S.........P#"]);
    s.hunters.push(super::grid::HunterSpec {
        kind: "hob".into(),
        release_seconds: 0.0,
    });
    Maze::parse(&s).unwrap()
}

#[test]
fn hunters_wait_for_the_first_move_then_a_touch_costs_a_life_and_sends_them_home() {
    use super::hunters::{Doing, Pack};
    let mut tuning = tuning(true, false);
    tuning.maze.hero.hit_stop_seconds = 0.0;
    let mut app = build(tuning, 0, Some(vec![ambush()]));
    run_until(&mut app, 3.0, |_| false);
    let pack = app.world().resource::<Pack>();
    assert_eq!(
        pack.hunters[0].doing,
        Doing::Wait,
        "nothing moves before a press"
    );
    // One tap right: the Hero runs along the corridor; Hob comes out of the
    // door above it and turns after it, but the Hero runs into the wall at
    // the end and Hob catches up.
    press(&mut app, &[Button::Right]);
    app.update();
    press(&mut app, &[]);
    let seconds = run_until(&mut app, 10.0, |a| {
        a.world().resource::<Log>().lives_lost > 0
    });
    assert_eq!(
        app.world().resource::<Log>().lives_lost,
        1,
        "not caught in {seconds:.1} s"
    );
    app.update();
    let pack = app.world().resource::<Pack>();
    assert_eq!(pack.hunters[0].doing, Doing::Wait, "back in the Coil");
    assert_eq!(pack.clock, 0.0);
    assert!(!station(&app).started);
    // Still waiting a while later, until the Hero moves again.
    run_until(&mut app, 3.0, |_| false);
    assert_eq!(app.world().resource::<Pack>().hunters[0].doing, Doing::Wait);
}

#[test]
fn an_invincible_hero_and_a_demo_are_never_caught() {
    let mut tuning = tuning(true, false);
    tuning.invincible_hero = true;
    let mut app = build(tuning, 0, Some(vec![ambush()]));
    press(&mut app, &[Button::Right]);
    app.update();
    press(&mut app, &[]);
    run_until(&mut app, 6.0, |_| false);
    assert_eq!(app.world().resource::<Log>().lives_lost, 0);
}

/// Attract Mode's demo of this Cabinet, as `demo::start` sets it up: no
/// debug keys, the autopilot on because a [`crate::demo::Demo`] is, and
/// the maze chase switched on (it is behind its switch until slice H).
fn demo_app() -> App {
    let mut tuning = Tuning::default();
    tuning.maze.enabled = true;
    let session = Session::new_demo(CABINET, &tuning);
    let mut app = build_session(tuning, session, None);
    app.insert_resource(crate::demo::Demo::default());
    app
}

#[test]
fn the_demo_plays_maze_1_1_for_20_seconds_untouched_through_its_first_breaker() {
    use super::hunters::{HunterMode, Pack};
    let mut app = demo_app();
    assert_eq!(station(&app).maze().name, "INTAKE");
    let breakers = station(&app).maze().breakers.len();
    let t = Tuning::default().maze;
    let mut touched = 0;
    let mut out = false;
    let mut seconds = 0.0;
    while seconds < 20.0 {
        app.update();
        seconds += DT;
        let s = station(&app);
        let pack = app.world().resource::<Pack>();
        out |= pack.hunters.iter().any(|h| h.mode() == HunterMode::Out);
        // A demo's Hero can't lose a life, so count the touches that would
        // have cost one.
        if s.runner.crawl.is_none() && pack.touching(s.runner.position(), &t).is_some() {
            touched += 1;
        }
    }
    let s = station(&app);
    assert_eq!(s.index, 0, "still maze 1-1");
    assert!(out, "Hob came out of the Coil");
    assert_eq!(touched, 0, "a hunter touched the Hero on {touched} frames");
    assert!(
        s.maze().breakers.len() < breakers,
        "the first Breaker was thrown"
    );
    assert!(
        s.maze().nodes_out() >= 40,
        "{} Nodes out",
        s.maze().nodes_out()
    );
    assert_eq!(app.world().resource::<Log>().lives_lost, 0);
}

#[test]
fn practice_starts_maze_1_1_with_fresh_lives_and_no_power_ups() {
    use super::power::PowerUps;
    let mut tuning = tuning(true, false);
    tuning.debug_keys = false;
    let app = build_session(
        tuning.clone(),
        Session::new_practice(CABINET, &tuning),
        None,
    );
    assert_eq!(station(&app).index, 0);
    assert_eq!(station(&app).maze().name, "INTAKE");
    assert!(!station(&app).started, "it waits for the first press");
    let s = app.world().resource::<Session>();
    assert_eq!(s.lives, tuning.starting_lives);
    assert_eq!(s.stage, 0);
    assert_eq!(*app.world().resource::<PowerUps>(), PowerUps::default());
}
