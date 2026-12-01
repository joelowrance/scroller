//! Cabinet 1's two Stages (docs/cabinets/1-side-shooter.md): their
//! timelines (`assets/stages/1-1.ron`, `1-2.ron`), parallax backgrounds,
//! Stage 2's terrain, and the Stage clear and no-miss bonuses.

use bevy::prelude::*;

use crate::cabinets::cabinet_is;
use crate::cabinets::{LifeLost, ScoreGained, StageCleared};
use crate::flow::{FlowSet, Screen};
use crate::kit::{Hitbox, KitSet, Layer, StageRun, StageTimeline, stage_live};
use crate::run::Session;
use crate::tuning::Tuning;

use super::palette::{RUST, SLATE};
use crate::sprites::Sprites;

pub mod scenery;
pub mod terrain;

use terrain::{SLOTS, TILE, Terrain};

pub const STAGE_FILES: [&str; 2] = [
    include_str!("../../../../assets/stages/1-1.ron"),
    include_str!("../../../../assets/stages/1-2.ron"),
];

use super::CABINET;

/// The timeline of Stage `stage` (0 or 1).
pub fn timeline(stage: usize) -> StageTimeline {
    StageTimeline::parse(STAGE_FILES[stage.min(1)]).expect("Cabinet 1 Stage file must be valid")
}

/// The terrain of Stage `stage` (empty for Stage 1).
pub fn terrain(stage: usize) -> Terrain {
    Terrain::parse(STAGE_FILES[stage.min(1)]).expect("Cabinet 1 Stage file must be valid")
}

/// Lives lost so far in this Stage, for the no-miss bonus.
#[derive(Resource, Default)]
struct Misses(u32);

/// One 8 px column of terrain: its floor and ceiling blocks and their lips.
#[derive(Component, Clone, Copy)]
struct Column {
    slot: i32,
    ceiling: bool,
}

/// A tile of surface detail on a terrain column: the lip (`depth` 0) and
/// the rock under it (`depth` 1 and 2), each a variant picked per column.
#[derive(Component, Clone, Copy)]
struct Lip {
    slot: i32,
    ceiling: bool,
    depth: u8,
    variants: usize,
}

/// The detail tiles from the surface inward: the lip, plate, then rock.
const DETAIL_SPRITES: [&str; 3] = ["foundry-edge", "c1_foundry_plate", "c1_foundry_rock"];
/// Tiles of detail under each terrain surface, the lip included.
const DETAIL_DEPTH: u8 = DETAIL_SPRITES.len() as u8;

/// Which variant a column shows at a depth: fixed per column, so the
/// surface scrolls without flickering, and scattered so it doesn't repeat.
fn variant(column: i32, depth: u8, variants: usize) -> usize {
    let x = (column as u32).wrapping_mul(0x9E37_79B1) ^ u32::from(depth).wrapping_mul(0x85EB_CA77);
    let x = x ^ (x >> 15);
    (x.wrapping_mul(0x2C1B_3C6D) >> 16) as usize % variants.max(1)
}

fn spawn_stage(
    mut commands: Commands,
    session: Res<Session>,
    tuning: Res<Tuning>,
    sprites: Res<Sprites>,
) {
    commands.insert_resource(Misses::default());
    let gallery = tuning.debug_keys && tuning.side_shooter.enemy_gallery;
    if session.stage == 0 || gallery {
        commands.remove_resource::<Terrain>();
        scenery::spawn_low_tide(&mut commands, &sprites, timeline(0).length);
        return;
    }
    let runout = timeline(1).speed.last().map_or(f32::INFINITY, |k| k.from);
    scenery::spawn_foundry(&mut commands, &sprites, runout);
    for slot in 0..SLOTS {
        for ceiling in [false, true] {
            commands.spawn((
                Column { slot, ceiling },
                Sprite::from_color(SLATE, Vec2::new(TILE, 1.0)),
                Transform::from_xyz(0.0, 0.0, 3.0),
                Visibility::Hidden,
                Hitbox::new(0.0, 0.0),
                Layer::Terrain,
                DespawnOnExit(Screen::Playing),
            ));
            for right in [false, true] {
                commands.spawn((
                    Side {
                        slot,
                        ceiling,
                        right,
                    },
                    Sprite::from_color(RUST, Vec2::ONE),
                    Transform::from_xyz(0.0, 0.0, 3.15),
                    Visibility::Hidden,
                    DespawnOnExit(Screen::Playing),
                ));
            }
            for depth in 0..DETAIL_DEPTH {
                let name = DETAIL_SPRITES[usize::from(depth)];
                let mut tile = sprites.sprite(name, CABINET);
                tile.flip_y = ceiling;
                commands.spawn((
                    Lip {
                        slot,
                        ceiling,
                        depth,
                        variants: sprites.frame_count(name),
                    },
                    tile,
                    Transform::from_xyz(0.0, 0.0, 3.1),
                    Visibility::Hidden,
                    DespawnOnExit(Screen::Playing),
                ));
            }
        }
    }
    commands.insert_resource(terrain(1));
}

fn scroll_scenery(
    stage: Res<StageRun>,
    pieces: Query<(&scenery::Parallax, &mut Transform)>,
    specks: Query<
        (&scenery::ShaftSpeck, &mut Transform, &mut Visibility),
        Without<scenery::Parallax>,
    >,
) {
    let position = stage.cursor.position;
    scenery::scroll(position, pieces);
    scenery::rise(position, specks);
}

/// Where column `c` is drawn at a scroll position: its screen x, and the
/// bottom and top of its floor or ceiling block.
fn column_span(terrain: &Terrain, c: i32, ceiling: bool, position: f32) -> (f32, f32, f32) {
    let s = c as f32 * TILE + TILE / 2.0;
    let x = terrain::screen_x(s, position).round();
    let (floor, roof) = terrain.heights_at(s);
    let (from, to) = if ceiling {
        (roof, super::enemies::brain::PLAY_TOP)
    } else {
        (super::enemies::brain::PLAY_BOTTOM, floor)
    };
    (x, from, to)
}

/// How much of a column's side shows past its neighbour, as the bottom and
/// top of the exposed strip, or `None` where the neighbour is as tall.
/// `mine` and `theirs` are `(from, to)` spans from [`column_span`].
fn exposed_side(ceiling: bool, mine: (f32, f32), theirs: (f32, f32)) -> Option<(f32, f32)> {
    let (from, to) = if ceiling {
        // A ceiling hangs down to `from`; its side shows below the neighbour's.
        (mine.0, theirs.0.min(mine.1))
    } else {
        // A floor rises to `to`; its side shows above the neighbour's.
        (theirs.1.max(mine.0), mine.1)
    };
    (to - from >= 1.0).then_some((from, to))
}

/// A 1 px Rust edge down the side of a terrain column where it stands
/// taller than its neighbour, so steps read as edges, not flat Slate.
#[derive(Component, Clone, Copy)]
struct Side {
    slot: i32,
    ceiling: bool,
    /// The right side (toward the next column) or the left.
    right: bool,
}

/// Places the side edges of every terrain column.
fn place_terrain_sides(
    stage: Res<StageRun>,
    terrain: Res<Terrain>,
    mut sides: Query<(&Side, &mut Transform, &mut Sprite, &mut Visibility)>,
) {
    let position = stage.cursor.position;
    for (side, mut t, mut sprite, mut vis) in &mut sides {
        let c = terrain::column_for_slot(side.slot, position);
        let (x, from, to) = column_span(&terrain, c, side.ceiling, position);
        let next = if side.right { c + 1 } else { c - 1 };
        let (_, n_from, n_to) = column_span(&terrain, next, side.ceiling, position);
        let Some((low, high)) = exposed_side(side.ceiling, (from, to), (n_from, n_to)) else {
            vis.set_if_neq(Visibility::Hidden);
            continue;
        };
        let edge = if side.right {
            TILE / 2.0 - 0.5
        } else {
            0.5 - TILE / 2.0
        };
        t.translation.x = x + edge;
        t.translation.y = (low + high) / 2.0;
        sprite.custom_size = Some(Vec2::new(1.0, high - low));
        vis.set_if_neq(Visibility::Inherited);
    }
}

/// Places every terrain column for the current scroll position.
#[allow(clippy::type_complexity)]
fn place_terrain(
    stage: Res<StageRun>,
    terrain: Res<Terrain>,
    mut columns: Query<
        (
            &Column,
            &mut Transform,
            &mut Sprite,
            &mut Hitbox,
            &mut Visibility,
        ),
        Without<Lip>,
    >,
    mut lips: Query<(&Lip, &mut Transform, &mut Sprite, &mut Visibility), Without<Column>>,
) {
    let position = stage.cursor.position;
    let place = |slot: i32, ceiling: bool| {
        let c = terrain::column_for_slot(slot, position);
        (c, column_span(&terrain, c, ceiling, position))
    };
    for (column, mut t, mut sprite, mut hitbox, mut vis) in &mut columns {
        let (_, (x, from, to)) = place(column.slot, column.ceiling);
        let height = (to - from).max(0.0);
        t.translation.x = x;
        t.translation.y = (from + to) / 2.0;
        sprite.custom_size = Some(Vec2::new(TILE, height));
        hitbox.size = Vec2::new(TILE, height);
        vis.set_if_neq(if height > 0.0 {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        });
    }
    for (lip, mut t, mut sprite, mut vis) in &mut lips {
        let (c, (x, from, to)) = place(lip.slot, lip.ceiling);
        t.translation.x = x;
        // The surface tile sits just inside the terrain, the rock under it.
        let inset = TILE / 2.0 + f32::from(lip.depth) * TILE;
        t.translation.y = if lip.ceiling {
            from + inset
        } else {
            to - inset
        };
        if let Some(atlas) = &mut sprite.texture_atlas {
            atlas.index = variant(c, lip.depth, lip.variants);
        }
        let room = to - from;
        vis.set_if_neq(
            if room > 0.0 && room >= f32::from(lip.depth + 1) * TILE - 0.5 {
                Visibility::Inherited
            } else {
                Visibility::Hidden
            },
        );
    }
}

fn count_misses(mut lost: MessageReader<LifeLost>, misses: Option<ResMut<Misses>>) {
    let n = lost.read().count() as u32;
    if let Some(mut misses) = misses {
        misses.0 += n;
    }
}

/// The Stage clear and no-miss bonuses, paid as the scroll ends (before the
/// flow saves the score and shows the Stage Card).
fn stage_bonus(
    tuning: Res<Tuning>,
    misses: Option<Res<Misses>>,
    mut cleared: MessageReader<StageCleared>,
    mut score: MessageWriter<ScoreGained>,
) {
    if cleared.read().count() == 0 {
        return;
    }
    let s = &tuning.side_shooter.score;
    let mut points = s.stage_clear;
    if misses.is_none_or(|m| m.0 == 0) {
        points += s.no_miss;
    }
    score.write(ScoreGained(points));
}

pub struct StagesPlugin;

impl Plugin for StagesPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            OnEnter(Screen::Playing),
            spawn_stage.run_if(cabinet_is(CABINET)),
        )
        .add_systems(OnExit(Screen::Playing), |mut commands: Commands| {
            commands.remove_resource::<Terrain>();
            commands.remove_resource::<Misses>();
        })
        .add_systems(
            Update,
            (
                (
                    scroll_scenery,
                    (place_terrain, place_terrain_sides).run_if(resource_exists::<Terrain>),
                )
                    .after(KitSet::Timeline)
                    .before(KitSet::Move),
                stage_bonus.after(KitSet::Timeline).before(FlowSet),
            )
                .run_if(cabinet_is(CABINET))
                .run_if(stage_live),
        )
        // Lives can be lost during the hit-stop, so this one always listens.
        .add_systems(
            Update,
            count_misses
                .run_if(in_state(Screen::Playing))
                .run_if(cabinet_is(CABINET)),
        );
    }
}

#[cfg(test)]
pub(crate) mod tests;
