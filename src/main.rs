// Bevy systems routinely take many parameters and nested query types.
#![allow(clippy::too_many_arguments, clippy::type_complexity)]

mod audio;
mod cabinets;
mod demo;
mod display;
mod flow;
mod font;
mod highscore;
mod input;
mod kit;
mod presentation;
mod run;
mod screens;
mod sprites;
mod storage;
mod tuning;

use bevy::prelude::*;
use bevy::winit::{UpdateMode, WinitSettings};

fn main() {
    let mut app = App::new();
    app.add_plugins(
        DefaultPlugins
            .set(WindowPlugin {
                primary_window: Some(Window {
                    title: "ONE MORE CREDIT".into(),
                    // 3× the 320×240 canvas.
                    resolution: (960, 720).into(),
                    // Web: fill the page; the canvas is letterboxed inside.
                    fit_canvas_to_parent: true,
                    canvas: Some("#game".into()),
                    ..default()
                }),
                ..default()
            })
            .set(ImagePlugin::default_nearest()),
    )
    // An arcade game keeps running at full speed even without window focus
    // (a Stage auto-pauses instead; see screens/pause.rs).
    .insert_resource(WinitSettings {
        focused_mode: UpdateMode::Continuous,
        unfocused_mode: UpdateMode::Continuous,
    })
    .add_plugins((
        tuning::TuningPlugin,
        display::DisplayPlugin,
        font::FontPlugin,
        sprites::SpritesPlugin,
        input::InputPlugin,
        flow::FlowPlugin,
        demo::DemoPlugin,
        kit::KitPlugin,
        cabinets::CabinetsPlugin,
        screens::ScreensPlugin,
        audio::AudioPlugin,
        presentation::PresentationPlugin,
    ));

    #[cfg(feature = "fps-log")]
    app.add_plugins((
        bevy::diagnostic::FrameTimeDiagnosticsPlugin::default(),
        bevy::diagnostic::EntityCountDiagnosticsPlugin::default(),
        bevy::diagnostic::LogDiagnosticsPlugin::default(),
    ));

    app.run();
}
