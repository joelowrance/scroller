//! Every gameplay number, read from `assets/tuning.ron`.
//!
//! The file is compiled into the binary, so the web build always has the
//! committed values. On desktop the file on disk is also read at startup and
//! re-read whenever it changes, so numbers can be tuned while the game runs.

use bevy::prelude::*;
use serde::Deserialize;

use crate::cabinets::CABINET_COUNT;
use crate::cabinets::arena::tuning::ArenaTuning;
use crate::cabinets::climber::tuning::ClimberTuning;
use crate::cabinets::maze::tuning::MazeTuning;
use crate::cabinets::side_shooter::tuning::SideShooterTuning;
use crate::cabinets::tunneler::tuning::TunnelerTuning;
use crate::presentation::PresentationTuning;
use crate::run::STAGES_PER_CABINET;

const EMBEDDED: &str = include_str!("../assets/tuning.ron");

#[derive(Resource, Clone, Debug, Deserialize)]
#[serde(default)]
pub struct Tuning {
    pub starting_lives: u32,
    /// The HUD draws at most 5 life diamonds (`LIFE_SLOTS` in
    /// `screens/hud.rs`); raising this past 5 needs room made there.
    pub max_lives: u32,
    pub first_extra_life: u64,
    pub extra_life_every: u64,
    /// Seconds of idle time before Attract Mode flips between panels.
    pub attract_panel_seconds: f32,
    /// Seconds of Cabinet gameplay Attract Mode shows between the title and
    /// the High Score Table.
    pub attract_demo_seconds: f32,
    /// Points the Ending pays for each life left when the Run is finished.
    pub ending_life_bonus: u64,
    /// Enables developer keys (K: lose a life, P: +1000 points, C: clear Stage,
    /// F2: sprite sheet, F3: one explosion of each size) and the other debug
    /// aids. Off in release builds; dev builds force it on (`enable_dev_debug`)
    /// and the web build turns it on with `?debug` in the URL.
    pub debug_keys: bool,
    /// Debug aid (needs `debug_keys`): nothing can hit the Hero.
    pub invincible_hero: bool,
    /// `?cabinet=N` (1-based in the URL, 0-based here): skip the title and
    /// start an unranked Run at that Cabinet. Taken once by the flow.
    #[serde(skip)]
    pub start_cabinet: Option<usize>,
    /// `?stage=M` (1-based in the URL): the Stage that Run starts at.
    #[serde(skip)]
    pub start_stage: usize,
    /// Debug aid (needs `debug_keys`): game speed multiplier during a Stage.
    pub time_scale: f32,
    /// Debug aid (needs `debug_keys`): game speed multiplier during a Cabinet
    /// Transition, so it can be watched or screenshot slowly.
    pub transition_time_scale: f32,
    pub kit: KitTuning,
    pub presentation: PresentationTuning,
    pub placeholder: PlaceholderTuning,
    pub side_shooter: SideShooterTuning,
    /// Cabinet 2, GROUND FAULT, the maze chase.
    pub maze: MazeTuning,
    pub tunneler: TunnelerTuning,
    /// Cabinet 3, BREACH LINE, the twin-stick arena (#272). `arena.enabled`
    /// off (`?arena=0`) still plays UNDERFIELD until #272's step 5.
    pub arena: ArenaTuning,
    pub climber: ClimberTuning,
}

/// Values for the shared gameplay kit used by every Cabinet.
#[derive(Clone, Debug, Deserialize)]
#[serde(default)]
pub struct KitTuning {
    /// Seconds the Hero blinks and can't be hit after a Restart Point.
    pub invulnerable_seconds: f32,
    pub hit_flash_seconds: f32,
    pub explosion_particles: u32,
    /// Fastest particle speed, pixels per second.
    pub explosion_speed: f32,
    pub explosion_seconds: f32,
    /// Shake added when the Hero is hit (1.0 is the most).
    pub shake_on_hero_down: f32,
    /// Largest camera offset at full shake, pixels.
    pub shake_max_offset: f32,
    /// Shake lost per second.
    pub shake_decay: f32,
    /// An enemy worth at least this many points goes out with a big
    /// explosion: screen shake and a brief hit-stop.
    pub big_explosion_score: u64,
    /// Shake added by a big explosion (1.0 is the most).
    pub shake_on_big_explosion: f32,
    /// Seconds the Stage freezes on a big explosion.
    pub big_explosion_hit_stop: f32,
    /// How explosions, smoke, debris and hit sparks look.
    pub blast: BlastTuning,
    /// Seconds per step of the Power-up capsule's rim glint.
    pub capsule_frame_seconds: f32,
    /// How muzzle flashes and shot trails look.
    pub shot_fx: ShotFxTuning,
    /// How a big enemy with a [`Wreck`](crate::kit::Wreck) goes out.
    pub wreck: WreckTuning,
}

/// A big enemy's death (see `kit::Wreck`): a chain of blasts across its hull,
/// then a final large blast with a shake and a hit-stop, and its points
/// rising where it died. Looks only: the score and the kill land at once.
#[derive(Clone, Debug, Deserialize)]
#[serde(default)]
pub struct WreckTuning {
    /// Seconds between the blasts of the chain.
    pub blast_seconds: f32,
    /// Shake added by the final blast (1.0 is the most).
    pub final_shake: f32,
    /// Seconds the Stage freezes on the final blast.
    pub final_hit_stop: f32,
    /// Seconds the points show, rising.
    pub score_seconds: f32,
    /// Pixels the points rise in that time.
    pub score_rise: f32,
}

impl Default for WreckTuning {
    fn default() -> Self {
        Self {
            blast_seconds: 0.1,
            final_shake: 0.8,
            final_hit_stop: 0.1,
            score_seconds: 1.4,
            score_rise: 14.0,
        }
    }
}

/// The look of muzzle flashes and the trails behind Hero shots (see
/// `kit/effects.rs`). Looks only: no hitbox, speed or damage here.
#[derive(Clone, Debug, Deserialize)]
#[serde(default)]
pub struct ShotFxTuning {
    /// Seconds each muzzle-flash frame shows (three frames per volley).
    pub muzzle_frame_seconds: f32,
    /// Fading segments drawn behind each shot.
    pub trail_segments: u32,
    /// Length of each trail segment, pixels.
    pub trail_segment_length: f32,
    /// Opacity of the segment nearest the shot; each one further back fades.
    pub trail_alpha: f32,
}

impl Default for ShotFxTuning {
    fn default() -> Self {
        Self {
            muzzle_frame_seconds: 0.03,
            trail_segments: 3,
            trail_segment_length: 3.0,
            trail_alpha: 0.6,
        }
    }
}

/// The look of explosions and hit sparks (see `kit/effects.rs`). Arrays
/// indexed by blast size hold small, medium, large.
#[derive(Clone, Debug, Deserialize)]
#[serde(default)]
pub struct BlastTuning {
    /// An enemy worth at least this many points (and less than
    /// `big_explosion_score`) gets a medium explosion; cheaper ones a small one.
    pub medium_score: u64,
    /// Seconds each explosion frame shows.
    pub frame_seconds: f32,
    /// Smaller explosions going off around the main one, a beat apart.
    pub aftershocks: [u32; 3],
    pub aftershock_seconds: f32,
    /// Farthest an aftershock lands from the centre, pixels.
    pub aftershock_radius: f32,
    /// Bits of wreckage flung out.
    pub debris: [u32; 3],
    /// Fastest debris speed, pixels per second.
    pub debris_speed: f32,
    pub debris_seconds: f32,
    /// How quickly debris slows, per second.
    pub debris_drag: f32,
    /// Smoke puffs left behind.
    pub smoke: [u32; 3],
    /// Smoke drift speed, pixels per second.
    pub smoke_speed: f32,
    /// Seconds each smoke frame shows.
    pub smoke_frame_seconds: f32,
    /// Seconds each hit-spark frame shows.
    pub spark_frame_seconds: f32,
}

impl Default for BlastTuning {
    fn default() -> Self {
        Self {
            medium_score: 300,
            frame_seconds: 0.045,
            aftershocks: [0, 1, 3],
            aftershock_seconds: 0.08,
            aftershock_radius: 12.0,
            debris: [4, 8, 14],
            debris_speed: 110.0,
            debris_seconds: 0.6,
            debris_drag: 4.0,
            smoke: [1, 3, 6],
            smoke_speed: 10.0,
            smoke_frame_seconds: 0.14,
            spark_frame_seconds: 0.04,
        }
    }
}

/// Values for the placeholder Cabinet used until the real ones are built.
#[derive(Clone, Debug, Deserialize)]
#[serde(default)]
pub struct PlaceholderTuning {
    pub hero_speed: f32,
    pub shot_speed: f32,
    /// Seconds between Hero shots while A is held.
    pub fire_seconds: f32,
    pub drone_speed: f32,
    pub drone_health: u32,
    pub drone_score: u64,
    /// Seconds between shots from a gunner drone.
    pub gunner_fire_seconds: f32,
    pub enemy_shot_speed: f32,
}

impl Default for Tuning {
    fn default() -> Self {
        Self {
            starting_lives: 3,
            max_lives: 5,
            first_extra_life: 20_000,
            extra_life_every: 50_000,
            attract_panel_seconds: 8.0,
            attract_demo_seconds: 10.0,
            ending_life_bonus: 10_000,
            debug_keys: false,
            invincible_hero: false,
            start_cabinet: None,
            start_stage: 0,
            time_scale: 1.0,
            transition_time_scale: 1.0,
            kit: KitTuning::default(),
            presentation: PresentationTuning::default(),
            placeholder: PlaceholderTuning::default(),
            side_shooter: SideShooterTuning::default(),
            maze: MazeTuning::default(),
            tunneler: TunnelerTuning::default(),
            arena: ArenaTuning::default(),
            climber: ClimberTuning::default(),
        }
    }
}

impl Default for PlaceholderTuning {
    fn default() -> Self {
        Self {
            hero_speed: 90.0,
            shot_speed: 240.0,
            fire_seconds: 0.18,
            drone_speed: 50.0,
            drone_health: 2,
            drone_score: 100,
            gunner_fire_seconds: 1.6,
            enemy_shot_speed: 90.0,
        }
    }
}

impl Default for KitTuning {
    fn default() -> Self {
        Self {
            invulnerable_seconds: 2.0,
            hit_flash_seconds: 0.06,
            explosion_particles: 10,
            explosion_speed: 70.0,
            explosion_seconds: 0.5,
            shake_on_hero_down: 0.7,
            shake_max_offset: 4.0,
            shake_decay: 1.5,
            big_explosion_score: 800,
            shake_on_big_explosion: 0.5,
            big_explosion_hit_stop: 0.07,
            blast: BlastTuning::default(),
            capsule_frame_seconds: 0.06,
            shot_fx: ShotFxTuning::default(),
            wreck: WreckTuning::default(),
        }
    }
}

impl Tuning {
    pub fn parse(text: &str) -> Result<Self, ron::error::SpannedError> {
        ron::from_str(text)
    }

    /// Dev builds (`debug_assertions`) always have the developer keys, even
    /// when `tuning.ron` says off. Release builds leave the file's value alone.
    #[cfg_attr(target_arch = "wasm32", allow(dead_code))]
    pub fn enable_dev_debug(&mut self) {
        if cfg!(debug_assertions) {
            self.debug_keys = true;
        }
    }

    /// Applies debug overrides from a URL query such as
    /// `?debug&invincible&time_scale=8`, so the web smoke test can play a whole
    /// Stage unattended. `debug` turns on `debug_keys`; the aids need it.
    #[cfg_attr(not(any(target_arch = "wasm32", test)), allow(dead_code))]
    pub fn apply_query(&mut self, query: &str) {
        for pair in query.trim_start_matches('?').split('&') {
            let (key, value) = pair.split_once('=').unwrap_or((pair, ""));
            match key {
                "debug" => self.debug_keys = value != "0" && value != "false",
                "invincible" => self.invincible_hero = value != "0" && value != "false",
                "gallery" => {
                    let on = value != "0" && value != "false";
                    self.side_shooter.enemy_gallery = on;
                    self.climber.enemy_gallery = on;
                    self.tunneler.enemy_gallery = on;
                    self.maze.enemy_gallery = on;
                    self.arena.enemy_gallery = on;
                }
                "autopilot" => {
                    let on = value != "0" && value != "false";
                    self.side_shooter.debug_autopilot = on;
                    self.tunneler.debug_autopilot = on;
                    self.climber.debug_autopilot = on;
                    self.maze.debug_autopilot = on;
                    self.arena.debug_autopilot = on;
                }
                "arena" => self.arena.enabled = value != "0" && value != "false",
                "snap" => self.maze.debug_snaps = value != "0" && value != "false",
                "cabinet" => {
                    if let Ok(n @ 1..=CABINET_COUNT) = value.parse::<usize>() {
                        self.start_cabinet = Some(n - 1);
                    }
                }
                "stage" => {
                    if let Ok(n @ 1..=STAGES_PER_CABINET) = value.parse::<usize>() {
                        self.start_stage = n - 1;
                    }
                }
                "time_scale" => {
                    if let Ok(scale) = value.parse() {
                        self.time_scale = scale;
                    }
                }
                "transition_time_scale" => {
                    if let Ok(scale) = value.parse() {
                        self.transition_time_scale = scale;
                    }
                }
                _ => {}
            }
        }
    }
}

pub struct TuningPlugin;

impl Plugin for TuningPlugin {
    fn build(&self, app: &mut App) {
        #[allow(unused_mut)]
        let mut tuning = Tuning::parse(EMBEDDED).expect("embedded assets/tuning.ron must be valid");
        #[cfg(target_arch = "wasm32")]
        if let Some(query) = web_sys::window().and_then(|w| w.location().search().ok()) {
            tuning.apply_query(&query);
        }
        tuning.enable_dev_debug();
        app.insert_resource(tuning);

        #[cfg(not(target_arch = "wasm32"))]
        app.init_resource::<live::TuningWatch>()
            .add_systems(Update, live::reload_tuning);
    }
}

#[cfg(not(target_arch = "wasm32"))]
mod live {
    use std::path::PathBuf;
    use std::time::SystemTime;

    use super::Tuning;
    use bevy::prelude::*;

    /// Tracks the tuning file on disk so edits are picked up while running.
    #[derive(Resource)]
    pub struct TuningWatch {
        path: PathBuf,
        modified: Option<SystemTime>,
        timer: Timer,
    }

    impl Default for TuningWatch {
        fn default() -> Self {
            Self {
                path: asset_root().join("tuning.ron"),
                modified: None,
                timer: Timer::from_seconds(1.0, TimerMode::Repeating),
            }
        }
    }

    /// Mirrors how Bevy finds `assets/`: `BEVY_ASSET_ROOT`, then the crate
    /// directory under `cargo run`, then next to the executable.
    fn asset_root() -> PathBuf {
        let base = std::env::var_os("BEVY_ASSET_ROOT")
            .or_else(|| std::env::var_os("CARGO_MANIFEST_DIR"))
            .map(PathBuf::from)
            .or_else(|| {
                std::env::current_exe()
                    .ok()
                    .and_then(|exe| exe.parent().map(PathBuf::from))
            })
            .unwrap_or_default();
        base.join("assets")
    }

    pub fn reload_tuning(
        time: Res<Time<Real>>,
        mut watch: ResMut<TuningWatch>,
        mut tuning: ResMut<Tuning>,
    ) {
        let first_check = watch.modified.is_none();
        if !first_check && !watch.timer.tick(time.delta()).just_finished() {
            return;
        }
        let Ok(modified) = std::fs::metadata(&watch.path).and_then(|m| m.modified()) else {
            return;
        };
        if watch.modified == Some(modified) {
            return;
        }
        watch.modified = Some(modified);
        match std::fs::read_to_string(&watch.path)
            .map_err(|e| e.to_string())
            .and_then(|text| Tuning::parse(&text).map_err(|e| e.to_string()))
        {
            Ok(new) => {
                if !first_check {
                    info!("Reloaded {}", watch.path.display());
                }
                *tuning = new;
                tuning.enable_dev_debug();
            }
            Err(err) => warn!("Ignoring invalid {}: {err}", watch.path.display()),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn embedded_tuning_file_parses() {
        Tuning::parse(EMBEDDED).unwrap();
    }

    #[test]
    fn missing_fields_fall_back_to_defaults() {
        let t = Tuning::parse("(starting_lives: 9)").unwrap();
        assert_eq!(t.starting_lives, 9);
        assert_eq!(t.max_lives, Tuning::default().max_lives);
    }

    #[test]
    fn url_query_sets_debug_aids() {
        let mut t = Tuning::default();
        assert!(!t.debug_keys, "debug keys are off unless asked for");
        t.apply_query("?debug&invincible&time_scale=8&transition_time_scale=0.1&other=1");
        assert!(t.debug_keys);
        assert!(t.invincible_hero);
        assert_eq!(t.time_scale, 8.0);
        assert_eq!(t.transition_time_scale, 0.1);
        // `?maze` switched the maze chase on before it became Cabinet 2;
        // old links still carry it, and it does nothing now.
        t.apply_query("maze&autopilot&snap");
        assert!(t.maze.debug_autopilot);
        assert!(t.maze.debug_snaps);
        assert!(t.arena.enabled, "BREACH LINE is Cabinet 3");
        t.apply_query("arena=0&cabinet=3");
        assert!(!t.arena.enabled && t.arena.debug_autopilot);
        t.apply_query("arena");
        assert!(t.arena.enabled, "old `?arena` links still work");
        t.apply_query("invincible=0&time_scale=oops");
        assert!(!t.invincible_hero);
        assert_eq!(t.time_scale, 8.0);
    }

    #[test]
    fn url_query_picks_the_starting_cabinet_and_stage() {
        let mut t = Tuning::default();
        assert_eq!(t.start_cabinet, None);
        for n in 1..=4 {
            t.apply_query(&format!("?cabinet={n}"));
            assert_eq!(t.start_cabinet, Some(n - 1));
        }
        t.apply_query("cabinet=2&stage=2&invincible");
        assert_eq!((t.start_cabinet, t.start_stage), (Some(1), 1));
        // Invalid values are ignored.
        let mut t = Tuning::default();
        t.apply_query("cabinet=0&cabinet=5&cabinet=x&cabinet&stage=3&stage=0");
        assert_eq!((t.start_cabinet, t.start_stage), (None, 0));
    }
}
