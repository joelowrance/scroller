//! Drawing the cavern and the fuel gauge.
//!
//! The cavern is drawn under one root, [`CavernView`], placed so that its
//! children's local positions are cavern space; moving the root moves the
//! whole cavern with the camera. Rock is baked into a few big images from
//! the `c2_rock` tiles, shaded deeper away from the air ([`rock_art`]);
//! Pads likewise use `c2_pad` / `c2_pad_exit`
//! when they exist. The Stage's far rock (its `far` sprite) sits behind
//! the open air under the same root, scrolling at half the camera's speed
//! ([`FarRock`]), with the deep rock (`c2_cave_deep`) composited into its
//! gaps ([`compose_backdrop`]).

use bevy::prelude::*;

use super::cavern::{
    COLS, Cavern, CavernCamera, PAD_TILES, PLAY_CENTER_Y, PLAY_HALF_H, TILE, Tile, Wind,
};
use super::palette::{DUSK, EMBER, FOAM, ORCHID, STEEL};
use super::wren::{Pilot, Wren, WrenEngine};
use super::{CABINET, rock_art, tuning::ThrustFlierTuning};
use crate::display::{HALF_H, HALF_W};
use crate::flow::Screen;
use crate::sprites::{SheetPixels, Sprites, pixel_image, sprite_pixels};
use std::f32::consts::{FRAC_PI_2, PI};

#[derive(Component)]
pub struct CavernView;

/// One of a Pad's two lamps.
#[derive(Component)]
pub struct PadLight(pub usize);

/// A Pad's deck, drawn from its sprite: its running lights chase while it
/// refuels the Wren.
#[derive(Component)]
pub struct PadDeck(pub usize);

/// `c2_pad_light` frames.
const LAMP_OFF: usize = 0;
const LAMP_LIT: usize = 1;
/// `c2_pad` / `c2_pad_exit` frames: at rest, then the two chase frames.
const DECK_REST: usize = 0;
const DECK_CHASE: [usize; 2] = [1, 2];
/// Seconds per chase frame.
const CHASE_SECONDS: f32 = 0.1;

/// A wind streak crossing two vent tiles. It stays put; its frames move the
/// dash (`c2_wind`, one frame per pixel of travel).
#[derive(Component)]
pub struct Streak {
    /// Pixels ahead of the clock, so neighbours run out of step.
    phase: f32,
    /// The gusting vent it is in, if its vent gusts.
    gust: Option<usize>,
}

/// A vent's grille, set into the rock face its air blows out of: open while
/// the vent blows, shut while a gusting vent rests.
#[derive(Component)]
pub struct VentGrille {
    /// The gusting vent it feeds, if its vent gusts.
    gust: Option<usize>,
}

/// `c2_vent` frames: open, open with its slots stirred, shut.
const VENT_OPEN: [usize; 2] = [0, 1];
const VENT_SHUT: usize = 2;
/// Seconds per frame of an open grille's flutter.
const VENT_FLUTTER_SECONDS: f32 = 0.12;
/// `c2_wind` frames, one per pixel a streak has crossed its two tiles.
const STREAK_FRAMES: usize = 2 * TILE as usize;

#[derive(Component)]
pub struct FuelFill;

/// The bright tick at the fuel bar's end while a Pad refuels the Wren.
#[derive(Component)]
pub struct FuelTick;

/// Width of the fuel gauge's bar at a full base tank, px.
const GAUGE_W: f32 = 40.0;
/// Speed of the wind streaks, px/s.
const STREAK_SPEED: f32 = 24.0;

/// The far rock layer, a child of a cavern scene's root, holding the range
/// of camera heights play can reach in this cavern.
#[derive(Component, Clone, Copy, Debug, PartialEq)]
pub struct FarRock {
    lo: f32,
    hi: f32,
}

/// How fast the far rock moves on screen, as a share of the cavern's speed.
pub const FAR_PARALLAX: f32 = 0.5;
/// Its depth under the cavern root: behind the vents' streaks and the rock.
const FAR_Z: f32 = -0.5;
/// The deep rock's sprite, seen through the far rock's gaps (#172).
const DEEP_SPRITE: &str = "c2_cave_deep";

impl FarRock {
    fn new(cavern: &Cavern) -> Self {
        Self {
            lo: CavernCamera::clamped(f32::NEG_INFINITY, cavern.height()),
            hi: CavernCamera::clamped(f32::INFINITY, cavern.height()),
        }
    }

    /// The layer's height under the cavern root when the root is at
    /// `root_y`. Within play's camera range the layer lags the rock by
    /// [`FAR_PARALLAX`]; beyond it (a Transition scrolling the cavern
    /// away) it holds still against the rock, so it leaves with it.
    pub fn offset(self, root_y: f32) -> f32 {
        let camera = (PLAY_CENTER_Y - root_y).clamp(self.lo, self.hi);
        ((1.0 - FAR_PARALLAX) * (camera - self.lo)).round()
    }

    /// The layer's own span (bottom, top), cavern space at offset 0: just
    /// enough to fill the play area at every camera height, so it never
    /// shows past the cavern's ends.
    pub fn span(self) -> (f32, f32) {
        (
            self.lo - PLAY_HALF_H,
            self.lo + FAR_PARALLAX * (self.hi - self.lo) + PLAY_HALF_H,
        )
    }
}

/// One of a Pad's pieces (its top or a light), for the 2 → 3 Transition,
/// which drops the Exit Pad.
#[derive(Component)]
pub struct PadPiece(pub usize);

pub(super) fn spawn_cavern(
    commands: &mut Commands,
    sprites: &Sprites,
    images: &mut Assets<Image>,
    cavern: &Cavern,
) {
    let root = spawn_cavern_scene(commands, sprites, images, cavern, Screen::Playing);
    commands.entity(root).insert(CavernView);
}

/// Draws a cavern under a new root, with no camera: the root's position is
/// the screen position of cavern space's origin (see [`scene_y`]). The
/// Cabinet Transitions draw Stage caverns with it too, so they match play.
/// Everything is despawned on leaving `screen`.
pub fn spawn_cavern_scene(
    commands: &mut Commands,
    sprites: &Sprites,
    images: &mut Assets<Image>,
    cavern: &Cavern,
    screen: Screen,
) -> Entity {
    let root = commands
        .spawn((
            Transform::default(),
            Visibility::default(),
            DespawnOnExit(screen),
        ))
        .id();
    let rock = rock_art::bake(
        cavern,
        crate::sprites::sprite_pixels("c2_rock", CABINET).as_ref(),
    );
    for start in (0..cavern.rows()).step_by(rock_art::CHUNK_ROWS) {
        let rows = start..(start + rock_art::CHUNK_ROWS).min(cavern.rows());
        let (size, rgba) = rock.chunk(rows);
        let corner = cavern.corner(0.0, start as f32);
        let half = size.as_vec2() / 2.0;
        commands.spawn((
            Sprite::from_image(images.add(crate::sprites::pixel_image(size, rgba))),
            Transform::from_xyz(corner.x + half.x, corner.y - half.y, 1.0),
            ChildOf(root),
        ));
    }
    spawn_far_rock(commands, sprites, images, cavern, root);

    for (i, pad) in cavern.pads.iter().enumerate() {
        let w = PAD_TILES as f32 * TILE;
        let name = match pad.kind {
            super::cavern::PadKind::Exit => "c2_pad_exit",
            _ => "c2_pad",
        };
        let at = Vec2::new(pad.centre(), pad.top - TILE / 2.0);
        if sprites.frame_count(name) > 0 {
            commands.spawn((
                PadPiece(i),
                PadDeck(i),
                sprites.sprite(name, CABINET),
                Transform::from_translation(at.extend(2.0)),
                ChildOf(root),
            ));
        } else {
            commands.spawn((
                PadPiece(i),
                Sprite::from_color(STEEL, Vec2::new(w, TILE)),
                Transform::from_translation(at.extend(2.0)),
                ChildOf(root),
            ));
        }
        let lamp = sprites.frame_count("c2_pad_light") > 0;
        for side in [-1.0, 1.0] {
            // A lamp post on each end of the deck, lit (play blinks it).
            let (look, at) = if lamp {
                (
                    sprites.frame("c2_pad_light", CABINET, LAMP_LIT),
                    Vec2::new(pad.centre() + side * (w / 2.0 - 1.5), pad.top + 2.5),
                )
            } else {
                (
                    Sprite::from_color(ORCHID, Vec2::splat(2.0)),
                    Vec2::new(pad.centre() + side * (w / 2.0 - 2.0), pad.top + 1.0),
                )
            };
            commands.spawn((
                PadLight(i),
                PadPiece(i),
                look,
                Transform::from_translation(at.extend(3.0)),
                ChildOf(root),
            ));
        }
    }

    // Streaks cover every vent tile, two tiles each, out of step.
    for streak in vent_streaks(cavern) {
        let (c, r) = streak.tile;
        let corner = cavern.corner(c as f32, r as f32);
        let at = corner + Vec2::new(TILE / 2.0, -TILE / 2.0) + streak.reach * TILE / 2.0;
        commands.spawn((
            Streak {
                phase: ((c * 7 + r * 3) % 16) as f32,
                gust: gust_of(cavern, (c, r)),
            },
            // Mid-way where nothing steps it (a Transition).
            sprites.frame("c2_wind", CABINET, STREAK_FRAMES / 2),
            // Drawn rising; turned to run with its air.
            Transform::from_translation(at.extend(0.5))
                .with_rotation(Quat::from_rotation_z(wind_turn(streak.wind))),
            ChildOf(root),
        ));
    }

    for grille in vent_grilles(cavern) {
        let corner = cavern.corner(grille.rock.0 as f32, grille.rock.1 as f32);
        let at = corner + Vec2::new(TILE / 2.0, -TILE / 2.0);
        commands.spawn((
            VentGrille {
                gust: gust_of(cavern, grille.vent),
            },
            sprites.frame("c2_vent", CABINET, VENT_OPEN[0]),
            Transform::from_translation(at.extend(1.5))
                .with_rotation(Quat::from_rotation_z(grille.turn)),
            ChildOf(root),
        ));
    }
    root
}

/// The gusting vent holding a vent tile, if it gusts.
fn gust_of(cavern: &Cavern, tile: (i32, i32)) -> Option<usize> {
    cavern.gusts.iter().position(|g| g.tiles.contains(&tile))
}

/// Where a vent's grille goes: in the rock tile `rock` that the air of the
/// vent tile `vent` blows out of, turned by `turn` from upright (its slats
/// on the tile's top face, for an updraft).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct GrilleAt {
    pub rock: (i32, i32),
    pub vent: (i32, i32),
    pub turn: f32,
}

/// Every vent grille: one in each rock tile directly upwind of a vent tile.
/// A vent that opens out of the air has none there.
pub fn vent_grilles(cavern: &Cavern) -> Vec<GrilleAt> {
    let mut grilles = Vec::new();
    for r in 0..cavern.rows() as i32 {
        for c in 0..COLS as i32 {
            let (Tile::Wind(wind) | Tile::Calm(wind)) = cavern.tile(c, r) else {
                continue;
            };
            // Rows count down, so the air's +y is one row up.
            let d = wind.dir();
            let rock = (c - d.x as i32, r + d.y as i32);
            let turn = wind_turn(wind);
            let inside = rock.0 >= 0 && rock.0 < COLS as i32;
            if inside && cavern.tile(rock.0, rock.1) == Tile::Rock {
                grilles.push(GrilleAt {
                    rock,
                    vent: (c, r),
                    turn,
                });
            }
        }
    }
    grilles
}

/// Whether a vent shows as blowing: always, unless it gusts; a gusting vent
/// while it blows, flickering (`flicker`) while it sputters.
fn vent_shown(gust: Option<&super::cavern::Gust>, flicker: bool) -> bool {
    gust.is_none_or(|g| if g.sputter { flicker } else { g.blowing })
}

/// Where a wind streak goes: it covers vent tile `tile` and the one next to
/// it along `reach` (cavern space), and runs with `wind`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct StreakAt {
    pub tile: (i32, i32),
    pub reach: Vec2,
    pub wind: Wind,
}

/// The streaks covering every vent tile, two tiles each. Along its air, every
/// other tile from the vent's upwind edge holds one, reaching downwind; the
/// last tile of an odd run reaches back upwind instead.
pub fn vent_streaks(cavern: &Cavern) -> Vec<StreakAt> {
    let wind_at = |c: i32, r: i32| match cavern.tile(c, r) {
        Tile::Wind(w) | Tile::Calm(w) => Some(w),
        _ => None,
    };
    let mut streaks = Vec::new();
    for r in 0..cavern.rows() as i32 {
        for c in 0..COLS as i32 {
            let Some(wind) = wind_at(c, r) else {
                continue;
            };
            // One tile along the air; rows count down.
            let d = wind.dir();
            let (dc, dr) = (d.x as i32, -(d.y as i32));
            let mut upwind = 0;
            while wind_at(c - dc * (upwind + 1), r - dr * (upwind + 1)) == Some(wind) {
                upwind += 1;
            }
            if upwind % 2 != 0 {
                continue;
            }
            let downwind = wind_at(c + dc, r + dr) == Some(wind);
            let reach = if downwind || upwind == 0 { d } else { -d };
            streaks.push(StreakAt {
                tile: (c, r),
                reach,
                wind,
            });
        }
    }
    streaks
}

/// How far to turn vent art drawn for an updraft (a streak rising, a
/// grille's slots facing up) to suit `wind`.
pub fn wind_turn(wind: Wind) -> f32 {
    match wind {
        Wind::Up => 0.0,
        Wind::Down => PI,
        Wind::Left => FRAC_PI_2,
        Wind::Right => -FRAC_PI_2,
    }
}

/// The `c2_wind` frame of a streak `now` seconds into play: how many whole
/// pixels it has crossed its two tiles, at [`STREAK_SPEED`].
pub fn streak_frame(now: f32, phase: f32) -> usize {
    ((now * STREAK_SPEED + phase) % STREAK_FRAMES as f32) as usize % STREAK_FRAMES
}

/// The `c2_vent` frame of a grille `now` seconds into play.
pub fn grille_frame(open: bool, now: f32) -> usize {
    if open {
        VENT_OPEN[(now / VENT_FLUTTER_SECONDS) as usize % VENT_OPEN.len()]
    } else {
        VENT_SHUT
    }
}

/// The far rock with the deep rock filling its gaps, as RGBA pixels: one
/// image, so the deep rock costs nothing to draw. `None` unless both are one
/// frame of the same size.
pub fn compose_backdrop(far: &SheetPixels, deep: &SheetPixels) -> Option<Vec<u8>> {
    if far.frames != 1 || deep.frames != 1 || far.frame_size != deep.frame_size {
        return None;
    }
    let mut rgba = far.rgba.clone();
    for (px, behind) in rgba.chunks_mut(4).zip(deep.rgba.chunks(4)) {
        if px[3] == 0 {
            px.copy_from_slice(behind);
        }
    }
    Some(rgba)
}

/// Tiles the cavern's far rock over [`FarRock::span`], under `root`, with
/// the deep rock composited into its gaps when there is one.
fn spawn_far_rock(
    commands: &mut Commands,
    sprites: &Sprites,
    images: &mut Assets<Image>,
    cavern: &Cavern,
    root: Entity,
) {
    let Some(name) = cavern.far.as_deref() else {
        return;
    };
    if sprites.frame_count(name) == 0 {
        return;
    }
    let size = sprites.frame_size(name).as_vec2();
    let composed = sprite_pixels(name, CABINET)
        .zip(sprite_pixels(DEEP_SPRITE, CABINET))
        .and_then(|(far, deep)| compose_backdrop(&far, &deep))
        .map(|rgba| images.add(pixel_image(size.as_uvec2(), rgba)));
    let tile = || match &composed {
        Some(image) => Sprite::from_image(image.clone()),
        None => sprites.sprite(name, CABINET),
    };
    let far = FarRock::new(cavern);
    let (bottom, top) = far.span();
    let layer = commands
        .spawn((
            far,
            Transform::from_xyz(0.0, 0.0, FAR_Z),
            Visibility::default(),
            ChildOf(root),
        ))
        .id();
    let rows = ((top - bottom) / size.y).ceil().max(1.0) as usize;
    let cols = (2.0 * HALF_W / size.x).ceil().max(1.0) as usize;
    for row in 0..rows {
        for col in 0..cols {
            let at = Vec2::new(
                -HALF_W + (col as f32 + 0.5) * size.x,
                bottom + (row as f32 + 0.5) * size.y,
            );
            commands.spawn((
                tile(),
                Transform::from_translation(at.extend(0.0)),
                ChildOf(layer),
            ));
        }
    }
}

/// Keeps each far rock layer at its parallax offset under its cavern root,
/// wherever the root went this frame (play's camera or a Transition).
pub fn place_far_rock(
    mut layers: Query<(&FarRock, &ChildOf, &mut Transform)>,
    roots: Query<&Transform, Without<FarRock>>,
) {
    for (far, parent, mut transform) in &mut layers {
        if let Ok(root) = roots.get(parent.parent()) {
            transform.translation.y = far.offset(root.translation.y);
        }
    }
}

/// Where a cavern scene's root goes on screen under this camera.
pub fn scene_y(camera: CavernCamera) -> f32 {
    PLAY_CENTER_Y - camera.0
}

/// Keeps the cavern under the camera.
pub(super) fn place_cavern(
    camera: Res<CavernCamera>,
    mut root: Single<&mut Transform, With<CavernView>>,
) {
    root.translation.y = scene_y(*camera);
}

/// Sets a sprite's atlas frame, touching it only when it changes.
fn set_frame(sprite: &mut Mut<Sprite>, frame: usize) {
    let stale = sprite
        .texture_atlas
        .as_ref()
        .is_some_and(|a| a.index != frame);
    if stale && let Some(atlas) = &mut sprite.texture_atlas {
        atlas.index = frame;
    }
}

/// Drifts the wind streaks (gone while a gusting vent rests, flickering
/// while it sputters) and steps their frames, opens and shuts the vent
/// grilles the same way, blinks the lamps of Pads not yet landed on, and runs
/// the deck lights of the Pad refuelling the Wren.
#[allow(clippy::type_complexity)]
pub(super) fn animate(
    time: Res<Time>,
    cavern: Res<Cavern>,
    engine: Res<WrenEngine>,
    pilot: Single<&Pilot, With<Wren>>,
    mut streaks: Query<
        (&Streak, &mut Sprite, &mut Visibility),
        (Without<PadLight>, Without<PadDeck>, Without<VentGrille>),
    >,
    mut grilles: Query<
        (&VentGrille, &mut Sprite),
        (Without<Streak>, Without<PadLight>, Without<PadDeck>),
    >,
    mut lights: Query<
        (&PadLight, &mut Sprite, &mut Visibility),
        (Without<Streak>, Without<PadDeck>),
    >,
    mut decks: Query<(&PadDeck, &mut Sprite), Without<PadLight>>,
) {
    let now = time.elapsed_secs();
    let flicker = (now * 10.0).fract() < 0.5;
    for (s, mut sprite, mut vis) in &mut streaks {
        set_frame(&mut sprite, streak_frame(now, s.phase));
        // A sputter shows streaks flickering whichever way it switches.
        let shown = vent_shown(s.gust.and_then(|i| cavern.gusts.get(i)), flicker);
        vis.set_if_neq(if shown {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        });
    }
    for (grille, mut sprite) in &mut grilles {
        let open = vent_shown(grille.gust.and_then(|i| cavern.gusts.get(i)), flicker);
        set_frame(&mut sprite, grille_frame(open, now));
    }
    let on = (now * 2.0).fract() < 0.5;
    for (light, mut sprite, mut vis) in &mut lights {
        let lit = on || pilot.visited.get(light.0).copied().unwrap_or(false);
        if let Some(atlas) = &mut sprite.texture_atlas {
            // A lamp post stays; only its lamp goes dark.
            let frame = if lit { LAMP_LIT } else { LAMP_OFF };
            if atlas.index != frame {
                atlas.index = frame;
            }
        } else {
            vis.set_if_neq(if lit {
                Visibility::Inherited
            } else {
                Visibility::Hidden
            });
        }
    }
    let refuelling = refuelling_pad(&pilot.flight, engine.0.tank);
    for (deck, mut sprite) in &mut decks {
        let frame = deck_frame(deck.0, refuelling, now);
        if let Some(atlas) = &mut sprite.texture_atlas
            && atlas.index != frame
        {
            atlas.index = frame;
        }
    }
}

/// The Pad refilling the Wren's tank, if it is landed and not yet full.
pub fn refuelling_pad(f: &super::flight::Flight, tank: f32) -> Option<usize> {
    match f.state {
        super::flight::State::Landed(pad) if f.fuel < tank => Some(pad),
        _ => None,
    }
}

/// Pad `pad`'s deck frame at time `now`: its lights chase while it is the
/// one refuelling the Wren.
pub fn deck_frame(pad: usize, refuelling: Option<usize>, now: f32) -> usize {
    if refuelling == Some(pad) {
        DECK_CHASE[(now / CHASE_SECONDS) as usize % DECK_CHASE.len()]
    } else {
        DECK_REST
    }
}

pub(super) fn spawn_gauge(commands: &mut Commands) {
    let x = -HALF_W + 4.0;
    let y = -HALF_H + 4.0;
    commands.spawn((
        Sprite::from_color(STEEL, Vec2::new(GAUGE_W + 2.0, 5.0)),
        Transform::from_xyz(x + GAUGE_W / 2.0, y, 40.0),
        DespawnOnExit(Screen::Playing),
    ));
    // The empty track, so a low tank reads as a short bar in a long slot.
    commands.spawn((
        Sprite::from_color(DUSK, Vec2::new(GAUGE_W, 3.0)),
        Transform::from_xyz(x + GAUGE_W / 2.0, y, 40.5),
        DespawnOnExit(Screen::Playing),
    ));
    commands.spawn((
        FuelFill,
        Sprite::from_color(FOAM, Vec2::new(GAUGE_W, 3.0)),
        Transform::from_xyz(x + GAUGE_W / 2.0, y, 41.0),
        DespawnOnExit(Screen::Playing),
    ));
    commands.spawn((
        FuelTick,
        Sprite::from_color(ORCHID, Vec2::new(1.0, 3.0)),
        Transform::from_xyz(x, y, 42.0),
        Visibility::Hidden,
        DespawnOnExit(Screen::Playing),
    ));
}

/// The fuel gauge: the bar's length is the fuel. Low, it turns Ember and
/// flashes; while a Pad refills it, an Orchid tick blinks at its end.
#[allow(clippy::type_complexity)]
pub(super) fn show_fuel(
    time: Res<Time>,
    tuning: Res<crate::tuning::Tuning>,
    engine: Res<WrenEngine>,
    pilot: Single<&Pilot, With<Wren>>,
    mut fill: Single<
        (&mut Sprite, &mut Transform, &mut Visibility),
        (With<FuelFill>, Without<FuelTick>),
    >,
    mut tick: Single<(&mut Transform, &mut Visibility), (With<FuelTick>, Without<FuelFill>)>,
    mut last: Local<f32>,
) {
    let t: &ThrustFlierTuning = &tuning.thrust_flier;
    let fuel = pilot.flight.fuel;
    let now = time.elapsed_secs();
    // The bar is the whole tank, however big F has made it.
    let w = (GAUGE_W * fuel / engine.0.tank.max(1.0)).round().max(0.0);
    let (sprite, transform, vis) = &mut *fill;
    sprite.custom_size = Some(Vec2::new(w.max(0.5), 3.0));
    transform.translation.x = -HALF_W + 5.0 + w / 2.0;
    let low = fuel < engine.0.tank * t.fuel.low;
    sprite.color = if low { EMBER } else { FOAM };
    let flash = low && (now * 4.0).fract() < 0.5;
    vis.set_if_neq(if flash || w <= 0.0 {
        Visibility::Hidden
    } else {
        Visibility::Inherited
    });
    let refuelling = fuel > *last && fuel < engine.0.tank;
    *last = fuel;
    let (tick_at, tick_vis) = &mut *tick;
    tick_at.translation.x = -HALF_W + 5.0 + w - 0.5;
    tick_vis.set_if_neq(if refuelling && (now * 8.0).fract() < 0.5 {
        Visibility::Inherited
    } else {
        Visibility::Hidden
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cabinets::thrust_flier::stage_cavern;
    use crate::sprites::sprite_text;

    fn cameras(far: FarRock) -> impl Iterator<Item = f32> {
        (0..=64).map(move |i| far.lo + (far.hi - far.lo) * i as f32 / 64.0)
    }

    fn root_y(camera: f32) -> f32 {
        scene_y(CavernCamera(camera))
    }

    /// Vents read clearly (#172): each vent the air blows out of rock has a
    /// grille in that rock, turned to face its air, and both Stages have some.
    #[test]
    fn every_vent_out_of_rock_has_a_grille_facing_its_air() {
        for stage in 0..2 {
            let cavern = stage_cavern(stage);
            let grilles = vent_grilles(&cavern);
            assert!(!grilles.is_empty(), "Stage {stage} has no grilles");
            for g in &grilles {
                assert_eq!(cavern.tile(g.rock.0, g.rock.1), Tile::Rock);
                let (Tile::Wind(wind) | Tile::Calm(wind)) = cavern.tile(g.vent.0, g.vent.1) else {
                    panic!("{g:?} feeds no vent");
                };
                // Upright faces +y; the turn must face the grille along the air.
                let faces = Vec2::from_angle(g.turn).rotate(Vec2::Y);
                assert!(faces.distance(wind.dir()) < 1e-4, "{g:?} faces {faces}");
                let step = (g.vent.0 - g.rock.0, g.rock.1 - g.vent.1);
                assert_eq!(Vec2::new(step.0 as f32, step.1 as f32), wind.dir());
            }
            for r in 0..cavern.rows() as i32 {
                for c in 0..COLS as i32 {
                    let (Tile::Wind(wind) | Tile::Calm(wind)) = cavern.tile(c, r) else {
                        continue;
                    };
                    let d = wind.dir();
                    let up = (c - d.x as i32, r + d.y as i32);
                    if up.0 >= 0 && up.0 < COLS as i32 && cavern.tile(up.0, up.1) == Tile::Rock {
                        assert!(grilles.iter().any(|g| g.rock == up && g.vent == (c, r)));
                    }
                }
            }
        }
    }

    #[test]
    fn a_streak_crosses_its_tile_a_pixel_a_frame_out_of_step_with_its_neighbours() {
        let step = 1.0 / STREAK_SPEED;
        let frames: Vec<usize> = (0..18)
            .map(|i| streak_frame(i as f32 * step + step / 2.0, 0.0))
            .collect();
        let expected: Vec<usize> = (0..18).map(|i| i % 16).collect();
        assert_eq!(frames, expected);
        assert_eq!(streak_frame(step / 2.0, 3.0), 3);
        // Its art grows in at the bottom and breaks up off the top.
        let art = crate::sprites::sprite_pixels("c2_wind", CABINET).unwrap();
        let lit = |f: u32| (0..16).filter(|&y| art.pixel(f, 0, y)[3] > 0).count();
        assert_eq!(art.frames as usize, STREAK_FRAMES);
        assert_eq!((lit(0), lit(3), lit(8), lit(12), lit(15)), (1, 3, 6, 3, 1));
    }

    /// Every vent tile is under a streak, and no streak reaches out of its vent
    /// (but a vent one tile long, which has nowhere else to reach).
    #[test]
    fn streaks_cover_every_vent_tile_and_stay_in_their_vent() {
        for stage in 0..2 {
            let cavern = stage_cavern(stage);
            let streaks = vent_streaks(&cavern);
            let mut covered = std::collections::HashSet::new();
            for s in &streaks {
                let other = (s.tile.0 + s.reach.x as i32, s.tile.1 - s.reach.y as i32);
                assert_eq!(s.reach.abs(), s.wind.dir().abs());
                covered.insert(s.tile);
                if let Tile::Wind(w) | Tile::Calm(w) = cavern.tile(other.0, other.1)
                    && w == s.wind
                {
                    covered.insert(other);
                }
            }
            let mut vents = 0;
            for r in 0..cavern.rows() as i32 {
                for c in 0..COLS as i32 {
                    if let Tile::Wind(_) | Tile::Calm(_) = cavern.tile(c, r) {
                        vents += 1;
                        assert!(covered.contains(&(c, r)), "({c}, {r}) has no streak");
                    }
                }
            }
            assert!(
                streaks.len() * 2 <= vents + vents / 4,
                "{} streaks",
                streaks.len()
            );
        }
    }

    #[test]
    fn a_grille_flutters_while_its_vent_blows_and_shuts_while_it_rests() {
        let open: Vec<usize> = (0..4)
            .map(|i| grille_frame(true, i as f32 * VENT_FLUTTER_SECONDS + 0.01))
            .collect();
        assert_eq!(open, [0, 1, 0, 1]);
        assert_eq!(grille_frame(false, 0.3), VENT_SHUT);
        let gust = |blowing, sputter| super::super::cavern::Gust {
            wind: Wind::Up,
            tiles: vec![],
            on: 0.0,
            off: 0.0,
            clock: 0.0,
            blowing,
            sputter,
        };
        assert!(vent_shown(None, false));
        assert!(vent_shown(Some(&gust(true, false)), false));
        assert!(!vent_shown(Some(&gust(false, false)), true));
        assert!(vent_shown(Some(&gust(false, true)), true));
        assert!(!vent_shown(Some(&gust(true, true)), false));
    }

    #[test]
    fn only_the_pad_refuelling_the_wren_runs_its_deck_lights() {
        use crate::cabinets::thrust_flier::{
            flight::Flight, test_cavern, tuning::ThrustFlierTuning,
        };
        let t = ThrustFlierTuning::default();
        let cavern = test_cavern();
        let engine = crate::cabinets::thrust_flier::flight::Engine::base(&t);
        let p = cavern.pads[1];
        let mut f = Flight::landed(1, p.centre(), p.top, &t, engine);
        assert_eq!(refuelling_pad(&f, engine.tank), None, "a full tank");
        f.fuel = engine.tank / 2.0;
        assert_eq!(refuelling_pad(&f, engine.tank), Some(1));
        let frames: Vec<usize> = (0..4)
            .map(|i| deck_frame(1, Some(1), i as f32 * CHASE_SECONDS + 0.01))
            .collect();
        assert_eq!(frames, [1, 2, 1, 2]);
        assert_eq!(deck_frame(0, Some(1), 0.15), DECK_REST);
        f.state = crate::cabinets::thrust_flier::flight::State::Flying;
        assert_eq!(refuelling_pad(&f, engine.tank), None);
    }

    #[test]
    fn both_stages_name_far_rock_that_exists() {
        for (stage, name) in [(0, "c2_cave_far_a"), (1, "c2_cave_far_b")] {
            let cavern = stage_cavern(stage);
            assert_eq!(cavern.far.as_deref(), Some(name));
            assert!(sprite_text(name).is_some(), "{name}");
        }
    }

    #[test]
    fn the_far_rock_moves_at_half_the_cavern_speed() {
        for stage in [0, 1] {
            let far = FarRock::new(&stage_cavern(stage));
            let on_screen = |camera: f32| root_y(camera) + far.offset(root_y(camera));
            for camera in cameras(far) {
                let ahead = (camera + 40.0).min(far.hi);
                let moved = on_screen(ahead) - on_screen(camera);
                let want = FAR_PARALLAX * (root_y(ahead) - root_y(camera));
                assert!((moved - want).abs() <= 1.0, "{moved} vs {want}");
            }
        }
    }

    #[test]
    fn the_far_rock_fills_the_play_area_and_stays_inside_the_cavern() {
        for stage in [0, 1] {
            let cavern = stage_cavern(stage);
            let far = FarRock::new(&cavern);
            let (bottom, top) = far.span();
            for camera in cameras(far) {
                let o = far.offset(root_y(camera));
                // Cavern-space span of the layer at this camera.
                let (low, high) = (bottom + o, top + o);
                assert!(low <= camera - PLAY_HALF_H + 1.0, "{stage} at {camera}");
                assert!(high >= camera + PLAY_HALF_H - 1.0, "{stage} at {camera}");
                assert!(low >= -1.0 && high <= cavern.height() + 1.0);
            }
        }
    }

    /// The deep rock (#172) shows only through the far rock's gaps, and is
    /// faint: mostly the void, so the far rock stands in front of it.
    #[test]
    fn the_deep_rock_fills_only_the_far_rocks_gaps_and_is_faint() {
        assert!(crate::sprites::is_background(DEEP_SPRITE));
        let deep = sprite_pixels(DEEP_SPRITE, CABINET).expect("c2_cave_deep exists");
        let lit = deep.rgba.chunks(4).filter(|p| p[3] > 0).count();
        let all = deep.rgba.len() / 4;
        assert!(lit > 0 && lit * 5 < all, "{lit} of {all}");
        for name in ["c2_cave_far_a", "c2_cave_far_b"] {
            let far = sprite_pixels(name, CABINET).unwrap();
            let out = compose_backdrop(&far, &deep).expect("same size");
            let px = |v: &[u8], i: usize| v[i * 4..i * 4 + 4].to_vec();
            let mut through = 0;
            for i in 0..all {
                if far.rgba[i * 4 + 3] > 0 {
                    assert_eq!(px(&out, i), px(&far.rgba, i));
                } else {
                    assert_eq!(px(&out, i), px(&deep.rgba, i));
                    through += (deep.rgba[i * 4 + 3] > 0) as usize;
                }
            }
            assert!(through > 0, "no deep rock shows through {name}");
        }
    }

    #[test]
    fn past_the_play_range_the_far_rock_holds_still_against_the_rock() {
        let far = FarRock::new(&stage_cavern(1));
        let bottom = far.offset(root_y(far.lo));
        let top = far.offset(root_y(far.hi));
        // A Transition scrolling the cavern away, up or down.
        assert_eq!(far.offset(root_y(far.lo) + 500.0), bottom);
        assert_eq!(far.offset(root_y(far.hi) - 500.0), top);
    }
}
