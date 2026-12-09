//! The Static's cars (docs/cabinets/2-driver.md, "The Static"): Hounds and
//! Sowers. Both are [`Vehicle`]s, so they shove and get shoved like traffic
//! (`contact.rs`).
//!
//! - **Hound** (`kind: "hound"` in a Stage file): when the Kestrel reaches
//!   its `at`, a Volt chevron blinks at the bottom of the screen in the lane
//!   beside the Kestrel. Then the Hound comes up from behind, paces the
//!   Kestrel in the next lane, crackles and lunges one lane sideways at it,
//!   again and again, until it gives up and speeds off.
//! - **Sower** (`kind: "sower"`): wakes ahead like traffic (`traffic.rs`),
//!   drops a Spark behind it every `drop_seconds`, and changes lanes every
//!   `lane_change_seconds`, signalling first.
//!
//! **Wrecking one.** Shoved from the side, a Static car is [`StaticCar`]
//! `shoved` for a moment. If it meets a rail or another car in that time,
//! it is wrecked; so is one a Charged Kestrel rams. A wreck scores, bursts,
//! and leaves a burnt hulk on the road.

use bevy::prelude::*;

use super::hazards::{HEARD_WITHIN, spawn_spark};
use super::kestrel::Kestrel;
use super::road::{Edge, Road};
use super::traffic::{Kind, Swerve, Vehicle, spawn_car};
use super::tuning::{DriverTuning, HoundTuning};
use super::{CABINET, RoadCamera, RoadPos};
use crate::audio::{PlaySfx, Sfx};
use crate::cabinets::ScoreGained;
use crate::flow::Screen;
use crate::kit::{Blast, BlastSize, StageRestarted};
use crate::sprites::Sprites;
use crate::tuning::Tuning;

/// After a side shove, how long a Static car can be wrecked by what it is
/// pushed into, s. A shove's push dies away in about 0.3 s.
pub const SHOVED_SECONDS: f32 = 0.4;
/// How hard a pacing Hound closes the gap to the Kestrel: px/s per px
/// apart, and at most this many px/s either way.
const PACE_GAIN: f32 = 4.0;
const PACE_MAX: f32 = 80.0;
/// The chevron's blink, s a frame, and the cars' crackle, frames a second.
const CHEVRON_BLINK: f32 = 0.1;
const ANIMATION_FPS: f32 = 8.0;
/// A Sower shows its dropping frame this long.
const DROP_FRAME_SECONDS: f32 = 0.15;
/// A wreck's overload and splitting frames, s each; then the hulk.
const WRECK_FRAME_SECONDS: f32 = 0.1;
/// A hulk's smoke and embers change this often, s.
const SMOULDER_SECONDS: f32 = 0.25;
/// A hulk this far behind the Kestrel is gone.
const HULK_BEHIND: f32 = 240.0;

/// One of the Static's cars: it can be wrecked.
#[derive(Component, Clone, Copy, Debug, Default)]
pub struct StaticCar {
    /// Seconds left in which what it is pushed into wrecks it.
    pub shoved: f32,
}

/// Wrecks one of the Static's cars, this frame.
#[derive(Message, Clone, Copy, Debug)]
pub struct Wreck(pub Entity);

/// What a Hound is doing.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum HoundState {
    /// Coming up from behind at `arrive_speed`.
    Arriving,
    /// Pacing the Kestrel in the next lane, this many more seconds.
    Pacing(f32),
    /// Crackling before a lunge, this many more seconds.
    Crackle(f32),
    /// Lunging a lane toward `dir` (−1 left, 1 right), this many more
    /// seconds.
    Lunge { dir: i8, left: f32 },
    /// Given up: speeding off ahead.
    Leaving,
}

/// A Hound's hunt. `age` counts from when it comes alongside.
#[derive(Component, Clone, Copy, Debug, PartialEq)]
pub struct Hound {
    pub state: HoundState,
    pub age: f32,
}

/// Where the Kestrel is, for a Hound.
#[derive(Clone, Copy, Debug)]
pub struct Quarry {
    pub distance: f32,
    pub speed: f32,
    pub lane: u32,
}

/// What a Hound's frame started.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HoundCue {
    Crackle,
}

impl Hound {
    pub fn new() -> Self {
        Self {
            state: HoundState::Arriving,
            age: 0.0,
        }
    }

    /// One frame of the hunt: sets the car's speed, and its lane or lunge.
    /// `lanes` is the first and last lane of the Hound's carriageway.
    pub fn step(
        &mut self,
        car: &mut Vehicle,
        quarry: Quarry,
        lanes: (u32, u32),
        lane_width: f32,
        t: &HoundTuning,
        dt: f32,
    ) -> Option<HoundCue> {
        // A lane change it made to come beside the Kestrel is over.
        if matches!(car.swerve, Some(Swerve::Holding(_))) {
            car.swerve = None;
        }
        match self.state {
            HoundState::Arriving => {
                car.speed = t.arrive_speed;
                if car.distance >= quarry.distance {
                    self.state = HoundState::Crackle(t.crackle_seconds);
                    return Some(HoundCue::Crackle);
                }
                return None;
            }
            HoundState::Leaving => {
                car.speed = t.arrive_speed;
                return None;
            }
            _ => {}
        }
        let gap = (quarry.distance - car.distance) * PACE_GAIN;
        car.speed = (quarry.speed + gap.clamp(-PACE_MAX, PACE_MAX)).max(0.0);
        self.age += dt;
        let lunge_seconds = lane_width / t.lunge_speed.max(1.0);
        let rest = (t.interval_seconds - t.crackle_seconds - lunge_seconds).max(0.0);
        match self.state {
            HoundState::Lunge { dir, left } => {
                car.nudge_v = dir as f32 * t.lunge_speed;
                if left > dt {
                    self.state = HoundState::Lunge {
                        dir,
                        left: left - dt,
                    };
                } else {
                    // Now in the lane it lunged at, wherever the push left it.
                    car.lane = (car.lane as i64 + dir as i64) as u32;
                    car.nudge -= dir as f32 * lane_width;
                    car.nudge_v = 0.0;
                    self.state = HoundState::Pacing(rest);
                }
                return None;
            }
            _ if self.age >= t.give_up_seconds => {
                self.state = HoundState::Leaving;
                return None;
            }
            HoundState::Pacing(left) => {
                if car.swerve.is_none() && car.nudge_v == 0.0 {
                    let beside = beside(quarry.lane, car.lane, lanes);
                    if beside != car.lane {
                        let from = car.lane;
                        car.lane = if beside > from { from + 1 } else { from - 1 };
                        car.swerve = Some(Swerve::Changing { from, done: 0.0 });
                    }
                }
                if left > dt {
                    self.state = HoundState::Pacing(left - dt);
                } else {
                    self.state = HoundState::Crackle(t.crackle_seconds);
                    return Some(HoundCue::Crackle);
                }
            }
            HoundState::Crackle(left) => {
                if left > dt {
                    self.state = HoundState::Crackle(left - dt);
                } else {
                    let dir = (quarry.lane as i64 - car.lane as i64).signum() as i8;
                    let to = car.lane as i64 + dir as i64;
                    let can = dir != 0
                        && car.swerve.is_none()
                        && (lanes.0 as i64..=lanes.1 as i64).contains(&to);
                    self.state = if can {
                        HoundState::Lunge {
                            dir,
                            left: lunge_seconds,
                        }
                    } else {
                        HoundState::Pacing(rest)
                    };
                }
            }
            HoundState::Arriving | HoundState::Leaving => {}
        }
        None
    }

    fn crackling(&self) -> bool {
        matches!(self.state, HoundState::Crackle(_))
    }
}

impl Default for Hound {
    fn default() -> Self {
        Self::new()
    }
}

/// The lane beside the Kestrel's (`quarry`) that a Hound in `from` takes:
/// the one on its own side, else the other; `from` itself if neither is on
/// the carriageway `lanes`.
pub fn beside(quarry: u32, from: u32, lanes: (u32, u32)) -> u32 {
    let (first, last) = (lanes.0 as i64, lanes.1 as i64);
    let q = quarry as i64;
    let (near, far) = if (from as i64) > q {
        (q + 1, q - 1)
    } else {
        (q - 1, q + 1)
    };
    [near, far]
        .into_iter()
        .find(|l| (first..=last).contains(l))
        .map_or(from, |l| l as u32)
}

/// The lane nearest `x` at a distance.
pub fn nearest_lane(road: &Road, distance: f32, x: f32) -> u32 {
    let last = road.branch_lanes(distance, u32::MAX).1;
    (0..=last)
        .min_by(|&a, &b| {
            let da = (road.lane_x(distance, a) - x).abs();
            let db = (road.lane_x(distance, b) - x).abs();
            da.total_cmp(&db)
        })
        .unwrap_or(0)
}

/// A Sower's Spark timer.
#[derive(Component, Clone, Copy, Debug)]
pub struct Sower {
    /// Seconds to the next Spark.
    pub drop: f32,
    /// Seconds since the last one, for its dropping frame.
    pub since: f32,
}

impl Sower {
    pub fn new(t: &DriverTuning) -> Self {
        Self {
            drop: t.enemies.sower.drop_seconds,
            since: DROP_FRAME_SECONDS,
        }
    }
}

/// A Hound's chevron at the bottom of the screen, before it comes.
#[derive(Component, Clone, Copy, Debug)]
pub struct Chevron {
    pub lane: u32,
    pub left: f32,
}

/// A wrecked car: its sprite sheet, and seconds since.
#[derive(Component, Clone, Copy, Debug)]
pub struct Hulk {
    pub age: f32,
}

/// The next Hound in the road's spawns to set off.
#[derive(Resource, Clone, Copy, Debug, Default)]
pub struct HoundCursor(pub usize);

/// Where the bottom of the screen is on the road.
fn bottom_distance(camera: &RoadCamera) -> f32 {
    camera.distance + (super::view::BOTTOM - camera.screen_y)
}

/// The Kestrel reaching a Hound's place sets its chevron blinking in the
/// lane beside it; when the chevron is done, the Hound comes up from
/// behind in that lane.
#[allow(clippy::too_many_arguments)]
pub(super) fn hunt(
    mut commands: Commands,
    time: Res<Time>,
    tuning: Res<Tuning>,
    sprites: Res<Sprites>,
    road: Res<Road>,
    camera: Res<RoadCamera>,
    mut cursor: ResMut<HoundCursor>,
    kestrel: Single<&Kestrel>,
    mut chevrons: Query<(Entity, &mut Chevron, &mut RoadPos, &mut Sprite)>,
    mut sfx: MessageWriter<PlaySfx>,
) {
    let t = &tuning.driver;
    let car = kestrel.0;
    while let Some(spawn) = road.spawns.get(cursor.0) {
        if spawn.at > car.distance {
            break;
        }
        cursor.0 += 1;
        if spawn.kind != "hound" {
            continue;
        }
        let quarry = nearest_lane(&road, car.distance, car.x);
        let lanes = road.branch_lanes(car.distance, quarry);
        let lane = beside(quarry, spawn.lane, lanes);
        let bottom = bottom_distance(&camera);
        commands.spawn((
            Chevron {
                lane,
                left: t.enemies.hound.warn_seconds,
            },
            RoadPos {
                distance: bottom + 4.0,
                x: road.lane_x(bottom, lane),
            },
            sprites.sprite("c2_hound_warning", CABINET),
            Transform::from_xyz(0.0, 0.0, 6.0),
            DespawnOnExit(Screen::Playing),
        ));
        sfx.write(PlaySfx(Sfx::HoundPing));
    }
    let bottom = bottom_distance(&camera);
    for (entity, mut chevron, mut pos, mut sprite) in &mut chevrons {
        chevron.left -= time.delta_secs();
        *pos = RoadPos {
            distance: bottom + 4.0,
            x: road.lane_x(bottom, chevron.lane),
        };
        if let Some(atlas) = &mut sprite.texture_atlas {
            atlas.index = (chevron.left / CHEVRON_BLINK) as usize % 2;
        }
        if chevron.left > 0.0 {
            continue;
        }
        commands.entity(entity).despawn();
        let size = Kind::Hound.size();
        let hound = Vehicle::new(
            Kind::Hound,
            bottom - size.y / 2.0,
            chevron.lane,
            t.enemies.hound.arrive_speed,
            t,
        );
        spawn_car(&mut commands, &sprites, &road, hound).insert(Hound::new());
    }
}

/// Each Hound's hunt, before the cars drive.
pub(super) fn hounds(
    time: Res<Time>,
    tuning: Res<Tuning>,
    road: Res<Road>,
    kestrel: Single<&Kestrel>,
    mut hounds: Query<(&mut Hound, &mut Vehicle)>,
    mut sfx: MessageWriter<PlaySfx>,
) {
    let car = kestrel.0;
    let quarry = Quarry {
        distance: car.distance,
        speed: car.speed,
        lane: nearest_lane(&road, car.distance, car.x),
    };
    for (mut hound, mut vehicle) in &mut hounds {
        let lanes = road.branch_lanes(vehicle.distance, vehicle.lane);
        let cue = hound.step(
            &mut vehicle,
            quarry,
            lanes,
            road.lane_width(),
            &tuning.driver.enemies.hound,
            time.delta_secs(),
        );
        if cue == Some(HoundCue::Crackle) {
            sfx.write(PlaySfx(Sfx::HoundLunge));
        }
    }
}

/// Each Sower drops a Spark just behind it every `drop_seconds`.
#[allow(clippy::too_many_arguments)]
pub(super) fn sowers(
    mut commands: Commands,
    time: Res<Time>,
    tuning: Res<Tuning>,
    sprites: Res<Sprites>,
    camera: Res<RoadCamera>,
    mut sowers: Query<(&mut Sower, &Vehicle, &RoadPos)>,
    mut sfx: MessageWriter<PlaySfx>,
) {
    let every = tuning.driver.enemies.sower.drop_seconds;
    let dt = time.delta_secs();
    for (mut sower, car, pos) in &mut sowers {
        sower.since += dt;
        sower.drop -= dt;
        if sower.drop > 0.0 {
            continue;
        }
        sower.drop += every;
        sower.since = 0.0;
        let behind = car.half_size().y + 6.0;
        spawn_spark(
            &mut commands,
            &sprites,
            RoadPos {
                distance: car.distance - behind,
                x: pos.x,
            },
        );
        if (car.distance - camera.distance).abs() <= HEARD_WITHIN {
            sfx.write(PlaySfx(Sfx::SowerDrop));
        }
    }
}

/// The Static cars' frames: a Hound hunting (0–1) or crackling (2–3); a
/// Sower pulsing (0–1), dropping (2) or signalling (3 left, 4 right).
/// `traffic::drive` leaves these cars to it.
pub(super) fn animate(
    time: Res<Time>,
    mut hounds: Query<(&Hound, &mut Sprite), Without<Sower>>,
    mut sowers: Query<(&Sower, &Vehicle, &mut Sprite), Without<Hound>>,
) {
    let tick = (time.elapsed_secs() * ANIMATION_FPS) as usize % 2;
    for (hound, mut sprite) in &mut hounds {
        sprite.flip_x = false;
        if let Some(atlas) = &mut sprite.texture_atlas {
            atlas.index = if hound.crackling() { 2 } else { 0 } + tick;
        }
    }
    for (sower, car, mut sprite) in &mut sowers {
        let signal = car.signal().filter(|_| tick == 0);
        sprite.flip_x = false;
        if let Some(atlas) = &mut sprite.texture_atlas {
            atlas.index = sower_frame(signal, sower.since < DROP_FRAME_SECONDS, tick);
        }
    }
}

/// A Sower's frame: signalling (3 left, 4 right) over dropping a Spark (2)
/// over pulsing (`tick`, 0–1).
pub fn sower_frame(signal: Option<i8>, dropping: bool, tick: usize) -> usize {
    match signal {
        Some(dir) if dir < 0 => 3,
        Some(_) => 4,
        None if dropping => 2,
        None => tick,
    }
}

/// A wreck's frame `age` seconds in: overloading (0), splitting (1), then
/// the hulk smouldering for good: clear (2), then smoke rising (3–4), a
/// frame every [`SMOULDER_SECONDS`].
pub fn hulk_frame(age: f32) -> usize {
    let frame = (age / WRECK_FRAME_SECONDS) as usize;
    if frame < 2 {
        frame
    } else {
        2 + ((age - 2.0 * WRECK_FRAME_SECONDS) / SMOULDER_SECONDS) as usize % 3
    }
}

/// Whether a car at `x`, `half` wide, touches a railed edge of its
/// carriageway: an outer edge that is a rail, or a fork's median.
fn against_rail(road: &Road, car: &Vehicle, x: f32) -> bool {
    let d = car.distance;
    let (first, last) = road.branch_lanes(d, car.lane);
    let every_last = road.branch_lanes(d, u32::MAX).1;
    let (left_edge, right_edge) = road.profile(d).edges;
    let w = road.lane_width() / 2.0;
    let half = car.half_size().x;
    let left = x - half <= road.lane_x(d, first) - w + 0.5;
    let right = x + half >= road.lane_x(d, last) + w - 0.5;
    let railed = |outer: bool, edge: Edge| !outer || edge == Edge::Rail;
    (left && railed(first == 0, left_edge)) || (right && railed(last == every_last, right_edge))
}

/// A shoved Static car that meets a rail or another car is wrecked, and
/// another Static car it is shoved into is wrecked too.
pub(super) fn shoved_into(
    time: Res<Time>,
    road: Res<Road>,
    mut statics: Query<(Entity, &mut StaticCar)>,
    cars: Query<(Entity, &Vehicle, &RoadPos)>,
    mut wrecks: MessageWriter<Wreck>,
) {
    let dt = time.delta_secs();
    for (entity, mut s) in &mut statics {
        if s.shoved <= 0.0 {
            continue;
        }
        s.shoved -= dt;
        let Ok((_, car, pos)) = cars.get(entity) else {
            continue;
        };
        let mut wrecked = against_rail(&road, car, pos.x);
        let half = car.half_size();
        for (other, o, opos) in &cars {
            if other == entity {
                continue;
            }
            let oh = o.half_size();
            if (pos.x - opos.x).abs() < half.x + oh.x
                && (car.distance - o.distance).abs() < half.y + oh.y
            {
                wrecked = true;
                if o.kind.is_static() {
                    wrecks.write(Wreck(other));
                }
            }
        }
        if wrecked {
            wrecks.write(Wreck(entity));
        }
    }
}

/// Wrecks: the score, a blast, and the car left as a burnt hulk.
#[allow(clippy::too_many_arguments)]
pub(super) fn wreck(
    mut commands: Commands,
    tuning: Res<Tuning>,
    sprites: Res<Sprites>,
    camera: Res<RoadCamera>,
    mut wrecks: MessageReader<Wreck>,
    cars: Query<(&Vehicle, &RoadPos), With<StaticCar>>,
    mut score: MessageWriter<ScoreGained>,
    mut blast: MessageWriter<Blast>,
    mut sfx: MessageWriter<PlaySfx>,
) {
    let mut done = Vec::new();
    for &Wreck(entity) in wrecks.read() {
        if done.contains(&entity) {
            continue;
        }
        let Ok((car, pos)) = cars.get(entity) else {
            continue;
        };
        done.push(entity);
        let e = &tuning.driver.enemies;
        let (points, sheet) = match car.kind {
            Kind::Hound => (e.hound.score, "c2_hound_wreck"),
            _ => (e.sower.score, "c2_sower_wreck"),
        };
        score.write(ScoreGained(points));
        let size = BlastSize::for_score(points, &tuning.kit);
        blast.write(Blast {
            at: Vec2::new(pos.x, camera.screen_y_of(pos.distance)),
            size,
        });
        sfx.write(PlaySfx(if size == BlastSize::Large {
            Sfx::ExplosionLarge
        } else {
            Sfx::ExplosionSmall
        }));
        commands
            .entity(entity)
            .remove::<(Vehicle, StaticCar, Hound, Sower)>()
            .remove::<(super::shave::ShaveTarget, super::shave::ShaveWatch)>()
            .insert((Hulk { age: 0.0 }, sprites.sprite(sheet, CABINET)));
    }
}

/// A hulk shows its overload and splitting frames, then lies burnt out and
/// smouldering where it was wrecked until it is far behind.
pub(super) fn hulks(
    mut commands: Commands,
    time: Res<Time>,
    camera: Res<RoadCamera>,
    mut hulks: Query<(Entity, &mut Hulk, &RoadPos, &mut Sprite)>,
) {
    for (entity, mut hulk, pos, mut sprite) in &mut hulks {
        hulk.age += time.delta_secs();
        if pos.distance < camera.distance - HULK_BEHIND {
            commands.entity(entity).despawn();
            continue;
        }
        if let Some(atlas) = &mut sprite.texture_atlas {
            atlas.index = hulk_frame(hulk.age);
        }
    }
}

/// A lost life clears the chevrons and the hulks (traffic's reset clears
/// the cars), and the Hounds placed within `relay.clear_ahead` of the
/// restart don't come.
pub(super) fn reset_after_restart(
    mut commands: Commands,
    tuning: Res<Tuning>,
    road: Res<Road>,
    camera: Res<RoadCamera>,
    mut restarted: MessageReader<StageRestarted>,
    mut cursor: ResMut<HoundCursor>,
    gone: Query<Entity, Or<(With<Chevron>, With<Hulk>)>>,
) {
    if restarted.read().count() == 0 {
        return;
    }
    for entity in &gone {
        commands.entity(entity).despawn();
    }
    let clear_to = camera.distance + tuning.driver.relay.clear_ahead;
    cursor.0 = road.spawns.partition_point(|s| s.at <= clear_to);
}

#[cfg(test)]
mod tests {
    use super::*;

    const DT: f32 = 1.0 / 60.0;

    #[test]
    fn a_sower_signals_on_its_own_side_over_dropping_over_pulsing() {
        assert_eq!(sower_frame(Some(-1), true, 1), 3);
        assert_eq!(sower_frame(Some(1), false, 0), 4);
        assert_eq!(sower_frame(None, true, 1), 2);
        assert_eq!(sower_frame(None, false, 1), 1);
    }

    #[test]
    fn a_wreck_overloads_splits_then_smoulders_for_good() {
        assert_eq!(hulk_frame(0.0), 0);
        assert_eq!(hulk_frame(WRECK_FRAME_SECONDS + 0.01), 1);
        let hulk = 2.0 * WRECK_FRAME_SECONDS + 0.01;
        assert_eq!(hulk_frame(hulk), 2);
        assert_eq!(hulk_frame(hulk + SMOULDER_SECONDS), 3);
        assert_eq!(hulk_frame(hulk + 2.0 * SMOULDER_SECONDS), 4);
        assert_eq!(hulk_frame(hulk + 3.0 * SMOULDER_SECONDS), 2, "for good");
        for name in ["c2_hound_wreck", "c2_sower_wreck"] {
            let sheet = crate::sprites::sprite_pixels(name, super::super::CABINET).unwrap();
            assert_eq!(sheet.frames, 5, "{name}");
        }
    }
    const LANE: f32 = 24.0;

    fn hound_car(lane: u32, t: &DriverTuning) -> Vehicle {
        Vehicle::new(Kind::Hound, 0.0, lane, t.enemies.hound.arrive_speed, t)
    }

    fn quarry(distance: f32, lane: u32) -> Quarry {
        Quarry {
            distance,
            speed: 140.0,
            lane,
        }
    }

    #[test]
    fn beside_takes_the_hounds_own_side_unless_it_is_off_the_road() {
        assert_eq!(beside(1, 0, (0, 2)), 0);
        assert_eq!(beside(1, 2, (0, 2)), 2);
        assert_eq!(beside(0, 0, (0, 2)), 1, "the Kestrel at the left rail");
        assert_eq!(beside(2, 1, (0, 2)), 1);
        assert_eq!(beside(0, 0, (0, 0)), 0, "one lane: nowhere beside");
    }

    #[test]
    fn a_hound_arrives_fast_then_crackles_and_lunges_at_the_kestrel() {
        let t = DriverTuning::default();
        let h = t.enemies.hound.clone();
        let mut hound = Hound::new();
        let mut car = hound_car(0, &t);
        let mut q = quarry(100.0, 1);
        let mut cues = Vec::new();
        let mut lunged = None;
        for frame in 0..240 {
            q.distance += q.speed * DT;
            cues.extend(hound.step(&mut car, q, (0, 2), LANE, &h, DT));
            car.distance += car.speed * DT;
            car.nudge += car.nudge_v * DT;
            if lunged.is_none() && matches!(hound.state, HoundState::Lunge { dir: 1, .. }) {
                lunged = Some(frame);
            }
        }
        assert_eq!(cues.first(), Some(&HoundCue::Crackle));
        // Closing 100 px at 260 − 140 px/s, then 0.5 s of crackle.
        let at = lunged.expect("lunged right at the Kestrel") as f32 * DT;
        assert!((1.25..1.45).contains(&at), "lunged at {at} s");
        assert!((car.distance - q.distance).abs() < 10.0, "pacing beside it");
    }

    #[test]
    fn a_lunge_moves_it_a_lane_and_it_keeps_at_it_until_it_gives_up() {
        let t = DriverTuning::default();
        let h = t.enemies.hound.clone();
        let mut hound = Hound {
            state: HoundState::Crackle(0.0),
            age: 0.0,
        };
        let mut car = hound_car(0, &t);
        car.distance = 100.0;
        hound.step(&mut car, quarry(100.0, 1), (0, 2), LANE, &h, DT);
        assert!(matches!(hound.state, HoundState::Lunge { dir: 1, .. }));
        while matches!(hound.state, HoundState::Lunge { .. }) {
            hound.step(&mut car, quarry(100.0, 1), (0, 2), LANE, &h, DT);
        }
        assert_eq!(car.lane, 1, "in the Kestrel's lane, where it lunged");
        let mut crackles = 1;
        for _ in 0..(h.give_up_seconds / DT) as usize {
            let cue = hound.step(&mut car, quarry(100.0, 1), (0, 2), LANE, &h, DT);
            crackles += cue.is_some() as u32;
        }
        assert_eq!(hound.state, HoundState::Leaving);
        assert_eq!(car.speed, h.arrive_speed, "speeds off");
        // One about every 1.8 s.
        assert!((5..=7).contains(&crackles), "{crackles}");
    }

    #[test]
    fn a_sower_changes_lanes_every_two_seconds() {
        let t = DriverTuning::default();
        let car = Vehicle::new(Kind::Sower, 0.0, 1, t.enemies.sower.speed, &t);
        assert_eq!(
            car.swerve,
            Some(Swerve::Holding(t.enemies.sower.lane_change_seconds))
        );
        assert_eq!(car.speed, 100.0);
    }
}
