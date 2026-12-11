//! Cabinet 1 running in a headless App: Power-ups reach the Session.

use std::time::Duration;

use bevy::state::app::StatesPlugin;
use bevy::time::TimeUpdateStrategy;

use super::hero::Wren;
use super::power_ups::{PowerUp, PowerUps};
use super::*;
use crate::cabinets::{LifeLost, ScoreGained, StageCleared};
use crate::display::GameCamera;
use crate::flow::Paused;
use crate::input::Controls;
use crate::kit::{HeroStruck, Invulnerable, KitPlugin, StageRun};

fn app() -> App {
    app_at(Duration::from_millis(100))
}

/// The App stepping `step` per frame, with the Wren flown in.
fn app_at(step: Duration) -> App {
    build_app(step, false)
}

/// As [`app_at`], with `real_input` reading the keyboard and pads through
/// the game's input systems instead of tests setting [`Controls`].
fn build_app(step: Duration, real_input: bool) -> App {
    let mut tuning = Tuning {
        debug_keys: false,
        ..Tuning::default()
    };
    // No hit-stop, so a lost life lands in the frame it happens.
    tuning.side_shooter.hero.hit_stop_seconds = 0.0;
    let mut session = Session::new_run(&tuning);
    session.cabinet = CABINET;
    let mut app = App::new();
    app.add_plugins((MinimalPlugins, StatesPlugin))
        .insert_resource(TimeUpdateStrategy::ManualDuration(step))
        .insert_resource(tuning)
        .insert_resource(session)
        .init_resource::<Paused>()
        .init_resource::<Sprites>()
        .init_state::<Screen>()
        .add_message::<ScoreGained>()
        .add_message::<LifeLost>()
        .add_message::<StageCleared>()
        .add_plugins((KitPlugin, SideShooterPlugin));
    if real_input {
        app.add_plugins((bevy::input::InputPlugin, crate::input::InputPlugin));
    } else {
        app.init_resource::<Controls>()
            .init_resource::<ButtonInput<KeyCode>>();
    }
    app.world_mut().spawn((GameCamera, Transform::default()));
    app.world_mut()
        .resource_mut::<NextState<Screen>>()
        .set(Screen::Playing);
    // Fly in: 1 s, plus a little.
    let frames = (1.5 / step.as_secs_f32()).ceil() as usize;
    for _ in 0..frames {
        app.update();
    }
    app
}

fn wren_at(app: &mut App) -> Vec2 {
    let mut q = app.world_mut().query_filtered::<&Transform, With<Wren>>();
    q.single(app.world()).unwrap().translation.truncate()
}

fn saved(app: &App) -> PowerUps {
    let session = app.world().resource::<Session>();
    serde_json::from_value(session.power_ups.clone()).unwrap()
}

#[test]
fn the_wren_flies_in_to_its_start() {
    let mut app = app();
    assert_eq!(wren_at(&mut app), Vec2::new(-110.0, 0.0));
}

#[test]
fn collected_power_ups_are_written_to_the_session() {
    let mut app = app();
    let at = wren_at(&mut app);
    app.world_mut().write_message(SpawnRequested::new(
        PowerUp::Gun.kind(),
        at + Vec2::new(10.0, 0.0),
    ));
    app.update();
    app.update();
    assert_eq!(app.world().resource::<PowerUps>().gun, 2);
    assert_eq!(saved(&app).gun, 2);
}

#[test]
fn a_lost_life_costs_one_step_and_the_wren_flies_in_again() {
    let mut app = app();
    {
        let mut power = app.world_mut().resource_mut::<PowerUps>();
        power.gun = 3;
        power.drones = 2;
        power.bombs = 0;
    }
    app.update();
    let mut q = app
        .world_mut()
        .query_filtered::<&mut Invulnerable, With<Wren>>();
    q.single_mut(app.world_mut()).unwrap().0 = 0.0;
    app.world_mut().write_message(HeroStruck { from: None });
    app.update();
    let power = *app.world().resource::<PowerUps>();
    assert_eq!((power.gun, power.drones, power.bombs), (2, 1, 2));
    assert_eq!(saved(&app), power);
    assert!(wren_at(&mut app).x < -150.0, "flying in from the left edge");
}

#[test]
fn the_undertow_cancels_bullets_for_points_and_hurts_enemies_once() {
    use crate::input::Button;
    use crate::kit::{Health, Hitbox, Layer, ScoreValue, projectile};

    let mut app = app();
    let wren = wren_at(&mut app);
    let bullets: Vec<_> = (0..3)
        .map(|i| {
            let at = wren + Vec2::new(60.0, -20.0 + 20.0 * i as f32);
            app.world_mut()
                .spawn(projectile(
                    Layer::EnemyShot,
                    at,
                    Vec2::ZERO,
                    Vec2::splat(5.0),
                    palette::SIGNAL,
                    30.0,
                ))
                .id()
        })
        .collect();
    let tough = app
        .world_mut()
        .spawn((
            Layer::Enemy,
            Hitbox::new(10.0, 10.0),
            Health(40),
            ScoreValue(600),
            Transform::from_translation((wren + Vec2::new(100.0, 0.0)).extend(0.0)),
        ))
        .id();
    *app.world_mut().resource_mut::<Controls>() = Controls::pressing(&[Button::A, Button::B]);
    app.update();
    *app.world_mut().resource_mut::<Controls>() = Controls::default();
    assert_eq!(app.world().resource::<PowerUps>().bombs, 1);
    for _ in 0..10 {
        app.update();
    }
    for bullet in bullets {
        assert!(app.world().get_entity(bullet).is_err(), "bullet cancelled");
    }
    assert_eq!(
        app.world().get::<Health>(tough).unwrap().0,
        28,
        "12 damage, once"
    );
    let mut q = app.world_mut().query::<&hero::Undertow>();
    assert_eq!(q.iter(app.world()).count(), 0, "the ring is gone");
}

#[test]
fn drones_blink_with_the_wren() {
    let mut app = app();
    app.world_mut().resource_mut::<PowerUps>().drones = 2;
    app.update();
    let mut q = app
        .world_mut()
        .query_filtered::<&mut Invulnerable, With<Wren>>();
    q.single_mut(app.world_mut()).unwrap().0 = 1.0;
    for _ in 0..6 {
        app.update();
        let mut wren = app.world_mut().query_filtered::<&Visibility, With<Wren>>();
        let wren = *wren.single(app.world()).unwrap();
        let mut drones = app
            .world_mut()
            .query_filtered::<&Visibility, With<hero::Drone>>();
        let drones: Vec<_> = drones.iter(app.world()).copied().collect();
        assert_eq!(drones.len(), 2);
        assert!(drones.iter().all(|d| *d == wren), "{drones:?} vs {wren:?}");
    }
}

#[test]
fn the_gun_fires_six_and_two_thirds_volleys_a_second_at_any_frame_rate() {
    use crate::input::Button;

    for fps in [30, 60, 75, 120, 144] {
        let mut app = app_at(Duration::from_secs_f64(1.0 / fps as f64));
        let volleys = |app: &mut App| {
            let mut q = app.world_mut().query::<&hero::Gun>();
            q.single(app.world()).unwrap().volleys
        };
        let before = volleys(&mut app);
        *app.world_mut().resource_mut::<Controls>() = Controls::pressing(&[Button::A]);
        for _ in 0..fps * 10 {
            app.update();
        }
        let fired = volleys(&mut app) - before;
        assert!(
            (66..=68).contains(&fired),
            "{fired} volleys in 10 s at {fps} fps"
        );
    }
}

#[test]
fn the_undertow_is_a_ring_not_a_disc() {
    use crate::input::Button;
    use crate::kit::{Layer, projectile};

    let mut app = app();
    *app.world_mut().resource_mut::<Controls>() = Controls::pressing(&[Button::A, Button::B]);
    app.update();
    *app.world_mut().resource_mut::<Controls>() = Controls::default();
    app.update();
    // The ring has grown past this point already: a bullet fired here now
    // is behind its edge and survives.
    let behind = wren_at(&mut app) + Vec2::new(10.0, 0.0);
    let bullet = app
        .world_mut()
        .spawn(projectile(
            Layer::EnemyShot,
            behind,
            Vec2::ZERO,
            Vec2::splat(5.0),
            palette::SIGNAL,
            30.0,
        ))
        .id();
    for _ in 0..10 {
        app.update();
    }
    assert!(app.world().get_entity(bullet).is_ok());
}

/// Issue #47: the Undertow kills through the kit's damage path, so a bombed
/// Formation still counts as cleared and drops its Power-up.
#[test]
fn a_bombed_formation_drops_its_power_up() {
    use crate::input::Button;

    let mut app = app();
    let wren = wren_at(&mut app);
    let mut request = SpawnRequested::new("skiff", wren + Vec2::new(90.0, 0.0));
    request.params = ron::from_str(r#"{"size": 3, "drop": "D"}"#).unwrap();
    app.world_mut().write_message(request);
    app.update();
    *app.world_mut().resource_mut::<Controls>() = Controls::pressing(&[Button::A, Button::B]);
    app.update();
    *app.world_mut().resource_mut::<Controls>() = Controls::default();
    for _ in 0..4 {
        app.update();
    }
    let mut enemies = app.world_mut().query::<&super::enemies::Enemy>();
    assert_eq!(enemies.iter(app.world()).count(), 0, "all three bombed");
    let mut capsules = app.world_mut().query::<&crate::kit::Pickup>();
    // The Stage drops its own capsules too; count only the drop.
    let drops = capsules
        .iter(app.world())
        .filter(|p| p.kind == "power_up:D")
        .count();
    assert_eq!(drops, 1);
}

/// Issue #50: a Formation with no drop, wiped out by the Undertow, pays the
/// Formation bonus (it would count bombed members as escaped otherwise).
#[test]
fn a_bombed_formation_pays_the_formation_bonus() {
    use crate::input::Button;

    let mut app = app();
    let wren = wren_at(&mut app);
    let mut request = SpawnRequested::new("skiff", wren + Vec2::new(90.0, 0.0));
    request.params = ron::from_str(r#"{"size": 3}"#).unwrap();
    app.world_mut().write_message(request);
    app.update();
    app.world_mut()
        .resource_mut::<Messages<ScoreGained>>()
        .clear();
    *app.world_mut().resource_mut::<Controls>() = Controls::pressing(&[Button::A, Button::B]);
    let mut points = Vec::new();
    for frame in 0..5 {
        app.update();
        if frame == 0 {
            *app.world_mut().resource_mut::<Controls>() = Controls::default();
        }
        let mut messages = app.world_mut().resource_mut::<Messages<ScoreGained>>();
        points.extend(messages.drain().map(|s| s.0));
    }
    let mut enemies = app.world_mut().query::<&super::enemies::Enemy>();
    assert_eq!(enemies.iter(app.world()).count(), 0, "all three bombed");
    let per = app
        .world()
        .resource::<Tuning>()
        .side_shooter
        .score
        .formation_bonus_per_enemy;
    assert!(
        points.contains(&(3 * per)),
        "the bonus for 3 members is paid: {points:?}"
    );
}

/// The sounds asked for since the last call.
fn sounds(app: &mut App) -> Vec<crate::audio::Sfx> {
    let mut messages = app
        .world_mut()
        .resource_mut::<Messages<crate::audio::PlaySfx>>();
    messages.drain().map(|m| m.0).collect()
}

fn spawn_enemy(app: &mut App, kind: &str, at: Vec2) -> Entity {
    use super::enemies::Enemy;
    app.world_mut().write_message(SpawnRequested::new(kind, at));
    app.update();
    let mut q = app.world_mut().query_filtered::<Entity, With<Enemy>>();
    q.iter(app.world()).last().expect("enemy spawned")
}

#[test]
fn the_wren_and_its_power_ups_make_their_sounds() {
    use crate::audio::Sfx;
    use crate::input::Button;

    let mut app = app();
    sounds(&mut app);
    *app.world_mut().resource_mut::<Controls>() = Controls::pressing(&[Button::A]);
    app.update();
    assert!(sounds(&mut app).contains(&Sfx::Shot));
    app.world_mut().resource_mut::<PowerUps>().gun = 4;
    app.update();
    app.update();
    assert!(sounds(&mut app).contains(&Sfx::Lance));
    *app.world_mut().resource_mut::<Controls>() = Controls::pressing(&[Button::A, Button::B]);
    app.update();
    assert!(sounds(&mut app).contains(&Sfx::Undertow));
    *app.world_mut().resource_mut::<Controls>() = Controls::default();

    // A Drone is new; a fifth Gun is a medal.
    for (power_up, expected) in [
        (PowerUp::Drone, Sfx::PowerUpDrone),
        (PowerUp::Gun, Sfx::Medal),
    ] {
        let at = wren_at(&mut app);
        app.world_mut().write_message(SpawnRequested::new(
            power_up.kind(),
            at + Vec2::new(10.0, 0.0),
        ));
        app.update();
        app.update();
        assert!(sounds(&mut app).contains(&expected), "{power_up:?}");
    }
}

#[test]
fn enemies_spark_ping_and_explode_by_size() {
    use crate::audio::Sfx;
    use crate::kit::Hurt;

    let mut app = app();
    let lamplighter = spawn_enemy(&mut app, "lamplighter", Vec2::new(100.0, 40.0));
    sounds(&mut app);
    app.world_mut().write_message(Hurt {
        target: lamplighter,
        damage: 1,
    });
    app.update();
    assert!(sounds(&mut app).contains(&Sfx::EnemyHit));
    app.world_mut().write_message(Hurt {
        target: lamplighter,
        damage: 999,
    });
    app.update();
    assert!(sounds(&mut app).contains(&Sfx::ExplosionLarge));

    let clam = spawn_enemy(&mut app, "clam", Vec2::new(100.0, -40.0));
    sounds(&mut app);
    app.world_mut().write_message(Hurt {
        target: clam,
        damage: 1,
    });
    app.update();
    assert!(
        sounds(&mut app).contains(&Sfx::ShellPing),
        "a closed Clam pings"
    );

    let skiff = spawn_enemy(&mut app, "skiff", Vec2::new(100.0, 0.0));
    sounds(&mut app);
    app.world_mut().write_message(Hurt {
        target: skiff,
        damage: 999,
    });
    app.update();
    assert!(sounds(&mut app).contains(&Sfx::ExplosionSmall));
}

/// Holds `buttons` for `seconds` of game time, one frame at a time.
fn hold(app: &mut App, buttons: &[crate::input::Button], seconds: f32, step: Duration) {
    let frames = (seconds / step.as_secs_f32()).round() as usize;
    for _ in 0..frames {
        app.world_mut().resource_mut::<Controls>().script(buttons);
        app.update();
    }
}

#[test]
fn the_wren_moves_in_all_four_directions_at_any_frame_rate() {
    use crate::input::Button::{Down, Left, Right, Up};
    for hz in [30, 60, 144, 240] {
        let step = Duration::from_secs_f64(1.0 / hz as f64);
        let mut app = app_at(step);
        let start = wren_at(&mut app);
        hold(&mut app, &[Right], 0.5, step);
        let right = wren_at(&mut app);
        assert!(
            right.x > start.x + 20.0,
            "{hz} Hz: Right moved {start} to {right}"
        );
        hold(&mut app, &[Left], 0.5, step);
        let left = wren_at(&mut app);
        assert!(
            left.x < right.x - 20.0,
            "{hz} Hz: Left moved {right} to {left}"
        );
        hold(&mut app, &[Up], 0.5, step);
        let up = wren_at(&mut app);
        assert!(up.y > left.y + 20.0, "{hz} Hz: Up moved {left} to {up}");
        hold(&mut app, &[Down], 0.5, step);
        let down = wren_at(&mut app);
        assert!(down.y < up.y - 20.0, "{hz} Hz: Down moved {up} to {down}");
    }
}

/// #90, reopened: with a switched-off pad that went stuck left after it
/// connected, a player tapping Right (hold, let go, hold) still gains ground
/// against the scroll, instead of being dragged back between taps.
#[test]
fn tapping_right_gains_ground_against_the_scroll_with_a_ghost_pad() {
    for stuck in [None, Some(-0.6), Some(-1.0)] {
        let mut app = build_app(Duration::from_millis(50), true);
        let pad = app.world_mut().spawn(Gamepad::default()).id();
        for _ in 0..20 {
            app.update(); // the pad settles
        }
        if let Some(x) = stuck {
            let mut pad = app.world_mut().get_mut::<Gamepad>(pad).unwrap();
            pad.analog_mut().set(GamepadAxis::LeftStickX, x);
            pad.digital_mut().press(GamepadButton::DPadLeft);
        }
        let from = wren_at(&mut app).x;
        let scroll_from = app.world().resource::<StageRun>().cursor.position;
        for _ in 0..3 {
            for (down, frames) in [(true, 6), (false, 10)] {
                {
                    let mut keys = app.world_mut().resource_mut::<ButtonInput<KeyCode>>();
                    if down {
                        keys.press(KeyCode::ArrowRight);
                    } else {
                        keys.release(KeyCode::ArrowRight);
                    }
                }
                for _ in 0..frames {
                    app.world_mut()
                        .query_filtered::<&mut Invulnerable, With<Wren>>()
                        .single_mut(app.world_mut())
                        .unwrap()
                        .0 = 1.0;
                    app.update();
                }
            }
        }
        let gained = wren_at(&mut app).x - from;
        let scrolled = app.world().resource::<StageRun>().cursor.position - scroll_from;
        assert!(scrolled > 0.0, "the Stage scrolls");
        assert!(
            gained > scrolled,
            "ghost stick at {stuck:?}: the Wren gained {gained} px while the Stage scrolled {scrolled} px"
        );
    }
}

#[test]
fn b_alone_drops_a_bomblet_that_sinks_an_enemy_below_and_keeps_the_undertow() {
    use crate::input::Button;
    use crate::kit::{Health, Hitbox, Layer, ScoreValue};

    let mut app = app_at(Duration::from_millis(16));
    let wren = wren_at(&mut app);
    // A Barnacle-sized target where a bomblet from here lands.
    let target = app
        .world_mut()
        .spawn((
            Layer::Enemy,
            Hitbox::new(10.0, 8.0),
            Health(10),
            ScoreValue(400),
            Transform::from_translation((wren + Vec2::new(40.0, -100.0)).extend(0.0)),
        ))
        .id();
    let bombs = app.world().resource::<PowerUps>().bombs;
    *app.world_mut().resource_mut::<Controls>() = Controls::pressing(&[Button::B]);
    app.update();
    *app.world_mut().resource_mut::<Controls>() = Controls::default();
    for _ in 0..90 {
        app.update();
    }
    assert_eq!(
        app.world().resource::<PowerUps>().bombs,
        bombs,
        "no Undertow"
    );
    assert!(app.world().get_entity(target).is_err(), "bombed");
    let mut q = app
        .world_mut()
        .query_filtered::<(), With<bomblets::Bomblet>>();
    assert_eq!(q.iter(app.world()).count(), 0, "the bomblet burst");
}
