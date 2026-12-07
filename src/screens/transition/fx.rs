//! Scripted effects for the Cabinet Transitions: the shared Blast (#109)
//! with its fireball, aftershocks, debris and smoke, dust puffs, and screen
//! shake.
//!
//! The gameplay kit's effects run only in play, from messages, and fly free.
//! A Transition is a fixed script instead, so here every piece is spawned up
//! front and placed each frame from its own age alone: the same frames, the
//! same `fx_*` sprites and the same `blast` tuning as play, but on cue and
//! repeatable. A piece is hidden until its cue and after it is spent, and
//! the Transition's `DespawnOnExit` clears them all.
//!
//! Each piece can be a child of a moving root (the Sink, Field 1-1), so a
//! blast stays where it went off while the view drops.

use bevy::prelude::*;

use crate::display::GameCamera;
use crate::flow::Screen;
use crate::kit::{BlastSize, FIREBALL_FRAMES};
use crate::sprites::Sprites;
use crate::sprites::palette::{self, PALETTES};
use crate::tuning::{BlastTuning, Tuning};

use super::noise;

/// Draw order: smoke behind the fireball, debris in front.
const SMOKE_Z: f32 = 6.0;
const FIRE_Z: f32 = 6.2;
const DEBRIS_Z: f32 = 6.4;

/// What a piece does once its cue comes.
#[derive(Clone, Debug, PartialEq)]
pub(super) enum Look {
    /// An atlas sprite stepping through `frames`, `step` seconds each, then
    /// gone, drifting at `drift` px/s.
    Frames {
        frames: Vec<usize>,
        step: f32,
        drift: Vec2,
    },
    /// A plain chunk flung out at `velocity`, slowed by `drag` per second,
    /// pulled down by `gravity` px/s², resting on `floor` if it has one, and
    /// fading out over `life` seconds.
    Chunk {
        velocity: Vec2,
        drag: f32,
        gravity: f32,
        floor: Option<f32>,
        life: f32,
    },
}

/// One piece of a scripted effect: it starts at `at` (in its parent's
/// space) when its age reaches 0, and its age starts at minus the cue.
#[derive(Component, Clone, Debug)]
pub(super) struct Piece {
    pub(super) age: f32,
    pub(super) at: Vec2,
    pub(super) look: Look,
}

/// Where a piece is drawn at its age, its atlas frame and its alpha, or
/// `None` while it is waiting or once it is spent.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Shown {
    pub(super) at: Vec2,
    pub(super) frame: Option<usize>,
    pub(super) alpha: f32,
}

impl Piece {
    pub(super) fn shown(&self) -> Option<Shown> {
        let s = self.age;
        if s < 0.0 {
            return None;
        }
        match &self.look {
            Look::Frames {
                frames,
                step,
                drift,
            } => {
                let i = (s / step) as usize;
                let frame = *frames.get(i)?;
                Some(Shown {
                    at: self.at + *drift * s,
                    frame: Some(frame),
                    alpha: 1.0,
                })
            }
            Look::Chunk {
                velocity,
                drag,
                gravity,
                floor,
                life,
            } => {
                if s >= *life {
                    return None;
                }
                // Slowed by drag: v e^(-d s), so it has gone v (1 - e^(-d s)) / d.
                let carried = if *drag > 0.0 {
                    (1.0 - (-drag * s).exp()) / drag
                } else {
                    s
                };
                let mut at = self.at + *velocity * carried - Vec2::Y * gravity * s * s / 2.0;
                if let Some(floor) = floor {
                    at.y = at.y.max(*floor);
                }
                Some(Shown {
                    at,
                    frame: None,
                    alpha: 1.0 - s / life,
                })
            }
        }
    }
}

/// How a blast's debris behaves beyond the shared tuning: pulled down and
/// landing on a floor (the crash), or flying free (a hit in the air).
#[derive(Clone, Copy, Debug, Default)]
pub(super) struct Debris {
    pub(super) gravity: f32,
    pub(super) floor: Option<f32>,
}

/// The pieces of one Blast going off at `at`, `cue` seconds in: the
/// fireball, its aftershocks, debris in the Cabinet's hot colours and
/// smoke, as `kit::effects` draws a Blast in play. `seed` varies the
/// scatter between blasts.
pub(super) fn blast_pieces(
    b: &BlastTuning,
    at: Vec2,
    size: BlastSize,
    cue: f32,
    seed: u32,
    debris: Debris,
) -> Vec<(&'static str, Piece)> {
    let i = size.index();
    let mut n = 0;
    let mut rand = || {
        n += 1;
        noise(n, seed)
    };
    let fireball = |at: Vec2, cue: f32, size: BlastSize| {
        (
            size.sprite(),
            Piece {
                age: -cue,
                at,
                look: Look::Frames {
                    frames: FIREBALL_FRAMES.to_vec(),
                    step: b.frame_seconds,
                    drift: Vec2::ZERO,
                },
            },
        )
    };
    let mut pieces = vec![fireball(at, cue, size)];
    for k in 0..b.aftershocks[i] {
        let offset = Vec2::from_angle(rand() * std::f32::consts::TAU)
            * b.aftershock_radius
            * (0.5 + 0.5 * rand());
        let delay = b.aftershock_seconds * (k + 1) as f32;
        pieces.push(fireball(at + offset, cue + delay, BlastSize::Small));
    }
    for _ in 0..b.debris[i] {
        let angle = rand() * std::f32::consts::TAU;
        let speed = b.debris_speed * (0.35 + 0.65 * rand());
        let mut velocity = Vec2::from_angle(angle) * speed;
        if debris.gravity > 0.0 {
            // Thrown up and out, to come down again.
            velocity.y = velocity.y.abs() + 0.5 * speed;
        }
        pieces.push((
            "",
            Piece {
                age: -cue,
                at,
                look: Look::Chunk {
                    velocity,
                    drag: b.debris_drag,
                    gravity: debris.gravity,
                    floor: debris.floor,
                    life: b.debris_seconds
                        * (0.5 + 0.5 * rand())
                        * if debris.gravity > 0.0 { 2.0 } else { 1.0 },
                },
            },
        ));
    }
    for _ in 0..b.smoke[i] {
        let spread = 6.0 + 4.0 * i as f32;
        let offset = Vec2::new(rand() * 2.0 - 1.0, rand() * 2.0 - 1.0) * spread;
        pieces.push(smoke(
            b,
            at + offset,
            cue + b.frame_seconds * 3.0,
            Vec2::new(offset.x * 0.4, b.smoke_speed * (0.5 + rand())),
        ));
    }
    pieces
}

/// One `fx_smoke` puff drifting from `at`.
pub(super) fn smoke(b: &BlastTuning, at: Vec2, cue: f32, drift: Vec2) -> (&'static str, Piece) {
    (
        "fx_smoke",
        Piece {
            age: -cue,
            at,
            look: Look::Frames {
                frames: vec![0, 1, 2, 3],
                step: b.smoke_frame_seconds,
                drift,
            },
        },
    )
}

/// A puff of `sprite` played once from `at`, `step` seconds a frame.
pub(super) fn puff(
    sprite: &'static str,
    frames: usize,
    at: Vec2,
    cue: f32,
    step: f32,
    drift: Vec2,
) -> (&'static str, Piece) {
    (
        sprite,
        Piece {
            age: -cue,
            at,
            look: Look::Frames {
                frames: (0..frames).collect(),
                step,
                drift,
            },
        },
    )
}

/// Spawns `pieces` in Cabinet `cabinet`'s palette, under `parent` if given
/// (else on screen), hidden until their cue, mirrored if `flip`.
pub(super) fn spawn(
    commands: &mut Commands,
    sprites: &Sprites,
    cabinet: usize,
    parent: Option<Entity>,
    pieces: Vec<(&'static str, Piece)>,
    flip: bool,
) {
    let colors = PALETTES[cabinet.min(PALETTES.len() - 1)];
    let hot = [
        colors.color(palette::WARM),
        colors.color(palette::BRIGHT),
        colors.color(palette::FILL),
        colors.color(palette::WARM),
    ];
    for (n, (name, piece)) in pieces.into_iter().enumerate() {
        let (mut sprite, z) = match (&piece.look, name) {
            (Look::Chunk { .. }, _) => {
                let chunk = if n % 3 == 0 { 2.0 } else { 1.0 };
                (Sprite::from_color(hot[n % 4], Vec2::splat(chunk)), DEBRIS_Z)
            }
            (_, "fx_smoke") => (sprites.sprite(name, cabinet), SMOKE_Z),
            _ => (sprites.sprite(name, cabinet), FIRE_Z),
        };
        sprite.flip_x = flip;
        let mut entity = commands.spawn((
            sprite,
            Transform::from_translation(piece.at.round().extend(z + n as f32 * 0.001)),
            Visibility::Hidden,
            piece,
        ));
        // A child goes with its root.
        match parent {
            Some(parent) => entity.insert(ChildOf(parent)),
            None => entity.insert(DespawnOnExit(Screen::CabinetTransition)),
        };
    }
}

/// Ages and places every piece.
pub(super) fn run(
    time: Res<Time>,
    mut pieces: Query<(&mut Piece, &mut Transform, &mut Sprite, &mut Visibility)>,
) {
    let dt = time.delta_secs();
    for (mut piece, mut transform, mut sprite, mut visibility) in &mut pieces {
        piece.age += dt;
        match piece.shown() {
            Some(shown) => {
                visibility.set_if_neq(Visibility::Inherited);
                transform.translation.x = shown.at.x.round();
                transform.translation.y = shown.at.y.round();
                if let (Some(frame), Some(atlas)) = (shown.frame, &mut sprite.texture_atlas) {
                    atlas.index = frame;
                }
                sprite.color.set_alpha(shown.alpha);
            }
            None => {
                visibility.set_if_neq(Visibility::Hidden);
            }
        }
    }
}

/// Screen shake during a Transition: 0 to 1, fading as play's does.
#[derive(Resource, Default)]
pub(super) struct Trauma(pub(super) f32);

/// Shakes the camera by whole pixels while there is trauma.
pub(super) fn shake(
    time: Res<Time>,
    tuning: Res<Tuning>,
    mut trauma: ResMut<Trauma>,
    mut camera: Query<&mut Transform, With<GameCamera>>,
) {
    trauma.0 = (trauma.0 - tuning.kit.shake_decay * time.delta_secs()).max(0.0);
    let strength = trauma.0 * trauma.0 * tuning.kit.shake_max_offset;
    let k = (time.elapsed_secs() * 60.0) as u32;
    let offset = Vec2::new(noise(k, 11) * 2.0 - 1.0, noise(k, 12) * 2.0 - 1.0) * strength;
    for mut transform in &mut camera {
        transform.translation.x = offset.x.round();
        transform.translation.y = offset.y.round();
    }
}

/// Puts the camera back once the Transition is over.
pub(super) fn settle(
    mut trauma: ResMut<Trauma>,
    mut camera: Query<&mut Transform, With<GameCamera>>,
) {
    trauma.0 = 0.0;
    for mut transform in &mut camera {
        transform.translation.x = 0.0;
        transform.translation.y = 0.0;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn kit() -> BlastTuning {
        Tuning::default().kit.blast
    }

    #[test]
    fn a_blast_waits_for_its_cue_then_plays_the_fireball_once() {
        let b = kit();
        let pieces = blast_pieces(
            &b,
            Vec2::new(10.0, 20.0),
            BlastSize::Large,
            1.0,
            3,
            Debris::default(),
        );
        let (name, fireball) = &pieces[0];
        assert_eq!(*name, "fx_blast_l");
        let mut p = fireball.clone();
        p.age = -0.01;
        assert_eq!(p.shown(), None, "waiting for the cue");
        p.age = 0.0;
        assert_eq!(p.shown().unwrap().frame, Some(FIREBALL_FRAMES[0]));
        p.age = b.frame_seconds * FIREBALL_FRAMES.len() as f32 + 0.001;
        assert_eq!(p.shown(), None, "spent");
        // The shared tuning's counts: aftershocks, debris and smoke.
        let i = BlastSize::Large.index();
        let count = |f: &dyn Fn(&Piece) -> bool| pieces.iter().filter(|(_, p)| f(p)).count();
        assert_eq!(
            count(&|p| matches!(p.look, Look::Chunk { .. })),
            b.debris[i] as usize
        );
        assert_eq!(
            pieces.iter().filter(|(n, _)| *n == "fx_smoke").count(),
            b.smoke[i] as usize
        );
        assert_eq!(
            pieces.iter().filter(|(n, _)| *n == "fx_blast_s").count(),
            b.aftershocks[i] as usize
        );
    }

    #[test]
    fn crash_debris_comes_down_onto_the_floor_and_fades() {
        let b = kit();
        let floor = 5.0;
        let pieces = blast_pieces(
            &b,
            Vec2::new(0.0, 12.0),
            BlastSize::Large,
            0.0,
            9,
            Debris {
                gravity: 300.0,
                floor: Some(floor),
            },
        );
        for (_, piece) in pieces
            .iter()
            .filter(|(_, p)| matches!(p.look, Look::Chunk { .. }))
        {
            let mut p = piece.clone();
            let mut highest = f32::MIN;
            for i in 0..100 {
                p.age = i as f32 * 0.02;
                if let Some(shown) = p.shown() {
                    assert!(shown.at.y >= floor, "never through the floor");
                    assert!(shown.alpha <= 1.0 && shown.alpha > 0.0);
                    highest = highest.max(shown.at.y);
                }
            }
            assert!(highest > 12.0, "thrown upward first");
            p.age = 10.0;
            assert_eq!(p.shown(), None);
        }
    }

    #[test]
    fn the_same_seed_scatters_the_same_way() {
        let b = kit();
        let a = blast_pieces(&b, Vec2::ZERO, BlastSize::Medium, 0.0, 4, Debris::default());
        let c = blast_pieces(&b, Vec2::ZERO, BlastSize::Medium, 0.0, 4, Debris::default());
        let d = blast_pieces(&b, Vec2::ZERO, BlastSize::Medium, 0.0, 5, Debris::default());
        let looks =
            |v: &Vec<(&str, Piece)>| v.iter().map(|(_, p)| p.look.clone()).collect::<Vec<_>>();
        assert_eq!(looks(&a), looks(&c));
        assert_ne!(looks(&a), looks(&d));
    }
}
