//! The 1 → 2 Cabinet Transition: the Wren banks upward and the view turns
//! 90° to look up the shaft at the foot of the Flue; the Flue fades in
//! around it and the Wren settles on Stage 1's Launch Pad
//! (`docs/cabinets/2-thrust-flier.md`, "Premise"). 5.5 seconds; the spans
//! are the constants below:
//!
//! - [`GLIDE`]: the Wren eases from where Stage 1-2 left it to the cruise
//!   spot, the shaft's walls close in from above and below, and speed streaks
//!   fade in. STATIC TIDE's lit marquee over "CLEAR!" ([`CAPTION_1`]).
//! - [`BANK`]: the Wren pitches its nose up and settles again.
//! - [`TURN`]: the scene turns 90°. Ceiling and floor become the shaft's side
//!   walls, and the scroll runs downward.
//! - [`RECOLOUR`]: the walls take Cabinet 2's colours, and the Wren becomes
//!   Cabinet 2's, nose up.
//! - [`ARRIVE`]: the streaks fade ([`STREAKS_OUT`]) and the shaft gives way
//!   to Stage 1's cavern around its Launch Pad, drawn as play will show it,
//!   while the backdrop turns to Dusk.
//! - [`SETTLE`]: the Wren brakes, flame lit, and settles on the Launch Pad:
//!   where play starts, so the Stage Card hands over without a jump.
//! - [`CAPTION_2`]: "UPDRAFT / CABINET 2  THRUST FLIER".
//!
//! Then Cabinet 2's Stage Card. A music sting, [`Song::BankUp`], runs under it.
//!
//! The turn rotates a scene root, not the camera, so the captions stay
//! upright and nothing has to be put back afterwards.

use std::f32::consts::{FRAC_PI_2, PI};

use bevy::color::Mix;
use bevy::prelude::*;

use super::{CLEARED, Span, into_cabinet_2, marquee, noise, subtitle};
use crate::audio::{Song, TransitionMusic};
use crate::cabinets::CABINETS;
use crate::cabinets::side_shooter::WrenLastSeen;
use crate::cabinets::side_shooter::hero::wren_visual;
use crate::cabinets::side_shooter::palette as one;
use crate::cabinets::thrust_flier::{self, palette as two, view};
use crate::display::{Backdrop, HALF_H, HALF_W};
use crate::flow::{CardReason, Screen};
use crate::font::{CELL_H, CELL_W, PixelText, text_at};
use crate::presentation::marquee::MarqueeLights;
use crate::sprites::{SpriteAnimation, Sprites};
use crate::tuning::Tuning;

/// Length of the whole sequence, in seconds.
pub(super) const SECONDS: f32 = 5.5;
pub(super) const GLIDE: Span = Span(0.0, 1.0);
pub(super) const BANK: Span = Span(0.7, 2.2);
pub(super) const TURN: Span = Span(1.0, 2.6);
pub(super) const RECOLOUR: Span = Span(2.2, 3.2);
pub(super) const STREAKS_OUT: Span = Span(2.6, 3.4);
pub(super) const ARRIVE: Span = Span(2.8, 3.8);
pub(super) const SETTLE: Span = Span(3.0, 4.6);
// Gone before the turning walls reach the caption, so its plate never
// cuts into them.
pub(super) const CAPTION_1: Span = Span(0.15, 1.6);
pub(super) const CAPTION_2: Span = Span(3.8, SECONDS);

// The order the beats rely on, checked when compiling: the cavern comes
// only after the turn, the Wren is Cabinet 2's before it settles, and the
// captions never share the screen with the streaks or each other.
const _: () = assert!(ARRIVE.0 >= TURN.1 && SETTLE.0 >= TURN.1);
const _: () = assert!(SETTLE.1 < SECONDS);
const _: () = assert!(CAPTION_2.0 >= STREAKS_OUT.1 && CAPTION_1.1 <= CAPTION_2.0);
const _: () = assert!(CAPTION_2.1 >= SECONDS);

/// Where the Wren cruises (scene coordinates). After the turn this is
/// (0, −80) on screen.
const CRUISE: Vec2 = Vec2::new(-80.0, 0.0);
/// The shaft's inner edges, above and below the Wren before the turn.
const WALL_Y: f32 = 92.0;
/// How far the walls start further out before closing in.
const WALL_CLOSE_IN: f32 = 48.0;
/// How far the walls draw back as the cavern takes over.
const WALL_FALL_AWAY: f32 = 60.0;
/// Thick enough to cover the screen corners while the scene turns.
const WALL_DEPTH: f32 = 140.0;
/// Size of one `shaft_wall` sprite.
const BLOCK: Vec2 = Vec2::new(32.0, 12.0);
const BLOCK_COUNT: usize = 16;
/// Streaks fill a square this far out from the centre, which covers the
/// screen at every angle of the turn.
const FIELD: f32 = 210.0;
const STREAK_COUNT: u32 = 72;
const SCROLL_SPEED: f32 = 140.0;
const BANK_DEGREES: f32 = 40.0;
/// Draw order: the cavern, then the cover that fades it in, then the
/// turning scene.
const COVER_Z: f32 = 3.5;
const SCENE_Z: f32 = 4.0;

fn smooth(x: f32) -> f32 {
    x * x * (3.0 - 2.0 * x)
}

fn ease_out(x: f32) -> f32 {
    1.0 - (1.0 - x).powi(3)
}

/// The scene's turn at `t`, in radians (0 to 90° anticlockwise).
pub(super) fn turn(t: f32) -> f32 {
    smooth(TURN.at(t)) * FRAC_PI_2
}

/// How far the Flue has taken over from the shaft: 0 to 1.
fn arrived(t: f32) -> f32 {
    smooth(ARRIVE.at(t))
}

/// The backdrop: Cabinet 1's, then Cabinet 2's as the Flue fades in.
pub(super) fn backdrop_at(t: f32) -> Color {
    CABINETS[0].backdrop.mix(&CABINETS[1].backdrop, arrived(t))
}

/// The shaft wall's plain body behind its sprite edge, in each Cabinet's
/// colours: a darker Rust, then Plum.
fn wall_body_color(t: f32) -> Color {
    let rust = one::RUST.mix(&one::NIGHT, 0.35);
    rust.mix(&two::PLUM, smooth(RECOLOUR.at(t)))
}

/// Scene coordinates of a screen point once the scene has turned.
fn turned_scene(screen: Vec2) -> Vec2 {
    Vec2::new(screen.y, -screen.x)
}

/// The Wren's position (scene coordinates) and nose angle. It starts and
/// stops gently, so a Wren sitting still at the end of the Stage doesn't
/// jump, and it ends at `land`, on screen.
pub(super) fn wren_pose(t: f32, from: Vec2, land: Vec2) -> (Vec2, f32) {
    let glide = from.lerp(CRUISE, smooth(GLIDE.at(t)));
    let bank = (PI * BANK.at(t)).sin();
    let at = glide + Vec2::new(0.0, 10.0 * bank);
    let settle = SETTLE.at(t);
    // Fast at first, then braking onto the Pad.
    let at = at.lerp(
        turned_scene(land),
        (ease_out(settle) + smooth(settle)) / 2.0,
    );
    (at, bank * BANK_DEGREES.to_radians())
}

/// Where play shows the Wren on Stage 1's Launch Pad, and the camera then.
fn launch(tuning: &Tuning) -> (Vec2, thrust_flier::cavern::CavernCamera) {
    let cavern = thrust_flier::stage_cavern(0);
    let (camera, at) = thrust_flier::launch_view(&cavern, &tuning.thrust_flier);
    (camera.to_screen(at), camera)
}

/// Wraps `x` into `-half..half`.
fn wrap(x: f32, half: f32) -> f32 {
    (x + half).rem_euclid(half * 2.0) - half
}

#[derive(Resource)]
struct BankUp {
    elapsed: f32,
    scroll: f32,
    from: Vec2,
    /// Where the Wren ends, on screen: on the Launch Pad.
    land: Vec2,
    recoloured: bool,
}

/// The scene root: everything in the shaft is its child, and it turns.
#[derive(Component)]
struct Shaft;

/// Stage 1's cavern, drawn as play will show it, and the backdrop-coloured
/// cover over it that fades it in.
#[derive(Component)]
struct Cover;

#[derive(Clone, Copy, PartialEq)]
enum WallPiece {
    /// The `shaft_wall` sprite in Cabinet `n`'s palette.
    Edge(usize),
    /// The plain body behind it.
    Body,
}

#[derive(Component)]
enum Part {
    Streak {
        layer: usize,
        x: f32,
    },
    Wall {
        slot: usize,
        side: f32,
        piece: WallPiece,
    },
    Wren,
    /// Cabinet 2's flame under the Wren, lit while it brakes.
    Flame,
}

/// Text shown during a span, with the backdrop-coloured plate behind it.
#[derive(Component)]
struct Caption(Span);

#[allow(clippy::too_many_arguments)]
fn spawn(
    mut commands: Commands,
    sprites: Res<Sprites>,
    tuning: Res<Tuning>,
    last_seen: Res<WrenLastSeen>,
    mut backdrop: ResMut<Backdrop>,
    mut music: ResMut<TransitionMusic>,
    mut images: ResMut<Assets<Image>>,
    mut layouts: ResMut<Assets<TextureAtlasLayout>>,
) {
    backdrop.0 = backdrop_at(0.0);
    music.0 = Some(Song::BankUp);
    let from = last_seen
        .0
        .clamp(Vec2::new(-HALF_W, -HALF_H), Vec2::new(HALF_W, HALF_H));
    let (land, camera) = launch(&tuning);
    commands.insert_resource(BankUp {
        elapsed: 0.0,
        scroll: 0.0,
        from,
        land,
        recoloured: false,
    });
    // Faded in by `update`, so the first frame matches the Stage's last.
    let hidden = |mut sprite: Sprite| {
        sprite.color = Color::NONE;
        sprite
    };

    // The Flue under its cover, waiting for the shaft to give way.
    let cavern = thrust_flier::stage_cavern(0);
    let root = view::spawn_cavern_scene(
        &mut commands,
        &sprites,
        &mut images,
        &cavern,
        Screen::CabinetTransition,
    );
    commands
        .entity(root)
        .insert(Transform::from_xyz(0.0, view::scene_y(camera), 0.0));
    commands.spawn((
        Cover,
        Sprite::from_color(backdrop_at(0.0), Vec2::new(2.0 * HALF_W, 2.0 * HALF_H)),
        Transform::from_xyz(0.0, 0.0, COVER_Z),
        DespawnOnExit(Screen::CabinetTransition),
    ));

    commands
        .spawn((
            Shaft,
            Transform::from_xyz(0.0, 0.0, SCENE_Z),
            Visibility::default(),
            DespawnOnExit(Screen::CabinetTransition),
        ))
        .with_children(|scene| {
            for i in 0..STREAK_COUNT {
                let layer = (noise(i, 1) * 3.0) as usize % 3;
                let x = (noise(i, 2) * 2.0 - 1.0) * FIELD;
                let y = (noise(i, 3) * 2.0 - 1.0) * FIELD;
                scene.spawn((
                    Part::Streak { layer, x },
                    hidden(sprites.frame("stripe", 0, layer)),
                    Transform::from_xyz(x, y, 1.0 + layer as f32 * 0.1),
                ));
            }
            for slot in 0..BLOCK_COUNT {
                for side in [1.0, -1.0] {
                    for cabinet in [0, 1] {
                        let mut edge = sprites.sprite("shaft_wall", cabinet);
                        // The sprite is drawn as the floor; flip it for the
                        // ceiling.
                        edge.flip_y = side > 0.0;
                        scene.spawn((
                            Part::Wall {
                                slot,
                                side,
                                piece: WallPiece::Edge(cabinet),
                            },
                            edge,
                            Transform::from_xyz(0.0, 0.0, 2.1 + cabinet as f32 * 0.01),
                        ));
                    }
                    scene.spawn((
                        Part::Wall {
                            slot,
                            side,
                            piece: WallPiece::Body,
                        },
                        Sprite::from_color(wall_body_color(0.0), Vec2::new(BLOCK.x, WALL_DEPTH)),
                        Transform::from_xyz(0.0, 0.0, 2.0),
                    ));
                }
            }
            scene.spawn((
                Part::Flame,
                hidden(sprites.sprite("c2_wren_flame", thrust_flier::CABINET)),
                SpriteAnimation::looping(
                    thrust_flier::wren::flame_frames(0, false),
                    thrust_flier::wren::FLICKER_SECONDS,
                ),
                Transform::from_translation(from.extend(4.9)),
            ));
            scene.spawn((
                Part::Wren,
                wren_visual(&sprites),
                Transform::from_translation(from.extend(5.0)),
            ));
        });

    let mut caption = |text: &str, color: Color, y: f32, scale: u32, span: Span| {
        // A plate one pixel bigger than the text all round, in the backdrop
        // colour, so nothing behind can cut through the letters.
        let size = Vec2::new(
            (text.chars().count() as u32 * CELL_W * scale) as f32 + 2.0,
            (CELL_H * scale) as f32 + 2.0,
        );
        commands.spawn((
            text_at(PixelText::new(text, color), 0.0, y, scale),
            Visibility::Hidden,
            Caption(span),
            DespawnOnExit(Screen::CabinetTransition),
        ));
        // Not a child: the font rebuilds a text's children when it changes.
        commands.spawn((
            Sprite::from_color(backdrop_at(span.0), size),
            Transform::from_xyz(0.0, y.round(), 9.5),
            Visibility::Hidden,
            Caption(span),
            DespawnOnExit(Screen::CabinetTransition),
        ));
    };
    caption(CLEARED, one::SPARK, 10.0, 2, CAPTION_1);
    caption(&subtitle(1), two::ORCHID, 24.0, 1, CAPTION_2);
    commands.spawn((
        marquee(1, 0.0, 52.0, &mut images, &mut layouts),
        Caption(CAPTION_2),
    ));
    // The machine just cleared signs off, already lit.
    commands
        .spawn((
            marquee(0, 0.0, 40.0, &mut images, &mut layouts),
            Caption(CAPTION_1),
        ))
        .insert(MarqueeLights::already_on());
}

#[allow(clippy::too_many_arguments, clippy::type_complexity)]
fn update(
    mut commands: Commands,
    time: Res<Time>,
    sprites: Res<Sprites>,
    mut state: ResMut<BankUp>,
    mut backdrop: ResMut<Backdrop>,
    mut shaft: Query<&mut Transform, (With<Shaft>, Without<Part>)>,
    mut cover: Query<&mut Sprite, (With<Cover>, Without<Part>)>,
    mut parts: Query<(&mut Part, &mut Transform, &mut Sprite)>,
    mut captions: Query<(&Caption, &mut Visibility)>,
    mut next: ResMut<NextState<Screen>>,
) {
    let dt = time.delta_secs();
    state.elapsed += dt;
    let t = state.elapsed;
    // The shaft's scroll slows to a stop as the Wren settles.
    state.scroll += SCROLL_SPEED * (1.0 - SETTLE.at(t)) * dt;
    backdrop.0 = backdrop_at(t);
    let angle = turn(t);
    let arrived = arrived(t);
    for mut transform in &mut shaft {
        transform.rotation = Quat::from_rotation_z(angle);
    }
    for mut sprite in &mut cover {
        sprite.color = backdrop_at(t).with_alpha(1.0 - arrived);
    }

    let shaft_alpha = 1.0 - arrived;
    let streak_alpha = GLIDE.at(t * 2.0) * (1.0 - STREAKS_OUT.at(t));
    let recolour = smooth(RECOLOUR.at(t));
    let wall_y =
        WALL_Y + WALL_CLOSE_IN * (1.0 - ease_out(GLIDE.at(t))) + WALL_FALL_AWAY * arrived * arrived;
    let period = BLOCK.x * BLOCK_COUNT as f32;
    let (wren_at, nose) = wren_pose(t, state.from, state.land);
    let swap_wren = !state.recoloured && recolour >= 0.5;
    state.recoloured |= swap_wren;
    // Cabinet 2's Wren is drawn nose up on screen: turn it back against
    // the scene's quarter turn.
    let wren_turn = if state.recoloured { -FRAC_PI_2 } else { 0.0 };

    for (mut part, mut transform, mut sprite) in &mut parts {
        match &mut *part {
            Part::Streak { layer, x } => {
                *x = wrap(*x - SCROLL_SPEED * [0.5, 1.0, 1.8][*layer] * dt, FIELD);
                transform.translation.x = x.round();
                sprite.color = Color::WHITE.with_alpha(streak_alpha);
            }
            Part::Wall { slot, side, piece } => {
                let x = wrap(*slot as f32 * BLOCK.x - state.scroll, period / 2.0);
                transform.translation.x = x.round();
                let (depth, color) = match piece {
                    WallPiece::Body => (BLOCK.y + WALL_DEPTH / 2.0, wall_body_color(t)),
                    WallPiece::Edge(0) => (BLOCK.y / 2.0, Color::WHITE.with_alpha(1.0 - recolour)),
                    WallPiece::Edge(_) => (BLOCK.y / 2.0, Color::WHITE.with_alpha(recolour)),
                };
                transform.translation.y = (*side * (wall_y + depth)).round();
                sprite.color = color.with_alpha(color.alpha() * shaft_alpha);
            }
            Part::Wren => {
                transform.translation.x = wren_at.x.round();
                transform.translation.y = wren_at.y.round();
                transform.rotation = Quat::from_rotation_z(nose + wren_turn);
                if swap_wren {
                    *sprite = sprites.frame("c2_wren_heading", thrust_flier::CABINET, 0);
                }
            }
            Part::Flame => {
                transform.translation.x = wren_at.x.round();
                transform.translation.y = wren_at.y.round();
                transform.rotation = Quat::from_rotation_z(wren_turn);
                // Braking: lit through the settle, out once down.
                let lit = state.recoloured && SETTLE.contains(t) && SETTLE.at(t) < 0.9;
                sprite.color = Color::WHITE.with_alpha(f32::from(lit));
            }
        }
    }
    for (caption, mut visibility) in &mut captions {
        visibility.set_if_neq(if caption.0.contains(t) {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        });
    }
    if t >= SECONDS {
        commands.insert_resource(CardReason::AfterTransition);
        next.set(Screen::StageCard);
    }
}

pub(super) struct BankUpPlugin;

impl Plugin for BankUpPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            OnEnter(Screen::CabinetTransition),
            spawn.run_if(into_cabinet_2),
        )
        .add_systems(
            Update,
            update
                .run_if(in_state(Screen::CabinetTransition))
                .run_if(resource_exists::<BankUp>),
        )
        .add_systems(
            OnExit(Screen::CabinetTransition),
            |mut commands: Commands| {
                commands.remove_resource::<BankUp>();
            },
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn on_screen(t: f32, from: Vec2, land: Vec2) -> Vec2 {
        let (at, _) = wren_pose(t, from, land);
        Vec2::from_angle(turn(t)).rotate(at)
    }

    #[test]
    fn the_scene_turns_a_quarter_turn_and_stays_there() {
        assert_eq!(turn(0.0), 0.0);
        assert_eq!(turn(TURN.0), 0.0);
        assert!((turn(TURN.1) - FRAC_PI_2).abs() < 1e-6);
        assert!((turn(SECONDS) - FRAC_PI_2).abs() < 1e-6);
        let mut last = 0.0;
        for i in 0..=100 {
            let a = turn(i as f32 * SECONDS / 100.0);
            assert!(a >= last, "only ever turns one way");
            last = a;
        }
    }

    #[test]
    fn the_flue_takes_over_only_after_the_turn() {
        assert_eq!(backdrop_at(0.0), CABINETS[0].backdrop);
        assert_eq!(
            backdrop_at(TURN.1),
            CABINETS[0].backdrop,
            "still in the shaft"
        );
        assert_eq!(backdrop_at(ARRIVE.1), CABINETS[1].backdrop);
        assert_eq!(backdrop_at(SECONDS), CABINETS[1].backdrop);
        assert_eq!(wall_body_color(SECONDS), two::PLUM);
    }

    #[test]
    fn the_wren_starts_where_the_stage_left_it_and_lands_where_play_starts() {
        let (land, _) = launch(&Tuning::default());
        let from = Vec2::new(30.0, -50.0);
        let (at, nose) = wren_pose(0.0, from, land);
        assert_eq!((at, nose), (from, 0.0));
        // It eases off: the first tenth of a second covers under 5%.
        let (early, _) = wren_pose(0.1, from, land);
        assert!(early.distance(from) < 0.05 * from.distance(CRUISE));
        let (at, nose) = wren_pose(1.45, from, land);
        assert!(nose > 30f32.to_radians(), "nose up mid-bank");
        assert!(at.y > CRUISE.y);
        // After the turn, cruising at (0, −80) on screen.
        assert!(on_screen(SETTLE.0, from, land).distance(Vec2::new(0.0, -80.0)) < 1e-3);
        for t in [SETTLE.1, SECONDS] {
            let (_, nose) = wren_pose(t, from, land);
            assert!(nose.abs() < 1e-4);
            let got = on_screen(t, from, land);
            assert!(got.distance(land) < 1e-3, "{got} vs {land}");
        }
    }

    #[test]
    fn the_landing_spot_is_on_stage_1s_launch_pad_on_screen() {
        let tuning = Tuning::default();
        let (land, camera) = launch(&tuning);
        let cavern = thrust_flier::stage_cavern(0);
        let pad = cavern.pads[cavern.launch_pad()];
        let feet = camera.to_cavern(land).y - tuning.thrust_flier.wren.underside;
        assert_eq!(feet, pad.top);
        assert!(pad.spans(land.x));
        assert!(land.y.abs() < HALF_H - 16.0, "{land}");
    }

    #[test]
    fn noise_is_spread_over_0_to_1() {
        let values: Vec<f32> = (0..200).map(|i| noise(i, 7)).collect();
        assert!(values.iter().all(|v| (0.0..=1.0).contains(v)));
        let low = values.iter().filter(|v| **v < 0.5).count();
        assert!((70..130).contains(&low), "{low}");
    }
}
