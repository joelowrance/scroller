//! Generated chip audio: sound effects and music with no audio files.
//!
//! Sound effects are tone lists in `assets/audio/sfx.ron`; songs are note
//! data in `assets/audio/music.ron`. Both are compiled in and rendered to
//! buffers once at start-up.
//!
//! - Play a sound effect: write a [`PlaySfx`] message.
//! - Music follows the screen (see [`song_for_screen`]); the Stage Card after a
//!   cleared Stage plays the [`Song::StageClear`] sting. While a Stage is
//!   playing, the song is [`StageMusic`], chosen from the table in
//!   `stage_music.rs` (one entry per Cabinet and Stage); it is cleared when
//!   the Stage ends.
//! - A Cabinet can speed the Stage song up with [`MusicTempo`] (the maze's
//!   Pressure does): the playing song is swapped for itself rendered at the
//!   new tempo, at the same place, so the pitch stays.
//! - A Cabinet can bring in a Stage song's layers with [`MusicLayer`] (the
//!   arena's surges do): the playing song is swapped for its mix with more
//!   channels, at the same place.
//! - A Cabinet Transition can set [`TransitionMusic`] the same way; without
//!   it, the Transition opens with the Stage-clear sting.
//! - Lost lives and extra lives make their sounds here, for every Cabinet.
//! - **M** mutes. The master volume and mute are stored with the high scores.
//! - Music and gameplay sounds stop while a Stage is paused.
//! - On the web, nothing plays until the first input (browser autoplay rules).

use std::collections::HashMap;
use std::sync::Arc;

use bevy::platform::time::Instant;
use bevy::prelude::*;
use serde::{Deserialize, Serialize};

use crate::cabinets::LifeLost;
use crate::flow::{CardReason, Paused, Screen};
use crate::input::Controls;
use crate::run::Session;
use crate::storage::{self, AUDIO_KEY};

pub mod arena;
pub mod maze;
mod music;
mod output;
pub(crate) mod stage_music;
mod synth;

use output::{Output, Play, StopHandle};

const SFX_RON: &str = include_str!("../../assets/audio/sfx.ron");
const MUSIC_RON: &str = include_str!("../../assets/audio/music.ron");

/// Music sits under the effects: its mix is scaled by this.
const MUSIC_GAIN: f32 = 0.6;

/// Declares the [`Sfx`] enum and its `ALL` list from one list of names.
macro_rules! sfx_list {
    ($($(#[$doc:meta])* $name:ident,)*) => {
        /// Every sound effect. Each needs an entry in `assets/audio/sfx.ron`.
        #[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Deserialize)]
        pub enum Sfx {
            $($(#[$doc])* $name,)*
        }

        impl Sfx {
            pub const ALL: &[Sfx] = &[$(Sfx::$name,)*];
        }
    };
}

sfx_list! {
    // Everywhere.
    MenuMove,
    MenuSelect,
    /// The Hero lost a life (played here on [`LifeLost`]).
    LifeLost,
    /// The Run earned an extra life (played here when lives go up).
    ExtraLife,
    // Cabinet 1: the Wren.
    /// A volley; plays up to 10 times a second, so it is a quiet tick.
    Shot,
    /// A volley at gun level 4.
    Lance,
    /// The Undertow bomb.
    Undertow,
    /// A bomblet drops; up to twice a second while B is held.
    Bomblet,
    /// A bomblet bursts on an enemy or the ground.
    BombletBurst,
    /// Power-up chirps: the same rise with a different top note each.
    PowerUpGun,
    PowerUpDrone,
    PowerUpTail,
    PowerUpSpeed,
    PowerUpWard,
    PowerUpBomb,
    /// A Power-up picked up at its maximum.
    Medal,
    /// The Ward absorbed a hit.
    WardBreak,
    // Cabinet 1: enemies.
    /// A shot hit an enemy without killing it.
    EnemyHit,
    ExplosionSmall,
    ExplosionLarge,
    /// A shot glanced off a closed Clam.
    ShellPing,
    /// An Arc Gate's arc switched on.
    ArcHum,
    /// The chevron warning before a Hook.
    HookWarning,
    /// The crash that ends Cabinet 2 and starts the 2 → 3 Transition.
    FinalHit,
    // Cabinet 2: the sounds kept from the retired thrust flier
    // (docs/cabinets/retired/2-thrust-flier.md). The maze chase's own follow
    // further down.
    PowerUpShield,
    /// The Shield takes a crash.
    ShieldBreak,
    // The retired run-and-gun Cabinet 3 (docs/cabinets/retired/3-run-and-gun.md).
    // Cabinet 4 reuses its on-foot sounds.
    /// A soft step, every other run frame.
    Footstep,
    Jump,
    /// The Jet's second jump in mid-air.
    JetPuff,
    Land,
    PowerUpFlare,
    PowerUpJet,
    PowerUpHustle,
    /// A crumbling ledge starts to shake.
    LedgeCreak,
    /// A Standoff locks in as the scroll stops.
    StandoffLock,
    /// A Standoff is cleared and the scroll resumes.
    StandoffRelease,
    /// A fall into a pit (the life-lost sound follows on [`LifeLost`]).
    FallWhistle,
    // Cabinet 3, the tunneler (docs/cabinets/retired/3-tunneler.md). Power-ups D and
    // P (PowerUpHustle, PowerUpFlare), the Ward (PowerUpWard, WardBreak) and
    // the medal reuse the sounds above.
    /// The Hero digs a soil, seam, core or Power-up tile; one per tile.
    DigSoil,
    /// The Hero digs a clay tile.
    DigClay,
    /// The Hero digs a rubble tile.
    DigRubble,
    /// A prop is set.
    PropSet,
    /// A prop press with none left, or nowhere to set it.
    PropEmpty,
    Jolt,
    /// A Jolt stunned an enemy.
    Stun,
    /// A strut is knocked out (a Jolt or an Auger); [`Sfx::Rumble`] follows.
    StrutKnock,
    /// A span's 0.8 s rumble before it falls.
    Rumble,
    /// A span falls in.
    CaveIn,
    /// A cave-in buried at least one enemy.
    Bury,
    /// A core taken; the chimes climb through the Field (see
    /// `tunneler::sound::core_chime`).
    CoreChime1,
    CoreChime2,
    CoreChime3,
    CoreChime4,
    CoreChime5,
    CoreChime6,
    /// A Field's last core opens its Gate.
    GateOpen,
    /// An enemy moves in a seam; send about every 0.6 s while one is.
    SeamRipple,
    /// A seam enemy starts to surface (the bulge).
    Surface,
    /// A Seeper leaves a puddle.
    SeeperDrip,
    /// A puddle dries up.
    PuddleFizz,
    /// A Sleeper's eye opens.
    SleeperWake,
    /// The Field stirs.
    Stir,
    /// The view pans to the next Field.
    FieldPan,
    // Cabinet 4 (docs/cabinets/4-climber.md). Jump, JetPuff, Land, the shot
    // (Shot), the bolt (Lance), Power-ups G, W and J, the medal, hits, sparks,
    // explosions, the Ward, the Flit's below-chevron (HookWarning), crumbling
    // ledges (LedgeCreak), the Standoff stings and the fall (FallWhistle) reuse
    // the sounds above.
    /// A soft tick, every rung of a climb.
    LadderRung,
    /// The canopy opens.
    CanopyOpen,
    /// The open canopy flutters; send about twice a second.
    CanopyFlutter,
    PowerUpCanopy,
    PowerUpMag,
    /// The Scrap chevron appears.
    ScrapChevron,
    /// A gust arrow appears.
    GustArrow,
    /// A Picket's flash.
    PicketFlash,
    /// A Plumb's flash.
    PlumbFlash,
    /// A Vent glows before its puff.
    VentGlow,
    /// A Pitcher winds up.
    PitcherWindUp,
    /// The Winch's cable shakes before the drop.
    WinchShake,
    /// A Scrap shatters.
    ScrapShatter,
    /// A Vent puffs.
    VentPuff,
    /// A Plumb's cable pays out.
    PlumbCable,
    /// A Sweeper's hum; send about once a second while one is on screen.
    SweeperHum,
    /// A gust blows.
    GustWhistle,
    /// The Winch's hook drops.
    WinchDrop,
    /// The Winch reels in.
    WinchReel,
    // Cabinet 2, the maze chase (docs/cabinets/2-maze.md, "Sound and
    // music"). The Shield's chirp (PowerUpShield), the Shield (ShieldBreak),
    // a maxed Power-up (Medal) and the lost life reuse the sounds above.
    /// A Node goes out; the pitch climbs a step for every tenth of the maze
    /// cleared (see `maze::node_click`). Sent up to about 6 times a second.
    NodeClick1,
    NodeClick2,
    NodeClick3,
    NodeClick4,
    NodeClick5,
    NodeClick6,
    NodeClick7,
    NodeClick8,
    NodeClick9,
    NodeClick10,
    /// A hunter stands in the Coil door before stepping out.
    CoilBuzz,
    /// Warden's eye flares before a charge (0.4 s).
    WardenFlare,
    /// Warden charges down its line.
    WardenCharge,
    /// The station's alarm (#257's Pressure steps sound it).
    Klaxon,
    /// A shutter drops shut (Sinkhead's hatch in the 1 → 2 Transition).
    ShutterThud,
    /// The maze's Power-up capsule appears.
    CapsuleAppear,
    /// A maze is cleared (under the Foam flashes).
    MazeClear,
    /// The station shorts out: the 2 → 3 Transition's first sound.
    ShortOut,
    // Cabinet 2's rework (#257; docs/cabinets/2-maze.md, "Sound and music").
    // The Pressure klaxon is `Klaxon` above.
    /// The Arc fires; at most every 0.7 s (Fast charge at its max).
    ArcCrack,
    /// The Arc pressed while it is still recharging.
    ArcDry,
    /// The Arc is charged again (quiet).
    ArcReady,
    /// A hunter killed: the burst rises with the Chain, `Kill1` at ×1 to
    /// `Kill8` at ×8 (see `maze::kill_burst`).
    Kill1,
    Kill2,
    Kill3,
    Kill4,
    Kill5,
    Kill6,
    Kill7,
    Kill8,
    /// A Warden counter: a heavier kill.
    WardenCounter,
    /// A Mite killed: a lighter tick.
    MiteKill,
    /// A group of Mites comes out.
    MiteSkitter,
    /// The Chain steps up.
    ChainUp,
    /// The Chain breaks from ×3 or more.
    ChainBreak,
    /// The Pressure steps' stingers, over the klaxon (see
    /// `maze::pressure_stinger`).
    StingerAlarm,
    StingerLockdown,
    StingerMeltdown,
    /// A seal shuts (Stage 1's closing tiles).
    SealClang,
    /// The floor gives way (Stage 2's closing tiles).
    FloorFall,
    /// A hunter falls through the floor.
    HunterFall,
    /// The Blackout: the lights fail.
    PowerDown,
    /// Fast charge's chirp (F).
    PowerUpCharge,
    /// Long arc's chirp (L).
    PowerUpReach,
    // Cabinet 3, the arena (docs/cabinets/3-arena.md, "Sound and music"). The
    // lost life, the Ward (WardBreak), the Power-ups (Spread PowerUpGun,
    // Rapid PowerUpCharge, Ward PowerUpWard), the medal and the Stage-clear
    // sting reuse the sounds above; `audio/arena.rs` has the helpers.
    /// A dart; up to 11 a second with Rapid at its max, so a soft tick.
    Dart,
    /// A dart hit an enemy without killing it.
    DartHit,
    /// A Lurcher, Skitter, Reeler or Spitter killed.
    KillSmall,
    /// A Plodder or a Tether pylon killed.
    KillBig,
    /// The Blowout goes off.
    Blowout,
    /// B with the Blowout meter not full.
    BlowoutDry,
    /// The Blowout meter is full again.
    BlowoutReady,
    /// A Breach glows (its 1.0 s warning).
    BreachRumble,
    /// A Breach lets an enemy out; about every 0.3 s while a surge does.
    BreachOpen,
    /// A surge is announced.
    SurgeHorn,
    /// The LAST SURGE is announced (with its banner).
    LastSurge,
    /// A Stray saved: the chime climbs with each Stray saved in the wave
    /// (see `arena::stray_chime`).
    StraySaved1,
    StraySaved2,
    StraySaved3,
    StraySaved4,
    /// A Reeler hooks a Stray.
    StrayHooked,
    /// A Stray is dragged into a Breach.
    StrayLost,
    /// A Spitter swells before it spits (0.6 s).
    SpitterSwell,
    /// A Spitter spits a glob.
    SpitterSpit,
    /// A Tether wire flickers before it goes live (0.8 s).
    TetherFlicker,
    /// A Tether wire is live (1.2 s).
    TetherLive,
    /// A dart hit a Plodder without killing it.
    PlodderHit,
    /// A Plodder splits into dazed Skitters.
    PlodderSplit,
    /// The cage starts its ride.
    CageClank,
    /// The wave is cleared: the "CLEAR" sting.
    WaveClear,
}

impl Sfx {
    /// Menu sounds keep playing over the pause screen.
    fn pausable(self) -> bool {
        !matches!(self, Sfx::MenuMove | Sfx::MenuSelect)
    }
}

/// Every song. Each needs an entry in `assets/audio/music.ron`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Deserialize)]
pub enum Song {
    Title,
    /// Cabinet 1, Stage 1.
    LowTide,
    /// Cabinet 1, Stage 2.
    Foundry,
    /// Cabinet 1, Stage 2's run-out up the shaft: rising sequences.
    FoundryClimb,
    /// A one-shot sting on the Stage Card after a Stage is cleared.
    StageClear,
    /// The sting under the 1 → 2 Cabinet Transition (plays once).
    BankUp,
    /// Cabinet 3, Stage 1.
    Wreckfall,
    /// Cabinet 3, Stage 2.
    Roots,
    /// Cabinet 3, Stage 2's run-out: climbing in pitch toward the tower.
    RootsClimb,
    /// The sting under the 2 → 3 Cabinet Transition (plays once).
    BailOut,
    /// The sting under the 3 → 4 Cabinet Transition (plays once).
    Upswing,
    /// Cabinet 4, Stage 1.
    Footings,
    /// Cabinet 4, Stage 2.
    Crown,
    /// Cabinet 4, Stage 2's run-out: builds to a held chord (plays once).
    CrownRise,
    /// The Ending, under the summit and the score tally.
    Daybreak,
    /// Cabinet 2's maze chase, Stage 1 (the Pumphall).
    Pumphall,
    /// The Pumphall's run-out: a maze's MELTDOWN.
    PumphallRun,
    /// Cabinet 2's maze chase, Stage 2 (the Sumps).
    Sumps,
    /// The Sumps' run-out: a maze's MELTDOWN.
    SumpsRun,
    /// Cabinet 3's arena, Stage 1 (the Holding Pits), in layers.
    HoldingPits,
    /// Cabinet 3's arena, Stage 2 (the Root Halls), in layers.
    RootHalls,
    /// The Root Halls' run-out: arena 2-5's LAST SURGE.
    RootHallsRun,
}

impl Song {
    pub const ALL: [Song; 22] = [
        Song::Title,
        Song::LowTide,
        Song::Foundry,
        Song::FoundryClimb,
        Song::StageClear,
        Song::BankUp,
        Song::Wreckfall,
        Song::Roots,
        Song::RootsClimb,
        Song::BailOut,
        Song::Upswing,
        Song::Footings,
        Song::Crown,
        Song::CrownRise,
        Song::Daybreak,
        Song::Pumphall,
        Song::PumphallRun,
        Song::Sumps,
        Song::SumpsRun,
        Song::HoldingPits,
        Song::RootHalls,
        Song::RootHallsRun,
    ];
}

/// Plays a sound effect.
#[derive(Message, Clone, Copy, Debug)]
pub struct PlaySfx(pub Sfx);

/// A cue for the second Stage's run-out music, for a Cabinet with no
/// scroll to end (Cabinet 3: its last Field's Gate opens). While it exists,
/// it decides the run-out instead of the scroll left; the Cabinet inserts it
/// with its Stage and removes it when the Stage ends.
#[derive(Resource, Default, Clone, Copy, PartialEq, Eq, Debug)]
pub struct RunOutCue(pub bool);

/// The song for the current Stage, set from `stage_music.rs`. It is used while the
/// screen is [`Screen::Playing`] and cleared when the Stage ends.
#[derive(Resource, Default, Clone, Copy, PartialEq, Eq, Debug)]
pub struct StageMusic(pub Option<Song>);

/// How fast the Stage song plays, as a share of its written tempo (1.06 is
/// 6% faster). A Cabinet sets it during a Stage; it goes back to 1.0 when the
/// Stage ends, and other screens always play at 1.0.
///
/// A change while the song plays swaps in the song rendered at the new
/// tempo, at the same place in it ([`output::Output::retempo`]). Each tempo
/// is rendered the first time it is asked for and kept, so a Cabinet should
/// [`AudioBank::prepare`] the tempos it will use when its Stage starts.
#[derive(Resource, Clone, Copy, PartialEq, Debug)]
pub struct MusicTempo(pub f32);

impl Default for MusicTempo {
    fn default() -> Self {
        Self(1.0)
    }
}

/// Which of the Stage song's layers play: 0, the default, is the song's
/// base, and each layer above adds channels (`music.rs`). A Cabinet sets it
/// during a Stage (the arena's surges, `arena::surge_layer`); it goes back
/// to 0 when the Stage ends. A song without that many layers plays its top
/// one. Every layer is rendered at start-up, so a change never stalls.
///
/// A change while the song plays swaps in the new mix at the same place, as
/// a [`MusicTempo`] change does.
#[derive(Resource, Default, Clone, Copy, PartialEq, Eq, Debug)]
pub struct MusicLayer(pub u8);

/// Tempos are kept to a thousandth, so each rendering can be looked up.
fn tempo_key(tempo: f32) -> u32 {
    (tempo.clamp(0.5, 2.0) * 1000.0).round() as u32
}

/// The song for the Cabinet Transition showing now, set by the Transition.
/// It is cleared when the Transition ends.
#[derive(Resource, Default, Clone, Copy, PartialEq, Eq, Debug)]
pub struct TransitionMusic(pub Option<Song>);

/// The song that should be playing now, worked out every frame by
/// [`choose_music`] so no schedule ordering can overwrite a Cabinet's choice.
/// With the song, its tempo ([`tempo_key`]) and its layer ([`MusicLayer`]).
#[derive(Resource, Default, Clone, Copy, PartialEq, Eq, Debug)]
struct WantedMusic(Option<Rendering>);

/// A song at a tempo ([`tempo_key`]) and a layer ([`MusicLayer`]).
type Rendering = (Song, u32, u8);

/// The song each screen outside a Stage plays. The Stage Card's depends on
/// why it is showing.
pub fn song_for_screen(screen: Screen, card: Option<CardReason>) -> Option<Song> {
    match screen {
        Screen::Title | Screen::PracticeSelect => Some(Song::Title),
        Screen::StageCard if card == Some(CardReason::StageCleared) => Some(Song::StageClear),
        // A Cabinet's last Stage goes straight to the Transition; the sting
        // opens it until each Transition has its own music.
        Screen::CabinetTransition => Some(Song::StageClear),
        Screen::Ending => Some(Song::Daybreak),
        _ => None,
    }
}

/// Master volume (0–1) and mute, saved across sessions.
#[derive(Resource, Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct AudioSettings {
    pub volume: f32,
    pub muted: bool,
}

impl Default for AudioSettings {
    fn default() -> Self {
        Self {
            volume: 0.8,
            muted: false,
        }
    }
}

impl AudioSettings {
    pub fn gain(&self) -> f32 {
        if self.muted {
            0.0
        } else {
            self.volume.clamp(0.0, 1.0)
        }
    }
}

/// Every rendered buffer, made once at start-up.
#[derive(Resource)]
pub struct AudioBank {
    sfx: HashMap<Sfx, Arc<[f32]>>,
    /// Each song at its written tempo and layer 0, with whether it loops.
    songs: HashMap<Song, (Arc<[f32]>, bool)>,
    /// The note data, to render a song at another tempo.
    defs: HashMap<Song, music::SongDef>,
    /// The songs rendered at other tempos and layers so far: every layer
    /// above 0 at the written tempo from start-up, and every layer of a
    /// tempo the first time it is asked for.
    renderings: HashMap<Rendering, Arc<[f32]>>,
}

impl AudioBank {
    pub fn render() -> Result<Self, String> {
        let defs: HashMap<Sfx, Vec<synth::Tone>> =
            ron::from_str(SFX_RON).map_err(|e| format!("assets/audio/sfx.ron: {e}"))?;
        let mut sfx = HashMap::new();
        for &id in Sfx::ALL {
            let tones = defs
                .get(&id)
                .ok_or_else(|| format!("assets/audio/sfx.ron: no {id:?}"))?;
            sfx.insert(id, synth::render_tones(tones).into());
        }

        let defs: HashMap<Song, music::SongDef> =
            ron::from_str(MUSIC_RON).map_err(|e| format!("assets/audio/music.ron: {e}"))?;
        let mut songs = HashMap::new();
        let mut renderings = HashMap::new();
        for id in Song::ALL {
            let def = defs
                .get(&id)
                .ok_or_else(|| format!("assets/audio/music.ron: no {id:?}"))?;
            let mut layers = def
                .render_layers()
                .map_err(|e| format!("assets/audio/music.ron: {id:?}: {e}"))?
                .into_iter();
            let base = layers.next().expect("a song has a layer 0");
            songs.insert(id, (base.into(), def.looping));
            for (layer, samples) in (1..).zip(layers) {
                renderings.insert((id, 1000, layer), samples.into());
            }
        }
        Ok(Self {
            sfx,
            songs,
            defs,
            renderings,
        })
    }

    /// Renders `song` at `tempo` now, if it isn't already, so playing it
    /// later doesn't stall a frame. A Cabinet calls this as its Stage starts.
    pub fn prepare(&mut self, song: Song, tempo: f32) {
        self.song_at(song, tempo_key(tempo), 0);
    }

    /// The song's buffer at a tempo ([`tempo_key`]) and a layer (its top
    /// one if it has fewer), rendering every layer of that tempo the first
    /// time.
    fn song_at(&mut self, song: Song, key: u32, layer: u8) -> Arc<[f32]> {
        let layer = layer.min(self.defs[&song].top_layer());
        if (key, layer) == (1000, 0) {
            return self.songs[&song].0.clone();
        }
        if !self.renderings.contains_key(&(song, key, layer)) {
            let layers = self.defs[&song]
                .at_tempo(key as f32 / 1000.0)
                .render_layers()
                .expect("a song that renders renders at any tempo");
            for (n, samples) in (0..).zip(layers) {
                self.renderings.insert((song, key, n), samples.into());
            }
        }
        self.renderings[&(song, key, layer)].clone()
    }
}

/// The song playing now and how to stop it.
#[derive(Resource, Default)]
struct NowPlaying(Option<(Rendering, StopHandle)>);

/// Opens the sound device on the first input. On the desktop there is no
/// autoplay rule, so it opens straight away.
fn open_on_first_input(
    mut output: ResMut<Output>,
    controls: Res<Controls>,
    keys: Res<ButtonInput<KeyCode>>,
    mouse: Res<ButtonInput<MouseButton>>,
) {
    let input = controls.any_just_pressed()
        || keys.get_just_pressed().next().is_some()
        || mouse.get_just_pressed().next().is_some();
    if input || cfg!(not(target_arch = "wasm32")) {
        output.open();
    }
}

fn toggle_mute(keys: Res<ButtonInput<KeyCode>>, mut settings: ResMut<AudioSettings>) {
    if keys.just_pressed(KeyCode::KeyM) {
        settings.muted = !settings.muted;
        storage::store(AUDIO_KEY, &*settings);
        info!("Sound {}", if settings.muted { "muted" } else { "on" });
    }
}

fn apply_settings(settings: Res<AudioSettings>, output: Res<Output>) {
    output.master.set_gain(settings.gain());
}

fn apply_pause(paused: Res<Paused>, screen: Res<State<Screen>>, output: Res<Output>) {
    output
        .master
        .set_paused(paused.0 && *screen.get() == Screen::Playing);
}

fn choose_music(
    screen: Res<State<Screen>>,
    stage: Res<StageMusic>,
    card: Option<Res<CardReason>>,
    transition: Res<TransitionMusic>,
    tempo: Res<MusicTempo>,
    layer: Res<MusicLayer>,
    mut wanted: ResMut<WantedMusic>,
) {
    let (song, tempo, layer) = match screen.get() {
        Screen::Playing => (stage.0, tempo.0, layer.0),
        Screen::CabinetTransition if transition.0.is_some() => (transition.0, 1.0, 0),
        other => (song_for_screen(*other, card.map(|c| *c)), 1.0, 0),
    };
    wanted.set_if_neq(WantedMusic(song.map(|s| (s, tempo_key(tempo), layer))));
}

fn reset_music_tempo(mut tempo: ResMut<MusicTempo>, mut layer: ResMut<MusicLayer>) {
    *tempo = MusicTempo::default();
    *layer = MusicLayer::default();
}

fn clear_stage_music(mut stage: ResMut<StageMusic>) {
    stage.0 = None;
}

fn clear_transition_music(mut transition: ResMut<TransitionMusic>) {
    transition.0 = None;
}

fn play_music(
    music: Res<WantedMusic>,
    mut bank: ResMut<AudioBank>,
    output: Res<Output>,
    mut now: ResMut<NowPlaying>,
) {
    let playing = now.0.as_ref().map(|(song, _)| *song);
    if playing == music.0 {
        return;
    }
    // The same song at a new tempo or layer carries on from where it is.
    if let (Some((was, stop)), Some((song, key, layer))) = (&mut now.0, music.0)
        && was.0 == song
    {
        output.retempo(stop, &bank.song_at(song, key, layer));
        *was = (song, key, layer);
        return;
    }
    if let Some((_, stop)) = now.0.take() {
        stop.stop();
    }
    if let Some((song, key, layer)) = music.0 {
        let looping = bank.songs[&song].1;
        let samples = bank.song_at(song, key, layer);
        let play = Play {
            looping,
            pausable: true,
            gain: MUSIC_GAIN,
        };
        // Without a device yet, `now` stays empty and this retries next frame.
        now.0 = output
            .play(&samples, play)
            .map(|stop| ((song, key, layer), stop));
    }
}

/// Plays each requested sound once per frame, however many times it was
/// asked for (a Hook pair, several enemies dying together).
fn play_sfx(mut requests: MessageReader<PlaySfx>, bank: Res<AudioBank>, output: Res<Output>) {
    let mut seen = Vec::new();
    for PlaySfx(sfx) in requests.read() {
        if seen.contains(sfx) {
            continue;
        }
        seen.push(*sfx);
        let play = Play {
            looping: false,
            pausable: sfx.pausable(),
            gain: 1.0,
        };
        output.play(&bank.sfx[sfx], play);
    }
}

/// Lost and extra lives sound the same in every Cabinet, so they are played
/// here rather than by each Cabinet. Lives are only watched during a Stage,
/// so a new Run's fresh lives don't sound like an extra life.
fn life_sounds(
    mut lost: MessageReader<LifeLost>,
    screen: Res<State<Screen>>,
    session: Option<Res<Session>>,
    mut last_lives: Local<Option<u32>>,
    mut sfx: MessageWriter<PlaySfx>,
) {
    if lost.read().count() > 0 {
        sfx.write(PlaySfx(Sfx::LifeLost));
    }
    let playing = *screen.get() == Screen::Playing;
    let lives = session.filter(|_| playing).map(|s| s.lives);
    if let (Some(before), Some(now)) = (*last_lives, lives)
        && now > before
    {
        sfx.write(PlaySfx(Sfx::ExtraLife));
    }
    *last_lives = lives;
}

pub struct AudioPlugin;

impl Plugin for AudioPlugin {
    fn build(&self, app: &mut App) {
        let started = Instant::now();
        let bank = AudioBank::render().expect("embedded audio data must be valid");
        info!("Generated audio in {} ms", started.elapsed().as_millis());

        let settings = storage::load::<AudioSettings>(AUDIO_KEY).unwrap_or_default();
        app.insert_resource(bank)
            .insert_resource(settings)
            .init_resource::<Output>()
            .init_resource::<StageMusic>()
            .init_resource::<TransitionMusic>()
            .init_resource::<WantedMusic>()
            .init_resource::<MusicTempo>()
            .init_resource::<MusicLayer>()
            .init_resource::<NowPlaying>()
            .add_message::<PlaySfx>()
            .add_systems(
                OnExit(Screen::Playing),
                (clear_stage_music, reset_music_tempo),
            )
            .add_systems(Update, life_sounds.before(play_sfx))
            .add_plugins(stage_music::StageMusicPlugin)
            .add_systems(OnExit(Screen::CabinetTransition), clear_transition_music)
            .add_systems(
                Update,
                (
                    open_on_first_input.run_if(|o: Res<Output>| o.is_closed()),
                    toggle_mute,
                    apply_settings.run_if(resource_changed::<AudioSettings>),
                    apply_pause,
                    choose_music,
                    play_music,
                    play_sfx,
                )
                    .chain(),
            );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn embedded_audio_renders() {
        let bank = AudioBank::render().unwrap();
        for id in Sfx::ALL {
            let len = bank.sfx[id].len();
            assert!(len > 0 && len < synth::SAMPLE_RATE as usize * 2, "{id:?}");
        }
        for id in Song::ALL {
            assert!(!bank.songs[&id].0.is_empty(), "{id:?}");
        }
    }

    #[test]
    fn the_arena_songs_have_their_layers_and_the_others_none() {
        let mut bank = AudioBank::render().unwrap();
        for id in Song::ALL {
            let top = bank.defs[&id].top_layer();
            let layered = matches!(id, Song::HoldingPits | Song::RootHalls);
            assert_eq!(top, if layered { arena::TOP_LAYER } else { 0 }, "{id:?}");
            // Every layer is ready from start-up, the same length as the base.
            let base = bank.songs[&id].0.clone();
            for layer in 1..=top {
                let samples = bank.renderings[&(id, 1000, layer)].clone();
                assert_eq!(samples.len(), base.len(), "{id:?} layer {layer}");
            }
            // A layer the song doesn't have plays its top one.
            let over = bank.song_at(id, 1000, arena::TOP_LAYER + 2);
            let want = bank.song_at(id, 1000, top);
            assert!(Arc::ptr_eq(&over, &want), "{id:?}");
        }
        // Each layer adds to the one under it: louder, and the base is the
        // same samples underneath (one shared scale).
        let rms = |s: &[f32]| (s.iter().map(|x| x * x).sum::<f32>() / s.len() as f32).sqrt();
        for id in [Song::HoldingPits, Song::RootHalls] {
            let levels: Vec<f32> = (0..=arena::TOP_LAYER)
                .map(|l| rms(&bank.song_at(id, 1000, l)))
                .collect();
            assert!(levels.windows(2).all(|w| w[0] < w[1]), "{id:?}: {levels:?}");
        }
        // Another tempo renders every layer too.
        let fast = bank.song_at(Song::RootHalls, 1100, 2);
        let base = bank.song_at(Song::RootHalls, 1100, 0);
        assert_eq!(fast.len(), base.len());
        assert!(!Arc::ptr_eq(&fast, &base));
    }

    #[test]
    fn no_rendered_buffer_clips() {
        let bank = AudioBank::render().unwrap();
        let buffers = bank
            .sfx
            .iter()
            .map(|(id, s)| (format!("{id:?}"), s))
            .chain(bank.songs.iter().map(|(id, (s, _))| (format!("{id:?}"), s)))
            .chain(
                bank.renderings
                    .iter()
                    .map(|((id, _, layer), s)| (format!("{id:?} layer {layer}"), s)),
            );
        for (name, samples) in buffers {
            let peak = samples.iter().fold(0.0f32, |m, s| m.max(s.abs()));
            assert!(peak <= synth::MAX_PEAK, "{name} peaks at {peak}");
        }
    }

    #[test]
    fn rendering_the_bank_is_deterministic() {
        let a = AudioBank::render().unwrap();
        let b = AudioBank::render().unwrap();
        assert_eq!(a.sfx, b.sfx);
        assert_eq!(a.songs, b.songs);
    }

    #[test]
    fn songs_loop_on_whole_rows_and_the_sting_does_not_loop() {
        let defs: HashMap<Song, music::SongDef> = ron::from_str(MUSIC_RON).unwrap();
        let bank = AudioBank::render().unwrap();
        for id in Song::ALL {
            let def = &defs[&id];
            let (samples, looping) = &bank.songs[&id];
            assert_eq!(
                *looping,
                !matches!(
                    id,
                    Song::StageClear
                        | Song::BankUp
                        | Song::BailOut
                        | Song::Upswing
                        | Song::CrownRise
                ),
                "{id:?}"
            );
            if *looping {
                let rows = def.rows().unwrap() * def.samples_per_row();
                assert_eq!(samples.len(), rows, "{id:?}");
            }
        }
        let sting = bank.songs[&Song::StageClear].0.len() as f32 / synth::SAMPLE_RATE as f32;
        assert!((1.0..4.0).contains(&sting), "sting lasts {sting} s");
    }

    #[test]
    fn stage_tracks_are_near_their_design_tempo() {
        let defs: HashMap<Song, music::SongDef> = ron::from_str(MUSIC_RON).unwrap();
        // docs/cabinets/1-side-shooter.md: about 150 and 160 BPM.
        assert_eq!(defs[&Song::LowTide].bpm, 150.0);
        assert_eq!(defs[&Song::Foundry].bpm, 160.0);
        assert_eq!(defs[&Song::FoundryClimb].bpm, 160.0);
        // docs/cabinets/retired/3-run-and-gun.md: about 120 and 150 BPM.
        assert_eq!(defs[&Song::Wreckfall].bpm, 120.0);
        assert_eq!(defs[&Song::Roots].bpm, 150.0);
        assert_eq!(defs[&Song::RootsClimb].bpm, 150.0);
        // docs/cabinets/4-climber.md: about 112 and 144 BPM.
        assert_eq!(defs[&Song::Footings].bpm, 112.0);
        assert_eq!(defs[&Song::Crown].bpm, 144.0);
        assert_eq!(defs[&Song::CrownRise].bpm, 144.0);
        // The Ending (#28): slower, after CrownRise's held chord.
        assert_eq!(defs[&Song::Daybreak].bpm, 116.0);
        // docs/cabinets/2-maze.md (#257): about 150 and 144 BPM.
        assert_eq!(defs[&Song::Pumphall].bpm, 150.0);
        assert_eq!(defs[&Song::PumphallRun].bpm, 150.0);
        assert_eq!(defs[&Song::Sumps].bpm, 144.0);
        assert_eq!(defs[&Song::SumpsRun].bpm, 144.0);
        // docs/cabinets/3-arena.md (#272): Stage 2 faster than Stage 1.
        assert_eq!(defs[&Song::HoldingPits].bpm, 128.0);
        assert_eq!(defs[&Song::RootHalls].bpm, 156.0);
        assert_eq!(defs[&Song::RootHallsRun].bpm, 156.0);
    }

    /// Writes every sound to `target/audio-preview/*.wav` for listening:
    /// `cargo test export_wavs -- --ignored`.
    #[test]
    #[ignore]
    fn export_wavs() {
        let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("target/audio-preview");
        std::fs::create_dir_all(&dir).unwrap();
        let bank = AudioBank::render().unwrap();
        let named = bank.sfx.iter().map(|(id, s)| (format!("{id:?}"), s)).chain(
            bank.songs
                .iter()
                .map(|(id, (s, _))| (format!("song-{id:?}"), s)),
        );
        for (name, samples) in named {
            let clipped = samples.iter().filter(|s| s.abs() >= 1.0).count();
            let peak = samples.iter().fold(0.0f32, |m, s| m.max(s.abs()));
            println!(
                "{name}: {} samples, peak {peak:.2}, clipped {clipped}",
                samples.len()
            );
            std::fs::write(dir.join(format!("{name}.wav")), wav(samples)).unwrap();
        }
    }

    /// Level in dBFS (0 = full scale).
    fn db(x: f32) -> f32 {
        20.0 * x.max(1e-6).log10()
    }

    /// Peak, whole-buffer RMS and the loudest 0.3 s window's RMS, as the
    /// mix hears them (music already scaled by [`MUSIC_GAIN`]).
    fn levels(samples: &[f32], gain: f32) -> (f32, f32, f32) {
        let peak = samples.iter().fold(0.0f32, |m, s| m.max(s.abs())) * gain;
        let rms = |s: &[f32]| (s.iter().map(|x| x * x).sum::<f32>() / s.len().max(1) as f32).sqrt();
        let window = synth::samples_for(0.3).min(samples.len()).max(1);
        let loudest = samples
            .chunks(window / 2)
            .enumerate()
            .map(|(i, _)| {
                let start = i * window / 2;
                rms(&samples[start..(start + window).min(samples.len())])
            })
            .fold(0.0f32, f32::max);
        (db(peak), db(rms(samples) * gain), db(loudest * gain))
    }

    /// A sound sent every `every` seconds for 3 s, overlapping itself: its
    /// peak and steady RMS in dB, over the last 2 s.
    fn steady(samples: &[f32], every: f32) -> (f32, f32) {
        let mut out = vec![0.0f32; synth::samples_for(3.0)];
        let mut at = 0.0;
        while at < 3.0 {
            let start = synth::samples_for(at);
            for (i, s) in samples.iter().enumerate() {
                if let Some(o) = out.get_mut(start + i) {
                    *o += s;
                }
            }
            at += every;
        }
        let (peak, rms, _) = levels(&out[synth::samples_for(1.0)..], 1.0);
        (peak, rms)
    }

    /// A sound held on a beat for seconds on end (gunfire, footsteps, Nodes)
    /// sits under the music, so it doesn't tire the ear or bury the tune:
    /// at least 2 dB under the quietest Stage track (#197).
    #[test]
    fn repeated_sounds_sit_under_the_music() {
        let bank = AudioBank::render().unwrap();
        let quietest = [
            Song::LowTide,
            Song::Foundry,
            Song::Wreckfall,
            Song::Roots,
            Song::Footings,
            Song::Crown,
            Song::Pumphall,
            Song::Sumps,
            // The arena's at their base layer, before the first surge.
            Song::HoldingPits,
            Song::RootHalls,
        ]
        .iter()
        .map(|id| levels(&bank.songs[id].0, MUSIC_GAIN).1)
        .fold(f32::MAX, f32::min);
        for (id, every) in REPEATED {
            let (_, rms) = steady(&bank.sfx[&id], every);
            assert!(
                rms <= quietest - 2.0,
                "{id:?}: {rms:.1} dB against {quietest:.1} dB"
            );
        }
    }

    /// The sounds sent on a beat while something lasts, and the beat (from
    /// each sender: the side shooter's fire rate, the climber's steps and
    /// rungs, the doc comments on [`Sfx`]).
    const REPEATED: [(Sfx, f32); 21] = [
        (Sfx::Shot, 0.1),
        (Sfx::Bomblet, 0.5),
        (Sfx::Footstep, 0.25),
        (Sfx::LadderRung, 1.0 / 6.0),
        (Sfx::DigSoil, 0.25),
        (Sfx::SeamRipple, 0.6),
        (Sfx::CanopyFlutter, 0.5),
        (Sfx::SweeperHum, 1.0),
        // A Node every tile at the Hero's speed (#257): 12 px at 96 px/s.
        (Sfx::NodeClick1, 12.0 / 96.0),
        (Sfx::NodeClick2, 12.0 / 96.0),
        (Sfx::NodeClick3, 12.0 / 96.0),
        (Sfx::NodeClick4, 12.0 / 96.0),
        (Sfx::NodeClick5, 12.0 / 96.0),
        (Sfx::NodeClick6, 12.0 / 96.0),
        (Sfx::NodeClick7, 12.0 / 96.0),
        (Sfx::NodeClick8, 12.0 / 96.0),
        (Sfx::NodeClick9, 12.0 / 96.0),
        (Sfx::NodeClick10, 12.0 / 96.0),
        // The Arc at Fast charge's max recharge.
        (Sfx::ArcCrack, 0.7),
        // The arena's darts at Rapid's max: 7 + 2 × 2 a second (#272).
        (Sfx::Dart, 1.0 / 11.0),
        // A Breach releasing a surge, one every 0.3 s.
        (Sfx::BreachOpen, 0.3),
    ];

    /// Prints every sound's and song's level as the mix hears it, for the
    /// audio audit (#197):
    /// `cargo test audio_audit -- --ignored --nocapture`.
    #[test]
    #[ignore]
    fn audio_audit() {
        let bank = AudioBank::render().unwrap();
        println!("| Song | length s | peak dB | RMS dB | loudest 0.3 s dB |");
        println!("|---|---|---|---|---|");
        for id in Song::ALL {
            let (samples, _) = &bank.songs[&id];
            let (peak, rms, loud) = levels(samples, MUSIC_GAIN);
            let len = samples.len() as f32 / synth::SAMPLE_RATE as f32;
            println!("| {id:?} | {len:.1} | {peak:.1} | {rms:.1} | {loud:.1} |");
        }
        println!("\n| Sfx | length s | peak dB | loudest 0.3 s dB |");
        println!("|---|---|---|---|");
        for id in Sfx::ALL {
            let samples = &bank.sfx[id];
            let (peak, _, loud) = levels(samples, 1.0);
            let len = samples.len() as f32 / synth::SAMPLE_RATE as f32;
            println!("| {id:?} | {len:.2} | {peak:.1} | {loud:.1} |");
        }
        // Sounds sent on a beat for as long as something lasts, as 3 s of
        // them overlapping, measured over the last 2 s.
        println!("\n| Repeated Sfx | every s | steady RMS dB | peak dB |");
        println!("|---|---|---|---|");
        for (id, every) in REPEATED {
            let (peak, rms) = steady(&bank.sfx[&id], every);
            println!("| {id:?} | {every} | {rms:.1} | {peak:.1} |");
        }
    }

    /// 16-bit mono PCM WAV.
    fn wav(samples: &[f32]) -> Vec<u8> {
        let data_len = samples.len() as u32 * 2;
        let mut out = Vec::with_capacity(44 + data_len as usize);
        out.extend(b"RIFF");
        out.extend((36 + data_len).to_le_bytes());
        out.extend(b"WAVEfmt ");
        out.extend(16u32.to_le_bytes());
        out.extend(1u16.to_le_bytes()); // PCM
        out.extend(1u16.to_le_bytes()); // mono
        out.extend(synth::SAMPLE_RATE.to_le_bytes());
        out.extend((synth::SAMPLE_RATE * 2).to_le_bytes());
        out.extend(2u16.to_le_bytes());
        out.extend(16u16.to_le_bytes());
        out.extend(b"data");
        out.extend(data_len.to_le_bytes());
        for s in samples {
            out.extend(((s.clamp(-1.0, 1.0) * i16::MAX as f32) as i16).to_le_bytes());
        }
        out
    }

    /// An app with just the screens and the music choice.
    fn music_app() -> App {
        let mut app = App::new();
        app.add_plugins(bevy::state::app::StatesPlugin)
            .init_state::<Screen>()
            .init_resource::<StageMusic>()
            .init_resource::<TransitionMusic>()
            .init_resource::<WantedMusic>()
            .init_resource::<MusicTempo>()
            .init_resource::<MusicLayer>()
            .add_systems(
                OnExit(Screen::Playing),
                (clear_stage_music, reset_music_tempo),
            )
            .add_systems(OnExit(Screen::CabinetTransition), clear_transition_music)
            .add_systems(Update, choose_music);
        app
    }

    fn wanted(app: &App) -> Option<Song> {
        wanted_at(app).map(|(song, _)| song)
    }

    fn wanted_at(app: &App) -> Option<(Song, u32)> {
        app.world()
            .resource::<WantedMusic>()
            .0
            .map(|(song, tempo, _)| (song, tempo))
    }

    fn wanted_layer(app: &App) -> Option<(Song, u8)> {
        app.world()
            .resource::<WantedMusic>()
            .0
            .map(|(song, _, layer)| (song, layer))
    }

    fn go(app: &mut App, screen: Screen) {
        app.world_mut()
            .resource_mut::<NextState<Screen>>()
            .set(screen);
        app.update();
    }

    #[test]
    fn music_follows_the_screen() {
        let mut app = music_app();
        app.update();
        assert_eq!(wanted(&app), Some(Song::Title));
        go(&mut app, Screen::StageCard);
        assert_eq!(wanted(&app), None);
        go(&mut app, Screen::Playing);
        assert_eq!(wanted(&app), None);
        go(&mut app, Screen::Ending);
        assert_eq!(wanted(&app), Some(Song::Daybreak));
        go(&mut app, Screen::NameEntry);
        assert_eq!(wanted(&app), None);
    }

    #[test]
    fn the_stage_song_takes_the_tempo_and_it_resets_when_the_stage_ends() {
        let mut app = music_app();
        app.update();
        // The tempo only touches a Stage's song.
        app.insert_resource(MusicTempo(1.06));
        app.update();
        assert_eq!(wanted_at(&app), Some((Song::Title, 1000)));
        go(&mut app, Screen::Playing);
        app.insert_resource(StageMusic(Some(Song::Pumphall)));
        app.update();
        assert_eq!(wanted_at(&app), Some((Song::Pumphall, 1060)));
        app.insert_resource(MusicTempo(1.12));
        app.update();
        assert_eq!(wanted_at(&app), Some((Song::Pumphall, 1120)));
        go(&mut app, Screen::Ending);
        assert_eq!(*app.world().resource::<MusicTempo>(), MusicTempo(1.0));
        assert_eq!(wanted_at(&app), Some((Song::Daybreak, 1000)));
    }

    #[test]
    fn the_stage_song_takes_the_layer_and_it_resets_when_the_stage_ends() {
        let mut app = music_app();
        app.update();
        // The layer only touches a Stage's song.
        app.insert_resource(MusicLayer(2));
        app.update();
        assert_eq!(wanted_layer(&app), Some((Song::Title, 0)));
        go(&mut app, Screen::Playing);
        app.insert_resource(StageMusic(Some(Song::HoldingPits)));
        app.update();
        assert_eq!(wanted_layer(&app), Some((Song::HoldingPits, 2)));
        app.insert_resource(MusicLayer(3));
        app.update();
        assert_eq!(wanted_layer(&app), Some((Song::HoldingPits, 3)));
        go(&mut app, Screen::StageCard);
        assert_eq!(*app.world().resource::<MusicLayer>(), MusicLayer(0));
        assert_eq!(wanted_layer(&app), None);
    }

    #[test]
    fn a_song_at_another_tempo_is_the_same_rows_shorter_and_is_kept() {
        let defs: HashMap<Song, music::SongDef> = ron::from_str(MUSIC_RON).unwrap();
        let mut bank = AudioBank::render().unwrap();
        let base = bank.song_at(Song::Sumps, 1000, 0);
        assert!(Arc::ptr_eq(&base, &bank.songs[&Song::Sumps].0));
        bank.prepare(Song::Sumps, 1.12);
        let fast = bank.song_at(Song::Sumps, 1120, 0);
        let def = defs[&Song::Sumps].at_tempo(1.12);
        assert_eq!(fast.len(), def.rows().unwrap() * def.samples_per_row());
        let ratio = base.len() as f32 / fast.len() as f32;
        assert!((ratio - 1.12).abs() < 0.001, "{ratio}");
        // Rendered once, then kept.
        assert!(Arc::ptr_eq(&fast, &bank.song_at(Song::Sumps, 1120, 0)));
        let peak = fast.iter().fold(0.0f32, |m, s| m.max(s.abs()));
        assert!(peak <= synth::MAX_PEAK);
    }

    #[test]
    fn a_transition_plays_its_sting_once_and_clears_it() {
        let mut app = music_app();
        app.add_systems(
            OnEnter(Screen::CabinetTransition),
            |mut music: ResMut<TransitionMusic>| music.0 = Some(Song::BankUp),
        );
        app.update();
        go(&mut app, Screen::CabinetTransition);
        assert_eq!(wanted(&app), Some(Song::BankUp));
        go(&mut app, Screen::StageCard);
        assert_eq!(wanted(&app), None);
        assert_eq!(app.world().resource::<TransitionMusic>().0, None);
        let bank = AudioBank::render().unwrap();
        // Each sting fits its Transition (5.5 s and 6 s).
        for (song, max) in [
            (Song::BankUp, 5.5),
            (Song::BailOut, 6.0),
            (Song::Upswing, 5.5),
        ] {
            let (samples, looping) = &bank.songs[&song];
            assert!(!looping);
            let seconds = samples.len() as f32 / synth::SAMPLE_RATE as f32;
            assert!((4.0..max).contains(&seconds), "{song:?}: {seconds} s");
        }
    }

    #[test]
    fn a_cabinet_sets_stage_music_on_enter() {
        let mut app = music_app();
        app.add_systems(OnEnter(Screen::Playing), |mut stage: ResMut<StageMusic>| {
            stage.0 = Some(Song::Title)
        });
        app.update();
        go(&mut app, Screen::StageCard);
        go(&mut app, Screen::Playing);
        assert_eq!(wanted(&app), Some(Song::Title));
        // It survives later frames and is cleared when the Stage ends.
        app.update();
        assert_eq!(wanted(&app), Some(Song::Title));
        go(&mut app, Screen::StageCard);
        assert_eq!(wanted(&app), None);
        assert_eq!(app.world().resource::<StageMusic>().0, None);
    }

    #[test]
    fn the_stage_card_stings_only_after_a_clear() {
        let mut app = music_app();
        app.update();
        app.insert_resource(CardReason::NewRun);
        go(&mut app, Screen::StageCard);
        assert_eq!(wanted(&app), None);
        go(&mut app, Screen::Playing);
        app.insert_resource(CardReason::StageCleared);
        go(&mut app, Screen::StageCard);
        assert_eq!(wanted(&app), Some(Song::StageClear));
        // A Cabinet's last Stage: the sting opens the Transition instead.
        go(&mut app, Screen::Playing);
        go(&mut app, Screen::CabinetTransition);
        assert_eq!(wanted(&app), Some(Song::StageClear));
        app.insert_resource(CardReason::AfterTransition);
        go(&mut app, Screen::StageCard);
        assert_eq!(wanted(&app), None);
    }

    fn life_app() -> App {
        let mut app = App::new();
        app.add_plugins(bevy::state::app::StatesPlugin)
            .init_state::<Screen>()
            .add_message::<LifeLost>()
            .add_message::<PlaySfx>()
            .add_systems(Update, life_sounds);
        app
    }

    fn played(app: &mut App) -> Vec<Sfx> {
        let mut messages = app.world_mut().resource_mut::<Messages<PlaySfx>>();
        messages.drain().map(|PlaySfx(s)| s).collect()
    }

    #[test]
    fn lives_lost_and_gained_make_their_sounds() {
        let mut app = life_app();
        let tuning = crate::tuning::Tuning::default();
        app.insert_resource(Session::new_run(&tuning));
        go(&mut app, Screen::Playing);
        assert_eq!(played(&mut app), []);

        app.world_mut().write_message(LifeLost);
        app.update();
        assert_eq!(played(&mut app), [Sfx::LifeLost]);

        app.world_mut().resource_mut::<Session>().lives += 1;
        app.update();
        assert_eq!(played(&mut app), [Sfx::ExtraLife]);
        app.update();
        assert_eq!(played(&mut app), []);

        // Game Over, then a new Run with fresh lives: not an extra life.
        app.world_mut().resource_mut::<Session>().lives = 0;
        go(&mut app, Screen::GameOver);
        app.insert_resource(Session::new_run(&tuning));
        go(&mut app, Screen::StageCard);
        go(&mut app, Screen::Playing);
        assert_eq!(played(&mut app), []);
    }

    #[test]
    fn only_menu_sounds_play_over_the_pause_menu() {
        for sfx in Sfx::ALL {
            let menu = matches!(sfx, Sfx::MenuMove | Sfx::MenuSelect);
            assert_eq!(sfx.pausable(), !menu, "{sfx:?}");
        }
    }

    #[test]
    fn mute_silences_and_volume_is_clamped() {
        let muted = AudioSettings {
            muted: true,
            ..default()
        };
        assert_eq!(muted.gain(), 0.0);
        let loud = AudioSettings {
            volume: 3.0,
            muted: false,
        };
        assert_eq!(loud.gain(), 1.0);
    }
}
