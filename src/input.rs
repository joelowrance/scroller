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
//! While the arena (Cabinet 3) holds the [`FreeAim`] resource, two extras
//! also count: a gamepad's right stick aims ([`Controls::aim`]), and the
//! mouse aims at its cursor ([`Controls::cursor`]), with the left button as
//! A and the right as B. Other Cabinets never see either. The mouse owns the
//! aim from when it moves (or clicks) over the canvas until the A key or
//! any pad input takes it back; the direction keys don't, so WASD and the
//! mouse play together.
//!
//! A pad is trusted only once it shows signs of life. A paired controller
//! that is switched off, or a pedal or throttle resting at one end, can
//! report a direction held from the moment it connects and never change
//! (#90). The browser may report it neutral first and the stuck state a
//! moment later, so whatever a pad reports in its first [`PAD_SETTLE_SECONDS`]
//! is its rest. After that, a stick counts only once it has moved away from
//! its rest, and a button only once it has been seen released. On each
//! axis, a held key wins over the pads, and whenever a key goes down or a
//! direction key is held the sticks and D-pads re-rest, so a pad that goes stuck later still can't
//! drag the Hero once the key is let go. The right stick follows the same
//! rules: it aims only once it has moved from its rest, and keys re-rest it.

use bevy::ecs::system::SystemParam;
use bevy::platform::collections::HashMap;
use bevy::prelude::*;
use bevy::window::PrimaryWindow;

use crate::display::{HALF_H, HALF_W, canvas_scale};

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

/// Present while a Cabinet aims freely (the arena): the right stick and the
/// mouse count only then.
#[derive(Resource, Default)]
pub struct FreeAim;

/// Which way the player is aiming, from [`Controls::aim_from`].
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Aim {
    /// The right stick is past half-way: aim and fire this way (unit length).
    Stick(Vec2),
    /// The mouse owns the aim: this way, from the Hero to the cursor (unit
    /// length). The left button fires.
    Mouse(Vec2),
}

impl Aim {
    /// The aim's direction, unit length.
    pub fn direction(self) -> Vec2 {
        match self {
            Aim::Stick(d) | Aim::Mouse(d) => d,
        }
    }
}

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
    /// The right stick's direction, unit length, while it is past half-way.
    aim: Option<Vec2>,
    /// The mouse cursor in game coordinates, while the mouse owns the aim.
    cursor: Option<Vec2>,
}

impl Controls {
    /// Controls with these buttons just pressed, for tests.
    #[cfg(test)]
    pub fn pressing(buttons: &[Button]) -> Self {
        Self {
            held: buttons.iter().fold(0, |held, b| held | bit(*b)),
            ..default()
        }
    }

    /// These controls with the right stick at `aim` and the mouse's cursor
    /// at `cursor`, for tests.
    #[cfg(test)]
    pub fn aiming(mut self, aim: Option<Vec2>, cursor: Option<Vec2>) -> Self {
        self.aim = aim;
        self.cursor = cursor;
        self
    }

    /// Replaces the device state with scripted buttons (Attract Mode's demo),
    /// with no aim from the right stick or the mouse.
    pub fn script(&mut self, buttons: &[Button]) {
        self.previous = self.held;
        self.held = buttons.iter().fold(0, |held, b| held | bit(*b));
        self.aim = None;
        self.cursor = None;
    }

    /// The right stick's direction (x right, y up, unit length) while it is
    /// pushed past half-way, under [`FreeAim`] only. The arena fires a stream
    /// this way whatever A does. The arena reads it through
    /// [`Self::aim_from`]; the tests read it here.
    #[cfg(test)]
    pub fn aim(&self) -> Option<Vec2> {
        self.aim
    }

    /// Where the mouse cursor is, in game coordinates, while the mouse owns
    /// the aim (under [`FreeAim`] only). The crosshair is drawn here.
    pub fn cursor(&self) -> Option<Vec2> {
        self.cursor
    }

    /// The aim for a Hero at `hero`: the right stick first, then the mouse.
    /// `None` when neither is aiming (or the cursor sits on the Hero), so
    /// the Hero's facing and A decide.
    pub fn aim_from(&self, hero: Vec2) -> Option<Aim> {
        if let Some(stick) = self.aim {
            return Some(Aim::Stick(stick));
        }
        let to_cursor = (self.cursor? - hero).try_normalize()?;
        Some(Aim::Mouse(to_cursor))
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
    /// The right stick's rest, and whether it has moved away from it.
    aim_rest: Vec2,
    aim_live: bool,
}

impl PadTrust {
    fn first_seen(stick: Vec2, buttons: u8) -> Self {
        Self {
            age: 0.0,
            stick_rest: stick,
            stick_live: false,
            released: !buttons,
            aim_rest: Vec2::ZERO,
            aim_live: false,
        }
    }

    fn settled(&self) -> bool {
        self.age >= PAD_SETTLE_SECONDS
    }

    /// The buttons this pad holds this frame, `dt` seconds after the last
    /// read, leaving out a stick and buttons that haven't changed since the
    /// pad settled.
    fn held(&mut self, stick: Vec2, buttons: u8, dt: f32) -> u8 {
        if !self.settled() {
            self.age += dt;
            self.stick_rest = stick;
            self.stick_live = false;
            self.released = !buttons;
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

    /// The right stick's aim this frame: its direction once it is past
    /// [`STICK_THRESHOLD`], leaving out a stick that hasn't moved from its
    /// rest. Whatever it reports while the pad settles is that rest.
    fn aim(&mut self, right: Vec2) -> Option<Vec2> {
        if !self.settled() {
            self.aim_rest = right;
            return None;
        }
        self.aim_live |= right.distance(self.aim_rest) > STICK_WAKE;
        (self.aim_live && right.length() > STICK_THRESHOLD).then(|| right.normalize())
    }

    /// The player is using the keyboard: whatever the stick and
    /// D-pad report now is their rest, so a pad that went stuck after
    /// settling (#90) can't steer once the key is let go. A real stick
    /// wakes again by moving, a D-pad by being released.
    fn rest_directions(&mut self, stick: Vec2, right: Vec2, buttons: u8) {
        if !self.settled() {
            return;
        }
        self.stick_rest = stick;
        self.stick_live = false;
        self.aim_rest = right;
        self.aim_live = false;
        self.released &= !(buttons & DIRECTIONS);
    }
}

const DIRECTIONS: u8 = (1 << Button::Up as u8)
    | (1 << Button::Down as u8)
    | (1 << Button::Left as u8)
    | (1 << Button::Right as u8);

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

/// Where a cursor at `cursor` (window coordinates, from the top left) is on
/// the canvas, in game coordinates, or `None` when it's on the black bars.
/// The canvas sits in the middle of a window of `size`, `scale` times
/// bigger (see [`canvas_scale`]).
fn canvas_point(cursor: Vec2, size: Vec2, scale: f32) -> Option<Vec2> {
    let at = Vec2::new(cursor.x - size.x / 2.0, size.y / 2.0 - cursor.y) / scale;
    (at.x.abs() <= HALF_W && at.y.abs() <= HALF_H).then_some(at)
}

/// Whether the mouse owns the aim.
#[derive(Default)]
pub struct MouseAim {
    /// Where the cursor was on the canvas last frame.
    last: Option<Vec2>,
    owns: bool,
}

impl MouseAim {
    /// The cursor this frame, if the mouse owns the aim. `at` is the cursor
    /// on the canvas (`None` off it). Moving or clicking over the canvas
    /// takes the aim; `take_back` (the A key or any pad input) hands it back
    /// until the mouse moves again; leaving the canvas drops it.
    fn update(&mut self, at: Option<Vec2>, clicked: bool, take_back: bool) -> Option<Vec2> {
        let moved = at != self.last;
        self.last = at;
        if take_back {
            self.owns = false;
        }
        if moved || clicked {
            self.owns = true;
        }
        if at.is_none() {
            self.owns = false;
        }
        at.filter(|_| self.owns)
    }
}

/// The mouse, for [`FreeAim`]: the cursor on the canvas and its buttons.
#[derive(SystemParam)]
pub struct Pointer<'w, 's> {
    free_aim: Option<Res<'w, FreeAim>>,
    buttons: Option<Res<'w, ButtonInput<MouseButton>>>,
    window: Query<'w, 's, &'static Window, With<PrimaryWindow>>,
    state: Local<'s, MouseAim>,
}

impl Pointer<'_, '_> {
    /// The cursor on the canvas, in game coordinates.
    fn on_canvas(&self) -> Option<Vec2> {
        let window = self.window.single().ok()?;
        canvas_point(
            window.cursor_position()?,
            window.size(),
            canvas_scale(window),
        )
    }

    /// The mouse buttons held as [`Button`] bits: left is A, right is B. A
    /// click that went down and up within one frame still counts.
    fn held(&self) -> u8 {
        let Some(mouse) = &self.buttons else {
            return 0;
        };
        let mut held = 0;
        for (button, mouse_button) in [
            (Button::A, MouseButton::Left),
            (Button::B, MouseButton::Right),
        ] {
            if mouse.pressed(mouse_button) || mouse.just_pressed(mouse_button) {
                held |= bit(button);
            }
        }
        held
    }

    /// This frame's cursor (while the mouse owns the aim) and button bits,
    /// both empty unless a Cabinet asked for [`FreeAim`].
    fn read(&mut self, take_back: bool) -> (Option<Vec2>, u8) {
        let at = self.on_canvas();
        let held = if at.is_some() { self.held() } else { 0 };
        let clicked = self
            .buttons
            .as_ref()
            .is_some_and(|b| b.any_just_pressed([MouseButton::Left, MouseButton::Right]));
        let cursor = self.state.update(at, clicked && at.is_some(), take_back);
        if self.free_aim.is_none() {
            return (None, 0);
        }
        (cursor, held)
    }
}

pub fn read_controls(
    time: Res<Time<Real>>,
    keyboard: Res<ButtonInput<KeyCode>>,
    gamepads: Query<(Entity, &Gamepad)>,
    mut trust: Local<HashMap<Entity, PadTrust>>,
    mut last_keys: Local<u8>,
    mut pointer: Pointer,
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
    // Any key going down, or a direction key held, means the keyboard is in
    // use. (Not any key held, so firing with Space while steering with a
    // stick still works.)
    let typing = keys & !*last_keys != 0 || keys & DIRECTIONS != 0;
    // The A key going down takes the aim back from the mouse.
    let a_key = keys & !*last_keys & bit(Button::A) != 0;
    *last_keys = keys;
    trust.retain(|entity, _| gamepads.contains(*entity));
    let mut pads = 0;
    let mut aim: Option<Vec2> = None;
    for (entity, pad) in &gamepads {
        let (stick, right, buttons) = (pad.left_stick(), pad.right_stick(), pad_buttons(pad));
        let pad = trust
            .entry(entity)
            .or_insert_with(|| PadTrust::first_seen(stick, buttons));
        if typing {
            pad.rest_directions(stick, right, buttons);
        }
        pads |= pad.held(stick, buttons, time.delta_secs());
        // With two pads aiming, the first one wins.
        aim = aim.or(pad.aim(right));
    }
    let (cursor, mouse) = pointer.read(a_key || pads != 0 || aim.is_some());
    let aim = aim.filter(|_| pointer.free_aim.is_some());
    let held = merge(keys, pads) | mouse;
    // Compared with the last device read, not a scripted frame.
    controls.fresh = held & !controls.raw != 0;
    controls.raw = held;
    controls.previous = controls.held;
    controls.held = held;
    controls.aim = aim;
    controls.cursor = cursor;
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
    fn a_pad_stuck_after_settling_lets_go_when_the_key_does() {
        // #90, reopened: a switched-off pad that reports neutral, then a
        // stuck stick and D-pad after settling. Once a direction key has
        // been held, letting go leaves the Hero still, not dragged back.
        for x in [-0.6, -1.0] {
            let (mut app, pad) = app_with_pad(Gamepad::default());
            let mut ghost = app.world_mut().get_mut::<Gamepad>(pad).unwrap();
            ghost.analog_mut().set(GamepadAxis::LeftStickX, x);
            ghost.digital_mut().press(GamepadButton::DPadLeft);
            app.update();
            press_key(&mut app, KeyCode::ArrowRight, true);
            app.update();
            assert_eq!(direction(&app), Vec2::X, "stick at {x}");
            press_key(&mut app, KeyCode::ArrowRight, false);
            for _ in 0..5 {
                app.update();
                assert_eq!(direction(&app), Vec2::ZERO, "stick at {x}");
            }
        }
    }

    #[test]
    fn any_key_press_lets_go_of_a_stuck_pad() {
        // The ghost goes stuck before the player has touched a direction:
        // pressing Enter or Space is enough to show it's the keyboard.
        let (mut app, pad) = app_with_pad(Gamepad::default());
        let mut ghost = app.world_mut().get_mut::<Gamepad>(pad).unwrap();
        ghost.analog_mut().set(GamepadAxis::LeftStickX, -1.0);
        app.update();
        press_key(&mut app, KeyCode::Space, true);
        app.update();
        assert_eq!(direction(&app), Vec2::ZERO);
        press_key(&mut app, KeyCode::Space, false);
        app.update();
        assert_eq!(direction(&app), Vec2::ZERO);
    }

    #[test]
    fn a_stick_steers_while_space_is_held() {
        let (mut app, pad) = app_with_pad(Gamepad::default());
        press_key(&mut app, KeyCode::Space, true);
        app.update();
        let mut stick = app.world_mut().get_mut::<Gamepad>(pad).unwrap();
        stick.analog_mut().set(GamepadAxis::LeftStickX, 1.0);
        app.update();
        assert_eq!(direction(&app), Vec2::X);
    }

    #[test]
    fn a_pad_picked_up_after_the_keyboard_still_steers() {
        let (mut app, pad) = app_with_pad(Gamepad::default());
        press_key(&mut app, KeyCode::ArrowLeft, true);
        app.update();
        press_key(&mut app, KeyCode::ArrowLeft, false);
        app.update();
        let mut pad = app.world_mut().get_mut::<Gamepad>(pad).unwrap();
        pad.analog_mut().set(GamepadAxis::LeftStickX, 1.0);
        pad.digital_mut().press(GamepadButton::DPadUp);
        app.update();
        assert_eq!(direction(&app), Vec2::new(1.0, 1.0));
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
        // A key on the same axis wins over the stick, and using the keyboard
        // re-rests the pad: the held D-pad counts again once released.
        press_key(&mut app, KeyCode::ArrowLeft, true);
        app.update();
        assert_eq!(direction(&app), Vec2::NEG_X);
    }

    #[test]
    fn the_right_stick_aims_past_half_way_once_settled() {
        let mut pad = settled(Vec2::ZERO, 0);
        assert_eq!(pad.aim(Vec2::new(0.4, 0.0)), None, "under half-way");
        let aim = pad.aim(Vec2::new(0.6, 0.6)).unwrap();
        assert!((aim - Vec2::new(1.0, 1.0).normalize()).length() < 1e-5);
        assert_eq!(
            pad.aim(Vec2::new(-0.2, -0.9)),
            Some(Vec2::new(-0.2, -0.9).normalize())
        );
    }

    #[test]
    fn a_right_stick_stuck_since_connect_is_ignored_until_it_moves() {
        let stuck = Vec2::new(0.0, -1.0);
        let mut pad = PadTrust::first_seen(Vec2::ZERO, 0);
        assert_eq!(pad.aim(Vec2::ZERO), None);
        assert_eq!(pad.aim(stuck), None, "stuck while settling");
        assert_eq!(pad.held(Vec2::ZERO, 0, PAD_SETTLE_SECONDS), 0);
        assert_eq!(pad.aim(stuck), None, "still stuck");
        assert_eq!(pad.aim(Vec2::ZERO), None, "moved back to the middle");
        assert_eq!(pad.aim(stuck), Some(Vec2::NEG_Y), "now a live stick");
    }

    #[test]
    fn keys_re_rest_the_right_stick() {
        let mut pad = settled(Vec2::ZERO, 0);
        let stuck = Vec2::new(1.0, 0.0);
        assert_eq!(pad.aim(stuck), Some(Vec2::X));
        pad.rest_directions(Vec2::ZERO, stuck, 0);
        assert_eq!(pad.aim(stuck), None, "the key made it the rest");
        assert_eq!(
            pad.aim(Vec2::new(0.0, 1.0)),
            Some(Vec2::Y),
            "moved: live again"
        );
    }

    #[test]
    fn the_cursor_maps_onto_the_letterboxed_canvas() {
        // 3x: the canvas fills 960x720 exactly.
        let size = Vec2::new(960.0, 720.0);
        assert_eq!(
            canvas_point(Vec2::new(480.0, 360.0), size, 3.0),
            Some(Vec2::ZERO)
        );
        assert_eq!(
            canvas_point(Vec2::ZERO, size, 3.0),
            Some(Vec2::new(-HALF_W, HALF_H))
        );
        assert_eq!(
            canvas_point(Vec2::new(960.0, 720.0), size, 3.0),
            Some(Vec2::new(HALF_W, -HALF_H))
        );
        assert_eq!(
            canvas_point(Vec2::new(540.0, 300.0), size, 3.0),
            Some(Vec2::new(20.0, 20.0))
        );
        // A wider window: 120 px black bars each side.
        let wide = Vec2::new(1200.0, 720.0);
        assert_eq!(
            canvas_point(Vec2::new(50.0, 360.0), wide, 3.0),
            None,
            "on a bar"
        );
        assert_eq!(
            canvas_point(Vec2::new(120.0, 360.0), wide, 3.0),
            Some(Vec2::new(-HALF_W, 0.0))
        );
    }

    #[test]
    fn the_mouse_owns_the_aim_from_a_move_until_taken_back() {
        let mut mouse = MouseAim::default();
        let (here, there) = (Vec2::new(10.0, 5.0), Vec2::new(11.0, 5.0));
        assert_eq!(
            mouse.update(Some(here), false, false),
            Some(here),
            "moved onto the canvas"
        );
        assert_eq!(mouse.update(Some(here), false, false), Some(here), "still");
        assert_eq!(mouse.update(Some(here), false, true), None, "taken back");
        assert_eq!(
            mouse.update(Some(here), false, false),
            None,
            "stays back while still"
        );
        assert_eq!(
            mouse.update(Some(there), false, false),
            Some(there),
            "moved again"
        );
        assert_eq!(mouse.update(Some(there), false, true), None);
        assert_eq!(
            mouse.update(Some(there), true, false),
            Some(there),
            "a click takes it too"
        );
        assert_eq!(mouse.update(None, false, false), None, "left the canvas");
        assert_eq!(mouse.update(None, false, false), None);
    }

    #[test]
    fn aim_from_prefers_the_stick_then_the_cursor() {
        let hero = Vec2::new(10.0, 10.0);
        let mut c = Controls::default();
        assert_eq!(c.aim_from(hero), None);
        c.cursor = Some(Vec2::new(10.0, 40.0));
        assert_eq!(c.aim_from(hero), Some(Aim::Mouse(Vec2::Y)));
        c.cursor = Some(hero);
        assert_eq!(
            c.aim_from(hero),
            None,
            "the cursor on the Hero aims nowhere"
        );
        c.aim = Some(Vec2::NEG_X);
        assert_eq!(c.aim_from(hero), Some(Aim::Stick(Vec2::NEG_X)));
        c.script(&[]);
        assert_eq!(c.aim_from(hero), None, "a demo has no aim");
    }

    fn set_right_stick(app: &mut App, pad: Entity, at: Vec2) {
        let mut e = app.world_mut().entity_mut(pad);
        let mut gamepad = e.get_mut::<Gamepad>().unwrap();
        gamepad.analog_mut().set(GamepadAxis::RightStickX, at.x);
        gamepad.analog_mut().set(GamepadAxis::RightStickY, at.y);
    }

    fn aim(app: &App) -> Option<Vec2> {
        app.world().resource::<Controls>().aim()
    }

    #[test]
    fn the_right_stick_aims_only_under_free_aim() {
        let (mut app, pad) = app_with_pad(Gamepad::default());
        set_right_stick(&mut app, pad, Vec2::new(0.0, 1.0));
        app.update();
        assert_eq!(aim(&app), None, "another Cabinet");
        assert_eq!(
            direction(&app),
            Vec2::ZERO,
            "the right stick never moves the Hero"
        );
        app.insert_resource(FreeAim);
        app.update();
        assert_eq!(aim(&app), Some(Vec2::Y));
        set_right_stick(&mut app, pad, Vec2::new(0.3, 0.0));
        app.update();
        assert_eq!(aim(&app), None, "under half-way");
    }

    /// The App with a 960x720 window and the mouse over the canvas at
    /// `cursor` (window coordinates).
    fn app_with_mouse(cursor: Vec2) -> (App, Entity) {
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, bevy::input::InputPlugin, InputPlugin));
        let mut window = Window {
            resolution: (960, 720).into(),
            ..default()
        };
        window.set_cursor_position(Some(cursor));
        let entity = app.world_mut().spawn((window, PrimaryWindow)).id();
        app.update();
        (app, entity)
    }

    fn click(app: &mut App, button: MouseButton, down: bool) {
        let mut mouse = app.world_mut().resource_mut::<ButtonInput<MouseButton>>();
        if down {
            mouse.press(button);
        } else {
            mouse.release(button);
        }
    }

    #[test]
    fn the_mouse_aims_and_fires_only_under_free_aim() {
        let (mut app, window) = app_with_mouse(Vec2::new(540.0, 300.0));
        click(&mut app, MouseButton::Left, true);
        app.update();
        let controls = app.world().resource::<Controls>();
        assert_eq!(controls.cursor(), None, "another Cabinet");
        assert!(
            !controls.held(Button::A),
            "a click is not A outside the arena"
        );
        app.insert_resource(FreeAim);
        app.update();
        let controls = app.world().resource::<Controls>();
        assert_eq!(controls.cursor(), Some(Vec2::new(20.0, 20.0)));
        assert!(controls.held(Button::A));
        click(&mut app, MouseButton::Left, false);
        click(&mut app, MouseButton::Right, true);
        app.update();
        let controls = app.world().resource::<Controls>();
        assert!(controls.held(Button::B) && !controls.held(Button::A));
        // Off the canvas, the mouse neither aims nor presses.
        let mut w = app.world_mut().get_mut::<Window>(window).unwrap();
        w.resolution.set(1200.0, 720.0);
        w.set_cursor_position(Some(Vec2::new(50.0, 360.0)));
        app.update();
        let controls = app.world().resource::<Controls>();
        assert_eq!(controls.cursor(), None);
        assert!(!controls.held(Button::B));
    }

    #[test]
    fn the_a_key_takes_the_aim_back_but_direction_keys_do_not() {
        let (mut app, window) = app_with_mouse(Vec2::new(480.0, 360.0));
        app.insert_resource(FreeAim);
        let mut w = app.world_mut().get_mut::<Window>(window).unwrap();
        w.set_cursor_position(Some(Vec2::new(540.0, 300.0)));
        app.update();
        let cursor = |app: &App| app.world().resource::<Controls>().cursor();
        assert_eq!(cursor(&app), Some(Vec2::new(20.0, 20.0)), "moved");
        press_key(&mut app, KeyCode::KeyD, true);
        app.update();
        assert!(cursor(&app).is_some(), "WASD and the mouse play together");
        press_key(&mut app, KeyCode::Space, true);
        app.update();
        assert_eq!(cursor(&app), None, "the A key takes it back");
        press_key(&mut app, KeyCode::Space, false);
        app.update();
        assert_eq!(cursor(&app), None, "until the mouse moves");
        let mut w = app.world_mut().get_mut::<Window>(window).unwrap();
        w.set_cursor_position(Some(Vec2::new(543.0, 300.0)));
        app.update();
        assert_eq!(cursor(&app), Some(Vec2::new(21.0, 20.0)));
    }
}
