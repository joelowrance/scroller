//! Cabinet 2's numbers, the `thrust_flier` section of `assets/tuning.ron`.
//! Every key is described in `docs/cabinets/2-thrust-flier.md`.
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

tuning_struct!(ThrustFlierTuning {
    /// Debug: the autopilot flies each Stage's route (needs `debug_keys`).
    /// `?autopilot` on the web URL sets it too.
    debug_autopilot: bool = false,
    /// Debug: fly the enemy gallery (`assets/stages/2-static.ron`) instead
    /// of the Stage (needs `debug_keys`). `?gallery` on the web URL sets it.
    enemy_gallery: bool = false,
    camera: CameraTuning = CameraTuning::default(),
    wren: WrenTuning = WrenTuning::default(),
    fuel: FuelTuning = FuelTuning::default(),
    landing: LandingTuning = LandingTuning::default(),
    shot: ShotTuning = ShotTuning::default(),
    miner: MinerTuning = MinerTuning::default(),
    air: AirTuning = AirTuning::default(),
    power_ups: PowerUpTuning = PowerUpTuning::default(),
    enemies: EnemyTypes = EnemyTypes::default(),
    score: ScoreTuning = ScoreTuning::default(),
});

tuning_struct!(CameraTuning {
    dead_zone: f32 = 40.0,
    lead_seconds: f32 = 0.4,
    max_lead: f32 = 56.0,
});

tuning_struct!(WrenTuning {
    gravity: f32 = 45.0,
    thrust: f32 = 120.0,
    empty_thrust: f32 = 0.25,
    drag: f32 = 0.15,
    max_speed: f32 = 140.0,
    turn_repeat_seconds: f32 = 0.08,
    turn_first_repeat_seconds: f32 = 0.18,
    hitbox_radius: f32 = 5.0,
    bolt_hitbox_radius: f32 = 3.0,
    /// How far below the Wren's centre its underside is (half the sprite).
    underside: f32 = 8.0,
    respawn_invulnerable_seconds: f32 = 2.0,
    hit_stop_seconds: f32 = 0.15,
    /// With the invincible debug aid on, rock bounces the Wren back at this
    /// speed instead of costing a life.
    debug_bounce_speed: f32 = 40.0,
});

tuning_struct!(FuelTuning {
    tank: f32 = 100.0,
    burn: f32 = 7.0,
    shot_cost: f32 = 4.0,
    refill: f32 = 60.0,
    /// The gauge flashes below this fraction of the tank.
    low: f32 = 0.2,
});

tuning_struct!(LandingTuning {
    max_heading_steps: u8 = 1,
    max_fall_speed: f32 = 45.0,
    max_side_speed: f32 = 30.0,
    soft_speed: f32 = 15.0,
});

tuning_struct!(ShotTuning {
    speed: f32 = 200.0,
    life_seconds: f32 = 0.6,
    cooldown_seconds: f32 = 0.35,
    damage: u32 = 1,
});

tuning_struct!(MinerTuning {
    board_seconds: f32 = 0.6,
});

tuning_struct!(AirTuning {
    updraft: f32 = 70.0,
    downdraft: f32 = 55.0,
    crosswind: f32 = 45.0,
    /// The air stops pushing once the Wren moves this fast its way.
    max_wind_speed: f32 = 60.0,
    gust_on_seconds: f32 = 3.0,
    gust_off_seconds: f32 = 2.0,
    gust_warn_seconds: f32 = 0.6,
});

tuning_struct!(PowerUpTuning {
    tank_step: f32 = 25.0,
    tank_max_steps: u32 = 2,
    thrust_step: f32 = 15.0,
    thrust_max_steps: u32 = 2,
    shield_bounce_speed: f32 = 60.0,
    shield_blink_seconds: f32 = 1.0,
});

tuning_struct!(EnemyTypes {
    bloom: BloomTuning = BloomTuning::default(),
    drifter: DrifterTuning = DrifterTuning::default(),
    spitter: SpitterTuning = SpitterTuning::default(),
    veil: VeilTuning = VeilTuning::default(),
    crusher: CrusherTuning = CrusherTuning::default(),
    shale: ShaleTuning = ShaleTuning::default(),
});

tuning_struct!(BloomTuning {
    hp: u32 = 2,
    score: u64 = 100,
    pulse_grow: f32 = 6.0,
    pulse_seconds: f32 = 2.5,
    pulse_warn_seconds: f32 = 0.5,
});

tuning_struct!(DrifterTuning {
    hp: u32 = 1,
    score: u64 = 150,
    speed: f32 = 18.0,
    wake_range: f32 = 120.0,
});

tuning_struct!(SpitterTuning {
    hp: u32 = 3,
    score: u64 = 400,
    glow_seconds: f32 = 0.8,
    interval_seconds: f32 = 2.5,
    /// Bolt speed in Stage 1 and Stage 2.
    bolt_speed: (f32, f32) = (60.0, 70.0),
});

tuning_struct!(VeilTuning {
    core_hp: u32 = 3,
    score: u64 = 500,
});

tuning_struct!(CrusherTuning {
    period_seconds: f32 = 4.0,
    warn_seconds: f32 = 0.6,
    slam_seconds: f32 = 0.2,
    retract_seconds: f32 = 0.6,
});

tuning_struct!(ShaleTuning {
    warn_seconds: f32 = 0.6,
    trigger_width: f32 = 24.0,
});

tuning_struct!(ScoreTuning {
    miner: u64 = 2000,
    all_miners: u64 = 5000,
    soft_landing: u64 = 200,
    fuel_per_unit: u64 = 20,
    maxed_power_up: u64 = 1000,
    stage_clear: u64 = 3000,
    no_miss: u64 = 5000,
});

#[cfg(test)]
mod tests {
    use crate::tuning::Tuning;

    /// The committed file matches the defaults here, so neither drifts.
    #[test]
    fn tuning_file_matches_the_defaults() {
        let file = Tuning::parse(include_str!("../../../assets/tuning.ron")).unwrap();
        let ours = format!("{:?}", file.thrust_flier);
        let defaults = format!("{:?}", super::ThrustFlierTuning::default());
        assert_eq!(ours, defaults);
    }

    /// The doc's proposed section parses to exactly these defaults too.
    #[test]
    fn the_design_doc_section_matches_the_defaults() {
        let doc = include_str!("../../../docs/cabinets/2-thrust-flier.md");
        let start = doc
            .find("thrust_flier: (")
            .expect("tuning block in the doc");
        let end = start + doc[start..].find("\n```").expect("end of the block");
        let block = &doc[start + "thrust_flier: ".len()..end].trim_end();
        let parsed: super::ThrustFlierTuning = ron::from_str(block).unwrap();
        assert_eq!(
            format!("{parsed:?}"),
            format!("{:?}", super::ThrustFlierTuning::default())
        );
    }
}
