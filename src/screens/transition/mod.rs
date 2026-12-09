//! Cabinet Transitions.
//!
//! Each of the three is its own unique sequence:
//!
//! - 1 → 2, the Wren banks upward and the view turns 90°: [`bank_up`]. Into
//!   the driver (#206), the Wren climbs out of the shaft, the view tilts to
//!   overhead and the Hero takes the Kestrel: [`salt`].
//! - 2 → 3, the Hero ejects and parachutes down to land on foot: [`eject`].
//!   Out of the driver (#206), a Root flips the Kestrel over the Sink's lip,
//!   the view tilts back to side-on and the Hero slides down after it:
//!   [`flip`].
//! - 3 → 4, the Hero reaches the tower and climbs; the view pans up: [`climb`].

use bevy::prelude::*;

use crate::cabinets::CABINETS;
use crate::run::Session;

mod bank_up;
mod climb;
mod eject;
mod flip;
mod fx;
mod salt;

/// Whether the Transition starting now is the 1 → 2 one.
/// `session.cabinet` is already the incoming Cabinet.
fn into_cabinet_2(session: Res<Session>) -> bool {
    session.cabinet == 1
}

/// Whether the Transition starting now is the 2 → 3 one.
fn into_cabinet_3(session: Res<Session>) -> bool {
    session.cabinet == 2
}

/// Whether the Transition starting now is the 3 → 4 one.
fn into_cabinet_4(session: Res<Session>) -> bool {
    session.cabinet == 3
}

/// Shown under the cleared Cabinet's marquee as it signs off.
const CLEARED: &str = "CLEAR!";

/// "CABINET <N>  <GENRE>", shown under the incoming Cabinet's marquee name.
fn subtitle(cabinet: usize) -> String {
    format!("CABINET {}  {}", cabinet + 1, CABINETS[cabinet].genre)
}

/// A Cabinet's lit marquee, centred at (`x`, `y`) over everything else and hidden
/// until its caption span shows it. It flickers on, for the incoming
/// Cabinet; the one just cleared also gets
/// [`MarqueeLights::already_on`](crate::presentation::marquee::MarqueeLights::already_on),
/// since that machine has been running all along.
fn marquee(
    cabinet: usize,
    x: f32,
    y: f32,
    images: &mut Assets<Image>,
    layouts: &mut Assets<TextureAtlasLayout>,
) -> impl Bundle + use<> {
    (
        crate::presentation::marquee::bundle(
            CABINETS[cabinet].marquee,
            CABINETS[cabinet].accent,
            crate::presentation::marquee::BIG,
            images,
            layouts,
        ),
        Transform::from_xyz(x.round(), y.round(), 9.6),
        Visibility::Hidden,
        DespawnOnExit(crate::flow::Screen::CabinetTransition),
    )
}

/// A stretch of the sequence, from `.0` to `.1` seconds.
#[derive(Clone, Copy, Debug)]
pub(super) struct Span(pub(super) f32, pub(super) f32);

impl Span {
    /// 0 before the span, 1 after it, linear within.
    pub(super) fn at(self, t: f32) -> f32 {
        ((t - self.0) / (self.1 - self.0)).clamp(0.0, 1.0)
    }

    pub(super) fn contains(self, t: f32) -> bool {
        (self.0..self.1).contains(&t)
    }
}

/// A repeatable pseudo-random number in 0..1.
fn noise(i: u32, salt: u32) -> f32 {
    let mut x = i.wrapping_mul(0x9E37_79B9) ^ salt.wrapping_mul(0x85EB_CA6B);
    x ^= x >> 15;
    x = x.wrapping_mul(0x2C1B_3C6D);
    x ^= x >> 12;
    (x & 0xFFFF) as f32 / 65535.0
}

/// The debug speed for a Transition (`transition_time_scale`, needs
/// `debug_keys`), so its beats can be watched or screenshot slowly.
fn slow_down(tuning: Res<crate::tuning::Tuning>, mut time: ResMut<Time<Virtual>>) {
    if tuning.debug_keys {
        time.set_relative_speed(tuning.transition_time_scale.clamp(0.02, 20.0));
    }
}

fn normal_speed(mut time: ResMut<Time<Virtual>>) {
    time.set_relative_speed(1.0);
}

pub struct TransitionPlugin;

impl Plugin for TransitionPlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins((
            bank_up::BankUpPlugin,
            eject::EjectPlugin,
            climb::ClimbPlugin,
            salt::SaltPlugin,
            flip::FlipPlugin,
        ))
        .init_resource::<fx::Trauma>()
        .add_systems(OnEnter(crate::flow::Screen::CabinetTransition), slow_down)
        .add_systems(
            Update,
            (fx::run, fx::shake).run_if(in_state(crate::flow::Screen::CabinetTransition)),
        )
        .add_systems(
            OnExit(crate::flow::Screen::CabinetTransition),
            (normal_speed, fx::settle),
        );
    }
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use bevy::state::app::StatesPlugin;
    use bevy::time::TimeUpdateStrategy;

    use super::*;
    use crate::audio::PlaySfx;
    use crate::audio::{Song, TransitionMusic};
    use crate::cabinets::side_shooter::WrenLastSeen;
    use crate::display::Backdrop;
    use crate::flow::{CardReason, Screen};
    use crate::tuning::Tuning;

    #[test]
    fn captions_name_the_cabinets_by_marquee_and_fit_the_canvas() {
        assert_eq!(subtitle(1), "CABINET 2  TOP-DOWN DRIVER");
        assert_eq!(CABINETS[1].marquee, "HEADLONG");
        let width = |text: &str, scale: u32| text.len() as u32 * crate::font::CELL_W * scale;
        for (i, info) in CABINETS.iter().enumerate() {
            assert!(width(info.marquee, 2) <= crate::display::WIDTH);
            assert!(
                width(&subtitle(i), 1) <= crate::display::WIDTH,
                "{}",
                subtitle(i)
            );
        }
    }

    /// A Transition into Cabinet `to`, run until it hands over.
    fn run_transition(to: usize) -> App {
        run_transition_with(to, Tuning::default())
    }

    fn run_transition_with(to: usize, tuning: Tuning) -> App {
        let mut session = Session::new_run(&tuning);
        session.cabinet = to;
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, StatesPlugin))
            .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_millis(
                100,
            )))
            .insert_resource(tuning)
            .insert_resource(session)
            .insert_resource(Backdrop(Color::BLACK))
            .init_resource::<TransitionMusic>()
            .init_resource::<WrenLastSeen>()
            .init_resource::<crate::cabinets::thrust_flier::WrenLastSeen>()
            .init_resource::<crate::cabinets::driver::KestrelLastSeen>()
            .add_message::<PlaySfx>()
            .init_resource::<crate::sprites::Sprites>()
            .init_resource::<Assets<Image>>()
            .init_resource::<Assets<TextureAtlasLayout>>()
            .init_state::<Screen>()
            .add_plugins(TransitionPlugin);
        app.world_mut()
            .resource_mut::<NextState<Screen>>()
            .set(Screen::CabinetTransition);
        app.update();
        app
    }

    fn screen(app: &App) -> Screen {
        *app.world().resource::<State<Screen>>().get()
    }

    #[test]
    fn one_to_two_banks_up_then_shows_cabinet_2s_stage_card() {
        let mut app = run_transition(1);
        assert_eq!(
            app.world().resource::<TransitionMusic>().0,
            Some(Song::BankUp)
        );
        let mut frames = 0;
        while screen(&app) == Screen::CabinetTransition {
            app.update();
            frames += 1;
            assert!(frames < 65, "still in the Transition after 6.5 s");
        }
        assert!(frames >= 54, "about 5.5 seconds, took {frames} frames");
        assert_eq!(screen(&app), Screen::StageCard);
        assert_eq!(
            *app.world().resource::<CardReason>(),
            CardReason::AfterTransition
        );
        assert_eq!(app.world().resource::<Backdrop>().0, CABINETS[1].backdrop);
        let mut sprites = app.world_mut().query::<&Sprite>();
        assert_eq!(sprites.iter(app.world()).count(), 0, "all cleaned up");
    }

    #[test]
    fn one_to_two_into_the_driver_lands_the_wren_then_shows_cabinet_2s_stage_card() {
        let mut tuning = Tuning::default();
        tuning.driver.enabled = true;
        let mut app = run_transition_with(1, tuning);
        assert_eq!(
            app.world().resource::<TransitionMusic>().0,
            Some(Song::BankUp)
        );
        let mut frames = 0;
        while screen(&app) == Screen::CabinetTransition {
            app.update();
            frames += 1;
            assert!(frames < 85, "still in the Transition after 8.5 s");
        }
        assert!(frames >= 74, "about 7.5 seconds, took {frames} frames");
        assert_eq!(screen(&app), Screen::StageCard);
        assert_eq!(
            *app.world().resource::<CardReason>(),
            CardReason::AfterTransition
        );
        assert_eq!(app.world().resource::<Backdrop>().0, CABINETS[1].backdrop);
        let mut sprites = app.world_mut().query::<&Sprite>();
        assert_eq!(sprites.iter(app.world()).count(), 0, "all cleaned up");
    }

    #[test]
    fn two_to_three_ejects_then_shows_cabinet_3s_stage_card() {
        let mut app = run_transition(2);
        assert_eq!(
            app.world().resource::<TransitionMusic>().0,
            Some(Song::BailOut)
        );
        let mut frames = 0;
        while screen(&app) == Screen::CabinetTransition {
            app.update();
            frames += 1;
            assert!(frames < 70, "still in the Transition after 7 s");
        }
        assert!(frames >= 59, "about 6 seconds, took {frames} frames");
        assert_eq!(screen(&app), Screen::StageCard);
        assert_eq!(
            *app.world().resource::<CardReason>(),
            CardReason::AfterTransition
        );
        assert_eq!(app.world().resource::<Backdrop>().0, CABINETS[2].backdrop);
        let mut sprites = app.world_mut().query::<&Sprite>();
        assert_eq!(sprites.iter(app.world()).count(), 0, "all cleaned up");
    }

    #[test]
    fn two_to_three_out_of_the_driver_flips_the_kestrel_then_shows_cabinet_3s_stage_card() {
        let mut tuning = Tuning::default();
        tuning.driver.enabled = true;
        let mut app = run_transition_with(2, tuning);
        assert_eq!(
            app.world().resource::<TransitionMusic>().0,
            Some(Song::BailOut)
        );
        assert!(
            app.world()
                .get_resource::<crate::cabinets::driver::road::Road>()
                .is_some(),
            "the road is drawn by play's own code"
        );
        let mut frames = 0;
        while screen(&app) == Screen::CabinetTransition {
            app.update();
            frames += 1;
            assert!(frames < 75, "still in the Transition after 7.5 s");
        }
        assert!(frames >= 64, "about 6.5 seconds, took {frames} frames");
        assert_eq!(screen(&app), Screen::StageCard);
        assert_eq!(
            *app.world().resource::<CardReason>(),
            CardReason::AfterTransition
        );
        assert_eq!(app.world().resource::<Backdrop>().0, CABINETS[2].backdrop);
        let mut sprites = app.world_mut().query::<&Sprite>();
        assert_eq!(sprites.iter(app.world()).count(), 0, "all cleaned up");
        let world = app.world();
        assert!(
            world
                .get_resource::<crate::cabinets::driver::road::Road>()
                .is_none()
                && world
                    .get_resource::<crate::cabinets::driver::RoadCamera>()
                    .is_none(),
            "the road's resources are gone"
        );
    }

    #[test]
    fn three_to_four_climbs_then_shows_cabinet_4s_stage_card() {
        let mut app = run_transition(3);
        assert_eq!(
            app.world().resource::<TransitionMusic>().0,
            Some(Song::Upswing)
        );
        let mut frames = 0;
        while screen(&app) == Screen::CabinetTransition {
            app.update();
            frames += 1;
            assert!(frames < 65, "still in the Transition after 6.5 s");
        }
        assert!(frames >= 54, "about 5.5 seconds, took {frames} frames");
        assert_eq!(screen(&app), Screen::StageCard);
        assert_eq!(
            *app.world().resource::<CardReason>(),
            CardReason::AfterTransition
        );
        assert_eq!(app.world().resource::<Backdrop>().0, CABINETS[3].backdrop);
        let mut sprites = app.world_mut().query::<&Sprite>();
        assert_eq!(sprites.iter(app.world()).count(), 0, "all cleaned up");
    }
}
