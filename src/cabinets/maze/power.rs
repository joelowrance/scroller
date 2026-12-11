//! The maze's Power-up capsule and the Hero's Power-ups
//! (`docs/cabinets/2-maze.md`, "Power-ups"): Fleet (F), Long surge (L) and
//! the Shield (S). Each maze has one capsule, which appears on its `P` tile
//! once half its Nodes are out, stays a while, blinks, and goes.
//!
//! The state lives in `Session.power_ups` as JSON, as in the other
//! Cabinets: `{ "fleet": 0, "long_surge": 0, "shield": false }`.

use bevy::prelude::*;
use serde::{Deserialize, Serialize};

use super::doors::hero_cells;
use super::hunters::Pack;
use super::station::Station;
use super::tuning::{MazeTuning, PowerUpTuning};
use crate::audio::{PlaySfx, Sfx};
use crate::cabinets::ScoreGained;
use crate::kit::{Hero, Shield, ShieldAbsorbed};
use crate::run::Session;
use crate::screens::hud::{PowerUpReadout, PowerUpSlot};
use crate::tuning::Tuning;

/// Everything the Hero has taken this Cabinet.
///
/// Unknown keys make the whole state unreadable, so it reads as fresh: a
/// Save from HEADLONG, the Cabinet 2 this replaces, must not pass anything
/// on.
#[derive(Resource, Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct PowerUps {
    pub fleet: u32,
    pub long_surge: u32,
    pub shield: bool,
}

/// What taking a capsule did.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Collected {
    Upgraded,
    /// It was already at its max: points instead.
    Maxed,
}

impl PowerUps {
    /// Reads `Session.power_ups`. Null (a new Cabinet) or anything
    /// unreadable gives the fresh state; what is read is clamped.
    pub fn from_session(value: &serde_json::Value, t: &PowerUpTuning) -> Self {
        let read: Self = serde_json::from_value(value.clone()).unwrap_or_default();
        Self {
            fleet: read.fleet.min(t.fleet_max_steps),
            long_surge: read.long_surge.min(t.long_surge_max_steps),
            shield: read.shield,
        }
    }

    pub fn to_json(self) -> serde_json::Value {
        serde_json::to_value(self).expect("PowerUps always serializes")
    }

    /// Takes the Power-up with this capsule letter.
    pub fn collect(&mut self, letter: char, t: &PowerUpTuning) -> Collected {
        let raised = match letter {
            'F' if self.fleet < t.fleet_max_steps => {
                self.fleet += 1;
                true
            }
            'L' if self.long_surge < t.long_surge_max_steps => {
                self.long_surge += 1;
                true
            }
            'S' => !std::mem::replace(&mut self.shield, true),
            _ => false,
        };
        if raised {
            Collected::Upgraded
        } else {
            Collected::Maxed
        }
    }

    /// The Hero's run speed, with Fleet.
    pub fn run_speed(self, t: &MazeTuning) -> f32 {
        t.hero.speed + self.fleet as f32 * t.power_ups.fleet_step
    }

    /// A surge's length in a maze whose surge is `base` seconds, with Long
    /// surge.
    pub fn surge_seconds(self, base: f32, t: &PowerUpTuning) -> f32 {
        base + self.long_surge as f32 * t.long_surge_step
    }

    /// The HUD's Power-up readout, in capsule order.
    pub fn readout(&self, t: &PowerUpTuning) -> PowerUpReadout {
        PowerUpReadout(vec![
            PowerUpSlot::levels('F', self.fleet, t.fleet_max_steps),
            PowerUpSlot::levels('L', self.long_surge, t.long_surge_max_steps),
            PowerUpSlot::flag('S', self.shield),
        ])
    }
}

/// The chirp for taking the Power-up with this letter.
pub fn chirp(letter: char) -> Sfx {
    match letter {
        'F' => Sfx::PowerUpSpeed,
        'L' => Sfx::PowerUpSurge,
        _ => Sfx::PowerUpShield,
    }
}

/// A maze's capsule.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Capsule {
    /// Not yet: under half the maze's Nodes are out.
    Waiting,
    /// On the `P` tile, for `left` more seconds.
    Out { left: f32 },
    /// Taken, or it timed out.
    Gone,
}

/// Something the capsule did.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CapsuleCue {
    Appeared,
    Taken,
}

impl Capsule {
    /// Runs the capsule for `dt` seconds of a maze with `out` of `total`
    /// Nodes out, the Hero's centre nearest `hero`.
    pub fn tick(
        &mut self,
        dt: f32,
        out: u32,
        total: u32,
        hero: IVec2,
        spot: IVec2,
        seconds: f32,
    ) -> Option<CapsuleCue> {
        match *self {
            Capsule::Waiting if out * 2 >= total => {
                *self = Capsule::Out { left: seconds };
                Some(CapsuleCue::Appeared)
            }
            Capsule::Out { .. } if hero == spot => {
                *self = Capsule::Gone;
                Some(CapsuleCue::Taken)
            }
            Capsule::Out { left } => {
                *self = if left - dt > 0.0 {
                    Capsule::Out { left: left - dt }
                } else {
                    Capsule::Gone
                };
                None
            }
            _ => None,
        }
    }

    /// Whether it is drawn this frame: it blinks for its last
    /// `blink_seconds`.
    pub fn shown(&self, blink_seconds: f32) -> bool {
        match *self {
            Capsule::Out { left } if left <= blink_seconds => {
                ((left * 8.0) as u32).is_multiple_of(2)
            }
            Capsule::Out { .. } => true,
            _ => false,
        }
    }
}

/// The capsule appears, times out, or is taken: a Power-up, or 1,000
/// points when that one is already at its max.
pub(super) fn run_capsule(
    time: Res<Time>,
    tuning: Res<Tuning>,
    mut station: ResMut<Station>,
    mut power: ResMut<PowerUps>,
    mut score: MessageWriter<ScoreGained>,
    mut sfx: MessageWriter<PlaySfx>,
) {
    if !station.is_running() {
        return;
    }
    let t = &tuning.maze;
    let (_, near) = hero_cells(&station);
    let maze = station.maze();
    let (out, total, spot, letter) = (
        maze.nodes_out(),
        maze.nodes_total,
        maze.capsule_spot,
        maze.capsule,
    );
    let cue = station
        .capsule
        .tick(time.delta_secs(), out, total, near, spot, t.capsule.seconds);
    match cue {
        Some(CapsuleCue::Appeared) => {
            sfx.write(PlaySfx(Sfx::CapsuleAppear));
        }
        Some(CapsuleCue::Taken) => match power.collect(letter, &t.power_ups) {
            Collected::Upgraded => {
                sfx.write(PlaySfx(chirp(letter)));
            }
            Collected::Maxed => {
                score.write(ScoreGained(t.score.maxed_power_up));
                sfx.write(PlaySfx(Sfx::Medal));
            }
        },
        None => {}
    }
}

/// Keeps `Session.power_ups` up to date, so a Save at the Stage clear
/// records them, and the HUD's readout in step.
pub(super) fn save_power_ups(
    power: Res<PowerUps>,
    tuning: Res<Tuning>,
    mut session: ResMut<Session>,
    readout: Option<ResMut<PowerUpReadout>>,
) {
    if power.is_changed() {
        session.power_ups = power.to_json();
        if let Some(mut readout) = readout {
            readout.set_if_neq(power.readout(&tuning.maze.power_ups));
        }
    }
}

/// The kit's Shield holds a charge while the Hero has the S Power-up, and
/// the Hero blinks for `shield_blink_seconds` after it breaks.
pub(super) fn sync_shield(
    tuning: Res<Tuning>,
    power: Res<PowerUps>,
    mut shield: Single<&mut Shield, With<Hero>>,
) {
    let want = Shield {
        charges: power.shield as u32,
        invulnerable_seconds: tuning.maze.power_ups.shield_blink_seconds,
    };
    if shield.charges != want.charges || shield.invulnerable_seconds != want.invulnerable_seconds {
        **shield = want;
    }
}

/// The Shield absorbed a hunter's touch: it is spent, with its break, and
/// the hunter that touched the Hero goes home as if earthed, for no score.
pub(super) fn shield_broke(
    tuning: Res<Tuning>,
    station: Res<Station>,
    mut absorbed: MessageReader<ShieldAbsorbed>,
    mut power: ResMut<PowerUps>,
    mut pack: ResMut<Pack>,
    mut sfx: MessageWriter<PlaySfx>,
) {
    if absorbed.read().count() == 0 {
        return;
    }
    power.shield = false;
    sfx.write(PlaySfx(Sfx::ShieldBreak));
    if pack.maze_index == station.index
        && let Some(i) = pack.touching(station.runner.position(), &tuning.maze)
    {
        pack.earth(i, &tuning.maze);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn t() -> PowerUpTuning {
        PowerUpTuning::default()
    }

    #[test]
    fn fleet_and_long_surge_cap_at_two_and_the_shield_at_one() {
        let mut p = PowerUps::default();
        assert_eq!(p.collect('F', &t()), Collected::Upgraded);
        assert_eq!(p.collect('F', &t()), Collected::Upgraded);
        assert_eq!(p.collect('F', &t()), Collected::Maxed);
        assert_eq!(p.collect('L', &t()), Collected::Upgraded);
        assert_eq!(p.collect('S', &t()), Collected::Upgraded);
        assert_eq!(p.collect('S', &t()), Collected::Maxed);
        assert_eq!(
            p,
            PowerUps {
                fleet: 2,
                long_surge: 1,
                shield: true
            }
        );
    }

    #[test]
    fn fleet_runs_faster_and_long_surge_lasts_longer() {
        let m = MazeTuning::default();
        let p = PowerUps {
            fleet: 2,
            long_surge: 2,
            shield: false,
        };
        assert_eq!(p.run_speed(&m), 68.0);
        assert_eq!(PowerUps::default().run_speed(&m), 60.0);
        assert_eq!(p.surge_seconds(5.0, &t()), 8.0);
    }

    #[test]
    fn the_session_round_trips_and_is_clamped() {
        let p = PowerUps {
            fleet: 1,
            long_surge: 2,
            shield: true,
        };
        assert_eq!(PowerUps::from_session(&p.to_json(), &t()), p);
        assert_eq!(
            PowerUps::from_session(&serde_json::Value::Null, &t()),
            PowerUps::default()
        );
        let wild = serde_json::json!({ "fleet": 9, "long_surge": 9 });
        let read = PowerUps::from_session(&wild, &t());
        assert_eq!((read.fleet, read.long_surge), (2, 2));
        // HEADLONG's state reads as fresh.
        let other = serde_json::json!({ "cells": 3, "shield": true });
        assert_eq!(PowerUps::from_session(&other, &t()), PowerUps::default());
    }

    #[test]
    fn the_capsule_appears_at_half_the_nodes_and_times_out() {
        let (spot, away) = (IVec2::new(5, 5), IVec2::new(1, 1));
        let mut c = Capsule::Waiting;
        assert_eq!(c.tick(0.1, 49, 100, away, spot, 10.0), None);
        assert_eq!(
            c.tick(0.1, 50, 100, away, spot, 10.0),
            Some(CapsuleCue::Appeared)
        );
        assert!(c.shown(2.0));
        c.tick(8.5, 60, 100, away, spot, 10.0);
        assert!(matches!(c, Capsule::Out { .. }));
        let blinks: Vec<bool> = (0..8)
            .map(|_| {
                c.tick(0.0625, 60, 100, away, spot, 10.0);
                c.shown(2.0)
            })
            .collect();
        assert!(blinks.contains(&true) && blinks.contains(&false), "blinks");
        c.tick(2.0, 60, 100, away, spot, 10.0);
        assert_eq!(c, Capsule::Gone);
        assert_eq!(c.tick(0.1, 100, 100, spot, spot, 10.0), None, "once");
    }

    #[test]
    fn the_hero_takes_the_capsule_by_reaching_its_tile() {
        let spot = IVec2::new(5, 5);
        let mut c = Capsule::Out { left: 5.0 };
        assert_eq!(
            c.tick(0.1, 60, 100, spot, spot, 10.0),
            Some(CapsuleCue::Taken)
        );
        assert_eq!(c, Capsule::Gone);
    }

    #[test]
    fn the_readout_shows_f_l_and_s() {
        let p = PowerUps {
            fleet: 1,
            long_surge: 0,
            shield: true,
        };
        assert_eq!(
            p.readout(&t()),
            PowerUpReadout(vec![
                PowerUpSlot::levels('F', 1, 2),
                PowerUpSlot::levels('L', 0, 2),
                PowerUpSlot::flag('S', true),
            ])
        );
    }
}
