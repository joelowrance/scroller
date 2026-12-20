//! The 3 → 4 Cabinet Transition: the last cage of BREACH LINE rises out of
//! a shaft at the foot of the Spire, the Hero steps out with the Strays it
//! saved, walks to the tower, jumps onto its wall and starts to climb, and
//! the view pans upward into the climber (`docs/cabinets/3-arena.md`,
//! "3 → 4", and `docs/cabinets/4-climber.md`, "Premise"). 6 seconds; the
//! spans are the constants below:
//!
//! - [`CLIMB_OUT`]: side-on, in Cabinet 3's colours. The cage rises out of
//!   its shaft and stops with a clank ([`CAGE_UP`]), its gate slides open
//!   ([`GATE`]), and the Hero steps out onto the surface. The Strays saved
//!   in Stage 2 (up to six, [`StraysCarried`]) climb out behind it and
//!   scatter off to the left, away from the tower. BREACH LINE's lit
//!   marquee over "CLEAR!" ([`CAPTION_1`]).
//! - [`WALK`]: the Hero runs right along the ground to the wall that fills
//!   the right of the screen.
//! - [`JUMP`]: the Hero leaps onto the wall and grabs hold.
//! - [`PAN`]: the Hero climbs and the view pans upward. The ground drops away
//!   below; the wall, the Hero and the backdrop cross-fade into Cabinet 4's
//!   colours ([`FADE`]). A landing, the first one up the tower, slides in
//!   from the top.
//! - [`HOP`]: the Hero hops onto the landing and stands. "HIGHWIRE /
//!   CABINET 4  VERTICAL CLIMBER" ([`CAPTION_2`]).
//!
//! Then Cabinet 4's Stage Card, whose Stage 1 opens on that landing. A music
//! sting, [`Song::Upswing`], runs under it.

use bevy::prelude::*;

use crate::audio::{PlaySfx, Sfx, Song, TransitionMusic};
use crate::cabinets::CABINETS;
use crate::cabinets::arena::StraysCarried;
use crate::display::{Backdrop, HALF_H, HALF_W};
use crate::flow::{CardReason, Screen};
use crate::font::{CELL_H, CELL_W, PixelText, text_at};
use crate::presentation::marquee::MarqueeLights;
use crate::sprites::Sprites;
use crate::sprites::palette::{BACKDROP, EXTRA, PALETTES};

use super::{CLEARED, Span, marquee, subtitle};

/// Length of the whole sequence, in seconds.
pub(super) const SECONDS: f32 = 6.0;
const CLIMB_OUT: Span = Span(0.0, 0.9);
const WALK: Span = Span(0.9, 1.8);
const JUMP: Span = Span(1.8, 2.4);
const PAN: Span = Span(2.4, 5.1);
const HOP: Span = Span(5.1, 5.5);
/// The colours cross-fade while the ground is already gone.
const FADE: Span = Span(2.9, 4.7);
const CAPTION_1: Span = Span(0.1, 2.1);
const CAPTION_2: Span = Span(4.7, SECONDS);
/// Within [`CLIMB_OUT`]: the cage rises to the surface, then its gate
/// slides open; the Hero steps out over the rest.
const CAGE_UP: Span = Span(0.0, 0.45);
const GATE: Span = Span(0.45, 0.65);
/// The Strays climb out this far apart, from this time, and scatter left,
/// each at its own speed (the slowest, then this much faster each); at
/// most this many.
const STRAYS_FROM: f32 = 0.75;
const STRAY_GAP: f32 = 0.15;
const STRAY_RUN: f32 = 48.0;
const STRAY_RUN_STEP: f32 = 9.0;
const MAX_STRAYS: u32 = 6;
/// `c3_stray`'s frames: look × (stand, wave, run).
const STRAY_POSES: usize = 3;
const STRAY_RUN_POSE: usize = 2;
const STRAY_LOOKS: usize = 4;
/// The Stray sprite is 8 × 10.
const STRAY_HALF_H: f32 = 5.0;

const _: () =
    assert!(CLIMB_OUT.1 <= WALK.0 && WALK.1 <= JUMP.0 && JUMP.1 <= PAN.0 && PAN.1 <= HOP.0);
const _: () = assert!(HOP.1 <= SECONDS && CAPTION_1.1 <= PAN.0 && CAPTION_2.0 >= FADE.1);
const _: () = assert!(CAGE_UP.1 == GATE.0 && GATE.1 < CLIMB_OUT.1 && STRAYS_FROM > GATE.1);

/// Palette indices: Cabinet 3 and Cabinet 4.
const FROM: usize = 2;
const TO: usize = 3;

const WALL_W: f32 = 96.0;
const WALL_H: f32 = 240.0;
/// Where the wall's face is: it fills the right of the screen.
const WALL_X: f32 = HALF_W - WALL_W;
/// The captions are centred on the open ground left of the wall, so neither
/// the marquees nor the subtitle's plate cut into the wall.
const CAPTION_X: f32 = ((-HALF_W + WALL_X) / 2.0).round();
/// Top of Cabinet 3's ground, as in the 2 → 3 Transition.
const GROUND_Y: f32 = -96.0;
/// The Hero sprite is 12 x 20.
const HERO_HALF_H: f32 = 10.0;
/// The cage's shaft, a gap of open dark down through the ground.
const HOLE_X: f32 = -40.0;
const HOLE_W: f32 = CAGE_W + 4.0;
/// The cage side-on: its size and its bars.
const CAGE_W: f32 = 24.0;
const CAGE_H: f32 = 28.0;
const BAR: f32 = 2.0;
/// The cage's floor starts this deep in the shaft, the Hero in it out of
/// sight below the screen.
const CAGE_START_Y: f32 = GROUND_Y - 44.0;
/// Where the Hero starts, below the screen in the cage.
#[cfg(test)]
const HOLE_START_Y: f32 = CAGE_START_Y + HERO_HALF_H;
/// Where the Hero steps out to beside the cage, and where it stops short of
/// the wall.
const START_X: f32 = HOLE_X + 22.0;
const STOP_X: f32 = WALL_X - 8.0;
/// Where the Hero hangs on the wall, in x and on screen in y.
const HANG_X: f32 = WALL_X - 6.0;
const HANG_Y: f32 = -20.0;
/// Where the Hero stands on the landing at the end (its feet on the top).
const STAND: Vec2 = Vec2::new(WALL_X - 20.0, -50.0);
/// How far the view rises in all.
const RISE: f32 = 300.0;
/// The landing: a row of ledge blocks beside the wall, 8 px thick.
const LANDING_BLOCKS: i32 = 6;
const BLOCK: f32 = 8.0;
const LANDING_Y: f32 = STAND.y - HERO_HALF_H - BLOCK / 2.0;

fn smooth(x: f32) -> f32 {
    x * x * (3.0 - 2.0 * x)
}

/// How far the view has risen.
fn rise(t: f32) -> f32 {
    RISE * smooth(PAN.at(t))
}

/// The cage's floor height: rising up the shaft to the surface.
fn cage_floor(t: f32) -> f32 {
    CAGE_START_Y + (GROUND_Y - CAGE_START_Y) * smooth(CAGE_UP.at(t))
}

/// How far the gate has slid up, 0 shut to 1 open.
fn gate_open(t: f32) -> f32 {
    smooth(GATE.at(t))
}

/// Where Stray `i` of `n` is, running left from the cage, and its frame;
/// `None` before it climbs out or once it's off the screen.
fn stray_at(i: u32, n: u32, t: f32) -> Option<(Vec2, usize)> {
    if i >= n.min(MAX_STRAYS) {
        return None;
    }
    let s = t - STRAYS_FROM - STRAY_GAP * i as f32;
    if s < 0.0 {
        return None;
    }
    let speed = STRAY_RUN + STRAY_RUN_STEP * ((i * 5) % MAX_STRAYS) as f32;
    let x = HOLE_X - speed * s;
    if x < -HALF_W - 8.0 {
        return None;
    }
    let look = i as usize % STRAY_LOOKS;
    Some((
        Vec2::new(x, GROUND_Y + STRAY_HALF_H),
        look * STRAY_POSES + STRAY_RUN_POSE,
    ))
}

/// 0 in Cabinet 3's colours, 1 in Cabinet 4's.
fn fade(t: f32) -> f32 {
    smooth(FADE.at(t))
}

fn backdrop_at(t: f32) -> Color {
    CABINETS[FROM].backdrop.mix(&CABINETS[TO].backdrop, fade(t))
}

/// The Hero's centre on screen and its frame of `c3_hero`.
fn hero_pose(t: f32) -> (Vec2, usize) {
    let ground = GROUND_Y + HERO_HALF_H;
    if t < GATE.1 {
        // Standing in the cage as it rises and its gate opens.
        return (Vec2::new(HOLE_X, cage_floor(t) + HERO_HALF_H), 0);
    }
    if t < CLIMB_OUT.1 {
        // Stepping out beside it.
        let k = (t - GATE.1) / (CLIMB_OUT.1 - GATE.1);
        let x = HOLE_X + (START_X - HOLE_X) * k;
        return (Vec2::new(x, ground), 1 + (t / 0.1) as usize % 4);
    }
    if t < WALK.1 {
        let x = START_X + (STOP_X - START_X) * WALK.at(t);
        return (Vec2::new(x, ground), 1 + (t / 0.1) as usize % 4);
    }
    if t < JUMP.1 {
        let k = JUMP.at(t);
        let x = STOP_X + (HANG_X - STOP_X) * k;
        // Up in an arc: over the top, then in against the wall.
        let y = ground + (HANG_Y - ground) * k + 14.0 * (k * std::f32::consts::PI).sin();
        return (Vec2::new(x, y), if k < 0.6 { 5 } else { 6 });
    }
    if t < PAN.1 {
        let bob = ((t - PAN.0) * 9.0).sin() * 2.0;
        return (
            Vec2::new(HANG_X, HANG_Y + bob),
            5 + ((t - PAN.0) / 0.2) as usize % 2,
        );
    }
    let k = smooth(HOP.at(t));
    let hop = 8.0 * (k * std::f32::consts::PI).sin();
    let from = Vec2::new(HANG_X, HANG_Y);
    (
        from.lerp(STAND, k) + Vec2::Y * hop,
        if k < 1.0 { 6 } else { 0 },
    )
}

#[derive(Resource)]
struct Climb {
    elapsed: f32,
    /// The Strays coming out of the cage.
    strays: u32,
}

#[derive(Component)]
enum Part {
    /// A tile of the wall, `0` or `1` in the stack, in palette `.1`.
    Wall(usize, usize),
    Ground(f32),
    /// A part of the cage, at this height over its floor.
    Cage(f32),
    /// The cage's gate, its bars sliding up.
    Gate,
    /// Stray `i`.
    Stray(u32),
    /// The Hero in palette `.0`.
    Hero(usize),
    Landing(f32),
}

/// Text shown during a span, with the backdrop-coloured plate behind it.
#[derive(Component)]
struct Caption(Span);

fn spawn(
    mut commands: Commands,
    sprites: Res<Sprites>,
    carried: Option<Res<StraysCarried>>,
    mut backdrop: ResMut<Backdrop>,
    mut music: ResMut<TransitionMusic>,
    mut images: ResMut<Assets<Image>>,
    mut layouts: ResMut<Assets<TextureAtlasLayout>>,
) {
    backdrop.0 = backdrop_at(0.0);
    music.0 = Some(Song::Upswing);
    let strays = carried.map_or(0, |c| c.0).min(MAX_STRAYS);
    commands.insert_resource(Climb {
        elapsed: 0.0,
        strays,
    });
    let three = PALETTES[FROM];
    let mut part = |part: Part, sprite: Sprite, at: Vec3| {
        commands.spawn((
            part,
            sprite,
            Transform::from_translation(at),
            DespawnOnExit(Screen::CabinetTransition),
        ));
    };
    let over = |mut sprite: Sprite| {
        sprite.color = Color::NONE;
        sprite
    };
    for cabinet in [FROM, TO] {
        let z = if cabinet == FROM { 0.0 } else { 0.1 };
        for stack in 0..2 {
            let sprite = sprites.sprite("c3_tower_wall", cabinet);
            let sprite = if cabinet == FROM {
                sprite
            } else {
                over(sprite)
            };
            part(
                Part::Wall(stack, cabinet),
                sprite,
                Vec3::new(WALL_X + WALL_W / 2.0, 0.0, 1.0 + z),
            );
        }
        let hero = sprites.frame("c3_hero", cabinet, 0);
        let hero = if cabinet == FROM { hero } else { over(hero) };
        part(Part::Hero(cabinet), hero, Vec3::new(START_X, 0.0, 5.0 + z));
    }
    let ground = sprites.frame_size("c3_ground").as_vec2().max(Vec2::ONE);
    for i in 0..=((WALL_X + HALF_W) / ground.x) as i32 {
        let x = -HALF_W + (i as f32 + 0.5) * ground.x;
        part(
            Part::Ground(GROUND_Y - ground.y / 2.0),
            sprites.sprite("c3_ground", FROM),
            Vec3::new(x, GROUND_Y - ground.y / 2.0, 2.0),
        );
    }
    // The shaft, a gap of open dark down through the ground.
    let hole_h = GROUND_Y + HALF_H + 8.0;
    part(
        Part::Ground(GROUND_Y - hole_h / 2.0),
        Sprite::from_color(three.color(BACKDROP), Vec2::new(HOLE_W, hole_h)),
        Vec3::new(HOLE_X, GROUND_Y - hole_h / 2.0, 2.1),
    );
    // The cage side-on: an Iron frame (floor, roof and back posts) and a
    // gate of bars across its front.
    let iron = three.color(EXTRA);
    for (dx, dy, size) in [
        (0.0, BAR / 2.0, Vec2::new(CAGE_W, BAR)),
        (0.0, CAGE_H - BAR / 2.0, Vec2::new(CAGE_W, BAR)),
        (
            -CAGE_W / 2.0 + BAR / 2.0,
            CAGE_H / 2.0,
            Vec2::new(BAR, CAGE_H),
        ),
        (
            CAGE_W / 2.0 - BAR / 2.0,
            CAGE_H / 2.0,
            Vec2::new(BAR, CAGE_H),
        ),
    ] {
        part(
            Part::Cage(dy),
            Sprite::from_color(iron, size),
            Vec3::new(HOLE_X + dx, CAGE_START_Y + dy, 2.2),
        );
    }
    for k in 0..4 {
        let x = HOLE_X - CAGE_W / 2.0 + 5.0 + 5.0 * k as f32;
        part(
            Part::Gate,
            Sprite::from_color(iron, Vec2::new(1.0, CAGE_H - 2.0 * BAR)),
            Vec3::new(x, CAGE_START_Y + CAGE_H / 2.0, 5.5),
        );
    }
    for i in 0..strays {
        let look = i as usize % STRAY_LOOKS;
        let mut sprite = sprites.frame("c3_stray", FROM, look * STRAY_POSES + STRAY_RUN_POSE);
        // The sprite faces right; they run left, away from the tower.
        sprite.flip_x = true;
        sprite.color = Color::NONE;
        part(Part::Stray(i), sprite, Vec3::new(HOLE_X, GROUND_Y, 5.2));
    }
    for i in 0..LANDING_BLOCKS {
        let x = WALL_X - BLOCK * (i as f32 + 0.5);
        part(
            Part::Landing(LANDING_Y + RISE),
            sprites.sprite("c3_ledge", TO),
            Vec3::new(x, LANDING_Y + RISE, 3.0),
        );
    }

    let mut caption = |text: &str, color: Color, y: f32, scale: u32, span: Span| {
        let size = Vec2::new(
            (text.chars().count() as u32 * CELL_W * scale) as f32 + 2.0,
            (CELL_H * scale) as f32 + 2.0,
        );
        commands.spawn((
            text_at(PixelText::new(text, color), CAPTION_X, y, scale),
            Visibility::Hidden,
            Caption(span),
            DespawnOnExit(Screen::CabinetTransition),
        ));
        commands.spawn((
            Sprite::from_color(backdrop_at(span.0), size),
            Transform::from_xyz(CAPTION_X, y.round(), 9.5),
            Visibility::Hidden,
            Caption(span),
            DespawnOnExit(Screen::CabinetTransition),
        ));
    };
    caption(CLEARED, CABINETS[FROM].accent, 44.0, 2, CAPTION_1);
    caption(&subtitle(TO), CABINETS[TO].accent, 46.0, 1, CAPTION_2);
    commands.spawn((
        marquee(TO, CAPTION_X, 74.0, &mut images, &mut layouts),
        Caption(CAPTION_2),
    ));
    // The machine just cleared signs off, already lit.
    commands
        .spawn((
            marquee(FROM, CAPTION_X, 74.0, &mut images, &mut layouts),
            Caption(CAPTION_1),
        ))
        .insert(MarqueeLights::already_on());
}

fn update(
    mut commands: Commands,
    time: Res<Time>,
    mut state: ResMut<Climb>,
    mut sfx: MessageWriter<PlaySfx>,
    mut backdrop: ResMut<Backdrop>,
    mut parts: Query<(&Part, &mut Transform, &mut Sprite)>,
    mut captions: Query<(&Caption, &mut Visibility)>,
    mut next: ResMut<NextState<Screen>>,
) {
    let before = state.elapsed;
    state.elapsed += time.delta_secs();
    let t = state.elapsed;
    if before < CAGE_UP.1 && t >= CAGE_UP.1 {
        sfx.write(PlaySfx(Sfx::CageClank));
    }
    backdrop.0 = backdrop_at(t);
    let rise = rise(t);
    let fade = fade(t);
    let (hero_at, frame) = hero_pose(t);
    for (part, mut transform, mut sprite) in &mut parts {
        match part {
            Part::Wall(stack, cabinet) => {
                let base = (-rise).rem_euclid(WALL_H) - WALL_H / 2.0;
                transform.translation.y = (base + *stack as f32 * WALL_H).round();
                if *cabinet == TO {
                    sprite.color = Color::WHITE.with_alpha(fade);
                }
            }
            Part::Ground(y) => transform.translation.y = (y - rise).round(),
            Part::Cage(dy) => transform.translation.y = (cage_floor(t) + dy - rise).round(),
            Part::Gate => {
                // Sliding up into the roof as it opens.
                let open = gate_open(t);
                let h = (CAGE_H - 2.0 * BAR) * (1.0 - open);
                sprite.custom_size = Some(Vec2::new(1.0, h.max(0.0)));
                transform.translation.y = (cage_floor(t) + CAGE_H - BAR - h / 2.0 - rise).round();
                sprite.color.set_alpha(if open < 1.0 { 1.0 } else { 0.0 });
            }
            Part::Stray(i) => match stray_at(*i, state.strays, t) {
                Some((at, frame)) => {
                    transform.translation.x = at.x.round();
                    transform.translation.y = (at.y - rise).round();
                    if let Some(atlas) = &mut sprite.texture_atlas {
                        atlas.index = frame;
                    }
                    sprite.color = Color::WHITE;
                }
                None => sprite.color = Color::NONE,
            },
            Part::Landing(y) => transform.translation.y = (y - rise).round(),
            Part::Hero(cabinet) => {
                transform.translation.x = hero_at.x.round();
                transform.translation.y = hero_at.y.round();
                if let Some(atlas) = &mut sprite.texture_atlas {
                    atlas.index = frame;
                }
                if *cabinet == TO {
                    sprite.color = Color::WHITE.with_alpha(fade);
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

pub(super) struct ClimbPlugin;

impl Plugin for ClimbPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            OnEnter(Screen::CabinetTransition),
            spawn.run_if(super::into_cabinet_4),
        )
        .add_systems(
            Update,
            update
                .run_if(in_state(Screen::CabinetTransition))
                .run_if(resource_exists::<Climb>),
        )
        .add_systems(
            OnExit(Screen::CabinetTransition),
            |mut commands: Commands| {
                commands.remove_resource::<Climb>();
            },
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::presentation::marquee::{BIG, size};

    #[test]
    fn the_captions_fit_between_the_screen_edge_and_the_wall() {
        let half_widths = [
            size(CABINETS[FROM].marquee, BIG).0 as f32 / 2.0,
            size(CABINETS[TO].marquee, BIG).0 as f32 / 2.0,
            // Text plus its one-pixel plate.
            (subtitle(TO).len() as u32 * CELL_W) as f32 / 2.0 + 1.0,
            (CLEARED.len() as u32 * CELL_W * 2) as f32 / 2.0 + 1.0,
        ];
        for half in half_widths {
            assert!(CAPTION_X - half >= -HALF_W, "{half}");
            assert!(CAPTION_X + half <= WALL_X, "{half}");
        }
    }

    #[test]
    fn the_hero_climbs_out_of_the_hole_and_ends_standing_on_the_landing() {
        let (at, _) = hero_pose(0.0);
        assert_eq!(at, Vec2::new(HOLE_X, HOLE_START_Y));
        assert!(at.y + HERO_HALF_H <= -HALF_H, "starts out of sight: {at}");
        let (at, frame) = hero_pose(CLIMB_OUT.1);
        assert_eq!(at, Vec2::new(START_X, GROUND_Y + HERO_HALF_H));
        assert!(
            (1..=4).contains(&frame),
            "walking from the moment it's out: {frame}"
        );
        // Beside the cage's shaft, not over it.
        const { assert!(START_X - 6.0 >= HOLE_X + HOLE_W / 2.0) };
        let (at, frame) = hero_pose(SECONDS);
        assert!(at.distance(STAND) < 1e-3, "{at}");
        assert_eq!(frame, 0);
        // Feet on the landing's top once the view has stopped.
        assert_eq!(LANDING_Y + RISE - rise(SECONDS), LANDING_Y);
        assert_eq!(STAND.y - HERO_HALF_H, LANDING_Y + BLOCK / 2.0);
    }

    #[test]
    fn the_hero_never_jumps_between_beats() {
        let mut last = hero_pose(0.0).0;
        let mut t = 0.0;
        while t < SECONDS {
            t += 0.01;
            let at = hero_pose(t).0;
            assert!(at.distance(last) < 4.0, "{t}: {last} -> {at}");
            last = at;
        }
    }

    #[test]
    fn the_view_rises_then_rests_and_the_colours_finish_before_the_hop() {
        assert_eq!(rise(0.0), 0.0);
        assert_eq!(rise(SECONDS), RISE);
        const { assert!(FADE.0 > PAN.0 && FADE.1 <= PAN.1) };
        assert_eq!(backdrop_at(0.0), CABINETS[FROM].backdrop);
        assert_eq!(backdrop_at(SECONDS), CABINETS[TO].backdrop);
        // The ground is below the screen before the colours start to change.
        assert!(GROUND_Y - rise(FADE.0) < -HALF_H);
    }

    #[test]
    fn the_cage_rises_to_the_surface_then_opens() {
        assert_eq!(cage_floor(0.0), CAGE_START_Y);
        assert_eq!(cage_floor(CAGE_UP.1), GROUND_Y);
        assert_eq!(gate_open(GATE.0), 0.0);
        assert_eq!(gate_open(GATE.1), 1.0);
        // The Hero stands in it, on its floor, until the gate is open.
        let (at, _) = hero_pose(CAGE_UP.1);
        assert_eq!(at, Vec2::new(HOLE_X, GROUND_Y + HERO_HALF_H));
    }

    #[test]
    fn the_strays_climb_out_after_the_hero_and_run_off_left() {
        // None without Strays saved, at most six however many.
        assert!(stray_at(0, 0, 1.5).is_none());
        assert!(stray_at(6, 9, 1.5).is_none());
        assert!(stray_at(5, 9, 1.5).is_some());
        for i in 0..MAX_STRAYS {
            assert!(stray_at(i, 6, GATE.1).is_none(), "{i} waits for the Hero");
            let (a, frame) = stray_at(i, 6, STRAYS_FROM + STRAY_GAP * i as f32 + 0.1).unwrap();
            let (b, _) = stray_at(i, 6, STRAYS_FROM + STRAY_GAP * i as f32 + 0.3).unwrap();
            assert!(b.x < a.x, "running left, away from the tower");
            assert_eq!(frame % STRAY_POSES, STRAY_RUN_POSE);
            // Out of sight, off the left or below as the view rises, early
            // in the colours' change.
            let t = FADE.0 + 0.4;
            let gone =
                stray_at(i, 6, t).is_none_or(|(at, _)| at.y + STRAY_HALF_H - rise(t) < -HALF_H);
            assert!(gone, "{i}");
        }
    }
}
