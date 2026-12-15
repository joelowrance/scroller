//! Drawing the station's parts over the maze (`docs/cabinets/2-maze.md`,
//! "Screen" and "Power-ups"): the capsule on its `P` tile, blinking before
//! it goes. It sits on its own root for each maze.

use bevy::prelude::*;

use super::CABINET;
use super::grid::cell_center;
use super::power::Capsule;
use super::station::Station;
use crate::flow::Screen;
use crate::kit::capsule_visual;
use crate::sprites::Sprites;
use crate::tuning::Tuning;

/// Over the maze and its hunters, under the wipe's curtain.
const OVERLAY_Z: f32 = 6.0;

/// The overlay of one maze, by its index in the Stage.
#[derive(Component)]
pub struct StationRoot(pub usize);

#[derive(Component)]
pub struct CapsuleView;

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
}

/// The capsule while it is out.
pub(super) fn draw_overlay(
    tuning: Res<Tuning>,
    station: Res<Station>,
    mut capsule: Query<&mut Visibility, With<CapsuleView>>,
) {
    let playing = station.phase == super::station::Phase::Play;
    let out = matches!(station.capsule, Capsule::Out { .. });
    let on = playing && out && station.capsule.shown(tuning.maze.capsule.blink_seconds);
    for mut vis in &mut capsule {
        vis.set_if_neq(if on {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        });
    }
}
