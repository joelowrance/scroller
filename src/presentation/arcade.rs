//! The arcade backdrop behind the screens around the play (the title, the
//! High Score Table, name entry and Game Over): a dithered night sky with
//! twinkling stars over a neon grid floor that runs toward the player, like
//! the floor of an arcade at closing time.
//!
//! It is one full-canvas sprite, generated as pixel art at the canvas's own
//! resolution. A moving floor is a strip of [`FRAMES`] frames, each with the
//! grid a step further along, looped by a [`SpriteAnimation`]; a still floor
//! (Game Over: the machine has stopped) is a single frame.

use bevy::asset::RenderAssetUsages;
use bevy::image::ImageSampler;
use bevy::prelude::*;
use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};

use crate::display::{HALF_H, HEIGHT, WIDTH};
use crate::sprites::SpriteAnimation;

/// Frames in one loop of a moving floor: the grid advances one line spacing
/// over the loop, so it repeats seamlessly.
pub const FRAMES: usize = 8;
const FRAME_SECONDS: f32 = 0.09;
/// How far the floor's lines are from the eye: bigger is flatter.
const DEPTH: f32 = 24.0;
/// World units between grid lines, both ways.
const SPACING: f32 = 0.5;
/// Rows below which vertical lines are drawn; nearer the horizon they would
/// merge into a smear.
const MIN_COLUMN_GAP: f32 = 3.0;
/// Rows of solid floor along the bottom edge, like a cabinet's control
/// panel, so the small print there reads cleanly.
pub const FOOTER_ROWS: usize = 12;
/// One star per this many sky pixels, roughly.
const STAR_EVERY: u32 = 230;

/// How a backdrop looks.
#[derive(Clone, Copy, Debug)]
pub struct Scene {
    /// The horizon's height in game coordinates (y up from the centre).
    pub horizon: f32,
    /// The grid lines' colour.
    pub grid: Color,
    /// The sky at the top of the screen and just above the horizon.
    pub sky_top: Color,
    pub sky_horizon: Color,
    /// Whether the floor runs toward the player.
    pub moving: bool,
}

type Rgb = [f32; 3];

fn rgb(color: Color) -> Rgb {
    let c = color.to_srgba();
    [c.red, c.green, c.blue]
}

fn mix(a: Rgb, b: Rgb, t: f32) -> Rgb {
    std::array::from_fn(|i| a[i] + (b[i] - a[i]) * t)
}

/// A cheap, stable hash of a pixel, for placing stars.
fn hash(x: u32, y: u32) -> u32 {
    let mut h = x.wrapping_mul(0x9E37_79B1) ^ y.wrapping_mul(0x85EB_CA77);
    h ^= h >> 15;
    h = h.wrapping_mul(0x2C1B_3C6D);
    h ^ (h >> 12)
}

/// The 4×4 ordered-dither threshold at a pixel, 0 to 1.
fn bayer(x: usize, y: usize) -> f32 {
    const M: [[u8; 4]; 4] = [[0, 8, 2, 10], [12, 4, 14, 6], [3, 11, 1, 9], [15, 7, 13, 5]];
    (f32::from(M[y % 4][x % 4]) + 0.5) / 16.0
}

/// The horizon's row, counted from the top of the canvas.
pub fn horizon_row(scene: &Scene) -> usize {
    (HALF_H - scene.horizon)
        .round()
        .clamp(0.0, HEIGHT as f32 - 1.0) as usize
}

/// The floor's world distance at canvas row `row` below the horizon (1 is
/// the first row under it).
fn depth(row: usize) -> f32 {
    DEPTH / row as f32
}

/// Whether a grid line crosses between rows `row` and `row + 1` under the
/// horizon, with the grid moved `phase` (0 to 1) of a spacing toward the
/// player. Each line is exactly one pixel thick and never skips a row.
fn row_line(row: usize, phase: f32) -> bool {
    let a = (depth(row) / SPACING + phase).floor();
    let b = (depth(row + 1) / SPACING + phase).floor();
    a != b
}

/// Whether a vertical grid line falls between columns `x` and `x + 1` at
/// floor row `row`.
fn column_line(x: usize, row: usize) -> bool {
    let z = depth(row);
    let gap = SPACING * DEPTH / z;
    if gap < MIN_COLUMN_GAP {
        return false;
    }
    let mid = WIDTH as f32 / 2.0;
    let world = |x: f32| (x - mid) * z / DEPTH / SPACING;
    world(x as f32).floor() != world(x as f32 + 1.0).floor()
}

/// One frame of the backdrop as RGBA rows, top to bottom. `frame` picks the
/// grid's position (0 to [`FRAMES`]) and which stars are twinkling.
pub fn pixels(scene: &Scene, frame: usize) -> Vec<u8> {
    let (w, h) = (WIDTH as usize, HEIGHT as usize);
    let horizon = horizon_row(scene);
    let grid = rgb(scene.grid);
    let (top, low) = (rgb(scene.sky_top), rgb(scene.sky_horizon));
    let ground = mix([0.0; 3], grid, 0.07);
    let phase = frame as f32 / FRAMES as f32;
    let mut out = Vec::with_capacity(w * h * 4);
    for y in 0..h {
        for x in 0..w {
            let c = if y < horizon {
                // Sky: banded gradient, ordered-dithered, brightest low down.
                let t = (y as f32 / horizon.max(1) as f32).powf(2.2);
                let bands = 6.0;
                let band = (t * bands + bayer(x, y) - 0.5).round().clamp(0.0, bands) / bands;
                let sky = mix(top, low, band);
                let s = hash(x as u32, y as u32);
                if y + 6 < horizon && s.is_multiple_of(STAR_EVERY) {
                    // A twinkling star dims on one frame in four (FRAMES is a
                    // multiple of four, so the loop stays seamless).
                    let dim = (s / STAR_EVERY) as usize % 4 == frame % 4;
                    let bright = if s & 0x100 != 0 { 1.0 } else { 0.6 };
                    mix(sky, [1.0, 0.95, 1.0], if dim { 0.25 } else { bright })
                } else {
                    sky
                }
            } else if y >= h - FOOTER_ROWS {
                if y == h - FOOTER_ROWS {
                    mix(ground, grid, 0.5)
                } else {
                    mix(ground, [0.0; 3], 0.5)
                }
            } else if y == horizon {
                mix(grid, [1.0; 3], 0.5)
            } else {
                let row = y - horizon;
                // Nearer lines are brighter.
                let near = (row as f32 / (h - horizon) as f32).sqrt();
                let line = mix(ground, grid, 0.3 + 0.45 * near);
                if row_line(row, phase) || column_line(x, row) {
                    line
                } else {
                    ground
                }
            };
            let [r, g, b] = c.map(|v| (v.clamp(0.0, 1.0) * 255.0).round() as u8);
            out.extend_from_slice(&[r, g, b, 255]);
        }
    }
    out
}

/// The backdrop's sprite (and, for a moving floor, its animation), ready to
/// spawn behind everything else.
pub fn bundle(
    scene: Scene,
    images: &mut Assets<Image>,
    layouts: &mut Assets<TextureAtlasLayout>,
) -> impl Bundle + use<> {
    let (w, h) = (WIDTH as usize, HEIGHT as usize);
    let frames = if scene.moving { FRAMES } else { 1 };
    let mut strip = vec![0u8; w * frames * h * 4];
    for f in 0..frames {
        let frame = pixels(&scene, f);
        for y in 0..h {
            let dst = (y * w * frames + f * w) * 4;
            strip[dst..dst + w * 4].copy_from_slice(&frame[y * w * 4..(y + 1) * w * 4]);
        }
    }
    let mut image = Image::new(
        Extent3d {
            width: (w * frames) as u32,
            height: h as u32,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        strip,
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::RENDER_WORLD,
    );
    image.sampler = ImageSampler::nearest();
    let layout =
        TextureAtlasLayout::from_grid(UVec2::new(w as u32, h as u32), frames as u32, 1, None, None);
    (
        Sprite::from_atlas_image(
            images.add(image),
            TextureAtlas {
                layout: layouts.add(layout),
                index: 0,
            },
        ),
        // The grid moves toward the player: later frames are nearer.
        SpriteAnimation::looping((0..frames).collect::<Vec<_>>(), FRAME_SECONDS),
        Transform::from_xyz(0.0, 0.0, -50.0),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    const SCENE: Scene = Scene {
        horizon: -40.0,
        grid: Color::srgb(1.0, 0.2, 0.7),
        sky_top: Color::srgb(0.02, 0.0, 0.06),
        sky_horizon: Color::srgb(0.25, 0.05, 0.3),
        moving: true,
    };

    #[test]
    fn near_rows_are_mostly_floor_and_the_loop_is_seamless() {
        for f in 0..FRAMES {
            let phase = f as f32 / FRAMES as f32;
            // Away from the horizon the lines are well apart.
            let lines = (10..100).filter(|r| row_line(*r, phase)).count();
            assert!((3..=6).contains(&lines), "frame {f}: {lines}");
        }
        // A full loop moves the grid exactly one spacing: frame FRAMES is
        // frame 0 again.
        for r in 1..100 {
            assert_eq!(row_line(r, 0.0), row_line(r, 1.0), "row {r}");
        }
    }

    #[test]
    fn the_floor_lines_move_between_frames() {
        let a = pixels(&SCENE, 0);
        let b = pixels(&SCENE, 3);
        let floor = horizon_row(&SCENE) + 1;
        let start = floor * WIDTH as usize * 4;
        assert_ne!(a[start..], b[start..]);
    }

    #[test]
    fn the_backdrop_is_opaque_with_stars_in_the_sky() {
        let px = pixels(&SCENE, 0);
        assert_eq!(px.len(), (WIDTH * HEIGHT * 4) as usize);
        assert!(px.chunks(4).all(|p| p[3] == 255));
        let sky = &px[..horizon_row(&SCENE) * WIDTH as usize * 4];
        let stars = sky.chunks(4).filter(|p| p[0] > 150 && p[2] > 150).count();
        assert!(stars > 20, "{stars} stars");
    }

    #[test]
    fn the_footer_is_plain() {
        let px = pixels(&SCENE, 0);
        let w = WIDTH as usize;
        let row = |y: usize| &px[y * w * 4..(y + 1) * w * 4];
        let last = row(HEIGHT as usize - 1);
        assert!(last.chunks(4).all(|p| p == &last[..4]));
    }

    #[test]
    fn vertical_lines_fan_out_toward_the_player() {
        let count = |row: usize| {
            (0..WIDTH as usize - 1)
                .filter(|x| column_line(*x, row))
                .count()
        };
        let near = count(HEIGHT as usize / 2);
        let far = count(25);
        assert!(near > 0 && far > near, "near {near}, far {far}");
        // Next to the horizon they would smear, so none are drawn.
        assert_eq!(count(1), 0);
    }
}
