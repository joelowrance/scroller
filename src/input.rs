//! One control scheme for every Cabinet: four directions, A, B and Start,
//! from keyboard or gamepad.
//!
//! | Button | Keys                 | Gamepad                 |
//! |--------|----------------------|-------------------------|
//! | Move   | WASD, arrow keys     | D-pad, left stick       |
//! | A      | Space, Z             | South (A / Cross)       |
//! | B      | `;`, X               | East or West            |
//! | Start  | Enter, Escape        | Start                   |
//!
//! A pad is trusted only once it shows signs of life. A paired controller
//! that is switched off, or a pedal or throttle resting at one end, can
//! report a direction held from the moment it connects and never change
//! (#90). The browser may report it neutral first and the stuck state a
//! moment later, so whatever a pad reports in its first [`PAD_SETTLE_SECONDS`]
//! is its rest. After that, a stick counts only once it has moved away from
//! its rest, and a button only once it has been seen released. And on each
//! axis, a held key wins over the pads.

use bevy::platform::collections::HashMap;
use bevy::prelude::*;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Button {
    Up,
    Down,
    Left,
    Right,
    A,
    B,
    Start,
}

const ALL: [Button; 7] = [
    Button::Up,
    Button::Down,
    Button::Left,
    Button::Right,
    Button::A,
    Button::B,
    Button::Start,
];

/// This frame's state of every [`Button`], merged across all devices.
#[derive(Resource, Default)]
pub struct Controls {
    held: u8,
    previous: u8,
    /// A button went down on a real device this frame, whatever a scripted
    /// demo is feeding in as `held`.
    fresh: bool,
    /// The devices' state last frame.
    raw: u8,
}

impl Controls {
    /// Controls with these buttons just pressed, for tests.
    #[cfg(test)]
    pub fn pressing(buttons: &[Button]) -> Self {
        Self {
            held: buttons.iter().fold(0, |held, b| held | bit(*b)),
            previous: 0,
            fresh: false,
            raw: 0,
        }
    }

    /// Replaces the device state with scripted buttons (Attract Mode's demo).
    pub fn script(&mut self, buttons: &[Button]) {
        self.previous = self.held;
        self.held = buttons.iter().fold(0, |held, b| held | bit(*b));
    }

    /// Whether a real device button went down this frame, even while a demo
    /// is scripting the controls.
    pub fn device_pressed(&self) -> bool {
        self.fresh
    }

    pub fn held(&self, button: Button) -> bool {
        self.held & bit(button) != 0
    }

    pub fn just_pressed(&self, button: Button) -> bool {
        self.held & !self.previous & bit(button) != 0
    }

    /// Whether any button was pressed this frame.
    pub fn any_just_pressed(&self) -> bool {
        self.held & !self.previous != 0
    }

    /// Held direction as a vector (x right, y up), not normalized.
    pub fn direction(&self) -> Vec2 {
        let axis = |neg, pos| (self.held(pos) as i8 - self.held(neg) as i8) as f32;
        Vec2::new(
            axis(Button::Left, Button::Right),
            axis(Button::Down, Button::Up),
        )
    }
}

fn bit(button: Button) -> u8 {
    1 << button as u8
}

const STICK_THRESHOLD: f32 = 0.5;

fn keys_for(button: Button) -> &'static [KeyCode] {
    match button {
        Button::Up => &[KeyCode::KeyW, KeyCode::ArrowUp],
        Button::Down => &[KeyCode::KeyS, KeyCode::ArrowDown],
        Button::Left => &[KeyCode::KeyA, KeyCode::ArrowLeft],
        Button::Right => &[KeyCode::KeyD, KeyCode::ArrowRight],
        Button::A => &[KeyCode::Space, KeyCode::KeyZ],
        Button::B => &[KeyCode::Semicolon, KeyCode::KeyX],
        Button::Start => &[KeyCode::Enter, KeyCode::Escape],
    }
}

/// How long after connecting a pad's reports are taken as its rest.
const PAD_SETTLE_SECONDS: f32 = 0.5;

/// How far a stick must move from where it rested at connect before it
/// counts.
const STICK_WAKE: f32 = 0.25;

/// The pad's buttons as [`Button`] bits, from its D-pad and face buttons.
fn pad_buttons(pad: &Gamepad) -> u8 {
    let mut held = 0;
    for (button, pad_buttons) in [
        (Button::Up, &[GamepadButton::DPadUp][..]),
        (Button::Down, &[GamepadButton::DPadDown]),
        (Button::Left, &[GamepadButton::DPadLeft]),
        (Button::Right, &[GamepadButton::DPadRight]),
        (Button::A, &[GamepadButton::South]),
        (Button::B, &[GamepadButton::East, GamepadButton::West]),
        (Button::Start, &[GamepadButton::Start]),
    ] {
        if pad_buttons.iter().any(|b| pad.pressed(*b)) {
            held |= bit(button);
        }
    }
    held
}

/// The stick's direction as [`Button`] bits.
fn stick_buttons(stick: Vec2) -> u8 {
    let mut held = 0;
    for (on, button) in [
        (stick.y > STICK_THRESHOLD, Button::Up),
        (stick.y < -STICK_THRESHOLD, Button::Down),
        (stick.x < -STICK_THRESHOLD, Button::Left),
        (stick.x > STICK_THRESHOLD, Button::Right),
    ] {
        if on {
            held |= bit(button);
        }
    }
    held
}

/// What one pad has shown since it connected.
#[derive(Clone, Copy, Debug)]
pub struct PadTrust {
    /// Seconds since the pad connected, up to [`PAD_SETTLE_SECONDS`].
    age: f32,
    /// The stick's position when the pad connected.
    stick_rest: Vec2,
    /// The stick has moved away from that rest.
    stick_live: bool,
    /// Buttons seen released at least once.
    released: u8,
}

impl PadTrust {
    fn first_seen(stick: Vec2, buttons: u8) -> Self {
        Self {
            age: 0.0,
            stick_rest: stick,
            stick_live: false,
            released: !buttons,
        }
    }

    /// The buttons this pad holds this frame, `dt` seconds after the last
    /// read, leaving out a stick and buttons that haven't changed since the
    /// pad settled.
    fn held(&mut self, stick: Vec2, buttons: u8, dt: f32) -> u8 {
        if self.age < PAD_SETTLE_SECONDS {
            self.age += dt;
            *self = Self {
                age: self.age,
                ..Self::first_seen(stick, buttons)
            };
            return 0;
        }
        self.released |= !buttons;
        self.stick_live |= stick.distance(self.stick_rest) > STICK_WAKE;
        let stick = if self.stick_live {
            stick_buttons(stick)
        } else {
            0
        };
        (buttons & self.released) | stick
    }
}

/// Merges the keyboard with the pads: on each axis, a held key wins.
fn merge(keys: u8, pads: u8) -> u8 {
    let mut pads = pads;
    for axis in [
        bit(Button::Left) | bit(Button::Right),
        bit(Button::Up) | bit(Button::Down),
    ] {
        if keys & axis != 0 {
            pads &= !axis;
        }
    }
    keys | pads
}

pub fn read_controls(
    time: Res<Time<Real>>,
    keyboard: Res<ButtonInput<KeyCode>>,
    gamepads: Query<(Entity, &Gamepad)>,
    mut trust: Local<HashMap<Entity, PadTrust>>,
    mut controls: ResMut<Controls>,
) {
    let mut keys = 0;
    for button in ALL {
        let codes = keys_for(button).iter().copied();
        // A tap that went down and up within one frame still counts as a press.
        if keyboard.any_pressed(codes.clone()) || keyboard.any_just_pressed(codes) {
            keys |= bit(button);
        }
    }
    trust.retain(|entity, _| gamepads.contains(*entity));
    let mut pads = 0;
    for (entity, pad) in &gamepads {
        let (stick, buttons) = (pad.left_stick(), pad_buttons(pad));
        pads |= trust
            .entry(entity)
            .or_insert_with(|| PadTrust::first_seen(stick, buttons))
            .held(stick, buttons, time.delta_secs());
    }
    let held = merge(keys, pads);
    // Compared with the last device read, not a scripted frame.
    controls.fresh = held & !controls.raw != 0;
    controls.raw = held;
    controls.previous = controls.held;
    controls.held = held;
}

pub struct InputPlugin;

impl Plugin for InputPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Controls>()
            .add_systems(PreUpdate, read_controls.after(bevy::input::InputSystems));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn just_pressed_only_on_the_first_frame() {
        let mut c = Controls {
            held: bit(Button::A),
            ..default()
        };
        assert!(c.just_pressed(Button::A));
        c.previous = c.held;
        assert!(c.held(Button::A));
        assert!(!c.just_pressed(Button::A));
    }

    #[test]
    fn opposite_directions_cancel() {
        let c = Controls {
            held: bit(Button::Left) | bit(Button::Right) | bit(Button::Up),
            ..default()
        };
        assert_eq!(c.direction(), Vec2::new(0.0, 1.0));
    }

    const LEFT: u8 = 1 << Button::Left as u8;
    const RIGHT: u8 = 1 << Button::Right as u8;
    const UP: u8 = 1 << Button::Up as u8;
    const A: u8 = 1 << Button::A as u8;

    /// A pad first seen with this stick and these buttons, already settled.
    fn settled(stick: Vec2, buttons: u8) -> PadTrust {
        let mut pad = PadTrust::first_seen(stick, buttons);
        assert_eq!(pad.held(stick, buttons, PAD_SETTLE_SECONDS), 0);
        pad
    }

    #[test]
    fn a_stick_stuck_since_connect_is_ignored_until_it_moves() {
        let stuck = Vec2::new(-1.0, 0.0);
        let mut pad = settled(stuck, 0);
        assert_eq!(pad.held(stuck, 0, 0.1), 0);
        assert_eq!(pad.held(Vec2::ZERO, 0, 0.1), 0, "moved back to the middle");
        assert_eq!(pad.held(stuck, 0, 0.1), LEFT, "now a live stick");
    }

    #[test]
    fn what_a_pad_reports_while_settling_is_its_rest() {
        // Neutral when it connects, stuck a moment later.
        let mut pad = PadTrust::first_seen(Vec2::ZERO, 0);
        assert_eq!(pad.held(Vec2::new(-1.0, 0.0), RIGHT, 0.1), 0);
        assert_eq!(pad.held(Vec2::new(-1.0, 0.0), RIGHT, PAD_SETTLE_SECONDS), 0);
        assert_eq!(pad.held(Vec2::new(-1.0, 0.0), RIGHT, 0.1), 0, "still stuck");
    }

    #[test]
    fn a_stick_resting_in_the_middle_works_once_settled() {
        let mut pad = settled(Vec2::ZERO, 0);
        assert_eq!(pad.held(Vec2::new(0.9, 0.0), 0, 0.1), RIGHT);
    }

    #[test]
    fn a_button_held_since_connect_counts_only_after_a_release() {
        let mut pad = settled(Vec2::ZERO, LEFT | A);
        assert_eq!(pad.held(Vec2::ZERO, LEFT | A, 0.1), 0);
        assert_eq!(pad.held(Vec2::ZERO, LEFT, 0.1), 0, "A released");
        assert_eq!(pad.held(Vec2::ZERO, LEFT | A, 0.1), A);
    }

    #[test]
    fn keys_win_over_the_pads_on_their_axis_only() {
        assert_eq!(merge(RIGHT, LEFT | UP), RIGHT | UP);
        assert_eq!(merge(UP, LEFT), UP | LEFT);
        assert_eq!(merge(0, LEFT), LEFT);
    }

    /// The App with the real input systems and a pad already connected.
    fn app_with_pad(pad: Gamepad) -> (App, Entity) {
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, bevy::input::InputPlugin, InputPlugin))
            .insert_resource(bevy::time::TimeUpdateStrategy::ManualDuration(
                std::time::Duration::from_millis(100),
            ));
        let entity = app.world_mut().spawn(pad).id();
        // Past the pad's settling time.
        for _ in 0..10 {
            app.update();
        }
        (app, entity)
    }

    fn press_key(app: &mut App, key: KeyCode, down: bool) {
        let mut keys = app.world_mut().resource_mut::<ButtonInput<KeyCode>>();
        if down {
            keys.press(key);
        } else {
            keys.release(key);
        }
    }

    fn direction(app: &App) -> Vec2 {
        app.world().resource::<Controls>().direction()
    }

    fn ghost(pad: &mut Gamepad) {
        pad.analog_mut().set(GamepadAxis::LeftStickX, -1.0);
        pad.digital_mut().press(GamepadButton::DPadRight);
    }

    /// Each direction key steers, whatever the pads report.
    fn keys_steer(app: &mut App) {
        for (key, want) in [
            (KeyCode::ArrowRight, Vec2::X),
            (KeyCode::ArrowLeft, Vec2::NEG_X),
            (KeyCode::KeyD, Vec2::X),
            (KeyCode::KeyA, Vec2::NEG_X),
            (KeyCode::ArrowUp, Vec2::Y),
        ] {
            press_key(app, key, true);
            app.update();
            assert_eq!(direction(app), want, "{key:?}");
            press_key(app, key, false);
            app.update();
        }
    }

    #[test]
    fn a_pad_stuck_since_connect_does_not_block_the_keyboard() {
        // #90: a paired controller that is switched off reports its stick
        // hard left and its D-pad right, and never changes.
        let mut pad = Gamepad::default();
        ghost(&mut pad);
        let (mut app, _) = app_with_pad(pad);
        assert_eq!(direction(&app), Vec2::ZERO, "the ghost alone holds nothing");
        keys_steer(&mut app);
    }

    #[test]
    fn a_pad_stuck_after_settling_does_not_block_the_keyboard() {
        let (mut app, pad) = app_with_pad(Gamepad::default());
        ghost(&mut app.world_mut().get_mut::<Gamepad>(pad).unwrap());
        app.update();
        keys_steer(&mut app);
    }

    #[test]
    fn a_live_pad_still_steers() {
        let (mut app, pad) = app_with_pad(Gamepad::default());
        let set = |app: &mut App, x: f32| {
            let mut e = app.world_mut().entity_mut(pad);
            e.get_mut::<Gamepad>()
                .unwrap()
                .analog_mut()
                .set(GamepadAxis::LeftStickX, x);
        };
        set(&mut app, 1.0);
        app.update();
        assert_eq!(direction(&app), Vec2::X);
        app.world_mut()
            .entity_mut(pad)
            .get_mut::<Gamepad>()
            .unwrap()
            .digital_mut()
            .press(GamepadButton::DPadUp);
        app.update();
        assert_eq!(direction(&app), Vec2::new(1.0, 1.0));
        // A key on the same axis wins over the stick.
        press_key(&mut app, KeyCode::ArrowLeft, true);
        app.update();
        assert_eq!(direction(&app), Vec2::new(-1.0, 1.0));
    }
}
