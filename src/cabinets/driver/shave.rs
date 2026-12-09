//! Shaves (docs/cabinets/2-driver.md, "Shaves"): passing something fast
//! and close, and the chain they build.
//!
//! Anything that can be Shaved carries a [`ShaveTarget`] and a
//! [`ShaveWatch`] beside its [`RoadPos`]: traffic here, and the Static's
//! cars and hazards in slice C (`double` for those). The pass counts on the
//! frame the Kestrel's centre goes by the target's.
//!
//! [`Chain`] is free of Bevy. A bump, a scrape or a cone breaks it; those
//! call [`Chain::break_off`] where they happen.

use bevy::prelude::*;

use super::RoadPos;
use super::boost::Boost;
use super::drive::Car;
use super::kestrel::{Kestrel, Touching};
use super::tuning::DriverTuning;
use crate::audio::{PlaySfx, Sfx};
use crate::cabinets::ScoreGained;
use crate::kit::StageRestarted;
use crate::tuning::Tuning;

/// Something the Kestrel can Shave.
#[derive(Component, Clone, Copy, Debug, PartialEq)]
pub struct ShaveTarget {
    /// Half its hitbox's width.
    pub half_width: f32,
    /// Shaving it scores double (Haulers and the Static).
    pub double: bool,
}

/// Which side of the target the Kestrel's centre was on last frame: `None`
/// until it has been seen once.
#[derive(Component, Clone, Copy, Debug, Default, PartialEq)]
pub struct ShaveWatch {
    behind: Option<bool>,
}

impl ShaveWatch {
    /// Whether the Kestrel's centre went by the target's this frame.
    pub fn passed(&mut self, kestrel_distance: f32, target_distance: f32) -> bool {
        let behind = kestrel_distance < target_distance;
        let passed = self.behind == Some(true) && !behind;
        self.behind = Some(behind);
        passed
    }
}

/// Whether a pass is a Shave: fast enough, and a side gap between the two
/// hitboxes of at most `shave.max_gap` (touching is contact, not a Shave).
pub fn is_shave(car: &Car, target_x: f32, target: ShaveTarget, t: &DriverTuning) -> bool {
    let (hw, _) = Car::half_size(t);
    let gap = (car.x - target_x).abs() - hw - target.half_width;
    car.speed >= t.shave.min_speed && (0.0..=t.shave.max_gap).contains(&gap)
}

/// The Shave chain: its count (0 when there is none) and the seconds left
/// to Shave again before it ends.
#[derive(Resource, Clone, Copy, Debug, Default, PartialEq)]
pub struct Chain {
    pub count: u32,
    pub left: f32,
}

impl Chain {
    /// A Shave: the chain rises by one, up to `shave.max_chain`. Returns the
    /// points it scores.
    pub fn shave(&mut self, double: bool, t: &DriverTuning) -> u64 {
        self.count = (self.count + 1).min(t.shave.max_chain.max(1));
        self.left = t.shave.chain_seconds;
        t.score.shave * self.count as u64 * if double { 2 } else { 1 }
    }

    pub fn tick(&mut self, dt: f32) {
        self.left -= dt;
        if self.left <= 0.0 {
            self.break_off();
        }
    }

    /// A bump, a scrape or a cone: the chain ends.
    pub fn break_off(&mut self) {
        *self = Self::default();
    }
}

/// The whoosh for a chain of `count`.
pub fn shave_sfx(count: u32) -> Sfx {
    match count {
        0 | 1 => Sfx::Shave1,
        2 => Sfx::Shave2,
        3 => Sfx::Shave3,
        _ => Sfx::Shave4,
    }
}

/// Counts the Shaves this frame, and runs the chain down. A scrape breaks
/// it. Runs after the Kestrel and the traffic have moved.
#[allow(clippy::too_many_arguments)]
pub(super) fn shaves(
    time: Res<Time>,
    tuning: Res<Tuning>,
    kestrel: Single<(&Kestrel, &Touching)>,
    mut targets: Query<(&RoadPos, &ShaveTarget, &mut ShaveWatch)>,
    mut chain: ResMut<Chain>,
    mut boost: ResMut<Boost>,
    mut score: MessageWriter<ScoreGained>,
    mut shaved: MessageWriter<super::hud::Shaved>,
    mut sfx: MessageWriter<PlaySfx>,
) {
    let t = &tuning.driver;
    let (kestrel, touching) = *kestrel;
    let car = &kestrel.0;
    chain.tick(time.delta_secs());
    if touching.0.scraping {
        chain.break_off();
    }
    for (pos, target, mut watch) in &mut targets {
        if !watch.passed(car.distance, pos.distance) || !is_shave(car, pos.x, *target, t) {
            continue;
        }
        let points = chain.shave(target.double, t);
        score.write(ScoreGained(points));
        shaved.write(super::hud::Shaved {
            chain: chain.count,
            points,
            side: pos.x - car.x,
        });
        sfx.write(PlaySfx(shave_sfx(chain.count)));
        if boost.charge(t.boost.shave_charge) {
            sfx.write(PlaySfx(Sfx::CellCharged));
        }
    }
}

/// A lost life ends the chain.
pub(super) fn reset_after_restart(
    mut restarted: MessageReader<StageRestarted>,
    mut chain: ResMut<Chain>,
) {
    if restarted.read().count() > 0 {
        chain.break_off();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn car(x: f32, speed: f32) -> Car {
        Car {
            distance: 0.0,
            x,
            vx: 0.0,
            speed,
            screen_y: 0.0,
        }
    }

    const RUNABOUT: ShaveTarget = ShaveTarget {
        half_width: 3.0,
        double: false,
    };

    #[test]
    fn a_shave_is_fast_and_within_six_px() {
        let t = DriverTuning::default();
        // Kestrel half-width 4, Runabout 3: centres 7 apart touch.
        assert!(is_shave(&car(13.0, 160.0), 0.0, RUNABOUT, &t));
        assert!(is_shave(&car(-7.5, 200.0), 0.0, RUNABOUT, &t));
        assert!(!is_shave(&car(13.5, 200.0), 0.0, RUNABOUT, &t), "too wide");
        assert!(!is_shave(&car(10.0, 159.0), 0.0, RUNABOUT, &t), "too slow");
        assert!(!is_shave(&car(6.0, 200.0), 0.0, RUNABOUT, &t), "touching");
    }

    #[test]
    fn the_pass_counts_once_when_the_centres_cross() {
        let mut w = ShaveWatch::default();
        assert!(!w.passed(100.0, 50.0), "first seen already ahead");
        let mut w = ShaveWatch::default();
        assert!(!w.passed(40.0, 50.0));
        assert!(!w.passed(49.0, 50.0));
        assert!(w.passed(51.0, 50.0));
        assert!(!w.passed(60.0, 50.0));
    }

    #[test]
    fn the_chain_climbs_to_four_and_scores_by_it() {
        let t = DriverTuning::default();
        let mut c = Chain::default();
        let points: Vec<u64> = (0..5).map(|_| c.shave(false, &t)).collect();
        assert_eq!(points, [50, 100, 150, 200, 200]);
        assert_eq!(c.shave(true, &t), 400, "a Hauler at ×4");
    }

    #[test]
    fn the_chain_ends_two_seconds_after_the_last_shave() {
        let t = DriverTuning::default();
        let mut c = Chain::default();
        c.shave(false, &t);
        c.tick(1.9);
        assert_eq!(c.shave(false, &t), 100);
        c.tick(2.01);
        assert_eq!(c.count, 0);
        assert_eq!(c.shave(false, &t), 50);
    }

    #[test]
    fn the_whoosh_rises_with_the_chain() {
        let sounds: Vec<Sfx> = (1..=5).map(shave_sfx).collect();
        assert_eq!(
            sounds,
            [
                Sfx::Shave1,
                Sfx::Shave2,
                Sfx::Shave3,
                Sfx::Shave4,
                Sfx::Shave4
            ]
        );
    }
}
