//! The Kestrel's own sounds (`docs/cabinets/2-driver.md`, "Sound and
//! music"): the engine, pitched by speed and roaring while Charged, the tyre
//! chirp on a hard steer at top speed, the rail scrape, a cone knocked, the
//! Relay chime and the crash. Traffic, Shaves, Boost, pickups and the
//! Static make their sounds where they happen (slices B to D).
//!
//! The sound output has no held voice, so the engine and the scrape are
//! short bursts sent on a beat while they last, each first sent as soon as
//! it starts. Which sounds are due is worked out by [`KestrelSounds::step`],
//! free of Bevy, so it can be tested alone.

use bevy::prelude::*;

use super::kestrel::{Kestrel, Touching};
use super::road::Road;
use super::tuning::DriverTuning;
use super::view::Cone;
use crate::audio::{PlaySfx, Sfx};
use crate::cabinets::LifeLost;
use crate::tuning::Tuning;

/// The engine burst's beat, s (each burst is 0.18 s, so they overlap into
/// one tone).
pub const ENGINE_EVERY: f32 = 0.1;
/// The rail scrape's beat while the Kestrel touches a rail, s.
pub const SCRAPE_EVERY: f32 = 0.15;
/// The tyres chirp at this share of top speed or more…
pub const CHIRP_SPEED_SHARE: f32 = 0.95;
/// …when the sideways speed rises through this share of the steering speed.
pub const CHIRP_STEER_SHARE: f32 = 0.6;

/// The engine steps, from crawl to top speed.
const MOTOR: [Sfx; 6] = [
    Sfx::Motor1,
    Sfx::Motor2,
    Sfx::Motor3,
    Sfx::Motor4,
    Sfx::Motor5,
    Sfx::Motor6,
];

/// The engine sound for a speed: one of six steps from crawl to top speed,
/// or the roar above top speed (only Boost goes there).
pub fn motor_for(speed: f32, crawl: f32, top: f32) -> Sfx {
    if speed > top + 1.0 {
        return Sfx::MotorRoar;
    }
    let share = ((speed - crawl) / (top - crawl).max(1.0)).clamp(0.0, 1.0);
    MOTOR[(share * (MOTOR.len() - 1) as f32).round() as usize]
}

/// What the Kestrel is doing this frame, as far as its sounds care.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Heard {
    pub speed: f32,
    /// Sideways speed, px/s.
    pub vx: f32,
    pub scraping: bool,
    /// A cone was knocked this frame.
    pub cone: bool,
    /// The Kestrel passed under a Relay this frame.
    pub relay: bool,
    /// A life was lost this frame.
    pub crashed: bool,
}

/// The speeds the sounds are measured against, from tuning.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Speeds {
    pub crawl: f32,
    pub top: f32,
    pub steer: f32,
}

impl Speeds {
    pub fn of(t: &DriverTuning) -> Self {
        Self {
            crawl: t.kestrel.crawl_speed,
            top: t.kestrel.top_speed,
            steer: t.kestrel.steer_speed,
        }
    }
}

/// The seconds until each steady sound is due again (0 or less: due now),
/// and what the Kestrel was last frame.
#[derive(Component, Clone, Debug, Default)]
pub struct KestrelSounds {
    engine: f32,
    scrape: f32,
    last: Option<Heard>,
}

/// Counts a beat down while `on`; the sound is due when it runs out. Off,
/// it rests at 0, so the sound comes at once when it starts again. A long
/// frame sends one burst, not a pile.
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

impl KestrelSounds {
    /// The sounds due this frame, `dt` seconds after the last.
    pub fn step(&mut self, now: Heard, speeds: Speeds, dt: f32) -> Vec<Sfx> {
        let mut due = Vec::new();
        if now.crashed {
            due.push(Sfx::ExplosionLarge);
        }
        // The Kestrel never stops, so the engine always runs.
        if beat(&mut self.engine, true, ENGINE_EVERY, dt) {
            due.push(motor_for(now.speed, speeds.crawl, speeds.top));
        }
        let hard = CHIRP_STEER_SHARE * speeds.steer;
        if let Some(last) = self.last
            && now.speed >= CHIRP_SPEED_SHARE * speeds.top
            && last.vx.abs() < hard
            && now.vx.abs() >= hard
        {
            due.push(Sfx::TyreChirp);
        }
        if beat(&mut self.scrape, now.scraping, SCRAPE_EVERY, dt) {
            due.push(Sfx::RailScrape);
        }
        if now.cone {
            due.push(Sfx::ConeKnock);
        }
        if now.relay {
            due.push(Sfx::RelayChime);
        }
        self.last = Some(now);
        due
    }
}

/// Whether the Kestrel passed under a Relay going from `before` to `after`
/// along the road. Going back (a lost life) passes none.
pub fn passed_relay(relays: &[f32], before: f32, after: f32) -> bool {
    relays.iter().any(|&r| before < r && r <= after)
}

/// Sends the Kestrel's sounds for this frame.
#[allow(clippy::too_many_arguments)]
pub(super) fn kestrel_sounds(
    time: Res<Time>,
    tuning: Res<Tuning>,
    road: Res<Road>,
    knocked: Query<&Cone, Changed<Cone>>,
    mut lost: MessageReader<LifeLost>,
    mut kestrel: Single<(&Kestrel, &Touching, &mut KestrelSounds)>,
    mut last_distance: Local<Option<f32>>,
    mut sfx: MessageWriter<PlaySfx>,
) {
    let (kestrel, touching, sounds) = &mut *kestrel;
    let car = &kestrel.0;
    let before = last_distance.unwrap_or(car.distance);
    *last_distance = Some(car.distance);
    let heard = Heard {
        speed: car.speed,
        vx: car.vx,
        scraping: touching.0.scraping,
        cone: knocked.iter().any(|c| c.knocked),
        relay: passed_relay(&road.relays, before, car.distance),
        crashed: lost.read().count() > 0,
    };
    let speeds = Speeds::of(&tuning.driver);
    for sound in sounds.step(heard, speeds, time.delta_secs()) {
        sfx.write(PlaySfx(sound));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const DT: f32 = 1.0 / 60.0;

    fn speeds() -> Speeds {
        Speeds::of(&DriverTuning::default())
    }

    fn cruising() -> Heard {
        Heard {
            speed: DriverTuning::default().kestrel.cruise_speed,
            ..Heard::default()
        }
    }

    /// Runs `seconds` of frames of `heard`, collecting every sound.
    fn run(sounds: &mut KestrelSounds, heard: Heard, seconds: f32) -> Vec<Sfx> {
        let mut all = Vec::new();
        for _ in 0..(seconds / DT).round() as usize {
            all.extend(sounds.step(heard, speeds(), DT));
        }
        all
    }

    fn count(all: &[Sfx], sfx: Sfx) -> usize {
        all.iter().filter(|s| **s == sfx).count()
    }

    #[test]
    fn the_engine_steps_up_with_speed_and_roars_past_top_speed() {
        let s = speeds();
        assert_eq!(motor_for(s.crawl, s.crawl, s.top), Sfx::Motor1);
        assert_eq!(motor_for(s.crawl - 30.0, s.crawl, s.top), Sfx::Motor1);
        assert_eq!(motor_for(s.top, s.crawl, s.top), Sfx::Motor6);
        let boost = DriverTuning::default().boost.speed;
        assert_eq!(motor_for(boost, s.crawl, s.top), Sfx::MotorRoar);
        // Every step is reached on the way from crawl to top, in order.
        let mut steps = Vec::new();
        for i in 0..=150 {
            let speed = s.crawl + (s.top - s.crawl) * i as f32 / 150.0;
            let m = motor_for(speed, s.crawl, s.top);
            if steps.last() != Some(&m) {
                steps.push(m);
            }
        }
        assert_eq!(steps, MOTOR);
        // Cruise speed sits in the lower middle.
        let cruise = DriverTuning::default().kestrel.cruise_speed;
        assert_eq!(motor_for(cruise, s.crawl, s.top), Sfx::Motor3);
    }

    #[test]
    fn the_engine_runs_on_its_beat_from_the_first_frame() {
        let mut sounds = KestrelSounds::default();
        assert_eq!(sounds.step(cruising(), speeds(), DT), [Sfx::Motor3]);
        let all = run(&mut sounds, cruising(), 1.0);
        assert!((9..=11).contains(&all.len()), "{all:?}");
        // A long frame sends one burst, not a pile.
        assert_eq!(sounds.step(cruising(), speeds(), 1.0).len(), 1);
        assert!(sounds.step(cruising(), speeds(), DT).is_empty());
    }

    #[test]
    fn the_tyres_chirp_on_a_hard_steer_at_top_speed_only() {
        let s = speeds();
        let flat_out = Heard {
            speed: s.top,
            ..Heard::default()
        };
        let steering = Heard {
            vx: s.steer,
            ..flat_out
        };
        let mut sounds = KestrelSounds::default();
        sounds.step(flat_out, s, DT);
        assert!(sounds.step(steering, s, DT).contains(&Sfx::TyreChirp));
        // Held: once, not every frame.
        assert_eq!(count(&run(&mut sounds, steering, 1.0), Sfx::TyreChirp), 0);
        // The other way: a fresh chirp once the steer has passed through.
        sounds.step(flat_out, s, DT);
        let other = Heard {
            vx: -s.steer,
            ..flat_out
        };
        assert!(sounds.step(other, s, DT).contains(&Sfx::TyreChirp));
        // At cruise speed the same steer is quiet.
        let mut sounds = KestrelSounds::default();
        sounds.step(cruising(), s, DT);
        let gentle = Heard {
            vx: s.steer,
            ..cruising()
        };
        assert!(!sounds.step(gentle, s, DT).contains(&Sfx::TyreChirp));
    }

    #[test]
    fn a_rail_scrapes_at_once_then_on_its_beat() {
        let mut sounds = KestrelSounds::default();
        sounds.step(cruising(), speeds(), DT);
        let scraping = Heard {
            scraping: true,
            ..cruising()
        };
        assert!(
            sounds
                .step(scraping, speeds(), DT)
                .contains(&Sfx::RailScrape)
        );
        let all = run(&mut sounds, scraping, 1.5);
        assert!((9..=11).contains(&count(&all, Sfx::RailScrape)), "{all:?}");
        assert_eq!(
            count(&run(&mut sounds, cruising(), 1.0), Sfx::RailScrape),
            0
        );
    }

    #[test]
    fn cones_relays_and_crashes_sound_once_each() {
        let mut sounds = KestrelSounds::default();
        sounds.step(cruising(), speeds(), DT);
        let events = Heard {
            cone: true,
            relay: true,
            crashed: true,
            ..cruising()
        };
        let due = sounds.step(events, speeds(), DT);
        for sfx in [Sfx::ConeKnock, Sfx::RelayChime, Sfx::ExplosionLarge] {
            assert_eq!(count(&due, sfx), 1, "{sfx:?} in {due:?}");
        }
        let due = sounds.step(cruising(), speeds(), DT);
        assert!(due.is_empty(), "{due:?}");
    }

    #[test]
    fn a_relay_is_passed_going_forward_only() {
        let relays = [100.0, 500.0];
        assert!(passed_relay(&relays, 98.0, 102.0));
        assert!(passed_relay(&relays, 99.0, 100.0));
        assert!(!passed_relay(&relays, 100.0, 104.0));
        assert!(!passed_relay(&relays, 200.0, 300.0));
        // Back to a Restart Point after a lost life: no chime.
        assert!(!passed_relay(&relays, 600.0, 110.0));
    }
}
