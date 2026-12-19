//! The enemies and the Stir in play: the Bevy side of the brains in this
//! module's parent. One [`FieldEnemies`] holds the current Field's enemies;
//! the systems here move them, take the Jolt, bury them under cave-ins,
//! hit the Hero, send them home after a lost life, stir the Field and draw
//! them with the S4 sprites (`docs/cabinets/retired/3-tunneler.md`, "Sprites").

use bevy::prelude::*;

use super::stir::{speed_factor, stirred};
use super::{Enemies, Enemy, EnemyEvent, JoltHit, State, burial_blast, burial_points};
use crate::audio::{PlaySfx, Sfx};
use crate::cabinets::ScoreGained;
use crate::cabinets::tunneler::CABINET;
use crate::cabinets::tunneler::field::{
    COLS, EnemyKind, Field, ORIGIN, ROWS, TILE, Tile, cell_center,
};
use crate::cabinets::tunneler::hero::Digger;
use crate::cabinets::tunneler::palette::ICE;
use crate::cabinets::tunneler::underground::{CaveInFell, Jolted, Underground};
use crate::flow::Screen;
use crate::kit::combat::hero_invincible;
use crate::kit::{Blast, Hero, HeroStruck, Spark, StageRestarted};
use crate::sprites::Sprites;
use crate::tuning::Tuning;

/// Draw order: puddles on the floor, enemies under the Hero (z 5).
const PUDDLE_Z: f32 = 2.0;
const ENEMY_Z: f32 = 4.0;
const OVERLAY_Z: f32 = 4.5;
/// Frames per second of the crawl and shimmer loops.
const CRAWL_FPS: f32 = 6.0;
/// Frames per second of the four-frame crawl (`c3_creep` and the rest).
const STEP_FPS: f32 = 10.0;
/// Frames per second of an enemy's idle while it stands still.
const IDLE_FPS: f32 = 1.5;
/// Frames per second of a Sleeper breathing in the soil.
const BREATH_FPS: f32 = 1.0;
/// Seconds the Stir's pulse runs round the Field's edge.
const PULSE_SECONDS: f32 = 1.2;
/// Seconds a puddle blinks for before it dries.
const PUDDLE_BLINK_SECONDS: f32 = 1.0;

/// The current Field's enemies.
#[derive(Resource)]
pub struct FieldEnemies {
    pub enemies: Enemies,
    /// The Field they belong to (`Underground::index`).
    pub field: usize,
    /// The Field has stirred.
    pub stirred: bool,
    /// Which cells were open after the last frame, to spot what the Hero dug.
    open: Vec<bool>,
    /// The Hero's cell last frame, to see it move.
    hero: IVec2,
}

impl FieldEnemies {
    pub fn new(field: &Field, index: usize) -> Self {
        Self {
            enemies: Enemies::from_field(field),
            field: index,
            stirred: false,
            open: open_cells(field),
            hero: field.entry,
        }
    }
}

fn open_cells(field: &Field) -> Vec<bool> {
    Field::cells().map(|at| field.is_open(at)).collect()
}

fn index(at: IVec2) -> usize {
    (at.y * COLS + at.x) as usize
}

/// Every enemy drawn: keyed by its den, which is unique in a Field.
#[derive(Component)]
pub struct EnemyView(pub IVec2);

/// The stun stars over an enemy.
#[derive(Component)]
pub struct StunView;

/// A seam enemy's bulge in the tunnel it is about to come out into.
#[derive(Component)]
pub struct BulgeView(pub IVec2);

#[derive(Component)]
pub struct PuddleView(pub IVec2);

/// An enemy's puff on its way back to the den, or a short-lived effect.
#[derive(Component)]
pub struct Fleeting(pub f32);

/// One side of the Stir's pulse.
#[derive(Component)]
pub struct StirPulse(pub f32);

/// New Field, new enemies: after a pan the roster is rebuilt from the dens.
pub(in crate::cabinets::tunneler) fn follow_field(
    under: Res<Underground>,
    mut roster: ResMut<FieldEnemies>,
) {
    if under.pan.is_none() && roster.field != under.index {
        *roster = FieldEnemies::new(&under.field, under.index);
    }
}

/// Wakes what the Hero dug, moves every enemy and stirs the Field.
#[allow(clippy::too_many_arguments)]
/// Seconds between seam ripple sounds while an enemy is in a seam.
const RIPPLE_SECONDS: f32 = 0.6;

pub(in crate::cabinets::tunneler) fn run_enemies(
    time: Res<Time>,
    tuning: Res<Tuning>,
    mut under: ResMut<Underground>,
    mut roster: ResMut<FieldEnemies>,
    hero: Single<&Digger, With<Hero>>,
    mut sfx: MessageWriter<PlaySfx>,
    mut spark: MessageWriter<Spark>,
    mut commands: Commands,
    mut ripple: Local<f32>,
) {
    if under.pan.is_some() || under.leaving || roster.field != under.index {
        return;
    }
    let t = &tuning.tunneler;
    let roster = &mut *roster;
    let mut events = Vec::new();

    // Cells the Hero opened since the last frame.
    for at in Field::cells() {
        if !roster.open[index(at)] && under.field.is_open(at) {
            events.extend(roster.enemies.dug(at, t));
        }
    }

    if !roster.stirred && stirred(under.seconds, &t.field) {
        roster.stirred = true;
        events.extend(roster.enemies.stir(t));
        sfx.write(PlaySfx(Sfx::Stir));
        spawn_pulse(&mut commands);
    }

    let cell = hero.cell;
    let moved = cell != roster.hero || hero.target.is_some();
    roster.hero = cell;
    let speed = speed_factor(under.seconds, &t.field);
    let dt = time.delta_secs();
    events.extend(
        roster
            .enemies
            .tick(&mut under.field, cell, moved, speed, dt, t),
    );
    roster.open = open_cells(&under.field);

    // A faint ripple while anything moves in a seam.
    *ripple -= dt;
    let in_seam = roster.enemies.list.iter().any(|e| e.in_seam(&under.field));
    if in_seam && *ripple <= 0.0 {
        *ripple = RIPPLE_SECONDS;
        sfx.write(PlaySfx(Sfx::SeamRipple));
    }

    for event in events {
        let sound = match event {
            EnemyEvent::Woke(_) => Sfx::SleeperWake,
            EnemyEvent::Bulge(_) => Sfx::Surface,
            EnemyEvent::Puddle(_) => Sfx::SeeperDrip,
            EnemyEvent::Bored(_) => continue,
            EnemyEvent::StrutKnocked(strut) => {
                spark.write(Spark {
                    at: cell_center(strut),
                });
                sfx.write(PlaySfx(Sfx::Rumble));
                Sfx::StrutKnock
            }
        };
        sfx.write(PlaySfx(sound));
    }
}

/// The Jolt stuns the first enemy in reach, or sparks off an Auger's drill
/// or a seam. Reads what [`super::super::hero::drive`] sent this frame.
pub(in crate::cabinets::tunneler) fn take_jolts(
    tuning: Res<Tuning>,
    under: Res<Underground>,
    mut roster: ResMut<FieldEnemies>,
    mut jolted: MessageReader<Jolted>,
    mut spark: MessageWriter<Spark>,
    mut sfx: MessageWriter<PlaySfx>,
) {
    let t = &tuning.tunneler;
    for jolt in jolted.read() {
        let mut cells = jolt.cells.clone();
        // The arc stops at a solid tile; a seam there still takes the hit
        // (as a spark) if an enemy is in it.
        let count = ((t.jolt.reach + TILE / 2.0) / TILE).floor() as usize;
        if cells.len() < count {
            let stop = jolt.from + jolt.facing * (cells.len() as i32 + 1);
            if under.field.tile(stop) == Tile::Seam {
                cells.push(stop);
            }
        }
        match roster.enemies.jolt(&cells, jolt.facing, &under.field, t) {
            Some(JoltHit::Stunned(i)) => {
                spark.write(Spark {
                    at: roster.enemies.list[i].position(),
                });
                sfx.write(PlaySfx(Sfx::Stun));
            }
            Some(JoltHit::Spark(i)) => {
                spark.write(Spark {
                    at: roster.enemies.list[i].position(),
                });
                sfx.write(PlaySfx(Sfx::ShellPing));
            }
            // A Jolt that takes nothing sparks at its arc's end.
            None if !jolt.took_strut => {
                spark.write(Spark { at: jolt.arc_end });
            }
            None => {}
        }
    }
}

/// A span fell in: whatever it buried is gone, and pays by the crowd.
pub(in crate::cabinets::tunneler) fn bury_enemies(
    tuning: Res<Tuning>,
    under: Res<Underground>,
    mut roster: ResMut<FieldEnemies>,
    mut fell: MessageReader<CaveInFell>,
    mut score: MessageWriter<ScoreGained>,
    mut blast: MessageWriter<Blast>,
    mut sfx: MessageWriter<PlaySfx>,
) {
    for cave in fell.read() {
        let cave = super::CaveIn {
            cells: cave.cells.clone(),
        };
        let gone: Vec<(Vec2, EnemyKind)> = roster
            .enemies
            .list
            .iter()
            .filter(|e| e.buried_by(&cave.cells, &under.field))
            .map(|e| (e.position(), e.kind))
            .collect();
        let buried = roster.enemies.bury(&cave, &under.field);
        if buried.is_empty() {
            continue;
        }
        score.write(ScoreGained(burial_points(&buried, &tuning.tunneler)));
        sfx.write(PlaySfx(Sfx::Bury));
        // Each blast is sized by what its enemy paid, so a crowd goes up big.
        for (at, kind) in gone {
            blast.write(Blast {
                at,
                size: burial_blast(kind, buried.len(), &tuning),
            });
        }
    }
}

/// Touching a harmful enemy or a puddle costs a life (the kit decides what
/// follows: the Ward, the hit-stop, the restart).
pub(in crate::cabinets::tunneler) fn hit_the_hero(
    tuning: Res<Tuning>,
    demo: Option<Res<crate::demo::Demo>>,
    under: Res<Underground>,
    roster: Res<FieldEnemies>,
    hero: Single<&Transform, With<Hero>>,
    mut struck: MessageWriter<HeroStruck>,
) {
    // A demo's Hero is never hit, as in the kit's contacts.
    if under.pan.is_some() || hero_invincible(&tuning) || demo.is_some() {
        return;
    }
    if roster.field != under.index {
        return;
    }
    let t = &tuning.tunneler;
    let at = hero.translation.truncate();
    let hero_box = Vec2::from(t.hero.hitbox);
    let puddle_reach = (hero_box + Vec2::from(t.enemies.seeper.puddle_size)) / 2.0;
    let in_puddle = under.field.puddles.iter().any(|p| {
        let gap = (cell_center(p.at) - at).abs();
        gap.x < puddle_reach.x && gap.y < puddle_reach.y
    });
    if in_puddle || roster.enemies.touching(&under.field, at, hero_box, t) {
        struck.write(HeroStruck { from: None });
    }
}

/// After a lost life every living enemy goes home in a puff.
pub(in crate::cabinets::tunneler) fn send_home(
    mut commands: Commands,
    tuning: Res<Tuning>,
    sprites: Res<Sprites>,
    mut restarted: MessageReader<StageRestarted>,
    mut roster: ResMut<FieldEnemies>,
) {
    if restarted.read().last().is_none() {
        return;
    }
    for e in &roster.enemies.list {
        if !e.in_soil() {
            puff(&mut commands, &sprites, e.position());
            puff(&mut commands, &sprites, cell_center(e.den));
        }
    }
    roster.enemies.send_home(&tuning.tunneler);
}

fn puff(commands: &mut Commands, sprites: &Sprites, at: Vec2) {
    commands.spawn((
        Fleeting(0.3),
        sprites.sprite("c3_puff", CABINET),
        Transform::from_xyz(at.x, at.y, OVERLAY_Z),
        DespawnOnExit(Screen::Playing),
    ));
}

/// The Stir's pulse: an Ice line round the Field's edge.
fn spawn_pulse(commands: &mut Commands) {
    let (w, h) = (COLS as f32 * TILE, ROWS as f32 * TILE);
    let mid = ORIGIN + Vec2::new(w / 2.0, -h / 2.0);
    for (offset, size) in [
        (Vec2::new(0.0, h / 2.0), Vec2::new(w, 2.0)),
        (Vec2::new(0.0, -h / 2.0), Vec2::new(w, 2.0)),
        (Vec2::new(-w / 2.0, 0.0), Vec2::new(2.0, h)),
        (Vec2::new(w / 2.0, 0.0), Vec2::new(2.0, h)),
    ] {
        let at = mid + offset;
        commands.spawn((
            StirPulse(PULSE_SECONDS),
            Sprite::from_color(ICE, size),
            Transform::from_xyz(at.x, at.y, 7.0),
            DespawnOnExit(Screen::Playing),
        ));
    }
}

/// Fades the Stir's pulse and the puffs.
pub(in crate::cabinets::tunneler) fn fade_effects(
    mut commands: Commands,
    time: Res<Time>,
    mut pulses: Query<(Entity, &mut StirPulse, &mut Sprite)>,
    mut puffs: Query<(Entity, &mut Fleeting, &mut Sprite), Without<StirPulse>>,
) {
    let dt = time.delta_secs();
    for (e, mut pulse, mut sprite) in &mut pulses {
        pulse.0 -= dt;
        if pulse.0 <= 0.0 {
            commands.entity(e).despawn();
            continue;
        }
        // Three beats, fading.
        let beat = ((pulse.0 / PULSE_SECONDS) * 3.0).fract();
        sprite.color = ICE.with_alpha(beat * pulse.0 / PULSE_SECONDS);
    }
    for (e, mut puff, mut sprite) in &mut puffs {
        puff.0 -= dt;
        if puff.0 <= 0.0 {
            commands.entity(e).despawn();
            continue;
        }
        if let Some(atlas) = &mut sprite.texture_atlas {
            atlas.index = ((0.3 - puff.0) / 0.1).floor().clamp(0.0, 2.0) as usize;
        }
    }
}

/// The sprite and frame an enemy shows now (`docs/cabinets/retired/3-tunneler.md`,
/// "Sprites"). Each awake enemy has a two-frame idle while it stands still
/// (waiting in its den, or sealed off) and a four-frame crawl while it moves.
pub(in crate::cabinets::tunneler) fn look(
    e: &Enemy,
    field: &Field,
    clock: f32,
) -> (&'static str, usize) {
    if e.in_seam(field) {
        return ("c3_ripple", (clock * CRAWL_FPS) as usize % 3);
    }
    let stride = if e.target.is_some() {
        2 + (clock * STEP_FPS) as usize % 4
    } else {
        (clock * IDLE_FPS) as usize % 2
    };
    let stunned = matches!(e.state, State::Stunned { .. });
    match e.kind {
        EnemyKind::Creep => ("c3_creep", if stunned { 6 } else { stride }),
        EnemyKind::Seeper => {
            let dripping = e.until_puddle == 1 && e.target.is_some() && e.progress > 0.6;
            let frame = if stunned {
                7
            } else if dripping {
                6
            } else {
                stride
            };
            ("c3_seeper", frame)
        }
        EnemyKind::Auger => ("c3_auger", if stunned { 6 } else { stride }),
        EnemyKind::Sleeper => {
            let frame = match e.state {
                State::Asleep => (clock * BREATH_FPS) as usize % 2,
                State::Waking { .. } => 2,
                State::Stunned { .. } => 9,
                _ => 3 + stride,
            };
            ("c3_sleeper", frame)
        }
    }
}

/// Draws the enemies, their stun stars and bulges, and the puddles.
#[allow(clippy::too_many_arguments, clippy::type_complexity)]
pub(in crate::cabinets::tunneler) fn draw_enemies(
    mut commands: Commands,
    time: Res<Time>,
    sprites: Res<Sprites>,
    under: Res<Underground>,
    roster: Res<FieldEnemies>,
    mut views: Query<
        (
            Entity,
            &EnemyView,
            &mut Sprite,
            &mut Transform,
            &mut Visibility,
        ),
        (Without<PuddleView>, Without<BulgeView>, Without<StunView>),
    >,
    mut stuns: Query<
        (&ChildOf, &mut Visibility),
        (With<StunView>, Without<EnemyView>, Without<BulgeView>),
    >,
    bulges: Query<(Entity, &BulgeView)>,
    mut puddles: Query<
        (Entity, &PuddleView, &mut Visibility),
        (Without<EnemyView>, Without<StunView>),
    >,
) {
    let clock = time.elapsed_secs();
    let hidden = under.pan.is_some() || roster.field != under.index;
    let list = &roster.enemies.list;

    for (entity, view, mut sprite, mut transform, mut visibility) in &mut views {
        let Some(e) = list.iter().find(|e| e.den == view.0) else {
            commands.entity(entity).despawn();
            continue;
        };
        let (name, frame) = look(e, &under.field, clock);
        let fresh = sprites.frame(name, CABINET, frame);
        if sprite.image != fresh.image {
            *sprite = fresh;
        } else if let Some(atlas) = &mut sprite.texture_atlas {
            atlas.index = frame;
        }
        let at = e.position();
        transform.translation.x = at.x;
        transform.translation.y = at.y;
        // Movers face right; mirror for left, a quarter turn for up and down.
        let ripple = name == "c3_ripple";
        sprite.flip_x = !ripple && e.facing.x < 0;
        transform.rotation = match (ripple, e.facing.y) {
            (false, 1) => Quat::from_rotation_z(-std::f32::consts::FRAC_PI_2),
            (false, -1) => Quat::from_rotation_z(std::f32::consts::FRAC_PI_2),
            _ => Quat::IDENTITY,
        };
        // A stunned enemy flashes.
        let flashing =
            matches!(e.state, State::Stunned { .. }) && ((clock * 12.0) as usize).is_multiple_of(2);
        *visibility = if hidden || flashing {
            Visibility::Hidden
        } else {
            Visibility::Inherited
        };
        for (parent, mut v) in &mut stuns {
            if parent.parent() == entity {
                *v = if !hidden && matches!(e.state, State::Stunned { .. }) {
                    Visibility::Visible
                } else {
                    Visibility::Hidden
                };
            }
        }
    }
    for e in list {
        if views.iter().any(|(_, v, ..)| v.0 == e.den) {
            continue;
        }
        let at = e.position();
        commands.spawn((
            EnemyView(e.den),
            sprites.sprite("c3_creep", CABINET),
            Transform::from_xyz(at.x, at.y, ENEMY_Z),
            Visibility::Hidden,
            DespawnOnExit(Screen::Playing),
            children![(
                StunView,
                crate::sprites::SpriteAnimation::looping([0, 1], 0.15),
                sprites.sprite("c3_stun", CABINET),
                Transform::from_xyz(0.0, 9.0, 0.1),
                Visibility::Hidden,
            )],
        ));
    }

    // Bulges where seam enemies are about to come out.
    let wanted: Vec<IVec2> = if hidden {
        Vec::new()
    } else {
        list.iter()
            .filter_map(|e| match e.state {
                State::Surfacing { to, .. } => Some(to),
                _ => None,
            })
            .collect()
    };
    for (entity, view) in &bulges {
        if !wanted.contains(&view.0) {
            commands.entity(entity).despawn();
        }
    }
    for at in wanted {
        if !bulges.iter().any(|(_, v)| v.0 == at) {
            let c = cell_center(at);
            commands.spawn((
                BulgeView(at),
                crate::sprites::SpriteAnimation::once([0, 1], 0.2),
                sprites.sprite("c3_bulge", CABINET),
                Transform::from_xyz(c.x, c.y, OVERLAY_Z),
                DespawnOnExit(Screen::Playing),
            ));
        }
    }

    // Puddles, blinking for their last second.
    for (entity, view, mut visibility) in &mut puddles {
        match under.field.puddle_at(view.0) {
            Some(p) if !hidden => {
                let blink =
                    p.left < PUDDLE_BLINK_SECONDS && ((clock * 10.0) as usize).is_multiple_of(2);
                *visibility = if blink {
                    Visibility::Hidden
                } else {
                    Visibility::Inherited
                };
            }
            _ => commands.entity(entity).despawn(),
        }
    }
    if !hidden {
        for p in &under.field.puddles {
            if !puddles.iter().any(|(_, v, _)| v.0 == p.at) {
                let c = cell_center(p.at);
                commands.spawn((
                    PuddleView(p.at),
                    crate::sprites::SpriteAnimation::looping([0, 1], 0.4),
                    sprites.sprite("c3_puddle", CABINET),
                    Transform::from_xyz(c.x, c.y, PUDDLE_Z),
                    DespawnOnExit(Screen::Playing),
                ));
            }
        }
    }
}

/// The enemies' tiles, for the autopilot's Jolts.
pub fn enemy_tiles(roster: Option<&FieldEnemies>, field: &Field) -> Vec<IVec2> {
    roster
        .map(|r| {
            r.enemies
                .list
                .iter()
                .filter(|e| e.harmful(field) || matches!(e.state, State::Stunned { .. }))
                .map(Enemy::tile)
                .collect()
        })
        .unwrap_or_default()
}
