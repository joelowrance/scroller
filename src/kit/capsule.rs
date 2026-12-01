//! The Power-up capsule's look, shared by every Cabinet: the `capsule`
//! sprite (an Accent rim round the Cabinet's backdrop) with the Power-up's
//! letter in Foam on top, and a Bright glint running round the rim.
//!
//! Each Cabinet still owns how its capsules move, their hitbox and what
//! collecting one does; this is only what they look like.

use bevy::prelude::*;

use crate::font::{PixelText, text_at};
use crate::sprites::palette::{BRIGHT, PALETTES};
use crate::sprites::{SpriteAnimation, Sprites};

/// The sprite drawn for every capsule.
pub const CAPSULE_SPRITE: &str = "capsule";

/// The glint runs round the rim in seven steps (frames 0–6), then the
/// capsule rests on frame 7 for as long again, so it twinkles rather than
/// spins.
const GLINT_FRAMES: [usize; 14] = [0, 1, 2, 3, 4, 5, 6, 7, 7, 7, 7, 7, 7, 7];

/// A capsule showing `letter` in Cabinet `cabinet`'s palette. Add the
/// Cabinet's own `Transform`, hitbox and movement alongside it.
pub fn capsule_visual(
    sprites: &Sprites,
    cabinet: usize,
    letter: char,
    frame_seconds: f32,
) -> impl Bundle {
    let foam = PALETTES[cabinet.min(PALETTES.len() - 1)].color(BRIGHT);
    (
        sprites.sprite(CAPSULE_SPRITE, cabinet),
        SpriteAnimation::looping(GLINT_FRAMES, frame_seconds),
        children![text_at(
            PixelText::new(letter.to_string(), foam),
            0.0,
            0.0,
            1
        )],
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_capsule_sprite_has_the_frames_the_glint_uses() {
        let text = crate::sprites::sprite_text(CAPSULE_SPRITE).expect("capsule sprite");
        let frames = text
            .split("\n\n")
            .filter(|f| f.lines().any(|l| !l.starts_with('#') && !l.is_empty()))
            .count();
        let last = *GLINT_FRAMES.iter().max().unwrap();
        assert_eq!(frames, last + 1, "capsule.txt frame count");
    }
}
