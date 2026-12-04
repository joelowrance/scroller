//! Drawing the Field: one sprite per tile plus a small mark for what it
//! holds, the struts and the Power-up capsules, and the pan between Fields.
//!
//! Stand-in art in the Cabinet's colours (`docs/cabinets/3-tunneler.md`,
//! "Palette"); the art slice (S4) swaps in the sprite files.

use bevy::prelude::*;

use super::field::{Axis, Field, TILE, Tile, cell_center};
use super::palette::{BARK, ICE, IRON, OCHRE, SPROUT};
use super::underground::Underground;
use crate::flow::Screen;
use crate::kit::capsule_visual;
use crate::sprites::Sprites;
use crate::tuning::Tuning;

/// Holds everything drawn for one Field, so a pan can slide it.
#[derive(Component)]
pub struct FieldRoot(pub usize);

#[derive(Component)]
pub struct CellView(pub IVec2);

/// The small mark on a tile: a core, a seam's flecks, clay streaks.
#[derive(Component)]
pub struct CellMark;

#[derive(Component)]
pub struct StrutView(pub IVec2);

#[derive(Component)]
pub struct CapsuleView(pub IVec2);

/// A tile's colour, and its mark's colour and size if it has one.
pub fn look(field: &Field, at: IVec2) -> (Color, Option<(Color, Vec2)>) {
    match field.tile(at) {
        Tile::Tunnel => (Color::NONE, None),
        Tile::Shaft => (BARK.with_alpha(0.35), None),
        Tile::Soil => (OCHRE, None),
        Tile::Clay => (BARK, Some((OCHRE, Vec2::new(10.0, 2.0)))),
        Tile::Seam => (OCHRE, Some((ICE, Vec2::new(12.0, 1.0)))),
        Tile::Rubble => (BARK.mix(&OCHRE, 0.5), None),
        Tile::Bedrock => (IRON, None),
        Tile::Core => (OCHRE, Some((SPROUT, Vec2::new(8.0, 8.0)))),
        Tile::PowerUp(_) => (OCHRE, None),
        Tile::Gate => {
            let pip = if field.gate_open() { SPROUT } else { ICE };
            (IRON, Some((pip, Vec2::new(10.0, 4.0))))
        }
    }
}

/// Spawns the view of `field` at `offset`, tagged with its index.
pub fn spawn_field(
    commands: &mut Commands,
    sprites: &Sprites,
    tuning: &Tuning,
    field: &Field,
    index: usize,
    offset: Vec2,
) {
    let root = commands
        .spawn((
            FieldRoot(index),
            Transform::from_xyz(offset.x, offset.y, 1.0),
            Visibility::default(),
            DespawnOnExit(Screen::Playing),
        ))
        .id();
    for at in Field::cells() {
        let (base, mark) = look(field, at);
        let centre = cell_center(at);
        let (mark_color, mark_size) = mark.unwrap_or((Color::NONE, Vec2::ONE));
        commands.spawn((
            CellView(at),
            Sprite::from_color(base, Vec2::splat(TILE)),
            Transform::from_xyz(centre.x, centre.y, 0.0),
            ChildOf(root),
            children![(
                CellMark,
                Sprite::from_color(mark_color, mark_size),
                Transform::from_xyz(0.0, 0.0, 0.1),
            )],
        ));
        if let Tile::PowerUp(kind) = field.tile(at) {
            commands.spawn((
                CapsuleView(at),
                capsule_visual(
                    sprites,
                    super::CABINET,
                    kind.letter(),
                    tuning.kit.capsule_frame_seconds,
                ),
                Transform::from_xyz(centre.x, centre.y, 0.3),
                ChildOf(root),
            ));
        }
    }
}

fn strut_sprite(axis: Axis) -> Sprite {
    // A post holds up a span along a horizontal tunnel; a beam a vertical one.
    let size = match axis {
        Axis::Horizontal => Vec2::new(4.0, 14.0),
        Axis::Vertical => Vec2::new(14.0, 4.0),
    };
    Sprite::from_color(OCHRE, size)
}

/// Brings the current Field's view in step with the Field: tiles, marks,
/// rumbling spans, struts and capsules.
#[allow(clippy::type_complexity)]
pub(super) fn sync_field(
    mut commands: Commands,
    time: Res<Time>,
    tuning: Res<Tuning>,
    under: Res<Underground>,
    roots: Query<(Entity, &FieldRoot)>,
    mut cells: Query<(&CellView, &mut Sprite, &Children, &ChildOf), Without<CellMark>>,
    mut marks: Query<&mut Sprite, (With<CellMark>, Without<CellView>)>,
    mut struts: Query<(Entity, &StrutView, &mut Transform, &ChildOf)>,
    capsules: Query<(Entity, &CapsuleView, &ChildOf)>,
) {
    let Some((root, _)) = roots.iter().find(|(_, r)| r.0 == under.index) else {
        return;
    };
    let field = &under.field;
    let reach = tuning.tunneler.strut.reach_tiles;
    let rumbling = field.rumbling_cells(reach);
    let flicker = 0.45 + 0.2 * (time.elapsed_secs() * 30.0).sin();
    for (cell, mut sprite, children, parent) in &mut cells {
        if parent.parent() != root {
            continue;
        }
        let (mut base, mark) = look(field, cell.0);
        if rumbling.contains(&cell.0) {
            base = BARK.with_alpha(flicker);
        }
        if sprite.color != base {
            sprite.color = base;
        }
        let (color, size) = mark.unwrap_or((Color::NONE, Vec2::ONE));
        for &child in children {
            if let Ok(mut m) = marks.get_mut(child)
                && (m.color != color || m.custom_size != Some(size))
            {
                m.color = color;
                m.custom_size = Some(size);
            }
        }
    }

    // Struts: drop the gone, add the new, shake the rumbling.
    for (e, view, mut transform, parent) in &mut struts {
        if parent.parent() != root {
            continue;
        }
        match field.strut_at(view.0) {
            None => commands.entity(e).despawn(),
            Some(strut) => {
                let centre = cell_center(strut.at);
                let shake = if strut.rumble.is_some() {
                    (time.elapsed_secs() * 70.0).sin()
                } else {
                    0.0
                };
                transform.translation.x = centre.x + shake;
            }
        }
    }
    for strut in &field.struts {
        let drawn = struts
            .iter()
            .any(|(_, v, _, p)| v.0 == strut.at && p.parent() == root);
        if !drawn {
            let centre = cell_center(strut.at);
            commands.spawn((
                StrutView(strut.at),
                strut_sprite(strut.axis),
                Transform::from_xyz(centre.x, centre.y, 0.4),
                ChildOf(root),
                children![(
                    Sprite::from_color(IRON, Vec2::new(6.0, 3.0)),
                    Transform::from_xyz(0.0, 0.0, 0.1),
                )],
            ));
        }
    }

    for (e, view, parent) in &capsules {
        if parent.parent() == root && !matches!(field.tile(view.0), Tile::PowerUp(_)) {
            commands.entity(e).despawn();
        }
    }
}

/// Slides the Fields during a pan; after it, only the current one is left.
pub(super) fn follow_pan(
    mut commands: Commands,
    sprites: Res<Sprites>,
    tuning: Res<Tuning>,
    under: Res<Underground>,
    mut roots: Query<(Entity, &FieldRoot, &mut Transform)>,
) {
    match &under.pan {
        Some(pan) => {
            let next = under.index + 1;
            if !roots.iter().any(|(_, r, _)| r.0 == next) {
                spawn_field(&mut commands, &sprites, &tuning, &pan.next, next, pan.shift);
            }
            let f = pan.fraction();
            for (_, root, mut transform) in &mut roots {
                let at = if root.0 == next {
                    pan.shift * (1.0 - f)
                } else {
                    -pan.shift * f
                };
                transform.translation.x = at.x;
                transform.translation.y = at.y;
            }
        }
        None => {
            for (e, root, mut transform) in &mut roots {
                if root.0 == under.index {
                    transform.translation.x = 0.0;
                    transform.translation.y = 0.0;
                } else {
                    commands.entity(e).despawn();
                }
            }
        }
    }
}
