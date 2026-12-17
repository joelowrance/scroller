//! The juice the feel pass added (`docs/cabinets/2-maze.md`, "Juice",
//! #257 step 3): the Foam flash on the Hero as the Arc fires, the Steel dust
//! of a seal slamming and the Clay grating of a floor falling, maze 2-3's
//! faint Volt cracks spreading out from the Coil as the Nodes go out, and a
//! lost life's shake topped up to the full 4 px.

use bevy::prelude::*;

use super::CABINET;
use super::arc::Arc;
use super::grid::{self, Maze, Mover, TILE, cell_center};
use super::pressure::TileClosed;
use super::station::Station;
use crate::cabinets::LifeLost;
use crate::flow::Screen;
use crate::kit::Shake;
use crate::sprites::Sprites;
use crate::sprites::palette::{BRIGHT, EXTRA, FILL, PALETTES};
use crate::tuning::Tuning;

/// The Foam flash covers the Hero's 12 px tile, just under the bolt's
/// muzzle.
const FLASH_Z: f32 = 5.4;
const FLASH_SIZE: f32 = 10.0;
/// Over the floor and under the closing tiles' own sprites and the Nodes
/// (the maze's parts sit at 1.0 to 1.2).
const CRACK_Z: f32 = 1.08;
/// 2-3's cracks are faint: the floor shows through them.
const CRACK_ALPHA: f32 = 0.45;
/// How many of 2-3's floor tiles crack by its last Node, picked spread out
/// from the Coil's door.
const CRACKS: usize = 36;
/// `c2_crack`'s frames, centre to every side.
const CRACK_FRAMES: usize = 4;
/// The dust and grating: how many bits, how long they last and how fast
/// they go, pixels a second, over the closing tile.
const MOTES: usize = 6;
const MOTE_SECONDS: f32 = 0.35;
const MOTE_SPEED: f32 = 30.0;
const MOTE_SIZE: f32 = 2.0;
const MOTE_Z: f32 = 4.5;

fn color(role: u8) -> Color {
    PALETTES[CABINET].color(role)
}

/// The one-frame Foam flash on the Hero as the Arc fires.
#[derive(Component)]
pub struct FiringFlash;

/// A bit of dust or grating from a closing tile.
#[derive(Component)]
pub struct Mote {
    velocity: Vec2,
    age: f32,
    /// Falling grating shrinks away into the Sink; dust drifts out.
    falls: bool,
}

/// One of 2-3's cracks: its place in the spread from the Coil.
#[derive(Component)]
pub struct Crack(usize);

/// Shows the Foam flash for the one frame a new bolt appears.
pub(super) fn flash_on_fire(
    mut commands: Commands,
    arc: Res<Arc>,
    mut seen: Local<u32>,
    flashes: Query<Entity, With<FiringFlash>>,
) {
    for e in &flashes {
        commands.entity(e).despawn();
    }
    if arc.shots == *seen {
        return;
    }
    *seen = arc.shots;
    let Some(bolt) = &arc.bolt else { return };
    let at = cell_center(bolt.from);
    commands.spawn((
        FiringFlash,
        Sprite::from_color(color(BRIGHT), Vec2::splat(FLASH_SIZE)),
        Transform::from_xyz(at.x, at.y, FLASH_Z),
        DespawnOnExit(Screen::Playing),
    ));
}

/// Where the motes of a tile closing start and go: dust puffs out from the
/// tile's edges, grating starts on the tile and drops away inward.
pub fn mote_paths(cell: IVec2, falls: bool) -> Vec<(Vec2, Vec2)> {
    let centre = cell_center(cell);
    (0..MOTES)
        .map(|i| {
            let angle = std::f32::consts::TAU * (i as f32 + 0.25) / MOTES as f32;
            let out = Vec2::from_angle(angle);
            if falls {
                (centre + out * TILE * 0.3, -out * MOTE_SPEED * 0.3)
            } else {
                (centre + out * TILE * 0.5, out * MOTE_SPEED)
            }
        })
        .collect()
}

/// A tile closing throws its dust (Steel) or grating (Clay).
pub(super) fn spawn_motes(mut commands: Commands, mut closed: MessageReader<TileClosed>) {
    for c in closed.read() {
        let role = if c.falls { EXTRA } else { FILL };
        for (at, velocity) in mote_paths(c.cell, c.falls) {
            commands.spawn((
                Mote {
                    velocity,
                    age: 0.0,
                    falls: c.falls,
                },
                Sprite::from_color(color(role), Vec2::splat(MOTE_SIZE)),
                Transform::from_xyz(at.x.round(), at.y.round(), MOTE_Z),
                DespawnOnExit(Screen::Playing),
            ));
        }
    }
}

pub(super) fn run_motes(
    mut commands: Commands,
    time: Res<Time>,
    mut motes: Query<(Entity, &mut Mote, &mut Transform)>,
) {
    let dt = time.delta_secs();
    for (e, mut mote, mut transform) in &mut motes {
        mote.age += dt;
        if mote.age >= MOTE_SECONDS {
            commands.entity(e).despawn();
            continue;
        }
        let left = 1.0 - mote.age / MOTE_SECONDS;
        transform.translation += (mote.velocity * left * dt).extend(0.0);
        if mote.falls {
            transform.scale = Vec3::splat(left.max(0.5));
        }
    }
}

/// The floor tiles 2-3 cracks, in the order they crack: spread evenly by
/// path distance out from the Coil's door, so the cracks run from the
/// Coil, as the 2 → 3 short-out's do.
pub fn crack_cells(maze: &Maze) -> Vec<IVec2> {
    let dist = maze.distances_to(maze.coil_door, Mover::Spark);
    let mut floor: Vec<(u32, IVec2)> = grid::cells()
        .filter(|&c| c != maze.coil_door && maze.tile(c) == grid::Tile::Floor)
        .filter_map(|c| dist[grid::index(c)].map(|d| (d, c)))
        .collect();
    floor.sort_by_key(|&(d, c)| (d, c.y, c.x));
    if floor.is_empty() {
        return Vec::new();
    }
    let n = CRACKS.min(floor.len());
    (0..n).map(|i| floor[i * floor.len() / n].1).collect()
}

/// How far crack `i` of `n` has spread, as a `c2_crack` frame, with
/// `out` of the maze's Nodes put out: `None` while it hasn't started.
pub fn crack_frame(i: usize, n: usize, out: u32, total: u32) -> Option<usize> {
    let spread = out as f32 / total.max(1) as f32 * n as f32;
    let grown = spread - i as f32;
    (grown > 0.0).then(|| ((grown * CRACK_FRAMES as f32) as usize).min(CRACK_FRAMES - 1))
}

/// 2-3's cracks: laid out as the maze starts, each growing in as the Node
/// count falls (looks only).
pub(super) fn draw_cracks(
    mut commands: Commands,
    sprites: Res<Sprites>,
    station: Res<Station>,
    mut shown: Local<Option<usize>>,
    mut cracks: Query<(Entity, &Crack, &mut Sprite, &mut Visibility)>,
) {
    let wanted = (station.falls && station.is_last()).then_some(station.index);
    if *shown != wanted {
        for (e, ..) in &cracks {
            commands.entity(e).despawn();
        }
        *shown = wanted;
        if wanted.is_some() {
            for (i, cell) in crack_cells(station.maze()).into_iter().enumerate() {
                let at = cell_center(cell);
                let mut sprite = sprites.frame("c2_crack", CABINET, 0);
                sprite.color = sprite.color.with_alpha(CRACK_ALPHA);
                commands.spawn((
                    Crack(i),
                    sprite,
                    Transform::from_xyz(at.x, at.y, CRACK_Z),
                    Visibility::Hidden,
                    DespawnOnExit(Screen::Playing),
                ));
            }
        }
        return;
    }
    let maze = station.maze();
    let n = cracks.iter().count();
    for (_, crack, mut sprite, mut vis) in &mut cracks {
        let frame = crack_frame(crack.0, n, maze.nodes_out(), maze.nodes_total);
        vis.set_if_neq(if frame.is_some() {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        });
        if let (Some(frame), Some(atlas)) = (frame, sprite.texture_atlas.as_mut())
            && atlas.index != frame
        {
            atlas.index = frame;
        }
    }
}

/// The kit shakes a lost life by `kit.shake_on_hero_down`; GROUND FAULT's
/// camera never moves otherwise, so it tops that up to the full 4 px.
pub(super) fn shake_on_life_lost(
    tuning: Res<Tuning>,
    mut lost: MessageReader<LifeLost>,
    mut shake: MessageWriter<Shake>,
) {
    if lost.read().count() > 0 && tuning.maze.juice.life_lost_shake > 0.0 {
        shake.write(Shake(tuning.maze.juice.life_lost_shake));
    }
}

#[cfg(test)]
mod tests {
    use super::super::grid::tests::corridor;
    use super::*;

    #[test]
    fn dust_puffs_out_and_grating_drops_in() {
        let cell = IVec2::new(5, 5);
        let centre = cell_center(cell);
        for (at, v) in mote_paths(cell, false) {
            assert!(v.dot(at - centre) > 0.0, "dust moves out");
        }
        for (at, v) in mote_paths(cell, true) {
            assert!(v.dot(at - centre) < 0.0, "grating drops in");
        }
    }

    #[test]
    fn the_cracks_spread_out_from_the_coil() {
        let maze = corridor("#S..........P...........#");
        let cells = crack_cells(&maze);
        assert!(!cells.is_empty() && cells.len() <= CRACKS);
        let dist = maze.distances_to(maze.coil_door, Mover::Spark);
        let d: Vec<u32> = cells
            .iter()
            .map(|&c| dist[grid::index(c)].unwrap())
            .collect();
        assert!(d.windows(2).all(|w| w[0] <= w[1]), "nearest first: {d:?}");
    }

    #[test]
    fn a_crack_grows_in_as_the_nodes_go_out() {
        assert_eq!(crack_frame(0, 36, 0, 100), None, "none at the start");
        assert_eq!(crack_frame(35, 36, 50, 100), None, "the far ones later");
        assert!(crack_frame(0, 36, 50, 100).is_some());
        assert_eq!(crack_frame(35, 36, 100, 100), Some(CRACK_FRAMES - 1));
        let grown: Vec<_> = (0..=100)
            .filter_map(|o| crack_frame(10, 36, o, 100))
            .collect();
        assert!(grown.windows(2).all(|w| w[0] <= w[1]), "never shrinks");
    }
}
