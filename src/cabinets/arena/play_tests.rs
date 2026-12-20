//! BREACH LINE running in a headless App: the `?arena` switch, the
//! autopilot playing a Stage through its clears and cage rides, a lost
//! life and the respawn, the developer keys, and the bonuses.

use std::time::Duration;

use bevy::state::app::StatesPlugin;
use bevy::time::TimeUpdateStrategy;

use super::play::Arena;
use super::sim::Phase;
use super::*;
use crate::audio::PlaySfx;
use crate::display::GameCamera;
use crate::flow::Paused;
use crate::input::Controls;
use crate::kit::{Hero, Invulnerable, KitPlugin};
use crate::sprites::Sprites;

const DT: f32 = 1.0 / 60.0;

#[derive(Resource, Default)]
struct Log {
    lives_lost: usize,
    cleared: usize,
    score: Vec<u64>,
    sfx: Vec<crate::audio::Sfx>,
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

fn tuning(autopilot: bool) -> Tuning {
    let mut t = Tuning {
        debug_keys: true,
        ..Tuning::default()
    };
    t.arena.enabled = true;
    t.arena.debug_autopilot = autopilot;
    t
}

fn build(tuning: Tuning, stage: usize) -> App {
    let mut session = Session::new_run(&tuning);
    session.cabinet = CABINET;
    session.stage = stage;
    build_with(tuning, session)
}

fn build_with(tuning: Tuning, session: Session) -> App {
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
        .init_resource::<crate::audio::StageMusic>()
        .init_resource::<crate::audio::MusicLayer>()
        .init_state::<Screen>()
        .add_message::<ScoreGained>()
        .add_message::<LifeLost>()
        .add_message::<StageCleared>()
        .add_message::<PlaySfx>()
        .add_plugins((
            KitPlugin,
            ArenaPlugin,
            crate::cabinets::tunneler::TunnelerPlugin,
            crate::audio::stage_music::StageMusicPlugin,
        ))
        .add_systems(Last, collect);
    app.world_mut().spawn((GameCamera, Transform::default()));
    app.world_mut()
        .resource_mut::<NextState<Screen>>()
        .set(Screen::Playing);
    app.update();
    app
}

fn run_until(app: &mut App, limit: f32, done: impl Fn(&App) -> bool) -> f32 {
    let mut t = 0.0;
    while t < limit && !done(app) {
        app.update();
        t += DT;
    }
    t
}

fn sim(app: &App) -> &sim::Sim {
    &app.world().resource::<Arena>().0
}

fn log(app: &App) -> &Log {
    app.world().resource::<Log>()
}

fn hero_at(app: &mut App) -> Vec2 {
    let mut q = app.world_mut().query_filtered::<&Transform, With<Hero>>();
    q.single(app.world()).unwrap().translation.truncate()
}

#[test]
fn cabinet_3_is_the_arena_and_the_switch_still_brings_back_underfield() {
    let app = build(tuning(false), 0);
    assert_eq!(sim(&app).layout().name, "WRECK FLOOR");
    assert!(
        !app.world()
            .contains_resource::<crate::cabinets::tunneler::underground::Underground>()
    );
    let mut off = tuning(false);
    off.arena.enabled = false;
    let app = build(off, 0);
    assert!(!app.world().contains_resource::<Arena>());
    assert!(
        app.world()
            .contains_resource::<crate::cabinets::tunneler::underground::Underground>()
    );
}

#[test]
fn the_autopilot_plays_both_stages_through_their_rides_to_the_clear() {
    for stage in 0..2 {
        let mut app = build(tuning(true), stage);
        let total: u32 = super::stage(stage).iter().map(|a| a.enemy_total()).sum();
        let seconds = run_until(&mut app, 180.0, |app| log(app).cleared > 0);
        let log = log(&app);
        assert_eq!(
            log.cleared,
            1,
            "Stage {} cleared in {seconds:.0} s",
            stage + 1
        );
        assert_eq!(log.lives_lost, 0, "Stage {}", stage + 1);
        let t = Tuning::default().arena;
        // The Stage checks hold the counts; here, that the App plays it:
        // kills scored, a Stray saved, the bonuses paid.
        let scored = |points: u64| log.score.iter().filter(|&&s| s == points).count() as u32;
        assert!(
            scored(t.lurcher.score) > 0 || scored(t.skitter.score) > 0,
            "kills scored"
        );
        let saves = scored(t.score.stray) + scored(t.score.stray + t.score.snatch_save);
        assert!(saves >= 1, "a Stray saved");
        assert!(total > 0);
        assert!(
            log.score.contains(&stage_bonus_points(&t, 0)),
            "the Stage clear and no-miss bonus"
        );
        assert!(seconds < 90.0, "{seconds}");
        use crate::audio::Sfx;
        for want in [
            Sfx::Dart,
            Sfx::KillSmall,
            Sfx::BreachRumble,
            Sfx::BreachOpen,
            Sfx::SurgeHorn,
            Sfx::LastSurge,
            Sfx::WaveClear,
        ] {
            assert!(log.sfx.contains(&want), "{want:?}");
        }
    }
}

#[test]
fn a_touch_costs_a_life_and_the_hero_comes_back_on_the_pad_blinking() {
    let t = Tuning::default().arena;
    let mut app = build(tuning(false), 0);
    app.world_mut()
        .resource_mut::<Controls>()
        .script(&[crate::input::Button::Up]);
    run_until(&mut app, 0.1, |_| false);
    app.world_mut().resource_mut::<Controls>().script(&[]);
    // Put a Lurcher on the Hero, near the pad, once its grace is over.
    run_until(&mut app, t.hero.grace_seconds + 0.1, |_| false);
    {
        let mut arena = app.world_mut().resource_mut::<Arena>();
        let at = arena.0.hero.pos;
        let mut e = enemies::Enemy::new(99, grid::Kind::Lurcher, at, at, &t);
        e.emerge = 0.0;
        arena.0.enemies.push(e);
    }
    run_until(&mut app, 1.0, |app| log(app).lives_lost > 0);
    assert_eq!(log(&app).lives_lost, 1);
    run_until(&mut app, 0.5, |_| false);
    let pad = sim(&app).layout().pad_center();
    assert_eq!(hero_at(&mut app), pad);
    assert!(
        sim(&app).enemies.iter().all(|e| e.id != 99),
        "cleared off the pad"
    );
    let mut q = app
        .world_mut()
        .query_filtered::<&Invulnerable, With<Hero>>();
    assert!(q.single(app.world()).unwrap().0 > 0.0, "blinking");
    // The Stage clear pays no no-miss bonus now.
    app.world_mut()
        .resource_mut::<ButtonInput<KeyCode>>()
        .press(KeyCode::KeyN);
    run_until(&mut app, DT, |_| false);
    app.world_mut()
        .resource_mut::<ButtonInput<KeyCode>>()
        .release(KeyCode::KeyN);
    assert!(matches!(sim(&app).phase, Phase::Clear { .. }));
}

#[test]
fn the_n_key_clears_the_wave_and_the_cage_rides_on() {
    let mut app = build(tuning(false), 0);
    app.world_mut()
        .resource_mut::<ButtonInput<KeyCode>>()
        .press(KeyCode::KeyN);
    app.update();
    app.world_mut()
        .resource_mut::<ButtonInput<KeyCode>>()
        .release(KeyCode::KeyN);
    assert!(matches!(sim(&app).phase, Phase::Clear { .. }));
    // The Hero is standing on the pad: after the banner the cage takes it.
    run_until(&mut app, 3.0, |app| {
        sim(app).index == 1 && sim(app).phase == Phase::Play
    });
    assert_eq!(sim(&app).index, 1);
    assert_eq!(sim(&app).layout().name, "SORTING PIT");
    assert_eq!(hero_at(&mut app), sim(&app).layout().pad_center());
    let sfx = &log(&app).sfx;
    for want in [crate::audio::Sfx::WaveClear, crate::audio::Sfx::CageClank] {
        assert!(sfx.contains(&want), "{want:?} in {sfx:?}");
    }
    assert!(
        log(&app).score.contains(&1900),
        "the clear bonus, 18 s under par"
    );
}

#[test]
fn the_right_stick_fires_its_way_without_a_and_the_mouse_shows_its_crosshair() {
    let mut app = build(tuning(false), 0);
    assert!(app.world().contains_resource::<crate::input::FreeAim>());
    let way = Vec2::new(-1.0, 1.0).normalize();
    app.insert_resource(Controls::default().aiming(Some(way), None));
    app.update();
    let darts = &sim(&app).darts;
    assert_eq!(darts.len(), 1, "a dart with A not held");
    assert!((darts[0].vel.normalize() - way).length() < 1e-4);
    // The mouse: the Hero faces the cursor, and the crosshair sits on it.
    let cursor = Vec2::new(40.0, 0.0);
    app.insert_resource(Controls::default().aiming(None, Some(cursor)));
    app.update();
    let hero = sim(&app).hero.pos;
    assert!((sim(&app).hero.aiming - (cursor - hero).normalize()).length() < 1e-4);
    let mut q = app
        .world_mut()
        .query_filtered::<(&Transform, &Visibility), With<view::Crosshair>>();
    let (t, v) = q.single(app.world()).unwrap();
    assert_eq!(t.translation.truncate(), cursor);
    assert_eq!(*v, Visibility::Inherited);
}

fn tap(app: &mut App, key: KeyCode) {
    app.world_mut()
        .resource_mut::<ButtonInput<KeyCode>>()
        .press(key);
    app.update();
    let mut keys = app.world_mut().resource_mut::<ButtonInput<KeyCode>>();
    keys.release(key);
    keys.clear();
    app.update();
}

fn music(app: &App) -> (Option<crate::audio::Song>, u8) {
    let w = app.world();
    (
        w.resource::<crate::audio::StageMusic>().0,
        w.resource::<crate::audio::MusicLayer>().0,
    )
}

#[test]
fn the_stage_song_plays_and_each_surge_brings_in_a_layer() {
    use crate::audio::Song;
    use crate::audio::arena::{TOP_LAYER, surge_layer};
    let mut app = build(tuning(false), 0);
    app.update();
    assert_eq!(music(&app), (Some(Song::HoldingPits), 0), "the base first");
    let surges = sim(&app).layout().surges.len();
    let digits = [
        KeyCode::Digit1,
        KeyCode::Digit2,
        KeyCode::Digit3,
        KeyCode::Digit4,
    ];
    let mut heard = Vec::new();
    for (k, key) in digits.into_iter().take(surges).enumerate() {
        tap(&mut app, key);
        assert_eq!(sim(&app).wave.started, k + 1);
        heard.push(music(&app).1);
    }
    let want: Vec<u8> = (1..=surges).map(|n| surge_layer(n, surges)).collect();
    assert_eq!(heard, want);
    // The clear keeps the top layer; the next arena starts back at the base.
    tap(&mut app, KeyCode::KeyN);
    assert_eq!(music(&app), (Some(Song::HoldingPits), TOP_LAYER));
    run_until(&mut app, 3.0, |app| sim(app).index == 1);
    app.update();
    assert_eq!(music(&app), (Some(Song::HoldingPits), 0));
    // Stage 2 plays its own song.
    let mut app = build(tuning(false), 1);
    app.update();
    assert_eq!(music(&app), (Some(Song::RootHalls), 0));
}

/// The Save's Power-ups start the Stage, and what the Hero has is kept in
/// `Session.power_ups` (for the flow's Save at the Stage 1 clear) and the
/// HUD's readout.
#[test]
fn power_ups_come_from_the_save_and_go_back_to_it() {
    use crate::screens::hud::{PowerUpReadout, PowerUpSlot};
    let tuning = tuning(false);
    let mut session = Session::new_run(&tuning);
    session.cabinet = CABINET;
    session.stage = 1;
    session.power_ups = serde_json::json!({ "spread": 1, "rapid": 2, "ward": false });
    let mut app = build_with(tuning, session);
    app.init_resource::<PowerUpReadout>();
    let power = sim(&app).power;
    assert_eq!((power.spread, power.rapid, power.ward), (1, 2, false));
    app.world_mut().resource_mut::<Arena>().0.power.ward = true;
    app.update();
    assert_eq!(
        app.world().resource::<Session>().power_ups,
        serde_json::json!({ "spread": 1, "rapid": 2, "ward": true })
    );
    assert_eq!(
        app.world().resource::<PowerUpReadout>().0,
        vec![
            PowerUpSlot::levels('S', 1, 2),
            PowerUpSlot::levels('R', 2, 2),
            PowerUpSlot::flag('W', true),
        ]
    );
}

#[test]
fn the_attract_demo_plays_arena_1_1_by_itself_without_losing_a_life() {
    // As `demo::start` sets it up: no debug keys, a vulnerable Hero, and
    // the autopilot on because a Demo is.
    let tuning = Tuning::default();
    assert!(
        tuning.arena.enabled,
        "BREACH LINE is Cabinet 3 for everyone"
    );
    let session = Session::new_demo(CABINET, &tuning);
    let mut app = build_with(tuning, session);
    app.insert_resource(crate::demo::Demo::default());
    let seconds = Tuning::default().attract_demo_seconds;
    run_until(&mut app, seconds, |_| false);
    let sim = sim(&app);
    assert_eq!(sim.arenas[0].name, "WRECK FLOOR", "the demo plays 1-1");
    assert!(
        sim.index > 0 || sim.wave.started >= 2,
        "it clears or reaches the second surge"
    );
    let log = log(&app);
    assert_eq!(log.lives_lost, 0, "the demo lost a life");
    let t = Tuning::default().arena;
    assert!(log.score.contains(&t.lurcher.score), "it kills");
    assert!(log.score.contains(&t.score.stray), "it saves 1-1's Stray");
}

#[test]
fn practice_starts_arena_1_1_with_fresh_lives_and_no_power_ups() {
    let tuning = Tuning::default();
    let session = Session::new_practice(CABINET, &tuning);
    assert_eq!(session.stage, 0);
    let app = build_with(tuning, session);
    let sim = sim(&app);
    assert_eq!(sim.layout().name, "WRECK FLOOR");
    assert_eq!(sim.power, super::power_ups::PowerUps::default());
}
