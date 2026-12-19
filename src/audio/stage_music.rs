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
//! Cabinet 2's maze chase has no scroll either: its [`MazeMusic`] says when
//! a Stage switches to its run-out (`PumphallRun` or `SumpsRun`), in either
//! Stage (`audio/maze.rs`).
//!
//! Cabinet 3's arena (BREACH LINE), while it sits behind `?arena`, inserts
//! [`ArenaMusic`] with its Stage, and Cabinet 3 then plays its songs instead
//! of UNDERFIELD's: Stage 2 runs out on [`RunOutCue`] (`audio/arena.rs`).

use bevy::prelude::*;

use super::arena::{self, ArenaMusic};
use super::maze::MazeMusic;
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
    // The maze chase runs out in either Stage (its MELTDOWN), on its cue.
    let maze_run_out = cabinet == 1 && seconds_left < RUN_OUT_SECONDS;
    Some(match (cabinet, stage) {
        (0, 0) => Song::LowTide,
        (0, _) if run_out => Song::FoundryClimb,
        (0, _) => Song::Foundry,
        (1, 0) if maze_run_out => Song::PumphallRun,
        (1, 0) => Song::Pumphall,
        (1, _) if run_out => Song::SumpsRun,
        (1, _) => Song::Sumps,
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
    arena: Option<Res<ArenaMusic>>,
    mut music: ResMut<StageMusic>,
) {
    if session.cabinet == 2 && arena.is_some() {
        let run_out = cue.is_some_and(|c| c.0);
        let song = arena::stage_song(session.stage, run_out);
        music.set_if_neq(StageMusic(Some(song)));
        return;
    }
    // The Cabinets with no scroll to end say when the run-out starts.
    let run_out = match (session.cabinet, cue) {
        (1, _) => Some(maze.is_some_and(|m| m.run_out)),
        (_, Some(cue)) => Some(cue.0),
        _ => None,
    };
    let left = match run_out {
        Some(true) => 0.0,
        Some(false) => f32::INFINITY,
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
        assert_eq!(stage_song(1, 0, f32::INFINITY), Some(Song::Pumphall));
        assert_eq!(stage_song(1, 0, 0.0), Some(Song::PumphallRun));
        assert_eq!(stage_song(1, 1, 60.0), Some(Song::Sumps));
        assert_eq!(stage_song(1, 1, 0.0), Some(Song::SumpsRun));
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
    fn the_maze_chase_runs_out_on_its_cue_not_the_scroll() {
        let mut app = App::new();
        app.init_resource::<StageMusic>()
            .add_systems(Update, choose_stage_music);
        app.insert_resource(session(1, 0));
        // Before the Stage inserts its cue, with no scroll yet.
        assert_eq!(chosen(&mut app), Some(Song::Pumphall));
        app.insert_resource(MazeMusic::default());
        assert_eq!(chosen(&mut app), Some(Song::Pumphall));
        app.insert_resource(MazeMusic { run_out: true });
        assert_eq!(chosen(&mut app), Some(Song::PumphallRun));
        app.insert_resource(MazeMusic::default());
        app.insert_resource(session(1, 1));
        assert_eq!(chosen(&mut app), Some(Song::Sumps));
        app.insert_resource(MazeMusic { run_out: true });
        assert_eq!(chosen(&mut app), Some(Song::SumpsRun));
        // A cue left behind doesn't touch any other Cabinet.
        app.insert_resource(session(2, 1));
        assert_eq!(chosen(&mut app), Some(Song::Roots));
    }

    #[test]
    fn the_arena_plays_its_songs_and_runs_out_on_its_cue() {
        let mut app = App::new();
        app.init_resource::<StageMusic>()
            .add_systems(Update, choose_stage_music);
        // Without the arena, Cabinet 3 is still UNDERFIELD.
        app.insert_resource(session(2, 0));
        assert_eq!(chosen(&mut app), Some(Song::Wreckfall));
        app.insert_resource(ArenaMusic);
        assert_eq!(chosen(&mut app), Some(Song::HoldingPits));
        app.insert_resource(session(2, 1));
        assert_eq!(chosen(&mut app), Some(Song::RootHalls));
        app.insert_resource(RunOutCue(false));
        assert_eq!(chosen(&mut app), Some(Song::RootHalls));
        app.insert_resource(RunOutCue(true));
        assert_eq!(chosen(&mut app), Some(Song::RootHallsRun));
        // The arena's marker left behind doesn't touch any other Cabinet.
        app.world_mut().remove_resource::<RunOutCue>();
        app.insert_resource(session(3, 0));
        assert_eq!(chosen(&mut app), Some(Song::Footings));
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
