//! Breakers and the surge, the turn of the tables
//! (`docs/cabinets/2-maze.md`, "Breakers"). Running over a Breaker throws
//! it and starts a surge; a second one during a surge restarts its clock
//! and the earthing count carries on. A lost life or the maze's clear ends
//! it. The [`Surge`] resource is declared with the hunters, which it
//! grounds ([`Pack::ground`]); `play::earth_hunters` earths them.

use bevy::prelude::*;

use super::hunters::{Pack, Surge};
use super::power::PowerUps;
use super::station::{Phase, Station};
use crate::audio::maze::SurgeCue;
use crate::audio::{PlaySfx, Sfx};
use crate::cabinets::ScoreGained;
use crate::kit::StageRestarted;
use crate::tuning::Tuning;

impl Surge {
    /// A Breaker thrown: a surge of `seconds` starts, or the running one
    /// starts its clock again and keeps its count.
    pub fn throw(&mut self, seconds: f32) {
        if !self.is_on() {
            self.earthed = 0;
        }
        self.left = seconds;
    }

    /// Runs the clock; true on the frame the surge runs out.
    pub fn tick(&mut self, dt: f32) -> bool {
        if !self.is_on() {
            return false;
        }
        self.left = (self.left - dt).max(0.0);
        !self.is_on()
    }

    /// Ends the surge at once (a lost life, the maze's clear).
    pub fn end(&mut self) {
        *self = Self::default();
    }

    /// A grounded hunter earthed: its place in this surge's count (1, 2,
    /// 3, ...) and its points, `per` times the place.
    pub fn earth(&mut self, per: u64) -> (u32, u64) {
        self.earthed += 1;
        (self.earthed, per * self.earthed as u64)
    }

    /// The surge's last `warn` seconds, when the grounded hunters' veins
    /// flicker back to Volt and the loop speeds up.
    pub fn ending(&self, warn: f32) -> bool {
        self.is_on() && self.left <= warn
    }

    /// How full the strip's surge bar is, for a surge `full` seconds long.
    pub fn bar(&self, full: f32) -> f32 {
        (self.left / full.max(f32::EPSILON)).clamp(0.0, 1.0)
    }
}

/// How long a surge lasts in the current maze, with Long surge.
pub fn surge_seconds(station: &Station, power: PowerUps, t: &Tuning) -> f32 {
    power.surge_seconds(station.maze().surge_seconds, &t.maze.power_ups)
}

/// The Hero throws the Breakers it reaches: 50 points and a surge.
pub(super) fn throw_breakers(
    tuning: Res<Tuning>,
    power: Res<PowerUps>,
    mut station: ResMut<Station>,
    mut surge: ResMut<Surge>,
    mut pack: ResMut<Pack>,
    mut score: MessageWriter<ScoreGained>,
    mut sfx: MessageWriter<PlaySfx>,
) {
    if station.arrivals.is_empty() {
        return;
    }
    let seconds = surge_seconds(&station, *power, &tuning);
    let Station {
        mazes,
        index,
        arrivals,
        ..
    } = &mut *station;
    let maze = &mut mazes[*index];
    for at in arrivals.iter() {
        let Some(i) = maze.breakers.iter().position(|b| b == at) else {
            continue;
        };
        maze.breakers.remove(i);
        surge.throw(seconds);
        if pack.maze_index == *index {
            pack.ground();
        }
        score.write(ScoreGained(tuning.maze.score.breaker));
        sfx.write(PlaySfx(Sfx::BreakerThrow));
    }
}

/// Runs the surge's clock while the maze runs (the hunters hunt again when
/// it runs out), ends it as the maze clears, and keeps the surge loop's
/// cue in step.
pub(super) fn run_surge(
    time: Res<Time>,
    tuning: Res<Tuning>,
    station: Res<Station>,
    mut surge: ResMut<Surge>,
    mut pack: ResMut<Pack>,
    mut cue: ResMut<SurgeCue>,
) {
    if station.phase != Phase::Play {
        if surge.is_on() {
            surge.end();
        }
    } else if station.is_running()
        && surge.tick(time.delta_secs())
        && pack.maze_index == station.index
    {
        pack.unground();
    }
    cue.set_if_neq(SurgeCue::of(surge.left, tuning.maze.surge.warn_seconds));
}

/// A lost life ends the surge.
pub(super) fn end_on_restart(
    mut restarted: MessageReader<StageRestarted>,
    mut surge: ResMut<Surge>,
) {
    if restarted.read().last().is_some() {
        surge.end();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_breaker_starts_a_surge_that_runs_out() {
        let mut s = Surge::default();
        s.throw(6.0);
        assert!(s.is_on());
        assert!(!s.tick(5.0));
        assert!(s.ending(1.5));
        assert!(s.tick(1.0), "ran out this frame");
        assert!(!s.is_on());
        assert!(!s.tick(1.0), "only once");
    }

    #[test]
    fn earthing_scores_by_place_and_a_second_breaker_keeps_the_count() {
        let mut s = Surge::default();
        s.throw(6.0);
        assert_eq!(s.earth(300), (1, 300));
        assert_eq!(s.earth(300), (2, 600));
        s.tick(4.0);
        s.throw(6.0);
        assert_eq!(s.left, 6.0, "the clock starts again");
        assert_eq!(s.earth(300), (3, 900));
        assert_eq!(s.earth(300), (4, 1200));
        s.tick(6.0);
        s.throw(6.0);
        assert_eq!(s.earth(300), (1, 300), "a new surge counts afresh");
    }

    #[test]
    fn the_bar_empties_over_the_surge() {
        let mut s = Surge::default();
        assert_eq!(s.bar(6.0), 0.0);
        s.throw(6.0);
        assert_eq!(s.bar(6.0), 1.0);
        s.tick(3.0);
        assert_eq!(s.bar(6.0), 0.5);
        s.end();
        assert_eq!(s, Surge::default());
    }
}
