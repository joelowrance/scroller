//! Drawing the station's parts over the maze (`docs/cabinets/2-maze.md`,
//! "Screen" and "Power-ups"): the capsule on its `P` tile, blinking before
//! it goes, and the strip's surge bar, an Ember bar emptying over the
//! surge. They sit on their own root for each maze. The shutters' lamps,
//! the surge-lit bulkheads and the grounded hunters are drawn in `view.rs`
//! with slice F1's sprite frames.

use bevy::prelude::*;

use super::CABINET;
use super::grid::cell_center;
use super::hunters::Surge;
use super::power::{Capsule, PowerUps};
use super::station::Station;
use super::surge::surge_seconds;
use crate::flow::Screen;
use crate::kit::capsule_visual;
use crate::sprites::Sprites;
use crate::sprites::palette::{PALETTES, WARM};
use crate::tuning::Tuning;

/// Over the maze and its hunters, under the wipe's curtain.
const OVERLAY_Z: f32 = 6.0;
/// The strip's centre line, under the maze (as in `view.rs`).
const STRIP_Y: f32 = -114.0;
/// The surge bar's left end and full width: between the Node counter and
/// the Slam pips.
const BAR_LEFT: f32 = 40.0;
const BAR_WIDTH: f32 = 84.0;
const BAR_HEIGHT: f32 = 3.0;

fn color(role: u8) -> Color {
    PALETTES[CABINET].color(role)
}

/// The overlay of one maze, by its index in the Stage.
#[derive(Component)]
pub struct StationRoot(pub usize);

#[derive(Component)]
pub struct CapsuleView;

#[derive(Component)]
pub struct SurgeBar;

/// Spawns the overlay for the current maze whenever the maze changes.
pub(super) fn rebuild_overlay(
    mut commands: Commands,
    tuning: Res<Tuning>,
    sprites: Res<Sprites>,
    station: Res<Station>,
    roots: Query<(Entity, &StationRoot)>,
) {
    if roots.iter().any(|(_, r)| r.0 == station.index) {
        return;
    }
    for (e, _) in &roots {
        commands.entity(e).despawn();
    }
    let maze = station.maze();
    let root = commands
        .spawn((
            StationRoot(station.index),
            Transform::from_xyz(0.0, 0.0, OVERLAY_Z),
            Visibility::default(),
            DespawnOnExit(Screen::Playing),
        ))
        .id();
    let spot = cell_center(maze.capsule_spot);
    commands.spawn((
        CapsuleView,
        capsule_visual(
            &sprites,
            CABINET,
            maze.capsule,
            tuning.kit.capsule_frame_seconds,
        ),
        Transform::from_xyz(spot.x, spot.y, 0.0),
        Visibility::Hidden,
        ChildOf(root),
    ));
    commands.spawn((
        SurgeBar,
        Sprite::from_color(color(WARM), Vec2::new(BAR_WIDTH, BAR_HEIGHT)),
        Transform::from_xyz(BAR_LEFT + BAR_WIDTH / 2.0, STRIP_Y, 3.0),
        Visibility::Hidden,
        ChildOf(root),
    ));
}

fn shown(on: bool) -> Visibility {
    if on {
        Visibility::Inherited
    } else {
        Visibility::Hidden
    }
}

/// The capsule while it is out, and the surge bar.
#[allow(clippy::type_complexity)]
pub(super) fn draw_overlay(
    tuning: Res<Tuning>,
    station: Res<Station>,
    surge: Res<Surge>,
    power: Res<PowerUps>,
    mut capsule: Query<&mut Visibility, (With<CapsuleView>, Without<SurgeBar>)>,
    mut bar: Query<
        (&mut Sprite, &mut Transform, &mut Visibility),
        (With<SurgeBar>, Without<CapsuleView>),
    >,
) {
    let t = &tuning.maze;
    let playing = station.phase == super::station::Phase::Play;
    for mut vis in &mut capsule {
        let out = matches!(station.capsule, Capsule::Out { .. });
        vis.set_if_neq(shown(
            playing && out && station.capsule.shown(t.capsule.blink_seconds),
        ));
    }
    let full = surge_seconds(&station, *power, &tuning);
    let width = BAR_WIDTH * surge.bar(full);
    for (mut sprite, mut transform, mut vis) in &mut bar {
        vis.set_if_neq(shown(surge.is_on()));
        sprite.custom_size = Some(Vec2::new(width, BAR_HEIGHT));
        transform.translation.x = BAR_LEFT + width / 2.0;
    }
}
