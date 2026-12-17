//! The Chain (`docs/cabinets/2-maze.md`, "The Chain"): a score multiplier
//! that climbs while the Hero keeps putting Nodes out and killing, and
//! drops to ×1 when its window runs out, a life is lost or the maze clears.
//!
//! [`Chain`] is plain data; [`run_chain`] ticks it in play. The scoring
//! path multiplies with [`Chain::points`] and feeds it with
//! [`Chain::on_node`] and [`Chain::on_kill`].

use bevy::prelude::*;

use super::station::{Phase, Station};
use super::tuning::ChainTuning;
#[cfg(test)]
use super::tuning::MazeTuning;
use crate::audio::{PlaySfx, Sfx};
use crate::cabinets::LifeLost;

/// A break from this multiplier or higher buzzes (doc: "Sound and music").
const LOUD_BREAK_FROM: u32 = 3;

/// The Chain underway in the current maze.
#[derive(Resource, Clone, Debug, PartialEq)]
pub struct Chain {
    multiplier: u32,
    /// Nodes taken toward the next step.
    nodes: u32,
    /// Seconds left in the window; 0 when nothing has fed it yet.
    left: f32,
}

impl Default for Chain {
    fn default() -> Self {
        Self {
            multiplier: 1,
            nodes: 0,
            left: 0.0,
        }
    }
}

impl Chain {
    /// ×1 to ×`max`.
    pub fn multiplier(&self) -> u32 {
        self.multiplier
    }

    /// `base` points scored now, multiplied by the Chain.
    pub fn points(&self, base: u64) -> u64 {
        base * u64::from(self.multiplier)
    }

    /// The share of the window left, 0 to 1, for the strip's bar.
    pub fn window_left(&self, t: &ChainTuning) -> f32 {
        (self.left / t.window_seconds.max(f32::EPSILON)).clamp(0.0, 1.0)
    }

    /// A Node went out (score it first, with [`Chain::points`]): the window
    /// refreshes, and every `nodes_per_step`th Node steps the Chain up.
    /// Returns whether it stepped up.
    pub fn on_node(&mut self, t: &ChainTuning) -> bool {
        self.left = t.window_seconds;
        self.nodes += 1;
        if self.nodes < t.nodes_per_step.max(1) {
            return false;
        }
        self.nodes = 0;
        self.step_up(1, t)
    }

    /// A hunter was killed (score it first, with [`Chain::points`]): the
    /// window refreshes and the Chain climbs `kill_steps`. Returns whether
    /// it stepped up.
    pub fn on_kill(&mut self, t: &ChainTuning) -> bool {
        self.left = t.window_seconds;
        self.step_up(t.kill_steps, t)
    }

    fn step_up(&mut self, steps: u32, t: &ChainTuning) -> bool {
        let before = self.multiplier;
        self.multiplier = (self.multiplier + steps).min(t.max.max(1));
        self.multiplier > before
    }

    /// Runs the window down. When it runs out the Chain drops to ×1;
    /// returns the multiplier it broke from.
    pub fn tick(&mut self, dt: f32) -> Option<u32> {
        if self.left <= 0.0 {
            return None;
        }
        self.left -= dt;
        if self.left > 0.0 {
            return None;
        }
        let from = self.multiplier;
        self.end();
        Some(from)
    }

    /// Back to ×1 with nothing toward the next step: a lost life, a clear.
    pub fn end(&mut self) {
        *self = Self::default();
    }
}

/// Runs the window down while the maze runs, and ends the Chain on a lost
/// life or a clear. A break from ×3 or more buzzes.
pub(super) fn run_chain(
    time: Res<Time>,
    station: Res<Station>,
    mut lost: MessageReader<LifeLost>,
    mut chain: ResMut<Chain>,
    mut sfx: MessageWriter<PlaySfx>,
) {
    if lost.read().count() > 0 || station.phase != Phase::Play {
        if *chain != Chain::default() {
            chain.end();
        }
        return;
    }
    if !station.is_running() {
        return;
    }
    if let Some(from) = chain.tick(time.delta_secs())
        && from >= LOUD_BREAK_FROM
    {
        sfx.write(PlaySfx(Sfx::ChainBreak));
    }
}

/// What a maze's `nodes` Nodes pay taken in one unbroken Chain, from ×1:
/// the balance figure's Nodes.
#[cfg(test)]
pub fn unbroken_nodes_points(nodes: u32, t: &MazeTuning) -> u64 {
    let mut chain = Chain::default();
    (0..nodes)
        .map(|_| {
            let p = chain.points(t.score.node);
            chain.on_node(&t.chain);
            p
        })
        .sum()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn t() -> ChainTuning {
        ChainTuning::default()
    }

    #[test]
    fn it_starts_at_x1_and_climbs_a_step_every_12_nodes() {
        let t = t();
        let mut c = Chain::default();
        assert_eq!(c.multiplier(), 1);
        for _ in 0..11 {
            assert!(!c.on_node(&t));
        }
        assert_eq!(c.points(10), 10, "the 12th Node still scores at ×1");
        assert!(c.on_node(&t), "the 12th steps up");
        assert_eq!(c.multiplier(), 2);
        assert_eq!(c.points(10), 20);
    }

    #[test]
    fn a_kill_steps_it_up_and_it_stops_at_x8() {
        let t = t();
        let mut c = Chain::default();
        for m in 2..=8 {
            assert!(c.on_kill(&t));
            assert_eq!(c.multiplier(), m);
        }
        assert!(!c.on_kill(&t), "no step past ×8");
        assert_eq!(c.multiplier(), 8);
        assert_eq!(c.points(50), 400);
    }

    #[test]
    fn every_node_or_kill_refreshes_the_window() {
        let t = t();
        let mut c = Chain::default();
        c.on_kill(&t);
        assert_eq!(c.tick(1.0), None);
        c.on_node(&t);
        assert_eq!(c.window_left(&t), 1.0);
        assert_eq!(c.tick(1.0), None, "1.0 s of a fresh 1.2 s window");
        assert_eq!(c.multiplier(), 2);
    }

    #[test]
    fn when_the_window_runs_out_it_drops_straight_to_x1() {
        let t = t();
        let mut c = Chain::default();
        c.on_kill(&t);
        c.on_kill(&t);
        for _ in 0..5 {
            c.on_node(&t);
        }
        assert_eq!(c.tick(t.window_seconds + 0.01), Some(3));
        assert_eq!(c, Chain::default(), "×1, and the Nodes toward a step gone");
        assert_eq!(c.tick(5.0), None, "an idle ×1 Chain doesn't break again");
    }

    #[test]
    fn the_end_drops_it_to_x1() {
        let t = t();
        let mut c = Chain::default();
        c.on_kill(&t);
        c.end();
        assert_eq!(c.multiplier(), 1);
        assert_eq!(c.window_left(&t), 0.0);
    }

    #[test]
    fn an_unbroken_maze_of_nodes_climbs_the_steps() {
        let t = MazeTuning::default();
        // 12 at ×1, 12 at ×2, 1 at ×3, at 10 a Node.
        assert_eq!(unbroken_nodes_points(25, &t), 120 + 240 + 30);
    }
}
