//! A generated 5×7 bitmap font, drawn as sprites so text stays pixel-perfect
//! on the low-resolution canvas.
//!
//! Covers ASCII 32–95 (space through `_`); lowercase is drawn as uppercase.

use bevy::asset::RenderAssetUsages;
use bevy::image::ImageSampler;
use bevy::prelude::*;
use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};

/// Width of one character cell, including 1px spacing.
pub const CELL_W: u32 = 6;
/// Height of one character cell, including 1px spacing.
pub const CELL_H: u32 = 8;
const GLYPH_W: usize = 5;
const GLYPH_H: usize = 7;
const COLUMNS: u32 = 16;
const ROWS: u32 = 4;
const FIRST: u8 = b' ';

#[rustfmt::skip]
const GLYPHS: &[(char, [&str; GLYPH_H])] = &[
    ('!', ["..#..", "..#..", "..#..", "..#..", "..#..", ".....", "..#.."]),
    ('"', [".#.#.", ".#.#.", ".....", ".....", ".....", ".....", "....."]),
    ('#', [".#.#.", "#####", ".#.#.", ".#.#.", "#####", ".#.#.", "....."]),
    ('%', ["##..#", "##.#.", "..#..", ".#...", "#..##", "...##", "....."]),
    ('&', [".##..", "#..#.", ".##..", "#..#.", "#...#", "#..#.", ".##.#"]),
    ('\'', ["..#..", "..#..", ".....", ".....", ".....", ".....", "....."]),
    ('(', ["...#.", "..#..", ".#...", ".#...", ".#...", "..#..", "...#."]),
    (')', [".#...", "..#..", "...#.", "...#.", "...#.", "..#..", ".#..."]),
    ('*', [".....", "#.#.#", ".###.", "#####", ".###.", "#.#.#", "....."]),
    ('+', [".....", "..#..", "..#..", "#####", "..#..", "..#..", "....."]),
    (',', [".....", ".....", ".....", ".....", "..#..", "..#..", ".#..."]),
    ('-', [".....", ".....", ".....", "#####", ".....", ".....", "....."]),
    ('.', [".....", ".....", ".....", ".....", ".....", ".##..", ".##.."]),
    ('/', ["....#", "...#.", "...#.", "..#..", ".#...", ".#...", "#...."]),
    ('0', [".###.", "#...#", "#..##", "#.#.#", "##..#", "#...#", ".###."]),
    ('1', ["..#..", ".##..", "..#..", "..#..", "..#..", "..#..", ".###."]),
    ('2', [".###.", "#...#", "....#", "...#.", "..#..", ".#...", "#####"]),
    ('3', ["#####", "...#.", "..#..", "...#.", "....#", "#...#", ".###."]),
    ('4', ["...#.", "..##.", ".#.#.", "#..#.", "#####", "...#.", "...#."]),
    ('5', ["#####", "#....", "####.", "....#", "....#", "#...#", ".###."]),
    ('6', ["..##.", ".#...", "#....", "####.", "#...#", "#...#", ".###."]),
    ('7', ["#####", "....#", "...#.", "..#..", ".#...", ".#...", ".#..."]),
    ('8', [".###.", "#...#", "#...#", ".###.", "#...#", "#...#", ".###."]),
    ('9', [".###.", "#...#", "#...#", ".####", "....#", "...#.", ".##.."]),
    (':', [".....", ".##..", ".##..", ".....", ".##..", ".##..", "....."]),
    (';', [".....", ".##..", ".##..", ".....", ".##..", "..#..", ".#..."]),
    ('<', ["...#.", "..#..", ".#...", "#....", ".#...", "..#..", "...#."]),
    ('=', [".....", ".....", "#####", ".....", "#####", ".....", "....."]),
    ('>', [".#...", "..#..", "...#.", "....#", "...#.", "..#..", ".#..."]),
    ('?', [".###.", "#...#", "....#", "...#.", "..#..", ".....", "..#.."]),
    ('@', [".###.", "#...#", "#.###", "#.#.#", "#.###", "#....", ".###."]),
    ('A', [".###.", "#...#", "#...#", "#####", "#...#", "#...#", "#...#"]),
    ('B', ["####.", "#...#", "#...#", "####.", "#...#", "#...#", "####."]),
    ('C', [".###.", "#...#", "#....", "#....", "#....", "#...#", ".###."]),
    ('D', ["###..", "#..#.", "#...#", "#...#", "#...#", "#..#.", "###.."]),
    ('E', ["#####", "#....", "#....", "####.", "#....", "#....", "#####"]),
    ('F', ["#####", "#....", "#....", "####.", "#....", "#....", "#...."]),
    ('G', [".###.", "#...#", "#....", "#.###", "#...#", "#...#", ".####"]),
    ('H', ["#...#", "#...#", "#...#", "#####", "#...#", "#...#", "#...#"]),
    ('I', [".###.", "..#..", "..#..", "..#..", "..#..", "..#..", ".###."]),
    ('J', ["..###", "...#.", "...#.", "...#.", "...#.", "#..#.", ".##.."]),
    ('K', ["#...#", "#..#.", "#.#..", "##...", "#.#..", "#..#.", "#...#"]),
    ('L', ["#....", "#....", "#....", "#....", "#....", "#....", "#####"]),
    ('M', ["#...#", "##.##", "#.#.#", "#.#.#", "#...#", "#...#", "#...#"]),
    ('N', ["#...#", "#...#", "##..#", "#.#.#", "#..##", "#...#", "#...#"]),
    ('O', [".###.", "#...#", "#...#", "#...#", "#...#", "#...#", ".###."]),
    ('P', ["####.", "#...#", "#...#", "####.", "#....", "#....", "#...."]),
    ('Q', [".###.", "#...#", "#...#", "#...#", "#.#.#", "#..#.", ".##.#"]),
    ('R', ["####.", "#...#", "#...#", "####.", "#.#..", "#..#.", "#...#"]),
    ('S', [".####", "#....", "#....", ".###.", "....#", "....#", "####."]),
    ('T', ["#####", "..#..", "..#..", "..#..", "..#..", "..#..", "..#.."]),
    ('U', ["#...#", "#...#", "#...#", "#...#", "#...#", "#...#", ".###."]),
    ('V', ["#...#", "#...#", "#...#", "#...#", "#...#", ".#.#.", "..#.."]),
    ('W', ["#...#", "#...#", "#...#", "#.#.#", "#.#.#", "#.#.#", ".#.#."]),
    ('X', ["#...#", "#...#", ".#.#.", "..#..", ".#.#.", "#...#", "#...#"]),
    ('Y', ["#...#", "#...#", ".#.#.", "..#..", "..#..", "..#..", "..#.."]),
    ('Z', ["#####", "....#", "...#.", "..#..", ".#...", "#....", "#####"]),
    ('[', [".###.", ".#...", ".#...", ".#...", ".#...", ".#...", ".###."]),
    (']', [".###.", "...#.", "...#.", "...#.", "...#.", "...#.", ".###."]),
    ('_', [".....", ".....", ".....", ".....", ".....", ".....", "#####"]),
];

/// Handles to the generated font atlas.
#[derive(Resource)]
pub struct Font {
    image: Handle<Image>,
    layout: Handle<TextureAtlasLayout>,
}

/// A line of pixel text. Its glyph sprites are rebuilt whenever it changes.
#[derive(Component, Clone)]
#[require(Transform, Visibility)]
pub struct PixelText {
    pub text: String,
    pub color: Color,
    pub align: Align,
    /// Colour of a one-pixel drop shadow (down and right), if any, so text
    /// stays readable over busy backgrounds.
    pub shadow: Option<Color>,
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
pub enum Align {
    Left,
    #[default]
    Center,
    Right,
}

impl PixelText {
    pub fn new(text: impl Into<String>, color: Color) -> Self {
        Self {
            text: text.into(),
            color,
            align: Align::Center,
            shadow: None,
        }
    }

    pub fn aligned(mut self, align: Align) -> Self {
        self.align = align;
        self
    }

    /// Adds a one-pixel drop shadow in `color`.
    pub fn shadowed(mut self, color: Color) -> Self {
        self.shadow = Some(color);
        self
    }
}

/// Bundle for a line of text at a whole-pixel position, optionally scaled up
/// by a whole number for headings.
pub fn text_at(text: PixelText, x: f32, y: f32, scale: u32) -> impl Bundle {
    (
        text,
        Transform::from_xyz(x.round(), y.round(), 10.0).with_scale(Vec3::splat(scale as f32)),
    )
}

/// The 5×7 pixel rows of `c` (`#` set, `.` clear), uppercased; `None` for a
/// space or a character the font doesn't draw.
pub fn glyph_rows(c: char) -> Option<&'static [&'static str; 7]> {
    let c = c.to_ascii_uppercase();
    GLYPHS.iter().find(|(g, _)| *g == c).map(|(_, rows)| rows)
}

fn glyph_index(c: char) -> usize {
    let c = c.to_ascii_uppercase();
    match c as u32 {
        code @ 32..=95 => (code as u8 - FIRST) as usize,
        _ => (b'?' - FIRST) as usize,
    }
}

fn build_atlas_pixels() -> Vec<u8> {
    let width = (COLUMNS * CELL_W) as usize;
    let height = (ROWS * CELL_H) as usize;
    let mut pixels = vec![0u8; width * height * 4];
    for (c, rows) in GLYPHS {
        let index = glyph_index(*c);
        let cell_x = (index % COLUMNS as usize) * CELL_W as usize;
        let cell_y = (index / COLUMNS as usize) * CELL_H as usize;
        for (y, row) in rows.iter().enumerate() {
            for (x, ch) in row.chars().take(GLYPH_W).enumerate() {
                if ch == '#' {
                    let i = ((cell_y + y) * width + cell_x + x) * 4;
                    pixels[i..i + 4].copy_from_slice(&[255, 255, 255, 255]);
                }
            }
        }
    }
    pixels
}

fn setup_font(
    mut commands: Commands,
    mut images: ResMut<Assets<Image>>,
    mut layouts: ResMut<Assets<TextureAtlasLayout>>,
) {
    let mut image = Image::new(
        Extent3d {
            width: COLUMNS * CELL_W,
            height: ROWS * CELL_H,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        build_atlas_pixels(),
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::RENDER_WORLD,
    );
    image.sampler = ImageSampler::nearest();
    let layout =
        TextureAtlasLayout::from_grid(UVec2::new(CELL_W, CELL_H), COLUMNS, ROWS, None, None);
    commands.insert_resource(Font {
        image: images.add(image),
        layout: layouts.add(layout),
    });
}

/// The glyph sprites a [`PixelText`] was last drawn with, so a change of
/// characters alone (a score ticking up) re-points them at new glyphs
/// instead of despawning and spawning them.
#[derive(Component)]
struct DrawnText {
    /// Which characters are spaces (they get no sprite), and how many.
    spaces: Vec<bool>,
    color: Color,
    shadow: Option<Color>,
    align: Align,
    /// Per drawn character: its shadow sprite (if any), then its glyph.
    glyphs: Vec<Entity>,
}

impl DrawnText {
    fn fits(&self, text: &PixelText) -> bool {
        self.color == text.color
            && self.shadow == text.shadow
            && self.align == text.align
            && self
                .spaces
                .iter()
                .copied()
                .eq(text.text.chars().map(|c| c == ' '))
    }
}

fn rebuild_text(
    mut commands: Commands,
    font: Res<Font>,
    texts: Query<(Entity, &PixelText, Option<&DrawnText>), Changed<PixelText>>,
    mut sprites: Query<&mut Sprite>,
) {
    for (entity, text, drawn) in &texts {
        if let Some(drawn) = drawn.filter(|d| d.fits(text)) {
            let per_char = if text.shadow.is_some() { 2 } else { 1 };
            let chars = text.text.chars().filter(|&c| c != ' ');
            for (c, glyphs) in chars.zip(drawn.glyphs.chunks(per_char)) {
                for &glyph in glyphs {
                    if let Ok(mut sprite) = sprites.get_mut(glyph)
                        && let Some(atlas) = sprite.texture_atlas.as_mut()
                    {
                        atlas.index = glyph_index(c);
                    }
                }
            }
            continue;
        }
        let count = text.text.chars().count() as f32;
        let width = count * CELL_W as f32;
        let start = match text.align {
            Align::Left => 0.0,
            Align::Center => (-width / 2.0).floor(),
            Align::Right => -width,
        };
        let (image, layout, text) = (font.image.clone(), font.layout.clone(), text.clone());
        // One silenced command, so a text despawned in the same frame (an
        // overlay paged faster than one page per frame, #148) is skipped
        // whole instead of failing, or leaving orphan glyphs behind.
        commands
            .entity(entity)
            .queue_silenced(move |mut e: EntityWorldMut| {
                let mut glyphs = Vec::new();
                e.despawn_related::<Children>();
                e.with_children(|parent| {
                    for (i, c) in text.text.chars().enumerate() {
                        if c == ' ' {
                            continue;
                        }
                        let glyph = |color: Color| {
                            let mut sprite = Sprite::from_atlas_image(
                                image.clone(),
                                TextureAtlas {
                                    layout: layout.clone(),
                                    index: glyph_index(c),
                                },
                            );
                            sprite.color = color;
                            sprite
                        };
                        let x = start + i as f32 * CELL_W as f32 + CELL_W as f32 / 2.0;
                        if let Some(shadow) = text.shadow {
                            glyphs.push(
                                parent
                                    .spawn((
                                        glyph(shadow),
                                        Transform::from_xyz(x + 1.0, -1.0, -0.01),
                                    ))
                                    .id(),
                            );
                        }
                        glyphs.push(
                            parent
                                .spawn((glyph(text.color), Transform::from_xyz(x, 0.0, 0.0)))
                                .id(),
                        );
                    }
                });
                e.insert(DrawnText {
                    spaces: text.text.chars().map(|c| c == ' ').collect(),
                    color: text.color,
                    shadow: text.shadow,
                    align: text.align,
                    glyphs,
                });
            });
    }
}

/// Makes an entity blink on and off.
#[derive(Component)]
pub struct Blink(pub Timer);

impl Blink {
    pub fn every(seconds: f32) -> Self {
        Self(Timer::from_seconds(seconds, TimerMode::Repeating))
    }
}

fn blink(time: Res<Time<Real>>, mut blinkers: Query<(&mut Blink, &mut Visibility)>) {
    for (mut blink, mut visibility) in &mut blinkers {
        if blink.0.tick(time.delta()).just_finished() {
            visibility.toggle_visible_hidden();
        }
    }
}

pub struct FontPlugin;

impl Plugin for FontPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(PreStartup, setup_font)
            // In Update, not PostUpdate: the glyph sprites it despawns and
            // spawns must be settled before the sprite renderer adds meshes to
            // new sprites in PostUpdate, or a glyph replaced on two frames in a
            // row (a fast-changing score) gets a mesh after it was despawned.
            .add_systems(Update, (blink, rebuild_text));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_glyph_row_is_five_wide_and_fits_the_atlas() {
        for (c, rows) in GLYPHS {
            assert!(rows.iter().all(|r| r.len() == GLYPH_W), "glyph {c:?}");
            assert!(glyph_index(*c) < (COLUMNS * ROWS) as usize);
        }
    }

    #[test]
    fn lowercase_and_unknown_characters_map_sensibly() {
        assert_eq!(glyph_index('a'), glyph_index('A'));
        assert_eq!(glyph_index('é'), glyph_index('?'));
    }

    fn app() -> App {
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, AssetPlugin::default()))
            .init_asset::<Image>()
            .init_asset::<TextureAtlasLayout>()
            .add_plugins(FontPlugin);
        app
    }

    fn glyphs(app: &mut App, text: Entity) -> Vec<(Entity, usize)> {
        let children: Vec<Entity> = app.world().get::<Children>(text).unwrap().to_vec();
        children
            .into_iter()
            .map(|c| {
                let sprite = app.world().get::<Sprite>(c).unwrap();
                (c, sprite.texture_atlas.as_ref().unwrap().index)
            })
            .collect()
    }

    /// A text despawned in the same frame it is first drawn (paging the F2
    /// sprite sheet faster than one page per frame) must not panic (#148).
    #[test]
    fn a_text_despawned_before_it_is_drawn_is_skipped() {
        #[derive(Component)]
        struct Doomed;
        let mut app = app();
        app.add_systems(
            Update,
            (|mut commands: Commands, doomed: Query<Entity, With<Doomed>>| {
                for e in &doomed {
                    commands.entity(e).despawn();
                }
            })
            .before_ignore_deferred(rebuild_text),
        );
        let text = app
            .world_mut()
            .spawn((Doomed, PixelText::new("GONE", Color::WHITE)))
            .id();
        app.update();
        assert!(app.world().get_entity(text).is_err());
        let mut sprites = app.world_mut().query::<&Sprite>();
        assert_eq!(sprites.iter(app.world()).count(), 0, "no orphan glyphs");
    }

    #[test]
    fn changing_only_characters_reuses_the_glyph_sprites() {
        let mut app = app();
        let text = app
            .world_mut()
            .spawn(PixelText::new("0120", Color::WHITE).shadowed(Color::BLACK))
            .id();
        app.update();
        let before = glyphs(&mut app, text);
        assert_eq!(before.len(), 8);

        app.world_mut().get_mut::<PixelText>(text).unwrap().text = "0450".into();
        app.update();
        let after = glyphs(&mut app, text);
        let ids = |g: &[(Entity, usize)]| g.iter().map(|(e, _)| *e).collect::<Vec<_>>();
        assert_eq!(ids(&before), ids(&after));
        assert_eq!(after[2].1, glyph_index('4'));
        assert_eq!(after[3].1, glyph_index('4'));
        assert_eq!(after[5].1, glyph_index('5'));

        // A different length is laid out afresh.
        app.world_mut().get_mut::<PixelText>(text).unwrap().text = "12345".into();
        app.update();
        let longer = glyphs(&mut app, text);
        assert_eq!(longer.len(), 10);
        assert_eq!(longer[9].1, glyph_index('5'));
    }
}
