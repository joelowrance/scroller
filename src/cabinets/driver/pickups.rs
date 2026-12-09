//! Fuel, pickups, Power-ups and the Stage's score in play
//! (docs/cabinets/2-driver.md, "Fuel", "Pickups and Power-ups", "Relays"
//! and "Scoring"). The arithmetic is `supplies.rs`.
//!
//! Pickups are placed by the Stage file's `spawns`: `kind: "fuel_can"`,
//! `"boost_cell"`, or `"power_up:G"`, `"power_up:C"` and `"power_up:S"`.
//! The Kestrel takes one by driving over it. They are checked here in road
//! space rather than through the kit's `Layer::Pickup`, so one not yet taken
//! simply stays on the road through a lost life, and a taken one stays
//! taken.
//!
//! Who else reads [`Supplies`]: slice B spends and charges `cells` for
//! Boost, and the HUD (`hud.rs`) draws the tank and the cells.

use bevy::prelude::*;

use super::boost::Boost;
use super::kestrel::Kestrel;
use super::road::Road;
use super::supplies::{Collected, DistancePoints, PowerUp, PowerUps, Tank, finish_points};
use super::{CABINET, RoadPos};
use crate::audio::{PlaySfx, Sfx};
use crate::cabinets::{LifeLost, ScoreGained, StageCleared};
use crate::flow::Screen;
use crate::kit::{Shield, ShieldAbsorbed, StageRestarted, capsule_visual};
use crate::run::Session;
use crate::screens::hud::{PowerUpReadout, PowerUpSlot};
use crate::sprites::Sprites;
use crate::tuning::Tuning;

pub const FUEL_CAN: &str = "fuel_can";
pub const BOOST_CELL: &str = "boost_cell";
pub const POWER_UP_PREFIX: &str = "power_up:";

/// Pickup sizes (assets/sprites/c2_fuel_can.txt, c2_boost_cell.txt and the
/// kit's capsule).
const CAN_SIZE: Vec2 = Vec2::new(8.0, 10.0);
const CELL_SIZE: Vec2 = Vec2::new(8.0, 8.0);
const CAPSULE_SIZE: Vec2 = Vec2::new(10.0, 10.0);
/// The pickups' glint: a frame every this many seconds.
const GLINT_SECONDS: f32 = 0.15;
/// The low-fuel beep's interval while the tank is low.
const LOW_BEEP_SECONDS: f32 = 1.0;

/// What a pickup on the road is.
#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
pub enum RoadPickup {
    FuelCan,
    BoostCell,
    PowerUp(PowerUp),
}

impl RoadPickup {
    pub fn from_kind(kind: &str) -> Option<Self> {
        match kind {
            FUEL_CAN => Some(Self::FuelCan),
            BOOST_CELL => Some(Self::BoostCell),
            _ => {
                let mut letters = kind.strip_prefix(POWER_UP_PREFIX)?.chars();
                let letter = letters.next()?;
                if letters.next().is_some() {
                    return None;
                }
                PowerUp::from_letter(letter).map(Self::PowerUp)
            }
        }
    }

    pub fn size(self) -> Vec2 {
        match self {
            Self::FuelCan => CAN_SIZE,
            Self::BoostCell => CELL_SIZE,
            Self::PowerUp(_) => CAPSULE_SIZE,
        }
    }
}

/// Everything the Kestrel carries this Stage, and its score's running state.
#[derive(Resource, Clone, Debug)]
pub struct Supplies {
    pub tank: Tank,
    pub power: PowerUps,
    pub distance: DistancePoints,
    /// Lives lost this Stage, for the no-miss bonus.
    pub misses: u32,
    /// Seconds to the next low-fuel beep.
    low_beep: f32,
}

impl Supplies {
    /// A Stage's start: a full tank, the starting cells, and the Power-ups
    /// from the Save.
    pub fn new(session: &Session, tuning: &Tuning) -> Self {
        let t = &tuning.driver;
        let power = PowerUps::from_session(&session.power_ups, t);
        Self {
            tank: Tank::full(t),
            power,
            distance: DistancePoints::default(),
            misses: 0,
            low_beep: 0.0,
        }
    }
}

/// Spawns every pickup the road's spawns place.
pub(super) fn spawn_pickups(
    commands: &mut Commands,
    sprites: &Sprites,
    road: &Road,
    tuning: &Tuning,
) {
    for spawn in &road.spawns {
        let Some(pickup) = RoadPickup::from_kind(&spawn.kind) else {
            continue;
        };
        let pos = RoadPos {
            distance: spawn.at,
            x: road.lane_x(spawn.at, spawn.lane),
        };
        let mut entity = commands.spawn((
            pickup,
            pos,
            Transform::from_xyz(pos.x, 0.0, 3.0),
            Visibility::default(),
            DespawnOnExit(Screen::Playing),
        ));
        match pickup {
            RoadPickup::FuelCan => entity.insert((
                sprites.sprite("c2_fuel_can", CABINET),
                crate::sprites::SpriteAnimation::looping([0, 0, 0, 0, 0, 1, 2, 3], GLINT_SECONDS),
            )),
            RoadPickup::BoostCell => entity.insert((
                sprites.sprite("c2_boost_cell", CABINET),
                crate::sprites::SpriteAnimation::looping([0, 1, 2, 3], GLINT_SECONDS),
            )),
            RoadPickup::PowerUp(p) => entity.insert(capsule_visual(
                sprites,
                CABINET,
                p.letter(),
                tuning.kit.capsule_frame_seconds,
            )),
        };
    }
}

/// Whether the Kestrel's hitbox touches a pickup's, in road space.
pub fn touches(kestrel: (f32, f32), half: (f32, f32), pickup: &RoadPos, size: Vec2) -> bool {
    (kestrel.0 - pickup.distance).abs() < half.1 + size.y / 2.0
        && (kestrel.1 - pickup.x).abs() < half.0 + size.x / 2.0
}

/// Takes every pickup the Kestrel drives over.
#[allow(clippy::too_many_arguments)]
pub(super) fn collect(
    mut commands: Commands,
    tuning: Res<Tuning>,
    mut supplies: ResMut<Supplies>,
    mut boost: ResMut<Boost>,
    kestrel: Single<&Kestrel>,
    pickups: Query<(Entity, &RoadPickup, &RoadPos, &Transform)>,
    mut score: MessageWriter<ScoreGained>,
    mut sfx: MessageWriter<PlaySfx>,
    mut bursts: MessageWriter<crate::kit::Explode>,
    mut callouts: MessageWriter<super::hud::Callout>,
) {
    let t = &tuning.driver;
    let car = kestrel.0;
    let half = super::drive::Car::half_size(t);
    for (entity, pickup, pos, at) in &pickups {
        if !touches((car.distance, car.x), half, pos, pickup.size()) {
            continue;
        }
        commands.entity(entity).despawn();
        let at = at.translation.truncate();
        bursts.write(super::feedback::pickup_burst(*pickup, at));
        let s = &mut *supplies;
        let mut medal = false;
        let sound = match *pickup {
            RoadPickup::FuelCan => {
                s.tank.add_can(t);
                Sfx::FuelCan
            }
            RoadPickup::BoostCell => {
                boost.add_cell();
                Sfx::CellCharged
            }
            RoadPickup::PowerUp(p) => match s.power.collect(p, t) {
                Collected::Medal => {
                    medal = true;
                    score.write(ScoreGained(t.score.maxed_power_up));
                    Sfx::Medal
                }
                Collected::Upgraded => match p {
                    PowerUp::Cell => {
                        boost.max = s.power.max_cells(t);
                        Sfx::PowerUpCell
                    }
                    PowerUp::Grip => Sfx::PowerUpGrip,
                    PowerUp::Shield => Sfx::PowerUpShield,
                },
            },
        };
        sfx.write(PlaySfx(sound));
        let (text, color) = callout_text(*pickup, medal, t.score.maxed_power_up);
        callouts.write(super::hud::Callout { text, color, at });
    }
}

/// What rises from a pickup when it's taken, in its colour: FUEL, BOOST, a
/// Power-up's name, or a maxed one's points.
pub fn callout_text(pickup: RoadPickup, medal: bool, medal_points: u64) -> (String, Color) {
    use crate::sprites::palette::{ACCENT, BRIGHT, PALETTES, WARM};
    let role = |r| PALETTES[CABINET].color(r);
    match pickup {
        RoadPickup::FuelCan => ("FUEL".into(), role(WARM)),
        RoadPickup::BoostCell => ("BOOST".into(), role(ACCENT)),
        RoadPickup::PowerUp(_) if medal => (medal_points.to_string(), role(BRIGHT)),
        RoadPickup::PowerUp(p) => {
            let name = match p {
                PowerUp::Grip => "GRIP",
                PowerUp::Cell => "CELL",
                PowerUp::Shield => "SHIELD",
            };
            (name.into(), role(BRIGHT))
        }
    }
}

/// Burns fuel with time and beeps once a second while it is low. An empty
/// tank is quiet: the crawl says it.
pub(super) fn burn_fuel(
    time: Res<Time>,
    tuning: Res<Tuning>,
    mut supplies: ResMut<Supplies>,
    mut sfx: MessageWriter<PlaySfx>,
) {
    let t = &tuning.driver;
    let dt = time.delta_secs();
    let s = &mut *supplies;
    s.tank.burn(t, dt);
    if s.tank.is_low(t) && !s.tank.is_dry() {
        s.low_beep -= dt;
        if s.low_beep <= 0.0 {
            s.low_beep = LOW_BEEP_SECONDS;
            sfx.write(PlaySfx(Sfx::LowFuel));
        }
    } else {
        s.low_beep = 0.0;
    }
}

/// Distance points for new road.
pub(super) fn score_distance(
    tuning: Res<Tuning>,
    mut supplies: ResMut<Supplies>,
    kestrel: Single<&Kestrel>,
    mut score: MessageWriter<ScoreGained>,
) {
    let points = supplies.distance.reach(kestrel.0.distance, &tuning.driver);
    if points > 0 {
        score.write(ScoreGained(points));
    }
}

/// The finish's bonuses: the clear, no-miss, and the fuel left. Paid as the
/// Stage clears, before the flow saves the score.
pub(super) fn score_finish(
    tuning: Res<Tuning>,
    supplies: Res<Supplies>,
    mut cleared: MessageReader<StageCleared>,
    mut score: MessageWriter<ScoreGained>,
) {
    if cleared.read().count() > 0 {
        let s = &*supplies;
        score.write(ScoreGained(finish_points(
            &tuning.driver,
            s.misses,
            s.tank.fuel,
        )));
    }
}

/// A lost life counts against no-miss, and the Relay refills the tank to
/// at least `relay.min_fuel`. Cells and Power-ups are kept.
pub(super) fn after_restart(
    tuning: Res<Tuning>,
    mut supplies: ResMut<Supplies>,
    mut lost: MessageReader<LifeLost>,
    mut restarted: MessageReader<StageRestarted>,
) {
    supplies.misses += lost.read().count() as u32;
    if restarted.read().count() > 0 {
        supplies.tank.refill_at_relay(&tuning.driver);
    }
}

/// The Kestrel spinning after the Shield took a crash: seconds left.
#[derive(Component, Clone, Copy, Debug)]
pub struct Spin(pub f32);

/// The Shield took a crash: it is spent, the Kestrel loses
/// `shield_slowdown` and spins once (the kit makes it blink).
pub(super) fn shield_spent(
    mut commands: Commands,
    tuning: Res<Tuning>,
    mut supplies: ResMut<Supplies>,
    mut absorbed: MessageReader<ShieldAbsorbed>,
    mut kestrel: Single<(Entity, &mut Kestrel)>,
    mut sfx: MessageWriter<PlaySfx>,
) {
    if absorbed.read().count() == 0 {
        return;
    }
    let p = &tuning.driver.power_ups;
    supplies.power.shield = false;
    let (entity, kestrel) = &mut *kestrel;
    kestrel.0.speed = (kestrel.0.speed - p.shield_slowdown).max(0.0);
    commands.entity(*entity).insert(Spin(p.shield_spin_seconds));
    sfx.write(PlaySfx(Sfx::ShieldBreak));
}

/// Turns a spinning Kestrel once round.
pub(super) fn spin(
    mut commands: Commands,
    time: Res<Time>,
    tuning: Res<Tuning>,
    mut spinning: Query<(Entity, &mut Spin, &mut Transform)>,
) {
    let whole = tuning.driver.power_ups.shield_spin_seconds.max(0.01);
    for (entity, mut spin, mut transform) in &mut spinning {
        spin.0 -= time.delta_secs();
        if spin.0 <= 0.0 {
            transform.rotation = Quat::IDENTITY;
            commands.entity(entity).remove::<Spin>();
        } else {
            let turned = 1.0 - spin.0 / whole;
            transform.rotation = Quat::from_rotation_z(turned * std::f32::consts::TAU);
        }
    }
}

/// Keeps the kit's Shield, `Session.power_ups` (so a Save at the Stage
/// clear records them) and the HUD's Power-up readout in step.
pub(super) fn sync_power_ups(
    tuning: Res<Tuning>,
    supplies: Res<Supplies>,
    mut session: ResMut<Session>,
    mut shield: Single<&mut Shield, With<Kestrel>>,
    readout: Option<ResMut<PowerUpReadout>>,
) {
    if !supplies.is_changed() {
        return;
    }
    let power = supplies.power;
    shield.charges = power.shield.into();
    let json = power.to_json();
    if session.power_ups != json {
        session.power_ups = json;
    }
    if let Some(mut readout) = readout {
        let p = &tuning.driver.power_ups;
        readout.set_if_neq(PowerUpReadout(vec![
            PowerUpSlot::levels('G', power.grip, p.grip_max_steps),
            PowerUpSlot::levels('C', power.cell, p.cell_max_steps),
            PowerUpSlot::flag('S', power.shield),
        ]));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_taken_pickup_calls_out_what_it_was() {
        assert_eq!(callout_text(RoadPickup::FuelCan, false, 500).0, "FUEL");
        assert_eq!(callout_text(RoadPickup::BoostCell, false, 500).0, "BOOST");
        let grip = RoadPickup::PowerUp(PowerUp::Grip);
        assert_eq!(callout_text(grip, false, 500).0, "GRIP");
        assert_eq!(callout_text(grip, true, 500).0, "500");
    }

    #[test]
    fn kinds_read_cans_cells_and_the_three_letters() {
        assert_eq!(RoadPickup::from_kind("fuel_can"), Some(RoadPickup::FuelCan));
        assert_eq!(
            RoadPickup::from_kind("boost_cell"),
            Some(RoadPickup::BoostCell)
        );
        assert_eq!(
            RoadPickup::from_kind("power_up:G"),
            Some(RoadPickup::PowerUp(PowerUp::Grip))
        );
        assert_eq!(
            RoadPickup::from_kind("power_up:s"),
            Some(RoadPickup::PowerUp(PowerUp::Shield))
        );
        for other in ["power_up:F", "power_up:GG", "power_up:", "spark"] {
            assert_eq!(RoadPickup::from_kind(other), None, "{other}");
        }
    }

    #[test]
    fn the_kestrel_touches_a_pickup_when_their_boxes_overlap() {
        let can = RoadPos {
            distance: 100.0,
            x: 0.0,
        };
        let half = (4.0, 8.0);
        assert!(touches((100.0, 0.0), half, &can, CAN_SIZE));
        assert!(touches((88.0, 7.0), half, &can, CAN_SIZE));
        assert!(!touches((100.0, 8.0), half, &can, CAN_SIZE), "beside it");
        assert!(!touches((87.0, 0.0), half, &can, CAN_SIZE), "short of it");
    }
}
