//! The Blackout (`docs/cabinets/2-maze.md`, "Blackout"): at MELTDOWN in a
//! maze with the `blackout` flag, everything further than
//! `maze.blackout.radius_tiles` from the Hero goes to Dusk, with a soft
//! edge. Nodes still show as faint Volt specks, hunters as their Foam eyes
//! (a flaring Warden's eye brighter), and the Hero, the Arc and kill sparks
//! draw over the dark. The Arc lights its whole corridor for
//! `maze.arc.blackout_light_seconds`.
//!
//! The dark is a mask of 6 px cells over the maze and the hunters, under
//! the Hero (z 5) and the Arc (5.5); [`darkness`] is its rule, as plain
//! data.

use bevy::prelude::*;

use super::CABINET;
use super::arc::Arc;
use super::grid::{self, COLS, HunterKind, ORIGIN, ROWS, TILE, cell_at, cell_center};
use super::hunters::{Doing, HunterMode, Pack};
use super::station::{Phase, Station};
use super::tuning::MazeTuning;
use crate::flow::Screen;
use crate::sprites::palette::{BACKDROP, BRIGHT, DANGER, PALETTES};
use crate::tuning::Tuning;

/// Over the maze and the hunters (z 4), under the Hero (5).
const MASK_Z: f32 = 4.5;
const SPECK_Z: f32 = 4.6;
const EYE_Z: f32 = 4.7;
/// The mask's cells, pixels: half a tile, so the hole is round enough.
const CELL: f32 = 6.0;
const MASK_COLS: i32 = COLS * 2;
const MASK_ROWS: i32 = ROWS * 2;
/// A spot this dark or darker shows its Node's speck and hunters' eyes.
const SHOW_IN_DARK: f32 = 0.5;

fn color(role: u8) -> Color {
    PALETTES[CABINET].color(role)
}

/// How dark a point is (0 lit, 1 Dusk): lit within the radius less the
/// soft edge of the Hero, dark past the radius, and lit along a corridor
/// the Arc is lighting.
pub fn darkness(at: Vec2, hero: Vec2, lit: &[IVec2], t: &MazeTuning) -> f32 {
    if lit.contains(&cell_at(at)) {
        return 0.0;
    }
    let b = &t.blackout;
    let outer = b.radius_tiles * TILE;
    let inner = (b.radius_tiles - b.edge_tiles).max(0.0) * TILE;
    let d = at.distance(hero);
    ((d - inner) / (outer - inner).max(f32::EPSILON)).clamp(0.0, 1.0)
}

/// The corridor the Arc lights, and for how long.
#[derive(Resource, Default, Clone, Debug, PartialEq)]
pub struct ArcLight {
    /// The Arc's shot count when this light began.
    shots: u32,
    pub cells: Vec<IVec2>,
    pub left: f32,
}

impl ArcLight {
    /// Follows the Arc: a new shot lights its tiles, from the Hero's on,
    /// and the tiles either side of them, so the corridor's walls show.
    pub fn follow(&mut self, arc: &Arc, dt: f32, seconds: f32) {
        if arc.shots != self.shots {
            self.shots = arc.shots;
            if let Some(bolt) = &arc.bolt {
                let across = IVec2::new(bolt.way.y, bolt.way.x);
                self.cells = std::iter::once(bolt.from)
                    .chain(bolt.cells.iter().copied())
                    .flat_map(|c| [c - across, c, c + across])
                    .collect();
                self.left = seconds;
                return;
            }
        }
        self.left = (self.left - dt).max(0.0);
        if self.left == 0.0 {
            self.cells.clear();
        }
    }
}

/// A cell of the mask, by its column and row.
#[derive(Component)]
pub struct MaskCell(IVec2);

/// A Node's speck in the dark, by its maze cell.
#[derive(Component)]
pub struct Speck(IVec2);

/// One of a hunter's eyes in the dark: the hunter's place in the [`Pack`],
/// and which eye (0 or 1).
#[derive(Component)]
pub struct Eye(usize, i32);

/// The centre of a mask cell.
fn mask_center(c: IVec2) -> Vec2 {
    Vec2::new(
        ORIGIN.x + (c.x as f32 + 0.5) * CELL,
        ORIGIN.y - (c.y as f32 + 0.5) * CELL,
    )
}

/// Spawns the mask and the specks, hidden, for the Stage.
pub fn spawn(commands: &mut Commands) {
    for y in 0..MASK_ROWS {
        for x in 0..MASK_COLS {
            let c = IVec2::new(x, y);
            let at = mask_center(c);
            commands.spawn((
                MaskCell(c),
                Sprite::from_color(color(BACKDROP), Vec2::splat(CELL)),
                Transform::from_xyz(at.x, at.y, MASK_Z),
                Visibility::Hidden,
                DespawnOnExit(Screen::Playing),
            ));
        }
    }
    for cell in grid::cells() {
        let at = cell_center(cell);
        commands.spawn((
            Speck(cell),
            Sprite::from_color(color(DANGER), Vec2::splat(2.0)),
            Transform::from_xyz(at.x, at.y, SPECK_Z),
            Visibility::Hidden,
            DespawnOnExit(Screen::Playing),
        ));
    }
}

fn shown(on: bool) -> Visibility {
    if on {
        Visibility::Inherited
    } else {
        Visibility::Hidden
    }
}

/// Every hunter in the pack gets a pair of eyes for the dark.
pub(super) fn spawn_eyes(mut commands: Commands, pack: Res<Pack>, eyes: Query<&Eye>) {
    let have = eyes.iter().filter(|e| e.1 == 0).map(|e| e.0).max();
    let from = have.map_or(0, |i| i + 1);
    for i in from..pack.hunters.len() {
        for side in [0, 1] {
            commands.spawn((
                Eye(i, side),
                Sprite::from_color(color(BRIGHT), Vec2::ONE),
                Transform::from_xyz(0.0, 0.0, EYE_Z),
                Visibility::Hidden,
                DespawnOnExit(Screen::Playing),
            ));
        }
    }
}

/// Where a hunter's eye is and how big: 2 px ahead of its centre along the
/// way it faces, 2 px to either side; a flaring Warden's eye is 2 px wide.
fn eye_spot(pack: &Pack, i: usize, side: i32) -> (Vec2, f32) {
    let h = &pack.hunters[i];
    let f = h.facing();
    let ahead = Vec2::new(f.x as f32, -f.y as f32);
    let across = Vec2::new(ahead.y, -ahead.x);
    let spread = if h.kind == HunterKind::Mite { 1.0 } else { 2.0 };
    let at = h.position() + ahead * 2.0 + across * spread * (side as f32 * 2.0 - 1.0);
    let size = if matches!(h.doing, Doing::Flare { .. }) {
        2.0
    } else {
        1.0
    };
    (at.round(), size)
}

/// Draws the dark: the mask, the specks and the eyes, all hidden while the
/// lights are on.
#[allow(clippy::too_many_arguments, clippy::type_complexity)]
pub(super) fn draw_blackout(
    time: Res<Time>,
    tuning: Res<Tuning>,
    station: Res<Station>,
    pack: Res<Pack>,
    arc: Option<Res<Arc>>,
    mut light: ResMut<ArcLight>,
    mut mask: Query<(&MaskCell, &mut Sprite, &mut Visibility), (Without<Speck>, Without<Eye>)>,
    mut specks: Query<(&Speck, &mut Visibility), (Without<MaskCell>, Without<Eye>)>,
    mut eyes: Query<
        (&Eye, &mut Sprite, &mut Transform, &mut Visibility),
        (Without<MaskCell>, Without<Speck>),
    >,
) {
    let t = &tuning.maze;
    if let Some(arc) = arc.as_deref() {
        light.follow(arc, time.delta_secs(), t.arc.blackout_light_seconds);
    }
    let dark = station.dark() && !matches!(station.phase, Phase::Wipe { .. });
    let hero = station.runner.position();
    let lit = &light.cells;
    for (cell, mut sprite, mut vis) in &mut mask {
        let a = if dark {
            darkness(mask_center(cell.0), hero, lit, t)
        } else {
            0.0
        };
        vis.set_if_neq(shown(a > 0.0));
        if a > 0.0 {
            let want = color(BACKDROP).with_alpha(a);
            if sprite.color != want {
                sprite.color = want;
            }
        }
    }
    let maze = station.maze();
    for (speck, mut vis) in &mut specks {
        let on = dark
            && maze.has_node(speck.0)
            && darkness(cell_center(speck.0), hero, lit, t) >= SHOW_IN_DARK;
        vis.set_if_neq(shown(on));
    }
    for (eye, mut sprite, mut transform, mut vis) in &mut eyes {
        let Some(h) = pack
            .hunters
            .get(eye.0)
            .filter(|_| pack.maze_index == station.index)
        else {
            vis.set_if_neq(Visibility::Hidden);
            continue;
        };
        let on = dark
            && h.mode() == HunterMode::Out
            && darkness(h.position(), hero, lit, t) >= SHOW_IN_DARK;
        vis.set_if_neq(shown(on));
        if on {
            let (at, size) = eye_spot(&pack, eye.0, eye.1);
            transform.translation.x = at.x;
            transform.translation.y = at.y;
            sprite.custom_size = Some(Vec2::splat(size));
        }
    }
}

/// The specks are faint: set once, as they spawn.
pub(super) fn tint_specks(tuning: Res<Tuning>, mut specks: Query<&mut Sprite, Added<Speck>>) {
    let faint = color(DANGER).with_alpha(tuning.maze.blackout.node_alpha);
    for mut sprite in &mut specks {
        sprite.color = faint;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_is_lit_round_the_hero_with_a_soft_edge_and_dark_past_it() {
        let t = super::super::tuning::rules();
        let hero = Vec2::ZERO;
        let at = |tiles: f32| darkness(Vec2::new(tiles * TILE, 0.0), hero, &[], &t);
        assert_eq!(at(0.0), 0.0);
        assert_eq!(at(3.9), 0.0, "inside the radius less the edge");
        let edge = at(4.5);
        assert!(edge > 0.0 && edge < 1.0, "the soft edge: {edge}");
        assert_eq!(at(5.0), 1.0);
        assert_eq!(at(9.0), 1.0);
    }

    #[test]
    fn the_arc_lights_its_corridor_for_a_while() {
        let t = MazeTuning::default();
        let far = cell_center(IVec2::new(20, 5));
        let hero = cell_center(IVec2::new(5, 5));
        assert_eq!(darkness(far, hero, &[], &t), 1.0);
        assert_eq!(darkness(far, hero, &[IVec2::new(20, 5)], &t), 0.0);

        let mut light = ArcLight::default();
        let mut arc = Arc::default();
        arc.shots = 1;
        arc.bolt = Some(super::super::arc::Bolt {
            from: IVec2::new(5, 5),
            way: IVec2::X,
            cells: (6..14).map(|x| IVec2::new(x, 5)).collect(),
            left: 0.12,
        });
        light.follow(&arc, 0.016, 0.3);
        assert_eq!(
            light.cells.len(),
            27,
            "the Hero's tile and the bolt's, and their sides"
        );
        assert!(light.cells.contains(&IVec2::new(9, 4)));
        arc.bolt = None;
        light.follow(&arc, 0.2, 0.3);
        assert!(!light.cells.is_empty(), "still lit after the bolt has gone");
        light.follow(&arc, 0.2, 0.3);
        assert!(light.cells.is_empty(), "dark again after 0.3 s");
    }
}
