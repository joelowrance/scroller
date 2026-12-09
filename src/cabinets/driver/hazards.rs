//! The Static that stands on the road (docs/cabinets/2-driver.md, "The
//! Static"): Sparks, Arcs, Roots and Snarls. Each is placed by the Stage
//! file's `spawns` (`kind: "spark"`, `"arc"`, `"root"` or `"snarl"`) and
//! crashes the Kestrel on touch, through the kit's [`Layer::Hazard`].
//!
//! - **Spark:** crackles in its lane for `spark.life_seconds`, then fizzles.
//!   Sowers drop them too (`static_cars.rs`).
//! - **Arc:** a pylon at each road edge. On its cycle the pylons flicker
//!   for `arc.warn_seconds`, then the beam spans the road for
//!   `arc.live_seconds`, then they rest. `params: {"phase": s}` offsets its
//!   cycle.
//! - **Root:** when the Kestrel is within `root.trigger_range`, cracks glow
//!   in its lane for `root.warn_seconds`, then it bursts up and stays.
//! - **Snarl:** a tangle across `params: {"lanes": n}` lanes (1–3) from its
//!   lane rightward. It is always there; only Boost goes through it.
//!
//! A lost life clears the Sparks and lays the Roots back down.
//!
//! A Charged Kestrel carries the kit's [`Ramming`], so the kit lets it
//! through the Static; [`smash`] then smashes a Spark, a risen Root or a
//! Snarl it touches, for its score. An Arc can't be smashed.

use bevy::prelude::*;

use super::road::{Road, RoadSpawn};
use super::{CABINET, RoadCamera, RoadPos};
use crate::audio::{PlaySfx, Sfx};
use crate::cabinets::ScoreGained;
use crate::flow::Screen;
use crate::kit::collision::{Contact, Hitbox, Layer};
use crate::kit::{Blast, BlastSize, Ramming, StageRestarted};
use crate::sprites::Sprites;
use crate::tuning::Tuning;

/// Sprite sizes (assets/sprites/c2_*.txt); each hitbox is a little inside.
const SPARK_SIZE: f32 = 8.0;
const ROOT_SIZE: f32 = 24.0;
const SNARL_LANE: f32 = 24.0;
const SNARL_HEIGHT: f32 = 16.0;
const BEAM_HEIGHT: f32 = 4.0;
const PYLON_SIZE: Vec2 = Vec2::new(8.0, 12.0);
/// How far inside the sprite a hitbox's edge sits, px.
const HIT_MARGIN: f32 = 2.0;
/// Frames of animation a second for the Static's crackle.
const ANIMATION_FPS: f32 = 10.0;
/// Sounds come only from what is near the screen: within this many px of
/// the Kestrel along the road.
pub(super) const HEARD_WITHIN: f32 = 240.0;

#[derive(Component, Clone, Copy, Debug)]
pub struct Spark {
    pub age: f32,
}

/// One Arc: the beam across the road. Its two pylons are their own
/// entities ([`ArcPylon`]), since collision reads each entity's own place.
#[derive(Component, Clone, Copy, Debug)]
pub struct Arc {
    /// Seconds into its cycle.
    pub clock: f32,
    /// The state last drawn, `None` until the first frame, so an Arc whose
    /// `phase` starts it Live is drawn and hurts from that first frame.
    pub shown: Option<ArcState>,
}

/// Where an Arc is in its cycle.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ArcState {
    Flicker,
    Live,
    Rest,
}

/// Where in its cycle an Arc is, `clock` seconds in.
pub fn arc_state(clock: f32, period: f32, warn: f32, live: f32) -> ArcState {
    let t = clock.rem_euclid(period.max(0.01));
    if t < warn {
        ArcState::Flicker
    } else if t < warn + live {
        ArcState::Live
    } else {
        ArcState::Rest
    }
}

/// A pylon of the Arc it names.
#[derive(Component, Clone, Copy, Debug)]
pub(super) struct ArcPylon(Entity);

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum RootState {
    Down,
    /// Cracks glowing, this many seconds in.
    Cracking(f32),
    Up,
}

#[derive(Component, Clone, Copy, Debug)]
pub struct Root(pub RootState);

impl Root {
    /// One frame: the Root's state with the Kestrel `ahead` px short of it.
    pub fn step(state: RootState, ahead: f32, range: f32, warn: f32, dt: f32) -> RootState {
        match state {
            RootState::Down if (0.0..=range).contains(&ahead) => RootState::Cracking(0.0),
            RootState::Cracking(t) if t + dt >= warn => RootState::Up,
            RootState::Cracking(t) => RootState::Cracking(t + dt),
            other => other,
        }
    }
}

/// A Snarl; its lane pieces are child sprites.
#[derive(Component, Clone, Copy, Debug)]
pub struct Snarl;

/// A spawn's numeric parameter, or `default`.
pub(super) fn param(spawn: &RoadSpawn, key: &str, default: f32) -> f32 {
    spawn
        .params
        .get(&ron::Value::String(key.into()))
        .and_then(|v| v.clone().into_rust::<f32>().ok())
        .unwrap_or(default)
}

/// Spawns a Spark at `pos` (Sowers use this too).
pub fn spawn_spark(commands: &mut Commands, sprites: &Sprites, pos: RoadPos) {
    let hit = SPARK_SIZE - 2.0 * HIT_MARGIN;
    commands.spawn((
        Spark { age: 0.0 },
        pos,
        Layer::Hazard,
        Hitbox::new(hit, hit),
        sprites.sprite("c2_spark", CABINET),
        Transform::from_xyz(pos.x, 0.0, 2.5),
        DespawnOnExit(Screen::Playing),
    ));
}

/// Spawns every Spark, Arc, Root and Snarl the road's spawns place.
pub(super) fn spawn_hazards(commands: &mut Commands, sprites: &Sprites, road: &Road) {
    for spawn in &road.spawns {
        let at = spawn.at;
        let pos = RoadPos {
            distance: at,
            x: road.lane_x(at, spawn.lane),
        };
        match spawn.kind.as_str() {
            "spark" => spawn_spark(commands, sprites, pos),
            "arc" => {
                let (left, right) = road.profile(at).rails;
                let width = right - left;
                let mut beam = sprites.sprite("c2_arc_beam", CABINET);
                beam.custom_size = Some(Vec2::new(width, BEAM_HEIGHT));
                let arc = commands
                    .spawn((
                        Arc {
                            clock: param(spawn, "phase", 0.0),
                            shown: None,
                        },
                        RoadPos {
                            distance: at,
                            x: (left + right) / 2.0,
                        },
                        Layer::Hazard,
                        beam,
                        Transform::from_xyz(0.0, 0.0, 2.6),
                        Visibility::Hidden,
                        DespawnOnExit(Screen::Playing),
                    ))
                    .id();
                for x in [left - PYLON_SIZE.x / 2.0, right + PYLON_SIZE.x / 2.0] {
                    commands.spawn((
                        ArcPylon(arc),
                        RoadPos { distance: at, x },
                        sprites.sprite("c2_arc_pylon", CABINET),
                        Transform::from_xyz(x, 0.0, 2.6),
                        DespawnOnExit(Screen::Playing),
                    ));
                }
            }
            "root" => {
                commands.spawn((
                    Root(RootState::Down),
                    pos,
                    sprites.sprite("c2_root_crack", CABINET),
                    Transform::from_xyz(pos.x, 0.0, 2.4),
                    Visibility::Hidden,
                    DespawnOnExit(Screen::Playing),
                ));
            }
            "snarl" => {
                // Road::build checks the Snarl fits and leaves a lane open.
                let lanes = param(spawn, "lanes", 1.0) as u32;
                let last = road.lane_x(at, spawn.lane + lanes - 1);
                commands
                    .spawn((
                        Snarl,
                        RoadPos {
                            distance: at,
                            x: (pos.x + last) / 2.0,
                        },
                        Layer::Hazard,
                        Hitbox::new(
                            SNARL_LANE * lanes as f32 - 2.0 * HIT_MARGIN,
                            SNARL_HEIGHT - 2.0 * HIT_MARGIN,
                        ),
                        Transform::from_xyz(pos.x, 0.0, 2.5),
                        Visibility::default(),
                        DespawnOnExit(Screen::Playing),
                    ))
                    .with_children(|snarl| {
                        for i in 0..lanes {
                            let x = (i as f32 - (lanes - 1) as f32 / 2.0) * SNARL_LANE;
                            snarl.spawn((
                                sprites.frame("c2_snarl", CABINET, i as usize),
                                Transform::from_xyz(x, 0.0, 0.0),
                            ));
                        }
                    });
            }
            _ => {}
        }
    }
}

/// Sparks crackle, then fizzle out.
pub(super) fn age_sparks(
    mut commands: Commands,
    time: Res<Time>,
    tuning: Res<Tuning>,
    mut sparks: Query<(Entity, &mut Spark, &mut Sprite)>,
) {
    let life = tuning.driver.enemies.spark.life_seconds;
    for (entity, mut spark, mut sprite) in &mut sparks {
        spark.age += time.delta_secs();
        if spark.age >= life {
            commands.entity(entity).despawn();
            continue;
        }
        if let Some(atlas) = &mut sprite.texture_atlas {
            atlas.index = (spark.age * ANIMATION_FPS) as usize % 6;
        }
    }
}

/// Runs each Arc's cycle: the beam is drawn and hurts only while live.
#[allow(clippy::too_many_arguments)]
pub(super) fn cycle_arcs(
    mut commands: Commands,
    time: Res<Time>,
    tuning: Res<Tuning>,
    camera: Res<RoadCamera>,
    mut arcs: Query<(Entity, &mut Arc, &RoadPos, &Sprite, &mut Visibility)>,
    mut pylons: Query<(&ArcPylon, &mut Sprite), Without<Arc>>,
    mut sfx: MessageWriter<PlaySfx>,
) {
    let a = &tuning.driver.enemies.arc;
    let (period, warn, live) = (a.period_seconds, a.warn_seconds, a.live_seconds);
    let dt = time.delta_secs();
    for (entity, mut arc, pos, sprite, mut visibility) in &mut arcs {
        arc.clock += dt;
        let now = arc_state(arc.clock, period, warn, live);
        if arc.shown == Some(now) {
            continue;
        }
        arc.shown = Some(now);
        let near = (pos.distance - camera.distance).abs() <= HEARD_WITHIN;
        match now {
            ArcState::Flicker if near => {
                sfx.write(PlaySfx(Sfx::ArcHum));
            }
            ArcState::Live if near => {
                sfx.write(PlaySfx(Sfx::ArcZap));
            }
            _ => {}
        }
        if now == ArcState::Live {
            let width = sprite.custom_size.map_or(0.0, |s| s.x);
            *visibility = Visibility::Inherited;
            commands
                .entity(entity)
                .insert(Hitbox::new(width, BEAM_HEIGHT));
        } else {
            *visibility = Visibility::Hidden;
            commands.entity(entity).remove::<Hitbox>();
        }
    }
    for (pylon, mut sprite) in &mut pylons {
        let Ok((_, arc, ..)) = arcs.get(pylon.0) else {
            continue;
        };
        let frame = match arc_state(arc.clock, period, warn, live) {
            ArcState::Rest => 0,
            ArcState::Flicker => (arc.clock * ANIMATION_FPS) as usize % 2,
            ArcState::Live => 2,
        };
        if let Some(atlas) = &mut sprite.texture_atlas {
            atlas.index = frame;
        }
    }
}

/// Roots wait for the Kestrel, crack, then burst up and stay.
pub(super) fn grow_roots(
    mut commands: Commands,
    time: Res<Time>,
    tuning: Res<Tuning>,
    sprites: Res<Sprites>,
    camera: Res<RoadCamera>,
    mut roots: Query<(Entity, &mut Root, &RoadPos, &mut Sprite, &mut Visibility)>,
    mut sfx: MessageWriter<PlaySfx>,
) {
    let r = &tuning.driver.enemies.root;
    for (entity, mut root, pos, mut sprite, mut visibility) in &mut roots {
        let ahead = pos.distance - camera.distance;
        let next = Root::step(
            root.0,
            ahead,
            r.trigger_range,
            r.warn_seconds,
            time.delta_secs(),
        );
        match (root.0, next) {
            (RootState::Down, RootState::Cracking(_)) => {
                *visibility = Visibility::Inherited;
                *sprite = sprites.sprite("c2_root_crack", CABINET);
                sfx.write(PlaySfx(Sfx::RootRumble));
            }
            (RootState::Cracking(_), RootState::Up) => {
                *sprite = sprites.sprite("c2_root", CABINET);
                let hit = ROOT_SIZE - 2.0 * HIT_MARGIN;
                commands
                    .entity(entity)
                    .insert((Layer::Hazard, Hitbox::new(hit, hit)));
                sfx.write(PlaySfx(Sfx::RootBurst));
            }
            (_, RootState::Cracking(t)) => {
                if let Some(atlas) = &mut sprite.texture_atlas {
                    atlas.index = (t * ANIMATION_FPS) as usize % 2;
                }
            }
            _ => {}
        }
        root.0 = next;
    }
}

/// A Charged Kestrel smashes the Static it touches: a Spark, a risen Root
/// or a Snarl is gone, for its score and a blast.
#[allow(clippy::too_many_arguments)]
pub(super) fn smash(
    mut commands: Commands,
    tuning: Res<Tuning>,
    camera: Res<RoadCamera>,
    mut contacts: MessageReader<Contact>,
    ramming: Query<(), With<Ramming>>,
    sparks: Query<&RoadPos, With<Spark>>,
    roots: Query<&RoadPos, With<Root>>,
    snarls: Query<&RoadPos, With<Snarl>>,
    mut score: MessageWriter<ScoreGained>,
    mut blast: MessageWriter<Blast>,
    mut sfx: MessageWriter<PlaySfx>,
) {
    let e = &tuning.driver.enemies;
    let mut done = Vec::new();
    for c in contacts.read() {
        if c.a_layer != Layer::Hazard || c.b_layer != Layer::Hero || !ramming.contains(c.b) {
            continue;
        }
        if done.contains(&c.a) {
            continue;
        }
        let (pos, points, sound) = if let Ok(pos) = snarls.get(c.a) {
            (pos, e.snarl.score, Sfx::SnarlSmash)
        } else if let Ok(pos) = roots.get(c.a) {
            (pos, e.root.score, Sfx::ExplosionSmall)
        } else if let Ok(pos) = sparks.get(c.a) {
            (pos, e.spark.score, Sfx::ExplosionSmall)
        } else {
            continue;
        };
        done.push(c.a);
        commands.entity(c.a).despawn();
        score.write(ScoreGained(points));
        blast.write(Blast {
            at: Vec2::new(pos.x, camera.screen_y_of(pos.distance)),
            size: BlastSize::for_score(points, &tuning.kit),
        });
        sfx.write(PlaySfx(sound));
    }
}

/// A lost life clears the Sparks and lays the Roots back down.
pub(super) fn reset_after_restart(
    mut commands: Commands,
    mut restarted: MessageReader<StageRestarted>,
    sparks: Query<Entity, With<Spark>>,
    mut roots: Query<(Entity, &mut Root, &mut Visibility)>,
) {
    if restarted.read().count() == 0 {
        return;
    }
    for entity in &sparks {
        commands.entity(entity).despawn();
    }
    for (entity, mut root, mut visibility) in &mut roots {
        root.0 = RootState::Down;
        *visibility = Visibility::Hidden;
        commands.entity(entity).remove::<(Layer, Hitbox)>();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_arc_flickers_then_strikes_then_rests_on_its_cycle() {
        let at = |t| arc_state(t, 3.0, 0.6, 1.0);
        assert_eq!(at(0.0), ArcState::Flicker);
        assert_eq!(at(0.59), ArcState::Flicker);
        assert_eq!(at(0.6), ArcState::Live);
        assert_eq!(at(1.59), ArcState::Live);
        assert_eq!(at(1.6), ArcState::Rest);
        assert_eq!(at(2.99), ArcState::Rest);
        assert_eq!(at(3.0), ArcState::Flicker);
        assert_eq!(at(3.7), ArcState::Live);
    }

    #[test]
    fn a_root_waits_for_the_kestrel_cracks_then_stays_up() {
        let step = |s, ahead| Root::step(s, ahead, 190.0, 0.8, 0.1);
        assert_eq!(step(RootState::Down, 300.0), RootState::Down);
        let mut s = step(RootState::Down, 190.0);
        assert_eq!(s, RootState::Cracking(0.0));
        let mut frames = 0;
        while s != RootState::Up {
            s = step(s, 100.0);
            frames += 1;
        }
        assert!(
            (7..=8).contains(&frames),
            "0.8 s of cracks at 0.1 s a frame: {frames}"
        );
        // Up for good, even once the Kestrel has passed it.
        assert_eq!(step(RootState::Up, -50.0), RootState::Up);
    }
}
