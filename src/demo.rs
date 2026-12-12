//! Attract Mode's gameplay demo: a few seconds of a Cabinet played from a
//! script, between the title and the High Score Table.
//!
//! The demo runs through the real Cabinet systems on [`Screen::Playing`]. Only
//! the controls are faked: while a [`Demo`] is on, [`Controls`] is fed from a
//! per-Cabinet script instead of the devices. The Session is [`Mode::Demo`],
//! which the flow never Saves, scores or marks as Progress, so storage is not
//! touched. Any real button press ends the demo and returns to the title.
//! Practice-locked Cabinets appear too: the demo is a teaser.

use bevy::prelude::*;

use crate::cabinets::{CABINET_COUNT, CABINETS};
use crate::display::{HALF_H, HALF_W};
use crate::flow::{Paused, Screen};
use crate::font::{Align, Blink, PixelText, text_at};
use crate::input::{Button, Controls, read_controls};
use crate::presentation::marquee;
use crate::run::{Mode, Session};
use crate::screens::ShowScoresFirst;
use crate::tuning::Tuning;

use Button::{A, B, Down, Left, Right, Up};

/// One beat of a script: hold these buttons for this many seconds.
type Step = (f32, &'static [Button]);

/// Cabinet 1: hold fire and weave up and down the screen, dropping
/// bomblets on the way down, and once a loop let go and press A and B
/// together for the Undertow (#231).
const SIDE_SHOOTER: &[Step] = &[
    (0.8, &[A]),
    (0.9, &[A, Up]),
    (0.5, &[A, Right]),
    (1.3, &[A, B, Down]),
    (0.6, &[A, Left]),
    (0.9, &[A, Up]),
    (0.7, &[A]),
    (0.2, &[]),
    (0.3, &[A, B]),
    (0.6, &[A]),
];

/// Cabinets 2, 3 and 4 have no script: while a [`Demo`] is on, their Heroes
/// use the Cabinet's own autopilot (the route their Stage tests clear
/// unattended), because driving through traffic, running a maze round its
/// hunters or a Hero on foot needs the road, the maze or the terrain to be
/// read. HEADLONG's autopilot drives whenever a [`Demo`] is on, and so
/// does GROUND FAULT's (it plays maze 1-1, where the Stage starts).
const SCRIPTS: [Option<&[Step]>; CABINET_COUNT] = [Some(SIDE_SHOOTER), None, None, None];

/// The Cabinet the next demo shows; each Attract Mode round takes the next.
#[derive(Resource, Default)]
pub struct DemoCursor(pub usize);

/// A demo is playing.
#[derive(Resource, Default)]
pub struct Demo {
    /// Seconds since the demo began.
    elapsed: f32,
}

/// The script's buttons at `seconds` in; the script loops.
fn buttons_at(script: &'static [Step], seconds: f32) -> &'static [Button] {
    let total: f32 = script.iter().map(|(len, _)| len).sum();
    let mut t = seconds % total.max(f32::EPSILON);
    for (len, buttons) in script {
        if t < *len {
            return buttons;
        }
        t -= len;
    }
    &[]
}

/// Starts the demo of the next Cabinet, straight into the Stage.
pub fn start(
    commands: &mut Commands,
    cursor: &mut DemoCursor,
    tuning: &Tuning,
    next: &mut NextState<Screen>,
) {
    commands.insert_resource(Session::new_demo(cursor.0 % CABINET_COUNT, tuning));
    commands.insert_resource(Demo { elapsed: 0.0 });
    cursor.0 = (cursor.0 + 1) % CABINET_COUNT;
    next.set(Screen::Playing);
}

/// Ends the demo and returns to the title: onto the High Score Table when the
/// demo ran its course, onto the menu when the player interrupted it.
pub fn finish(commands: &mut Commands, next: &mut NextState<Screen>, show_scores: bool) {
    commands.remove_resource::<Demo>();
    if show_scores {
        commands.insert_resource(ShowScoresFirst);
    }
    next.set(Screen::Title);
}

fn drive(
    mut commands: Commands,
    time: Res<Time<Real>>,
    tuning: Res<Tuning>,
    paused: Res<Paused>,
    session: Res<Session>,
    mut demo: ResMut<Demo>,
    mut controls: ResMut<Controls>,
    mut next: ResMut<NextState<Screen>>,
) {
    // Any press, or a pause (the window lost focus), hands back to the player.
    if controls.device_pressed() || paused.0 {
        finish(&mut commands, &mut next, false);
        return;
    }
    demo.elapsed += time.delta_secs();
    if demo.elapsed >= tuning.attract_demo_seconds {
        finish(&mut commands, &mut next, true);
        return;
    }
    if let Some(script) = SCRIPTS[session.cabinet] {
        controls.script(buttons_at(script, demo.elapsed));
    }
}

/// Seconds the demo's Cabinet marquee stays lit over the play at the start.
const MARQUEE_SECONDS: f32 = 2.5;
/// Where it hangs: in the upper middle of the play area.
const MARQUEE_Y: f32 = 48.0;
/// The "DEMO" line hugs the bottom-right corner: the bottom-left and the
/// middle hold Cabinet readouts (HEADLONG's fuel gauge and Boost pips).
const LABEL_AT: Vec2 = Vec2::new(HALF_W - 4.0, -HALF_H + 8.0);
/// The maze chase fills the screen and keeps its strip along the bottom, so
/// there the line sits just under the HUD, over the maze's top row, which
/// is always bulkhead.
const MAZE_LABEL_AT: Vec2 = Vec2::new(HALF_W - 4.0, HALF_H - 18.0);

/// Where the "DEMO" line goes for `cabinet`.
fn label_at(cabinet: usize, tuning: &Tuning) -> Vec2 {
    if cabinet == crate::cabinets::maze::CABINET && tuning.maze.enabled {
        MAZE_LABEL_AT
    } else {
        LABEL_AT
    }
}

/// The demo Cabinet's marquee, lit at the start of the demo.
#[derive(Component)]
struct DemoMarquee;

/// The demo's marquee: the Cabinet's, or GROUND FAULT for Cabinet 2 while
/// the maze chase plays behind its switch (#233 slice H moves it into
/// `CABINETS`).
fn marquee_name(cabinet: usize, tuning: &Tuning) -> &'static str {
    if cabinet == crate::cabinets::maze::CABINET && tuning.maze.enabled {
        crate::cabinets::maze::MARQUEE
    } else {
        CABINETS[cabinet].marquee
    }
}

fn label(
    mut commands: Commands,
    session: Res<Session>,
    tuning: Res<Tuning>,
    mut images: ResMut<Assets<Image>>,
    mut layouts: ResMut<Assets<TextureAtlasLayout>>,
) {
    let info = &CABINETS[session.cabinet];
    commands.spawn((
        DemoMarquee,
        marquee::bundle(
            marquee_name(session.cabinet, &tuning),
            info.accent,
            marquee::BIG,
            &mut images,
            &mut layouts,
        ),
        Transform::from_xyz(0.0, MARQUEE_Y, 20.0),
        DespawnOnExit(Screen::Playing),
    ));
    let at = label_at(session.cabinet, &tuning);
    commands.spawn((
        text_at(
            PixelText::new("DEMO  PRESS ANY BUTTON", Color::WHITE).aligned(Align::Right),
            at.x,
            at.y,
            1,
        ),
        Blink::every(0.6),
        DespawnOnExit(Screen::Playing),
    ));
}

fn hide_marquee(demo: Res<Demo>, mut marquees: Query<&mut Visibility, With<DemoMarquee>>) {
    if demo.elapsed >= MARQUEE_SECONDS {
        for mut visibility in &mut marquees {
            visibility.set_if_neq(Visibility::Hidden);
        }
    }
}

fn demo_on(demo: Option<Res<Demo>>) -> bool {
    demo.is_some()
}

pub struct DemoPlugin;

impl Plugin for DemoPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<DemoCursor>()
            .add_systems(
                OnEnter(Screen::Playing),
                label.run_if(demo_on).run_if(session_is_demo),
            )
            .add_systems(
                PreUpdate,
                drive
                    .after(read_controls)
                    .run_if(demo_on)
                    .run_if(in_state(Screen::Playing)),
            )
            .add_systems(
                Update,
                hide_marquee
                    .run_if(demo_on)
                    .run_if(in_state(Screen::Playing)),
            );
    }
}

fn session_is_demo(session: Option<Res<Session>>) -> bool {
    session.is_some_and(|s| s.mode == Mode::Demo)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_maze_chase_demo_shows_its_own_marquee_while_behind_its_switch() {
        let mut t = Tuning::default();
        assert_eq!(marquee_name(1, &t), CABINETS[1].marquee);
        t.maze.enabled = true;
        assert_eq!(marquee_name(1, &t), "GROUND FAULT");
        assert_eq!(marquee_name(0, &t), CABINETS[0].marquee);
        // Its "DEMO" line keeps off the maze strip along the bottom.
        let strip_top =
            crate::cabinets::maze::grid::ORIGIN.y - 18.0 * crate::cabinets::maze::grid::TILE;
        assert!(label_at(1, &t).y > strip_top + 12.0);
        assert_eq!(label_at(0, &t), LABEL_AT);
    }

    #[test]
    fn script_plays_in_order_and_loops() {
        assert_eq!(buttons_at(SIDE_SHOOTER, 0.0), &[A]);
        assert_eq!(buttons_at(SIDE_SHOOTER, 1.0), &[A, Up]);
        let total: f32 = SIDE_SHOOTER.iter().map(|(len, _)| len).sum();
        assert_eq!(buttons_at(SIDE_SHOOTER, total + 0.1), &[A]);
    }

    #[test]
    fn the_scripted_cabinets_act() {
        for script in SCRIPTS.into_iter().flatten() {
            assert!(script.iter().all(|(len, _)| *len > 0.0));
            assert!(script.iter().any(|(_, b)| b.contains(&A)));
        }
    }

    #[test]
    fn scripting_replaces_the_devices_and_real_presses_still_show() {
        let mut controls = Controls::default();
        controls.script(&[A, Right]);
        assert!(controls.just_pressed(A) && controls.held(Right));
        assert!(!controls.device_pressed());
        controls.script(&[A]);
        assert!(!controls.just_pressed(A) && !controls.held(Right));
    }
}
