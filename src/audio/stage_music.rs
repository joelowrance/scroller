//! Which song each Stage plays, for every Cabinet, in one table.
//!
//! Each Cabinet's design doc ("Sound and music") asks for one track per Stage,
//! and for the second Stage a change in its last 20 s of scroll (Cabinet 1
//! climbs). The choice is made every frame from the scroll left, so a rewind
//! to a Restart Point before the run-out brings the Stage's main track back.
//!
//! Cabinet 3's tunneler has no scroll either: its second Stage rises when
//! the last Field's Gate opens, cued by [`RunOutCue`].
//!
//! Cabinet 2's driver scrolls as fast as the Kestrel drives: its Stage clock
//! follows the Kestrel's distance, so The Spire Road switches to `SpireRun`
//! for the last 20 s of road at the reference speed, toward the Sink.
//!
//! Cabinet 2's maze chase has no scroll: while its [`MazeMusic`] exists it
//! decides Cabinet 2's song instead (`audio/maze.rs`), Stage 2's run-out
//! keyed by the Nodes left in the last maze.

use bevy::prelude::*;

use super::maze::{MazeMusic, maze_song};
use super::{RunOutCue, Song, StageMusic};
use crate::flow::Screen;
use crate::kit::StageRun;
use crate::run::Session;

/// The second Stage switches to its run-out music once fewer than this many
/// seconds of scroll are left (the design docs say "the last 20 s").
/// Strictly fewer: Cabinet 3's Strider Standoff holds the scroll at exactly
/// 20 s left, and the run-out must start only when the scroll resumes. No
/// Standoff may sit inside the last 20 s of scroll.
pub const RUN_OUT_SECONDS: f32 = 20.0;

/// The song for a Stage, given the seconds of scroll left. `None` for a
/// Cabinet that has no music yet.
pub fn stage_song(cabinet: usize, stage: usize, seconds_left: f32) -> Option<Song> {
    let run_out = stage == 1 && seconds_left < RUN_OUT_SECONDS;
    Some(match (cabinet, stage) {
        (0, 0) => Song::LowTide,
        (0, _) if run_out => Song::FoundryClimb,
        (0, _) => Song::Foundry,
        (1, 0) => Song::Salt,
        (1, _) if run_out => Song::SpireRun,
        (1, _) => Song::SpireRoad,
        (2, 0) => Song::Wreckfall,
        (2, _) if run_out => Song::RootsClimb,
        (2, _) => Song::Roots,
        (3, 0) => Song::Footings,
        (3, _) if run_out => Song::CrownRise,
        (3, _) => Song::Crown,
        _ => return None,
    })
}

/// Seconds until the scroll ends, following the Stage's speed keys, so a
/// speed change in the last stretch can't flip the song back and forth.
pub fn seconds_left(run: &StageRun) -> f32 {
    let timeline = &run.timeline;
    let end = timeline.length;
    let mut at = run.cursor.position.min(end);
    let mut seconds = 0.0;
    while at < end {
        // The next speed key after `at` ends this stretch.
        let next = timeline
            .speed
            .iter()
            .map(|k| k.from)
            .filter(|&from| from > at)
            .fold(end, f32::min);
        seconds += (next - at) / timeline.speed_at(at).max(1.0);
        at = next;
    }
    seconds
}

fn choose_stage_music(
    session: Res<Session>,
    run: Option<Res<StageRun>>,
    cue: Option<Res<RunOutCue>>,
    maze: Option<Res<MazeMusic>>,
    mut music: ResMut<StageMusic>,
) {
    if let Some(maze) = maze.filter(|_| session.cabinet == 1) {
        let song = maze_song(session.stage, maze.run_out);
        music.set_if_neq(StageMusic(Some(song)));
        return;
    }
    let left = match cue {
        Some(cue) if cue.0 => 0.0,
        Some(_) => f32::INFINITY,
        None => run.map_or(f32::INFINITY, |r| seconds_left(&r)),
    };
    music.set_if_neq(StageMusic(stage_song(session.cabinet, session.stage, left)));
}

pub struct StageMusicPlugin;

impl Plugin for StageMusicPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            Update,
            choose_stage_music
                .run_if(in_state(Screen::Playing))
                .run_if(resource_exists::<Session>),
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::kit::StageTimeline;

    #[test]
    fn each_stage_has_its_song_and_the_second_changes_at_the_end() {
        assert_eq!(stage_song(0, 0, 5.0), Some(Song::LowTide));
        assert_eq!(stage_song(0, 1, 60.0), Some(Song::Foundry));
        assert_eq!(stage_song(0, 1, 19.9), Some(Song::FoundryClimb));
        assert_eq!(stage_song(1, 0, 5.0), Some(Song::Salt));
        assert_eq!(stage_song(1, 0, 200.0), Some(Song::Salt));
        assert_eq!(stage_song(1, 1, 60.0), Some(Song::SpireRoad));
        assert_eq!(stage_song(1, 1, 20.0), Some(Song::SpireRoad));
        assert_eq!(stage_song(1, 1, 19.9), Some(Song::SpireRun));
        assert_eq!(stage_song(2, 0, 5.0), Some(Song::Wreckfall));
        assert_eq!(stage_song(2, 1, 60.0), Some(Song::Roots));
        // The Strider Standoff holds the scroll at exactly 20 s left: the
        // climb waits for the scroll to resume.
        assert_eq!(stage_song(2, 1, 20.0), Some(Song::Roots));
        assert_eq!(stage_song(2, 1, 19.9), Some(Song::RootsClimb));
        assert_eq!(stage_song(3, 0, 5.0), Some(Song::Footings));
        assert_eq!(stage_song(3, 1, 60.0), Some(Song::Crown));
        // Cabinet 4's Winch Standoff holds the scroll at exactly 20 s left.
        assert_eq!(stage_song(3, 1, 20.0), Some(Song::Crown));
        assert_eq!(stage_song(3, 1, 19.9), Some(Song::CrownRise));
        assert_eq!(stage_song(4, 0, 60.0), None);
    }

    fn session(cabinet: usize, stage: usize) -> Session {
        let mut session = Session::new_run(&crate::tuning::Tuning::default());
        session.cabinet = cabinet;
        session.stage = stage;
        session
    }

    fn chosen(app: &mut App) -> Option<Song> {
        app.update();
        app.world().resource::<StageMusic>().0
    }

    #[test]
    fn the_maze_chase_plays_its_own_tracks_while_it_runs_cabinet_two() {
        let mut app = App::new();
        app.init_resource::<StageMusic>()
            .add_systems(Update, choose_stage_music);
        app.insert_resource(session(1, 0));
        // HEADLONG, with no maze cue and no scroll yet.
        assert_eq!(chosen(&mut app), Some(Song::Salt));
        app.insert_resource(MazeMusic::default());
        assert_eq!(chosen(&mut app), Some(Song::Pumphall));
        app.insert_resource(session(1, 1));
        assert_eq!(chosen(&mut app), Some(Song::Sumps));
        app.insert_resource(MazeMusic { run_out: true });
        assert_eq!(chosen(&mut app), Some(Song::SumpsRun));
        // A cue left behind doesn't touch any other Cabinet.
        app.insert_resource(session(2, 1));
        assert_eq!(chosen(&mut app), Some(Song::Roots));
    }

    #[test]
    fn seconds_left_follows_the_speed_keys() {
        let timeline = StageTimeline::parse(
            "(length: 1000.0, speed: [(from: 0.0, speed: 30.0), (from: 600.0, speed: 40.0), \
             (from: 900.0, speed: 20.0)])",
        )
        .unwrap();
        let mut run = StageRun::new(timeline);
        run.cursor.position = 300.0;
        assert_eq!(seconds_left(&run), 10.0 + 7.5 + 5.0);
        run.cursor.position = 800.0;
        assert_eq!(seconds_left(&run), 2.5 + 5.0);
        run.cursor.position = 1000.0;
        assert_eq!(seconds_left(&run), 0.0);
    }

    #[test]
    fn a_slowdown_near_the_end_does_not_undo_the_run_out() {
        // 40 px/s, then 10 px/s for the last 100 px: the estimate only falls
        // as the Stage scrolls, so the song never flips back.
        let timeline = StageTimeline::parse(
            "(length: 1000.0, speed: [(from: 0.0, speed: 40.0), (from: 900.0, speed: 10.0)])",
        )
        .unwrap();
        let mut run = StageRun::new(timeline);
        let mut last = f32::INFINITY;
        for step in 0..=100 {
            run.cursor.position = step as f32 * 10.0;
            let left = seconds_left(&run);
            assert!(left <= last);
            last = left;
        }
    }
}
