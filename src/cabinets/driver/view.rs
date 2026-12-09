//! Drawing the road with slice F1's art (docs/cabinets/2-driver.md, "Art").
//!
//! - **The ground** behind everything is one screen-sized sprite of the
//!   Salt (Stage 1) or the night verge (Stage 2), scrolled with the road.
//! - **The road** is thin strips across the screen, each set every frame
//!   from the road's shape at its distance: asphalt, sand, the median, the
//!   rails (bridge edges on a bridge) and the drop under a bridge. Rows
//!   that match are merged into one taller sprite, so a straight stretch
//!   costs a few sprites and only curves and tapers use many.
//! - **Tiles line up with the world.** Each strip shows its tile through a
//!   source rectangle at its own distance and x, on an image whose sampler
//!   repeats, so the road's texture scrolls with it and never swims.
//! - **Lane dashes** are a pool of `c2_lane_dash` tiles placed every 24 px of
//!   road on each line between two lanes.
//! - **Edge lines** (#223): a solid Foam line just inside each edge of the
//!   asphalt and along the median, so the road's edge reads at speed.
//! - Cones, the fork's point and sign, the roadworks' chevron board, the
//!   Relays and the finish gantry are things on the road ([`RoadPos`]).
//!
//! **Depth** (#223). The light comes from the horizon ahead, so shadows
//! fall down the screen.
//! - The drop under a bridge is far below, so it scrolls at
//!   [`DROP_DEPTH`] of the road's speed.
//! - Gantries, their lamps and the fork's sign stand above the road
//!   ([`Overhead`]): they scroll a little faster than it, still passing
//!   over the Kestrel's line at their own distance, and cast a dithered
//!   shadow on the road below.
//! - The roadside ([`draw_roadside`]): street lamps with pools of light on
//!   the Spire Road at night, marker posts along the Salt's open edges, and
//!   salt dust blowing over the Salt faster than the road.
//!
//! All of it is looks only: no hitbox, distance or timing depends on it.

use bevy::image::{ImageAddressMode, ImageSampler, ImageSamplerDescriptor};
use bevy::prelude::*;

use super::kestrel::Kestrel;
use super::road::{Edge, Profile, Road};
use super::{CABINET, RoadCamera, RoadPos};
use crate::flow::Screen;
use crate::kit::StageRestarted;
use crate::sprites::palette::{BRIGHT, FILL, PALETTES};
use crate::sprites::{SpriteAnimation, Sprites, pixel_image, sprite_pixels};
use crate::tuning::Tuning;

/// Height of one strip of road on screen.
const STRIP: f32 = 4.0;
/// The play area's bottom and top (under the HUD).
pub const BOTTOM: f32 = -120.0;
pub const TOP: f32 = 108.0;
const STRIPS: usize = ((TOP - BOTTOM) / STRIP) as usize;
/// A rail tile's width; it straddles the rail's line.
const RAIL_WIDTH: f32 = 4.0;
/// `c2_lane_dash`: a 12 px dash and a 12 px gap.
const DASH_TILE: f32 = 24.0;
const DASHES: usize = 96;
/// A cone's knock-over tumble: frames 1–3.
const CONE_TUMBLE_SECONDS: f32 = 0.08;
/// How long a Relay's lamp stays dark or lit while it blinks.
const LAMP_BLINK_SECONDS: f32 = 0.25;
/// How far inside the asphalt's edge its edge line runs: clear of a rail
/// (which straddles the edge by 2 px), or just inside sand and the Salt.
const EDGE_INSET_RAIL: f32 = 3.0;
const EDGE_INSET_OPEN: f32 = 1.0;
/// The drop under a bridge scrolls at this share of the road's speed.
pub const DROP_DEPTH: f32 = 0.5;
/// Overhead things scroll at this multiple of the road's speed, about the
/// Kestrel's line.
pub const OVERHEAD_SCALE: f32 = 1.15;
/// Where an overhead thing's shadow falls, from its spot on the road.
const SHADOW_OFFSET: Vec2 = Vec2::new(2.0, -7.0);
const SHADOW_Z: f32 = 0.45;
/// Spire Road lamps: one every this many px of road, on alternate sides.
const LAMP_PITCH: f32 = 96.0;
/// From the asphalt's edge out over the road to a lamp's lens.
const LAMP_REACH: f32 = 8.0;
/// A lamp post's cap on the rail, square.
const LAMP_CAP: f32 = 3.0;
const LAMPS: usize = 8;
/// `c2_lamp_pool`'s size; its brightest spot is 4 px above its middle.
const POOL_SIZE: Vec2 = Vec2::new(36.0, 32.0);
/// The pool sits this far further over the road than the lens, so little
/// of it spills past the rail.
const POOL_SHIFT: f32 = 5.0;
/// Marker posts along the Salt's open edges: one every this many px.
const POST_PITCH: f32 = 48.0;
/// From the asphalt's edge out to a marker post.
const POST_OUT: f32 = 5.0;
const POSTS: usize = 20;
/// Salt dust blowing over the Salt: how many specks, how much faster than
/// the road they pass (they are nearer the camera), and the wind across.
const DUST: usize = 14;
const DUST_SCALE: f32 = 1.35;
const DUST_WIND: f32 = -18.0;

/// The pieces of one strip.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Piece {
    DropLeft,
    DropRight,
    SandLeft,
    SandRight,
    Asphalt,
    Median,
    RailLeft,
    RailRight,
    /// The rails along the median's sides.
    MedianRailLeft,
    MedianRailRight,
    /// The edge lines: inside each edge of the asphalt, and along the
    /// median on each carriageway's side of it.
    EdgeLeft,
    EdgeRight,
    MedianEdgeLeft,
    MedianEdgeRight,
}

const PIECES: [Piece; 14] = [
    Piece::DropLeft,
    Piece::DropRight,
    Piece::SandLeft,
    Piece::SandRight,
    Piece::Asphalt,
    Piece::Median,
    Piece::RailLeft,
    Piece::RailRight,
    Piece::MedianRailLeft,
    Piece::MedianRailRight,
    Piece::EdgeLeft,
    Piece::EdgeRight,
    Piece::MedianEdgeLeft,
    Piece::MedianEdgeRight,
];

#[derive(Component, Clone, Copy, Debug)]
pub(crate) struct Strip {
    row: usize,
    piece: Piece,
}

#[derive(Component, Clone, Copy, Debug)]
pub(crate) struct Dash;

/// The ground behind the road.
#[derive(Component, Clone, Copy, Debug)]
pub(crate) struct Ground;

/// A roadworks cone; a knocked one is gone until the next lost life.
#[derive(Component, Clone, Copy, Debug, Default)]
pub struct Cone {
    pub knocked: bool,
}

/// A Relay's lamp: blinking until the Kestrel passes its Relay, then lit.
#[derive(Component, Clone, Copy, Debug)]
pub struct RelayLamp;

/// The finish gantry.
#[derive(Component, Clone, Copy, Debug)]
pub struct FinishGantry;

/// Stands above the road: drawn with [`OVERHEAD_SCALE`]'s parallax.
#[derive(Component, Clone, Copy, Debug)]
pub struct Overhead;

/// A shadow on the road under an overhead thing at this [`RoadPos`], and
/// its whole size (the play area's top cuts it).
#[derive(Component, Clone, Copy, Debug)]
pub(crate) struct Shadow(Vec2);

/// One of the pooled roadside things [`draw_roadside`] places.
#[derive(Component, Clone, Copy, Debug)]
pub(crate) enum Roadside {
    Lamp,
    /// A lamp's arm, from its post on the rail out to the lamp.
    Arm,
    /// A lamp post's cap, on the rail.
    Cap,
    Pool,
    Post,
    Dust(usize),
}

/// Everything [`spawn_road`] draws: the ground, the strips, the dashes and
/// the things standing on the road.
#[derive(Component, Clone, Copy, Debug, Default)]
pub struct RoadView;

/// The road's tiles, as images that repeat both ways.
#[derive(Resource, Clone, Debug)]
pub(crate) struct RoadArt {
    ground: Handle<Image>,
    asphalt: Handle<Image>,
    sand: Handle<Image>,
    drop: Handle<Image>,
    rail: Handle<Image>,
    bridge_edge: Handle<Image>,
    dash: Handle<Image>,
    edge: Handle<Image>,
    pool: Handle<Image>,
    shade: Handle<Image>,
    beam: Handle<Image>,
    banner: Handle<Image>,
    /// The Spire Road at night (Stage 2), not the Salt at dusk.
    night: bool,
}

/// Frame 0 of a sprite as an image whose sampler repeats, so a source
/// rectangle past its edges tiles it. Unknown sprites come back as one
/// magenta pixel, as the sprite sheets do.
fn tile(name: &str, images: &mut Assets<Image>) -> Handle<Image> {
    let mut image = match sprite_pixels(name, CABINET) {
        Some(sheet) => {
            let (w, h) = (sheet.frame_size.x as usize, sheet.frame_size.y as usize);
            let stride = w * sheet.frames as usize;
            let rgba = (0..h)
                .flat_map(|y| sheet.rgba[y * stride * 4..][..w * 4].to_vec())
                .collect();
            pixel_image(sheet.frame_size, rgba)
        }
        None => {
            error!("no sprite named {name:?} in assets/sprites/");
            pixel_image(UVec2::ONE, vec![255, 0, 255, 255])
        }
    };
    image.sampler = ImageSampler::Descriptor(ImageSamplerDescriptor {
        address_mode_u: ImageAddressMode::Repeat,
        address_mode_v: ImageAddressMode::Repeat,
        ..ImageSamplerDescriptor::nearest()
    });
    images.add(image)
}

impl RoadArt {
    fn new(stage: usize, images: &mut Assets<Image>) -> Self {
        let ground = if stage == 0 {
            "c2_salt"
        } else {
            "c2_verge_night"
        };
        Self {
            ground: tile(ground, images),
            asphalt: tile("c2_asphalt", images),
            sand: tile("c2_sand", images),
            drop: tile("c2_bridge_drop", images),
            rail: tile("c2_rail", images),
            bridge_edge: tile("c2_bridge_edge", images),
            dash: tile("c2_lane_dash", images),
            edge: tile("c2_edge_line", images),
            pool: tile("c2_lamp_pool", images),
            shade: tile("c2_shade", images),
            beam: tile("c2_gantry_beam", images),
            banner: tile("c2_finish_banner", images),
            night: stage != 0,
        }
    }
}

/// A sprite showing `image` tiled over `size`, from texel (`u`, `v`).
fn tiled(image: Handle<Image>, u: f32, v: f32, size: Vec2) -> Sprite {
    Sprite {
        image,
        rect: Some(Rect::new(u, v, u + size.x, v + size.y)),
        custom_size: Some(size),
        ..default()
    }
}

/// One run of a strip piece: rows `row..row + rows` share its span.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Run {
    x0: f32,
    x1: f32,
    row: usize,
    rows: usize,
    bridge: bool,
}

/// A piece's runs up the screen: neighbouring rows with the same span
/// merge into one.
fn runs_of(piece: Piece, profiles: &[Profile]) -> Vec<Run> {
    let mut runs: Vec<Run> = Vec::new();
    for (row, p) in profiles.iter().enumerate() {
        let Some((x0, x1)) = span_of(piece, p) else {
            continue;
        };
        match runs.last_mut() {
            Some(r) if r.row + r.rows == row && (r.x0, r.x1, r.bridge) == (x0, x1, p.bridge) => {
                r.rows += 1
            }
            _ => runs.push(Run {
                x0,
                x1,
                row,
                rows: 1,
                bridge: p.bridge,
            }),
        }
    }
    runs
}

/// Where a piece lies across one strip, on whole pixels; `None` where the
/// strip doesn't have it.
fn span_of(piece: Piece, p: &Profile) -> Option<(f32, f32)> {
    let (a, b) = p.asphalt;
    let (rail_l, rail_r) = p.rails;
    let half = RAIL_WIDTH / 2.0;
    let rail = |x: f32| (x - half, x + half);
    let line = |x: f32| (x, x + 1.0);
    let span = match piece {
        Piece::DropLeft if p.bridge => (-160.0, rail_l),
        Piece::DropRight if p.bridge => (rail_r, 160.0),
        Piece::SandLeft if p.edges.0 == Edge::Sand => (rail_l, a),
        Piece::SandRight if p.edges.1 == Edge::Sand => (b, rail_r),
        Piece::Asphalt => (a, b),
        Piece::Median => p.median?,
        Piece::RailLeft if p.edges.0 != Edge::Open => rail(rail_l),
        Piece::RailRight if p.edges.1 != Edge::Open => rail(rail_r),
        Piece::MedianRailLeft => rail(p.median?.0),
        Piece::MedianRailRight => rail(p.median?.1),
        Piece::EdgeLeft => line(a + edge_inset(p.edges.0)),
        Piece::EdgeRight => line(b - edge_inset(p.edges.1) - 1.0),
        Piece::MedianEdgeLeft => line(p.median?.0 - EDGE_INSET_RAIL - 1.0),
        Piece::MedianEdgeRight => line(p.median?.1 + EDGE_INSET_RAIL),
        _ => return None,
    };
    let (x0, x1) = (span.0.max(-160.0).round(), span.1.min(160.0).round());
    (x1 - x0 >= 1.0).then_some((x0, x1))
}

/// How far inside an edge of the asphalt its edge line runs.
fn edge_inset(edge: Edge) -> f32 {
    if edge == Edge::Rail {
        EDGE_INSET_RAIL
    } else {
        EDGE_INSET_OPEN
    }
}

/// Draws Stage `stage`'s road, gone when `screen` ends: play's, and the
/// 2 → 3 Cabinet Transition's.
pub(crate) fn spawn_road(
    commands: &mut Commands,
    road: &Road,
    stage: usize,
    sprites: &Sprites,
    images: &mut Assets<Image>,
    tuning: &Tuning,
    screen: Screen,
) {
    let art = RoadArt::new(stage, images);
    let height = TOP - BOTTOM;
    commands.spawn((
        Ground,
        tiled(art.ground.clone(), 0.0, 0.0, Vec2::new(320.0, height)),
        Transform::from_xyz(0.0, (TOP + BOTTOM) / 2.0, -1.0),
        RoadView,
        DespawnOnExit(screen),
    ));
    for row in 0..STRIPS {
        for piece in PIECES {
            let (image, z) = match piece {
                Piece::DropLeft | Piece::DropRight => (art.drop.clone(), -0.5),
                Piece::SandLeft | Piece::SandRight => (art.sand.clone(), 0.0),
                Piece::Asphalt => (art.asphalt.clone(), 0.1),
                Piece::Median => (art.ground.clone(), 0.2),
                Piece::EdgeLeft
                | Piece::EdgeRight
                | Piece::MedianEdgeLeft
                | Piece::MedianEdgeRight => (art.edge.clone(), 0.4),
                _ => (art.rail.clone(), 0.3),
            };
            let mut sprite = tiled(image, 0.0, 0.0, Vec2::ONE);
            sprite.flip_x = matches!(piece, Piece::RailRight | Piece::MedianRailLeft);
            commands.spawn((
                Strip { row, piece },
                sprite,
                Transform::from_xyz(0.0, BOTTOM + (row as f32 + 0.5) * STRIP, z),
                Visibility::Hidden,
                RoadView,
                DespawnOnExit(screen),
            ));
        }
    }
    for _ in 0..DASHES {
        commands.spawn((
            Dash,
            tiled(art.dash.clone(), 0.0, 0.0, Vec2::new(2.0, DASH_TILE)),
            Transform::from_xyz(0.0, 0.0, 0.4),
            Visibility::Hidden,
            RoadView,
            DespawnOnExit(screen),
        ));
    }
    spawn_roadside(commands, sprites, &art, screen);
    spawn_features(commands, road, sprites, &art, tuning, screen);
    commands.insert_resource(art);
}

/// The pooled roadside: lamps and their pools at night, marker posts, and
/// the Salt's dust by day. [`draw_roadside`] places them every frame.
fn spawn_roadside(commands: &mut Commands, sprites: &Sprites, art: &RoadArt, screen: Screen) {
    let hidden = |z: f32| {
        (
            Transform::from_xyz(0.0, 0.0, z),
            Visibility::Hidden,
            RoadView,
            DespawnOnExit(screen),
        )
    };
    let color = |role| PALETTES[CABINET].color(role);
    if art.night {
        for _ in 0..LAMPS {
            commands.spawn((
                Roadside::Lamp,
                sprites.sprite("c2_lamp", CABINET),
                hidden(4.05),
            ));
            commands.spawn((
                Roadside::Arm,
                Sprite::from_color(color(FILL), Vec2::ONE),
                hidden(4.0),
            ));
            commands.spawn((
                Roadside::Cap,
                Sprite::from_color(color(FILL), Vec2::splat(LAMP_CAP)),
                hidden(4.0),
            ));
            commands.spawn((
                Roadside::Pool,
                tiled(art.pool.clone(), 0.0, 0.0, POOL_SIZE),
                hidden(0.15),
            ));
        }
    } else {
        for i in 0..DUST {
            let mut speck = hidden(1.0);
            speck.0.translation.x = hash01(i as u32, 1) * 320.0 - 160.0;
            speck.0.translation.y = BOTTOM + hash01(i as u32, 2) * (TOP - BOTTOM);
            commands.spawn((
                Roadside::Dust(i),
                Sprite::from_color(color(BRIGHT), Vec2::ONE),
                speck,
            ));
        }
    }
    for _ in 0..POSTS {
        commands.spawn((
            Roadside::Post,
            sprites.sprite("c2_delineator", CABINET),
            hidden(0.5),
        ));
    }
}

/// A repeatable 0..1 from two numbers, for scattering the roadside.
fn hash01(a: u32, b: u32) -> f32 {
    let mut h = a.wrapping_mul(0x9E37_79B9) ^ b.wrapping_mul(0x85EB_CA6B);
    h ^= h >> 15;
    h = h.wrapping_mul(0x2C1B_3C6D);
    h ^= h >> 12;
    (h & 0xFFFF) as f32 / 65536.0
}

/// Everything standing on the road: cones, signs, the fork's point, the
/// Relays and the finish.
fn spawn_features(
    commands: &mut Commands,
    road: &Road,
    sprites: &Sprites,
    art: &RoadArt,
    tuning: &Tuning,
    screen: Screen,
) {
    let on_road = |distance: f32, x: f32| RoadPos { distance, x };
    let here = |z: f32| {
        (
            Transform::from_xyz(0.0, 0.0, z),
            RoadView,
            DespawnOnExit(screen),
        )
    };
    for cone in road.cones() {
        commands.spawn((
            Cone::default(),
            on_road(cone.distance, cone.x),
            sprites.sprite("c2_cone", CABINET),
            here(2.0),
        ));
    }
    let shadow = |commands: &mut Commands, pos: RoadPos, size: Vec2| {
        commands.spawn((
            Shadow(size.round()),
            tiled(art.shade.clone(), 0.0, 0.0, size.round()),
            pos,
            here(SHADOW_Z),
        ));
    };
    let lead = &tuning.driver.road;
    for (start, lane, lanes) in road.closures() {
        let at = start - lead.roadworks_lead;
        let mut board = sprites.sprite("c2_chevron_board", CABINET);
        // It points the way round: left unless the closed lane is on the left.
        board.flip_x = lane < lanes / 2;
        commands.spawn((board, on_road(at, road.lane_x(at, lane)), here(2.0)));
    }
    for point in road.fork_points() {
        commands.spawn((
            sprites.sprite("c2_rail_nose", CABINET),
            on_road(point + 4.0, road.centre(point)),
            here(0.35),
        ));
        let at = point - lead.sign_lead;
        let sign = on_road(at, road.centre(at));
        commands.spawn((
            sprites.sprite("c2_fork_sign", CABINET),
            sign,
            Overhead,
            here(4.0),
        ));
        let size = sprites.frame_size("c2_fork_sign").as_vec2();
        shadow(commands, sign, Vec2::new(size.x, size.y / 2.0));
    }
    let gantry = |commands: &mut Commands, distance: f32, beam: &Handle<Image>, size: f32| {
        let p = road.profile(distance);
        let (left, right) = (p.rails.0.max(-157.0), p.rails.1.min(157.0));
        let width = right - left;
        let middle = on_road(distance, (left + right) / 2.0);
        let id = commands
            .spawn((
                tiled(beam.clone(), 0.0, 0.0, Vec2::new(width, size)),
                middle,
                Overhead,
                here(4.0),
            ))
            .id();
        shadow(commands, middle, Vec2::new(width, size));
        for (x, flip) in [(left, false), (right, true)] {
            let mut post = sprites.sprite("c2_gantry_post", CABINET);
            post.flip_x = flip;
            commands.spawn((post, on_road(distance, x), Overhead, here(4.1)));
        }
        id
    };
    for &relay in &road.relays {
        gantry(commands, relay, &art.beam, 6.0);
        commands.spawn((
            RelayLamp,
            sprites.sprite("c2_relay_lamp", CABINET),
            on_road(relay, road.centre(relay)),
            Overhead,
            here(4.2),
        ));
    }
    let finish = gantry(commands, road.finish, &art.banner, 8.0);
    commands.entity(finish).insert(FinishGantry);
}

/// Screen y of something standing above the road at `distance`: it
/// passes the Kestrel's line where the road's own spot does, and scrolls
/// [`OVERHEAD_SCALE`] times as fast.
pub fn overhead_y(camera: &RoadCamera, distance: f32) -> f32 {
    camera.screen_y + (distance - camera.distance) * OVERHEAD_SCALE
}

/// Puts everything with a [`RoadPos`] where the camera shows it: overhead
/// things with their parallax, and shadows a little down and across.
#[allow(clippy::type_complexity)]
pub(crate) fn place_on_road(
    camera: Res<RoadCamera>,
    mut placed: Query<
        (
            &RoadPos,
            &mut Transform,
            Has<Overhead>,
            Option<(&Shadow, &mut Sprite, &mut Visibility)>,
        ),
        Without<Kestrel>,
    >,
) {
    for (pos, mut transform, overhead, shadow) in &mut placed {
        let mut at = Vec2::new(pos.x, camera.screen_y_of(pos.distance));
        if overhead {
            at.y = overhead_y(&camera, pos.distance);
        }
        if let Some((&Shadow(size), mut sprite, mut visibility)) = shadow {
            at += SHADOW_OFFSET;
            match crop_to_play(at.y.round(), size.y) {
                Some((cut, height, y)) => {
                    sprite.rect = Some(Rect::new(0.0, cut, size.x, size.y));
                    sprite.custom_size = Some(Vec2::new(size.x, height));
                    at.y = y;
                    visibility.set_if_neq(Visibility::Inherited);
                }
                None => {
                    visibility.set_if_neq(Visibility::Hidden);
                }
            }
        }
        transform.translation.x = at.x.round();
        transform.translation.y = at.y.round();
    }
}

/// What of something `height` tall centred on `y` (whole px) shows under
/// the play area's top: the rows cut off its top, the height left, and its
/// new centre. `None` when all of it is cut.
pub fn crop_to_play(y: f32, height: f32) -> Option<(f32, f32, f32)> {
    let bottom = y - height / 2.0;
    let top = (y + height / 2.0).min(TOP);
    (top - bottom >= 1.0).then(|| (height - (top - bottom), top - bottom, (top + bottom) / 2.0))
}

/// Sets every strip, the ground and the lane dashes from the road's shape
/// under the camera.
#[allow(clippy::type_complexity)]
pub(crate) fn draw_road(
    road: Res<Road>,
    camera: Res<RoadCamera>,
    art: Res<RoadArt>,
    mut strips: Query<
        (&Strip, &mut Sprite, &mut Transform, &mut Visibility),
        (Without<Dash>, Without<Ground>),
    >,
    mut ground: Query<(&mut Sprite, &mut Transform), (With<Ground>, Without<Strip>, Without<Dash>)>,
    mut dashes: Query<
        (&mut Sprite, &mut Transform, &mut Visibility),
        (With<Dash>, Without<Strip>, Without<Ground>),
    >,
) {
    let distance_at = |y: f32| camera.distance + (y - camera.screen_y);
    for (mut sprite, mut transform) in &mut ground {
        transform.translation.y = (TOP + BOTTOM) / 2.0;
        let d = distance_at(BOTTOM);
        sprite.rect = Some(Rect::new(-160.0, -(d + TOP - BOTTOM), 160.0, -d));
    }
    let profiles: Vec<_> = (0..STRIPS)
        .map(|row| road.profile(distance_at(BOTTOM + row as f32 * STRIP)))
        .collect();
    // Each piece's spans, row by row, with neighbouring rows that match
    // merged into one taller run: a straight road is a handful of sprites.
    let runs: Vec<Vec<Run>> = PIECES.iter().map(|&p| runs_of(p, &profiles)).collect();
    for (strip, mut sprite, mut transform, mut visibility) in &mut strips {
        let piece = PIECES.iter().position(|&p| p == strip.piece).unwrap_or(0);
        let Some(run) = runs[piece].get(strip.row) else {
            *visibility = Visibility::Hidden;
            continue;
        };
        *visibility = Visibility::Inherited;
        if matches!(strip.piece, Piece::RailLeft | Piece::RailRight) {
            sprite.image = if run.bridge {
                art.bridge_edge.clone()
            } else {
                art.rail.clone()
            };
        }
        // Rails and lines tile from their own line, so the tile's face
        // stays whole.
        let (u0, u1) = match strip.piece {
            Piece::RailLeft
            | Piece::RailRight
            | Piece::MedianRailLeft
            | Piece::MedianRailRight
            | Piece::EdgeLeft
            | Piece::EdgeRight
            | Piece::MedianEdgeLeft
            | Piece::MedianEdgeRight => (0.0, run.x1 - run.x0),
            _ => (run.x0, run.x1),
        };
        let bottom = BOTTOM + run.row as f32 * STRIP;
        let height = run.rows as f32 * STRIP;
        let d = match strip.piece {
            // Far below: its texture is pinned to the screen and slides at
            // DROP_DEPTH of the road's speed, seamless across runs.
            Piece::DropLeft | Piece::DropRight => {
                distance_at(BOTTOM) * DROP_DEPTH + (bottom - BOTTOM)
            }
            _ => distance_at(bottom),
        };
        // Texture rows run down the screen, so further along is a smaller v.
        sprite.rect = Some(Rect::new(u0, -(d + height), u1, -d));
        sprite.custom_size = Some(Vec2::new(run.x1 - run.x0, height));
        transform.translation.x = (run.x0 + run.x1) / 2.0;
        transform.translation.y = bottom + height / 2.0;
    }

    // Lane dashes: one tile every DASH_TILE of road on every line between
    // two lanes of a carriageway, cut off at the top of the play area.
    let lane = road.lane_width();
    let mut slots = dashes.iter_mut();
    let first = (distance_at(BOTTOM) / DASH_TILE).floor() as i32 - 1;
    let last = (distance_at(TOP) / DASH_TILE).ceil() as i32;
    'rows: for k in first..=last {
        let d = k as f32 * DASH_TILE;
        let bottom = camera.screen_y_of(d).round();
        let height = (TOP - bottom).min(DASH_TILE);
        if height < 1.0 {
            continue;
        }
        for (a, b) in road.profile(d + DASH_TILE / 2.0).carriageways() {
            let count = ((b - a) / lane).round().max(1.0) as usize;
            for line in 1..count {
                let Some((mut sprite, mut transform, mut visibility)) = slots.next() else {
                    break 'rows;
                };
                // Keep the tile's lower `height` rows: those nearest the
                // Kestrel.
                sprite.rect = Some(Rect::new(0.0, DASH_TILE - height, 2.0, DASH_TILE));
                sprite.custom_size = Some(Vec2::new(2.0, height));
                transform.translation.x = (a + (b - a) * line as f32 / count as f32).round();
                transform.translation.y = bottom + height / 2.0;
                *visibility = Visibility::Inherited;
            }
        }
    }
    for (_, _, mut visibility) in slots {
        *visibility = Visibility::Hidden;
    }
}

/// A street lamp: its distance, its post's x on the rail and its lens's x
/// over the road.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Lamp {
    distance: f32,
    post: f32,
    lens: f32,
}

/// Where the lamps stand: every `LAMP_PITCH` of road, alternating left and
/// right, on a rail that is on screen, between `from` and `to`.
fn lamps_between(road: &Road, from: f32, to: f32) -> Vec<Lamp> {
    let first = (from / LAMP_PITCH).floor() as i32;
    let last = (to / LAMP_PITCH).ceil() as i32;
    (first..=last)
        .filter_map(|k| {
            let distance = k as f32 * LAMP_PITCH;
            if distance < 0.0 || distance > road.finish {
                return None;
            }
            let p = road.profile(distance);
            let (edge, post, lens) = if k.rem_euclid(2) == 0 {
                (p.edges.0, p.rails.0, p.asphalt.0 + LAMP_REACH)
            } else {
                (p.edges.1, p.rails.1, p.asphalt.1 - LAMP_REACH)
            };
            (edge != Edge::Open && post.abs() < 156.0).then_some(Lamp {
                distance,
                post,
                lens,
            })
        })
        .collect()
}

/// Places the pooled roadside: lamps (overhead) and their pools of light
/// (on the road), marker posts along open edges, and the blowing dust.
#[allow(clippy::type_complexity)]
pub(crate) fn draw_roadside(
    time: Res<Time>,
    road: Res<Road>,
    camera: Res<RoadCamera>,
    mut last: Local<Option<f32>>,
    mut things: Query<(&Roadside, &mut Sprite, &mut Transform, &mut Visibility)>,
) {
    let distance_at = |y: f32| camera.distance + (y - camera.screen_y);
    let lamps = lamps_between(&road, distance_at(BOTTOM - 32.0), distance_at(TOP + 20.0));
    let mut slots = [lamps.iter(), lamps.iter(), lamps.iter(), lamps.iter()];
    let mut posts = Vec::new();
    let first = (distance_at(BOTTOM - 8.0) / POST_PITCH).floor() as i32;
    let last_post = (distance_at(TOP + 8.0) / POST_PITCH).ceil() as i32;
    for k in first..=last_post {
        let d = k as f32 * POST_PITCH;
        let p = road.profile(d);
        if p.edges.0 == Edge::Open {
            posts.push((d, p.asphalt.0 - POST_OUT));
        }
        if p.edges.1 == Edge::Open {
            posts.push((d, p.asphalt.1 + POST_OUT));
        }
    }
    let mut post_slot = posts.iter().filter(|(_, x)| x.abs() < 158.0);
    // Dust passes faster than the road: it's nearer the camera. A jump
    // (a lost life, a new Stage) moves none.
    let moved = last.map_or(0.0, |l| camera.distance - l);
    let moved = if moved.abs() > 40.0 { 0.0 } else { moved };
    *last = Some(camera.distance);
    let dt = time.delta_secs();
    let streak = (1.0 + moved.abs() / dt.max(1e-3) / 80.0)
        .round()
        .clamp(1.0, 4.0);

    for (thing, mut sprite, mut transform, mut visibility) in &mut things {
        let at = match *thing {
            // Overhead: under the play area's top, or not at all.
            Roadside::Lamp => slots[0]
                .next()
                .map(|l| Vec2::new(l.lens, overhead_y(&camera, l.distance)))
                .filter(|at| at.y < TOP - 3.0),
            Roadside::Cap => slots[1]
                .next()
                .map(|l| Vec2::new(l.post, overhead_y(&camera, l.distance)))
                .filter(|at| at.y < TOP - 3.0),
            Roadside::Arm => slots[2]
                .next()
                .map(|l| {
                    let width = (l.lens - l.post).abs().round();
                    sprite.custom_size = Some(Vec2::new(width, 1.0));
                    Vec2::new((l.lens + l.post) / 2.0, overhead_y(&camera, l.distance))
                })
                .filter(|at| at.y < TOP - 1.0),
            Roadside::Pool => slots[3].next().and_then(|l| {
                let x = l.lens + POOL_SHIFT * (l.lens - l.post).signum();
                let y = (camera.screen_y_of(l.distance) - 4.0).round();
                let (cut, height, y) = crop_to_play(y, POOL_SIZE.y)?;
                sprite.rect = Some(Rect::new(0.0, cut, POOL_SIZE.x, POOL_SIZE.y));
                sprite.custom_size = Some(Vec2::new(POOL_SIZE.x, height));
                Some(Vec2::new(x, y))
            }),
            Roadside::Post => post_slot
                .next()
                .map(|&(d, x)| Vec2::new(x, camera.screen_y_of(d))),
            Roadside::Dust(i) => {
                let mut p = transform.translation.truncate();
                p.y -= moved * DUST_SCALE;
                p.x += DUST_WIND * dt;
                let lap = (camera.distance / (TOP - BOTTOM)) as u32;
                if p.y < BOTTOM {
                    p.y += TOP - BOTTOM;
                    p.x = hash01(i as u32, lap.wrapping_add(7)) * 320.0 - 160.0;
                } else if p.y > TOP {
                    p.y -= TOP - BOTTOM;
                }
                if p.x < -160.0 {
                    p.x += 320.0;
                }
                sprite.custom_size = Some(Vec2::new(1.0, streak));
                transform.translation.x = p.x;
                transform.translation.y = p.y;
                visibility.set_if_neq(Visibility::Inherited);
                continue;
            }
        };
        match at {
            Some(at) => {
                transform.translation.x = at.x.round();
                transform.translation.y = at.y.round();
                visibility.set_if_neq(Visibility::Inherited);
            }
            None => {
                visibility.set_if_neq(Visibility::Hidden);
            }
        }
    }
}

/// Blinks each Relay's lamp until the Kestrel has passed its Relay.
pub(super) fn relay_lamps(
    time: Res<Time>,
    camera: Res<RoadCamera>,
    mut lamps: Query<(&RoadPos, &mut Sprite), With<RelayLamp>>,
) {
    let blink_on = ((time.elapsed_secs() / LAMP_BLINK_SECONDS) as u32).is_multiple_of(2);
    for (pos, mut sprite) in &mut lamps {
        let lit = camera.distance >= pos.distance || blink_on;
        if let Some(atlas) = sprite.texture_atlas.as_mut() {
            atlas.index = lit as usize;
        }
    }
}

/// Driving into a cone knocks it tumbling away, costs some speed and breaks
/// the Shave chain. Charged, it costs nothing.
#[allow(clippy::too_many_arguments)]
pub(super) fn knock_cones(
    mut commands: Commands,
    tuning: Res<Tuning>,
    sprites: Res<Sprites>,
    boost: Res<super::boost::Boost>,
    mut chain: ResMut<super::shave::Chain>,
    mut kestrel: Single<&mut Kestrel>,
    mut cones: Query<(Entity, &mut Cone, &RoadPos)>,
) {
    let t = &tuning.driver;
    let car = &mut kestrel.0;
    let (hw, hh) = super::drive::Car::half_size(t);
    let r = sprites.frame_size("c2_cone").x.max(4) as f32 / 2.0;
    for (entity, mut cone, pos) in &mut cones {
        if cone.knocked
            || (pos.x - car.x).abs() > hw + r
            || (pos.distance - car.distance).abs() > hh + r
        {
            continue;
        }
        cone.knocked = true;
        commands
            .entity(entity)
            .insert(SpriteAnimation::once([1, 2, 3], CONE_TUMBLE_SECONDS));
        if !boost.is_charged() {
            car.speed = (car.speed - t.contact.cone_slowdown).max(0.0);
            chain.break_off();
        }
    }
}

/// A knocked cone that has finished tumbling is gone.
pub(super) fn hide_fallen_cones(mut cones: Query<(&Cone, &SpriteAnimation, &mut Visibility)>) {
    for (cone, animation, mut visibility) in &mut cones {
        if cone.knocked && animation.finished() {
            *visibility = Visibility::Hidden;
        }
    }
}

/// A lost life stands every cone back up.
pub(super) fn reset_after_restart(
    mut commands: Commands,
    mut restarted: MessageReader<StageRestarted>,
    mut cones: Query<(Entity, &mut Cone, &mut Sprite, &mut Visibility)>,
) {
    if restarted.read().count() == 0 {
        return;
    }
    for (entity, mut cone, mut sprite, mut visibility) in &mut cones {
        cone.knocked = false;
        if let Some(atlas) = sprite.texture_atlas.as_mut() {
            atlas.index = 0;
        }
        commands.entity(entity).remove::<SpriteAnimation>();
        *visibility = Visibility::Inherited;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn profiles(text: &str, from: f32) -> Vec<Profile> {
        let road = Road::parse(text, 24.0, 160.0).unwrap();
        (0..STRIPS)
            .map(|row| road.profile(from + row as f32 * STRIP))
            .collect()
    }

    #[test]
    fn the_play_area_top_crops_what_reaches_past_it() {
        assert_eq!(crop_to_play(0.0, 32.0), Some((0.0, 32.0, 0.0)));
        // 8 px of a 32 px pool reach past the top: they're cut.
        assert_eq!(crop_to_play(TOP - 8.0, 32.0), Some((8.0, 24.0, TOP - 12.0)));
        assert_eq!(crop_to_play(TOP + 16.0, 32.0), None);
    }

    #[test]
    fn overhead_things_cross_the_kestrels_line_with_their_spot_on_the_road() {
        let camera = RoadCamera {
            distance: 1000.0,
            screen_y: -60.0,
        };
        assert_eq!(overhead_y(&camera, 1000.0), camera.screen_y_of(1000.0));
        // Further up the road, they're drawn further up: nearer the camera.
        assert!(overhead_y(&camera, 1100.0) > camera.screen_y_of(1100.0));
    }

    #[test]
    fn lamps_alternate_sides_and_skip_open_edges() {
        let road = Road::parse(
            "(finish: 2000.0, sections: [(length: 1000.0, lanes: 3), (length: 1000.0, lanes: 3, right: Open)])",
            24.0,
            160.0,
        )
        .unwrap();
        let near = lamps_between(&road, 0.0, 300.0);
        assert!(near.len() >= 4);
        assert!(near[0].lens > near[0].post && near[1].lens < near[1].post);
        // Past 1000 the right edge is open: only the left side's lamps.
        let far = lamps_between(&road, 1200.0, 1600.0);
        assert!(!far.is_empty());
        assert!(far.iter().all(|l| l.lens > l.post));
    }

    #[test]
    fn a_straight_road_is_one_run_per_piece() {
        let p = profiles(
            "(finish: 900.0, sections: [(length: 1000.0, lanes: 3, left: Sand)])",
            0.0,
        );
        assert_eq!(runs_of(Piece::Asphalt, &p).len(), 1);
        assert_eq!(runs_of(Piece::Asphalt, &p)[0].rows, STRIPS);
        assert_eq!(runs_of(Piece::SandLeft, &p).len(), 1);
        assert!(runs_of(Piece::SandRight, &p).is_empty());
        assert!(runs_of(Piece::Median, &p).is_empty());
    }

    #[test]
    fn a_curve_splits_into_runs_that_cover_every_row() {
        let p = profiles(
            "(finish: 900.0, sections: [(length: 100.0, lanes: 3), (length: 900.0, lanes: 3, centre: 60.0)])",
            100.0,
        );
        let runs = runs_of(Piece::Asphalt, &p);
        assert!(runs.len() > 1);
        assert_eq!(runs.iter().map(|r| r.rows).sum::<usize>(), STRIPS);
    }
}
