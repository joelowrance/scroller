//! Cabinet marquees: each Cabinet presents as its own arcade machine, so
//! wherever the game shows a marquee name big (the Cabinet Transitions, the
//! title, the Attract Mode demo) it is drawn as a lit marquee rather than
//! plain text.
//!
//! A marquee is pixel art generated in code at the canvas's own resolution:
//! a dark outline, a rail of bulbs in the Cabinet's accent colour, and a
//! backlit panel with the name in the 5×7 font, filled from warm white down
//! to the accent, outlined and drop-shadowed. The bulbs chase clockwise, a
//! third of them lit at a time. When a marquee first shows it flickers on
//! like a cabinet being switched on ([`frame_at`]).
//!
//! The image is a strip of [`FRAMES`] frames: frame 0 is switched off, the
//! rest are lit, one per chase phase. [`MarqueeLights`] picks the frame.

use bevy::asset::RenderAssetUsages;
use bevy::image::ImageSampler;
use bevy::prelude::*;
use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};

use crate::font::{CELL_W, glyph_rows};

const GLYPH_W: usize = 5;
const GLYPH_H: usize = 7;
/// Bulbs lit at once: one in every `CHASE`.
const CHASE: usize = 3;
/// Frame 0 switched off, then one lit frame per chase phase.
pub const FRAMES: usize = 1 + CHASE;
/// Seconds per chase step.
const CHASE_SECONDS: f32 = 0.12;
/// The power-on flicker, one entry per [`FLICKER_SECONDS`]: lit or not.
const POWER_ON: [bool; 10] = [
    false, true, false, false, true, false, true, true, false, true,
];
const FLICKER_SECONDS: f32 = 0.05;

/// Pixels between the title's row of small marquees.
pub const TITLE_ROW_GAP: usize = 3;

/// How big a marquee is drawn.
#[derive(Clone, Copy, Debug)]
pub struct Style {
    /// Pixels per font pixel.
    pub text_scale: usize,
    /// Bulb size in pixels (square).
    pub bulb: usize,
    /// Roughly how far apart the bulbs are, in pixels.
    pub spacing: usize,
    /// Panel space around the name.
    pub pad_x: usize,
    pub pad_y: usize,
}

/// The marquee in the Cabinet Transitions and the Attract Mode demo.
pub const BIG: Style = Style {
    text_scale: 2,
    bulb: 2,
    spacing: 6,
    pad_x: 7,
    pad_y: 5,
};

/// The row of small marquees on the title.
pub const SMALL: Style = Style {
    text_scale: 1,
    bulb: 1,
    spacing: 4,
    pad_x: 2,
    pad_y: 3,
};

impl Style {
    /// The bulb rail: the bulbs with a pixel of rail either side.
    fn rail(self) -> usize {
        self.bulb + 2
    }

    /// Outline, rail and the dark line inside it.
    fn border(self) -> usize {
        self.rail() + 2
    }
}

/// How far a word gap advances in a marquee name, in font pixels: half a
/// cell, so four names fit in a row on the title (BREACH LINE is the
/// widest, #272).
const SPACE_W: usize = 3;

/// How far character `c` advances the name, in font pixels.
fn advance(c: char) -> usize {
    if c == ' ' { SPACE_W } else { CELL_W as usize }
}

/// The name's width and height in pixels.
fn text_size(text: &str, scale: usize) -> (usize, usize) {
    let w = text.chars().map(advance).sum::<usize>().saturating_sub(1) * scale;
    (w, GLYPH_H * scale)
}

fn even(n: usize) -> usize {
    n + n % 2
}

/// A marquee's size in pixels. Both are even, so a marquee centred on a
/// whole pixel stays pixel-sharp.
pub fn size(text: &str, style: Style) -> (usize, usize) {
    let (tw, th) = text_size(text, style.text_scale);
    let border = style.border();
    (
        even(2 * (border + style.pad_x) + tw),
        even(2 * (border + style.pad_y) + th),
    )
}

/// `n` evenly spread positions from `from` to `to`, about `spacing` apart.
fn spread(from: usize, to: usize, spacing: usize) -> Vec<usize> {
    let span = to.saturating_sub(from);
    let gaps = (span / spacing.max(1)).max(1);
    (0..=gaps)
        .map(|k| from + (k * span + gaps / 2) / gaps)
        .collect()
}

/// The top-left pixel of every bulb, clockwise from the top-left corner.
fn bulbs(w: usize, h: usize, style: Style) -> Vec<(usize, usize)> {
    let b = style.bulb;
    let off = 2;
    let (right, bottom) = (w - off - b, h - off - b);
    let xs = spread(off, right, style.spacing);
    let ys = spread(off, bottom, style.spacing);
    let inner = &ys[1..ys.len() - 1];
    let mut out: Vec<(usize, usize)> = xs.iter().map(|&x| (x, off)).collect();
    out.extend(inner.iter().map(|&y| (right, y)));
    out.extend(xs.iter().rev().map(|&x| (x, bottom)));
    out.extend(inner.iter().rev().map(|&y| (off, y)));
    out
}

type Rgb = [f32; 3];

fn rgb(color: Color) -> Rgb {
    let c = color.to_srgba();
    [c.red, c.green, c.blue]
}

fn mix(a: Rgb, b: Rgb, t: f32) -> Rgb {
    std::array::from_fn(|i| a[i] + (b[i] - a[i]) * t)
}

fn scale(a: Rgb, k: f32) -> Rgb {
    a.map(|c| c * k)
}

const INK: Rgb = [0.04, 0.03, 0.06];
const WARM_WHITE: Rgb = [1.0, 0.97, 0.88];
const BULB_LIT: Rgb = [1.0, 0.86, 0.50];
const BULB_HOT: Rgb = [1.0, 1.0, 0.92];

/// One frame of a marquee, as RGBA rows top to bottom. `phase` is `None`
/// for switched off, or which third of the bulbs is lit. With no `text` the
/// panel is left empty, as a frame for something drawn over it.
pub fn pixels(
    w: usize,
    h: usize,
    text: Option<&str>,
    style: Style,
    accent: Color,
    phase: Option<usize>,
) -> Vec<u8> {
    let accent = rgb(accent);
    let lit = phase.is_some();
    let mut px: Vec<Option<Rgb>> = vec![None; w * h];
    let border = style.border();
    let rail = mix(INK, accent, 0.4);
    let rail_light = mix(rail, WARM_WHITE, 0.25);
    let rail_dark = mix(INK, accent, 0.2);

    for y in 0..h {
        for x in 0..w {
            // Distance in from the nearest edge.
            let ring = x.min(y).min(w - 1 - x).min(h - 1 - y);
            px[y * w + x] = Some(if ring == 0 || ring == border - 1 {
                INK
            } else if ring < border - 1 {
                // A bevel: lit from the top left.
                if ring == 1 && (x == 1 || y == 1) {
                    rail_light
                } else if ring == 1 {
                    rail_dark
                } else {
                    rail
                }
            } else {
                // The backlit panel, brightest along the middle.
                let mid = (h as f32 - 1.0) / 2.0;
                let half = mid - border as f32 + 1.0;
                let v = 1.0 - ((y as f32 - mid).abs() / half).min(1.0);
                if lit {
                    scale(accent, 0.10 + 0.22 * v)
                } else {
                    scale(accent, 0.06)
                }
            });
        }
    }

    for (i, (bx, by)) in bulbs(w, h, style).into_iter().enumerate() {
        let on = phase.is_some_and(|p| i % CHASE == p);
        for dy in 0..style.bulb {
            for dx in 0..style.bulb {
                let color = match (on, lit) {
                    (true, _) if dx == 0 && dy == 0 => BULB_HOT,
                    (true, _) => BULB_LIT,
                    (false, true) => mix(rail, BULB_LIT, 0.3),
                    (false, false) => rail_dark,
                };
                px[(by + dy) * w + bx + dx] = Some(color);
            }
        }
    }

    if let Some(text) = text {
        let s = style.text_scale;
        let (tw, th) = text_size(text, s);
        let (tx, ty) = ((w - tw) / 2, (h - th) / 2);
        let mut mask = vec![false; w * h];
        let mut left = 0;
        for c in text.chars() {
            let at = left;
            left += advance(c);
            let Some(rows) = glyph_rows(c) else { continue };
            for (gy, row) in rows.iter().enumerate() {
                for (gx, ch) in row.chars().take(GLYPH_W).enumerate() {
                    if ch != '#' {
                        continue;
                    }
                    for dy in 0..s {
                        for dx in 0..s {
                            let x = tx + (at + gx) * s + dx;
                            let y = ty + gy * s + dy;
                            mask[y * w + x] = true;
                        }
                    }
                }
            }
        }
        let set = |x: isize, y: isize| {
            x >= 0
                && y >= 0
                && (x as usize) < w
                && (y as usize) < h
                && mask[y as usize * w + x as usize]
        };
        let shadow = scale(accent, 0.03);
        let outline = mix(INK, accent, 0.12);
        for y in 0..h {
            for x in 0..w {
                let (xi, yi) = (x as isize, y as isize);
                let i = y * w + x;
                if mask[i] {
                    let t = (y - ty) as f32 / (th - 1).max(1) as f32;
                    px[i] = Some(if lit {
                        mix(WARM_WHITE, accent, t * t)
                    } else {
                        scale(accent, 0.28)
                    });
                } else if set(xi - 1, yi) || set(xi + 1, yi) || set(xi, yi - 1) || set(xi, yi + 1) {
                    px[i] = Some(outline);
                } else if set(xi - 1, yi - 1) {
                    px[i] = Some(shadow);
                }
            }
        }
    }

    px.into_iter()
        .flat_map(|p| match p {
            Some(c) => {
                let [r, g, b] = c.map(|v| (v.clamp(0.0, 1.0) * 255.0).round() as u8);
                [r, g, b, 255]
            }
            None => [0, 0, 0, 0],
        })
        .collect()
}

/// Which frame a marquee shows `age` seconds after it was first lit: the
/// power-on flicker, then the chase.
pub fn frame_at(age: f32) -> usize {
    let power_on = POWER_ON.len() as f32 * FLICKER_SECONDS;
    if age < power_on {
        let step = (age.max(0.0) / FLICKER_SECONDS) as usize;
        usize::from(POWER_ON[step.min(POWER_ON.len() - 1)])
    } else {
        1 + ((age - power_on) / CHASE_SECONDS) as usize % CHASE
    }
}

/// Runs a marquee's lights: flickers on each time it becomes visible, then
/// chases.
#[derive(Component, Default)]
pub struct MarqueeLights {
    age: f32,
    /// Where `age` starts each time the marquee shows.
    start: f32,
    /// Never switched on: a Cabinet the Run didn't reach.
    dark: bool,
}

impl MarqueeLights {
    /// Lights that are already on when the marquee shows: no power-on
    /// flicker, straight into the chase. For a machine that has been
    /// running all along, such as the Cabinet just cleared.
    pub fn already_on() -> Self {
        let start = POWER_ON.len() as f32 * FLICKER_SECONDS;
        Self {
            age: start,
            start,
            dark: false,
        }
    }

    /// Lights that stay off, frame 0 for good.
    pub fn dark() -> Self {
        Self {
            dark: true,
            ..default()
        }
    }
}

fn strip(w: usize, h: usize, text: Option<&str>, style: Style, accent: Color) -> Vec<u8> {
    let frames: Vec<Vec<u8>> = (0..FRAMES)
        .map(|f| pixels(w, h, text, style, accent, f.checked_sub(1)))
        .collect();
    let mut out = vec![0u8; w * FRAMES * h * 4];
    for (f, frame) in frames.iter().enumerate() {
        for y in 0..h {
            let dst = (y * w * FRAMES + f * w) * 4;
            out[dst..dst + w * 4].copy_from_slice(&frame[y * w * 4..(y + 1) * w * 4]);
        }
    }
    out
}

fn build(
    w: usize,
    h: usize,
    text: Option<&str>,
    style: Style,
    accent: Color,
    images: &mut Assets<Image>,
    layouts: &mut Assets<TextureAtlasLayout>,
) -> impl Bundle + use<> {
    let mut image = Image::new(
        Extent3d {
            width: (w * FRAMES) as u32,
            height: h as u32,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        strip(w, h, text, style, accent),
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::RENDER_WORLD,
    );
    image.sampler = ImageSampler::nearest();
    let layout =
        TextureAtlasLayout::from_grid(UVec2::new(w as u32, h as u32), FRAMES as u32, 1, None, None);
    (
        Sprite::from_atlas_image(
            images.add(image),
            TextureAtlas {
                layout: layouts.add(layout),
                index: 0,
            },
        ),
        MarqueeLights::default(),
    )
}

/// A marquee with `name` on it, in `accent`, ready to spawn. Swap in
/// [`MarqueeLights::dark`] to leave it switched off.
pub fn bundle(
    name: &str,
    accent: Color,
    style: Style,
    images: &mut Assets<Image>,
    layouts: &mut Assets<TextureAtlasLayout>,
) -> impl Bundle + use<> {
    let (w, h) = size(name, style);
    build(w, h, Some(name), style, accent, images, layouts)
}

/// An empty lit marquee `w`×`h` (rounded up to even), to frame something
/// drawn over it.
pub fn frame_bundle(
    w: usize,
    h: usize,
    accent: Color,
    style: Style,
    images: &mut Assets<Image>,
    layouts: &mut Assets<TextureAtlasLayout>,
) -> impl Bundle + use<> {
    build(even(w), even(h), None, style, accent, images, layouts)
}

fn light(
    time: Res<Time<Real>>,
    mut marquees: Query<(&mut MarqueeLights, &mut Sprite, &InheritedVisibility)>,
) {
    for (mut lights, mut sprite, visible) in &mut marquees {
        if visible.get() {
            lights.age += time.delta_secs();
        } else {
            lights.age = lights.start;
        }
        let frame = if lights.dark { 0 } else { frame_at(lights.age) };
        if let Some(atlas) = sprite.texture_atlas.as_mut()
            && atlas.index != frame
        {
            atlas.index = frame;
        }
    }
}

pub(super) fn plugin(app: &mut App) {
    app.add_systems(Update, light);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cabinets::CABINETS;
    use crate::display::WIDTH;

    #[test]
    fn every_marquee_name_is_drawable_and_fits_the_canvas() {
        for info in &CABINETS {
            for c in info.marquee.chars().filter(|c| *c != ' ') {
                assert!(glyph_rows(c).is_some(), "{c}");
            }
            let (w, h) = size(info.marquee, BIG);
            assert!(w <= WIDTH as usize - 16, "{}: {w}", info.marquee);
            assert!(w % 2 == 0 && h % 2 == 0);
        }
    }

    #[test]
    fn the_small_marquees_fit_in_a_row_on_the_title() {
        let total: usize = CABINETS.iter().map(|c| size(c.marquee, SMALL).0).sum();
        assert!(total + 3 * TITLE_ROW_GAP <= WIDTH as usize - 8, "{total}");
    }

    #[test]
    fn bulbs_sit_on_the_rail_without_overlapping() {
        for style in [BIG, SMALL] {
            let (w, h) = size("BREACH LINE", style);
            let all = bulbs(w, h, style);
            let border = style.border();
            for (i, &(x, y)) in all.iter().enumerate() {
                assert!(x + style.bulb < w && y + style.bulb < h);
                let ring = x.min(y).min(w - x - style.bulb).min(h - y - style.bulb);
                assert!(
                    ring >= 1 && ring + style.bulb < border,
                    "bulb {i} at {x},{y}"
                );
                for &(ox, oy) in &all[i + 1..] {
                    assert!(
                        x.abs_diff(ox) > style.bulb || y.abs_diff(oy) > style.bulb,
                        "bulbs at {x},{y} and {ox},{oy} touch"
                    );
                }
            }
            assert!(all.len() >= 12);
        }
    }

    #[test]
    fn each_chase_phase_lights_a_third_of_the_bulbs_and_off_lights_none() {
        let style = BIG;
        let (w, h) = size("HIGHWIRE", style);
        let hot = [255u8, 255, 235, 255];
        let count = |px: &[u8]| px.chunks(4).filter(|p| *p == hot).count();
        let bulbs = bulbs(w, h, style).len();
        let mut lit = 0;
        for phase in 0..CHASE {
            let n = count(&pixels(
                w,
                h,
                Some("HIGHWIRE"),
                style,
                CABINETS[3].accent,
                Some(phase),
            ));
            assert!(
                n.abs_diff(bulbs / CHASE) <= 1,
                "phase {phase}: {n} of {bulbs}"
            );
            lit += n;
        }
        assert_eq!(lit, bulbs, "every bulb lights in exactly one phase");
        assert_eq!(
            count(&pixels(
                w,
                h,
                Some("HIGHWIRE"),
                style,
                CABINETS[3].accent,
                None
            )),
            0
        );
    }

    #[test]
    fn the_name_is_lit_and_outlined_on_the_panel() {
        let style = BIG;
        let (w, h) = size("HIGHWIRE", style);
        let px = pixels(w, h, Some("HIGHWIRE"), style, CABINETS[3].accent, Some(0));
        let at = |x: usize, y: usize| &px[(y * w + x) * 4..][..4];
        // Every pixel is opaque: the marquee covers whatever is behind it.
        assert!(px.chunks(4).all(|p| p[3] == 255));
        // The top of the "H" (first letter, first row) is near-white.
        let (tw, th) = text_size("HIGHWIRE", 2);
        let (tx, ty) = ((w - tw) / 2, (h - th) / 2);
        assert!(at(tx, ty)[..3].iter().all(|c| *c > 220), "{:?}", at(tx, ty));
        // Just above it is the dark outline.
        assert!(
            at(tx, ty - 1)[..3].iter().all(|c| *c < 60),
            "{:?}",
            at(tx, ty - 1)
        );
        // An empty frame has no letters.
        let empty = pixels(w, h, None, style, CABINETS[1].accent, Some(0));
        assert!(empty[((ty * w + tx) * 4)..][..3].iter().all(|c| *c < 120));
    }

    #[test]
    fn lights_already_on_skip_the_flicker() {
        let lights = MarqueeLights::already_on();
        for i in 0..20 {
            assert_ne!(frame_at(lights.start + i as f32 * 0.03), 0);
        }
        assert_eq!(frame_at(MarqueeLights::default().start), 0);
    }

    #[test]
    fn a_marquee_flickers_on_then_chases_through_every_phase() {
        assert_eq!(frame_at(0.0), 0, "starts switched off");
        let flicker: Vec<usize> = (0..10).map(|i| frame_at(i as f32 * 0.05 + 0.01)).collect();
        assert!(flicker.contains(&0) && flicker.contains(&1));
        let mut seen = [false; FRAMES];
        for i in 0..40 {
            let f = frame_at(0.5 + i as f32 * 0.05);
            assert!((1..FRAMES).contains(&f), "lit after power-on");
            seen[f] = true;
        }
        assert!(seen[1..].iter().all(|s| *s));
    }
}
