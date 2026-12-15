//! Plays rendered buffers through the sound device.
//!
//! Every playing buffer is a voice on one bus, which mixes them, applies the
//! master gain and a soft limiter (so effects over music never hard-clip),
//! and hands one mono stream to rodio.
//!
//! Music voices can be **ducked**: while the duck is set (the maze's surge
//! loop sets it), every voice marked `ducks` is turned down to
//! [`Master::set_duck`]'s level, sliding there over [`DUCK_SLIDE_SECONDS`]
//! so the change never clicks.
//!
//! A playing music voice can be **re-tempoed** ([`Output::retempo`]): the
//! bus swaps in the same song rendered at another tempo, at the same place in
//! the song, crossfading over [`CROSSFADE_SECONDS`] so the swap never clicks.
//!
//! The device is opened lazily by [`Output::open`], which the plugin calls only
//! after the player's first input: browsers refuse to start audio before a
//! user gesture and log an autoplay warning if the game tries.

use std::num::NonZero;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::sync::mpsc::{Receiver, Sender, channel};
use std::time::Duration;

use bevy::log::{info, warn};
use rodio::{ChannelCount, MixerDeviceSink, SampleRate, Source};

use super::synth::SAMPLE_RATE;

/// Mixed level above which the limiter starts to round peaks off.
const LIMIT_KNEE: f32 = 0.8;

/// How long the duck takes to slide all the way down or back up, s.
pub const DUCK_SLIDE_SECONDS: f32 = 0.12;

/// How long a re-tempo crossfades the old buffer into the new one, s.
pub const CROSSFADE_SECONDS: f32 = 0.02;

/// Controls shared with the bus, read once per sample.
pub struct Master {
    gain: AtomicU32,
    paused: AtomicBool,
    /// The level ducked voices slide toward (1.0 is not ducked).
    duck: AtomicU32,
}

impl Default for Master {
    fn default() -> Self {
        Self {
            gain: AtomicU32::new(0.0f32.to_bits()),
            paused: AtomicBool::new(false),
            duck: AtomicU32::new(1.0f32.to_bits()),
        }
    }
}

impl Master {
    pub fn set_gain(&self, gain: f32) {
        self.gain.store(gain.to_bits(), Ordering::Relaxed);
    }

    fn gain(&self) -> f32 {
        f32::from_bits(self.gain.load(Ordering::Relaxed))
    }

    pub fn set_paused(&self, paused: bool) {
        self.paused.store(paused, Ordering::Relaxed);
    }

    fn paused(&self) -> bool {
        self.paused.load(Ordering::Relaxed)
    }

    /// Sets the level ducked voices slide to: 1.0 lifts the duck.
    pub fn set_duck(&self, level: f32) {
        self.duck
            .store(level.clamp(0.0, 1.0).to_bits(), Ordering::Relaxed);
    }

    fn duck(&self) -> f32 {
        f32::from_bits(self.duck.load(Ordering::Relaxed))
    }
}

/// Stops a playing voice (used for music).
#[derive(Clone, Default)]
pub struct StopHandle(Arc<AtomicBool>);

impl StopHandle {
    pub fn stop(&self) {
        self.0.store(true, Ordering::Relaxed);
    }

    fn stopped(&self) -> bool {
        self.0.load(Ordering::Relaxed)
    }

    /// Whether two handles stop the same voice.
    fn same(&self, other: &StopHandle) -> bool {
        Arc::ptr_eq(&self.0, &other.0)
    }
}

/// How a buffer is played.
#[derive(Clone, Copy, Debug)]
pub struct Play {
    pub looping: bool,
    /// Whether gameplay pause silences it (menu sounds keep playing).
    pub pausable: bool,
    pub gain: f32,
    /// Whether the duck turns it down (the Stage tracks, not the effects).
    pub ducks: bool,
}

/// The buffer a re-tempo swapped out, fading under the new one.
struct Fade {
    samples: Arc<[f32]>,
    pos: usize,
    /// Samples of the crossfade left.
    left: usize,
}

/// One buffer playing once or on a loop.
struct Voice {
    samples: Arc<[f32]>,
    pos: usize,
    play: Play,
    stop: StopHandle,
    fade: Option<Fade>,
}

/// The sample at `pos`, wrapping a looping buffer; `None` past a one-shot's end.
fn sample_at(samples: &[f32], pos: &mut usize, looping: bool) -> Option<f32> {
    if *pos >= samples.len() {
        if !looping || samples.is_empty() {
            return None;
        }
        *pos = 0;
    }
    let sample = samples[*pos];
    *pos += 1;
    Some(sample)
}

fn crossfade_samples() -> usize {
    (CROSSFADE_SECONDS * SAMPLE_RATE as f32) as usize
}

impl Voice {
    /// The next sample, or `None` once the voice has finished.
    fn next(&mut self, paused: bool) -> Option<f32> {
        if self.stop.stopped() {
            return None;
        }
        if self.play.pausable && paused {
            return Some(0.0);
        }
        let looping = self.play.looping;
        let mut sample = sample_at(&self.samples, &mut self.pos, looping)?;
        if let Some(fade) = &mut self.fade {
            let old = sample_at(&fade.samples, &mut fade.pos, looping).unwrap_or(0.0);
            let t = fade.left as f32 / crossfade_samples().max(1) as f32;
            sample = sample * (1.0 - t) + old * t;
            fade.left -= 1;
            if fade.left == 0 {
                self.fade = None;
            }
        }
        Some(sample * self.play.gain)
    }

    /// Swaps in the same song at another tempo, at the same place in it:
    /// the position is scaled by the ratio of the two lengths, so a song
    /// a whole number of rows long lands on the same row.
    fn retempo(&mut self, samples: Arc<[f32]>) {
        let (old, new) = (self.samples.len() as u64, samples.len() as u64);
        let pos = (self.pos as u64 * new).checked_div(old).unwrap_or(0) as usize;
        let old = std::mem::replace(&mut self.samples, samples);
        let left = crossfade_samples();
        self.fade = (left > 0).then_some(Fade {
            samples: old,
            pos: self.pos,
            left,
        });
        self.pos = pos;
    }
}

/// What the game sends the bus.
enum Command {
    Play(Voice),
    /// Re-tempo the voice this handle stops ([`Voice::retempo`]).
    Retempo(StopHandle, Arc<[f32]>),
}

/// Rounds off peaks above [`LIMIT_KNEE`] so the output never passes ±1.
fn limit(x: f32) -> f32 {
    let over = x.abs() - LIMIT_KNEE;
    if over <= 0.0 {
        return x;
    }
    let room = 1.0 - LIMIT_KNEE;
    x.signum() * (LIMIT_KNEE + room * (over / room).tanh())
}

/// Mixes every voice into one endless mono stream.
struct Bus {
    incoming: Receiver<Command>,
    voices: Vec<Voice>,
    master: Arc<Master>,
    /// The ducked voices' level now, sliding toward [`Master::duck`].
    duck: f32,
}

/// Moves the duck level one sample toward its target.
fn slide_duck(now: f32, target: f32) -> f32 {
    let step = 1.0 / (DUCK_SLIDE_SECONDS * SAMPLE_RATE as f32);
    if now < target {
        (now + step).min(target)
    } else {
        (now - step).max(target)
    }
}

impl Iterator for Bus {
    type Item = rodio::Sample;

    fn next(&mut self) -> Option<Self::Item> {
        for command in self.incoming.try_iter() {
            match command {
                Command::Play(voice) => self.voices.push(voice),
                Command::Retempo(stop, samples) => {
                    if let Some(voice) = self.voices.iter_mut().find(|v| v.stop.same(&stop)) {
                        voice.retempo(samples);
                    }
                }
            }
        }
        let paused = self.master.paused();
        self.duck = slide_duck(self.duck, self.master.duck());
        let duck = self.duck;
        let mut sum = 0.0;
        self.voices.retain_mut(|v| match v.next(paused) {
            Some(s) => {
                sum += if v.play.ducks { s * duck } else { s };
                true
            }
            None => false,
        });
        Some(limit(sum * self.master.gain()) as rodio::Sample)
    }
}

impl Source for Bus {
    fn current_span_len(&self) -> Option<usize> {
        None
    }

    fn channels(&self) -> ChannelCount {
        NonZero::<u16>::MIN
    }

    fn sample_rate(&self) -> SampleRate {
        NonZero::new(SAMPLE_RATE).expect("sample rate is not zero")
    }

    fn total_duration(&self) -> Option<Duration> {
        None
    }
}

#[derive(Default)]
enum Device {
    /// Waiting for the first input.
    #[default]
    Closed,
    Open {
        _sink: MixerDeviceSink,
        bus: Sender<Command>,
    },
    /// No device (e.g. a headless machine): play nothing, quietly. This is
    /// not retried, so a device plugged in later needs a restart.
    Missing,
}

#[derive(bevy::prelude::Resource, Default)]
pub struct Output {
    device: Device,
    pub master: Arc<Master>,
}

impl Output {
    pub fn is_closed(&self) -> bool {
        matches!(self.device, Device::Closed)
    }

    /// Opens the sound device. Only the first call does anything.
    pub fn open(&mut self) {
        if !self.is_closed() {
            return;
        }
        self.device = match rodio::DeviceSinkBuilder::open_default_sink() {
            Ok(mut sink) => {
                sink.log_on_drop(false);
                let (bus, incoming) = channel();
                sink.mixer().add(Bus {
                    incoming,
                    voices: Vec::new(),
                    master: self.master.clone(),
                    duck: 1.0,
                });
                info!("Sound device open");
                Device::Open { _sink: sink, bus }
            }
            Err(err) => {
                warn!("No sound device, playing silently: {err}");
                Device::Missing
            }
        };
    }

    /// Starts a buffer. Returns a handle to stop it early, or `None` if
    /// there is no open device.
    pub fn play(&self, samples: &Arc<[f32]>, play: Play) -> Option<StopHandle> {
        let Device::Open { bus, .. } = &self.device else {
            return None;
        };
        let stop = StopHandle::default();
        let voice = Voice {
            samples: samples.clone(),
            pos: 0,
            play,
            stop: stop.clone(),
            fade: None,
        };
        bus.send(Command::Play(voice)).ok().map(|_| stop)
    }

    /// Swaps the voice `stop` belongs to for `samples` (the same song at
    /// another tempo) at the same place in the song. Does nothing if that
    /// voice has ended or there is no device.
    pub fn retempo(&self, stop: &StopHandle, samples: &Arc<[f32]>) {
        if let Device::Open { bus, .. } = &self.device {
            let _ = bus.send(Command::Retempo(stop.clone(), samples.clone()));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const ONCE: Play = Play {
        looping: false,
        pausable: true,
        gain: 1.0,
        ducks: false,
    };

    fn voice(samples: &[f32], play: Play) -> (Voice, StopHandle) {
        let stop = StopHandle::default();
        let v = Voice {
            samples: samples.into(),
            pos: 0,
            play,
            stop: stop.clone(),
            fade: None,
        };
        (v, stop)
    }

    #[test]
    fn one_shot_ends_and_loop_repeats() {
        let (mut once, _) = voice(&[0.5, -0.5], ONCE);
        let got: Vec<_> = std::iter::from_fn(|| once.next(false)).collect();
        assert_eq!(got, [0.5, -0.5]);
        let looping = Play {
            looping: true,
            gain: 0.5,
            ..ONCE
        };
        let (mut looped, _) = voice(&[1.0, -1.0], looping);
        let got: Vec<_> = (0..5).map(|_| looped.next(false).unwrap()).collect();
        assert_eq!(got, [0.5, -0.5, 0.5, -0.5, 0.5]);
    }

    #[test]
    fn pause_holds_position_and_stop_ends() {
        let (mut v, stop) = voice(&[0.25, 0.5], ONCE);
        assert_eq!(v.next(false), Some(0.25));
        assert_eq!(v.next(true), Some(0.0));
        assert_eq!(v.next(false), Some(0.5));
        v.pos = 0;
        stop.stop();
        assert_eq!(v.next(false), None);
    }

    #[test]
    fn unpausable_voices_play_through_pause() {
        let menu = Play {
            pausable: false,
            ..ONCE
        };
        let (mut v, _) = voice(&[0.25], menu);
        assert_eq!(v.next(true), Some(0.25));
    }

    #[test]
    fn bus_mixes_applies_gain_and_drops_finished_voices() {
        let master = Arc::new(Master::default());
        master.set_gain(0.5);
        let (tx, incoming) = channel();
        let mut bus = Bus {
            incoming,
            voices: Vec::new(),
            master,
            duck: 1.0,
        };
        tx.send(Command::Play(voice(&[0.2, 0.2], ONCE).0)).unwrap();
        tx.send(Command::Play(voice(&[0.4], ONCE).0)).unwrap();
        assert!((bus.next().unwrap() - 0.3).abs() < 1e-6);
        assert!((bus.next().unwrap() - 0.1).abs() < 1e-6);
        assert_eq!(bus.voices.len(), 1);
        assert_eq!(bus.next(), Some(0.0));
        assert!(bus.voices.is_empty());
    }

    #[test]
    fn the_duck_slides_ducked_voices_down_and_back_and_leaves_the_rest() {
        let master = Arc::new(Master::default());
        master.set_gain(1.0);
        let (tx, incoming) = channel();
        let mut bus = Bus {
            incoming,
            voices: Vec::new(),
            master: master.clone(),
            duck: 1.0,
        };
        let held = Play {
            looping: true,
            ..ONCE
        };
        let track = Play {
            ducks: true,
            ..held
        };
        tx.send(Command::Play(voice(&[0.5], track).0)).unwrap();
        tx.send(Command::Play(voice(&[0.25], held).0)).unwrap();
        assert!((bus.next().unwrap() - 0.75).abs() < 1e-6);

        master.set_duck(0.4);
        let slide = (DUCK_SLIDE_SECONDS * SAMPLE_RATE as f32) as usize;
        let first = bus.next().unwrap();
        assert!(first < 0.75 && first > 0.74, "slides, no jump: {first}");
        for _ in 0..slide {
            bus.next();
        }
        // Only the track is turned down: 0.5 × 0.4 + 0.25.
        assert!((bus.next().unwrap() - 0.45).abs() < 1e-6);

        master.set_duck(1.0);
        for _ in 0..slide {
            bus.next();
        }
        assert!((bus.next().unwrap() - 0.75).abs() < 1e-6);
    }

    #[test]
    fn a_retempo_keeps_the_place_in_the_song_and_crossfades() {
        let looping = Play {
            looping: true,
            ..ONCE
        };
        // Half way through a 1000-sample loop of 1.0s.
        let (mut v, _) = voice(&[1.0; 1000], looping);
        v.pos = 500;
        // The same song faster: 800 samples of -1.0, so the mix is visible.
        v.retempo(vec![-1.0; 800].into());
        assert_eq!(v.pos, 400);
        let fade = crossfade_samples();
        // It starts on the old buffer and slides to the new one, no jump.
        let first = v.next(false).unwrap();
        assert!(first > 0.99, "{first}");
        let mut last = first;
        for _ in 1..fade {
            let s = v.next(false).unwrap();
            assert!(s <= last && last - s < 0.01, "{last} -> {s}");
            last = s;
        }
        assert_eq!(v.next(false), Some(-1.0));
        assert!(v.fade.is_none());
        // It carried on through the new buffer, wrapping at its end.
        assert_eq!(v.pos, (400 + fade + 1) % 800);
    }

    #[test]
    fn the_bus_retempos_only_the_voice_asked_for() {
        let master = Arc::new(Master::default());
        master.set_gain(1.0);
        let (tx, incoming) = channel();
        let mut bus = Bus {
            incoming,
            voices: Vec::new(),
            master,
            duck: 1.0,
        };
        let looping = Play {
            looping: true,
            ..ONCE
        };
        let (song, stop) = voice(&[0.25; 100], looping);
        tx.send(Command::Play(song)).unwrap();
        tx.send(Command::Play(voice(&[0.125; 100], looping).0))
            .unwrap();
        bus.next();
        tx.send(Command::Retempo(stop, vec![0.5; 50].into()))
            .unwrap();
        for _ in 0..crossfade_samples() + 1 {
            bus.next();
        }
        assert!((bus.next().unwrap() - 0.625).abs() < 1e-6);
        // A handle whose voice has ended changes nothing.
        tx.send(Command::Retempo(
            StopHandle::default(),
            vec![0.0; 10].into(),
        ))
        .unwrap();
        assert!((bus.next().unwrap() - 0.625).abs() < 1e-6);
    }

    #[test]
    fn limiter_is_transparent_below_the_knee_and_never_clips() {
        assert_eq!(limit(0.5), 0.5);
        assert_eq!(limit(-0.8), -0.8);
        for x in [0.9f32, 1.0, 1.5, 3.0, 50.0] {
            let y = limit(x);
            assert!(y > LIMIT_KNEE && y <= 1.0, "{x} -> {y}");
            assert_eq!(limit(-x), -y);
        }
        assert!(limit(1.5) > limit(1.0));
    }
}
