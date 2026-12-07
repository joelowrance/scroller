//! The weight of a cave-in (#173): the screen shakes when a Jolt knocks a
//! strut loose and harder when its span falls in, and each fallen tile
//! throws up a dust cloud and a few rubble crumbs. Looks only: nothing here
//! touches play.

use bevy::prelude::*;

use super::crumbs::{Dice, spawn_crumb};
use super::field::{Ground, cell_center};
use super::underground::{CaveInFell, Jolted};
use crate::flow::Screen;
use crate::kit::{Lifetime, Shake, Velocity};
use crate::sprites::{SpriteAnimation, Sprites};
use crate::tuning::Tuning;

/// How long a dust cloud hangs, over its three frames.
const CLOUD_SECONDS: f32 = 0.45;
/// How fast a dust cloud drifts up, px/s.
const CLOUD_RISE: f32 = 14.0;
/// Rubble crumbs thrown from each fallen tile.
const DEBRIS: u32 = 3;
/// Over the span tiles and the cave-in frames, under the Hero (z 5).
const CLOUD_Z: f32 = 4.6;

/// A cave-in's dust cloud.
#[derive(Component)]
pub struct DustCloud;

/// Shakes the screen for knocked struts and falling spans, and throws dust
/// and rubble from every fallen tile.
pub(super) fn cave_in_impact(
    mut commands: Commands,
    tuning: Res<Tuning>,
    sprites: Res<Sprites>,
    mut jolted: MessageReader<Jolted>,
    mut fell: MessageReader<CaveInFell>,
    mut shake: MessageWriter<Shake>,
    mut dice: Local<Dice>,
) {
    let strut = &tuning.tunneler.strut;
    if jolted.read().any(|j| j.took_strut) {
        shake.write(Shake(strut.knock_shake));
    }
    for cave in fell.read() {
        shake.write(Shake(fall_shake(strut.fall_shake, cave.cells.len())));
        for &at in &cave.cells {
            let centre = cell_center(at);
            commands.spawn((
                DustCloud,
                sprites.sprite("c3_dustcloud", super::CABINET),
                SpriteAnimation::once([0, 1, 2], CLOUD_SECONDS / 3.0),
                Transform::from_xyz(centre.x, centre.y, CLOUD_Z),
                Velocity(Vec2::Y * CLOUD_RISE),
                Lifetime(CLOUD_SECONDS),
                DespawnOnExit(Screen::Playing),
            ));
            for _ in 0..DEBRIS {
                let (side, lift) = (dice.roll(), dice.roll());
                let from = centre + Vec2::new(dice.roll() - 0.5, dice.roll() - 0.5) * 12.0;
                spawn_crumb(
                    &mut commands,
                    &sprites,
                    Ground::Rubble,
                    from,
                    debris(side, lift),
                );
            }
        }
    }
}

/// A span's shake: the full amount for a long span, less for a short one.
pub fn fall_shake(full: f32, tiles: usize) -> f32 {
    full * (0.5 + 0.1 * tiles.min(5) as f32)
}

/// A rubble crumb's launch from a fallen tile: up and out to either side,
/// spread by two rolls in `0.0..1.0`.
pub fn debris(side: f32, lift: f32) -> Vec2 {
    Vec2::new((side - 0.5) * 90.0, 40.0 + 50.0 * lift)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn longer_spans_shake_harder_up_to_the_full_amount() {
        assert!(fall_shake(0.6, 1) < fall_shake(0.6, 3));
        assert_eq!(fall_shake(0.6, 5), 0.6);
        assert_eq!(fall_shake(0.6, 9), 0.6);
    }

    #[test]
    fn debris_flies_up_to_both_sides() {
        assert!(debris(0.0, 0.0).x < 0.0);
        assert!(debris(1.0, 0.0).x > 0.0);
        for (s, l) in [(0.0, 0.0), (1.0, 1.0), (0.5, 0.5)] {
            assert!(debris(s, l).y > 0.0);
        }
    }
}
