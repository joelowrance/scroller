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
    /// Debug (needs `debug_keys`): the Hero plays by itself. `?autopilot` on
    /// the web URL sets it too.
    debug_autopilot: bool = false,
    /// Debug (needs `debug_keys`): play `assets/stages/maze-gallery.ron`
    /// instead of the Stage. `?gallery` on the web URL sets it too.
    enemy_gallery: bool = false,
    /// Debug (needs `debug_keys`): hold the game still at each Pressure
    /// step and the first killing bolt for the browser test's screenshots
    /// (`maze/snaps.rs`). `?snap` on the web URL sets it.
    debug_snaps: bool = false,
    /// Tile size in pixels. The maze fills the screen, so the layout code
    /// assumes 12 ([`super::grid::TILE`]); a test holds them together.
    tile: f32 = 12.0,
    hero: HeroTuning = HeroTuning::default(),
    arc: ArcTuning = ArcTuning::default(),
    hunters: HunterRules = HunterRules::default(),
    hob: HobTuning = HobTuning::default(),
    skulk: SkulkTuning = SkulkTuning::default(),
    warden: WardenTuning = WardenTuning::default(),
    juice: JuiceTuning = JuiceTuning::default(),
    chain: ChainTuning = ChainTuning::default(),
    mite: MiteTuning = MiteTuning::default(),
    pressure: PressureTuning = PressureTuning::default(),
    closing: ClosingTuning = ClosingTuning::default(),
    blackout: BlackoutTuning = BlackoutTuning::default(),
    capsule: CapsuleTuning = CapsuleTuning::default(),
    power_ups: PowerUpTuning = PowerUpTuning::default(),
    clear: ClearTuning = ClearTuning::default(),
    stage: StageTuning = StageTuning::default(),
    score: ScoreTuning = ScoreTuning::default(),
});

tuning_struct!(HeroTuning {
    /// Run speed, pixels per second.
    speed: f32 = 96.0,
    /// A perpendicular press is held this long, for the next tile centre
    /// where that way is open.
    turn_buffer_seconds: f32 = 0.25,
    /// A turn pressed up to this many pixels past a tile centre snaps back
    /// and turns.
    corner_grace: f32 = 4.0,
    hitbox: (f32, f32) = (6.0, 6.0),
    hit_stop_seconds: f32 = 0.15,
    /// Seconds after the hit before the Hero stands at the maze's start.
    respawn_delay_seconds: f32 = 0.6,
});

tuning_struct!(ArcTuning {
    /// How far the bolt reaches from the Hero's tile, in tiles.
    range_tiles: u32 = 8,
    /// Seconds before it can fire again.
    recharge_seconds: f32 = 1.2,
    /// Seconds the bolt shows.
    bolt_seconds: f32 = 0.12,
    /// Seconds the bolt lights its corridor in a Blackout.
    blackout_light_seconds: f32 = 0.3,
});

tuning_struct!(BlackoutTuning {
    /// Everything further than this from the Hero, in tiles, is dark.
    radius_tiles: f32 = 5.0,
    /// The soft edge inside that radius, in tiles.
    edge_tiles: f32 = 1.0,
    /// How bright a Node shows in the dark (0 to 1).
    node_alpha: f32 = 0.45,
});

tuning_struct!(JuiceTuning {
    /// Seconds the game freezes on a kill, on two or more kills by one bolt,
    /// and on a Warden counter.
    kill_freeze: f32 = 0.04,
    multi_kill_freeze: f32 = 0.08,
    counter_freeze: f32 = 0.1,
    /// The kit's shake for each (0 to 1; squared times its 4 px, so 0.5 is
    /// about 1 px, 0.7 about 2 and 0.85 about 3).
    kill_shake: f32 = 0.5,
    multi_kill_shake: f32 = 0.7,
    counter_shake: f32 = 0.85,
    /// Volt sparks thrown out by a kill, and by a Warden counter.
    kill_sparks: u32 = 8,
    counter_sparks: u32 = 14,
    /// Seconds a kill's score pop-up floats up for.
    pop_up_seconds: f32 = 0.6,
    /// Added to the kit's own shake on a lost life, for the full 4 px.
    life_lost_shake: f32 = 0.3,
});

tuning_struct!(HunterRules {
    /// Seconds a hunter stands in the Coil's doorway before stepping out.
    door_seconds: f32 = 0.3,
    hitbox: (f32, f32) = (6.0, 6.0),
    /// No walking hunter is faster than this (the Hero's base speed).
    max_speed: f32 = 96.0,
    /// A killed hunter's spark runs home this fast, pixels per second.
    spark_speed: f32 = 240.0,
    /// Seconds a killed hunter takes to form again in the Coil.
    reform_seconds: f32 = 2.0,
});

tuning_struct!(HobTuning { speed: f32 = 72.0 });

tuning_struct!(SkulkTuning {
    speed: f32 = 72.0,
    /// It heads for the tile this far ahead of the Hero along its heading.
    lead_tiles: u32 = 4,
    /// Within this many tiles of the Hero it chases the Hero itself.
    close_tiles: u32 = 3,
});

tuning_struct!(WardenTuning {
    speed: f32 = 60.0,
    charge_speed: f32 = 180.0,
    sight_tiles: u32 = 10,
    warn_seconds: f32 = 0.4,
    daze_seconds: f32 = 0.6,
    start_grace_seconds: f32 = 2.0,
});

tuning_struct!(ChainTuning {
    /// Seconds a Node or a kill keeps the Chain alive.
    window_seconds: f32 = 1.2,
    /// Nodes taken in an unbroken Chain for each step up.
    nodes_per_step: u32 = 12,
    /// Steps up for each kill.
    kill_steps: u32 = 1,
    /// The highest multiplier.
    max: u32 = 8,
});

tuning_struct!(MiteTuning {
    /// At step 0; the Pressure factor raises it past the Hero's speed,
    /// uncapped.
    speed: f32 = 84.0,
    hitbox: (f32, f32) = (4.0, 4.0),
    /// The share of tile centres where a Mite takes the second-best way.
    wobble: f32 = 0.3,
});

tuning_struct!(PressureTuning {
    /// The share of the maze's Nodes out at which ALARM, LOCKDOWN and
    /// MELTDOWN start.
    thresholds: [f32; 3] = [0.25, 0.5, 0.75],
    /// The hunters' speed factor at steps 0 to 3.
    speed_factors: [f32; 4] = [1.0, 1.1, 1.2, 1.33],
    /// Seconds the step's word fills the maze.
    banner_seconds: f32 = 1.0,
    /// The Stage song plays this much faster per step (#257 slice F2).
    tempo_step: f32 = 0.06,
    /// Seconds of the Ember flash over the bulkheads.
    flash_seconds: f32 = 0.4,
    /// The step's shake (the kit's trauma: 0.87 is about 3 px).
    shake: f32 = 0.87,
});

tuning_struct!(ClosingTuning {
    /// Seconds a step's closing tiles blink before they close.
    warn_seconds: f32 = 1.0,
    /// The shake as a seal slams or the floor falls (0.5 is about 1 px).
    shake: f32 = 0.5,
});

tuning_struct!(CapsuleTuning {
    seconds: f32 = 8.0,
    blink_seconds: f32 = 2.0,
});

tuning_struct!(PowerUpTuning {
    /// Fast charge (F): the Arc's recharge, seconds shorter per step.
    fast_charge_step: f32 = 0.25,
    fast_charge_max_steps: u32 = 2,
    /// Long arc (L): the Arc's range, tiles longer per step.
    long_arc_step: u32 = 2,
    long_arc_max_steps: u32 = 2,
    shield_blink_seconds: f32 = 1.0,
});

tuning_struct!(ClearTuning {
    /// The bulkheads flash Foam three times over this.
    flash_seconds: f32 = 1.0,
    /// The view wipes down to the next deck over this.
    wipe_seconds: f32 = 0.6,
});

tuning_struct!(StageTuning {
    /// The greedy tour's share of a real run (dodging and fighting), for
    /// Stage 1 and Stage 2.
    reference_efficiency: (f32, f32) = (0.6, 0.55),
    /// Seconds added for each maze: its clear and the first moments.
    per_maze_seconds: f32 = 3.0,
    min_seconds: f32 = 120.0,
    max_seconds: f32 = 150.0,
    /// Each maze at pace, its share of `per_maze_seconds` included.
    maze_min_seconds: f32 = 30.0,
    maze_max_seconds: f32 = 45.0,
    /// No hunter reaches the start sooner than this after the first move.
    safe_start_seconds: f32 = 2.0,
});

tuning_struct!(ScoreTuning {
    node: u64 = 10,
    /// Hob, Skulk or Warden killed by the Arc, or by falling with the floor.
    kill: u64 = 30,
    /// Warden killed while flaring or charging: triple.
    counter: u64 = 90,
    /// A Mite killed.
    mite: u64 = 20,
    maze_clear: u64 = 1000,
    maxed_power_up: u64 = 1000,
    stage_clear: u64 = 3000,
    no_miss: u64 = 5000,
});
