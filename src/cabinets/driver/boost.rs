//! Boost (docs/cabinets/2-driver.md, "Boost"): cells filled by Shaves, and
//! B spending one to Charge the Kestrel.
//!
//! [`Boost`] is the count and the timer, free of Bevy. While Charged the
//! Kestrel holds Boost speed, carries the kit's [`Ramming`] (so the
//! Static's hazards don't crash it; slice C smashes them), knocks traffic
//! aside (`contact.rs`) and cones away with no slowdown, glows, and shows
//! its flame.

use bevy::prelude::*;

use super::CABINET;
use super::autopilot::AutoWants;
use super::kestrel::Kestrel;
use super::tuning::DriverTuning;
use crate::audio::{PlaySfx, Sfx};
use crate::input::{Button, Controls};
use crate::kit::Ramming;
use crate::sprites::{SpriteAnimation, Sprites};
use crate::tuning::Tuning;

/// The flame's flicker, s a frame.
const FLAME_FRAME_SECONDS: f32 = 0.05;

/// The Kestrel's Boost: cells (a Shave fills a quarter) and the seconds of
/// Charge left.
#[derive(Resource, Clone, Copy, Debug, PartialEq)]
pub struct Boost {
    pub cells: f32,
    /// The most cells it holds (`boost.max_cells`; slice D's C Power-up
    /// raises it).
    pub max: u32,
    /// Seconds of Charge left; 0 when not Charged.
    pub charged: f32,
}

impl Boost {
    /// A Stage's start: `boost.start_cells`, holding at most `max` (the
    /// C Power-up raises it from `boost.max_cells`).
    pub fn holding(t: &DriverTuning, max: u32) -> Self {
        Self {
            cells: t.boost.start_cells.min(max) as f32,
            max,
            charged: 0.0,
        }
    }

    pub fn is_charged(&self) -> bool {
        self.charged > 0.0
    }

    /// Full cells, for the HUD's pips.
    pub fn full_cells(&self) -> u32 {
        self.cells.floor() as u32
    }

    /// B pressed: with a full cell, spend it for another `boost.seconds` of
    /// Charge. Returns whether it Charged.
    pub fn press(&mut self, t: &DriverTuning) -> bool {
        if self.cells < 1.0 {
            return false;
        }
        self.cells -= 1.0;
        self.charged += t.boost.seconds;
        true
    }

    /// A Boost cell pickup: one more, up to the max. False when full.
    pub fn add_cell(&mut self) -> bool {
        if self.full_cells() >= self.max {
            return false;
        }
        self.cells = (self.cells + 1.0).min(self.max as f32);
        true
    }

    /// The next cell's charge, 0–1, for the HUD; 0 once the cells are full.
    pub fn next_charge(&self) -> f32 {
        if self.full_cells() >= self.max {
            0.0
        } else {
            self.cells.fract()
        }
    }

    /// A Shave's charge. Returns whether a cell just filled.
    pub fn charge(&mut self, amount: f32) -> bool {
        let before = self.full_cells();
        self.cells = (self.cells + amount).min(self.max as f32);
        self.full_cells() > before
    }

    /// One frame of the Charge running down.
    pub fn tick(&mut self, dt: f32) {
        self.charged = (self.charged - dt).max(0.0);
    }
}

/// The Boost flame under the Kestrel's tail.
#[derive(Component, Clone, Copy, Debug)]
pub struct BoostFlame;

/// The flame, a child of the Kestrel, hidden until Charged.
pub(super) fn spawn_flame(commands: &mut Commands, kestrel: Entity, sprites: &Sprites) {
    commands.entity(kestrel).with_children(|car| {
        car.spawn((
            BoostFlame,
            sprites.sprite("c2_kestrel_flame", CABINET),
            SpriteAnimation::looping([0, 1, 2, 3], FLAME_FRAME_SECONDS),
            // Under the tail: the car is 20 tall, the flame 10.
            Transform::from_xyz(0.0, -14.0, -0.1),
            Visibility::Hidden,
        ));
    });
}

/// B spends a cell; the Charge runs down. Runs before the Kestrel drives,
/// so it drives at Boost speed on the frame B is pressed.
pub(super) fn burn(
    mut commands: Commands,
    time: Res<Time>,
    tuning: Res<Tuning>,
    controls: Res<Controls>,
    auto: Res<AutoWants>,
    mut boost: ResMut<Boost>,
    kestrel: Single<Entity, With<Kestrel>>,
    mut flame: Query<&mut Visibility, With<BoostFlame>>,
    mut sfx: MessageWriter<PlaySfx>,
) {
    boost.tick(time.delta_secs());
    let pressed = auto
        .0
        .map_or_else(|| controls.just_pressed(Button::B), |d| d.boost);
    if pressed && boost.press(&tuning.driver) {
        sfx.write(PlaySfx(Sfx::BoostIgnite));
    }
    show_charge(&mut commands, *kestrel, boost.is_charged(), &mut flame);
}

/// Puts the kit's [`Ramming`] on the Kestrel and shows the flame while
/// Charged, and takes both away after.
fn show_charge(
    commands: &mut Commands,
    kestrel: Entity,
    charged: bool,
    flame: &mut Query<&mut Visibility, With<BoostFlame>>,
) {
    if charged {
        commands.entity(kestrel).insert(Ramming);
    } else {
        commands.entity(kestrel).remove::<Ramming>();
    }
    for mut visibility in flame {
        *visibility = if charged {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        };
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_stage_starts_with_one_cell_and_b_spends_it() {
        let t = DriverTuning::default();
        let mut b = Boost::holding(&t, t.boost.max_cells);
        assert_eq!(b.full_cells(), 1);
        assert!(b.press(&t));
        assert!(b.is_charged());
        assert_eq!(b.charged, t.boost.seconds);
        assert!(!b.press(&t), "no cell left");
        b.tick(t.boost.seconds);
        assert!(!b.is_charged());
    }

    #[test]
    fn pressing_again_while_charged_adds_another_second() {
        let t = DriverTuning::default();
        let mut b = Boost::holding(&t, t.boost.max_cells);
        b.cells = 2.0;
        b.press(&t);
        b.tick(0.5);
        b.press(&t);
        assert_eq!(b.charged, 0.5 + t.boost.seconds);
    }

    #[test]
    fn four_shaves_fill_a_cell_up_to_the_cap() {
        let t = DriverTuning::default();
        let mut b = Boost::holding(&t, t.boost.max_cells);
        b.cells = 0.0;
        let filled: Vec<bool> = (0..4).map(|_| b.charge(t.boost.shave_charge)).collect();
        assert_eq!(filled, [false, false, false, true]);
        for _ in 0..20 {
            b.charge(t.boost.shave_charge);
        }
        assert_eq!(b.cells, t.boost.max_cells as f32);
        assert!(
            !b.charge(t.boost.shave_charge),
            "a full Boost fills nothing"
        );
    }

    #[test]
    fn a_cell_pickup_adds_a_whole_cell_up_to_the_max() {
        let t = DriverTuning::default();
        let mut b = Boost::holding(&t, 3);
        b.charge(0.25);
        assert!(b.add_cell());
        assert_eq!((b.full_cells(), b.next_charge()), (2, 0.25));
        assert!(b.add_cell());
        assert_eq!((b.full_cells(), b.next_charge()), (3, 0.0), "full");
        assert!(!b.add_cell());
    }
}
