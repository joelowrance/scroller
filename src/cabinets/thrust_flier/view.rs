//! Drawing the cavern and the fuel gauge.
//!
//! The cavern is drawn under one root, [`CavernView`], placed so that its
//! children's local positions are cavern space; moving the root moves the
//! whole cavern with the camera. Rock uses the `c2_rock` tiles when the
//! sprite exists (one frame per air-neighbour mask: N=1 E=2 S=4 W=8) and
//! plain Clay blocks otherwise; Pads likewise use `c2_pad` / `c2_pad_exit`
//! when they exist.

use bevy::prelude::*;

use super::cavern::{COLS, Cavern, CavernCamera, PAD_TILES, PLAY_CENTER_Y, TILE, Tile};
use super::palette::{CLAY, FOAM, ORCHID, STEEL};
use super::wren::{Pilot, Wren, WrenEngine};
use super::{CABINET, tuning::ThrustFlierTuning};
use crate::display::{HALF_H, HALF_W};
use crate::flow::Screen;
use crate::sprites::{SpriteAnimation, Sprites};
use std::f32::consts::FRAC_PI_2;

#[derive(Component)]
pub struct CavernView;

/// One of a Pad's two lights.
#[derive(Component)]
pub struct PadLight(pub usize);

/// A wind streak drifting through its vent tile.
#[derive(Component)]
pub struct Streak {
    home: Vec2,
    dir: Vec2,
    phase: f32,
    /// The gusting vent it is in, if its vent gusts.
    gust: Option<usize>,
}

#[derive(Component)]
pub struct FuelFill;

/// Width of the fuel gauge's bar at a full base tank, px.
const GAUGE_W: f32 = 40.0;
/// Speed of the wind streaks, px/s.
const STREAK_SPEED: f32 = 24.0;

/// One of a Pad's pieces (its top or a light), for the 2 → 3 Transition,
/// which drops the Exit Pad.
#[derive(Component)]
pub struct PadPiece(pub usize);

pub(super) fn spawn_cavern(commands: &mut Commands, sprites: &Sprites, cavern: &Cavern) {
    let root = spawn_cavern_scene(commands, sprites, cavern, Screen::Playing);
    commands.entity(root).insert(CavernView);
}

/// Draws a cavern under a new root, with no camera: the root's position is
/// the screen position of cavern space's origin (see [`scene_y`]). The
/// Cabinet Transitions draw Stage caverns with it too, so they match play.
/// Everything is despawned on leaving `screen`.
pub fn spawn_cavern_scene(
    commands: &mut Commands,
    sprites: &Sprites,
    cavern: &Cavern,
    screen: Screen,
) -> Entity {
    let rock_tiles = sprites.frame_count("c2_rock") >= 16;
    let mut children: Vec<(Sprite, Transform)> = Vec::new();
    let air = |c: i32, r: i32| !cavern.tile(c, r).solid();
    for r in 0..cavern.rows() as i32 {
        let mut run_start: Option<i32> = None;
        let flush = |start: i32, end: i32, children: &mut Vec<(Sprite, Transform)>| {
            let corner = cavern.corner(start as f32, r as f32);
            let w = (end - start) as f32 * TILE;
            children.push((
                Sprite::from_color(CLAY, Vec2::new(w, TILE)),
                Transform::from_xyz(corner.x + w / 2.0, corner.y - TILE / 2.0, 1.0),
            ));
        };
        for c in 0..=COLS as i32 {
            let rock = c < COLS as i32 && cavern.tile(c, r) == Tile::Rock;
            let mask = if rock {
                (air(c, r - 1) as usize)
                    | (air(c + 1, r) as usize) << 1
                    | (air(c, r + 1) as usize) << 2
                    | (air(c - 1, r) as usize) << 3
            } else {
                0
            };
            // Edge tiles get their own sprite; inner rock joins a run.
            let inner = rock && (mask == 0 || !rock_tiles);
            if inner {
                run_start.get_or_insert(c);
                continue;
            }
            if let Some(start) = run_start.take() {
                flush(start, c, &mut children);
            }
            if rock {
                let corner = cavern.corner(c as f32, r as f32);
                children.push((
                    sprites.frame("c2_rock", CABINET, mask),
                    Transform::from_xyz(corner.x + TILE / 2.0, corner.y - TILE / 2.0, 1.0),
                ));
            }
        }
    }
    let root = commands
        .spawn((
            Transform::default(),
            Visibility::default(),
            DespawnOnExit(screen),
        ))
        .id();
    for child in children {
        commands.spawn((child, ChildOf(root)));
    }

    for (i, pad) in cavern.pads.iter().enumerate() {
        let w = PAD_TILES as f32 * TILE;
        let name = match pad.kind {
            super::cavern::PadKind::Exit => "c2_pad_exit",
            _ => "c2_pad",
        };
        let at = Vec2::new(pad.centre(), pad.top - TILE / 2.0);
        if sprites.frame_count(name) > 0 {
            commands.spawn((
                PadPiece(i),
                sprites.sprite(name, CABINET),
                Transform::from_translation(at.extend(2.0)),
                ChildOf(root),
            ));
        } else {
            commands.spawn((
                PadPiece(i),
                Sprite::from_color(STEEL, Vec2::new(w, TILE)),
                Transform::from_translation(at.extend(2.0)),
                ChildOf(root),
            ));
        }
        for side in [-1.0, 1.0] {
            commands.spawn((
                PadLight(i),
                PadPiece(i),
                Sprite::from_color(ORCHID, Vec2::splat(2.0)),
                Transform::from_xyz(pad.centre() + side * (w / 2.0 - 2.0), pad.top + 1.0, 3.0),
                ChildOf(root),
            ));
        }
    }

    // Every other vent tile carries a streak.
    for r in 0..cavern.rows() as i32 {
        for c in 0..COLS as i32 {
            let (Tile::Wind(wind) | Tile::Calm(wind)) = cavern.tile(c, r) else {
                continue;
            };
            if (c + r) % 2 != 0 {
                continue;
            }
            let dir = wind.dir();
            let corner = cavern.corner(c as f32, r as f32);
            // The streak is drawn upright; a crosswind turns it.
            let turn = if dir.x == 0.0 { 0.0 } else { FRAC_PI_2 };
            let home = corner + Vec2::new(TILE / 2.0, -TILE / 2.0);
            commands.spawn((
                Streak {
                    home,
                    dir,
                    phase: ((c * 7 + r * 3) % 8) as f32,
                    gust: cavern.gusts.iter().position(|g| g.tiles.contains(&(c, r))),
                },
                sprites.sprite("c2_wind", CABINET),
                SpriteAnimation::looping([0, 1], 0.2),
                // In place even where nothing drifts it (a Transition).
                Transform::from_translation(home.extend(0.5))
                    .with_rotation(Quat::from_rotation_z(turn)),
                ChildOf(root),
            ));
        }
    }
    root
}

/// Where a cavern scene's root goes on screen under this camera.
pub fn scene_y(camera: CavernCamera) -> f32 {
    PLAY_CENTER_Y - camera.0
}

/// Keeps the cavern under the camera.
pub(super) fn place_cavern(
    camera: Res<CavernCamera>,
    mut root: Single<&mut Transform, With<CavernView>>,
) {
    root.translation.y = scene_y(*camera);
}

/// Drifts the wind streaks (gone while a gusting vent rests, flickering
/// while it sputters), and blinks the lights of Pads not yet landed on.
pub(super) fn animate(
    time: Res<Time>,
    cavern: Res<Cavern>,
    pilot: Single<&Pilot, With<Wren>>,
    mut streaks: Query<(&Streak, &mut Transform, &mut Visibility), Without<PadLight>>,
    mut lights: Query<(&PadLight, &mut Visibility), Without<Streak>>,
) {
    let now = time.elapsed_secs();
    let flicker = (now * 10.0).fract() < 0.5;
    for (s, mut t, mut vis) in &mut streaks {
        let along = (now * STREAK_SPEED + s.phase) % TILE - TILE / 2.0;
        let at = s.home + s.dir * along;
        t.translation.x = at.x;
        t.translation.y = at.y;
        let shown = s.gust.and_then(|i| cavern.gusts.get(i)).is_none_or(|g| {
            // A sputter shows streaks flickering whichever way it switches.
            if g.sputter { flicker } else { g.blowing }
        });
        vis.set_if_neq(if shown {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        });
    }
    let on = (now * 2.0).fract() < 0.5;
    for (light, mut vis) in &mut lights {
        let steady = pilot.visited.get(light.0).copied().unwrap_or(false);
        vis.set_if_neq(if steady || on {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        });
    }
}

pub(super) fn spawn_gauge(commands: &mut Commands) {
    let x = -HALF_W + 4.0;
    let y = -HALF_H + 4.0;
    commands.spawn((
        Sprite::from_color(STEEL, Vec2::new(GAUGE_W + 2.0, 5.0)),
        Transform::from_xyz(x + GAUGE_W / 2.0, y, 40.0),
        DespawnOnExit(Screen::Playing),
    ));
    commands.spawn((
        FuelFill,
        Sprite::from_color(FOAM, Vec2::new(GAUGE_W, 3.0)),
        Transform::from_xyz(x + GAUGE_W / 2.0, y, 41.0),
        DespawnOnExit(Screen::Playing),
    ));
}

/// The fuel gauge: the bar's length is the fuel, and it flashes when low.
pub(super) fn show_fuel(
    time: Res<Time>,
    tuning: Res<crate::tuning::Tuning>,
    engine: Res<WrenEngine>,
    pilot: Single<&Pilot, With<Wren>>,
    mut fill: Single<(&mut Sprite, &mut Transform, &mut Visibility), With<FuelFill>>,
) {
    let t: &ThrustFlierTuning = &tuning.thrust_flier;
    let fuel = pilot.flight.fuel;
    // The bar is the whole tank, however big F has made it.
    let w = (GAUGE_W * fuel / engine.0.tank.max(1.0)).round().max(0.0);
    let (sprite, transform, vis) = &mut *fill;
    sprite.custom_size = Some(Vec2::new(w.max(0.5), 3.0));
    transform.translation.x = -HALF_W + 5.0 + w / 2.0;
    let low = fuel < engine.0.tank * t.fuel.low;
    let flash = low && (time.elapsed_secs() * 4.0).fract() < 0.5;
    vis.set_if_neq(if flash || w <= 0.0 {
        Visibility::Hidden
    } else {
        Visibility::Inherited
    });
}
