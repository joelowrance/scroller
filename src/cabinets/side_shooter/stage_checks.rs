//! The Stage play-through (docs/cabinets/1-side-shooter.md, "Ground bombs
//! (#231)"): the whole Cabinet runs both Stages with the autopilot flying
//! the Wren. It must clear each Stage without touching terrain and, in
//! Stage 2, bomb every Cask and Spout.
//!
//! The Hero is invincible here, so bullets and enemies don't end the run;
//! a terrain touch is caught from the kit's contacts instead.

use std::collections::HashMap;
use std::time::Duration;

use bevy::state::app::StatesPlugin;
use bevy::time::TimeUpdateStrategy;

use super::enemies::{Enemy, Kind};
use super::*;
use crate::cabinets::{LifeLost, ScoreGained, StageCleared};
use crate::display::GameCamera;
use crate::flow::Paused;
use crate::input::Controls;
use crate::kit::{Contact, EnemyDestroyed, KitPlugin, Layer};

#[derive(Resource, Default)]
struct Watch {
    cleared: bool,
    terrain_touches: u32,
    /// Every Cask and Spout seen, and whether it was destroyed.
    ground: HashMap<Entity, (Kind, f32, bool)>,
}

fn watch(
    mut w: ResMut<Watch>,
    clock: Res<crate::kit::StageClock>,
    mut cleared: MessageReader<StageCleared>,
    mut contacts: MessageReader<Contact>,
    mut destroyed: MessageReader<EnemyDestroyed>,
    spawned: Query<(Entity, &Enemy), Added<Enemy>>,
) {
    w.cleared |= cleared.read().count() > 0;
    w.terrain_touches += contacts
        .read()
        .filter(|c| (c.a_layer, c.b_layer) == (Layer::Terrain, Layer::Hero))
        .count() as u32;
    for (entity, enemy) in &spawned {
        if matches!(enemy.kind, Kind::Cask | Kind::Spout) {
            w.ground.insert(entity, (enemy.kind, clock.seconds, false));
        }
    }
    for d in destroyed.read() {
        if let Some(piece) = w.ground.get_mut(&d.entity) {
            piece.2 = true;
        }
    }
}

/// Plays Stage `stage` (0-based) under the autopilot until it clears.
fn play(stage: usize) -> Watch {
    let tuning = {
        let mut t = Tuning {
            debug_keys: true,
            invincible_hero: true,
            ..Tuning::default()
        };
        t.side_shooter.debug_autopilot = true;
        t
    };
    let mut session = Session::new_run(&tuning);
    session.cabinet = CABINET;
    session.stage = stage;
    let mut app = App::new();
    app.add_plugins((MinimalPlugins, StatesPlugin))
        .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_secs_f32(
            1.0 / 60.0,
        )))
        .insert_resource(tuning)
        .insert_resource(session)
        .init_resource::<Paused>()
        .init_resource::<Sprites>()
        .init_resource::<Controls>()
        .init_resource::<ButtonInput<KeyCode>>()
        .init_resource::<Watch>()
        .init_state::<Screen>()
        .add_message::<ScoreGained>()
        .add_message::<LifeLost>()
        .add_message::<StageCleared>()
        .add_plugins((KitPlugin, SideShooterPlugin))
        .add_systems(Last, watch);
    app.world_mut().spawn((GameCamera, Transform::default()));
    app.world_mut()
        .resource_mut::<NextState<Screen>>()
        .set(Screen::Playing);
    // Generous: a Stage is designed to last under 2 minutes.
    for _ in 0..(150 * 60) {
        app.update();
        if app.world().resource::<Watch>().cleared {
            break;
        }
    }
    app.world_mut().remove_resource::<Watch>().unwrap()
}

#[test]
fn the_autopilot_clears_stage_one_without_touching_terrain() {
    let w = play(0);
    assert!(w.cleared, "Stage 1 did not clear");
    assert_eq!(w.terrain_touches, 0);
}

#[test]
fn the_autopilot_clears_stage_two_bombing_every_cask_and_spout() {
    let w = play(1);
    assert!(w.cleared, "Stage 2 did not clear");
    assert_eq!(w.terrain_touches, 0, "the Wren touched terrain");
    let pieces = stages::timeline(1)
        .spawns
        .iter()
        .filter(|s| s.kind == "cask" || s.kind == "spout")
        .count();
    assert_eq!(w.ground.len(), pieces, "every Cask and Spout spawned");
    let mut missed: Vec<_> = w.ground.values().filter(|p| !p.2).collect();
    missed.sort_by(|a, b| a.1.total_cmp(&b.1));
    assert!(
        missed.is_empty(),
        "not bombed (kind, game seconds it spawned): {missed:?}"
    );
}
