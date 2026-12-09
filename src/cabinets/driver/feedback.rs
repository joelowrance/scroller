//! What the Kestrel's driving looks like it does (#223): Boost, Shaves and
//! pickups on the road. The HUD's side of it (Boost pips, the fuel
//! warning, the callouts) is in `hud.rs`. All of it is looks only.
//!
//! - **Boost:** firing it bursts Orchid sparks off the tail and nudges the
//!   screen. While Charged, Foam speed streaks rush down the road, faster
//!   than it.
//! - **Shaves:** Foam slipstream lines flick past on the side the Kestrel
//!   shaved.
//! - **Pickups:** taking one bursts in its colour where it was
//!   ([`pickup_burst`]); `pickups::collect` sends it.

use bevy::prelude::*;

use super::boost::Boost;
use super::hud::Shaved;
use super::kestrel::Kestrel;
use super::pickups::RoadPickup;
use super::view::{BOTTOM, TOP};
use crate::flow::Screen;
use crate::kit::{Explode, Lifetime, Shake, Velocity};
use crate::sprites::palette::{ACCENT, BRIGHT, PALETTES, WARM};

const fn role(role: u8) -> Color {
    PALETTES[super::CABINET].color(role)
}
const ORCHID: Color = role(ACCENT);
const FOAM: Color = role(BRIGHT);
const EMBER: Color = role(WARM);

/// Speed streaks while Charged: how many, how much faster than the road
/// they rush down the screen, and their shortest and longest.
const STREAKS: usize = 20;
const STREAK_PACE: f32 = 1.6;
const STREAK_MIN: f32 = 12.0;
const STREAK_MAX: f32 = 32.0;
/// Over the road and the cars, under the Kestrel.
const STREAK_Z: f32 = 4.5;
/// How hard firing Boost shakes the screen (1.0 is the most).
const IGNITE_SHAKE: f32 = 0.3;
/// The slipstream after a Shave: how long its lines last and how fast they
/// fall away.
const SLASH_SECONDS: f32 = 0.18;
const SLASH_SPEED: f32 = 300.0;

/// One speed streak.
#[derive(Component, Clone, Copy, Debug)]
pub(super) struct Streak;

pub(super) fn spawn_streaks(commands: &mut Commands) {
    for _ in 0..STREAKS {
        commands.spawn((
            Streak,
            Sprite::from_color(FOAM, Vec2::new(1.0, STREAK_MIN)),
            Transform::from_xyz(0.0, BOTTOM - STREAK_MAX, STREAK_Z),
            Visibility::Hidden,
            DespawnOnExit(Screen::Playing),
        ));
    }
}

/// A small repeatable random number generator for the streaks' places.
fn next01(state: &mut u32) -> f32 {
    *state ^= *state << 13;
    *state ^= *state >> 17;
    *state ^= *state << 5;
    (*state & 0xFFFF) as f32 / 65536.0
}

/// Firing Boost bursts and shakes; while Charged the streaks run.
#[allow(clippy::type_complexity)]
pub(super) fn boost_feedback(
    time: Res<Time>,
    boost: Res<Boost>,
    kestrel: Single<(&Kestrel, &Transform), Without<Streak>>,
    mut was_charged: Local<bool>,
    mut seed: Local<u32>,
    mut explode: MessageWriter<Explode>,
    mut shake: MessageWriter<Shake>,
    mut streaks: Query<(&mut Sprite, &mut Transform, &mut Visibility), With<Streak>>,
) {
    if *seed == 0 {
        *seed = 0x2C1B_3C6D;
    }
    let (car, at) = *kestrel;
    let charged = boost.is_charged();
    if charged && !*was_charged {
        explode.write(Explode {
            at: at.translation.truncate() - Vec2::Y * 12.0,
            color: ORCHID,
        });
        shake.write(Shake(IGNITE_SHAKE));
    }
    let starting = charged && !*was_charged;
    *was_charged = charged;
    let fall = car.0.speed * STREAK_PACE * time.delta_secs();
    for (mut sprite, mut transform, mut visibility) in &mut streaks {
        if !charged {
            visibility.set_if_neq(Visibility::Hidden);
            continue;
        }
        let length = sprite.custom_size.map_or(STREAK_MIN, |s| s.y);
        let mut y = transform.translation.y - fall;
        if starting || y < BOTTOM - length {
            // A new streak: anywhere across, from somewhere up the screen
            // (the first ones), or just past the top.
            let length = STREAK_MIN + next01(&mut seed) * (STREAK_MAX - STREAK_MIN);
            sprite.custom_size = Some(Vec2::new(1.0, length.round()));
            transform.translation.x = (next01(&mut seed) * 300.0 - 150.0).round();
            y = if starting {
                BOTTOM + next01(&mut seed) * (TOP - BOTTOM)
            } else {
                TOP + length / 2.0 + next01(&mut seed) * 40.0
            };
        }
        transform.translation.y = y;
        // Only what is under the play area's top shows.
        visibility.set_if_neq(if y + length / 2.0 <= TOP {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        });
    }
}

/// The slipstream lines for a Shave on `side` (−1 left, +1 right) of a
/// Kestrel at `at`: each line's centre and length.
pub fn slash_lines(at: Vec2, side: f32) -> [(Vec2, f32); 3] {
    let s = if side < 0.0 { -1.0 } else { 1.0 };
    [
        (at + Vec2::new(s * 8.0, 6.0), 8.0),
        (at + Vec2::new(s * 10.0, 0.0), 10.0),
        (at + Vec2::new(s * 8.0, -6.0), 6.0),
    ]
}

/// Each Shave flicks slipstream lines past on its side.
pub(super) fn shave_slashes(
    mut commands: Commands,
    mut shaved: MessageReader<Shaved>,
    kestrel: Single<&Transform, With<Kestrel>>,
) {
    let at = kestrel.translation.truncate();
    for shave in shaved.read() {
        for (centre, length) in slash_lines(at, shave.side) {
            commands.spawn((
                Sprite::from_color(FOAM, Vec2::new(1.0, length)),
                Transform::from_translation(centre.round().extend(STREAK_Z)),
                Velocity(Vec2::new(0.0, -SLASH_SPEED)),
                Lifetime(SLASH_SECONDS),
                DespawnOnExit(Screen::Playing),
            ));
        }
    }
}

/// The burst when the Kestrel takes a pickup at `at`: in the can's Ember,
/// the cell's Orchid, or Foam for a Power-up.
pub fn pickup_burst(pickup: RoadPickup, at: Vec2) -> Explode {
    let color = match pickup {
        RoadPickup::FuelCan => EMBER,
        RoadPickup::BoostCell => ORCHID,
        RoadPickup::PowerUp(_) => FOAM,
    };
    Explode { at, color }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_slipstream_is_on_the_shaved_side() {
        let at = Vec2::new(10.0, -60.0);
        assert!(slash_lines(at, -3.0).iter().all(|(c, _)| c.x < at.x));
        assert!(slash_lines(at, 5.0).iter().all(|(c, _)| c.x > at.x));
    }

    #[test]
    fn each_pickup_bursts_in_its_own_colour() {
        let at = Vec2::ZERO;
        assert_eq!(pickup_burst(RoadPickup::FuelCan, at).color, EMBER);
        assert_eq!(pickup_burst(RoadPickup::BoostCell, at).color, ORCHID);
    }

    #[test]
    fn streak_places_stay_in_range() {
        let mut seed = 1;
        for _ in 0..1000 {
            let v = next01(&mut seed);
            assert!((0.0..1.0).contains(&v));
        }
    }
}
