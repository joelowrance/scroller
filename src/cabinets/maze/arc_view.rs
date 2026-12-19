//! Drawing the Arc (`docs/cabinets/2-maze.md`, "The Arc", "Screen" and
//! "Juice"): the bolt tile by tile from slice E's `c2_arc`, the Volt sparks
//! a kill throws out, the score pop-ups, and the Arc pip at the right of
//! the maze strip. The Hero's firing frame is in `view::draw_hero`.

use bevy::prelude::*;

use super::CABINET;
use super::arc::{Arc, Killed};
use super::grid::{DOWN, LEFT, UP, cell_center};
use super::station::{Phase, Station};
use crate::flow::Screen;
use crate::font::{PixelText, text_at};
use crate::sprites::Sprites;
use crate::sprites::palette::{BACKDROP, BRIGHT, PALETTES, WARM};
use crate::tuning::Tuning;

/// A kill's pop-up is Ember from this Chain multiplier up (doc: "Screen").
const POP_UP_WARM_FROM: u32 = 4;
/// Over the hunters and the Hero, under the wipe's curtain.
const BOLT_Z: f32 = 5.5;
const SPARK_Z: f32 = 5.6;
/// The strip's centre line (as in `view.rs`) and the pip's place on it.
const STRIP_Y: f32 = -114.0;
const PIP_X: f32 = 150.0;
const PIP_Z: f32 = 9.0;
/// Seconds each of the bolt's jitter frames shows.
const JITTER_SECONDS: f32 = 0.04;
/// How long a kill spark flies, and how fast it starts, pixels a second.
const SPARK_SECONDS: f32 = 0.35;
const SPARK_SPEED: f32 = 90.0;
/// How far a pop-up floats up over its life, and how far apart a bolt's
/// stacked pop-ups sit.
const POP_UP_RISE: f32 = 12.0;
const POP_UP_STACK: f32 = 8.0;

fn color(role: u8) -> Color {
    PALETTES[CABINET].color(role)
}

/// The turn that points slice E's east-facing muzzle the way the Arc fires.
fn turn(way: IVec2) -> Quat {
    let angle = match way {
        UP => std::f32::consts::FRAC_PI_2,
        LEFT => std::f32::consts::PI,
        DOWN => -std::f32::consts::FRAC_PI_2,
        _ => 0.0,
    };
    Quat::from_rotation_z(angle)
}

/// One tile of the bolt on screen and its first frame (the jitter frame
/// is that plus 0 or 1).
#[derive(Component)]
pub struct BoltTile(pub usize);

/// The bolt that is drawn: the Arc's shot count when it was spawned.
#[derive(Resource, Default)]
pub struct DrawnBolt(pub Option<u32>);

/// A kill's spark flying out.
#[derive(Component)]
pub struct KillSpark {
    velocity: Vec2,
    age: f32,
}

/// A score floating up from a kill.
#[derive(Component)]
pub struct PopUp {
    age: f32,
    from: f32,
}

#[derive(Component)]
pub struct ArcPip;

/// The Arc pip in the strip, spawned with the Stage's view.
pub fn spawn_pip(commands: &mut Commands, sprites: &Sprites) {
    commands.spawn((
        ArcPip,
        sprites.frame("c2_strip_arc", CABINET, 0),
        Transform::from_xyz(PIP_X, STRIP_Y, PIP_Z),
        DespawnOnExit(Screen::Playing),
    ));
}

fn set_frame(sprite: &mut Sprite, frame: usize) {
    if let Some(atlas) = sprite.texture_atlas.as_mut()
        && atlas.index != frame
    {
        atlas.index = frame;
    }
}

/// The pip's frame: 0 ready, else 1 to 3 as the recharge fills.
pub fn pip_frame(arc: &Arc) -> usize {
    if arc.is_ready() {
        0
    } else {
        1 + ((arc.charged() * 3.0) as usize).min(2)
    }
}

/// Spawns each new bolt (the muzzle on the Hero's tile, a tile of bolt on
/// each tile it crossed, the end spark where it stopped), jitters it, and
/// clears it once it is gone.
pub(super) fn draw_bolt(
    mut commands: Commands,
    time: Res<Time>,
    sprites: Res<Sprites>,
    arc: Res<Arc>,
    mut drawn: ResMut<DrawnBolt>,
    mut tiles: Query<(Entity, &BoltTile, &mut Sprite)>,
) {
    let wanted = arc.bolt.as_ref().map(|_| arc.shots);
    if drawn.0 != wanted {
        for (e, _, _) in &tiles {
            commands.entity(e).despawn();
        }
        drawn.0 = wanted;
        if let Some(bolt) = &arc.bolt {
            let mut parts = vec![(bolt.from, 4, turn(bolt.way))];
            let body = if bolt.way.x != 0 { 0 } else { 2 };
            parts.extend(bolt.cells.iter().map(|&c| (c, body, Quat::IDENTITY)));
            let end = bolt.cells.last().copied().unwrap_or(bolt.from);
            parts.push((end, 6, Quat::IDENTITY));
            for (cell, first, rotation) in parts {
                let at = cell_center(cell);
                commands.spawn((
                    BoltTile(first),
                    sprites.frame("c2_arc", CABINET, first),
                    Transform::from_xyz(at.x, at.y, BOLT_Z).with_rotation(rotation),
                    DespawnOnExit(Screen::Playing),
                ));
            }
        }
        return;
    }
    let jitter = (time.elapsed_secs() / JITTER_SECONDS) as usize % 2;
    for (_, tile, mut sprite) in &mut tiles {
        set_frame(&mut sprite, tile.0 + jitter);
    }
}

/// A kill throws Volt sparks out and floats its score up; two or more by
/// one bolt stack their pop-ups and add "X2 KILL" (the font has no ×).
pub(super) fn spawn_kill_fx(
    mut commands: Commands,
    tuning: Res<Tuning>,
    sprites: Res<Sprites>,
    mut killed: MessageReader<Killed>,
) {
    let j = &tuning.maze.juice;
    for (k, kill) in killed.read().enumerate() {
        let n = if kill.counter {
            j.counter_sparks
        } else {
            j.kill_sparks
        };
        for s in 0..n {
            // Evenly round the circle, turned a little per kill so two
            // bursts don't overlap exactly.
            let angle = std::f32::consts::TAU * (s as f32 + 0.5 * k as f32) / n as f32;
            let speed = SPARK_SPEED * if s % 2 == 0 { 1.0 } else { 0.6 };
            commands.spawn((
                KillSpark {
                    velocity: Vec2::from_angle(angle) * speed,
                    age: 0.0,
                },
                sprites.frame("c2_kill_spark", CABINET, 0),
                Transform::from_xyz(kill.at.x, kill.at.y, SPARK_Z),
                DespawnOnExit(Screen::Playing),
            ));
        }
        let warm = kill.counter || kill.multiplier >= POP_UP_WARM_FROM;
        let y = kill.at.y + 8.0 + k as f32 * POP_UP_STACK;
        let mut pop = |text: String, warm: bool, y: f32| {
            let role = if warm { WARM } else { BRIGHT };
            commands.spawn((
                PopUp { age: 0.0, from: y },
                text_at(
                    PixelText::new(text, color(role)).shadowed(color(BACKDROP)),
                    kill.at.x,
                    y,
                    1,
                ),
                DespawnOnExit(Screen::Playing),
            ));
        };
        pop(kill.points.to_string(), warm, y);
        if kill.of > 1 && k == 0 {
            pop(
                format!("X{} KILL", kill.of),
                true,
                y + POP_UP_STACK * kill.of as f32,
            );
        }
    }
}

/// The sparks fly out, slow and burn down; the pop-ups float up and go.
pub(super) fn run_kill_fx(
    mut commands: Commands,
    time: Res<Time>,
    tuning: Res<Tuning>,
    mut sparks: Query<(Entity, &mut KillSpark, &mut Transform, &mut Sprite), Without<PopUp>>,
    mut pops: Query<(Entity, &mut PopUp, &mut Transform), Without<KillSpark>>,
) {
    let dt = time.delta_secs();
    for (e, mut spark, mut transform, mut sprite) in &mut sparks {
        spark.age += dt;
        if spark.age >= SPARK_SECONDS {
            commands.entity(e).despawn();
            continue;
        }
        let slow = 1.0 - spark.age / SPARK_SECONDS;
        transform.translation += (spark.velocity * slow * dt).extend(0.0);
        set_frame(&mut sprite, ((spark.age / SPARK_SECONDS) * 4.0) as usize);
    }
    let life = tuning.maze.juice.pop_up_seconds.max(f32::EPSILON);
    for (e, mut pop, mut transform) in &mut pops {
        pop.age += dt;
        if pop.age >= life {
            commands.entity(e).despawn();
            continue;
        }
        transform.translation.y = (pop.from + POP_UP_RISE * pop.age / life).round();
    }
}

/// The strip's Arc pip, filling as it recharges and flashing, big and
/// white, as it comes ready; hidden while the maze clears.
pub(super) fn draw_pip(
    arc: Res<Arc>,
    station: Res<Station>,
    mut pip: Single<(&mut Sprite, &mut Transform, &mut Visibility), With<ArcPip>>,
) {
    let (sprite, transform, vis) = &mut *pip;
    set_frame(sprite, pip_frame(&arc));
    let flash = (arc.ready_flash / super::arc::READY_FLASH_SECONDS).clamp(0.0, 1.0);
    transform.scale = Vec3::splat(1.0 + flash);
    sprite.color = if flash > 0.0 {
        Color::srgb(1.0 + 2.0 * flash, 1.0 + 2.0 * flash, 1.0 + 2.0 * flash)
    } else {
        Color::WHITE
    };
    vis.set_if_neq(if station.phase == Phase::Play {
        Visibility::Inherited
    } else {
        Visibility::Hidden
    });
}

#[cfg(test)]
mod tests {
    use super::super::grid::RIGHT;
    use super::*;

    #[test]
    fn the_pip_fills_as_the_arc_recharges() {
        let mut arc = Arc::default();
        assert_eq!(pip_frame(&arc), 0, "ready");
        arc.recharge_full = 1.2;
        for (left, frame) in [(1.2, 1), (0.7, 2), (0.3, 3), (0.01, 3)] {
            arc.recharge = left;
            assert_eq!(pip_frame(&arc), frame, "{left} s left");
        }
    }

    #[test]
    fn the_muzzle_turns_from_east_to_the_way_fired() {
        let east = Vec3::X;
        for (way, want) in [
            (RIGHT, Vec3::X),
            (UP, Vec3::Y),
            (LEFT, -Vec3::X),
            (DOWN, -Vec3::Y),
        ] {
            let got = turn(way) * east;
            assert!((got - want).length() < 1e-5, "{way}: {got}");
        }
    }
}
