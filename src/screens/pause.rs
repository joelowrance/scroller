//! Pausing during a Stage. Quitting from here forfeits the Run, because the
//! Save was used up when the Stage began.

use bevy::prelude::*;
use bevy::window::WindowFocused;

use super::menu::Menu;
use crate::cabinets::{CABINET_COUNT, CABINETS};
use crate::display::{HEIGHT, WIDTH};
use crate::flow::{Paused, Screen};
use crate::font::{PixelText, text_at};
use crate::input::{Button, Controls};
use crate::presentation::marquee;
use crate::run::{Mode, Session};

const RESUME: &str = "RESUME";
const QUIT_RUN: &str = "QUIT RUN";
const QUIT_PRACTICE: &str = "QUIT PRACTICE";

#[derive(Component)]
struct PauseOverlay;

#[derive(Component)]
struct PauseMenu;

/// The panel: an empty lit marquee in the Cabinet's accent, centred, with
/// the overlay's text on it.
const PANEL: (usize, usize) = (208, 116);
/// Above the dimmed Stage, and above anything a Cabinet draws.
const Z: f32 = 80.0;
const WARNING_COLOR: Color = Color::srgb(1.0, 0.45, 0.4);
const SHADOW: Color = Color::srgb(0.0, 0.0, 0.0);

fn toggle(
    mut commands: Commands,
    controls: Res<Controls>,
    session: Res<Session>,
    mut paused: ResMut<Paused>,
    mut time: ResMut<Time<Virtual>>,
    overlay: Query<Entity, With<PauseOverlay>>,
    menu: Query<&Menu, With<PauseMenu>>,
    mut next: ResMut<NextState<Screen>>,
    mut focus: MessageReader<WindowFocused>,
    mut images: ResMut<Assets<Image>>,
    mut layouts: ResMut<Assets<TextureAtlasLayout>>,
) {
    // Losing window focus mid-Stage pauses, so a Run is never lost to a stray click.
    let lost_focus = focus.read().any(|f| !f.focused);
    if !paused.0 {
        if controls.just_pressed(Button::Start) || lost_focus {
            paused.0 = true;
            time.pause();
            spawn_overlay(&mut commands, &session, &mut images, &mut layouts);
        }
        return;
    }

    let choice = if controls.just_pressed(Button::Start) || controls.just_pressed(Button::B) {
        Some(RESUME)
    } else if controls.just_pressed(Button::A) {
        menu.single().ok().map(|m| m.selected_item())
    } else {
        None
    };
    match choice {
        Some(RESUME) => {
            paused.0 = false;
            time.unpause();
            for e in &overlay {
                commands.entity(e).despawn();
            }
        }
        Some(QUIT_RUN) => next.set(Screen::GameOver),
        Some(QUIT_PRACTICE) => next.set(Screen::PracticeSelect),
        _ => {}
    }
}

fn spawn_overlay(
    commands: &mut Commands,
    session: &Session,
    images: &mut Assets<Image>,
    layouts: &mut Assets<TextureAtlasLayout>,
) {
    let (quit, warning) = match session.mode {
        Mode::Run => (QUIT_RUN, "QUITTING NOW ENDS THIS RUN"),
        Mode::Practice | Mode::Demo => (QUIT_PRACTICE, ""),
    };
    let info = &CABINETS[session.cabinet.min(CABINET_COUNT - 1)];
    let place = match session.mode {
        Mode::Practice => format!("{}  PRACTICE", info.marquee),
        _ => format!(
            "{}  STAGE {}-{}",
            info.marquee,
            session.cabinet + 1,
            session.stage + 1
        ),
    };
    let menu = Menu::new(vec![RESUME, quit], Color::srgb(1.0, 0.85, 0.2)).spawn(commands, -8.0);
    commands.entity(menu).insert(PauseMenu);
    commands
        .spawn((
            PauseOverlay,
            Sprite::from_color(
                Color::srgba(0.0, 0.0, 0.0, 0.6),
                Vec2::new(WIDTH as f32, HEIGHT as f32),
            ),
            Transform::from_xyz(0.0, 0.0, Z),
            DespawnOnExit(Screen::Playing),
        ))
        .add_child(menu)
        .with_children(|p| {
            p.spawn((
                marquee::frame_bundle(PANEL.0, PANEL.1, info.accent, marquee::BIG, images, layouts),
                Transform::from_xyz(0.0, 0.0, 1.0),
            ));
            for (text, color, y, scale) in [
                ("PAUSED", Color::WHITE, 30.0, 3),
                (place.as_str(), info.accent, 8.0, 1),
                (warning, WARNING_COLOR, -40.0, 1),
            ] {
                p.spawn(text_at(
                    PixelText::new(text, color).shadowed(SHADOW),
                    0.0,
                    y,
                    scale,
                ));
            }
        });
}

pub struct PausePlugin;

impl Plugin for PausePlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Update, toggle.run_if(in_state(Screen::Playing)));
    }
}
