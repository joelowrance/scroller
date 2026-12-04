//! The Wren's flight model, kept free of Bevy so it can be tested alone:
//! turning in steps, gravity, thrust, drag and the air, fuel, and how a touch
//! is judged a landing or a crash (`docs/cabinets/2-thrust-flier.md`, "The
//! Wren").

use std::f32::consts::PI;

use bevy::math::Vec2;

use super::cavern::{Cavern, Wind};
use super::tuning::ThrustFlierTuning;

/// Headings in a full turn; heading 0 is nose up, and steps go clockwise.
pub const HEADINGS: u8 = 16;

/// What the pilot (the player or the autopilot) asks for this frame.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Wants {
    /// −1 turns left (anticlockwise), +1 right, 0 neither.
    pub turn: i8,
    /// Down: turn back toward upright.
    pub level: bool,
    pub thrust: bool,
    pub fire: bool,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum State {
    Flying,
    /// Standing on this Pad.
    Landed(usize),
    /// Hit something; waiting for the kit to take a life or the Shield to
    /// absorb it. `safe` is the last position before the touch.
    Crashed {
        normal: Vec2,
        safe: Vec2,
    },
}

/// What a frame of flight ended in.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Outcome {
    Nothing,
    Landed { pad: usize, speed: f32 },
    Crashed,
}

/// Engine and tank, after Power-ups.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Engine {
    pub thrust: f32,
    pub tank: f32,
}

impl Engine {
    pub fn base(t: &ThrustFlierTuning) -> Self {
        Self {
            thrust: t.wren.thrust,
            tank: t.fuel.tank,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Flight {
    pub pos: Vec2,
    pub vel: Vec2,
    pub heading: u8,
    pub fuel: f32,
    pub state: State,
    /// Whether the engine fired this frame (for the flame and the sound).
    pub thrusting: bool,
    /// The turn being held (−1, 0 or +1, with `level` as 2) and the seconds
    /// until it steps again.
    turn_held: i8,
    turn_wait: f32,
}

/// The unit vector out of the nose at a heading.
pub fn nose(heading: u8) -> Vec2 {
    let a = heading as f32 * 2.0 * PI / HEADINGS as f32;
    Vec2::new(a.sin(), a.cos())
}

/// Steps between a heading and upright, either way round.
pub fn steps_from_upright(heading: u8) -> u8 {
    heading.min(HEADINGS - heading) % HEADINGS
}

impl Flight {
    /// Standing on a Pad whose top is at `top`, nose up, with a full tank.
    pub fn landed(pad: usize, x: f32, top: f32, t: &ThrustFlierTuning, engine: Engine) -> Self {
        Self {
            pos: Vec2::new(x, top + t.wren.underside),
            vel: Vec2::ZERO,
            heading: 0,
            fuel: engine.tank,
            state: State::Landed(pad),
            thrusting: false,
            turn_held: 0,
            turn_wait: 0.0,
        }
    }

    pub fn nose(&self) -> Vec2 {
        nose(self.heading)
    }

    fn step(&mut self, dir: i8) {
        self.heading = (self.heading as i8 + dir).rem_euclid(HEADINGS as i8) as u8;
    }

    /// Turns: one step on the press, then repeats while held. Level turns
    /// back toward upright twice as fast.
    pub fn turn(&mut self, wants: Wants, dt: f32, t: &ThrustFlierTuning) {
        let (held, dir, rate) = if wants.turn != 0 {
            (wants.turn, wants.turn, 1.0)
        } else if wants.level {
            let dir = match self.heading {
                0 => 0,
                h if h <= HEADINGS / 2 => -1,
                _ => 1,
            };
            (2, dir, 2.0)
        } else {
            (0, 0, 1.0)
        };
        if held != self.turn_held {
            self.turn_held = held;
            self.turn_wait = t.wren.turn_first_repeat_seconds / rate;
            if dir != 0 {
                self.step(dir);
            }
            return;
        }
        if held == 0 {
            return;
        }
        self.turn_wait -= dt;
        while self.turn_wait <= 0.0 {
            self.turn_wait += t.wren.turn_repeat_seconds / rate;
            // Level stops at upright.
            let dir = if held == 2 {
                match self.heading {
                    0 => 0,
                    h if h <= HEADINGS / 2 => -1,
                    _ => 1,
                }
            } else {
                dir
            };
            if dir != 0 {
                self.step(dir);
            }
        }
    }

    /// The air's push at the Wren's position: none once it already moves
    /// that way at the air's top speed.
    fn air(&self, wind: Option<Wind>, t: &ThrustFlierTuning) -> Vec2 {
        let Some(wind) = wind else { return Vec2::ZERO };
        let dir = wind.dir();
        if self.vel.dot(dir) >= t.air.max_wind_speed {
            return Vec2::ZERO;
        }
        let strength = match wind {
            Wind::Up => t.air.updraft,
            Wind::Down => t.air.downdraft,
            Wind::Left | Wind::Right => t.air.crosswind,
        };
        dir * strength
    }

    /// Moves the Wren for one frame. Returns the position it moved from.
    pub fn fly(
        &mut self,
        wants: Wants,
        wind: Option<Wind>,
        dt: f32,
        t: &ThrustFlierTuning,
        engine: Engine,
    ) -> Vec2 {
        let from = self.pos;
        self.thrusting = false;
        match self.state {
            State::Crashed { .. } => return from,
            State::Landed(_) if !wants.thrust => {
                self.vel = Vec2::ZERO;
                return from;
            }
            _ => {}
        }
        let mut power = 0.0;
        if wants.thrust {
            self.thrusting = true;
            if self.fuel > 0.0 {
                power = engine.thrust;
                self.fuel = (self.fuel - t.fuel.burn * dt).max(0.0);
            } else {
                power = engine.thrust * t.wren.empty_thrust;
            }
        }
        let accel = Vec2::new(0.0, -t.wren.gravity) + self.nose() * power + self.air(wind, t);
        if let State::Landed(_) = self.state {
            // The Pad holds the Wren up until the engine lifts it.
            if accel.y <= 0.0 {
                return from;
            }
            self.state = State::Flying;
        }
        self.vel += accel * dt;
        self.vel *= (1.0 - t.wren.drag * dt).max(0.0);
        self.vel = self.vel.clamp_length_max(t.wren.max_speed);
        self.pos += self.vel * dt;
        from
    }

    /// Judges what the Wren touched after moving from `from`: a landing, a
    /// crash, or nothing. See "Landing" in the design doc for which point
    /// decides it.
    pub fn resolve(&mut self, from: Vec2, cavern: &Cavern, t: &ThrustFlierTuning) -> Outcome {
        if self.state != State::Flying {
            return Outcome::Nothing;
        }
        let under = t.wren.underside;
        if self.vel.y <= 0.0 {
            for (i, pad) in cavern.pads.iter().enumerate() {
                let crossed = from.y - under >= pad.top - 0.01 && self.pos.y - under <= pad.top;
                if !(crossed && pad.spans(self.pos.x)) {
                    continue;
                }
                let fall = -self.vel.y;
                let gentle = steps_from_upright(self.heading) <= t.landing.max_heading_steps
                    && fall <= t.landing.max_fall_speed
                    && self.vel.x.abs() <= t.landing.max_side_speed;
                if gentle {
                    self.pos.y = pad.top + under;
                    self.vel = Vec2::ZERO;
                    self.heading = 0;
                    self.state = State::Landed(i);
                    return Outcome::Landed {
                        pad: i,
                        speed: fall,
                    };
                }
                self.state = State::Crashed {
                    normal: Vec2::Y,
                    safe: from,
                };
                return Outcome::Crashed;
            }
        }
        if let Some(touch) = cavern.touch(self.pos, t.wren.hitbox_radius) {
            self.state = State::Crashed {
                normal: touch.normal,
                safe: from,
            };
            return Outcome::Crashed;
        }
        Outcome::Nothing
    }

    /// Back to flying from a crash the Shield (or the invincible debug aid)
    /// took: back where it was safe, bounced off at `speed`.
    pub fn bounce(&mut self, speed: f32) {
        if let State::Crashed { normal, safe } = self.state {
            self.pos = safe;
            self.vel = normal * speed;
            self.state = State::Flying;
        }
    }

    /// Refuels while standing on a Pad.
    pub fn refuel(&mut self, dt: f32, t: &ThrustFlierTuning, engine: Engine) {
        if let State::Landed(_) = self.state {
            self.fuel = (self.fuel + t.fuel.refill * dt).min(engine.tank);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cabinets::thrust_flier::cavern::COLS;

    const DT: f32 = 1.0 / 60.0;

    fn t() -> ThrustFlierTuning {
        ThrustFlierTuning::default()
    }

    /// A tall open shaft with a Launch Pad on the floor and an Exit Pad on a
    /// ledge halfway up the right wall.
    fn shaft() -> Cavern {
        let mut rows = vec!["#".repeat(COLS)];
        for r in 1..39 {
            if r == 20 {
                rows.push(format!("#{}====#", ".".repeat(COLS - 6)));
            } else if (21..39).contains(&r) {
                rows.push(format!("#{}#####", ".".repeat(COLS - 6)));
            } else {
                rows.push(format!("#{}#", ".".repeat(COLS - 2)));
            }
        }
        rows.push(format!("#{}====.{}#", ".".repeat(17), ".".repeat(16)));
        rows.push("#".repeat(COLS));
        let file = format!(
            "(rows: {rows:?}, pads: [(col: 18, row: 39, kind: Launch), (col: 35, row: 20, kind: Exit)])"
        );
        Cavern::parse(&file).unwrap()
    }

    fn on_launch(c: &Cavern) -> Flight {
        let pad = c.pads[c.launch_pad()];
        Flight::landed(
            c.launch_pad(),
            pad.centre(),
            pad.top,
            &t(),
            Engine::base(&t()),
        )
    }

    fn run(f: &mut Flight, c: &Cavern, wants: Wants, seconds: f32) -> Outcome {
        let t = t();
        let mut last = Outcome::Nothing;
        for _ in 0..(seconds / DT).round() as usize {
            f.turn(wants, DT, &t);
            let wind = c.wind_at(f.pos);
            let from = f.fly(wants, wind, DT, &t, Engine::base(&t));
            let out = f.resolve(from, c, &t);
            if out != Outcome::Nothing {
                last = out;
            }
            f.refuel(DT, &t, Engine::base(&t));
        }
        last
    }

    #[test]
    fn a_tap_turns_one_step_and_holding_repeats() {
        let t = t();
        let mut f = on_launch(&shaft());
        let right = Wants {
            turn: 1,
            ..default()
        };
        f.turn(right, DT, &t);
        assert_eq!(f.heading, 1);
        // Still held, before the first repeat: no more.
        f.turn(right, 0.1, &t);
        assert_eq!(f.heading, 1);
        f.turn(right, 0.1, &t);
        assert_eq!(f.heading, 2);
        f.turn(Wants::default(), DT, &t);
        f.turn(
            Wants {
                turn: -1,
                ..default()
            },
            DT,
            &t,
        );
        f.turn(
            Wants {
                turn: -1,
                ..default()
            },
            DT,
            &t,
        );
        assert_eq!(f.heading, 1);
        f.turn(Wants::default(), DT, &t);
        for _ in 0..3 {
            f.turn(
                Wants {
                    turn: -1,
                    ..default()
                },
                DT,
                &t,
            );
            f.turn(Wants::default(), DT, &t);
        }
        assert_eq!(f.heading, 14);
    }

    #[test]
    fn level_turns_back_to_upright_and_stops() {
        let t = t();
        let mut f = on_launch(&shaft());
        f.heading = 13;
        let level = Wants {
            level: true,
            ..default()
        };
        for _ in 0..60 {
            f.turn(level, DT, &t);
        }
        assert_eq!(f.heading, 0);
        f.heading = 5;
        for _ in 0..60 {
            f.turn(level, DT, &t);
        }
        assert_eq!(f.heading, 0);
    }

    #[test]
    fn hovering_takes_about_forty_percent_thrust() {
        let t = t();
        let need = t.wren.gravity / t.wren.thrust;
        assert!((0.3..0.45).contains(&need), "{need}");
        // A full tank is about 14 s of thrust.
        assert!((t.fuel.tank / t.fuel.burn - 14.3).abs() < 0.1);
    }

    #[test]
    fn thrust_lifts_off_burns_fuel_and_gravity_brings_it_back_to_land() {
        let c = shaft();
        let mut f = on_launch(&c);
        let thrust = Wants {
            thrust: true,
            ..default()
        };
        run(&mut f, &c, thrust, 0.6);
        assert_eq!(f.state, State::Flying);
        assert!(f.vel.y > 0.0 && f.fuel < t().fuel.tank);
        // Cut the engine and feather it down: hover-thrust whenever falling
        // faster than 20 px/s, until it settles on the Pad.
        let mut landed = None;
        for _ in 0..(12.0 / DT) as usize {
            let w = Wants {
                thrust: f.vel.y < -20.0,
                ..default()
            };
            if let Outcome::Landed { pad, speed } = run(&mut f, &c, w, DT) {
                landed = Some((pad, speed));
                break;
            }
        }
        let (pad, speed) = landed.expect("lands again");
        assert_eq!(pad, c.launch_pad());
        assert!(speed <= t().landing.max_fall_speed);
        assert_eq!(f.state, State::Landed(c.launch_pad()));
        // Sitting on the Pad refuels it.
        let before = f.fuel;
        run(&mut f, &c, Wants::default(), 0.5);
        assert!(f.fuel > before);
    }

    #[test]
    fn coming_down_too_fast_or_tilted_is_a_crash() {
        let c = shaft();
        let pad = c.pads[c.launch_pad()];
        let t = t();
        for (vel, heading) in [
            (Vec2::new(0.0, -60.0), 0),
            (Vec2::new(0.0, -20.0), 2),
            (Vec2::new(40.0, -20.0), 0),
        ] {
            let mut f = on_launch(&c);
            f.state = State::Flying;
            f.pos.y = pad.top + t.wren.underside + 1.0;
            f.vel = vel;
            f.heading = heading;
            let from = f.pos;
            f.pos += vel * 0.05;
            assert_eq!(f.resolve(from, &c, &t), Outcome::Crashed, "{vel} {heading}");
        }
        // One step off upright and slow is fine.
        let mut f = on_launch(&c);
        f.state = State::Flying;
        f.pos.y = pad.top + t.wren.underside + 0.5;
        f.vel = Vec2::new(0.0, -30.0);
        f.heading = 15;
        let from = f.pos;
        f.pos.y -= 1.0;
        assert!(matches!(f.resolve(from, &c, &t), Outcome::Landed { .. }));
        assert_eq!(f.heading, 0);
    }

    #[test]
    fn rock_is_a_crash_and_a_bounce_puts_it_back_where_it_was_safe() {
        let c = shaft();
        let t = t();
        let mut f = on_launch(&c);
        f.state = State::Flying;
        f.pos = Vec2::new(-140.0, 150.0);
        f.vel = Vec2::new(-100.0, 0.0);
        let out = run(&mut f, &c, Wants::default(), 0.3);
        assert_eq!(out, Outcome::Crashed);
        let State::Crashed { normal, safe } = f.state else {
            panic!()
        };
        assert_eq!(normal, Vec2::X);
        f.bounce(t.power_ups.shield_bounce_speed);
        assert_eq!(f.pos, safe);
        assert_eq!(f.vel, Vec2::X * 60.0);
        assert_eq!(f.state, State::Flying);
    }

    #[test]
    fn an_updraft_lifts_without_thrust_but_only_to_the_air_top_speed() {
        let t = t();
        let mut f = Flight::landed(0, 0.0, 0.0, &t, Engine::base(&t));
        f.state = State::Flying;
        for _ in 0..(20.0 / DT) as usize {
            f.fly(Wants::default(), Some(Wind::Up), DT, &t, Engine::base(&t));
        }
        assert!(f.vel.y > 30.0, "{}", f.vel.y);
        assert!(f.vel.y <= t.air.max_wind_speed + 1.0, "{}", f.vel.y);
    }

    #[test]
    fn an_empty_tank_still_slows_a_fall_but_cannot_hover() {
        let t = t();
        let mut f = Flight::landed(0, 0.0, 0.0, &t, Engine::base(&t));
        f.state = State::Flying;
        f.fuel = 0.0;
        let thrust = Wants {
            thrust: true,
            ..default()
        };
        let mut free = f;
        for _ in 0..60 {
            f.fly(thrust, None, DT, &t, Engine::base(&t));
            free.fly(Wants::default(), None, DT, &t, Engine::base(&t));
        }
        assert!(f.vel.y < 0.0 && f.vel.y > free.vel.y);
        assert_eq!(f.fuel, 0.0);
    }

    fn default() -> Wants {
        Wants::default()
    }
}
