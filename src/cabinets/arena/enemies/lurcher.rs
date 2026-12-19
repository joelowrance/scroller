//! The Lurcher, the walker (`docs/cabinets/3-arena.md`, "Enemies"): at
//! every step it heads for the Hero by its shortest path. Slow enough to
//! outwalk, dangerous only in numbers.

use bevy::math::Vec2;

use super::{Enemy, heading};
use crate::cabinets::arena::grid::Layout;

/// The way a Lurcher wants to go this step: at the Hero.
pub fn wish(layout: &Layout, dist: &[u32], lurcher: &Enemy, hero: Vec2) -> Vec2 {
    heading(layout, dist, lurcher.pos, hero, lurcher.kind.hitbox() / 2.0)
}
