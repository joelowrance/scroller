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
use crate::kit::{Hero, HeroStruck, Invulnerable, KitPlugin, StageClock};
use crate::sprites::Sprites;

pub(super) const DT: f32 = 1.0 / 60.0;

#[derive(Resource, Default)]
pub(super) struct Log {
    pub lives_lost: usize,
    pub cleared: usize,
    pub score: Vec<u64>,
    pub sfx: Vec<crate::audio::Sfx>,
    pub killed: Vec<super::arc::Killed>,
}

fn collect(
    mut log: ResMut<Log>,
    mut lost: MessageReader<LifeLost>,
    mut cleared: MessageReader<StageCleared>,
    mut score: MessageReader<ScoreGained>,
    mut sfx: MessageReader<PlaySfx>,
    mut killed: MessageReader<super::arc::Killed>,
) {
    log.sfx.extend(sfx.read().map(|s| s.0));
    log.killed.extend(killed.read().copied());
    log.lives_lost += lost.read().count();
    log.cleared += cleared.read().count();
    log.score.extend(score.read().map(|s| s.0));
}

/// The shipped tuning, with the debug keys on (the Stage checks).
pub(super) fn tuning(autopilot: bool) -> Tuning {
    let mut t = Tuning {
        debug_keys: true,
        ..Tuning::default()
    };
    t.maze.debug_autopilot = autopilot;
    t
}

/// [`tuning`] at the rule tests' numbers ([`super::tuning::rules`]).
pub(super) fn rules(autopilot: bool) -> Tuning {
    let mut t = tuning(autopilot);
    t.maze = super::tuning::rules();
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
fn cabinet_2_is_the_maze_chase() {
    let app = build(rules(false), 0, None);
    assert_eq!(station(&app).maze().name, "INTAKE");
}

/// Every hunter's start grace (#269): the Hero blinks, untouchable, until
/// its first move and for `grace_seconds` after it.
#[test]
fn the_hero_is_untouchable_for_the_grace_after_its_first_move() {
    let mut app = build(tuning(false), 0, None);
    let grace = Tuning::default().maze.hero.grace_seconds;
    run_until(&mut app, 3.0, |_| false);
    let blinking = |app: &mut App| {
        let mut q = app
            .world_mut()
            .query_filtered::<&Invulnerable, With<Hero>>();
        q.single(app.world()).unwrap().0
    };
    assert!(blinking(&mut app) >= grace - 0.05, "full while it stands");
    press(&mut app, &[Button::Up]);
    app.update();
    press(&mut app, &[]);
    run_until(&mut app, grace - 0.5, |_| false);
    assert!(blinking(&mut app) > 0.0, "still blinking");
    run_until(&mut app, 0.6, |_| false);
    assert_eq!(blinking(&mut app), 0.0, "over");
}

#[test]
fn nothing_moves_until_the_first_press_then_the_hero_keeps_running() {
    let mut app = build(rules(false), 0, None);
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
    let speed = rules(false).maze.hero.speed;
    assert!(
        (moved - speed).abs() <= 5.0,
        "about {speed} px up the spine in a second, ran {moved}"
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
    let mut tuning = rules(true);
    tuning.invincible_hero = true;
    // Maze 1-1 as a Stage of its own.
    let mut app = build(tuning, 0, Some(vec![stage(0)[0].clone()]));
    let nodes = station(&app).maze().nodes_total as u64;
    let seconds = run_until(&mut app, 120.0, |a| a.world().resource::<Log>().cleared > 0);
    let log = app.world().resource::<Log>();
    assert_eq!(log.cleared, 1, "no Stage clear in {seconds:.0} s");
    assert!(seconds > 10.0, "implausibly quick: {seconds:.1} s");
    let t = &rules(false).maze.score;
    // The autopilot fires the Arc, and each kill scores at the Chain's
    // multiplier.
    assert!(!log.killed.is_empty(), "it fired and killed");
    for k in &log.killed {
        let m = u64::from(k.multiplier);
        let bases: &[u64] = if k.counter {
            &[t.counter]
        } else {
            &[t.kill, t.mite]
        };
        assert!(bases.iter().any(|b| k.points == b * m), "{k:?}");
    }
    let kills: u64 = log.killed.iter().map(|k| k.points).sum();
    let total: u64 = log.score.iter().sum();
    let bonuses = t.maze_clear + t.stage_clear + t.no_miss;
    let node_points = total - kills - bonuses;
    assert!(
        node_points > nodes * t.node,
        "the Chain multiplies the Nodes: {node_points}"
    );
    assert!(
        node_points <= nodes * t.node * u64::from(rules(false).maze.chain.max),
        "no Node pays more than ×8: {node_points}"
    );
    let clock = app.world().resource::<StageClock>();
    assert_eq!(clock.progress, 1.0);
    assert!(clock.designed > 20.0, "designed {:.1} s", clock.designed);
}

#[test]
fn a_clear_flashes_wipes_to_the_next_maze_and_the_last_clears_the_stage() {
    let mazes = vec![corridor("#S..P#"), corridor("#S...P#")];
    let mut app = build(rules(true), 0, Some(mazes));
    run_until(&mut app, 5.0, |a| {
        matches!(station(a).phase, Phase::Flash { .. })
    });
    assert_eq!(station(&app).index, 0);
    let flash = run_until(&mut app, 5.0, |a| {
        matches!(station(a).phase, Phase::Wipe { .. })
    });
    let t = rules(false).maze.clear;
    assert!(
        (flash - t.flash_seconds).abs() < 0.05,
        "flashed {flash:.2} s"
    );
    let wipe = run_until(&mut app, 5.0, |a| station(a).phase == Phase::Play);
    assert!((wipe - t.wipe_seconds).abs() < 0.05, "wiped {wipe:.2} s");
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
    let mut tuning = rules(true);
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
    let delay = rules(false).maze.hero.respawn_delay_seconds;
    assert!(
        (respawn - delay).abs() < 0.05,
        "respawned after {respawn:.2} s"
    );
    app.update();
    assert!(station(&app).started, "the autopilot runs again");
    run_until(&mut app, 5.0, |a| a.world().resource::<Log>().cleared > 0);
    let log = app.world().resource::<Log>();
    assert_eq!(log.cleared, 1);
    let t = &rules(false).maze.score;
    assert!(
        !log.score.contains(&t.no_miss),
        "no no-miss bonus after a lost life"
    );
}

#[test]
fn the_bulkheads_flash_foam_when_a_maze_clears() {
    let mazes = vec![corridor("#S..P#"), corridor("#S...P#")];
    let mut app = build(rules(true), 0, Some(mazes));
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
    let mut app = build(rules(true), 0, Some(vec![stage(0)[0].clone()]));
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
    // Every maze reaches MELTDOWN before its clear, so it ends on the
    // run-out song.
    assert!(app.world().resource::<MazeMusic>().run_out);
}

#[test]
fn the_music_climbs_with_the_pressure_and_runs_out_at_meltdown() {
    use crate::audio::MusicTempo;
    use crate::audio::maze::MazeMusic;
    let music = |a: &App| {
        (
            a.world().resource::<MazeMusic>().run_out,
            a.world().resource::<MusicTempo>().0,
        )
    };
    let near = |a: f32, b: f32| (a - b).abs() < 1e-4;
    // Stage 2's first two mazes, so the second shows the reset.
    let mut app = build(rules(true), 1, Some(stage(1)[..2].to_vec()));
    app.update();
    assert_eq!(music(&app), (false, 1.0));
    let mut heard = Vec::new();
    for want in 1..=3 {
        run_until(&mut app, 120.0, |a| station(a).pressure.step >= want);
        app.update();
        heard.push(music(&app));
    }
    assert!(!heard[0].0 && near(heard[0].1, 1.06), "ALARM: {heard:?}");
    assert!(!heard[1].0 && near(heard[1].1, 1.12), "LOCKDOWN: {heard:?}");
    assert!(heard[2].0 && near(heard[2].1, 1.18), "MELTDOWN: {heard:?}");
    // The next maze starts back on the Stage song at its written tempo.
    // (The autopilot can take minutes over 2-1's last Node, a stub under
    // the Coil door.)
    run_until(&mut app, 600.0, |a| station(a).index == 1);
    app.update();
    assert_eq!(music(&app), (false, 1.0));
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
    let mut tuning = rules(false);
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
    let mut tuning = rules(false);
    tuning.invincible_hero = true;
    let mut app = build(tuning, 0, Some(vec![ambush()]));
    press(&mut app, &[Button::Right]);
    app.update();
    press(&mut app, &[]);
    run_until(&mut app, 6.0, |_| false);
    assert_eq!(app.world().resource::<Log>().lives_lost, 0);
}

/// Attract Mode's demo of this Cabinet, as `demo::start` sets it up: no
/// debug keys, and the autopilot on because a [`crate::demo::Demo`] is.
fn demo_app() -> App {
    let tuning = rules(false);
    let session = Session::new_demo(CABINET, &tuning);
    let mut app = build_session(tuning, session, None);
    app.insert_resource(crate::demo::Demo::default());
    app
}

#[test]
fn the_demo_plays_maze_1_1_for_20_seconds_untouched_and_fires_the_arc() {
    use super::hunters::{HunterMode, Pack};
    let mut app = demo_app();
    assert_eq!(station(&app).maze().name, "INTAKE");
    let t = rules(false).maze;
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
        if pack.touching(s.runner.position(), &t).is_some() {
            touched += 1;
        }
    }
    let s = station(&app);
    assert_eq!(s.index, 0, "still maze 1-1");
    assert!(out, "Hob came out of the Coil");
    assert_eq!(touched, 0, "a hunter touched the Hero on {touched} frames");
    assert!(
        app.world().resource::<super::arc::Arc>().shots > 0,
        "it fired the Arc"
    );
    assert!(
        app.world().resource::<Log>().score.contains(&t.score.kill),
        "and killed with it"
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
    let mut tuning = rules(false);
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

fn chain(app: &App) -> &super::chain::Chain {
    app.world().resource::<super::chain::Chain>()
}

#[test]
fn nodes_taken_in_a_stream_climb_the_chain_and_a_lost_life_ends_it() {
    // 20 Nodes in a line: the 13th on scores at ×2.
    let maze = Maze::parse(&spec(&["#", "#S....................P#", "#=#", "#C#"])).unwrap();
    let mut tuning = rules(true);
    tuning.maze.hero.hit_stop_seconds = 0.0;
    let mut app = build(tuning, 0, Some(vec![maze]));
    run_until(&mut app, 5.0, |a| station(a).maze().nodes_out() >= 14);
    assert_eq!(chain(&app).multiplier(), 2);
    let node = rules(false).maze.score.node;
    let log = app.world().resource::<Log>();
    assert_eq!(log.score[..12], [node; 12]);
    assert_eq!(log.score[12], node * 2, "the 13th Node at ×2");
    assert!(log.sfx.contains(&crate::audio::Sfx::ChainUp));
    app.world_mut().write_message(HeroStruck { from: None });
    app.update();
    app.update();
    assert_eq!(app.world().resource::<Log>().lives_lost, 1);
    assert_eq!(chain(&app).multiplier(), 1, "a lost life ends the Chain");
}

#[test]
fn a_clear_ends_the_chain_and_the_next_maze_starts_at_x1() {
    let mazes = vec![corridor("#S..............P#"), corridor("#S...P#")];
    let mut app = build(rules(true), 0, Some(mazes));
    run_until(&mut app, 5.0, |a| chain(a).multiplier() == 2);
    assert_eq!(chain(&app).multiplier(), 2);
    // Kills keep it climbing (slice B sends them).
    let t = rules(false).maze.chain;
    app.world_mut()
        .resource_mut::<super::chain::Chain>()
        .on_kill(&t);
    run_until(&mut app, 5.0, |a| {
        matches!(station(a).phase, Phase::Flash { .. })
    });
    app.update();
    assert_eq!(chain(&app).multiplier(), 1, "the clear ends it");
    run_until(&mut app, 3.0, |a| station(a).index == 1);
    assert_eq!(chain(&app).multiplier(), 1, "the next maze starts at ×1");
}

#[test]
fn the_chain_breaks_on_bare_floor_when_its_window_runs_out() {
    // Two Nodes, then 6 bare tiles (0.75 s) against a 0.5 s window.
    let mut tuning = rules(true);
    tuning.maze.chain.window_seconds = 0.5;
    let t = tuning.maze.chain.clone();
    let mut app = build(tuning, 0, Some(vec![corridor("#S..      ..P#")]));
    run_until(&mut app, 2.0, |a| station(a).maze().nodes_out() >= 1);
    // Two kills (slice B sends them) put it at ×3.
    let mut c = chain(&app).clone();
    c.on_kill(&t);
    c.on_kill(&t);
    app.insert_resource(c);
    run_until(&mut app, 2.0, |a| chain(a).multiplier() == 1);
    assert_eq!(chain(&app).multiplier(), 1, "the window ran out");
    assert!(
        station(&app).maze().nodes_left > 0,
        "it broke on the bare floor, before the far Nodes"
    );
    let sfx = &app.world().resource::<Log>().sfx;
    assert!(
        sfx.contains(&crate::audio::Sfx::ChainBreak),
        "a break from ×3 buzzes"
    );
}

#[test]
fn meltdown_in_a_blackout_maze_puts_the_lights_out_and_a_lost_life_keeps_them_out() {
    use super::blackout::MaskCell;
    let mut maze = Maze::parse(&spec(&[
        "#",
        "#S.......................#",
        "#=#.....................P#",
        "#C#",
    ]))
    .unwrap();
    maze.blackout = true;
    let mut tuning = rules(false);
    tuning.maze.hero.hit_stop_seconds = 0.0;
    let mut app = build(tuning, 1, Some(vec![maze]));
    let shown = |app: &mut App| {
        let mut q = app
            .world_mut()
            .query_filtered::<&Visibility, With<MaskCell>>();
        q.iter(app.world())
            .filter(|v| **v != Visibility::Hidden)
            .count()
    };
    app.update();
    assert!(!station(&app).dark());
    assert_eq!(shown(&mut app), 0, "lit before MELTDOWN");
    app.world_mut()
        .resource_mut::<ButtonInput<KeyCode>>()
        .press(KeyCode::Digit3);
    app.update();
    app.world_mut()
        .resource_mut::<ButtonInput<KeyCode>>()
        .release(KeyCode::Digit3);
    app.update();
    assert!(station(&app).dark());
    assert!(
        app.world()
            .resource::<Log>()
            .sfx
            .contains(&crate::audio::Sfx::PowerDown)
    );
    // The far end of the corridor is dark; the Hero's own corner isn't all.
    let dark = shown(&mut app);
    let all = (super::grid::COLS * super::grid::ROWS * 4) as usize;
    assert!(
        dark > all / 2 && dark < all,
        "{dark} of {all} mask cells dark"
    );
    app.world_mut().write_message(HeroStruck { from: None });
    run_until(&mut app, 1.0, |_| false);
    assert_eq!(app.world().resource::<Log>().lives_lost, 1);
    assert!(station(&app).dark(), "the Blackout stays after a lost life");
}

#[test]
fn a_pressure_step_flashes_the_bulkheads_ember() {
    let mut app = build(rules(true), 0, None);
    run_until(&mut app, 1.0, |a| station(a).started);
    app.world_mut()
        .resource_mut::<ButtonInput<KeyCode>>()
        .press(KeyCode::Digit1);
    app.update();
    app.world_mut()
        .resource_mut::<ButtonInput<KeyCode>>()
        .release(KeyCode::Digit1);
    for _ in 0..6 {
        app.update();
    }
    assert_eq!(station(&app).pressure.step, 1);
    let mut q = app
        .world_mut()
        .query_filtered::<(&Visibility, &Sprite), With<super::view::FlashPlate>>();
    let plates: Vec<_> = q.iter(app.world()).map(|(v, s)| (*v, s.color)).collect();
    assert!(!plates.is_empty());
    assert!(
        plates
            .iter()
            .all(|(v, c)| *v == Visibility::Inherited && c.alpha() > 0.0),
        "lit Ember: {:?}",
        &plates[..2]
    );
}
