//! The arena's music cues and stepped sounds (`docs/cabinets/3-arena.md`,
//! "Sound and music"). Each sound is sent where its event happens in
//! `cabinets/arena/`; this file holds what the senders need, free of Bevy
//! where it can be:
//!
//! - [`ArenaMusic`]: inserted while the arena's Stage runs, so the Stage
//!   music (`stage_music.rs`) plays BREACH LINE's songs for Cabinet 3 and
//!   not UNDERFIELD's. Stage 2's run-out is cued with
//!   [`RunOutCue`](super::RunOutCue), set from [`run_out`].
//! - [`surge_layer`]: which layer of the Stage song plays as the wave's
//!   surges come (set as [`MusicLayer`](super::MusicLayer)).
//! - [`stray_chime`]: the Stray-saved chime, climbing through the wave.
//!
//! The Power-ups reuse Cabinet 1's chirps: Spread [`Sfx::PowerUpGun`],
//! Rapid [`Sfx::PowerUpCharge`] and Ward [`Sfx::PowerUpWard`]; a maxed
//! capsule plays [`Sfx::Medal`] and the Ward's hit [`Sfx::WardBreak`].

// The arena's slices send these as they add each event (#272).
#![cfg_attr(not(test), allow(dead_code))]

use bevy::prelude::*;

use super::{Sfx, Song};

/// Inserted by the arena when its Stage starts and removed when it ends.
/// While it exists, Cabinet 3 plays the arena's songs ([`stage_song`]).
/// Only needed while the arena sits behind `?arena`: once it is the only
/// Cabinet 3 (#272, step 5), the Stage music can drop it.
#[derive(Resource, Default, Clone, Copy, PartialEq, Eq, Debug)]
pub struct ArenaMusic;

/// The Stage song's top layer, which the LAST SURGE brings in.
pub const TOP_LAYER: u8 = 3;

/// The song for the arena's `stage` (0 or 1). Stage 2 switches to its
/// run-out once `run_out` ([`run_out`]) says so.
pub fn stage_song(stage: usize, run_out: bool) -> Song {
    match (stage, run_out) {
        (0, _) => Song::HoldingPits,
        (_, true) => Song::RootHallsRun,
        (_, false) => Song::RootHalls,
    }
}

/// Whether the run-out plays: in Stage 2's last arena (2-5, `arena` 4,
/// counting from 0) once its LAST SURGE is announced. A lost life keeps the
/// surges so far, so the run-out stays.
pub fn run_out(stage: usize, arena: usize, last_surge_announced: bool) -> bool {
    stage == 1 && arena == 4 && last_surge_announced
}

/// The Stage song's layer once `announced` of the wave's `surges` have been
/// announced: the base before the first, one more layer for each surge, and
/// the top layer for the LAST SURGE (a wave has two to four). A new arena
/// starts back at the base; a lost life keeps the surges so far, so it keeps
/// the layer, and so does the clear.
pub fn surge_layer(announced: usize, surges: usize) -> u8 {
    if announced == 0 {
        0
    } else if announced >= surges {
        TOP_LAYER
    } else {
        announced.min(TOP_LAYER as usize - 1) as u8
    }
}

/// The chimes for Strays saved, lowest first.
const CHIMES: [Sfx; 4] = [
    Sfx::StraySaved1,
    Sfx::StraySaved2,
    Sfx::StraySaved3,
    Sfx::StraySaved4,
];

/// The chime for the `saved`th Stray saved in this wave (1-based, counting
/// this one): a step higher for each, holding at the top past four (the
/// most an arena has).
pub fn stray_chime(saved: u32) -> Sfx {
    CHIMES[(saved.clamp(1, CHIMES.len() as u32) - 1) as usize]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_surge_adds_a_layer_and_the_last_brings_the_top() {
        // Before the first surge, the base.
        for surges in 2..=4 {
            assert_eq!(surge_layer(0, surges), 0);
        }
        let layers =
            |surges: usize| -> Vec<u8> { (1..=surges).map(|n| surge_layer(n, surges)).collect() };
        assert_eq!(layers(2), [1, 3]);
        assert_eq!(layers(3), [1, 2, 3]);
        assert_eq!(layers(4), [1, 2, 2, 3]);
        // Every wave climbs, never down, and ends on the top layer.
        for surges in 1..=6 {
            let l = layers(surges);
            assert!(l.windows(2).all(|w| w[0] <= w[1]));
            assert_eq!(*l.last().unwrap(), TOP_LAYER);
        }
        // Counts past the wave's surges hold the top.
        assert_eq!(surge_layer(5, 3), TOP_LAYER);
    }

    #[test]
    fn stage_two_runs_out_at_its_last_arenas_last_surge() {
        assert!(run_out(1, 4, true));
        assert!(!run_out(1, 4, false));
        assert!(!run_out(1, 3, true));
        assert!(!run_out(0, 4, true));
        assert_eq!(stage_song(0, false), Song::HoldingPits);
        assert_eq!(stage_song(0, true), Song::HoldingPits);
        assert_eq!(stage_song(1, false), Song::RootHalls);
        assert_eq!(stage_song(1, true), Song::RootHallsRun);
    }

    #[test]
    fn the_stray_chime_climbs_through_the_wave() {
        assert_eq!(stray_chime(0), Sfx::StraySaved1);
        assert_eq!(stray_chime(1), Sfx::StraySaved1);
        assert_eq!(stray_chime(2), Sfx::StraySaved2);
        assert_eq!(stray_chime(3), Sfx::StraySaved3);
        assert_eq!(stray_chime(4), Sfx::StraySaved4);
        assert_eq!(stray_chime(9), Sfx::StraySaved4);
    }
}
