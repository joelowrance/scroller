//! How enemies look: the `c1_*` sprites in `assets/sprites/`, each with a
//! 1 px Foam outline (rim-lit, Foam above and Sea below, on the big ships),
//! top-lit shading and a Signal eye or core
//! (docs/cabinets/1-side-shooter.md, Palette). Nothing else draws enemies.
//!
//! The enemy entity itself keeps an invisible hull-coloured sprite, so the
//! kit's explosions take the hull colour and its hit flash (which tints that
//! sprite white) can be seen: [`show_skins`] then shows a white silhouette
//! over the art. The art is a [`Skin`] child; the eye is a [`Core`] child
//! over the art's Signal pixels, so warnings can flash it.

use bevy::prelude::*;

use super::Kind;
use super::brain::{Brain, Clam, FerryPhase};
use crate::cabinets::side_shooter::CABINET;
use crate::cabinets::side_shooter::tuning::EnemyTypes;
use crate::sprites::{SpriteAnimation, Sprites};

/// The Cabinet 1 colours enemies use. The palette is defined once, in
/// `sprites::palette`.
pub mod palette {
    pub use crate::cabinets::side_shooter::palette::{FOAM, RUST, SEA, SIGNAL};
}

use palette::*;

/// The sprite size of each kind, from the design doc's enemy table. Hitboxes
/// come from these, not from the art.
pub fn size(kind: Kind) -> Vec2 {
    let (w, h) = match kind {
        Kind::Skiff => (10.0, 6.0),
        Kind::Gull => (12.0, 8.0),
        Kind::Bellbuoy => (12.0, 12.0),
        Kind::Lamplighter => (20.0, 14.0),
        Kind::Hook => (14.0, 8.0),
        Kind::Ferry => (48.0, 32.0),
        Kind::Barnacle => (12.0, 10.0),
        Kind::Clam => (16.0, 14.0),
        Kind::Mote => (4.0, 4.0),
        Kind::ArcPylon => (10.0, 16.0),
    };
    Vec2::new(w, h)
}

/// The sprite in `assets/sprites/` for each kind.
pub fn sprite_name(kind: Kind) -> &'static str {
    match kind {
        Kind::Skiff => "c1_skiff",
        Kind::Gull => "c1_gull",
        Kind::Bellbuoy => "c1_bellbuoy",
        Kind::Lamplighter => "c1_lamplighter",
        Kind::Hook => "c1_hook",
        Kind::Ferry => "c1_ferry",
        Kind::Barnacle => "c1_barnacle",
        Kind::Clam => "c1_clam",
        Kind::Mote => "c1_mote",
        Kind::ArcPylon => "c1_arc_pylon",
    }
}

/// Where the eye or core sits in the art: left column, top row, width and
/// height in sprite pixels. It covers the art's Signal pixels exactly (a
/// test checks this against the sprite files).
pub fn core_rect(kind: Kind) -> (u32, u32, u32, u32) {
    match kind {
        Kind::Skiff => (2, 2, 2, 2),
        Kind::Gull => (2, 3, 2, 2),
        Kind::Bellbuoy => (5, 5, 2, 2),
        Kind::Lamplighter => (1, 5, 3, 3),
        Kind::Hook => (3, 3, 2, 2),
        Kind::Ferry => (32, 5, 4, 2),
        Kind::Barnacle => (4, 2, 4, 2),
        Kind::Clam => (6, 5, 4, 4),
        Kind::Mote => (1, 1, 1, 1),
        Kind::ArcPylon => (3, 6, 4, 4),
    }
}

/// The frames an enemy loops through and seconds per frame, or `None` for
/// art whose frame follows its state (see [`show_skins`]).
fn idle(kind: Kind) -> Option<(&'static [usize], f32)> {
    Some(match kind {
        Kind::Skiff => (&[0, 1], 0.12),
        Kind::Gull => (&[0, 1, 2, 1], 0.1),
        Kind::Bellbuoy => (&[0, 1], 0.35),
        Kind::Lamplighter | Kind::Hook => (&[0, 1], 0.08),
        Kind::Ferry => (&FERRY_WHOLE, 0.5),
        Kind::Mote => (&[0, 1], 0.1),
        Kind::ArcPylon => (&[0, 1], 0.15),
        Kind::Barnacle | Kind::Clam => return None,
    })
}

/// A Ferry's blinking hull lights, whole and then battered.
const FERRY_WHOLE: [usize; 2] = [0, 1];
const FERRY_BATTERED: [usize; 2] = [2, 3];
/// Clam frames: shut, cracking just before it opens, open.
const CLAM_SHUT: usize = 0;
const CLAM_CRACKING: usize = 1;
const CLAM_OPEN: usize = 2;
/// How long before opening a Clam shows the cracking frame. A look, not a
/// gameplay number: the shell is shut and immune either way.
const CLAM_CRACK_SECONDS: f32 = 0.25;

/// The enemy's art, a child of the enemy.
#[derive(Component)]
pub struct Skin;

/// A white silhouette over the art, shown while the kit flashes the enemy.
#[derive(Component)]
pub struct FlashOverlay;

/// What [`show_skins`] needs to pick a frame: full HP (a Ferry looks
/// battered below half) and last x (a Hook faces the way it flies).
#[derive(Component)]
pub struct Look {
    full_hp: u32,
    last_x: f32,
    /// Seconds a Ferry has been sinking, for its tilt.
    sinking: f32,
}

/// The glowing eye or core that lights up as a warning (and, on a Clam,
/// shows only while the shell is open).
#[derive(Component)]
pub struct Core;

/// A Barnacle's barrel; [`aim_barrel`] turns it each frame.
#[derive(Component)]
pub struct Barrel;

const BARREL_SIZE: Vec2 = Vec2::new(7.0, 2.0);

/// Places a barrel so it sticks out from the dome's centre at `angle`
/// (radians).
pub fn aim_barrel(transform: &mut Transform, angle: f32) {
    let reach = Vec2::from_angle(angle) * BARREL_SIZE.x / 2.0;
    transform.translation.x = reach.x;
    transform.translation.y = reach.y;
    transform.rotation = Quat::from_rotation_z(angle);
}

/// The centre of the core relative to the enemy's centre. `flipped` art
/// (a ceiling Barnacle or the upper Arc Gate pylon) is mirrored top to
/// bottom.
pub fn core_offset(kind: Kind, flipped: bool) -> Vec2 {
    let size = size(kind);
    let (x, y, w, h) = core_rect(kind);
    let at = Vec2::new(
        -size.x / 2.0 + x as f32 + w as f32 / 2.0,
        size.y / 2.0 - y as f32 - h as f32 / 2.0,
    );
    if flipped {
        at * Vec2::new(1.0, -1.0)
    } else {
        at
    }
}

/// Draws an enemy of `kind` on `entity`: an invisible hull-coloured sprite
/// on the entity, and the art, flash silhouette, core and (on a Barnacle)
/// barrel as children.
pub fn body(entity: &mut EntityCommands, kind: Kind, flipped: bool, hp: u32, sprites: &Sprites) {
    let hull = match kind {
        Kind::Barnacle | Kind::ArcPylon | Kind::Clam => RUST,
        _ => SEA,
    };
    let name = sprite_name(kind);
    let mut skin = sprites.sprite(name, CABINET);
    skin.flip_y = flipped;
    let mut overlay = sprites.shadow(name, 0, Color::WHITE);
    overlay.flip_y = flipped;
    let (_, _, w, h) = core_rect(kind);
    entity
        .insert((
            Sprite::from_color(hull, Vec2::ZERO),
            Look {
                full_hp: hp,
                last_x: f32::NAN,
                sinking: 0.0,
            },
        ))
        .with_children(|c| {
            let mut art = c.spawn((Skin, skin, Transform::default()));
            if let Some((frames, seconds)) = idle(kind) {
                art.insert(SpriteAnimation::looping(frames, seconds));
            }
            c.spawn((
                FlashOverlay,
                overlay,
                Transform::from_xyz(0.0, 0.0, 0.2),
                Visibility::Hidden,
            ));
            c.spawn((
                Core,
                Sprite::from_color(SIGNAL, Vec2::new(w as f32, h as f32)),
                Transform::from_translation(core_offset(kind, flipped).extend(0.1)),
                if kind == Kind::Clam {
                    Visibility::Hidden
                } else {
                    Visibility::Inherited
                },
            ));
            if kind == Kind::Barnacle {
                // Starts pointing away from the wall it sits on, behind the dome.
                let flip = if flipped { -1.0 } else { 1.0 };
                let mut transform = Transform::from_xyz(0.0, 0.0, -0.05);
                aim_barrel(&mut transform, flip * std::f32::consts::FRAC_PI_2);
                c.spawn((Barrel, Sprite::from_color(FOAM, BARREL_SIZE), transform));
            }
        });
}

/// A Ferry rocks gently on station and tips bow-up as it sinks. Looks
/// only: collision ignores rotation.
const FERRY_ROCK_RADIANS: f32 = 0.025;
const FERRY_ROCK_SECONDS: f32 = 3.0;
const FERRY_SINK_TILT_PER_SECOND: f32 = 0.12;
const FERRY_SINK_TILT_MAX: f32 = 0.2;

/// A Ferry's tilt in radians: a slow rock at `clock` seconds, or, once it
/// has been sinking for `sinking` seconds, its bow (on the left) rising.
pub fn ferry_tilt(sinking_now: bool, clock: f32, sinking: f32) -> f32 {
    if sinking_now {
        -(sinking * FERRY_SINK_TILT_PER_SECOND).min(FERRY_SINK_TILT_MAX)
    } else {
        FERRY_ROCK_RADIANS * (clock * std::f32::consts::TAU / FERRY_ROCK_SECONDS).sin()
    }
}

/// The Clam frame for a shell of this age.
pub fn clam_frame(age: f32, t: &EnemyTypes) -> usize {
    if Clam::open_at(age, t) {
        CLAM_OPEN
    } else if Clam::open_at(age + CLAM_CRACK_SECONDS, t) {
        CLAM_CRACKING
    } else {
        CLAM_SHUT
    }
}

/// Picks each enemy's frame from its state, faces Hooks the way they fly,
/// and shows the white silhouette while the kit flashes the enemy.
#[allow(clippy::type_complexity)]
pub fn show_skins(
    time: Res<Time>,
    tuning: Res<crate::tuning::Tuning>,
    mut enemies: Query<(
        &super::Enemy,
        &super::EnemyBrain,
        &crate::kit::Health,
        &mut Transform,
        &Sprite,
        &mut Look,
        &Children,
    )>,
    mut skins: Query<
        (&mut Sprite, Option<&mut SpriteAnimation>),
        (With<Skin>, Without<FlashOverlay>, Without<super::Enemy>),
    >,
    mut overlays: Query<
        (&mut Sprite, &mut Visibility),
        (With<FlashOverlay>, Without<Skin>, Without<super::Enemy>),
    >,
    mut cores: Query<&mut Transform, (With<Core>, Without<super::Enemy>)>,
) {
    let t = &tuning.side_shooter.enemies;
    for (enemy, brain, health, mut transform, hull, mut look, children) in &mut enemies {
        if let Brain::Ferry(ferry) = &brain.0 {
            if ferry.phase == FerryPhase::Sink {
                look.sinking += time.delta_secs();
            }
            let tilt = ferry_tilt(ferry.phase == FerryPhase::Sink, enemy.clock, look.sinking);
            transform.rotation = Quat::from_rotation_z(tilt);
        }
        let x = transform.translation.x;
        let moved = x - look.last_x;
        look.last_x = x;
        let mut shown = None;
        for child in children.iter() {
            let Ok((mut skin, animation)) = skins.get_mut(child) else {
                continue;
            };
            match (&brain.0, animation) {
                (Brain::Clam(clam), _) => {
                    if let Some(atlas) = &mut skin.texture_atlas {
                        atlas.index = clam_frame(clam.age(), t);
                    }
                }
                (_, Some(mut animation)) if enemy.kind == Kind::Ferry => {
                    let frames = if health.0 * 2 < look.full_hp {
                        FERRY_BATTERED
                    } else {
                        FERRY_WHOLE
                    };
                    if animation.frames != frames {
                        animation.frames = frames.to_vec();
                    }
                }
                _ => {}
            }
            // Hooks are drawn nose left; mirror them while they fly right.
            if enemy.kind == Kind::Hook && moved.abs() > f32::EPSILON {
                skin.flip_x = moved > 0.0;
                let x = core_offset(Kind::Hook, false).x;
                for core in children.iter() {
                    if let Ok(mut core) = cores.get_mut(core) {
                        core.translation.x = if skin.flip_x { -x } else { x };
                    }
                }
            }
            shown = Some((skin.texture_atlas.as_ref().map(|a| a.index), skin.flip_x));
        }
        let flashing = hull.color == Color::WHITE;
        for child in children.iter() {
            let Ok((mut overlay, mut visibility)) = overlays.get_mut(child) else {
                continue;
            };
            visibility.set_if_neq(if flashing {
                Visibility::Inherited
            } else {
                Visibility::Hidden
            });
            if let Some((index, flip_x)) = shown {
                overlay.flip_x = flip_x;
                if let (Some(atlas), Some(index)) = (&mut overlay.texture_atlas, index) {
                    atlas.index = index;
                }
            }
        }
    }
}

/// The colour of a core: Signal normally, flashing Foam while warning.
pub fn core_color(warning: bool, clock: f32) -> Color {
    if warning && ((clock * 20.0) as u32).is_multiple_of(2) {
        FOAM
    } else {
        SIGNAL
    }
}

/// An enemy bullet: a Signal dot with a Foam centre.
pub fn bullet_core() -> impl Bundle {
    (
        Sprite::from_color(FOAM, Vec2::ONE),
        Transform::from_xyz(0.0, 0.0, 0.1),
    )
}

pub const BULLET: Color = SIGNAL;

/// The arc between Arc Gate pylons: solid Foam while live, a faint Foam
/// flicker while it warns, otherwise nothing. Foam, not Spark: Spark is the
/// Hero's colour, and backgrounds never use Foam, so the arc reads as enemy.
pub fn arc_look(live: bool, warning: bool, clock: f32) -> (Color, Visibility) {
    if live {
        (FOAM, Visibility::Inherited)
    } else if warning && ((clock * 20.0) as u32).is_multiple_of(2) {
        (FOAM.with_alpha(0.6), Visibility::Inherited)
    } else {
        (FOAM, Visibility::Hidden)
    }
}

/// The chevron that warns of a Hook coming from behind.
pub fn chevron() -> impl Bundle {
    Sprite::from_color(FOAM, Vec2::new(4.0, 6.0))
}

#[cfg(test)]
mod tests {
    use super::*;

    const KINDS: [Kind; 10] = [
        Kind::Skiff,
        Kind::Gull,
        Kind::Bellbuoy,
        Kind::Lamplighter,
        Kind::Hook,
        Kind::Ferry,
        Kind::Barnacle,
        Kind::Clam,
        Kind::Mote,
        Kind::ArcPylon,
    ];

    /// A sprite file's frames as rows of characters.
    fn frames(name: &str) -> Vec<Vec<Vec<char>>> {
        let text = crate::sprites::sprite_text(name).unwrap_or_else(|| panic!("no sprite {name}"));
        let mut out = vec![Vec::new()];
        for line in text.lines().filter(|l| !l.starts_with('#')) {
            if line.trim().is_empty() {
                if !out.last().unwrap().is_empty() {
                    out.push(Vec::new());
                }
            } else {
                out.last_mut()
                    .unwrap()
                    .push(line.trim_end().chars().collect());
            }
        }
        out.retain(|f| !f.is_empty());
        out
    }

    #[test]
    fn every_enemy_sprite_matches_its_design_size() {
        for kind in KINDS {
            let size = size(kind);
            for frame in frames(sprite_name(kind)) {
                assert_eq!(frame.len() as f32, size.y, "{kind:?} height");
                assert_eq!(frame[0].len() as f32, size.x, "{kind:?} width");
            }
        }
    }

    #[test]
    fn the_core_covers_the_signal_pixels_of_the_art() {
        for kind in KINDS {
            let all = frames(sprite_name(kind));
            let frame = if kind == Kind::Clam {
                &all[CLAM_OPEN]
            } else {
                &all[0]
            };
            let signal: Vec<(u32, u32)> = frame
                .iter()
                .enumerate()
                .flat_map(|(y, row)| {
                    row.iter()
                        .enumerate()
                        .filter(|(_, c)| **c == '7')
                        .map(move |(x, _)| (x as u32, y as u32))
                })
                .collect();
            let (x, y, w, h) = core_rect(kind);
            assert_eq!(signal.len() as u32, w * h, "{kind:?}: Signal pixels");
            for (px, py) in signal {
                assert!(
                    (x..x + w).contains(&px) && (y..y + h).contains(&py),
                    "{kind:?}: Signal pixel ({px}, {py}) outside the core"
                );
            }
        }
    }

    #[test]
    fn enemy_art_keeps_to_the_enemy_colours() {
        // Spark and Ember belong to the Hero (docs/cabinets/1-side-shooter.md).
        for kind in KINDS {
            for frame in frames(sprite_name(kind)) {
                for c in frame.iter().flatten() {
                    assert!(!matches!(c, '4' | '6'), "{kind:?} uses a Hero colour");
                }
            }
        }
    }

    #[test]
    fn a_clam_cracks_just_before_it_opens() {
        let t = EnemyTypes::default();
        let closed = t.clam.closed_seconds;
        assert_eq!(clam_frame(0.0, &t), CLAM_SHUT);
        assert_eq!(clam_frame(closed - 0.1, &t), CLAM_CRACKING);
        assert_eq!(clam_frame(closed + 0.1, &t), CLAM_OPEN);
    }

    #[test]
    fn a_sinking_ferry_tips_bow_up_and_stops_tipping() {
        let rock = (0..60).map(|i| ferry_tilt(false, i as f32 * 0.1, 0.0).abs());
        assert!(rock.fold(0.0, f32::max) <= FERRY_ROCK_RADIANS + 1e-6);
        // Clockwise is negative: the bow on the left rises.
        assert!(ferry_tilt(true, 0.0, 1.0) < 0.0);
        assert!(ferry_tilt(true, 0.0, 2.0) < ferry_tilt(true, 0.0, 1.0));
        assert_eq!(ferry_tilt(true, 0.0, 60.0), -FERRY_SINK_TILT_MAX);
    }

    #[test]
    fn a_flipped_core_mirrors_top_to_bottom() {
        let up = core_offset(Kind::Barnacle, false);
        let down = core_offset(Kind::Barnacle, true);
        assert_eq!(up.x, down.x);
        assert_eq!(up.y, -down.y);
        assert!(up.y > 0.0, "the sight sits on top of the dome");
    }
}
