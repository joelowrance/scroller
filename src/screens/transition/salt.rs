//! The 1 → 2 Cabinet Transition into HEADLONG, the top-down driver: the
//! Wren climbs out of the shaft, the camera tilts from side-on to overhead,
//! a Static bolt clips the Wren and it belly-lands on the causeway beside
//! the parked Kestrel. The Hero runs to the car, the palette recolours, and
//! the Kestrel pulls away into Stage 1's first frame
//! (`docs/cabinets/2-driver.md`, "Premise"). 7.5 seconds; the spans are the
//! constants below:
//!
//! - [`GLIDE`], [`BANK`], [`TURN`]: as the flier's Transition opens. The
//!   Wren eases from where Stage 1-2 left it to the cruise spot, the shaft's
//!   walls close in, it pitches its nose up and the scene turns 90°, so the
//!   Wren climbs the shaft. STATIC TIDE's lit marquee over "CLEAR!"
//!   ([`CAPTION_1`]).
//! - [`BURST`]: the Wren bursts out of the shaft's mouth: the walls fall
//!   away to the sides and the speed streaks fade, leaving the dusk sky.
//! - [`TILT`]: the camera tilts down from side-on to overhead. The Salt
//!   unfolds up from the bottom of the screen, the horizon and the Spire
//!   riding its far edge until it lies flat, and the Wren comes in low over
//!   the causeway.
//! - [`BOLT`]: a Static bolt streaks in from the swarm and clips the Wren's
//!   wing at [`HIT`]: a small Blast, sparks, a shake.
//! - [`SKID`]: the Wren belly-lands on the causeway and skids to a stop,
//!   slewing round and throwing sparks, beside the parked Kestrel, which the
//!   road brings down from the top of the screen. The wreck smokes.
//! - [`RUN`]: the Hero (4×6) jumps out, runs to the Kestrel and gets in.
//! - [`RECOLOUR`]: everything takes Cabinet 2's colours, and at [`LIGHTS`]
//!   the Kestrel's tail lights come on. "HEADLONG / CABINET 2  TOP-DOWN
//!   DRIVER" ([`CAPTION_2`]).
//! - [`PULL`]: the Kestrel pulls away, reaching cruise speed exactly where
//!   Stage 1 starts it: the start line, in its middle lane, at its cruise
//!   height on screen. The wreck drops away behind.
//!
//! Then Cabinet 2's Stage Card. A music sting, [`Song::BankUp`], runs under
//! it.
//!
//! The overhead world is drawn in road coordinates, as play draws it: a
//! road distance `d` is at screen y `Y + (d - camera)`, where [`camera`] is
//! where the view is along the road at each moment. The road is drawn in
//! flat palette colours, as play draws it today.

use std::f32::consts::{FRAC_PI_2, PI};

use bevy::color::Mix;
use bevy::prelude::*;

use super::fx::{self, Debris, Look, Piece, Trauma};
use super::{CLEARED, Span, marquee, noise, subtitle};
use crate::audio::{PlaySfx, Sfx, Song, TransitionMusic};
use crate::cabinets::CABINETS;
use crate::cabinets::driver::road::{Edge, Road};
use crate::cabinets::driver::{self, CABINET};
use crate::cabinets::side_shooter::WrenLastSeen;
use crate::cabinets::side_shooter::hero::wren_visual;
use crate::cabinets::side_shooter::palette as one;
use crate::display::{Backdrop, HALF_H, HALF_W};
use crate::flow::{CardReason, Screen};
use crate::font::{CELL_H, CELL_W, PixelText, text_at};
use crate::kit::BlastSize;
use crate::presentation::marquee::MarqueeLights;
use crate::sprites::Sprites;
use crate::sprites::palette::{BACKDROP, BRIGHT, DANGER, EXTRA, FILL, PALETTES, SHADE, WARM};
use crate::tuning::Tuning;

/// Length of the whole sequence, in seconds.
pub(super) const SECONDS: f32 = 7.5;
pub(super) const GLIDE: Span = Span(0.0, 1.0);
pub(super) const BANK: Span = Span(0.6, 1.8);
pub(super) const TURN: Span = Span(0.8, 2.0);
pub(super) const BURST: Span = Span(2.0, 2.6);
pub(super) const TILT: Span = Span(2.3, 3.4);
pub(super) const BOLT: Span = Span(3.2, HIT);
/// When the bolt clips the Wren.
pub(super) const HIT: f32 = 3.45;
pub(super) const SKID: Span = Span(3.5, 4.8);
pub(super) const RUN: Span = Span(5.0, 5.7);
pub(super) const RECOLOUR: Span = Span(5.6, 6.3);
/// When the Kestrel's tail lights come on.
pub(super) const LIGHTS: f32 = 6.0;
pub(super) const PULL: Span = Span(6.3, SECONDS);
pub(super) const CAPTION_1: Span = Span(0.15, 1.6);
pub(super) const CAPTION_2: Span = Span(5.9, SECONDS);

// The order the beats rely on, checked when compiling: the shaft is gone
// before the plain is flat, the Wren is down before the Hero runs, the
// Hero is in before the car moves, and the captions never meet.
const _: () = assert!(BURST.0 >= TURN.1 && TILT.0 < BURST.1 && TILT.1 <= BOLT.1);
const _: () = assert!(BOLT.1 == HIT && SKID.0 >= HIT && RUN.0 >= SKID.1);
const _: () = assert!(RUN.1 <= PULL.0 && LIGHTS > RECOLOUR.0 && RECOLOUR.1 <= PULL.0);
const _: () = assert!(CAPTION_1.1 <= BURST.0 && CAPTION_2.0 >= RUN.0 && CAPTION_2.1 >= SECONDS);

/// Where the Wren cruises up the shaft (scene coordinates). After the turn
/// this is (0, −80) on screen.
const CRUISE: Vec2 = Vec2::new(-80.0, 0.0);
const BANK_DEGREES: f32 = 40.0;
/// Where the Wren comes in over the Salt once the plain lies flat, as a
/// height above its wreck spot on screen, and how much nearer the camera
/// it looks up there.
const AIR_HEIGHT: f32 = 50.0;
const AIR_SCALE: f32 = 1.3;
/// How far the Wren slews round as it skids, ending askew.
const WRECK_DEGREES: f32 = 24.0;
/// The view's speed along the road while the Wren is in the air.
const AIR_SPEED: f32 = 260.0;
/// The Hero on foot: a stride frame every so often, then crouching in.
const STRIDE_SECONDS: f32 = 0.08;
const STRIDE: [usize; 4] = [0, 1, 0, 2];
const GET_IN_FRAME: usize = 3;

/// The shaft (as the flier's Transition draws it).
const WALL_Y: f32 = 92.0;
const WALL_CLOSE_IN: f32 = 48.0;
const WALL_FALL_AWAY: f32 = 170.0;
const WALL_DEPTH: f32 = 140.0;
const BLOCK: Vec2 = Vec2::new(32.0, 36.0);
const BLOCK_COUNT: usize = 16;
const FIELD: f32 = 210.0;
const STREAK_COUNT: u32 = 72;
const SCROLL_SPEED: f32 = 140.0;

/// The overhead road: strips across the play area, as play draws it.
const STRIP: f32 = 4.0;
const BOTTOM: f32 = -120.0;
const TOP: f32 = 108.0;
const STRIPS: usize = ((TOP - BOTTOM) / STRIP) as usize;
const RAIL_WIDTH: f32 = 2.0;
const DASH_SPACING: f32 = 32.0;
const DASH_LENGTH: f32 = 12.0;
const DASHES: usize = 64;
/// The horizon riding the far edge of the plain as it unfolds.
const HORIZON: Vec2 = Vec2::new(160.0, 20.0);

/// Draw order.
const PLAIN_Z: f32 = 1.0;
const SHAFT_Z: f32 = 4.0;
const KESTREL_Z: f32 = 5.0;
const WREN_Z: f32 = 7.0;
const BOLT_Z: f32 = 7.5;

fn smooth(x: f32) -> f32 {
    x * x * (3.0 - 2.0 * x)
}

fn ease_out(x: f32) -> f32 {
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

/// The fixed numbers of one run of the sequence: where the Kestrel is
/// parked and where play starts it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Plan {
    /// The Kestrel's cruise speed, which it reaches at the start line.
    cruise: f32,
    /// The Kestrel's height on screen in play.
    y: f32,
    /// The Kestrel's x: Stage 1's middle lane at the start line.
    kestrel_x: f32,
    /// The wreck's x: the lane to the Kestrel's left.
    wreck_x: f32,
}

impl Plan {
    fn new(road: &Road, tuning: &Tuning) -> Self {
        let kestrel_x = road.middle_lane_x(0.0);
        Self {
            cruise: tuning.driver.kestrel.cruise_speed,
            y: tuning.driver.camera.y_cruise,
            kestrel_x,
            wreck_x: kestrel_x - road.lane_width(),
        }
    }

    /// How far before the start line the Kestrel is parked: it pulls away
    /// evenly, reaching cruise speed at the line.
    fn parked(&self) -> f32 {
        -0.5 * self.cruise * (PULL.1 - PULL.0)
    }

    /// Where the view is along the road at `t`: flying at [`AIR_SPEED`],
    /// braking evenly to a stop with the skidding Wren, still while the
    /// Hero changes cars, then with the Kestrel as it pulls away.
    pub(super) fn camera(&self, t: f32) -> f32 {
        let parked = self.parked();
        let skid = SKID.1 - SKID.0;
        if t >= PULL.0 {
            let s = (t - PULL.0).min(PULL.1 - PULL.0);
            let accel = self.cruise / (PULL.1 - PULL.0);
            parked + 0.5 * accel * s * s
        } else if t >= SKID.1 {
            parked
        } else if t >= SKID.0 {
            let left = SKID.1 - t;
            parked - 0.5 * AIR_SPEED / skid * left * left
        } else {
            parked - 0.5 * AIR_SPEED * skid - AIR_SPEED * (SKID.0 - t)
        }
    }

    /// Screen y of a road distance at `t`.
    fn screen_y(&self, distance: f32, t: f32) -> f32 {
        self.y + distance - self.camera(t)
    }

    /// Where the Kestrel is on screen.
    pub(super) fn kestrel(&self, t: f32) -> Vec2 {
        let distance = self.camera(t.max(PULL.0)).max(self.parked());
        Vec2::new(self.kestrel_x, self.screen_y(distance, t))
    }

    /// Where the wreck lies on screen once the Wren is down.
    fn wreck(&self, t: f32) -> Vec2 {
        Vec2::new(self.wreck_x, self.screen_y(self.parked(), t))
    }

    /// The Wren on screen: where, its nose angle and its scale. It starts
    /// where Stage 1-2 left it, climbs the shaft, comes in high over the
    /// plain, takes the bolt and skids to its wreck spot.
    pub(super) fn wren(&self, t: f32, from: Vec2) -> (Vec2, f32, f32) {
        let bank = (PI * BANK.at(t)).sin();
        let scene = from.lerp(CRUISE, smooth(GLIDE.at(t))) + Vec2::new(0.0, 10.0 * bank);
        let turned = Vec2::from_angle(turn(t)).rotate(scene);
        let mut angle = turn(t) + bank * BANK_DEGREES.to_radians();
        let air = self.wreck(SKID.1) + Vec2::Y * AIR_HEIGHT;
        let tilt = tilt(t);
        let mut at = turned.lerp(air, tilt);
        let mut scale = 1.0 + (AIR_SCALE - 1.0) * tilt;
        // The bolt's knock: a jolt aside and a twitch of the nose.
        let knock = if t >= HIT {
            (-(t - HIT) * 10.0).exp() * ((t - HIT) * 40.0).sin()
        } else {
            0.0
        };
        at.x += 4.0 * knock;
        angle += 0.3 * knock;
        // Down onto the causeway, slewing round as it slides.
        let skid = SKID.at(t);
        at = at.lerp(self.wreck(SKID.1), ease_out(skid));
        scale += (1.0 - scale) * smooth((skid / 0.3).min(1.0));
        angle += WRECK_DEGREES.to_radians() * ease_out(skid)
            + 0.2 * (skid * 3.0 * PI).sin() * (1.0 - skid);
        // Left behind as the Kestrel pulls away.
        at.y -= self.camera(t) - self.camera(t.min(PULL.0));
        (at, angle, scale)
    }

    /// The Hero on foot: where, and which frame, while running to the car.
    pub(super) fn hero(&self, t: f32) -> Option<(Vec2, usize)> {
        if !RUN.contains(t) {
            return None;
        }
        let k = RUN.at(t);
        let from = self.wreck(t) + Vec2::new(6.0, 2.0);
        let to = self.kestrel(t) + Vec2::new(-4.0, 2.0);
        let run = smooth((k / 0.8).min(1.0));
        let frame = if k >= 0.8 {
            GET_IN_FRAME
        } else {
            STRIDE[((t - RUN.0) / STRIDE_SECONDS) as usize % STRIDE.len()]
        };
        Some((from.lerp(to, run), frame))
    }
}

/// The road's pieces across, left to right, as play draws them.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum RoadPiece {
    SandLeft,
    AsphaltLeft,
    Median,
    AsphaltRight,
    SandRight,
    RailLeft,
    RailRight,
}

impl RoadPiece {
    const ALL: [Self; 7] = [
        Self::SandLeft,
        Self::AsphaltLeft,
        Self::Median,
        Self::AsphaltRight,
        Self::SandRight,
        Self::RailLeft,
        Self::RailRight,
    ];

    fn role(self) -> u8 {
        match self {
            Self::SandLeft | Self::SandRight => EXTRA,
            Self::AsphaltLeft | Self::AsphaltRight => SHADE,
            Self::Median | Self::RailLeft | Self::RailRight => FILL,
        }
    }

    /// Where this piece spans across the road, from its profile.
    fn span(self, p: &driver::road::Profile) -> (f32, f32) {
        let (a, b) = p.asphalt;
        let mid = (a + b) / 2.0;
        let median = p.median.unwrap_or((mid, mid));
        match self {
            Self::SandLeft => (p.rails.0, a),
            Self::AsphaltLeft => (a, median.0),
            Self::Median => median,
            Self::AsphaltRight => (median.1, b),
            Self::SandRight => (b, p.rails.1),
            Self::RailLeft if p.edges.0 != Edge::Open => (p.rails.0 - RAIL_WIDTH, p.rails.0),
            Self::RailRight if p.edges.1 != Edge::Open => (p.rails.1, p.rails.1 + RAIL_WIDTH),
            Self::RailLeft | Self::RailRight => (0.0, 0.0),
        }
    }
}

#[derive(Resource)]
struct Salt {
    elapsed: f32,
    scroll: f32,
    from: Vec2,
    plan: Plan,
    road: Road,
    /// The last time a skid scrape or engine note was sent.
    last_sound: f32,
}

/// The shaft scene root: it turns.
#[derive(Component)]
struct Shaft;

/// The plain root: squashed toward the bottom of the screen by the tilt.
#[derive(Component)]
struct Plain;

#[derive(Component)]
enum Part {
    Streak {
        layer: usize,
        x: f32,
    },
    Wall {
        slot: usize,
        side: f32,
        body: bool,
    },
    Strip {
        row: usize,
        piece: RoadPiece,
    },
    Dash,
    Horizon {
        x: f32,
    },
    Spire,
    /// The Kestrel in Cabinet `n`'s palette.
    Kestrel(usize),
    /// A tail light: dark until [`LIGHTS`], then glowing.
    TailLight {
        x: f32,
        glow: bool,
    },
    Wren,
    /// The wreck's spot, unturned: its smoke rises from here.
    WreckAnchor,
    Hero(usize),
    /// A link in the Static bolt, `k` of [`BOLT_LINKS`] from its tail.
    Bolt(usize),
}

const BOLT_LINKS: usize = 10;
/// Where the bolt comes from: the swarm, off the top left.
const BOLT_FROM: Vec2 = Vec2::new(-HALF_W - 10.0, HALF_H - 20.0);

/// Link `k` of the bolt, from end to end: the bolt runs from the swarm
/// toward `target`, its head `head` (0 to 1) of the way there, kinked at
/// each joint by an amount that changes every `frame`, so it crackles.
fn bolt_link(k: usize, head: f32, target: Vec2, frame: u32) -> (Vec2, Vec2) {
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
    let road = driver::stage_road(0, &tuning);
    let plan = Plan::new(&road, &tuning);
    // Faded in by `update`, so the first frame matches the Stage's last.
    let hidden = |mut sprite: Sprite| {
        sprite.color = Color::NONE;
        sprite
    };

    // The shaft, as the flier's Transition draws it, in Cabinet 1's colours.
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
                scene.spawn((
                    Part::Streak { layer, x },
                    hidden(sprites.frame("stripe", 0, layer)),
                    Transform::from_xyz(x, y, 1.0 + layer as f32 * 0.1),
                ));
            }
            for slot in 0..BLOCK_COUNT {
                for side in [1.0, -1.0] {
                    let mut edge = sprites.sprite("shaft_wall", 0);
                    edge.flip_y = side > 0.0;
                    scene.spawn((
                        Part::Wall {
                            slot,
                            side,
                            body: false,
                        },
                        edge,
                        Transform::from_xyz(0.0, 0.0, 2.1),
                    ));
                    scene.spawn((
                        Part::Wall {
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

    // The plain: the causeway across the Salt, the parked Kestrel, the
    // horizon on its far edge. Squashed flat until the tilt.
    commands
        .spawn((
            Plain,
            Transform::from_xyz(0.0, BOTTOM, PLAIN_Z).with_scale(Vec3::new(1.0, 0.0, 1.0)),
            Visibility::Hidden,
            DespawnOnExit(Screen::CabinetTransition),
        ))
        .with_children(|plain| {
            for row in 0..STRIPS {
                for piece in RoadPiece::ALL {
                    let z = match piece.role() {
                        EXTRA => 0.1,
                        SHADE => 0.2,
                        _ => 0.3,
                    };
                    plain.spawn((
                        Part::Strip { row, piece },
                        Sprite::from_color(Color::WHITE, Vec2::ONE),
                        Transform::from_xyz(0.0, (row as f32 + 0.5) * STRIP, z),
                        Visibility::Hidden,
                    ));
                }
            }
            for _ in 0..DASHES {
                plain.spawn((
                    Part::Dash,
                    Sprite::from_color(Color::WHITE, Vec2::new(1.0, DASH_LENGTH)),
                    Transform::from_xyz(0.0, 0.0, 0.4),
                    Visibility::Hidden,
                ));
            }
            for cabinet in [0, CABINET] {
                plain.spawn((
                    Part::Kestrel(cabinet),
                    hidden(sprites.frame("c2_kestrel", cabinet, 2)),
                    Transform::from_xyz(plan.kestrel_x, 0.0, KESTREL_Z + cabinet as f32 * 0.01),
                ));
            }
            // The tail lights sit at (±3.5, −7.5) in the sprite.
            for x in [-3.5, 3.5] {
                plain.spawn((
                    Part::TailLight { x, glow: false },
                    Sprite::from_color(Color::NONE, Vec2::ONE),
                    Transform::from_xyz(0.0, 0.0, KESTREL_Z + 0.1),
                ));
                plain.spawn((
                    Part::TailLight { x, glow: true },
                    Sprite::from_color(Color::NONE, Vec2::new(3.0, 3.0)),
                    Transform::from_xyz(0.0, 0.0, KESTREL_Z + 0.05),
                ));
            }
        });

    // The horizon and the Spire, riding the plain's far edge as it unfolds.
    for col in [-1.0, 0.0, 1.0] {
        let x = col * HORIZON.x;
        commands.spawn((
            Part::Horizon { x },
            hidden(sprites.sprite("c2_horizon", 0)),
            Transform::from_xyz(x, 0.0, PLAIN_Z + 0.5),
            Visibility::Hidden,
            DespawnOnExit(Screen::CabinetTransition),
        ));
    }
    commands.spawn((
        Part::Spire,
        hidden(sprites.frame("c2_spire", 0, 0)),
        Transform::from_xyz(56.0, 0.0, PLAIN_Z + 0.4),
        Visibility::Hidden,
        DespawnOnExit(Screen::CabinetTransition),
    ));

    // The Wren, and the Hero who climbs out of it, on screen.
    commands.spawn((
        Part::Wren,
        wren_visual(&sprites),
        Transform::from_translation(from.extend(WREN_Z)),
        DespawnOnExit(Screen::CabinetTransition),
    ));
    for cabinet in [0, CABINET] {
        commands.spawn((
            Part::Hero(cabinet),
            hidden(sprites.frame("c2_hero_run", cabinet, 0)),
            Transform::from_xyz(0.0, 0.0, WREN_Z + 0.1),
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
    let (hit_at, _, _) = plan.wren(HIT, from);
    let blast = fx::blast_pieces(
        &tuning.kit.blast,
        hit_at + Vec2::new(-5.0, 2.0),
        BlastSize::Small,
        HIT,
        21,
        Debris::default(),
    );
    fx::spawn(&mut commands, &sprites, 0, None, blast, false);

    // Sparks thrown back from the Wren's belly as it skids.
    let mut sparks = Vec::new();
    for i in 0..24u32 {
        let cue = SKID.0 + 0.1 + (SKID.1 - SKID.0 - 0.2) * i as f32 / 24.0;
        let (at, _, _) = plan.wren(cue, from);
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

    // Smoke rising from the wreck, which goes where the wreck goes.
    let anchor = commands
        .spawn((
            Part::WreckAnchor,
            Transform::from_translation(plan.wreck(SKID.1).extend(WREN_Z - 0.5)),
            Visibility::default(),
            DespawnOnExit(Screen::CabinetTransition),
        ))
        .id();
    let smoke = (0..6u32)
        .map(|i| {
            fx::smoke(
                &tuning.kit.blast,
                Vec2::new(noise(i, 41) * 6.0 - 3.0, 0.0),
                SKID.1 - 0.2 + 0.35 * i as f32,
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
    caption(&subtitle(1), CABINETS[1].accent, 24.0, 1, CAPTION_2);
    commands.spawn((
        marquee(1, 0.0, 52.0, &mut images, &mut layouts),
        Caption(CAPTION_2),
    ));
    commands
        .spawn((
            marquee(0, 0.0, 40.0, &mut images, &mut layouts),
            Caption(CAPTION_1),
        ))
        .insert(MarqueeLights::already_on());

    commands.insert_resource(Salt {
        elapsed: 0.0,
        scroll: 0.0,
        from,
        plan,
        road,
        last_sound: 0.0,
    });
}

/// A caption's plate, kept in the backdrop's colour.
#[derive(Component)]
struct CaptionPlate;

/// Wraps `x` into `-half..half`.
fn wrap(x: f32, half: f32) -> f32 {
    (x + half).rem_euclid(half * 2.0) - half
}

#[allow(clippy::too_many_arguments, clippy::type_complexity)]
fn update(
    mut commands: Commands,
    time: Res<Time>,
    mut state: ResMut<Salt>,
    mut backdrop: ResMut<Backdrop>,
    mut trauma: ResMut<Trauma>,
    mut sfx: MessageWriter<PlaySfx>,
    mut roots: ParamSet<(
        Query<&mut Transform, (With<Shaft>, Without<Part>)>,
        Query<(&mut Transform, &mut Visibility), (With<Plain>, Without<Part>, Without<Caption>)>,
    )>,
    mut plates: Query<&mut Sprite, (With<CaptionPlate>, Without<Part>)>,
    mut parts: Query<(&mut Part, &mut Transform, &mut Sprite, &mut Visibility), Without<Caption>>,
    mut captions: Query<(&Caption, &mut Visibility), Without<Part>>,
    mut next: ResMut<NextState<Screen>>,
) {
    let dt = time.delta_secs();
    let before = state.elapsed;
    state.elapsed += dt;
    let t = state.elapsed;
    // The shaft scrolls past as the Wren climbs, until it is out.
    state.scroll += SCROLL_SPEED * dt;
    let plan = state.plan;
    let crossed = |cue: f32| before < cue && t >= cue;

    // Sound: the bolt's zap and the clip, the skid's scraping, the engine
    // as the Kestrel pulls away.
    if crossed(BOLT.0) {
        sfx.write(PlaySfx(Sfx::ArcZap));
    }
    if crossed(HIT) {
        sfx.write(PlaySfx(Sfx::ExplosionSmall));
        trauma.0 = trauma.0.max(0.5);
    }
    if crossed(SKID.0) {
        trauma.0 = trauma.0.max(0.35);
    }
    if SKID.contains(t) && t - state.last_sound >= 0.15 {
        state.last_sound = t;
        sfx.write(PlaySfx(Sfx::RailScrape));
    }
    if PULL.contains(t) && t - state.last_sound >= 0.1 {
        state.last_sound = t;
        let step = [Sfx::Motor1, Sfx::Motor2, Sfx::Motor3][(PULL.at(t) * 3.0) as usize % 3];
        sfx.write(PlaySfx(step));
    }

    backdrop.0 = backdrop_at(t);
    for mut sprite in &mut plates {
        sprite.color = backdrop_at(t);
    }
    for mut transform in &mut roots.p0() {
        transform.rotation = Quat::from_rotation_z(turn(t));
    }
    let tilt = tilt(t);
    for (mut transform, mut visibility) in &mut roots.p1() {
        transform.scale.y = tilt;
        visibility.set_if_neq(if tilt > 0.0 {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        });
    }

    let streak_alpha = GLIDE.at(t * 2.0) * (1.0 - BURST.at(t));
    let burst = smooth(BURST.at(t));
    let wall_y = WALL_Y + WALL_CLOSE_IN * (1.0 - ease_out(GLIDE.at(t))) + WALL_FALL_AWAY * burst;
    let period = BLOCK.x * BLOCK_COUNT as f32;
    let (wren_at, wren_angle, wren_scale) = plan.wren(t, state.from);
    let kestrel = plan.kestrel(t);
    let wreck = plan.wreck(t);
    let recolour = recolour(t);
    // The horizon rides the plain's far edge up the screen as the camera
    // tilts down, and goes over the top once the plain lies flat.
    let horizon_alpha = BURST.at(t) * (1.0 - tilt);
    let horizon_y = BOTTOM + (TOP - BOTTOM) * tilt + HORIZON.y / 2.0;
    // The plain's far edge, in the plain's own (unsquashed) space.
    let far_edge = TOP - BOTTOM;
    let camera = plan.camera(t);
    let distance_at = |y: f32| camera + (y + BOTTOM - plan.y);
    let profiles: Vec<_> = (0..STRIPS)
        .map(|row| state.road.profile(distance_at((row as f32 + 0.5) * STRIP)))
        .collect();
    let mut dash_slots = Vec::new();
    {
        let lane = state.road.lane_width();
        let first = (distance_at(0.0) / DASH_SPACING).floor() as i32;
        let last = (distance_at(far_edge) / DASH_SPACING).ceil() as i32;
        for k in first..=last {
            let d = k as f32 * DASH_SPACING;
            let y = plan.y + d - camera - BOTTOM;
            if y + DASH_LENGTH / 2.0 > far_edge {
                continue;
            }
            for (a, b) in state.road.profile(d).carriageways() {
                let count = ((b - a) / lane).round().max(1.0) as usize;
                for line in 1..count {
                    dash_slots.push(Vec2::new(a + (b - a) * line as f32 / count as f32, y));
                }
            }
        }
    }
    let mut dashes = dash_slots.into_iter();

    for (mut part, mut transform, mut sprite, mut visibility) in &mut parts {
        let mut show = true;
        match &mut *part {
            Part::Streak { layer, x } => {
                *x = wrap(*x - SCROLL_SPEED * [0.5, 1.0, 1.8][*layer] * dt, FIELD);
                transform.translation.x = x.round();
                sprite.color = Color::WHITE.with_alpha(streak_alpha);
                show = streak_alpha > 0.0;
            }
            Part::Wall { slot, side, body } => {
                let x = wrap(*slot as f32 * BLOCK.x - state.scroll, period / 2.0);
                let depth = if *body {
                    BLOCK.y + WALL_DEPTH / 2.0
                } else {
                    BLOCK.y / 2.0
                };
                transform.translation.x = x.round();
                transform.translation.y = (*side * (wall_y + depth)).round();
                show = burst < 1.0;
            }
            Part::Strip { row, piece } => {
                let (a, b) = piece.span(&profiles[*row]);
                let width = b - a;
                show = width >= 0.5;
                sprite.custom_size = Some(Vec2::new(width.round(), STRIP));
                sprite.color = role_at(piece.role(), t);
                transform.translation.x = ((a + b) / 2.0).round();
            }
            Part::Dash => match dashes.next() {
                Some(at) => {
                    transform.translation.x = at.x.round();
                    transform.translation.y = at.y.round();
                    sprite.color = role_at(BRIGHT, t);
                }
                None => show = false,
            },
            Part::Horizon { x } => {
                transform.translation.x = *x;
                transform.translation.y = horizon_y.round();
                sprite.color = Color::WHITE.with_alpha(horizon_alpha);
                show = horizon_alpha > 0.0;
            }
            Part::Spire => {
                transform.translation.y = (horizon_y + 14.0).round();
                sprite.color = Color::WHITE.with_alpha(horizon_alpha);
                show = horizon_alpha > 0.0;
            }
            Part::Kestrel(cabinet) => {
                transform.translation.y = (kestrel.y - BOTTOM).round();
                let alpha = if *cabinet == 0 {
                    1.0 - recolour
                } else {
                    recolour
                };
                sprite.color = Color::WHITE.with_alpha(alpha);
                show = alpha > 0.0;
            }
            Part::TailLight { x, glow } => {
                transform.translation.x = kestrel.x + *x;
                transform.translation.y = kestrel.y - BOTTOM - 7.5;
                let on = t >= LIGHTS;
                sprite.color = match (*glow, on) {
                    // Dark lamps until they come on.
                    (false, false) => role_at(BACKDROP, t),
                    (false, true) => Color::NONE,
                    // A flare as they light, settling to a soft glow.
                    (true, true) => {
                        let flare = (-(t - LIGHTS) * 5.0).exp();
                        role_at(WARM, t).with_alpha(0.25 + 0.5 * flare)
                    }
                    (true, false) => Color::NONE,
                };
                show = sprite.color.alpha() > 0.0;
            }
            Part::Wren => {
                transform.translation.x = wren_at.x.round();
                transform.translation.y = wren_at.y.round();
                transform.rotation = Quat::from_rotation_z(wren_angle);
                transform.scale = Vec3::splat(wren_scale);
                // Left in Cabinet 1's colours: the Wren is Cabinet 1's
                // ship, fading a little into the dusk with the recolour.
                sprite.color = Color::WHITE.mix(&role_at(SHADE, t), 0.35 * recolour);
            }
            Part::WreckAnchor => {
                transform.translation.x = wreck.x.round();
                transform.translation.y = wreck.y.round();
            }
            Part::Hero(cabinet) => match plan.hero(t) {
                Some((at, frame)) => {
                    transform.translation.x = at.x.round();
                    transform.translation.y = at.y.round();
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
                    let target = plan.wren(HIT, state.from).0;
                    let (a, b) = bolt_link(*k, smooth(BOLT.at(t)), target, (t * 30.0) as u32);
                    let middle = (a + b) / 2.0;
                    let along = b - a;
                    transform.translation.x = middle.x.round();
                    transform.translation.y = middle.y.round();
                    transform.rotation = Quat::from_rotation_z(along.y.atan2(along.x));
                    sprite.custom_size = Some(Vec2::new(along.length() + 1.0, 2.0));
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

/// Whether this 1 → 2 Transition plays: into Cabinet 2 with the driver on.
fn into_the_driver(session: Res<crate::run::Session>, tuning: Option<Res<Tuning>>) -> bool {
    session.cabinet == CABINET && driver::driver_on(tuning)
}

pub(super) struct SaltPlugin;

impl Plugin for SaltPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            OnEnter(Screen::CabinetTransition),
            spawn.run_if(into_the_driver),
        )
        .add_systems(
            Update,
            update
                .run_if(in_state(Screen::CabinetTransition))
                .run_if(resource_exists::<Salt>),
        )
        .add_systems(
            OnExit(Screen::CabinetTransition),
            |mut commands: Commands| {
                commands.remove_resource::<Salt>();
            },
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn plan() -> (Plan, Road, Tuning) {
        let tuning = Tuning::default();
        let road = driver::stage_road(0, &tuning);
        (Plan::new(&road, &tuning), road, tuning)
    }

    #[test]
    fn the_view_flies_brakes_waits_then_pulls_away_to_the_start_line() {
        let (plan, _, _) = plan();
        assert!((plan.camera(SECONDS) - 0.0).abs() < 1e-3, "at the line");
        assert_eq!(plan.camera(SKID.1), plan.parked());
        assert_eq!(plan.camera(PULL.0), plan.parked());
        let mut last = f32::MIN;
        for i in 0..=300 {
            let c = plan.camera(i as f32 * SECONDS / 300.0);
            assert!(c >= last - 1e-3, "only ever forward");
            last = c;
        }
        // No jumps: it slides into the skid at flying speed.
        let e = 1e-3;
        let speed = |t: f32| (plan.camera(t + e) - plan.camera(t - e)) / (2.0 * e);
        assert!((speed(SKID.0) - AIR_SPEED).abs() < 1.0);
        assert!(speed(SKID.1).abs() < 1.0);
        // And reaches cruise speed at the line, as play starts it.
        let end = (plan.camera(SECONDS) - plan.camera(SECONDS - e)) / e;
        assert!((end - plan.cruise).abs() < 1.0, "{end}");
    }

    #[test]
    fn the_kestrel_ends_where_stage_1_starts_it() {
        let (plan, road, tuning) = plan();
        let at = plan.kestrel(SECONDS);
        assert_eq!(at.x, road.middle_lane_x(0.0));
        assert!((at.y - tuning.driver.camera.y_cruise).abs() < 1e-3);
        // Parked on screen while the Hero changes cars.
        assert!((plan.kestrel(RUN.0).y - plan.y).abs() < 1e-3);
        // Coming down from the top of the screen as the Wren skids in.
        assert!(plan.kestrel(SKID.0).y > TOP);
    }

    #[test]
    fn the_wreck_lies_on_the_causeway_clear_of_the_kestrel() {
        let (plan, road, _) = plan();
        let p = road.profile(plan.parked());
        assert!(p.asphalt.0 + 8.0 < plan.wreck_x && plan.wreck_x < plan.kestrel_x - 16.0);
        let (at, _, scale) = plan.wren(RUN.0, Vec2::ZERO);
        assert!(at.distance(plan.wreck(RUN.0)) < 1e-3);
        assert_eq!(scale, 1.0);
        // And it drops away behind as the Kestrel pulls off.
        let (gone, _, _) = plan.wren(SECONDS, Vec2::ZERO);
        assert!(gone.y < plan.y - 60.0, "{gone}");
    }

    #[test]
    fn the_wren_starts_where_stage_1_2_left_it_and_climbs_the_shaft() {
        let (plan, _, _) = plan();
        let from = Vec2::new(30.0, -50.0);
        let (at, angle, scale) = plan.wren(0.0, from);
        assert_eq!((at, angle, scale), (from, 0.0, 1.0));
        // Climbing the shaft after the turn, nose up the screen.
        let (at, angle, _) = plan.wren(BURST.0, from);
        assert!(at.distance(Vec2::new(0.0, -80.0)) < 1e-3, "{at}");
        assert!((angle - FRAC_PI_2).abs() < 1e-3);
        // High over the plain as the bolt comes.
        let (at, _, scale) = plan.wren(HIT, from);
        assert!(at.y > plan.y + AIR_HEIGHT - 1.0 && scale > 1.2);
    }

    #[test]
    fn the_hero_runs_from_the_wreck_into_the_kestrel() {
        let (plan, _, _) = plan();
        assert!(plan.hero(SKID.1).is_none() && plan.hero(PULL.0).is_none());
        let (start, frame) = plan.hero(RUN.0).unwrap();
        assert!(start.x < plan.kestrel_x - 10.0 && frame == 0);
        let (end, frame) = plan.hero(RUN.1 - 0.01).unwrap();
        assert!((end.x - plan.kestrel_x).abs() < 6.0);
        assert_eq!(frame, GET_IN_FRAME);
    }

    #[test]
    fn the_bolt_is_one_unbroken_line_that_ends_on_the_wren() {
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
    fn the_tilt_unfolds_the_plain_and_the_colours_change_after_the_landing() {
        assert_eq!(tilt(BURST.0 - 0.1), 0.0);
        assert_eq!(tilt(TILT.1), 1.0);
        assert_eq!(backdrop_at(RUN.1 - 0.2), CABINETS[0].backdrop);
        assert_eq!(backdrop_at(SECONDS), CABINETS[1].backdrop);
        assert_eq!(role_at(SHADE, SECONDS), PALETTES[CABINET].color(SHADE));
    }
}
