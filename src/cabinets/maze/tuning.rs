//! Cabinet 2's numbers (GROUND FAULT, the maze chase), the `maze` section of
//! `assets/tuning.ron`. Every key is described in `docs/cabinets/2-maze.md`.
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

tuning_struct!(MazeTuning {
    /// Cabinet 2 plays the maze chase instead of HEADLONG. `?maze` on the
    /// web URL sets it too. #233 slice H makes it the only Cabinet 2.
    enabled: bool = false,
    /// Debug (needs `debug_keys`): the Hero plays by itself. `?autopilot` on
    /// the web URL sets it too.
    debug_autopilot: bool = false,
    /// Debug (needs `debug_keys`): play `assets/stages/maze-gallery.ron`
    /// instead of the Stage. `?gallery` on the web URL sets it too.
    enemy_gallery: bool = false,
    /// Tile size in pixels. The maze fills the screen, so the layout code
    /// assumes 12 ([`super::grid::TILE`]); a test holds them together.
    tile: f32 = 12.0,
    hero: HeroTuning = HeroTuning::default(),
    slam: SlamTuning = SlamTuning::default(),
    lockdown: LockdownTuning = LockdownTuning::default(),
    duct: DuctTuning = DuctTuning::default(),
    hunters: HunterRules = HunterRules::default(),
    hob: HobTuning = HobTuning::default(),
    warden: WardenTuning = WardenTuning::default(),
    latch: LatchTuning = LatchTuning::default(),
    skulk: SkulkTuning = SkulkTuning::default(),
    surge: SurgeTuning = SurgeTuning::default(),
    capsule: CapsuleTuning = CapsuleTuning::default(),
    power_ups: PowerUpTuning = PowerUpTuning::default(),
    clear: ClearTuning = ClearTuning::default(),
    stage: StageTuning = StageTuning::default(),
    score: ScoreTuning = ScoreTuning::default(),
});

tuning_struct!(HeroTuning {
    /// Run speed, pixels per second.
    speed: f32 = 60.0,
    /// A perpendicular press is held this long, for the next tile centre
    /// where that way is open.
    turn_buffer_seconds: f32 = 0.25,
    /// A turn pressed up to this many pixels past a tile centre snaps back
    /// and turns.
    corner_grace: f32 = 3.0,
    hitbox: (f32, f32) = (6.0, 6.0),
    hit_stop_seconds: f32 = 0.15,
    /// Seconds after the hit before the Hero stands at the maze's start.
    respawn_delay_seconds: f32 = 1.0,
});

tuning_struct!(SlamTuning {
    reach_tiles: u32 = 3,
    shut_seconds: f32 = 4.0,
    slams_per_maze: u32 = 3,
});

tuning_struct!(LockdownTuning {
    warn_seconds: f32 = 1.0,
});

tuning_struct!(DuctTuning {
    crawl_seconds: f32 = 0.6,
});

tuning_struct!(HunterRules {
    door_seconds: f32 = 0.5,
    hitbox: (f32, f32) = (6.0, 6.0),
    last_nodes: u32 = 20,
    last_nodes_factor: f32 = 1.1,
    /// No hunter walks faster than this, whatever the speed-ups.
    max_speed: f32 = 54.0,
});

tuning_struct!(HobTuning {
    speed: f32 = 50.0,
    scent_seconds: f32 = 8.0,
});

tuning_struct!(WardenTuning {
    speed: f32 = 45.0,
    charge_speed: f32 = 96.0,
    sight_tiles: u32 = 10,
    warn_seconds: f32 = 0.4,
    daze_seconds: f32 = 0.6,
    start_grace_seconds: f32 = 3.0,
});

tuning_struct!(LatchTuning {
    speed: f32 = 46.0,
    shut_seconds: f32 = 4.0,
});

tuning_struct!(SkulkTuning {
    speed: f32 = 50.0,
    surface_seconds: f32 = 7.0,
    min_tiles: u32 = 4,
    warn_seconds: f32 = 1.0,
    hunt_seconds: f32 = 6.0,
});

tuning_struct!(SurgeTuning {
    grounded_speed: f32 = 30.0,
    warn_seconds: f32 = 1.5,
    earth_freeze_seconds: f32 = 0.1,
    spark_speed: f32 = 150.0,
    reform_seconds: f32 = 2.0,
});

tuning_struct!(CapsuleTuning {
    seconds: f32 = 10.0,
    blink_seconds: f32 = 2.0,
});

tuning_struct!(PowerUpTuning {
    fleet_step: f32 = 4.0,
    fleet_max_steps: u32 = 2,
    long_surge_step: f32 = 1.5,
    long_surge_max_steps: u32 = 2,
    shield_blink_seconds: f32 = 1.0,
});

tuning_struct!(ClearTuning {
    /// The bulkheads flash Foam three times over this.
    flash_seconds: f32 = 1.2,
    /// The view wipes down to the next deck over this.
    wipe_seconds: f32 = 0.8,
});

tuning_struct!(StageTuning {
    /// The greedy tour's share of a real run (detours round hunters).
    reference_efficiency: f32 = 0.8,
    /// Seconds added for each maze: its clear and the first moments.
    per_maze_seconds: f32 = 4.0,
    min_seconds: f32 = 120.0,
    max_seconds: f32 = 150.0,
});

tuning_struct!(ScoreTuning {
    node: u64 = 10,
    breaker: u64 = 50,
    earth: u64 = 300,
    maze_clear: u64 = 2000,
    maxed_power_up: u64 = 1000,
    stage_clear: u64 = 3000,
    no_miss: u64 = 5000,
});
