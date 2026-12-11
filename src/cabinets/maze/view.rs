//! Drawing the maze in flat colours until slice F1's art lands
//! (`docs/cabinets/2-maze.md`, "Screen" and "Palette"): bulkheads, Nodes,
//! Breakers, shutters, flaps, grilles and the Coil, the Hero, the maze
//! strip under the maze, the clear's flash and the wipe.

use bevy::prelude::*;

use super::CABINET;
use super::grid::{self, COLS, Maze, ROWS, TILE, Tile, cell_center};
use super::hunters::{Hunter, spawn_hunters};
use super::station::{Phase, Station};
use crate::flow::Screen;
use crate::font::{Align, PixelText, text_at};
use crate::kit::{Hero, HitStop, Hitbox, Invulnerable, Layer, Shield};
use crate::run::Session;
use crate::sprites::palette::{
    ACCENT, BACKDROP, BRIGHT, DANGER, EXTRA, FILL, PALETTES, SHADE, WARM,
};
use crate::tuning::Tuning;

/// The maze strip's centre line, under the maze.
const STRIP_Y: f32 = -114.0;
/// The maze is under the strip's text and the wipe's curtain.
const MAZE_Z: f32 = 1.0;
const CURTAIN_Z: f32 = 8.0;
const STRIP_Z: f32 = 9.0;
/// Pixels between the Slam pips' centres.
const SLAM_PIP_GAP: f32 = 8.0;

fn color(role: u8) -> Color {
    PALETTES[CABINET].color(role)
}

/// The drawn maze, by its index in the Stage.
#[derive(Component)]
pub struct MazeRoot(pub usize);

#[derive(Component)]
pub struct Bulkhead;

#[derive(Component)]
pub struct NodeView(pub IVec2);

#[derive(Component)]
pub struct BreakerView(pub IVec2);

/// A shutter's leaf, shown while it is shut.
#[derive(Component)]
pub struct ShutterLeaf(pub IVec2);

/// The Hero's drawn body, hidden while it crawls or waits to respawn (the
/// kit's blink owns the Hero entity's own visibility).
#[derive(Component)]
pub struct HeroBody;

#[derive(Component)]
pub struct StripName;

#[derive(Component)]
pub struct StripNodes;

#[derive(Component)]
pub struct SlamPip(pub u32);

#[derive(Component)]
pub struct Curtain;

/// Spawns the Hero (with the kit's parts), the strip and the wipe's
/// curtain; the maze itself is drawn by [`rebuild`].
pub fn spawn_view(commands: &mut Commands, station: &Station, tuning: &Tuning) {
    let t = &tuning.maze.hero;
    let at = station.runner.position();
    commands
        .spawn((
            Transform::from_xyz(at.x, at.y, 5.0),
            Visibility::default(),
            (Hero, Layer::Hero),
            Hitbox::new(t.hitbox.0, t.hitbox.1),
            Invulnerable(0.0),
            Shield {
                charges: 0,
                invulnerable_seconds: tuning.kit.invulnerable_seconds,
            },
            HitStop(t.hit_stop_seconds),
            DespawnOnExit(Screen::Playing),
        ))
        .with_children(|hero| {
            hero.spawn((
                HeroBody,
                Sprite::from_color(color(BRIGHT), Vec2::new(8.0, 10.0)),
                Transform::default(),
                Visibility::Inherited,
            ))
            .with_children(|body| {
                // The visor, on the side it faces (up, before rotating).
                body.spawn((
                    Sprite::from_color(color(ACCENT), Vec2::new(6.0, 3.0)),
                    Transform::from_xyz(0.0, 2.5, 0.1),
                ));
            });
        });

    commands.spawn((
        StripName,
        text_at(
            PixelText::new("", color(FILL)).aligned(Align::Left),
            -154.0,
            STRIP_Y,
            1,
        ),
        DespawnOnExit(Screen::Playing),
    ));
    commands.spawn((
        StripNodes,
        text_at(PixelText::new("", color(BRIGHT)), 0.0, STRIP_Y, 1),
        DespawnOnExit(Screen::Playing),
    ));
    for n in 0..tuning.maze.slam.slams_per_maze {
        commands.spawn((
            SlamPip(n),
            Sprite::from_color(color(WARM), Vec2::new(6.0, 7.0)),
            Transform::from_xyz(150.0 - n as f32 * SLAM_PIP_GAP, STRIP_Y, STRIP_Z),
            DespawnOnExit(Screen::Playing),
        ));
    }
    commands.spawn((
        Curtain,
        Sprite::from_color(color(BACKDROP), Vec2::ZERO),
        Transform::from_xyz(0.0, 0.0, CURTAIN_Z),
        Visibility::Hidden,
        DespawnOnExit(Screen::Playing),
    ));
}

/// Draws one maze under a root, tile by tile.
fn spawn_maze(commands: &mut Commands, maze: &Maze, index: usize) {
    let root = commands
        .spawn((
            MazeRoot(index),
            Transform::from_xyz(0.0, 0.0, MAZE_Z),
            Visibility::default(),
            DespawnOnExit(Screen::Playing),
        ))
        .id();
    let mut part = |sprite: Sprite, at: Vec2, z: f32| -> Entity {
        commands
            .spawn((sprite, Transform::from_xyz(at.x, at.y, z), ChildOf(root)))
            .id()
    };
    let mut marks: Vec<(Entity, Mark)> = Vec::new();
    let rect = |role: u8, w: f32, h: f32| Sprite::from_color(color(role), Vec2::new(w, h));
    for cell in grid::cells() {
        let c = cell_center(cell);
        match maze.tile(cell) {
            Tile::Wall => {
                marks.push((part(rect(SHADE, TILE, TILE), c, 0.0), Mark::Bulkhead));
            }
            Tile::Coil => {
                part(
                    Sprite::from_color(color(SHADE).with_alpha(0.4), Vec2::splat(TILE)),
                    c,
                    0.0,
                );
            }
            Tile::CoilDoor => {
                part(rect(ACCENT, TILE, 3.0), c, 0.0);
            }
            Tile::Shutter => {
                let across =
                    maze.is_floorish(cell + grid::LEFT) || maze.is_floorish(cell + grid::RIGHT);
                // Posts either side of the corridor, and the leaf across it.
                let (post, off, leaf) = if across {
                    (
                        Vec2::new(4.0, 2.0),
                        Vec2::new(0.0, 5.0),
                        Vec2::new(3.0, TILE),
                    )
                } else {
                    (
                        Vec2::new(2.0, 4.0),
                        Vec2::new(5.0, 0.0),
                        Vec2::new(TILE, 3.0),
                    )
                };
                for side in [-1.0, 1.0] {
                    part(rect(FILL, post.x, post.y), c + off * side, 0.1);
                }
                let e = part(rect(FILL, leaf.x, leaf.y), c, 0.1);
                marks.push((e, Mark::Leaf(cell)));
                if maze.shutter(cell).is_some_and(|s| s.lockdown.is_some()) {
                    // The lockdown lamp (lit by slice C before a swap).
                    part(rect(SHADE, 2.0, 2.0), c + Vec2::new(4.0, 4.0), 0.2);
                }
            }
            Tile::Flap(way) => {
                part(rect(FILL, 10.0, 10.0), c, 0.0);
                part(rect(BACKDROP, 8.0, 8.0), c, 0.05);
                let arrow = Vec2::new(way.x as f32, -way.y as f32) * 2.5;
                part(rect(EXTRA, 4.0, 4.0), c + arrow, 0.1);
            }
            Tile::Grille(_) => {
                part(rect(FILL, 10.0, 10.0), c, 0.0);
                part(rect(BACKDROP, 6.0, 6.0), c, 0.05);
                part(rect(FILL, 2.0, 6.0), c, 0.1);
            }
            Tile::Floor => {}
        }
        if maze.has_node(cell) {
            let e = part(rect(DANGER, 4.0, 4.0), c, 0.2);
            marks.push((e, Mark::Node(cell)));
        }
        if maze.breakers.contains(&cell) {
            part(rect(WARM, 10.0, 10.0), c, 0.2);
            let e = part(rect(BACKDROP, 4.0, 4.0), c, 0.3);
            marks.push((e, Mark::Breaker(cell)));
        }
    }
    for (e, mark) in marks {
        let mut e = commands.entity(e);
        match mark {
            Mark::Bulkhead => e.insert(Bulkhead),
            Mark::Leaf(at) => e.insert(ShutterLeaf(at)),
            Mark::Node(at) => e.insert(NodeView(at)),
            Mark::Breaker(at) => e.insert(BreakerView(at)),
        };
    }
}

/// What a drawn part is, for the systems that update it.
enum Mark {
    Bulkhead,
    Leaf(IVec2),
    Node(IVec2),
    Breaker(IVec2),
}

/// Draws the current maze and its hunters whenever it changes (at the
/// Stage start and half way through each wipe).
pub(super) fn rebuild(
    mut commands: Commands,
    station: Res<Station>,
    roots: Query<(Entity, &MazeRoot)>,
    hunters: Query<Entity, With<Hunter>>,
) {
    if roots.iter().any(|(_, r)| r.0 == station.index) {
        return;
    }
    for (e, _) in &roots {
        commands.entity(e).despawn();
    }
    for e in &hunters {
        commands.entity(e).despawn();
    }
    spawn_maze(&mut commands, station.maze(), station.index);
    spawn_hunters(&mut commands, station.maze());
}

/// Nodes go out, shutters shut, and the bulkheads flash at a clear.
pub(super) fn sync_maze(
    station: Res<Station>,
    tuning: Res<Tuning>,
    mut nodes: Query<(&NodeView, &mut Visibility), Without<ShutterLeaf>>,
    mut leaves: Query<(&ShutterLeaf, &mut Visibility), Without<NodeView>>,
    mut walls: Query<&mut Sprite, With<Bulkhead>>,
) {
    let maze = station.maze();
    let shown = |on: bool| {
        if on {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        }
    };
    for (node, mut vis) in &mut nodes {
        vis.set_if_neq(shown(maze.has_node(node.0)));
    }
    for (leaf, mut vis) in &mut leaves {
        vis.set_if_neq(shown(maze.shutter(leaf.0).is_some_and(|s| s.shut)));
    }
    let wall = match station.phase {
        Phase::Flash { left } => {
            let total = tuning.maze.clear.flash_seconds.max(f32::EPSILON);
            let step = ((1.0 - left / total) * 6.0) as u32;
            if step.is_multiple_of(2) {
                color(BRIGHT)
            } else {
                color(SHADE)
            }
        }
        Phase::Done => color(BRIGHT),
        _ => color(SHADE),
    };
    for mut sprite in &mut walls {
        if sprite.color != wall {
            sprite.color = wall;
        }
    }
}

/// The Hero faces the way it runs, and is hidden while it crawls through a
/// duct or waits to respawn.
pub(super) fn draw_hero(
    station: Res<Station>,
    mut body: Single<(&mut Transform, &mut Visibility), With<HeroBody>>,
) {
    let (transform, visibility) = &mut *body;
    let f = station.runner.facing;
    let angle = Vec2::new(f.x as f32, -f.y as f32).to_angle() - std::f32::consts::FRAC_PI_2;
    transform.rotation = Quat::from_rotation_z(angle);
    let hidden = station.respawn.is_some() || station.runner.crawl.is_some();
    visibility.set_if_neq(if hidden {
        Visibility::Hidden
    } else {
        Visibility::Inherited
    });
}

/// The strip: the maze's number and name, the Node counter (Volt and
/// pulsing near the end) and the Slam pips.
pub(super) fn draw_strip(
    time: Res<Time>,
    tuning: Res<Tuning>,
    station: Res<Station>,
    session: Res<Session>,
    mut name: Single<&mut PixelText, (With<StripName>, Without<StripNodes>)>,
    mut nodes: Single<&mut PixelText, (With<StripNodes>, Without<StripName>)>,
    mut pips: Query<(&SlamPip, &mut Sprite)>,
) {
    let maze = station.maze();
    let label = format!("{}-{} {}", session.stage + 1, station.index + 1, maze.name);
    if name.text != label {
        name.text = label;
    }
    let count = format!("NODES {:03}", maze.nodes_left);
    if nodes.text != count {
        nodes.text = count;
    }
    let near_end = maze.nodes_left > 0 && maze.nodes_left < tuning.maze.hunters.last_nodes;
    let want = if near_end {
        let pulse = 0.65 + 0.35 * (time.elapsed_secs() * 8.0).sin();
        color(DANGER).with_alpha(pulse)
    } else {
        color(BRIGHT)
    };
    if nodes.color != want {
        nodes.color = want;
    }
    for (pip, mut sprite) in &mut pips {
        let lit = if pip.0 < station.slams_left {
            color(WARM)
        } else {
            color(SHADE)
        };
        if sprite.color != lit {
            sprite.color = lit;
        }
    }
}

/// The wipe to the next deck: a curtain drops over the maze, and lifts off
/// its bottom once the next maze is in.
pub(super) fn draw_wipe(
    tuning: Res<Tuning>,
    station: Res<Station>,
    mut curtain: Single<(&mut Sprite, &mut Transform, &mut Visibility), With<Curtain>>,
) {
    let (sprite, transform, visibility) = &mut *curtain;
    let Phase::Wipe { left, .. } = station.phase else {
        visibility.set_if_neq(Visibility::Hidden);
        return;
    };
    let (w, h) = (COLS as f32 * TILE, ROWS as f32 * TILE);
    let total = tuning.maze.clear.wipe_seconds.max(f32::EPSILON);
    let f = (1.0 - left / total).clamp(0.0, 1.0);
    // First half: covering from the top. Second half: uncovering from the top.
    let (top, bottom) = if f < 0.5 {
        (h / 2.0, h / 2.0 - h * f * 2.0)
    } else {
        (h / 2.0 - h * (f - 0.5) * 2.0, -h / 2.0)
    };
    sprite.custom_size = Some(Vec2::new(w, (top - bottom).max(0.0)));
    transform.translation.y = (top + bottom) / 2.0;
    visibility.set_if_neq(Visibility::Inherited);
}
