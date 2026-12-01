//! Score, Stage, Power-ups and lives along the top of the screen during play.
//!
//! Every Cabinet gets the same HUD: a dark strip across the top (the 12
//! pixels above each Cabinet's play area) edged underneath in the Cabinet's
//! accent colour, so it reads the same over any scenery. Left to right:
//!
//! - the score, its leading zeros dimmed, rolling up to each new total;
//! - the Stage, in the accent colour, in the middle;
//! - the Power-up readout: one letter per Power-up the Cabinet offers, lit
//!   once owned, with a pip gauge beside the ones that level up. Each Cabinet
//!   fills [`PowerUpReadout`]; the HUD only draws it, and flashes a slot when
//!   it goes up;
//! - one diamond per life, lit for each life left out of `max_lives`.

use bevy::prelude::*;

use crate::cabinets::CABINETS;
use crate::display::{HALF_H, HALF_W, WIDTH};
use crate::flow::Screen;
use crate::font::{Align, CELL_W, PixelText, text_at};
use crate::run::{Mode, Session};
use crate::tuning::Tuning;

const HUD_Y: f32 = HALF_H - 6.0;
const HUD_Z: f32 = 50.0;
/// Height of the strip: the band above every Cabinet's play area.
const STRIP_H: f32 = 12.0;
/// The strip overhangs the screen's top and sides, so screen shake never
/// shows a gap.
const OVERHANG: f32 = 8.0;
const STRIP_COLOR: Color = Color::srgba(0.0, 0.0, 0.0, 0.85);
/// A soft line under the accent edge, so the edge stands off bright scenery.
const EDGE_SHADOW: Color = Color::srgba(0.0, 0.0, 0.0, 0.45);
const LABEL_COLOR: Color = Color::srgb(0.55, 0.55, 0.6);
/// Leading zeros of the score, unlit Power-ups and lost lives.
const DIM_COLOR: Color = Color::srgb(0.32, 0.32, 0.38);
const SCORE_LABEL: &str = "SCORE";
const SCORE_DIGITS: usize = 6;
/// How fast the shown score closes the gap to the real one (per second, as
/// a fraction of the gap), so a big bonus rolls up in about a quarter second.
const SCORE_ROLL_RATE: f32 = 14.0;
/// Glyph rows of a line of HUD text: 7 pixels, from y 111 to 118.
const GLYPH_BOTTOM: f32 = HUD_Y - 3.0;
/// Right edge of the Power-up readout; the life diamonds sit to its right.
const READOUT_RIGHT: f32 = HALF_W - 43.0;
/// Most life diamonds drawn; the default `max_lives`.
const LIFE_SLOTS: u32 = 5;
const LIFE_PITCH: f32 = 7.0;
/// How long a Power-up slot flashes after it goes up.
const SLOT_FLASH_SECONDS: f32 = 0.6;

/// One Power-up in the HUD readout.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PowerUpSlot {
    /// The capsule letter.
    pub letter: char,
    /// 0 while not owned; the level (or 1 for an on/off Power-up) once owned.
    pub level: u32,
    /// 1 for an on/off Power-up; the top level (at most 4) for one that
    /// levels up, which gets a pip gauge.
    pub max: u32,
}

impl PowerUpSlot {
    /// An on/off Power-up.
    pub fn flag(letter: char, owned: bool) -> Self {
        Self {
            letter,
            level: owned.into(),
            max: 1,
        }
    }

    /// A Power-up with levels.
    pub fn levels(letter: char, level: u32, max: u32) -> Self {
        Self { letter, level, max }
    }

    fn width(self) -> f32 {
        // The 5-pixel letter, then a 2-pixel gap and a 2-pixel gauge.
        if self.max > 1 { 9.0 } else { 5.0 }
    }
}

/// The current Cabinet's Power-ups as the HUD shows them. Cleared when play
/// starts; the Cabinet fills it whenever its Power-ups change.
#[derive(Resource, Clone, Debug, Default, PartialEq, Eq)]
pub struct PowerUpReadout(pub Vec<PowerUpSlot>);

#[derive(Component)]
struct ScoreZeros;

#[derive(Component)]
struct ScoreDigits;

/// The score as the HUD shows it, rolling up to `Session.score`.
#[derive(Resource, Default)]
struct ShownScore(f64);

/// Parent of the Power-up readout's slots, rebuilt when the readout changes.
#[derive(Component)]
struct ReadoutRow;

/// The readout drawn last, to spot a slot going up.
#[derive(Resource, Default)]
struct LastReadout(Vec<PowerUpSlot>);

#[derive(Component)]
struct SlotFlash(Timer);

/// One life diamond (0-based), and whether this sprite is its highlight.
#[derive(Component)]
struct LifeDiamond {
    index: u32,
    highlight: bool,
}

/// Lives shown last frame, to spot an extra life being earned.
#[derive(Resource, Default)]
struct LastLives(Option<u32>);

/// Brief "1UP!" flash when an extra life is earned.
#[derive(Component)]
struct OneUp(Timer);

/// The Stage label in the middle of the strip.
fn stage_label(session: &Session) -> String {
    let info = &CABINETS[session.cabinet];
    let stage = format!("{}-{}", session.cabinet + 1, session.stage + 1);
    match session.mode {
        Mode::Run => format!("{} {stage}", info.marquee),
        Mode::Demo => format!("DEMO {}", info.marquee),
        // The marquee is on the Stage Card; the strip keeps room for the
        // Power-up readout.
        Mode::Practice => format!("PRACTICE {stage}"),
    }
}

/// The score split into its dim leading zeros and its lit digits (always at
/// least one).
fn score_parts(score: u64) -> (String, String) {
    let text = format!("{score:0SCORE_DIGITS$}");
    let lit_from = text
        .find(|c| c != '0')
        .unwrap_or(text.len() - 1)
        .min(text.len() - 1);
    let (zeros, digits) = text.split_at(lit_from);
    (zeros.to_string(), digits.to_string())
}

/// Left edge of each slot, right-aligned to `READOUT_RIGHT` with a 4-pixel
/// gap between slots.
fn slot_lefts(slots: &[PowerUpSlot]) -> Vec<f32> {
    const GAP: f32 = 4.0;
    let total: f32 =
        slots.iter().map(|s| s.width()).sum::<f32>() + GAP * slots.len().saturating_sub(1) as f32;
    let mut x = READOUT_RIGHT - total;
    slots
        .iter()
        .map(|s| {
            let left = x;
            x += s.width() + GAP;
            left
        })
        .collect()
}

fn spawn(mut commands: Commands, session: Res<Session>, tuning: Res<Tuning>) {
    let accent = CABINETS[session.cabinet].accent;
    let at = |x: f32| Transform::from_xyz(x, HUD_Y, HUD_Z);
    let width = WIDTH as f32 + 2.0 * OVERHANG;
    commands.spawn((
        Sprite::from_color(STRIP_COLOR, Vec2::new(width, STRIP_H + OVERHANG)),
        Transform::from_xyz(0.0, HALF_H - (STRIP_H - OVERHANG) / 2.0, HUD_Z - 1.0),
        DespawnOnExit(Screen::Playing),
    ));
    commands.spawn((
        Sprite::from_color(accent, Vec2::new(width, 1.0)),
        Transform::from_xyz(0.0, HALF_H - STRIP_H - 0.5, HUD_Z - 1.0),
        DespawnOnExit(Screen::Playing),
    ));
    commands.spawn((
        Sprite::from_color(EDGE_SHADOW, Vec2::new(width, 1.0)),
        Transform::from_xyz(0.0, HALF_H - STRIP_H - 1.5, HUD_Z - 1.0),
        DespawnOnExit(Screen::Playing),
    ));

    let score_x = -HALF_W + 4.0 + (SCORE_LABEL.len() + 1) as f32 * CELL_W as f32;
    commands.spawn((
        PixelText::new(SCORE_LABEL, LABEL_COLOR).aligned(Align::Left),
        at(-HALF_W + 4.0),
        DespawnOnExit(Screen::Playing),
    ));
    commands.spawn((
        ScoreZeros,
        PixelText::new("", DIM_COLOR).aligned(Align::Left),
        at(score_x),
        DespawnOnExit(Screen::Playing),
    ));
    commands.spawn((
        ScoreDigits,
        PixelText::new("", Color::WHITE).aligned(Align::Left),
        at(score_x),
        DespawnOnExit(Screen::Playing),
    ));
    commands.spawn((
        PixelText::new(stage_label(&session), accent),
        at(0.0),
        DespawnOnExit(Screen::Playing),
    ));
    commands.spawn((
        ReadoutRow,
        Transform::from_xyz(0.0, 0.0, HUD_Z),
        Visibility::default(),
        DespawnOnExit(Screen::Playing),
    ));

    // Diamonds 5 pixels across, right-aligned to the screen edge less 4.
    let slots = tuning.max_lives.clamp(1, LIFE_SLOTS);
    let right = HALF_W - 4.0 - 2.5;
    let cy = GLYPH_BOTTOM + 3.5;
    for index in 0..slots {
        let cx = right - LIFE_PITCH * (slots - 1 - index) as f32;
        for size in [
            Vec2::new(5.0, 1.0),
            Vec2::new(3.0, 3.0),
            Vec2::new(1.0, 5.0),
        ] {
            commands.spawn((
                LifeDiamond {
                    index,
                    highlight: false,
                },
                Sprite::from_color(DIM_COLOR, size),
                Transform::from_xyz(cx, cy, HUD_Z),
                DespawnOnExit(Screen::Playing),
            ));
        }
        commands.spawn((
            LifeDiamond {
                index,
                highlight: true,
            },
            Sprite::from_color(Color::WHITE, Vec2::ONE),
            Transform::from_xyz(cx - 1.0, cy + 1.0, HUD_Z + 0.1),
            Visibility::Hidden,
            DespawnOnExit(Screen::Playing),
        ));
    }
}

fn reset(mut commands: Commands, session: Res<Session>) {
    commands.insert_resource(LastLives::default());
    commands.insert_resource(LastReadout::default());
    commands.insert_resource(PowerUpReadout::default());
    commands.insert_resource(ShownScore(session.score as f64));
}

fn update_score(
    time: Res<Time>,
    session: Res<Session>,
    mut shown: ResMut<ShownScore>,
    mut zeros: Single<&mut PixelText, (With<ScoreZeros>, Without<ScoreDigits>)>,
    mut digits: Single<(&mut PixelText, &mut Transform), With<ScoreDigits>>,
) {
    let target = session.score as f64;
    if shown.0 < target {
        let step = (target - shown.0) * (time.delta_secs() * SCORE_ROLL_RATE).min(1.0) as f64;
        shown.0 = (shown.0 + step.max(1.0)).min(target);
    } else {
        // A new Run, or nothing to do.
        shown.0 = target;
    }
    let (dim, lit) = score_parts(shown.0 as u64);
    if zeros.text != dim {
        zeros.text = dim.clone();
    }
    let (text, transform) = &mut *digits;
    if text.text != lit {
        text.text = lit;
    }
    let x = -HALF_W + 4.0 + ((SCORE_LABEL.len() + 1 + dim.len()) * CELL_W as usize) as f32;
    if transform.translation.x != x {
        transform.translation.x = x;
    }
}

fn update_lives(
    mut commands: Commands,
    session: Res<Session>,
    mut diamonds: Query<(&LifeDiamond, &mut Sprite, &mut Visibility)>,
    mut last_lives: ResMut<LastLives>,
) {
    if !session.is_changed() && last_lives.0.is_some() {
        return;
    }
    let accent = CABINETS[session.cabinet].accent;
    for (diamond, mut sprite, mut visibility) in &mut diamonds {
        let lit = diamond.index < session.lives;
        if diamond.highlight {
            visibility.set_if_neq(if lit {
                Visibility::Inherited
            } else {
                Visibility::Hidden
            });
        } else {
            sprite.color = if lit { accent } else { DIM_COLOR };
        }
    }
    if last_lives.0.is_some_and(|before| session.lives > before) {
        commands.spawn((
            OneUp(Timer::from_seconds(1.5, TimerMode::Once)),
            text_at(
                PixelText::new("1UP!", Color::srgb(0.4, 1.0, 0.4)).shadowed(Color::BLACK),
                0.0,
                HUD_Y - 14.0,
                1,
            ),
            DespawnOnExit(Screen::Playing),
        ));
    }
    last_lives.0 = Some(session.lives);
}

fn update_readout(
    mut commands: Commands,
    session: Res<Session>,
    readout: Res<PowerUpReadout>,
    mut last: ResMut<LastReadout>,
    row: Single<Entity, With<ReadoutRow>>,
) {
    if !readout.is_changed() {
        return;
    }
    let accent = CABINETS[session.cabinet].accent;
    let slots = &readout.0;
    let mut row = commands.entity(*row);
    row.despawn_related::<Children>();
    row.with_children(|parent| {
        for (i, (slot, left)) in slots.iter().zip(slot_lefts(slots)).enumerate() {
            let rose = last
                .0
                .get(i)
                .is_some_and(|before| before.letter == slot.letter && slot.level > before.level);
            let mut node = parent.spawn((Transform::default(), Visibility::default()));
            if rose {
                node.insert(SlotFlash(Timer::from_seconds(
                    SLOT_FLASH_SECONDS,
                    TimerMode::Once,
                )));
            }
            let owned = slot.level > 0;
            node.with_children(|slot_parent| {
                slot_parent.spawn((
                    PixelText::new(
                        slot.letter.to_string(),
                        if owned { Color::WHITE } else { DIM_COLOR },
                    )
                    .aligned(Align::Left),
                    Transform::from_xyz(left, HUD_Y, 0.0),
                ));
                if slot.max > 1 {
                    // A gauge of pips, bottom up, filling the letter's height.
                    let pitch = if slot.max <= 4 { 2.0 } else { 1.0 };
                    for pip in 0..slot.max.min(7) {
                        let lit = pip < slot.level;
                        slot_parent.spawn((
                            Sprite::from_color(
                                if lit { accent } else { DIM_COLOR },
                                Vec2::new(2.0, 1.0),
                            ),
                            Transform::from_xyz(
                                left + 8.0,
                                GLYPH_BOTTOM + 0.5 + pip as f32 * pitch,
                                0.0,
                            ),
                        ));
                    }
                }
            });
        }
    });
    last.0 = slots.clone();
}

fn flash_slots(
    mut commands: Commands,
    time: Res<Time>,
    mut slots: Query<(Entity, &mut SlotFlash, &mut Visibility)>,
) {
    for (entity, mut flash, mut visibility) in &mut slots {
        flash.0.tick(time.delta());
        if flash.0.is_finished() {
            *visibility = Visibility::Inherited;
            commands.entity(entity).remove::<SlotFlash>();
        } else {
            // Off for a twentieth of a second, five times.
            let on = (flash.0.elapsed_secs() * 10.0) as u32 % 2 == 1;
            visibility.set_if_neq(if on {
                Visibility::Inherited
            } else {
                Visibility::Hidden
            });
        }
    }
}

fn expire_one_up(
    mut commands: Commands,
    time: Res<Time>,
    mut flashes: Query<(Entity, &mut OneUp)>,
) {
    for (entity, mut flash) in &mut flashes {
        if flash.0.tick(time.delta()).is_finished() {
            commands.entity(entity).despawn();
        }
    }
}

pub struct HudPlugin;

impl Plugin for HudPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<LastLives>()
            .init_resource::<LastReadout>()
            .init_resource::<PowerUpReadout>()
            .init_resource::<ShownScore>()
            .add_systems(OnEnter(Screen::Playing), (spawn, reset))
            .add_systems(
                Update,
                (
                    update_score,
                    update_lives,
                    update_readout,
                    flash_slots,
                    expire_one_up,
                )
                    .run_if(in_state(Screen::Playing)),
            );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn score_dims_only_leading_zeros() {
        assert_eq!(score_parts(0), ("00000".into(), "0".into()));
        assert_eq!(score_parts(1230), ("00".into(), "1230".into()));
        assert_eq!(score_parts(1_234_567), ("".into(), "1234567".into()));
    }

    #[test]
    fn readout_fits_between_the_stage_and_the_lives() {
        // The widest readout any Cabinet shows: three levelled slots, two flags.
        let slots = [
            PowerUpSlot::levels('G', 1, 4),
            PowerUpSlot::levels('D', 0, 2),
            PowerUpSlot::flag('T', false),
            PowerUpSlot::levels('S', 0, 2),
            PowerUpSlot::flag('W', true),
        ];
        let lefts = slot_lefts(&slots);
        // The longest Stage label is 15 characters, centred: it ends at 45.
        assert!(lefts[0] >= 45.0 + 3.0, "readout starts at {}", lefts[0]);
        let last = slots[4];
        assert_eq!(lefts[4] + last.width(), READOUT_RIGHT);
        let first_diamond = HALF_W - 4.0 - 5.0 - LIFE_PITCH * (LIFE_SLOTS - 1) as f32;
        assert!(READOUT_RIGHT < first_diamond);
    }
}
