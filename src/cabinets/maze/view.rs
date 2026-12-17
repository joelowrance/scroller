//! Drawing the maze with slice F1's sprites (`docs/cabinets/2-maze.md`,
//! "Screen" and "Art"): the autotiled bulkheads and the floors, Nodes and
//! the Coil, the closing tiles, the Hero, the hunters, the maze strip under
//! the maze with its Pressure lamps, the Pressure banner and flash, the
//! clear's flash and the wipe.
//!
//! Each sprite file's header gives its frame order; the `frame` helpers
//! below follow them.

use bevy::prelude::*;

use super::CABINET;
use super::chain::Chain;
use super::grid::{self, COLS, DOWN, LEFT, Maze, RIGHT, ROWS, TILE, Tile, UP, cell_center};
use super::hunters::{Doing, HunterMode, Pack};
use super::pressure::{BANNERS, Closing};
use super::station::{Phase, Station};
use crate::flow::Screen;
use crate::font::{Align, PixelText, text_at};
use crate::kit::{Hero, HitStop, Hitbox, Invulnerable, Layer, Shield};
use crate::run::Session;
use crate::sprites::Sprites;
use crate::sprites::palette::{BACKDROP, BRIGHT, DANGER, FILL, PALETTES, WARM};
use crate::tuning::Tuning;

/// The maze strip's centre line, under the maze.
const STRIP_Y: f32 = -114.0;
/// The maze is under the hunters, the Hero, the wipe's curtain and the
/// strip.
const MAZE_Z: f32 = 1.0;
const HUNTER_Z: f32 = 4.0;
const HERO_Z: f32 = 5.0;
const CURTAIN_Z: f32 = 8.0;
/// `c2_hero`'s firing frames start here, one per facing.
const FIRING_FRAMES: usize = 14;
/// The Pressure banner sits over the maze and its hunters.
const BANNER_Z: f32 = 7.0;
/// The Pressure banner's Dusk band, pixels high.
const BANNER_BAND: f32 = 22.0;
/// The Pressure lamps' x in the strip, one per step.
const LAMP_X: [f32; 3] = [40.0, 48.0, 56.0];
/// The Pressure flash's Ember over the bulkheads, as an alpha.
const PRESSURE_FLASH_ALPHA: f32 = 0.55;
/// Closing tiles blink this many times a second.
const BLINK_HZ: f32 = 8.0;
/// Seconds a frame of a seal slamming or the floor falling shows.
const CLOSE_FRAME_SECONDS: f32 = 0.06;
/// Seconds a frame of the walk and glow cycles shows.
const STEP_SECONDS: f32 = 0.15;
/// Under this many Nodes left the strip's counter turns Volt and pulses
/// (doc: "Screen").
const NEAR_END_NODES: u32 = 20;
/// The Chain's place in the strip: right of the Node counter, left of the
/// Arc pip (doc: "Screen").
const CHAIN_X: f32 = 112.0;
/// The Chain's bar, under its digits at the strip's bottom edge.
const CHAIN_BAR_Y: f32 = -119.5;
const CHAIN_BAR_WIDTH: f32 = 14.0;
/// The Chain's digits pop to double size this long on a step up (doc:
/// "Juice").
const CHAIN_POP_SECONDS: f32 = 0.15;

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

/// The sprite sheet a hunter is drawn from now: its own, or the spark of
/// a killed one.
#[derive(Component)]
pub struct HunterSheet(pub &'static str);

/// A bulkhead's Foam plate, shown on the beats of a clear's flash.
#[derive(Component)]
pub struct FlashPlate;

#[derive(Component)]
pub struct NodeView(pub IVec2);

/// A hunter, by its place in the [`Pack`].
#[derive(Component)]
pub struct HunterView(pub usize);

/// The Hero's drawn body, hidden while it waits to respawn (the kit's
/// blink owns the Hero entity's own visibility).
#[derive(Component)]
pub struct HeroBody;

#[derive(Component)]
pub struct StripName;

#[derive(Component)]
pub struct StripNodes;

/// The Chain's multiplier in the strip, and how long it stays popped.
#[derive(Component, Default)]
pub struct StripChain {
    shown: u32,
    pop: f32,
}

/// The Chain's draining bar.
#[derive(Component)]
pub struct StripChainBar;

#[derive(Component)]
pub struct Curtain;

/// A closing tile's seal or cracked floor, drawn over its floor.
#[derive(Component)]
pub struct ClosingView {
    pub cell: IVec2,
    /// The first frame of its set: the seal's corridor half (0 east-west,
    /// 8 north-south), or 0 for Stage 2's falling floor.
    pub base: usize,
    pub falls: bool,
}

/// A Pressure lamp in the strip, by its step (1 to 3).
#[derive(Component)]
pub struct PressureLamp(pub usize);

/// The Pressure banner's band and word.
#[derive(Component)]
pub struct BannerBand;

#[derive(Component)]
pub struct BannerWord;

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
    for (k, x) in LAMP_X.into_iter().enumerate() {
        commands.spawn((
            PressureLamp(k + 1),
            sprites.frame("c2_strip_lamp", CABINET, 0),
            Transform::from_xyz(x, STRIP_Y, 1.0),
            DespawnOnExit(Screen::Playing),
        ));
    }
    commands.spawn((
        BannerBand,
        Sprite::from_color(color(BACKDROP), Vec2::new(COLS as f32 * TILE, BANNER_BAND)),
        Transform::from_xyz(0.0, 0.0, BANNER_Z),
        Visibility::Hidden,
        DespawnOnExit(Screen::Playing),
    ));
    commands.spawn((
        BannerWord,
        text_at(PixelText::new("", color(WARM)), 0.0, 0.0, 2),
        Visibility::Hidden,
        DespawnOnExit(Screen::Playing),
    ));
    commands.spawn((
        StripChain::default(),
        text_at(PixelText::new("", color(FILL)), CHAIN_X, STRIP_Y, 1),
        DespawnOnExit(Screen::Playing),
    ));
    commands.spawn((
        StripChainBar,
        Sprite::from_color(color(WARM), Vec2::new(CHAIN_BAR_WIDTH, 1.0)),
        Transform::from_xyz(CHAIN_X, CHAIN_BAR_Y, 10.0),
        Visibility::Hidden,
        DespawnOnExit(Screen::Playing),
    ));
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
    Node(IVec2),
    Closing(ClosingView),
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
                part(frame("c2_bulkhead", set * 16 + mask), c, 0.0);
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
            Tile::Floor | Tile::Closed => {
                part(frame("c2_floor", floor), c, 0.0);
            }
        }
        if maze.closes_at(cell).is_some() {
            let falls = stage >= 1;
            let across = maze.tile(cell + UP) != Tile::Wall;
            let base = if !falls && across { 8 } else { 0 };
            let (name, first) = if falls {
                ("c2_fall", 0)
            } else {
                ("c2_shutter", base)
            };
            let e = part(frame(name, first), c, 0.15);
            marks.push((e, Mark::Closing(ClosingView { cell, base, falls })));
        }
        if maze.has_node(cell) {
            marks.push((part(frame("c2_node", 0), c, 0.2), Mark::Node(cell)));
        }
    }
    for (e, mark) in marks {
        let mut e = commands.entity(e);
        match mark {
            Mark::Flash => e.insert((FlashPlate, Visibility::Hidden)),
            Mark::Node(at) => e.insert(NodeView(at)),
            Mark::Closing(view) => {
                // Stage 2's cracked floor looks like floor until it blinks.
                let vis = shown(!view.falls);
                e.insert((view, vis))
            }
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
}

/// Every hunter in the pack gets a view, including the ones a Pressure
/// step sends out mid-maze.
pub(super) fn spawn_hunter_views(
    mut commands: Commands,
    sprites: Res<Sprites>,
    pack: Res<Pack>,
    views: Query<&HunterView>,
) {
    let have: Vec<usize> = views.iter().map(|v| v.0).collect();
    for (i, h) in pack.hunters.iter().enumerate() {
        if have.contains(&i) {
            continue;
        }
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

/// How a hunter looks: killed, it is the spark, running home or forming
/// again in the Coil; otherwise its own sheet.
fn look(mode: HunterMode, kind: grid::HunterKind, beat: usize) -> (&'static str, usize) {
    match mode {
        HunterMode::Killed | HunterMode::Spent => ("c2_earth_spark", beat % 3),
        _ => (sheet(kind), 0),
    }
}

fn sheet(kind: grid::HunterKind) -> &'static str {
    match kind {
        grid::HunterKind::Hob => "c2_hob",
        grid::HunterKind::Warden => "c2_warden",
        grid::HunterKind::Skulk => "c2_skulk",
        grid::HunterKind::Mite => "c2_mite",
    }
}

/// Nodes glow and go out, and the bulkheads flash Foam at a clear.
pub(super) fn sync_maze(
    time: Res<Time>,
    station: Res<Station>,
    tuning: Res<Tuning>,
    mut nodes: Query<(&NodeView, &mut Sprite, &mut Visibility), Without<FlashPlate>>,
    mut plates: Query<(&mut Sprite, &mut Visibility), (With<FlashPlate>, Without<NodeView>)>,
) {
    let maze = station.maze();
    let beat = (time.elapsed_secs() / STEP_SECONDS) as usize;
    for (node, mut sprite, mut vis) in &mut nodes {
        vis.set_if_neq(shown(maze.has_node(node.0)));
        set_frame(&mut sprite, (beat + (node.0.x + node.0.y) as usize) / 3 % 2);
    }
    // The clear's Foam flash, or a Pressure step's Ember one.
    let (flash, tint) = match station.phase {
        Phase::Flash { left } => {
            let total = tuning.maze.clear.flash_seconds.max(f32::EPSILON);
            let on = (((1.0 - left / total) * 6.0) as u32).is_multiple_of(2);
            (on, color(BRIGHT))
        }
        Phase::Done => (true, color(BRIGHT)),
        Phase::Play if station.pressure.flash > 0.0 => {
            let total = tuning.maze.pressure.flash_seconds.max(f32::EPSILON);
            let alpha = PRESSURE_FLASH_ALPHA * station.pressure.flash / total;
            (true, color(WARM).with_alpha(alpha))
        }
        _ => (false, color(BRIGHT)),
    };
    for (mut sprite, mut vis) in &mut plates {
        if sprite.color != tint {
            sprite.color = tint;
        }
        vis.set_if_neq(shown(flash));
    }
}

/// The frame a closing tile shows, or `None` when it is hidden (Stage 2's
/// floor before its blink): a seal is open, blinks its Ember lamp, then
/// slams shut; the cracked floor blinks Ember and Clay, falls, and is a
/// hole.
pub fn closing_frame(view: &ClosingView, state: Closing, now: f32) -> Option<usize> {
    let blink = ((now * BLINK_HZ) as u32).is_multiple_of(2);
    let base = view.base;
    let frame = match (view.falls, state) {
        (false, Closing::Open) => base,
        (false, Closing::Warn { .. } | Closing::Held) => base + if blink { 4 } else { 0 },
        (false, Closing::Closed { age }) => {
            base + 1 + ((age / CLOSE_FRAME_SECONDS) as usize).min(2)
        }
        (true, Closing::Open) => return None,
        (true, Closing::Warn { .. } | Closing::Held) => usize::from(!blink),
        (true, Closing::Closed { age }) => 2 + ((age / CLOSE_FRAME_SECONDS) as usize).min(2),
    };
    Some(frame)
}

/// The closing tiles as the Pressure has them.
pub(super) fn draw_closing(
    time: Res<Time>,
    station: Res<Station>,
    mut views: Query<(&ClosingView, &mut Sprite, &mut Visibility)>,
) {
    let now = time.elapsed_secs();
    for (view, mut sprite, mut vis) in &mut views {
        let Some(state) = station.pressure.at(view.cell) else {
            continue;
        };
        match closing_frame(view, state, now) {
            Some(frame) => {
                set_frame(&mut sprite, frame);
                vis.set_if_neq(Visibility::Inherited);
            }
            None => {
                vis.set_if_neq(Visibility::Hidden);
            }
        }
    }
}

/// The Pressure banner (ALARM, LOCKDOWN, MELTDOWN) across the middle of the
/// maze, and the strip's lamps, one lit per step reached.
#[allow(clippy::type_complexity)]
pub(super) fn draw_pressure(
    station: Res<Station>,
    mut band: Single<&mut Visibility, (With<BannerBand>, Without<BannerWord>)>,
    mut word: Single<(&mut PixelText, &mut Visibility), (With<BannerWord>, Without<BannerBand>)>,
    mut lamps: Query<(&PressureLamp, &mut Sprite)>,
) {
    let banner = station
        .pressure
        .banner
        .filter(|_| station.phase == Phase::Play);
    band.set_if_neq(shown(banner.is_some()));
    let (text, vis) = &mut *word;
    vis.set_if_neq(shown(banner.is_some()));
    if let Some((step, _)) = banner {
        let want = BANNERS[step - 1];
        if text.text != want {
            text.text = want.into();
        }
    }
    for (lamp, mut sprite) in &mut lamps {
        set_frame(&mut sprite, usize::from(station.pressure.step >= lamp.0));
    }
}

/// The Hero faces the way it runs and runs through its frames, or thrusts
/// its lance while the Arc's bolt shows; it is hidden while it waits to
/// respawn.
pub(super) fn draw_hero(
    station: Res<Station>,
    arc: Option<Res<super::arc::Arc>>,
    mut body: Single<(&mut Sprite, &mut Visibility), With<HeroBody>>,
) {
    let (sprite, visibility) = &mut *body;
    let r = &station.runner;
    visibility.set_if_neq(shown(station.respawn.is_none()));
    // Firing: the lance thrust out the way the bolt goes, while it shows.
    if let Some(bolt) = arc.as_ref().and_then(|a| a.bolt.as_ref()) {
        set_frame(sprite, FIRING_FRAMES + facing_index(bolt.way));
        return;
    }
    // Run A, stand, run B, stand, by the distance run.
    let pose = if r.is_moving() {
        let along = r.position().x + r.position().y;
        [1, 0, 2, 0][((along.abs() / 4.0) as usize) % 4]
    } else {
        0
    };
    set_frame(sprite, facing_index(r.facing) * 3 + pose);
}

/// The hunters where the pack has them, in the frame for what they're
/// doing; hidden as the maze clears.
pub(super) fn draw_hunters(
    time: Res<Time>,
    sprites: Res<Sprites>,
    station: Res<Station>,
    pack: Res<Pack>,
    mut views: Query<(
        &HunterView,
        &mut HunterSheet,
        &mut Sprite,
        &mut Transform,
        &mut Visibility,
    )>,
) {
    let beat = (time.elapsed_secs() / STEP_SECONDS) as usize;
    let visible = shown(station.phase == Phase::Play);
    for (view, mut drawn, mut sprite, mut transform, mut vis) in &mut views {
        let Some(h) = pack.hunters.get(view.0) else {
            continue;
        };
        let at = h.position();
        transform.translation.x = at.x;
        transform.translation.y = at.y;
        let (name, frame) = look(h.mode(), h.kind, beat);
        if drawn.0 != name {
            drawn.0 = name;
            *sprite = sprites.frame(name, CABINET, frame);
        }
        vis.set_if_neq(if h.mode() == HunterMode::Spent {
            Visibility::Hidden
        } else {
            visible
        });
        if name != sheet(h.kind) {
            set_frame(&mut sprite, frame);
            continue;
        }
        let facing = facing_index(h.facing());
        let walk = facing * 2 + beat % 2;
        let frame = match h.doing {
            Doing::Flare { .. } => 8,
            Doing::Charge { way } => 9 + facing_index(way),
            Doing::Daze { .. } => 13,
            Doing::Wait | Doing::Door { .. } => facing * 2,
            _ => walk,
        };
        set_frame(&mut sprite, frame);
    }
}

/// The strip: the maze's number and name, the Node counter (Volt and
/// pulsing near the end).
pub(super) fn draw_strip(
    time: Res<Time>,
    station: Res<Station>,
    session: Res<Session>,
    mut name: Single<&mut PixelText, (With<StripName>, Without<StripNodes>)>,
    mut nodes: Single<&mut PixelText, (With<StripNodes>, Without<StripName>)>,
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
    let near_end = maze.nodes_left > 0 && maze.nodes_left < NEAR_END_NODES;
    let want = if near_end {
        let pulse = 0.65 + 0.35 * (time.elapsed_secs() * 8.0).sin();
        color(DANGER).with_alpha(pulse)
    } else {
        color(BRIGHT)
    };
    if nodes.color != want {
        nodes.color = want;
    }
}

/// The Chain in the strip: "X4" in Ember with its draining bar, or Steel
/// with no bar at ×1; the digits pop bigger as it steps up.
pub(super) fn draw_chain(
    time: Res<Time>,
    tuning: Res<Tuning>,
    chain: Res<Chain>,
    mut text: Single<(&mut PixelText, &mut StripChain, &mut Transform), Without<StripChainBar>>,
    mut bar: Single<(&mut Sprite, &mut Transform, &mut Visibility), With<StripChainBar>>,
) {
    let (text, state, transform) = &mut *text;
    let m = chain.multiplier();
    if m > state.shown {
        state.pop = CHAIN_POP_SECONDS;
    }
    state.shown = m;
    state.pop = (state.pop - time.delta_secs()).max(0.0);
    let label = format!("X{m}");
    if text.text != label {
        text.text = label;
    }
    let want = color(if m > 1 { WARM } else { FILL });
    if text.color != want {
        text.color = want;
    }
    let scale = if state.pop > 0.0 { 2.0 } else { 1.0 };
    if transform.scale.x != scale {
        transform.scale = Vec3::splat(scale);
    }
    let (sprite, bar_at, visibility) = &mut *bar;
    let left = chain.window_left(&tuning.maze.chain);
    let width = (CHAIN_BAR_WIDTH * left).round();
    visibility.set_if_neq(shown(m > 1 && width > 0.0));
    sprite.custom_size = Some(Vec2::new(width, 1.0));
    // Drains toward its left end.
    bar_at.translation.x = CHAIN_X - (CHAIN_BAR_WIDTH - width) / 2.0;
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
