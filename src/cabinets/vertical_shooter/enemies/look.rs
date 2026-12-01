//! How Cabinet 2's enemies look: #15's `c2_*` sprites in the Cabinet
//! palette (shaded and animated in #102), a Dusk shadow under every enemy,
//! the idle loops, and the frame that shows each enemy's state (a Bellows
//! vent glowing, a Silo opening, a Loom core's shield). Nothing else draws
//! enemies.

use std::f32::consts::FRAC_PI_2;

use bevy::prelude::*;

use super::Kind;
use super::brain::{Brain, SwiftPhase};
use crate::cabinets::vertical_shooter::CABINET;
use crate::cabinets::vertical_shooter::palette::*;
use crate::cabinets::vertical_shooter::tuning::{EnemyTypes, VerticalShooterTuning, vec2};
use crate::sprites::{SpriteAnimation, Sprites};

/// The sprite size of each kind, from the design doc's enemy table. Hitboxes
/// come from these, not from the art.
pub fn size(kind: Kind) -> Vec2 {
    let (w, h) = match kind {
        Kind::Wisp => (8.0, 8.0),
        Kind::Swift => (10.0, 12.0),
        Kind::Bellows => (20.0, 16.0),
        Kind::LoomCore => (32.0, 28.0),
        Kind::LoomShuttle => (16.0, 20.0),
        Kind::Crawler => (12.0, 12.0),
        Kind::Silo => (16.0, 16.0),
        Kind::RiserLauncher => (16.0, 14.0),
        Kind::RiserPod => (6.0, 6.0),
        Kind::Flak => (16.0, 12.0),
        Kind::Mote => (4.0, 4.0),
        Kind::TetherBalloon => (10.0, 12.0),
    };
    Vec2::new(w, h)
}

/// The sprite in `assets/sprites/` for each kind.
pub fn sprite_name(kind: Kind) -> &'static str {
    match kind {
        Kind::Wisp => "c2_wisp",
        Kind::Swift => "c2_swift",
        Kind::Bellows => "c2_bellows",
        Kind::LoomCore => "c2_loom_core",
        Kind::LoomShuttle => "c2_loom_shuttle",
        Kind::Crawler => "c2_crawler",
        Kind::Silo => "c2_silo",
        Kind::RiserLauncher => "c2_riser",
        Kind::RiserPod => "c2_riser_pod",
        Kind::Flak => "c2_flak",
        Kind::Mote => "c2_mote",
        Kind::TetherBalloon => "c2_tether_balloon",
    }
}

/// A Crawler's turret; turned each frame to match its brain.
#[derive(Component)]
pub struct Turret;

/// An air enemy's shadow on the ground (a Riser pod's slides out as it
/// climbs).
#[derive(Component)]
pub struct EnemyShadow;

/// How long each frame of an enemy's idle loop shows.
const LOOP_SECONDS: f32 = 0.12;

/// Kinds whose frames just loop (a tail swaying, treads rolling, a node
/// blinking), with how long each frame shows. Kinds with state frames loop
/// inside each state instead (see [`frame`]).
fn idle_loop(kind: Kind) -> Option<(usize, f32)> {
    Some(match kind {
        Kind::Wisp => (4, 0.1),
        Kind::Mote => (2, LOOP_SECONDS),
        Kind::Swift => (2, 0.08),
        Kind::Crawler => (2, 0.15),
        Kind::TetherBalloon => (2, 0.4),
        _ => return None,
    })
}

/// Which frame of a two-frame loop shows at `clock` seconds.
fn phase(clock: f32) -> usize {
    (clock / LOOP_SECONDS) as usize % 2
}

/// Draws an enemy of `kind` on `entity`: its sprite, a turret on a Crawler,
/// a shadow under anything that flies and a contact shadow under ground
/// targets.
pub fn body(entity: &mut EntityCommands, kind: Kind, sprites: &Sprites, t: &VerticalShooterTuning) {
    let name = sprite_name(kind);
    entity.insert(sprites.sprite(name, CABINET));
    if let Some((frames, seconds)) = idle_loop(kind) {
        entity.insert(SpriteAnimation::looping(
            (0..frames).collect::<Vec<_>>(),
            seconds,
        ));
    }
    let offset = vec2(t.look.shadow_offset);
    entity.with_children(|c| {
        if kind == Kind::Crawler {
            c.spawn((
                Turret,
                sprites.sprite("c2_crawler_turret", CABINET),
                Transform::from_xyz(0.0, 0.0, 0.1),
            ));
        }
        // A pod starts on its pad, its shadow under it; other ground
        // targets cast a short contact shadow on the Clay.
        let at = match kind {
            Kind::RiserPod => Vec2::ZERO,
            k if k.on_ground() => vec2(t.look.ground_shadow_offset),
            _ => offset,
        };
        c.spawn((
            EnemyShadow,
            sprites.shadow(name, 0, DUSK.with_alpha(0.85)),
            Transform::from_xyz(at.x, at.y, 1.5 - kind.z()),
        ));
    });
}

/// The frame that shows an enemy's state this moment. Bellows and Loom cores
/// have two frames per state, which alternate by `clock` (seconds); a Loom
/// core below half HP (`damaged`) shows its cracked pair.
pub fn frame(
    kind: Kind,
    brain: &Brain,
    immune: bool,
    damaged: bool,
    t: &EnemyTypes,
    clock: f32,
) -> Option<usize> {
    let warning = brain.telegraph(t);
    Some(match (kind, brain) {
        (Kind::Bellows, _) => warning as usize * 2 + phase(clock),
        (Kind::LoomCore, _) if immune => phase(clock * 0.5),
        // Open, then cracked once it's below half HP.
        (Kind::LoomCore, _) => (2 + damaged as usize * 2) + phase(clock * 0.5),
        (Kind::RiserPod | Kind::LoomShuttle, _) => warning as usize,
        (Kind::Silo, Brain::Silo(silo)) if silo.open(t) => 2,
        (Kind::Silo, _) => warning as usize,
        _ => return None,
    })
}

/// How a Swift is turned: nose up while it climbs, nose down once it dives.
pub fn swift_rotation(brain: &Brain) -> f32 {
    match brain {
        Brain::Swift(s) => match s.phase {
            SwiftPhase::Turn { angle, side, .. } => -side * angle,
            SwiftPhase::Dive { .. } => std::f32::consts::PI,
            _ => 0.0,
        },
        _ => 0.0,
    }
}

/// Turns a Crawler's turret (drawn barrel-up) to `angle` radians.
pub fn aim_turret(transform: &mut Transform, angle: f32) {
    transform.rotation = Quat::from_rotation_z(angle - FRAC_PI_2);
}

/// An enemy bullet: the shared `enemy_bullet` sprite in the Cabinet palette.
pub fn bullet(sprites: &Sprites) -> Sprite {
    sprites.sprite("enemy_bullet", CABINET)
}

/// The line between Tether balloons: solid Foam while live, a faint Foam
/// flicker while it warns, otherwise nothing (no Hero colours on a hazard).
pub fn line_look(live: bool, warning: bool, clock: f32) -> (Color, Visibility) {
    if live {
        (FOAM, Visibility::Inherited)
    } else if warning && ((clock * 20.0) as u32).is_multiple_of(2) {
        (FOAM.with_alpha(0.6), Visibility::Inherited)
    } else {
        (FOAM, Visibility::Hidden)
    }
}

/// The chevron that warns of a Swift coming from below.
pub fn chevron(sprites: &Sprites) -> Sprite {
    sprites.sprite("chevron_up", CABINET)
}

/// A flak crosshair, blinking.
pub fn crosshair(sprites: &Sprites) -> impl Bundle {
    (
        sprites.sprite("c2_crosshair", CABINET),
        SpriteAnimation::looping([0, 1], 0.1),
    )
}

/// A flak burst: a Volt flash the size of its hit zone.
pub fn burst(radius: f32) -> impl Bundle {
    Sprite::from_color(VOLT.with_alpha(0.7), Vec2::splat(radius * 2.0))
}

#[cfg(test)]
mod tests {
    use super::*;

    const KINDS: [Kind; 12] = [
        Kind::Wisp,
        Kind::Swift,
        Kind::Bellows,
        Kind::LoomCore,
        Kind::LoomShuttle,
        Kind::Crawler,
        Kind::Silo,
        Kind::RiserLauncher,
        Kind::RiserPod,
        Kind::Flak,
        Kind::Mote,
        Kind::TetherBalloon,
    ];

    /// Frames in a sprite file: blocks of grid lines between blank lines.
    fn frames_in(name: &str) -> usize {
        let path = format!("{}/assets/sprites/{name}.txt", env!("CARGO_MANIFEST_DIR"));
        let text = std::fs::read_to_string(&path).expect("enemy sprite file");
        let mut frames = 0;
        let mut in_frame = false;
        for line in text.lines().filter(|l| !l.starts_with('#')) {
            let grid = !line.trim().is_empty();
            if grid && !in_frame {
                frames += 1;
            }
            in_frame = grid;
        }
        frames
    }

    #[test]
    fn idle_loops_fit_their_sprites() {
        for kind in KINDS {
            if let Some((frames, seconds)) = idle_loop(kind) {
                assert_eq!(frames, frames_in(sprite_name(kind)), "{kind:?}");
                assert!(seconds > 0.0);
            }
        }
    }

    #[test]
    fn state_frames_fit_their_sprites() {
        // Two frames per state, alternating over time.
        assert_eq!(frames_in("c2_bellows"), 4);
        assert_eq!(frames_in("c2_loom_core"), 6);
        let shown: Vec<usize> = (0..20).map(|i| phase(i as f32 * 0.05)).collect();
        assert!(shown.contains(&0) && shown.contains(&1));
        // Shielded, open, then the shuttle's warning and wreck frames.
        assert!(frames_in("c2_loom_shuttle") >= 2);
        assert_eq!(frames_in("c2_silo"), 3);
    }

    #[test]
    fn a_loom_core_cracks_below_half_hp() {
        use crate::cabinets::vertical_shooter::enemies::brain::Wisp;
        let t = EnemyTypes::default();
        let brain = Brain::Wisp(Wisp::launched());
        let core =
            |immune, damaged, clock| frame(Kind::LoomCore, &brain, immune, damaged, &t, clock);
        assert_eq!(core(true, false, 0.0), Some(0));
        assert_eq!(core(false, false, 0.0), Some(2));
        assert_eq!(core(false, true, 0.0), Some(4));
        assert_eq!(core(false, true, LOOP_SECONDS * 2.0), Some(5));
    }
}
