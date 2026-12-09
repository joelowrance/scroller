//! The 2 → 3 Cabinet Transition: a Static bolt hits the Wren on the Exit
//! Pad at the bottom of the Sink, the Hero ejects, the Pad gives way, the
//! Wren falls smoking to crash on the shaft floor below, and the Hero
//! parachutes down after it onto Field 1-1's shaft floor
//! (`docs/cabinets/2-thrust-flier.md`, "Premise", and
//! `docs/cabinets/3-tunneler.md`, "Transitions, Practice, Demo and
//! Attract"). 6 seconds; the spans are the constants below:
//!
//! - [`BOLT`]: the Sink as play left it, in Cabinet 2's colours: the Wren
//!   on the Exit Pad, and a crackling Static bolt flying in at it out of the
//!   left wall. UPDRAFT's lit marquee over "CLEAR!" ([`CAPTION_1`]).
//! - [`HIT`]: a medium Blast on the Wren ([`Sfx::FinalHit`]), the screen
//!   shakes and the Wren with it.
//! - [`EJECT`]: the Hero pops up out of it, and the canopy opens.
//! - [`GIVE`]: the Exit Pad drops away and the Wren falls after it,
//!   tumbling and trailing smoke.
//! - [`DROP`]: the view follows the Hero down. The Sink rises away above,
//!   its rock walls running on down to the Field, the backdrop turns to
//!   Cabinet 3's, and Field 1-1 rises from below, drawn as play draws it.
//!   At [`CRASH`] the Wren hits the shaft floor where Field 1-1 has its
//!   wreck: a large Blast ([`Sfx::ExplosionLarge`]), debris raining back
//!   onto the floor, a big shake, and smoke rising from the wreck after.
//! - [`LAND`]: the Hero settles onto the shaft floor at the Field's entry,
//!   where play starts, kicking up dust, and the canopy collapses beside it
//!   ([`FOLD`]). "UNDERFIELD / CABINET 3  DIG-AND-TRAP TUNNELER"
//!   ([`CAPTION_2`]).
//!
//! Then Cabinet 3's Stage Card. A music sting, [`Song::BailOut`], runs
//! under it.

use std::f32::consts::TAU;

use bevy::color::Mix;
use bevy::prelude::*;

use crate::audio::{PlaySfx, Sfx, Song, TransitionMusic};
use crate::cabinets::CABINETS;
use crate::cabinets::thrust_flier::cavern::{COLS, Cavern, CavernCamera, TILE, Tile};
use crate::cabinets::thrust_flier::view::{self as flier_view, PadPiece};
use crate::cabinets::thrust_flier::{self, WrenLastSeen};
use crate::cabinets::tunneler;
use crate::cabinets::tunneler::field::{Field, cell_center};
use crate::cabinets::tunneler::view::{self as field_view, FieldRoot, Wreck};
use crate::display::{Backdrop, HALF_H};
use crate::flow::{CardReason, Screen};
use crate::font::{CELL_H, CELL_W, PixelText, text_at};
use crate::kit::BlastSize;
use crate::presentation::marquee::MarqueeLights;
use crate::sprites::Sprites;
use crate::tuning::Tuning;

use super::fx::{self, Debris, Trauma};
use super::{CLEARED, Span, marquee, subtitle};

/// Length of the whole sequence, in seconds.
pub(super) const SECONDS: f32 = 6.0;
pub(super) const BOLT: Span = Span(0.0, 0.6);
pub(super) const HIT: Span = Span(0.6, 0.95);
pub(super) const EJECT: Span = Span(0.8, 1.4);
/// From the Pad giving way to the Wren hitting the shaft floor.
pub(super) const GIVE: Span = Span(1.0, CRASH);
pub(super) const DROP: Span = Span(1.5, 3.6);
/// When the Wren hits the shaft floor.
pub(super) const CRASH: f32 = 2.5;
pub(super) const LAND: Span = Span(3.6, 4.5);
pub(super) const FOLD: Span = Span(4.5, 5.0);
pub(super) const CAPTION_1: Span = Span(0.1, 1.5);
pub(super) const CAPTION_2: Span = Span(4.2, SECONDS);

// The order the beats rely on, checked when compiling: the hit lands as
// the bolt arrives, the Hero is out before the Pad gives and before the
// view drops, the crash comes mid-drop with the Field in view, the landing
// follows the drop, and the captions never share the screen.
const _: () = assert!(HIT.0 == BOLT.1 && EJECT.0 > HIT.0 && GIVE.0 > EJECT.0);
const _: () = assert!(EJECT.1 <= DROP.0);
const _: () = assert!(CRASH > DROP.0 + 0.8 && CRASH < DROP.1);
const _: () = assert!(LAND.0 >= DROP.1 && FOLD.0 >= LAND.1);
const _: () = assert!(CAPTION_1.1 <= DROP.0 && CAPTION_2.0 >= DROP.1 && CAPTION_2.1 >= SECONDS);

/// How far the view drops: the Field starts this far below where play
/// shows it, wholly off screen.
pub(super) const DROP_BY: f32 = 2.0 * HALF_H + 40.0;
/// How high the Hero pops out of the Wren.
const EJECT_RISE: f32 = 40.0;
/// Where the Hero hangs on screen as the drop ends, above its landing spot.
const HOVER: Vec2 = Vec2::new(-96.0, 92.0);
/// The pilot sprite's height (`pilot`, 12×20), and the play Hero's
/// (`c3_digger`, 12×16).
const PILOT_H: f32 = 20.0;
const DIGGER_H: f32 = 16.0;
/// The Hero hangs this far below the canopy's centre.
const CANOPY_ABOVE: f32 = 17.0;
/// Where the collapsed canopy lies, from the Hero's landing spot.
const CANOPY_HEAP: Vec2 = Vec2::new(20.0, 0.0);
/// Where the bolt comes from, relative to the Wren: out of the Sink's
/// left wall.
const BOLT_FROM: Vec2 = Vec2::new(-120.0, 36.0);
/// Bolt copies trailing behind it, and how far behind each one is, s.
const BOLT_TRAIL: usize = 3;
const BOLT_TRAIL_GAP: f32 = 0.035;
/// How fast the Exit Pad's pieces fall once it gives way, px/s².
const FALL_G: f32 = 360.0;
/// How fast the break runs out along the floor from the Exit Pad, px/s.
const FLOOR_BREAK_SPEED: f32 = 600.0;
/// Field 1-1's shaft floor, in its own space: the top of the soil.
const FLOOR_Y: f32 = 56.0;
/// The top of Field 1-1, in its own space.
const FIELD_TOP: f32 = 104.0;
/// The smoke the falling Wren trails: a puff every this many seconds.
const TRAIL_EVERY: f32 = 0.11;
/// Smoke rising from the wreck after the crash: a puff every this many
/// seconds.
const WRECK_SMOKE_EVERY: f32 = 0.3;
/// Screen shake for the hit and the crash, 0 to 1.
const HIT_SHAKE: f32 = 0.5;
const CRASH_SHAKE: f32 = 0.85;
/// How hard crash debris falls back, px/s².
const DEBRIS_G: f32 = 280.0;

fn smooth(x: f32) -> f32 {
    x * x * (3.0 - 2.0 * x)
}

fn ease_out(x: f32) -> f32 {
    1.0 - (1.0 - x).powi(3)
}

/// The backdrop: Cabinet 2's, turning to Cabinet 3's as the view drops.
pub(super) fn backdrop_at(t: f32) -> Color {
    CABINETS[1]
        .backdrop
        .mix(&CABINETS[2].backdrop, smooth(DROP.at(t)))
}

/// How far the view has dropped, px: everything on screen rises by it.
pub(super) fn dropped(t: f32) -> f32 {
    DROP_BY * smooth(DROP.at(t))
}

/// How far a Pad piece has fallen since the Pad gave way, px.
fn fallen(t: f32) -> f32 {
    let s = (t - GIVE.0).max(0.0);
    0.5 * FALL_G * s * s
}

/// The Sink's last view: the camera, and the Wren in cavern space. Play's
/// last frame when it has one on the Exit Pad, else the Wren landed there.
fn sink_view(cavern: &Cavern, last: &WrenLastSeen, tuning: &Tuning) -> (CavernCamera, Vec2) {
    let pad = cavern.pads[cavern.exit_pad()];
    let landed = Vec2::new(pad.centre(), pad.top + tuning.thrust_flier.wren.underside);
    if pad.spans(last.at.x) && (last.at.y - landed.y).abs() < 8.0 {
        (CavernCamera(last.camera), last.at)
    } else {
        let camera = CavernCamera::clamped(landed.y, cavern.height());
        (CavernCamera(camera), landed)
    }
}

/// Where play starts the Hero on Field 1-1: its entry's centre.
#[cfg(test)]
fn landing() -> Vec2 {
    let spec = tunneler::stage(0);
    let field = Field::parse(&spec.fields[0]).expect("Stage files are checked by the tests");
    cell_center(field.entry)
}

/// The wreck on screen at `t`: it rises into view with the Field.
#[cfg(test)]
fn wreck_on_screen(t: f32) -> Vec2 {
    field_view::WRECK_CENTRE + Vec2::Y * (dropped(t) - DROP_BY)
}

/// The Wren on screen and its spin: shaking when hit, then, once the Pad
/// gives, falling (faster and faster, drifting across) onto the wreck's
/// spot on the shaft floor, which it reaches at [`CRASH`].
pub(super) fn wren_pose(t: f32, from: Vec2) -> (Vec2, f32) {
    let shake = if HIT.contains(t) {
        let k = 1.0 - HIT.at(t);
        Vec2::new((t * 97.0).sin(), (t * 71.0).cos()) * 2.0 * k
    } else {
        Vec2::ZERO
    };
    if t < GIVE.0 {
        return (from + shake, 0.0);
    }
    // Where it falls to, as the view stood before the drop.
    let wreck = field_view::WRECK_CENTRE - Vec2::Y * DROP_BY;
    let k = GIVE.at(t);
    let fell = Vec2::new(
        from.x + (wreck.x - from.x) * smooth(k),
        from.y + (wreck.y - from.y) * k * k,
    );
    let spin = -(t.min(CRASH) - GIVE.0) * 1.1 * TAU;
    (fell + Vec2::Y * dropped(t), spin)
}

/// The Hero's centre on screen: popping up out of the Wren, drifting down
/// with the view to hang over the Field, then landing on its entry. `land`
/// is where play shows it, and the sway angle comes too.
pub(super) fn hero_pose(t: f32, from: Vec2, land: Vec2) -> (Vec2, f32) {
    let top = from + Vec2::Y * EJECT_RISE;
    let popped = from.lerp(top, ease_out(EJECT.at(t)));
    let hover = popped.lerp(HOVER, smooth(DROP.at(t)));
    // The pilot sprite is taller than the play Hero: feet on the floor.
    let standing = land + Vec2::Y * (PILOT_H - DIGGER_H) / 2.0;
    let l = LAND.at(t);
    let at = hover.lerp(standing, (ease_out(l) + smooth(l)) / 2.0);
    let swaying = Span(EJECT.1, LAND.1).at(t);
    let sway = if swaying > 0.0 {
        (t * 4.0).sin() * 9f32.to_radians() * (1.0 - swaying)
    } else {
        0.0
    };
    (at, sway)
}

/// The canopy's frame of `parachute` at `t`, or `None` before it opens:
/// half open as it opens and as it collapses, then slumped on the ground.
pub(super) fn canopy_frame(t: f32) -> Option<usize> {
    if t < EJECT.1 {
        None
    } else if t < EJECT.1 + 0.1 {
        Some(1)
    } else if t < FOLD.0 {
        Some(0)
    } else if t < (FOLD.0 + FOLD.1) / 2.0 {
        Some(1)
    } else {
        Some(2)
    }
}

#[derive(Resource)]
struct Eject {
    elapsed: f32,
    /// The Wren on screen as the Sink was left.
    from: Vec2,
    /// The Sink's root on screen before the drop.
    sink_y: f32,
    /// The Pads resting on the floor that breaks away, the Exit Pad's.
    floor_pads: Vec<usize>,
    land: Vec2,
    hit: bool,
    crashed: bool,
    landed: bool,
}

/// The Sink's cavern, rising away.
#[derive(Component)]
struct Sink;

/// Field 1-1, rising into place.
#[derive(Component)]
struct Floor;

/// A Pad piece's height before it fell.
#[derive(Component)]
struct PadHome(f32);

/// A tile of the Sink's floor, breaking away after the Pad: where it lay
/// (cavern space) and how long after the Pad it goes.
#[derive(Component)]
struct FloorChunk {
    home: Vec2,
    delay: f32,
}

/// The hole the floor leaves, in the backdrop's colour over the floor's
/// tiles.
#[derive(Component)]
struct FloorGap;

#[derive(Component)]
enum Part {
    /// The bolt's head, and the copies trailing it (1 and on).
    Bolt(usize),
    Wren,
    Canopy,
    Hero,
}

/// Text shown during a span, with the backdrop-coloured plate behind it.
#[derive(Component)]
struct Caption(Span);

/// The Sink's lowest row with any air in it: the floor of its last room.
/// The rows under it are the floor that breaks away as the Pad gives.
fn room_row(cavern: &Cavern) -> i32 {
    (0..cavern.rows() as i32)
        .rev()
        .find(|&r| (0..COLS as i32).any(|c| !cavern.tile(c, r).solid()))
        .unwrap_or(0)
}

/// The Sink's cavern as the Transition draws it: the Stage's own, with
/// `extra` rows added under it that carry the last room's rock walls on
/// down (where the room has air or a Pad, the new rows are open), so they
/// reach Field 1-1 as the view drops. Play's own drawing then shades them
/// with the rest of the rock, and its far rock shows between them.
fn sink_with_shaft(text: &str, cavern: &Cavern, extra: usize) -> Cavern {
    let room = room_row(cavern);
    let row: String = (0..COLS as i32)
        .map(|c| {
            if cavern.tile(c, room) == Tile::Rock {
                '#'
            } else {
                '.'
            }
        })
        .collect();
    // Added at the end of the rows list: before the first line after
    // `rows: [` that opens with `]`.
    let rows_at = text.find("rows: [").expect("a cavern file has rows");
    let mut end = rows_at + text[rows_at..].find('\n').expect("rows run on") + 1;
    while !text[end..].trim_start().starts_with(']') {
        end += text[end..].find('\n').expect("the rows list closes") + 1;
    }
    let added: String = (0..extra)
        .map(|_| format!("        \"{row}\",\n"))
        .collect();
    let text = format!("{}{added}{}", &text[..end], &text[end..]);
    Cavern::parse(&text).expect("the Sink with its shaft added parses")
}

/// The floor under the Sink's last room (`floor` rows of it, under row
/// `room`), in the space of `drawn`, the cavern it is drawn from: each tile
/// under open air or a Pad, as its centre and its frame of `c2_rock`, and
/// the strip the tiles cover (centre, size).
fn breaking_floor(drawn: &Cavern, room: i32, floor: i32) -> (Vec<(Vec2, usize)>, Vec2, Vec2) {
    let open: Vec<i32> = (0..COLS as i32)
        .filter(|&c| drawn.tile(c, room) != Tile::Rock)
        .collect();
    let mut tiles = Vec::new();
    for r in room + 1..=room + floor {
        for &c in &open {
            let corner = drawn.corner(c as f32, r as f32);
            let frame = usize::from(r == room + 1);
            tiles.push((corner + Vec2::new(TILE / 2.0, -TILE / 2.0), frame));
        }
    }
    let (Some(&first), Some(&last)) = (open.first(), open.last()) else {
        return (tiles, Vec2::ZERO, Vec2::ZERO);
    };
    let x0 = drawn.corner(first as f32, 0.0).x;
    let x1 = drawn.corner(last as f32 + 1.0, 0.0).x;
    let top = drawn.corner(0.0, room as f32 + 1.0).y;
    let bottom = drawn.corner(0.0, (room + floor + 1) as f32).y;
    (
        tiles,
        Vec2::new((x0 + x1) / 2.0, (top + bottom) / 2.0),
        Vec2::new(x1 - x0, top - bottom),
    )
}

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
    music.0 = Some(Song::BailOut);

    // The Sink as play left it, its walls running on down to the Field:
    // drawn from a copy with rows added below, so its root sits that much
    // lower.
    let cavern = thrust_flier::stage_cavern(1);
    let (camera, wren_at) = sink_view(&cavern, &last_seen, &tuning);
    let field_top = FIELD_TOP - DROP_BY;
    let extra = ((flier_view::scene_y(camera) - field_top) / TILE)
        .ceil()
        .max(0.0) as usize;
    let drawn = sink_with_shaft(thrust_flier::stage_text(1), &cavern, extra);
    let sink_y = flier_view::scene_y(camera) - extra as f32 * TILE;
    let sink = flier_view::spawn_cavern_scene(
        &mut commands,
        &sprites,
        &mut images,
        &drawn,
        Screen::CabinetTransition,
    );
    commands
        .entity(sink)
        .insert((Sink, Transform::from_xyz(0.0, sink_y, 0.0)));
    // The floor that breaks away under the room, from the Exit Pad outward.
    let room = room_row(&cavern);
    let floor_rows = cavern.rows() as i32 - 1 - room;
    let (tiles, gap_at, gap_size) = breaking_floor(&drawn, room, floor_rows);
    let pad_x = cavern.pads[cavern.exit_pad()].centre();
    commands.spawn((
        FloorGap,
        Sprite::from_color(backdrop_at(GIVE.0), gap_size),
        Transform::from_translation(gap_at.extend(1.02)),
        Visibility::Hidden,
        ChildOf(sink),
    ));
    for (home, frame) in tiles {
        commands.spawn((
            FloorChunk {
                home,
                delay: (home.x - pad_x).abs() / FLOOR_BREAK_SPEED,
            },
            sprites.frame("c2_rock", thrust_flier::CABINET, frame),
            Transform::from_translation(home.extend(1.05)),
            Visibility::Hidden,
            ChildOf(sink),
        ));
    }
    let from = camera.to_screen(wren_at);

    // Field 1-1 below, drawn as play draws it, waiting to rise.
    let spec = tunneler::stage(0);
    let field = Field::parse(&spec.fields[0]).expect("Stage files are checked by the tests");
    let floor = field_view::spawn_field(&mut commands, &sprites, &tuning, &field, 0, Vec2::ZERO);
    commands.entity(floor).remove::<FieldRoot>().insert((
        Floor,
        Transform::from_xyz(0.0, -DROP_BY, 1.0),
        DespawnOnExit(Screen::CabinetTransition),
    ));
    let land = cell_center(field.entry);

    commands.insert_resource(Eject {
        elapsed: 0.0,
        from,
        sink_y,
        floor_pads: (0..cavern.pads.len())
            .filter(|&i| cavern.pads[i].top == cavern.pads[cavern.exit_pad()].top)
            .collect(),
        land,
        hit: false,
        crashed: false,
        landed: false,
    });

    // The effects, on cue. Everything that stays put in the world rides on
    // the Field's root, whose space is the screen's once the view has
    // dropped, so before the drop a screen point is that plus DROP_BY.
    let world = |screen: Vec2| screen + Vec2::Y * DROP_BY;
    let b = &tuning.kit.blast;
    let hit = fx::blast_pieces(
        b,
        world(from),
        BlastSize::Medium,
        HIT.0,
        21,
        Debris::default(),
    );
    fx::spawn(
        &mut commands,
        &sprites,
        thrust_flier::CABINET,
        Some(floor),
        hit,
        false,
    );
    let mut trail = Vec::new();
    let mut cue = GIVE.0 + TRAIL_EVERY;
    while cue < CRASH {
        let (at, _) = wren_pose(cue, from);
        let drift = Vec2::new(0.0, b.smoke_speed);
        trail.push(fx::smoke(b, world(at - Vec2::Y * dropped(cue)), cue, drift));
        cue += TRAIL_EVERY;
    }
    fx::spawn(
        &mut commands,
        &sprites,
        thrust_flier::CABINET,
        Some(floor),
        trail,
        false,
    );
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
        let at = field_view::WRECK_CENTRE + Vec2::new(super::noise(n, 5) * 24.0 - 12.0, 4.0);
        crash.push(fx::smoke(b, at, cue, Vec2::new(4.0, 2.0 * b.smoke_speed)));
        cue += WRECK_SMOKE_EVERY;
    }
    fx::spawn(
        &mut commands,
        &sprites,
        tunneler::CABINET,
        Some(floor),
        crash,
        false,
    );
    // Dust kicked up either side of the Hero's feet as it lands.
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

    let hidden = |mut sprite: Sprite| {
        sprite.color = Color::NONE;
        sprite
    };
    let mut part = |part: Part, sprite: Sprite, at: Vec3| {
        commands.spawn((
            part,
            sprite,
            Transform::from_translation(at),
            DespawnOnExit(Screen::CabinetTransition),
        ));
    };
    for i in 0..=BOLT_TRAIL {
        part(
            Part::Bolt(i),
            hidden(sprites.sprite("c2_bolt", thrust_flier::CABINET)),
            (from + BOLT_FROM).extend(6.0 - i as f32 * 0.01),
        );
    }
    part(
        Part::Wren,
        sprites.frame("c2_wren_heading", thrust_flier::CABINET, 0),
        from.extend(5.0),
    );
    part(
        Part::Canopy,
        hidden(sprites.frame("parachute", tunneler::CABINET, 0)),
        from.extend(5.4),
    );
    part(
        Part::Hero,
        hidden(sprites.sprite("pilot", tunneler::CABINET)),
        from.extend(5.5),
    );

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
    caption(CLEARED, CABINETS[1].accent, 22.0, 2, CAPTION_1);
    caption(&subtitle(2), CABINETS[2].accent, 24.0, 1, CAPTION_2);
    commands.spawn((
        marquee(2, 0.0, 52.0, &mut images, &mut layouts),
        Caption(CAPTION_2),
    ));
    // The machine just cleared signs off, already lit.
    commands
        .spawn((
            marquee(1, 0.0, 52.0, &mut images, &mut layouts),
            Caption(CAPTION_1),
        ))
        .insert(MarqueeLights::already_on());
}

fn set_at(transform: &mut Transform, at: Vec2) {
    transform.translation.x = at.x.round();
    transform.translation.y = at.y.round();
}

/// The bolt on screen at `t`, `behind` seconds back along its path, or
/// `None` when that point of it isn't flying: it zigzags in from the left
/// wall and is gone as it strikes.
fn bolt_at(t: f32, behind: f32, from: Vec2) -> Option<Vec2> {
    let t = t - behind;
    if !(BOLT.0..BOLT.1).contains(&t) || t + behind >= BOLT.1 {
        return None;
    }
    let k = BOLT.at(t);
    let path = (from + BOLT_FROM).lerp(from, k);
    let across = Vec2::new(-BOLT_FROM.y, BOLT_FROM.x).normalize();
    let zig = if ((t / 0.05) as u32).is_multiple_of(2) {
        2.0
    } else {
        -2.0
    };
    Some(path + across * zig * (1.0 - k))
}

#[allow(clippy::too_many_arguments, clippy::type_complexity)]
fn update(
    mut commands: Commands,
    time: Res<Time>,
    sprites: Res<Sprites>,
    mut state: ResMut<Eject>,
    mut backdrop: ResMut<Backdrop>,
    mut trauma: ResMut<Trauma>,
    mut sink: Query<&mut Transform, (With<Sink>, Without<Floor>, Without<Part>)>,
    mut floor: Query<&mut Transform, (With<Floor>, Without<Sink>, Without<Part>)>,
    new_pieces: Query<
        (Entity, &Transform),
        (
            With<PadPiece>,
            Without<PadHome>,
            Without<Sink>,
            Without<Floor>,
        ),
    >,
    mut pieces: Query<
        (&PadPiece, &PadHome, &mut Transform, &mut Sprite),
        (Without<Sink>, Without<Floor>, Without<Part>),
    >,
    mut wreck: Query<
        &mut Visibility,
        (
            With<Wreck>,
            Without<Caption>,
            Without<FloorChunk>,
            Without<FloorGap>,
        ),
    >,
    mut floor_break: Query<
        (
            Option<&FloorChunk>,
            &mut Transform,
            &mut Sprite,
            &mut Visibility,
        ),
        (
            Or<(With<FloorChunk>, With<FloorGap>)>,
            Without<PadPiece>,
            Without<Sink>,
            Without<Floor>,
            Without<Part>,
            Without<Caption>,
        ),
    >,
    mut parts: Query<(&Part, &mut Transform, &mut Sprite), (Without<PadPiece>, Without<Sink>)>,
    mut captions: Query<
        (&Caption, &mut Visibility),
        (Without<Wreck>, Without<FloorChunk>, Without<FloorGap>),
    >,
    mut sfx: MessageWriter<PlaySfx>,
    mut next: ResMut<NextState<Screen>>,
) {
    let dt = time.delta_secs();
    state.elapsed += dt;
    let t = state.elapsed;
    backdrop.0 = backdrop_at(t);
    if !state.hit && t >= HIT.0 {
        state.hit = true;
        sfx.write(PlaySfx(Sfx::FinalHit));
        trauma.0 = (trauma.0 + HIT_SHAKE).min(1.0);
    }
    if !state.crashed && t >= CRASH {
        state.crashed = true;
        sfx.write(PlaySfx(Sfx::ExplosionLarge));
        trauma.0 = (trauma.0 + CRASH_SHAKE).min(1.0);
    }
    let rise = dropped(t);
    for mut transform in &mut sink {
        transform.translation.y = (state.sink_y + rise).round();
    }
    for mut transform in &mut floor {
        transform.translation.y = (rise - DROP_BY).round();
    }
    for (entity, transform) in &new_pieces {
        commands
            .entity(entity)
            .insert(PadHome(transform.translation.y));
    }
    // The Exit Pad gives way under the Wren.
    for (piece, home, mut transform, mut sprite) in &mut pieces {
        if state.floor_pads.contains(&piece.0) {
            transform.translation.y = (home.0 - fallen(t)).round();
            let alpha = 1.0 - Span(GIVE.0, GIVE.0 + 0.8).at(t);
            sprite.color = sprite.color.with_alpha(alpha);
        }
    }
    let broken = t >= GIVE.0;
    for (chunk, mut transform, mut sprite, mut visibility) in &mut floor_break {
        visibility.set_if_neq(if broken {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        });
        match chunk {
            Some(chunk) => {
                let s = (t - GIVE.0 - chunk.delay).max(0.0);
                transform.translation.y = (chunk.home.y - 0.5 * FALL_G * s * s).round();
                sprite.color = Color::WHITE.with_alpha(1.0 - (s / 0.8).min(1.0));
            }
            None => sprite.color = backdrop_at(t),
        }
    }
    for mut visibility in &mut wreck {
        visibility.set_if_neq(if t >= CRASH {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        });
    }

    let (wren_at, spin) = wren_pose(t, state.from);
    let (hero_at, sway) = hero_pose(t, state.from, state.land);
    let out = t >= EJECT.0;
    let fold = smooth(FOLD.at(t));
    let swap_hero = !state.landed && t >= LAND.1;
    state.landed |= swap_hero;
    let shown = |on: bool| Color::WHITE.with_alpha(f32::from(on));

    for (part, mut transform, mut sprite) in &mut parts {
        match part {
            Part::Bolt(i) => {
                let behind = *i as f32 * BOLT_TRAIL_GAP;
                match bolt_at(t, behind, state.from) {
                    Some(at) => {
                        set_at(&mut transform, at);
                        if let Some(atlas) = &mut sprite.texture_atlas {
                            atlas.index = ((t / 0.05) as usize + i) % 4;
                        }
                        sprite.color = Color::WHITE.with_alpha(1.0 - *i as f32 * 0.25);
                    }
                    None => sprite.color = Color::NONE,
                }
            }
            Part::Wren => {
                set_at(&mut transform, wren_at);
                transform.rotation = Quat::from_rotation_z(spin);
                sprite.color = shown(t < CRASH);
            }
            Part::Hero => {
                if swap_hero {
                    // Now as play draws it, standing where play starts.
                    *sprite = sprites.frame("c3_digger", tunneler::CABINET, 0);
                }
                let at = if state.landed { state.land } else { hero_at };
                set_at(&mut transform, at);
                transform.rotation = Quat::from_rotation_z(sway);
                if !state.landed {
                    sprite.color = shown(out);
                }
            }
            Part::Canopy => {
                // Opens at the top of the pop, hangs over the Hero, then
                // collapses and settles on the floor beside it.
                let above = Vec2::Y * CANOPY_ABOVE;
                let at = hero_at
                    + Quat::from_rotation_z(sway)
                        .mul_vec3(above.extend(0.0))
                        .truncate();
                let heap = state.land + CANOPY_HEAP - Vec2::Y * (DIGGER_H / 2.0 - 8.0);
                set_at(&mut transform, at.lerp(heap, fold));
                transform.rotation = Quat::from_rotation_z(sway * (1.0 - fold));
                match canopy_frame(t) {
                    Some(frame) => {
                        if let Some(atlas) = &mut sprite.texture_atlas {
                            atlas.index = frame;
                        }
                        sprite.color = Color::WHITE;
                    }
                    None => sprite.color = Color::NONE,
                }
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

pub(super) struct EjectPlugin;

impl Plugin for EjectPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            OnEnter(Screen::CabinetTransition),
            spawn
                .run_if(super::into_cabinet_3)
                .run_if(crate::cabinets::driver::flier_on),
        )
        .add_systems(
            Update,
            update
                .run_if(in_state(Screen::CabinetTransition))
                .run_if(resource_exists::<Eject>),
        )
        .add_systems(
            OnExit(Screen::CabinetTransition),
            |mut commands: Commands| {
                commands.remove_resource::<Eject>();
            },
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::display::HALF_W;

    #[test]
    fn the_landing_is_field_1_1s_entry_on_its_shaft_floor() {
        let land = landing();
        assert_eq!(land.x, -120.0, "the entry is column 2");
        assert_eq!(land.y - DIGGER_H / 2.0, FLOOR_Y, "feet on the floor");
        // The wreck rests on the same floor, on the right.
        let wreck_h = 26.0;
        assert_eq!(field_view::WRECK_CENTRE.y - wreck_h / 2.0, FLOOR_Y);
        const { assert!(field_view::WRECK_CENTRE.x > 0.0) };
    }

    #[test]
    fn the_view_drops_from_the_sink_to_the_field() {
        assert_eq!(backdrop_at(0.0), CABINETS[1].backdrop);
        assert_eq!(backdrop_at(DROP.0), CABINETS[1].backdrop);
        assert_eq!(backdrop_at(SECONDS), CABINETS[2].backdrop);
        assert_eq!(dropped(DROP.0), 0.0);
        assert_eq!(dropped(DROP.1), DROP_BY);
        assert_eq!(dropped(SECONDS), DROP_BY);
        // Before the drop, the Field is wholly below the screen.
        const { assert!(FIELD_TOP - DROP_BY < -HALF_H) };
    }

    #[test]
    fn the_hero_never_falls_through_the_rising_floor_and_lands_where_play_starts() {
        let land = landing();
        for from in [
            Vec2::new(0.0, -80.0),
            Vec2::new(60.0, 0.0),
            Vec2::new(-40.0, 60.0),
        ] {
            let (at, _) = hero_pose(0.0, from, land);
            assert_eq!(at, from, "out of the Wren");
            for i in 0..=120 {
                let t = i as f32 * SECONDS / 120.0;
                let (at, _) = hero_pose(t, from, land);
                let feet = at.y - PILOT_H / 2.0;
                let floor = FLOOR_Y + dropped(t) - DROP_BY;
                assert!(
                    feet >= floor - 0.01,
                    "{from} at {t}: feet {feet}, floor {floor}"
                );
                assert!(at.x.abs() < HALF_W && at.y < HALF_H, "{from} at {t}: {at}");
            }
            for t in [LAND.1, SECONDS] {
                let (at, sway) = hero_pose(t, from, land);
                assert!((at.y - PILOT_H / 2.0 - FLOOR_Y).abs() < 1e-3, "{at}");
                assert!((at.x - land.x).abs() < 1e-3);
                assert!(sway.abs() < 1e-4);
            }
        }
    }

    #[test]
    fn the_wren_is_hit_where_play_left_it_then_falls_onto_the_wreck() {
        let tuning = Tuning::default();
        let cavern = thrust_flier::stage_cavern(1);
        let (camera, at) = sink_view(&cavern, &WrenLastSeen::default(), &tuning);
        let from = camera.to_screen(at);
        assert_eq!(wren_pose(0.0, from), (from, 0.0));
        // Only the hit's shake moves it before the Pad gives way.
        assert!(wren_pose(GIVE.0, from).0.distance(from) < 3.0);
        // It falls, never climbing, and lands on the wreck's spot.
        let mut last = f32::MAX;
        for i in 0..=50 {
            let t = GIVE.0 + (CRASH - GIVE.0) * i as f32 / 50.0;
            let world = wren_pose(t, from).0.y - dropped(t);
            assert!(world <= last + 1e-3, "at {t}");
            last = world;
        }
        let (crash, _) = wren_pose(CRASH, from);
        assert!(crash.distance(wreck_on_screen(CRASH)) < 1e-3, "{crash}");
        // The crash is in view, low on the screen.
        assert!(crash.y > -HALF_H + 16.0 && crash.y < 0.0, "{crash}");
        assert!(crash.x.abs() < HALF_W - 32.0);
    }

    #[test]
    fn the_falling_wren_stays_near_the_screen() {
        let tuning = Tuning::default();
        let cavern = thrust_flier::stage_cavern(1);
        let (camera, at) = sink_view(&cavern, &WrenLastSeen::default(), &tuning);
        let from = camera.to_screen(at);
        for i in 0..=40 {
            let t = GIVE.0 + (CRASH - GIVE.0) * i as f32 / 40.0;
            let (at, _) = wren_pose(t, from);
            // At most half out of the bottom: the fall reads as one motion.
            assert!(at.y > -HALF_H - 8.0, "at {t}: {at}");
        }
    }

    #[test]
    fn the_canopy_opens_hangs_then_collapses_on_the_floor() {
        assert_eq!(canopy_frame(EJECT.0), None);
        assert_eq!(canopy_frame(EJECT.1), Some(1));
        assert_eq!(canopy_frame(DROP.0 + 0.5), Some(0));
        assert_eq!(canopy_frame(FOLD.0 + 0.01), Some(1));
        assert_eq!(canopy_frame(FOLD.1), Some(2));
        assert_eq!(canopy_frame(SECONDS), Some(2));
    }

    #[test]
    fn the_bolt_flies_in_then_is_gone_as_it_strikes() {
        let from = Vec2::new(10.0, -70.0);
        assert!(bolt_at(0.0, 0.0, from).unwrap().distance(from + BOLT_FROM) < 3.0);
        assert_eq!(
            bolt_at(0.0, BOLT_TRAIL_GAP, from),
            None,
            "the trail follows"
        );
        let late = bolt_at(BOLT.1 - 0.001, 0.0, from).unwrap();
        assert!(late.distance(from) < 1.0);
        for i in 0..=BOLT_TRAIL {
            assert_eq!(bolt_at(BOLT.1, i as f32 * BOLT_TRAIL_GAP, from), None);
        }
    }

    #[test]
    fn the_sink_is_drawn_with_its_room_walls_carried_on_below() {
        let cavern = thrust_flier::stage_cavern(1);
        let extra = 9;
        let drawn = sink_with_shaft(thrust_flier::stage_text(1), &cavern, extra);
        assert_eq!(drawn.rows(), cavern.rows() + extra);
        for r in 0..cavern.rows() as i32 {
            for c in 0..COLS as i32 {
                assert_eq!(
                    drawn.tile(c, r),
                    cavern.tile(c, r),
                    "({c}, {r}) as play has it"
                );
            }
        }
        let room = room_row(&cavern);
        for r in cavern.rows() as i32..drawn.rows() as i32 {
            for c in 0..COLS as i32 {
                let wall = cavern.tile(c, room) == Tile::Rock;
                assert_eq!(drawn.tile(c, r) == Tile::Rock, wall, "({c}, {r})");
            }
        }
        // The same Pads, the extra rows higher up in cavern space.
        assert_eq!(drawn.pads.len(), cavern.pads.len());
        for (a, b) in drawn.pads.iter().zip(&cavern.pads) {
            assert_eq!(a.top, b.top + extra as f32 * TILE);
        }
    }

    #[test]
    fn the_sinks_floor_breaks_under_its_last_room_only() {
        let cavern = thrust_flier::stage_cavern(1);
        let drawn = sink_with_shaft(thrust_flier::stage_text(1), &cavern, 6);
        let room = room_row(&cavern);
        let floor = cavern.rows() as i32 - 1 - room;
        assert!(floor >= 1);
        let pad = drawn.pads[drawn.exit_pad()];
        let (tiles, at, size) = breaking_floor(&drawn, room, floor);
        assert!(!tiles.is_empty());
        // The Exit Pad, a tile deep, rests on the floor that breaks.
        assert_eq!(pad.top - TILE, at.y + size.y / 2.0);
        assert_eq!(size.y, floor as f32 * TILE);
        assert!((pad.centre() - at.x).abs() < size.x / 2.0);
        for (home, _) in &tiles {
            let (c, r) = drawn.tile_of(*home);
            assert!(r > room && r <= room + floor, "in the floor under the room");
            assert_ne!(drawn.tile(c, room), Tile::Rock, "under the room");
            assert!((home.x - at.x).abs() <= size.x / 2.0);
        }
    }

    #[test]
    fn the_sink_view_is_the_wren_on_the_exit_pad() {
        let tuning = Tuning::default();
        let cavern = thrust_flier::stage_cavern(1);
        let pad = cavern.pads[cavern.exit_pad()];
        // No Stage played: the Wren landed on the Exit Pad, on screen.
        let (camera, at) = sink_view(&cavern, &WrenLastSeen::default(), &tuning);
        assert!(pad.spans(at.x));
        assert_eq!(at.y - tuning.thrust_flier.wren.underside, pad.top);
        let on_screen = camera.to_screen(at);
        assert!(on_screen.y.abs() < HALF_H - 16.0, "{on_screen}");
        // Play's own last frame, when it was on the Pad.
        let last = WrenLastSeen {
            camera: camera.0 + 3.0,
            at: at + Vec2::X * 4.0,
        };
        assert_eq!(
            sink_view(&cavern, &last, &tuning),
            (CavernCamera(last.camera), last.at)
        );
    }
}
