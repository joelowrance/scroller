//! Cabinet 3 running in a headless App: the autopilot plays a whole Stage
//! through its three Fields, a lost life goes back to the current Field's
//! entry, and the Stage bonuses are paid.

use std::time::Duration;

use bevy::state::app::StatesPlugin;
use bevy::time::TimeUpdateStrategy;

use super::hero::Digger;
use super::*;
use crate::audio::PlaySfx;
use crate::display::GameCamera;
use crate::flow::Paused;
use crate::input::Controls;
use crate::kit::{HeroStruck, KitPlugin};

const DT: f32 = 1.0 / 60.0;

#[derive(Resource, Default)]
struct Log {
    lives_lost: usize,
    cleared: usize,
    score: Vec<u64>,
}

fn collect(
    mut log: ResMut<Log>,
    mut lost: MessageReader<LifeLost>,
    mut cleared: MessageReader<StageCleared>,
    mut score: MessageReader<ScoreGained>,
) {
    log.lives_lost += lost.read().count();
    log.cleared += cleared.read().count();
    log.score.extend(score.read().map(|s| s.0));
}

/// The autopilot on, the Hero invincible to enemies and cave-ins (as
/// `scripts/stages-web.sh` plays it), no hit-stop.
fn app(stage: usize) -> App {
    app_with(stage, true)
}

fn app_with(stage: usize, invincible: bool) -> App {
    let mut tuning = Tuning {
        debug_keys: true,
        invincible_hero: invincible,
        ..Tuning::default()
    };
    tuning.tunneler.debug_autopilot = true;
    tuning.tunneler.hero.hit_stop_seconds = 0.0;
    let mut session = Session::new_run(&tuning);
    session.cabinet = CABINET;
    session.stage = stage;
    build(tuning, session)
}

/// Attract Mode's demo of this Cabinet, as `demo::start` sets it up: no
/// debug keys, a vulnerable Hero, and the autopilot on because a
/// [`crate::demo::Demo`] is.
fn demo_app() -> App {
    let tuning = Tuning::default();
    let session = Session::new_demo(CABINET, &tuning);
    let mut app = build(tuning, session);
    app.insert_resource(crate::demo::Demo::default());
    app
}

fn build(mut tuning: Tuning, session: Session) -> App {
    // BREACH LINE is Cabinet 3 now (#272, step 4); these tests play
    // UNDERFIELD until step 5 removes it.
    tuning.arena.enabled = false;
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
        .add_plugins((KitPlugin, TunnelerPlugin))
        .add_systems(Last, collect);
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

fn field_index(app: &App) -> usize {
    app.world().resource::<Underground>().index
}

#[test]
fn the_demo_digs_out_of_the_shaft_floor_and_takes_cores() {
    let mut app = demo_app();
    let entry = app.world().resource::<Underground>().field.entry;
    let seconds = Tuning::default().attract_demo_seconds;
    run_until(&mut app, seconds, |_| false);
    let under = app.world().resource::<Underground>();
    assert_eq!(under.index, 0, "the demo plays Field 1-1");
    let taken = under.field.cores_total - under.field.cores_left;
    assert!(taken >= 2, "{taken} cores in {seconds} s of demo");
    let mut hero = app
        .world_mut()
        .query_filtered::<&Digger, With<crate::kit::Hero>>();
    let digger = hero.single(app.world()).unwrap();
    assert!(
        digger.cell.y > entry.y,
        "still on the shaft floor at {}",
        digger.cell
    );
    assert_eq!(
        app.world().resource::<Log>().lives_lost,
        0,
        "the demo lost a life"
    );
}

#[test]
fn the_autopilot_digs_through_all_three_fields_and_clears_the_stage() {
    for stage in 0..2 {
        let mut app = app(stage);
        let first = run_until(&mut app, 200.0, |a| field_index(a) == 1);
        assert_eq!(
            field_index(&app),
            1,
            "Stage {}: Field 1 not cleared",
            stage + 1
        );
        assert_eq!(
            app.world().resource::<Log>().cleared,
            0,
            "cleared after one Field"
        );
        let rest = run_until(&mut app, 400.0, |a| a.world().resource::<Log>().cleared > 0);
        let log = app.world().resource::<Log>();
        assert_eq!(log.cleared, 1, "Stage {}: no clear", stage + 1);
        assert_eq!(field_index(&app), 2, "the clear came from the last Field");
        assert!(
            first > 10.0 && first + rest > 40.0,
            "Stage {}: implausibly quick ({first:.1} s, then {rest:.1} s)",
            stage + 1
        );
        // Stage clear and no-miss bonuses.
        assert!(log.score.contains(&8000), "{:?}", log.score);
    }
}

#[test]
fn progress_counts_cores_and_fields() {
    let mut app = app(0);
    let progress = |a: &App| a.world().resource::<StageRun>().progress();
    assert_eq!(progress(&app), 0.0);
    run_until(&mut app, 60.0, |a| {
        a.world().resource::<Underground>().field.cores_left < 6
    });
    app.update();
    let p = progress(&app);
    assert!(p > 0.02 && p < 0.34, "one core in: {p}");
    run_until(&mut app, 200.0, |a| field_index(a) == 1);
    app.update();
    let p = progress(&app);
    assert!((0.33..0.4).contains(&p), "Field 2 starts at a third: {p}");
}

#[test]
fn a_lost_life_goes_back_to_the_current_fields_entry() {
    let mut app = app(0);
    run_until(&mut app, 200.0, |a| {
        let u = a.world().resource::<Underground>();
        u.index == 1 && u.pan.is_none() && u.seconds > 3.0
    });
    let cores = app.world().resource::<Underground>().field.cores_left;
    app.world_mut().write_message(HeroStruck { from: None });
    app.update();
    app.update();
    let under = app.world().resource::<Underground>();
    assert_eq!(under.index, 1);
    assert_eq!(under.field.cores_left, cores, "taken cores stay taken");
    let entry = under.field.entry;
    let digger = app
        .world_mut()
        .query::<&Digger>()
        .single(app.world())
        .unwrap()
        .clone();
    assert_eq!(digger.cell, entry);
    assert_eq!(app.world().resource::<Log>().lives_lost, 1);
    let p = app.world().resource::<StageRun>().progress();
    assert!((0.33..0.67).contains(&p), "still in Field 2: {p}");
}

#[test]
fn the_enemies_hunt_get_buried_and_move_on_with_the_fields() {
    use super::enemies::play::FieldEnemies;
    let mut app = app(0);
    let dens = |a: &App| a.world().resource::<FieldEnemies>().enemies.list.len();
    let start = dens(&app);
    assert_eq!(start, 3, "Field 1-1's Creeps");
    run_until(&mut app, 200.0, |a| field_index(a) == 1);
    let log = app.world().resource::<Log>();
    assert!(
        log.score.iter().any(|&s| s == 300 || s == 1200),
        "the autopilot buried a Creep: {:?}",
        log.score
    );
    // After the pan the roster is Field 1-2's.
    run_until(&mut app, 5.0, |a| {
        a.world().resource::<Underground>().pan.is_none()
    });
    app.update();
    let roster = app.world().resource::<FieldEnemies>();
    assert_eq!(roster.field, 1);
    let field = &app.world().resource::<Underground>().field;
    assert_eq!(roster.enemies.list.len(), field.dens.len());
}

#[test]
fn touching_an_enemy_costs_a_life_and_sends_them_home() {
    use super::enemies::State;
    use super::enemies::play::FieldEnemies;
    let mut app = app_with(0, false);
    // Let the Hero's respawn grace run out, then put a Creep on the Hero.
    run_until(&mut app, 2.5, |_| false);
    let hero = app
        .world_mut()
        .query::<&Digger>()
        .single(app.world())
        .unwrap()
        .cell;
    {
        let mut roster = app.world_mut().resource_mut::<FieldEnemies>();
        let creep = &mut roster.enemies.list[0];
        creep.cell = hero;
        creep.target = None;
        creep.state = State::Active;
    }
    run_until(&mut app, 1.0, |a| {
        a.world().resource::<Log>().lives_lost > 0
    });
    app.update();
    assert_eq!(app.world().resource::<Log>().lives_lost, 1);
    let roster = app.world().resource::<FieldEnemies>();
    for e in &roster.enemies.list {
        assert_eq!(e.cell, e.den, "back in the den");
        assert!(matches!(e.state, State::DenWait { .. } | State::Active));
    }
}

/// Jolts `jolt` at Field 1-1 and returns the sparks it made.
fn sparks_from(jolt: underground::Jolted) -> Vec<crate::kit::Spark> {
    let tuning = Tuning::default();
    let t = &tuning.tunneler;
    let under = Underground::new(
        stage(0).fields,
        &power_ups::PowerUps::from_session(&serde_json::Value::Null, t),
        t,
    );
    let roster = enemies::play::FieldEnemies::new(&under.field, 0);
    let mut app = App::new();
    app.insert_resource(tuning)
        .insert_resource(under)
        .insert_resource(roster)
        .add_message::<underground::Jolted>()
        .add_message::<crate::kit::Spark>()
        .add_message::<PlaySfx>()
        .add_systems(Update, enemies::play::take_jolts);
    app.world_mut().write_message(jolt);
    app.update();
    let messages = app.world().resource::<Messages<crate::kit::Spark>>();
    messages.iter_current_update_messages().copied().collect()
}

#[test]
fn a_jolt_that_takes_nothing_sparks_at_its_arcs_end() {
    // Along Field 1-1's empty shaft floor, away from every den.
    let entry = stage_field_entry();
    let jolt = |took_strut| underground::Jolted {
        from: entry,
        facing: IVec2::X,
        cells: vec![entry + IVec2::X],
        took_strut,
        arc_end: Vec2::new(12.0, 34.0),
    };
    let sparks = sparks_from(jolt(false));
    assert_eq!(sparks.len(), 1);
    assert_eq!(sparks[0].at, Vec2::new(12.0, 34.0));
    // Knocking out a strut is taking something.
    assert!(sparks_from(jolt(true)).is_empty());
}

fn stage_field_entry() -> IVec2 {
    field::Field::parse(&stage(0).fields[0]).unwrap().entry
}

#[test]
fn a_jolt_that_stuns_sparks_on_the_enemy() {
    let tuning = Tuning::default();
    let under = Underground::new(
        stage(0).fields,
        &power_ups::PowerUps::from_session(&serde_json::Value::Null, &tuning.tunneler),
        &tuning.tunneler,
    );
    let creep = enemies::play::FieldEnemies::new(&under.field, 0)
        .enemies
        .list[0]
        .clone();
    let sparks = sparks_from(underground::Jolted {
        from: creep.cell - IVec2::X,
        facing: IVec2::X,
        cells: vec![creep.cell],
        took_strut: false,
        arc_end: Vec2::ZERO,
    });
    assert_eq!(sparks.len(), 1);
    assert_eq!(sparks[0].at, creep.position());
}

#[derive(Resource, Default)]
struct JoltLog {
    jolts: Vec<IVec2>,
    flashes: Vec<crate::kit::MuzzleFlash>,
}

fn log_jolts(
    mut log: ResMut<JoltLog>,
    mut jolted: MessageReader<underground::Jolted>,
    mut flashes: MessageReader<crate::kit::MuzzleFlash>,
) {
    log.jolts.extend(jolted.read().map(|j| j.facing));
    log.flashes.extend(flashes.read().copied());
}

#[test]
fn every_jolt_flashes_at_the_prod_tip() {
    let mut app = app(0);
    app.init_resource::<JoltLog>().add_systems(Last, log_jolts);
    run_until(&mut app, 40.0, |app| {
        app.world().resource::<JoltLog>().jolts.len() >= 3
    });
    let log = app.world().resource::<JoltLog>();
    assert!(log.jolts.len() >= 3, "the autopilot Jolts on 1-1");
    assert_eq!(log.flashes.len(), log.jolts.len(), "one flash a Jolt");
    let hero = app
        .world_mut()
        .query_filtered::<Entity, With<crate::kit::Hero>>()
        .single(app.world())
        .unwrap();
    let log = app.world().resource::<JoltLog>();
    for (flash, facing) in log.flashes.iter().zip(&log.jolts) {
        // Grid rows run down the screen; the screen's y runs up.
        let along = facing.as_vec2() * Vec2::new(1.0, -1.0);
        assert_eq!(flash.on, hero);
        assert_eq!(flash.direction, along);
        assert_eq!(flash.offset, along * 6.0);
    }
}
