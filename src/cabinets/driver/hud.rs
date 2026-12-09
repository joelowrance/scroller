//! The driver's own HUD, under the shared strip (docs/cabinets/2-driver.md,
//! "Fuel", "Boost" and "Shaves"): the fuel gauge and the Boost pips in the
//! bottom-left corner, and the chain popup over the Kestrel.
//!
//! - **Fuel gauge:** a Foam bar the length of the fuel in a Dusk slot.
//!   Below the low mark it turns Ember and flashes, and LOW FUEL blinks
//!   over it (EMPTY on an empty tank). Fuel coming in (a can, a Relay's
//!   refill) flashes its frame Foam.
//! - **Boost pips** (`c2_boost_pip`): one per cell the Kestrel can hold.
//!   Full ones are Orchid, and the next cell's charge fills its pip from the
//!   bottom by quarters. A cell that fills glints for a moment, and full
//!   cells twinkle now and then, so a ready Boost catches the eye.
//! - **Popups:** slice B sends [`Shaved`] for each Shave, and SHAVE, the
//!   chain and the points rise from the Kestrel; at the top chain it
//!   blinks. A pickup sends a [`Callout`] (FUEL, BOOST, a Power-up's name)
//!   that rises from where it was.

use bevy::prelude::*;

use super::kestrel::Kestrel;
use super::pickups::Supplies;
use crate::display::{HALF_H, HALF_W};
use crate::flow::Screen;
use crate::font::{Align, PixelText, text_at};
use crate::sprites::Sprites;
use crate::sprites::palette::{ACCENT, BACKDROP, BRIGHT, FILL, PALETTES, WARM};
use crate::tuning::Tuning;

const fn role(role: u8) -> Color {
    PALETTES[super::CABINET].color(role)
}
const DUSK: Color = role(BACKDROP);
const STEEL: Color = role(FILL);
const ORCHID: Color = role(ACCENT);
const FOAM: Color = role(BRIGHT);
const EMBER: Color = role(WARM);

const Z: f32 = 40.0;
const GAUGE_W: f32 = 40.0;
const GAUGE_X: f32 = -HALF_W + 4.0;
const GAUGE_Y: f32 = -HALF_H + 4.0;
/// `c2_boost_pip`'s frames: empty, then quarters up to full; full with a
/// glint.
const PIP_FULL: usize = 4;
const PIP_GLINT: usize = 5;
const PIP_PITCH: f32 = 7.0;
/// The first pip's centre, right of the gauge.
const PIPS_X: f32 = GAUGE_X + GAUGE_W + 8.0;
/// The most pips drawn: `boost.max_cells` plus every C.
const MAX_PIPS: usize = 8;
const LOW_FLASH_HZ: f32 = 4.0;
/// An empty tank's EMPTY blinks slower than LOW FUEL.
const EMPTY_FLASH_HZ: f32 = 2.0;
/// The fuel warning's baseline, over the gauge.
const LABEL_Y: f32 = GAUGE_Y + 9.0;
/// How long the gauge's frame flashes when fuel comes in, and how fast.
const REFUEL_FLASH_SECONDS: f32 = 0.5;
const REFUEL_FLASH_HZ: f32 = 10.0;
/// How long a cell that just filled glints, and how fast.
const CELL_GLINT_SECONDS: f32 = 0.6;
const CELL_GLINT_HZ: f32 = 10.0;
/// Full cells twinkle for this long once every this many seconds.
const READY_TWINKLE_SECONDS: f32 = 0.12;
const READY_TWINKLE_EVERY: f32 = 1.5;
const POPUP_SECONDS: f32 = 0.8;
const POPUP_RISE: f32 = 16.0;
/// A popup at the top chain blinks this fast.
const POPUP_BLINK_HZ: f32 = 12.0;

/// A Shave, for the popup (`shave::shaves` sends it).
#[derive(Message, Clone, Copy, Debug)]
pub struct Shaved {
    /// The chain after this Shave, ×1–×4.
    pub chain: u32,
    pub points: u64,
    /// Which side of the Kestrel the shaved thing passed: its x less the
    /// Kestrel's.
    pub side: f32,
}

/// Words rising from a spot on screen, such as a pickup's name.
#[derive(Message, Clone, Debug)]
pub struct Callout {
    pub text: String,
    pub color: Color,
    pub at: Vec2,
}

#[derive(Component)]
pub(super) struct FuelFill;

/// The gauge's frame, which flashes when fuel comes in.
#[derive(Component)]
pub(super) struct GaugeFrame;

/// LOW FUEL or EMPTY over the gauge.
#[derive(Component)]
pub(super) struct FuelWarning;

#[derive(Component)]
pub(super) struct Pip(usize);

#[derive(Component)]
pub(super) struct Popup {
    age: f32,
    from: Vec2,
    blink: bool,
}

/// What the HUD remembers between frames, to see fuel come in and cells
/// fill.
#[derive(Default)]
pub(super) struct Seen {
    fuel: f32,
    full: u32,
    refuel_flash: f32,
    cell_glint: f32,
}

pub(super) fn spawn_hud(commands: &mut Commands, sprites: &Sprites) {
    commands.spawn((
        GaugeFrame,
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
    commands.spawn((
        FuelWarning,
        PixelText::new("", EMBER)
            .aligned(Align::Left)
            .shadowed(DUSK),
        Transform::from_xyz(GAUGE_X, LABEL_Y, Z),
        Visibility::Hidden,
        DespawnOnExit(Screen::Playing),
    ));
    for i in 0..MAX_PIPS {
        let x = PIPS_X + i as f32 * PIP_PITCH;
        commands.spawn((
            Pip(i),
            sprites.sprite("c2_boost_pip", super::CABINET),
            Transform::from_xyz(x, GAUGE_Y, Z),
            Visibility::Hidden,
            DespawnOnExit(Screen::Playing),
        ));
    }
}

/// The warning over the gauge, if any: EMPTY on an empty tank, LOW FUEL
/// under the low mark.
pub fn fuel_warning(low: bool, dry: bool) -> Option<&'static str> {
    if dry {
        Some("EMPTY")
    } else if low {
        Some("LOW FUEL")
    } else {
        None
    }
}

/// `c2_boost_pip`'s frame for a pip: `None` when hidden. A charge shows by
/// whole quarters, so the last Shave of a cell fills it.
pub fn pip_frame(look: PipLook, glint: bool) -> Option<usize> {
    match look {
        PipLook::Hidden => None,
        PipLook::Full if glint => Some(PIP_GLINT),
        PipLook::Full => Some(PIP_FULL),
        PipLook::Filled(f) => Some(((f * PIP_FULL as f32).floor() as usize).min(PIP_FULL - 1)),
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

#[allow(clippy::type_complexity, clippy::too_many_arguments)]
pub(super) fn show_supplies(
    time: Res<Time>,
    tuning: Res<Tuning>,
    supplies: Res<Supplies>,
    boost: Res<super::boost::Boost>,
    mut seen: Local<Seen>,
    mut fill: Single<
        (&mut Sprite, &mut Transform, &mut Visibility),
        (With<FuelFill>, Without<Pip>, Without<GaugeFrame>),
    >,
    mut frame: Single<&mut Sprite, (With<GaugeFrame>, Without<FuelFill>, Without<Pip>)>,
    mut warning: Single<
        (&mut PixelText, &mut Visibility),
        (With<FuelWarning>, Without<FuelFill>, Without<Pip>),
    >,
    mut pips: Query<
        (&Pip, &mut Sprite, &mut Visibility),
        (Without<FuelFill>, Without<GaugeFrame>, Without<FuelWarning>),
    >,
) {
    let t = &tuning.driver;
    let s = &*supplies;
    let now = time.elapsed_secs();
    let dt = time.delta_secs();
    let w = gauge_width(s.tank.fuel, t.fuel.tank);
    let (sprite, transform, vis) = &mut *fill;
    sprite.custom_size = Some(Vec2::new(w.max(0.5), 3.0));
    transform.translation.x = GAUGE_X + w / 2.0;
    let low = s.tank.is_low(t);
    sprite.color = if low { EMBER } else { FOAM };
    let flash = low && (now * LOW_FLASH_HZ).fract() < 0.5;
    vis.set_if_neq(if flash || w <= 0.0 {
        Visibility::Hidden
    } else {
        Visibility::Inherited
    });

    // Fuel coming in flashes the frame.
    if s.tank.fuel > seen.fuel + 0.5 {
        seen.refuel_flash = REFUEL_FLASH_SECONDS;
    }
    seen.fuel = s.tank.fuel;
    seen.refuel_flash = (seen.refuel_flash - dt).max(0.0);
    let lit = seen.refuel_flash > 0.0 && (now * REFUEL_FLASH_HZ).fract() < 0.5;
    frame.color = if lit { FOAM } else { STEEL };

    let (text, vis) = &mut *warning;
    match fuel_warning(low, s.tank.is_dry()) {
        Some(words) => {
            if text.text != words {
                text.text = words.to_string();
            }
            let hz = if s.tank.is_dry() {
                EMPTY_FLASH_HZ
            } else {
                LOW_FLASH_HZ
            };
            vis.set_if_neq(if (now * hz).fract() < 0.5 {
                Visibility::Inherited
            } else {
                Visibility::Hidden
            });
        }
        None => {
            vis.set_if_neq(Visibility::Hidden);
        }
    }

    // A cell that fills glints; full cells twinkle now and then.
    let full = boost.full_cells();
    if full > seen.full {
        seen.cell_glint = CELL_GLINT_SECONDS;
    }
    seen.full = full;
    seen.cell_glint = (seen.cell_glint - dt).max(0.0);
    let glint = if seen.cell_glint > 0.0 {
        (now * CELL_GLINT_HZ).fract() < 0.5
    } else {
        now % READY_TWINKLE_EVERY < READY_TWINKLE_SECONDS
    };
    let look = |i| pip_look(i, full, boost.next_charge(), boost.max);
    for (pip, mut sprite, mut vis) in &mut pips {
        match pip_frame(look(pip.0), glint) {
            Some(index) => {
                if let Some(atlas) = sprite.texture_atlas.as_mut() {
                    atlas.index = index;
                }
                vis.set_if_neq(Visibility::Inherited);
            }
            None => {
                vis.set_if_neq(Visibility::Hidden);
            }
        }
    }
}

/// The popup's text: SHAVE, the chain once it is above ×1, and the points.
pub fn popup_text(shave: Shaved) -> String {
    if shave.chain > 1 {
        format!("SHAVE X{} {}", shave.chain, shave.points)
    } else {
        format!("SHAVE {}", shave.points)
    }
}

/// A popup over the Kestrel for each Shave, and one for each callout.
pub(super) fn spawn_popups(
    mut commands: Commands,
    tuning: Res<Tuning>,
    mut shaved: MessageReader<Shaved>,
    mut callouts: MessageReader<Callout>,
    kestrel: Single<&Transform, With<Kestrel>>,
) {
    let popup = |commands: &mut Commands, text: String, color: Color, at: Vec2, blink| {
        commands.spawn((
            Popup {
                age: 0.0,
                from: at,
                blink,
            },
            text_at(PixelText::new(text, color).shadowed(DUSK), at.x, at.y, 1),
            DespawnOnExit(Screen::Playing),
        ));
    };
    let at = kestrel.translation.truncate() + Vec2::new(0.0, 14.0);
    for shave in shaved.read() {
        let color = if shave.chain > 1 { ORCHID } else { FOAM };
        let top = shave.chain >= tuning.driver.shave.max_chain;
        popup(&mut commands, popup_text(*shave), color, at, top);
    }
    for callout in callouts.read() {
        let at = callout.at + Vec2::new(0.0, 8.0);
        popup(
            &mut commands,
            callout.text.clone(),
            callout.color,
            at,
            false,
        );
    }
}

/// Popups rise, then go.
pub(super) fn rise_popups(
    mut commands: Commands,
    time: Res<Time>,
    mut popups: Query<(Entity, &mut Popup, &mut Transform, &mut Visibility)>,
) {
    for (entity, mut popup, mut transform, mut visibility) in &mut popups {
        popup.age += time.delta_secs();
        if popup.age >= POPUP_SECONDS {
            commands.entity(entity).despawn();
            continue;
        }
        let y = popup.from.y + POPUP_RISE * popup.age / POPUP_SECONDS;
        transform.translation.y = y.round();
        transform.translation.z = Z + 2.0;
        if popup.blink {
            visibility.set_if_neq(if (popup.age * POPUP_BLINK_HZ).fract() < 0.5 {
                Visibility::Inherited
            } else {
                Visibility::Hidden
            });
        }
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
                points: 50,
                side: 1.0,
            }),
            "SHAVE 50"
        );
        assert_eq!(
            popup_text(Shaved {
                chain: 3,
                points: 150,
                side: -1.0,
            }),
            "SHAVE X3 150"
        );
    }

    #[test]
    fn pips_show_quarters_and_a_glint_when_full() {
        assert_eq!(pip_frame(PipLook::Hidden, true), None);
        assert_eq!(pip_frame(PipLook::Filled(0.0), false), Some(0));
        assert_eq!(pip_frame(PipLook::Filled(0.5), false), Some(2));
        assert_eq!(pip_frame(PipLook::Filled(0.99), false), Some(3));
        assert_eq!(pip_frame(PipLook::Full, false), Some(PIP_FULL));
        assert_eq!(pip_frame(PipLook::Full, true), Some(PIP_GLINT));
    }

    #[test]
    fn the_fuel_warning_says_empty_over_low() {
        assert_eq!(fuel_warning(false, false), None);
        assert_eq!(fuel_warning(true, false), Some("LOW FUEL"));
        assert_eq!(fuel_warning(true, true), Some("EMPTY"));
    }
}
