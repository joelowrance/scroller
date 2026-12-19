//! The Hero underground (`docs/cabinets/retired/3-tunneler.md`, "The Hero
//! underground"): grid movement and digging, Prop (A) and Jolt (B).
//!
//! [`Digger`] is the movement as plain data, so it is unit-tested; the
//! systems below feed it the controls (or the autopilot) and act on what it
//! reaches.

use bevy::prelude::*;
use bevy::sprite::Anchor;

use super::autopilot;
use super::field::{Axis, Field, Ground, TILE, cell_at, cell_center};
use super::power_ups::{Collected, PowerUps};
use super::tuning::{HeroTuning, TunnelerTuning};
use super::underground::{Jolted, Underground};
use crate::audio::{PlaySfx, Sfx};
use crate::cabinets::ScoreGained;
use crate::flow::Screen;
use crate::input::{Button, Controls};
use crate::kit::{Hero, HitStop, Hitbox, Invulnerable, Layer, MuzzleFlash, Shield, Spark};
use crate::sprites::{SpriteAnimation, Sprites};
use crate::tuning::Tuning;

/// Where the Hero is on the grid and what it is doing.
#[derive(Component, Clone, Debug, PartialEq)]
pub struct Digger {
    /// The cell it is in, or leaving.
    pub cell: IVec2,
    /// The cell it is moving into, if any.
    pub target: Option<IVec2>,
    /// How far from `cell` to `target`, 0 to 1.
    pub progress: f32,
    pub facing: IVec2,
    /// A perpendicular press waiting for the next tile centre, and how long
    /// it waits.
    buffered: Option<(IVec2, f32)>,
    /// Seconds left setting a prop (the Hero stands still).
    pub busy: f32,
    pub jolt_cooldown: f32,
}

impl Digger {
    pub fn at(cell: IVec2) -> Self {
        Self {
            cell,
            target: None,
            progress: 0.0,
            facing: IVec2::X,
            buffered: None,
            busy: 0.0,
            jolt_cooldown: 0.0,
        }
    }

    pub fn position(&self) -> Vec2 {
        let from = cell_center(self.cell);
        match self.target {
            Some(to) => from.lerp(cell_center(to), self.progress),
            None => from,
        }
    }

    pub fn at_centre(&self) -> bool {
        self.target.is_none()
    }

    /// One frame of movement toward `wish` (a grid step, or zero), asked
    /// again at each tile centre reached during the frame. `speed` gives
    /// pixels per second into a cell by its ground. Returns the cells the
    /// Hero arrived in, in order.
    pub fn advance(
        &mut self,
        field: &Field,
        mut wish_at: impl FnMut(&Digger) -> IVec2,
        dt: f32,
        speed: impl Fn(Ground) -> f32,
        t: &HeroTuning,
    ) -> Vec<IVec2> {
        let mut arrived = Vec::new();
        let mut wish = wish_at(self);
        self.jolt_cooldown = (self.jolt_cooldown - dt).max(0.0);
        if self.busy > 0.0 {
            self.busy = (self.busy - dt).max(0.0);
            return arrived;
        }
        if let Some((_, left)) = &mut self.buffered {
            *left -= dt;
            if *left <= 0.0 {
                self.buffered = None;
            }
        }
        if let Some(to) = self.target
            && wish != IVec2::ZERO
        {
            let moving = to - self.cell;
            if wish == -moving {
                // Turning back is instant.
                self.target = Some(self.cell);
                self.cell = to;
                self.progress = 1.0 - self.progress;
            } else if wish != moving {
                // A turn: near a centre, snap to it; otherwise hold it.
                let snap = t.corner_snap / TILE;
                if self.progress <= snap {
                    self.target = None;
                    self.progress = 0.0;
                } else if self.progress >= 1.0 - snap {
                    self.cell = to;
                    self.target = None;
                    self.progress = 0.0;
                    arrived.push(to);
                }
                self.buffered = Some((wish, t.turn_buffer_seconds));
            }
        }

        let mut left = dt;
        // At most two cells a frame, so a long frame can't tunnel far.
        for _ in 0..2 {
            if self.target.is_none() {
                let dir = self
                    .buffered
                    .map(|(d, _)| d)
                    .filter(|d| field.hero_ground(self.cell + *d).is_some())
                    .unwrap_or(wish);
                if dir == IVec2::ZERO {
                    break;
                }
                self.facing = dir;
                if field.hero_ground(self.cell + dir).is_none() {
                    break;
                }
                self.target = Some(self.cell + dir);
                self.progress = 0.0;
                if self.buffered.is_some_and(|(d, _)| d == dir) {
                    self.buffered = None;
                }
            }
            let to = self.target.expect("set above");
            let Some(ground) = field.hero_ground(to) else {
                // The way closed (a Gate, say): back to the centre.
                self.target = None;
                self.progress = 0.0;
                break;
            };
            let step = speed(ground) * left / TILE;
            if self.progress + step < 1.0 {
                self.progress += step;
                break;
            }
            left -= (1.0 - self.progress) * TILE / speed(ground);
            self.cell = to;
            self.target = None;
            self.progress = 0.0;
            arrived.push(to);
            wish = wish_at(self);
            if wish == IVec2::ZERO && self.buffered.is_none() {
                break;
            }
        }
        arrived
    }
}

/// A grid step from the controls' direction: up on the stick is up the
/// screen (row − 1). The longer axis wins; a tie goes sideways.
pub fn wish_from(direction: Vec2) -> IVec2 {
    if direction == Vec2::ZERO {
        IVec2::ZERO
    } else if direction.x.abs() >= direction.y.abs() {
        IVec2::new(direction.x.signum() as i32, 0)
    } else {
        IVec2::new(0, -direction.y.signum() as i32)
    }
}

/// The step the autopilot wants from where the Digger is now.
pub fn autopilot_wish(field: &Field, digger: &Digger) -> IVec2 {
    if let Some(to) = digger.target {
        return to - digger.cell;
    }
    autopilot::route(field, digger.cell)
        .and_then(|path| path.first().copied())
        .map_or(IVec2::ZERO, |next| next - digger.cell)
}

/// The Jolt's cells: up to its reach ahead of the Hero's front edge,
/// stopped by the first solid tile.
pub fn jolt_cells(field: &Field, from: IVec2, facing: IVec2, reach: f32) -> Vec<IVec2> {
    let count = ((reach + TILE / 2.0) / TILE).floor() as i32;
    let mut cells = Vec::new();
    let mut at = from;
    for _ in 0..count {
        at += facing;
        if !field.is_open(at) {
            break;
        }
        cells.push(at);
    }
    cells
}

/// `c3_digger`'s frames (`docs/cabinets/retired/3-tunneler.md`, "Sprites").
mod frame {
    pub const WALK: usize = 0;
    /// Four frames: one stroke of the prod into the face.
    pub const DIG: usize = 2;
    pub const UP_DOWN: usize = 6;
    pub const PROP: usize = 8;
    pub const JOLT: usize = 9;
}
/// Seconds per step of the Digger's two-frame walk and climb.
const STEP_SECONDS: f32 = 0.12;
/// Seconds per frame of its four-frame dig stroke.
const DIG_STEP_SECONDS: f32 = 0.1;

/// How far the Digger's walk or dig has stepped, for its frames.
#[derive(Component, Default)]
pub struct DiggerStride(f32);

/// The Digger's frame, and whether it is mirrored to face left. Movers face
/// right; up and down use the frames from behind instead of turning.
pub fn digger_frame(digger: &Digger, field: &Field, jolting: bool, stride: f32) -> (usize, bool) {
    let step = (stride / STEP_SECONDS) as usize % 2;
    let flip = digger.facing.x < 0;
    let frame = if digger.busy > 0.0 {
        frame::PROP
    } else if jolting {
        frame::JOLT
    } else if digger.facing.y != 0 {
        frame::UP_DOWN + step
    } else if digger.target.is_some_and(|to| !field.is_open(to)) {
        frame::DIG + (stride / DIG_STEP_SECONDS) as usize % 4
    } else {
        frame::WALK + step
    };
    (frame, flip)
}

/// A Jolt's arc on screen, for its seconds.
#[derive(Component)]
pub struct JoltArc(pub f32);

pub fn spawn_hero(
    commands: &mut Commands,
    t: &TunnelerTuning,
    sprites: &Sprites,
    power: &PowerUps,
    cell: IVec2,
) {
    let digger = Digger::at(cell);
    let at = digger.position();
    commands.spawn((
        sprites.frame("c3_digger", super::CABINET, frame::WALK),
        DiggerStride::default(),
        Transform::from_xyz(at.x, at.y, 5.0),
        (Hero, Layer::Hero),
        Hitbox::new(t.hero.hitbox.0, t.hero.hitbox.1),
        Invulnerable(t.hero.respawn_invulnerable_seconds),
        Shield {
            charges: power.ward as u32,
            invulnerable_seconds: t.hero.respawn_invulnerable_seconds,
        },
        HitStop(t.hero.hit_stop_seconds),
        digger,
        DespawnOnExit(Screen::Playing),
    ));
}

/// Moves the Hero, digs what it reaches, and uses A and B.
#[allow(clippy::too_many_arguments)]
pub(super) fn drive(
    mut commands: Commands,
    time: Res<Time>,
    tuning: Res<Tuning>,
    sprites: Res<Sprites>,
    controls: Res<Controls>,
    demo: Option<Res<crate::demo::Demo>>,
    mut under: ResMut<Underground>,
    mut power: ResMut<PowerUps>,
    mut hero: Single<(Entity, &mut Digger, &mut Transform), With<Hero>>,
    mut score: MessageWriter<ScoreGained>,
    mut sfx: MessageWriter<PlaySfx>,
    mut jolted: MessageWriter<Jolted>,
    mut fx: (MessageWriter<MuzzleFlash>, MessageWriter<Spark>),
    enemies: Option<Res<super::enemies::play::FieldEnemies>>,
) {
    if under.pan.is_some() || under.leaving {
        return;
    }
    let t = &tuning.tunneler;
    let (hero, digger, transform) = &mut *hero;
    let hero = *hero;
    let auto = demo.is_some() || (tuning.debug_keys && t.debug_autopilot);
    let held = wish_from(controls.direction());
    let drill = power.drill;
    let field = &under.field;
    let arrived = digger.advance(
        field,
        |d| if auto { autopilot_wish(field, d) } else { held },
        time.delta_secs(),
        |g| t.hero.speed_into(g, drill, t.power_up.drill_step),
        &t.hero,
    );
    for cell in arrived {
        let crunch = super::sound::dig(under.field.tile(cell));
        let dug = under.field.dig(cell);
        if let Some(crunch) = crunch {
            sfx.write(PlaySfx(crunch));
        }
        if dug.core {
            score.write(ScoreGained(t.score.core));
            let f = &under.field;
            sfx.write(PlaySfx(super::sound::core_chime(
                f.cores_total - f.cores_left,
                f.cores_total,
            )));
            under.mark = super::underground::drive_to(under.index, &under.field, false);
        }
        if dug.gate_opened {
            sfx.write(PlaySfx(Sfx::GateOpen));
        }
        if let Some(kind) = dug.power_up {
            match power.collect(kind, t) {
                Collected::Upgraded => {
                    sfx.write(PlaySfx(kind.sfx()));
                    if kind == super::field::PowerUpKind::Props {
                        under.props_left += 1;
                    }
                }
                Collected::Medal => {
                    score.write(ScoreGained(t.score.maxed_power_up));
                    sfx.write(PlaySfx(Sfx::Medal));
                }
            }
        }
        if cell == under.field.gate {
            under.leaving = true;
            break;
        }
    }
    let at = digger.position();
    transform.translation.x = at.x;
    transform.translation.y = at.y;
    if under.leaving {
        return;
    }

    let jolt = if auto {
        // Jolt an enemy in reach ahead, or a strut with one in its span.
        let foes = super::enemies::play::enemy_tiles(enemies.as_deref(), &under.field);
        let ahead = jolt_cells(&under.field, digger.cell, digger.facing, t.jolt.reach);
        ahead.iter().any(|c| foes.contains(c))
            || autopilot::strut_to_spring(&under.field, digger.cell, digger.facing, &foes, t)
                .is_some()
    } else {
        controls.just_pressed(Button::B)
    };
    if jolt && digger.jolt_cooldown <= 0.0 && digger.busy <= 0.0 {
        digger.jolt_cooldown = t.jolt.cooldown_seconds;
        let from = cell_at(at);
        let cells = jolt_cells(&under.field, from, digger.facing, t.jolt.reach);
        sfx.write(PlaySfx(Sfx::Jolt));
        // The first strut in reach is knocked out.
        let took_strut = if let Some(&strut) = cells.iter().find(|c| {
            under
                .field
                .strut_at(**c)
                .is_some_and(|s| s.rumble.is_none())
        }) {
            under.field.knock_out(strut, t.strut.rumble_seconds);
            fx.1.write(Spark {
                at: cell_center(strut),
            });
            sfx.write(PlaySfx(Sfx::StrutKnock));
            sfx.write(PlaySfx(Sfx::Rumble));
            true
        } else {
            false
        };
        // The arc runs from the prod tip, cropped where a solid tile stops it.
        let facing = digger.facing.as_vec2() * Vec2::new(1.0, -1.0);
        let tip = at + facing * PROD_TIP;
        fx.0.write(MuzzleFlash {
            on: hero,
            offset: facing * PROD_TIP,
            direction: facing,
        });
        let length = jolt_length(cells.len(), t.jolt.reach);
        let mut arc = sprites.sprite("c3_jolt", super::CABINET);
        arc.rect = Some(Rect::new(0.0, 0.0, length, 8.0));
        commands.spawn((
            JoltArc(t.jolt.active_seconds),
            arc,
            Anchor::CENTER_LEFT,
            SpriteAnimation::looping([0, 1], t.jolt.active_seconds / 2.0),
            Transform::from_xyz(tip.x, tip.y, 6.0)
                .with_rotation(Quat::from_rotation_z(facing.to_angle())),
            DespawnOnExit(Screen::Playing),
        ));
        jolted.write(Jolted {
            from,
            facing: digger.facing,
            cells,
            took_strut,
            arc_end: tip + facing * length,
        });
    }

    if !auto && controls.just_pressed(Button::A) && digger.at_centre() && digger.busy <= 0.0 {
        let axis = Axis::of(digger.facing);
        if under.props_left > 0 && under.field.place_prop(digger.cell, axis).is_ok() {
            under.props_left -= 1;
            digger.busy = t.prop.set_seconds;
            sfx.write(PlaySfx(Sfx::PropSet));
        } else {
            sfx.write(PlaySfx(Sfx::PropEmpty));
        }
    }
}

/// Fades the Jolt's arc out.
pub(super) fn fade_jolts(
    mut commands: Commands,
    time: Res<Time>,
    mut arcs: Query<(Entity, &mut JoltArc)>,
) {
    for (e, mut arc) in &mut arcs {
        arc.0 -= time.delta_secs();
        if arc.0 <= 0.0 {
            commands.entity(e).despawn();
        }
    }
}

/// How far the prod tip is ahead of the Hero's centre (`c3_digger` is 12
/// wide).
const PROD_TIP: f32 = 6.0;

/// The Jolt arc's drawn length: its reach, cut short at the far edge of the
/// last open cell it got into (`cells` of them) when a solid tile stops it.
pub fn jolt_length(cells: usize, reach: f32) -> f32 {
    let open = TILE / 2.0 - PROD_TIP + cells as f32 * TILE;
    reach.min(open).max(0.0)
}

/// Shows the Digger's frame for what it is doing.
pub(super) fn draw_digger(
    time: Res<Time>,
    tuning: Res<Tuning>,
    under: Res<Underground>,
    mut hero: Single<(&Digger, &mut DiggerStride, &mut Sprite), With<Hero>>,
) {
    let t = &tuning.tunneler.jolt;
    let (digger, stride, sprite) = &mut *hero;
    if digger.target.is_some() {
        stride.0 += time.delta_secs();
    }
    let jolting = digger.jolt_cooldown > t.cooldown_seconds - t.active_seconds;
    let (frame, flip) = digger_frame(digger, &under.field, jolting, stride.0);
    if let Some(atlas) = &mut sprite.texture_atlas
        && atlas.index != frame
    {
        atlas.index = frame;
    }
    if sprite.flip_x != flip {
        sprite.flip_x = flip;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cabinets::tunneler::field::{Exit, FieldSpec};

    fn field(marks: &[(i32, i32, char)]) -> Field {
        let mut rows = vec![vec!['.'; 20]; 14];
        rows[0][0] = 'E';
        rows[13][10] = 'G';
        for &(x, y, c) in marks {
            rows[y as usize][x as usize] = c;
        }
        Field::parse(&FieldSpec {
            name: "t".into(),
            exit: Exit::Down,
            par: 40.0,
            seed: 0,
            rows: rows.into_iter().map(|r| r.into_iter().collect()).collect(),
        })
        .unwrap()
    }

    fn speeds(g: Ground) -> f32 {
        TunnelerTuning::default().hero.speed_into(
            g,
            0,
            TunnelerTuning::default().power_up.drill_step,
        )
    }

    fn run(d: &mut Digger, f: &Field, wish: IVec2, seconds: f32) -> Vec<IVec2> {
        let t = TunnelerTuning::default().hero;
        let mut all = Vec::new();
        let dt = 1.0 / 60.0;
        for _ in 0..(seconds / dt).round() as usize {
            all.extend(d.advance(f, |_| wish, dt, speeds, &t));
        }
        all
    }

    #[test]
    fn walks_a_tunnel_at_walk_speed_and_digs_at_dig_speed() {
        let f = field(&[(1, 0, ' '), (2, 0, ' '), (3, 0, ' '), (4, 0, ' ')]);
        let mut d = Digger::at(IVec2::new(0, 0));
        // 64 px/s: four tiles in one second, then 1.6 px into the soil.
        let cells = run(&mut d, &f, IVec2::X, 1.05);
        assert_eq!(cells.len(), 4, "{cells:?}");
        // Then soil at 32 px/s: two tiles a second.
        let cells = run(&mut d, &f, IVec2::X, 1.05);
        assert_eq!(cells.len(), 2, "{cells:?}");
    }

    #[test]
    fn bedrock_turns_the_hero_but_does_not_move_it() {
        let f = field(&[(1, 0, '#')]);
        let mut d = Digger::at(IVec2::new(0, 0));
        assert!(run(&mut d, &f, IVec2::X, 0.5).is_empty());
        assert_eq!(d.facing, IVec2::X);
        assert_eq!(d.position(), cell_center(IVec2::new(0, 0)));
    }

    #[test]
    fn turning_back_is_instant() {
        let f = field(&[]);
        let mut d = Digger::at(IVec2::new(5, 5));
        run(&mut d, &f, IVec2::X, 0.2);
        let mid = d.position();
        let t = TunnelerTuning::default().hero;
        d.advance(&f, |_| IVec2::NEG_X, 0.0, speeds, &t);
        assert_eq!(d.position(), mid, "reversing keeps the place");
        assert_eq!(d.target, Some(IVec2::new(5, 5)));
    }

    #[test]
    fn a_turn_is_buffered_to_the_next_centre() {
        let f = field(&[(5, 4, ' '), (6, 4, ' ')]);
        let mut d = Digger::at(IVec2::new(5, 5));
        // Half way into the soil tile to the right, hold up: not near a
        // centre, so it carries on to (6, 5) and turns there.
        run(&mut d, &f, IVec2::X, 0.25);
        assert!(d.progress > 0.3 && d.progress < 0.7, "{}", d.progress);
        let cells = run(&mut d, &f, IVec2::NEG_Y, 0.3);
        assert_eq!(cells, [IVec2::new(6, 5)]);
        assert_eq!(d.target, Some(IVec2::new(6, 4)), "took the buffered turn");
    }

    #[test]
    fn a_turn_near_a_centre_snaps_to_it() {
        let f = field(&[(5, 4, ' ')]);
        let t = TunnelerTuning::default().hero;
        let mut d = Digger::at(IVec2::new(5, 5));
        d.advance(&f, |_| IVec2::X, 0.05, speeds, &t); // 1.6 px into the soil
        d.advance(&f, |_| IVec2::NEG_Y, 1.0 / 60.0, speeds, &t);
        assert_eq!(d.cell, IVec2::new(5, 5));
        assert_eq!(d.target, Some(IVec2::new(5, 4)));
    }

    #[test]
    fn a_closed_gate_is_solid_and_an_open_one_walkable() {
        let mut f = field(&[(10, 12, ' '), (3, 3, '*')]);
        let mut d = Digger::at(IVec2::new(10, 12));
        assert!(run(&mut d, &f, IVec2::Y, 0.5).is_empty());
        f.dig(IVec2::new(3, 3));
        assert_eq!(run(&mut d, &f, IVec2::Y, 0.5), [IVec2::new(10, 13)]);
    }

    #[test]
    fn the_stick_maps_to_grid_steps() {
        assert_eq!(
            wish_from(Vec2::new(0.0, 1.0)),
            IVec2::NEG_Y,
            "up the screen"
        );
        assert_eq!(wish_from(Vec2::new(-1.0, 0.0)), IVec2::NEG_X);
        assert_eq!(
            wish_from(Vec2::new(0.7, 0.7)),
            IVec2::X,
            "a tie goes sideways"
        );
        assert_eq!(wish_from(Vec2::ZERO), IVec2::ZERO);
    }

    #[test]
    fn the_jolt_reaches_two_open_cells() {
        let f = field(&[(1, 0, ' '), (2, 0, ' '), (3, 0, ' ')]);
        assert_eq!(
            jolt_cells(&f, IVec2::new(0, 0), IVec2::X, 24.0),
            [IVec2::new(1, 0), IVec2::new(2, 0)]
        );
        assert!(jolt_cells(&f, IVec2::new(0, 0), IVec2::Y, 24.0).is_empty());
    }

    #[test]
    fn the_autopilot_heads_for_a_core() {
        let f = field(&[(0, 3, '*')]);
        let d = Digger::at(IVec2::new(0, 0));
        assert_eq!(autopilot_wish(&f, &d), IVec2::Y);
    }

    #[test]
    fn the_digger_shows_what_it_is_doing() {
        let f = field(&[(1, 0, ' ')]);
        let mut d = Digger::at(IVec2::new(0, 0));
        assert_eq!(digger_frame(&d, &f, false, 0.0), (frame::WALK, false));
        // Walking into the open cell, a step later.
        d.target = Some(IVec2::new(1, 0));
        assert_eq!(
            digger_frame(&d, &f, false, STEP_SECONDS),
            (frame::WALK + 1, false)
        );
        // Digging down into soil uses the frames from behind.
        d.facing = IVec2::Y;
        d.target = Some(IVec2::new(0, 1));
        assert_eq!(digger_frame(&d, &f, false, 0.0), (frame::UP_DOWN, false));
        // Digging left: mirrored.
        d = Digger::at(IVec2::new(1, 0));
        d.facing = IVec2::NEG_X;
        d.target = Some(IVec2::new(0, 0));
        let mut f = f;
        f.dig(IVec2::new(1, 0));
        assert_eq!(digger_frame(&d, &f, false, 0.0), (frame::WALK, true));
        d.target = Some(IVec2::new(0, 1));
        d.facing = IVec2::X;
        assert_eq!(digger_frame(&d, &f, false, 0.0), (frame::DIG, false));
        // The dig stroke runs through its four frames and round again.
        let strokes: Vec<_> = (0..5)
            .map(|i| digger_frame(&d, &f, false, (i as f32 + 0.5) * DIG_STEP_SECONDS).0)
            .collect();
        assert_eq!(strokes, [2, 3, 4, 5, 2]);
        assert_eq!(digger_frame(&d, &f, true, 0.0), (frame::JOLT, false));
        d.busy = 0.2;
        assert_eq!(digger_frame(&d, &f, true, 0.0), (frame::PROP, false));
    }

    #[test]
    fn the_jolt_arc_stops_at_a_solid_tile() {
        assert_eq!(jolt_length(0, 24.0), 2.0);
        assert_eq!(jolt_length(1, 24.0), 18.0);
        assert_eq!(jolt_length(2, 24.0), 24.0);
    }
}
