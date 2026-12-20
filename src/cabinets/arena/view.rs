//! Drawing the arena (`docs/cabinets/3-arena.md`, "Screen", "Palette" and
//! "Art") with slice F's sprites: the tiles, the cage and its lamp, the
//! Breaches glowing, the Hero facing its aim, the enemies, the darts, the
//! Wren's wreck burning, the arena strip
//! (name, surge pips, enemy counter), score pop-ups, the surge's wall
//! flash and LAST SURGE banner, "CLEAR" with the arrow over the pad, and
//! the cage ride's wipe.

use bevy::prelude::*;

use super::CABINET;
use super::enemies::tether::WireState;
use super::enemies::{Enemy, Mind, plodder};
use super::grid::{self, COLS, Kind, Layout, ROWS, TILE, Tile, cell_center};
use super::play::{Arena, Happened};
use super::sim::{Event, Phase, Sim};
use crate::flow::Screen;
use crate::font::{Align, PixelText, text_at};
use crate::kit::{Hero, HitStop, Hitbox, Invulnerable, Layer};
use crate::run::Session;
use crate::sprites::Sprites;
use crate::sprites::palette::{ACCENT, BACKDROP, BRIGHT, DANGER, FILL, PALETTES, WARM};
use crate::tuning::Tuning;

/// The arena strip's centre line, under the arena.
const STRIP_Y: f32 = -114.0;
const ARENA_Z: f32 = 1.0;
const CAGE_Z: f32 = 1.5;
const ENEMY_Z: f32 = 4.0;
const WIRE_Z: f32 = 3.5;
const DART_Z: f32 = 4.5;
const GLOB_Z: f32 = 4.6;
/// `c3_wire` is tiled along a wire this many pixels apart.
const WIRE_STEP: f32 = 4.0;
/// `c3_wire`'s frames: two dotted warning frames, then live.
const WIRE_LIVE: usize = 2;
/// How long a Spitter shows its spit frame after spitting, seconds.
const SPIT_SHOWN: f32 = 0.15;
const HERO_Z: f32 = 5.0;
const BANNER_Z: f32 = 7.0;
const CURTAIN_Z: f32 = 8.0;
const POP_UP_Z: f32 = 9.0;
const CROSSHAIR_Z: f32 = 9.5;
/// The mouse's crosshair: each arm's length, pixels.
const CROSSHAIR: f32 = 5.0;
/// The LAST SURGE banner's Umber band, pixels high.
const BANNER_BAND: f32 = 22.0;
/// The first surge pip's x in the strip, and the gap between pips.
const PIP_X: f32 = -44.0;
const PIP_GAP: f32 = 6.0;
/// The enemy counter's icon and digits in the strip.
const COUNTER_ICON_X: f32 = -4.0;
const COUNTER_X: f32 = 4.0;
/// Under this many enemies left the counter turns Ember and pulses.
const NEAR_END_ENEMIES: u32 = 4;
/// Glowing Breaches and the near-end counter blink this many times a
/// second.
const BLINK_HZ: f32 = 8.0;
/// A pop-up rises this many pixels while it shows.
const POP_UP_RISE: f32 = 8.0;
/// The arrow over the pad bobs this far, this many times a second.
const ARROW_BOB: f32 = 2.0;
const ARROW_HZ: f32 = 3.0;
/// The cage's frame, pixels square.
const CAGE: f32 = 24.0;
/// Walk cycles (the Hero's step, enemies' walk) run this many frames a
/// second; the darts shimmer and the wreck's fire flickers at their own.
const WALK_FPS: f32 = 8.0;
const SHIMMER_FPS: f32 = 12.0;
const FLAME_FPS: f32 = 10.0;
/// `c3_floor` and `c3_flame`'s frame counts, and the Lurcher's walk.
const FLOOR_FRAMES: usize = 6;
const FLAME_FRAMES: usize = 3;
const WALK_FRAMES: usize = 4;
/// `c3_reeler`'s frame while it drags a Stray.
const REELER_HOOKED: usize = 4;
/// Where `c3_flame` burns on the wreck's tail, from the wreck's middle.
const FLAME_AT: Vec2 = Vec2::new(-16.0, 1.0);
/// `c3_cage`'s frames: shut and riding (lamp Sprout), open while the wave
/// runs (lamp Ice), open once it's clear (lamp Sprout).
const CAGE_RIDING: usize = 1;
const CAGE_WAVE: usize = 2;
const CAGE_CLEAR: usize = 3;
/// `c3_breach`'s frames: shut, glowing (two, blinking), open.
const BREACH_SHUT: usize = 0;
const BREACH_GLOW: usize = 1;
const BREACH_OPEN: usize = 3;
/// `c3_cover`'s frames: Stage 1's two spoil heaps, then Stage 2's crate
/// and Iron root.
const COVER_STAGE_2: usize = 2;

fn color(role: u8) -> Color {
    PALETTES[CABINET].color(role)
}

fn shown(on: bool) -> Visibility {
    if on {
        Visibility::Inherited
    } else {
        Visibility::Hidden
    }
}

fn blink_on(elapsed: f32) -> bool {
    ((elapsed * BLINK_HZ * 2.0) as u32).is_multiple_of(2)
}

/// Frame `n` of a cycle of `frames` running at `fps`.
fn cycle(elapsed: f32, fps: f32, frames: usize) -> usize {
    (elapsed * fps) as usize % frames
}

fn set_frame(sprite: &mut Sprite, frame: usize) {
    if let Some(atlas) = sprite.texture_atlas.as_mut()
        && atlas.index != frame
    {
        atlas.index = frame;
    }
}

/// The sprite each kind of enemy is drawn with.
fn enemy_sprite(kind: Kind) -> &'static str {
    match kind {
        Kind::Lurcher => "c3_lurcher",
        Kind::Reeler => "c3_reeler",
        Kind::Skitter => "c3_skitter",
        Kind::Spitter => "c3_spitter",
        Kind::Plodder => "c3_plodder",
        Kind::Tether => "c3_tether",
    }
}

/// An enemy's frame in its sprite (the doc's Art table): `walk` is where
/// its walk cycle is (0–3). A Skitter shows its dash frames while it
/// dashes and its pause frame while paused or dazed; a Spitter walks,
/// swells (two frames) and shows its spit frame just after spitting; a
/// Plodder walks, cracked from 3 hits left; a Tether's cap shows its
/// wire's state (`wired` while its partner stands).
pub(super) fn enemy_frame(
    enemy: &Enemy,
    walk: usize,
    wired: bool,
    wires: WireState,
    t: &Tuning,
) -> usize {
    match enemy.mind {
        Mind::Skitter(s) if s.dashing => walk % 2,
        Mind::Skitter(_) => 2,
        Mind::Spitter(s) => {
            let warn = t.arena.spitter.warn_seconds.max(1e-3);
            match s.swell {
                Some(left) if left > warn / 2.0 => 2,
                Some(_) => 3,
                None if s.reload > t.arena.spitter.reload_seconds - SPIT_SHOWN => 4,
                None => walk % 2,
            }
        }
        Mind::Tether(_) => match (wired, wires) {
            (true, WireState::Warning) => 1,
            (true, WireState::Live) => 2,
            _ => 0,
        },
        Mind::Plain if enemy.kind == Kind::Plodder && plodder::cracked(enemy) => 4 + walk % 2,
        Mind::Plain if enemy.hooked.is_some() => REELER_HOOKED,
        Mind::Plain => walk % WALK_FRAMES,
    }
}

/// `c3_hero_top`'s facing for an aim (y up): 0 north, then clockwise in
/// eighths.
pub(super) fn hero_facing(aim: Vec2) -> usize {
    let eighths = aim.x.atan2(aim.y) / std::f32::consts::FRAC_PI_4;
    (eighths.round() as i32).rem_euclid(8) as usize
}

/// A rock tile's frame in `c3_rock`: the mask of its neighbours that
/// aren't rock (N=1 E=2 S=4 W=8). Wall Breaches count as rock, and so does
/// everything off the grid, so the pit's edge has no lit rim.
pub(super) fn rock_mask(is_rock: impl Fn(IVec2) -> bool, cell: IVec2) -> usize {
    [grid::UP, grid::RIGHT_WAY, grid::DOWN, grid::LEFT_WAY]
        .iter()
        .enumerate()
        .filter(|(_, way)| !is_rock(cell + **way))
        .map(|(bit, _)| 1 << bit)
        .sum()
}

/// Each floor tile's frame in `c3_floor`, picked by position, never the
/// same three in a row along a row or a column.
pub(super) fn floor_frames() -> Vec<usize> {
    let at = |x: i32, y: i32| (y * COLS + x) as usize;
    let mut picks = vec![0; (COLS * ROWS) as usize];
    for cell in grid::cells() {
        let (x, y) = (cell.x, cell.y);
        let mut pick = ((x * 7 + y * 13 + x * y * 3) as usize) % FLOOR_FRAMES;
        for _ in 0..FLOOR_FRAMES {
            let row = x >= 2 && picks[at(x - 1, y)] == pick && picks[at(x - 2, y)] == pick;
            let col = y >= 2 && picks[at(x, y - 1)] == pick && picks[at(x, y - 2)] == pick;
            if !row && !col {
                break;
            }
            pick = (pick + 1) % FLOOR_FRAMES;
        }
        picks[at(x, y)] = pick;
    }
    picks
}

/// The timers the view's juice runs on.
#[derive(Resource, Default)]
pub struct Juice {
    /// Seconds left of the walls' Ice flash.
    pub wall_flash: f32,
    /// Seconds left of the LAST SURGE banner.
    pub last_surge: f32,
    /// Seconds left of "CLEAR".
    pub clear: f32,
    /// Seconds since the Stage began, for blinking.
    pub elapsed: f32,
    walls_lit: bool,
}

/// The drawn arena, by its index in the Stage.
#[derive(Component)]
pub struct ArenaRoot(pub usize);

/// A rock tile by its `c3_rock` frame, which flashes Ice as a surge is
/// announced.
#[derive(Component)]
pub struct RockView(pub usize);

/// A Breach's crack, by its index.
#[derive(Component)]
pub struct BreachView(pub usize);

/// The cage: its lamp Ice while the wave runs, Sprout once it's clear, and
/// its gate shut for the ride.
#[derive(Component)]
pub struct CageView;

/// The Wren's wreck, and the fire on its tail.
#[derive(Component)]
pub struct WreckView;

#[derive(Component)]
pub struct FlameView;

#[derive(Component)]
pub struct HeroBody;

/// An enemy, by its id in the sim.
#[derive(Component)]
pub struct EnemyView {
    pub id: u32,
    /// Drawn as its white silhouette while it flashes from a hit.
    flashing: bool,
}

#[derive(Component)]
pub struct DartView;

/// A Spitter's glob.
#[derive(Component)]
pub struct GlobView;

/// One `c3_wire` segment of a Tether pair's wire.
#[derive(Component)]
pub struct WireView;

#[derive(Component)]
pub struct StripName;

#[derive(Component)]
pub struct StripCount;

/// A surge pip in the strip, by its surge.
#[derive(Component)]
pub struct SurgePip(pub usize);

/// A score pop-up: seconds left, and where it started.
#[derive(Component)]
pub struct PopUp {
    left: f32,
    total: f32,
    from: Vec2,
}

/// A pop-up of `text` in colour `role`, rising from `at` for `seconds`.
fn pop_up(commands: &mut Commands, text: String, role: u8, at: Vec2, seconds: f32) {
    commands.spawn((
        PopUp {
            left: seconds,
            total: seconds.max(1e-3),
            from: at,
        },
        text_at(PixelText::new(text, color(role)), at.x, at.y, 1),
        DespawnOnExit(Screen::Playing),
    ));
}

#[derive(Component)]
pub struct BannerBand;

#[derive(Component)]
pub struct BannerWord;

#[derive(Component)]
pub struct ClearWord;

#[derive(Component)]
pub struct PadArrow;

#[derive(Component)]
pub struct Curtain;

/// The mouse's Ember crosshair, shown while the mouse owns the aim.
#[derive(Component)]
pub struct Crosshair;

/// Spawns the Hero (with the kit's parts), the strip, the banners and the
/// ride's curtain; the arena itself is drawn by [`rebuild`].
pub fn spawn_view(commands: &mut Commands, sprites: &Sprites, sim: &Sim, tuning: &Tuning) {
    let t = &tuning.arena.hero;
    let at = sim.hero.pos;
    commands
        .spawn((
            Transform::from_xyz(at.x, at.y, HERO_Z),
            Visibility::default(),
            (Hero, Layer::Hero),
            Hitbox::new(t.hitbox.0, t.hitbox.1),
            Invulnerable(0.0),
            HitStop(t.hit_stop_seconds),
            DespawnOnExit(Screen::Playing),
        ))
        .with_children(|hero| {
            hero.spawn((
                HeroBody,
                sprites.frame("c3_hero_top", CABINET, hero_facing(sim.hero.aiming) * 2),
                Transform::default(),
                Visibility::Inherited,
            ));
        });

    let screen = DespawnOnExit(Screen::Playing);
    commands.spawn((
        StripName,
        text_at(
            PixelText::new("", color(FILL)).aligned(Align::Left),
            -154.0,
            STRIP_Y,
            1,
        ),
        screen.clone(),
    ));
    commands.spawn((
        StripCount,
        text_at(
            PixelText::new("", color(BRIGHT)).aligned(Align::Left),
            COUNTER_X,
            STRIP_Y,
            1,
        ),
        screen.clone(),
    ));
    commands.spawn((
        BannerWord,
        text_at(PixelText::new("", color(WARM)), 0.0, 0.0, 2),
        Visibility::Hidden,
        screen.clone(),
    ));
    commands.spawn((
        ClearWord,
        text_at(PixelText::new("CLEAR", color(BRIGHT)), 0.0, 24.0, 2),
        Visibility::Hidden,
        screen.clone(),
    ));
    commands.spawn((
        PadArrow,
        text_at(PixelText::new("V", color(WARM)), 0.0, 0.0, 1),
        Visibility::Hidden,
        screen.clone(),
    ));
    // The enemy counter's icon: a small enemy hull with Ice eyes.
    commands.spawn((
        sprites.sprite("c3_strip_enemy", CABINET),
        Transform::from_xyz(COUNTER_ICON_X, STRIP_Y, 10.0),
        DespawnOnExit(Screen::Playing),
    ));
    commands.spawn((
        BannerBand,
        Sprite::from_color(color(BACKDROP), Vec2::new(COLS as f32 * TILE, BANNER_BAND)),
        Transform::from_xyz(0.0, 0.0, BANNER_Z),
        Visibility::Hidden,
        DespawnOnExit(Screen::Playing),
    ));
    commands
        .spawn((
            Crosshair,
            Sprite::from_color(color(WARM), Vec2::new(CROSSHAIR, 1.0)),
            Transform::from_xyz(0.0, 0.0, CROSSHAIR_Z),
            Visibility::Hidden,
            DespawnOnExit(Screen::Playing),
        ))
        .with_child((
            Sprite::from_color(color(WARM), Vec2::new(1.0, CROSSHAIR)),
            Transform::from_xyz(0.0, 0.0, 0.01),
        ));
    commands.spawn((
        Curtain,
        Sprite::from_color(color(BACKDROP), Vec2::ZERO),
        Transform::from_xyz(0.0, 0.0, CURTAIN_Z),
        Visibility::Hidden,
        DespawnOnExit(Screen::Playing),
    ));
}

/// Draws an arena of Stage `stage` (its tiles, the wreck and the cage) as
/// children of `root`, where play puts them relative to it. The 2 → 3
/// Transition draws arena 1-1 this way too, so the two match.
pub fn draw_layout(
    commands: &mut Commands,
    sprites: &Sprites,
    layout: &Layout,
    stage: usize,
    root: Entity,
) {
    let mut part = |sprite: Sprite, at: Vec2, z: f32| -> Entity {
        commands
            .spawn((sprite, Transform::from_xyz(at.x, at.y, z), ChildOf(root)))
            .id()
    };
    let frame = |name: &str, f: usize| sprites.frame(name, CABINET, f);
    let is_rock = |cell: IVec2| matches!(layout.tile(cell), Tile::Rock | Tile::WallBreach);
    let breach_of = |cell: IVec2| layout.breaches.iter().position(|b| b.tiles.contains(&cell));
    let floors = floor_frames();
    let mut rocks = Vec::new();
    let mut cracks = Vec::new();
    let mut wreck: Option<(Vec2, Vec2)> = None;
    for cell in grid::cells() {
        let c = cell_center(cell);
        let tile = layout.tile(cell);
        let floor = frame("c3_floor", floors[(cell.y * COLS + cell.x) as usize]);
        match tile {
            Tile::Rock | Tile::WallBreach => {
                let mask = rock_mask(is_rock, cell);
                rocks.push((part(frame("c3_rock", mask), c, 0.0), mask));
            }
            _ => {
                part(floor, c, 0.0);
            }
        }
        match tile {
            Tile::Cover => {
                let heap = ((cell.x + cell.y) % 2) as usize;
                let f = if stage == 0 {
                    heap
                } else {
                    COVER_STAGE_2 + heap
                };
                part(frame("c3_cover", f), c, 0.1);
            }
            Tile::Wreck => {
                let (lo, hi) = wreck.unwrap_or((c, c));
                wreck = Some((lo.min(c), hi.max(c)));
            }
            Tile::WallBreach | Tile::FloorBreach => {
                if let Some(b) = breach_of(cell) {
                    cracks.push((part(frame("c3_breach", BREACH_SHUT), c, 0.2), b));
                }
            }
            _ => {}
        }
    }
    let wreck = wreck.map(|(lo, hi)| {
        let middle = ((lo + hi) / 2.0).round();
        (
            part(frame("c3_wreck_top", 0), middle, 0.3),
            part(frame("c3_flame", 0), middle + FLAME_AT, 0.4),
        )
    });
    let cage = part(
        frame("c3_cage", CAGE_WAVE),
        layout.pad_center(),
        CAGE_Z - ARENA_Z,
    );
    commands.entity(cage).insert(CageView);
    if let Some((w, f)) = wreck {
        commands.entity(w).insert(WreckView);
        commands.entity(f).insert(FlameView);
    }
    for (e, mask) in rocks {
        commands.entity(e).insert(RockView(mask));
    }
    for (e, b) in cracks {
        commands.entity(e).insert(BreachView(b));
    }
}

/// Draws the current arena and its strip pips whenever it changes (at the
/// Stage start and half way through each ride).
pub(super) fn rebuild(
    mut commands: Commands,
    sprites: Res<Sprites>,
    session: Res<Session>,
    arena: Res<Arena>,
    roots: Query<(Entity, &ArenaRoot)>,
    pips: Query<Entity, With<SurgePip>>,
    enemies: Query<Entity, Or<(With<EnemyView>, With<GlobView>, With<WireView>)>>,
) {
    let sim = &arena.0;
    if roots.iter().any(|(_, r)| r.0 == sim.index) {
        return;
    }
    for (e, _) in &roots {
        commands.entity(e).despawn();
    }
    for e in pips.iter().chain(&enemies) {
        commands.entity(e).despawn();
    }
    let root = commands
        .spawn((
            ArenaRoot(sim.index),
            Transform::from_xyz(0.0, 0.0, ARENA_Z),
            Visibility::default(),
            DespawnOnExit(Screen::Playing),
        ))
        .id();
    draw_layout(&mut commands, &sprites, sim.layout(), session.stage, root);
    for k in 0..sim.layout().surges.len() {
        commands.spawn((
            SurgePip(k),
            sprites.frame("c3_strip_surge", CABINET, 0),
            Transform::from_xyz(PIP_X + PIP_GAP * k as f32, STRIP_Y, 10.0),
            DespawnOnExit(Screen::Playing),
        ));
    }
}

/// The walls flash Ice for a surge, Breaches glow while they warn and
/// open while they let enemies out, the cage's lamp turns Sprout at the
/// clear and its gate shuts for the ride, and the wreck burns.
#[allow(clippy::type_complexity)]
pub(super) fn draw_arena(
    sprites: Res<Sprites>,
    arena: Res<Arena>,
    mut juice: ResMut<Juice>,
    mut rocks: Query<(&RockView, &mut Sprite), Without<BreachView>>,
    mut cracks: Query<(&BreachView, &mut Sprite), Without<RockView>>,
    mut others: Query<
        (&mut Sprite, Has<CageView>, Has<WreckView>),
        (
            Or<(With<CageView>, With<WreckView>, With<FlameView>)>,
            Without<RockView>,
            Without<BreachView>,
        ),
    >,
    fresh: Query<(), Added<RockView>>,
) {
    let sim = &arena.0;
    let lit = juice.wall_flash > 0.0;
    if lit != juice.walls_lit || !fresh.is_empty() {
        juice.walls_lit = lit;
        for (rock, mut s) in &mut rocks {
            *s = if lit {
                sprites.shadow("c3_rock", rock.0, color(DANGER))
            } else {
                sprites.frame("c3_rock", CABINET, rock.0)
            };
        }
    }
    let blink = blink_on(juice.elapsed);
    for (b, mut s) in &mut cracks {
        let frame = match sim.wave.breaches.get(b.0) {
            Some(st) if st.glowing() => BREACH_GLOW + usize::from(!blink),
            Some(st) if !st.queue.is_empty() => BREACH_OPEN,
            _ => BREACH_SHUT,
        };
        set_frame(&mut s, frame);
    }
    let cage = match sim.phase {
        Phase::Play => CAGE_WAVE,
        Phase::Ride { .. } => CAGE_RIDING,
        _ => CAGE_CLEAR,
    };
    let flame = cycle(juice.elapsed, FLAME_FPS, FLAME_FRAMES);
    for (mut s, is_cage, is_wreck) in &mut others {
        let frame = if is_cage {
            cage
        } else if is_wreck {
            flame % 2
        } else {
            flame
        };
        set_frame(&mut s, frame);
    }
}

/// The Hero faces its aim and steps while it moves; it's hidden while it
/// waits to respawn and while it rides the cage.
pub(super) fn draw_hero(
    arena: Res<Arena>,
    juice: Res<Juice>,
    mut body: Query<(&mut Visibility, &mut Sprite), With<HeroBody>>,
) {
    let sim = &arena.0;
    let step = sim.hero.moving && cycle(juice.elapsed, WALK_FPS, 2) == 1;
    let frame = hero_facing(sim.hero.aiming) * 2 + usize::from(step);
    for (mut v, mut s) in &mut body {
        v.set_if_neq(shown(sim.hero_shown()));
        set_frame(&mut s, frame);
    }
}

/// Enemies walk facing the way they head (their sprites face right, so
/// they're mirrored heading left), show white for a moment when hit, and
/// grow as they climb out.
pub(super) fn draw_enemies(
    mut commands: Commands,
    sprites: Res<Sprites>,
    tuning: Res<Tuning>,
    arena: Res<Arena>,
    juice: Res<Juice>,
    mut views: Query<(Entity, &mut EnemyView, &mut Transform, &mut Sprite)>,
) {
    let sim = &arena.0;
    let t = &tuning.arena;
    for (e, view, ..) in &views {
        if !sim.enemies.iter().any(|x| x.id == view.id) {
            commands.entity(e).despawn();
        }
    }
    let (wires, wire_state) = sim.wires();
    for enemy in &sim.enemies {
        let grown = 1.0 - enemy.emerge / t.breach.emerge_seconds.max(1e-6) * 0.6;
        let at = enemy.pos.round().extend(ENEMY_Z);
        let name = enemy_sprite(enemy.kind);
        // Each enemy's walk starts at its own point in the cycle.
        let walk = (cycle(juice.elapsed, WALK_FPS, WALK_FRAMES) + enemy.id as usize) % WALK_FRAMES;
        let wired = wires
            .iter()
            .any(|w| w.from == enemy.pos || w.to == enemy.pos);
        let frame = enemy_frame(enemy, walk, wired, wire_state, &tuning);
        let flashing = enemy.flash > 0.0;
        // A pylon stands square; everything else faces the way it heads.
        let left = enemy.kind != Kind::Tether && enemy.facing.x < 0.0;
        if let Some((_, mut view, mut transform, mut s)) =
            views.iter_mut().find(|v| v.1.id == enemy.id)
        {
            transform.translation = at;
            transform.scale = Vec3::splat(grown);
            if flashing != view.flashing {
                view.flashing = flashing;
                *s = if flashing {
                    sprites.shadow(name, frame, color(BRIGHT))
                } else {
                    sprites.frame(name, CABINET, frame)
                };
            }
            set_frame(&mut s, frame);
            s.flip_x = left;
            continue;
        }
        let mut sprite = sprites.frame(name, CABINET, frame);
        sprite.flip_x = left;
        commands.spawn((
            EnemyView {
                id: enemy.id,
                flashing: false,
            },
            sprite,
            Transform::from_translation(at).with_scale(Vec3::splat(grown)),
            DespawnOnExit(Screen::Playing),
        ));
    }
}

/// Darts: Ember with a Foam core, shimmering.
pub(super) fn draw_darts(
    mut commands: Commands,
    sprites: Res<Sprites>,
    arena: Res<Arena>,
    juice: Res<Juice>,
    mut views: Query<(Entity, &mut Transform, &mut Sprite), With<DartView>>,
) {
    let darts = &arena.0.darts;
    let shimmer = cycle(juice.elapsed, SHIMMER_FPS, 2);
    let mut have = 0;
    for (i, (e, mut t, mut s)) in views.iter_mut().enumerate() {
        match darts.get(i) {
            Some(d) => {
                t.translation = d.pos.round().extend(DART_Z);
                set_frame(&mut s, (shimmer + i) % 2);
                have += 1;
            }
            None => commands.entity(e).despawn(),
        }
    }
    for d in darts.iter().skip(have) {
        commands.spawn((
            DartView,
            sprites.frame("c3_dart", CABINET, shimmer),
            Transform::from_translation(d.pos.round().extend(DART_Z)),
            DespawnOnExit(Screen::Playing),
        ));
    }
}

/// The Spitters' globs: Ice, two-frame.
pub(super) fn draw_globs(
    mut commands: Commands,
    sprites: Res<Sprites>,
    arena: Res<Arena>,
    juice: Res<Juice>,
    mut views: Query<(Entity, &mut Transform, &mut Sprite), With<GlobView>>,
) {
    let globs = &arena.0.globs;
    let shimmer = cycle(juice.elapsed, SHIMMER_FPS, 2);
    let mut have = 0;
    for (i, (e, mut t, mut s)) in views.iter_mut().enumerate() {
        match globs.get(i) {
            Some(g) => {
                t.translation = g.pos.round().extend(GLOB_Z);
                set_frame(&mut s, (shimmer + i) % 2);
                have += 1;
            }
            None => commands.entity(e).despawn(),
        }
    }
    for g in globs.iter().skip(have) {
        commands.spawn((
            GlobView,
            sprites.frame("c3_glob", CABINET, shimmer),
            Transform::from_translation(g.pos.round().extend(GLOB_Z)),
            DespawnOnExit(Screen::Playing),
        ));
    }
}

/// Where each `c3_wire` segment goes this frame, and its frame: none while
/// the wires are off, the dotted frames blinking while they warn, and the
/// live frame while live. Segments run between the pylons, not over them.
pub(super) fn wire_segments(sim: &Sim, blink: bool) -> Vec<(Vec2, usize)> {
    let (wires, state) = sim.wires();
    let frame = match state {
        WireState::Off => return Vec::new(),
        WireState::Warning => usize::from(blink),
        WireState::Live => WIRE_LIVE,
    };
    let clear = Kind::Tether.size().x / 2.0;
    let mut out = Vec::new();
    for w in wires {
        let along = w.to - w.from;
        let length = along.length();
        let Some(way) = along.try_normalize() else {
            continue;
        };
        let mut d = clear + WIRE_STEP / 2.0;
        while d <= length - clear - WIRE_STEP / 2.0 + 1e-3 {
            out.push(((w.from + way * d).round(), frame));
            d += WIRE_STEP;
        }
    }
    out
}

/// The Tethers' wires, `c3_wire` tiled from pylon to pylon.
pub(super) fn draw_wires(
    mut commands: Commands,
    sprites: Res<Sprites>,
    arena: Res<Arena>,
    juice: Res<Juice>,
    mut views: Query<(Entity, &mut Transform, &mut Sprite), With<WireView>>,
) {
    let segments = wire_segments(&arena.0, blink_on(juice.elapsed));
    let mut have = 0;
    for (i, (e, mut t, mut s)) in views.iter_mut().enumerate() {
        match segments.get(i) {
            Some(&(at, frame)) => {
                t.translation = at.extend(WIRE_Z);
                set_frame(&mut s, frame);
                have += 1;
            }
            None => commands.entity(e).despawn(),
        }
    }
    for &(at, frame) in segments.iter().skip(have) {
        commands.spawn((
            WireView,
            sprites.frame("c3_wire", CABINET, frame),
            Transform::from_translation(at.extend(WIRE_Z)),
            DespawnOnExit(Screen::Playing),
        ));
    }
}

/// The strip: the arena's number and name, the surge pips (Ice until the
/// surge has come, then Foam) and the enemy counter.
pub(super) fn draw_strip(
    session: Res<Session>,
    arena: Res<Arena>,
    juice: Res<Juice>,
    mut name: Single<&mut PixelText, (With<StripName>, Without<StripCount>)>,
    mut count: Single<(&mut PixelText, &mut Visibility), (With<StripCount>, Without<StripName>)>,
    mut pips: Query<(&SurgePip, &mut Sprite)>,
) {
    let sim = &arena.0;
    let label = format!(
        "{}-{} {}",
        session.stage + 1,
        sim.index + 1,
        sim.layout().name
    );
    if name.text != label {
        name.text = label;
    }
    let left = sim.enemies_left();
    let (text, vis) = &mut *count;
    let digits = format!("{left:02}");
    if text.text != digits {
        text.text = digits;
    }
    let near = left > 0 && left < NEAR_END_ENEMIES;
    let c = color(if near { WARM } else { BRIGHT });
    if text.color != c {
        text.color = c;
    }
    vis.set_if_neq(shown(!near || blink_on(juice.elapsed)));
    for (pip, mut s) in &mut pips {
        set_frame(&mut s, usize::from(pip.0 < sim.wave.started));
    }
}

/// Reads the sim's events: score pop-ups where enemies die, the walls'
/// flash and the LAST SURGE banner, and "CLEAR".
pub(super) fn spawn_pop_ups(
    mut commands: Commands,
    time: Res<Time>,
    tuning: Res<Tuning>,
    mut juice: ResMut<Juice>,
    mut happened: MessageReader<Happened>,
) {
    let t = &tuning.arena.juice;
    let dt = time.delta_secs();
    juice.elapsed += dt;
    juice.wall_flash = (juice.wall_flash - dt).max(0.0);
    juice.last_surge = (juice.last_surge - dt).max(0.0);
    juice.clear = (juice.clear - dt).max(0.0);
    for Happened(event) in happened.read() {
        match event {
            Event::Killed { at, score, .. } if *score > 0 => {
                pop_up(
                    &mut commands,
                    score.to_string(),
                    BRIGHT,
                    *at,
                    t.pop_up_seconds,
                );
            }
            Event::StraySaved { at, rescued, .. } => {
                let s = &tuning.arena.score;
                let points = s.stray + if *rescued { s.snatch_save } else { 0 };
                let at = *at + Vec2::Y * 8.0;
                pop_up(
                    &mut commands,
                    format!("+{points}"),
                    ACCENT,
                    at,
                    t.pop_up_seconds,
                );
            }
            Event::StrayLost { at, .. } => {
                pop_up(&mut commands, "LOST".into(), DANGER, *at, t.pop_up_seconds);
            }
            Event::AllSafe { at } => {
                let at = *at + Vec2::Y * 18.0;
                pop_up(
                    &mut commands,
                    "ALL SAFE".into(),
                    ACCENT,
                    at,
                    t.all_safe_seconds,
                );
            }
            Event::SurgeWarned { last, .. } => {
                juice.wall_flash = t.surge_flash_seconds;
                if *last {
                    juice.last_surge = t.last_surge_seconds;
                }
            }
            Event::WaveCleared { .. } => {
                juice.clear = tuning.arena.clear.banner_seconds;
                juice.last_surge = 0.0;
            }
            _ => {}
        }
    }
}

pub(super) fn run_pop_ups(
    mut commands: Commands,
    time: Res<Time>,
    mut pops: Query<(Entity, &mut PopUp, &mut Transform)>,
) {
    for (e, mut pop, mut t) in &mut pops {
        let total = pop.total;
        pop.left -= time.delta_secs();
        if pop.left <= 0.0 {
            commands.entity(e).despawn();
            continue;
        }
        let rise = (1.0 - pop.left / total) * POP_UP_RISE;
        t.translation.x = pop.from.x.round();
        t.translation.y = (pop.from.y + rise).round();
        t.translation.z = POP_UP_Z;
    }
}

/// LAST SURGE across the middle, "CLEAR" over the arena, and the Ember
/// arrow bobbing over the pad until the Hero steps on.
#[allow(clippy::type_complexity)]
pub(super) fn draw_banners(
    arena: Res<Arena>,
    juice: Res<Juice>,
    mut band: Single<
        &mut Visibility,
        (
            With<BannerBand>,
            Without<BannerWord>,
            Without<ClearWord>,
            Without<PadArrow>,
        ),
    >,
    mut word: Single<
        (&mut PixelText, &mut Visibility),
        (
            With<BannerWord>,
            Without<BannerBand>,
            Without<ClearWord>,
            Without<PadArrow>,
        ),
    >,
    mut clear: Single<
        &mut Visibility,
        (
            With<ClearWord>,
            Without<BannerBand>,
            Without<BannerWord>,
            Without<PadArrow>,
        ),
    >,
    mut arrow: Single<
        (&mut Transform, &mut Visibility),
        (
            With<PadArrow>,
            Without<BannerBand>,
            Without<BannerWord>,
            Without<ClearWord>,
        ),
    >,
) {
    let sim = &arena.0;
    let banner = juice.last_surge > 0.0;
    band.set_if_neq(shown(banner));
    let (text, vis) = &mut *word;
    if text.text != "LAST SURGE" {
        text.text = "LAST SURGE".into();
    }
    vis.set_if_neq(shown(banner));
    clear.set_if_neq(shown(juice.clear > 0.0));
    let (t, vis) = &mut *arrow;
    let waiting = matches!(sim.phase, Phase::Clear { .. });
    vis.set_if_neq(shown(waiting));
    let pad = sim.layout().pad_center();
    let bob = (juice.elapsed * ARROW_HZ * std::f32::consts::TAU).sin() * ARROW_BOB;
    t.translation.x = pad.x.round();
    t.translation.y = (pad.y + CAGE / 2.0 + 8.0 + bob).round();
}

/// The cage ride's wipe: an Umber curtain comes down over the arena, the
/// next arena swaps in under it, and it carries on down off the next.
pub(super) fn draw_curtain(
    tuning: Res<Tuning>,
    arena: Res<Arena>,
    mut curtain: Single<(&mut Sprite, &mut Transform, &mut Visibility), With<Curtain>>,
) {
    let (sprite, transform, vis) = &mut *curtain;
    let Phase::Ride { left, .. } = arena.0.phase else {
        vis.set_if_neq(Visibility::Hidden);
        return;
    };
    let total = tuning.arena.clear.ride_seconds.max(1e-3);
    let u = (1.0 - left / total).clamp(0.0, 1.0);
    let full = ROWS as f32 * TILE;
    let top = grid::TOP;
    // Its bottom edge comes down in the first half, its top edge in the
    // second.
    let (upper, lower) = if u < 0.5 {
        (top, top - full * u * 2.0)
    } else {
        (top - full * (u - 0.5) * 2.0, top - full)
    };
    sprite.custom_size = Some(Vec2::new(COLS as f32 * TILE, (upper - lower).max(0.0)));
    transform.translation.y = (upper + lower) / 2.0;
    vis.set_if_neq(Visibility::Inherited);
}

/// The Ember crosshair at the mouse cursor while the mouse owns the aim; it
/// hides when keys or a pad take the aim back.
pub(super) fn draw_crosshair(
    controls: Res<crate::input::Controls>,
    mut crosshair: Single<(&mut Transform, &mut Visibility), With<Crosshair>>,
) {
    let (t, vis) = &mut *crosshair;
    let Some(at) = controls.cursor() else {
        vis.set_if_neq(Visibility::Hidden);
        return;
    };
    t.translation.x = at.x.round();
    t.translation.y = at.y.round();
    vis.set_if_neq(Visibility::Inherited);
}
