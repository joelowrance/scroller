//! The Wren's Power-ups in Cabinet 2: F (fuel tank), T (thrust) and S
//! (Shield), their capsules and collecting them (docs/cabinets/
//! 2-thrust-flier.md, "Power-ups").
//!
//! The state lives in `Session.power_ups` as JSON, as in the other
//! Cabinets: `{ "tank": 0, "thrust": 0, "shield": false }`, the steps taken
//! of each. A Save from an older build, whose Cabinet 2 was a shooter
//! (`gun`, `pods`, `speed`, …), shares none of these keys and reads as fresh.
//!
//! A capsule floats where the Stage file puts it (`power_up:F`, `power_up:T`
//! or `power_up:S`) and is taken by flying through it. A taken capsule stays
//! taken after a lost life; the others come back with the rest of the
//! Stage's spawns.

use bevy::prelude::*;
use serde::{Deserialize, Serialize};

use super::cavern::{Cavern, CavernCamera};
use super::flight::Engine;
use super::tuning::ThrustFlierTuning;
use super::wren::{Wren, WrenEngine};
use super::{CABINET, InCavern};
use crate::audio::{PlaySfx, Sfx};
use crate::cabinets::ScoreGained;
use crate::flow::Screen;
use crate::kit::{
    Hitbox, Layer, Pickup, PickupCollected, Shield, ShieldAbsorbed, StageRestarted, capsule_visual,
};
use crate::screens::hud::{PowerUpReadout, PowerUpSlot};
use crate::sprites::Sprites;
use crate::tuning::Tuning;

/// The spawn kinds this module owns start with this.
pub const KIND_PREFIX: &str = "power_up:";
/// The capsule's size, and how far it bobs.
const CAPSULE_SIZE: f32 = 10.0;
const BOB_PX: f32 = 1.5;
const BOB_SECONDS: f32 = 1.6;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PowerUp {
    Tank,
    Thrust,
    Shield,
}

impl PowerUp {
    pub const ALL: [PowerUp; 3] = [PowerUp::Tank, PowerUp::Thrust, PowerUp::Shield];

    pub fn letter(self) -> char {
        match self {
            PowerUp::Tank => 'F',
            PowerUp::Thrust => 'T',
            PowerUp::Shield => 'S',
        }
    }

    /// Reads a spawn kind such as `power_up:T`.
    pub fn from_kind(kind: &str) -> Option<Self> {
        let mut letters = kind.strip_prefix(KIND_PREFIX)?.chars();
        let letter = letters.next()?.to_ascii_uppercase();
        if letters.next().is_some() {
            return None;
        }
        Self::ALL.into_iter().find(|p| p.letter() == letter)
    }

    fn sfx(self) -> Sfx {
        match self {
            PowerUp::Tank => Sfx::PowerUpTank,
            PowerUp::Thrust => Sfx::PowerUpThrust,
            PowerUp::Shield => Sfx::PowerUpShield,
        }
    }
}

/// What a collected Power-up did.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Collected {
    Upgraded,
    /// It was already at its maximum: points instead.
    Medal,
}

/// Everything the Wren has picked up this Cabinet.
#[derive(Resource, Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct PowerUps {
    /// F steps taken, each `tank_step` more fuel.
    pub tank: u32,
    /// T steps taken, each `thrust_step` more thrust.
    pub thrust: u32,
    /// An S waiting to take the next crash.
    pub shield: bool,
}

impl PowerUps {
    /// Reads `Session.power_ups`. Null (a new Cabinet), anything unreadable
    /// or another shape gives the fresh state; steps are clamped to the max.
    pub fn from_session(value: &serde_json::Value, t: &ThrustFlierTuning) -> Self {
        let read: Self = serde_json::from_value(value.clone()).unwrap_or_default();
        Self {
            tank: read.tank.min(t.power_ups.tank_max_steps),
            thrust: read.thrust.min(t.power_ups.thrust_max_steps),
            shield: read.shield,
        }
    }

    pub fn to_json(self) -> serde_json::Value {
        serde_json::to_value(self).expect("PowerUps always serializes")
    }

    pub fn collect(&mut self, power_up: PowerUp, t: &ThrustFlierTuning) -> Collected {
        let p = &t.power_ups;
        let raised = match power_up {
            PowerUp::Tank if self.tank < p.tank_max_steps => {
                self.tank += 1;
                true
            }
            PowerUp::Thrust if self.thrust < p.thrust_max_steps => {
                self.thrust += 1;
                true
            }
            PowerUp::Shield => !std::mem::replace(&mut self.shield, true),
            _ => false,
        };
        if raised {
            Collected::Upgraded
        } else {
            Collected::Medal
        }
    }

    /// The Wren's engine and tank with these Power-ups.
    pub fn engine(&self, t: &ThrustFlierTuning) -> Engine {
        let base = Engine::base(t);
        Engine {
            thrust: base.thrust + self.thrust as f32 * t.power_ups.thrust_step,
            tank: base.tank + self.tank as f32 * t.power_ups.tank_step,
        }
    }

    pub fn readout(&self, t: &ThrustFlierTuning) -> PowerUpReadout {
        let p = &t.power_ups;
        PowerUpReadout(vec![
            PowerUpSlot::levels('F', self.tank, p.tank_max_steps),
            PowerUpSlot::levels('T', self.thrust, p.thrust_max_steps),
            PowerUpSlot::flag('S', self.shield),
        ])
    }
}

/// The Stage file's spawns already taken this Stage, by index.
#[derive(Resource, Default)]
pub struct Taken(pub Vec<bool>);

/// A Power-up capsule, bobbing.
#[derive(Component)]
pub struct Capsule {
    age: f32,
}

/// Spawns the capsules not yet taken, at the start and after a lost life
/// (the kit clears pickups then).
pub(super) fn spawn_capsules(
    commands: &mut Commands,
    sprites: &Sprites,
    frame_seconds: f32,
    cavern: &Cavern,
    camera: CavernCamera,
    taken: &Taken,
) {
    for (i, s) in cavern.spawns.iter().enumerate() {
        let Some(power_up) = PowerUp::from_kind(&s.kind) else {
            continue;
        };
        if taken.0.get(i).copied().unwrap_or(false) {
            continue;
        }
        let at = camera.to_screen(cavern.corner(s.at.0, s.at.1));
        commands.spawn((
            capsule_visual(sprites, CABINET, power_up.letter(), frame_seconds),
            Transform::from_xyz(at.x, at.y, 6.0),
            Pickup {
                kind: s.kind.clone(),
            },
            Layer::Pickup,
            Hitbox::new(CAPSULE_SIZE, CAPSULE_SIZE),
            Capsule { age: 0.0 },
            InCavern,
            DespawnOnExit(Screen::Playing),
        ));
    }
}

/// Bobs the capsules, by moving them relative to where the camera has them.
pub(super) fn bob(time: Res<Time>, mut capsules: Query<(&mut Capsule, &mut Transform)>) {
    let dt = time.delta_secs();
    let wave = |age: f32| (age / BOB_SECONDS * std::f32::consts::TAU).sin() * BOB_PX;
    for (mut capsule, mut transform) in &mut capsules {
        let before = wave(capsule.age);
        capsule.age += dt;
        transform.translation.y += wave(capsule.age) - before;
    }
}

/// After a lost life, puts back the capsules not taken.
pub(super) fn respawn_after_restart(
    mut commands: Commands,
    tuning: Res<Tuning>,
    sprites: Res<Sprites>,
    cavern: Res<Cavern>,
    camera: Res<CavernCamera>,
    taken: Res<Taken>,
    mut restarted: MessageReader<StageRestarted>,
) {
    if restarted.read().count() > 0 {
        spawn_capsules(
            &mut commands,
            &sprites,
            tuning.kit.capsule_frame_seconds,
            &cavern,
            *camera,
            &taken,
        );
    }
}

/// Takes a capsule the Wren flew through, marking its spawn taken (the kit
/// despawns it when it reports the pickup).
pub(super) fn collect(
    tuning: Res<Tuning>,
    mut collected: MessageReader<PickupCollected>,
    cavern: Res<Cavern>,
    camera: Res<CavernCamera>,
    mut power_ups: ResMut<PowerUps>,
    mut taken: ResMut<Taken>,
    mut score: MessageWriter<ScoreGained>,
    mut sfx: MessageWriter<PlaySfx>,
) {
    let t = &tuning.thrust_flier;
    for pickup in collected.read() {
        let Some(power_up) = PowerUp::from_kind(&pickup.kind) else {
            continue;
        };
        // The kit names the pickup by kind and place (and has despawned
        // it): the nearest untaken spawn of that kind is the one taken.
        let spawn = cavern
            .spawns
            .iter()
            .enumerate()
            .filter(|(i, sp)| sp.kind == pickup.kind && !taken.0.get(*i).copied().unwrap_or(true))
            .min_by(|(_, a), (_, b)| {
                let d = |sp: &super::cavern::CavernSpawn| {
                    camera
                        .to_screen(cavern.corner(sp.at.0, sp.at.1))
                        .distance_squared(pickup.at)
                };
                d(a).total_cmp(&d(b))
            })
            .map(|(i, _)| i);
        if let Some(i) = spawn {
            taken.0[i] = true;
        }
        if power_ups.collect(power_up, t) == Collected::Medal {
            score.write(ScoreGained(t.score.maxed_power_up));
            sfx.write(PlaySfx(Sfx::Medal));
        } else {
            sfx.write(PlaySfx(power_up.sfx()));
        }
    }
}

/// The Shield took a crash: it is gone.
pub(super) fn shield_spent(
    mut absorbed: MessageReader<ShieldAbsorbed>,
    mut power_ups: ResMut<PowerUps>,
    mut sfx: MessageWriter<PlaySfx>,
) {
    if absorbed.read().count() > 0 {
        power_ups.shield = false;
        sfx.write(PlaySfx(Sfx::ShieldBreak));
    }
}

/// Keeps the engine, the kit's Shield, `Session.power_ups` (so a Save at
/// the Stage clear records them) and the HUD readout in step.
pub(super) fn apply(
    tuning: Res<Tuning>,
    power_ups: Res<PowerUps>,
    mut engine: ResMut<WrenEngine>,
    mut session: ResMut<crate::run::Session>,
    mut shield: Single<&mut Shield, With<Wren>>,
    readout: Option<ResMut<PowerUpReadout>>,
) {
    if !power_ups.is_changed() {
        return;
    }
    let t = &tuning.thrust_flier;
    engine.0 = power_ups.engine(t);
    shield.charges = power_ups.shield.into();
    session.power_ups = power_ups.to_json();
    if let Some(mut readout) = readout {
        readout.set_if_neq(power_ups.readout(t));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::run::Session;

    fn t() -> ThrustFlierTuning {
        ThrustFlierTuning::default()
    }

    #[test]
    fn kinds_read_the_three_letters_only() {
        assert_eq!(PowerUp::from_kind("power_up:F"), Some(PowerUp::Tank));
        assert_eq!(PowerUp::from_kind("power_up:T"), Some(PowerUp::Thrust));
        assert_eq!(PowerUp::from_kind("power_up:S"), Some(PowerUp::Shield));
        for other in ["power_up:G", "power_up:FF", "power_up:", "bloom"] {
            assert_eq!(PowerUp::from_kind(other), None, "{other}");
        }
    }

    #[test]
    fn steps_match_the_design_doc_then_give_points() {
        let t = t();
        let mut p = PowerUps::default();
        assert_eq!(
            p.engine(&t),
            Engine {
                thrust: 120.0,
                tank: 100.0
            }
        );
        for _ in 0..2 {
            assert_eq!(p.collect(PowerUp::Tank, &t), Collected::Upgraded);
            assert_eq!(p.collect(PowerUp::Thrust, &t), Collected::Upgraded);
        }
        assert_eq!(
            p.engine(&t),
            Engine {
                thrust: 150.0,
                tank: 150.0
            }
        );
        assert_eq!(p.collect(PowerUp::Tank, &t), Collected::Medal);
        assert_eq!(p.collect(PowerUp::Thrust, &t), Collected::Medal);
        assert_eq!(p.collect(PowerUp::Shield, &t), Collected::Upgraded);
        assert_eq!(p.collect(PowerUp::Shield, &t), Collected::Medal);
        p.shield = false;
        assert_eq!(p.collect(PowerUp::Shield, &t), Collected::Upgraded);
    }

    #[test]
    fn power_ups_carry_from_stage_1_to_stage_2_through_a_save() {
        let t = t();
        let mut session = Session::new_run(&Tuning::default());
        session.cabinet = CABINET;
        let mut p = PowerUps::from_session(&session.power_ups, &t);
        assert_eq!(p, PowerUps::default(), "a new Cabinet starts fresh");
        p.collect(PowerUp::Thrust, &t);
        p.collect(PowerUp::Shield, &t);
        session.power_ups = p.to_json();
        session.clear_stage();
        let saved = serde_json::to_string(&session).unwrap();
        let loaded: Session = serde_json::from_str(&saved).unwrap();
        assert_eq!(PowerUps::from_session(&loaded.power_ups, &t), p);
        assert_eq!(
            p.to_json(),
            serde_json::json!({"tank": 0, "thrust": 1, "shield": true})
        );
    }

    /// Review note 4 (#137): a Save from a build whose Cabinet 2 was the
    /// vertical shooter reads as fresh, and wild values are clamped.
    #[test]
    fn an_older_builds_cabinet_2_save_or_junk_reads_safely() {
        let t = t();
        let shooter = serde_json::json!(
            {"gun": 3, "pods": 2, "rockets": true, "speed": 2, "ward": true, "bombs": 3}
        );
        assert_eq!(PowerUps::from_session(&shooter, &t), PowerUps::default());
        for junk in [
            serde_json::json!("nonsense"),
            serde_json::json!(7),
            serde_json::Value::Null,
        ] {
            assert_eq!(PowerUps::from_session(&junk, &t), PowerUps::default());
        }
        let wild = PowerUps::from_session(&serde_json::json!({"tank": 9, "thrust": 40}), &t);
        assert_eq!((wild.tank, wild.thrust, wild.shield), (2, 2, false));
    }
}
