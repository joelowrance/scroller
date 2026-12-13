//! Which screen is showing, and how a Run moves between them.
//!
//! ```text
//! Title ──New Run / Continue──▶ StageCard ──▶ Playing ──Stage cleared──▶ StageCard
//!   ▲                              ▲              │  └─Cabinet cleared─▶ CabinetTransition ─▶ StageCard
//!   │                              │              ├─Final Cabinet cleared─▶ Ending ─┐
//!   │                              │              └─Last life lost / quit─▶ GameOver ─┤
//!   └──────────── NameEntry (if the score makes the High Score Table) ◀──────────────┘
//! ```
//!
//! Save rules: a Save is written when a Stage is cleared and removed the
//! moment the next Stage starts. So a Save only exists *between* Stages, and
//! quitting during a Stage always forfeits the Run.

use bevy::prelude::*;
use serde::{Deserialize, Serialize};

use crate::cabinets::{CABINET_COUNT, LifeLost, ScoreGained, StageCleared};
use crate::demo;
use crate::highscore::HighScoreTable;
use crate::run::{Advance, LifeOutcome, Mode, Session};
use crate::storage::{self, HIGH_SCORES_KEY, PROGRESS_KEY, SAVE_KEY};
use crate::tuning::Tuning;

#[derive(States, Clone, Copy, PartialEq, Eq, Hash, Debug, Default)]
pub enum Screen {
    /// Title menu and Attract Mode.
    #[default]
    Title,
    PracticeSelect,
    StageCard,
    Playing,
    CabinetTransition,
    GameOver,
    Ending,
    NameEntry,
}

/// Why the Stage Card is being shown, which decides what it says.
#[derive(Resource, Clone, Copy, PartialEq, Eq, Debug)]
pub enum CardReason {
    NewRun,
    Resumed,
    StageCleared,
    AfterTransition,
    Practice,
}

/// Whether gameplay is paused (only meaningful while Playing).
#[derive(Resource, Default)]
pub struct Paused(pub bool);

/// Which Cabinets have ever been cleared in a Run; unlocks Practice.
#[derive(Resource, Clone, Default, Serialize, Deserialize)]
pub struct Progress {
    pub cleared: [bool; CABINET_COUNT],
}

impl Progress {
    pub fn mark_cleared(&mut self, cabinet: usize) {
        if !self.cleared[cabinet] {
            self.cleared[cabinet] = true;
            storage::store(PROGRESS_KEY, self);
        }
    }
}

/// Run condition: the Stage is live (not paused).
pub fn gameplay_running(paused: Res<Paused>) -> bool {
    !paused.0
}

pub fn save_exists() -> bool {
    storage::exists(SAVE_KEY)
}

/// Starts a new Run, abandoning any Save.
pub fn start_new_run(commands: &mut Commands, tuning: &Tuning, next: &mut NextState<Screen>) {
    storage::remove(SAVE_KEY);
    commands.insert_resource(Session::new_run(tuning));
    commands.insert_resource(CardReason::NewRun);
    next.set(Screen::StageCard);
}

/// Resumes the saved Run. Returns false if there is no readable Save.
pub fn continue_run(commands: &mut Commands, next: &mut NextState<Screen>) -> bool {
    match storage::load::<Session>(SAVE_KEY) {
        Some(session) if session.mode == Mode::Run => {
            commands.insert_resource(session);
            commands.insert_resource(CardReason::Resumed);
            next.set(Screen::StageCard);
            true
        }
        _ => {
            storage::remove(SAVE_KEY);
            false
        }
    }
}

pub fn start_practice(
    commands: &mut Commands,
    cabinet: usize,
    tuning: &Tuning,
    next: &mut NextState<Screen>,
) {
    commands.insert_resource(Session::new_practice(cabinet, tuning));
    commands.insert_resource(CardReason::Practice);
    next.set(Screen::StageCard);
}

/// `?cabinet=N` in the URL: the first time the title opens, skip it and start
/// an unranked Run at that Cabinet (and `?stage=M`), leaving any Save alone.
fn start_from_url(
    mut commands: Commands,
    mut tuning: ResMut<Tuning>,
    mut next: ResMut<NextState<Screen>>,
) {
    let Some(cabinet) = tuning.start_cabinet.take() else {
        return;
    };
    let session = Session::new_unranked_run(cabinet, tuning.start_stage, &tuning);
    commands.insert_resource(session);
    commands.insert_resource(CardReason::NewRun);
    next.set(Screen::StageCard);
}

/// The Stage has started: from here on, quitting forfeits the Run.
fn begin_stage(session: Res<Session>, mut paused: ResMut<Paused>) {
    paused.0 = false;
    if session.ranked() {
        storage::remove(SAVE_KEY);
    }
}

fn end_stage(mut commands: Commands, mut paused: ResMut<Paused>, mut time: ResMut<Time<Virtual>>) {
    paused.0 = false;
    time.unpause();
    commands.remove_resource::<WalkingOff>();
    commands.remove_resource::<WalkOffSeconds>();
}

fn on_score(
    mut gained: MessageReader<ScoreGained>,
    mut session: ResMut<Session>,
    tuning: Res<Tuning>,
) {
    for ScoreGained(points) in gained.read() {
        session.add_score(*points, &tuning);
    }
}

fn on_life_lost(
    mut commands: Commands,
    mut lost: MessageReader<LifeLost>,
    mut session: ResMut<Session>,
    mut next: ResMut<NextState<Screen>>,
) {
    for _ in lost.read() {
        if session.lose_life() == LifeOutcome::GameOver {
            if session.mode == Mode::Demo {
                demo::finish(&mut commands, &mut next, true);
                break;
            }
            next.set(Screen::GameOver);
            break;
        }
    }
}

/// A Cabinet that wants the Hero to walk off before the Stage Card sets this
/// when its Stage starts: the flow waits this many seconds after the clear.
/// The Cabinet moves the Hero meanwhile (see `StageRun`'s `is_cleared`).
#[derive(Resource, Clone, Copy, Debug)]
pub struct WalkOffSeconds(pub f32);

/// A clear is waiting for the Hero to finish walking off: seconds left.
#[derive(Resource, Debug)]
pub struct WalkingOff(pub f32);

/// The walk-off is over: carry out the clear now.
#[derive(Message)]
struct ClearNow;

/// Starts the walk-off when a Stage clears in a Cabinet that has one, and
/// ends it after its time. Without one, the clear is carried out at once.
fn hold_clear_for_walk_off(
    mut commands: Commands,
    time: Res<Time>,
    walk: Option<Res<WalkOffSeconds>>,
    mut walking: Option<ResMut<WalkingOff>>,
    mut cleared: MessageReader<StageCleared>,
    mut now: MessageWriter<ClearNow>,
) {
    if let Some(walking) = walking.as_mut() {
        // A second clear (the debug key) while walking changes nothing.
        cleared.clear();
        walking.0 -= time.delta_secs();
        if walking.0 <= 0.0 {
            commands.remove_resource::<WalkingOff>();
            now.write(ClearNow);
        }
        return;
    }
    if cleared.read().last().is_none() {
        return;
    }
    match walk {
        Some(walk) if walk.0 > 0.0 => commands.insert_resource(WalkingOff(walk.0)),
        _ => {
            now.write(ClearNow);
        }
    }
}

fn on_stage_cleared(
    mut commands: Commands,
    mut cleared: MessageReader<ClearNow>,
    mut session: ResMut<Session>,
    mut progress: ResMut<Progress>,
    mut next: ResMut<NextState<Screen>>,
) {
    // A Stage cleared in the same frame as the last life was lost is still Game Over.
    if cleared.read().last().is_none() || session.lives == 0 {
        return;
    }
    // A demo that clears its Stage just ends: nothing is Saved or marked cleared.
    if session.mode == Mode::Demo {
        demo::finish(&mut commands, &mut next, true);
        return;
    }
    let cabinet = session.cabinet;
    let advance = session.clear_stage();
    if !matches!(advance, Advance::NextStage) && !session.unranked {
        progress.mark_cleared(cabinet);
    }
    if session.ranked() && matches!(advance, Advance::NextStage | Advance::NextCabinet { .. }) {
        storage::store(SAVE_KEY, &*session);
    }
    match advance {
        Advance::NextStage => {
            commands.insert_resource(CardReason::StageCleared);
            next.set(Screen::StageCard);
        }
        Advance::NextCabinet { .. } => next.set(Screen::CabinetTransition),
        Advance::Ending => next.set(Screen::Ending),
        Advance::PracticeComplete => next.set(Screen::PracticeSelect),
    }
}

/// The flow's reaction to a Stage's messages: score, lives and clearing.
/// Systems that add points when a Stage clears run before it.
#[derive(SystemSet, Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct FlowSet;

pub struct FlowPlugin;

impl Plugin for FlowPlugin {
    fn build(&self, app: &mut App) {
        // Loaded while building the app so they exist before the first screen opens.
        app.insert_resource(storage::load::<HighScoreTable>(HIGH_SCORES_KEY).unwrap_or_default())
            .insert_resource(storage::load::<Progress>(PROGRESS_KEY).unwrap_or_default())
            .init_state::<Screen>()
            .init_resource::<Paused>()
            .add_message::<ClearNow>()
            .add_systems(OnEnter(Screen::Title), start_from_url)
            .add_systems(OnEnter(Screen::Playing), begin_stage)
            .add_systems(OnExit(Screen::Playing), end_stage)
            .add_systems(
                Update,
                (
                    on_score,
                    on_life_lost,
                    hold_clear_for_walk_off,
                    on_stage_cleared,
                )
                    .chain()
                    .in_set(FlowSet)
                    .run_if(in_state(Screen::Playing)),
            );
    }
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use bevy::state::app::StatesPlugin;
    use bevy::time::TimeUpdateStrategy;

    use super::*;

    const DT: f32 = 1.0 / 60.0;

    fn app(walk_off: Option<f32>) -> App {
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, StatesPlugin))
            .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_secs_f32(
                DT,
            )))
            .insert_resource(Session::new_run(&Tuning::default()))
            .init_resource::<Progress>()
            .init_state::<Screen>()
            .add_message::<StageCleared>()
            .add_message::<ClearNow>()
            .add_systems(Update, (hold_clear_for_walk_off, on_stage_cleared).chain());
        if let Some(seconds) = walk_off {
            app.insert_resource(WalkOffSeconds(seconds));
        }
        app.world_mut()
            .resource_mut::<NextState<Screen>>()
            .set(Screen::Playing);
        app.update();
        app
    }

    fn screen(app: &App) -> Screen {
        *app.world().resource::<State<Screen>>().get()
    }

    #[test]
    fn a_clear_goes_straight_to_the_next_screen_without_a_walk_off() {
        let mut app = app(None);
        app.world_mut().write_message(StageCleared);
        app.update();
        app.update();
        assert_ne!(screen(&app), Screen::Playing);
    }

    #[test]
    fn a_walk_off_holds_the_clear_for_its_seconds() {
        let mut app = app(Some(1.0));
        app.world_mut().write_message(StageCleared);
        for _ in 0..50 {
            app.update();
        }
        assert_eq!(screen(&app), Screen::Playing, "still walking at 0.8 s");
        // A second clear while walking changes nothing.
        app.world_mut().write_message(StageCleared);
        for _ in 0..20 {
            app.update();
        }
        assert_ne!(screen(&app), Screen::Playing, "done after 1 s");
    }
}
