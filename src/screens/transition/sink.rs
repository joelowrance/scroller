//! The side-on Sink that the 2 → 3 Cabinet Transition
//! ([`shortout`](super::shortout)) drops into once the camera has tilted
//! back from overhead: Field 1-1 as play draws it, with the spoil walls
//! standing on its top, squashed flat at the bottom of the screen until the
//! tilt stands it up, then rising by the drop. The Hero slides down the
//! left spoil wall and hops off its foot onto Field 1-1's entry
//! (`docs/cabinets/2-maze.md`, "2 → 3 (rewritten)").
//!
//! The spans of the side-on half, of a 6.5-second sequence:
//!
//! - [`TILT`]: the camera tilts from overhead to side-on; the colours turn
//!   to Cabinet 3's.
//! - [`DROP`]: the view drops down the Sink, the Hero sliding down the
//!   spoil wall.
//! - [`LAND`]: the Hero hops off the foot of the wall onto the shaft floor
//!   where play starts. "UNDERFIELD / CABINET 3 DIG-AND-TRAP TUNNELER"
//!   ([`CAPTION_2`]).

use std::f32::consts::PI;

use bevy::color::Mix;
use bevy::prelude::*;

use super::{Span, noise};
use crate::cabinets::tunneler::field::Field;
use crate::cabinets::tunneler::view::{self as field_view, FieldRoot};
use crate::cabinets::{CABINETS, maze, tunneler};
use crate::flow::Screen;
use crate::sprites::Sprites;
use crate::sprites::palette::{FILL, PALETTES, SHADE};
use crate::tuning::Tuning;

/// Length of the whole sequence, in seconds.
pub(super) const SECONDS: f32 = 6.5;
pub(super) const TILT: Span = Span(2.0, 3.0);
pub(super) const DROP: Span = Span(3.0, 4.8);
pub(super) const LAND: Span = Span(4.3, 4.8);
pub(super) const CAPTION_2: Span = Span(4.8, SECONDS);

// The order the beats rely on, checked when compiling: the view drops once
// it is side-on, the Hero lands as the drop ends, and the last caption
// shows from then to the end.
const _: () = assert!(TILT.1 == DROP.0 && LAND.0 > DROP.0 + 0.5 && LAND.1 == DROP.1);
const _: () = assert!(CAPTION_2.0 >= LAND.1 && CAPTION_2.1 >= SECONDS);

/// The play area's bottom: the overhead view folds into it, the Sink
/// stands up out of it.
pub(super) const BOTTOM: f32 = -120.0;
/// How far the view drops down the Sink: the Field starts this far below
/// where play shows it, wholly off screen.
pub(super) const DROP_BY: f32 = 244.0;
/// The Sink's lip, the top of its spoil walls, in the Field's space.
pub(super) const LIP_Y: f32 = 300.0;
/// The top of Field 1-1 (where the walls stand), and its shaft floor, in
/// its own space.
pub(super) const FIELD_TOP: f32 = 104.0;
pub(super) const FLOOR_Y: f32 = 56.0;
/// The spoil wall the Hero slides down: its face runs from the lip down to
/// its foot at the Field's top. The ground is to its left.
pub(super) const LEFT_LIP_X: f32 = -136.0;
const LEFT_FOOT_X: f32 = -108.0;
/// The Sink's far wall, its face running from its lip down to its foot.
/// The ground is to its right.
const RIGHT_LIP_X: f32 = 150.0;
const RIGHT_FOOT_X: f32 = 138.0;
/// The walls are drawn in strips this tall.
const WALL_STRIP: f32 = 4.0;
const WALL_STRIPS: usize = ((LIP_Y - FIELD_TOP) / WALL_STRIP) as usize;
/// Cabinet 2's ground on top of the lip, and the walls' rim of fire-lit
/// soil.
const BED: f32 = 3.0;
const RIM: f32 = 2.0;
/// The play Hero (`c3_digger`, 12×16), and where it stands on the lip.
pub(super) const DIGGER_H: f32 = 16.0;
/// How far the Hero rides off the face as it slides: its body is to the
/// face's right. It comes onto the lip right at the edge.
const SLIDE_OFF_FACE: f32 = 5.0;
pub(super) const HERO_ON_LIP_X: f32 = LEFT_LIP_X + SLIDE_OFF_FACE;
/// The Hero leans back as it slides, radians, settling into it this fast.
const SLIDE_LEAN: f32 = 0.35;
const LEAN_IN_SECONDS: f32 = 0.15;
/// How high the Hero's hop off the wall's foot onto the floor rises.
const HOP_HEIGHT: f32 = 14.0;
/// Dust off the Hero's slide: a puff every this many seconds.
pub(super) const SLIDE_DUST_EVERY: f32 = 0.12;
pub(super) const DEBRIS_G: f32 = 280.0;

/// Draw order.
const WALL_Z: f32 = 0.6;

fn smooth(x: f32) -> f32 {
    x * x * (3.0 - 2.0 * x)
}

/// How far the camera has tilted to side-on: 0 overhead, 1 side-on.
pub(super) fn tilt(t: f32) -> f32 {
    smooth(TILT.at(t))
}

/// How far the view has dropped down the Sink, px.
pub(super) fn dropped(t: f32) -> f32 {
    DROP_BY * smooth(DROP.at(t))
}

/// The backdrop: Cabinet 2's, turning to Cabinet 3's as the camera tilts.
pub(super) fn backdrop_at(t: f32) -> Color {
    CABINETS[1].backdrop.mix(&CABINETS[2].backdrop, tilt(t))
}

/// Screen y of a height in the Field's space at `t`: the Sink stands up
/// out of the bottom of the screen with the tilt, and rises by the drop.
pub(super) fn side_y(y: f32, t: f32) -> f32 {
    BOTTOM + tilt(t) * (y - DROP_BY + dropped(t) - BOTTOM)
}

/// Screen y of a height overhead as the view folds down into the bottom of
/// the screen, `open` (1 to 0) of it still showing.
pub(super) fn fold_y(y: f32, open: f32) -> f32 {
    BOTTOM + open * (y - BOTTOM)
}

/// Where the left spoil wall's face is at height `y` (Field space).
pub(super) fn left_face(y: f32) -> f32 {
    let k = ((y - FIELD_TOP) / (LIP_Y - FIELD_TOP)).clamp(0.0, 1.0);
    LEFT_FOOT_X + (LEFT_LIP_X - LEFT_FOOT_X) * k
}

fn right_face(y: f32) -> f32 {
    let k = ((y - FIELD_TOP) / (LIP_Y - FIELD_TOP)).clamp(0.0, 1.0);
    RIGHT_FOOT_X + (RIGHT_LIP_X - RIGHT_FOOT_X) * k
}

/// The Hero on screen from the drop on, sliding down the spoil wall and
/// hopping off its foot onto `land` (where play starts it on Field 1-1):
/// where, and how much it leans back.
pub(super) fn down_the_wall(t: f32, land: Vec2) -> (Vec2, f32) {
    let h = LAND.at(t);
    let world = if h > 0.0 {
        // Hopping off the wall's foot onto Field 1-1's entry.
        slide(LAND.0).lerp(land, smooth(h)) + Vec2::Y * HOP_HEIGHT * (PI * h).sin()
    } else {
        slide(t)
    };
    let lean = SLIDE_LEAN * ((t - DROP.0) / LEAN_IN_SECONDS).clamp(0.0, 1.0) * (1.0 - h);
    (world + Vec2::Y * (dropped(t) - DROP_BY), lean)
}

/// The Hero sliding down the spoil wall, in the Field's space: it keeps
/// its height on screen as the view drops with it, until the wall's foot.
pub(super) fn slide(t: f32) -> Vec2 {
    let on_lip = LIP_Y + DIGGER_H / 2.0;
    let foot = FIELD_TOP + DIGGER_H / 2.0;
    let y = (on_lip - dropped(t)).max(foot);
    Vec2::new(left_face(y - DIGGER_H / 2.0) + SLIDE_OFF_FACE, y)
}

/// Spawns the Sink side-on: Field 1-1 as play draws it, with the spoil
/// walls standing on its top and a bed along each lip, squashed flat at the
/// bottom of the screen until the tilt stands it up. Returns its root, a
/// [`Sink`], which [`stand_sink`] places.
pub(super) fn spawn_sink(
    commands: &mut Commands,
    sprites: &Sprites,
    tuning: &Tuning,
    field: &Field,
) -> Entity {
    let floor = field_view::spawn_field(commands, sprites, tuning, field, 0, Vec2::ZERO);
    commands.entity(floor).remove::<FieldRoot>().insert((
        Sink,
        Transform::from_xyz(0.0, BOTTOM, 1.0).with_scale(Vec3::new(1.0, 0.0, 1.0)),
        DespawnOnExit(Screen::CabinetTransition),
    ));
    let colours = PALETTES[tunneler::CABINET];
    let mut block = |x0: f32, x1: f32, y0: f32, y1: f32, color: Color, z: f32| {
        commands.spawn((
            Sprite::from_color(color, Vec2::new((x1 - x0).max(0.0), y1 - y0)),
            Transform::from_xyz((x0 + x1) / 2.0, (y0 + y1) / 2.0, z),
            ChildOf(floor),
        ));
    };
    for row in 0..WALL_STRIPS {
        let y0 = FIELD_TOP + row as f32 * WALL_STRIP;
        let mid = y0 + WALL_STRIP / 2.0;
        let jag = |salt: u32| (noise(row as u32, salt) * 3.0).floor();
        let left = left_face(mid) + jag(71);
        let right = right_face(mid) - jag(72);
        block(
            -170.0,
            left,
            y0,
            y0 + WALL_STRIP,
            colours.color(SHADE),
            WALL_Z,
        );
        block(
            left,
            left + RIM,
            y0,
            y0 + WALL_STRIP,
            colours.color(FILL),
            WALL_Z + 0.01,
        );
        block(
            right,
            170.0,
            y0,
            y0 + WALL_STRIP,
            colours.color(SHADE),
            WALL_Z,
        );
        block(
            right - RIM,
            right,
            y0,
            y0 + WALL_STRIP,
            colours.color(FILL),
            WALL_Z + 0.01,
        );
    }
    // Cabinet 2's ground along the top of each lip.
    let bed = PALETTES[maze::CABINET].color(SHADE);
    block(-170.0, LEFT_LIP_X, LIP_Y, LIP_Y + BED, bed, WALL_Z + 0.02);
    block(RIGHT_LIP_X, 170.0, LIP_Y, LIP_Y + BED, bed, WALL_Z + 0.02);
    floor
}

/// Field 1-1 and the Sink's walls: stands up and rises.
#[derive(Component)]
pub(super) struct Sink;

/// Stands the Sink up out of the bottom of the screen and raises it by the
/// drop.
pub(super) fn stand_sink(t: f32, transform: &mut Transform) {
    transform.translation.y = side_y(0.0, t).round();
    transform.scale.y = tilt(t);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cabinets::tunneler::field::cell_center;
    use crate::display::{HALF_H, HALF_W};

    /// Where play starts the Hero on Field 1-1.
    fn land() -> Vec2 {
        let spec = tunneler::stage(0);
        cell_center(Field::parse(&spec.fields[0]).unwrap().entry)
    }

    #[test]
    fn the_hero_slides_down_the_wall_and_lands_where_play_starts() {
        let land = land();
        // On the lip as the drop starts.
        let (at, _) = down_the_wall(DROP.0, land);
        let lip = Vec2::new(HERO_ON_LIP_X, LIP_Y + DIGGER_H / 2.0 - DROP_BY);
        assert!(at.distance(lip) < 12.0, "{at} vs {lip}");
        // Never inside the wall, never below the floor, always on screen.
        for i in 0..=100 {
            let t = DROP.0 + (SECONDS - DROP.0) * i as f32 / 100.0;
            let (at, _) = down_the_wall(t, land);
            let world = at + Vec2::Y * (DROP_BY - dropped(t));
            let feet = world.y - DIGGER_H / 2.0;
            assert!(feet >= FLOOR_Y - 1e-3, "at {t}: {world}");
            if feet >= FIELD_TOP {
                assert!(world.x > left_face(feet), "at {t}: {world}");
            }
            assert!(at.x.abs() < HALF_W && at.y.abs() < HALF_H, "at {t}: {at}");
        }
        // Standing where play starts it.
        for t in [LAND.1, SECONDS] {
            let (at, lean) = down_the_wall(t, land);
            assert!(at.distance(land) < 1e-3, "{at}");
            assert_eq!(lean, 0.0);
        }
    }

    #[test]
    fn the_sink_stands_up_out_of_the_bottom_then_drops_to_the_field() {
        assert_eq!(side_y(LIP_Y, TILT.0), BOTTOM);
        assert_eq!(side_y(LIP_Y, TILT.1), LIP_Y - DROP_BY);
        assert_eq!(side_y(0.0, SECONDS), 0.0, "where play draws the Field");
        // Before the drop the Field is wholly below the screen.
        const { assert!(FIELD_TOP - DROP_BY < -HALF_H) };
        assert_eq!(backdrop_at(0.0), CABINETS[1].backdrop);
        assert_eq!(backdrop_at(DROP.0), CABINETS[2].backdrop);
    }

    #[test]
    fn the_spoil_walls_lean_back_so_the_hero_can_slide() {
        // Each face runs from its lip out toward the shaft at its foot.
        const { assert!(LEFT_LIP_X < LEFT_FOOT_X && RIGHT_LIP_X > RIGHT_FOOT_X) };
        // Clear of where play starts the Hero and of the wreck.
        assert!(LEFT_FOOT_X < land().x + 16.0);
        const { assert!(RIGHT_FOOT_X >= field_view::WRECK_CENTRE.x + 32.0) };
    }
}
