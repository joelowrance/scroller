//! Drawing the road, in flat palette colours until the art lands (#206,
//! slice F1): Plum asphalt, Clay sand, Steel rails and median, Foam lane
//! dashes, Ember cones, and the Relays and the finish gantry across it.
//!
//! The road is drawn as thin strips across the screen, each set every
//! frame from the road's shape at its distance.

use bevy::prelude::*;

use super::kestrel::Kestrel;
use super::road::{Edge, Road};
use super::{CABINET, RoadCamera, RoadPos};
use crate::flow::Screen;
use crate::kit::StageRestarted;
use crate::sprites::palette::{ACCENT, BACKDROP, BRIGHT, EXTRA, FILL, PALETTES, SHADE, WARM};
use crate::tuning::Tuning;

/// Height of one strip of road on screen.
const STRIP: f32 = 4.0;
/// The play area's bottom and top (under the HUD).
const BOTTOM: f32 = -120.0;
const TOP: f32 = 108.0;
const STRIPS: usize = ((TOP - BOTTOM) / STRIP) as usize;
const RAIL_WIDTH: f32 = 2.0;
const DASH_SPACING: f32 = 32.0;
const DASH_LENGTH: f32 = 12.0;
const DASHES: usize = 96;
const CONE_SIZE: f32 = 4.0;

/// The pieces of one strip, left to right.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Piece {
    SandLeft,
    AsphaltLeft,
    Median,
    AsphaltRight,
    SandRight,
    RailLeft,
    RailRight,
}

const PIECES: [Piece; 7] = [
    Piece::SandLeft,
    Piece::AsphaltLeft,
    Piece::Median,
    Piece::AsphaltRight,
    Piece::SandRight,
    Piece::RailLeft,
    Piece::RailRight,
];

#[derive(Component, Clone, Copy, Debug)]
pub(super) struct Strip {
    row: usize,
    piece: Piece,
}

#[derive(Component, Clone, Copy, Debug)]
pub(super) struct Dash;

/// A roadworks cone; a knocked one is gone until the next lost life.
#[derive(Component, Clone, Copy, Debug, Default)]
pub struct Cone {
    pub knocked: bool,
}

/// A Relay gantry.
#[derive(Component, Clone, Copy, Debug)]
pub struct RelayGantry;

/// The finish gantry.
#[derive(Component, Clone, Copy, Debug)]
pub struct FinishGantry;

fn colour(role: u8) -> Color {
    PALETTES[CABINET].color(role)
}

pub(super) fn spawn_road(commands: &mut Commands, road: &Road) {
    commands.spawn((
        Sprite::from_color(colour(BACKDROP), Vec2::new(320.0, TOP - BOTTOM)),
        Transform::from_xyz(0.0, (TOP + BOTTOM) / 2.0, -1.0),
        DespawnOnExit(Screen::Playing),
    ));
    for row in 0..STRIPS {
        for piece in PIECES {
            let (role, z) = match piece {
                Piece::SandLeft | Piece::SandRight => (EXTRA, 0.0),
                Piece::AsphaltLeft | Piece::AsphaltRight => (SHADE, 0.1),
                Piece::Median | Piece::RailLeft | Piece::RailRight => (FILL, 0.2),
            };
            commands.spawn((
                Strip { row, piece },
                Sprite::from_color(colour(role), Vec2::ONE),
                Transform::from_xyz(0.0, BOTTOM + (row as f32 + 0.5) * STRIP, z),
                Visibility::Hidden,
                DespawnOnExit(Screen::Playing),
            ));
        }
    }
    for _ in 0..DASHES {
        commands.spawn((
            Dash,
            Sprite::from_color(colour(BRIGHT), Vec2::new(1.0, DASH_LENGTH)),
            Transform::from_xyz(0.0, 0.0, 0.3),
            Visibility::Hidden,
            DespawnOnExit(Screen::Playing),
        ));
    }
    for cone in road.cones() {
        commands.spawn((
            Cone::default(),
            RoadPos {
                distance: cone.distance,
                x: cone.x,
            },
            Sprite::from_color(colour(WARM), Vec2::splat(CONE_SIZE)),
            Transform::from_xyz(cone.x, 0.0, 2.0),
            DespawnOnExit(Screen::Playing),
        ));
    }
    let gantry = |distance: f32, role: u8, thickness: f32| {
        let p = road.profile(distance);
        let width = p.rails.1 - p.rails.0;
        (
            RoadPos {
                distance,
                x: (p.rails.0 + p.rails.1) / 2.0,
            },
            Sprite::from_color(colour(role), Vec2::new(width, thickness)),
            Transform::from_xyz(0.0, 0.0, 3.0),
            DespawnOnExit(Screen::Playing),
        )
    };
    for &relay in &road.relays {
        commands.spawn((
            RelayGantry,
            gantry(relay, FILL, 3.0),
            children![(
                Sprite::from_color(colour(ACCENT), Vec2::splat(3.0)),
                Transform::from_xyz(0.0, 0.0, 0.1),
            )],
        ));
    }
    commands.spawn((FinishGantry, gantry(road.finish, BRIGHT, 4.0)));
}

/// Puts everything with a [`RoadPos`] where the camera shows it.
pub(super) fn place_on_road(
    camera: Res<RoadCamera>,
    mut placed: Query<(&RoadPos, &mut Transform), Without<Kestrel>>,
) {
    for (pos, mut transform) in &mut placed {
        transform.translation.x = pos.x;
        transform.translation.y = camera.screen_y_of(pos.distance).round();
    }
}

/// Sets every strip and lane dash from the road's shape under the camera.
pub(super) fn draw_road(
    road: Res<Road>,
    camera: Res<RoadCamera>,
    mut strips: Query<(&Strip, &mut Sprite, &mut Transform, &mut Visibility), Without<Dash>>,
    mut dashes: Query<(&mut Transform, &mut Visibility), (With<Dash>, Without<Strip>)>,
) {
    let distance_at = |y: f32| camera.distance + (y - camera.screen_y);
    let profiles: Vec<_> = (0..STRIPS)
        .map(|row| road.profile(distance_at(BOTTOM + (row as f32 + 0.5) * STRIP)))
        .collect();
    for (strip, mut sprite, mut transform, mut visibility) in &mut strips {
        let p = &profiles[strip.row];
        let (a, b) = p.asphalt;
        let mid = (a + b) / 2.0;
        let median = p.median.unwrap_or((mid, mid));
        let span = match strip.piece {
            Piece::SandLeft => (p.rails.0, a),
            Piece::AsphaltLeft => (a, median.0),
            Piece::Median => median,
            Piece::AsphaltRight => (median.1, b),
            Piece::SandRight => (b, p.rails.1),
            Piece::RailLeft if p.edges.0 != Edge::Open => (p.rails.0 - RAIL_WIDTH, p.rails.0),
            Piece::RailRight if p.edges.1 != Edge::Open => (p.rails.1, p.rails.1 + RAIL_WIDTH),
            Piece::RailLeft | Piece::RailRight => (0.0, 0.0),
        };
        let width = span.1 - span.0;
        if width < 0.5 {
            *visibility = Visibility::Hidden;
            continue;
        }
        *visibility = Visibility::Inherited;
        sprite.custom_size = Some(Vec2::new(width.round(), STRIP));
        transform.translation.x = ((span.0 + span.1) / 2.0).round();
    }

    // Lane dashes: one every DASH_SPACING of road, on every line between
    // two lanes of a carriageway.
    let lane = road.lane_width();
    let mut slots = dashes.iter_mut();
    let first = (distance_at(BOTTOM) / DASH_SPACING).floor() as i32;
    let last = (distance_at(TOP) / DASH_SPACING).ceil() as i32;
    'rows: for k in first..=last {
        let d = k as f32 * DASH_SPACING;
        let y = camera.screen_y_of(d);
        // Keep clear of the HUD strip above the play area.
        if y + DASH_LENGTH / 2.0 > TOP {
            continue;
        }
        for (a, b) in road.profile(d).carriageways() {
            let count = ((b - a) / lane).round().max(1.0) as usize;
            for line in 1..count {
                let Some((mut transform, mut visibility)) = slots.next() else {
                    break 'rows;
                };
                transform.translation.x = (a + (b - a) * line as f32 / count as f32).round();
                transform.translation.y = y.round();
                *visibility = Visibility::Inherited;
            }
        }
    }
    for (_, mut visibility) in slots {
        *visibility = Visibility::Hidden;
    }
}

/// Driving into a cone knocks it away and costs some speed.
pub(super) fn knock_cones(
    tuning: Res<Tuning>,
    mut kestrel: Single<&mut Kestrel>,
    mut cones: Query<(&mut Cone, &RoadPos, &mut Visibility)>,
) {
    let t = &tuning.driver;
    let car = &mut kestrel.0;
    let (hw, hh) = super::drive::Car::half_size(t);
    let r = CONE_SIZE / 2.0;
    for (mut cone, pos, mut visibility) in &mut cones {
        if cone.knocked
            || (pos.x - car.x).abs() > hw + r
            || (pos.distance - car.distance).abs() > hh + r
        {
            continue;
        }
        cone.knocked = true;
        *visibility = Visibility::Hidden;
        car.speed = (car.speed - t.contact.cone_slowdown).max(0.0);
    }
}

/// A lost life puts every cone back.
pub(super) fn reset_after_restart(
    mut restarted: MessageReader<StageRestarted>,
    mut cones: Query<(&mut Cone, &mut Visibility)>,
) {
    if restarted.read().count() == 0 {
        return;
    }
    for (mut cone, mut visibility) in &mut cones {
        cone.knocked = false;
        *visibility = Visibility::Inherited;
    }
}
