//! What the Kestrel carries (docs/cabinets/2-driver.md, "Fuel", "Boost",
//! "Pickups and Power-ups" and "Scoring"): the tank, the Boost cells and the
//! G, C and S Power-ups, and the arithmetic of the Stage's score. No Bevy
//! here, so it tests alone; `pickups.rs` plays it.

use serde::{Deserialize, Serialize};

use super::tuning::DriverTuning;

/// The fuel tank. It burns with time, whatever the speed.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Tank {
    pub fuel: f32,
}

impl Tank {
    pub fn full(t: &DriverTuning) -> Self {
        Self { fuel: t.fuel.tank }
    }

    pub fn burn(&mut self, t: &DriverTuning, dt: f32) {
        self.fuel = (self.fuel - t.fuel.burn * dt).max(0.0);
    }

    /// A fuel can, up to the cap.
    pub fn add_can(&mut self, t: &DriverTuning) {
        self.fuel = (self.fuel + t.fuel.can).min(t.fuel.tank);
    }

    /// After a lost life: at least `relay.min_fuel`, so a crash never beats
    /// finding cans.
    pub fn refill_at_relay(&mut self, t: &DriverTuning) {
        self.fuel = self.fuel.max(t.relay.min_fuel.min(t.fuel.tank));
    }

    pub fn is_dry(&self) -> bool {
        self.fuel <= 0.0
    }

    /// Below the low mark: the gauge flashes and the beep sounds.
    pub fn is_low(&self, t: &DriverTuning) -> bool {
        self.fuel < t.fuel.tank * t.fuel.low
    }
}

/// A Power-up's letter.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PowerUp {
    Grip,
    Cell,
    Shield,
}

impl PowerUp {
    pub const ALL: [PowerUp; 3] = [PowerUp::Grip, PowerUp::Cell, PowerUp::Shield];

    pub fn letter(self) -> char {
        match self {
            PowerUp::Grip => 'G',
            PowerUp::Cell => 'C',
            PowerUp::Shield => 'S',
        }
    }

    pub fn from_letter(letter: char) -> Option<Self> {
        let letter = letter.to_ascii_uppercase();
        Self::ALL.into_iter().find(|p| p.letter() == letter)
    }
}

/// What a collected Power-up did.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Collected {
    Upgraded,
    /// It was already at its max: points instead.
    Medal,
}

/// The Power-ups taken this Cabinet, kept in `Session.power_ups` as
/// `{ "grip": 0, "cell": 0, "shield": false }`. Any other shape (such as
/// the thrust flier's) reads as fresh.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct PowerUps {
    pub grip: u32,
    pub cell: u32,
    pub shield: bool,
}

impl PowerUps {
    pub fn from_session(value: &serde_json::Value, t: &DriverTuning) -> Self {
        let read: Self = serde_json::from_value(value.clone()).unwrap_or_default();
        Self {
            grip: read.grip.min(t.power_ups.grip_max_steps),
            cell: read.cell.min(t.power_ups.cell_max_steps),
            shield: read.shield,
        }
    }

    pub fn to_json(self) -> serde_json::Value {
        serde_json::to_value(self).expect("PowerUps always serializes")
    }

    pub fn collect(&mut self, power_up: PowerUp, t: &DriverTuning) -> Collected {
        let p = &t.power_ups;
        let raised = match power_up {
            PowerUp::Grip if self.grip < p.grip_max_steps => {
                self.grip += 1;
                true
            }
            PowerUp::Cell if self.cell < p.cell_max_steps => {
                self.cell += 1;
                true
            }
            PowerUp::Shield => !std::mem::replace(&mut self.shield, true),
            _ => false,
        };
        if raised {
            Collected::Upgraded
        } else {
            Collected::Medal
        }
    }

    /// The most Boost cells the Kestrel can hold.
    pub fn max_cells(&self, t: &DriverTuning) -> u32 {
        t.boost.max_cells + self.cell
    }
}

/// The tuning the Kestrel drives by: Grip widens its steering, and an empty
/// tank holds cruise and top speed down to `fuel.empty_speed`.
pub fn handling(t: &DriverTuning, power: &PowerUps, tank: &Tank) -> DriverTuning {
    let mut h = t.clone();
    h.kestrel.steer_speed += power.grip as f32 * t.power_ups.grip_step;
    if tank.is_dry() {
        let empty = t.fuel.empty_speed;
        h.kestrel.cruise_speed = h.kestrel.cruise_speed.min(empty);
        h.kestrel.top_speed = h.kestrel.top_speed.min(empty);
    }
    h
}

/// Distance points: `score.per_100px` for each 100 px of new road. Road
/// driven again after a lost life pays nothing.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct DistancePoints {
    /// The furthest distance paid for, in whole 100 px.
    paid: u64,
}

impl DistancePoints {
    /// Points for reaching `distance`, if it is new road.
    pub fn reach(&mut self, distance: f32, t: &DriverTuning) -> u64 {
        let hundreds = (distance.max(0.0) / 100.0) as u64;
        if hundreds <= self.paid {
            return 0;
        }
        let new = hundreds - self.paid;
        self.paid = hundreds;
        new * t.score.per_100px
    }
}

/// The finish's bonuses: the clear, no-miss when no life was lost, and the
/// fuel left in the tank.
pub fn finish_points(t: &DriverTuning, misses: u32, fuel: f32) -> u64 {
    let s = &t.score;
    let no_miss = if misses == 0 { s.no_miss } else { 0 };
    s.stage_clear + no_miss + fuel.max(0.0).floor() as u64 * s.fuel_per_unit
}

#[cfg(test)]
mod tests {
    use super::*;

    fn t() -> DriverTuning {
        DriverTuning::default()
    }

    #[test]
    fn a_full_tank_lasts_sixty_seconds_and_a_can_never_overfills_it() {
        let t = t();
        let mut tank = Tank::full(&t);
        for _ in 0..599 {
            tank.burn(&t, 0.1);
        }
        assert!(!tank.is_dry(), "{tank:?}");
        tank.burn(&t, 0.11);
        assert!(tank.is_dry(), "{tank:?}");
        tank.burn(&t, 1.0);
        assert_eq!(tank.fuel, 0.0);
        tank.add_can(&t);
        assert_eq!(tank.fuel, 35.0);
        tank.add_can(&t);
        assert_eq!(tank.fuel, 60.0, "capped");
    }

    #[test]
    fn a_relay_refills_to_half_a_tank_but_never_takes_fuel_away() {
        let t = t();
        let mut tank = Tank { fuel: 5.0 };
        tank.refill_at_relay(&t);
        assert_eq!(tank.fuel, 30.0);
        let mut tank = Tank { fuel: 50.0 };
        tank.refill_at_relay(&t);
        assert_eq!(tank.fuel, 50.0);
    }

    #[test]
    fn the_tank_is_low_below_a_fifth() {
        let t = t();
        assert!(!Tank { fuel: 12.0 }.is_low(&t));
        assert!(Tank { fuel: 11.9 }.is_low(&t));
    }

    #[test]
    fn an_empty_tank_slows_cruise_and_top_speed_and_grip_widens_steering() {
        let t = t();
        let p = PowerUps {
            grip: 2,
            ..PowerUps::default()
        };
        let h = handling(&t, &p, &Tank { fuel: 0.0 });
        assert_eq!(h.kestrel.cruise_speed, 90.0);
        assert_eq!(h.kestrel.top_speed, 90.0);
        assert_eq!(h.kestrel.crawl_speed, 70.0);
        assert_eq!(h.kestrel.steer_speed, 170.0, "the doc's G max");
        let h = handling(&t, &PowerUps::default(), &Tank { fuel: 1.0 });
        assert_eq!(h.kestrel.cruise_speed, 140.0);
        assert_eq!(h.kestrel.top_speed, 220.0);
    }

    #[test]
    fn power_ups_step_to_the_doc_maxima_then_give_medals() {
        let t = t();
        let mut p = PowerUps::default();
        assert_eq!(p.max_cells(&t), 3);
        for _ in 0..2 {
            assert_eq!(p.collect(PowerUp::Grip, &t), Collected::Upgraded);
            assert_eq!(p.collect(PowerUp::Cell, &t), Collected::Upgraded);
        }
        assert_eq!(p.collect(PowerUp::Grip, &t), Collected::Medal);
        assert_eq!(p.collect(PowerUp::Cell, &t), Collected::Medal);
        assert_eq!(p.max_cells(&t), 5, "the doc's C max");
        assert_eq!(p.collect(PowerUp::Shield, &t), Collected::Upgraded);
        assert_eq!(
            p.collect(PowerUp::Shield, &t),
            Collected::Medal,
            "one at a time"
        );
    }

    #[test]
    fn power_ups_round_trip_the_save_and_ignore_the_fliers() {
        let t = t();
        let p = PowerUps {
            grip: 1,
            cell: 2,
            shield: true,
        };
        assert_eq!(PowerUps::from_session(&p.to_json(), &t), p);
        let flier = serde_json::json!({ "tank": 2, "thrust": 1, "shield": false });
        assert_eq!(PowerUps::from_session(&flier, &t), PowerUps::default());
        let too_many = serde_json::json!({ "grip": 9 });
        assert_eq!(PowerUps::from_session(&too_many, &t).grip, 2);
        assert_eq!(
            PowerUps::from_session(&serde_json::Value::Null, &t),
            PowerUps::default()
        );
    }

    #[test]
    fn distance_pays_ten_a_hundred_px_once() {
        let t = t();
        let mut d = DistancePoints::default();
        assert_eq!(d.reach(99.0, &t), 0);
        assert_eq!(d.reach(250.0, &t), 20);
        assert_eq!(d.reach(150.0, &t), 0, "driven again after a lost life");
        assert_eq!(d.reach(300.0, &t), 10);
    }

    #[test]
    fn the_finish_pays_the_clear_no_miss_and_fuel_left() {
        let t = t();
        assert_eq!(finish_points(&t, 0, 30.6), 3000 + 5000 + 30 * 20);
        assert_eq!(finish_points(&t, 1, 0.0), 3000);
    }
}
