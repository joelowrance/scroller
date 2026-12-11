//! Cabinet 1's numbers, the `side_shooter` section of `assets/tuning.ron`.
//! Every key is described in `docs/cabinets/1-side-shooter.md`.
//!
//! Each struct defaults field by field, so the file can list only some keys.

use bevy::prelude::*;
use serde::Deserialize;

#[derive(Clone, Debug, Deserialize)]
#[serde(default)]
pub struct SideShooterTuning {
    /// Multiplier on every enemy bullet speed in Stage 2.
    pub stage2_bullet_speed_scale: f32,
    /// Debug: play the enemy gallery instead of Stage 1 (needs `debug_keys`).
    /// `?gallery` on the web URL sets it too.
    pub enemy_gallery: bool,
    /// Debug: the autopilot flies the Wren (`?autopilot` on the web URL).
    pub debug_autopilot: bool,
    pub enemy: EnemyRules,
    pub enemies: EnemyTypes,
    pub hero: HeroTuning,
    pub shot: ShotTuning,
    pub bomb: BombTuning,
    pub bomblet: BombletTuning,
    /// Seconds the controls hint shows at the start of each Stage.
    pub hint_seconds: f32,
    pub power_up: PowerUpTuning,
    pub terrain: TerrainTuning,
    pub score: ScoreTuning,
}

impl Default for SideShooterTuning {
    fn default() -> Self {
        Self {
            stage2_bullet_speed_scale: 1.15,
            enemy_gallery: false,
            debug_autopilot: false,
            enemy: EnemyRules::default(),
            enemies: EnemyTypes::default(),
            hero: HeroTuning::default(),
            shot: ShotTuning::default(),
            bomb: BombTuning::default(),
            bomblet: BombletTuning::default(),
            hint_seconds: 4.0,
            power_up: PowerUpTuning::default(),
            terrain: TerrainTuning::default(),
            score: ScoreTuning::default(),
        }
    }
}

/// Rules shared by every enemy.
#[derive(Clone, Debug, Deserialize)]
#[serde(default)]
pub struct EnemyRules {
    pub bullet_size: (f32, f32),
    pub bullet_hitbox: (f32, f32),
    /// An enemy's hitbox is its sprite shrunk by this much on each side.
    pub hitbox_inset: f32,
    pub fire_grace_seconds: f32,
    pub min_fire_distance: f32,
    pub max_bullets: usize,
    pub no_spawn_radius: f32,
    /// Seconds before an enemy bullet that is still on screen is removed.
    pub bullet_lifetime: f32,
}

impl Default for EnemyRules {
    fn default() -> Self {
        Self {
            bullet_size: (5.0, 5.0),
            bullet_hitbox: (2.0, 2.0),
            hitbox_inset: 1.0,
            fire_grace_seconds: 0.5,
            min_fire_distance: 40.0,
            max_bullets: 40,
            no_spawn_radius: 48.0,
            bullet_lifetime: 12.0,
        }
    }
}

#[derive(Clone, Debug, Deserialize)]
#[serde(default)]
pub struct HeroTuning {
    pub hitbox: (f32, f32),
    pub terrain_hitbox: (f32, f32),
    pub speed: f32,
    pub speed_step: f32,
    pub edge_margin: f32,
    pub start: (f32, f32),
    pub entry_from_x: f32,
    pub entry_seconds: f32,
    pub respawn_invulnerable_seconds: f32,
    pub hit_stop_seconds: f32,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(default)]
pub struct ShotTuning {
    pub fire_interval: f32,
    pub speed: f32,
    pub damage: u32,
    pub size: (f32, f32),
    pub twin_spacing: f32,
    pub spread_degrees: f32,
    pub lance_size: (f32, f32),
    pub lance_damage: u32,
    pub tail_every: u32,
    pub drone_every: u32,
    pub max_on_screen: usize,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(default)]
pub struct BombTuning {
    pub starting: u32,
    pub max: u32,
    pub ring_speed: f32,
    pub damage: u32,
    pub invulnerable_seconds: f32,
    /// A and B count as pressed together when the second press comes no
    /// more than this many seconds after the first.
    pub chord_window: f32,
}

/// The ground bombs dropped while B is held (#231).
#[derive(Clone, Debug, Deserialize)]
#[serde(default)]
pub struct BombletTuning {
    /// Seconds between bomblets while B is held.
    pub drop_interval: f32,
    pub size: (f32, f32),
    /// Where a bomblet leaves the Wren, from its centre.
    pub drop_offset: (f32, f32),
    /// Starting velocity, px/s; the Wren's own movement is not added.
    pub launch: (f32, f32),
    /// px/s².
    pub gravity: f32,
    pub damage: u32,
    /// Every enemy within this distance of the impact takes the damage.
    pub blast_radius: f32,
}

impl Default for BombletTuning {
    fn default() -> Self {
        Self {
            drop_interval: 0.5,
            size: (4.0, 4.0),
            drop_offset: (0.0, -8.0),
            launch: (50.0, 0.0),
            gravity: 320.0,
            damage: 10,
            blast_radius: 10.0,
        }
    }
}

#[derive(Clone, Debug, Deserialize)]
#[serde(default)]
pub struct PowerUpTuning {
    pub size: (f32, f32),
    pub pickup_box: (f32, f32),
    pub edge_inset: f32,
    pub drift_speed: f32,
    pub bob_amplitude: f32,
    pub bob_period: f32,
    pub gun_max: u32,
    pub drone_max: u32,
    pub drone_offset: f32,
    pub speed_max: u32,
    pub ward_invulnerable_seconds: f32,
    pub ward_push: f32,
}

pub fn vec2((x, y): (f32, f32)) -> Vec2 {
    Vec2::new(x, y)
}

impl Default for HeroTuning {
    fn default() -> Self {
        Self {
            hitbox: (4.0, 4.0),
            terrain_hitbox: (12.0, 6.0),
            speed: 100.0,
            speed_step: 20.0,
            edge_margin: 4.0,
            start: (-110.0, 0.0),
            entry_from_x: -176.0,
            entry_seconds: 1.0,
            respawn_invulnerable_seconds: 2.0,
            hit_stop_seconds: 0.15,
        }
    }
}

impl Default for ShotTuning {
    fn default() -> Self {
        Self {
            fire_interval: 0.15,
            speed: 360.0,
            damage: 1,
            size: (8.0, 2.0),
            twin_spacing: 6.0,
            spread_degrees: 10.0,
            lance_size: (12.0, 3.0),
            lance_damage: 2,
            tail_every: 2,
            drone_every: 2,
            max_on_screen: 96,
        }
    }
}

impl Default for BombTuning {
    fn default() -> Self {
        Self {
            starting: 2,
            max: 4,
            ring_speed: 420.0,
            damage: 12,
            invulnerable_seconds: 1.0,
            chord_window: 0.1,
        }
    }
}

impl Default for PowerUpTuning {
    fn default() -> Self {
        Self {
            size: (10.0, 10.0),
            pickup_box: (14.0, 14.0),
            edge_inset: 16.0,
            drift_speed: 30.0,
            bob_amplitude: 3.0,
            bob_period: 1.2,
            gun_max: 4,
            drone_max: 2,
            drone_offset: 14.0,
            speed_max: 2,
            ward_invulnerable_seconds: 1.0,
            ward_push: 8.0,
        }
    }
}

#[derive(Clone, Debug, Deserialize)]
#[serde(default)]
pub struct ScoreTuning {
    pub formation_bonus_per_enemy: u64,
    pub maxed_power_up: u64,
    pub bomb_cancel: u64,
    /// Paid when a Stage's scroll ends.
    pub stage_clear: u64,
    /// Paid on top when the Stage was cleared without losing a life.
    pub no_miss: u64,
}

impl Default for ScoreTuning {
    fn default() -> Self {
        Self {
            formation_bonus_per_enemy: 100,
            maxed_power_up: 1000,
            bomb_cancel: 10,
            stage_clear: 3000,
            no_miss: 5000,
        }
    }
}

#[derive(Clone, Debug, Default, Deserialize)]
#[serde(default)]
pub struct EnemyTypes {
    pub skiff: Skiff,
    pub gull: Gull,
    pub bellbuoy: Bellbuoy,
    pub lamplighter: Lamplighter,
    pub hook: Hook,
    pub ferry: Ferry,
    pub barnacle: Barnacle,
    pub clam: Clam,
    pub mote: Mote,
    pub arc_gate: ArcGate,
    pub cask: Cask,
    pub spout: Spout,
}

/// Declares a tuning struct whose `Default` is the listed values.
macro_rules! tuning_struct {
    ($name:ident { $($field:ident: $ty:ty = $value:expr),* $(,)? }) => {
        #[derive(Clone, Debug, Deserialize)]
        #[serde(default)]
        pub struct $name {
            $(pub $field: $ty,)*
        }

        impl Default for $name {
            fn default() -> Self {
                Self { $($field: $value,)* }
            }
        }
    };
}

/// Stage 2's terrain; the Stage files must keep to these (a test checks).
#[derive(Clone, Debug, Deserialize)]
#[serde(default)]
pub struct TerrainTuning {
    /// Terrain heights snap to this grid.
    pub tile_size: f32,
    /// The narrowest a corridor may be.
    pub min_gap: f32,
    /// The narrowest a corridor may be where Hooks fly.
    pub hook_min_gap: f32,
}

impl Default for TerrainTuning {
    fn default() -> Self {
        Self {
            tile_size: 8.0,
            min_gap: 72.0,
            hook_min_gap: 120.0,
        }
    }
}

tuning_struct!(Skiff {
    hp: u32 = 1,
    score: u64 = 100,
    formation_size: u32 = 5,
    v_spacing: (f32, f32) = (12.0, 10.0),
    speed: f32 = 90.0,
    peel_x: f32 = 40.0,
    peel_interval: f32 = 0.15,
    peel_turn_rate: f32 = 180.0,
    exit_speed: f32 = 140.0,
    launched_speed: f32 = 120.0,
});

tuning_struct!(Gull {
    hp: u32 = 1,
    score: u64 = 100,
    formation_size: u32 = 6,
    spacing_seconds: f32 = 0.25,
    speed: f32 = 70.0,
    amplitude: f32 = 28.0,
    period: f32 = 1.6,
    shot_speed: f32 = 80.0,
    fire_x: f32 = 0.0,
});

tuning_struct!(Bellbuoy {
    hp: u32 = 10,
    score: u64 = 300,
    wave_y: f32 = -104.0,
    bob_amplitude: f32 = 2.0,
    bob_period: f32 = 1.4,
    trigger_range: f32 = 80.0,
    telegraph_seconds: f32 = 0.4,
    fan_count: u32 = 3,
    fan_degrees: f32 = 15.0,
    shot_speed: f32 = 90.0,
    cooldown: f32 = 2.0,
});

tuning_struct!(Lamplighter {
    hp: u32 = 36,
    score: u64 = 500,
    speed: f32 = 80.0,
    brake_distance: f32 = 24.0,
    brake_floor: f32 = 0.15,
    stop_x: f32 = 100.0,
    hover_seconds: f32 = 3.0,
    bob_amplitude: f32 = 2.0,
    bob_period: f32 = 1.5,
    telegraph_seconds: f32 = 0.4,
    shots: u32 = 3,
    shot_speed: f32 = 100.0,
    fire_interval: f32 = 1.0,
    exit_speed: f32 = 80.0,
    wreck_blasts: u32 = 3,
});

tuning_struct!(Hook {
    hp: u32 = 2,
    score: u64 = 200,
    formation_size: u32 = 2,
    warning_seconds: f32 = 0.75,
    chevron_blink_hz: f32 = 4.0,
    speed: f32 = 150.0,
    pass_offset: f32 = 50.0,
    terrain_clearance: f32 = 12.0,
    turn_x: f32 = 110.0,
    turn_radius: f32 = 14.0,
    charge_speed: f32 = 170.0,
    charge_steer_speed: f32 = 85.0,
    pair_spread: f32 = 0.5,
});

tuning_struct!(Ferry {
    hp: u32 = 300,
    hp_stage2: u32 = 540,
    score: u64 = 2000,
    speed: f32 = 25.0,
    hold_x: f32 = 60.0,
    hold_seconds: f32 = 18.0,
    sink_speed: f32 = 20.0,
    launch_count: u32 = 2,
    launch_offset: (f32, f32) = (-12.0, 10.0),
    first_launch_delay: f32 = 1.0,
    launch_interval: f32 = 3.0,
    ring_count: u32 = 8,
    ring_speed: f32 = 70.0,
    first_ring_delay: f32 = 2.0,
    ring_interval: f32 = 2.5,
    wreck_blasts: u32 = 7,
});

tuning_struct!(Barnacle {
    hp: u32 = 10,
    score: u64 = 400,
    turn_rate: f32 = 120.0,
    telegraph_seconds: f32 = 0.3,
    shot_speed: f32 = 110.0,
    fire_interval: f32 = 1.3,
});

tuning_struct!(Clam {
    hp: u32 = 12,
    score: u64 = 800,
    formation_size: u32 = 2,
    pair_spacing: (f32, f32) = (0.0, -48.0),
    bob_amplitude: f32 = 3.0,
    bob_period: f32 = 2.0,
    closed_seconds: f32 = 2.0,
    open_seconds: f32 = 1.0,
    fan_count: u32 = 5,
    fan_degrees: f32 = 60.0,
    shot_speed: f32 = 100.0,
});

tuning_struct!(Mote {
    hp: u32 = 1,
    score: u64 = 50,
    formation_size: u32 = 10,
    cloud_radius: f32 = 40.0,
    speed: f32 = 65.0,
    turn_rate: f32 = 90.0,
    lifetime: f32 = 8.0,
});

tuning_struct!(Cask {
    hp: u32 = 3,
    score: u64 = 150,
});

tuning_struct!(Spout {
    hp: u32 = 6,
    score: u64 = 300,
    trigger_range: f32 = 96.0,
    telegraph_seconds: f32 = 0.4,
    shot_speed: f32 = 60.0,
    cooldown: f32 = 1.6,
});

tuning_struct!(ArcGate {
    hp: u32 = 40,
    score: u64 = 600,
    arc_width: f32 = 4.0,
    on_seconds: f32 = 1.2,
    off_seconds: f32 = 0.8,
    telegraph_seconds: f32 = 0.3,
});

#[cfg(test)]
mod tests {
    use crate::tuning::Tuning;

    /// The committed file matches the defaults here, so neither drifts.
    #[test]
    fn tuning_file_matches_the_defaults() {
        let file = Tuning::parse(include_str!("../../../assets/tuning.ron")).unwrap();
        let ours = format!("{:?}", file.side_shooter);
        let defaults = format!("{:?}", super::SideShooterTuning::default());
        assert_eq!(ours, defaults);
    }
}
