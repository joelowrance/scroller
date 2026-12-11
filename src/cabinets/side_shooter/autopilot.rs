//! The autopilot (docs/cabinets/1-side-shooter.md, "Ground bombs (#231)"):
//! `?autopilot` and the Stage play-through tests fly the Wren with it.
//!
//! [`decide`] is free of Bevy. It holds A, steers for the middle of the
//! tightest corridor a little ahead (so it is already low when a bomb run's
//! ceiling comes down), and holds B whenever a bomblet dropped now would
//! land on a ground piece. It never sets off the Undertow.

use bevy::prelude::*;

use super::enemies::{Enemy, Kind};
use super::hero::Wren;
use super::stages::terrain::{self, Terrain};
use super::tuning::{SideShooterTuning, vec2};
use crate::input::{Button, Controls};
use crate::kit::{Hitbox, StageRun};
use crate::tuning::Tuning;

/// How far ahead of the Wren it reads the terrain, scroll px.
const LOOK_AHEAD: f32 = 120.0;
/// How far behind the Wren's centre the terrain still matters, scroll px
/// (half its terrain hitbox, and a little).
const LOOK_BEHIND: f32 = 10.0;
/// Room it keeps from the floor and the ceiling, px.
const MARGIN: f32 = 6.0;
/// It holds its height within this, px.
const DEAD_BAND: f32 = 2.0;

/// A ground piece the autopilot bombs: centre, half width, top.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Target {
    pub x: f32,
    pub half_width: f32,
    pub top: f32,
}

/// What the autopilot presses this frame.
#[derive(Clone, Debug, PartialEq)]
pub struct Decision {
    pub buttons: Vec<Button>,
    /// The height it is steering for.
    pub aim_y: f32,
}

/// The height to fly at: the middle of the tightest corridor over the
/// look-ahead, shortened until there is room for the Wren in it.
/// `corridor(from, to)` gives the highest floor and lowest ceiling over
/// screen x `from..to`.
pub fn aim_height(wren_x: f32, half_height: f32, corridor: impl Fn(f32, f32) -> (f32, f32)) -> f32 {
    let mut ahead = LOOK_AHEAD;
    loop {
        let (floor, ceiling) = corridor(wren_x - LOOK_BEHIND, wren_x + ahead);
        let room = half_height + MARGIN;
        if ceiling - floor >= 2.0 * room || ahead <= 0.0 {
            return (floor + ceiling) / 2.0;
        }
        ahead -= 8.0;
    }
}

/// Whether a bomblet dropped from the Wren at `wren` now lands on a target,
/// with the scroll carrying the targets left at `scroll` px/s meanwhile.
pub fn bomb_lands(wren: Vec2, targets: &[Target], scroll: f32, t: &SideShooterTuning) -> bool {
    let b = &t.bomblet;
    let from = wren + vec2(b.drop_offset);
    let launch = vec2(b.launch);
    targets.iter().any(|target| {
        let drop = from.y - target.top;
        if drop <= 0.0 || b.gravity <= 0.0 {
            return false;
        }
        // y(t) = from.y + launch.y t - g t^2 / 2 reaches the top.
        let a = 0.5 * b.gravity;
        let seconds = (launch.y + (launch.y * launch.y + 4.0 * a * drop).sqrt()) / (2.0 * a);
        let lands = from.x + launch.x * seconds;
        let there = target.x - scroll * seconds;
        (lands - there).abs() <= target.half_width + b.blast_radius
    })
}

/// The buttons for this frame.
pub fn decide(
    wren: Vec2,
    half_height: f32,
    corridor: impl Fn(f32, f32) -> (f32, f32),
    targets: &[Target],
    scroll: f32,
    t: &SideShooterTuning,
) -> Decision {
    let aim_y = aim_height(wren.x, half_height, corridor);
    let mut buttons = vec![Button::A];
    if aim_y > wren.y + DEAD_BAND {
        buttons.push(Button::Up);
    } else if aim_y < wren.y - DEAD_BAND {
        buttons.push(Button::Down);
    }
    if bomb_lands(wren, targets, scroll, t) {
        buttons.push(Button::B);
    }
    Decision { buttons, aim_y }
}

/// Feeds the autopilot's buttons into [`Controls`], ahead of the Wren's
/// own systems, while `side_shooter.debug_autopilot` is on.
pub(super) fn fly(
    tuning: Res<Tuning>,
    stage: Res<StageRun>,
    ground: Option<Res<Terrain>>,
    wren: Single<&Transform, With<Wren>>,
    enemies: Query<(&Enemy, &Transform, &Hitbox)>,
    mut controls: ResMut<Controls>,
) {
    let t = &tuning.side_shooter;
    let at = wren.translation.truncate();
    let position = stage.cursor.position;
    let corridor = |from: f32, to: f32| match ground.as_deref().filter(|g| !g.is_empty()) {
        Some(g) => g.corridor(
            terrain::scroll_at(from, position),
            terrain::scroll_at(to, position),
        ),
        // No terrain (Stage 1): fly the middle of the open sky.
        None => (-60.0, 60.0),
    };
    let targets: Vec<Target> = enemies
        .iter()
        .filter(|(enemy, transform, _)| {
            matches!(
                enemy.kind,
                Kind::Cask | Kind::Spout | Kind::Barnacle | Kind::Bellbuoy
            ) && transform.translation.y < at.y
        })
        .map(|(_, transform, hitbox)| Target {
            x: transform.translation.x,
            half_width: hitbox.size.x / 2.0,
            top: transform.translation.y + hitbox.size.y / 2.0,
        })
        .collect();
    let half_height = t.hero.terrain_hitbox.1 / 2.0;
    let decision = decide(at, half_height, corridor, &targets, stage.speed(), t);
    controls.script(&decision.buttons);
}

#[cfg(test)]
mod tests {
    use super::*;

    fn t() -> SideShooterTuning {
        SideShooterTuning::default()
    }

    #[test]
    fn it_flies_the_middle_of_the_corridor_and_holds_fire() {
        let open = |_: f32, _: f32| (-100.0, 100.0);
        let d = decide(Vec2::new(-110.0, 50.0), 3.0, open, &[], 32.0, &t());
        assert_eq!(d.aim_y, 0.0);
        assert_eq!(d.buttons, [Button::A, Button::Down]);
        let d = decide(Vec2::new(-110.0, 0.5), 3.0, open, &[], 32.0, &t());
        assert_eq!(d.buttons, [Button::A]);
    }

    #[test]
    fn it_goes_low_before_a_ceiling_comes_down() {
        // A bomb run 60 px ahead: ceiling -16 over a floor at -104.
        let run = |from: f32, to: f32| {
            if to >= -50.0 && from <= 200.0 {
                (-104.0, -16.0)
            } else {
                (-104.0, 108.0)
            }
        };
        let d = decide(Vec2::new(-110.0, 0.0), 3.0, run, &[], 32.0, &t());
        assert_eq!(d.aim_y, -60.0);
        assert!(d.buttons.contains(&Button::Down));
    }

    #[test]
    fn with_no_room_far_ahead_it_aims_for_the_room_nearer() {
        // Corridors that don't overlap: one above, one far ahead below.
        let split = |_: f32, to: f32| {
            if to > -40.0 {
                (-20.0, -24.0)
            } else {
                (0.0, 40.0)
            }
        };
        assert_eq!(aim_height(-110.0, 3.0, split), 20.0);
    }

    #[test]
    fn it_drops_a_bomblet_only_when_one_would_land_on_a_target() {
        let t = t();
        let wren = Vec2::new(-110.0, -60.0);
        let target = |x: f32| Target {
            x,
            half_width: 5.0,
            top: -94.0,
        };
        // From -68 to -94 takes about 0.4 s: 20 px ahead on screen, while
        // the floor scrolls 13 px left, so it hits a piece 33 px ahead.
        assert!(bomb_lands(wren, &[target(-110.0 + 33.0)], 32.0, &t));
        assert!(!bomb_lands(wren, &[target(-110.0 + 80.0)], 32.0, &t));
        assert!(!bomb_lands(wren, &[target(-110.0 - 30.0)], 32.0, &t));
        // Nothing to hit above the bomblet.
        let high = Target {
            top: -50.0,
            ..target(-77.0)
        };
        assert!(!bomb_lands(wren, &[high], 32.0, &t));
    }
}
