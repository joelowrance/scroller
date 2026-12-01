//! The Stage Card shown before each Stage. After a Stage is cleared it also
//! tells the player the Run is saved and offers a safe place to quit.
//!
//! The card is framed like a marquee: dark bands top and bottom edged in the
//! Cabinet's accent, the Cabinet's name in an outlined panel, and a Run map
//! of all eight Stages (each Cabinet's two in its own accent colour) showing
//! what is cleared and which Stage is next. The headline, the panel and the
//! Stage number slide in as the card opens; everything settles on whole
//! pixels within half a second.

use bevy::prelude::*;

use crate::cabinets::{CABINET_COUNT, CABINETS};
use crate::display::{Backdrop, HALF_H, HALF_W, WIDTH};
use crate::flow::{CardReason, Screen, save_exists};
use crate::font::{Blink, PixelText, text_at};
use crate::input::{Button, Controls};
use crate::run::{Mode, STAGES_PER_CABINET, Session};

const DIM: Color = Color::srgb(0.6, 0.6, 0.6);
const SHADOW: Color = Color::BLACK;
const BAND_H: f32 = 18.0;
const BAND_COLOR: Color = Color::srgba(0.0, 0.0, 0.0, 0.55);
const PANEL_W: f32 = 264.0;
const PANEL_H: f32 = 46.0;
const PANEL_Y: f32 = 17.0;
const PANEL_COLOR: Color = Color::srgba(0.0, 0.0, 0.0, 0.4);
/// The Run map: one segment per Stage, a wider gap between Cabinets.
const MAP_Y: f32 = -58.0;
const SEGMENT: Vec2 = Vec2::new(14.0, 4.0);
const SEGMENT_GAP: f32 = 2.0;
const CABINET_GAP: f32 = 8.0;
/// How dark a Stage still to come is drawn, as a fraction of its accent.
const UNPLAYED_SHADE: f32 = 0.3;
const SLIDE_SECONDS: f32 = 0.35;

/// Slides an entity to where it was spawned, from `offset` away, easing out.
#[derive(Component)]
struct SlideIn {
    rest: Vec3,
    offset: Vec3,
    delay: f32,
    elapsed: f32,
}

impl SlideIn {
    fn new(rest: Vec3, offset: Vec2, delay: f32) -> Self {
        Self {
            rest,
            offset: offset.extend(0.0),
            delay,
            elapsed: 0.0,
        }
    }

    /// Where the entity is after `elapsed` seconds, on whole pixels.
    fn position(&self) -> Vec3 {
        let t = ((self.elapsed - self.delay) / SLIDE_SECONDS).clamp(0.0, 1.0);
        let ease = 1.0 - (1.0 - t).powi(3);
        let at = self.rest + self.offset * (1.0 - ease);
        Vec3::new(at.x.round(), at.y.round(), at.z)
    }
}

/// How a Stage of the Run is drawn on the map.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum MapStage {
    Cleared,
    Next,
    Ahead,
}

/// Where `(cabinet, stage)` stands, given the Stage about to be played.
/// Only a Run has cleared anything: in Practice (or the Demo) the earlier
/// Stages stay dark, so the map shows where the Stage sits, not progress.
fn map_stage(cabinet: usize, stage: usize, session: &Session) -> MapStage {
    match (cabinet, stage).cmp(&(session.cabinet, session.stage)) {
        std::cmp::Ordering::Less if session.mode == Mode::Run => MapStage::Cleared,
        std::cmp::Ordering::Less => MapStage::Ahead,
        std::cmp::Ordering::Equal => MapStage::Next,
        std::cmp::Ordering::Greater => MapStage::Ahead,
    }
}

/// Centre x of each map segment, in Run order.
fn map_xs() -> Vec<f32> {
    let cabinet_w = STAGES_PER_CABINET as f32 * (SEGMENT.x + SEGMENT_GAP) - SEGMENT_GAP;
    let total = CABINET_COUNT as f32 * (cabinet_w + CABINET_GAP) - CABINET_GAP;
    (0..CABINET_COUNT)
        .flat_map(|c| (0..STAGES_PER_CABINET).map(move |s| (c, s)))
        .map(|(c, s)| {
            -total / 2.0
                + c as f32 * (cabinet_w + CABINET_GAP)
                + s as f32 * (SEGMENT.x + SEGMENT_GAP)
                + SEGMENT.x / 2.0
        })
        .collect()
}

fn shaded(color: Color, by: f32) -> Color {
    let c = color.to_srgba();
    Color::srgb(c.red * by, c.green * by, c.blue * by)
}

fn spawn(
    mut commands: Commands,
    session: Res<Session>,
    reason: Res<CardReason>,
    mut backdrop: ResMut<Backdrop>,
) {
    let cabinet = &CABINETS[session.cabinet];
    let accent = cabinet.accent;
    backdrop.0 = cabinet.backdrop;

    let headline = match *reason {
        CardReason::NewRun => "GET READY!",
        CardReason::Resumed => "WELCOME BACK!",
        CardReason::StageCleared => "STAGE CLEAR!",
        CardReason::AfterTransition => "GET READY!",
        CardReason::Practice => "PRACTICE",
    };
    let can_quit = session.mode == Mode::Run && save_exists();
    let saved_line = if *reason == CardReason::StageCleared && can_quit {
        "PROGRESS SAVED"
    } else {
        ""
    };
    let prompt = if can_quit {
        "A: PLAY    B: QUIT, RESUME LATER"
    } else {
        "A: PLAY"
    };
    let text = |s: &str, color: Color| PixelText::new(s, color).shadowed(SHADOW);
    let slide = |y: f32, scale: f32, from: Vec2, delay: f32| {
        let slide = SlideIn::new(Vec3::new(0.0, y, 10.0), from, delay);
        (
            Transform::from_translation(slide.position()).with_scale(Vec3::splat(scale)),
            slide,
        )
    };

    commands
        .spawn((
            Transform::default(),
            Visibility::default(),
            DespawnOnExit(Screen::StageCard),
        ))
        .with_children(|p| {
            // Letterbox bands, edged in the accent.
            let band_w = WIDTH as f32;
            for side in [1.0, -1.0] {
                let band_y = side * (HALF_H - BAND_H / 2.0);
                p.spawn((
                    Sprite::from_color(BAND_COLOR, Vec2::new(band_w, BAND_H)),
                    Transform::from_xyz(0.0, band_y, 1.0),
                ));
                let edge_y = side * (HALF_H - BAND_H - 0.5);
                p.spawn((
                    Sprite::from_color(accent, Vec2::new(band_w, 1.0)),
                    Transform::from_xyz(0.0, edge_y, 1.0),
                ));
                // A short double rule at each end of the band.
                for x in [-1.0, 1.0] {
                    for (i, w) in [24.0, 12.0].into_iter().enumerate() {
                        let y = edge_y + side * (3.0 + 2.0 * i as f32);
                        p.spawn((
                            Sprite::from_color(accent, Vec2::new(w, 1.0)),
                            Transform::from_xyz(x * (HALF_W - 8.0 - w / 2.0), y, 1.0),
                        ));
                    }
                }
            }

            p.spawn((
                text(headline, Color::WHITE),
                slide(80.0, 2.0, Vec2::new(0.0, 60.0), 0.0),
            ));
            p.spawn(text_at(text(saved_line, DIM), 0.0, 62.0, 1));

            // The marquee panel slides in from the left.
            p.spawn((
                slide(0.0, 1.0, Vec2::new(-(WIDTH as f32), 0.0), 0.08),
                Visibility::default(),
            ))
            .with_children(|panel| {
                panel.spawn((
                    Sprite::from_color(PANEL_COLOR, Vec2::new(PANEL_W, PANEL_H)),
                    Transform::from_xyz(0.0, PANEL_Y, 2.0),
                ));
                // Outline, with the corners left out for a bevelled look.
                for side in [1.0, -1.0] {
                    panel.spawn((
                        Sprite::from_color(accent, Vec2::new(PANEL_W - 2.0, 1.0)),
                        Transform::from_xyz(0.0, PANEL_Y + side * (PANEL_H / 2.0 - 0.5), 3.0),
                    ));
                    panel.spawn((
                        Sprite::from_color(accent, Vec2::new(1.0, PANEL_H - 2.0)),
                        Transform::from_xyz(side * (PANEL_W / 2.0 - 0.5), PANEL_Y, 3.0),
                    ));
                }
                panel.spawn(text_at(text(cabinet.marquee, accent), 0.0, 27.0, 2));
                panel.spawn(text_at(
                    text(
                        &format!("CABINET {}  {}", session.cabinet + 1, cabinet.genre),
                        shaded(accent, 0.8),
                    ),
                    0.0,
                    5.0,
                    1,
                ));
            });

            p.spawn((
                text(&format!("STAGE {}", session.stage + 1), Color::WHITE),
                slide(-25.0, 3.0, Vec2::new(WIDTH as f32, 0.0), 0.16),
            ));

            // The Run map.
            let order =
                (0..CABINET_COUNT).flat_map(|c| (0..STAGES_PER_CABINET).map(move |s| (c, s)));
            for ((c, s), x) in order.zip(map_xs()) {
                let color = CABINETS[c].accent;
                let at = Transform::from_xyz(x, MAP_Y, 5.0);
                let shadow = Transform::from_xyz(x + 1.0, MAP_Y - 1.0, 4.0);
                p.spawn((Sprite::from_color(SHADOW, SEGMENT), shadow));
                match map_stage(c, s, &session) {
                    MapStage::Cleared => {
                        p.spawn((Sprite::from_color(color, SEGMENT), at));
                    }
                    MapStage::Ahead => {
                        p.spawn((
                            Sprite::from_color(shaded(color, UNPLAYED_SHADE), SEGMENT),
                            at,
                        ));
                    }
                    MapStage::Next => {
                        p.spawn((
                            Sprite::from_color(shaded(color, UNPLAYED_SHADE), SEGMENT),
                            at,
                        ));
                        p.spawn((
                            Sprite::from_color(Color::WHITE, SEGMENT),
                            at.with_translation(at.translation.with_z(6.0)),
                            Blink::every(0.25),
                        ));
                        // A pointer above the Stage about to be played.
                        for (row, w) in [2.0, 4.0, 6.0].into_iter().enumerate() {
                            p.spawn((
                                Sprite::from_color(Color::WHITE, Vec2::new(w, 1.0)),
                                Transform::from_xyz(
                                    x,
                                    MAP_Y + SEGMENT.y / 2.0 + 2.5 + row as f32,
                                    6.0,
                                ),
                            ));
                        }
                    }
                }
            }

            p.spawn((
                text_at(text(prompt, Color::WHITE), 0.0, -86.0, 1),
                Blink::every(0.5),
            ));
        });
}

fn slide_in(time: Res<Time<Real>>, mut slides: Query<(&mut SlideIn, &mut Transform)>) {
    for (mut slide, mut transform) in &mut slides {
        if slide.elapsed > slide.delay + SLIDE_SECONDS {
            continue;
        }
        slide.elapsed += time.delta_secs();
        let at = slide.position();
        transform.translation = at;
    }
}

fn update(controls: Res<Controls>, session: Res<Session>, mut next: ResMut<NextState<Screen>>) {
    if controls.just_pressed(Button::A) || controls.just_pressed(Button::Start) {
        next.set(Screen::Playing);
    } else if controls.just_pressed(Button::B) && session.mode == Mode::Run && save_exists() {
        // The Save stays on disk; Continue on the title picks it up.
        next.set(Screen::Title);
    }
}

pub struct StageCardPlugin;

impl Plugin for StageCardPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(OnEnter(Screen::StageCard), spawn)
            .add_systems(
                Update,
                (update, slide_in).run_if(in_state(Screen::StageCard)),
            );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn slides_settle_on_their_spot() {
        let rest = Vec3::new(0.0, -25.0, 10.0);
        let mut slide = SlideIn::new(rest, Vec2::new(320.0, 0.0), 0.1);
        assert_eq!(slide.position(), rest + Vec3::X * 320.0);
        slide.elapsed = 0.1 + SLIDE_SECONDS / 2.0;
        let mid = slide.position();
        assert!(mid.x > 0.0 && mid.x < 320.0 && mid.x == mid.x.round());
        slide.elapsed = 1.0;
        assert_eq!(slide.position(), rest);
    }

    #[test]
    fn run_map_marks_cleared_next_and_ahead() {
        let mut session = Session::new_run(&crate::tuning::Tuning::default());
        session.cabinet = 1;
        session.stage = 1;
        assert_eq!(map_stage(0, 1, &session), MapStage::Cleared);
        assert_eq!(map_stage(1, 0, &session), MapStage::Cleared);
        assert_eq!(map_stage(1, 1, &session), MapStage::Next);
        assert_eq!(map_stage(2, 0, &session), MapStage::Ahead);
    }

    #[test]
    fn practice_marks_nothing_cleared() {
        let session = Session::new_practice(2, &crate::tuning::Tuning::default());
        assert_eq!(map_stage(0, 0, &session), MapStage::Ahead);
        assert_eq!(map_stage(1, 1, &session), MapStage::Ahead);
        assert_eq!(map_stage(2, 0, &session), MapStage::Next);
    }

    #[test]
    fn run_map_is_centred_on_whole_pixels() {
        let xs = map_xs();
        assert_eq!(xs.len(), CABINET_COUNT * STAGES_PER_CABINET);
        let left = xs[0] - SEGMENT.x / 2.0;
        let right = xs[xs.len() - 1] + SEGMENT.x / 2.0;
        assert_eq!(left, -right);
        assert!(xs.iter().all(|x| (x - SEGMENT.x / 2.0).fract() == 0.0));
    }
}
