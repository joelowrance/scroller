//! Drawing the cavern and the fuel gauge.
//!
//! The cavern is drawn under one root, [`CavernView`], placed so that its
//! children's local positions are cavern space; moving the root moves the
//! whole cavern with the camera. Rock uses the `c2_rock` tiles when the
//! sprite exists (one frame per air-neighbour mask: N=1 E=2 S=4 W=8) and
//! plain Clay blocks otherwise; Pads likewise use `c2_pad` / `c2_pad_exit`
//! when they exist. The Stage's far rock (its `far` sprite) sits behind
//! the open air under the same root, scrolling at half the camera's speed
//! ([`FarRock`]).

use bevy::prelude::*;

use super::cavern::{
    COLS, Cavern, CavernCamera, PAD_TILES, PLAY_CENTER_Y, PLAY_HALF_H, TILE, Tile,
};
use super::palette::{CLAY, DUSK, EMBER, FOAM, ORCHID, STEEL};
use super::wren::{Pilot, Wren, WrenEngine};
use super::{CABINET, tuning::ThrustFlierTuning};
use crate::display::{HALF_H, HALF_W};
use crate::flow::Screen;
use crate::sprites::{SpriteAnimation, Sprites};
use std::f32::consts::FRAC_PI_2;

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

/// A wind streak drifting through its vent tile.
#[derive(Component)]
pub struct Streak {
    home: Vec2,
    dir: Vec2,
    phase: f32,
    /// The gusting vent it is in, if its vent gusts.
    gust: Option<usize>,
}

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

pub(super) fn spawn_cavern(commands: &mut Commands, sprites: &Sprites, cavern: &Cavern) {
    let root = spawn_cavern_scene(commands, sprites, cavern, Screen::Playing);
    commands.entity(root).insert(CavernView);
}

/// Draws a cavern under a new root, with no camera: the root's position is
/// the screen position of cavern space's origin (see [`scene_y`]). The
/// Cabinet Transitions draw Stage caverns with it too, so they match play.
/// Everything is despawned on leaving `screen`.
pub fn spawn_cavern_scene(
    commands: &mut Commands,
    sprites: &Sprites,
    cavern: &Cavern,
    screen: Screen,
) -> Entity {
    let rock_tiles = sprites.frame_count("c2_rock") >= 16;
    let mut children: Vec<(Sprite, Transform)> = Vec::new();
    let air = |c: i32, r: i32| !cavern.tile(c, r).solid();
    for r in 0..cavern.rows() as i32 {
        let mut run_start: Option<i32> = None;
        let flush = |start: i32, end: i32, children: &mut Vec<(Sprite, Transform)>| {
            let corner = cavern.corner(start as f32, r as f32);
            let w = (end - start) as f32 * TILE;
            children.push((
                Sprite::from_color(CLAY, Vec2::new(w, TILE)),
                Transform::from_xyz(corner.x + w / 2.0, corner.y - TILE / 2.0, 1.0),
            ));
        };
        for c in 0..=COLS as i32 {
            let rock = c < COLS as i32 && cavern.tile(c, r) == Tile::Rock;
            let mask = if rock {
                (air(c, r - 1) as usize)
                    | (air(c + 1, r) as usize) << 1
                    | (air(c, r + 1) as usize) << 2
                    | (air(c - 1, r) as usize) << 3
            } else {
                0
            };
            // Edge tiles get their own sprite; inner rock joins a run.
            let inner = rock && (mask == 0 || !rock_tiles);
            if inner {
                run_start.get_or_insert(c);
                continue;
            }
            if let Some(start) = run_start.take() {
                flush(start, c, &mut children);
            }
            if rock {
                let corner = cavern.corner(c as f32, r as f32);
                children.push((
                    sprites.frame("c2_rock", CABINET, mask),
                    Transform::from_xyz(corner.x + TILE / 2.0, corner.y - TILE / 2.0, 1.0),
                ));
            }
        }
    }
    let root = commands
        .spawn((
            Transform::default(),
            Visibility::default(),
            DespawnOnExit(screen),
        ))
        .id();
    for child in children {
        commands.spawn((child, ChildOf(root)));
    }
    spawn_far_rock(commands, sprites, cavern, root);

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

    // Every other vent tile carries a streak.
    for r in 0..cavern.rows() as i32 {
        for c in 0..COLS as i32 {
            let (Tile::Wind(wind) | Tile::Calm(wind)) = cavern.tile(c, r) else {
                continue;
            };
            if (c + r) % 2 != 0 {
                continue;
            }
            let dir = wind.dir();
            let corner = cavern.corner(c as f32, r as f32);
            // The streak is drawn upright; a crosswind turns it.
            let turn = if dir.x == 0.0 { 0.0 } else { FRAC_PI_2 };
            let home = corner + Vec2::new(TILE / 2.0, -TILE / 2.0);
            commands.spawn((
                Streak {
                    home,
                    dir,
                    phase: ((c * 7 + r * 3) % 8) as f32,
                    gust: cavern.gusts.iter().position(|g| g.tiles.contains(&(c, r))),
                },
                sprites.sprite("c2_wind", CABINET),
                SpriteAnimation::looping([0, 1], 0.2),
                // In place even where nothing drifts it (a Transition).
                Transform::from_translation(home.extend(0.5))
                    .with_rotation(Quat::from_rotation_z(turn)),
                ChildOf(root),
            ));
        }
    }
    root
}

/// Tiles the cavern's far rock over [`FarRock::span`], under `root`.
fn spawn_far_rock(commands: &mut Commands, sprites: &Sprites, cavern: &Cavern, root: Entity) {
    let Some(name) = cavern.far.as_deref() else {
        return;
    };
    if sprites.frame_count(name) == 0 {
        return;
    }
    let size = sprites.frame_size(name).as_vec2();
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
                sprites.sprite(name, CABINET),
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

/// Drifts the wind streaks (gone while a gusting vent rests, flickering
/// while it sputters), blinks the lamps of Pads not yet landed on, and runs
/// the deck lights of the Pad refuelling the Wren.
#[allow(clippy::type_complexity)]
pub(super) fn animate(
    time: Res<Time>,
    cavern: Res<Cavern>,
    engine: Res<WrenEngine>,
    pilot: Single<&Pilot, With<Wren>>,
    mut streaks: Query<(&Streak, &mut Transform, &mut Visibility), Without<PadLight>>,
    mut lights: Query<
        (&PadLight, &mut Sprite, &mut Visibility),
        (Without<Streak>, Without<PadDeck>),
    >,
    mut decks: Query<(&PadDeck, &mut Sprite), Without<PadLight>>,
) {
    let now = time.elapsed_secs();
    let flicker = (now * 10.0).fract() < 0.5;
    for (s, mut t, mut vis) in &mut streaks {
        let along = (now * STREAK_SPEED + s.phase) % TILE - TILE / 2.0;
        let at = s.home + s.dir * along;
        t.translation.x = at.x;
        t.translation.y = at.y;
        let shown = s.gust.and_then(|i| cavern.gusts.get(i)).is_none_or(|g| {
            // A sputter shows streaks flickering whichever way it switches.
            if g.sputter { flicker } else { g.blowing }
        });
        vis.set_if_neq(if shown {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        });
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
