//! The end of a Run: Game Over (the Ending has its own screen, `ending.rs`),
//! then initials for the High Score Table when the score earns a place.
//!
//! Game Over stands on the arcade floor with the machine stopped: the grid is
//! still and red, "GAME OVER" drops in letter by letter, and under the final
//! score each Cabinet's marquee is lit if the Run reached it and dark if not,
//! with its points. Name entry is back on the moving floor, with the score's
//! rank, a boxed slot per initial and arrows on the one being set.

use bevy::prelude::*;

use super::title::{NewEntry, ShowScoresFirst};
use crate::cabinets::{CABINET_COUNT, CABINETS};
use crate::display::Backdrop;
use crate::flow::Screen;
use crate::font::{Blink, CELL_W, PixelText, text_at};
use crate::highscore::{HighScoreTable, INITIALS_LEN, ordinal};
use crate::input::{Button, Controls};
use crate::presentation::{arcade, marquee};
use crate::run::{Mode, Session};
use crate::storage::{self, HIGH_SCORES_KEY};

pub(super) const GOLD: Color = Color::srgb(1.0, 0.85, 0.2);
const LETTERS: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789 ";

/// Seconds before the result screen accepts input, so a button mashed
/// during play doesn't skip it.
pub(super) const INPUT_DELAY: f32 = 1.0;

const GAME_OVER_RED: Color = Color::srgb(1.0, 0.25, 0.25);
const SHADOW: Color = Color::srgb(0.12, 0.0, 0.04);
const DIM: Color = Color::srgb(0.45, 0.45, 0.5);

/// Game Over's floor: stopped, in red, under a sky with the lights going out.
const GAME_OVER_SCENE: arcade::Scene = arcade::Scene {
    horizon: -64.0,
    grid: Color::srgb(0.9, 0.12, 0.2),
    sky_top: Color::BLACK,
    sky_horizon: Color::srgb(0.16, 0.01, 0.05),
    moving: false,
};

/// Name entry's floor, the title's.
pub(super) const NIGHT_SCENE: arcade::Scene = arcade::Scene {
    horizon: -46.0,
    grid: Color::srgb(0.2, 0.75, 1.0),
    sky_top: Color::srgb(0.02, 0.0, 0.06),
    sky_horizon: Color::srgb(0.30, 0.05, 0.32),
    moving: true,
};

/// The headline's letters: where they land, how far they fall, and the
/// seconds between one letter starting and the next.
const HEADLINE_Y: f32 = 66.0;
const DROP_FROM: f32 = 80.0;
const DROP_SECONDS: f32 = 0.45;
const DROP_EVERY: f32 = 0.08;
const HEADLINE_SCALE: u32 = 3;

/// The row of Cabinet marquees and their points.
const CABINET_ROW_Y: f32 = -30.0;

#[derive(Resource)]
struct ResultDelay(Timer);

/// Shown once the result screen takes input.
#[derive(Component)]
struct PressA;

/// One headline letter falling into place, `delay` seconds after the screen
/// opens, with a little bounce on landing.
#[derive(Component)]
struct Falling {
    delay: f32,
    rest_y: f32,
}

/// How far above its resting place a dropping letter is, `t` seconds after
/// it starts: a fall that eases in, then one small bounce.
fn drop_height(t: f32) -> f32 {
    if t <= 0.0 {
        return DROP_FROM;
    }
    let fall = 0.7 * DROP_SECONDS;
    if t < fall {
        let k = t / fall;
        return DROP_FROM * (1.0 - k * k);
    }
    let k = ((t - fall) / (DROP_SECONDS - fall)).min(1.0);
    6.0 * (std::f32::consts::PI * k).sin()
}

fn spawn_result(
    mut commands: Commands,
    session: Res<Session>,
    state: Res<State<Screen>>,
    mut backdrop: ResMut<Backdrop>,
    mut images: ResMut<Assets<Image>>,
    mut layouts: ResMut<Assets<TextureAtlasLayout>>,
) {
    let screen = *state.get();
    commands.insert_resource(ResultDelay(Timer::from_seconds(
        INPUT_DELAY,
        TimerMode::Once,
    )));
    let practice = session.mode == Mode::Practice;
    let (headline, color) = if practice {
        ("PRACTICE OVER", Color::WHITE)
    } else {
        ("GAME OVER", GAME_OVER_RED)
    };
    backdrop.0 = Color::BLACK;
    commands
        .spawn((
            Transform::default(),
            Visibility::default(),
            DespawnOnExit(screen),
        ))
        .with_children(|p| {
            p.spawn(arcade::bundle(GAME_OVER_SCENE, &mut images, &mut layouts));

            // Letter by letter, each centred in its own cell of the line.
            let n = headline.chars().count();
            let cell = (CELL_W * HEADLINE_SCALE) as f32;
            for (i, c) in headline.chars().enumerate() {
                if c == ' ' {
                    continue;
                }
                let x = (i as f32 - (n as f32 - 1.0) / 2.0) * cell;
                p.spawn((
                    Falling {
                        delay: i as f32 * DROP_EVERY,
                        rest_y: HEADLINE_Y,
                    },
                    text_at(
                        PixelText::new(c.to_string(), color).shadowed(SHADOW),
                        x,
                        HEADLINE_Y + DROP_FROM,
                        HEADLINE_SCALE,
                    ),
                ));
            }

            let label = if practice { "SCORE" } else { "FINAL SCORE" };
            p.spawn(text_at(
                PixelText::new(label, Color::WHITE).shadowed(SHADOW),
                0.0,
                30.0,
                1,
            ));
            p.spawn(text_at(
                PixelText::new(session.score.to_string(), GOLD).shadowed(SHADOW),
                0.0,
                12.0,
                2,
            ));

            // The Cabinets: lit if this Run reached them, dark if not. In
            // Practice, only the one practised.
            let shown: Vec<usize> = if practice {
                vec![session.cabinet.min(CABINET_COUNT - 1)]
            } else {
                (0..CABINET_COUNT).collect()
            };
            let sizes: Vec<usize> = shown
                .iter()
                .map(|&i| marquee::size(CABINETS[i].marquee, marquee::SMALL).0)
                .collect();
            let gap = marquee::TITLE_ROW_GAP;
            let total = sizes.iter().sum::<usize>() + gap * (sizes.len() - 1);
            let mut left = -(total as f32) / 2.0;
            for (&i, w) in shown.iter().zip(sizes) {
                let info = &CABINETS[i];
                let x = (left + w as f32 / 2.0).round();
                left += (w + gap) as f32;
                let reached = practice || i <= session.cabinet;
                let mut sign = p.spawn((
                    marquee::bundle(
                        info.marquee,
                        info.accent,
                        marquee::SMALL,
                        &mut images,
                        &mut layouts,
                    ),
                    Transform::from_xyz(x, CABINET_ROW_Y, 5.0),
                ));
                if !reached {
                    sign.insert(marquee::MarqueeLights::dark());
                }
                let points = if practice {
                    session.score
                } else {
                    session.cabinet_scores[i]
                };
                let (text, color) = if reached {
                    (points.to_string(), info.accent)
                } else {
                    ("---".to_string(), DIM)
                };
                p.spawn(text_at(
                    PixelText::new(text, color).shadowed(SHADOW),
                    x,
                    CABINET_ROW_Y - 16.0,
                    1,
                ));
            }

            // Blink drives the text's own visibility, so a parent holds it
            // back until the screen takes input.
            p.spawn((PressA, Transform::default(), Visibility::Hidden))
                .with_children(|p| {
                    p.spawn((
                        text_at(
                            PixelText::new("PRESS A", Color::WHITE).shadowed(SHADOW),
                            0.0,
                            -96.0,
                            1,
                        ),
                        Blink::every(0.5),
                    ));
                });
        });
}

fn drop_letters(
    time: Res<Time<Real>>,
    mut age: Local<f32>,
    added: Query<(), Added<Falling>>,
    mut letters: Query<(&Falling, &mut Transform)>,
) {
    if !added.is_empty() {
        *age = 0.0;
    }
    *age += time.delta_secs();
    for (drop, mut transform) in &mut letters {
        let y = (drop.rest_y + drop_height(*age - drop.delay)).round();
        if transform.translation.y != y {
            transform.translation.y = y;
        }
    }
}

fn update_result(
    mut commands: Commands,
    time: Res<Time<Real>>,
    controls: Res<Controls>,
    session: Res<Session>,
    scores: Res<HighScoreTable>,
    mut delay: ResMut<ResultDelay>,
    mut next: ResMut<NextState<Screen>>,
    mut press_a: Query<&mut Visibility, With<PressA>>,
) {
    if !delay.0.tick(time.delta()).is_finished() {
        return;
    }
    if delay.0.just_finished() {
        for mut v in &mut press_a {
            *v = Visibility::Inherited;
        }
    }
    if !(controls.just_pressed(Button::A) || controls.just_pressed(Button::Start)) {
        return;
    }
    next.set(after_result(&mut commands, &session, &scores));
}

/// Where the end of a Run (or Practice) goes once the player moves on:
/// initials if the score makes the High Score Table, otherwise the table.
pub(super) fn after_result(
    commands: &mut Commands,
    session: &Session,
    scores: &HighScoreTable,
) -> Screen {
    match session.mode {
        Mode::Practice => Screen::PracticeSelect,
        // Never reached (a demo ends itself), but harmless if it were.
        Mode::Demo => Screen::Title,
        Mode::Run if session.ranked() && scores.qualifies(session.score) => Screen::NameEntry,
        Mode::Run => {
            commands.insert_resource(ShowScoresFirst);
            Screen::Title
        }
    }
}

#[derive(Resource)]
struct NameEntry {
    letters: [usize; INITIALS_LEN],
    slot: usize,
}

#[derive(Component)]
struct Slot(usize);

/// The frame around an initial's slot.
#[derive(Component)]
struct SlotBox(usize);

/// The arrows above and below the slot being set.
#[derive(Component)]
struct SlotArrows;

/// Text that cycles through the Cabinets' accents, like a lit arcade sign.
#[derive(Component)]
pub(super) struct Rainbow;

const SLOT_Y: f32 = -6.0;
const SLOT_STEP: f32 = 34.0;
const SLOT_BOX: Vec2 = Vec2::new(28.0, 38.0);
const RAINBOW_SECONDS: f32 = 0.12;
const INITIALS_LABEL_Y: f32 = 40.0;
/// The small print on the backdrop's footer.
pub(super) const FOOTER_Y: f32 = -114.0;

fn slot_x(i: usize) -> f32 {
    (i as f32 - (INITIALS_LEN as f32 - 1.0) / 2.0) * SLOT_STEP
}

/// A pixel triangle pointing up (or down), `rows` tall, centred on `y`.
fn arrow(p: &mut ChildSpawnerCommands, y: f32, up: bool, color: Color) {
    let rows = 4;
    for r in 0..rows {
        let width = (2 * r + 1) as f32;
        let dy = if up {
            (rows / 2 - r) as f32
        } else {
            (r - rows / 2) as f32
        };
        p.spawn((
            Sprite::from_color(color, Vec2::new(width, 1.0)),
            Transform::from_xyz(0.0, y + dy + 0.5, 12.0),
        ));
    }
}

fn spawn_name_entry(
    mut commands: Commands,
    session: Res<Session>,
    scores: Res<HighScoreTable>,
    mut backdrop: ResMut<Backdrop>,
    mut images: ResMut<Assets<Image>>,
    mut layouts: ResMut<Assets<TextureAtlasLayout>>,
) {
    backdrop.0 = Color::srgb(0.02, 0.0, 0.06);
    commands.insert_resource(NameEntry {
        letters: [0; INITIALS_LEN],
        slot: 0,
    });
    let rank = scores.rank_for(session.score).map(ordinal);
    commands
        .spawn((
            Transform::default(),
            Visibility::default(),
            DespawnOnExit(Screen::NameEntry),
        ))
        .with_children(|p| {
            p.spawn(arcade::bundle(NIGHT_SCENE, &mut images, &mut layouts));
            p.spawn((
                Rainbow,
                text_at(
                    PixelText::new("NEW HIGH SCORE!", GOLD).shadowed(SHADOW),
                    0.0,
                    98.0,
                    2,
                ),
            ));
            p.spawn(text_at(
                PixelText::new(session.score.to_string(), Color::WHITE).shadowed(SHADOW),
                0.0,
                76.0,
                2,
            ));
            if let Some(rank) = rank {
                p.spawn(text_at(
                    PixelText::new(format!("{rank} PLACE"), GOLD).shadowed(SHADOW),
                    0.0,
                    58.0,
                    1,
                ));
            }
            p.spawn(text_at(
                PixelText::new("ENTER YOUR INITIALS", Color::WHITE).shadowed(SHADOW),
                0.0,
                INITIALS_LABEL_Y,
                1,
            ));
            for i in 0..INITIALS_LEN {
                let x = slot_x(i);
                p.spawn((
                    SlotBox(i),
                    Sprite::from_color(DIM, SLOT_BOX + Vec2::splat(2.0)),
                    Transform::from_xyz(x, SLOT_Y, 1.0),
                ))
                .with_child((
                    Sprite::from_color(Color::srgb(0.04, 0.01, 0.1), SLOT_BOX),
                    Transform::from_xyz(0.0, 0.0, 0.1),
                ));
                p.spawn((
                    Slot(i),
                    text_at(PixelText::new("", Color::WHITE), x + 2.0, SLOT_Y, 4),
                ));
            }
            p.spawn((SlotArrows, Transform::from_xyz(slot_x(0), 0.0, 0.0)))
                .with_children(|p| {
                    let reach = SLOT_BOX.y / 2.0 + 7.0;
                    arrow(p, SLOT_Y + reach, true, GOLD);
                    arrow(p, SLOT_Y - reach, false, GOLD);
                });
            p.spawn(text_at(
                PixelText::new("UP/DOWN: LETTER  A: NEXT  B: BACK", Color::WHITE).shadowed(SHADOW),
                0.0,
                FOOTER_Y,
                1,
            ));
        });
}

fn update_name_entry(
    mut commands: Commands,
    controls: Res<Controls>,
    session: Res<Session>,
    mut entry: ResMut<NameEntry>,
    mut scores: ResMut<HighScoreTable>,
    mut slots: Query<(&Slot, &mut PixelText)>,
    mut boxes: Query<(&SlotBox, &mut Sprite)>,
    mut arrows: Query<&mut Transform, With<SlotArrows>>,
    mut next: ResMut<NextState<Screen>>,
) {
    let slot = entry.slot;
    let n = LETTERS.len();
    if controls.just_pressed(Button::Up) {
        entry.letters[slot] = (entry.letters[slot] + 1) % n;
    }
    if controls.just_pressed(Button::Down) {
        entry.letters[slot] = (entry.letters[slot] + n - 1) % n;
    }
    if controls.just_pressed(Button::B) && slot > 0 {
        entry.slot -= 1;
    }
    if controls.just_pressed(Button::A) || controls.just_pressed(Button::Start) {
        if slot + 1 < INITIALS_LEN {
            entry.slot += 1;
        } else {
            let initials: String = entry.letters.iter().map(|&i| LETTERS[i] as char).collect();
            if let Some(rank) = scores.insert(&initials, session.score) {
                commands.insert_resource(NewEntry(rank));
            }
            storage::store(HIGH_SCORES_KEY, &*scores);
            commands.insert_resource(ShowScoresFirst);
            next.set(Screen::Title);
            return;
        }
    }
    for (Slot(i), mut text) in &mut slots {
        let letter = (LETTERS[entry.letters[*i]] as char).to_string();
        let shown = if letter == " " {
            "_".to_string()
        } else {
            letter
        };
        let color = if *i == entry.slot { GOLD } else { Color::WHITE };
        if text.text != shown || text.color != color {
            text.text = shown;
            text.color = color;
        }
    }
    for (SlotBox(i), mut sprite) in &mut boxes {
        let color = if *i == entry.slot { GOLD } else { DIM };
        if sprite.color != color {
            sprite.color = color;
        }
    }
    for mut transform in &mut arrows {
        let x = slot_x(entry.slot);
        if transform.translation.x != x {
            transform.translation.x = x;
        }
    }
}

/// Bobs the slot arrows, a pixel at a time.
fn bob_arrows(time: Res<Time<Real>>, mut arrows: Query<&mut Transform, With<SlotArrows>>) {
    let y = if time.elapsed_secs() % 0.6 < 0.3 {
        0.0
    } else {
        1.0
    };
    for mut transform in &mut arrows {
        if transform.translation.y != y {
            transform.translation.y = y;
        }
    }
}

/// The colour a [`Rainbow`] shows `seconds` in.
pub(super) fn rainbow_at(seconds: f32) -> Color {
    let step = (seconds / RAINBOW_SECONDS) as usize;
    let colors = [
        GOLD,
        CABINETS[0].accent,
        CABINETS[1].accent,
        CABINETS[2].accent,
        CABINETS[3].accent,
    ];
    colors[step % colors.len()]
}

fn cycle_rainbow(time: Res<Time<Real>>, mut texts: Query<&mut PixelText, With<Rainbow>>) {
    let color = rainbow_at(time.elapsed_secs());
    for mut text in &mut texts {
        if text.color != color {
            text.color = color;
        }
    }
}

pub struct ResultsPlugin;

impl Plugin for ResultsPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(OnEnter(Screen::GameOver), spawn_result)
            .add_systems(OnEnter(Screen::NameEntry), spawn_name_entry)
            .add_systems(
                Update,
                (
                    (update_result, drop_letters).run_if(in_state(Screen::GameOver)),
                    (update_name_entry, bob_arrows).run_if(in_state(Screen::NameEntry)),
                    cycle_rainbow,
                ),
            );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_unranked_run_never_enters_the_high_score_table() {
        let tuning = crate::tuning::Tuning::default();
        let scores = HighScoreTable::default();
        let mut world = World::new();
        let mut queue = bevy::ecs::world::CommandQueue::default();
        let mut commands = Commands::new(&mut queue, &world);
        let mut run = Session::new_run(&tuning);
        run.score = 999_999;
        assert_eq!(
            after_result(&mut commands, &run, &scores),
            Screen::NameEntry
        );
        let mut unranked = Session::new_unranked_run(1, 0, &tuning);
        unranked.score = 999_999;
        assert_eq!(
            after_result(&mut commands, &unranked, &scores),
            Screen::Title
        );
        queue.apply(&mut world);
    }

    #[test]
    fn a_dropping_letter_starts_above_and_lands_on_its_place() {
        assert_eq!(drop_height(-1.0), DROP_FROM);
        assert_eq!(drop_height(0.0), DROP_FROM);
        let mid = drop_height(0.3 * DROP_SECONDS);
        assert!(mid > 0.0 && mid < DROP_FROM);
        // It bounces, then rests.
        assert!(drop_height(0.85 * DROP_SECONDS) > 0.5);
        assert!(drop_height(DROP_SECONDS).abs() < 0.01);
        assert!(drop_height(5.0).abs() < 0.01);
    }

    #[test]
    fn the_last_letter_has_landed_before_input_is_taken() {
        let letters = "PRACTICE OVER".len() as f32;
        assert!((letters - 1.0) * DROP_EVERY + DROP_SECONDS <= INPUT_DELAY + 0.5);
    }

    #[test]
    fn the_slots_and_their_arrows_fit_between_the_lines_around_them() {
        let top = SLOT_Y + SLOT_BOX.y / 2.0 + 7.0 + 3.0;
        let bottom = SLOT_Y - SLOT_BOX.y / 2.0 - 7.0 - 3.0;
        assert!(
            top < INITIALS_LABEL_Y - 6.0,
            "clear of ENTER YOUR INITIALS: {top}"
        );
        assert!(bottom > NIGHT_SCENE.horizon, "above the floor: {bottom}");
        assert!(slot_x(INITIALS_LEN - 1) - slot_x(0) > SLOT_BOX.x * 2.0);
    }
}
