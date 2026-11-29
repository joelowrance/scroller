//! The title logo: "ONE MORE CREDIT" in chunky slanted letters with a
//! sunset-chrome gradient, a dark outline and a drop shadow, generated as
//! pixel art at the canvas's own resolution. "ONE MORE" sits small over a
//! big "CREDIT". A glint sweeps across it now and then.

use bevy::asset::RenderAssetUsages;
use bevy::image::ImageSampler;
use bevy::prelude::*;
use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};

use crate::sprites::SpriteAnimation;

/// The logo's lines, top to bottom, each with its cell size: every grid cell
/// of a letter becomes CELL×CELL pixels.
const LINES: [(&str, usize); 2] = [("ONE MORE", 2), ("CREDIT", 3)];
/// Letters are drawn on a grid GRID_H cells tall; widths vary by letter.
const GRID_H: usize = 9;
/// Grid cells between letters, and the width of a space.
const GAP_CELLS: usize = 1;
const SPACE_CELLS: usize = 3;
/// Pixels between the lines.
const LINE_GAP: usize = 3;
/// Rows of letter per pixel of rightward slant (bottom row unslanted).
const SLANT_EVERY: usize = 4;
const SHADOW: usize = 2;
/// Glint positions in the animation, plus one frame with no glint.
const GLINT_STEPS: usize = 14;
const GLINT_FRAMES: usize = GLINT_STEPS + 1;
/// Seconds per glint frame, and frames of rest between sweeps.
const GLINT_FRAME_SECONDS: f32 = 0.035;
const REST_FRAMES: usize = 90;

#[rustfmt::skip]
const LETTERS: &[(char, [&str; GRID_H])] = &[
    ('O', [".#####.", "##...##", "##...##", "##...##", "##...##", "##...##", "##...##", "##...##", ".#####."]),
    ('N', ["##...##", "###..##", "###..##", "####.##", "##.####", "##..###", "##..###", "##...##", "##...##"]),
    ('E', ["#######", "##.....", "##.....", "##.....", "######.", "##.....", "##.....", "##.....", "#######"]),
    ('M', ["##...##", "###.###", "#######", "##.#.##", "##...##", "##...##", "##...##", "##...##", "##...##"]),
    ('R', ["######.", "##...##", "##...##", "##...##", "######.", "##.##..", "##..##.", "##...##", "##...##"]),
    ('C', [".#####.", "##...##", "##.....", "##.....", "##.....", "##.....", "##.....", "##...##", ".#####."]),
    ('D', ["######.", "##...##", "##...##", "##...##", "##...##", "##...##", "##...##", "##...##", "######."]),
    ('I', ["######", "..##..", "..##..", "..##..", "..##..", "..##..", "..##..", "..##..", "######"]),
    ('T', ["######", "######", "..##..", "..##..", "..##..", "..##..", "..##..", "..##..", "..##.."]),
];

fn letter(c: char) -> &'static [&'static str; GRID_H] {
    LETTERS
        .iter()
        .find(|(l, _)| *l == c)
        .map(|(_, r)| r)
        .expect("every logo letter is drawn")
}

/// A line's letter grid width in cells, gaps included.
fn line_cells(text: &str) -> usize {
    let widths: Vec<usize> = text
        .chars()
        .map(|c| {
            if c == ' ' {
                SPACE_CELLS
            } else {
                letter(c)[0].len()
            }
        })
        .collect();
    widths.iter().sum::<usize>() + (widths.len() - 1) * GAP_CELLS
}

fn letter_h(cell: usize) -> usize {
    GRID_H * cell
}

fn slant(cell: usize) -> usize {
    (letter_h(cell) - 1) / SLANT_EVERY
}

/// Pixels from the image's top edge to each line's top row.
fn line_tops() -> [usize; LINES.len()] {
    let mut top = 1;
    std::array::from_fn(|i| {
        let this = top;
        top += letter_h(LINES[i].1) + LINE_GAP;
        this
    })
}

/// Logo size in pixels.
pub fn size() -> (usize, usize) {
    let w = LINES
        .iter()
        .map(|(text, cell)| line_cells(text) * cell + slant(*cell))
        .max()
        .unwrap_or(0)
        + SHADOW
        + 2;
    let h = LINES.iter().map(|(_, cell)| letter_h(*cell)).sum::<usize>()
        + (LINES.len() - 1) * LINE_GAP
        + SHADOW
        + 2;
    (w, h)
}

/// Top to bottom: pale highlight, gold, orange, a dark "horizon" seam, then
/// hot pink fading to violet.
fn fill(y: usize, height: usize) -> [u8; 3] {
    let t = y as f32 / (height - 1) as f32;
    let stops: [(f32, [f32; 3]); 6] = [
        (0.0, [255.0, 250.0, 210.0]),
        (0.30, [255.0, 205.0, 60.0]),
        (0.48, [255.0, 130.0, 40.0]),
        (0.52, [110.0, 20.0, 80.0]),
        (0.58, [255.0, 70.0, 160.0]),
        (1.0, [150.0, 40.0, 200.0]),
    ];
    let (mut a, mut b) = (stops[0], stops[stops.len() - 1]);
    for pair in stops.windows(2) {
        if t >= pair[0].0 && t <= pair[1].0 {
            (a, b) = (pair[0], pair[1]);
            break;
        }
    }
    let k = if b.0 > a.0 {
        (t - a.0) / (b.0 - a.0)
    } else {
        0.0
    };
    // The seam is a hard edge, not a blend.
    let k = if a.0 >= 0.48 && b.0 <= 0.58 {
        k.round()
    } else {
        k
    };
    std::array::from_fn(|i| (a.1[i] + (b.1[i] - a.1[i]) * k) as u8)
}

const OUTLINE: [u8; 4] = [20, 6, 40, 255];
const SHADOW_RGBA: [u8; 4] = [60, 10, 90, 255];
const GLINT: [u8; 4] = [255, 255, 255, 255];

/// Each pixel of the logo: the letter fill colour if it is letter, before
/// outline and shadow. Every line is centred and has its own gradient.
fn mask() -> (usize, usize, Vec<Option<[u8; 3]>>) {
    let (w, h) = size();
    let mut m = vec![None; w * h];
    for ((text, cell), top) in LINES.iter().zip(line_tops()) {
        let (cell, lh) = (*cell, letter_h(*cell));
        let line_w = line_cells(text) * cell + slant(cell);
        let mut left = (w - SHADOW - line_w) / 2;
        for c in text.chars() {
            if c == ' ' {
                left += (SPACE_CELLS + GAP_CELLS) * cell;
                continue;
            }
            let rows = letter(c);
            let letter_w = rows[0].len() * cell;
            for py in 0..lh {
                let slant = (lh - 1 - py) / SLANT_EVERY;
                let row = rows[py / cell].as_bytes();
                for px in 0..letter_w {
                    if row[px / cell] == b'#' {
                        m[(top + py) * w + left + slant + px] = Some(fill(py, lh));
                    }
                }
            }
            left += letter_w + GAP_CELLS * cell;
        }
    }
    (w, h, m)
}

/// RGBA8 pixels of one logo frame. `glint` is the glint's x position along
/// the logo, if it shows in this frame.
pub fn pixels(glint: Option<f32>) -> Vec<u8> {
    let (w, h, m) = mask();
    let on = |x: isize, y: isize| {
        x >= 0
            && y >= 0
            && (x as usize) < w
            && (y as usize) < h
            && m[y as usize * w + x as usize].is_some()
    };
    let mut out = vec![0u8; w * h * 4];
    for y in 0..h {
        for x in 0..w {
            let (xi, yi) = (x as isize, y as isize);
            let px = if let Some([r, g, b]) = m[y * w + x] {
                // A diagonal glint band, 3px wide, leaning with the slant.
                let lean = x as f32 + (y as f32) / SLANT_EVERY as f32;
                if glint.is_some_and(|g| (lean - g).abs() < 1.5) {
                    GLINT
                } else {
                    [r, g, b, 255]
                }
            } else if (-1..=1).any(|dy| (-1..=1).any(|dx| on(xi + dx, yi + dy))) {
                OUTLINE
            } else if (0..=SHADOW as isize).any(|d| on(xi - d, yi - d) || on(xi - d + 1, yi - d)) {
                SHADOW_RGBA
            } else {
                [0, 0, 0, 0]
            };
            out[(y * w + x) * 4..][..4].copy_from_slice(&px);
        }
    }
    out
}

/// A horizontal strip of every animation frame: frame 0 has no glint, the
/// rest sweep it from left to right.
fn strip() -> Vec<u8> {
    let (w, h) = size();
    let frames: Vec<Vec<u8>> = (0..GLINT_FRAMES)
        .map(|f| (f > 0).then(|| (f - 1) as f32 / (GLINT_STEPS - 1) as f32 * (w + h) as f32))
        .map(|g| pixels(g.map(|g| g - h as f32 / 2.0)))
        .collect();
    let mut out = vec![0u8; w * GLINT_FRAMES * h * 4];
    for (f, frame) in frames.iter().enumerate() {
        for y in 0..h {
            let dst = (y * w * GLINT_FRAMES + f * w) * 4;
            out[dst..dst + w * 4].copy_from_slice(&frame[y * w * 4..(y + 1) * w * 4]);
        }
    }
    out
}

/// The logo's sprite and its animation, ready to spawn.
pub fn bundle(
    images: &mut Assets<Image>,
    layouts: &mut Assets<TextureAtlasLayout>,
) -> impl Bundle + use<> {
    let (w, h) = size();
    let mut image = Image::new(
        Extent3d {
            width: (w * GLINT_FRAMES) as u32,
            height: h as u32,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        strip(),
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::RENDER_WORLD,
    );
    image.sampler = ImageSampler::nearest();
    let layout = TextureAtlasLayout::from_grid(
        UVec2::new(w as u32, h as u32),
        GLINT_FRAMES as u32,
        1,
        None,
        None,
    );
    let frames: Vec<usize> = std::iter::repeat_n(0, REST_FRAMES)
        .chain(1..GLINT_FRAMES)
        .collect();
    (
        Sprite::from_atlas_image(
            images.add(image),
            TextureAtlas {
                layout: layouts.add(layout),
                index: 0,
            },
        ),
        SpriteAnimation::looping(frames, GLINT_FRAME_SECONDS),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_letter_row_is_the_letters_width() {
        for (c, rows) in LETTERS {
            assert!(rows.iter().all(|r| r.len() == rows[0].len()), "letter {c}");
        }
    }

    #[test]
    fn every_line_is_drawable() {
        for (text, _) in LINES {
            assert!(
                text.chars()
                    .all(|c| c == ' ' || LETTERS.iter().any(|(l, _)| *l == c))
            );
        }
    }

    #[test]
    fn the_logo_fits_the_canvas_with_room_to_spare() {
        let (w, h) = size();
        // The title stacks the subtitle and menu under it on a 320×240 canvas.
        assert!(w <= 240 && h <= 64, "{w}×{h}");
    }

    #[test]
    fn letters_are_outlined_and_the_border_is_clear() {
        let (w, h) = size();
        let px = pixels(None);
        let at = |x: usize, y: usize| &px[(y * w + x) * 4..][..4];
        // Nothing touches the image's top row except outline.
        assert!((0..w).all(|x| at(x, 0)[3] == 0 || at(x, 0) == OUTLINE));
        assert!(px.chunks(4).any(|p| p == OUTLINE));
        assert!(px.chunks(4).any(|p| p == SHADOW_RGBA));
        assert!(px.chunks(4).filter(|p| p[3] == 255).count() > w * h / 4);
    }

    #[test]
    fn the_glint_only_lights_letter_pixels() {
        let plain = pixels(None);
        let lit = pixels(Some(60.0));
        let changed: Vec<usize> = (0..plain.len() / 4)
            .filter(|i| plain[i * 4..][..4] != lit[i * 4..][..4])
            .collect();
        assert!(!changed.is_empty());
        assert!(changed.iter().all(|i| lit[i * 4..][..4] == GLINT));
        assert!(changed.iter().all(|i| plain[i * 4 + 3] == 255));
    }
}
