//! Crumbs of ground the Hero throws back from the dig face while it digs,
//! and a handful more when the tile breaks open (#173). Looks only: they
//! touch nothing, and digging takes as long as it did.

use bevy::prelude::*;

use super::field::{Field, Ground, cell_center};
use super::hero::Digger;
use super::underground::Underground;
use crate::flow::Screen;
use crate::kit::{Hero, Lifetime, Velocity};
use crate::sprites::Sprites;

/// Seconds between crumbs while the Hero digs.
const SPRAY_SECONDS: f32 = 0.07;
/// Crumbs thrown when a tile breaks open.
const BURST: u32 = 5;
/// How long a crumb flies.
const CRUMB_SECONDS: f32 = 0.35;
/// Pull on a crumb, px/s², screen down.
const GRAVITY: f32 = 260.0;
/// How far ahead of the Hero's centre the dig face is.
const FACE: f32 = 6.0;
/// Under the Hero (z 5), over the ground.
const CRUMB_Z: f32 = 4.5;

/// A crumb in flight: it falls.
#[derive(Component)]
pub struct Crumb;

/// Small seeded dice for crumbs and debris (xorshift), so a replay or the
/// Attract demo throws the same.
#[derive(Default)]
pub(super) struct Dice(u32);

impl Dice {
    /// A number in `0.0..1.0`.
    pub(super) fn roll(&mut self) -> f32 {
        if self.0 == 0 {
            self.0 = 0x2545_f491;
        }
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 17;
        self.0 ^= self.0 << 5;
        (self.0 >> 8) as f32 / (1u32 << 24) as f32
    }
}

/// The spray's clock, the cell being dug and its ground, and the dice.
#[derive(Default)]
pub(super) struct Spray {
    left: f32,
    digging: Option<(IVec2, Ground)>,
    dice: Dice,
}

/// The `c3_crumb` frame for crumbs of `ground`; open ground throws none.
pub fn crumb_frame(ground: Ground) -> Option<usize> {
    match ground {
        Ground::Open => None,
        Ground::Soil => Some(0),
        Ground::Clay => Some(1),
        Ground::Rubble => Some(2),
    }
}

/// The cell the Hero is digging into and its ground, if it is digging.
pub fn digging(digger: &Digger, field: &Field) -> Option<(IVec2, Ground)> {
    let to = digger.target?;
    let ground = field.hero_ground(to)?;
    crumb_frame(ground).map(|_| (to, ground))
}

/// A crumb's launch: back from the face (`back`, a unit vector on screen),
/// tossed up too when the Hero digs sideways, spread by two rolls in
/// `0.0..1.0`.
pub fn throw(back: Vec2, spread: f32, lift: f32) -> Vec2 {
    let side = back.perp() * (spread - 0.5) * 50.0;
    let toss = if back.y == 0.0 {
        30.0 + 40.0 * lift
    } else {
        0.0
    };
    back * (25.0 + 35.0 * lift) + side + Vec2::Y * toss
}

/// Throws crumbs from the face while the Hero digs, and a burst when the
/// tile it was digging opens.
pub(super) fn spray(
    mut commands: Commands,
    time: Res<Time>,
    sprites: Res<Sprites>,
    under: Res<Underground>,
    hero: Single<&Digger, With<Hero>>,
    mut spray: Local<Spray>,
) {
    if under.pan.is_some() {
        spray.digging = None;
        return;
    }
    let digger = *hero;
    let field = &under.field;
    // The tile just dug through breaks open in a burst.
    if let Some((cell, ground)) = spray.digging
        && field.is_open(cell)
    {
        let at = cell_center(cell);
        let back = -facing_on_screen(digger.facing);
        for _ in 0..BURST {
            let (s, l) = (spray.dice.roll(), spray.dice.roll());
            let jitter = Vec2::new(spray.dice.roll() - 0.5, spray.dice.roll() - 0.5) * 10.0;
            spawn_crumb(
                &mut commands,
                &sprites,
                ground,
                at + jitter,
                throw(back, s, l),
            );
        }
    }
    spray.digging = digging(digger, field);
    let Some((_, ground)) = spray.digging else {
        spray.left = 0.0;
        return;
    };
    spray.left -= time.delta_secs();
    while spray.left <= 0.0 {
        spray.left += SPRAY_SECONDS;
        let facing = facing_on_screen(digger.facing);
        let face = digger.position() + facing * FACE;
        let (s, l) = (spray.dice.roll(), spray.dice.roll());
        spawn_crumb(&mut commands, &sprites, ground, face, throw(-facing, s, l));
    }
}

/// Crumbs fall as they fly.
pub(super) fn fall(time: Res<Time>, mut crumbs: Query<&mut Velocity, With<Crumb>>) {
    for mut velocity in &mut crumbs {
        velocity.0.y -= GRAVITY * time.delta_secs();
    }
}

/// The Field's grid steps down the screen; the screen's y goes up.
pub(super) fn facing_on_screen(facing: IVec2) -> Vec2 {
    Vec2::new(facing.x as f32, -facing.y as f32)
}

pub(super) fn spawn_crumb(
    commands: &mut Commands,
    sprites: &Sprites,
    ground: Ground,
    at: Vec2,
    velocity: Vec2,
) {
    let Some(frame) = crumb_frame(ground) else {
        return;
    };
    commands.spawn((
        Crumb,
        sprites.frame("c3_crumb", super::CABINET, frame),
        Transform::from_xyz(at.x, at.y, CRUMB_Z),
        Velocity(velocity),
        Lifetime(CRUMB_SECONDS),
        DespawnOnExit(Screen::Playing),
    ));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_ground_throws_its_own_crumbs() {
        assert_eq!(crumb_frame(Ground::Open), None);
        assert_eq!(crumb_frame(Ground::Soil), Some(0));
        assert_eq!(crumb_frame(Ground::Clay), Some(1));
        assert_eq!(crumb_frame(Ground::Rubble), Some(2));
    }

    /// Crumbs fly back past the Hero and up, whichever way it digs.
    #[test]
    fn crumbs_fly_back_from_the_face_and_up() {
        for facing in [IVec2::X, IVec2::NEG_X, IVec2::Y, IVec2::NEG_Y] {
            let back = -facing_on_screen(facing);
            for (s, l) in [(0.0, 0.0), (0.5, 0.5), (0.99, 0.99)] {
                let v = throw(back, s, l);
                assert!(v.dot(back) > 0.0, "{facing}: {v} goes back");
                if facing.y == 0 {
                    assert!(v.y > 0.0, "{facing}: {v} goes up");
                }
            }
        }
    }

    #[test]
    fn the_dice_stay_in_range() {
        let mut spray = Spray::default();
        for _ in 0..1000 {
            let r = spray.dice.roll();
            assert!((0.0..1.0).contains(&r), "{r}");
        }
    }
}
