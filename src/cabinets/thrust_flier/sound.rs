//! The Wren's own sounds (`docs/cabinets/2-thrust-flier.md`, "Sound and
//! music"): the engine while thrusting (rougher on an empty tank), a tick
//! per turn step, the shot, the refuel burble on a Pad, the low-fuel beep and
//! the hiss of a vent's air. Landings, Miners, Power-ups and enemies make
//! their sounds where they happen.
//!
//! The sound output has no held voice, so the steady sounds are short bursts
//! sent on a beat while their condition lasts, each first sent as soon as it
//! starts. Which ones are due is worked out by [`WrenSounds::step`], free of
//! Bevy, so it can be tested alone.

use bevy::prelude::*;

use super::cavern::Cavern;
use super::flight::{Flight, State};
use super::wren::{Pilot, Wren, WrenEngine, WrenShot};
use crate::audio::{PlaySfx, Sfx};
use crate::tuning::Tuning;

/// The engine burst's beat while thrusting, s (each burst is 0.18 s, so
/// they overlap into one rumble).
pub const ENGINE_EVERY: f32 = 0.1;
/// The refuel burble's beat while the tank fills, s.
pub const REFUEL_EVERY: f32 = 0.3;
/// The low-fuel beep's beat while the tank is low, s.
pub const LOW_FUEL_EVERY: f32 = 1.0;
/// The vent hiss's beat while the Wren is in moving air, s.
pub const VENT_EVERY: f32 = 1.0;

/// What the Wren is doing this frame, as far as its sounds care.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Heard {
    pub thrusting: bool,
    pub flying: bool,
    pub landed: bool,
    pub fuel: f32,
    pub tank: f32,
    /// The share of the tank below which it is low (`fuel.low`).
    pub low: f32,
    pub heading: u8,
    pub in_wind: bool,
    pub fired: bool,
}

impl Heard {
    pub fn of(flight: &Flight, tank: f32, low: f32, in_wind: bool, fired: bool) -> Self {
        Self {
            thrusting: flight.thrusting,
            flying: flight.state == State::Flying,
            landed: matches!(flight.state, State::Landed(_)),
            fuel: flight.fuel,
            tank,
            low,
            heading: flight.heading,
            in_wind,
            fired,
        }
    }
}

/// The seconds until each steady sound is due again (0 or less: due now),
/// and what the Wren was last frame.
#[derive(Component, Clone, Debug, Default)]
pub struct WrenSounds {
    engine: f32,
    refuel: f32,
    low_fuel: f32,
    vent: f32,
    last: Option<Heard>,
}

/// Counts a beat down while `on`; the sound is due when it runs out. Off,
/// it rests at 0, so the sound comes at once when it starts again.
fn beat(wait: &mut f32, on: bool, every: f32, dt: f32) -> bool {
    if !on {
        *wait = 0.0;
        return false;
    }
    *wait -= dt;
    if *wait <= 0.0 {
        *wait += every;
        if *wait <= 0.0 {
            *wait = every;
        }
        true
    } else {
        false
    }
}

impl WrenSounds {
    /// The sounds due this frame, `dt` seconds after the last.
    pub fn step(&mut self, now: Heard, dt: f32) -> Vec<Sfx> {
        let mut due = Vec::new();
        if beat(&mut self.engine, now.thrusting, ENGINE_EVERY, dt) {
            due.push(if now.fuel > 0.0 {
                Sfx::Engine
            } else {
                Sfx::EngineEmpty
            });
        }
        if let Some(last) = self.last
            && last.flying
            && now.flying
            && last.heading != now.heading
        {
            due.push(Sfx::TurnTick);
        }
        if now.fired {
            due.push(Sfx::FlierShot);
        }
        let filling =
            now.landed && now.fuel < now.tank && self.last.is_some_and(|last| now.fuel > last.fuel);
        if beat(&mut self.refuel, filling, REFUEL_EVERY, dt) {
            due.push(Sfx::Refuel);
        }
        let low = now.flying && now.fuel < now.low * now.tank;
        if beat(&mut self.low_fuel, low, LOW_FUEL_EVERY, dt) {
            due.push(Sfx::LowFuel);
        }
        if beat(&mut self.vent, now.flying && now.in_wind, VENT_EVERY, dt) {
            due.push(Sfx::VentHiss);
        }
        self.last = Some(now);
        due
    }
}

/// Sends the Wren's sounds for this frame.
pub(super) fn wren_sounds(
    time: Res<Time>,
    tuning: Res<Tuning>,
    cavern: Res<Cavern>,
    engine: Res<WrenEngine>,
    new_shots: Query<(), Added<WrenShot>>,
    mut wren: Single<(&Pilot, &mut WrenSounds), With<Wren>>,
    mut sfx: MessageWriter<PlaySfx>,
) {
    let (pilot, sounds) = &mut *wren;
    let f = &pilot.flight;
    let heard = Heard::of(
        f,
        engine.0.tank,
        tuning.thrust_flier.fuel.low,
        cavern.wind_at(f.pos).is_some(),
        !new_shots.is_empty(),
    );
    for sound in sounds.step(heard, time.delta_secs()) {
        sfx.write(PlaySfx(sound));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const DT: f32 = 1.0 / 60.0;

    fn flying() -> Heard {
        Heard {
            flying: true,
            fuel: 80.0,
            tank: 100.0,
            low: 0.2,
            ..Heard::default()
        }
    }

    /// Runs `seconds` of frames of `heard`, counting each sound.
    fn run(sounds: &mut WrenSounds, heard: Heard, seconds: f32) -> Vec<Sfx> {
        let mut all = Vec::new();
        for _ in 0..(seconds / DT).round() as usize {
            all.extend(sounds.step(heard, DT));
        }
        all
    }

    fn count(all: &[Sfx], sfx: Sfx) -> usize {
        all.iter().filter(|s| **s == sfx).count()
    }

    #[test]
    fn the_engine_rumbles_on_its_beat_while_thrusting_and_at_once() {
        let mut sounds = WrenSounds::default();
        let thrust = Heard {
            thrusting: true,
            ..flying()
        };
        assert_eq!(sounds.step(thrust, DT), [Sfx::Engine], "at once");
        let all = run(&mut sounds, thrust, 1.0);
        assert!((9..=11).contains(&count(&all, Sfx::Engine)), "{all:?}");
        // Coasting: silent, and the next thrust starts at once.
        assert!(run(&mut sounds, flying(), 0.5).is_empty());
        assert_eq!(sounds.step(thrust, DT), [Sfx::Engine]);
        // An empty tank sputters instead.
        let empty = Heard {
            fuel: 0.0,
            ..thrust
        };
        let all = run(&mut sounds, empty, 0.5);
        assert_eq!(count(&all, Sfx::Engine), 0);
        assert!(count(&all, Sfx::EngineEmpty) >= 4);
    }

    #[test]
    fn a_long_frame_sends_one_burst_not_a_pile() {
        let mut sounds = WrenSounds::default();
        let thrust = Heard {
            thrusting: true,
            ..flying()
        };
        sounds.step(thrust, DT);
        assert_eq!(sounds.step(thrust, 1.0), [Sfx::Engine]);
        assert!(sounds.step(thrust, DT).is_empty());
    }

    #[test]
    fn each_turn_step_ticks_but_landing_upright_does_not() {
        let mut sounds = WrenSounds::default();
        sounds.step(flying(), DT);
        let turned = Heard {
            heading: 1,
            ..flying()
        };
        assert_eq!(sounds.step(turned, DT), [Sfx::TurnTick]);
        assert!(sounds.step(turned, DT).is_empty());
        // Landing sets the heading upright: no tick.
        let landed = Heard {
            flying: false,
            landed: true,
            heading: 0,
            ..flying()
        };
        assert!(!sounds.step(landed, DT).contains(&Sfx::TurnTick));
    }

    #[test]
    fn a_shot_sounds_once() {
        let mut sounds = WrenSounds::default();
        let fired = Heard {
            fired: true,
            ..flying()
        };
        assert_eq!(sounds.step(fired, DT), [Sfx::FlierShot]);
        assert!(sounds.step(flying(), DT).is_empty());
    }

    #[test]
    fn refuelling_burbles_only_while_the_tank_fills() {
        let mut sounds = WrenSounds::default();
        let mut on_pad = Heard {
            flying: false,
            landed: true,
            fuel: 50.0,
            ..flying()
        };
        sounds.step(on_pad, DT);
        let mut burbles = 0;
        for _ in 0..60 {
            on_pad.fuel += 1.0;
            burbles += count(&sounds.step(on_pad, DT), Sfx::Refuel);
        }
        assert!((3..=5).contains(&burbles), "{burbles}");
        // Full: it stops.
        on_pad.fuel = 100.0;
        sounds.step(on_pad, DT);
        assert_eq!(count(&run(&mut sounds, on_pad, 1.0), Sfx::Refuel), 0);
    }

    #[test]
    fn the_low_fuel_beep_comes_once_a_second_in_flight_only() {
        let mut sounds = WrenSounds::default();
        let low = Heard {
            fuel: 15.0,
            ..flying()
        };
        let all = run(&mut sounds, low, 3.0);
        assert_eq!(count(&all, Sfx::LowFuel), 3);
        let on_pad = Heard {
            flying: false,
            landed: true,
            ..low
        };
        assert_eq!(count(&run(&mut sounds, on_pad, 3.0), Sfx::LowFuel), 0);
        assert_eq!(count(&run(&mut sounds, flying(), 3.0), Sfx::LowFuel), 0);
    }

    #[test]
    fn a_vent_hisses_on_entry_then_once_a_second() {
        let mut sounds = WrenSounds::default();
        sounds.step(flying(), DT);
        let in_vent = Heard {
            in_wind: true,
            ..flying()
        };
        assert_eq!(sounds.step(in_vent, DT), [Sfx::VentHiss]);
        let all = run(&mut sounds, in_vent, 2.5);
        assert_eq!(count(&all, Sfx::VentHiss), 2);
    }
}
