//! The 2 → 3 Cabinet Transition: a Static bolt hits the Wren on the Exit
//! Pad at the bottom of the Sink, the Pad gives way, the Hero ejects, the
//! Wren tumbles away to crash in the dark below, and the Hero parachutes
//! down the last of the shaft onto Field 1-1's shaft floor
//! (`docs/cabinets/2-thrust-flier.md`, "Premise", and
//! `docs/cabinets/3-tunneler.md`, "Transitions, Practice, Demo and
//! Attract"). 6 seconds; the spans are the constants below:
//!
//! - [`BOLT`]: the Sink as play left it, in Cabinet 2's colours: the Wren
//!   on the Exit Pad, and a Volt bolt flying in at it. UPDRAFT's lit
//!   marquee over "CLEAR!" ([`CAPTION_1`]).
//! - [`HIT`]: the burst ([`Sfx::FinalHit`]), and the Wren shakes.
//! - [`GIVE`]: the Exit Pad drops away, and the Wren tumbles after it, out
//!   of sight. [`EJECT`]: the Hero pops up out of it, and the canopy opens.
//! - [`DROP`]: the view follows the Hero down. The Sink rises away above,
//!   the backdrop turns to Cabinet 3's, and Field 1-1 rises from below,
//!   drawn as play draws it. [`CRASH`]: the wreck flares as it comes into
//!   view, burning where Field 1-1 has it.
//! - [`LAND`]: the Hero settles onto the shaft floor at the Field's entry,
//!   where play starts, and the canopy folds down beside it ([`FOLD`]).
//!   "UNDERFIELD / CABINET 3  DIG-AND-TRAP TUNNELER" ([`CAPTION_2`]).
//!
//! Then Cabinet 3's Stage Card. A music sting, [`Song::BailOut`], runs
//! under it.

use std::f32::consts::TAU;

use bevy::color::Mix;
use bevy::prelude::*;

use crate::audio::{PlaySfx, Sfx, Song, TransitionMusic};
use crate::cabinets::CABINETS;
use crate::cabinets::thrust_flier::cavern::{Cavern, CavernCamera};
use crate::cabinets::thrust_flier::view::{self as flier_view, PadPiece};
use crate::cabinets::thrust_flier::{self, WrenLastSeen, palette as two};
use crate::cabinets::tunneler;
use crate::cabinets::tunneler::field::{Field, cell_center};
use crate::cabinets::tunneler::view::{self as field_view, FieldRoot, Wreck};
use crate::display::{Backdrop, HALF_H};
use crate::flow::{CardReason, Screen};
use crate::font::{CELL_H, CELL_W, PixelText, text_at};
use crate::presentation::marquee::MarqueeLights;
use crate::sprites::Sprites;
use crate::tuning::Tuning;

use super::{CLEARED, Span, marquee, subtitle};

/// Length of the whole sequence, in seconds.
pub(super) const SECONDS: f32 = 6.0;
pub(super) const BOLT: Span = Span(0.0, 0.5);
pub(super) const HIT: Span = Span(0.5, 0.9);
pub(super) const GIVE: Span = Span(0.75, 1.75);
pub(super) const EJECT: Span = Span(0.75, 1.4);
pub(super) const DROP: Span = Span(1.4, 3.6);
pub(super) const CRASH: Span = Span(2.3, 2.9);
pub(super) const LAND: Span = Span(3.6, 4.6);
pub(super) const FOLD: Span = Span(4.6, 5.1);
pub(super) const CAPTION_1: Span = Span(0.1, 1.4);
pub(super) const CAPTION_2: Span = Span(4.2, SECONDS);

// The order the beats rely on, checked when compiling: the hit lands as
// the bolt arrives, the Hero is out before the view drops, the crash shows
// during the drop, the landing follows it, and the captions never share
// the screen.
const _: () = assert!(HIT.0 == BOLT.1 && EJECT.0 >= HIT.0 && EJECT.1 <= DROP.0);
const _: () = assert!(CRASH.0 > DROP.0 && CRASH.1 < DROP.1);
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
/// Where the bolt comes from, relative to the Wren: out of the Sink's
/// left wall.
const BOLT_FROM: Vec2 = Vec2::new(-120.0, 36.0);
const BOLT_SIZE: f32 = 3.0;
/// How fast things fall once the Pad gives way, px/s².
const FALL_G: f32 = 360.0;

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

/// How far something let go at the start of the give has fallen, px.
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

/// The Wren on screen: shaking when hit, then tumbling away below.
pub(super) fn wren_pose(t: f32, from: Vec2) -> (Vec2, f32) {
    let shake = if HIT.contains(t) {
        let k = 1.0 - HIT.at(t);
        Vec2::new((t * 97.0).sin(), (t * 71.0).cos()) * 2.0 * k
    } else {
        Vec2::ZERO
    };
    let give = (t - GIVE.0).max(0.0);
    let at = from + shake + Vec2::new(18.0 * give, -fallen(t));
    (at, -give * 1.2 * TAU)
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

#[derive(Resource)]
struct Eject {
    elapsed: f32,
    /// The Wren on screen as the Sink was left.
    from: Vec2,
    /// The Sink's root on screen before the drop.
    sink_y: f32,
    exit_pad: usize,
    land: Vec2,
    hit: bool,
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

#[derive(Component)]
enum Part {
    Bolt,
    Wren,
    Burst,
    Canopy,
    Hero,
    /// The flare as the wreck comes into view.
    WreckFlash,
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
    music.0 = Some(Song::BailOut);

    // The Sink as play left it.
    let cavern = thrust_flier::stage_cavern(1);
    let (camera, wren_at) = sink_view(&cavern, &last_seen, &tuning);
    let sink_y = flier_view::scene_y(camera);
    let sink = flier_view::spawn_cavern_scene(
        &mut commands,
        &sprites,
        &mut images,
        &cavern,
        Screen::CabinetTransition,
    );
    commands
        .entity(sink)
        .insert((Sink, Transform::from_xyz(0.0, sink_y, 0.0)));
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
        exit_pad: cavern.exit_pad(),
        land,
        hit: false,
        landed: false,
    });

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
    part(
        Part::Bolt,
        Sprite::from_color(two::VOLT, Vec2::splat(BOLT_SIZE)),
        (from + BOLT_FROM).extend(6.0),
    );
    part(
        Part::Wren,
        sprites.frame("c2_wren_heading", thrust_flier::CABINET, 0),
        from.extend(5.0),
    );
    part(
        Part::Burst,
        hidden(sprites.frame("burst", thrust_flier::CABINET, 0)),
        from.extend(6.5),
    );
    part(
        Part::Canopy,
        hidden(sprites.sprite("parachute", tunneler::CABINET)),
        from.extend(5.4),
    );
    part(
        Part::Hero,
        hidden(sprites.sprite("pilot", tunneler::CABINET)),
        from.extend(5.5),
    );
    part(
        Part::WreckFlash,
        hidden(sprites.frame("burst", tunneler::CABINET, 0)),
        field_view::WRECK_CENTRE.extend(4.0),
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

#[allow(clippy::too_many_arguments, clippy::type_complexity)]
fn update(
    mut commands: Commands,
    time: Res<Time>,
    sprites: Res<Sprites>,
    mut state: ResMut<Eject>,
    mut backdrop: ResMut<Backdrop>,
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
    mut wreck: Query<&mut Visibility, (With<Wreck>, Without<Caption>)>,
    mut parts: Query<(&Part, &mut Transform, &mut Sprite), (Without<PadPiece>, Without<Sink>)>,
    mut captions: Query<(&Caption, &mut Visibility), Without<Wreck>>,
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
        if piece.0 == state.exit_pad {
            transform.translation.y = (home.0 - fallen(t)).round();
            let alpha = 1.0 - GIVE.at(t);
            sprite.color = sprite.color.with_alpha(alpha);
        }
    }
    for mut visibility in &mut wreck {
        visibility.set_if_neq(if t >= CRASH.0 {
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
            Part::Bolt => {
                let k = BOLT.at(t);
                set_at(&mut transform, (state.from + BOLT_FROM).lerp(state.from, k));
                sprite.color = two::VOLT.with_alpha(f32::from(t < BOLT.1));
            }
            Part::Wren => {
                set_at(&mut transform, wren_at);
                transform.rotation = Quat::from_rotation_z(spin);
                sprite.color = shown(t < GIVE.1);
            }
            Part::Burst => {
                let k = HIT.at(t);
                set_at(&mut transform, state.from);
                if let Some(atlas) = &mut sprite.texture_atlas {
                    atlas.index = ((k * 3.0) as usize).min(2);
                }
                sprite.color = shown(HIT.contains(t));
                transform.scale = Vec3::splat(2.0);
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
                // folds down beside it.
                let open = t >= EJECT.1;
                let above = Vec2::Y * CANOPY_ABOVE;
                let at = hero_at
                    + Quat::from_rotation_z(sway)
                        .mul_vec3(above.extend(0.0))
                        .truncate();
                let folded = state.land + Vec2::new(14.0, -DIGGER_H / 2.0 + 3.0);
                set_at(&mut transform, at.lerp(folded, fold));
                transform.rotation = Quat::from_rotation_z(sway * (1.0 - fold));
                transform.scale = Vec3::new(1.0 - 0.5 * fold, 1.0 - 0.8 * fold, 1.0);
                let opening = smooth(Span(EJECT.1, EJECT.1 + 0.2).at(t));
                transform.scale.x *= opening.max(0.05);
                sprite.color = shown(open).with_alpha(f32::from(open) * (1.0 - fold * 0.6));
            }
            Part::WreckFlash => {
                let k = CRASH.at(t);
                set_at(
                    &mut transform,
                    field_view::WRECK_CENTRE + Vec2::Y * (rise - DROP_BY),
                );
                if let Some(atlas) = &mut sprite.texture_atlas {
                    atlas.index = ((k * 3.0) as usize).min(2);
                }
                transform.scale = Vec3::splat(3.0);
                sprite.color = shown(CRASH.contains(t));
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
            spawn.run_if(super::into_cabinet_3),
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

    /// Field 1-1's shaft floor: the top of the soil under its `~` rows.
    const FLOOR_Y: f32 = 56.0;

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
        let field_top = 104.0;
        assert!(field_top - DROP_BY < -HALF_H);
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
    fn the_wren_is_hit_where_play_left_it_then_tumbles_out_of_sight() {
        let from = Vec2::new(20.0, -60.0);
        assert_eq!(wren_pose(0.0, from), (from, 0.0));
        // Only the hit's shake moves it before the Pad gives way.
        assert!(wren_pose(GIVE.0, from).0.distance(from) < 3.0);
        let (gone, _) = wren_pose(GIVE.1, from);
        assert!(gone.y < -HALF_H - 8.0, "{gone}");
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
