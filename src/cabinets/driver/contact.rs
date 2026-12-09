//! The Kestrel touching a car (docs/cabinets/2-driver.md, "Contact"): from
//! the side both are shoved apart; from behind it is a bump, or a crash when
//! closing too fast; while Charged the car is knocked aside, unharmed.
//!
//! [`meet`] decides and applies it, free of Bevy. Rails, sand and the
//! median are in `drive.rs`; cones in `view.rs`.

use bevy::prelude::*;

use super::boost::Boost;
use super::drive::Car;
use super::kestrel::Kestrel;
use super::shave::Chain;
use super::static_cars::{SHOVED_SECONDS, StaticCar, Wreck};
use super::traffic::Vehicle;
use super::tuning::DriverTuning;
use crate::audio::{PlaySfx, Sfx};
use crate::kit::HeroStruck;
use crate::kit::combat::hero_invincible;
use crate::tuning::Tuning;

/// A Charged Kestrel knocks a car aside this many times harder than a
/// shove: about two lanes.
const KNOCK: f32 = 2.0;

/// What a touch was.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Hit {
    /// Side by side: both shoved apart.
    Shove,
    /// Into its tail, slowly: the Kestrel drops behind it.
    Bump,
    /// Into its tail too fast.
    Crash,
    /// Charged: the car is knocked aside.
    Knock,
}

/// Which way `a` is pushed away from `b`, sideways: −1 or 1.
fn away(a: f32, b: f32) -> f32 {
    if a < b { -1.0 } else { 1.0 }
}

/// The Kestrel and a car touching: decides what it is and pushes them
/// apart. `None` when they don't touch.
///
/// From the side or from behind is told by which way they overlap less:
/// a car caught up with overlaps along the road by a frame's closing, one
/// steered into overlaps sideways by a frame's steering.
pub fn meet(
    car: &mut Car,
    other: &mut Vehicle,
    other_x: f32,
    charged: bool,
    t: &DriverTuning,
) -> Option<Hit> {
    let c = &t.contact;
    let (hw, hh) = Car::half_size(t);
    let half = other.half_size();
    let dx = car.x - other_x;
    let dd = car.distance - other.distance;
    let over_x = hw + half.x - dx.abs();
    let over_d = hh + half.y - dd.abs();
    if over_x <= 0.0 || over_d <= 0.0 {
        return None;
    }
    if charged {
        other.nudge_v = -away(car.x, other_x) * c.shove * KNOCK;
        return Some(Hit::Knock);
    }
    let side = away(car.x, other_x);
    if over_x < over_d {
        car.x += side * over_x / 2.0;
        other.nudge -= side * over_x / 2.0;
        car.vx = side * c.shove;
        other.nudge_v = -side * c.shove;
        return Some(Hit::Shove);
    }
    let closing = (car.speed - other.speed).abs();
    if dd < 0.0 {
        // Into its tail: the Kestrel drops back behind it, and it is
        // nudged ahead.
        car.distance = other.distance - (hh + half.y);
        other.distance += over_d / 2.0;
        car.speed = (other.speed - c.bump_slowdown).max(0.0);
    } else {
        // It ran into the Kestrel's tail (the Kestrel braking): it drops
        // behind.
        other.distance = car.distance - (hh + half.y);
        other.speed = other.speed.min(car.speed);
    }
    Some(if closing > c.crash_closing_speed {
        Hit::Crash
    } else {
        Hit::Bump
    })
}

/// The Kestrel against every car, after both have moved. A crash costs a
/// life; a bump breaks the Shave chain. One of the Static's cars shoved
/// from the side can be wrecked for a moment after (`static_cars.rs`), and
/// one rammed while Charged is wrecked.
#[allow(clippy::too_many_arguments)]
pub(super) fn touch_cars(
    tuning: Res<Tuning>,
    boost: Res<Boost>,
    mut kestrel: Single<&mut Kestrel>,
    mut cars: Query<(
        Entity,
        &mut Vehicle,
        &mut super::RoadPos,
        Option<&mut StaticCar>,
    )>,
    mut wrecks: MessageWriter<Wreck>,
    mut chain: ResMut<Chain>,
    mut struck: MessageWriter<HeroStruck>,
    mut sfx: MessageWriter<PlaySfx>,
) {
    let t = &tuning.driver;
    let car = &mut kestrel.0;
    for (entity, mut other, mut pos, static_car) in &mut cars {
        let Some(hit) = meet(car, &mut other, pos.x, boost.is_charged(), t) else {
            continue;
        };
        pos.distance = other.distance;
        match hit {
            Hit::Shove => {
                if let Some(mut s) = static_car {
                    s.shoved = SHOVED_SECONDS;
                }
            }
            Hit::Knock => {
                if static_car.is_some() {
                    wrecks.write(Wreck(entity));
                }
            }
            Hit::Bump => {
                chain.break_off();
                sfx.write(PlaySfx(Sfx::Bump));
            }
            Hit::Crash => {
                chain.break_off();
                if hero_invincible(&tuning) {
                    sfx.write(PlaySfx(Sfx::Bump));
                } else {
                    struck.write(HeroStruck { from: None });
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::super::traffic::Kind;
    use super::*;

    fn kestrel(distance: f32, x: f32, speed: f32) -> Car {
        Car {
            distance,
            x,
            vx: 0.0,
            speed,
            screen_y: 0.0,
        }
    }

    fn runabout(distance: f32, speed: f32, t: &DriverTuning) -> Vehicle {
        Vehicle::new(Kind::Runabout, distance, 0, speed, t)
    }

    #[test]
    fn cars_apart_dont_touch() {
        let t = DriverTuning::default();
        let mut car = kestrel(0.0, 0.0, 140.0);
        let mut other = runabout(100.0, 110.0, &t);
        assert_eq!(meet(&mut car, &mut other, 0.0, false, &t), None);
        let mut other = runabout(0.0, 110.0, &t);
        assert_eq!(
            meet(&mut car, &mut other, 8.0, false, &t),
            None,
            "side by side, a px apart"
        );
    }

    #[test]
    fn side_by_side_both_are_shoved_apart() {
        let t = DriverTuning::default();
        let mut car = kestrel(0.0, 0.0, 200.0);
        let mut other = runabout(2.0, 110.0, &t);
        // Kestrel half-width 4, Runabout 3: 1 px of overlap at 6 apart.
        assert_eq!(meet(&mut car, &mut other, 6.0, false, &t), Some(Hit::Shove));
        assert_eq!(car.vx, -t.contact.shove);
        assert_eq!(other.nudge_v, t.contact.shove);
        assert_eq!(car.speed, 200.0, "no slowdown");
    }

    #[test]
    fn slowly_into_a_tail_is_a_bump() {
        let t = DriverTuning::default();
        // At cruise, closing on a 110 px/s Runabout at 30 px/s. Kestrel
        // half-height 8, Runabout 6: 1 px of overlap at 13 apart.
        let mut car = kestrel(0.0, 0.0, 140.0);
        let mut other = runabout(13.0, 110.0, &t);
        assert_eq!(meet(&mut car, &mut other, 0.0, false, &t), Some(Hit::Bump));
        assert_eq!(car.speed, 110.0 - t.contact.bump_slowdown);
        assert!(other.distance > 13.0, "nudged ahead");
        assert!(car.distance <= other.distance - 14.0, "apart again");
    }

    #[test]
    fn fast_into_a_tail_is_a_crash() {
        let t = DriverTuning::default();
        // At top speed, closing at 110 px/s.
        let mut car = kestrel(0.0, 0.0, 220.0);
        let mut other = runabout(13.0, 110.0, &t);
        assert_eq!(meet(&mut car, &mut other, 0.0, false, &t), Some(Hit::Crash));
        // Exactly the crash speed is still a bump.
        let mut car = kestrel(0.0, 0.0, 170.0);
        let mut other = runabout(13.0, 110.0, &t);
        assert_eq!(meet(&mut car, &mut other, 0.0, false, &t), Some(Hit::Bump));
    }

    #[test]
    fn charged_knocks_the_car_aside_and_keeps_going() {
        let t = DriverTuning::default();
        let mut car = kestrel(0.0, 0.0, t.boost.speed);
        let mut other = runabout(13.0, 110.0, &t);
        assert_eq!(meet(&mut car, &mut other, 2.0, true, &t), Some(Hit::Knock));
        assert_eq!(car.speed, t.boost.speed);
        assert!(other.nudge_v > t.contact.shove, "pushed right, hard");
    }
}
