//! The 2 → 3 Cabinet Transition out of GROUND FAULT, the maze chase
//! (`docs/cabinets/2-maze.md`, "2 → 3 (rewritten)"). It plays while the
//! maze chase is Cabinet 2 (`?maze`); until #233 slice H, HEADLONG's plays
//! otherwise ([`flip`](super::flip)). 6.5 seconds; the overhead half is
//! the constants below, and the side-on half is [`flip`]'s:
//!
//! - [`FLASH`]: maze 2-3 as play left it, every Node out. The station shorts
//!   out ([`Sfx::ShortOut`]): the bulkheads flash Foam, then the lights die
//!   ([`DARK`]). GROUND FAULT's lit marquee over "CLEAR!" ([`CAPTION_1`]).
//! - [`CRACKS`]: Volt cracks run across the floor from the Coil's door to
//!   the Hero, by the maze's own corridors.
//! - [`GIVE`]: the floor gives way under the Hero: a hole opens, a small
//!   Blast and a shake, and the Hero drops through.
//! - [`TILT`]: the camera tilts back from overhead to side-on, mirroring
//!   1 → 2: the maze folds down into the bottom of the screen and the Sink
//!   stands up out of it, the broken Sump hanging over its lip. The Hero
//!   drops out of the Sump onto the lip. The colours turn to Cabinet 3's.
//! - [`DROP`]: the view drops down the Sink, the Hero sliding down the
//!   spoil wall beside it, to the shaft floor where the Wren lies burning
//!   on its back (Field 1-1's wreck, `c3_wreck_wren`).
//! - [`LAND`]: the Hero hops off the foot of the wall onto the shaft floor
//!   where play starts. "UNDERFIELD / CABINET 3 DIG-AND-TRAP TUNNELER"
//!   ([`CAPTION_2`]).
//!
//! Then Cabinet 3's Stage Card. A music sting, [`Song::BailOut`], runs
//! under it.
//!
//! **Two views.** The maze is play's own ([`draw_maze`]), folded toward the
//! bottom of the screen by the tilt. The side-on Sink is [`flip`]'s: Field
//! 1-1 as play draws it, with the spoil walls above it, standing up from
//! the bottom by the tilt and rising by the drop.

use bevy::prelude::*;

use super::flip::{
    self, CAPTION_2, DEBRIS_G, DIGGER_H, DROP, DROP_BY, FLOOR_Y, HERO_ON_LIP_X, LAND, LIP_Y,
    SECONDS, SLIDE_DUST_EVERY, Sink, TILT, backdrop_at, down_the_wall, dropped, side_y, stand_sink,
    tilt,
};
use super::fx::{self, Debris, Trauma};
use super::{CLEARED, Span, marquee, noise, subtitle};
use crate::audio::{PlaySfx, Sfx, Song, TransitionMusic};
use crate::cabinets::CABINETS;
use crate::cabinets::maze::grid::{self, COLS, Maze, Mover, ROWS, TILE, cell_at, cell_center};
use crate::cabinets::maze::view::{FlashPlate, draw_maze};
use crate::cabinets::maze::{self, HeroLastSeen};
use crate::cabinets::tunneler;
use crate::cabinets::tunneler::field::{Field, cell_center as field_cell};
use crate::cabinets::tunneler::view::{self as field_view, Wreck};
use crate::display::Backdrop;
use crate::flow::{CardReason, Screen};
use crate::font::{CELL_H, CELL_W, PixelText, text_at};
use crate::kit::BlastSize;
use crate::presentation::marquee::MarqueeLights;
use crate::sprites::Sprites;
use crate::sprites::palette::{BACKDROP, DANGER, FILL, PALETTES, SHADE};
use crate::tuning::Tuning;

pub(super) const FLASH: Span = Span(0.0, 0.6);
pub(super) const DARK: Span = Span(0.5, 1.0);
pub(super) const CRACKS: Span = Span(0.6, 1.5);
pub(super) const GIVE: Span = Span(1.5, 1.9);
pub(super) const CAPTION_1: Span = Span(0.1, 1.6);

// The order the beats rely on, checked when compiling: the lights die
// after the flash, the cracks reach the Hero before the floor gives, the
// Hero is through before the tilt, and the captions never meet.
const _: () = assert!(DARK.0 < FLASH.1 && CRACKS.0 >= DARK.0 && CRACKS.1 <= GIVE.0);
const _: () = assert!(GIVE.1 <= TILT.0 && CAPTION_1.1 <= TILT.0 && CAPTION_2.0 >= LAND.1);

/// How dark the dead station gets.
const DARK_ALPHA: f32 = 0.6;
/// The flashes as the station shorts out.
const FLASHES: f32 = 3.0;
/// The hole the Hero drops through, at its widest.
const HOLE: f32 = 14.0;
/// The broken Sump hanging over the Sink's left lip, side-on (Field space):
/// how high its underside is over the lip, how thick it is, and where its
/// broken end is.
const SUMP_ABOVE: f32 = 34.0;
const SUMP_THICK: f32 = 8.0;
const SUMP_END_X: f32 = -40.0;
/// How long a crack takes to spread across one tile, and the crack frames.
const CRACK_TILE_SECONDS: f32 = 0.12;
const CRACK_FRAMES: usize = 4;
/// Smoke off the burning Wren.
const WRECK_SMOKE_EVERY: f32 = 0.3;
const GIVE_SHAKE: f32 = 0.55;

/// Draw order.
const MAZE_Z: f32 = 1.0;
const HERO_Z: f32 = 6.5;
/// Within the maze.
const DARK_Z: f32 = 0.6;
const CRACK_Z: f32 = 0.7;
const HOLE_Z: f32 = 0.8;

fn smooth(x: f32) -> f32 {
    x * x * (3.0 - 2.0 * x)
}

/// The tiles the cracks run along, from the Coil's door to the Hero's tile
/// by the maze's corridors (just the Hero's tile if there is no way).
pub(super) fn crack_path(maze: &Maze, from: IVec2, to: IVec2) -> Vec<IVec2> {
    let mut path = vec![from];
    let mut at = from;
    while at != to && path.len() < (COLS * ROWS) as usize {
        match maze.step_toward(at, to, Mover::Hunter, None) {
            Some(step) => {
                at += step;
                path.push(at);
            }
            None => return vec![to],
        }
    }
    path
}

/// How far the crack in tile `i` of `n` along the path has spread at `t`,
/// as a frame, or `None` before it reaches that tile.
pub(super) fn crack_frame(i: usize, n: usize, t: f32) -> Option<usize> {
    let reach = CRACKS.0 + (CRACKS.1 - CRACKS.0 - CRACK_TILE_SECONDS) * i as f32 / n.max(1) as f32;
    let k = (t - reach) / CRACK_TILE_SECONDS;
    (k >= 0.0).then(|| ((k * CRACK_FRAMES as f32) as usize).min(CRACK_FRAMES - 1))
}

/// How much the maze is still showing: 1 overhead, folding to 0 side-on.
fn open(t: f32) -> f32 {
    1.0 - tilt(t)
}

/// The Hero on screen: where, its scale, how much it leans, and how far into
/// the side-on view it is (0 the maze's Hero from above, 1 UNDERFIELD's).
/// It stands where play left it, drops through the floor, falls out of
/// the broken Sump onto the lip as the camera tilts, then slides down the
/// wall to `land`.
pub(super) fn hero(t: f32, from: Vec2, land: Vec2) -> (Vec2, f32, f32, f32) {
    if t >= DROP.0 {
        let (at, lean) = down_the_wall(t, land);
        return (at, 1.0, lean, 1.0);
    }
    if t >= TILT.0 {
        let k = TILT.at(t);
        let fall = SUMP_ABOVE * (1.0 - k * k);
        let at = Vec2::new(HERO_ON_LIP_X, side_y(LIP_Y + DIGGER_H / 2.0 + fall, t));
        return (at, 1.0, 0.0, 1.0);
    }
    // Overhead, folding with the maze; shrinking as it drops through.
    let at = Vec2::new(from.x, flip::fold_y(from.y, open(t)));
    (at, 1.0 - 0.7 * smooth(GIVE.at(t)), 0.0, 0.0)
}

#[derive(Resource)]
struct Shortout {
    elapsed: f32,
    from: Vec2,
    land: Vec2,
    /// The cracks' tiles, from the Coil's door to the Hero.
    cracks: usize,
    /// The last time a slide scrape was sent.
    last_scrape: f32,
}

/// The maze root: folds down into the bottom of the screen.
#[derive(Component)]
struct MazeFold;

#[derive(Component)]
enum Part {
    /// The dead station's darkness over the maze.
    Dark,
    /// The crack in tile `i` along the path.
    Crack(usize),
    Hole,
    /// The Hero, from above (0) or side-on (1).
    Hero(usize),
}

/// Text shown during a span, with the backdrop-coloured plate behind it.
#[derive(Component)]
struct Caption(Span);

/// A caption's plate, kept in the backdrop's colour.
#[derive(Component)]
struct CaptionPlate;

#[allow(clippy::too_many_arguments)]
fn spawn(
    mut commands: Commands,
    sprites: Res<Sprites>,
    tuning: Res<Tuning>,
    last_seen: Option<Res<HeroLastSeen>>,
    mut backdrop: ResMut<Backdrop>,
    mut music: ResMut<TransitionMusic>,
    mut images: ResMut<Assets<Image>>,
    mut layouts: ResMut<Assets<TextureAtlasLayout>>,
) {
    backdrop.0 = backdrop_at(0.0);
    music.0 = Some(Song::BailOut);

    // Maze 2-3 as play left it: every Node out, the Hero on its last one.
    let mut last = maze::stage(1)
        .pop()
        .expect("Stage 2 has mazes, checked by the tests");
    for cell in grid::cells() {
        last.put_out(cell);
    }
    let from = last_seen
        .and_then(|l| l.0)
        .filter(|p| grid::in_bounds(cell_at(*p)))
        .unwrap_or_else(|| cell_center(last.start));
    let path = crack_path(&last, last.coil_door, cell_at(from));

    // Field 1-1, where the Hero lands.
    let spec = tunneler::stage(0);
    let field = Field::parse(&spec.fields[0]).expect("Stage files are checked by the tests");
    let land = field_cell(field.entry);

    let root = commands
        .spawn((
            MazeFold,
            Transform::from_xyz(0.0, 0.0, MAZE_Z),
            Visibility::default(),
            DespawnOnExit(Screen::CabinetTransition),
        ))
        .id();
    draw_maze(&mut commands, &sprites, &last, 1, root);
    let colours = PALETTES[maze::CABINET];
    commands.spawn((
        Part::Dark,
        Sprite::from_color(
            Color::NONE,
            Vec2::new(COLS as f32 * TILE, ROWS as f32 * TILE),
        ),
        Transform::from_xyz(0.0, 0.0, DARK_Z),
        ChildOf(root),
    ));
    for (i, &cell) in path.iter().enumerate() {
        let at = cell_center(cell);
        commands.spawn((
            Part::Crack(i),
            sprites.frame("c2_crack", maze::CABINET, 0),
            Transform::from_xyz(at.x, at.y, CRACK_Z),
            Visibility::Hidden,
            ChildOf(root),
        ));
    }
    let at = cell_center(cell_at(from));
    commands.spawn((
        Part::Hole,
        Sprite::from_color(Color::BLACK, Vec2::ZERO),
        Transform::from_xyz(at.x, at.y, HOLE_Z),
        Visibility::Hidden,
        ChildOf(root),
    ));
    // The floor's burst as it gives, folding with the maze.
    let burst = fx::blast_pieces(
        &tuning.kit.blast,
        from,
        BlastSize::Small,
        GIVE.0,
        23,
        Debris::default(),
    );
    fx::spawn(
        &mut commands,
        &sprites,
        maze::CABINET,
        Some(root),
        burst,
        false,
    );

    // The Sink side-on, the Wren already burning on its floor, the broken
    // Sump hanging over the left lip.
    let floor = flip::spawn_sink(&mut commands, &sprites, &tuning, &field);
    let mut block = |x0: f32, x1: f32, y0: f32, y1: f32, color: Color, z: f32| {
        commands.spawn((
            Sprite::from_color(color, Vec2::new(x1 - x0, y1 - y0)),
            Transform::from_xyz((x0 + x1) / 2.0, (y0 + y1) / 2.0, z),
            ChildOf(floor),
        ));
    };
    let sump = LIP_Y + SUMP_ABOVE;
    block(
        -170.0,
        SUMP_END_X,
        sump,
        sump + SUMP_THICK,
        colours.color(SHADE),
        0.7,
    );
    block(
        -170.0,
        SUMP_END_X,
        sump,
        sump + 1.0,
        colours.color(FILL),
        0.71,
    );
    // Its broken end, ragged, and the hole the Hero fell through.
    for i in 0..4u32 {
        let x = SUMP_END_X + i as f32 * 3.0;
        let h = SUMP_THICK - 2.0 * i as f32 - (noise(i, 81) * 2.0).floor();
        block(
            x,
            x + 3.0,
            sump + SUMP_THICK - h,
            sump + SUMP_THICK,
            colours.color(SHADE),
            0.7,
        );
    }
    block(
        HERO_ON_LIP_X - 6.0,
        HERO_ON_LIP_X + 6.0,
        sump,
        sump + SUMP_THICK,
        colours.color(BACKDROP),
        0.72,
    );
    // Volt still crackling along the broken edge.
    block(
        SUMP_END_X + 2.0,
        SUMP_END_X + 4.0,
        sump + 2.0,
        sump + 4.0,
        colours.color(DANGER),
        0.73,
    );

    // Smoke off the Wren, and dust off the Hero's slide and landing.
    let b = &tuning.kit.blast;
    let mut pieces = Vec::new();
    let mut cue = TILT.0;
    while cue < SECONDS {
        let n = (cue * 10.0) as u32;
        let at = field_view::WRECK_CENTRE + Vec2::new(noise(n, 5) * 24.0 - 12.0, 4.0);
        pieces.push(fx::smoke(b, at, cue, Vec2::new(4.0, 2.0 * b.smoke_speed)));
        cue += WRECK_SMOKE_EVERY;
    }
    let mut cue = DROP.0 + SLIDE_DUST_EVERY;
    while cue < LAND.0 {
        let (at, _) = down_the_wall(cue, land);
        let world = at + Vec2::Y * (DROP_BY - dropped(cue));
        let feet = world - Vec2::new(2.0, DIGGER_H / 2.0 - 2.0);
        pieces.push(fx::puff(
            "c3_dust",
            3,
            feet,
            cue,
            0.09,
            Vec2::new(-6.0, 10.0),
        ));
        cue += SLIDE_DUST_EVERY;
    }
    // A few pieces of the Sump falling with the Hero.
    for i in 0..5u32 {
        let x = HERO_ON_LIP_X + noise(i, 82) * 30.0 - 10.0;
        pieces.push((
            "",
            fx::Piece {
                age: -(TILT.0 + 0.1 * i as f32),
                at: Vec2::new(x, sump),
                look: fx::Look::Chunk {
                    velocity: Vec2::new(noise(i, 83) * 20.0 - 10.0, -20.0),
                    drag: 0.0,
                    gravity: DEBRIS_G,
                    floor: Some(FLOOR_Y),
                    life: 1.6,
                },
            },
        ));
    }
    fx::spawn(
        &mut commands,
        &sprites,
        tunneler::CABINET,
        Some(floor),
        pieces,
        false,
    );
    let feet = land - Vec2::Y * (DIGGER_H / 2.0 - 3.0);
    for (side, flip) in [(-1.0, true), (1.0, false)] {
        let puff = fx::puff(
            "c3_dust",
            3,
            feet + Vec2::X * 7.0 * side,
            LAND.1 - 0.05,
            0.09,
            Vec2::new(14.0 * side, 2.0),
        );
        fx::spawn(
            &mut commands,
            &sprites,
            tunneler::CABINET,
            Some(floor),
            vec![puff],
            flip,
        );
    }

    // The Hero, from above then side-on, in screen space.
    for (view, sprite) in [
        sprites.frame("c2_hero", maze::CABINET, 0),
        sprites.frame("c3_digger", tunneler::CABINET, 0),
    ]
    .into_iter()
    .enumerate()
    {
        commands.spawn((
            Part::Hero(view),
            sprite,
            Transform::from_xyz(from.x, from.y, HERO_Z),
            Visibility::Hidden,
            DespawnOnExit(Screen::CabinetTransition),
        ));
    }

    let mut caption = |text: &str, color: Color, y: f32, scale: u32, span: Span| {
        // A plate one pixel bigger than the text all round, in the backdrop
        // colour, so nothing behind can cut through the letters.
        let size = Vec2::new(
            (text.chars().count() as u32 * CELL_W * scale) as f32 + 2.0,
            (CELL_H * scale) as f32 + 2.0,
        );
        commands.spawn((
            text_at(PixelText::new(text, color), 0.0, y, scale),
            Visibility::Hidden,
            Caption(span),
            DespawnOnExit(Screen::CabinetTransition),
        ));
        commands.spawn((
            Sprite::from_color(backdrop_at(span.0), size),
            Transform::from_xyz(0.0, y.round(), 9.5),
            Visibility::Hidden,
            Caption(span),
            CaptionPlate,
            DespawnOnExit(Screen::CabinetTransition),
        ));
    };
    caption(CLEARED, CABINETS[maze::CABINET].accent, 22.0, 2, CAPTION_1);
    caption(&subtitle(2), CABINETS[2].accent, 24.0, 1, CAPTION_2);
    commands.spawn((
        marquee(2, 0.0, 52.0, &mut images, &mut layouts),
        Caption(CAPTION_2),
    ));
    commands
        .spawn((
            crate::presentation::marquee::bundle(
                maze::MARQUEE,
                CABINETS[maze::CABINET].accent,
                crate::presentation::marquee::BIG,
                &mut images,
                &mut layouts,
            ),
            Transform::from_xyz(0.0, 52.0, 9.6),
            Visibility::Hidden,
            Caption(CAPTION_1),
            DespawnOnExit(Screen::CabinetTransition),
        ))
        .insert(MarqueeLights::already_on());

    commands.insert_resource(Shortout {
        elapsed: 0.0,
        from,
        land,
        cracks: path.len(),
        last_scrape: 0.0,
    });
}

#[allow(clippy::too_many_arguments, clippy::type_complexity)]
fn update(
    mut commands: Commands,
    time: Res<Time>,
    mut state: ResMut<Shortout>,
    mut backdrop: ResMut<Backdrop>,
    mut trauma: ResMut<Trauma>,
    mut sfx: MessageWriter<PlaySfx>,
    mut fold: Query<&mut Transform, (With<MazeFold>, Without<Sink>, Without<Part>)>,
    mut sink: Query<&mut Transform, (With<Sink>, Without<MazeFold>, Without<Part>)>,
    mut flashes: Query<&mut Visibility, (With<FlashPlate>, Without<Part>, Without<Caption>)>,
    mut parts: Query<(&Part, &mut Transform, &mut Sprite, &mut Visibility), Without<Caption>>,
    mut plates: Query<&mut Sprite, (With<CaptionPlate>, Without<Part>)>,
    mut captions: Query<
        (&Caption, &mut Visibility),
        (Without<Part>, Without<FlashPlate>, Without<Wreck>),
    >,
    mut next: ResMut<NextState<Screen>>,
) {
    let before = state.elapsed;
    state.elapsed += time.delta_secs();
    let t = state.elapsed;
    let crossed = |cue: f32| before < cue && t >= cue;

    if before == 0.0 {
        sfx.write(PlaySfx(Sfx::ShortOut));
    }
    if crossed(CRACKS.0) {
        sfx.write(PlaySfx(Sfx::Rumble));
    }
    if crossed(GIVE.0) {
        sfx.write(PlaySfx(Sfx::CaveIn));
        trauma.0 = trauma.0.max(GIVE_SHAKE);
    }
    if Span(DROP.0, LAND.0).contains(t) && t - state.last_scrape >= 0.15 {
        state.last_scrape = t;
        sfx.write(PlaySfx(Sfx::DigRubble));
    }
    if crossed(LAND.1) {
        sfx.write(PlaySfx(Sfx::Land));
    }

    backdrop.0 = backdrop_at(t);
    for mut sprite in &mut plates {
        sprite.color = backdrop_at(t);
    }
    let open = open(t);
    for mut transform in &mut fold {
        transform.translation.y = flip::fold_y(0.0, open).round();
        transform.scale.y = open;
    }
    for mut transform in &mut sink {
        stand_sink(t, &mut transform);
    }
    // The Foam flashes, on the clear's own plates.
    let lit = FLASH.contains(t) && ((FLASH.at(t) * FLASHES * 2.0) as u32).is_multiple_of(2);
    for mut visibility in &mut flashes {
        visibility.set_if_neq(if lit {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        });
    }

    let (hero_at, hero_scale, lean, side) = hero(t, state.from, state.land);
    let dead = PALETTES[maze::CABINET].color(BACKDROP);
    for (part, mut transform, mut sprite, mut visibility) in &mut parts {
        let show = match part {
            Part::Dark => {
                sprite.color = dead.with_alpha(DARK_ALPHA * smooth(DARK.at(t)));
                t >= DARK.0
            }
            Part::Crack(i) => match crack_frame(*i, state.cracks, t) {
                Some(frame) => {
                    if let Some(atlas) = &mut sprite.texture_atlas {
                        atlas.index = frame;
                    }
                    // Flickering as the floor is about to go.
                    let flicker = t >= CRACKS.1 && ((t * 20.0) as u32).is_multiple_of(3);
                    sprite.color = Color::WHITE.with_alpha(if flicker { 0.5 } else { 1.0 });
                    true
                }
                None => false,
            },
            Part::Hole => {
                let size = HOLE * smooth(GIVE.at(t));
                sprite.custom_size = Some(Vec2::splat(size.round()));
                t >= GIVE.0
            }
            Part::Hero(view) => {
                transform.translation.x = hero_at.x.round();
                transform.translation.y = hero_at.y.round();
                transform.rotation = Quat::from_rotation_z(lean);
                if *view == 0 {
                    transform.scale = Vec3::new(hero_scale, hero_scale * open, 1.0);
                    // Darkening as it drops into the hole.
                    let gone = smooth(GIVE.at(t));
                    sprite.color = Color::WHITE.with_alpha(1.0 - gone);
                    side == 0.0 && gone < 1.0
                } else {
                    // Only once the Sink is mostly up, clear of the maze.
                    let appear = smooth(((tilt(t) - 0.4) / 0.6).clamp(0.0, 1.0));
                    sprite.color = Color::WHITE.with_alpha(appear);
                    side > 0.0 && appear > 0.0
                }
            }
        };
        visibility.set_if_neq(if show {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        });
    }

    for (caption, mut visibility) in &mut captions {
        visibility.set_if_neq(if caption.0.contains(t) {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        });
    }
    if t >= SECONDS {
        commands.insert_resource(CardReason::AfterTransition);
        next.set(Screen::StageCard);
    }
}

pub(super) struct ShortoutPlugin;

impl Plugin for ShortoutPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            OnEnter(Screen::CabinetTransition),
            spawn.run_if(super::into_cabinet_3).run_if(maze::maze_on),
        )
        .add_systems(
            Update,
            update
                .run_if(in_state(Screen::CabinetTransition))
                .run_if(resource_exists::<Shortout>),
        )
        .add_systems(
            OnExit(Screen::CabinetTransition),
            |mut commands: Commands| {
                commands.remove_resource::<Shortout>();
            },
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::display::{HALF_H, HALF_W};

    fn last_maze() -> Maze {
        maze::stage(1).pop().unwrap()
    }

    fn land() -> Vec2 {
        let spec = tunneler::stage(0);
        field_cell(Field::parse(&spec.fields[0]).unwrap().entry)
    }

    #[test]
    fn the_cracks_run_by_the_corridors_from_the_coil_to_the_hero() {
        let maze = last_maze();
        let path = crack_path(&maze, maze.coil_door, maze.start);
        assert_eq!(path.first(), Some(&maze.coil_door));
        assert_eq!(path.last(), Some(&maze.start));
        for pair in path.windows(2) {
            let step = pair[1] - pair[0];
            assert_eq!(step.abs().x + step.abs().y, 1, "one tile at a time");
            assert!(maze.is_floorish(pair[1]), "along the floor: {}", pair[1]);
        }
        // Each crack starts in turn, and the last is fully spread before
        // the floor gives way.
        let n = path.len();
        assert_eq!(crack_frame(0, n, CRACKS.0), Some(0));
        assert_eq!(crack_frame(n - 1, n, CRACKS.0), None);
        assert_eq!(crack_frame(n - 1, n, GIVE.0), Some(CRACK_FRAMES - 1));
    }

    #[test]
    fn the_hero_drops_through_the_floor_onto_the_lip_then_lands_where_play_starts() {
        let from = Vec2::new(-30.0, 42.0);
        let land = land();
        let (at, scale, _, side) = hero(0.0, from, land);
        assert_eq!((at, scale, side), (from, 1.0, 0.0));
        let (_, scale, _, _) = hero(GIVE.1, from, land);
        assert!(scale < 0.5, "through the floor");
        // Out of the Sump and on the lip as the drop starts, side-on.
        let (at, _, _, side) = hero(DROP.0 - 1e-4, from, land);
        let lip = Vec2::new(HERO_ON_LIP_X, side_y(LIP_Y + DIGGER_H / 2.0, DROP.0));
        assert!(at.distance(lip) < 0.5 && side == 1.0, "{at} vs {lip}");
        let (at2, _, _, _) = hero(DROP.0, from, land);
        assert!(at.distance(at2) < 2.0, "no jump into the slide: {at} {at2}");
        // Standing where play starts it, and on screen all the way.
        let (at, _, lean, _) = hero(SECONDS, from, land);
        assert!(at.distance(land) < 1e-3 && lean == 0.0, "{at}");
        for i in 0..=100 {
            let t = TILT.0 + (SECONDS - TILT.0) * i as f32 / 100.0;
            let (at, _, _, _) = hero(t, from, land);
            assert!(at.x.abs() < HALF_W && at.y.abs() <= HALF_H, "at {t}: {at}");
        }
    }

    #[test]
    fn the_maze_folds_away_as_the_sink_stands_up() {
        assert_eq!(open(TILT.0), 1.0);
        assert_eq!(open(TILT.1), 0.0);
        assert_eq!(side_y(0.0, SECONDS), 0.0, "where play draws the Field");
    }

    #[test]
    fn field_1_1_has_the_wren_on_its_floor_with_the_maze_chase() {
        let mut tuning = Tuning::default();
        assert_eq!(field_view::wreck_sprite(&tuning), "c3_wreck_kestrel");
        tuning.maze.enabled = true;
        assert_eq!(field_view::wreck_sprite(&tuning), "c3_wreck_wren");
    }
}
