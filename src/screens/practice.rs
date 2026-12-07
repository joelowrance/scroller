//! Choosing a cleared Cabinet to Practice.

use bevy::prelude::*;

use crate::cabinets::{CABINET_COUNT, CABINETS};
use crate::display::Backdrop;
use crate::flow::{Progress, Screen, start_practice};
use crate::font::{Align, CELL_H, PixelText, text_at};
use crate::input::{Button, Controls};
use crate::run::{Mode, Session};
use crate::tuning::Tuning;

const ROW_SPACING: f32 = CELL_H as f32 + 10.0;

#[derive(Resource)]
struct Cursor(usize);

#[derive(Component)]
struct Row(usize);

/// Where the cursor starts: on the Cabinet just Practised, if there was one,
/// otherwise on the first cleared Cabinet.
fn starting_row(progress: &Progress, session: Option<&Session>) -> usize {
    session
        .filter(|s| s.mode == Mode::Practice && progress.cleared.get(s.cabinet) == Some(&true))
        .map(|s| s.cabinet)
        .or_else(|| progress.cleared.iter().position(|c| *c))
        .unwrap_or(0)
}

fn spawn(
    mut commands: Commands,
    progress: Res<Progress>,
    session: Option<Res<Session>>,
    mut backdrop: ResMut<Backdrop>,
) {
    backdrop.0 = Color::srgb(0.02, 0.0, 0.06);
    commands.insert_resource(Cursor(starting_row(&progress, session.as_deref())));
    let root = (
        Transform::default(),
        Visibility::default(),
        DespawnOnExit(Screen::PracticeSelect),
    );
    commands.spawn(root).with_children(|p| {
        p.spawn(text_at(
            PixelText::new("PRACTICE", Color::srgb(1.0, 0.85, 0.2)),
            0.0,
            90.0,
            2,
        ));
        for i in 0..CABINET_COUNT {
            p.spawn((
                Row(i),
                text_at(
                    PixelText::new("", Color::WHITE).aligned(Align::Left),
                    -130.0,
                    40.0 - i as f32 * ROW_SPACING,
                    1,
                ),
            ));
        }
        p.spawn(text_at(
            PixelText::new("A: PLAY    B: BACK", Color::srgb(0.6, 0.6, 0.6)),
            0.0,
            -90.0,
            1,
        ));
    });
}

fn update(
    mut commands: Commands,
    controls: Res<Controls>,
    tuning: Res<Tuning>,
    progress: Res<Progress>,
    mut cursor: ResMut<Cursor>,
    mut rows: Query<(&Row, &mut PixelText)>,
    mut next: ResMut<NextState<Screen>>,
) {
    if controls.just_pressed(Button::Down) {
        cursor.0 = (cursor.0 + 1) % CABINET_COUNT;
    }
    if controls.just_pressed(Button::Up) {
        cursor.0 = (cursor.0 + CABINET_COUNT - 1) % CABINET_COUNT;
    }
    for (row, mut text) in &mut rows {
        let unlocked = progress.cleared[row.0];
        let name = if unlocked {
            CABINETS[row.0].marquee
        } else {
            "LOCKED"
        };
        let marker = if row.0 == cursor.0 { ">" } else { " " };
        let wanted = format!("{marker} {}  {name}", row.0 + 1);
        let color = match (row.0 == cursor.0, unlocked) {
            (_, false) => Color::srgb(0.35, 0.35, 0.35),
            (true, true) => CABINETS[row.0].accent,
            (false, true) => Color::WHITE,
        };
        if text.text != wanted || text.color != color {
            text.text = wanted;
            text.color = color;
        }
    }
    if controls.just_pressed(Button::B) {
        next.set(Screen::Title);
    } else if controls.just_pressed(Button::A) && progress.cleared[cursor.0] {
        start_practice(&mut commands, cursor.0, &tuning, &mut next);
    }
}

pub struct PracticePlugin;

impl Plugin for PracticePlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(OnEnter(Screen::PracticeSelect), spawn)
            .add_systems(Update, update.run_if(in_state(Screen::PracticeSelect)));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn progress(cleared: &[usize]) -> Progress {
        let mut p = Progress::default();
        for &i in cleared {
            p.cleared[i] = true;
        }
        p
    }

    #[test]
    fn cursor_starts_on_the_first_cleared_cabinet() {
        assert_eq!(starting_row(&progress(&[1, 2]), None), 1);
        assert_eq!(starting_row(&progress(&[]), None), 0);
    }

    #[test]
    fn cursor_stays_on_the_cabinet_just_practised() {
        let t = Tuning::default();
        let session = Session::new_practice(2, &t);
        assert_eq!(starting_row(&progress(&[0, 1, 2]), Some(&session)), 2);
    }

    #[test]
    fn a_run_or_demo_session_does_not_move_the_cursor() {
        let t = Tuning::default();
        let mut session = Session::new_practice(2, &t);
        session.mode = Mode::Run;
        assert_eq!(starting_row(&progress(&[0, 1, 2]), Some(&session)), 0);
        session.mode = Mode::Demo;
        assert_eq!(starting_row(&progress(&[0, 1, 2]), Some(&session)), 0);
    }
}
