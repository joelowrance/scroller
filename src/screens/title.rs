//! The title menu and Attract Mode, which flips to the High Score Table when
//! nobody is touching the controls.

use bevy::prelude::*;

use super::menu::Menu;
use super::results::{FOOTER_Y, NIGHT_SCENE, Rainbow};
use crate::cabinets::CABINETS;
use crate::demo::{self, DemoCursor};
use crate::display::{Backdrop, HALF_W};
use crate::flow::{Progress, Screen, continue_run, save_exists, start_new_run};
use crate::font::{Align, Blink, PixelText, text_at};
use crate::highscore::{HighScoreTable, ordinal};
use crate::input::{Button, Controls};
use crate::presentation::{arcade, logo, marquee};
use crate::tuning::Tuning;

const CONTINUE: &str = "CONTINUE";
const NEW_RUN: &str = "NEW RUN";
const PRACTICE: &str = "PRACTICE";
const NO: &str = "NO";
const YES: &str = "YES";

const TITLE_COLOR: Color = Color::srgb(1.0, 0.85, 0.2);
const MENU_COLOR: Color = Color::srgb(0.3, 0.9, 1.0);

/// The lit marquee behind the logo, in the logo's hot pink.
const MARQUEE_COLOR: Color = Color::srgb(1.0, 0.25, 0.65);
/// Centre and size of that marquee: it frames the logo and the line under it.
const MARQUEE_Y: f32 = 68.0;
const MARQUEE_SIZE: (usize, usize) = (184, 82);
const LOGO_Y: f32 = 74.0;
/// The arcade's top line: the best score on the table.
const TOP_LINE_Y: f32 = 114.0;
const SHADOW: Color = Color::srgb(0.04, 0.0, 0.08);
const DIM: Color = Color::srgb(0.5, 0.5, 0.55);
/// Height of the row of small Cabinet marquees, between the menu and
/// "PRESS A".
const CABINET_ROW_Y: f32 = -62.0;

#[derive(Component)]
struct TitlePanel;

/// Version and short git hash, shown small on the title screen.
const VERSION_LINE: &str = concat!("V", env!("CARGO_PKG_VERSION"), " ", env!("GIT_HASH"));

/// The display toggle, shown small beside the version.
const CRT_HINT: &str = "V: CRT";

#[derive(Component)]
struct ScoresPanel;

/// The High Score Table's lit sign, its size and centre.
const TABLE_SIZE_PX: (usize, usize) = (248, 214);
const TABLE_Y: f32 = -2.0;
const TABLE_HEADING_Y: f32 = 86.0;
const TABLE_COLUMNS_Y: f32 = 66.0;
const TABLE_FIRST_ROW_Y: f32 = 52.0;
const TABLE_ROW_STEP: f32 = 13.0;
/// Column positions: rank (left-aligned), initials (centred), score
/// (right-aligned).
const RANK_X: f32 = -100.0;
const NAME_X: f32 = -40.0;
const SCORE_X: f32 = 100.0;
/// The rows slide in from the right one after another each time the table
/// shows.
const SLIDE_FROM: f32 = 260.0;
const SLIDE_SECONDS: f32 = 0.25;
const SLIDE_EVERY: f32 = 0.07;
const SILVER: Color = Color::srgb(0.8, 0.85, 0.95);
const BRONZE: Color = Color::srgb(0.95, 0.6, 0.3);

/// A High Score Table row, sliding in `delay` seconds after the table shows.
#[derive(Component)]
struct SlideIn {
    delay: f32,
}

/// Where the score just entered sits on the table, so it is picked out the
/// first time the table shows.
#[derive(Resource)]
pub struct NewEntry(pub usize);

#[derive(Component)]
struct MainMenu;

#[derive(Component)]
struct ConfirmPanel;

/// Set before entering the Title to open on the High Score Table.
#[derive(Resource)]
pub struct ShowScoresFirst;

#[derive(Resource)]
struct Attract {
    idle: Timer,
    showing_scores: bool,
}

fn spawn(
    mut commands: Commands,
    tuning: Res<Tuning>,
    scores: Res<HighScoreTable>,
    progress: Res<Progress>,
    show_scores: Option<Res<ShowScoresFirst>>,
    new_entry: Option<Res<NewEntry>>,
    mut backdrop: ResMut<Backdrop>,
    mut images: ResMut<Assets<Image>>,
    mut layouts: ResMut<Assets<TextureAtlasLayout>>,
) {
    backdrop.0 = Color::srgb(0.02, 0.0, 0.06);
    let showing_scores = show_scores.is_some();
    commands.remove_resource::<ShowScoresFirst>();
    let new_entry = new_entry.map(|e| e.0);
    commands.remove_resource::<NewEntry>();
    commands.spawn((
        arcade::bundle(NIGHT_SCENE, &mut images, &mut layouts),
        DespawnOnExit(Screen::Title),
    ));
    commands.insert_resource(Attract {
        idle: Timer::from_seconds(tuning.attract_panel_seconds.max(1.0), TimerMode::Repeating),
        showing_scores,
    });

    let visible = |show: bool| {
        if show {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        }
    };

    // Title panel: logo and menu.
    let mut items = Vec::new();
    if save_exists() {
        items.push(CONTINUE);
    }
    items.push(NEW_RUN);
    if progress.cleared.iter().any(|c| *c) {
        items.push(PRACTICE);
    }
    let menu = Menu {
        active: !showing_scores,
        ..Menu::new(items, MENU_COLOR)
    }
    .spawn(&mut commands, -10.0);
    commands.entity(menu).insert(MainMenu);
    commands
        .spawn((
            TitlePanel,
            Transform::default(),
            visible(!showing_scores),
            DespawnOnExit(Screen::Title),
        ))
        .add_child(menu)
        .with_children(|p| {
            p.spawn((
                marquee::frame_bundle(
                    MARQUEE_SIZE.0,
                    MARQUEE_SIZE.1,
                    MARQUEE_COLOR,
                    marquee::BIG,
                    &mut images,
                    &mut layouts,
                ),
                Transform::from_xyz(0.0, MARQUEE_Y, 5.0),
            ));
            // Each Cabinet is its own arcade machine: its marquee, small,
            // in a row.
            let sizes: Vec<usize> = CABINETS
                .iter()
                .map(|c| marquee::size(c.marquee, marquee::SMALL).0)
                .collect();
            let gap = marquee::TITLE_ROW_GAP;
            let total = sizes.iter().sum::<usize>() + gap * (sizes.len() - 1);
            let mut left = -(total as f32) / 2.0;
            for (info, w) in CABINETS.iter().zip(sizes) {
                p.spawn((
                    marquee::bundle(
                        info.marquee,
                        info.accent,
                        marquee::SMALL,
                        &mut images,
                        &mut layouts,
                    ),
                    Transform::from_xyz((left + w as f32 / 2.0).round(), CABINET_ROW_Y, 5.0),
                ));
                left += (w + gap) as f32;
            }
            p.spawn((
                logo::bundle(&mut images, &mut layouts),
                Transform::from_xyz(0.0, LOGO_Y, 10.0),
            ));
            p.spawn(text_at(
                PixelText::new("AN 80S ARCADE MASHUP", Color::WHITE),
                0.0,
                LOGO_Y - 38.0,
                1,
            ));
            if let Some(best) = scores.entries.first() {
                p.spawn(text_at(
                    PixelText::new(
                        format!("HI-SCORE {}  {}", best.score, best.initials),
                        TITLE_COLOR,
                    )
                    .shadowed(SHADOW),
                    0.0,
                    TOP_LINE_Y,
                    1,
                ));
            }
            p.spawn(text_at(
                PixelText::new("FREE PLAY", DIM).shadowed(SHADOW),
                0.0,
                FOOTER_Y,
                1,
            ));
            p.spawn(text_at(
                PixelText::new(VERSION_LINE, DIM)
                    .aligned(Align::Left)
                    .shadowed(SHADOW),
                -HALF_W + 4.0,
                FOOTER_Y,
                1,
            ));
            p.spawn(text_at(
                PixelText::new(CRT_HINT, DIM)
                    .aligned(Align::Right)
                    .shadowed(SHADOW),
                HALF_W - 4.0,
                FOOTER_Y,
                1,
            ));
            p.spawn((
                text_at(
                    PixelText::new("PRESS A", Color::WHITE).shadowed(SHADOW),
                    0.0,
                    -90.0,
                    1,
                ),
                Blink::every(0.5),
            ));
        });

    // Confirmation when starting a new Run would abandon the Save.
    let confirm_menu = Menu {
        active: false,
        ..Menu::new(vec![NO, YES], MENU_COLOR)
    }
    .spawn(&mut commands, -30.0);
    commands
        .spawn((
            ConfirmPanel,
            Transform::default(),
            Visibility::Hidden,
            DespawnOnExit(Screen::Title),
        ))
        .add_child(confirm_menu)
        .with_children(|p| {
            p.spawn(text_at(
                PixelText::new("ABANDON YOUR SAVED RUN?", TITLE_COLOR),
                0.0,
                10.0,
                1,
            ));
        });

    // High Score Table panel: a lit sign, rows sliding in.
    commands
        .spawn((
            ScoresPanel,
            Transform::default(),
            visible(showing_scores),
            DespawnOnExit(Screen::Title),
        ))
        .with_children(|p| {
            p.spawn((
                marquee::frame_bundle(
                    TABLE_SIZE_PX.0,
                    TABLE_SIZE_PX.1,
                    MARQUEE_COLOR,
                    marquee::BIG,
                    &mut images,
                    &mut layouts,
                ),
                Transform::from_xyz(0.0, TABLE_Y, 5.0),
            ));
            p.spawn(text_at(
                PixelText::new("HIGH SCORES", TITLE_COLOR).shadowed(SHADOW),
                0.0,
                TABLE_HEADING_Y,
                2,
            ));
            for (text, x, align) in [
                ("RANK", RANK_X, Align::Left),
                ("NAME", NAME_X, Align::Center),
                ("SCORE", SCORE_X, Align::Right),
            ] {
                p.spawn(text_at(
                    PixelText::new(text, MENU_COLOR).aligned(align),
                    x,
                    TABLE_COLUMNS_Y,
                    1,
                ));
            }
            for (i, entry) in scores.entries.iter().enumerate() {
                let color = row_color(i);
                let new = new_entry == Some(i);
                let score = entry.score.to_string();
                p.spawn((
                    SlideIn {
                        delay: i as f32 * SLIDE_EVERY,
                    },
                    Transform::from_xyz(
                        SLIDE_FROM,
                        TABLE_FIRST_ROW_Y - i as f32 * TABLE_ROW_STEP,
                        10.0,
                    ),
                    Visibility::default(),
                ))
                .with_children(|row| {
                    let mut cell = |text: String, color: Color, x: f32, align: Align| {
                        let mut e = row.spawn(text_at(
                            PixelText::new(text, color).aligned(align).shadowed(SHADOW),
                            x,
                            0.0,
                            1,
                        ));
                        if new {
                            e.insert(Rainbow);
                        }
                    };
                    cell(ordinal(i), color, RANK_X, Align::Left);
                    cell(entry.initials.clone(), color, NAME_X, Align::Center);
                    cell(
                        leader(&score),
                        DIM,
                        SCORE_X - (score.len() as f32 + 1.0) * 6.0,
                        Align::Right,
                    );
                    cell(score, color, SCORE_X, Align::Right);
                });
            }
            p.spawn((
                text_at(
                    PixelText::new("PRESS A", Color::WHITE).shadowed(SHADOW),
                    0.0,
                    TABLE_FIRST_ROW_Y - 10.5 * TABLE_ROW_STEP,
                    1,
                ),
                Blink::every(0.5),
            ));
        });
}

/// A row's colour: gold, silver and bronze for the top three, then white.
fn row_color(rank: usize) -> Color {
    match rank {
        0 => TITLE_COLOR,
        1 => SILVER,
        2 => BRONZE,
        _ => Color::WHITE,
    }
}

/// The dotted leader from the initials to a score, as long as fits.
fn leader(score: &str) -> String {
    let from = NAME_X + 16.0;
    let to = SCORE_X - (score.len() as f32 + 1.0) * 6.0;
    ".".repeat(((to - from) / 6.0).max(0.0) as usize)
}

/// How far right of its place a row is, `t` seconds after it starts sliding.
fn slide_offset(t: f32) -> f32 {
    let k = (t / SLIDE_SECONDS).clamp(0.0, 1.0);
    let ease = 1.0 - (1.0 - k) * (1.0 - k);
    (SLIDE_FROM * (1.0 - ease)).round()
}

/// Slides the table's rows in each time it shows.
fn slide_rows(
    time: Res<Time<Real>>,
    mut age: Local<f32>,
    panel: Single<&InheritedVisibility, With<ScoresPanel>>,
    mut rows: Query<(&SlideIn, &mut Transform)>,
) {
    if panel.get() {
        *age += time.delta_secs();
    } else {
        *age = 0.0;
    }
    for (slide, mut transform) in &mut rows {
        let x = slide_offset(*age - slide.delay);
        if transform.translation.x != x {
            transform.translation.x = x;
        }
    }
}

fn update(
    mut commands: Commands,
    time: Res<Time<Real>>,
    controls: Res<Controls>,
    tuning: Res<Tuning>,
    mut attract: ResMut<Attract>,
    mut cursor: ResMut<DemoCursor>,
    mut next: ResMut<NextState<Screen>>,
    mut main_menu: Single<&mut Menu, (With<MainMenu>, Without<ConfirmPanel>)>,
    mut confirm_menu: Single<&mut Menu, Without<MainMenu>>,
    mut panels: ParamSet<(
        Single<&mut Visibility, With<TitlePanel>>,
        Single<&mut Visibility, With<ScoresPanel>>,
        Single<&mut Visibility, With<ConfirmPanel>>,
    )>,
) {
    let confirming = confirm_menu.active;

    // Attract Mode: flip panels when idle; any input returns to the title.
    if controls.any_just_pressed() {
        attract.idle.reset();
        if attract.showing_scores {
            attract.showing_scores = false;
            main_menu.active = true;
            **panels.p0() = Visibility::Inherited;
            **panels.p1() = Visibility::Hidden;
            return;
        }
    } else if !confirming && attract.idle.tick(time.delta()).just_finished() {
        if !attract.showing_scores {
            // Title, then a few seconds of gameplay, then the High Score Table.
            demo::start(&mut commands, &mut cursor, &tuning, &mut next);
            return;
        }
        attract.showing_scores = false;
        main_menu.active = true;
        **panels.p0() = Visibility::Inherited;
        **panels.p1() = Visibility::Hidden;
        return;
    }

    if confirming {
        let cancel = controls.just_pressed(Button::B)
            || (controls.just_pressed(Button::A) && confirm_menu.selected_item() == NO);
        if controls.just_pressed(Button::A) && confirm_menu.selected_item() == YES {
            start_new_run(&mut commands, &tuning, &mut next);
        } else if cancel {
            confirm_menu.active = false;
            main_menu.active = true;
            **panels.p0() = Visibility::Inherited;
            **panels.p2() = Visibility::Hidden;
        }
        return;
    }

    if !controls.just_pressed(Button::A) && !controls.just_pressed(Button::Start) {
        return;
    }
    match main_menu.selected_item() {
        CONTINUE => {
            if !continue_run(&mut commands, &mut next) {
                // The Save was unreadable; rebuild the menu without it.
                next.set(Screen::Title);
            }
        }
        NEW_RUN if save_exists() => {
            main_menu.active = false;
            confirm_menu.active = true;
            confirm_menu.selected = 0;
            **panels.p0() = Visibility::Hidden;
            **panels.p2() = Visibility::Inherited;
        }
        NEW_RUN => start_new_run(&mut commands, &tuning, &mut next),
        PRACTICE => next.set(Screen::PracticeSelect),
        _ => {}
    }
}

pub struct TitlePlugin;

impl Plugin for TitlePlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(OnEnter(Screen::Title), spawn)
            .add_systems(Update, (update, slide_rows).run_if(in_state(Screen::Title)));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::highscore::TABLE_SIZE;

    #[test]
    fn rows_slide_in_and_settle_on_their_place() {
        assert_eq!(slide_offset(-1.0), SLIDE_FROM);
        assert!(slide_offset(SLIDE_SECONDS / 2.0) < SLIDE_FROM / 2.0);
        assert_eq!(slide_offset(SLIDE_SECONDS), 0.0);
    }

    #[test]
    fn the_table_fits_inside_its_sign() {
        let inner_bottom = TABLE_Y - TABLE_SIZE_PX.1 as f32 / 2.0 + 8.0;
        let last_row = TABLE_FIRST_ROW_Y - (TABLE_SIZE - 1) as f32 * TABLE_ROW_STEP;
        let press_a = TABLE_FIRST_ROW_Y - 10.5 * TABLE_ROW_STEP;
        assert!(press_a < last_row - 8.0 && press_a - 4.0 > inner_bottom);
        let inner_top = TABLE_Y + TABLE_SIZE_PX.1 as f32 / 2.0 - 8.0;
        assert!(TABLE_HEADING_Y + 7.0 < inner_top);
    }

    #[test]
    fn a_leader_fills_the_gap_before_any_score() {
        assert!(leader("5000").len() > leader("1234567").len());
        assert!(!leader("9999999").is_empty());
    }
}
