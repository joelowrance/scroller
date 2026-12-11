//! Explosions, hit sparks, hit flashes, screen shake and the Hero's
//! invulnerability blink.
//!
//! Each effect is asked for with a message, so any system (kit or Cabinet)
//! can trigger one: [`Blast`], [`Spark`], [`Explode`], [`Flash`] and [`Shake`].
//!
//! A [`Blast`] is the full explosion: a six-frame fireball sized by
//! [`BlastSize`], smaller aftershocks around it, flung debris and drifting
//! smoke, all drawn from the shared `fx_*` sprites in the Cabinet's palette.
//! [`Explode`] is the lighter particle pop (a Ward breaking, a shot cancelled).
//!
//! A Cabinet can also dress up its Hero's gun: a [`MuzzleFlash`] at each gun
//! that fired, and a [`Trail`] on each shot, a short streak fading out behind
//! it. Both are looks only: neither touches a hitbox, speed or damage.
//!
//! Destroying a big enemy (one worth at least `big_explosion_score`) adds a
//! shake and a brief [`ImpactFreeze`], the hit-stop that sells the blast.

use bevy::prelude::*;

use super::combat::{EnemyDestroyed, Invulnerable};
use super::motion::{Lifetime, Velocity};
use crate::display::GameCamera;
use crate::flow::Screen;
use crate::run::Session;
use crate::sprites::palette::{self, PALETTES};
use crate::sprites::{SpriteAnimation, Sprites};
use crate::tuning::{KitTuning, ShotFxTuning, Tuning};

/// How big an explosion is, from what the enemy was worth.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BlastSize {
    Small,
    Medium,
    Large,
}

impl BlastSize {
    /// The size for an enemy worth `score`: large from `big_explosion_score`
    /// (the ones that shake the screen), medium from `blast.medium_score`.
    pub fn for_score(score: u64, k: &KitTuning) -> Self {
        if score >= k.big_explosion_score {
            Self::Large
        } else if score >= k.blast.medium_score {
            Self::Medium
        } else {
            Self::Small
        }
    }

    /// 0, 1, 2 for small, medium, large: the index into `BlastTuning`'s
    /// per-size arrays.
    pub fn index(self) -> usize {
        self as usize
    }

    /// The fireball's `fx_blast_*` sprite.
    pub fn sprite(self) -> &'static str {
        ["fx_blast_s", "fx_blast_m", "fx_blast_l"][self.index()]
    }
}

/// A full explosion at a point: fireball, aftershocks, debris and smoke.
#[derive(Message, Clone, Copy, Debug)]
pub struct Blast {
    pub at: Vec2,
    pub size: BlastSize,
}

/// A hit spark where a Hero shot struck something. A killing shot sends one
/// too; the [`Blast`] drawn over it hides it.
#[derive(Message, Clone, Copy, Debug)]
pub struct Spark {
    pub at: Vec2,
}

/// A muzzle flash on `on` (the Hero), at `offset` from its centre, pointing
/// along `direction`. It rides along with the Hero for its three frames.
#[derive(Message, Clone, Copy, Debug)]
pub struct MuzzleFlash {
    pub on: Entity,
    pub offset: Vec2,
    pub direction: Vec2,
}

impl MuzzleFlash {
    /// One flash per gun that fired: shots leaving from the same point (a
    /// spread from one barrel) share a flash, pointing the first one's way.
    pub fn for_volley(on: Entity, shots: impl IntoIterator<Item = (Vec2, Vec2)>) -> Vec<Self> {
        let mut flashes: Vec<Self> = Vec::new();
        for (offset, direction) in shots {
            if flashes.iter().all(|f| f.offset.distance(offset) > 0.5) {
                flashes.push(Self {
                    on,
                    offset,
                    direction,
                });
            }
        }
        flashes
    }
}

/// A Hero shot that draws a short trail behind it. The trail's segments are
/// children of the shot, shown as the shot gets clear of the gun.
#[derive(Component, Default)]
pub struct Trail {
    travelled: f32,
}

/// One segment of a [`Trail`], `behind` pixels back from the shot's tail.
#[derive(Component)]
pub(super) struct TrailSegment {
    behind: f32,
}

/// Draw order of the effects: smoke behind the fireball, debris and sparks
/// in front.
const SMOKE_Z: f32 = 29.0;
const BLAST_Z: f32 = 30.0;
const DEBRIS_Z: f32 = 31.0;
const SPARK_Z: f32 = 32.0;

/// Burst of particles at a point, tinted with the given colour.
#[derive(Message, Clone, Copy, Debug)]
pub struct Explode {
    pub at: Vec2,
    pub color: Color,
}

/// A puff of smoke at a point, drifting by `drift` pixels per second: a
/// damaged hull smoking, an engine's exhaust.
#[derive(Message, Clone, Copy, Debug)]
pub struct Smoke {
    pub at: Vec2,
    pub drift: Vec2,
}

/// Briefly tints an entity's sprite white.
#[derive(Message, Clone, Copy, Debug)]
pub struct Flash(pub Entity);

/// Adds screen shake; 1.0 is the strongest.
#[derive(Message, Clone, Copy, Debug)]
pub struct Shake(pub f32);

#[derive(Component)]
pub(super) struct HitFlash {
    left: f32,
    original: Color,
}

#[derive(Component)]
pub(super) struct Particle {
    total: f32,
}

/// Slows a particle down over time (debris losing speed).
#[derive(Component)]
pub(super) struct Drag(f32);

/// An aftershock waiting to go off.
#[derive(Component)]
pub(super) struct PendingBlast {
    left: f32,
    size: BlastSize,
}

/// Seconds left of a big explosion's hit-stop. While it runs the Stage is
/// frozen like the Hero's own hit-stop (see [`stage_live`](super::stage_live)).
#[derive(Resource, Default, Debug)]
pub struct ImpactFreeze(pub f32);

/// Starts the shake and hit-stop for each big enemy destroyed this frame.
/// Runs after the explosion is spawned, so the blast shows during the freeze.
pub(super) fn start_impact_freeze(
    tuning: Res<Tuning>,
    mut destroyed: MessageReader<EnemyDestroyed>,
    mut freeze: ResMut<ImpactFreeze>,
    mut shake: MessageWriter<Shake>,
) {
    let k = &tuning.kit;
    let big = destroyed
        .read()
        .filter(|d| d.score >= k.big_explosion_score)
        .count();
    if big > 0 {
        shake.write(Shake(k.shake_on_big_explosion));
        freeze.0 = freeze.0.max(k.big_explosion_hit_stop);
    }
}

/// Counts down the hit-stop. Runs while frozen.
pub(super) fn tick_impact_freeze(time: Res<Time>, mut freeze: ResMut<ImpactFreeze>) {
    if freeze.0 > 0.0 {
        freeze.0 = (freeze.0 - time.delta_secs()).max(0.0);
    }
}

/// Current screen-shake strength, 0 to 1, fading over time.
#[derive(Resource, Default)]
pub(super) struct Trauma(pub(super) f32);

/// Small deterministic random numbers for effects (xorshift).
#[derive(Resource)]
pub(super) struct EffectRng(u32);

impl Default for EffectRng {
    fn default() -> Self {
        Self(0x9E37_79B9)
    }
}

impl EffectRng {
    /// A number in 0..1.
    pub(super) fn next(&mut self) -> f32 {
        let mut x = self.0;
        x ^= x << 13;
        x ^= x >> 17;
        x ^= x << 5;
        self.0 = x;
        (x >> 8) as f32 / (1u32 << 24) as f32
    }
}

pub(super) fn spawn_explosions(
    mut commands: Commands,
    tuning: Res<Tuning>,
    mut rng: ResMut<EffectRng>,
    mut requests: MessageReader<Explode>,
) {
    let k = &tuning.kit;
    for Explode { at, color } in requests.read() {
        for i in 0..k.explosion_particles {
            let angle = rng.next() * std::f32::consts::TAU;
            let speed = k.explosion_speed * (0.4 + 0.6 * rng.next());
            let life = k.explosion_seconds * (0.6 + 0.4 * rng.next());
            let tint = if i % 3 == 0 { Color::WHITE } else { *color };
            commands.spawn((
                Sprite::from_color(tint, Vec2::splat(2.0)),
                Transform::from_translation(at.round().extend(30.0)),
                Velocity(Vec2::from_angle(angle) * speed),
                Lifetime(life),
                Particle { total: life },
                DespawnOnExit(Screen::Playing),
            ));
        }
    }
}

/// The Cabinet whose palette the effects use.
pub(super) fn cabinet(session: Option<&Session>) -> usize {
    session.map_or(0, |s| s.cabinet)
}

/// Spawns an animated `fx_*` sprite that plays once and then disappears.
fn spawn_fx(
    commands: &mut Commands,
    sprites: &Sprites,
    name: &str,
    cabinet: usize,
    at: Vec3,
    frame_seconds: f32,
) -> Entity {
    let frames = sprites.frame_count(name).max(1);
    commands
        .spawn((
            sprites.sprite(name, cabinet),
            Transform::from_translation(at),
            SpriteAnimation::once((0..frames).collect::<Vec<_>>(), frame_seconds),
            Lifetime(frames as f32 * frame_seconds),
            DespawnOnExit(Screen::Playing),
        ))
        .id()
}

/// The order the six fireball frames play in: the full fireball (frame 2)
/// holds for a second beat, and so does the last of the smoke. The Cabinet
/// Transitions play their scripted blasts with it too.
pub const FIREBALL_FRAMES: [usize; 8] = [0, 1, 2, 2, 3, 4, 5, 5];

/// The fireball alone, for a blast or an aftershock.
fn spawn_fireball(
    commands: &mut Commands,
    sprites: &Sprites,
    k: &KitTuning,
    cabinet: usize,
    at: Vec2,
    size: BlastSize,
) {
    let seconds = k.blast.frame_seconds;
    commands.spawn((
        sprites.sprite(size.sprite(), cabinet),
        Transform::from_translation(at.round().extend(BLAST_Z)),
        SpriteAnimation::once(FIREBALL_FRAMES, seconds),
        Lifetime(FIREBALL_FRAMES.len() as f32 * seconds),
        DespawnOnExit(Screen::Playing),
    ));
}

pub(super) fn spawn_blasts(
    mut commands: Commands,
    tuning: Res<Tuning>,
    sprites: Option<Res<Sprites>>,
    session: Option<Res<Session>>,
    mut rng: ResMut<EffectRng>,
    mut requests: MessageReader<Blast>,
    mut pops: MessageWriter<Explode>,
) {
    let k = &tuning.kit;
    let b = &k.blast;
    let cabinet = cabinet(session.as_deref());
    let colors = PALETTES[cabinet.min(PALETTES.len() - 1)];
    for &Blast { at, size } in requests.read() {
        // Without sprites (headless tests) fall back to the particle pop.
        let Some(sprites) = sprites.as_deref() else {
            pops.write(Explode {
                at,
                color: Color::WHITE,
            });
            continue;
        };
        spawn_fireball(&mut commands, sprites, k, cabinet, at, size);
        let i = size.index();
        for n in 0..b.aftershocks[i] {
            let offset = Vec2::from_angle(rng.next() * std::f32::consts::TAU)
                * b.aftershock_radius
                * (0.5 + 0.5 * rng.next());
            commands.spawn((
                Transform::from_translation((at + offset).extend(BLAST_Z)),
                PendingBlast {
                    left: b.aftershock_seconds * (n + 1) as f32,
                    size: BlastSize::Small,
                },
                DespawnOnExit(Screen::Playing),
            ));
        }
        // Debris: hot Warm and Bright bits plus a few Fill fragments of hull.
        let debris_colors = [
            colors.color(palette::WARM),
            colors.color(palette::BRIGHT),
            colors.color(palette::FILL),
            colors.color(palette::WARM),
        ];
        for n in 0..b.debris[i] {
            let angle = rng.next() * std::f32::consts::TAU;
            let speed = b.debris_speed * (0.35 + 0.65 * rng.next());
            let life = b.debris_seconds * (0.5 + 0.5 * rng.next());
            let chunk = if n % 3 == 0 { 2.0 } else { 1.0 };
            commands.spawn((
                Sprite::from_color(debris_colors[n as usize % 4], Vec2::splat(chunk)),
                Transform::from_translation(at.round().extend(DEBRIS_Z)),
                Velocity(Vec2::from_angle(angle) * speed),
                Drag(b.debris_drag),
                Lifetime(life),
                Particle { total: life },
                DespawnOnExit(Screen::Playing),
            ));
        }
        // Smoke puffs, drifting up and apart from where the fireball was.
        let spread = sprites.frame_size(size.sprite()).x as f32 * 0.3;
        for _ in 0..b.smoke[i] {
            let offset = Vec2::new(rng.next() * 2.0 - 1.0, rng.next() * 2.0 - 1.0) * spread;
            let puff = spawn_fx(
                &mut commands,
                sprites,
                "fx_smoke",
                cabinet,
                (at + offset).round().extend(SMOKE_Z),
                b.smoke_frame_seconds * (0.8 + 0.4 * rng.next()),
            );
            let drift = Vec2::new(offset.x * 0.4, b.smoke_speed * (0.5 + rng.next()));
            commands.entity(puff).insert(Velocity(drift));
        }
    }
}

pub(super) fn spawn_smoke(
    mut commands: Commands,
    tuning: Res<Tuning>,
    sprites: Option<Res<Sprites>>,
    session: Option<Res<Session>>,
    mut requests: MessageReader<Smoke>,
) {
    let Some(sprites) = sprites.as_deref() else {
        requests.clear();
        return;
    };
    let cabinet = cabinet(session.as_deref());
    let seconds = tuning.kit.blast.smoke_frame_seconds;
    for &Smoke { at, drift } in requests.read() {
        let at = at.round().extend(SMOKE_Z);
        let puff = spawn_fx(&mut commands, sprites, "fx_smoke", cabinet, at, seconds);
        commands.entity(puff).insert(Velocity(drift));
    }
}

/// Sets off aftershocks whose time has come.
pub(super) fn run_pending_blasts(
    mut commands: Commands,
    time: Res<Time>,
    tuning: Res<Tuning>,
    sprites: Option<Res<Sprites>>,
    session: Option<Res<Session>>,
    mut pending: Query<(Entity, &mut PendingBlast, &Transform)>,
) {
    let cabinet = cabinet(session.as_deref());
    for (entity, mut blast, transform) in &mut pending {
        blast.left -= time.delta_secs();
        if blast.left > 0.0 {
            continue;
        }
        commands.entity(entity).despawn();
        if let Some(sprites) = sprites.as_deref() {
            let at = transform.translation.truncate();
            spawn_fireball(&mut commands, sprites, &tuning.kit, cabinet, at, blast.size);
        }
    }
}

pub(super) fn spawn_sparks(
    mut commands: Commands,
    tuning: Res<Tuning>,
    sprites: Option<Res<Sprites>>,
    session: Option<Res<Session>>,
    mut requests: MessageReader<Spark>,
) {
    let Some(sprites) = sprites.as_deref() else {
        requests.clear();
        return;
    };
    let cabinet = cabinet(session.as_deref());
    for &Spark { at } in requests.read() {
        let at = at.round().extend(SPARK_Z);
        let seconds = tuning.kit.blast.spark_frame_seconds;
        spawn_fx(&mut commands, sprites, "fx_spark", cabinet, at, seconds);
    }
}

/// How far the muzzle flash sits above its Hero, so it covers the shot
/// leaving the gun.
const MUZZLE_Z: f32 = 4.0;
/// Pixels of the muzzle flash drawn back over the barrel.
const MUZZLE_OVERLAP: f32 = 2.0;

pub(super) fn spawn_muzzle_flashes(
    mut commands: Commands,
    tuning: Res<Tuning>,
    sprites: Option<Res<Sprites>>,
    session: Option<Res<Session>>,
    mut requests: MessageReader<MuzzleFlash>,
) {
    let Some(sprites) = sprites.as_deref() else {
        requests.clear();
        return;
    };
    let cabinet = cabinet(session.as_deref());
    let seconds = tuning.kit.shot_fx.muzzle_frame_seconds;
    let half = sprites.frame_size("fx_muzzle").x as f32 / 2.0;
    for flash in requests.read() {
        let direction = flash.direction.normalize_or(Vec2::X);
        // The sprite's left edge (the gun end) overlaps the barrel a little,
        // so the flash never floats clear of the gun.
        let at = (flash.offset + direction * (half - MUZZLE_OVERLAP))
            .round()
            .extend(MUZZLE_Z);
        let id = spawn_fx(&mut commands, sprites, "fx_muzzle", cabinet, at, seconds);
        commands
            .entity(id)
            .insert(
                Transform::from_translation(at)
                    .with_rotation(Quat::from_rotation_z(direction.to_angle())),
            )
            .remove::<DespawnOnExit<Screen>>();
        // The Hero may have gone this frame (a hit, the Stage ending).
        if let Ok(mut hero) = commands.get_entity(flash.on) {
            hero.add_child(id);
        } else {
            commands.entity(id).despawn();
        }
    }
}

/// Where one [`Trail`] segment sits and how it looks, in the shot's frame.
#[derive(Clone, Copy, Debug, PartialEq)]
struct SegmentLayout {
    /// Centre x, behind the shot (negative).
    x: f32,
    size: Vec2,
    alpha: f32,
    /// How far the shot must travel before the segment shows: far enough
    /// that its far end is clear of where the shot started.
    shows_after: f32,
}

/// Lays out a shot's trail: `trail_segments` pieces end to end behind the
/// shot's tail, the nearest as thick as the shot and at `trail_alpha`, the
/// rest thinner and fading toward zero.
fn trail_layout(shot: Vec2, f: &ShotFxTuning) -> Vec<SegmentLayout> {
    let n = f.trail_segments.max(1) as f32;
    let len = f.trail_segment_length;
    (0..f.trail_segments)
        .map(|i| {
            let behind = len * (i as f32 + 0.5);
            let thick = if i == 0 {
                shot.y
            } else {
                (shot.y - 1.0).max(1.0)
            };
            SegmentLayout {
                x: -(shot.x / 2.0 + behind),
                size: Vec2::new(len, thick),
                alpha: f.trail_alpha * (1.0 - i as f32 / n),
                shows_after: shot.x / 2.0 + behind + len / 2.0,
            }
        })
        .collect()
}

/// Gives each new [`Trail`] shot its segments, hidden until the shot has
/// travelled clear of them.
pub(super) fn add_trails(
    mut commands: Commands,
    tuning: Res<Tuning>,
    shots: Query<(Entity, &Sprite), Added<Trail>>,
) {
    for (shot, sprite) in &shots {
        let size = sprite.custom_size.unwrap_or(Vec2::splat(2.0));
        for l in trail_layout(size, &tuning.kit.shot_fx) {
            let segment = commands
                .spawn((
                    Sprite::from_color(sprite.color.with_alpha(l.alpha), l.size),
                    Transform::from_xyz(l.x, 0.0, -0.1),
                    Visibility::Hidden,
                    TrailSegment {
                        behind: l.shows_after,
                    },
                ))
                .id();
            commands.entity(shot).add_child(segment);
        }
    }
}

/// Whether a trail segment shows yet: only once the shot has flown past
/// where the segment would be, so a fresh shot's trail never pokes back
/// through the gun.
fn segment_shows(travelled: f32, segment: &TrailSegment) -> bool {
    travelled >= segment.behind
}

/// Shows each trail segment once [`segment_shows`] says so.
pub(super) fn grow_trails(
    time: Res<Time>,
    mut shots: Query<(&mut Trail, &Velocity, &Children)>,
    mut segments: Query<(&TrailSegment, &mut Visibility)>,
) {
    for (mut trail, velocity, children) in &mut shots {
        trail.travelled += velocity.0.length() * time.delta_secs();
        for child in children {
            if let Ok((segment, mut visibility)) = segments.get_mut(*child) {
                let wanted = if segment_shows(trail.travelled, segment) {
                    Visibility::Inherited
                } else {
                    Visibility::Hidden
                };
                visibility.set_if_neq(wanted);
            }
        }
    }
}

/// Debug aid (F3 with `debug_keys`): sets off one explosion of each size in
/// a row across the screen, with hit sparks under them, for screenshot review.
pub(super) fn debug_showcase(
    keys: Res<ButtonInput<KeyCode>>,
    tuning: Res<Tuning>,
    mut blasts: MessageWriter<Blast>,
    mut sparks: MessageWriter<Spark>,
) {
    if !tuning.debug_keys || !keys.just_pressed(KeyCode::F3) {
        return;
    }
    let sizes = [BlastSize::Small, BlastSize::Medium, BlastSize::Large];
    for (i, size) in sizes.into_iter().enumerate() {
        let x = -90.0 + 90.0 * i as f32;
        blasts.write(Blast {
            at: Vec2::new(x, 40.0),
            size,
        });
        sparks.write(Spark {
            at: Vec2::new(x, -30.0),
        });
    }
}

/// Slows debris down.
pub(super) fn drag_particles(time: Res<Time>, mut particles: Query<(&Drag, &mut Velocity)>) {
    for (drag, mut velocity) in &mut particles {
        velocity.0 *= (-drag.0 * time.delta_secs()).exp();
    }
}

pub(super) fn fade_particles(mut particles: Query<(&Particle, &Lifetime, &mut Sprite)>) {
    for (particle, life, mut sprite) in &mut particles {
        let alpha = (life.0 / particle.total).clamp(0.0, 1.0);
        sprite.color.set_alpha(alpha);
    }
}

pub(super) fn start_flashes(
    mut commands: Commands,
    tuning: Res<Tuning>,
    mut requests: MessageReader<Flash>,
    mut sprites: Query<(&Sprite, Option<&mut HitFlash>)>,
) {
    for Flash(entity) in requests.read() {
        let Ok((sprite, flash)) = sprites.get_mut(*entity) else {
            continue;
        };
        let left = tuning.kit.hit_flash_seconds;
        match flash {
            Some(mut flash) => flash.left = left,
            None => {
                commands.entity(*entity).try_insert(HitFlash {
                    left,
                    original: sprite.color,
                });
            }
        }
    }
}

pub(super) fn run_flashes(
    mut commands: Commands,
    time: Res<Time>,
    mut flashes: Query<(Entity, &mut HitFlash, &mut Sprite)>,
) {
    for (entity, mut flash, mut sprite) in &mut flashes {
        flash.left -= time.delta_secs();
        if flash.left > 0.0 {
            sprite.color = Color::WHITE;
        } else {
            sprite.color = flash.original;
            // The entity may be despawned this frame (shot down, gone off screen).
            commands.entity(entity).try_remove::<HitFlash>();
        }
    }
}

pub(super) fn shake_camera(
    time: Res<Time>,
    tuning: Res<Tuning>,
    mut rng: ResMut<EffectRng>,
    mut trauma: ResMut<Trauma>,
    mut requests: MessageReader<Shake>,
    mut camera: Single<&mut Transform, With<GameCamera>>,
) {
    for Shake(amount) in requests.read() {
        trauma.0 = (trauma.0 + amount).min(1.0);
    }
    trauma.0 = (trauma.0 - tuning.kit.shake_decay * time.delta_secs()).max(0.0);
    // Squared so small shakes stay subtle; whole pixels keep the art crisp.
    let strength = trauma.0 * trauma.0 * tuning.kit.shake_max_offset;
    let offset = Vec2::new(rng.next() * 2.0 - 1.0, rng.next() * 2.0 - 1.0) * strength;
    camera.translation.x = offset.x.round();
    camera.translation.y = offset.y.round();
}

pub(super) fn reset_camera(
    mut trauma: ResMut<Trauma>,
    mut freeze: ResMut<ImpactFreeze>,
    mut camera: Single<&mut Transform, With<GameCamera>>,
) {
    trauma.0 = 0.0;
    freeze.0 = 0.0;
    camera.translation.x = 0.0;
    camera.translation.y = 0.0;
}

pub(super) fn blink(time: Res<Time>, mut blinkers: Query<(&mut Invulnerable, &mut Visibility)>) {
    for (mut invulnerable, mut visibility) in &mut blinkers {
        invulnerable.0 = (invulnerable.0 - time.delta_secs()).max(0.0);
        let on = invulnerable.0 == 0.0 || ((invulnerable.0 * 10.0) as u32).is_multiple_of(2);
        let wanted = if on {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        };
        visibility.set_if_neq(wanted);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_volley_flashes_once_per_gun() {
        let hero = Entity::PLACEHOLDER;
        let nose = Vec2::new(8.0, 0.0);
        let shots = [
            (nose + Vec2::Y * 3.0, Vec2::X),
            (nose - Vec2::Y * 3.0, Vec2::X),
            (nose, Vec2::from_angle(0.2)),
            (nose, Vec2::from_angle(-0.2)),
            (-nose, Vec2::NEG_X),
        ];
        let flashes = MuzzleFlash::for_volley(hero, shots);
        let at: Vec<Vec2> = flashes.iter().map(|f| f.offset).collect();
        assert_eq!(at, [shots[0].0, shots[1].0, nose, -nose]);
        assert_eq!(flashes[3].direction, Vec2::NEG_X);
    }

    fn fx(segments: u32) -> ShotFxTuning {
        ShotFxTuning {
            trail_segments: segments,
            trail_segment_length: 3.0,
            trail_alpha: 0.6,
            ..ShotFxTuning::default()
        }
    }

    #[test]
    fn a_trail_runs_end_to_end_behind_the_shot_and_fades() {
        let shot = Vec2::new(6.0, 2.0);
        let t = trail_layout(shot, &fx(3));
        assert_eq!(t.len(), 3);
        // The first segment starts at the shot's tail; each follows the last.
        assert_eq!(t[0].x + t[0].size.x / 2.0, -shot.x / 2.0);
        for w in t.windows(2) {
            assert_eq!(w[1].x + w[1].size.x / 2.0, w[0].x - w[0].size.x / 2.0);
        }
        // The nearest is as thick as the shot, the rest a pixel thinner.
        assert_eq!(t[0].size.y, 2.0);
        assert!(t[1..].iter().all(|s| s.size.y == 1.0));
        // Alpha starts at trail_alpha and fades, but every segment is seen.
        assert_eq!(t[0].alpha, 0.6);
        assert!(t.windows(2).all(|w| w[1].alpha < w[0].alpha));
        assert!(t[2].alpha > 0.0);
    }

    #[test]
    fn a_trail_segment_waits_until_the_shot_is_clear_of_it() {
        let t = trail_layout(Vec2::new(6.0, 2.0), &fx(3));
        for s in &t {
            // Travelling `d` puts the gun `d` behind the shot's centre; the
            // segment's far end must be in front of that.
            let far_end = -(s.x - s.size.x / 2.0);
            assert_eq!(s.shows_after, far_end);
            let seg = TrailSegment {
                behind: s.shows_after,
            };
            assert!(!segment_shows(far_end - 0.1, &seg));
            assert!(segment_shows(far_end, &seg));
        }
        assert!(!segment_shows(
            0.0,
            &TrailSegment {
                behind: t[0].shows_after
            }
        ));
    }

    #[test]
    fn a_thin_shot_keeps_a_visible_trail_and_zero_segments_means_none() {
        let t = trail_layout(Vec2::new(4.0, 1.0), &fx(2));
        assert!(t.iter().all(|s| s.size.y >= 1.0));
        assert!(trail_layout(Vec2::new(4.0, 1.0), &fx(0)).is_empty());
    }

    #[test]
    fn blast_size_follows_the_score() {
        let mut k = KitTuning::default();
        k.blast.medium_score = 300;
        k.big_explosion_score = 800;
        assert_eq!(BlastSize::for_score(0, &k), BlastSize::Small);
        assert_eq!(BlastSize::for_score(299, &k), BlastSize::Small);
        assert_eq!(BlastSize::for_score(300, &k), BlastSize::Medium);
        assert_eq!(BlastSize::for_score(799, &k), BlastSize::Medium);
        assert_eq!(BlastSize::for_score(5000, &k), BlastSize::Large);
    }
}
