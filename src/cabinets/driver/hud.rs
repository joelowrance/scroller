//! The driver's own HUD, under the shared strip (docs/cabinets/2-driver.md,
//! "Fuel", "Boost" and "Shaves"): the fuel gauge and the Boost pips in the
//! bottom-left corner, and the chain popup over the Kestrel.
//!
//! - **Fuel gauge:** a Foam bar the length of the fuel in a Dusk slot.
//!   Below the low mark it turns Ember and flashes.
//! - **Boost pips:** one per cell the Kestrel can hold. Full ones are
//!   Orchid, and the next cell's charge fills its pip from the bottom.
//! - **Chain popup:** slice B sends [`Shaved`] for each Shave, and the
//!   points and the chain rise from the Kestrel and fade.

use bevy::prelude::*;

use super::kestrel::Kestrel;
use super::pickups::Supplies;
use crate::display::{HALF_H, HALF_W};
use crate::flow::Screen;
use crate::font::{PixelText, text_at};
use crate::sprites::palette::{ACCENT, BACKDROP, BRIGHT, FILL, PALETTES, SHADE, WARM};
use crate::tuning::Tuning;

const fn role(role: u8) -> Color {
    PALETTES[super::CABINET].color(role)
}
const DUSK: Color = role(BACKDROP);
const PLUM: Color = role(SHADE);
const STEEL: Color = role(FILL);
const ORCHID: Color = role(ACCENT);
const FOAM: Color = role(BRIGHT);
const EMBER: Color = role(WARM);

const Z: f32 = 40.0;
const GAUGE_W: f32 = 40.0;
const GAUGE_X: f32 = -HALF_W + 4.0;
const GAUGE_Y: f32 = -HALF_H + 4.0;
const PIP: f32 = 4.0;
const PIP_PITCH: f32 = 6.0;
/// The first pip's centre, right of the gauge.
const PIPS_X: f32 = GAUGE_X + GAUGE_W + 8.0;
/// The most pips drawn: `boost.max_cells` plus every C.
const MAX_PIPS: usize = 8;
const LOW_FLASH_HZ: f32 = 4.0;
const POPUP_SECONDS: f32 = 0.8;
const POPUP_RISE: f32 = 16.0;

/// A Shave, for the popup (`shave::shaves` sends it).
#[derive(Message, Clone, Copy, Debug)]
pub struct Shaved {
    /// The chain after this Shave, ×1–×4.
    pub chain: u32,
    pub points: u64,
}

#[derive(Component)]
pub(super) struct FuelFill;

#[derive(Component)]
pub(super) struct Pip(usize);

/// The charge filling a pip, drawn over it.
#[derive(Component)]
pub(super) struct PipCharge(usize);

#[derive(Component)]
pub(super) struct Popup {
    age: f32,
    from: Vec2,
}

pub(super) fn spawn_hud(commands: &mut Commands) {
    commands.spawn((
        Sprite::from_color(STEEL, Vec2::new(GAUGE_W + 2.0, 5.0)),
        Transform::from_xyz(GAUGE_X + GAUGE_W / 2.0, GAUGE_Y, Z),
        DespawnOnExit(Screen::Playing),
    ));
    commands.spawn((
        Sprite::from_color(DUSK, Vec2::new(GAUGE_W, 3.0)),
        Transform::from_xyz(GAUGE_X + GAUGE_W / 2.0, GAUGE_Y, Z + 0.5),
        DespawnOnExit(Screen::Playing),
    ));
    commands.spawn((
        FuelFill,
        Sprite::from_color(FOAM, Vec2::new(GAUGE_W, 3.0)),
        Transform::from_xyz(GAUGE_X + GAUGE_W / 2.0, GAUGE_Y, Z + 1.0),
        DespawnOnExit(Screen::Playing),
    ));
    for i in 0..MAX_PIPS {
        let x = PIPS_X + i as f32 * PIP_PITCH;
        commands.spawn((
            Pip(i),
            Sprite::from_color(PLUM, Vec2::splat(PIP)),
            Transform::from_xyz(x, GAUGE_Y, Z),
            Visibility::Hidden,
            DespawnOnExit(Screen::Playing),
        ));
        commands.spawn((
            PipCharge(i),
            Sprite::from_color(ORCHID, Vec2::new(PIP, 0.0)),
            Transform::from_xyz(x, GAUGE_Y, Z + 0.5),
            Visibility::Hidden,
            DespawnOnExit(Screen::Playing),
        ));
    }
}

/// The gauge's bar length for `fuel` of a `tank`, whole px.
pub fn gauge_width(fuel: f32, tank: f32) -> f32 {
    (GAUGE_W * fuel / tank.max(1.0)).round().clamp(0.0, GAUGE_W)
}

/// What pip `i` shows: hidden past the max, full, or the share of it the
/// charge has filled (0 for an empty one).
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum PipLook {
    Hidden,
    Full,
    Filled(f32),
}

pub fn pip_look(i: usize, full: u32, charge: f32, max: u32) -> PipLook {
    let i = i as u32;
    if i >= max {
        PipLook::Hidden
    } else if i < full {
        PipLook::Full
    } else if i == full {
        PipLook::Filled(charge.clamp(0.0, 1.0))
    } else {
        PipLook::Filled(0.0)
    }
}

#[allow(clippy::type_complexity)]
pub(super) fn show_supplies(
    time: Res<Time>,
    tuning: Res<Tuning>,
    supplies: Res<Supplies>,
    boost: Res<super::boost::Boost>,
    mut fill: Single<
        (&mut Sprite, &mut Transform, &mut Visibility),
        (With<FuelFill>, Without<Pip>, Without<PipCharge>),
    >,
    mut pips: Query<(&Pip, &mut Sprite, &mut Visibility), (Without<FuelFill>, Without<PipCharge>)>,
    mut charges: Query<
        (&PipCharge, &mut Sprite, &mut Transform, &mut Visibility),
        (Without<FuelFill>, Without<Pip>),
    >,
) {
    let t = &tuning.driver;
    let s = &*supplies;
    let w = gauge_width(s.tank.fuel, t.fuel.tank);
    let (sprite, transform, vis) = &mut *fill;
    sprite.custom_size = Some(Vec2::new(w.max(0.5), 3.0));
    transform.translation.x = GAUGE_X + w / 2.0;
    let low = s.tank.is_low(t);
    sprite.color = if low { EMBER } else { FOAM };
    let flash = low && (time.elapsed_secs() * LOW_FLASH_HZ).fract() < 0.5;
    vis.set_if_neq(if flash || w <= 0.0 {
        Visibility::Hidden
    } else {
        Visibility::Inherited
    });

    let look = |i| pip_look(i, boost.full_cells(), boost.next_charge(), boost.max);
    for (pip, mut sprite, mut vis) in &mut pips {
        let l = look(pip.0);
        sprite.color = if l == PipLook::Full { ORCHID } else { PLUM };
        vis.set_if_neq(if l == PipLook::Hidden {
            Visibility::Hidden
        } else {
            Visibility::Inherited
        });
    }
    for (charge, mut sprite, mut transform, mut vis) in &mut charges {
        let h = match look(charge.0) {
            PipLook::Filled(f) => (f * PIP).round(),
            _ => 0.0,
        };
        sprite.custom_size = Some(Vec2::new(PIP, h));
        transform.translation.y = GAUGE_Y - PIP / 2.0 + h / 2.0;
        vis.set_if_neq(if h > 0.0 {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        });
    }
}

/// The popup's text: the points, and the chain once it is above ×1.
pub fn popup_text(shave: Shaved) -> String {
    if shave.chain > 1 {
        format!("{} X{}", shave.points, shave.chain)
    } else {
        shave.points.to_string()
    }
}

/// A popup over the Kestrel for each Shave.
pub(super) fn spawn_popups(
    mut commands: Commands,
    mut shaved: MessageReader<Shaved>,
    kestrel: Single<&Transform, With<Kestrel>>,
) {
    let at = kestrel.translation.truncate() + Vec2::new(0.0, 14.0);
    for shave in shaved.read() {
        let color = if shave.chain > 1 { ORCHID } else { FOAM };
        commands.spawn((
            Popup { age: 0.0, from: at },
            text_at(
                PixelText::new(popup_text(*shave), color).shadowed(DUSK),
                at.x,
                at.y,
                1,
            ),
            DespawnOnExit(Screen::Playing),
        ));
    }
}

/// Popups rise, then go.
pub(super) fn rise_popups(
    mut commands: Commands,
    time: Res<Time>,
    mut popups: Query<(Entity, &mut Popup, &mut Transform)>,
) {
    for (entity, mut popup, mut transform) in &mut popups {
        popup.age += time.delta_secs();
        if popup.age >= POPUP_SECONDS {
            commands.entity(entity).despawn();
            continue;
        }
        let y = popup.from.y + POPUP_RISE * popup.age / POPUP_SECONDS;
        transform.translation.y = y.round();
        transform.translation.z = Z + 2.0;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_gauge_is_the_tank_and_never_overflows() {
        assert_eq!(gauge_width(60.0, 60.0), GAUGE_W);
        assert_eq!(gauge_width(30.0, 60.0), 20.0);
        assert_eq!(gauge_width(0.0, 60.0), 0.0);
        assert_eq!(gauge_width(99.0, 60.0), GAUGE_W);
    }

    #[test]
    fn pips_show_full_cells_then_the_charge_then_empties_up_to_the_max() {
        let looks: Vec<PipLook> = (0..6).map(|i| pip_look(i, 1, 0.5, 4)).collect();
        assert_eq!(
            looks,
            [
                PipLook::Full,
                PipLook::Filled(0.5),
                PipLook::Filled(0.0),
                PipLook::Filled(0.0),
                PipLook::Hidden,
                PipLook::Hidden,
            ]
        );
        let t = crate::cabinets::driver::tuning::DriverTuning::default();
        let most = t.boost.max_cells + t.power_ups.cell_max_steps;
        assert!(most as usize <= MAX_PIPS, "every C taken still fits");
    }

    #[test]
    fn the_popup_shows_the_chain_past_one() {
        assert_eq!(
            popup_text(Shaved {
                chain: 1,
                points: 50
            }),
            "50"
        );
        assert_eq!(
            popup_text(Shaved {
                chain: 3,
                points: 150
            }),
            "150 X3"
        );
    }
}
