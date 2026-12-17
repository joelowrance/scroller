//! The maze chase's music cues and stepped sounds (`docs/cabinets/2-maze.md`,
//! "Sound and music"). Each sound is sent where its event happens in
//! `cabinets/maze/`; this file holds what the senders need, free of Bevy
//! where it can be:
//!
//! - [`MazeMusic`]: while the maze's Stage runs, it tells the Stage music
//!   (`stage_music.rs`) when the Stage switches to its run-out song
//!   (`PumphallRun` or `SumpsRun`): at MELTDOWN, as [`run_out`] says.
//! - [`pressure_tempo`]: how fast the Stage song plays at each Pressure
//!   step (set as `MusicTempo`), and [`tempos_to_prepare`], the renderings
//!   that needs, made as the Stage starts.
//! - [`node_click`], [`kill_burst`] and [`pressure_stinger`]: the stepped
//!   sounds.

use bevy::prelude::*;

use super::stage_music::stage_song;
use super::{Sfx, Song};

/// The Pressure step that plays the run-out song: MELTDOWN, the last.
pub const MELTDOWN: usize = 3;

/// Inserted by the maze chase when its Stage starts and removed when it
/// ends. `run_out` is the Stage's run-out ([`run_out`]): Cabinet 2 has no
/// scroll, so its Pressure decides the run-out instead of the scroll left.
#[derive(Resource, Default, Clone, Copy, PartialEq, Eq, Debug)]
pub struct MazeMusic {
    pub run_out: bool,
}

/// Whether the run-out song plays at Pressure `step`: from MELTDOWN on, in
/// every maze of either Stage. A new maze starts back at step 0, so its
/// Stage song comes back; a lost life keeps the Pressure, so the run-out
/// stays.
pub fn run_out(step: usize) -> bool {
    step >= MELTDOWN
}

/// The Node clicks, lowest first.
const CLICKS: [Sfx; 10] = [
    Sfx::NodeClick1,
    Sfx::NodeClick2,
    Sfx::NodeClick3,
    Sfx::NodeClick4,
    Sfx::NodeClick5,
    Sfx::NodeClick6,
    Sfx::NodeClick7,
    Sfx::NodeClick8,
    Sfx::NodeClick9,
    Sfx::NodeClick10,
];

/// The click for the `out`th Node of a maze's `total` going out (1-based,
/// counting this one): one step up for every tenth of the maze cleared, so
/// the first tenth clicks lowest and the last tenth highest.
pub fn node_click(out: u32, total: u32) -> Sfx {
    let total = total.max(1);
    let done = out.clamp(1, total) - 1;
    CLICKS[(done as usize * CLICKS.len()) / total as usize]
}

/// The kill bursts, lowest first: one per step of the Chain.
const KILLS: [Sfx; 8] = [
    Sfx::Kill1,
    Sfx::Kill2,
    Sfx::Kill3,
    Sfx::Kill4,
    Sfx::Kill5,
    Sfx::Kill6,
    Sfx::Kill7,
    Sfx::Kill8,
];

/// The burst for a hunter killed with the Chain at `multiplier` (×1 to ×8):
/// it rises a step for each, and holds at the top past ×8.
pub fn kill_burst(multiplier: u32) -> Sfx {
    KILLS[(multiplier.clamp(1, KILLS.len() as u32) - 1) as usize]
}

/// The stinger over the klaxon as Pressure `step` starts (1 ALARM, 2
/// LOCKDOWN, 3 MELTDOWN). Step 0 has none.
pub fn pressure_stinger(step: usize) -> Option<Sfx> {
    match step {
        1 => Some(Sfx::StingerAlarm),
        2 => Some(Sfx::StingerLockdown),
        3.. => Some(Sfx::StingerMeltdown),
        _ => None,
    }
}

/// How fast the Stage song plays at Pressure `step`: `tempo_step`
/// (`maze.pressure.tempo_step`, 0.06) faster for each step, so ALARM plays
/// at 1.06 and LOCKDOWN at 1.12. MELTDOWN's run-out song carries on the
/// climb at 1.18. A new maze starts back at step 0, 1.0.
pub fn pressure_tempo(step: usize, tempo_step: f32) -> f32 {
    1.0 + step as f32 * tempo_step
}

/// The songs and tempos the maze chase's `stage` (0 or 1) plays above the
/// written tempo: its Stage song at each step before MELTDOWN, and its
/// run-out song at MELTDOWN's. Rendered as the Stage starts, so no step
/// stalls a frame.
pub fn tempos_to_prepare(stage: usize, tempo_step: f32) -> Vec<(Song, f32)> {
    let Some(song) = stage_song(1, stage, f32::INFINITY) else {
        return Vec::new();
    };
    let mut tempos: Vec<(Song, f32)> = (1..MELTDOWN)
        .map(|step| (song, pressure_tempo(step, tempo_step)))
        .collect();
    if let Some(run) = stage_song(1, stage, 0.0) {
        tempos.push((run, pressure_tempo(MELTDOWN, tempo_step)));
    }
    tempos
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_kill_burst_rises_with_the_chain() {
        assert_eq!(kill_burst(0), Sfx::Kill1);
        assert_eq!(kill_burst(1), Sfx::Kill1);
        assert_eq!(kill_burst(2), Sfx::Kill2);
        assert_eq!(kill_burst(5), Sfx::Kill5);
        assert_eq!(kill_burst(8), Sfx::Kill8);
        assert_eq!(kill_burst(30), Sfx::Kill8);
    }

    #[test]
    fn each_pressure_step_has_its_stinger_and_tempo() {
        assert_eq!(pressure_stinger(0), None);
        assert_eq!(pressure_stinger(1), Some(Sfx::StingerAlarm));
        assert_eq!(pressure_stinger(2), Some(Sfx::StingerLockdown));
        assert_eq!(pressure_stinger(3), Some(Sfx::StingerMeltdown));
        let tempos: Vec<f32> = (0..4).map(|s| pressure_tempo(s, 0.06)).collect();
        assert_eq!(tempos[0], 1.0);
        for (got, want) in tempos.iter().zip([1.0, 1.06, 1.12, 1.18]) {
            assert!((got - want).abs() < 1e-6, "{got} vs {want}");
        }
    }

    #[test]
    fn the_run_out_plays_from_meltdown() {
        assert!(!run_out(0));
        assert!(!run_out(1));
        assert!(!run_out(2));
        assert!(run_out(3));
    }

    #[test]
    fn each_stage_prepares_its_climb_and_its_run_out() {
        let near = |a: f32, b: f32| (a - b).abs() < 1e-6;
        let one = tempos_to_prepare(0, 0.06);
        assert_eq!(one.len(), 3);
        assert!(one[0].0 == Song::Pumphall && near(one[0].1, 1.06));
        assert!(one[1].0 == Song::Pumphall && near(one[1].1, 1.12));
        assert!(one[2].0 == Song::PumphallRun && near(one[2].1, 1.18));
        let two = tempos_to_prepare(1, 0.06);
        assert_eq!(two.len(), 3);
        assert!(two[0].0 == Song::Sumps && two[1].0 == Song::Sumps);
        assert!(two[2].0 == Song::SumpsRun && near(two[2].1, 1.18));
    }

    fn step(sfx: Sfx) -> usize {
        CLICKS.iter().position(|&c| c == sfx).unwrap()
    }

    #[test]
    fn the_node_click_climbs_a_step_each_tenth_of_the_maze() {
        // A maze of 100 Nodes: Nodes 1–10 click lowest, 91–100 highest.
        assert_eq!(node_click(1, 100), Sfx::NodeClick1);
        assert_eq!(node_click(10, 100), Sfx::NodeClick1);
        assert_eq!(node_click(11, 100), Sfx::NodeClick2);
        assert_eq!(node_click(91, 100), Sfx::NodeClick10);
        assert_eq!(node_click(100, 100), Sfx::NodeClick10);
        // Every maze size climbs from the bottom step, never down, and a
        // maze of ten or more Nodes (every real one) ends on the top step.
        for total in 1..=200 {
            let steps: Vec<usize> = (1..=total).map(|n| step(node_click(n, total))).collect();
            assert!(steps.windows(2).all(|w| w[0] <= w[1]), "{total}");
            assert_eq!(steps[0], 0, "{total}");
            if total >= CLICKS.len() as u32 {
                assert_eq!(*steps.last().unwrap(), CLICKS.len() - 1, "{total}");
                // Each step covers a tenth, so all ten are heard.
                assert!((0..CLICKS.len()).all(|s| steps.contains(&s)), "{total}");
            }
        }
        // Out-of-range counts don't panic.
        assert_eq!(node_click(0, 50), Sfx::NodeClick1);
        assert_eq!(node_click(80, 50), Sfx::NodeClick10);
        assert_eq!(node_click(1, 0), Sfx::NodeClick1);
    }
}
