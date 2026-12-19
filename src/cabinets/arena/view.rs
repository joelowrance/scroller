//! Drawing the arena (`docs/cabinets/3-arena.md`, "Screen" and
//! "Palette"), with placeholder boxes in the palette's roles until slice
//! F's sprites: the tiles, the cage and its lamp, the Breaches glowing, the
//! Hero with its visor on the aim, the enemies, the darts, the arena strip
//! (name, surge pips, enemy counter), score pop-ups, the surge's wall
//! flash and LAST SURGE banner, "CLEAR" with the arrow over the pad, and
//! the cage ride's wipe.

use bevy::prelude::*;

use super::CABINET;
use super::grid::{self, COLS, ROWS, TILE, Tile, cell_center};
use super::play::{Arena, Happened};
use super::sim::{Event, Phase, Sim};
use crate::flow::Screen;
use crate::font::{Align, PixelText, text_at};
use crate::kit::{Hero, HitStop, Hitbox, Invulnerable, Layer};
use crate::run::Session;
use crate::sprites::palette::{
    ACCENT, BACKDROP, BRIGHT, DANGER, EXTRA, FILL, PALETTES, SHADE, WARM,
};
use crate::tuning::Tuning;

/// The arena strip's centre line, under the arena.
const STRIP_Y: f32 = -114.0;
const ARENA_Z: f32 = 1.0;
const CAGE_Z: f32 = 1.5;
const ENEMY_Z: f32 = 4.0;
const EYE_Z: f32 = 4.3;
const DART_Z: f32 = 4.5;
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

/// A rock tile, which flashes Ice as a surge is announced.
#[derive(Component)]
pub struct RockView;

/// A Breach's crack, by its index.
#[derive(Component)]
pub struct BreachView(pub usize);

/// The cage's lamp: Ice while the wave runs, Sprout once it's clear.
#[derive(Component)]
pub struct LampView;

#[derive(Component)]
pub struct HeroBody;

#[derive(Component)]
pub struct HeroVisor;

/// An enemy, by its id in the sim, with its hull.
#[derive(Component)]
pub struct EnemyView {
    pub id: u32,
    body: Entity,
}

/// An enemy's eyes, by its id, drawn over its hull.
#[derive(Component)]
pub struct EnemyEye(pub u32);

#[derive(Component)]
pub struct DartView;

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
    from: Vec2,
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
pub fn spawn_view(commands: &mut Commands, sim: &Sim, tuning: &Tuning) {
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
                Sprite::from_color(color(BRIGHT), Vec2::splat(10.0)),
                Transform::default(),
                Visibility::Inherited,
            ))
            .with_children(|body| {
                body.spawn((
                    HeroVisor,
                    Sprite::from_color(color(ACCENT), Vec2::new(4.0, 4.0)),
                    Transform::from_xyz(0.0, 3.0, 0.1),
                ));
            });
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
    // The enemy counter's icon: a small enemy hull with an Ice eye.
    commands
        .spawn((
            Sprite::from_color(color(BRIGHT), Vec2::splat(6.0)),
            Transform::from_xyz(COUNTER_ICON_X, STRIP_Y, 10.0),
            DespawnOnExit(Screen::Playing),
        ))
        .with_children(|icon| {
            icon.spawn((
                Sprite::from_color(color(FILL), Vec2::splat(4.0)),
                Transform::from_xyz(0.0, 0.0, 0.1),
            ));
            icon.spawn((
                Sprite::from_color(color(DANGER), Vec2::new(2.0, 1.0)),
                Transform::from_xyz(0.0, 0.5, 0.2),
            ));
        });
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

/// Draws an arena's tiles and its cage as children of `root`.
fn draw_layout(commands: &mut Commands, sim: &Sim, root: Entity) {
    let layout = sim.layout();
    let mut part = |sprite: Sprite, at: Vec2, z: f32| -> Entity {
        commands
            .spawn((sprite, Transform::from_xyz(at.x, at.y, z), ChildOf(root)))
            .id()
    };
    let solid = |role: u8, size: Vec2| Sprite::from_color(color(role), size);
    let breach_of = |cell: IVec2| layout.breaches.iter().position(|b| b.tiles.contains(&cell));
    let mut rocks = Vec::new();
    let mut cracks = Vec::new();
    for cell in grid::cells() {
        let c = cell_center(cell);
        let tile = layout.tile(cell);
        // Bark grit scattered over the floor.
        let grit = (cell.x * 7 + cell.y * 13) % 5 == 0;
        match tile {
            Tile::Floor | Tile::Pad if grit => {
                let off = Vec2::new(
                    ((cell.x * 5) % 7) as f32 - 3.0,
                    ((cell.y * 3) % 7) as f32 - 3.0,
                );
                part(solid(SHADE, Vec2::splat(2.0)), c + off, 0.0);
            }
            Tile::Rock => {
                rocks.push(part(solid(SHADE, Vec2::splat(TILE)), c, 0.0));
                // Ochre lit edges on the top and left, where the rock
                // meets the open.
                if layout.tile(cell + grid::UP) != Tile::Rock && cell.y > 0 {
                    part(
                        solid(FILL, Vec2::new(TILE, 1.0)),
                        c + Vec2::new(0.0, 5.5),
                        0.1,
                    );
                }
                if layout.tile(cell + grid::LEFT_WAY) != Tile::Rock && cell.x > 0 {
                    part(
                        solid(FILL, Vec2::new(1.0, TILE)),
                        c + Vec2::new(-5.5, 0.0),
                        0.1,
                    );
                }
            }
            Tile::Cover => {
                part(solid(SHADE, Vec2::splat(TILE)), c, 0.0);
                part(
                    solid(FILL, Vec2::splat(TILE - 2.0)),
                    c + Vec2::new(-1.0, 1.0),
                    0.1,
                );
            }
            Tile::Wreck => {
                part(solid(EXTRA, Vec2::splat(TILE)), c, 0.0);
                if (cell.x + cell.y) % 2 == 0 {
                    part(solid(WARM, Vec2::new(3.0, 4.0)), c, 0.1);
                }
            }
            Tile::WallBreach | Tile::FloorBreach => {
                let base = if tile == Tile::WallBreach {
                    SHADE
                } else {
                    BACKDROP
                };
                part(solid(base, Vec2::splat(TILE)), c, 0.0);
                if let Some(b) = breach_of(cell) {
                    cracks.push((part(solid(BACKDROP, Vec2::splat(8.0)), c, 0.1), b));
                }
            }
            _ => {}
        }
    }
    let pad = layout.pad_center();
    part(solid(EXTRA, Vec2::splat(CAGE)), pad, CAGE_Z - ARENA_Z);
    part(
        solid(BACKDROP, Vec2::splat(CAGE - 4.0)),
        pad,
        CAGE_Z - ARENA_Z + 0.05,
    );
    let lamp = part(
        solid(DANGER, Vec2::splat(4.0)),
        pad + Vec2::new(0.0, CAGE / 2.0 - 2.0),
        CAGE_Z - ARENA_Z + 0.1,
    );
    commands.entity(lamp).insert(LampView);
    for e in rocks {
        commands.entity(e).insert(RockView);
    }
    for (e, b) in cracks {
        commands.entity(e).insert(BreachView(b));
    }
}

/// Draws the current arena and its strip pips whenever it changes (at the
/// Stage start and half way through each ride).
pub(super) fn rebuild(
    mut commands: Commands,
    arena: Res<Arena>,
    roots: Query<(Entity, &ArenaRoot)>,
    pips: Query<Entity, With<SurgePip>>,
    enemies: Query<Entity, Or<(With<EnemyView>, With<EnemyEye>)>>,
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
    draw_layout(&mut commands, sim, root);
    for k in 0..sim.layout().surges.len() {
        commands.spawn((
            SurgePip(k),
            Sprite::from_color(color(DANGER), Vec2::splat(4.0)),
            Transform::from_xyz(PIP_X + PIP_GAP * k as f32, STRIP_Y, 10.0),
            DespawnOnExit(Screen::Playing),
        ));
    }
}

/// The walls flash Ice for a surge, Breaches glow while they warn, and the
/// cage's lamp turns Sprout at the clear.
pub(super) fn draw_arena(
    arena: Res<Arena>,
    mut juice: ResMut<Juice>,
    mut rocks: Query<&mut Sprite, (With<RockView>, Without<BreachView>, Without<LampView>)>,
    mut cracks: Query<(&BreachView, &mut Sprite), (Without<RockView>, Without<LampView>)>,
    mut lamps: Query<&mut Sprite, (With<LampView>, Without<RockView>, Without<BreachView>)>,
    fresh: Query<(), Added<RockView>>,
) {
    let sim = &arena.0;
    let lit = juice.wall_flash > 0.0;
    if lit != juice.walls_lit || !fresh.is_empty() {
        juice.walls_lit = lit;
        let c = color(if lit { DANGER } else { SHADE });
        for mut s in &mut rocks {
            s.color = c;
        }
    }
    let blink = blink_on(juice.elapsed);
    for (b, mut s) in &mut cracks {
        let state = sim.wave.breaches.get(b.0);
        let role = match state {
            Some(st) if st.glowing() => {
                if blink {
                    DANGER
                } else {
                    BRIGHT
                }
            }
            Some(st) if !st.queue.is_empty() => DANGER,
            _ => BACKDROP,
        };
        s.color = color(role);
    }
    let clear = !matches!(sim.phase, Phase::Play);
    for mut s in &mut lamps {
        s.color = color(if clear { ACCENT } else { DANGER });
    }
}

/// The Hero's visor faces the aim; the Hero is hidden while it waits to
/// respawn and while it rides the cage.
pub(super) fn draw_hero(
    arena: Res<Arena>,
    mut body: Query<&mut Visibility, With<HeroBody>>,
    mut visor: Query<&mut Transform, With<HeroVisor>>,
) {
    let sim = &arena.0;
    for mut v in &mut body {
        v.set_if_neq(shown(sim.hero_shown()));
    }
    for mut t in &mut visor {
        let at = sim.hero.aiming * 3.0;
        t.translation.x = at.x.round();
        t.translation.y = at.y.round();
    }
}

/// Enemies: a Foam outline, an Ochre hull and Ice eyes looking where it
/// heads; white for a moment when hit, and growing as it climbs out.
pub(super) fn draw_enemies(
    mut commands: Commands,
    tuning: Res<Tuning>,
    arena: Res<Arena>,
    mut views: Query<(Entity, &EnemyView, &mut Transform), Without<EnemyEye>>,
    mut eyes: Query<(Entity, &EnemyEye, &mut Transform), Without<EnemyView>>,
    mut bodies: Query<&mut Sprite, (Without<EnemyView>, Without<EnemyEye>)>,
) {
    let sim = &arena.0;
    let t = &tuning.arena;
    let alive = |id: u32| sim.enemies.iter().any(|x| x.id == id);
    for (e, view, _) in &views {
        if !alive(view.id) {
            commands.entity(e).despawn();
        }
    }
    for (e, eye, _) in &eyes {
        if !alive(eye.0) {
            commands.entity(e).despawn();
        }
    }
    for enemy in &sim.enemies {
        let grown = 1.0 - enemy.emerge / t.breach.emerge_seconds.max(1e-6) * 0.6;
        let at = enemy.pos.round().extend(ENEMY_Z);
        let look = (enemy.pos + enemy.facing * 2.0 * grown).round();
        if let Some((_, view, mut transform)) = views.iter_mut().find(|v| v.1.id == enemy.id) {
            transform.translation = at;
            transform.scale = Vec3::splat(grown);
            if let Ok(mut s) = bodies.get_mut(view.body) {
                s.color = color(if enemy.flash > 0.0 { BRIGHT } else { FILL });
            }
            if let Some((_, _, mut eye)) = eyes.iter_mut().find(|v| v.1.0 == enemy.id) {
                eye.translation = look.extend(EYE_Z);
            }
            continue;
        }
        let size = enemy.kind.size();
        let body = commands
            .spawn((
                Sprite::from_color(color(FILL), size - Vec2::splat(2.0)),
                Transform::from_xyz(0.0, 0.0, 0.1),
            ))
            .id();
        commands
            .spawn((
                EnemyView { id: enemy.id, body },
                Sprite::from_color(color(BRIGHT), size),
                Transform::from_translation(at).with_scale(Vec3::splat(grown)),
                DespawnOnExit(Screen::Playing),
            ))
            .add_child(body);
        commands.spawn((
            EnemyEye(enemy.id),
            Sprite::from_color(color(DANGER), Vec2::new(4.0, 2.0)),
            Transform::from_translation(look.extend(EYE_Z)),
            DespawnOnExit(Screen::Playing),
        ));
    }
}

/// Darts: Ember with a Foam core.
pub(super) fn draw_darts(
    mut commands: Commands,
    arena: Res<Arena>,
    mut views: Query<(Entity, &mut Transform), With<DartView>>,
) {
    let darts = &arena.0.darts;
    let mut have = 0;
    for (i, (e, mut t)) in views.iter_mut().enumerate() {
        match darts.get(i) {
            Some(d) => {
                t.translation = d.pos.round().extend(DART_Z);
                have += 1;
            }
            None => commands.entity(e).despawn(),
        }
    }
    for d in darts.iter().skip(have) {
        commands
            .spawn((
                DartView,
                Sprite::from_color(color(WARM), Vec2::splat(4.0)),
                Transform::from_translation(d.pos.round().extend(DART_Z)),
                DespawnOnExit(Screen::Playing),
            ))
            .with_child((
                Sprite::from_color(color(BRIGHT), Vec2::splat(2.0)),
                Transform::from_xyz(0.0, 0.0, 0.1),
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
        s.color = color(if pip.0 < sim.wave.started {
            BRIGHT
        } else {
            DANGER
        });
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
                commands.spawn((
                    PopUp {
                        left: t.pop_up_seconds,
                        from: *at,
                    },
                    text_at(
                        PixelText::new(score.to_string(), color(BRIGHT)),
                        at.x,
                        at.y,
                        1,
                    ),
                    DespawnOnExit(Screen::Playing),
                ));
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
    tuning: Res<Tuning>,
    mut pops: Query<(Entity, &mut PopUp, &mut Transform)>,
) {
    let total = tuning.arena.juice.pop_up_seconds.max(1e-3);
    for (e, mut pop, mut t) in &mut pops {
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
