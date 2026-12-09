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
//! - Cones, the fork's point and sign, the roadworks' chevron board, the
//!   Relays and the finish gantry are things on the road ([`RoadPos`]).

use bevy::image::{ImageAddressMode, ImageSampler, ImageSamplerDescriptor};
use bevy::prelude::*;

use super::kestrel::Kestrel;
use super::road::{Edge, Profile, Road};
use super::{CABINET, RoadCamera, RoadPos};
use crate::flow::Screen;
use crate::kit::StageRestarted;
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
}

const PIECES: [Piece; 10] = [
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
    beam: Handle<Image>,
    banner: Handle<Image>,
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
            beam: tile("c2_gantry_beam", images),
            banner: tile("c2_finish_banner", images),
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
        _ => return None,
    };
    let (x0, x1) = (span.0.max(-160.0).round(), span.1.min(160.0).round());
    (x1 - x0 >= 1.0).then_some((x0, x1))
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
    spawn_features(commands, road, sprites, &art, tuning, screen);
    commands.insert_resource(art);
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
        commands.spawn((
            sprites.sprite("c2_fork_sign", CABINET),
            on_road(at, road.centre(at)),
            here(4.0),
        ));
    }
    let gantry = |commands: &mut Commands, distance: f32, beam: &Handle<Image>, size: f32| {
        let p = road.profile(distance);
        let (left, right) = (p.rails.0.max(-157.0), p.rails.1.min(157.0));
        let width = right - left;
        let id = commands
            .spawn((
                tiled(beam.clone(), 0.0, 0.0, Vec2::new(width, size)),
                on_road(distance, (left + right) / 2.0),
                here(4.0),
            ))
            .id();
        for (x, flip) in [(left, false), (right, true)] {
            let mut post = sprites.sprite("c2_gantry_post", CABINET);
            post.flip_x = flip;
            commands.spawn((post, on_road(distance, x), here(4.1)));
        }
        id
    };
    for &relay in &road.relays {
        gantry(commands, relay, &art.beam, 6.0);
        commands.spawn((
            RelayLamp,
            sprites.sprite("c2_relay_lamp", CABINET),
            on_road(relay, road.centre(relay)),
            here(4.2),
        ));
    }
    let finish = gantry(commands, road.finish, &art.banner, 8.0);
    commands.entity(finish).insert(FinishGantry);
}

/// Puts everything with a [`RoadPos`] where the camera shows it.
pub(crate) fn place_on_road(
    camera: Res<RoadCamera>,
    mut placed: Query<(&RoadPos, &mut Transform), Without<Kestrel>>,
) {
    for (pos, mut transform) in &mut placed {
        transform.translation.x = pos.x.round();
        transform.translation.y = camera.screen_y_of(pos.distance).round();
    }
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
        // Rails tile from their own line, so the tile's face stays whole.
        let (u0, u1) = match strip.piece {
            Piece::RailLeft | Piece::RailRight | Piece::MedianRailLeft | Piece::MedianRailRight => {
                (0.0, run.x1 - run.x0)
            }
            _ => (run.x0, run.x1),
        };
        let bottom = BOTTOM + run.row as f32 * STRIP;
        let height = run.rows as f32 * STRIP;
        let d = distance_at(bottom);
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
