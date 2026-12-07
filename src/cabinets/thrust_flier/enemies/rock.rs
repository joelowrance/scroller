//! The moving rock of Stage 2, and the air that gusts: Crushers, Shale and
//! gusting vents (`docs/cabinets/2-thrust-flier.md`, "The Static" and "Air
//! and vents"). Their rules are in `brain.rs`.
//!
//! Crushers and Shale are rock, not the Static's crackle: Clay, never shot
//! down. They are [`Layer::Hazard`]s, so touching one costs a life and the
//! kit's shots pass them by; [`rock_stops_shots`] stops the Wren's shots on
//! them as rock would.
//!
//! ```ron
//! (kind: "crusher", at: (8.5, 40.0), params: {"dir": "right", "depth": 2, "phase": 1.0}),
//! (kind: "shale", at: (20.5, 60.5)),
//! ```
//!
//! - A Crusher's `at` is the middle of its face while it rests, in the
//!   wall's last tile. It slams along `dir` until the next rock, `depth`
//!   tiles across (2 or 3), and `phase` (seconds) puts a pair out of step.
//! - Shale's `at` is the air tile under the ceiling it hangs from.
//!
//! Gusting vents are listed in the Stage file's `vents` (see `cavern.rs`);
//! [`run_gusts`] switches their tiles between blowing and still air.

use bevy::prelude::*;

use super::super::CABINET;
use super::super::cavern::{Cavern, CavernCamera, TILE};
use super::super::wren::{Pilot, Wren, WrenShot};
use super::brain::{self, CrusherLook, ShaleState};
use super::{CavernPos, Kind, Params, Static, Z, on_screen};
use crate::audio::{PlaySfx, Sfx};
use crate::flow::Screen;
use crate::kit::{Hitbox, Layer};
use crate::sprites::{SpriteAnimation, Sprites};
use crate::tuning::Tuning;

/// A piece of moving rock hurts inside this square, px: a hair inside its
/// tile, so a Wren that is clear of the wall is clear of a resting Crusher.
const ROCK_HITBOX: f32 = 7.0;
const SHALE_HITBOX: f32 = 6.0;
/// Shale stops falling when this close to rock.
const SHALE_RADIUS: f32 = 3.5;
/// The shaking Shale jitters this far, px.
const SHAKE_PX: f32 = 1.0;
/// Seconds between dust puffs while a Crusher sheds dust.
const DUST_EVERY: f32 = 0.15;
/// Seconds a dust puff lasts (its three frames).
const DUST_SECONDS: f32 = 0.36;
/// How fast dust drifts, px/s.
const DUST_DRIFT: f32 = 10.0;
/// A Crusher's depth when the Stage file gives none, tiles.
const CRUSHER_DEPTH: u32 = 2;

/// A Crusher: the clock and the shape. Its pieces are [`CrusherPiece`]s.
#[derive(Component, Clone, Copy, Debug)]
pub struct Crusher {
    pub clock: f32,
    /// The way it slams, in cavern space.
    pub dir: Vec2,
    /// How far it slams, px: to the far rock.
    pub reach: f32,
    pub depth: u32,
    pub look: CrusherLook,
    dust_wait: f32,
}

/// One tile of a Crusher: `back` tiles behind its face (0 is the face),
/// `across` px to the side of its middle.
#[derive(Component, Clone, Copy, Debug)]
pub struct CrusherPiece {
    pub crusher: Entity,
    pub home: Vec2,
    pub back: u32,
}

#[derive(Component, Clone, Copy, Debug)]
pub struct Shale {
    pub state: ShaleState,
    /// Where it hangs, for the shake.
    pub home: Vec2,
}

/// A puff of rock dust (Steel), drifting and thinning out.
#[derive(Component, Clone, Copy, Debug)]
pub struct Dust {
    life: f32,
    vel: Vec2,
}

/// How far a Crusher slams: the fewest air tiles ahead of any of its rows.
fn crusher_reach(cavern: &Cavern, at: Vec2, dir: Vec2, depth: u32) -> f32 {
    let step = (dir.x as i32, -dir.y as i32);
    let side = dir.perp();
    (0..depth)
        .map(|k| {
            let p = at + side * across(k, depth);
            brain::veil_span(cavern, cavern.tile_of(p), step).len()
        })
        .min()
        .unwrap_or(0) as f32
        * TILE
}

/// The side offset of row `k` of a Crusher `depth` tiles across, px.
fn across(k: u32, depth: u32) -> f32 {
    (k as f32 - (depth as f32 - 1.0) / 2.0) * TILE
}

pub(super) fn spawn_crusher(
    commands: &mut Commands,
    sprites: &Sprites,
    cavern: &Cavern,
    at: Vec2,
    params: &Params,
) {
    let dir = brain::named_dir(&params.dir).unwrap_or(Vec2::X);
    let depth = if params.depth == 0 {
        CRUSHER_DEPTH
    } else {
        params.depth
    };
    let reach = crusher_reach(cavern, at, dir, depth);
    let crusher = commands
        .spawn((
            CavernPos(at),
            Static(Kind::Crusher),
            Crusher {
                // A lost life respawns the Crusher, so its clock starts over
                // at its `phase`: on purpose, the player meets the same
                // timing at the Restart Point every time.
                clock: params.phase,
                dir,
                reach,
                depth,
                look: CrusherLook {
                    out: 0.0,
                    dust: false,
                },
                dust_wait: 0.0,
            },
            DespawnOnExit(Screen::Playing),
        ))
        .id();
    // The art faces right; turn it to slam its way.
    let rotation = Quat::from_rotation_arc_2d(Vec2::X, dir);
    let side = dir.perp();
    // Enough shaft behind the face to reach back to the wall when out.
    let backs = (reach / TILE).round() as u32;
    for k in 0..depth {
        let home = at + side * across(k, depth);
        for back in 0..=backs {
            let name = if back == 0 {
                "c2_crusher_head"
            } else {
                "c2_crusher_body"
            };
            commands.spawn((
                CavernPos(home),
                Transform::from_translation(home.extend(Z - 0.1)).with_rotation(rotation),
                if back == 0 {
                    Visibility::Inherited
                } else {
                    Visibility::Hidden
                },
                DespawnOnExit(Screen::Playing),
                Static(Kind::CrusherPiece),
                CrusherPiece {
                    crusher,
                    home,
                    back,
                },
                sprites.sprite(name, CABINET),
                Layer::Hazard,
                Hitbox::new(ROCK_HITBOX, ROCK_HITBOX),
            ));
        }
    }
}

pub(super) fn spawn_shale(commands: &mut Commands, sprites: &Sprites, at: Vec2) {
    commands.spawn((
        CavernPos(at),
        Transform::from_translation(at.extend(Z - 0.1)),
        Visibility::default(),
        DespawnOnExit(Screen::Playing),
        Static(Kind::Shale),
        Shale {
            state: ShaleState::Hanging,
            home: at,
        },
        sprites.frame("c2_shale", CABINET, 0),
        Layer::Hazard,
        Hitbox::new(SHALE_HITBOX, SHALE_HITBOX),
    ));
}

/// A puff of dust at `at` (cavern space), drifting at `vel`. The Wren's
/// rocket wash on a Pad raises it too.
pub(in crate::cabinets::thrust_flier) fn dust(
    commands: &mut Commands,
    sprites: &Sprites,
    at: Vec2,
    vel: Vec2,
) {
    commands.spawn((
        CavernPos(at),
        Transform::from_translation(at.extend(Z + 0.2)),
        Visibility::default(),
        DespawnOnExit(Screen::Playing),
        Dust {
            life: DUST_SECONDS,
            vel,
        },
        sprites.sprite("c2_dust", CABINET),
        SpriteAnimation::once([0, 1, 2], DUST_SECONDS / 3.0),
    ));
}

/// A Crusher head's `c2_crusher_head` frame (#172): strained while it sheds
/// dust before it moves, at rest otherwise.
pub fn head_frame(look: CrusherLook) -> usize {
    look.dust as usize
}

/// A small spread of directions for dust, picked by a counter so runs are
/// the same every time.
fn spread(n: u32) -> f32 {
    ((n * 7) % 5) as f32 / 4.0 - 0.5
}

/// Runs the Crushers: their cycle, their dust, and their pieces' places.
#[allow(clippy::too_many_arguments)]
pub(super) fn run_crushers(
    mut commands: Commands,
    time: Res<Time>,
    tuning: Res<Tuning>,
    sprites: Res<Sprites>,
    camera: Res<CavernCamera>,
    mut crushers: Query<(&CavernPos, &mut Crusher)>,
    mut pieces: Query<
        (&CrusherPiece, &mut CavernPos, &mut Visibility, &mut Sprite),
        Without<Crusher>,
    >,
    mut sfx: MessageWriter<PlaySfx>,
    mut puffs: Local<u32>,
) {
    let t = &tuning.thrust_flier.enemies.crusher;
    let dt = time.delta_secs();
    for (pos, mut c) in &mut crushers {
        c.clock += dt;
        let before = c.look;
        let now = brain::crusher(c.clock, t);
        c.look = now;
        let seen = on_screen(*camera, pos.0 + c.dir * c.reach / 2.0);
        if now.dust && !before.dust && seen {
            sfx.write(PlaySfx(Sfx::CrusherDust));
        }
        if now.out >= 1.0 && before.out < 1.0 && seen {
            sfx.write(PlaySfx(Sfx::CrusherSlam));
        }
        c.dust_wait -= dt;
        if now.dust && c.dust_wait <= 0.0 {
            c.dust_wait = DUST_EVERY;
            // Dust trickles from the face's edge into the passage.
            let face = pos.0 + c.dir * (now.out * c.reach + TILE / 2.0);
            *puffs += 1;
            let side = c.dir.perp() * spread(*puffs) * c.depth as f32 * TILE;
            dust(
                &mut commands,
                &sprites,
                face + side,
                Vec2::new(spread(*puffs + 1), -1.0) * DUST_DRIFT,
            );
        }
    }
    for (piece, mut pos, mut vis, mut sprite) in &mut pieces {
        let Ok((_, c)) = crushers.get(piece.crusher) else {
            continue;
        };
        if piece.back == 0 {
            let frame = head_frame(c.look);
            if let Some(atlas) = &mut sprite.texture_atlas
                && atlas.index != frame
            {
                atlas.index = frame;
            }
        }
        let along = c.look.out * c.reach - piece.back as f32 * TILE;
        // A shaft tile still in the wall stays hidden there.
        let out = piece.back == 0 || along >= 0.0;
        pos.0 = piece.home + c.dir * along.max(0.0);
        vis.set_if_neq(if out {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        });
    }
}

/// Runs the Shale: shaking when the Wren passes below, falling, and
/// breaking into dust on the rock beneath.
#[allow(clippy::too_many_arguments)]
pub(super) fn run_shale(
    mut commands: Commands,
    time: Res<Time>,
    tuning: Res<Tuning>,
    sprites: Res<Sprites>,
    cavern: Res<Cavern>,
    camera: Res<CavernCamera>,
    wren: Single<&Pilot, With<Wren>>,
    mut shale: Query<(Entity, &mut CavernPos, &mut Shale, &mut Sprite)>,
    mut sfx: MessageWriter<PlaySfx>,
) {
    let t = &tuning.thrust_flier;
    let dt = time.delta_secs();
    let wren_at = wren.flight.pos;
    for (entity, mut pos, mut s, mut sprite) in &mut shale {
        let under = matches!(s.state, ShaleState::Hanging)
            && brain::under_shale(&cavern, pos.0, wren_at, &t.enemies.shale);
        let at = match s.state {
            ShaleState::Falling { .. } => pos.0,
            _ => s.home,
        };
        let (state, next) =
            brain::shale_step(s.state, at, under, t.wren.gravity, dt, &t.enemies.shale);
        let seen = on_screen(*camera, pos.0);
        if matches!(state, ShaleState::Shaking { .. })
            && matches!(s.state, ShaleState::Hanging)
            && seen
        {
            sfx.write(PlaySfx(Sfx::ShaleRumble));
        }
        s.state = state;
        pos.0 = next;
        let frame = match state {
            ShaleState::Shaking { left } => {
                // Rattles side to side, a pixel each way.
                let side = if (left * 30.0).fract() < 0.5 {
                    1.0
                } else {
                    -1.0
                };
                pos.0 = s.home + Vec2::X * side * SHAKE_PX;
                1
            }
            _ => 0,
        };
        if let Some(atlas) = &mut sprite.texture_atlas
            && atlas.index != frame
        {
            atlas.index = frame;
        }
        if matches!(state, ShaleState::Falling { .. })
            && cavern.touch(pos.0, SHALE_RADIUS).is_some()
        {
            for n in 0..3u32 {
                let x = (n as f32 - 1.0) * 3.0;
                dust(
                    &mut commands,
                    &sprites,
                    pos.0 + Vec2::new(x, 0.0),
                    Vec2::new(x, 2.0) * DUST_DRIFT / 3.0,
                );
            }
            if seen {
                sfx.write(PlaySfx(Sfx::CrusherSlam));
            }
            commands.entity(entity).despawn();
        }
    }
}

/// Dust drifts and is gone when its frames are.
pub(super) fn run_dust(
    mut commands: Commands,
    time: Res<Time>,
    mut dust: Query<(Entity, &mut CavernPos, &mut Dust)>,
) {
    let dt = time.delta_secs();
    for (entity, mut pos, mut d) in &mut dust {
        d.life -= dt;
        pos.0 += d.vel * dt;
        if d.life <= 0.0 {
            commands.entity(entity).despawn();
        }
    }
}

/// The Wren's shots stop on Crushers and Shale, as they do on rock.
pub(super) fn rock_stops_shots(
    mut commands: Commands,
    camera: Res<CavernCamera>,
    shots: Query<(Entity, &Transform), With<WrenShot>>,
    rock: Query<(&CavernPos, &Hitbox, &Visibility), Or<(With<CrusherPiece>, With<Shale>)>>,
) {
    for (shot, transform) in &shots {
        let p = camera.to_cavern(transform.translation.truncate());
        let hit = rock.iter().any(|(pos, hitbox, vis)| {
            *vis != Visibility::Hidden && ((p - pos.0).abs() * 2.0).cmple(hitbox.size).all()
        });
        if hit {
            commands.entity(shot).despawn();
        }
    }
}

/// Switches the gusting vents on and off on their clocks.
pub(super) fn run_gusts(time: Res<Time>, tuning: Res<Tuning>, mut cavern: ResMut<Cavern>) {
    if cavern.gusts.is_empty() {
        return;
    }
    let air = &tuning.thrust_flier.air;
    let dt = time.delta_secs();
    for i in 0..cavern.gusts.len() {
        let g = &mut cavern.gusts[i];
        g.clock += dt;
        let or = |s: f32, default: f32| if s > 0.0 { s } else { default };
        let look = brain::gust(
            g.clock,
            or(g.on, air.gust_on_seconds),
            or(g.off, air.gust_off_seconds),
            air.gust_warn_seconds,
        );
        g.sputter = look.sputter;
        cavern.set_gust(i, look.on);
    }
}
