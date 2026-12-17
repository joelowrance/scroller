//! Holding the game still for the browser test's screenshots (`?snap`, with
//! `?debug`): on the frame each Pressure step starts, and on the frame of
//! the first bolt that kills in each Stage, the game pauses its clock and
//! writes `scroller.debug.snap` (`{"what": "alarm"}` and so on).
//! `tests/web/stages.mjs` takes the screenshot and removes the key, and the
//! game carries on. So the screenshots `scripts/stages-web.sh 2` takes show
//! each step and the Arc, however fast or slow the browser plays.
//!
//! It holds the very frame: at the test's 8× a frame is about 0.13 game
//! seconds, longer than the step's flash and the bolt. The bolt can even
//! end in the frame it fires, so it is kept and put back while held.

use bevy::prelude::*;

use super::arc::{Arc, Bolt, Killed};
use super::station::Station;
use crate::tuning::Tuning;

/// The localStorage key (`scroller.` is added by the storage).
pub const SNAP_KEY: &str = "debug.snap";
/// Frames held before the key is written, so the frame drawn shows the
/// event (and the bolt put back).
const SETTLE_FRAMES: u32 = 2;

/// What a held frame shows.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Snap {
    Alarm,
    Lockdown,
    Meltdown,
    Arc,
}

impl Snap {
    fn step(step: usize) -> Option<Self> {
        match step {
            1 => Some(Self::Alarm),
            2 => Some(Self::Lockdown),
            3 => Some(Self::Meltdown),
            _ => None,
        }
    }
}

#[derive(serde::Serialize)]
struct Report {
    what: Snap,
    maze: usize,
}

/// What this Stage has shown, and the snap being held.
#[derive(Resource, Default)]
pub struct Snaps {
    shown: Vec<Snap>,
    held: Option<Held>,
}

struct Held {
    what: Snap,
    bolt: Option<Bolt>,
    frames: u32,
}

impl Snaps {
    /// The snap to hold for this frame, if any: each once a Stage, a
    /// Pressure step before a bolt.
    pub fn note(&mut self, step: Option<usize>, bolt_killed: bool) -> Option<Snap> {
        let next = [step.and_then(Snap::step), bolt_killed.then_some(Snap::Arc)]
            .into_iter()
            .flatten()
            .find(|s| !self.shown.contains(s))?;
        self.shown.push(next);
        Some(next)
    }
}

fn snapping(tuning: &Tuning) -> bool {
    tuning.debug_keys && tuning.maze.debug_snaps
}

/// Catches the events, after the Pressure and the Arc have run and before
/// the bolt's time is ticked off.
pub(super) fn catch_snaps(
    tuning: Res<Tuning>,
    station: Res<Station>,
    arc: Res<Arc>,
    mut killed: MessageReader<Killed>,
    mut snaps: ResMut<Snaps>,
) {
    let bolt_killed = killed.read().count() > 0 && arc.bolt.is_some();
    if !snapping(&tuning) || snaps.held.is_some() {
        return;
    }
    let step = station
        .pressure
        .banner
        .map(|_| station.pressure.step)
        .filter(|&s| s > 0);
    if let Some(what) = snaps.note(step, bolt_killed) {
        snaps.held = Some(Held {
            what,
            bolt: arc.bolt.clone().filter(|_| what == Snap::Arc),
            frames: 0,
        });
    }
}

/// Holds the clock while a snap is held (this runs even while the kit's
/// freeze stops the Stage), puts the bolt back, tells the test, and lets go
/// once the test has cleared the key.
pub(super) fn hold_for_snaps(
    tuning: Res<Tuning>,
    station: Res<Station>,
    mut arc: ResMut<Arc>,
    mut snaps: ResMut<Snaps>,
    mut time: ResMut<Time<Virtual>>,
) {
    if !snapping(&tuning) {
        return;
    }
    if station.is_added() {
        *snaps = Snaps::default();
        return;
    }
    let Some(held) = snaps.held.as_mut() else {
        return;
    };
    if held.frames == 0 {
        time.pause();
    }
    if arc.bolt.is_none()
        && let Some(bolt) = held.bolt.clone()
    {
        arc.bolt = Some(bolt);
    }
    held.frames += 1;
    if held.frames == SETTLE_FRAMES {
        crate::storage::store(
            SNAP_KEY,
            &Report {
                what: held.what,
                maze: station.index,
            },
        );
    } else if held.frames > SETTLE_FRAMES && !crate::storage::exists(SNAP_KEY) {
        snaps.held = None;
        time.unpause();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_step_and_the_arc_hold_once() {
        let mut s = Snaps::default();
        assert_eq!(s.note(Some(1), true), Some(Snap::Alarm), "the step first");
        assert_eq!(s.note(Some(1), true), Some(Snap::Arc), "then the bolt");
        assert_eq!(s.note(Some(1), true), None, "each once");
        assert_eq!(s.note(None, false), None);
        assert_eq!(s.note(Some(3), false), Some(Snap::Meltdown));
    }
}
