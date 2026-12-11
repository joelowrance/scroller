//! The 1 → 2 Cabinet Transition into GROUND FAULT, the maze chase
//! (`docs/cabinets/2-maze.md`, "1 → 2 (rewritten)"). It plays while the
//! maze chase is Cabinet 2 (`?maze`); until #233 slice H, HEADLONG's plays
//! otherwise ([`salt`](super::salt)). 8 seconds; the spans are the
//! constants below:
//!
//! - The shaft ([`shaft`](super::shaft)), as HEADLONG's opened: the Wren
//!   climbs the shaft and bursts out of its mouth. STATIC TIDE's lit
//!   marquee over "CLEAR!" ([`CAPTION_1`]).
//! - [`TILT`]: the camera tilts down from side-on to overhead. The plain
//!   unfolds up from the bottom of the screen, the horizon riding its far
//!   edge, until it lies flat: the Sink at the top, its lip across the
//!   screen, and Sinkhead's roof standing over the lip.
//! - [`BOLT`]: a Static bolt streaks in from the swarm and clips the Wren's
//!   wing at [`HIT`]: a small Blast, a shake.
//! - [`SKID`]: the Wren belly-lands and skids toward the lip, throwing
//!   sparks. Near the lip the Hero is thrown clear ([`THROW`]) and rolls to
//!   a stop by Sinkhead's hatch; the Wren slides on over the edge
//!   ([`DROP`]) and is gone. A glow and smoke rise from below.
//! - [`RUN`]: the Hero gets up and runs to the hatch, which opens
//!   ([`HATCH`]); the Hero goes in ([`ENTER`]). The palette recolours
//!   ([`RECOLOUR`]) and GROUND FAULT's marquee shows ([`CAPTION_2`]).
//! - [`OPEN`]: the roof plates slide apart, showing maze 1-1 below with the
//!   Hero at its start.
//! - [`ZOOM`]: the view drops into the station until the maze fills the
//!   screen exactly where play draws it; everything else fades
//!   ([`FADE`]).
//!
//! Then Cabinet 2's Stage Card. A music sting, [`Song::BankUp`], runs under
//! it.
//!
//! The overhead world hangs off one root, the plain: squashed toward the
//! bottom by the tilt, then scaled up round the station by the zoom (see
//! [`view`]). Maze 1-1 is drawn inside the station by play's own
//! [`draw_maze`], a quarter size, so the zoom ends on play's first frame.

use std::f32::consts::{PI, TAU};

use bevy::color::Mix;
use bevy::prelude::*;

use super::fx::{self, Debris, Look, Piece, Trauma};
use super::shaft::{
    self, BOLT_LINKS, BURST, CAPTION_1, TILT, bolt_link, ease_out, place_link, smooth, tilt,
};
use super::{CLEARED, Span, marquee, noise};
use crate::audio::{PlaySfx, Sfx, Song, TransitionMusic};
use crate::cabinets::CABINETS;
use crate::cabinets::maze::grid::cell_center;
use crate::cabinets::maze::view::draw_maze;
use crate::cabinets::maze::{self, CABINET};
use crate::cabinets::side_shooter::WrenLastSeen;
use crate::cabinets::side_shooter::hero::wren_visual;
use crate::cabinets::side_shooter::palette as one;
use crate::display::{Backdrop, HALF_H, HALF_W};
use crate::flow::{CardReason, Screen};
use crate::font::{CELL_H, CELL_W, PixelText, text_at};
use crate::kit::BlastSize;
use crate::presentation::marquee::MarqueeLights;
use crate::sprites::Sprites;
use crate::sprites::palette::{BACKDROP, DANGER, EXTRA, FILL, PALETTES, SHADE, WARM};
use crate::tuning::Tuning;

/// Length of the whole sequence, in seconds.
pub(super) const SECONDS: f32 = 8.0;
pub(super) const BOLT: Span = Span(3.2, HIT);
/// When the bolt clips the Wren.
pub(super) const HIT: f32 = 3.45;
pub(super) const SKID: Span = Span(3.5, 4.6);
pub(super) const THROW: Span = Span(4.3, 4.9);
pub(super) const DROP: Span = Span(4.6, 5.1);
pub(super) const RUN: Span = Span(5.15, 5.6);
pub(super) const HATCH: Span = Span(5.45, 5.95);
pub(super) const ENTER: Span = Span(5.6, 5.8);
pub(super) const RECOLOUR: Span = Span(5.2, 5.9);
pub(super) const OPEN: Span = Span(6.0, 6.5);
pub(super) const ZOOM: Span = Span(6.5, 7.8);
pub(super) const FADE: Span = Span(7.2, 7.8);
pub(super) const CAPTION_2: Span = Span(5.7, SECONDS);

// The order the beats rely on, checked when compiling: the plain is flat
// before the bolt, the Hero is out before the Wren goes over and in before
// the roof opens, the Wren is gone before the zoom, and the captions never
// meet.
const _: () = assert!(TILT.1 <= BOLT.1 && BOLT.1 == HIT && SKID.0 >= HIT);
const _: () = assert!(THROW.0 < DROP.0 && THROW.0 > SKID.0 && DROP.0 == SKID.1);
const _: () = assert!(RUN.0 >= THROW.1 && ENTER.0 >= RUN.1 && ENTER.0 >= HATCH.0);
const _: () = assert!(HATCH.1 <= OPEN.0 && ENTER.1 <= OPEN.0 && OPEN.1 <= ZOOM.0);
const _: () = assert!(DROP.1 <= ZOOM.0 && FADE.1 <= ZOOM.1 && ZOOM.1 <= SECONDS);
const _: () = assert!(CAPTION_1.1 <= BURST.0 && CAPTION_2.0 >= RUN.0 && CAPTION_2.1 >= SECONDS);

/// The plain, its bottom edge at the bottom of the screen.
const BOTTOM: f32 = -HALF_H;
const PLAIN: Vec2 = Vec2::new(2.0 * HALF_W, 2.0 * HALF_H);
/// The Sink's lip, across the screen; the Sink lies above it.
const LIP_Y: f32 = 36.0;
/// The centre of Sinkhead's roof (96×64), standing over the lip; the
/// hatch is in the middle of its south side.
const STATION: Vec2 = Vec2::new(0.0, LIP_Y);
const HATCH_AT: Vec2 = Vec2::new(0.0, LIP_Y - 30.0);
/// Maze 1-1 drawn inside the roof, this much of its size in play. The
/// zoom scales the view up by the inverse, so it ends at play's size.
const MAZE_SCALE: f32 = 0.25;
/// Where the Wren comes in over the plain once it lies flat, and how much
/// nearer the camera it looks up there.
const AIR: Vec2 = Vec2::new(-70.0, -50.0);
const AIR_SCALE: f32 = 1.3;
/// Where the Wren reaches the lip, and how far it slides on over it.
const LIP_SPOT: Vec2 = Vec2::new(-78.0, LIP_Y - 4.0);
const OVER: Vec2 = Vec2::new(-2.0, 16.0);
/// How far the Wren slews round as it skids.
const SKID_DEGREES: f32 = 30.0;
/// Where the Hero comes to rest after the throw, and where it stands to
/// go in at the hatch.
const REST: Vec2 = Vec2::new(-18.0, HATCH_AT.y - 12.0);
const DOOR: Vec2 = Vec2::new(0.0, HATCH_AT.y - 8.0);
/// How high the Hero is thrown (as a hop on screen) and how far it spins.
const THROW_HOP: f32 = 14.0;
const THROW_TURNS: f32 = 2.0;
/// The Hero on foot (`c2_hero`): facings N, E, S, W, each stand, run A,
/// run B; then the hit frame, used for the tumble.
const NORTH: usize = 0;
const EAST: usize = 3;
const HIT_FRAME: usize = 12;
const STRIDE_SECONDS: f32 = 0.08;
/// The roof's frames: shut, the plates sliding (two), open.
const ROOF_FRAMES: usize = 4;
/// Specks: stones on the plain, the swarm pouring into the Sink.
const STONES: u32 = 48;
const SWARM: u32 = 28;
const LIP_STEP: f32 = 8.0;
const BOLT_TARGET_OFFSET: Vec2 = Vec2::new(-5.0, 2.0);

/// Draw order. On screen: the horizon, the Hero, the Wren, the bolt.
const PLAIN_Z: f32 = 1.0;
const HORIZON_Z: f32 = 1.5;
const HERO_Z: f32 = 6.0;
const WREN_Z: f32 = 7.0;
const BOLT_Z: f32 = 7.5;
/// Within the plain.
const GROUND_Z: f32 = 0.1;
const STONE_Z: f32 = 0.15;
const SINK_Z: f32 = 0.2;
const SWARM_Z: f32 = 0.25;
const LIP_Z: f32 = 0.3;
const GLOW_Z: f32 = 0.35;
const MAZE_Z: f32 = 0.4;
const ROOF_Z: f32 = 0.9;
const DOOR_Z: f32 = 0.95;

/// How far Cabinet 2's colours have taken over.
pub(super) fn recolour(t: f32) -> f32 {
    smooth(RECOLOUR.at(t))
}

/// The backdrop: Cabinet 1's, then Cabinet 2's.
pub(super) fn backdrop_at(t: f32) -> Color {
    CABINETS[0].backdrop.mix(&CABINETS[1].backdrop, recolour(t))
}

/// A palette role, part way from Cabinet 1's colour to Cabinet 2's.
fn role_at(role: u8, t: f32) -> Color {
    PALETTES[0]
        .color(role)
        .mix(&PALETTES[CABINET].color(role), recolour(t))
}

/// How much of everything but the maze is left as the zoom ends.
fn scene_alpha(t: f32) -> f32 {
    1.0 - smooth(FADE.at(t))
}

/// The view of the plain at `t`: its scale (the tilt squashes it upward
/// from the bottom, the zoom scales it round the station) and where its
/// origin, the bottom of the screen, is drawn. A plain point `p` (screen
/// coordinates before the zoom) is drawn at `(p − station) × zoom +
/// station × (1 − k)`, so the station comes to the middle as the view
/// drops into it, and the maze inside it ends at play's size.
pub(super) fn view(t: f32) -> (Vec2, Vec2) {
    let k = smooth(ZOOM.at(t));
    let zoom = (1.0 / MAZE_SCALE).powf(k);
    let bottom = Vec2::new(0.0, BOTTOM);
    let origin = (bottom - STATION) * zoom + STATION * (1.0 - k);
    (Vec2::new(zoom, zoom * tilt(t)), origin)
}

/// Where a point of the plain (screen coordinates before the zoom) is drawn
/// at `t`.
#[cfg(test)]
fn on_screen(p: Vec2, t: f32) -> Vec2 {
    let (scale, origin) = view(t);
    origin + (p - Vec2::new(0.0, BOTTOM)) * scale
}

/// The Wren on screen: where, its nose angle, its scale and how much of it
/// shows. It climbs the shaft, comes in low over the plain, takes the bolt,
/// skids to the lip and drops over it.
pub(super) fn wren(t: f32, from: Vec2) -> (Vec2, f32, f32, f32) {
    let (turned, mut angle) = shaft::climb(t, from);
    let tilt = tilt(t);
    let mut at = turned.lerp(AIR, tilt);
    let mut scale = 1.0 + (AIR_SCALE - 1.0) * tilt;
    // The bolt's knock: a jolt aside and a twitch of the nose.
    let knock = if t >= HIT {
        (-(t - HIT) * 10.0).exp() * ((t - HIT) * 40.0).sin()
    } else {
        0.0
    };
    at.x += 4.0 * knock;
    angle += 0.3 * knock;
    // Down on its belly, skidding to the lip, still sliding as it gets
    // there, and slewing round.
    let skid = SKID.at(t);
    at = at.lerp(LIP_SPOT, 0.7 * ease_out(skid) + 0.3 * skid);
    scale += (1.0 - scale) * smooth((skid / 0.3).min(1.0));
    angle +=
        SKID_DEGREES.to_radians() * ease_out(skid) + 0.2 * (skid * 3.0 * PI).sin() * (1.0 - skid);
    // Over the edge: it slides on, tips and falls away out of sight.
    let drop = DROP.at(t);
    let fall = drop * drop;
    at += OVER * drop;
    scale *= 1.0 - 0.65 * fall;
    angle += 0.8 * fall;
    (at, angle, scale, 1.0 - fall)
}

/// The Hero outside the station: where, which frame, and its spin. Thrown
/// clear of the skidding Wren, it tumbles to a stop by the hatch, gets up,
/// runs to the hatch and goes in.
pub(super) fn hero(t: f32, from: Vec2) -> Option<(Vec2, usize, f32)> {
    if t < THROW.0 || t >= ENTER.1 {
        return None;
    }
    let stride = |frame: usize, since: f32| frame + 1 + (since / STRIDE_SECONDS) as usize % 2;
    if t < THROW.1 {
        let k = THROW.at(t);
        let out = wren(THROW.0, from).0;
        let hop = Vec2::Y * THROW_HOP * (PI * k).sin();
        let spin = THROW_TURNS * TAU * ease_out(k);
        return Some((out.lerp(REST, ease_out(k)) + hop, HIT_FRAME, spin));
    }
    if t < RUN.0 {
        return Some((REST, EAST, 0.0));
    }
    if t < ENTER.0 {
        let at = REST.lerp(DOOR, smooth(RUN.at(t)));
        return Some((at, stride(EAST, t - RUN.0), 0.0));
    }
    let at = DOOR.lerp(HATCH_AT, ENTER.at(t));
    Some((at, stride(NORTH, t - ENTER.0), 0.0))
}

/// The roof's frame: shut, then the plates sliding apart.
pub(super) fn roof_frame(t: f32) -> usize {
    ((OPEN.at(t) * (ROOF_FRAMES - 1) as f32).round() as usize).min(ROOF_FRAMES - 1)
}

/// How far the hatch's door has slid aside: open for the Hero, then shut.
fn hatch_open(t: f32) -> f32 {
    let k = HATCH.at(t);
    smooth((k * 4.0).min(1.0).min((1.0 - k) * 4.0))
}

#[derive(Resource)]
struct Sinkhead {
    elapsed: f32,
    from: Vec2,
    /// The last time a skid scrape or footstep was sent.
    last_sound: f32,
}

/// The plain root: squashed by the tilt, scaled by the zoom.
#[derive(Component)]
struct Plain;

#[derive(Component)]
enum Part {
    /// Plain parts in a palette role, faded out by the zoom.
    Flat(u8),
    /// A speck of the swarm, flickering over the Sink.
    Swarm(u32),
    Horizon,
    /// The roof in Cabinet `n`'s palette.
    Roof(usize),
    Door,
    /// The glow from below where the Wren went over.
    Glow,
    /// Maze 1-1, hidden until the roof opens.
    Maze,
    Wren,
    /// The Hero in Cabinet `n`'s palette.
    Hero(usize),
    /// A link in the Static bolt, `k` of [`BOLT_LINKS`] from its tail.
    Bolt(usize),
}

/// Text shown during a span, with the backdrop-coloured plate behind it.
#[derive(Component)]
struct Caption(Span);

/// A caption's plate, kept in the backdrop's colour.
#[derive(Component)]
struct CaptionPlate;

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
    shaft::spawn(&mut commands, &sprites);

    // The plain, squashed flat until the tilt. Its children are placed in
    // screen coordinates less the bottom edge.
    let local = |p: Vec2, z: f32| Transform::from_xyz(p.x, p.y - BOTTOM, z);
    let flat = |role: u8, size: Vec2| (Part::Flat(role), Sprite::from_color(Color::NONE, size));
    let plain = commands
        .spawn((
            Plain,
            Transform::from_xyz(0.0, BOTTOM, PLAIN_Z).with_scale(Vec3::new(1.0, 0.0, 1.0)),
            Visibility::Hidden,
            DespawnOnExit(Screen::CabinetTransition),
        ))
        .id();
    let maze_11 = maze::stage(0).swap_remove(0);
    commands.entity(plain).with_children(|p| {
        p.spawn((flat(EXTRA, PLAIN), local(Vec2::ZERO, GROUND_Z)));
        for i in 0..STONES {
            let at = Vec2::new(
                (noise(i, 61) * 2.0 - 1.0) * HALF_W,
                BOTTOM + noise(i, 62) * (LIP_Y - BOTTOM),
            );
            let size = Vec2::new(1.0 + (noise(i, 63) * 3.0).floor(), 1.0);
            p.spawn((flat(SHADE, size), local(at.round(), STONE_Z)));
        }
        // The Sink, from the lip up, and its crumbling lip.
        let sink = Vec2::new(PLAIN.x, HALF_H - LIP_Y);
        p.spawn((
            flat(BACKDROP, sink),
            local(Vec2::new(0.0, LIP_Y + sink.y / 2.0), SINK_Z),
        ));
        for i in 0..SWARM {
            let at = Vec2::new(
                (noise(i, 64) * 2.0 - 1.0) * HALF_W,
                LIP_Y + 6.0 + noise(i, 65) * (HALF_H - LIP_Y - 6.0),
            );
            p.spawn((
                Part::Swarm(i),
                Sprite::from_color(Color::NONE, Vec2::ONE),
                local(at.round(), SWARM_Z),
            ));
        }
        let steps = (PLAIN.x / LIP_STEP) as u32;
        for i in 0..steps {
            let x = -HALF_W + (i as f32 + 0.5) * LIP_STEP;
            let h = 2.0 + (noise(i, 66) * 4.0).floor();
            p.spawn((
                flat(SHADE, Vec2::new(LIP_STEP, h)),
                local(Vec2::new(x, LIP_Y + h / 2.0 - 1.0), LIP_Z),
            ));
        }
        p.spawn((
            Part::Glow,
            Sprite::from_color(Color::NONE, Vec2::new(16.0, 3.0)),
            local(LIP_SPOT + OVER + Vec2::Y * 6.0, GLOW_Z),
        ));
        for cabinet in [0, CABINET] {
            let mut roof = sprites.frame("c2_sinkhead", cabinet, 0);
            roof.color = Color::NONE;
            p.spawn((
                Part::Roof(cabinet),
                roof,
                local(STATION, ROOF_Z + cabinet as f32 * 0.01),
            ));
        }
        p.spawn((
            Part::Door,
            Sprite::from_color(Color::NONE, Vec2::new(10.0, 4.0)),
            local(HATCH_AT + Vec2::new(0.0, -0.5), DOOR_Z),
        ));
    });
    // Maze 1-1 inside the station, drawn by play, on its own floor (as big
    // as the roof's opening), with the Hero at its start.
    let holder = commands
        .spawn((
            Part::Maze,
            local(STATION, MAZE_Z).with_scale(Vec3::new(MAZE_SCALE, MAZE_SCALE, 1.0)),
            Visibility::Hidden,
            ChildOf(plain),
        ))
        .id();
    draw_maze(&mut commands, &sprites, &maze_11, 0, holder);
    commands.spawn((
        Sprite::from_color(
            PALETTES[CABINET].color(BACKDROP),
            Vec2::new(88.0, 56.0) / MAZE_SCALE,
        ),
        Transform::from_xyz(0.0, 0.0, -0.01),
        ChildOf(holder),
    ));
    let start = cell_center(maze_11.start);
    commands.spawn((
        sprites.frame("c2_hero", CABINET, NORTH),
        Transform::from_xyz(start.x, start.y, 0.35),
        ChildOf(holder),
    ));

    // The horizon riding the plain's far edge as it unfolds.
    commands.spawn((
        Part::Horizon,
        Sprite::from_color(Color::NONE, Vec2::new(PLAIN.x, 6.0)),
        Transform::from_xyz(0.0, 0.0, HORIZON_Z),
        Visibility::Hidden,
        DespawnOnExit(Screen::CabinetTransition),
    ));

    // The Wren, and the Hero thrown clear of it, on screen.
    commands.spawn((
        Part::Wren,
        wren_visual(&sprites),
        Transform::from_translation(from.extend(WREN_Z)),
        DespawnOnExit(Screen::CabinetTransition),
    ));
    for cabinet in [0, CABINET] {
        let mut hero = sprites.frame("c2_hero", cabinet, HIT_FRAME);
        hero.color = Color::NONE;
        commands.spawn((
            Part::Hero(cabinet),
            hero,
            Transform::from_xyz(0.0, 0.0, HERO_Z + cabinet as f32 * 0.01),
            Visibility::Hidden,
            DespawnOnExit(Screen::CabinetTransition),
        ));
    }
    for k in 0..BOLT_LINKS {
        commands.spawn((
            Part::Bolt(k),
            Sprite::from_color(PALETTES[0].color(DANGER), Vec2::ONE),
            Transform::from_xyz(0.0, 0.0, BOLT_Z),
            Visibility::Hidden,
            DespawnOnExit(Screen::CabinetTransition),
        ));
    }

    // The clip: a small Blast where the bolt hits, flung free in the air.
    let (hit_at, _, _, _) = wren(HIT, from);
    let blast = fx::blast_pieces(
        &tuning.kit.blast,
        hit_at + BOLT_TARGET_OFFSET,
        BlastSize::Small,
        HIT,
        21,
        Debris::default(),
    );
    fx::spawn(&mut commands, &sprites, 0, None, blast, false);

    // Sparks thrown back from the Wren's belly as it skids.
    let mut sparks = Vec::new();
    for i in 0..20u32 {
        let cue = SKID.0 + 0.1 + (SKID.1 - SKID.0 - 0.1) * i as f32 / 20.0;
        let (at, _, _, _) = wren(cue, from);
        let spread = noise(i, 31) * 2.0 - 1.0;
        sparks.push((
            "",
            Piece {
                age: -cue,
                at: at + Vec2::new(spread * 5.0, -4.0),
                look: Look::Chunk {
                    velocity: Vec2::new(spread * 50.0, -90.0 - 80.0 * noise(i, 32)),
                    drag: 3.0,
                    gravity: 0.0,
                    floor: None,
                    life: 0.25 + 0.2 * noise(i, 33),
                },
            },
        ));
    }
    fx::spawn(&mut commands, &sprites, 0, None, sparks, false);

    // Smoke rising out of the Sink where the Wren went down. It hangs off
    // the plain, so the zoom carries it.
    let anchor = commands
        .spawn((
            local(LIP_SPOT + OVER, GLOW_Z + 0.01),
            Visibility::default(),
            ChildOf(plain),
        ))
        .id();
    let smoke = (0..5u32)
        .map(|i| {
            fx::smoke(
                &tuning.kit.blast,
                Vec2::new(noise(i, 41) * 8.0 - 4.0, 0.0),
                DROP.1 + 0.25 * i as f32,
                Vec2::new(noise(i, 42) * 8.0 - 4.0, 14.0),
            )
        })
        .collect();
    fx::spawn(&mut commands, &sprites, 0, Some(anchor), smoke, false);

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
        commands.spawn((
            Sprite::from_color(backdrop_at(span.0), size),
            Transform::from_xyz(0.0, y.round(), 9.5),
            Visibility::Hidden,
            Caption(span),
            CaptionPlate,
            DespawnOnExit(Screen::CabinetTransition),
        ));
    };
    caption(CLEARED, one::SPARK, 10.0, 2, CAPTION_1);
    // Under the station, clear of the roof as it opens.
    caption(
        &format!("CABINET {}  {}", CABINET + 1, maze::GENRE),
        CABINETS[CABINET].accent,
        -84.0,
        1,
        CAPTION_2,
    );
    commands.spawn((
        crate::presentation::marquee::bundle(
            maze::MARQUEE,
            CABINETS[CABINET].accent,
            crate::presentation::marquee::BIG,
            &mut images,
            &mut layouts,
        ),
        Transform::from_xyz(0.0, -56.0, 9.6),
        Visibility::Hidden,
        Caption(CAPTION_2),
        DespawnOnExit(Screen::CabinetTransition),
    ));
    commands
        .spawn((
            marquee(0, 0.0, 40.0, &mut images, &mut layouts),
            Caption(CAPTION_1),
        ))
        .insert(MarqueeLights::already_on());

    commands.insert_resource(Sinkhead {
        elapsed: 0.0,
        from,
        last_sound: 0.0,
    });
}

#[allow(clippy::too_many_arguments, clippy::type_complexity)]
fn update(
    mut commands: Commands,
    time: Res<Time>,
    mut state: ResMut<Sinkhead>,
    mut backdrop: ResMut<Backdrop>,
    mut trauma: ResMut<Trauma>,
    mut sfx: MessageWriter<PlaySfx>,
    mut plain: Query<
        (&mut Transform, &mut Visibility),
        (With<Plain>, Without<Part>, Without<Caption>),
    >,
    mut plates: Query<&mut Sprite, (With<CaptionPlate>, Without<Part>)>,
    mut parts: Query<
        (&Part, &mut Transform, Option<&mut Sprite>, &mut Visibility),
        Without<Caption>,
    >,
    mut captions: Query<(&Caption, &mut Visibility), (Without<Part>, Without<Plain>)>,
    mut next: ResMut<NextState<Screen>>,
) {
    let before = state.elapsed;
    state.elapsed += time.delta_secs();
    let t = state.elapsed;
    let from = state.from;
    let crossed = |cue: f32| before < cue && t >= cue;

    // Sound: the bolt and the clip, the skid's scraping, the Hero landing
    // and running, the crash below, the hatch and the roof.
    if crossed(BOLT.0) {
        sfx.write(PlaySfx(Sfx::Lance));
    }
    if crossed(HIT) {
        sfx.write(PlaySfx(Sfx::ExplosionSmall));
        trauma.0 = trauma.0.max(0.5);
    }
    if crossed(SKID.0) {
        trauma.0 = trauma.0.max(0.35);
    }
    if SKID.contains(t) && t - state.last_sound >= 0.12 {
        state.last_sound = t;
        sfx.write(PlaySfx(Sfx::DigRubble));
    }
    if crossed(THROW.1) {
        sfx.write(PlaySfx(Sfx::Land));
    }
    if crossed(DROP.1) {
        sfx.write(PlaySfx(Sfx::ExplosionLarge));
        trauma.0 = trauma.0.max(0.3);
    }
    if Span(RUN.0, ENTER.1).contains(t) && t - state.last_sound >= 0.12 {
        state.last_sound = t;
        sfx.write(PlaySfx(Sfx::Footstep));
    }
    if crossed(HATCH.0) {
        sfx.write(PlaySfx(Sfx::GateOpen));
    }
    if crossed(HATCH.1) {
        sfx.write(PlaySfx(Sfx::ShutterThud));
    }
    if crossed(OPEN.0) {
        sfx.write(PlaySfx(Sfx::GateOpen));
    }

    backdrop.0 = backdrop_at(t);
    for mut sprite in &mut plates {
        sprite.color = backdrop_at(t);
    }
    let (scale, origin) = view(t);
    let tilt = tilt(t);
    for (mut transform, mut visibility) in &mut plain {
        transform.translation.x = origin.x;
        transform.translation.y = origin.y;
        transform.scale = scale.extend(1.0);
        visibility.set_if_neq(if tilt > 0.0 {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        });
    }

    let fade = scene_alpha(t);
    let recolour = recolour(t);
    let (wren_at, wren_angle, wren_scale, wren_alpha) = wren(t, from);
    let hero = hero(t, from);
    for (part, mut transform, sprite, mut visibility) in &mut parts {
        let mut show = true;
        let Some(mut sprite) = sprite else {
            // The maze's holder: shown once the roof starts to open.
            if matches!(part, Part::Maze) {
                show = t >= OPEN.0;
            }
            visibility.set_if_neq(if show {
                Visibility::Inherited
            } else {
                Visibility::Hidden
            });
            continue;
        };
        match part {
            Part::Flat(role) => {
                sprite.color = role_at(*role, t).with_alpha(fade);
                show = fade > 0.0;
            }
            Part::Swarm(i) => {
                let lit = noise(*i * 64 + (t * 12.0) as u32, 67) > 0.45;
                sprite.color = role_at(DANGER, t).with_alpha(fade);
                show = lit && fade > 0.0;
            }
            Part::Horizon => {
                // It rides the plain's far edge up the screen as the camera
                // tilts down, and goes over the top once the plain lies flat.
                let alpha = BURST.at(t) * (1.0 - tilt);
                transform.translation.y = (BOTTOM + PLAIN.y * tilt + 3.0).round();
                sprite.color = role_at(FILL, t).with_alpha(alpha);
                show = alpha > 0.0;
            }
            Part::Roof(cabinet) => {
                if let Some(atlas) = &mut sprite.texture_atlas {
                    atlas.index = roof_frame(t);
                }
                let alpha = if *cabinet == 0 {
                    1.0 - recolour
                } else {
                    recolour
                } * fade;
                sprite.color = Color::WHITE.with_alpha(alpha);
                show = alpha > 0.0;
            }
            Part::Door => {
                transform.translation.x = (HATCH_AT.x - 10.0 * hatch_open(t)).round();
                sprite.color = role_at(FILL, t).with_alpha(fade);
                show = fade > 0.0 && hatch_open(t) < 1.0;
            }
            Part::Glow => {
                let since = t - DROP.1;
                show = since >= 0.0 && fade > 0.0;
                if show {
                    let flicker = 0.05 * (t * 23.0).sin();
                    let alpha = 0.12 + 0.4 * (-since * 2.5).exp() + flicker;
                    sprite.color = role_at(WARM, t).with_alpha(alpha.clamp(0.0, 1.0) * fade);
                }
            }
            Part::Maze => {}
            Part::Wren => {
                transform.translation.x = wren_at.x.round();
                transform.translation.y = wren_at.y.round();
                transform.rotation = Quat::from_rotation_z(wren_angle);
                transform.scale = Vec3::splat(wren_scale);
                // Darkening as it drops into the Sink.
                sprite.color = Color::WHITE
                    .mix(&role_at(BACKDROP, t), 1.0 - wren_alpha)
                    .with_alpha(wren_alpha);
                show = wren_alpha > 0.0;
            }
            Part::Hero(cabinet) => match hero {
                Some((at, frame, spin)) => {
                    transform.translation.x = at.x.round();
                    transform.translation.y = at.y.round();
                    transform.rotation = Quat::from_rotation_z(spin);
                    if let Some(atlas) = &mut sprite.texture_atlas {
                        atlas.index = frame;
                    }
                    let alpha = if *cabinet == 0 {
                        1.0 - recolour
                    } else {
                        recolour
                    };
                    sprite.color = Color::WHITE.with_alpha(alpha);
                    show = alpha > 0.0;
                }
                None => show = false,
            },
            Part::Bolt(k) => {
                // It lingers a moment on the Wren after the hit.
                show = Span(BOLT.0, HIT + 0.08).contains(t);
                if show {
                    let target = wren(HIT, from).0 + BOLT_TARGET_OFFSET;
                    let (a, b) = bolt_link(*k, smooth(BOLT.at(t)), target, (t * 30.0) as u32);
                    place_link(a, b, &mut transform, &mut sprite);
                }
            }
        }
        visibility.set_if_neq(if show {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        });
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

pub(super) struct SinkheadPlugin;

impl Plugin for SinkheadPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            OnEnter(Screen::CabinetTransition),
            spawn.run_if(super::into_cabinet_2).run_if(maze::maze_on),
        )
        .add_systems(
            Update,
            update
                .run_if(in_state(Screen::CabinetTransition))
                .run_if(resource_exists::<Sinkhead>),
        )
        .add_systems(
            OnExit(Screen::CabinetTransition),
            |mut commands: Commands| {
                commands.remove_resource::<Sinkhead>();
            },
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cabinets::maze::grid;

    const FROM: Vec2 = Vec2::new(30.0, -50.0);

    #[test]
    fn the_zoom_ends_with_maze_1_1_where_play_draws_it() {
        // Before the zoom the plain is drawn as laid out.
        let p = Vec2::new(-40.0, 20.0);
        assert!(on_screen(p, OPEN.1).distance(p) < 1e-3);
        // After it, a tile of the quarter-size maze in the station is
        // exactly where play puts it.
        for cell in [IVec2::new(0, 0), IVec2::new(12, 16), IVec2::new(25, 17)] {
            let in_station = STATION + grid::cell_center(cell) * MAZE_SCALE;
            let drawn = on_screen(in_station, SECONDS);
            assert!(
                drawn.distance(grid::cell_center(cell)) < 1e-3,
                "{cell}: {drawn}"
            );
        }
    }

    #[test]
    fn the_quarter_size_maze_fits_inside_the_open_roof() {
        // The open roof is a 4 px parapet round a 96×64 sprite.
        let opening = Vec2::new(96.0 - 8.0, 64.0 - 8.0);
        let maze = Vec2::new(grid::COLS as f32, grid::ROWS as f32) * grid::TILE * MAZE_SCALE;
        assert!(maze.x <= opening.x && maze.y <= opening.y, "{maze}");
        assert_eq!(roof_frame(OPEN.0 - 0.1), 0);
        assert_eq!(roof_frame(OPEN.1), ROOF_FRAMES - 1);
    }

    #[test]
    fn the_wren_comes_in_over_the_plain_and_goes_over_the_lip() {
        let (at, angle, scale, alpha) = wren(0.0, FROM);
        assert_eq!((at, angle, scale, alpha), (FROM, 0.0, 1.0, 1.0));
        // Low over the plain as the bolt comes, below the lip.
        let (at, _, scale, _) = wren(HIT, FROM);
        assert!(at.y < LIP_Y - 40.0 && scale > 1.2, "{at} {scale}");
        // At the lip as the skid ends, still all there.
        let (at, _, scale, alpha) = wren(SKID.1, FROM);
        assert!(at.distance(LIP_SPOT) < 1e-3 && scale == 1.0 && alpha == 1.0);
        // Over it and gone once it has dropped, clear of the station.
        let (at, _, _, alpha) = wren(DROP.1, FROM);
        assert!(at.y > LIP_Y && alpha == 0.0, "{at}");
        assert!(at.x + 16.0 < STATION.x - 48.0, "beside the station: {at}");
    }

    #[test]
    fn the_hero_is_thrown_clear_then_runs_in_at_the_hatch() {
        assert!(hero(SKID.0, FROM).is_none());
        let (start, frame, _) = hero(THROW.0, FROM).unwrap();
        assert!(
            start.distance(wren(THROW.0, FROM).0) < 1e-3,
            "out of the Wren"
        );
        assert_eq!(frame, HIT_FRAME);
        let (rest, frame, spin) = hero(RUN.0 - 0.01, FROM).unwrap();
        assert!(rest.distance(REST) < 1e-3 && frame == EAST && spin == 0.0);
        let (end, frame, _) = hero(ENTER.1 - 0.01, FROM).unwrap();
        assert!(end.distance(HATCH_AT) < 1.0 && (NORTH..NORTH + 3).contains(&frame));
        assert!(hero(ENTER.1, FROM).is_none(), "in");
        assert!(hatch_open(ENTER.0) == 1.0 && hatch_open(OPEN.0) == 0.0);
    }

    #[test]
    fn the_colours_change_after_the_landing() {
        assert_eq!(backdrop_at(THROW.1), CABINETS[0].backdrop);
        assert_eq!(backdrop_at(SECONDS), CABINETS[1].backdrop);
        assert_eq!(role_at(SHADE, SECONDS), PALETTES[CABINET].color(SHADE));
        assert_eq!(scene_alpha(ZOOM.0), 1.0);
        assert_eq!(scene_alpha(SECONDS), 0.0);
    }
}
