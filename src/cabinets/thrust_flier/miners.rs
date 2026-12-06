//! Miners and the Stage's score (docs/cabinets/2-thrust-flier.md, "Miners"
//! and "Scoring").
//!
//! A Miner waits on a Pad, waving. Land there and stay landed
//! `miner.board_seconds` and they run aboard: rescued for good, even if the
//! Wren is lost later. Taking off sooner leaves them waiting.
//!
//! Points paid here: each Miner, every Miner in the Stage (when the last one
//! boards), a soft landing once per Pad, and on the Exit Pad the fuel left,
//! the Stage clear and the no-miss bonus. [`perfect_stage`] adds up what a
//! perfect Stage is worth, for the balance test.

use bevy::prelude::*;

use super::CABINET;
use super::cavern::{Cavern, CavernCamera, PadKind};
use super::flight::State;
use super::tuning::ThrustFlierTuning;
use super::wren::{Pilot, Wren, WrenLanded};
use crate::audio::{PlaySfx, Sfx};
use crate::cabinets::{LifeLost, ScoreGained};
use crate::display::{HALF_H, HALF_W};
use crate::flow::Screen;
use crate::font::{Align, PixelText, text_at};
use crate::sprites::{SpriteAnimation, Sprites};
use crate::tuning::Tuning;

use super::palette::FOAM;

/// The Miner sprite is 5×8; it stands this far in from the Pad's left end,
/// clear of the Pad's lamp post.
const MINER_HALF_H: f32 = 4.0;
const MINER_INSET: f32 = 7.0;
const WAVE_FRAMES: [usize; 2] = [0, 1];
/// The four-step stride (`c2_miner` frames 2-5).
const RUN_FRAMES: [usize; 4] = [2, 4, 3, 5];
const FRAME_SECONDS: f32 = 0.2;
/// Seconds per frame of the run.
const RUN_SECONDS: f32 = 0.1;
/// With the Wren this close (px), the Miner waves faster and hops.
const CHEER_RANGE: f32 = 64.0;
const CHEER_SECONDS: f32 = 0.12;

/// The Stage's Miners and points so far.
#[derive(Resource, Clone, Debug, Default)]
pub struct StageScore {
    /// Per Pad: a Miner rescued from it.
    pub rescued: Vec<bool>,
    /// Per Pad: a soft landing already paid.
    pub soft_paid: Vec<bool>,
    /// Seconds landed on a Miner's Pad, toward boarding.
    pub boarding: f32,
    /// Lives lost in this Stage.
    pub misses: u32,
}

impl StageScore {
    pub fn new(cavern: &Cavern) -> Self {
        Self {
            rescued: vec![false; cavern.pads.len()],
            soft_paid: vec![false; cavern.pads.len()],
            ..Self::default()
        }
    }

    pub fn aboard(&self) -> usize {
        self.rescued.iter().filter(|&&r| r).count()
    }
}

/// Miners in a cavern.
pub fn miner_count(cavern: &Cavern) -> usize {
    cavern.pads.iter().filter(|p| p.miner).count()
}

/// Points for touching down on `pad` at `speed`: a soft landing, once per
/// Pad.
pub fn landing_points(
    score: &mut StageScore,
    pad: usize,
    speed: f32,
    t: &ThrustFlierTuning,
) -> u64 {
    if speed <= t.landing.soft_speed && !std::mem::replace(&mut score.soft_paid[pad], true) {
        t.score.soft_landing
    } else {
        0
    }
}

/// Points for landing on the Exit Pad with `fuel` left.
pub fn exit_points(fuel: f32, misses: u32, t: &ThrustFlierTuning) -> u64 {
    let s = &t.score;
    fuel.max(0.0).floor() as u64 * s.fuel_per_unit
        + s.stage_clear
        + if misses == 0 { s.no_miss } else { 0 }
}

/// Points for a Miner boarding: theirs, plus the all-Miners bonus for the
/// last one.
pub fn rescue_points(
    score: &mut StageScore,
    pad: usize,
    total: usize,
    t: &ThrustFlierTuning,
) -> u64 {
    score.rescued[pad] = true;
    t.score.miner
        + if score.aboard() == total {
            t.score.all_miners
        } else {
            0
        }
}

/// The share of flying time spent thrusting while hovering (doc, "Fuel").
#[cfg(test)]
const HOVER_DUTY: f32 = 0.4;

/// What a perfect Stage is worth: every Miner, every soft landing, every
/// enemy of the Static, the clear and no-miss bonuses, and the fuel left on
/// the Exit Pad after flying the last leg from the Pad before it at the
/// reference pace (thrusting [`HOVER_DUTY`] of the time). Power-ups taken at
/// their max are not counted: a perfect player takes each once.
#[cfg(test)]
pub fn perfect_stage(cavern: &Cavern, t: &ThrustFlierTuning) -> u64 {
    let s = &t.score;
    let miners = miner_count(cavern) as u64;
    let all_miners = if miners > 0 { s.all_miners } else { 0 };
    // Every Pad but the Launch Pad, where the Wren starts.
    let landings = cavern
        .pads
        .iter()
        .filter(|p| p.kind != PadKind::Launch)
        .count() as u64;
    let enemies: u64 = cavern
        .spawns
        .iter()
        .filter_map(|sp| enemy_score(&sp.kind, t))
        .sum();
    // The route from the last landing before the Exit Pad.
    let route = &cavern.route;
    let last_landing = route[..route.len().saturating_sub(1)]
        .iter()
        .rposition(|&p| super::autopilot::landing_pad(cavern, p).is_some())
        .unwrap_or(0);
    let leg: f32 = route[last_landing..]
        .windows(2)
        .map(|w| w[0].distance(w[1]))
        .sum();
    let fuel = t.fuel.tank - t.fuel.burn * HOVER_DUTY * leg / super::PACE_SPEED;
    miners * s.miner + all_miners + landings * s.soft_landing + enemies + exit_points(fuel, 0, t)
}

/// The points for destroying a spawn of the Static, by its Stage file kind.
#[cfg(test)]
pub fn enemy_score(kind: &str, t: &ThrustFlierTuning) -> Option<u64> {
    let e = &t.enemies;
    Some(match kind {
        "bloom" | "pulse_bloom" => e.bloom.score,
        "drifter" => e.drifter.score,
        "spitter" => e.spitter.score,
        "veil" => e.veil.score,
        _ => return None,
    })
}

/// A Miner waiting on Pad `pad`.
#[derive(Component)]
pub struct Miner {
    pad: usize,
    /// Where they stand, in cavern space.
    home: Vec2,
    /// How far they have run toward the Wren, 0 to 1.
    run: f32,
}

/// The "MINERS n/m" line beside the fuel gauge.
#[derive(Component)]
pub struct MinerCount;

pub(super) fn spawn_miners(commands: &mut Commands, sprites: &Sprites, cavern: &Cavern) {
    for (pad, p) in cavern.pads.iter().enumerate().filter(|(_, p)| p.miner) {
        commands.spawn((
            Miner {
                pad,
                home: Vec2::new(p.left + MINER_INSET, p.top + MINER_HALF_H),
                run: 0.0,
            },
            sprites.sprite("c2_miner", CABINET),
            SpriteAnimation::looping(WAVE_FRAMES, FRAME_SECONDS),
            Transform::from_xyz(0.0, 0.0, 4.0),
            DespawnOnExit(Screen::Playing),
        ));
    }
    let total = miner_count(cavern);
    if total > 0 {
        commands.spawn((
            MinerCount,
            text_at(
                PixelText::new(format!("MINERS 0/{total}"), FOAM).aligned(Align::Left),
                -HALF_W + 50.0,
                -HALF_H + 4.0,
                1,
            ),
            DespawnOnExit(Screen::Playing),
        ));
    }
}

/// Counts lost lives for the no-miss bonus. Not held by hit-stop, which is
/// when a life is lost.
pub(super) fn count_misses(mut lost: MessageReader<LifeLost>, mut stage: ResMut<StageScore>) {
    stage.misses += lost.read().count() as u32;
}

/// Soft landings, boarding Miners and the Exit Pad's points.
#[allow(clippy::too_many_arguments)]
pub(super) fn score(
    mut commands: Commands,
    time: Res<Time>,
    tuning: Res<Tuning>,
    cavern: Res<Cavern>,
    camera: Res<CavernCamera>,
    pilot: Single<&Pilot, With<Wren>>,
    mut stage: ResMut<StageScore>,
    mut landed: MessageReader<WrenLanded>,
    mut miners: Query<(
        Entity,
        &mut Miner,
        &mut Transform,
        &mut Sprite,
        &mut SpriteAnimation,
    )>,
    mut count: Query<&mut PixelText, With<MinerCount>>,
    mut points: MessageWriter<ScoreGained>,
    mut sfx: MessageWriter<PlaySfx>,
) {
    let t = &tuning.thrust_flier;
    for l in landed.read() {
        sfx.write(PlaySfx(Sfx::PadClunk));
        let soft = landing_points(&mut stage, l.pad, l.speed, t);
        if soft > 0 {
            points.write(ScoreGained(soft));
            sfx.write(PlaySfx(Sfx::SoftLanding));
        }
        if cavern.pads[l.pad].kind == PadKind::Exit {
            points.write(ScoreGained(exit_points(pilot.flight.fuel, stage.misses, t)));
        }
    }

    // Boarding: the Wren must stay landed on the Miner's Pad.
    let on = match pilot.flight.state {
        State::Landed(pad) if cavern.pads[pad].miner && !stage.rescued[pad] => Some(pad),
        _ => None,
    };
    if on.is_some() {
        stage.boarding += time.delta_secs();
    } else {
        stage.boarding = 0.0;
    }
    let board = (stage.boarding / t.miner.board_seconds.max(0.01)).min(1.0);
    let total = miner_count(&cavern);
    for (entity, mut miner, mut transform, mut sprite, mut animation) in &mut miners {
        let running = on == Some(miner.pad);
        miner.run = if running { board } else { 0.0 };
        let (look, hop) = miner_look(
            running,
            miner.home.distance(pilot.flight.pos),
            animation.current(),
        );
        if animation.frames != look.frames {
            animation.frames = look.frames.to_vec();
        }
        animation.frame_time = look.seconds;
        let x = miner.home.x + (pilot.flight.pos.x - miner.home.x) * miner.run;
        sprite.flip_x = pilot.flight.pos.x < miner.home.x;
        let at = camera.to_screen(Vec2::new(x, miner.home.y + hop));
        transform.translation.x = at.x.round();
        transform.translation.y = at.y.round();
        if running && board >= 1.0 {
            commands.entity(entity).despawn();
            points.write(ScoreGained(rescue_points(&mut stage, miner.pad, total, t)));
            sfx.write(PlaySfx(Sfx::MinerBoard));
            stage.boarding = 0.0;
            for mut text in &mut count {
                text.text = format!("MINERS {}/{total}", stage.aboard());
            }
        }
    }
}

/// How a Miner moves: which frames, how fast.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MinerLook {
    pub frames: &'static [usize],
    pub seconds: f32,
}

/// A Miner's look, `distance` from the Wren, showing frame `showing` now:
/// running aboard, waving fast and hopping (1 px on the hand-up frame) while
/// the Wren is close, or waving slowly. A look only.
pub fn miner_look(running: bool, distance: f32, showing: usize) -> (MinerLook, f32) {
    if running {
        let look = MinerLook {
            frames: &RUN_FRAMES,
            seconds: RUN_SECONDS,
        };
        return (look, 0.0);
    }
    let close = distance <= CHEER_RANGE;
    let look = MinerLook {
        frames: &WAVE_FRAMES,
        seconds: if close { CHEER_SECONDS } else { FRAME_SECONDS },
    };
    let hop = if close && showing == WAVE_FRAMES[1] {
        1.0
    } else {
        0.0
    };
    (look, hop)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cabinets::thrust_flier::test_cavern;

    #[test]
    fn a_miner_waves_hops_when_the_wren_is_close_and_runs_aboard() {
        let (far, hop) = miner_look(false, 200.0, WAVE_FRAMES[1]);
        assert_eq!(
            (far.frames, far.seconds, hop),
            (&WAVE_FRAMES[..], FRAME_SECONDS, 0.0)
        );
        let (near, hop) = miner_look(false, 30.0, WAVE_FRAMES[1]);
        assert!(near.seconds < far.seconds);
        assert_eq!(hop, 1.0);
        assert_eq!(miner_look(false, 30.0, WAVE_FRAMES[0]).1, 0.0);
        let (run, hop) = miner_look(true, 0.0, RUN_FRAMES[0]);
        assert_eq!((run.frames, hop), (&RUN_FRAMES[..], 0.0));
    }

    fn t() -> ThrustFlierTuning {
        ThrustFlierTuning::default()
    }

    #[test]
    fn a_soft_landing_pays_once_per_pad_and_a_hard_one_never() {
        let t = t();
        let cavern = test_cavern();
        let mut s = StageScore::new(&cavern);
        assert_eq!(landing_points(&mut s, 1, 20.0, &t), 0);
        assert_eq!(landing_points(&mut s, 1, 15.0, &t), 200);
        assert_eq!(landing_points(&mut s, 1, 5.0, &t), 0);
        assert_eq!(landing_points(&mut s, 2, 5.0, &t), 200);
    }

    #[test]
    fn the_exit_pad_pays_fuel_clear_and_no_miss() {
        let t = t();
        assert_eq!(exit_points(50.7, 0, &t), 50 * 20 + 3000 + 5000);
        assert_eq!(exit_points(50.7, 1, &t), 50 * 20 + 3000);
        assert_eq!(exit_points(-3.0, 2, &t), 3000);
    }

    #[test]
    fn the_last_miner_brings_the_all_miners_bonus() {
        let t = t();
        let mut s = StageScore {
            rescued: vec![false; 4],
            ..StageScore::default()
        };
        assert_eq!(rescue_points(&mut s, 1, 2, &t), 2000);
        assert_eq!(rescue_points(&mut s, 3, 2, &t), 2000 + 5000);
    }

    /// A perfect Stage recomputed from a cavern file and the tuning; the
    /// Stage checks hold The Flue and The Sink to the doc's totals.
    #[test]
    fn a_perfect_test_cavern_adds_up() {
        let t = t();
        let cavern = test_cavern();
        let miners = miner_count(&cavern) as u64;
        assert!(miners > 0, "the test cavern has a Miner to rescue");
        let total = perfect_stage(&cavern, &t);
        let landings = (cavern.pads.len() - 1) as u64;
        let without_fuel = miners * 2000 + 5000 + landings * 200 + 3000 + 5000;
        let fuel = total - without_fuel;
        assert_eq!(fuel % 20, 0);
        assert!(fuel > 0 && fuel <= 100 * 20, "fuel bonus {fuel}");
    }
}
