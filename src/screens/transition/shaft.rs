//! The opening that both 1 → 2 Transitions share (HEADLONG's in [`salt`],
//! GROUND FAULT's in [`sinkhead`]): the Wren eases from where Stage 1-2
//! left it to the cruise spot, the shaft's walls close in, it pitches its
//! nose up and the scene turns 90°, so the Wren climbs the shaft; then it
//! bursts out of the shaft's mouth and the walls fall away. Also the Static
//! bolt that clips the Wren over the plain in both.
//!
//! The shaft keeps its own clock, [`Opening`], started by whichever
//! Transition spawns it; both tick from the same frame time, so they agree.
//!
//! [`salt`]: super::salt
//! [`sinkhead`]: super::sinkhead

use std::f32::consts::{FRAC_PI_2, PI};

use bevy::color::Mix;
use bevy::prelude::*;

use super::{Span, noise};
use crate::cabinets::side_shooter::palette as one;
use crate::display::{HALF_H, HALF_W};
use crate::flow::Screen;
use crate::sprites::Sprites;

pub(super) const GLIDE: Span = Span(0.0, 1.0);
pub(super) const BANK: Span = Span(0.6, 1.8);
pub(super) const TURN: Span = Span(0.8, 2.0);
pub(super) const BURST: Span = Span(2.0, 2.6);
/// The camera tilts from side-on down to overhead.
pub(super) const TILT: Span = Span(2.3, 3.4);
/// STATIC TIDE's lit marquee over "CLEAR!".
pub(super) const CAPTION_1: Span = Span(0.15, 1.6);

// The shaft is gone before the plain lies flat.
const _: () = assert!(BURST.0 >= TURN.1 && TILT.0 < BURST.1);
const _: () = assert!(CAPTION_1.1 <= BURST.0);

/// Where the Wren cruises up the shaft (scene coordinates). After the turn
/// this is (0, −80) on screen.
pub(super) const CRUISE: Vec2 = Vec2::new(-80.0, 0.0);
const BANK_DEGREES: f32 = 40.0;

const WALL_Y: f32 = 92.0;
const WALL_CLOSE_IN: f32 = 48.0;
const WALL_FALL_AWAY: f32 = 170.0;
const WALL_DEPTH: f32 = 140.0;
const BLOCK: Vec2 = Vec2::new(32.0, 36.0);
const BLOCK_COUNT: usize = 16;
const FIELD: f32 = 210.0;
const STREAK_COUNT: u32 = 72;
const SCROLL_SPEED: f32 = 140.0;
/// Draw order.
const SHAFT_Z: f32 = 4.0;

pub(super) const BOLT_LINKS: usize = 10;
/// Where the bolt comes from: the swarm, off the top left.
pub(super) const BOLT_FROM: Vec2 = Vec2::new(-HALF_W - 10.0, HALF_H - 20.0);

pub(super) fn smooth(x: f32) -> f32 {
    x * x * (3.0 - 2.0 * x)
}

pub(super) fn ease_out(x: f32) -> f32 {
    1.0 - (1.0 - x).powi(3)
}

/// The shaft scene's turn at `t`, in radians (0 to 90° anticlockwise).
pub(super) fn turn(t: f32) -> f32 {
    smooth(TURN.at(t)) * FRAC_PI_2
}

/// How far the camera has tilted down onto the plain: 0 side-on, 1
/// overhead. The plain is drawn squashed toward the bottom by this much.
pub(super) fn tilt(t: f32) -> f32 {
    smooth(TILT.at(t))
}

/// The Wren on screen while it climbs the shaft: where and its nose angle.
/// It starts at `from`, where Stage 1-2 left it.
pub(super) fn climb(t: f32, from: Vec2) -> (Vec2, f32) {
    let bank = (PI * BANK.at(t)).sin();
    let scene = from.lerp(CRUISE, smooth(GLIDE.at(t))) + Vec2::new(0.0, 10.0 * bank);
    let turned = Vec2::from_angle(turn(t)).rotate(scene);
    (turned, turn(t) + bank * BANK_DEGREES.to_radians())
}

/// Link `k` of the bolt, from end to end: the bolt runs from the swarm
/// toward `target`, its head `head` (0 to 1) of the way there, kinked at
/// each joint by an amount that changes every `frame`, so it crackles.
pub(super) fn bolt_link(k: usize, head: f32, target: Vec2, frame: u32) -> (Vec2, Vec2) {
    let normal = (target - BOLT_FROM).normalize_or_zero().perp();
    let joint = |j: usize| {
        let line = BOLT_FROM.lerp(target, head * j as f32 / BOLT_LINKS as f32);
        // The ends stay put: from the swarm, to the head.
        let kink = if j == 0 || j == BOLT_LINKS {
            0.0
        } else {
            noise(frame * 16 + j as u32, 51) * 10.0 - 5.0
        };
        line + normal * kink
    };
    (joint(k), joint(k + 1))
}

/// Places a 2 px wide bolt link sprite from `a` to `b`.
pub(super) fn place_link(a: Vec2, b: Vec2, transform: &mut Transform, sprite: &mut Sprite) {
    let middle = (a + b) / 2.0;
    let along = b - a;
    transform.translation.x = middle.x.round();
    transform.translation.y = middle.y.round();
    transform.rotation = Quat::from_rotation_z(along.y.atan2(along.x));
    sprite.custom_size = Some(Vec2::new(along.length() + 1.0, 2.0));
}

/// Wraps `x` into `-half..half`.
pub(super) fn wrap(x: f32, half: f32) -> f32 {
    (x + half).rem_euclid(half * 2.0) - half
}

/// The shaft's clock: seconds into the Transition, and how far the walls
/// have scrolled past.
#[derive(Resource, Default)]
pub(super) struct Opening {
    elapsed: f32,
    scroll: f32,
}

/// The shaft scene root: it turns.
#[derive(Component)]
struct Shaft;

#[derive(Component)]
enum ShaftPart {
    Streak { layer: usize, x: f32 },
    Wall { slot: usize, side: f32, body: bool },
}

/// Spawns the shaft, as the retired flier's Transition drew it, in Cabinet
/// 1's colours, and starts its clock.
pub(super) fn spawn(commands: &mut Commands, sprites: &Sprites) {
    commands.insert_resource(Opening::default());
    commands
        .spawn((
            Shaft,
            Transform::from_xyz(0.0, 0.0, SHAFT_Z),
            Visibility::default(),
            DespawnOnExit(Screen::CabinetTransition),
        ))
        .with_children(|scene| {
            for i in 0..STREAK_COUNT {
                let layer = (noise(i, 1) * 3.0) as usize % 3;
                let x = (noise(i, 2) * 2.0 - 1.0) * FIELD;
                let y = (noise(i, 3) * 2.0 - 1.0) * FIELD;
                // Faded in by `update`, so the first frame matches the Stage's last.
                let mut streak = sprites.frame("stripe", 0, layer);
                streak.color = Color::NONE;
                scene.spawn((
                    ShaftPart::Streak { layer, x },
                    streak,
                    Transform::from_xyz(x, y, 1.0 + layer as f32 * 0.1),
                ));
            }
            for slot in 0..BLOCK_COUNT {
                for side in [1.0, -1.0] {
                    let mut edge = sprites.sprite("shaft_wall", 0);
                    edge.flip_y = side > 0.0;
                    scene.spawn((
                        ShaftPart::Wall {
                            slot,
                            side,
                            body: false,
                        },
                        edge,
                        Transform::from_xyz(0.0, 0.0, 2.1),
                    ));
                    scene.spawn((
                        ShaftPart::Wall {
                            slot,
                            side,
                            body: true,
                        },
                        Sprite::from_color(
                            one::RUST.mix(&one::NIGHT, 0.55),
                            Vec2::new(BLOCK.x, WALL_DEPTH),
                        ),
                        Transform::from_xyz(0.0, 0.0, 2.0),
                    ));
                }
            }
        });
}

/// Turns and scrolls the shaft, until the Wren is out of it.
fn update(
    time: Res<Time>,
    mut clock: ResMut<Opening>,
    mut root: Query<&mut Transform, (With<Shaft>, Without<ShaftPart>)>,
    mut parts: Query<(&mut ShaftPart, &mut Transform, &mut Sprite, &mut Visibility)>,
) {
    let dt = time.delta_secs();
    clock.elapsed += dt;
    clock.scroll += SCROLL_SPEED * dt;
    let t = clock.elapsed;
    for mut transform in &mut root {
        transform.rotation = Quat::from_rotation_z(turn(t));
    }
    let streak_alpha = GLIDE.at(t * 2.0) * (1.0 - BURST.at(t));
    let burst = smooth(BURST.at(t));
    let wall_y = WALL_Y + WALL_CLOSE_IN * (1.0 - ease_out(GLIDE.at(t))) + WALL_FALL_AWAY * burst;
    let period = BLOCK.x * BLOCK_COUNT as f32;
    for (mut part, mut transform, mut sprite, mut visibility) in &mut parts {
        let show = match &mut *part {
            ShaftPart::Streak { layer, x } => {
                *x = wrap(*x - SCROLL_SPEED * [0.5, 1.0, 1.8][*layer] * dt, FIELD);
                transform.translation.x = x.round();
                sprite.color = Color::WHITE.with_alpha(streak_alpha);
                streak_alpha > 0.0
            }
            ShaftPart::Wall { slot, side, body } => {
                let x = wrap(*slot as f32 * BLOCK.x - clock.scroll, period / 2.0);
                let depth = if *body {
                    BLOCK.y + WALL_DEPTH / 2.0
                } else {
                    BLOCK.y / 2.0
                };
                transform.translation.x = x.round();
                transform.translation.y = (*side * (wall_y + depth)).round();
                burst < 1.0
            }
        };
        visibility.set_if_neq(if show {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        });
    }
}

pub(super) struct ShaftPlugin;

impl Plugin for ShaftPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            Update,
            update
                .run_if(in_state(Screen::CabinetTransition))
                .run_if(resource_exists::<Opening>),
        )
        .add_systems(
            OnExit(Screen::CabinetTransition),
            |mut commands: Commands| {
                commands.remove_resource::<Opening>();
            },
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_wren_starts_where_stage_1_2_left_it_and_climbs_the_shaft() {
        let from = Vec2::new(30.0, -50.0);
        assert_eq!(climb(0.0, from), (from, 0.0));
        // Climbing the shaft after the turn, nose up the screen.
        let (at, angle) = climb(BURST.0, from);
        assert!(at.distance(Vec2::new(0.0, -80.0)) < 1e-3, "{at}");
        assert!((angle - FRAC_PI_2).abs() < 1e-3);
    }

    #[test]
    fn the_bolt_is_one_unbroken_line_that_ends_on_its_target() {
        let target = Vec2::new(-20.0, -10.0);
        for k in 1..BOLT_LINKS {
            assert_eq!(
                bolt_link(k - 1, 0.7, target, 3).1,
                bolt_link(k, 0.7, target, 3).0
            );
        }
        assert_eq!(bolt_link(0, 1.0, target, 5).0, BOLT_FROM);
        assert_eq!(bolt_link(BOLT_LINKS - 1, 1.0, target, 5).1, target);
    }

    #[test]
    fn the_tilt_waits_for_the_burst() {
        assert_eq!(tilt(BURST.0 - 0.1), 0.0);
        assert_eq!(tilt(TILT.1), 1.0);
    }
}
