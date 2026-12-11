//! The 2 → 3 Cabinet Transition out of HEADLONG, the top-down driver, which
//! plays while HEADLONG is still Cabinet 2 (GROUND FAULT's is
//! [`shortout`](super::shortout), which shares the side-on Sink below;
//! #233 slice H removes the road half of this file): past
//! the finish gantry on the lip of the Sink, the road cracks Volt and a
//! Root bursts through under the Kestrel. The Kestrel flips and the Hero is
//! thrown clear as the car tumbles over the lip. The camera tilts back from
//! overhead to side-on, mirroring 1 → 2, and drops down the Sink: the
//! Kestrel crashes and burns on the shaft floor, and the Hero slides down
//! the spoil wall after it and lands on foot at Field 1-1's entry
//! (`docs/cabinets/2-driver.md`, "Premise"). 6.5 seconds; the spans are the
//! constants below:
//!
//! - [`CRACK`]: the road as play left it, the finish gantry dropping away
//!   behind. The Kestrel rolls on, slowing, as cracks glow Volt across its
//!   lane ahead. HEADLONG's lit marquee over "CLEAR!" ([`CAPTION_1`]).
//! - [`ROOT`]: the Root bursts up under the Kestrel ([`Sfx::RootBurst`]),
//!   with a small Blast and a shake.
//! - [`FLIP`]: the Kestrel is thrown up, nearer the camera, rolling over
//!   and spinning out over the open edge, above the Sink. In [`THROWN`] the
//!   Hero is flung clear onto the road.
//! - [`TILT`]: the camera tilts from overhead to side-on: the road folds
//!   down into the bottom of the screen and the Sink stands up out of it,
//!   the Hero on its lip and the Kestrel in the air over the shaft. The
//!   colours turn to Cabinet 3's.
//! - [`DROP`]: the view drops down the Sink, the Hero sliding down the
//!   spoil wall beside it. At [`CRASH`] the Kestrel hits the shaft floor
//!   where Field 1-1 has its wreck: a large Blast, debris and a big shake,
//!   then smoke.
//! - [`LAND`]: the Hero hops off the foot of the wall onto the shaft floor
//!   where play starts, kicking up dust. "UNDERFIELD / CABINET 3
//!   DIG-AND-TRAP TUNNELER" ([`CAPTION_2`]).
//!
//! Then Cabinet 3's Stage Card. A music sting, [`Song::BailOut`], runs
//! under it.
//!
//! **Two views.** The overhead road is play's own ([`view::spawn_road`],
//! [`view::draw_road`]), driven by a [`RoadCamera`] and folded toward the
//! bottom of the screen by the tilt. The side-on Sink is Field 1-1 as play
//! draws it, with the spoil walls above it, all in the Field's own space,
//! standing up from the bottom by the tilt and rising by the drop. The
//! Kestrel and the Hero are drawn in screen space and move from one view
//! into the other.

use std::f32::consts::{PI, TAU};

use bevy::color::Mix;
use bevy::prelude::*;

use super::fx::{self, Debris, Trauma};
use super::{CLEARED, Span, marquee, noise, subtitle};
use crate::audio::{PlaySfx, Sfx, Song, TransitionMusic};
use crate::cabinets::CABINETS;
use crate::cabinets::driver::drive::Car;
use crate::cabinets::driver::road::Road;
use crate::cabinets::driver::view::{self, RoadArt, RoadView};
use crate::cabinets::driver::{self, KestrelLastSeen, RoadCamera, RoadPos};
use crate::cabinets::tunneler;
use crate::cabinets::tunneler::field::{Field, cell_center};
use crate::cabinets::tunneler::view::{self as field_view, FieldRoot, Wreck};
use crate::display::Backdrop;
use crate::flow::{CardReason, Screen};
use crate::font::{CELL_H, CELL_W, PixelText, text_at};
use crate::kit::BlastSize;
use crate::presentation::marquee::MarqueeLights;
use crate::sprites::Sprites;
use crate::sprites::palette::{BACKDROP, FILL, PALETTES, SHADE};
use crate::tuning::Tuning;

/// Length of the whole sequence, in seconds.
pub(super) const SECONDS: f32 = 6.5;
pub(super) const CRACK: Span = Span(0.2, ROOT);
/// When the Root bursts up under the Kestrel.
pub(super) const ROOT: f32 = 0.9;
pub(super) const FLIP: Span = Span(ROOT, 2.1);
pub(super) const THROWN: Span = Span(1.0, 1.8);
pub(super) const TILT: Span = Span(2.0, 3.0);
pub(super) const DROP: Span = Span(3.0, 4.8);
/// When the Kestrel hits the shaft floor.
pub(super) const CRASH: f32 = 3.9;
pub(super) const LAND: Span = Span(4.3, 4.8);
pub(super) const CAPTION_1: Span = Span(0.1, 1.6);
pub(super) const CAPTION_2: Span = Span(4.8, SECONDS);

// The order the beats rely on, checked when compiling: the cracks glow
// before the Root, the Hero is thrown while the car is in the air, the
// camera tilts once both are off the road and drops once it is side-on,
// the crash comes mid-drop, the Hero lands as the drop ends, and the
// captions never meet.
const _: () = assert!(CRACK.1 == ROOT && FLIP.0 == ROOT && THROWN.0 > ROOT);
const _: () = assert!(THROWN.1 <= TILT.0 && TILT.0 < FLIP.1 && TILT.1 == DROP.0);
const _: () = assert!(CRASH > DROP.0 + 0.5 && CRASH < DROP.1);
const _: () = assert!(LAND.0 > CRASH && LAND.1 == DROP.1);
const _: () = assert!(CAPTION_1.1 <= TILT.0 && CAPTION_2.0 >= LAND.1 && CAPTION_2.1 >= SECONDS);

/// The play area's bottom: the road folds into it, the Sink stands up out
/// of it.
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
/// The road bed on top of the lip, and its rim of fire-lit soil.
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
/// The Kestrel in the air over the Sink once the view is side-on.
const OVER_SINK: Vec2 = Vec2::new(36.0, 70.0);
/// How far past the open edge the Kestrel is thrown, and how much nearer
/// the camera it looks at the top of the throw.
const THROW: Vec2 = Vec2::new(56.0, 70.0);
const AIR_SCALE: f32 = 1.7;
/// Its turns about its long axis while flipping, and in the plane of the
/// screen from the Root to the crash.
const ROLLS: f32 = 1.5;
const SPINS: f32 = 2.25;
/// Where the Hero lands on the road, from the Kestrel where it was thrown.
const HERO_THROWN_TO: Vec2 = Vec2::new(-30.0, 20.0);
/// The Sink seen from above: the pit beyond the road's open edge, from a
/// gap past the asphalt across to the screen's right edge, and its rim.
const PIT_GAP: f32 = 16.0;
const PIT_FROM: f32 = -240.0;
const PIT_LENGTH: f32 = 1400.0;
const RIM_STEP: f32 = 6.0;
/// The slowest the view rolls on as the Transition opens, px/s.
const MIN_SPEED: f32 = 90.0;
/// Smoke the falling Kestrel trails, and smoke off the wreck after.
const TRAIL_EVERY: f32 = 0.1;
const WRECK_SMOKE_EVERY: f32 = 0.3;
/// Dust off the Hero's slide: a puff every this many seconds.
pub(super) const SLIDE_DUST_EVERY: f32 = 0.12;
const ROOT_SHAKE: f32 = 0.5;
const CRASH_SHAKE: f32 = 0.85;
pub(super) const DEBRIS_G: f32 = 280.0;

/// Draw order.
const PIT_Z: f32 = -0.8;
const ROOT_Z: f32 = 2.5;
const KESTREL_Z: f32 = 6.0;
const HERO_Z: f32 = 6.5;
const WALL_Z: f32 = 0.6;

fn smooth(x: f32) -> f32 {
    x * x * (3.0 - 2.0 * x)
}

fn ease_out(x: f32) -> f32 {
    1.0 - (1.0 - x).powi(3)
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

/// The fixed numbers of one run of the sequence, from where play left the
/// Kestrel.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Plan {
    /// The Kestrel's distance along the road, its x and height on screen,
    /// and its speed as play left it.
    distance: f32,
    x: f32,
    y: f32,
    speed: f32,
    /// The road's open edge beside the Kestrel, where the Sink begins.
    edge: f32,
    /// Where play starts the Hero on Field 1-1.
    land: Vec2,
}

impl Plan {
    fn new(car: Car, road: &Road, tuning: &Tuning, land: Vec2) -> Self {
        let k = &tuning.driver.kestrel;
        Self {
            distance: car.distance,
            x: car.x,
            y: car.screen_y,
            speed: car.speed.clamp(MIN_SPEED, k.top_speed),
            edge: road.profile(car.distance).asphalt.1,
            land,
        }
    }

    /// The Kestrel as play left it, or crossing the finish in the middle
    /// lane at cruise when it never drove there (a debug jump or a test).
    fn start(last: &KestrelLastSeen, road: &Road, tuning: &Tuning) -> Car {
        match last.0 {
            Some(car) if car.distance >= road.finish - 1.0 => car,
            _ => {
                let mut car =
                    Car::new(road.finish, road.middle_lane_x(road.finish), &tuning.driver);
                car.speed = tuning.driver.kestrel.cruise_speed;
                car
            }
        }
    }

    /// Where the overhead view is along the road: rolling on at the
    /// Kestrel's speed and slowing evenly to a stop as the tilt starts.
    pub(super) fn camera(&self, t: f32) -> f32 {
        let s = t.clamp(0.0, TILT.0);
        self.distance + self.speed * s - 0.5 * self.speed / TILT.0 * s * s
    }

    /// Screen y of a road distance at `t`, overhead.
    fn road_y(&self, distance: f32, t: f32) -> f32 {
        self.y + distance - self.camera(t)
    }

    /// Where the Root bursts up: under the Kestrel at [`ROOT`].
    pub(super) fn root(&self) -> Vec2 {
        Vec2::new(self.x, self.camera(ROOT))
    }

    /// The Kestrel on screen: where, its spin, its roll (as a factor across
    /// its width: 1 wheels down, −1 on its roof) and its scale. It drives
    /// until the Root, is thrown up and over the open edge, hangs over the
    /// Sink as the camera tilts, then falls onto the wreck's spot.
    pub(super) fn kestrel(&self, t: f32) -> (Vec2, f32, f32, f32) {
        let on_road = Vec2::new(self.x, self.y);
        if t < ROOT {
            return (on_road, 0.0, 1.0, 1.0);
        }
        let spin = -SPINS * TAU * (t.min(CRASH) - ROOT) / (CRASH - ROOT);
        let k = FLIP.at(t);
        let roll = (ROLLS * TAU * ease_out(k)).cos();
        let thrown = Vec2::new(self.edge + THROW.x, self.y + THROW.y);
        let mut at = on_road.lerp(thrown, ease_out(k));
        let mut scale = 1.0 + (AIR_SCALE - 1.0) * (PI * k / 2.0).sin();
        // Into the side-on view, over the Sink.
        let side = tilt(t);
        at = at.lerp(OVER_SINK, side);
        scale += (1.0 - scale) * side;
        // Falling, faster and faster, onto the wreck's spot.
        let f = Span(DROP.0, CRASH).at(t);
        if f > 0.0 {
            let wreck = field_view::WRECK_CENTRE - Vec2::Y * DROP_BY;
            at = Vec2::new(
                OVER_SINK.x + (wreck.x - OVER_SINK.x) * smooth(f),
                OVER_SINK.y + (wreck.y - OVER_SINK.y) * f * f,
            ) + Vec2::Y * dropped(t);
        }
        (at, spin, roll, scale)
    }

    /// The Hero on screen, from the Kestrel being thrown until it stands
    /// where play starts: where, how much it leans, and how far into the
    /// side-on view it is (0 the driver's tiny Hero from above, 1
    /// UNDERFIELD's). `None` while it is in the car.
    pub(super) fn hero(&self, t: f32) -> Option<(Vec2, f32, f32)> {
        if t < THROWN.0 {
            return None;
        }
        // Flung clear onto the road, which rolls on under it.
        let from = self.kestrel(THROWN.0).0;
        let lands = self.camera(THROWN.0) + HERO_THROWN_TO.y;
        let on_road = Vec2::new(from.x + HERO_THROWN_TO.x, self.road_y(lands, t));
        let k = THROWN.at(t);
        let mut at = from.lerp(on_road, ease_out(k));
        let mut lean = -2.0 * TAU * ease_out(k);
        // On the lip as the Sink stands up.
        let side = tilt(t);
        let on_lip = Vec2::new(HERO_ON_LIP_X, side_y(LIP_Y + DIGGER_H / 2.0, t));
        at = at.lerp(on_lip, side);
        lean *= 1.0 - side;
        if t >= DROP.0 {
            (at, lean) = down_the_wall(t, self.land);
        }
        Some((at, lean, side))
    }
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
    // The road bed along the top of each lip.
    let bed = PALETTES[driver::CABINET].color(SHADE);
    block(-170.0, LEFT_LIP_X, LIP_Y, LIP_Y + BED, bed, WALL_Z + 0.02);
    block(RIGHT_LIP_X, 170.0, LIP_Y, LIP_Y + BED, bed, WALL_Z + 0.02);
    floor
}

#[derive(Resource)]
struct Flip {
    elapsed: f32,
    plan: Plan,
    /// The last time a slide scrape was sent.
    last_scrape: f32,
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

/// The Sink seen from overhead, past the open edge.
#[derive(Component)]
struct Pit {
    width: f32,
}

#[derive(Component)]
enum Part {
    /// The cracks before the Root.
    Crack,
    Root,
    Kestrel,
    /// The Hero, from above (0) or side-on (1).
    Hero(usize),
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
    last_seen: Res<KestrelLastSeen>,
    mut backdrop: ResMut<Backdrop>,
    mut music: ResMut<TransitionMusic>,
    mut images: ResMut<Assets<Image>>,
    mut layouts: ResMut<Assets<TextureAtlasLayout>>,
) {
    backdrop.0 = backdrop_at(0.0);
    music.0 = Some(Song::BailOut);

    // Field 1-1, where the Hero lands, and the Sink's walls above it.
    let spec = tunneler::stage(0);
    let field = Field::parse(&spec.fields[0]).expect("Stage files are checked by the tests");
    let land = cell_center(field.entry);
    let road = driver::stage_road(1, &tuning);
    let car = Plan::start(&last_seen, &road, &tuning);
    let plan = Plan::new(car, &road, &tuning, land);

    // The road as play left it, drawn by play's own code.
    view::spawn_road(
        &mut commands,
        &road,
        1,
        &sprites,
        &mut images,
        &tuning,
        Screen::CabinetTransition,
    );
    commands.insert_resource(RoadCamera {
        distance: plan.camera(0.0),
        screen_y: plan.y,
    });
    // The Sink beyond the open edge, and its crumbling rim.
    let pit_x0 = plan.edge + PIT_GAP;
    let pit = PALETTES[driver::CABINET]
        .color(BACKDROP)
        .mix(&Color::BLACK, 0.5);
    let pit_width = 170.0 - pit_x0;
    commands.spawn((
        Pit { width: pit_width },
        Sprite::from_color(pit, Vec2::new(pit_width, PIT_LENGTH)),
        RoadPos {
            distance: plan.distance + PIT_FROM + PIT_LENGTH / 2.0,
            x: pit_x0 + pit_width / 2.0,
        },
        Transform::from_xyz(0.0, 0.0, PIT_Z),
        RoadView,
        DespawnOnExit(Screen::CabinetTransition),
    ));
    let rim = PALETTES[driver::CABINET].color(crate::sprites::palette::EXTRA);
    for i in 0..(PIT_LENGTH / RIM_STEP) as u32 {
        let width = 2.0 + (noise(i, 61) * 4.0).floor();
        commands.spawn((
            Sprite::from_color(rim, Vec2::new(width, RIM_STEP)),
            RoadPos {
                distance: plan.distance + PIT_FROM + (i as f32 + 0.5) * RIM_STEP,
                x: pit_x0 + width / 2.0 - 1.0,
            },
            Transform::from_xyz(0.0, 0.0, PIT_Z + 0.1),
            RoadView,
            DespawnOnExit(Screen::CabinetTransition),
        ));
    }
    let root = plan.root();
    let on_road = RoadPos {
        distance: root.y,
        x: root.x,
    };
    let mut crack = sprites.frame("c2_root_crack", driver::CABINET, 0);
    crack.color = Color::NONE;
    commands.spawn((
        Part::Crack,
        crack,
        on_road,
        Transform::from_xyz(0.0, 0.0, ROOT_Z),
        RoadView,
        DespawnOnExit(Screen::CabinetTransition),
    ));
    let mut root_sprite = sprites.frame("c2_root", driver::CABINET, 0);
    root_sprite.color = Color::NONE;
    commands.spawn((
        Part::Root,
        root_sprite,
        on_road,
        Transform::from_xyz(0.0, 0.0, ROOT_Z + 0.1),
        RoadView,
        DespawnOnExit(Screen::CabinetTransition),
    ));
    commands.insert_resource(road);

    // The Sink side-on: Field 1-1 as play draws it, its wreck hidden until
    // the crash, with the spoil walls standing on its top.
    let floor = spawn_sink(&mut commands, &sprites, &tuning, &field);

    // The crash, in the Field's space, and the falling Kestrel's smoke.
    let b = &tuning.kit.blast;
    let mut crash = fx::blast_pieces(
        b,
        field_view::WRECK_CENTRE,
        BlastSize::Large,
        CRASH,
        34,
        Debris {
            gravity: DEBRIS_G,
            floor: Some(FLOOR_Y),
        },
    );
    let mut cue = CRASH + 0.35;
    while cue < SECONDS {
        let n = (cue * 10.0) as u32;
        let at = field_view::WRECK_CENTRE + Vec2::new(noise(n, 5) * 24.0 - 12.0, 4.0);
        crash.push(fx::smoke(b, at, cue, Vec2::new(4.0, 2.0 * b.smoke_speed)));
        cue += WRECK_SMOKE_EVERY;
    }
    let mut cue = DROP.0 + TRAIL_EVERY;
    while cue < CRASH {
        let (at, _, _, _) = plan.kestrel(cue);
        let world = at + Vec2::Y * (DROP_BY - dropped(cue));
        crash.push(fx::smoke(b, world, cue, Vec2::new(0.0, b.smoke_speed)));
        cue += TRAIL_EVERY;
    }
    // Dust off the Hero's slide, and either side of its feet as it lands.
    let mut cue = DROP.0 + SLIDE_DUST_EVERY;
    while cue < LAND.0 {
        let (at, _, _) = plan.hero(cue).expect("the Hero is out by the drop");
        let world = at + Vec2::Y * (DROP_BY - dropped(cue));
        let feet = world - Vec2::new(2.0, DIGGER_H / 2.0 - 2.0);
        crash.push(fx::puff(
            "c3_dust",
            3,
            feet,
            cue,
            0.09,
            Vec2::new(-6.0, 10.0),
        ));
        cue += SLIDE_DUST_EVERY;
    }
    fx::spawn(
        &mut commands,
        &sprites,
        tunneler::CABINET,
        Some(floor),
        crash,
        false,
    );
    let feet = land - Vec2::Y * (DIGGER_H / 2.0 - 3.0);
    for (side, flip) in [(-1.0, true), (1.0, false)] {
        let puff = fx::puff(
            "c3_dust",
            3,
            feet + Vec2::X * 7.0 * side,
            LAND.1 - 0.05,
            0.09,
            Vec2::new(14.0 * side, 2.0),
        );
        fx::spawn(
            &mut commands,
            &sprites,
            tunneler::CABINET,
            Some(floor),
            vec![puff],
            flip,
        );
    }
    // The Root's burst: a small Blast under the Kestrel.
    let burst = fx::blast_pieces(
        b,
        Vec2::new(plan.x, plan.y),
        BlastSize::Small,
        ROOT,
        21,
        Debris::default(),
    );
    fx::spawn(&mut commands, &sprites, driver::CABINET, None, burst, false);

    // The Kestrel and the Hero, in screen space.
    commands.spawn((
        Part::Kestrel,
        sprites.frame("c2_kestrel", driver::CABINET, 2),
        Transform::from_xyz(plan.x, plan.y, KESTREL_Z),
        DespawnOnExit(Screen::CabinetTransition),
    ));
    for (view, sprite) in [
        sprites.frame("c2_hero_run", driver::CABINET, 3),
        sprites.frame("c3_digger", tunneler::CABINET, 0),
    ]
    .into_iter()
    .enumerate()
    {
        commands.spawn((
            Part::Hero(view),
            sprite,
            Transform::from_xyz(0.0, 0.0, HERO_Z),
            Visibility::Hidden,
            DespawnOnExit(Screen::CabinetTransition),
        ));
    }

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
    caption(CLEARED, CABINETS[1].accent, 22.0, 2, CAPTION_1);
    caption(&subtitle(2), CABINETS[2].accent, 24.0, 1, CAPTION_2);
    commands.spawn((
        marquee(2, 0.0, 52.0, &mut images, &mut layouts),
        Caption(CAPTION_2),
    ));
    commands
        .spawn((
            marquee(1, 0.0, 52.0, &mut images, &mut layouts),
            Caption(CAPTION_1),
        ))
        .insert(MarqueeLights::already_on());

    commands.insert_resource(Flip {
        elapsed: 0.0,
        plan,
        last_scrape: 0.0,
    });
}

#[allow(clippy::too_many_arguments, clippy::type_complexity)]
fn update(
    mut commands: Commands,
    time: Res<Time>,
    mut state: ResMut<Flip>,
    mut camera: ResMut<RoadCamera>,
    mut backdrop: ResMut<Backdrop>,
    mut trauma: ResMut<Trauma>,
    mut sfx: MessageWriter<PlaySfx>,
    mut sink: Query<&mut Transform, (With<Sink>, Without<Part>)>,
    mut wreck: Query<&mut Visibility, (With<Wreck>, Without<Part>, Without<Caption>)>,
    mut parts: Query<(&Part, &mut Transform, &mut Sprite, &mut Visibility), Without<Caption>>,
    mut plates: Query<&mut Sprite, (With<CaptionPlate>, Without<Part>)>,
    mut captions: Query<(&Caption, &mut Visibility), (Without<Part>, Without<Wreck>)>,
    mut next: ResMut<NextState<Screen>>,
) {
    let before = state.elapsed;
    state.elapsed += time.delta_secs();
    let t = state.elapsed;
    let plan = state.plan;
    let crossed = |cue: f32| before < cue && t >= cue;

    if crossed(CRACK.0) {
        sfx.write(PlaySfx(Sfx::RootRumble));
    }
    if crossed(ROOT) {
        sfx.write(PlaySfx(Sfx::RootBurst));
        trauma.0 = trauma.0.max(ROOT_SHAKE);
    }
    if crossed(THROWN.1) {
        sfx.write(PlaySfx(Sfx::Bump));
    }
    if crossed(CRASH) {
        sfx.write(PlaySfx(Sfx::ExplosionLarge));
        trauma.0 = (trauma.0 + CRASH_SHAKE).min(1.0);
    }
    if Span(DROP.0, LAND.0).contains(t) && t - state.last_scrape >= 0.15 {
        state.last_scrape = t;
        sfx.write(PlaySfx(Sfx::DigRubble));
    }
    if crossed(LAND.1) {
        sfx.write(PlaySfx(Sfx::Land));
    }

    backdrop.0 = backdrop_at(t);
    for mut sprite in &mut plates {
        sprite.color = backdrop_at(t);
    }
    *camera = RoadCamera {
        distance: plan.camera(t),
        screen_y: plan.y,
    };
    for mut transform in &mut sink {
        stand_sink(t, &mut transform);
    }
    for mut visibility in &mut wreck {
        visibility.set_if_neq(if t >= CRASH {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        });
    }

    let (kestrel_at, spin, roll, scale) = plan.kestrel(t);
    let hero = plan.hero(t);
    for (part, mut transform, mut sprite, mut visibility) in &mut parts {
        let show;
        match part {
            Part::Crack => {
                // Dim, then glowing, flickering faster as the Root comes.
                let glow = CRACK.at(t);
                let lit = ((t * (6.0 + 14.0 * glow)) as u32).is_multiple_of(2);
                if let Some(atlas) = &mut sprite.texture_atlas {
                    atlas.index = usize::from(lit && glow > 0.3);
                }
                sprite.color = Color::WHITE.with_alpha(f32::from(CRACK.contains(t)));
                show = CRACK.contains(t);
            }
            Part::Root => {
                show = t >= ROOT;
                // Bursting up, then standing and pulsing.
                let s = t - ROOT;
                let frame = if s < 0.24 {
                    (s / 0.08) as usize
                } else {
                    3 + ((s / 0.15) as usize % 2)
                };
                if let Some(atlas) = &mut sprite.texture_atlas {
                    atlas.index = frame.min(4);
                }
                sprite.color = Color::WHITE;
            }
            Part::Kestrel => {
                transform.translation.x = kestrel_at.x.round();
                transform.translation.y = kestrel_at.y.round();
                transform.rotation = Quat::from_rotation_z(spin);
                // Rolling over: squashed across its width, darker on its
                // underside.
                let across = roll.abs().max(0.15);
                transform.scale = Vec3::new(scale * across, scale, 1.0);
                sprite.flip_x = roll < 0.0;
                sprite.color = if roll < 0.0 {
                    Color::srgb(0.6, 0.55, 0.65)
                } else {
                    Color::WHITE
                };
                show = t < CRASH;
            }
            Part::Hero(view) => match hero {
                Some((at, lean, side)) => {
                    transform.translation.x = at.x.round();
                    transform.translation.y = at.y.round();
                    transform.rotation = Quat::from_rotation_z(lean);
                    let alpha = if *view == 0 { 1.0 - side } else { side };
                    sprite.color = Color::WHITE.with_alpha(alpha);
                    show = alpha > 0.0;
                    if *view == 0 {
                        // Tumbling through the air, then up on its feet.
                        let frame = if t < THROWN.1 { 3 } else { 0 };
                        if let Some(atlas) = &mut sprite.texture_atlas {
                            atlas.index = frame;
                        }
                        let air = (PI * THROWN.at(t)).sin();
                        transform.scale = Vec3::splat(1.0 + 0.8 * air);
                    }
                }
                None => show = false,
            },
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

/// Folds the overhead road (as play's drawing just placed it) down into
/// the bottom of the screen as the camera tilts.
fn fold_road(
    state: Res<Flip>,
    mut road: Query<(&mut Transform, Option<&mut Sprite>, Option<&Pit>), With<RoadView>>,
) {
    let open = 1.0 - tilt(state.elapsed);
    for (mut transform, sprite, pit) in &mut road {
        let mut y = transform.translation.y;
        // Only what is on screen folds down into view: the pit is cut to
        // the play area, and anything centred past its top is dropped.
        if let (Some(pit), Some(mut sprite)) = (pit, sprite) {
            let (lo, hi) = clip_to_play(y, PIT_LENGTH);
            sprite.custom_size = Some(Vec2::new(pit.width, hi - lo));
            y = (lo + hi) / 2.0;
        }
        transform.translation.y = fold_y(y, open);
        transform.scale.y = if y > view::TOP { 0.0 } else { open };
    }
}

/// The part of a span `length` tall centred on `y` inside the play area.
fn clip_to_play(y: f32, length: f32) -> (f32, f32) {
    let lo = (y - length / 2.0).clamp(BOTTOM, view::TOP);
    let hi = (y + length / 2.0).clamp(BOTTOM, view::TOP);
    (lo, hi)
}

pub(super) struct FlipPlugin;

impl Plugin for FlipPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            OnEnter(Screen::CabinetTransition),
            spawn
                .run_if(super::into_cabinet_3)
                .run_if(crate::cabinets::maze::headlong_on),
        )
        .add_systems(
            Update,
            (
                update,
                view::place_on_road,
                view::draw_road,
                view::draw_roadside,
                fold_road,
            )
                .chain()
                .run_if(in_state(Screen::CabinetTransition))
                .run_if(resource_exists::<Flip>),
        )
        .add_systems(
            OnExit(Screen::CabinetTransition),
            |mut commands: Commands| {
                commands.remove_resource::<Flip>();
                commands.remove_resource::<Road>();
                commands.remove_resource::<RoadCamera>();
                commands.remove_resource::<RoadArt>();
            },
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::display::{HALF_H, HALF_W};

    fn plan_from(car: Option<Car>) -> (Plan, Road, Tuning) {
        let tuning = Tuning::default();
        let road = driver::stage_road(1, &tuning);
        let spec = tunneler::stage(0);
        let field = Field::parse(&spec.fields[0]).unwrap();
        let start = Plan::start(&KestrelLastSeen(car), &road, &tuning);
        (
            Plan::new(start, &road, &tuning, cell_center(field.entry)),
            road,
            tuning,
        )
    }

    fn plan() -> Plan {
        plan_from(None).0
    }

    #[test]
    fn it_starts_where_play_left_the_kestrel() {
        let tuning = Tuning::default();
        let road = driver::stage_road(1, &tuning);
        let mut car = Car::new(road.finish + 3.0, -20.0, &tuning.driver);
        car.speed = 200.0;
        car.screen_y = -80.0;
        let (plan, _, _) = plan_from(Some(car));
        let (at, spin, roll, scale) = plan.kestrel(0.0);
        assert_eq!(at, Vec2::new(-20.0, -80.0));
        assert_eq!((spin, roll, scale), (0.0, 1.0, 1.0));
        assert_eq!(plan.camera(0.0), road.finish + 3.0);
        // Rolling on at its speed as the Transition opens.
        let e = 1e-3;
        let speed = (plan.camera(e) - plan.camera(0.0)) / e;
        assert!((speed - 200.0).abs() < 1.0, "{speed}");
        // A Kestrel from before the finish (another Run) is not used.
        let mut early = car;
        early.distance = 1000.0;
        let (plan, road, tuning) = plan_from(Some(early));
        assert_eq!(plan.camera(0.0), road.finish);
        assert_eq!(plan.x, road.middle_lane_x(road.finish));
        assert_eq!(plan.y, tuning.driver.camera.y_cruise);
    }

    #[test]
    fn the_road_rolls_on_slowing_to_a_stop_as_the_camera_tilts() {
        let plan = plan();
        let mut last = f32::MIN;
        for i in 0..=100 {
            let c = plan.camera(i as f32 * SECONDS / 100.0);
            assert!(c >= last, "only ever forward");
            last = c;
        }
        assert_eq!(plan.camera(TILT.0), plan.camera(SECONDS));
    }

    #[test]
    fn the_root_bursts_under_the_kestrel_on_the_lip_of_the_sink() {
        let (plan, road, _) = plan_from(None);
        let root = plan.root();
        assert_eq!(root.x, plan.x);
        assert!(root.y > road.finish, "past the finish gantry");
        // The road has an open edge there, on the right: the Sink's lip.
        let p = road.profile(root.y);
        assert_eq!(p.edges.1, driver::road::Edge::Open);
        // Under the Kestrel, on screen, when it bursts.
        assert!((plan.road_y(root.y, ROOT) - plan.kestrel(ROOT).0.y).abs() < 1e-3);
    }

    #[test]
    fn the_kestrel_flips_over_the_edge_then_falls_onto_the_wreck() {
        let plan = plan();
        // Thrown out over the Sink, nearer the camera, on its roof.
        let (at, _, roll, scale) = plan.kestrel(FLIP.1);
        assert!(at.x > plan.edge + PIT_GAP, "{at}");
        assert!(scale > 1.5);
        assert!(roll < -0.99, "on its roof: {roll}");
        // Over the Sink once side-on.
        let (at, _, _, scale) = plan.kestrel(DROP.0);
        assert_eq!((at, scale), (OVER_SINK, 1.0));
        // It falls, never climbing, and lands on the wreck's spot.
        let mut last = f32::MAX;
        for i in 0..=50 {
            let t = DROP.0 + (CRASH - DROP.0) * i as f32 / 50.0;
            let world = plan.kestrel(t).0.y - dropped(t);
            assert!(world <= last + 1e-3, "at {t}");
            last = world;
        }
        let (at, _, _, _) = plan.kestrel(CRASH);
        let wreck = field_view::WRECK_CENTRE + Vec2::Y * side_y(0.0, CRASH);
        assert!(at.distance(wreck) < 1e-3, "{at} vs {wreck}");
        // In view, low on the screen.
        assert!(at.y > -HALF_H + 16.0 && at.y < 0.0, "{at}");
        // The whole way it stays near the screen.
        for i in 0..=60 {
            let t = i as f32 * CRASH / 60.0;
            let (at, _, _, _) = plan.kestrel(t);
            assert!(at.x.abs() < HALF_W && at.y.abs() < HALF_H, "at {t}: {at}");
        }
    }

    #[test]
    fn the_hero_is_thrown_clear_onto_the_road_away_from_the_sink() {
        let plan = plan();
        assert!(plan.hero(THROWN.0 - 0.01).is_none(), "in the car");
        let (start, _, side) = plan.hero(THROWN.0).unwrap();
        assert_eq!(start, plan.kestrel(THROWN.0).0);
        assert_eq!(side, 0.0);
        let (down, lean, _) = plan.hero(THROWN.1).unwrap();
        assert!(down.x < plan.x, "clear of the Sink: {down}");
        let turned = lean.rem_euclid(TAU);
        assert!(turned.min(TAU - turned) < 1e-3, "lands upright: {lean}");
    }

    #[test]
    fn the_hero_slides_down_the_wall_and_lands_where_play_starts() {
        let plan = plan();
        // On the lip, side-on, as the drop starts.
        let (at, _, side) = plan.hero(DROP.0).unwrap();
        assert_eq!(side, 1.0);
        let lip = Vec2::new(HERO_ON_LIP_X, LIP_Y + DIGGER_H / 2.0 - DROP_BY);
        assert!(at.distance(lip) < 12.0, "{at} vs {lip}");
        // Never inside the wall, never below the floor, always on screen.
        for i in 0..=100 {
            let t = DROP.0 + (SECONDS - DROP.0) * i as f32 / 100.0;
            let (at, _, _) = plan.hero(t).unwrap();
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
            let (at, lean, _) = plan.hero(t).unwrap();
            assert!(at.distance(plan.land) < 1e-3, "{at}");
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
        let land = plan().land;
        assert!(LEFT_FOOT_X < land.x + 16.0);
        const { assert!(RIGHT_FOOT_X >= field_view::WRECK_CENTRE.x + 32.0) };
    }

    #[test]
    fn only_the_pit_on_screen_folds_into_view() {
        assert_eq!(clip_to_play(0.0, PIT_LENGTH), (BOTTOM, view::TOP));
        assert_eq!(clip_to_play(0.0, 40.0), (-20.0, 20.0));
        let (lo, hi) = clip_to_play(view::TOP + 300.0, 100.0);
        assert_eq!(lo, hi, "wholly past the top: nothing left");
    }

    /// Play and the flip both run the road's own systems in `Update`, so
    /// play must not order against those by function.
    #[test]
    fn play_and_the_flip_build_one_schedule() {
        let mut app = App::new();
        app.add_plugins((crate::cabinets::driver::DriverPlugin, FlipPlugin));
        app.world_mut()
            .schedule_scope(Update, |world, schedule| schedule.initialize(world))
            .expect("no ambiguous ordering");
    }
}
