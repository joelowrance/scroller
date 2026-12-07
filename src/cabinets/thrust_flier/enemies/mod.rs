//! The Static, Cabinet 2's enemies and hazards
//! (`docs/cabinets/2-thrust-flier.md`, "The Static"): Blooms, Pulse Blooms,
//! Drifters, Spitters and their bolts, and Veils, plus the moving rock
//! (Crushers and Shale) and gusting vents in `rock.rs`. Their rules are in
//! `brain.rs`; this file spawns them from the Stage file, runs them and
//! draws them.
//!
//! Stage files place them by tile position, like everything else:
//!
//! ```ron
//! (kind: "bloom", at: (6.5, 40.5)),
//! (kind: "pulse_bloom", at: (6.5, 44.5), params: {"phase": 2.5}),
//! (kind: "drifter", at: (20.5, 60.5)),
//! (kind: "spitter", at: (4.9, 80.5), params: {"facing": "right"}),
//! (kind: "veil", at: (5.5, 100.5), params: {"dir": "right"}),
//! ```
//!
//! - A Pulse Bloom's `phase` (seconds) puts a pair out of step.
//! - A Spitter is drawn facing up; `facing` turns it out of its wall.
//! - A Veil's `at` is its core; the sheet runs from the core along `dir`
//!   to the next rock.
//!
//! **Where they live.** Each one's position is kept in cavern space
//! ([`CavernPos`]) and copied to its screen `Transform` every frame after
//! the camera moves, so they never drift from the rock. Bolts are kit
//! projectiles in screen space with [`InCavern`], like the Wren's shots.
//!
//! **After a lost life** the kit clears enemies and shots, and the Cabinet
//! asks for the Stage's spawns again, so everything here comes back as it
//! was placed (shot Veils included). The Veil's sheet is a
//! [`Layer::Hazard`], which the kit leaves, so this module clears it.

use bevy::prelude::*;
use serde::Deserialize;

use super::cavern::{Cavern, CavernCamera, PLAY_HALF_H, TILE};
use super::wren::{Pilot, Wren};
use super::{CABINET, InCavern, palette};
use crate::audio::{PlaySfx, Sfx};
use crate::flow::Screen;
use crate::kit::{
    EnemyDestroyed, Flash, Health, Hitbox, KitSet, Layer, ScoreValue, SpawnRequested,
    StageRestarted, projectile,
};
use crate::run::Session;
use crate::sprites::{SpriteAnimation, Sprites};
use crate::tuning::Tuning;

pub mod brain;
pub mod rock;

#[cfg(test)]
mod tests;

use brain::{Pulse, SpitterEvent, SpitterState};

/// The Stage file kinds this module spawns.
pub const KINDS: [&str; 7] = [
    "bloom",
    "pulse_bloom",
    "drifter",
    "spitter",
    "veil",
    "crusher",
    "shale",
];

/// A Bloom's side, px, before it swells.
const BLOOM_SIZE: f32 = 12.0;
const DRIFTER_SIZE: f32 = 8.0;
const SPITTER_SIZE: Vec2 = Vec2::new(14.0, 10.0);
const CORE_SIZE: f32 = 8.0;
/// The sheet's hitbox across its length, px: thinner than the tile, so a
/// near miss of the arc is a miss.
const SHEET_THICKNESS: f32 = 4.0;
const BOLT_SIZE: f32 = 3.0;
/// Seconds a bolt flies before it fizzles, if no rock stops it first.
const BOLT_LIFE: f32 = 6.0;
/// Seconds the Spitter shows its open mouth after a spit.
const SPIT_SHOW_SECONDS: f32 = 0.2;
/// Seconds per frame of the Static's crackle.
const CRACKLE_SECONDS: f32 = 0.12;
/// The crackle loop of Blooms (both sizes), the Veil's sheet and its core.
pub(super) const CRACKLE_FRAMES: [usize; 4] = [0, 1, 2, 3];
/// Seconds per frame of a Spitter's breathing and of its glow's pulse.
const SPITTER_BREATH_SECONDS: f32 = 0.5;
const SPITTER_PULSE_SECONDS: f32 = 0.1;

/// A Drifter's frames: asleep, or its eye open once it has seen the Wren.
pub fn drifter_frames(awake: bool) -> [usize; 2] {
    if awake { [2, 3] } else { [0, 1] }
}

/// A Spitter's `c2_spitter` frame `now` seconds into play: spitting, its
/// glow pulsing (the warning), or breathing while idle.
pub fn spitter_frame(spitting: bool, glowing: bool, now: f32) -> usize {
    if spitting {
        4
    } else if glowing {
        2 + (now / SPITTER_PULSE_SECONDS) as usize % 2
    } else {
        (now / SPITTER_BREATH_SECONDS) as usize % 2
    }
}

/// The warning flicker's rate, blinks per second.
const FLICKER_HZ: f32 = 12.0;
/// Things this far beyond the play area's edge still count as on screen
/// (for sounds and for a Spitter's aim).
const ON_SCREEN_MARGIN: f32 = 8.0;
/// Draw order: above rock and streaks, under the Wren.
const Z: f32 = 4.0;

/// Which of the Static this is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Bloom,
    PulseBloom,
    Drifter,
    Spitter,
    VeilCore,
    VeilSheet,
    /// A Crusher's clock; its tiles are `CrusherPiece`s.
    Crusher,
    CrusherPiece,
    Shale,
}

/// One of the Static, or a piece of one. The kind is for the tests and for
/// inspecting a running game; the systems query the parts they need.
#[derive(Component, Clone, Copy, Debug)]
pub struct Static(#[allow(dead_code)] pub Kind);

/// Where it is in cavern space; its screen position follows.
#[derive(Component, Clone, Copy, Debug)]
pub struct CavernPos(pub Vec2);

/// A Pulse Bloom's clock, seconds into its cycle.
#[derive(Component, Clone, Copy, Debug)]
pub struct PulseClock {
    pub clock: f32,
    pub big: bool,
}

#[derive(Component, Clone, Copy, Debug, Default)]
pub struct Drifter {
    pub awake: bool,
}

#[derive(Component, Clone, Copy, Debug)]
pub struct Spitter {
    pub state: SpitterState,
    /// Out of its wall, in cavern space.
    pub facing: Vec2,
    /// Seconds left showing the open mouth.
    showing_spit: f32,
}

/// A tile of a Veil's sheet; it drops when its core is shot.
#[derive(Component, Clone, Copy, Debug)]
pub struct VeilSheet {
    pub core: Entity,
}

/// A Spitter's bolt.
#[derive(Component)]
pub struct Bolt;

/// What a Stage file's `params` may say about one of the Static. The
/// directions are plain strings, empty when not given: a RON value doesn't
/// read into an `Option<String>`. An unknown key is an error, so a
/// misspelt param in a Stage file fails its test instead of being ignored.
#[derive(Deserialize, Default)]
#[serde(default, deny_unknown_fields)]
pub(super) struct Params {
    pub phase: f32,
    pub facing: String,
    pub dir: String,
    /// A Crusher's size across its passage, tiles.
    pub depth: u32,
}

/// Whether a cavern-space point is in view under this camera.
fn on_screen(camera: CavernCamera, p: Vec2) -> bool {
    (p.y - camera.0).abs() <= PLAY_HALF_H + ON_SCREEN_MARGIN
}

/// Spawns the Static a Stage file asks for. Runs before the camera moves,
/// so the request's screen position converts back with the same camera.
#[allow(clippy::too_many_arguments)]
fn spawn_static(
    mut commands: Commands,
    mut requests: MessageReader<SpawnRequested>,
    tuning: Res<Tuning>,
    sprites: Res<Sprites>,
    cavern: Res<Cavern>,
    camera: Res<CavernCamera>,
) {
    let t = &tuning.thrust_flier.enemies;
    for req in requests.read() {
        if !KINDS.contains(&req.kind.as_str()) {
            continue;
        }
        let params: Params = req.params().unwrap_or_else(|e| {
            warn!("{} params: {e}", req.kind);
            Params::default()
        });
        let at = camera.to_cavern(req.pos);
        let base = (
            CavernPos(at),
            Transform::from_translation(req.pos.extend(Z)),
            Visibility::default(),
            DespawnOnExit(Screen::Playing),
        );
        match req.kind.as_str() {
            "bloom" | "pulse_bloom" => {
                let pulse = req.kind == "pulse_bloom";
                let mut e = commands.spawn((
                    base,
                    Static(if pulse { Kind::PulseBloom } else { Kind::Bloom }),
                    sprites.sprite("c2_bloom", CABINET),
                    SpriteAnimation::looping(CRACKLE_FRAMES, CRACKLE_SECONDS),
                    Layer::Enemy,
                    Hitbox::new(BLOOM_SIZE, BLOOM_SIZE),
                    Health(t.bloom.hp),
                    ScoreValue(t.bloom.score),
                ));
                if pulse {
                    e.insert(PulseClock {
                        clock: params.phase,
                        big: false,
                    });
                }
            }
            "drifter" => {
                commands.spawn((
                    base,
                    Static(Kind::Drifter),
                    Drifter::default(),
                    sprites.sprite("c2_drifter", CABINET),
                    SpriteAnimation::looping(drifter_frames(false), CRACKLE_SECONDS * 2.0),
                    Layer::Enemy,
                    Hitbox::new(DRIFTER_SIZE, DRIFTER_SIZE),
                    Health(t.drifter.hp),
                    ScoreValue(t.drifter.score),
                ));
            }
            "spitter" => {
                let facing = brain::named_dir(&params.facing).unwrap_or(Vec2::Y);
                let size = if facing.x == 0.0 {
                    SPITTER_SIZE
                } else {
                    SPITTER_SIZE.yx()
                };
                let mut transform = base.1;
                transform.rotation = Quat::from_rotation_arc_2d(Vec2::Y, facing);
                commands.spawn((
                    (base.0, transform, base.2, base.3),
                    Static(Kind::Spitter),
                    Spitter {
                        state: SpitterState::Idle { wait: 0.0 },
                        facing,
                        showing_spit: 0.0,
                    },
                    sprites.frame("c2_spitter", CABINET, 0),
                    Layer::Enemy,
                    Hitbox::new(size.x, size.y),
                    Health(t.spitter.hp),
                    ScoreValue(t.spitter.score),
                ));
            }
            "veil" => spawn_veil(&mut commands, &sprites, &cavern, *camera, at, &params, t),
            "crusher" => rock::spawn_crusher(&mut commands, &sprites, &cavern, at, &params),
            "shale" => rock::spawn_shale(&mut commands, &sprites, at),
            _ => {}
        }
    }
}

fn spawn_veil(
    commands: &mut Commands,
    sprites: &Sprites,
    cavern: &Cavern,
    camera: CavernCamera,
    at: Vec2,
    params: &Params,
    t: &super::tuning::EnemyTypes,
) {
    let dir = brain::named_dir(&params.dir).unwrap_or(Vec2::X);
    let core = commands
        .spawn((
            CavernPos(at),
            Transform::from_translation(camera.to_screen(at).extend(Z + 0.1)),
            Visibility::default(),
            DespawnOnExit(Screen::Playing),
            Static(Kind::VeilCore),
            sprites.sprite("c2_veil_core", CABINET),
            SpriteAnimation::looping(CRACKLE_FRAMES, CRACKLE_SECONDS * 2.0),
            Layer::Enemy,
            Hitbox::new(CORE_SIZE, CORE_SIZE),
            Health(t.veil.core_hp),
            ScoreValue(t.veil.score),
        ))
        .id();
    // Tile steps: rows count down the screen, so cavern "up" is row − 1.
    let step = (dir.x as i32, -dir.y as i32);
    let across = dir.x == 0.0;
    let hitbox = if across {
        Hitbox::new(SHEET_THICKNESS, TILE)
    } else {
        Hitbox::new(TILE, SHEET_THICKNESS)
    };
    let rotation = if across {
        Quat::from_rotation_z(std::f32::consts::FRAC_PI_2)
    } else {
        Quat::IDENTITY
    };
    for (c, r) in brain::veil_span(cavern, cavern.tile_of(at), step) {
        let p = cavern.corner(c as f32 + 0.5, r as f32 + 0.5);
        commands.spawn((
            CavernPos(p),
            Transform::from_translation(camera.to_screen(p).extend(Z)).with_rotation(rotation),
            Visibility::default(),
            DespawnOnExit(Screen::Playing),
            Static(Kind::VeilSheet),
            VeilSheet { core },
            sprites.sprite("c2_veil", CABINET),
            SpriteAnimation::looping(CRACKLE_FRAMES, CRACKLE_SECONDS),
            Layer::Hazard,
            hitbox,
        ));
    }
}

/// Runs the Pulse Blooms, Drifters and Spitters one frame.
#[allow(clippy::too_many_arguments, clippy::type_complexity)]
fn think(
    mut commands: Commands,
    time: Res<Time>,
    tuning: Res<Tuning>,
    session: Res<Session>,
    sprites: Res<Sprites>,
    cavern: Res<Cavern>,
    camera: Res<CavernCamera>,
    wren: Single<&Pilot, With<Wren>>,
    mut blooms: Query<(
        &CavernPos,
        &mut PulseClock,
        &mut Sprite,
        &mut Hitbox,
        &mut Visibility,
    )>,
    mut drifters: Query<(&mut CavernPos, &mut Drifter, &mut SpriteAnimation), Without<PulseClock>>,
    mut spitters: Query<
        (&CavernPos, &mut Spitter, &mut Sprite),
        (Without<PulseClock>, Without<Drifter>),
    >,
    mut sfx: MessageWriter<PlaySfx>,
) {
    let t = &tuning.thrust_flier.enemies;
    let dt = time.delta_secs();
    let wren_at = wren.flight.pos;
    let cam = *camera;

    for (pos, mut clock, mut sprite, mut hitbox, mut vis) in &mut blooms {
        let before: Pulse = brain::pulse(clock.clock, &t.bloom);
        clock.clock += dt;
        let now = brain::pulse(clock.clock, &t.bloom);
        if now.flicker && !before.flicker && on_screen(cam, pos.0) {
            sfx.write(PlaySfx(Sfx::BloomCrackle));
        }
        if now.big != clock.big {
            clock.big = now.big;
            let name = if now.big { "c2_bloom_big" } else { "c2_bloom" };
            let frame = sprite.texture_atlas.as_ref().map_or(0, |a| a.index);
            *sprite = sprites.frame(name, CABINET, frame);
            let side = brain::bloom_size(now.big, BLOOM_SIZE, &t.bloom);
            *hitbox = Hitbox::new(side, side);
        }
        let blink_off = now.flicker && (clock.clock * FLICKER_HZ).fract() < 0.5;
        vis.set_if_neq(if blink_off {
            Visibility::Hidden
        } else {
            Visibility::Inherited
        });
    }

    for (mut pos, mut drifter, mut animation) in &mut drifters {
        let (next, awake) =
            brain::drifter_step(pos.0, drifter.awake, wren_at, dt, &cavern, &t.drifter);
        pos.0 = next;
        drifter.awake = awake;
        let frames = drifter_frames(awake);
        if animation.frames != frames {
            animation.frames = frames.to_vec();
        }
    }

    let bolt_speed = brain::bolt_speed(session.stage, &t.spitter);
    for (pos, mut spitter, mut sprite) in &mut spitters {
        let muzzle = pos.0 + spitter.facing * (SPITTER_SIZE.y / 2.0 + 1.0);
        let sees = on_screen(cam, pos.0) && brain::line_of_sight(&cavern, muzzle, wren_at);
        let (state, event) = brain::spitter_step(spitter.state, sees, dt, &t.spitter);
        spitter.state = state;
        spitter.showing_spit = (spitter.showing_spit - dt).max(0.0);
        match event {
            SpitterEvent::Glowed => {
                sfx.write(PlaySfx(Sfx::SpitterGlow));
            }
            SpitterEvent::Spat => {
                spitter.showing_spit = SPIT_SHOW_SECONDS;
                let aim = (wren_at - muzzle).normalize_or(spitter.facing);
                commands
                    .spawn((
                        projectile(
                            Layer::EnemyShot,
                            cam.to_screen(muzzle),
                            aim * bolt_speed,
                            Vec2::splat(BOLT_SIZE),
                            palette::VOLT,
                            BOLT_LIFE,
                        ),
                        Bolt,
                        InCavern,
                    ))
                    .insert((
                        sprites.sprite("c2_bolt", CABINET),
                        SpriteAnimation::looping(CRACKLE_FRAMES, CRACKLE_SECONDS / 2.0),
                    ));
                sfx.write(PlaySfx(Sfx::SpitterSpit));
            }
            SpitterEvent::None => {}
        }
        let frame = spitter_frame(
            spitter.showing_spit > 0.0,
            matches!(spitter.state, SpitterState::Glow { .. }),
            time.elapsed_secs(),
        );
        if let Some(atlas) = &mut sprite.texture_atlas
            && atlas.index != frame
        {
            atlas.index = frame;
        }
    }
}

/// Puts each of the Static on screen under the camera.
fn place(camera: Res<CavernCamera>, mut placed: Query<(&CavernPos, &mut Transform)>) {
    for (pos, mut transform) in &mut placed {
        let at = camera.to_screen(pos.0);
        transform.translation.x = at.x;
        transform.translation.y = at.y;
    }
}

/// Bolts stop at rock.
fn stop_bolts_at_rock(
    mut commands: Commands,
    cavern: Res<Cavern>,
    camera: Res<CavernCamera>,
    bolts: Query<(Entity, &Transform), With<Bolt>>,
) {
    for (entity, transform) in &bolts {
        if cavern
            .tile_at(camera.to_cavern(transform.translation.truncate()))
            .solid()
        {
            commands.entity(entity).despawn();
        }
    }
}

/// A shot core drops its Veil's sheet; hits and kills make their sounds.
fn after_hits(
    mut commands: Commands,
    mut destroyed: MessageReader<EnemyDestroyed>,
    mut flashes: MessageReader<Flash>,
    sheets: Query<(Entity, &VeilSheet)>,
    mut sfx: MessageWriter<PlaySfx>,
) {
    // The kit flashes an enemy that was hit and survived.
    if flashes.read().count() > 0 {
        sfx.write(PlaySfx(Sfx::EnemyHit));
    }
    for d in destroyed.read() {
        let mut veil = false;
        for (entity, sheet) in &sheets {
            if sheet.core == d.entity {
                veil = true;
                commands.entity(entity).try_despawn();
            }
        }
        sfx.write(PlaySfx(if veil {
            Sfx::VeilBreak
        } else {
            Sfx::ExplosionSmall
        }));
    }
}

/// A lost life: the kit clears enemies and shots, but not hazards like a
/// Veil's sheet. Clear all of the Static so the Stage's spawns, asked for
/// again, bring them back once each.
fn clear_after_restart(
    mut commands: Commands,
    mut restarted: MessageReader<StageRestarted>,
    statics: Query<Entity, Or<(With<Static>, With<Bolt>, With<rock::Dust>)>>,
) {
    if restarted.read().count() == 0 {
        return;
    }
    for entity in &statics {
        commands.entity(entity).try_despawn();
    }
}

pub struct StaticPlugin;

impl Plugin for StaticPlugin {
    fn build(&self, app: &mut App) {
        // Sounds are messages even where the audio plugin isn't (tests).
        app.add_message::<PlaySfx>().add_systems(
            Update,
            (
                (spawn_static, rock::run_gusts)
                    .after(KitSet::Timeline)
                    .before(super::wren::fly),
                (
                    think,
                    rock::run_crushers,
                    rock::run_shale,
                    rock::run_dust,
                    place,
                )
                    .chain()
                    .after(super::wren::follow)
                    .after(super::wren::pad_dust)
                    .before(KitSet::Move),
                (stop_bolts_at_rock, rock::rock_stops_shots)
                    .after(KitSet::Move)
                    .before(KitSet::Collide),
                (after_hits, clear_after_restart)
                    .chain()
                    .after(KitSet::Resolve)
                    .before(KitSet::Effects),
            )
                .run_if(super::super::cabinet_is(CABINET))
                .run_if(crate::cabinets::driver::flier_on)
                .run_if(resource_exists::<Cavern>)
                .run_if(crate::kit::stage_live),
        );
    }
}
