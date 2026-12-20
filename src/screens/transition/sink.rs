//! The side-on Sink that the 2 → 3 Cabinet Transition
//! ([`shortout`](super::shortout)) drops into once the camera has tilted
//! back from overhead: its floor, the Wren burning on its back, and the
//! spoil walls, squashed flat at the bottom of the screen until the tilt
//! stands it up, then rising by the drop. The Hero slides down the left
//! spoil wall and hops off its foot onto the floor; then the camera tilts
//! overhead again and the floor folds down into arena 1-1
//! (`docs/cabinets/3-arena.md`, "2 → 3").
//!
//! The spans of the side-on half, of a 7.3-second sequence:
//!
//! - [`TILT`]: the camera tilts from overhead to side-on; the colours turn
//!   to Cabinet 3's.
//! - [`DROP`]: the view drops down the Sink, the Hero sliding down the
//!   spoil wall.
//! - [`LAND`]: the Hero hops off the foot of the wall onto the floor beside
//!   the Wren.
//! - [`OVERHEAD`]: the camera tilts back to overhead, as 1 → 2 does: the
//!   Sink folds down into the bottom of the screen and arena 1-1 unfolds up
//!   out of it, the Hero on its cage pad. "BREACH LINE / CABINET 3
//!   TWIN-STICK ARENA" ([`CAPTION_2`]).

use std::f32::consts::PI;

use bevy::color::Mix;
use bevy::prelude::*;

use super::{Span, noise};
use crate::cabinets::{CABINETS, arena, maze};
use crate::flow::Screen;
use crate::sprites::palette::{BACKDROP, FILL, PALETTES, SHADE};
use crate::sprites::{SpriteAnimation, Sprites};

/// Length of the whole sequence, in seconds.
pub(super) const SECONDS: f32 = 7.3;
pub(super) const TILT: Span = Span(2.0, 3.0);
pub(super) const DROP: Span = Span(3.0, 4.8);
pub(super) const LAND: Span = Span(4.3, 4.8);
pub(super) const OVERHEAD: Span = Span(5.0, 6.0);
pub(super) const CAPTION_2: Span = Span(6.0, SECONDS);

// The order the beats rely on, checked when compiling: the view drops once
// it is side-on, the Hero lands as the drop ends, the camera tilts overhead
// once it has, and the last caption shows from then to the end.
const _: () = assert!(TILT.1 == DROP.0 && LAND.0 > DROP.0 + 0.5 && LAND.1 == DROP.1);
const _: () = assert!(OVERHEAD.0 >= LAND.1 && CAPTION_2.0 >= OVERHEAD.1 && CAPTION_2.1 >= SECONDS);

/// The play area's bottom: the overhead view folds into it, the Sink
/// stands up out of it.
pub(super) const BOTTOM: f32 = -120.0;
/// How far the view drops down the Sink: the Field starts this far below
/// where play shows it, wholly off screen.
pub(super) const DROP_BY: f32 = 244.0;
/// The Sink's lip, the top of its spoil walls, in the Field's space.
pub(super) const LIP_Y: f32 = 300.0;
/// Where the spoil walls stand (the top of the bank round the floor), and
/// the Sink's floor, in the Sink's space.
pub(super) const FIELD_TOP: f32 = 104.0;
pub(super) const FLOOR_Y: f32 = 56.0;
/// How deep the ground under the floor is drawn.
const GROUND_DEPTH: f32 = 200.0;
/// The Wren on its back on the floor, side-on (`c3_wreck_wren`, 64×26),
/// and its flames.
pub(super) const WRECK_CENTRE: Vec2 = Vec2::new(104.0, 69.0);
const FLAME_OFFSET: Vec2 = Vec2::new(-18.0, 9.0);
pub(super) const WRECK_SPRITE: &str = "c3_wreck_wren";
/// Where the Hero lands on the floor, left of the wreck.
pub(super) const LAND_AT: Vec2 = Vec2::new(-72.0, FLOOR_Y + HERO_H / 2.0);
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
/// The Hero side-on (`c3_hero`, 12×20), and where it stands on the lip.
pub(super) const HERO_H: f32 = 20.0;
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

/// How far the camera has tilted to side-on: 0 overhead, 1 side-on, and
/// back to 0 as it tilts overhead again over arena 1-1.
pub(super) fn tilt(t: f32) -> f32 {
    side_on(t) * (1.0 - overhead(t))
}

/// How far the first tilt, from GROUND FAULT's overhead to side-on, has
/// gone: the maze folds away and the colours turn by it.
pub(super) fn side_on(t: f32) -> f32 {
    smooth(TILT.at(t))
}

/// How far arena 1-1 has unfolded overhead: 0 until the Hero has landed,
/// 1 lying flat where play draws it.
pub(super) fn overhead(t: f32) -> f32 {
    smooth(OVERHEAD.at(t))
}

/// How far the view has dropped down the Sink, px.
pub(super) fn dropped(t: f32) -> f32 {
    DROP_BY * smooth(DROP.at(t))
}

/// The backdrop: Cabinet 2's, turning to Cabinet 3's as the camera tilts.
pub(super) fn backdrop_at(t: f32) -> Color {
    CABINETS[1].backdrop.mix(&CABINETS[2].backdrop, side_on(t))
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
    let on_lip = LIP_Y + HERO_H / 2.0;
    let foot = FIELD_TOP + HERO_H / 2.0;
    let y = (on_lip - dropped(t)).max(foot);
    Vec2::new(left_face(y - HERO_H / 2.0) + SLIDE_OFF_FACE, y)
}

/// Spawns the Sink side-on: its floor with the Wren burning on its back,
/// the bank round the floor and the spoil walls standing on it, and a bed
/// along each lip, squashed flat at the bottom of the screen until the tilt
/// stands it up. Returns its root, a [`Sink`], which [`stand_sink`]
/// places.
pub(super) fn spawn_sink(commands: &mut Commands, sprites: &Sprites) -> Entity {
    let floor = commands
        .spawn((
            Sink,
            Transform::from_xyz(0.0, BOTTOM, 1.0).with_scale(Vec3::new(1.0, 0.0, 1.0)),
            Visibility::default(),
            DespawnOnExit(Screen::CabinetTransition),
        ))
        .id();
    let colours = PALETTES[arena::CABINET];
    commands.spawn((
        sprites.sprite(WRECK_SPRITE, arena::CABINET),
        SpriteAnimation::looping([0, 1], 0.25),
        Transform::from_xyz(WRECK_CENTRE.x, WRECK_CENTRE.y, 0.05),
        ChildOf(floor),
    ));
    let flame = WRECK_CENTRE + FLAME_OFFSET;
    commands.spawn((
        sprites.sprite("c3_flame", arena::CABINET),
        SpriteAnimation::looping([0, 1, 2], 0.1),
        Transform::from_xyz(flame.x, flame.y, 0.5),
        ChildOf(floor),
    ));
    let mut block = |x0: f32, x1: f32, y0: f32, y1: f32, color: Color, z: f32| {
        commands.spawn((
            Sprite::from_color(color, Vec2::new((x1 - x0).max(0.0), y1 - y0)),
            Transform::from_xyz((x0 + x1) / 2.0, (y0 + y1) / 2.0, z),
            ChildOf(floor),
        ));
    };
    // The ground under the floor, its lit top, and the bank either side of
    // the floor that the spoil walls stand on.
    let ground = FLOOR_Y - GROUND_DEPTH;
    block(-170.0, 170.0, ground, FLOOR_Y, colours.color(BACKDROP), 0.0);
    block(
        -170.0,
        170.0,
        FLOOR_Y - 1.0,
        FLOOR_Y,
        colours.color(FILL),
        0.01,
    );
    for (x0, x1) in [(-170.0, LEFT_FOOT_X), (RIGHT_FOOT_X, 170.0)] {
        block(x0, x1, FLOOR_Y, FIELD_TOP, colours.color(SHADE), WALL_Z);
    }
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
/// drop; it folds back down as the camera tilts overhead.
pub(super) fn stand_sink(t: f32, transform: &mut Transform) {
    transform.translation.y = side_y(0.0, t).round();
    transform.scale.y = tilt(t);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::display::{HALF_H, HALF_W};

    fn land() -> Vec2 {
        LAND_AT
    }

    #[test]
    fn the_hero_slides_down_the_wall_and_lands_where_play_starts() {
        let land = land();
        // On the lip as the drop starts.
        let (at, _) = down_the_wall(DROP.0, land);
        let lip = Vec2::new(HERO_ON_LIP_X, LIP_Y + HERO_H / 2.0 - DROP_BY);
        assert!(at.distance(lip) < 12.0, "{at} vs {lip}");
        // Never inside the wall, never below the floor, always on screen.
        for i in 0..=100 {
            let t = DROP.0 + (LAND.1 - DROP.0) * i as f32 / 100.0;
            let (at, _) = down_the_wall(t, land);
            let world = at + Vec2::Y * (DROP_BY - dropped(t));
            let feet = world.y - HERO_H / 2.0;
            assert!(feet >= FLOOR_Y - 1e-3, "at {t}: {world}");
            if feet >= FIELD_TOP {
                assert!(world.x > left_face(feet), "at {t}: {world}");
            }
            assert!(at.x.abs() < HALF_W && at.y.abs() < HALF_H, "at {t}: {at}");
        }
        // Standing on the floor.
        for t in [LAND.1, OVERHEAD.0] {
            let (at, lean) = down_the_wall(t, land);
            assert!(at.distance(land) < 1e-3, "{at}");
            assert_eq!(lean, 0.0);
        }
    }

    #[test]
    fn the_sink_stands_up_out_of_the_bottom_then_drops_to_the_field() {
        assert_eq!(side_y(LIP_Y, TILT.0), BOTTOM);
        assert_eq!(side_y(LIP_Y, TILT.1), LIP_Y - DROP_BY);
        assert_eq!(side_y(0.0, LAND.1), 0.0, "risen all the way");
        // Folded away again overhead.
        assert_eq!(tilt(OVERHEAD.1), 0.0);
        assert_eq!(overhead(OVERHEAD.1), 1.0);
        // Before the drop the Field is wholly below the screen.
        const { assert!(FIELD_TOP - DROP_BY < -HALF_H) };
        assert_eq!(backdrop_at(0.0), CABINETS[1].backdrop);
        assert_eq!(backdrop_at(DROP.0), CABINETS[2].backdrop);
    }

    #[test]
    fn the_spoil_walls_lean_back_so_the_hero_can_slide() {
        // Each face runs from its lip out toward the shaft at its foot.
        const { assert!(LEFT_LIP_X < LEFT_FOOT_X && RIGHT_LIP_X > RIGHT_FOOT_X) };
        // Clear of where the Hero lands and of the wreck.
        assert!(LEFT_FOOT_X < land().x);
        const { assert!(RIGHT_FOOT_X >= WRECK_CENTRE.x + 32.0) };
        // The Hero lands clear of the wreck.
        const { assert!(LAND_AT.x + 6.0 < WRECK_CENTRE.x - 32.0) };
    }
}
