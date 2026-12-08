//! The Stage tests (docs/cabinets/2-driver.md, "Stage files"): both Stages
//! held to the doc's timing, Relays, road rules, fuel and pickups, and
//! driven start to finish by the autopilot. They read the Stage files as
//! data, so they hold for spawns whose systems come in later slices too.

use super::road::{Kind as SectionKind, RoadSpawn};
use super::tests::{Log, app_on, car, seconds};
use super::*;

const STAGES: [&str; 2] = ["Stage 1 (The Salt)", "Stage 2 (The Spire Road)"];

/// The kinds of the Static, as Stage files name them.
const THE_STATIC: [&str; 6] = ["hound", "sower", "spark", "arc", "root", "snarl"];

/// Rounding room for distances written as whole seconds, s.
const EPSILON: f32 = 0.01;

fn roads() -> Vec<(&'static str, Road, Tuning)> {
    let t = Tuning::default();
    (0..2)
        .map(|s| (STAGES[s], stage_road(s, &t), t.clone()))
        .collect()
}

fn of_kind<'a>(road: &'a Road, kind: &'a str) -> impl Iterator<Item = &'a RoadSpawn> {
    road.spawns.iter().filter(move |s| s.kind == kind)
}

fn param(spawn: &RoadSpawn, key: &str, default: f32) -> f32 {
    spawn
        .params
        .get(&ron::Value::String(key.into()))
        .and_then(|v| v.clone().into_rust::<f32>().ok())
        .unwrap_or(default)
}

/// Seconds to a distance at the reference speed.
fn at_reference(distance: f32, t: &Tuning) -> f32 {
    distance / t.driver.road.reference_speed
}

#[test]
fn relays_are_at_most_30_seconds_apart() {
    for (name, road, t) in roads() {
        let mut points = vec![0.0];
        points.extend(road.relays.iter().copied());
        points.push(road.finish);
        for pair in points.windows(2) {
            let gap = at_reference(pair[1] - pair[0], &t);
            assert!(
                gap <= 30.0 + EPSILON,
                "{name}: {gap:.1} s from {} to {}",
                pair[0],
                pair[1]
            );
        }
    }
}

#[test]
fn every_lane_change_tapers_over_160_px_or_more() {
    for (name, road, t) in roads() {
        assert!(t.driver.road.min_taper >= 160.0);
        assert!(road.max_slope() <= t.driver.road.max_slope, "{name}");
        // A taper runs over the start of the section it leads into, so a
        // section that changes the lane count must be at least that long.
        let mut previous = None;
        let mut start = 0.0;
        let mut d = 0.0;
        while d < road.finish {
            let section = road.section_at(d);
            let lanes = section.lanes;
            if previous.is_some_and(|p| p != lanes) {
                assert!(
                    section.length >= t.driver.road.min_taper,
                    "{name}: the section at {start} is shorter than its taper"
                );
            }
            previous = Some(lanes);
            start = d;
            d += section.length;
        }
    }
}

#[test]
fn the_first_three_seconds_are_clear_of_the_static() {
    for (name, road, t) in roads() {
        let clear = 3.0 * t.driver.road.reference_speed;
        for s in &road.spawns {
            assert!(
                !(THE_STATIC.contains(&s.kind.as_str()) && s.at < clear),
                "{name}: a {} at {}",
                s.kind,
                s.at
            );
        }
    }
}

/// Every spawn's lane is on the road where it stands, and every kind is
/// one the Stage files know.
#[test]
fn every_spawn_is_a_known_kind_on_a_real_lane() {
    let known = [
        "runabout",
        "hauler",
        "swerver",
        "fuel_can",
        "boost_cell",
        "power_up:G",
        "power_up:C",
        "power_up:S",
    ];
    for (name, road, _) in roads() {
        for s in &road.spawns {
            assert!(
                known.contains(&s.kind.as_str()) || THE_STATIC.contains(&s.kind.as_str()),
                "{name}: unknown kind {:?}",
                s.kind
            );
            let span = if s.kind == "snarl" {
                param(s, "lanes", 1.0) as u32
            } else {
                1
            };
            assert!(
                s.lane + span <= road.lanes(s.at),
                "{name}: a {} at {} in lane {} of {}",
                s.kind,
                s.at,
                s.lane,
                road.lanes(s.at)
            );
        }
    }
}

/// The road's lanes blocked for good (Snarls and Roots) between two
/// distances, as a bitmask.
fn blocked(road: &Road, from: f32, to: f32) -> u32 {
    let mut mask = 0;
    for s in &road.spawns {
        let (half, span) = match s.kind.as_str() {
            "root" => (12.0, 1),
            "snarl" => (8.0, param(s, "lanes", 1.0) as u32),
            _ => continue,
        };
        if s.at + half >= from && s.at - half <= to {
            for lane in s.lane..s.lane + span {
                mask |= 1 << lane;
            }
        }
    }
    mask
}

#[test]
fn there_is_always_a_way_through_without_boost() {
    for (name, road, t) in roads() {
        let (_, hh) = drive::Car::half_size(&t.driver);
        // Snarls and Roots: wherever one stands, some lane within the
        // Kestrel's length either side is free of them all.
        for s in road
            .spawns
            .iter()
            .filter(|s| s.kind == "root" || s.kind == "snarl")
        {
            let lanes = road.lanes(s.at);
            let all = (1u32 << lanes) - 1;
            let mask = blocked(&road, s.at - 2.0 * hh, s.at + 2.0 * hh);
            assert_ne!(mask & all, all, "{name}: every lane is shut at {}", s.at);
        }
        // Arcs: the beam is dark long enough to drive under at the
        // reference speed, the Kestrel's length and the beam's included.
        let arc = &t.driver.enemies.arc;
        let dark = arc.period_seconds - arc.live_seconds - arc.warn_seconds;
        let crossing = (2.0 * hh + 4.0) / t.driver.road.reference_speed;
        assert!(dark > 2.0 * crossing, "{name}: an Arc's gap is too short");
        // A pair of Arcs stands on a section with nothing that shuts lanes
        // near it, so timing the gap is the only thing asked.
        for a in of_kind(&road, "arc") {
            assert_eq!(
                blocked(&road, a.at - 200.0, a.at + 200.0),
                0,
                "{name}: an Arc at {} beside a Root or Snarl",
                a.at
            );
        }
    }
}

/// The tank at the finish, driving the Stage at the reference speed and
/// taking the cans at `cans`. `None` if it ran dry on the way.
fn fuel_walk(road: &Road, cans: &[f32], t: &Tuning) -> (f32, Option<f32>) {
    let f = &t.driver.fuel;
    let dt = 1.0 / 60.0;
    let (mut tank, mut d, mut dry_at) = (f.tank, 0.0, None);
    let mut next = 0;
    while d < road.finish {
        let speed = if tank > 0.0 {
            t.driver.road.reference_speed
        } else {
            dry_at.get_or_insert(d);
            f.empty_speed
        };
        d += speed * dt;
        tank = (tank - f.burn * dt).max(0.0);
        while next < cans.len() && cans[next] <= d {
            tank = (tank + f.can).min(f.tank);
            next += 1;
        }
    }
    (tank, dry_at)
}

#[test]
fn fuel_holds_out_with_every_can_and_not_with_the_safe_one_alone() {
    for (name, road, t) in roads() {
        let cans: Vec<f32> = of_kind(&road, "fuel_can").map(|s| s.at).collect();
        assert_eq!(cans.len(), 3, "{name}: three cans");
        // 0:40 on the open road, 1:15 between Sparks, 1:50 on the harder
        // branch or in the gauntlet, each within 2 s.
        for (at, want) in cans.iter().zip([40.0, 75.0, 110.0]) {
            let s = at_reference(*at, &t);
            assert!((s - want).abs() <= 2.0, "{name}: a can at {s:.1} s");
        }
        let (left, dry) = fuel_walk(&road, &cans, &t);
        assert!(dry.is_none(), "{name}: dry at {dry:?} with every can");
        assert!(left >= 20.0, "{name}: {left:.1} left with every can");
        let (_, dry) = fuel_walk(&road, &cans[..1], &t);
        assert!(dry.is_some(), "{name}: the safe can alone is enough");
    }
}

/// Whether a lane at a distance is on a fork's left branch, the harder one
/// in both Stages.
fn on_left_branch(road: &Road, distance: f32, lane: u32) -> bool {
    match road.section_at(distance).kind {
        SectionKind::Fork { left, .. } => lane < left,
        _ => false,
    }
}

#[test]
fn pickups_and_power_ups_match_the_doc() {
    let want = [(2, ["G", "S", "C"]), (3, ["S", "C", "G"])];
    for ((name, road, _), (cells, order)) in roads().into_iter().zip(want) {
        assert_eq!(of_kind(&road, "boost_cell").count(), cells, "{name}: cells");
        let power_ups: Vec<&RoadSpawn> = road
            .spawns
            .iter()
            .filter(|s| s.kind.starts_with("power_up:"))
            .collect();
        let letters: Vec<&str> = power_ups.iter().map(|s| &s.kind[9..]).collect();
        assert_eq!(letters, order, "{name}: the Power-ups' order");
        let on_branch = power_ups
            .iter()
            .filter(|s| on_left_branch(&road, s.at, s.lane))
            .count();
        assert_eq!(on_branch, 1, "{name}: one Power-up on the harder branch");
        assert!(
            of_kind(&road, "fuel_can")
                .chain(of_kind(&road, "boost_cell"))
                .any(|s| on_left_branch(&road, s.at, s.lane)),
            "{name}: the harder branch pays"
        );
    }
}

/// The perfect Stage's score from the Stage file and tuning: every car
/// Shaved at the top of the chain, every car of the Static wrecked and
/// every standing one smashed. Reported, not yet held to the 26,000-34,000
/// band (2-driver.md, "Scoring").
#[test]
fn the_balance_figure_is_reported() {
    for (name, road, t) in roads() {
        let s = &t.driver.score;
        let e = &t.driver.enemies;
        let chain = u64::from(t.driver.shave.max_chain);
        let mut total = (road.finish / 100.0) as u64 * s.per_100px;
        total += s.stage_clear + s.no_miss;
        let cans: Vec<f32> = of_kind(&road, "fuel_can").map(|c| c.at).collect();
        total += fuel_walk(&road, &cans, &t).0 as u64 * s.fuel_per_unit;
        for spawn in &road.spawns {
            total += match spawn.kind.as_str() {
                "runabout" | "swerver" => s.shave * chain,
                "hauler" => 2 * s.shave * chain,
                "hound" => e.hound.score,
                "sower" => e.sower.score,
                "root" => e.root.score,
                "snarl" => e.snarl.score,
                _ => 0,
            };
        }
        eprintln!("{name}: a perfect Stage scores about {total}");
        assert!(total > 0);
    }
}

/// Drives a Stage under the autopilot until it clears or `limit` seconds
/// pass. Returns the seconds taken, the lives lost and the score.
fn autopilot_run(stage: usize, limit: f32) -> (f32, usize, u64) {
    let t = Tuning::default();
    let mut app = app_on(Some(stage_road(stage, &t)));
    {
        let mut tuning = app.world_mut().resource_mut::<Tuning>();
        tuning.debug_keys = true;
        tuning.driver.debug_autopilot = true;
    }
    let mut elapsed = 0.0;
    let mut lost = 0;
    let mut trail = std::collections::VecDeque::new();
    while elapsed < limit && app.world().resource::<Log>().cleared == 0 {
        seconds(&mut app, 1.0 / 60.0);
        elapsed += 1.0 / 60.0;
        let now = app.world().resource::<Log>().lost;
        if now > lost {
            lost = now;
            for c in &trail {
                let c: &drive::Car = c;
                eprintln!("  {:.0} x {:.1} v {:.0}", c.distance, c.x, c.speed);
            }
            eprintln!("{}: a life lost", STAGES[stage]);
        }
        trail.push_back(car(&mut app));
        if trail.len() > 8 {
            trail.pop_front();
        }
    }
    let log = app.world().resource::<Log>();
    (elapsed, log.lost, log.score)
}

#[test]
fn the_autopilot_drives_both_stages_without_losing_a_life() {
    for (stage, name) in STAGES.iter().enumerate() {
        let (time, lost, score) = autopilot_run(stage, 240.0);
        eprintln!("{name}: {time} s, {lost} lost, {score} points");
        assert_eq!(lost, 0, "{name}");
        assert!(time < 240.0, "{name}: never finished");
    }
}
