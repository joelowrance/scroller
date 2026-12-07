//! The top-down driver's numbers, the `driver` section of `assets/tuning.ron`.
//! Every key is described in `docs/cabinets/2-driver.md`.
//!
//! The whole section is declared here at once, so the slices that build
//! traffic, the Static and fuel only read it. Each struct defaults field by
//! field, so the file can list only some keys.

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

tuning_struct!(DriverTuning {
    /// Plays the driver as Cabinet 2 instead of the thrust flier, until the
    /// flier is removed (#206). `?driver` on the web URL sets it too.
    enabled: bool = false,
    /// Debug: the autopilot drives each Stage (needs `debug_keys`).
    debug_autopilot: bool = false,
    /// Debug: drive the gallery road (`assets/stages/road-gallery.ron`),
    /// one of each kind of the Static, instead of each Stage (needs
    /// `debug_keys`). `?gallery` on the web URL sets it.
    enemy_gallery: bool = false,
    camera: CameraTuning = CameraTuning::default(),
    kestrel: KestrelTuning = KestrelTuning::default(),
    contact: ContactTuning = ContactTuning::default(),
    boost: BoostTuning = BoostTuning::default(),
    fuel: FuelTuning = FuelTuning::default(),
    shave: ShaveTuning = ShaveTuning::default(),
    relay: RelayTuning = RelayTuning::default(),
    road: RoadTuning = RoadTuning::default(),
    traffic: TrafficTuning = TrafficTuning::default(),
    power_ups: PowerUpTuning = PowerUpTuning::default(),
    enemies: EnemyTuning = EnemyTuning::default(),
    score: ScoreTuning = ScoreTuning::default(),
});

tuning_struct!(
    /// Where the Kestrel sits on screen: lower the faster it goes.
    CameraTuning {
        y_cruise: f32 = -60.0,
        y_top: f32 = -84.0,
        y_boost: f32 = -92.0,
        ease_seconds: f32 = 0.4,
    }
);

tuning_struct!(KestrelTuning {
    cruise_speed: f32 = 140.0,
    top_speed: f32 = 220.0,
    crawl_speed: f32 = 70.0,
    accel: f32 = 110.0,
    coast: f32 = 60.0,
    brake: f32 = 240.0,
    steer_speed: f32 = 130.0,
    steer_accel: f32 = 1000.0,
    steer_settle: f32 = 1400.0,
    hitbox: (f32, f32) = (8.0, 16.0),
    hit_stop_seconds: f32 = 0.15,
});

tuning_struct!(ContactTuning {
    shove: f32 = 90.0,
    bump_slowdown: f32 = 20.0,
    crash_closing_speed: f32 = 60.0,
    scrape_drag: f32 = 120.0,
    cone_slowdown: f32 = 30.0,
    sand_speed: f32 = 90.0,
    sand_drag: f32 = 200.0,
});

tuning_struct!(BoostTuning {
    start_cells: u32 = 1,
    max_cells: u32 = 3,
    shave_charge: f32 = 0.25,
    speed: f32 = 300.0,
    seconds: f32 = 1.0,
});

tuning_struct!(FuelTuning {
    tank: f32 = 60.0,
    burn: f32 = 1.0,
    can: f32 = 35.0,
    empty_speed: f32 = 90.0,
    low: f32 = 0.2,
});

tuning_struct!(ShaveTuning {
    min_speed: f32 = 160.0,
    max_gap: f32 = 6.0,
    chain_seconds: f32 = 2.0,
    max_chain: u32 = 4,
});

tuning_struct!(RelayTuning {
    min_fuel: f32 = 30.0,
    respawn_offset: f32 = 200.0,
    clear_ahead: f32 = 400.0,
});

tuning_struct!(RoadTuning {
    lane_width: f32 = 24.0,
    max_slope: f32 = 0.25,
    min_taper: f32 = 160.0,
    reference_speed: f32 = 185.0,
    sign_lead: f32 = 400.0,
    roadworks_lead: f32 = 300.0,
});

tuning_struct!(TrafficTuning {
    runabout: RunaboutTuning = RunaboutTuning::default(),
    hauler: HaulerTuning = HaulerTuning::default(),
    swerver: SwerverTuning = SwerverTuning::default(),
    wake_margin: f32 = 120.0,
});

tuning_struct!(RunaboutTuning {
    speed: (f32, f32) = (100.0, 120.0),
});

tuning_struct!(HaulerTuning { speed: f32 = 80.0 });

tuning_struct!(SwerverTuning {
    speed: f32 = 110.0,
    signal_seconds: f32 = 0.6,
    change_seconds: f32 = 0.5,
    interval_seconds: (f32, f32) = (2.0, 3.0),
});

tuning_struct!(PowerUpTuning {
    grip_step: f32 = 20.0,
    grip_max_steps: u32 = 2,
    cell_max_steps: u32 = 2,
    shield_spin_seconds: f32 = 0.5,
    shield_slowdown: f32 = 60.0,
    shield_blink_seconds: f32 = 1.0,
});

tuning_struct!(EnemyTuning {
    hound: HoundTuning = HoundTuning::default(),
    sower: SowerTuning = SowerTuning::default(),
    spark: SparkTuning = SparkTuning::default(),
    arc: ArcTuning = ArcTuning::default(),
    root: RootTuning = RootTuning::default(),
    snarl: SnarlTuning = SnarlTuning::default(),
});

tuning_struct!(HoundTuning {
    score: u64 = 500,
    warn_seconds: f32 = 1.0,
    arrive_speed: f32 = 260.0,
    crackle_seconds: f32 = 0.5,
    lunge_speed: f32 = 160.0,
    interval_seconds: f32 = 1.8,
    give_up_seconds: f32 = 10.0,
});

tuning_struct!(SowerTuning {
    score: u64 = 600,
    speed: f32 = 100.0,
    drop_seconds: f32 = 0.7,
    lane_change_seconds: f32 = 2.0,
});

tuning_struct!(SparkTuning {
    score: u64 = 50,
    life_seconds: f32 = 5.0,
});

tuning_struct!(ArcTuning {
    period_seconds: f32 = 3.0,
    warn_seconds: f32 = 0.6,
    live_seconds: f32 = 1.0,
});

tuning_struct!(RootTuning {
    score: u64 = 300,
    trigger_range: f32 = 190.0,
    warn_seconds: f32 = 0.8,
});

tuning_struct!(SnarlTuning { score: u64 = 800 });

tuning_struct!(ScoreTuning {
    per_100px: u64 = 10,
    shave: u64 = 50,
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
        let ours = format!("{:?}", file.driver);
        let defaults = format!("{:?}", super::DriverTuning::default());
        assert_eq!(ours, defaults);
    }

    /// The doc's proposed section parses to exactly these defaults too.
    #[test]
    fn the_design_doc_section_matches_the_defaults() {
        let doc = include_str!("../../../docs/cabinets/2-driver.md");
        let start = doc.find("driver: (").expect("tuning block in the doc");
        let end = start + doc[start..].find("\n```").expect("end of the block");
        let block = &doc[start + "driver: ".len()..end].trim_end();
        let parsed: super::DriverTuning = ron::from_str(block).unwrap();
        assert_eq!(
            format!("{parsed:?}"),
            format!("{:?}", super::DriverTuning::default())
        );
    }
}
