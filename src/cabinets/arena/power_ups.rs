//! The arena's Power-ups and capsules (`docs/cabinets/3-arena.md`,
//! "Power-ups"): Spread (S), Rapid (R) and the Ward (W), as plain data the
//! sim steps, so the Stage checks play them without the engine.
//!
//! - A capsule drops where a marked carrier dies, or where the last Stray
//!   of an ALL SAFE wave was saved ([`Sim::drop_capsule`](super::sim::Sim::drop_capsule)).
//!   Its letter is the next in the cycle S, R, W, skipping any already at
//!   its max; with all three maxed it still shows the next letter, and pays
//!   the medal.
//! - It stays `capsule.seconds`, blinking for its last `blink_seconds`,
//!   and the Hero takes it by walking over it.
//! - The state lives in `Session.power_ups` as JSON, as in the other
//!   Cabinets: `{ "spread": 0, "rapid": 0, "ward": false }`. The flow saves
//!   it at the Stage 1 clear and clears it at the Cabinet Transition.

use bevy::math::Vec2;
use serde::{Deserialize, Serialize};

use super::tuning::{ArenaTuning, PowerUpTuning};
use crate::screens::hud::{PowerUpReadout, PowerUpSlot};

/// The capsule letters, in the order they come.
pub const CYCLE: [char; 3] = ['S', 'R', 'W'];

/// A capsule's touch box, pixels square (the kit's capsule sprite).
pub const CAPSULE_SIZE: f32 = 10.0;

/// Everything the Hero has taken this Cabinet.
///
/// Unknown keys make the whole state unreadable, so it reads as fresh: a
/// Save from GROUND FAULT must not pass anything on.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct PowerUps {
    pub spread: u32,
    pub rapid: u32,
    pub ward: bool,
}

/// What taking a capsule did.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Collected {
    Upgraded,
    /// It was already at its max: the medal's points instead.
    Maxed,
}

impl PowerUps {
    /// Reads `Session.power_ups`. Null (a new Cabinet) or anything
    /// unreadable gives the fresh state; what is read is clamped.
    pub fn from_session(value: &serde_json::Value, t: &PowerUpTuning) -> Self {
        let read: Self = serde_json::from_value(value.clone()).unwrap_or_default();
        Self {
            spread: read.spread.min(t.spread_max),
            rapid: read.rapid.min(t.rapid_max),
            ward: read.ward,
        }
    }

    pub fn to_json(self) -> serde_json::Value {
        serde_json::to_value(self).expect("PowerUps always serializes")
    }

    /// Whether the Power-up with this letter is at its max.
    pub fn maxed(&self, letter: char, t: &PowerUpTuning) -> bool {
        match letter {
            'S' => self.spread >= t.spread_max,
            'R' => self.rapid >= t.rapid_max,
            _ => self.ward,
        }
    }

    /// The next capsule's letter from position `from` in [`CYCLE`],
    /// skipping any at its max (unless all are), and the position after it.
    pub fn next_letter(&self, from: usize, t: &PowerUpTuning) -> (char, usize) {
        let pick = (0..CYCLE.len())
            .map(|k| (from + k) % CYCLE.len())
            .find(|&i| !self.maxed(CYCLE[i], t))
            .unwrap_or(from % CYCLE.len());
        (CYCLE[pick], (pick + 1) % CYCLE.len())
    }

    /// Takes the Power-up with this capsule letter.
    pub fn collect(&mut self, letter: char, t: &PowerUpTuning) -> Collected {
        if self.maxed(letter, t) {
            return Collected::Maxed;
        }
        match letter {
            'S' => self.spread += 1,
            'R' => self.rapid += 1,
            _ => self.ward = true,
        }
        Collected::Upgraded
    }

    /// Darts a second: the base rate plus Rapid's steps.
    pub fn rate(&self, t: &ArenaTuning) -> f32 {
        t.dart.rate + t.power_ups.rapid_step * self.rapid as f32
    }

    /// The ways one shot's darts fly for an aim of `dir`: one, three at
    /// ±`spread_degrees` with Spread 1, five out to twice that with 2.
    pub fn spread(&self, dir: Vec2, t: &PowerUpTuning) -> Vec<Vec2> {
        let step = t.spread_degrees.to_radians();
        let n = self.spread as i32;
        (-n..=n)
            .map(|k| Vec2::from_angle(step * k as f32).rotate(dir))
            .collect()
    }

    /// The HUD's Power-up readout, in capsule order.
    pub fn readout(&self, t: &PowerUpTuning) -> PowerUpReadout {
        PowerUpReadout(vec![
            PowerUpSlot::levels('S', self.spread, t.spread_max),
            PowerUpSlot::levels('R', self.rapid, t.rapid_max),
            PowerUpSlot::flag('W', self.ward),
        ])
    }
}

/// A capsule on the floor.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Capsule {
    /// Unique within the Stage, for the view.
    pub id: u32,
    pub pos: Vec2,
    pub letter: char,
    /// Seconds before it goes.
    pub left: f32,
}

impl Capsule {
    /// Whether it's drawn this frame: it blinks for its last
    /// `blink_seconds`.
    pub fn shown(&self, blink_seconds: f32) -> bool {
        self.left > blink_seconds || ((self.left * 8.0) as u32).is_multiple_of(2)
    }

    /// Whether a box at `at` of half size `half` overlaps it.
    pub fn touches(&self, at: Vec2, half: Vec2) -> bool {
        let reach = Vec2::splat(CAPSULE_SIZE / 2.0) + half;
        let d = (self.pos - at).abs();
        d.x < reach.x && d.y < reach.y
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn t() -> PowerUpTuning {
        PowerUpTuning::default()
    }

    #[test]
    fn spread_and_rapid_cap_at_two_and_the_ward_at_one() {
        let mut p = PowerUps::default();
        for letter in ['S', 'S', 'R', 'R', 'W'] {
            assert_eq!(p.collect(letter, &t()), Collected::Upgraded, "{letter}");
        }
        for letter in CYCLE {
            assert_eq!(p.collect(letter, &t()), Collected::Maxed, "{letter}");
        }
        assert_eq!(
            p,
            PowerUps {
                spread: 2,
                rapid: 2,
                ward: true
            }
        );
    }

    #[test]
    fn the_letters_cycle_and_skip_what_is_maxed() {
        let mut p = PowerUps::default();
        assert_eq!(p.next_letter(0, &t()), ('S', 1));
        assert_eq!(p.next_letter(1, &t()), ('R', 2));
        assert_eq!(p.next_letter(2, &t()), ('W', 0));
        p.spread = 2;
        assert_eq!(p.next_letter(0, &t()), ('R', 2), "S is maxed");
        p.ward = true;
        assert_eq!(p.next_letter(2, &t()), ('R', 2), "W and S are maxed");
        p.rapid = 2;
        assert_eq!(p.next_letter(1, &t()), ('R', 2), "all maxed: the next");
    }

    #[test]
    fn spread_fans_three_then_five_darts() {
        let mut p = PowerUps::default();
        assert_eq!(p.spread(Vec2::Y, &t()), vec![Vec2::Y]);
        p.spread = 1;
        let three = p.spread(Vec2::Y, &t());
        assert_eq!(three.len(), 3);
        let angles: Vec<f32> = three
            .iter()
            .map(|d| Vec2::Y.angle_to(*d).to_degrees().round())
            .collect();
        assert_eq!(angles, [-10.0, 0.0, 10.0]);
        p.spread = 2;
        let five: Vec<f32> = p
            .spread(Vec2::X, &t())
            .iter()
            .map(|d| Vec2::X.angle_to(*d).to_degrees().round())
            .collect();
        assert_eq!(five, [-20.0, -10.0, 0.0, 10.0, 20.0]);
    }

    #[test]
    fn rapid_adds_two_darts_a_second_a_level() {
        let at = ArenaTuning::default();
        let mut p = PowerUps::default();
        assert_eq!(p.rate(&at), at.dart.rate);
        p.rapid = 2;
        assert_eq!(p.rate(&at), at.dart.rate + 4.0);
    }

    #[test]
    fn the_session_round_trips_and_is_clamped() {
        let p = PowerUps {
            spread: 1,
            rapid: 2,
            ward: true,
        };
        assert_eq!(PowerUps::from_session(&p.to_json(), &t()), p);
        assert_eq!(
            PowerUps::from_session(&serde_json::Value::Null, &t()),
            PowerUps::default()
        );
        let wild = serde_json::json!({ "spread": 9, "rapid": 9 });
        let read = PowerUps::from_session(&wild, &t());
        assert_eq!((read.spread, read.rapid), (2, 2));
        // GROUND FAULT's state reads as fresh.
        let maze = serde_json::json!({ "fast_charge": 1, "long_arc": 1, "shield": true });
        assert_eq!(PowerUps::from_session(&maze, &t()), PowerUps::default());
    }

    #[test]
    fn a_capsule_blinks_at_the_end() {
        let mut c = Capsule {
            id: 0,
            pos: Vec2::ZERO,
            letter: 'S',
            left: 5.0,
        };
        assert!(c.shown(2.0));
        let blinks: Vec<bool> = (0..16)
            .map(|i| {
                c.left = 2.0 - i as f32 * 0.0625;
                c.shown(2.0)
            })
            .collect();
        assert!(blinks.contains(&true) && blinks.contains(&false));
        assert!(c.touches(Vec2::new(8.0, 0.0), Vec2::splat(4.0)));
        assert!(!c.touches(Vec2::new(10.0, 0.0), Vec2::splat(4.0)));
    }

    #[test]
    fn the_readout_shows_s_r_and_w() {
        let p = PowerUps {
            spread: 1,
            rapid: 0,
            ward: true,
        };
        assert_eq!(
            p.readout(&t()),
            PowerUpReadout(vec![
                PowerUpSlot::levels('S', 1, 2),
                PowerUpSlot::levels('R', 0, 2),
                PowerUpSlot::flag('W', true),
            ])
        );
    }
}
