//! Cabinet 3's sounds (`docs/cabinets/retired/3-tunneler.md`, "Sound and music").
//!
//! - Which song each Stage plays, and Stage 2's rise when the last Gate
//!   opens: `src/audio/stage_music.rs`, cued by [`RunOutCue`] from here.
//! - Digging, cores, the Gate, the Jolt and props: `hero.rs`.
//! - Rumbles, cave-ins, puddles drying and the pan: `underground.rs`.
//! - Enemies, burials, seams and the Stir: `enemies/play.rs`.

use bevy::prelude::*;

use super::field::Tile;
use super::underground::Underground;
use crate::audio::{RunOutCue, Sfx};

/// The crunch for digging into a tile, or `None` if it was already open.
pub fn dig(tile: Tile) -> Option<Sfx> {
    match tile {
        Tile::Tunnel | Tile::Shaft | Tile::Gate => None,
        Tile::Clay => Some(Sfx::DigClay),
        Tile::Rubble => Some(Sfx::DigRubble),
        Tile::Soil | Tile::Seam | Tile::Core | Tile::PowerUp(_) | Tile::Bedrock => {
            Some(Sfx::DigSoil)
        }
    }
}

const CHIMES: [Sfx; 6] = [
    Sfx::CoreChime1,
    Sfx::CoreChime2,
    Sfx::CoreChime3,
    Sfx::CoreChime4,
    Sfx::CoreChime5,
    Sfx::CoreChime6,
];

/// The chime for the `taken`th core of `total` (1-based): it climbs from the
/// lowest note on the first core to the highest on the last.
pub fn core_chime(taken: u32, total: u32) -> Sfx {
    if total <= 1 {
        return CHIMES[CHIMES.len() - 1];
    }
    let step = (taken.clamp(1, total) - 1) as usize * (CHIMES.len() - 1);
    CHIMES[(step + (total as usize - 1) / 2) / (total as usize - 1)]
}

/// Stage 2's music rises when the last Field's Gate opens.
pub(super) fn cue_run_out(under: Res<Underground>, mut cue: ResMut<RunOutCue>) {
    cue.set_if_neq(RunOutCue(under.is_last() && under.field.gate_open()));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_core_chimes_climb_from_the_first_core_to_the_last() {
        for total in 1..=8 {
            let notes: Vec<usize> = (1..=total)
                .map(|n| {
                    CHIMES
                        .iter()
                        .position(|&c| c == core_chime(n, total))
                        .unwrap()
                })
                .collect();
            assert!(notes.windows(2).all(|w| w[0] <= w[1]), "{total}: {notes:?}");
            assert_eq!(*notes.last().unwrap(), CHIMES.len() - 1, "{total}");
            if total > 1 {
                assert_eq!(notes[0], 0, "{total}");
            }
        }
    }

    #[test]
    fn open_ground_makes_no_dig_sound() {
        assert_eq!(dig(Tile::Tunnel), None);
        assert_eq!(dig(Tile::Shaft), None);
        assert_eq!(dig(Tile::Clay), Some(Sfx::DigClay));
        assert_eq!(dig(Tile::Rubble), Some(Sfx::DigRubble));
        assert_eq!(dig(Tile::Core), Some(Sfx::DigSoil));
    }
}
