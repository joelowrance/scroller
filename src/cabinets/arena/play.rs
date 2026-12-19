//! The arena in play, the Bevy side of [`Sim`]: it feeds the sim the
//! controls (or the autopilot) each frame, and turns its events into the
//! score, sounds, the kit's lost lives and the first juice (the doc's Juice
//! table). The view reads the same events as [`Happened`] for pop-ups and
//! banners.

use bevy::ecs::system::SystemParam;
use bevy::prelude::*;

use super::CABINET;
use super::autopilot;
use super::grid::{Kind, Layout};
use super::sim::{Event, Input, Sim};
use crate::audio::{PlaySfx, Sfx};
use crate::cabinets::{LifeLost, ScoreGained};
use crate::input::{Button, Controls};
use crate::kit::combat::hero_invincible;
use crate::kit::timeline::{RestartPoint, SpeedKey};
use crate::kit::{
    Blast, BlastSize, DrivenScroll, Explode, Hero, HeroStruck, ImpactFreeze, Invulnerable, Shake,
    Spark, StageRestarted, StageRun, StageTimeline,
};
use crate::sprites::palette::{DANGER, PALETTES};
use crate::tuning::Tuning;

/// How fast the timeline runs to the mark once driven.
const DRIVE_SPEED: f32 = 1000.0;

/// The Stage in play.
#[derive(Resource, Clone, Debug)]
pub struct Arena(pub Sim);

/// Something the sim reported this frame, for the view.
#[derive(Message, Clone, Debug)]
pub struct Happened(pub Event);

/// The kit's timeline: one unit per arena, each arena's cage pad a Restart
/// Point at its start.
pub fn timeline(arenas: &[Layout]) -> StageTimeline {
    StageTimeline {
        length: arenas.len() as f32,
        speed: vec![SpeedKey {
            from: 0.0,
            speed: DRIVE_SPEED,
        }],
        restart_points: arenas
            .iter()
            .enumerate()
            .map(|(i, a)| {
                let at = a.pad_center();
                RestartPoint {
                    at: i as f32,
                    hero: (at.x, at.y),
                }
            })
            .collect(),
        spawns: Vec::new(),
    }
}

/// Lets the kit's timeline move only as far as the mark. Runs before the
/// kit's timeline step.
pub(super) fn drive_timeline(
    arena: Res<Arena>,
    stage: Res<StageRun>,
    mut driven: ResMut<DrivenScroll>,
) {
    driven.0 = (arena.0.mark() - stage.cursor.position).max(0.0);
}

/// The controls as the sim takes them, for a Hero at `hero`: the right
/// stick or the mouse aims (under [`FreeAim`](crate::input::FreeAim),
/// which the arena holds while its Stage runs).
pub fn input_from(controls: &Controls, hero: Vec2) -> Input {
    Input {
        stick: controls.direction(),
        fire: controls.held(Button::A),
        blowout: controls.held(Button::B),
        aim: controls.aim_from(hero),
    }
}

/// Everything an event can set off.
#[derive(SystemParam)]
pub(super) struct Out<'w> {
    tuning: Res<'w, Tuning>,
    demo: Option<Res<'w, crate::demo::Demo>>,
    freeze: ResMut<'w, ImpactFreeze>,
    happened: MessageWriter<'w, Happened>,
    score: MessageWriter<'w, ScoreGained>,
    sfx: MessageWriter<'w, PlaySfx>,
    struck: MessageWriter<'w, HeroStruck>,
    blast: MessageWriter<'w, Blast>,
    spark: MessageWriter<'w, Spark>,
    explode: MessageWriter<'w, Explode>,
    shake: MessageWriter<'w, Shake>,
}

impl Out<'_> {
    fn send(&mut self, events: Vec<Event>) {
        let t = &self.tuning.arena;
        for event in events {
            match &event {
                Event::Fired { .. } => {
                    self.sfx.write(PlaySfx(Sfx::Dart));
                }
                Event::DartHit { at, kind, .. } => {
                    self.spark.write(Spark { at: *at });
                    let sound = if *kind == Kind::Plodder {
                        Sfx::PlodderHit
                    } else {
                        Sfx::DartHit
                    };
                    self.sfx.write(PlaySfx(sound));
                }
                Event::GlobSpent { at } => {
                    self.spark.write(Spark { at: *at });
                }
                Event::Swelled { .. } => {
                    self.sfx.write(PlaySfx(Sfx::SpitterSwell));
                }
                Event::Spat { .. } => {
                    self.sfx.write(PlaySfx(Sfx::SpitterSpit));
                }
                Event::WiresWarned => {
                    self.sfx.write(PlaySfx(Sfx::TetherFlicker));
                }
                Event::WiresLive => {
                    self.sfx.write(PlaySfx(Sfx::TetherLive));
                }
                Event::Split { .. } => {
                    self.sfx.write(PlaySfx(Sfx::PlodderSplit));
                }
                Event::DartSpent { at } => {
                    self.spark.write(Spark { at: *at });
                }
                Event::Killed {
                    at, score, kind, ..
                } => {
                    // A Plodder or a Tether bursts bigger, with a freeze
                    // and a shake.
                    let big = kind.big();
                    self.blast.write(Blast {
                        at: *at,
                        size: if big {
                            BlastSize::Large
                        } else {
                            BlastSize::Small
                        },
                    });
                    if big {
                        self.sfx.write(PlaySfx(Sfx::KillBig));
                        self.freeze.0 = self.freeze.0.max(t.juice.big_kill_freeze);
                        self.shake.write(Shake(t.juice.big_kill_shake));
                    } else {
                        self.sfx.write(PlaySfx(Sfx::KillSmall));
                    }
                    if *score > 0 {
                        self.score.write(ScoreGained(*score));
                    }
                }
                Event::BreachWarned { .. } => {
                    self.sfx.write(PlaySfx(Sfx::BreachRumble));
                }
                Event::SurgeWarned { last, .. } => {
                    self.sfx.write(PlaySfx(Sfx::SurgeHorn));
                    if *last {
                        self.sfx.write(PlaySfx(Sfx::LastSurge));
                    }
                    self.shake.write(Shake(t.juice.surge_shake));
                }
                Event::WardBroke => {
                    self.sfx.write(PlaySfx(Sfx::WardBreak));
                }
                Event::CapsuleDropped { .. } => {
                    self.sfx.write(PlaySfx(Sfx::CapsuleAppear));
                }
                Event::CapsuleTaken { letter, points, .. } => {
                    if *points > 0 {
                        self.score.write(ScoreGained(*points));
                        self.sfx.write(PlaySfx(Sfx::Medal));
                    } else {
                        self.sfx.write(PlaySfx(chirp(*letter)));
                    }
                }
                Event::HeroHit => {
                    if !hero_invincible(&self.tuning) && self.demo.is_none() {
                        self.struck.write(HeroStruck { from: None });
                    }
                }
                Event::PuffedBack { at } => {
                    self.explode.write(Explode {
                        at: *at,
                        color: PALETTES[CABINET].color(DANGER),
                    });
                }
                Event::WaveCleared { bonus } => {
                    self.score.write(ScoreGained(*bonus));
                    self.sfx.write(PlaySfx(Sfx::WaveClear));
                    self.freeze.0 = self.freeze.0.max(t.juice.clear_freeze);
                    self.shake.write(Shake(t.juice.clear_shake));
                }
                Event::RideStarted => {
                    self.sfx.write(PlaySfx(Sfx::CageClank));
                }
                Event::Released { .. } => {
                    self.sfx.write(PlaySfx(Sfx::BreachOpen));
                }
                Event::StraySaved { rescued, count, .. } => {
                    let snatch = if *rescued { t.score.snatch_save } else { 0 };
                    self.score.write(ScoreGained(t.score.stray + snatch));
                    self.sfx
                        .write(PlaySfx(crate::audio::arena::stray_chime(*count)));
                }
                Event::StrayHooked { .. } => {
                    self.sfx.write(PlaySfx(Sfx::StrayHooked));
                }
                Event::StrayLost { .. } => {
                    self.sfx.write(PlaySfx(Sfx::StrayLost));
                }
                Event::AllSafe { .. } => {
                    self.score.write(ScoreGained(t.score.all_safe));
                }
                Event::Blowout { .. } => {
                    self.sfx.write(PlaySfx(Sfx::Blowout));
                    self.freeze.0 = self.freeze.0.max(t.juice.blowout_freeze);
                    self.shake.write(Shake(t.juice.blowout_shake));
                }
                Event::BlowoutDry => {
                    self.sfx.write(PlaySfx(Sfx::BlowoutDry));
                }
                Event::BlowoutReady => {
                    self.sfx.write(PlaySfx(Sfx::BlowoutReady));
                }
                Event::Started | Event::ArenaChanged | Event::StageDone => {}
            }
            self.happened.write(Happened(event));
        }
    }
}

/// The chirp for taking the Power-up with this letter (Cabinet 1's, as
/// `audio/arena.rs` says).
pub fn chirp(letter: char) -> Sfx {
    match letter {
        'S' => Sfx::PowerUpGun,
        'R' => Sfx::PowerUpCharge,
        _ => Sfx::PowerUpWard,
    }
}

/// Keeps `Session.power_ups` in step with the sim's, so the flow's Save at
/// the Stage 1 clear records them, and the HUD's readout with them.
pub(super) fn save_power_ups(
    tuning: Res<Tuning>,
    arena: Res<Arena>,
    mut session: ResMut<crate::run::Session>,
    readout: Option<ResMut<crate::screens::hud::PowerUpReadout>>,
) {
    let power = arena.0.power;
    let json = power.to_json();
    if session.power_ups != json {
        session.power_ups = json;
    }
    if let Some(mut readout) = readout {
        readout.set_if_neq(power.readout(&tuning.arena.power_ups));
    }
}

/// Steps the sim with the controls (or the autopilot, in the demo and with
/// `?autopilot`), plus the developer keys: `N` kills every enemy, `1`–`4`
/// announce that surge now.
pub(super) fn run_arena(
    time: Res<Time>,
    controls: Res<Controls>,
    keys: Option<Res<ButtonInput<KeyCode>>>,
    mut arena: ResMut<Arena>,
    mut hero: Single<&mut Transform, With<Hero>>,
    mut out: Out,
) {
    let t = out.tuning.arena.clone();
    let sim = &mut arena.0;
    if out.tuning.debug_keys
        && let Some(keys) = keys
    {
        if keys.just_pressed(KeyCode::KeyN) {
            out.send(sim.kill_all(&t));
        }
        let digits = [
            KeyCode::Digit1,
            KeyCode::Digit2,
            KeyCode::Digit3,
            KeyCode::Digit4,
        ];
        for (k, key) in digits.into_iter().enumerate() {
            if keys.just_pressed(key) {
                out.send(sim.force_surge(k, &t));
            }
        }
    }
    let auto = out.demo.is_some() || (out.tuning.debug_keys && t.debug_autopilot);
    let input = if auto {
        autopilot::input(sim, &t)
    } else {
        input_from(&controls, sim.hero.pos)
    };
    let events = sim.step(input, time.delta_secs(), &t);
    hero.translation.x = sim.hero.pos.x;
    hero.translation.y = sim.hero.pos.y;
    out.send(events);
}

/// After a lost life: the Hero back on the pad, the enemies near it back in
/// their Breaches, and nothing moving until the next press.
pub(super) fn after_restart(
    mut restarted: MessageReader<StageRestarted>,
    mut arena: ResMut<Arena>,
    mut hero: Single<&mut Transform, With<Hero>>,
    mut out: Out,
) {
    if restarted.read().last().is_none() {
        return;
    }
    let t = out.tuning.arena.clone();
    let events = arena.0.restart(&t);
    let at = arena.0.hero.pos;
    hero.translation.x = at.x;
    hero.translation.y = at.y;
    out.send(events);
}

/// The Hero blinks, untouchable, while it waits for its first press in an
/// arena or after a respawn, and for the sim's grace after that.
///
/// While it waits, the hold cycles over one blink (the kit blinks on the
/// tenths of what's left), so the Hero visibly blinks rather than sitting
/// on one phase.
pub(super) fn hold_grace(
    time: Res<Time>,
    tuning: Res<Tuning>,
    arena: Res<Arena>,
    mut waiting: Local<f32>,
    mut hero: Single<&mut Invulnerable, With<Hero>>,
) {
    const BLINK: f32 = 0.2;
    let sim = &arena.0;
    let grace = if sim.started {
        *waiting = 0.0;
        sim.hero.grace
    } else {
        *waiting = (*waiting + time.delta_secs()) % BLINK;
        tuning.arena.hero.grace_seconds + BLINK - *waiting
    };
    if hero.0 < grace || !sim.started {
        hero.0 = grace;
    }
}

/// A lost life shakes the full 4 px: the kit's own shake plus this.
pub(super) fn shake_on_life_lost(
    tuning: Res<Tuning>,
    mut lost: MessageReader<LifeLost>,
    mut shake: MessageWriter<Shake>,
) {
    if lost.read().count() > 0 {
        shake.write(Shake(tuning.arena.juice.life_lost_shake));
    }
}

/// Keeps the Stage music in step: each surge brings in a layer, the LAST
/// SURGE the top one, and Stage 2's last arena runs out at its LAST SURGE.
pub(super) fn cue_music(
    session: Res<crate::run::Session>,
    arena: Res<Arena>,
    layer: Option<ResMut<crate::audio::MusicLayer>>,
    run_out: Option<ResMut<crate::audio::RunOutCue>>,
) {
    use crate::audio::arena as sound;
    let sim = &arena.0;
    let surges = sim.layout().surges.len();
    if let Some(mut layer) = layer {
        layer.set_if_neq(crate::audio::MusicLayer(sound::surge_layer(
            sim.wave.started,
            surges,
        )));
    }
    if let Some(mut cue) = run_out {
        let on = sound::run_out(session.stage, sim.index, sim.wave.started >= surges);
        cue.set_if_neq(crate::audio::RunOutCue(on));
    }
}
