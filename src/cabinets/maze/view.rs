//! Drawing the maze with slice F1's sprites (`docs/cabinets/2-maze.md`,
//! "Screen" and "Art"): the autotiled bulkheads and the floors, Nodes,
//! Breakers, shutters, flaps, grilles and the Coil, the Hero, the hunters,
//! the maze strip under the maze, the clear's flash and the wipe.
//!
//! Each sprite file's header gives its frame order; the `frame` helpers
//! below follow them.

use bevy::prelude::*;

use super::CABINET;
use super::grid::{self, COLS, DOWN, LEFT, Maze, RIGHT, ROWS, TILE, Tile, UP, cell_center};
use super::hunters::{Doing, Hunter, HunterMode, Pack, Surge};
use super::station::{Phase, Station};
use crate::flow::Screen;
use crate::font::{Align, PixelText, text_at};
use crate::kit::{Hero, HitStop, Hitbox, Invulnerable, Layer, Shield};
use crate::run::Session;
use crate::sprites::Sprites;
use crate::sprites::palette::{BACKDROP, BRIGHT, DANGER, FILL, PALETTES};
use crate::tuning::Tuning;

/// The maze strip's centre line, under the maze.
const STRIP_Y: f32 = -114.0;
/// The maze is under the hunters, the Hero, the wipe's curtain and the
/// strip.
const MAZE_Z: f32 = 1.0;
const HUNTER_Z: f32 = 4.0;
const HERO_Z: f32 = 5.0;
const CURTAIN_Z: f32 = 8.0;
const STRIP_Z: f32 = 9.0;
/// Pixels between the Slam pips' centres.
const SLAM_PIP_GAP: f32 = 8.0;
/// Seconds a frame of the walk and glow cycles shows.
const STEP_SECONDS: f32 = 0.15;
/// Seconds of Skulk's climb out of its grille (its three frames).
const CLIMB_SECONDS: f32 = 0.3;
/// A shutter's lamp blinks Ember for this long before a Slammed (or
/// Latch's) door opens (doc: "blinks Ember for its last 0.5 s").
const DOOR_BLINK_SECONDS: f32 = 0.5;
/// The surge-lit bulkheads' set in `c2_bulkhead`.
const SURGE_SET: usize = 2;

fn color(role: u8) -> Color {
    PALETTES[CABINET].color(role)
}

/// A sprite file's frame order counts facings N, E, S, W.
fn facing_index(way: IVec2) -> usize {
    match way {
        UP => 0,
        RIGHT => 1,
        DOWN => 2,
        LEFT => 3,
        _ => 0,
    }
}

fn set_frame(sprite: &mut Sprite, frame: usize) {
    if let Some(atlas) = sprite.texture_atlas.as_mut()
        && atlas.index != frame
    {
        atlas.index = frame;
    }
}

fn shown(on: bool) -> Visibility {
    if on {
        Visibility::Inherited
    } else {
        Visibility::Hidden
    }
}

/// The drawn maze, by its index in the Stage.
#[derive(Component)]
pub struct MazeRoot(pub usize);

/// A bulkhead, its set (Stage 1 or 2) and its mask of bulkhead neighbours;
/// it shows the surge-lit set during a surge.
#[derive(Component)]
pub struct BulkheadView {
    pub set: usize,
    pub mask: usize,
}

/// The sprite sheet a hunter is drawn from now: its own, grounded, or the
/// earth spark.
#[derive(Component)]
pub struct HunterSheet(pub &'static str);

/// A bulkhead's Foam plate, shown on the beats of a clear's flash.
#[derive(Component)]
pub struct FlashPlate;

#[derive(Component)]
pub struct NodeView(pub IVec2);

#[derive(Component)]
pub struct BreakerView(pub IVec2);

/// A shutter, and the first frame of its corridor's set.
#[derive(Component)]
pub struct ShutterView {
    pub at: IVec2,
    pub base: usize,
}

#[derive(Component)]
pub struct GrilleView(pub IVec2);

/// A hunter, by its place in the [`Pack`].
#[derive(Component)]
pub struct HunterView(pub usize);

/// The Hero's drawn body, hidden while it crawls or waits to respawn (the
/// kit's blink owns the Hero entity's own visibility).
#[derive(Component)]
pub struct HeroBody;

#[derive(Component)]
pub struct StripName;

#[derive(Component)]
pub struct StripNodes;

#[derive(Component)]
pub struct SlamPip(pub u32);

#[derive(Component)]
pub struct Curtain;

/// Spawns the Hero (with the kit's parts), the strip and the wipe's
/// curtain; the maze and its hunters are drawn by [`rebuild`].
pub fn spawn_view(commands: &mut Commands, sprites: &Sprites, station: &Station, tuning: &Tuning) {
    let t = &tuning.maze.hero;
    let at = station.runner.position();
    commands
        .spawn((
            Transform::from_xyz(at.x, at.y, HERO_Z),
            Visibility::default(),
            (Hero, Layer::Hero),
            Hitbox::new(t.hitbox.0, t.hitbox.1),
            Invulnerable(0.0),
            Shield {
                charges: 0,
                invulnerable_seconds: tuning.kit.invulnerable_seconds,
            },
            HitStop(t.hit_stop_seconds),
            DespawnOnExit(Screen::Playing),
        ))
        .with_children(|hero| {
            hero.spawn((
                HeroBody,
                sprites.frame("c2_hero", CABINET, 0),
                Transform::default(),
                Visibility::Inherited,
            ));
        });

    commands.spawn((
        StripName,
        text_at(
            PixelText::new("", color(FILL)).aligned(Align::Left),
            -154.0,
            STRIP_Y,
            1,
        ),
        DespawnOnExit(Screen::Playing),
    ));
    commands.spawn((
        StripNodes,
        text_at(PixelText::new("", color(BRIGHT)), 0.0, STRIP_Y, 1),
        DespawnOnExit(Screen::Playing),
    ));
    for n in 0..tuning.maze.slam.slams_per_maze {
        commands.spawn((
            SlamPip(n),
            sprites.frame("c2_strip_pips", CABINET, 0),
            Transform::from_xyz(150.0 - n as f32 * SLAM_PIP_GAP, STRIP_Y, STRIP_Z),
            DespawnOnExit(Screen::Playing),
        ));
    }
    commands.spawn((
        Curtain,
        Sprite::from_color(color(BACKDROP), Vec2::ZERO),
        Transform::from_xyz(0.0, 0.0, CURTAIN_Z),
        Visibility::Hidden,
        DespawnOnExit(Screen::Playing),
    ));
}

/// A bulkhead's autotile mask: which neighbours are bulkheads too (N 1,
/// E 2, S 4, W 8; past the edge counts as bulkhead).
pub fn bulkhead_mask(maze: &Maze, cell: IVec2) -> usize {
    [UP, RIGHT, DOWN, LEFT]
        .into_iter()
        .enumerate()
        .filter(|&(_, way)| maze.tile(cell + way) == Tile::Wall)
        .map(|(bit, _)| 1 << bit)
        .sum()
}

/// What a drawn part is, for the systems that update it.
enum Mark {
    Flash,
    Bulkhead(usize, usize),
    Node(IVec2),
    Breaker(IVec2),
    Shutter(IVec2, usize),
    Grille(IVec2),
}

/// Draws one maze of Stage `stage` under a root.
fn spawn_maze(commands: &mut Commands, sprites: &Sprites, maze: &Maze, index: usize, stage: usize) {
    let root = commands
        .spawn((
            MazeRoot(index),
            Transform::from_xyz(0.0, 0.0, MAZE_Z),
            Visibility::default(),
            DespawnOnExit(Screen::Playing),
        ))
        .id();
    draw_maze(commands, sprites, maze, stage, root);
}

/// Draws a maze of Stage `stage`, tile by tile, as children of `root`,
/// where play puts them relative to it (the 1 → 2 Transition draws maze
/// 1-1 this way too, so the two match).
pub fn draw_maze(
    commands: &mut Commands,
    sprites: &Sprites,
    maze: &Maze,
    stage: usize,
    root: Entity,
) {
    let mut marks: Vec<(Entity, Mark)> = Vec::new();
    let mut part = |sprite: Sprite, at: Vec2, z: f32| -> Entity {
        commands
            .spawn((sprite, Transform::from_xyz(at.x, at.y, z), ChildOf(root)))
            .id()
    };
    let frame = |name: &str, i: usize| sprites.frame(name, CABINET, i);
    // Stage 1's deck plate or Stage 2's grating, two of each, mixed.
    let set = stage.min(1);
    for cell in grid::cells() {
        let c = cell_center(cell);
        let floor = set * 2 + ((cell.x * 7 + cell.y * 3) % 2) as usize;
        match maze.tile(cell) {
            Tile::Wall => {
                let mask = bulkhead_mask(maze, cell);
                let wall = part(frame("c2_bulkhead", set * 16 + mask), c, 0.0);
                marks.push((wall, Mark::Bulkhead(set, mask)));
                let plate = Sprite::from_color(color(BRIGHT), Vec2::splat(TILE));
                marks.push((part(plate, c, 0.05), Mark::Flash));
            }
            Tile::Coil => {
                part(frame("c2_coil", 0), c, 0.0);
            }
            Tile::CoilDoor => {
                part(frame("c2_coil", 0), c, 0.0);
                part(frame("c2_coil", 1), c, 0.1);
            }
            Tile::Shutter => {
                part(frame("c2_floor", floor), c, 0.0);
                // An east-west corridor has its posts top and bottom.
                let across = maze.is_floorish(cell + LEFT) || maze.is_floorish(cell + RIGHT);
                let base = if across { 0 } else { 8 };
                let e = part(frame("c2_shutter", base), c, 0.1);
                marks.push((e, Mark::Shutter(cell, base)));
            }
            Tile::Flap(way) => {
                part(frame("c2_floor", floor), c, 0.0);
                part(frame("c2_flap", facing_index(way) * 3), c, 0.1);
            }
            Tile::Grille(_) => {
                part(frame("c2_floor", floor), c, 0.0);
                marks.push((part(frame("c2_grille", 0), c, 0.1), Mark::Grille(cell)));
            }
            Tile::Floor => {
                part(frame("c2_floor", floor), c, 0.0);
            }
        }
        if maze.has_node(cell) {
            marks.push((part(frame("c2_node", 0), c, 0.2), Mark::Node(cell)));
        }
        if maze.breakers.contains(&cell) {
            marks.push((part(frame("c2_breaker", 0), c, 0.2), Mark::Breaker(cell)));
        }
    }
    for (e, mark) in marks {
        let mut e = commands.entity(e);
        match mark {
            Mark::Flash => e.insert((FlashPlate, Visibility::Hidden)),
            Mark::Bulkhead(set, mask) => e.insert(BulkheadView { set, mask }),
            Mark::Node(at) => e.insert(NodeView(at)),
            Mark::Breaker(at) => e.insert(BreakerView(at)),
            Mark::Shutter(at, base) => e.insert(ShutterView { at, base }),
            Mark::Grille(at) => e.insert(GrilleView(at)),
        };
    }
}

/// Draws the current maze and its hunters whenever it changes (at the
/// Stage start and half way through each wipe).
pub(super) fn rebuild(
    mut commands: Commands,
    sprites: Res<Sprites>,
    session: Res<Session>,
    station: Res<Station>,
    pack: Res<Pack>,
    roots: Query<(Entity, &MazeRoot)>,
    hunters: Query<Entity, With<HunterView>>,
) {
    if roots.iter().any(|(_, r)| r.0 == station.index) || pack.maze_index != station.index {
        return;
    }
    for (e, _) in &roots {
        commands.entity(e).despawn();
    }
    for e in &hunters {
        commands.entity(e).despawn();
    }
    spawn_maze(
        &mut commands,
        &sprites,
        station.maze(),
        station.index,
        session.stage,
    );
    for (i, h) in pack.hunters.iter().enumerate() {
        let at = h.position();
        commands.spawn((
            HunterView(i),
            HunterSheet(sheet(h.kind)),
            sprites.frame(sheet(h.kind), CABINET, 0),
            Transform::from_xyz(at.x, at.y, HUNTER_Z),
            Visibility::Hidden,
            DespawnOnExit(Screen::Playing),
        ));
    }
}

/// How a hunter looks in the surge: the sheet, frame and turn. Grounded,
/// it walks in `c2_grounded` (frames face north, so it is turned the way
/// it flees), its Volt veins flickering back for the surge's last
/// seconds; earthed, it is the spark, running home or re-forming in the
/// Coil. Otherwise its own sheet, unturned (the walk has its facings).
fn surge_look(h: &Hunter, beat: usize, ending: bool) -> (&'static str, usize, Quat) {
    match h.mode() {
        HunterMode::Grounded => {
            let base = match h.kind {
                grid::HunterKind::Hob => 0,
                grid::HunterKind::Warden => 3,
                grid::HunterKind::Latch => 6,
                grid::HunterKind::Skulk => 9,
            };
            let step = if ending && beat.is_multiple_of(2) {
                2
            } else {
                beat % 2
            };
            let f = h.facing();
            let angle = Vec2::new(f.x as f32, -f.y as f32).to_angle() - std::f32::consts::FRAC_PI_2;
            ("c2_grounded", base + step, Quat::from_rotation_z(angle))
        }
        HunterMode::Earthed => ("c2_earth_spark", beat % 3, Quat::IDENTITY),
        _ => (sheet(h.kind), 0, Quat::IDENTITY),
    }
}

/// The bulkheads glow Ember while a surge runs (their surge-lit set).
pub(super) fn light_bulkheads(
    surge: Option<Res<Surge>>,
    mut walls: Query<(&BulkheadView, &mut Sprite)>,
) {
    let on = surge.is_some_and(|s| s.is_on());
    for (wall, mut sprite) in &mut walls {
        let set = if on { SURGE_SET } else { wall.set };
        set_frame(&mut sprite, set * 16 + wall.mask);
    }
}

fn sheet(kind: grid::HunterKind) -> &'static str {
    match kind {
        grid::HunterKind::Hob => "c2_hob",
        grid::HunterKind::Warden => "c2_warden",
        grid::HunterKind::Latch => "c2_latch",
        grid::HunterKind::Skulk => "c2_skulk",
    }
}

/// Nodes glow and go out, shutters shut, Breakers are thrown, grilles
/// rattle under Skulk, and the bulkheads flash Foam at a clear.
#[allow(clippy::type_complexity)]
pub(super) fn sync_maze(
    time: Res<Time>,
    station: Res<Station>,
    pack: Res<Pack>,
    tuning: Res<Tuning>,
    mut nodes: Query<(&NodeView, &mut Sprite, &mut Visibility), Without<FlashPlate>>,
    mut breakers: Query<(&BreakerView, &mut Sprite), (Without<NodeView>, Without<ShutterView>)>,
    mut shutters: Query<(&ShutterView, &mut Sprite), (Without<NodeView>, Without<BreakerView>)>,
    mut grilles: Query<
        (&GrilleView, &mut Sprite),
        (
            Without<NodeView>,
            Without<BreakerView>,
            Without<ShutterView>,
        ),
    >,
    mut plates: Query<&mut Visibility, (With<FlashPlate>, Without<NodeView>)>,
) {
    let maze = station.maze();
    let beat = (time.elapsed_secs() / STEP_SECONDS) as usize;
    for (node, mut sprite, mut vis) in &mut nodes {
        vis.set_if_neq(shown(maze.has_node(node.0)));
        set_frame(&mut sprite, (beat + (node.0.x + node.0.y) as usize) / 3 % 2);
    }
    for (breaker, mut sprite) in &mut breakers {
        set_frame(
            &mut sprite,
            usize::from(!maze.breakers.contains(&breaker.0)),
        );
    }
    // Lamps blink Ember before a lockdown swap, and before a timed door
    // opens.
    let blink = beat.is_multiple_of(2);
    let warning = station.lockdown.warning(tuning.maze.lockdown.warn_seconds);
    for (view, mut sprite) in &mut shutters {
        let Some(s) = maze.shutter(view.at) else {
            continue;
        };
        let lamp = blink
            && if s.lockdown.is_some() {
                warning
            } else {
                s.open_in.is_some_and(|left| left <= DOOR_BLINK_SECONDS)
            };
        let frame = view.base + if lamp { 4 } else { 0 } + if s.shut { 3 } else { 0 };
        set_frame(&mut sprite, frame);
    }
    for (grille, mut sprite) in &mut grilles {
        let rattling = pack
            .hunters
            .iter()
            .any(|h| matches!(h.doing, Doing::Rattle { at, .. } if at == grille.0));
        set_frame(&mut sprite, if rattling { 1 + beat % 2 } else { 0 });
    }
    let flash = match station.phase {
        Phase::Flash { left } => {
            let total = tuning.maze.clear.flash_seconds.max(f32::EPSILON);
            (((1.0 - left / total) * 6.0) as u32).is_multiple_of(2)
        }
        Phase::Done => true,
        _ => false,
    };
    for mut vis in &mut plates {
        vis.set_if_neq(shown(flash));
    }
}

/// The Hero faces the way it runs and runs through its frames; it is
/// hidden while it crawls through a duct or waits to respawn.
pub(super) fn draw_hero(
    station: Res<Station>,
    mut body: Single<(&mut Sprite, &mut Visibility), With<HeroBody>>,
) {
    let (sprite, visibility) = &mut *body;
    let r = &station.runner;
    // Run A, stand, run B, stand, by the distance run.
    let pose = if r.is_moving() {
        let along = r.position().x + r.position().y;
        [1, 0, 2, 0][((along.abs() / 4.0) as usize) % 4]
    } else {
        0
    };
    set_frame(sprite, facing_index(r.facing) * 3 + pose);
    let hidden = station.respawn.is_some() || r.crawl.is_some();
    visibility.set_if_neq(shown(!hidden));
}

/// The hunters where the pack has them, in the frame for what they're
/// doing; hidden in the ducts and as the maze clears. In a maze's last
/// Nodes they flicker.
#[allow(clippy::too_many_arguments)]
pub(super) fn draw_hunters(
    time: Res<Time>,
    tuning: Res<Tuning>,
    sprites: Res<Sprites>,
    station: Res<Station>,
    pack: Res<Pack>,
    surge: Option<Res<Surge>>,
    mut views: Query<(
        &HunterView,
        &mut HunterSheet,
        &mut Sprite,
        &mut Transform,
        &mut Visibility,
    )>,
) {
    let beat = (time.elapsed_secs() / STEP_SECONDS) as usize;
    let late = station.maze().nodes_left <= tuning.maze.hunters.last_nodes;
    let t = &tuning.maze;
    let ending = surge.is_some_and(|s| s.ending(t.surge.warn_seconds));
    for (view, mut drawn, mut sprite, mut transform, mut vis) in &mut views {
        let Some(h) = pack.hunters.get(view.0) else {
            continue;
        };
        let at = h.position();
        transform.translation.x = at.x;
        transform.translation.y = at.y;
        let (name, frame, turn) = surge_look(h, beat, ending);
        if drawn.0 != name {
            drawn.0 = name;
            *sprite = sprites.frame(name, CABINET, frame);
        }
        transform.rotation = turn;
        if name != sheet(h.kind) {
            set_frame(&mut sprite, frame);
            let visible = station.phase == Phase::Play;
            vis.set_if_neq(shown(visible));
            continue;
        }
        let facing = facing_index(h.facing());
        let walk = facing * 2 + beat % 2;
        let frame = match h.doing {
            Doing::Flare { .. } => 8,
            Doing::Charge { way } => 9 + facing_index(way),
            Doing::Daze { .. } => 13,
            Doing::Hunt { left } if left > t.skulk.hunt_seconds - CLIMB_SECONDS => {
                let climbed = (t.skulk.hunt_seconds - left) / CLIMB_SECONDS;
                8 + ((climbed * 3.0) as usize).min(2)
            }
            Doing::Wait | Doing::Door { .. } => facing * 2,
            _ => walk,
        };
        set_frame(&mut sprite, frame);
        let flicker = late && h.mode() == HunterMode::Out && beat.is_multiple_of(4);
        let alpha = if flicker { 0.6 } else { 1.0 };
        if sprite.color.alpha() != alpha {
            sprite.color = sprite.color.with_alpha(alpha);
        }
        let visible = h.mode() != HunterMode::InDucts && station.phase == Phase::Play;
        vis.set_if_neq(shown(visible));
    }
}

/// The strip: the maze's number and name, the Node counter (Volt and
/// pulsing near the end) and the Slam pips.
pub(super) fn draw_strip(
    time: Res<Time>,
    tuning: Res<Tuning>,
    station: Res<Station>,
    session: Res<Session>,
    mut name: Single<&mut PixelText, (With<StripName>, Without<StripNodes>)>,
    mut nodes: Single<&mut PixelText, (With<StripNodes>, Without<StripName>)>,
    mut pips: Query<(&SlamPip, &mut Sprite)>,
) {
    let maze = station.maze();
    let label = format!("{}-{} {}", session.stage + 1, station.index + 1, maze.name);
    if name.text != label {
        name.text = label;
    }
    let count = format!("NODES {:03}", maze.nodes_left);
    if nodes.text != count {
        nodes.text = count;
    }
    let near_end = maze.nodes_left > 0 && maze.nodes_left < tuning.maze.hunters.last_nodes;
    let want = if near_end {
        let pulse = 0.65 + 0.35 * (time.elapsed_secs() * 8.0).sin();
        color(DANGER).with_alpha(pulse)
    } else {
        color(BRIGHT)
    };
    if nodes.color != want {
        nodes.color = want;
    }
    for (pip, mut sprite) in &mut pips {
        set_frame(&mut sprite, usize::from(pip.0 >= station.slams_left));
    }
}

/// The wipe to the next deck: a curtain drops over the maze, and lifts off
/// its bottom once the next maze is in.
pub(super) fn draw_wipe(
    tuning: Res<Tuning>,
    station: Res<Station>,
    mut curtain: Single<(&mut Sprite, &mut Transform, &mut Visibility), With<Curtain>>,
) {
    let (sprite, transform, visibility) = &mut *curtain;
    let Phase::Wipe { left, .. } = station.phase else {
        visibility.set_if_neq(Visibility::Hidden);
        return;
    };
    let (w, h) = (COLS as f32 * TILE, ROWS as f32 * TILE);
    let total = tuning.maze.clear.wipe_seconds.max(f32::EPSILON);
    let f = (1.0 - left / total).clamp(0.0, 1.0);
    // First half: covering from the top. Second half: uncovering from the top.
    let (top, bottom) = if f < 0.5 {
        (h / 2.0, h / 2.0 - h * f * 2.0)
    } else {
        (h / 2.0 - h * (f - 0.5) * 2.0, -h / 2.0)
    };
    sprite.custom_size = Some(Vec2::new(w, (top - bottom).max(0.0)));
    transform.translation.y = (top + bottom) / 2.0;
    visibility.set_if_neq(Visibility::Inherited);
}

#[cfg(test)]
mod tests {
    use super::super::grid::tests::spec;
    use super::*;

    #[test]
    fn a_bulkhead_knows_its_bulkhead_neighbours() {
        let maze = Maze::parse(&spec(&["#", "#S.P#", "##=#", "##C#"])).unwrap();
        // (0, 1): the edge west, (0, 0) north and (0, 2) south are walls.
        assert_eq!(bulkhead_mask(&maze, IVec2::new(0, 1)), 1 | 4 | 8);
        // (2, 0) on the top edge: floor below it.
        assert_eq!(bulkhead_mask(&maze, IVec2::new(2, 0)), 1 | 2 | 8);
        // (1, 2): the start above, the door to the east.
        assert_eq!(bulkhead_mask(&maze, IVec2::new(1, 2)), 4 | 8);
    }

    #[test]
    fn sprite_files_count_facings_north_east_south_west() {
        let order: Vec<_> = [UP, RIGHT, DOWN, LEFT].map(facing_index).into();
        assert_eq!(order, vec![0, 1, 2, 3]);
    }
}
