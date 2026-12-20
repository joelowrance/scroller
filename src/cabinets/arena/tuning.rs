//! Cabinet 3's numbers (BREACH LINE, the twin-stick arena), the `arena`
//! section of `assets/tuning.ron`. Every key is described in
//! `docs/cabinets/3-arena.md`.
//!
//! The whole section from the doc is declared here in slice A, the keys of
//! later slices included, so the slices that run in parallel after it (C1,
//! C2, D) read their keys rather than each adding to this file.
//!
//! Each struct defaults field by field, so the file can list only some keys.

use serde::Deserialize;

/// Declares a tuning struct whose `Default` is the listed values.
macro_rules! tuning_struct {
    ($(#[$meta:meta])* $name:ident { $($(#[$fmeta:meta])* $field:ident: $ty:ty = $value:expr),* $(,)? }) => {
        $(#[$meta])*
        #[derive(Clone, Debug, Deserialize)]
        #[serde(default)]
        pub struct $name {
            $($(#[$fmeta])* pub $field: $ty,)*
        }

        impl Default for $name {
            fn default() -> Self {
                Self { $($field: $value,)* }
            }
        }
    };
}

tuning_struct!(ArenaTuning {
    /// Debug (needs `debug_keys`): the Hero plays by itself. `?autopilot` on
    /// the web URL sets it too.
    debug_autopilot: bool = false,
    /// Debug (needs `debug_keys`): play the gallery arena instead of the
    /// Stage (slice E). `?gallery` on the web URL sets it too.
    enemy_gallery: bool = false,
    /// Debug (needs `debug_keys`): hold the frame on the first surge, the
    /// Blowout and a Reeler's drag for the browser test (`arena/snaps.rs`).
    /// `?snap` on the web URL sets it.
    debug_snaps: bool = false,
    /// Tile size in pixels. The arena fills the screen, so the layout code
    /// assumes 12 ([`super::grid::TILE`]); a test holds them together.
    tile: f32 = 12.0,
    /// At most this many enemies alive at once; a Breach holds its
    /// enemies while the arena is full.
    max_alive: u32 = 14,
    hero: HeroTuning = HeroTuning::default(),
    aim: AimTuning = AimTuning::default(),
    dart: DartTuning = DartTuning::default(),
    blowout: BlowoutTuning = BlowoutTuning::default(),
    surge: SurgeTuning = SurgeTuning::default(),
    breach: BreachTuning = BreachTuning::default(),
    respawn: RespawnTuning = RespawnTuning::default(),
    enemy: EnemyTuning = EnemyTuning::default(),
    stray: StrayTuning = StrayTuning::default(),
    lurcher: LurcherTuning = LurcherTuning::default(),
    skitter: SkitterTuning = SkitterTuning::default(),
    reeler: ReelerTuning = ReelerTuning::default(),
    spitter: SpitterTuning = SpitterTuning::default(),
    plodder: PlodderTuning = PlodderTuning::default(),
    tether: TetherTuning = TetherTuning::default(),
    capsule: CapsuleTuning = CapsuleTuning::default(),
    power_ups: PowerUpTuning = PowerUpTuning::default(),
    clear: ClearTuning = ClearTuning::default(),
    stage: StageTuning = StageTuning::default(),
    proxy: ProxyTuning = ProxyTuning::default(),
    juice: JuiceTuning = JuiceTuning::default(),
    score: ScoreTuning = ScoreTuning::default(),
});

tuning_struct!(HeroTuning {
    /// Pixels per second, the same every way (diagonals normalized). Every
    /// enemy and enemy shot is slower (a test holds it).
    speed: f32 = 72.0,
    /// What hurts it: smaller than the sprite.
    hitbox: (f32, f32) = (5.0, 5.0),
    /// What walls and cover stop: a little smaller than the 12 px sprite,
    /// so it fits a one-tile gap with room to spare.
    body: (f32, f32) = (8.0, 8.0),
    hit_stop_seconds: f32 = 0.15,
    /// Seconds after the hit before the Hero stands on the cage pad.
    respawn_delay_seconds: f32 = 0.8,
    /// Seconds the Hero blinks and can't be touched, from its first move in
    /// an arena and its first move after a respawn.
    grace_seconds: f32 = 2.0,
});

tuning_struct!(AimTuning {
    /// A dart fired within this angle of an enemy goes at it (Move and A).
    assist_degrees: f32 = 15.0,
    /// The same with the right stick.
    stick_assist_degrees: f32 = 6.0,
    /// Only enemies this close, in pixels, pull a dart.
    assist_range: f32 = 160.0,
    /// The right stick fires past this far out (slice B reads it).
    stick_threshold: f32 = 0.5,
});

tuning_struct!(DartTuning {
    /// Darts a second while A is held.
    rate: f32 = 7.0,
    speed: f32 = 260.0,
    damage: u32 = 1,
    hitbox: (f32, f32) = (4.0, 4.0),
});

tuning_struct!(BlowoutTuning {
    radius: f32 = 56.0,
    grow_seconds: f32 = 0.2,
    damage: u32 = 3,
    recharge_seconds: f32 = 15.0,
    /// Each Stray saved adds this much of a meter.
    stray_charge: f32 = 0.5,
});

tuning_struct!(SurgeTuning {
    /// The next surge starts when the current one is down to this many
    /// enemies (alive or still to come out)...
    next_at_left: u32 = 2,
    /// ...or this long after it started, whichever is first.
    max_gap_seconds: f32 = 8.0,
});

tuning_struct!(BreachTuning {
    /// Seconds a Breach glows before it lets anything out.
    warn_seconds: f32 = 1.0,
    /// Seconds between enemies out of one Breach.
    release_gap_seconds: f32 = 0.3,
    /// A Breach this close to the Hero, in pixels, holds its enemies.
    min_hero_distance: f32 = 72.0,
    /// Seconds an enemy takes to climb out, untouchable and harmless.
    emerge_seconds: f32 = 0.2,
    /// A Breach held this long by the Hero standing near it sends its
    /// enemies to the surge's furthest Breach instead.
    hold_seconds: f32 = 1.0,
});

tuning_struct!(RespawnTuning {
    /// Enemies this close to the cage pad go back to their Breach while the
    /// Hero respawns.
    clear_radius: f32 = 80.0,
});

tuning_struct!(EnemyTuning {
    /// Enemies closer than this, in pixels, push each other apart.
    spacing: f32 = 10.0,
});

tuning_struct!(StrayTuning {
    speed: f32 = 12.0,
    wander_tiles: u32 = 2,
    run_speed: f32 = 60.0,
});

tuning_struct!(LurcherTuning {
    speed: f32 = 30.0,
    hp: u32 = 1,
    score: u64 = 100,
});

tuning_struct!(SkitterTuning {
    speed: f32 = 52.0,
    hp: u32 = 1,
    score: u64 = 150,
    dash_seconds: f32 = 0.5,
    pause_seconds: f32 = 0.25,
    wobble_degrees: f32 = 35.0,
});

tuning_struct!(ReelerTuning {
    speed: f32 = 40.0,
    drag_speed: f32 = 20.0,
    hp: u32 = 2,
    score: u64 = 300,
});

tuning_struct!(SpitterTuning {
    speed: f32 = 26.0,
    hp: u32 = 2,
    score: u64 = 250,
    range: (f32, f32) = (100.0, 140.0),
    warn_seconds: f32 = 0.6,
    shot_speed: f32 = 60.0,
    reload_seconds: f32 = 2.0,
    max_shots: u32 = 2,
});

tuning_struct!(PlodderTuning {
    speed: f32 = 22.0,
    hp: u32 = 6,
    score: u64 = 300,
    split_daze_seconds: f32 = 0.5,
});

tuning_struct!(TetherTuning {
    hp: u32 = 3,
    score: u64 = 200,
    cycle_seconds: f32 = 3.0,
    warn_seconds: f32 = 0.8,
    live_seconds: f32 = 1.2,
    /// How thick a live wire is to touch, pixels.
    wire_width: f32 = 2.0,
});

tuning_struct!(CapsuleTuning {
    seconds: f32 = 8.0,
    blink_seconds: f32 = 2.0,
});

tuning_struct!(PowerUpTuning {
    spread_degrees: f32 = 10.0,
    spread_max: u32 = 2,
    rapid_step: f32 = 2.0,
    rapid_max: u32 = 2,
    ward_blink_seconds: f32 = 1.0,
});

tuning_struct!(ClearTuning {
    /// Seconds "CLEAR" shows; the cage takes the Hero after it.
    banner_seconds: f32 = 1.0,
    /// Seconds the cage ride's wipe to the next arena takes.
    ride_seconds: f32 = 1.2,
});

tuning_struct!(StageTuning {
    /// Every enemy's speed is its base speed times its Stage's factor.
    speed_factors: Vec<f32> = vec![1.0, 1.1],
    /// A Stage's pace time lands between these (slice E checks it).
    min_seconds: f32 = 120.0,
    max_seconds: f32 = 150.0,
    autopilot_par_factor: f32 = 1.5,
    /// Seconds to walk to the cage after a clear, in the pace time.
    walk_seconds: f32 = 1.0,
});

tuning_struct!(ProxyTuning {
    reaction_seconds: f32 = 0.25,
    aim_error_degrees: f32 = 15.0,
    max_lives_lost: u32 = 2,
});

tuning_struct!(JuiceTuning {
    big_kill_freeze: f32 = 0.04,
    /// The freeze on the last kill of a wave.
    clear_freeze: f32 = 0.08,
    blowout_freeze: f32 = 0.05,
    /// The kit's shake (0 to 1; squared times its 4 px, so 0.5 is about
    /// 1 px, 0.7 about 2 and 0.85 about 3).
    big_kill_shake: f32 = 0.5,
    blowout_shake: f32 = 0.7,
    /// Added to the kit's own shake on a lost life, for the full 4 px.
    life_lost_shake: f32 = 0.3,
    /// The shake as a surge is announced.
    surge_shake: f32 = 0.5,
    /// The shake on the last kill of a wave.
    clear_shake: f32 = 0.7,
    /// Seconds the walls flash Ice as a surge is announced.
    surge_flash_seconds: f32 = 0.3,
    /// Seconds the LAST SURGE banner shows.
    last_surge_seconds: f32 = 1.0,
    /// Seconds a score pop-up floats up for.
    pop_up_seconds: f32 = 0.6,
    /// Seconds "ALL SAFE" floats up for.
    all_safe_seconds: f32 = 1.0,
    /// Seconds the Blowout's meter flashes Foam once it's full.
    meter_flash_seconds: f32 = 0.4,
    /// Seconds the Hero flashes Foam as it sets the Blowout off.
    blowout_flash_seconds: f32 = 0.15,
    /// Seconds an enemy shows white after a dart hits it.
    hit_flash_seconds: f32 = 0.06,
});

tuning_struct!(ScoreTuning {
    stray: u64 = 500,
    snatch_save: u64 = 200,
    all_safe: u64 = 1000,
    wave_clear: u64 = 1000,
    /// Paid for each whole second a wave is cleared under its par.
    par_bonus: u64 = 50,
    stage_clear: u64 = 3000,
    no_miss: u64 = 5000,
    maxed_power_up: u64 = 1000,
});

impl StageTuning {
    /// Stage `stage`'s speed factor (the last one listed past the end).
    pub fn speed_factor(&self, stage: usize) -> f32 {
        self.speed_factors
            .get(stage)
            .or(self.speed_factors.last())
            .copied()
            .unwrap_or(1.0)
    }
}
