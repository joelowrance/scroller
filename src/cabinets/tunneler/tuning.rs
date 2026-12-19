//! Cabinet 3's numbers, the `tunneler` section of `assets/tuning.ron`.
//! Every key is described in `docs/cabinets/retired/3-tunneler.md`.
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

tuning_struct!(TunnelerTuning {
    field: FieldTuning = FieldTuning::default(),
    hero: HeroTuning = HeroTuning::default(),
    jolt: JoltTuning = JoltTuning::default(),
    prop: PropTuning = PropTuning::default(),
    strut: StrutTuning = StrutTuning::default(),
    seam: SeamTuning = SeamTuning::default(),
    enemy: EnemyRules = EnemyRules::default(),
    enemies: EnemyTypes = EnemyTypes::default(),
    power_up: PowerUpTuning = PowerUpTuning::default(),
    score: ScoreTuning = ScoreTuning::default(),
    /// Debug (needs `debug_keys`): the Hero plays by itself.
    /// `?autopilot` on the web URL sets it too.
    debug_autopilot: bool = false,
    /// Debug (needs `debug_keys`): play the enemy gallery
    /// (`assets/stages/3-gallery.ron`) instead of the Stage. `?gallery` on
    /// the web URL sets it too.
    enemy_gallery: bool = false,
});

tuning_struct!(FieldTuning {
    /// Tile size in pixels.
    tile: f32 = 16.0,
    pan_seconds: f32 = 0.8,
    stir_seconds: f32 = 40.0,
    stir_speed_factor: f32 = 1.25,
});

tuning_struct!(HeroTuning {
    hitbox: (f32, f32) = (8.0, 8.0),
    walk_speed: f32 = 64.0,
    dig_speed: f32 = 32.0,
    clay_factor: f32 = 0.5,
    rubble_factor: f32 = 1.5,
    turn_buffer_seconds: f32 = 0.15,
    corner_snap: f32 = 5.0,
    respawn_delay_seconds: f32 = 1.0,
    respawn_invulnerable_seconds: f32 = 2.0,
    hit_stop_seconds: f32 = 0.15,
});

tuning_struct!(JoltTuning {
    reach: f32 = 24.0,
    active_seconds: f32 = 0.15,
    cooldown_seconds: f32 = 0.4,
    stun_seconds: f32 = 1.5,
});

tuning_struct!(PropTuning {
    set_seconds: f32 = 0.4,
    per_field: u32 = 2,
});

tuning_struct!(StrutTuning {
    /// Open tiles a span reaches on each side of its strut.
    reach_tiles: u32 = 2,
    rumble_seconds: f32 = 0.8,
    /// Screen shake, 0 to 1, when a strut is knocked loose and when its
    /// span falls in (looks only).
    knock_shake: f32 = 0.25,
    fall_shake: f32 = 0.6,
});

tuning_struct!(SeamTuning {
    speed: f32 = 24.0,
    surface_seconds: f32 = 0.4,
});

tuning_struct!(EnemyRules {
    den_wait_seconds: f32 = 1.0,
    hitbox: (f32, f32) = (10.0, 10.0),
});

tuning_struct!(EnemyTypes {
    creep: CreepTuning = CreepTuning::default(),
    seeper: SeeperTuning = SeeperTuning::default(),
    auger: AugerTuning = AugerTuning::default(),
    sleeper: SleeperTuning = SleeperTuning::default(),
});

tuning_struct!(CreepTuning {
    speed: f32 = 40.0,
    score: u64 = 300,
});

tuning_struct!(SeeperTuning {
    speed: f32 = 28.0,
    shy_tiles: u32 = 3,
    puddle_every_tiles: u32 = 3,
    puddle_seconds: f32 = 6.0,
    puddle_size: (f32, f32) = (12.0, 12.0),
    score: u64 = 400,
});

tuning_struct!(AugerTuning {
    dig_speed: f32 = 16.0,
    tunnel_speed: f32 = 40.0,
    score: u64 = 600,
});

tuning_struct!(SleeperTuning {
    wake_seconds: f32 = 0.8,
    score: u64 = 400,
});

tuning_struct!(PowerUpTuning {
    drill_step: f32 = 0.25,
    drill_max: u32 = 2,
    props_max: u32 = 2,
});

tuning_struct!(ScoreTuning {
    core: u64 = 250,
    field_clear: u64 = 1000,
    par_bonus: u64 = 50,
    maxed_power_up: u64 = 1000,
    stage_clear: u64 = 3000,
    no_miss: u64 = 5000,
});

impl HeroTuning {
    /// Seconds to cross one tile into `cost` (see `field::Ground`), at drill
    /// level `drill`.
    pub fn speed_into(&self, ground: super::field::Ground, drill: u32, drill_step: f32) -> f32 {
        use super::field::Ground;
        let dig = self.dig_speed * (1.0 + drill_step * drill as f32);
        match ground {
            Ground::Open => self.walk_speed,
            Ground::Soil => dig,
            Ground::Clay => dig * self.clay_factor,
            Ground::Rubble => dig * self.rubble_factor,
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::tuning::Tuning;

    /// The committed file matches the defaults here, so neither drifts.
    #[test]
    fn tuning_file_matches_the_defaults() {
        let file = Tuning::parse(include_str!("../../../assets/tuning.ron")).unwrap();
        let ours = format!("{:?}", file.tunneler);
        let defaults = format!("{:?}", super::TunnelerTuning::default());
        assert_eq!(ours, defaults);
    }

    /// The doc's proposed section parses to exactly these defaults too.
    #[test]
    fn the_design_doc_section_matches_the_defaults() {
        let doc = include_str!("../../../docs/cabinets/retired/3-tunneler.md");
        let start = doc.find("tunneler: (").expect("tuning block in the doc");
        let end = start + doc[start..].find("\n```").expect("end of the block");
        let block = doc[start + "tunneler: ".len()..end]
            .trim_end()
            .trim_end_matches(',');
        let parsed: super::TunnelerTuning = ron::from_str(block).unwrap();
        assert_eq!(
            format!("{parsed:?}"),
            format!("{:?}", super::TunnelerTuning::default())
        );
    }
}
