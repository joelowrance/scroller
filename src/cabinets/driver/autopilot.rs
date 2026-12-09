//! The autopilot (docs/cabinets/2-driver.md, "Attract Mode demo and
//! Practice"): `?autopilot`, the Stage tests and the demo drive with it.
//!
//! [`decide`] is free of Bevy. Each frame it looks at the Kestrel's lane
//! and the lanes either side, and takes the one with the most clear road
//! ahead, keeping its own on a near tie. It aims a few px off centre to
//! Shave a steady car it is passing, brakes when it closes on a tail faster
//! than a crash, and Boosts only when something deadly blocks every lane it
//! can reach. It times Arcs: flat out if that passes under a dark beam,
//! braking if that does, and Boosting through only when neither does.

use bevy::prelude::*;

use super::RoadPos;
use super::boost::Boost;
use super::drive::{Car, Wants};
use super::hazards::{Arc, ArcState, Root, Snarl, Spark, arc_state};
use super::kestrel::Kestrel;
use super::road::Road;
use super::traffic::{Kind, Swerve, Vehicle};
use super::tuning::DriverTuning;
use super::view::Cone;
use crate::demo::Demo;
use crate::kit::collision::Hitbox;
use crate::tuning::Tuning;

/// How far ahead it times an Arc, px.
const ARC_LOOK: f32 = 300.0;
/// A Root's size once up, px.
const ROOT_SIZE: f32 = 24.0;

/// How far ahead the autopilot reads the road, px.
const HORIZON: f32 = 420.0;
/// Where it measures a lane's centre: this far ahead of the Kestrel, px.
const LOOK: f32 = 60.0;
/// Room it leaves sideways past an obstacle, px.
const MARGIN: f32 = 5.0;
/// A lane must be this much clearer than its own to change to it, px.
const STICK: f32 = 40.0;
/// The gap it leaves when Shaving, px (within `shave.max_gap`).
const SHAVE_GAP: f32 = 2.5;
/// It Shaves cars this far ahead or less, px.
const SHAVE_REACH: f32 = 90.0;
/// It brakes to close on a tail at most this far under the crash speed.
const SAFE_CLOSING: f32 = 20.0;

/// Something in the way, as the autopilot sees it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Obstacle {
    pub distance: f32,
    pub x: f32,
    pub half: Vec2,
    pub speed: f32,
    /// Holds its line, so it is safe to Shave.
    pub steady: bool,
    /// Touching it is a crash whatever the speed (the Static).
    pub deadly: bool,
}

impl Obstacle {
    /// A car on the road. A Swerver about to change lanes is in both.
    pub fn of_vehicle(v: &Vehicle, x: f32, road: &Road) -> Vec<Self> {
        let one = |x: f32, steady: bool| Self {
            distance: v.distance,
            x,
            half: v.half_size(),
            speed: v.speed,
            steady,
            deadly: false,
        };
        let moving = match v.swerve {
            Some(Swerve::Signalling { dir, .. }) => {
                Some((v.lane as i64 + dir as i64).max(0) as u32)
            }
            Some(Swerve::Changing { .. }) => Some(v.lane),
            _ => None,
        };
        let steady = v.kind != Kind::Swerver && v.nudge_v == 0.0;
        let mut all = vec![one(x, steady)];
        if let Some(lane) = moving {
            all.push(one(road.lane_x(v.distance, lane), false));
        }
        all
    }

    /// Something standing on the road (a cone, the fork's point).
    pub fn standing(distance: f32, x: f32, half: f32) -> Self {
        Self {
            distance,
            x,
            half: Vec2::splat(half),
            speed: 0.0,
            steady: true,
            deadly: false,
        }
    }

    /// Something of the Static standing on the road, `size` across.
    pub fn deadly(distance: f32, x: f32, size: Vec2) -> Self {
        Self {
            half: size / 2.0,
            deadly: true,
            ..Self::standing(distance, x, 0.0)
        }
    }
}

/// When the Kestrel is under a beam `ahead` px up the road, from its nose
/// reaching it to its tail leaving it, driving flat out (`gas`) or braking.
fn under_beam(car: &Car, ahead: f32, gas: bool, t: &DriverTuning) -> (f32, f32) {
    let (_, hh) = Car::half_size(t);
    let k = &t.kestrel;
    let (mut d, mut v, mut s) = (0.0, car.speed, 0.0);
    let dt = 1.0 / 120.0;
    let mut reach = None;
    while d < ahead + hh + 2.0 && s < 10.0 {
        v = if gas {
            (v + k.accel * dt).min(k.top_speed.max(car.speed))
        } else {
            (v - k.brake * dt).max(k.crawl_speed.min(car.speed))
        };
        d += v * dt;
        s += dt;
        if reach.is_none() && d >= ahead - hh - 2.0 {
            reach = Some(s);
        }
    }
    (reach.unwrap_or(0.0), s)
}

/// Whether an Arc `clock` s into its cycle is live between `from` and `to`
/// s from now, with a little room either side.
fn live_between(clock: f32, from: f32, to: f32, t: &DriverTuning) -> bool {
    let a = &t.enemies.arc;
    let mut s = from - 0.08;
    while s <= to + 0.08 {
        if arc_state(clock + s, a.period_seconds, a.warn_seconds, a.live_seconds) == ArcState::Live
        {
            return true;
        }
        s += 0.02;
    }
    false
}

/// What to do about an Arc `ahead` px up the road: `None` if flat out
/// passes it dark; else whether to brake (`true`) or, if braking doesn't
/// help either, to keep the gas on and Boost (`false`).
pub fn arc_plan(car: &Car, ahead: f32, clock: f32, t: &DriverTuning) -> Option<bool> {
    let (from, to) = under_beam(car, ahead, true, t);
    if !live_between(clock, from, to, t) {
        return None;
    }
    let (from, to) = under_beam(car, ahead, false, t);
    Some(!live_between(clock, from, to, t))
}

/// What the autopilot does this frame: the controls, and whether to
/// press B.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Decision {
    pub wants: Wants,
    pub boost: bool,
}

/// The lane nearest `x` at a distance.
fn nearest_lane(road: &Road, distance: f32, x: f32) -> u32 {
    (0..road.lanes(distance).max(1))
        .min_by(|&a, &b| {
            let da = (road.lane_x(distance, a) - x).abs();
            let db = (road.lane_x(distance, b) - x).abs();
            da.total_cmp(&db)
        })
        .unwrap_or(0)
}

/// Clear road ahead along a line that keeps `x_at(distance)`: how far to
/// the first obstacle on it, and that obstacle.
fn clear_along(
    car: &Car,
    hh: f32,
    hw: f32,
    obstacles: &[Obstacle],
    x_at: impl Fn(f32) -> f32,
) -> (f32, Option<Obstacle>) {
    let mut best = (HORIZON, None);
    for o in obstacles {
        let gap = o.distance - o.half.y - (car.distance + hh);
        if o.distance + o.half.y < car.distance - hh || gap > HORIZON {
            continue;
        }
        if (o.x - x_at(o.distance)).abs() < o.half.x + hw + MARGIN && gap < best.0 {
            best = (gap.max(0.0), Some(*o));
        }
    }
    best
}

/// The autopilot's controls for this frame.
pub fn decide(
    car: &Car,
    road: &Road,
    obstacles: &[Obstacle],
    cells: u32,
    charged: bool,
    t: &DriverTuning,
) -> Decision {
    let (hw, hh) = Car::half_size(t);
    let ahead = car.distance + LOOK;
    let here = nearest_lane(road, ahead, car.x);
    let (first, last) = road.branch_lanes(car.distance, nearest_lane(road, car.distance, car.x));
    let in_branch = |lane: u32| {
        road.profile(car.distance)
            .median
            .is_none_or(|_| (first..=last).contains(&lane))
    };
    let lanes = road.lanes(ahead).max(1);
    let lane_clear = |lane: u32| {
        clear_along(car, hh, hw, obstacles, |d| {
            road.lane_x(d, lane.min(road.lanes(d).max(1) - 1))
        })
    };
    // Every lane of its branch, nearest first: a lane further over is worth
    // it only if each lane on the way is clear long enough to cross.
    let mut choice = (here, lane_clear(here));
    let mut order: Vec<u32> = (0..lanes).filter(|&l| l != here && in_branch(l)).collect();
    order.sort_by_key(|&l| l.abs_diff(here));
    for lane in order {
        let steps = lane.abs_diff(here);
        let c = lane_clear(lane);
        let mut value = c.0;
        // Getting there crosses the gap beside it: it must be clear too.
        let next = if lane > here { here + 1 } else { here - 1 };
        let between = clear_along(car, hh, hw, obstacles, |_| {
            (car.x + road.lane_x(ahead, next)) / 2.0
        });
        value = value.min(between.0 + LOOK * steps as f32);
        let mut m = next;
        let mut k = 1;
        while m != lane {
            let passing = lane_clear(m).0;
            if passing < LOOK * k as f32 + STICK {
                value = value.min(passing);
            }
            m = if lane > here { m + 1 } else { m - 1 };
            k += 1;
        }
        if value > choice.1.0 + STICK + 10.0 * (steps - 1) as f32 {
            choice = (lane, (value, c.1));
        }
    }
    let (lane, (clear, _)) = choice;
    let mut target = road.lane_x(ahead, lane);

    // Shave a steady car in the next lane, if fast enough to count.
    let mut shaving = None;
    if car.speed >= t.shave.min_speed {
        let shaveable = obstacles.iter().find(|o| {
            let lead = o.distance - car.distance;
            o.steady
                && !o.deadly
                && (-o.half.y..SHAVE_REACH).contains(&lead)
                && ((o.x - target).abs() - road.lane_width()).abs() < 6.0
        });
        if let Some(o) = shaveable {
            let side = (target - o.x).signum();
            let x = o.x + side * (o.half.x + hw + SHAVE_GAP);
            let line = clear_along(car, hh, hw, obstacles, |_| x);
            let no_other = line
                .1
                .is_none_or(|b| b.distance == o.distance && b.x == o.x);
            if no_other || line.0 > SHAVE_REACH {
                target = x;
                shaving = Some(*o);
            }
        }
    }

    // Steer for the target, letting go early enough to stop on it.
    let dx = target - car.x;
    let stop = car.vx * car.vx / (2.0 * t.kestrel.steer_settle) + 0.5;
    let steer = if dx > stop.max(1.0) && car.vx >= 0.0 || dx > 1.0 && car.vx < 0.0 {
        1
    } else if dx < -stop.max(1.0) && car.vx <= 0.0 || dx < -1.0 && car.vx > 0.0 {
        -1
    } else {
        0
    };

    // Speed: flat out, unless closing on something in its own line. The
    // car it is Shaving doesn't count once the Kestrel is clear beside it:
    // the Shave's gap is inside the margin it keeps from everything else.
    let ahead_of: Vec<Obstacle> = obstacles
        .iter()
        .filter(|o| {
            shaving
                .is_none_or(|s| **o != s || (car.x - o.x).abs() < o.half.x + hw + SHAVE_GAP / 2.0)
        })
        .copied()
        .collect();
    let (gap, front) = clear_along(car, hh, hw, &ahead_of, |_| car.x);
    let mut gas = true;
    let mut brake = false;
    let mut boost = false;
    if let Some(o) = front {
        let closing = car.speed - o.speed;
        let safe = t.contact.crash_closing_speed - SAFE_CLOSING;
        let room = (closing * closing - safe * safe).max(0.0) / (2.0 * t.kestrel.brake) + 24.0;
        if o.deadly && gap < 90.0 && clear < 90.0 && !charged && cells > 0 {
            boost = true;
        } else if !charged && (o.deadly || closing > safe) && gap < room + 40.0 {
            brake = gap < room;
            gas = false;
        }
    }
    Decision {
        wants: Wants {
            steer,
            gas,
            brake,
            charged,
        },
        boost,
    }
}

/// The autopilot's controls this frame, when it drives.
#[derive(Resource, Clone, Copy, Debug, Default)]
pub struct AutoWants(pub Option<Decision>);

/// Reads the road and decides, before Boost and the Kestrel use it. It
/// drives Attract Mode's demo, and `?autopilot` with debug keys on.
pub(super) fn drive(
    tuning: Res<Tuning>,
    demo: Option<Res<Demo>>,
    road: Res<Road>,
    boost: Res<Boost>,
    kestrel: Single<&Kestrel>,
    cars: Query<(&Vehicle, &RoadPos)>,
    cones: Query<(&Cone, &RoadPos)>,
    hazards: Query<(&RoadPos, &Hitbox), Or<(With<Snarl>, With<Spark>)>>,
    roots: Query<&RoadPos, With<Root>>,
    arcs: Query<(&Arc, &RoadPos)>,
    mut auto: ResMut<AutoWants>,
) {
    let t = &tuning.driver;
    if demo.is_none() && !(tuning.debug_keys && t.debug_autopilot) {
        auto.0 = None;
        return;
    }
    let mut obstacles: Vec<Obstacle> = cars
        .iter()
        .flat_map(|(v, pos)| Obstacle::of_vehicle(v, pos.x, &road))
        .collect();
    obstacles.extend(
        cones
            .iter()
            .filter(|(c, _)| !c.knocked)
            .map(|(_, pos)| Obstacle::standing(pos.distance, pos.x, 3.0)),
    );
    // The Static: whatever stands on the road, Roots before they burst
    // too, and Arcs that would be live as it passes.
    obstacles.extend(
        hazards
            .iter()
            .map(|(pos, hit)| Obstacle::deadly(pos.distance, pos.x, hit.size)),
    );
    obstacles.extend(
        roots
            .iter()
            .map(|pos| Obstacle::deadly(pos.distance, pos.x, Vec2::splat(ROOT_SIZE))),
    );
    for nose in road.fork_points() {
        let p = road.profile(nose + 1.0);
        if let Some((a, b)) = p.median {
            obstacles.push(Obstacle::standing(nose, (a + b) / 2.0, 4.0));
        }
    }
    let car = &kestrel.0;
    let mut decision = decide(
        car,
        &road,
        &obstacles,
        boost.full_cells(),
        boost.is_charged(),
        t,
    );
    // Arcs: time the gap. The nearest one ahead that matters decides.
    let (_, hh) = Car::half_size(t);
    let next_arc = arcs
        .iter()
        .map(|(arc, pos)| (pos.distance - car.distance, arc.clock))
        .filter(|&(ahead, _)| ahead > -hh - 2.0 && ahead < ARC_LOOK)
        .min_by(|a, b| a.0.total_cmp(&b.0));
    if let Some((ahead, clock)) = next_arc
        && !boost.is_charged()
    {
        match arc_plan(car, ahead, clock, t) {
            Some(true) => {
                decision.wants.gas = false;
                decision.wants.brake = true;
            }
            Some(false) => {
                decision.wants.gas = true;
                decision.wants.brake = false;
                decision.boost |= boost.full_cells() > 0;
            }
            None => {}
        }
    }
    auto.0 = Some(decision);
}

#[cfg(test)]
mod tests {
    use super::*;

    fn road() -> Road {
        let t = DriverTuning::default();
        Road::parse(
            "(finish: 9000.0, sections: [(length: 10000.0, lanes: 3)])",
            t.road.lane_width,
            t.road.min_taper,
        )
        .unwrap()
    }

    fn car_at(x: f32, speed: f32) -> Car {
        Car {
            distance: 100.0,
            x,
            vx: 0.0,
            speed,
            screen_y: 0.0,
        }
    }

    fn hauler(distance: f32, x: f32) -> Obstacle {
        Obstacle {
            distance,
            x,
            half: Vec2::new(5.0, 16.0),
            speed: 80.0,
            steady: false,
            deadly: false,
        }
    }

    #[test]
    fn on_an_empty_road_it_holds_its_lane_flat_out() {
        let t = DriverTuning::default();
        let r = road();
        let d = decide(&car_at(r.lane_x(100.0, 1), 140.0), &r, &[], 1, false, &t);
        assert_eq!(d.wants.steer, 0);
        assert!(d.wants.gas && !d.wants.brake && !d.boost);
    }

    #[test]
    fn it_changes_lane_round_a_car_ahead() {
        let t = DriverTuning::default();
        let r = road();
        let x = r.lane_x(100.0, 1);
        let d = decide(&car_at(x, 200.0), &r, &[hauler(300.0, x)], 1, false, &t);
        assert_ne!(d.wants.steer, 0);
    }

    #[test]
    fn boxed_in_it_brakes_before_closing_too_fast() {
        let t = DriverTuning::default();
        let r = road();
        let wall: Vec<Obstacle> = (0..3).map(|l| hauler(170.0, r.lane_x(170.0, l))).collect();
        let d = decide(&car_at(r.lane_x(100.0, 1), 220.0), &r, &wall, 0, false, &t);
        assert!(d.wants.brake);
    }

    #[test]
    fn it_aims_to_shave_a_steady_car_in_the_next_lane() {
        let t = DriverTuning::default();
        let r = road();
        let x = r.lane_x(100.0, 1);
        let mut o = hauler(150.0, r.lane_x(150.0, 2));
        o.steady = true;
        let d = decide(&car_at(x, 220.0), &r, &[o], 0, false, &t);
        assert_eq!(d.wants.steer, 1, "toward it");
    }

    #[test]
    fn it_boosts_only_through_something_deadly_it_cannot_go_round() {
        let t = DriverTuning::default();
        let r = road();
        let mut wall: Vec<Obstacle> = (0..3).map(|l| hauler(170.0, r.lane_x(170.0, l))).collect();
        for o in &mut wall {
            o.deadly = true;
            o.speed = 0.0;
        }
        let d = decide(&car_at(r.lane_x(100.0, 1), 220.0), &r, &wall, 1, false, &t);
        assert!(d.boost);
        let d = decide(
            &car_at(r.lane_x(100.0, 1), 220.0),
            &r,
            &wall[..1],
            1,
            false,
            &t,
        );
        assert!(!d.boost, "a lane is open");
    }

    #[test]
    fn it_crosses_two_lanes_to_the_one_a_snarl_leaves_open() {
        let t = DriverTuning::default();
        let r = road();
        let snarl = Obstacle::deadly(
            300.0,
            (r.lane_x(300.0, 1) + r.lane_x(300.0, 2)) / 2.0,
            Vec2::new(44.0, 12.0),
        );
        let d = decide(
            &car_at(r.lane_x(100.0, 2), 220.0),
            &r,
            &[snarl],
            0,
            false,
            &t,
        );
        assert_eq!(d.wants.steer, -1, "toward lane 0");
    }

    #[test]
    fn it_times_an_arc_flat_out_or_braking() {
        let t = DriverTuning::default();
        let a = &t.enemies.arc;
        let car = car_at(0.0, 220.0);
        // Resting all the way: flat out is fine.
        let rest = a.warn_seconds + a.live_seconds;
        assert_eq!(arc_plan(&car, 40.0, rest, &t), None);
        // Still live as it would get there flat out, dark by the time it
        // would braking: brake.
        let reach = 100.0 / 220.0;
        let clock = a.warn_seconds + a.live_seconds - reach - 0.02;
        assert_eq!(arc_plan(&car, 100.0, clock, &t), Some(true));
    }
}
