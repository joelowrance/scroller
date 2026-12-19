//! The music sequencer: songs written as note data, rendered to one buffer.
//!
//! A song has a tempo, a few channels (each with an instrument), named
//! patterns and an order. A pattern gives each channel one line of
//! whitespace-separated rows:
//!
//! - a note name (`C4`, `F#3`, `Bb5`) starts a note,
//! - `-` holds the previous note for another row,
//! - `.` is a rest (it releases the previous note),
//! - any key of the channel's `kit` plays that drum.
//!
//! A looping song is rendered to exactly its length in rows, with release
//! tails wrapped to the start, so the buffer loops without a click.
//!
//! A channel can sit on a **layer** above 0. Layer `n` of a song is every
//! channel on layers 0 to `n` mixed ([`SongDef::render_layers`]), all at one
//! shared scale, so bringing in a layer only adds to what is playing. A song
//! with no layers renders as before.

use std::collections::HashMap;

use serde::Deserialize;

use super::synth::{self, Envelope, Tone, Vibrato, Wave};

#[derive(Clone, Copy, Debug, PartialEq, Deserialize)]
#[serde(default)]
pub struct Instrument {
    pub wave: Wave,
    pub env: Envelope,
    pub slide: f32,
    pub vibrato: Vibrato,
    pub volume: f32,
}

impl Default for Instrument {
    fn default() -> Self {
        let tone = Tone::default();
        Self {
            wave: tone.wave,
            env: tone.env,
            slide: 0.0,
            vibrato: Vibrato::default(),
            volume: 0.25,
        }
    }
}

/// A drum: an instrument played at a fixed pitch.
#[derive(Clone, Copy, Debug, PartialEq, Deserialize)]
pub struct Drum {
    pub instrument: Instrument,
    pub freq: f32,
    /// How long the drum is held, in seconds (drums ignore `-`).
    pub gate: f32,
}

#[derive(Clone, Debug, Default, Deserialize)]
#[serde(default)]
pub struct Channel {
    pub instrument: Instrument,
    pub kit: HashMap<String, Drum>,
    /// The layer the channel comes in on (0, the default, always plays).
    pub layer: u8,
}

#[derive(Clone, Debug, Deserialize)]
pub struct SongDef {
    pub bpm: f32,
    /// Rows per beat; 4 makes each row a sixteenth note.
    pub rows_per_beat: u32,
    #[serde(default = "yes")]
    pub looping: bool,
    pub channels: Vec<Channel>,
    /// Each pattern has one line of rows per channel.
    pub patterns: HashMap<String, Vec<String>>,
    pub order: Vec<String>,
}

fn yes() -> bool {
    true
}

/// A note or drum hit placed on the song's timeline.
#[derive(Debug, PartialEq)]
struct Event {
    row: usize,
    rows: usize,
    sound: Sound,
}

#[derive(Debug, PartialEq)]
enum Sound {
    Note(f32),
    Drum(String),
}

impl SongDef {
    /// The same song played `tempo` times as fast (1.06 is 6% faster): only
    /// the rows get shorter, so the pitch stays.
    pub fn at_tempo(&self, tempo: f32) -> SongDef {
        SongDef {
            bpm: self.bpm * tempo,
            ..self.clone()
        }
    }

    pub fn samples_per_row(&self) -> usize {
        let seconds = 60.0 / (self.bpm * self.rows_per_beat as f32);
        (seconds * synth::SAMPLE_RATE as f32).round() as usize
    }

    /// The rows of one channel across the whole song, in order.
    fn channel_rows(&self, channel: usize) -> Result<Vec<&str>, String> {
        let mut rows = Vec::new();
        for name in &self.order {
            let pattern = self
                .patterns
                .get(name)
                .ok_or_else(|| format!("unknown pattern '{name}'"))?;
            if pattern.len() != self.channels.len() {
                return Err(format!(
                    "pattern '{name}' has {} lines for {} channels",
                    pattern.len(),
                    self.channels.len()
                ));
            }
            rows.extend(pattern[channel].split_whitespace());
        }
        Ok(rows)
    }

    /// Total length in rows; every channel must agree.
    pub fn rows(&self) -> Result<usize, String> {
        let mut total = None;
        for c in 0..self.channels.len() {
            let n = self.channel_rows(c)?.len();
            if total.is_some_and(|t| t != n) {
                return Err(format!("channel {c} has {n} rows, others differ"));
            }
            total = Some(n);
        }
        total.ok_or_else(|| "song has no channels".into())
    }

    fn events(&self, channel: usize) -> Result<Vec<Event>, String> {
        let kit = &self.channels[channel].kit;
        let mut events: Vec<Event> = Vec::new();
        let mut holding = false;
        for (row, token) in self.channel_rows(channel)?.into_iter().enumerate() {
            match token {
                "-" => {
                    if holding && let Some(last) = events.last_mut() {
                        last.rows += 1;
                    }
                }
                "." => holding = false,
                drum if kit.contains_key(drum) => {
                    events.push(Event {
                        row,
                        rows: 1,
                        sound: Sound::Drum(drum.to_string()),
                    });
                    holding = false;
                }
                note => {
                    let freq = synth::note_freq(note)
                        .ok_or_else(|| format!("channel {channel}: bad row '{note}'"))?;
                    events.push(Event {
                        row,
                        rows: 1,
                        sound: Sound::Note(freq),
                    });
                    holding = true;
                }
            }
        }
        Ok(events)
    }

    /// The song's top layer: 0 for a song with no layers.
    pub fn top_layer(&self) -> u8 {
        self.channels.iter().map(|c| c.layer).max().unwrap_or(0)
    }

    /// Renders the whole song, every layer, to mono samples.
    #[cfg(test)]
    pub fn render(&self) -> Result<Vec<f32>, String> {
        Ok(self.render_layers()?.pop().expect("a song has a layer 0"))
    }

    /// Renders each layer of the song, 0 to [`SongDef::top_layer`]: entry
    /// `n` mixes every channel on layers 0 to `n`. All of them are the same
    /// length and share one scale (the full mix's), so a swap from one to
    /// the next at the same sample only adds the new channels.
    pub fn render_layers(&self) -> Result<Vec<Vec<f32>>, String> {
        let spr = self.samples_per_row();
        let row_seconds = spr as f32 / synth::SAMPLE_RATE as f32;
        let top = self.top_layer() as usize;
        let mut tones: Vec<Vec<(usize, Tone)>> = vec![Vec::new(); top + 1];
        for (c, channel) in self.channels.iter().enumerate() {
            for event in self.events(c)? {
                let tone = match &event.sound {
                    Sound::Note(freq) => {
                        tone_for(&channel.instrument, *freq, event.rows as f32 * row_seconds)
                    }
                    Sound::Drum(key) => {
                        let drum = &channel.kit[key];
                        tone_for(&drum.instrument, drum.freq, drum.gate)
                    }
                };
                tones[channel.layer as usize].push((event.row * spr, tone));
            }
        }
        let mut len = self.rows()? * spr;
        if !self.looping {
            // A one-shot song lets its last notes ring out.
            len = tones
                .iter()
                .flatten()
                .map(|(at, t)| at + t.len())
                .fold(len, usize::max);
        }
        let mut layers: Vec<Vec<f32>> = Vec::with_capacity(top + 1);
        for stem in &tones {
            let mut out = layers.last().cloned().unwrap_or_else(|| vec![0.0; len]);
            for (at, tone) in stem {
                tone.mix_into(&mut out, *at, self.looping);
            }
            layers.push(out);
        }
        // One scale for every layer: the one the full mix needs.
        let peak = layers[top].iter().fold(0.0f32, |m, s| m.max(s.abs()));
        if peak > synth::MAX_PEAK {
            let k = synth::MAX_PEAK / peak;
            for s in layers.iter_mut().flatten() {
                *s *= k;
            }
        }
        Ok(layers)
    }
}

fn tone_for(instrument: &Instrument, freq: f32, gate: f32) -> Tone {
    Tone {
        at: 0.0,
        wave: instrument.wave,
        freq,
        gate,
        env: instrument.env,
        slide: instrument.slide,
        vibrato: instrument.vibrato,
        volume: instrument.volume,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn song(looping: bool) -> SongDef {
        ron::from_str(&format!(
            r#"(
                bpm: 120, rows_per_beat: 4, looping: {looping},
                channels: [
                    (instrument: (wave: Square(duty: 0.5), volume: 0.3,
                                  env: (release: 0.2))),
                    (kit: {{ "k": (instrument: (wave: Noise), freq: 2000, gate: 0.05) }}),
                ],
                patterns: {{
                    "a": ["C4 - - . E4 - G4 -", "k . . . k . . ."],
                }},
                order: ["a", "a"],
            )"#
        ))
        .unwrap()
    }

    #[test]
    fn rendering_is_deterministic() {
        assert_eq!(song(true).render(), song(true).render());
    }

    #[test]
    fn looping_length_is_exactly_the_rows() {
        let s = song(true);
        // 120 bpm, 4 rows per beat: 0.125 s per row.
        assert_eq!(s.samples_per_row(), 2756);
        assert_eq!(s.rows(), Ok(16));
        assert_eq!(s.render().unwrap().len(), 16 * 2756);
    }

    #[test]
    fn one_shot_song_keeps_its_release_tail() {
        let s = song(false);
        // The last note (G4, two rows) releases over 0.2 s past the end.
        let len = s.render().unwrap().len();
        assert_eq!(
            len,
            14 * 2756 + synth::samples_for(2.0 * 2756.0 / 22050.0 + 0.2)
        );
    }

    #[test]
    fn a_faster_tempo_shortens_the_rows_and_keeps_the_pitch() {
        let s = song(true);
        let fast = s.at_tempo(1.25);
        assert_eq!(fast.bpm, 150.0);
        assert_eq!(fast.samples_per_row(), 2205);
        assert_eq!(fast.render().unwrap().len(), 16 * 2205);
        // A held C4 alone still crosses zero at C4's rate: count upward
        // crossings over its first 0.25 s at both tempos.
        let lead: SongDef = ron::from_str(
            r#"(bpm: 120, rows_per_beat: 4,
                channels: [(instrument: (wave: Square(duty: 0.5)))],
                patterns: { "a": ["C4 - - - - - - -"] }, order: ["a"])"#,
        )
        .unwrap();
        let crossings = |samples: &[f32]| {
            samples[..5512]
                .windows(2)
                .filter(|w| w[0] <= 0.0 && w[1] > 0.0)
                .count()
        };
        let slow = lead.render().unwrap();
        let quick = lead.at_tempo(1.25).render().unwrap();
        // Within one crossing (where the 0.25 s cut falls in the cycle).
        assert!(crossings(&slow).abs_diff(crossings(&quick)) <= 1);
        // About 0.25 s of C4 (261.6 Hz).
        assert!(
            (64..=66).contains(&crossings(&slow)),
            "{}",
            crossings(&slow)
        );
    }

    #[test]
    fn holds_and_rests_set_note_lengths() {
        let events = song(true).events(0).unwrap();
        let lengths: Vec<(usize, usize)> = events.iter().map(|e| (e.row, e.rows)).collect();
        assert_eq!(lengths[..3], [(0, 3), (4, 2), (6, 2)]);
    }

    #[test]
    fn mismatched_channels_are_rejected() {
        let mut s = song(true);
        s.patterns
            .insert("b".into(), vec!["C4".into(), "k .".into()]);
        s.order.push("b".into());
        assert!(s.rows().is_err());
        s.patterns.insert("c".into(), vec!["C4".into()]);
        s.order = vec!["c".into()];
        assert!(s.rows().is_err());
    }

    fn layered() -> SongDef {
        ron::from_str(
            r#"(
                bpm: 120, rows_per_beat: 4,
                channels: [
                    (instrument: (wave: Triangle, volume: 0.6)),
                    (instrument: (wave: Square(duty: 0.5), volume: 0.6), layer: 1),
                    (instrument: (wave: Square(duty: 0.25), volume: 0.6), layer: 2),
                ],
                patterns: {
                    "a": ["C3 - - - G3 - - -", "E4 - G4 - E4 - G4 -", "C5 - - - - - - -"],
                },
                order: ["a"],
            )"#,
        )
        .unwrap()
    }

    #[test]
    fn a_song_without_layers_has_one() {
        let s = song(true);
        assert_eq!(s.top_layer(), 0);
        let layers = s.render_layers().unwrap();
        assert_eq!(layers.len(), 1);
        assert_eq!(layers[0], s.render().unwrap());
    }

    #[test]
    fn each_layer_adds_its_channels_at_one_scale() {
        let s = layered();
        assert_eq!(s.top_layer(), 2);
        let layers = s.render_layers().unwrap();
        assert_eq!(layers.len(), 3);
        assert_eq!(layers[2], s.render().unwrap());
        assert!(layers.iter().all(|l| l.len() == layers[0].len()));
        // Three loud channels clip together, so the full mix is scaled down,
        // and every layer by the same amount.
        let peak = |l: &[f32]| l.iter().fold(0.0f32, |m, x| m.max(x.abs()));
        assert!(peak(&layers[2]) <= synth::MAX_PEAK + 1e-6);
        let alone: SongDef = SongDef {
            channels: vec![s.channels[0].clone()],
            patterns: [("a".to_string(), vec![s.patterns["a"][0].clone()])].into(),
            ..s.clone()
        };
        let base = alone.render().unwrap();
        let k = peak(&layers[0]) / peak(&base);
        assert!(k < 1.0, "{k}");
        for (got, raw) in layers[0].iter().zip(&base) {
            assert!((got - raw * k).abs() < 1e-5);
        }
        // Each layer is louder than the one under it.
        let energy = |l: &[f32]| l.iter().map(|x| x * x).sum::<f32>();
        assert!(energy(&layers[0]) < energy(&layers[1]));
        assert!(energy(&layers[1]) < energy(&layers[2]));
    }

    #[test]
    fn bad_notes_are_rejected() {
        let mut s = song(true);
        s.patterns.insert(
            "a".into(),
            vec!["X9 - - - - - - -".into(), "k . . . k . . .".into()],
        );
        assert!(s.render().is_err());
    }
}
