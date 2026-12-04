//! The autopilot: flies a Stage's route unattended, for the Stage tests, the
//! unattended browser test (`?autopilot`) and the Attract Mode demo. It
//! asks for the same [`Wants`] a player's controls give, so it flies by the
//! same rules.
//!
//! A route point over a Pad (inside its span, within [`LAND_ABOVE`] px of
//! its top) means "land here and refuel"; any other point is passed through.

use bevy::math::Vec2;

use super::cavern::Cavern;
use super::flight::{Engine, Flight, HEADINGS, State, Wants, steps_from_upright};
use super::tuning::ThrustFlierTuning;

/// A route point this close above a Pad's top is a landing.
pub const LAND_ABOVE: f32 = 12.0;
/// Cruising speed between route points, px/s.
const CRUISE: f32 = 40.0;
/// A route point counts as reached this close.
const REACHED: f32 = 10.0;
/// Descent speed over a Pad, px/s: gentle enough for a soft landing.
const SETTLE: f32 = 12.0;
/// Within this of a Pad's centre, the autopilot is lined up to land.
const LINED_UP: f32 = 6.0;
/// Most the autopilot tilts: three steps (67.5°) from upright.
const MAX_TILT: i8 = 3;

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Autopilot {
    /// The route point flown to next.
    pub next: usize,
    /// Seconds on the current Pad.
    pub parked: f32,
}

/// The Pad a route point asks to land on, if any.
pub fn landing_pad(cavern: &Cavern, point: Vec2) -> Option<usize> {
    cavern
        .pads
        .iter()
        .position(|p| p.spans(point.x) && point.y >= p.top && point.y - p.top <= LAND_ABOVE)
}

impl Autopilot {
    /// Where the route resumes from a Pad (after a lost life): the point
    /// after that Pad's landing point, or the start.
    pub fn resume_from(cavern: &Cavern, pad: usize) -> Self {
        let next = cavern
            .route
            .iter()
            .position(|&p| landing_pad(cavern, p) == Some(pad))
            .map_or(0, |i| i + 1);
        Self { next, parked: 0.0 }
    }

    pub fn wants(
        &mut self,
        f: &Flight,
        cavern: &Cavern,
        dt: f32,
        t: &ThrustFlierTuning,
        engine: Engine,
    ) -> Wants {
        let Some(&target) = cavern.route.get(self.next) else {
            return Wants::default();
        };
        let land_on = landing_pad(cavern, target);
        if let State::Landed(pad) = f.state {
            if land_on == Some(pad) {
                self.parked += dt;
                // Long enough for a waiting Miner to board, and to refuel.
                let wait = 0.5f32.max(t.miner.board_seconds + 0.1);
                if self.parked < wait || f.fuel < engine.tank * 0.95 {
                    return Wants::default();
                }
            }
            if land_on == Some(pad) || land_on.is_none() {
                if land_on == Some(pad) {
                    self.next += 1;
                    self.parked = 0.0;
                }
                return Wants {
                    thrust: true,
                    ..Wants::default()
                };
            }
        }
        if land_on.is_none() && f.pos.distance(target) < REACHED {
            self.next += 1;
        }

        let gap = target - f.pos;
        let mut want_vel = (gap * 1.2).clamp_length_max(CRUISE);
        if let Some(pad) = land_on {
            let pad = cavern.pads[pad];
            let hover = pad.top + t.wren.underside;
            want_vel.x = (pad.centre() - f.pos.x).clamp(-CRUISE, CRUISE) * 1.2;
            want_vel.y = if (pad.centre() - f.pos.x).abs() > LINED_UP {
                // Line up first, holding a little above the Pad.
                ((hover + 16.0 - f.pos.y) * 1.2).clamp(-CRUISE, CRUISE)
            } else {
                ((hover - f.pos.y) * 1.2).clamp(-SETTLE, CRUISE)
            };
        }
        let want_accel = (want_vel - f.vel) * 2.0 + Vec2::new(0.0, t.wren.gravity);

        // Point the nose along the acceleration wanted, never past
        // MAX_TILT; when it wants to drop faster than gravity, hold upright.
        let aim = if want_accel.y > 0.0 {
            let a = want_accel.x.atan2(want_accel.y);
            let steps = (a / (std::f32::consts::TAU / HEADINGS as f32)).round() as i8;
            steps.clamp(-MAX_TILT, MAX_TILT)
        } else {
            0
        };
        let now = if f.heading > HEADINGS / 2 {
            f.heading as i8 - HEADINGS as i8
        } else {
            f.heading as i8
        };
        let turn = (aim - now).signum();
        // Over a Pad and close to it, come upright whatever the aim says.
        // Only once lined up: while lining up it holds about this high, and
        // must still tilt to slide across.
        let near_pad = land_on.is_some_and(|pad| {
            let pad = cavern.pads[pad];
            (pad.centre() - f.pos.x).abs() <= LINED_UP && f.pos.y - pad.top < 24.0
        });
        let (turn, level) = if near_pad && steps_from_upright(f.heading) > 0 {
            (0, true)
        } else {
            (turn, false)
        };
        let lined_up = (aim - now).abs() <= 1;
        let thrust = want_accel.y > 0.0
            && lined_up
            // The base thrust, so a stronger engine (T) thrusts no less often.
            && want_accel.length() >= t.wren.thrust * 0.5
            && f.vel.length() < t.wren.max_speed;
        Wants {
            turn,
            level,
            thrust,
            fire: false,
        }
    }
}
