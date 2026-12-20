//! Holding the game still for the browser test's screenshots (`?snap`, with
//! `?debug`), as the maze does (`maze/snaps.rs`): once a Stage each, on the
//! first surge's banner, just after the Blowout goes off and part way
//! into a Reeler's drag, the game pauses its clock and writes
//! `scroller.debug.snap` (`{"what": "surge"}` and so on).
//! `tests/web/stages.mjs` takes the screenshot and removes the key, and the
//! game carries on. So the screenshots `scripts/stages-web.sh 3` takes show
//! each of them, however fast or slow the browser plays.

use bevy::prelude::*;

use super::play::{Arena, Happened};
use super::rescue_view::RingView;
use super::sim::Event;
use crate::cabinets::maze::snaps::SNAP_KEY;
use crate::tuning::Tuning;

/// Frames held before the key is written, so the frame drawn shows it.
const SETTLE_FRAMES: u32 = 2;

/// What a held frame shows.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Snap {
    Surge,
    Blowout,
    Reeler,
}

impl Snap {
    /// The snap an event starts, if any.
    fn of(event: &Event) -> Option<Self> {
        match event {
            Event::SurgeWarned { .. } => Some(Self::Surge),
            Event::Blowout { .. } => Some(Self::Blowout),
            Event::StrayHooked { .. } => Some(Self::Reeler),
            _ => None,
        }
    }

    /// Game seconds from the event to the frame held: the surge's flash
    /// gives way to its banner and glowing Breaches, and a drag gets going.
    /// The Blowout's ring is held once it's half grown instead (at the
    /// test's 8× a frame is most of its 0.35 s life), or after this if it
    /// never shows.
    fn delay(self) -> f32 {
        match self {
            Self::Surge | Self::Blowout => 0.3,
            Self::Reeler => 0.5,
        }
    }
}

#[derive(serde::Serialize)]
struct Report {
    what: Snap,
    arena: usize,
}

/// What this Stage has shown, and the snap coming up or being held.
#[derive(Resource, Default)]
pub struct Snaps {
    shown: Vec<Snap>,
    /// A snap and the game time to hold it at.
    due: Option<(Snap, f32)>,
    /// A snap being held, and for how many frames.
    held: Option<(Snap, u32)>,
}

impl Snaps {
    /// Notes an event at game time `now`: the first of each kind in a
    /// Stage comes up after its delay, one at a time.
    pub fn note(&mut self, event: &Event, now: f32) {
        if self.due.is_some() || self.held.is_some() {
            return;
        }
        if let Some(what) = Snap::of(event).filter(|s| !self.shown.contains(s)) {
            self.shown.push(what);
            self.due = Some((what, now + what.delay()));
        }
    }

    /// Whether a due snap starts being held at game time `now`, given
    /// whether a Blowout's ring is half grown.
    fn start(&mut self, now: f32, ring_grown: bool) -> bool {
        match self.due {
            Some((what, at)) if now >= at || (what == Snap::Blowout && ring_grown) => {
                self.due = None;
                self.held = Some((what, 0));
                true
            }
            _ => false,
        }
    }
}

fn snapping(tuning: &Tuning) -> bool {
    tuning.debug_keys && tuning.arena.debug_snaps
}

/// Notes the sim's events, holds the clock when a snap is due (this runs
/// even while the kit's freeze stops the Stage), tells the test, and lets
/// go once the test has cleared the key.
pub(super) fn hold_for_snaps(
    tuning: Res<Tuning>,
    arena: Res<Arena>,
    mut happened: MessageReader<Happened>,
    rings: Query<&RingView>,
    mut snaps: ResMut<Snaps>,
    mut time: ResMut<Time<Virtual>>,
) {
    if !snapping(&tuning) {
        happened.clear();
        return;
    }
    if arena.is_added() {
        *snaps = Snaps::default();
    }
    let now = time.elapsed_secs();
    for Happened(event) in happened.read() {
        snaps.note(event, now);
    }
    let half = tuning.arena.blowout.grow_seconds / 2.0;
    let ring_grown = rings.iter().any(|r| r.age >= half);
    if snaps.start(now, ring_grown) {
        time.pause();
    }
    let Some((what, frames)) = snaps.held.as_mut() else {
        return;
    };
    *frames += 1;
    if *frames == SETTLE_FRAMES {
        crate::storage::store(
            SNAP_KEY,
            &Report {
                what: *what,
                arena: arena.0.index,
            },
        );
    } else if *frames > SETTLE_FRAMES && !crate::storage::exists(SNAP_KEY) {
        snaps.held = None;
        time.unpause();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_snap_holds_once_after_its_delay() {
        let surge = Event::SurgeWarned {
            surge: 0,
            last: false,
        };
        let mut s = Snaps::default();
        s.note(&surge, 1.0);
        assert!(!s.start(1.2, true), "after the flash");
        assert!(s.start(1.3, false));
        s.held = None;
        s.note(&surge, 2.0);
        assert!(!s.start(2.0, false), "each once a Stage");
        s.note(&Event::Blowout { at: Vec2::ZERO }, 3.0);
        assert!(!s.start(3.1, false), "the ring grows first");
        assert!(s.start(3.1, true), "held half grown");
        s.held = None;
        s.note(
            &Event::StrayHooked {
                id: 0,
                at: Vec2::ZERO,
            },
            4.0,
        );
        assert!(!s.start(4.4, true), "a drag waits its time");
        assert!(s.start(4.5, false));
    }
}
