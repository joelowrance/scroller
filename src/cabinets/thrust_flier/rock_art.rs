//! UPDRAFT's cavern rock, baked into a few big images when a cavern is drawn
//! (#172). The rock never changes in play, so one sprite per band of rows
//! replaces a sprite per edge tile.
//!
//! - Each rock tile next to air takes the `c2_rock` frame for its mask of
//!   open sides (N=1, E=2, S=4, W=8), in one of the sheet's crack variants
//!   (16 frames each) picked by position. That art gives the lit Clay rims on the
//!   north and west, the Plum shade to the south and east, the cracks and
//!   the knocked-off corners.
//! - Depth: the further a pixel is from the air, the more Plum is dithered
//!   into its Clay (a 4×4 ordered dither), up to [`DEEPEST`]. Thick rock
//!   reads as deep and its rims as lit, with no new colour.
//! - Pads count as solid, as they do for the masks, so the rock under a
//!   Pad isn't rimmed. Pad and air tiles are left clear.

use bevy::prelude::*;

use super::cavern::{COLS, Cavern, TILE, Tile};
use super::palette::{CLAY, PLUM};
use crate::sprites::SheetPixels;

/// Rows of tiles per baked image.
pub const CHUNK_ROWS: usize = 32;
/// Pixels next to the air that stay clean Clay where the art is Clay.
const RIM: f32 = 5.0;
/// How many pixels deeper it takes to add the whole [`DEEPEST`] share.
const FALLOFF: f32 = 24.0;
/// The most Plum dithered into deep rock, as a share of its pixels. It
/// stays well under a half, so deep rock still reads as Clay: a wall.
const DEEPEST: f32 = 0.25;
/// The 4×4 ordered-dither thresholds, in sixteenths.
const BAYER: [[u8; 4]; 4] = [[0, 8, 2, 10], [12, 4, 14, 6], [3, 11, 1, 9], [15, 7, 13, 5]];

/// The cavern's rock as RGBA pixels, `COLS × 8` wide, `rows × 8` tall, the
/// top row first.
pub struct RockPixels {
    pub size: UVec2,
    pub rgba: Vec<u8>,
}

impl RockPixels {
    /// The pixels of rows `rows` of tiles, as one image's worth.
    pub fn chunk(&self, rows: std::ops::Range<usize>) -> (UVec2, Vec<u8>) {
        let stride = self.size.x as usize * 4;
        let px = TILE as usize;
        let rgba = self.rgba[rows.start * px * stride..rows.end * px * stride].to_vec();
        (UVec2::new(self.size.x, (rows.len() * px) as u32), rgba)
    }
}

/// The share of a Clay pixel `d` pixels from the air that is dithered Plum.
pub fn depth_share(d: f32) -> f32 {
    ((d - RIM) / FALLOFF).clamp(0.0, 1.0) * DEEPEST
}

/// Whether the dither turns a pixel at `(x, y)` Plum at a given share.
fn dithered(x: usize, y: usize, share: f32) -> bool {
    (BAYER[y % 4][x % 4] as f32 + 0.5) / 16.0 < share
}

/// Which of `variants` crack variants the tile at column `c`, row `r` takes:
/// scattered by a hash of its position, so edges don't repeat one crack.
pub fn variant(c: usize, r: usize, variants: usize) -> usize {
    let h = (c as u32).wrapping_mul(0x9E37_79B1) ^ (r as u32).wrapping_mul(0x85EB_CA77);
    (h ^ (h >> 15)) as usize % variants
}

/// The open-sides mask of a rock tile (0 when buried).
pub fn mask(cavern: &Cavern, c: i32, r: i32) -> usize {
    let air = |c: i32, r: i32| !cavern.tile(c, r).solid();
    (air(c, r - 1) as usize)
        | (air(c + 1, r) as usize) << 1
        | (air(c, r + 1) as usize) << 2
        | (air(c - 1, r) as usize) << 3
}

/// Every pixel's distance to the nearest air pixel, roughly Euclidean (a
/// 3-4 chamfer), in pixels. Off the cavern counts as rock.
fn air_distance(cavern: &Cavern, w: usize, h: usize) -> Vec<f32> {
    const FAR: u32 = u32::MAX / 2;
    let px = TILE as usize;
    let mut d: Vec<u32> = (0..w * h)
        .map(|i| {
            let (x, y) = (i % w, i / w);
            if cavern.tile((x / px) as i32, (y / px) as i32).solid() {
                FAR
            } else {
                0
            }
        })
        .collect();
    let relax = |d: &mut [u32], i: usize, j: usize, cost: u32| {
        let through = d[j] + cost;
        if through < d[i] {
            d[i] = through;
        }
    };
    for y in 0..h {
        for x in 0..w {
            let i = y * w + x;
            if x > 0 {
                relax(&mut d, i, i - 1, 3);
            }
            if y > 0 {
                relax(&mut d, i, i - w, 3);
                if x > 0 {
                    relax(&mut d, i, i - w - 1, 4);
                }
                if x + 1 < w {
                    relax(&mut d, i, i - w + 1, 4);
                }
            }
        }
    }
    for y in (0..h).rev() {
        for x in (0..w).rev() {
            let i = y * w + x;
            if x + 1 < w {
                relax(&mut d, i, i + 1, 3);
            }
            if y + 1 < h {
                relax(&mut d, i, i + w, 3);
                if x + 1 < w {
                    relax(&mut d, i, i + w + 1, 4);
                }
                if x > 0 {
                    relax(&mut d, i, i + w - 1, 4);
                }
            }
        }
    }
    d.into_iter().map(|v| v as f32 / 3.0).collect()
}

/// Bakes the cavern's rock. `art` is the `c2_rock` sheet in UPDRAFT's
/// palette (16 mask frames); without it the rock is plain shaded Clay.
pub fn bake(cavern: &Cavern, art: Option<&SheetPixels>) -> RockPixels {
    let px = TILE as usize;
    let (w, h) = (COLS * px, cavern.rows() * px);
    let distance = air_distance(cavern, w, h);
    let clay = CLAY.to_srgba().to_u8_array();
    let plum = PLUM.to_srgba().to_u8_array();
    let art = art.filter(|a| a.frames >= 16);
    let variants = art.map_or(1, |a| a.frames as usize / 16);
    let mut rgba = vec![0u8; w * h * 4];
    for r in 0..cavern.rows() {
        for c in 0..COLS {
            if cavern.tile(c as i32, r as i32) != Tile::Rock {
                continue;
            }
            let frame = (mask(cavern, c as i32, r as i32) + 16 * variant(c, r, variants)) as u32;
            for ty in 0..px {
                for tx in 0..px {
                    let (x, y) = (c * px + tx, r * px + ty);
                    // Buried tiles skip the art's cracks: depth alone
                    // shades them, so thick rock doesn't repeat a pattern.
                    let drawn = match art.filter(|_| !frame.is_multiple_of(16)) {
                        Some(a) => {
                            let ax = tx as u32 * a.frame_size.x / TILE as u32;
                            let ay = ty as u32 * a.frame_size.y / TILE as u32;
                            a.pixel(frame, ax, ay)
                        }
                        None => clay,
                    };
                    let colour = if drawn[3] == 0 {
                        continue;
                    } else if drawn == clay && dithered(x, y, depth_share(distance[y * w + x])) {
                        plum
                    } else {
                        drawn
                    };
                    let i = (y * w + x) * 4;
                    rgba[i..i + 4].copy_from_slice(&colour);
                }
            }
        }
    }
    RockPixels {
        size: UVec2::new(w as u32, h as u32),
        rgba,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cabinets::thrust_flier::stage_cavern;

    #[test]
    fn rims_stay_clean_and_deep_rock_darkens_but_stays_clay() {
        assert_eq!(depth_share(0.0), 0.0);
        assert_eq!(depth_share(RIM), 0.0);
        assert!(depth_share(12.0) > 0.0 && depth_share(12.0) < depth_share(24.0));
        assert_eq!(depth_share(500.0), DEEPEST);
        const { assert!(DEEPEST < 0.5, "deep rock must stay mostly Clay") };
    }

    #[test]
    fn only_rock_is_drawn_and_only_in_clay_and_plum() {
        let cavern = stage_cavern(1);
        let rock = bake(&cavern, None);
        let clay = CLAY.to_srgba().to_u8_array();
        let plum = PLUM.to_srgba().to_u8_array();
        let px = TILE as usize;
        let w = rock.size.x as usize;
        for (i, p) in rock.rgba.chunks(4).enumerate() {
            let (x, y) = (i % w, i / w);
            let solid_rock = cavern.tile((x / px) as i32, (y / px) as i32) == Tile::Rock;
            if solid_rock {
                assert!(p == clay || p == plum, "rock pixel {x},{y} is {p:?}");
            } else {
                assert_eq!(p[3], 0, "non-rock pixel {x},{y} is drawn");
            }
        }
    }

    #[test]
    fn chunks_cover_every_row_once() {
        let cavern = stage_cavern(0);
        let rock = bake(&cavern, None);
        let rows = cavern.rows();
        let mut total = 0;
        for start in (0..rows).step_by(CHUNK_ROWS) {
            let (size, rgba) = rock.chunk(start..(start + CHUNK_ROWS).min(rows));
            assert_eq!(rgba.len(), (size.x * size.y * 4) as usize);
            total += size.y;
        }
        assert_eq!(total, rock.size.y);
    }
}
