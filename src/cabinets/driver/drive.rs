//! How the Kestrel drives (docs/cabinets/2-driver.md, "Driving" and
//! "Contact"): speed, steering, its place on screen, and what the road's
//! rails, sand and median do to it. No Bevy here, so it tests alone.

use super::road::{Profile, Road};
use super::tuning::DriverTuning;

/// What the player (or the autopilot) asks for this frame.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Wants {
    /// −1 left, 0 straight, 1 right.
    pub steer: i8,
    pub gas: bool,
    pub brake: bool,
    /// Boost is burning: hold Boost speed (`boost.speed`).
    pub charged: bool,
}

/// The Kestrel's state.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Car {
    /// Distance along the road of the Kestrel's centre.
    pub distance: f32,
    /// Screen x.
    pub x: f32,
    /// Sideways speed, px/s (right is positive).
    pub vx: f32,
    /// Speed along the road, px/s.
    pub speed: f32,
    /// Screen y: the camera keeps the Kestrel here.
    pub screen_y: f32,
}

/// What happened in one [`Car::step`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Touch {
    /// Drove nose-first into the median's point: a crash.
    pub crashed: bool,
    /// Rubbing a rail or the median's side.
    pub scraping: bool,
    pub on_sand: bool,
}

impl Car {
    /// The Kestrel at `distance`, at cruise speed, centred on `x`.
    pub fn new(distance: f32, x: f32, t: &DriverTuning) -> Self {
        Self {
            distance,
            x,
            vx: 0.0,
            speed: t.kestrel.cruise_speed,
            screen_y: t.camera.y_cruise,
        }
    }

    pub fn half_size(t: &DriverTuning) -> (f32, f32) {
        (t.kestrel.hitbox.0 / 2.0, t.kestrel.hitbox.1 / 2.0)
    }

    /// One frame of driving on `road`.
    pub fn step(&mut self, wants: Wants, road: &Road, t: &DriverTuning, dt: f32) -> Touch {
        let k = &t.kestrel;
        self.steer(
            wants.steer,
            k.steer_speed,
            k.steer_accel,
            k.steer_settle,
            dt,
        );
        self.throttle(wants, t, dt);
        self.distance += self.speed * dt;
        self.x += self.vx * dt;

        let (hw, hh) = Self::half_size(t);
        let here = road.profile(self.distance);
        let nose = road.profile(self.distance + hh);
        let mut touch = self.meet_road(&here, &nose, hw);
        if touch.scraping {
            self.speed = (self.speed - t.contact.scrape_drag * dt).max(0.0);
        }
        touch.on_sand = here.on_sand(self.x);
        if touch.on_sand && self.speed > t.contact.sand_speed {
            self.speed = (self.speed - t.contact.sand_drag * dt).max(t.contact.sand_speed);
        }
        self.ease_camera(t, dt);
        touch
    }

    fn steer(&mut self, steer: i8, top: f32, accel: f32, settle: f32, dt: f32) {
        let target = steer.signum() as f32 * top;
        let rate = if steer == 0 { settle } else { accel };
        self.vx = approach(self.vx, target, rate * dt);
    }

    fn throttle(&mut self, wants: Wants, t: &DriverTuning, dt: f32) {
        let k = &t.kestrel;
        if wants.charged {
            self.speed = t.boost.speed;
            return;
        }
        let target = if wants.brake {
            k.crawl_speed
        } else if wants.gas {
            k.top_speed
        } else {
            k.cruise_speed
        };
        let rate = if self.speed < target {
            k.accel
        } else if wants.brake {
            k.brake
        } else {
            k.coast
        };
        self.speed = approach(self.speed, target, rate * dt);
    }

    /// Keeps the Kestrel between the rails and off the median. The median's
    /// point is a crash when the Kestrel's centre is on it; its side, like a
    /// rail, is a scrape that pushes the Kestrel back.
    fn meet_road(&mut self, here: &Profile, nose: &Profile, hw: f32) -> Touch {
        let mut touch = Touch::default();
        for (profile, is_nose) in [(here, false), (nose, true)] {
            if let Some((m0, m1)) = profile.median.filter(|(a, b)| b > a)
                && self.x + hw > m0
                && self.x - hw < m1
            {
                if is_nose && self.x > m0 && self.x < m1 {
                    touch.crashed = true;
                }
                touch.scraping = true;
                if self.x < (m0 + m1) / 2.0 {
                    self.x = m0 - hw;
                    self.vx = self.vx.min(0.0);
                } else {
                    self.x = m1 + hw;
                    self.vx = self.vx.max(0.0);
                }
            }
        }
        let (left, right) = here.rails;
        if self.x - hw < left {
            self.x = left + hw;
            self.vx = self.vx.max(0.0);
            touch.scraping = true;
        }
        if self.x + hw > right {
            self.x = right - hw;
            self.vx = self.vx.min(0.0);
            touch.scraping = true;
        }
        touch
    }

    /// Lower on screen the faster it goes, so more road shows ahead.
    fn ease_camera(&mut self, t: &DriverTuning, dt: f32) {
        let c = &t.camera;
        let k = &t.kestrel;
        let span = (k.top_speed - k.cruise_speed).max(1.0);
        let f = ((self.speed - k.cruise_speed) / span).clamp(0.0, 1.0);
        let over = (t.boost.speed - k.top_speed).max(1.0);
        let g = ((self.speed - k.top_speed) / over).clamp(0.0, 1.0);
        let target = c.y_cruise + (c.y_top - c.y_cruise) * f + (c.y_boost - c.y_top) * g;
        let rate = (c.y_top - c.y_cruise).abs() / c.ease_seconds.max(0.01);
        self.screen_y = approach(self.screen_y, target, rate * dt);
    }
}

fn approach(from: f32, to: f32, step: f32) -> f32 {
    if from < to {
        (from + step).min(to)
    } else {
        (from - step).max(to)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const DT: f32 = 1.0 / 60.0;

    fn t() -> DriverTuning {
        DriverTuning::default()
    }

    fn road(text: &str) -> Road {
        let t = t();
        Road::parse(text, t.road.lane_width, t.road.min_taper).unwrap()
    }

    fn wide() -> Road {
        road("(finish: 90000.0, sections: [(length: 100000.0, lanes: 4)])")
    }

    fn drive(car: &mut Car, wants: Wants, road: &Road, seconds: f32) -> Vec<Touch> {
        (0..(seconds / DT).round() as usize)
            .map(|_| car.step(wants, road, &t(), DT))
            .collect()
    }

    #[test]
    fn with_no_input_it_holds_cruise_speed_and_gas_and_brake_move_it() {
        let t = t();
        let r = wide();
        let mut car = Car::new(0.0, 12.0, &t);
        drive(&mut car, Wants::default(), &r, 1.0);
        assert_eq!(car.speed, t.kestrel.cruise_speed);
        let gas = Wants {
            gas: true,
            ..default()
        };
        drive(&mut car, gas, &r, 0.5);
        assert!(car.speed > t.kestrel.cruise_speed && car.speed < t.kestrel.top_speed);
        drive(&mut car, gas, &r, 1.0);
        assert_eq!(car.speed, t.kestrel.top_speed);
        drive(&mut car, Wants::default(), &r, 3.0);
        assert_eq!(car.speed, t.kestrel.cruise_speed, "eases back to cruise");
        let brake = Wants {
            brake: true,
            ..default()
        };
        drive(&mut car, brake, &r, 1.0);
        assert_eq!(car.speed, t.kestrel.crawl_speed, "never stops");
    }

    #[test]
    fn steering_is_quick_capped_and_settles_when_released() {
        let t = t();
        let r = wide();
        let mut car = Car::new(0.0, 0.0, &t);
        let right = Wants {
            steer: 1,
            ..default()
        };
        drive(&mut car, right, &r, 0.2);
        assert_eq!(car.vx, t.kestrel.steer_speed);
        drive(&mut car, Wants::default(), &r, 0.2);
        assert_eq!(car.vx, 0.0);
    }

    #[test]
    fn a_rail_stops_the_kestrel_and_scrapes_speed_off() {
        let t = t();
        let r = wide();
        let mut car = Car::new(0.0, 30.0, &t);
        let touches = drive(
            &mut car,
            Wants {
                steer: 1,
                ..default()
            },
            &r,
            1.0,
        );
        assert_eq!(car.x, 48.0 - 4.0);
        assert!(touches.last().unwrap().scraping);
        assert!(car.speed < t.kestrel.cruise_speed);
        assert!(touches.iter().all(|t| !t.crashed));
    }

    #[test]
    fn sand_holds_the_kestrel_to_sand_speed() {
        let t = t();
        let r = road("(finish: 90000.0, sections: [(length: 100000.0, lanes: 2, right: Sand)])");
        let mut car = Car::new(0.0, 36.0, &t);
        let touches = drive(
            &mut car,
            Wants {
                gas: true,
                ..default()
            },
            &r,
            2.0,
        );
        assert!(touches.last().unwrap().on_sand);
        assert_eq!(car.speed, t.contact.sand_speed);
    }

    #[test]
    fn the_median_point_crashes_and_its_side_only_scrapes() {
        let t = t();
        let text = "(finish: 2000.0, sections: [(length: 400.0, lanes: 4), (length: 2000.0, kind: Fork(left: 2, right: 2, median: 32.0))])";
        let r = road(text);
        let mut head_on = Car::new(300.0, 0.0, &t);
        let touches = drive(&mut head_on, Wants::default(), &r, 1.5);
        assert!(
            touches.iter().any(|t| t.crashed),
            "dead centre into the point"
        );

        let mut lane = Car::new(300.0, -36.0, &t);
        let touches = drive(&mut lane, Wants::default(), &r, 3.0);
        assert!(
            touches.iter().all(|t| !t.crashed && !t.scraping),
            "in its lane"
        );

        let mut rubbing = Car::new(1000.0, -18.0, &t);
        let touches = drive(
            &mut rubbing,
            Wants {
                steer: 1,
                ..default()
            },
            &r,
            0.5,
        );
        assert!(touches.iter().any(|t| t.scraping));
        assert!(touches.iter().all(|t| !t.crashed));
        assert_eq!(rubbing.x, -20.0);
    }

    #[test]
    fn charged_holds_boost_speed_then_eases_back_to_top_speed() {
        let t = t();
        let r = wide();
        let mut car = Car::new(0.0, 0.0, &t);
        let boost = Wants {
            charged: true,
            gas: true,
            ..default()
        };
        drive(&mut car, boost, &r, 1.0);
        assert_eq!(car.speed, t.boost.speed);
        assert_eq!(car.screen_y, t.camera.y_boost);
        drive(
            &mut car,
            Wants {
                gas: true,
                ..default()
            },
            &r,
            0.5,
        );
        assert!(car.speed < t.boost.speed && car.speed > t.kestrel.top_speed);
        drive(
            &mut car,
            Wants {
                gas: true,
                ..default()
            },
            &r,
            2.0,
        );
        assert_eq!(car.speed, t.kestrel.top_speed);
    }

    #[test]
    fn faster_puts_the_kestrel_lower_on_screen() {
        let t = t();
        let r = wide();
        let mut car = Car::new(0.0, 0.0, &t);
        assert_eq!(car.screen_y, t.camera.y_cruise);
        drive(
            &mut car,
            Wants {
                gas: true,
                ..default()
            },
            &r,
            2.0,
        );
        assert_eq!(car.screen_y, t.camera.y_top);
    }

    fn default() -> Wants {
        Wants::default()
    }
}
