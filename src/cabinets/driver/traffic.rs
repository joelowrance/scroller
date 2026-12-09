//! Traffic (docs/cabinets/2-driver.md, "Traffic"): Runabouts, Haulers and
//! Swervers, neutral cars slower than cruise speed, all going the Kestrel's
//! way.
//!
//! The Stage file places each by `at`, `kind` (`"runabout"`, `"hauler"` or
//! `"swerver"`) and `lane`; a Runabout may set `params: {"speed": s}`. A car
//! is spawned and starts driving once its place comes within
//! `traffic.wake_margin` of the top of the screen, so the player meets it
//! where the file puts it.
//!
//! [`Vehicle`] is the car's motion (no Bevy). The shove and contact rules
//! that act on it are in `contact.rs`. The Static's cars, Hounds and
//! Sowers, are [`Vehicle`]s too, with their own ways in `static_cars.rs`:
//! a Sower wakes here like traffic, and a Hound comes from behind.

use bevy::prelude::*;

use super::kestrel::tread_step;
use super::road::Road;
use super::shave::{ShaveTarget, ShaveWatch};
use super::tuning::DriverTuning;
use super::{CABINET, RoadCamera, RoadPos};
use crate::flow::Screen;
use crate::kit::StageRestarted;
use crate::sprites::Sprites;
use crate::tuning::Tuning;

/// How fast a shoved car's sideways push dies away, px/s²: a shove moves
/// it about half a lane.
const SHOVE_DECAY: f32 = 300.0;
/// How fast a shoved car drifts back to its lane, px/s.
const SETTLE_SPEED: f32 = 30.0;
/// The indicator blinks this fast while a Swerver signals.
const BLINK_SECONDS: f32 = 0.15;
/// Traffic further than this behind the Kestrel, or ahead past the top of
/// the screen, is gone.
const BEHIND: f32 = 240.0;
const AHEAD: f32 = 640.0;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Runabout,
    Hauler,
    Swerver,
    /// The Static's cars.
    Hound,
    Sower,
}

impl Kind {
    /// The kinds that wake ahead of the Kestrel. A Hound comes from behind
    /// instead (`static_cars.rs`), so `"hound"` isn't one.
    pub fn parse(kind: &str) -> Option<Self> {
        match kind {
            "runabout" => Some(Self::Runabout),
            "hauler" => Some(Self::Hauler),
            "swerver" => Some(Self::Swerver),
            "sower" => Some(Self::Sower),
            _ => None,
        }
    }

    pub fn sprite(self) -> &'static str {
        match self {
            Self::Runabout => "c2_runabout",
            Self::Hauler => "c2_hauler",
            Self::Swerver => "c2_swerver",
            Self::Hound => "c2_hound",
            Self::Sower => "c2_sower",
        }
    }

    /// The sprite's size; the hitbox is 2 px inside it each way.
    pub fn size(self) -> Vec2 {
        match self {
            Self::Hauler => Vec2::new(14.0, 36.0),
            Self::Hound => Vec2::new(12.0, 20.0),
            Self::Sower => Vec2::new(14.0, 28.0),
            _ => Vec2::new(10.0, 16.0),
        }
    }

    /// Of the Static: it can be wrecked, and a Shave past it scores double.
    pub fn is_static(self) -> bool {
        matches!(self, Self::Hound | Self::Sower)
    }
}

/// What a Swerver is doing about its lane.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Swerve {
    /// Holding its lane for this many more seconds.
    Holding(f32),
    /// Indicating toward `dir` (−1 left, 1 right) for this many more seconds.
    Signalling { dir: i8, left: f32 },
    /// Moving from lane `from`, this far through (0 to 1).
    Changing { from: u32, done: f32 },
}

/// A car on the road: where it is and how it moves.
#[derive(Component, Clone, Copy, Debug, PartialEq)]
pub struct Vehicle {
    pub kind: Kind,
    pub distance: f32,
    pub speed: f32,
    pub lane: u32,
    /// Sideways offset from its lane, after a shove.
    pub nudge: f32,
    /// Sideways speed of the shove, px/s.
    pub nudge_v: f32,
    pub swerve: Option<Swerve>,
    /// Swerves made, to pick the next interval and way.
    pub swerves: u32,
}

impl Vehicle {
    pub fn new(kind: Kind, distance: f32, lane: u32, speed: f32, t: &DriverTuning) -> Self {
        let swerve = matches!(kind, Kind::Swerver | Kind::Sower)
            .then(|| Swerve::Holding(interval(kind, 0, t)));
        Self {
            kind,
            distance,
            speed,
            lane,
            nudge: 0.0,
            nudge_v: 0.0,
            swerve,
            swerves: 0,
        }
    }

    /// Half the hitbox: 2 px inside the sprite.
    pub fn half_size(&self) -> Vec2 {
        (self.kind.size() - Vec2::splat(4.0)) / 2.0
    }

    /// Screen x.
    pub fn x(&self, road: &Road) -> f32 {
        let lane_x = road.lane_x(self.distance, self.lane);
        let base = match self.swerve {
            Some(Swerve::Changing { from, done }) => {
                let from_x = road.lane_x(self.distance, from);
                from_x + (lane_x - from_x) * done * done * (3.0 - 2.0 * done)
            }
            _ => lane_x,
        };
        base + self.nudge
    }

    /// Which way it is indicating, if it is.
    pub fn signal(&self) -> Option<i8> {
        match self.swerve {
            Some(Swerve::Signalling { dir, .. }) => Some(dir),
            _ => None,
        }
    }

    /// One frame of driving.
    pub fn step(&mut self, road: &Road, t: &DriverTuning, dt: f32) {
        self.distance += self.speed * dt;
        self.nudge += self.nudge_v * dt;
        let decay = SHOVE_DECAY * dt;
        self.nudge_v = if self.nudge_v.abs() <= decay {
            0.0
        } else {
            self.nudge_v - decay * self.nudge_v.signum()
        };
        if self.nudge_v == 0.0 {
            let settle = SETTLE_SPEED * dt;
            self.nudge = if self.nudge.abs() <= settle {
                0.0
            } else {
                self.nudge - settle * self.nudge.signum()
            };
        }
        // Keep between the rails of its own carriageway.
        let half = self.half_size().x;
        let x = self.x(road);
        let (first, last) = road.branch_lanes(self.distance, self.lane);
        let edge = |lane: u32, side: f32| {
            road.lane_x(self.distance, lane) + side * road.lane_width() / 2.0
        };
        let (lo, hi) = (edge(first, -1.0) + half, edge(last, 1.0) - half);
        if x < lo {
            self.nudge += lo - x;
            self.nudge_v = self.nudge_v.max(0.0);
        } else if x > hi {
            self.nudge -= x - hi;
            self.nudge_v = self.nudge_v.min(0.0);
        }
        self.swerve(road, t, dt);
    }

    fn swerve(&mut self, road: &Road, t: &DriverTuning, dt: f32) {
        let s = &t.traffic.swerver;
        let Some(state) = self.swerve else {
            return;
        };
        self.swerve = Some(match state {
            Swerve::Holding(left) if left > dt => Swerve::Holding(left - dt),
            Swerve::Holding(_) => {
                let (first, last) = road.branch_lanes(self.distance, self.lane);
                if first == last {
                    Swerve::Holding(interval(self.kind, self.swerves, t))
                } else {
                    // Alternate ways, but never off the carriageway.
                    let mut dir = if self.swerves.is_multiple_of(2) {
                        -1
                    } else {
                        1
                    };
                    if self.lane == first {
                        dir = 1;
                    } else if self.lane == last {
                        dir = -1;
                    }
                    Swerve::Signalling {
                        dir,
                        left: s.signal_seconds,
                    }
                }
            }
            Swerve::Signalling { dir, left } if left > dt => Swerve::Signalling {
                dir,
                left: left - dt,
            },
            Swerve::Signalling { dir, .. } => {
                let from = self.lane;
                self.lane = (self.lane as i64 + dir as i64).max(0) as u32;
                Swerve::Changing { from, done: 0.0 }
            }
            Swerve::Changing { from, done } => {
                let done = done + dt / s.change_seconds.max(0.01);
                if done >= 1.0 {
                    self.swerves += 1;
                    Swerve::Holding(interval(self.kind, self.swerves, t))
                } else {
                    Swerve::Changing { from, done }
                }
            }
        });
    }
}

/// A Swerver's wait before its `n`-th swerve: the two ends of
/// `interval_seconds` in turn, so it is steady from run to run. A Sower
/// changes lanes every `lane_change_seconds`.
fn interval(kind: Kind, n: u32, t: &DriverTuning) -> f32 {
    if kind == Kind::Sower {
        return t.enemies.sower.lane_change_seconds;
    }
    let (a, b) = t.traffic.swerver.interval_seconds;
    if n.is_multiple_of(2) { a } else { b }
}

/// Speed of a traffic spawn: a Runabout's own `speed` param if it has one,
/// else the low end of the Runabout range.
fn speed_of(kind: Kind, params: &ron::Map, t: &DriverTuning) -> f32 {
    let tr = &t.traffic;
    match kind {
        Kind::Runabout => params
            .get(&ron::Value::String("speed".into()))
            .and_then(|v| v.clone().into_rust::<f32>().ok())
            .unwrap_or(tr.runabout.speed.0)
            .clamp(tr.runabout.speed.0, tr.runabout.speed.1),
        Kind::Hauler => tr.hauler.speed,
        Kind::Swerver => tr.swerver.speed,
        Kind::Sower => t.enemies.sower.speed,
        Kind::Hound => t.enemies.hound.arrive_speed,
    }
}

/// The next traffic spawn in the road's list to wake.
#[derive(Resource, Clone, Copy, Debug, Default)]
pub struct TrafficCursor(pub usize);

/// Spawns each traffic car as its place nears the top of the screen.
pub(super) fn wake(
    mut commands: Commands,
    tuning: Res<Tuning>,
    sprites: Res<Sprites>,
    road: Res<Road>,
    camera: Res<RoadCamera>,
    mut cursor: ResMut<TrafficCursor>,
) {
    let t = &tuning.driver;
    let reach = camera.distance + (super::view::TOP - camera.screen_y) + t.traffic.wake_margin;
    while let Some(spawn) = road.spawns.get(cursor.0) {
        if spawn.at > reach {
            break;
        }
        cursor.0 += 1;
        let Some(kind) = Kind::parse(&spawn.kind) else {
            continue;
        };
        let speed = speed_of(kind, &spawn.params, t);
        let car = Vehicle::new(kind, spawn.at, spawn.lane, speed, t);
        let mut entity = spawn_car(&mut commands, &sprites, &road, car);
        if kind == Kind::Sower {
            entity.insert(super::static_cars::Sower::new(t));
        }
    }
}

/// Traffic's frame: plain (0) or an indicator blinking (1 left, 2 right),
/// plus three when the tread has stepped on. The Hauler never signals and
/// has only its two tread frames.
pub fn traffic_frame(kind: Kind, signal: Option<i8>, tread: bool) -> usize {
    if kind == Kind::Hauler {
        return tread as usize;
    }
    let look = match signal {
        Some(dir) if dir < 0 => 1,
        Some(_) => 2,
        None => 0,
    };
    look + 3 * tread as usize
}

/// Spawns a car on the road, Shaveable; the Static's cars can be wrecked.
pub(super) fn spawn_car<'a>(
    commands: &'a mut Commands,
    sprites: &Sprites,
    road: &Road,
    car: Vehicle,
) -> EntityCommands<'a> {
    let half = car.half_size();
    let mut entity = commands.spawn((
        car,
        RoadPos {
            distance: car.distance,
            x: car.x(road),
        },
        ShaveTarget {
            half_width: half.x,
            double: car.kind == Kind::Hauler || car.kind.is_static(),
        },
        ShaveWatch::default(),
        sprites.sprite(car.kind.sprite(), CABINET),
        Transform::from_xyz(0.0, 0.0, 3.0),
        DespawnOnExit(Screen::Playing),
    ));
    if car.kind.is_static() {
        entity.insert(super::static_cars::StaticCar::default());
    }
    entity
}

/// Drives every car one frame and sets its place on the road; cars far
/// behind or ahead are gone.
pub(super) fn drive(
    mut commands: Commands,
    time: Res<Time>,
    tuning: Res<Tuning>,
    road: Res<Road>,
    camera: Res<RoadCamera>,
    mut cars: Query<(Entity, &mut Vehicle, &mut RoadPos, &mut Sprite)>,
) {
    let dt = time.delta_secs();
    let blink_on = ((time.elapsed_secs() / BLINK_SECONDS) as u32).is_multiple_of(2);
    for (entity, mut car, mut pos, mut sprite) in &mut cars {
        car.step(&road, &tuning.driver, dt);
        if car.distance < camera.distance - BEHIND || car.distance > camera.distance + AHEAD {
            commands.entity(entity).despawn();
            continue;
        }
        *pos = RoadPos {
            distance: car.distance,
            x: car.x(&road),
        };
        // The Static's cars have their own frames (`static_cars::animate`).
        if car.kind.is_static() {
            continue;
        }
        let signal = car.signal().filter(|_| blink_on);
        if let Some(atlas) = sprite.texture_atlas.as_mut() {
            atlas.index = traffic_frame(car.kind, signal, tread_step(car.distance));
        }
    }
}

/// A lost life clears the traffic, and the cars placed more than
/// `relay.clear_ahead` past the restart wake again as the Kestrel nears.
pub(super) fn reset_after_restart(
    mut commands: Commands,
    tuning: Res<Tuning>,
    road: Res<Road>,
    camera: Res<RoadCamera>,
    mut restarted: MessageReader<StageRestarted>,
    mut cursor: ResMut<TrafficCursor>,
    cars: Query<Entity, With<Vehicle>>,
) {
    if restarted.read().count() == 0 {
        return;
    }
    for car in &cars {
        commands.entity(car).despawn();
    }
    let clear_to = camera.distance + tuning.driver.relay.clear_ahead;
    cursor.0 = road.spawns.partition_point(|s| s.at <= clear_to);
}

#[cfg(test)]
mod tests {
    use super::*;

    const DT: f32 = 1.0 / 60.0;

    fn road() -> Road {
        let t = DriverTuning::default();
        Road::parse(
            "(finish: 9000.0, sections: [(length: 10000.0, lanes: 3)])",
            t.road.lane_width,
            t.road.min_taper,
        )
        .unwrap()
    }

    #[test]
    fn a_runabout_keeps_its_lane_and_its_speed() {
        let t = DriverTuning::default();
        let r = road();
        let mut car = Vehicle::new(Kind::Runabout, 100.0, 1, 110.0, &t);
        for _ in 0..120 {
            car.step(&r, &t, DT);
        }
        assert!((car.distance - 320.0).abs() < 0.5);
        assert_eq!(car.x(&r), r.lane_x(car.distance, 1));
    }

    #[test]
    fn a_swerver_signals_then_changes_lane_and_never_leaves_the_road() {
        let t = DriverTuning::default();
        let s = &t.traffic.swerver;
        let r = road();
        let mut car = Vehicle::new(Kind::Swerver, 0.0, 0, s.speed, &t);
        let mut steps = 0;
        while car.signal().is_none() {
            car.step(&r, &t, DT);
            steps += 1;
        }
        assert!((steps as f32 * DT - s.interval_seconds.0).abs() < 2.0 * DT);
        assert_eq!(
            car.signal(),
            Some(1),
            "from the left lane it can only go right"
        );
        for _ in 0..((s.signal_seconds + s.change_seconds) / DT) as usize + 2 {
            car.step(&r, &t, DT);
        }
        assert_eq!(car.lane, 1);
        assert_eq!(car.x(&r), r.lane_x(car.distance, 1));
        for _ in 0..(20.0 / DT) as usize {
            car.step(&r, &t, DT);
            assert!(car.lane <= 2);
        }
    }

    #[test]
    fn a_shove_dies_away_and_the_car_drifts_back_into_its_lane() {
        let t = DriverTuning::default();
        let r = road();
        let mut car = Vehicle::new(Kind::Hauler, 0.0, 1, 80.0, &t);
        car.nudge_v = t.contact.shove;
        for _ in 0..30 {
            car.step(&r, &t, DT);
        }
        assert!(car.nudge > 0.0);
        for _ in 0..240 {
            car.step(&r, &t, DT);
        }
        assert_eq!(car.nudge, 0.0);
    }

    #[test]
    fn a_shove_never_pushes_a_car_through_the_rail() {
        let t = DriverTuning::default();
        let r = road();
        let mut car = Vehicle::new(Kind::Runabout, 0.0, 2, 110.0, &t);
        car.nudge_v = 400.0;
        for _ in 0..30 {
            car.step(&r, &t, DT);
        }
        assert!(car.x(&r) + car.half_size().x <= 36.0 + 0.01);
    }

    #[test]
    fn a_runabout_takes_its_speed_from_the_file_within_the_range() {
        let t = DriverTuning::default();
        let params: ron::Map = ron::from_str("{\"speed\": 118.0}").unwrap();
        assert_eq!(speed_of(Kind::Runabout, &params, &t), 118.0);
        let fast: ron::Map = ron::from_str("{\"speed\": 300.0}").unwrap();
        assert_eq!(
            speed_of(Kind::Runabout, &fast, &t),
            t.traffic.runabout.speed.1
        );
        assert_eq!(
            speed_of(Kind::Hauler, &ron::Map::new(), &t),
            t.traffic.hauler.speed
        );
    }
}
