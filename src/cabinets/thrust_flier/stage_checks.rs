//! The Stage tests for The Flue and The Sink (docs/cabinets/2-thrust-flier.md,
//! "Stage files"): fair passages, Pads close enough together, air above
//! every Pad, a route that takes 2:00–2:30, and the Miners, Power-ups and
//! points the doc gives each Stage. A cavern edit that breaks one fails
//! `cargo test` rather than a playtest.

use bevy::math::Vec2;

use super::autopilot::landing_pad;
use super::cavern::{Cavern, PadKind, TILE};
use super::miners::{enemy_score, miner_count, perfect_stage};
use super::power_ups::{KIND_PREFIX, PowerUp};
use super::tuning::ThrustFlierTuning;
use super::{PACE_SPEED, designed_seconds, stage_cavern};

/// Passage widths in tiles: the route, and side passages to Miners and
/// Power-ups.
const ROUTE_WIDTH: i32 = 5;
const SIDE_WIDTH: i32 = 4;
/// Pads on the route are at most this far apart at the reference pace.
const MAX_PAD_SECONDS: f32 = 25.0;
/// Air over every Pad top: room for the Wren standing on it (16 px tall).
const AIR_OVER_PADS: i32 = 3;
/// Clear air around every route point that isn't a landing: the Wren's
/// hitbox and some.
const ROOM_AROUND_POINTS: f32 = 10.0;
/// A Power-up this close to the route is on it.
const ON_ROUTE: f32 = 12.0;

/// The Static the Stage files may place, by Stage.
const STATIC_BOTH: &[&str] = &["bloom", "pulse_bloom", "drifter", "spitter", "veil"];
const STATIC_STAGE_2: &[&str] = &["crusher", "shale"];

fn stages() -> [(&'static str, Cavern); 2] {
    [("The Flue", stage_cavern(0)), ("The Sink", stage_cavern(1))]
}

fn t() -> ThrustFlierTuning {
    ThrustFlierTuning::default()
}

/// The air run through a tile across and up-down, whichever is narrower,
/// in tiles: a passage's width wherever it runs.
fn width_at(cavern: &Cavern, col: i32, row: i32) -> i32 {
    let air = |c: i32, r: i32| !cavern.tile(c, r).solid();
    if !air(col, row) {
        return 0;
    }
    let run = |dc: i32, dr: i32| {
        let mut n = 0;
        while air(col + dc * (n + 1), row + dr * (n + 1)) {
            n += 1;
        }
        n
    };
    (1 + run(-1, 0) + run(1, 0)).min(1 + run(0, -1) + run(0, 1))
}

/// Whether the route's leg from point `i` to point `i + 1` is on a side
/// passage.
fn on_side_passage(cavern: &Cavern, i: usize) -> bool {
    cavern.side_passages.iter().any(|&(a, b)| a <= i && i < b)
}

/// Indices of the route points that are landings.
fn landings(cavern: &Cavern) -> Vec<usize> {
    (0..cavern.route.len())
        .filter(|&i| landing_pad(cavern, cavern.route[i]).is_some())
        .collect()
}

/// Distance along the route to each point.
fn along(cavern: &Cavern) -> Vec<f32> {
    let mut d = vec![0.0];
    for w in cavern.route.windows(2) {
        d.push(d.last().unwrap() + w[0].distance(w[1]));
    }
    d
}

/// The nearest route leg to a point: (leg index, distance, distance along
/// the route).
fn nearest_leg(cavern: &Cavern, p: Vec2) -> (usize, f32, f32) {
    let d = along(cavern);
    (0..cavern.route.len() - 1)
        .map(|i| {
            let (a, b) = (cavern.route[i], cavern.route[i + 1]);
            let ab = b - a;
            let t = ((p - a).dot(ab) / ab.length_squared().max(1e-6)).clamp(0.0, 1.0);
            let q = a + ab * t;
            (i, p.distance(q), d[i] + ab.length() * t)
        })
        .min_by(|x, y| x.1.total_cmp(&y.1))
        .unwrap()
}

#[test]
fn every_passage_on_the_route_is_wide_enough() {
    for (name, cavern) in stages() {
        for i in 0..cavern.route.len() - 1 {
            let need = if on_side_passage(&cavern, i) {
                SIDE_WIDTH
            } else {
                ROUTE_WIDTH
            };
            let (a, b) = (cavern.route[i], cavern.route[i + 1]);
            let steps = (a.distance(b) / 2.0).ceil().max(1.0) as usize;
            for s in 0..=steps {
                let p = a.lerp(b, s as f32 / steps as f32);
                let (col, row) = cavern.tile_of(p);
                let w = width_at(&cavern, col, row);
                assert!(
                    w >= need,
                    "{name}: leg {i} passes column {col}, row {row}, {w} tiles wide (needs {need})"
                );
            }
        }
    }
}

#[test]
fn every_route_point_has_room_for_the_wren() {
    let t = t();
    for (name, cavern) in stages() {
        for (i, &p) in cavern.route.iter().enumerate() {
            if landing_pad(&cavern, p).is_some() {
                continue;
            }
            assert!(
                cavern.touch(p, ROOM_AROUND_POINTS).is_none(),
                "{name}: route point {i} is within {ROOM_AROUND_POINTS} px of rock"
            );
            assert!(ROOM_AROUND_POINTS > t.wren.hitbox_radius);
        }
    }
}

#[test]
fn pads_on_the_route_are_at_most_25_seconds_apart() {
    for (name, cavern) in stages() {
        let d = along(&cavern);
        let lands = landings(&cavern);
        assert_eq!(lands[0], 0, "{name}: the route starts on the Launch Pad");
        for w in lands.windows(2) {
            let seconds = (d[w[1]] - d[w[0]]) / PACE_SPEED;
            assert!(
                seconds <= MAX_PAD_SECONDS,
                "{name}: {seconds:.1} s between route points {} and {}",
                w[0],
                w[1]
            );
        }
    }
}

#[test]
fn every_pad_top_has_air_above_it_and_the_route_lands_on_it() {
    for (name, cavern) in stages() {
        let landed: Vec<usize> = landings(&cavern)
            .iter()
            .filter_map(|&i| landing_pad(&cavern, cavern.route[i]))
            .collect();
        for (i, pad) in cavern.pads.iter().enumerate() {
            let (left, row) = cavern.tile_of(Vec2::new(pad.left + 1.0, pad.top - 1.0));
            for col in left..left + 4 {
                for r in row - AIR_OVER_PADS..row {
                    assert!(
                        !cavern.tile(col, r).solid(),
                        "{name}: Pad {i} has rock over it at column {col}, row {r}"
                    );
                }
            }
            assert!(
                landed.contains(&i),
                "{name}: the route never lands on Pad {i}"
            );
        }
        assert_eq!(
            landed.last(),
            Some(&cavern.exit_pad()),
            "{name}: the route ends on the Exit Pad"
        );
    }
}

#[test]
fn each_stage_takes_two_to_two_and_a_half_minutes() {
    for (name, cavern) in stages() {
        let seconds = designed_seconds(&cavern);
        assert!((120.0..=150.0).contains(&seconds), "{name}: {seconds:.1} s");
    }
}

#[test]
fn the_flue_climbs_and_the_sink_descends() {
    let [(_, flue), (_, sink)] = stages();
    let rise = |c: &Cavern| c.pads[c.exit_pad()].top - c.pads[c.launch_pad()].top;
    assert!(rise(&flue) > 0.8 * flue.height(), "{}", rise(&flue));
    assert!(-rise(&sink) > 0.8 * sink.height(), "{}", rise(&sink));
    // Both are one screen wide and much taller than the screen.
    for c in [flue, sink] {
        assert!(c.height() > 8.0 * 240.0, "{}", c.height());
        assert_eq!(c.rows() as f32 * TILE, c.height());
    }
}

#[test]
fn miners_and_pads_follow_the_doc() {
    for ((name, cavern), miners) in stages().into_iter().zip([5, 6]) {
        assert_eq!(miner_count(&cavern), miners, "{name}");
        let between = cavern
            .pads
            .iter()
            .filter(|p| p.kind == PadKind::Plain)
            .count();
        assert!((6..=7).contains(&between), "{name}: {between} Pads between");
        // About half the Miners wait on the main way; the rest are up side
        // passages or off to the side of it.
        let on_side = landings(&cavern)
            .into_iter()
            .filter(|&i| i > 0 && on_side_passage(&cavern, i - 1))
            .count();
        assert!(on_side >= 1, "{name}: no Miner up a side passage");
    }
}

#[test]
fn power_ups_follow_the_doc_and_lie_on_the_route() {
    for ((name, cavern), order) in stages().into_iter().zip(["TSF", "FST"]) {
        let mut found: Vec<(f32, char, bool)> = cavern
            .spawns
            .iter()
            .filter(|s| s.kind.starts_with(KIND_PREFIX))
            .map(|s| {
                let p = PowerUp::from_kind(&s.kind)
                    .unwrap_or_else(|| panic!("{name}: unknown {}", s.kind));
                let at = cavern.corner(s.at.0, s.at.1);
                let (leg, off, d) = nearest_leg(&cavern, at);
                assert!(
                    off <= ON_ROUTE,
                    "{name}: {} is {off:.0} px off the route",
                    s.kind
                );
                (d, p.letter(), on_side_passage(&cavern, leg))
            })
            .collect();
        found.sort_by(|a, b| a.0.total_cmp(&b.0));
        let letters: String = found.iter().map(|f| f.1).collect();
        assert_eq!(letters, order, "{name}");
        let side = found.iter().filter(|f| f.2).count();
        assert_eq!(side, 1, "{name}: one Power-up on a side passage");
    }
}

#[test]
fn spawns_use_the_statics_kinds_for_their_stage() {
    for (stage, (name, cavern)) in stages().into_iter().enumerate() {
        for s in &cavern.spawns {
            let kind = s.kind.as_str();
            let known = kind.starts_with(KIND_PREFIX)
                || STATIC_BOTH.contains(&kind)
                || (stage == 1 && STATIC_STAGE_2.contains(&kind));
            assert!(known, "{name}: {kind} at {:?}", s.at);
            let (col, row) = (s.at.0, s.at.1);
            assert!(
                (0.0..=40.0).contains(&col) && row >= 0.0 && row <= cavern.rows() as f32,
                "{name}: {kind} outside the cavern at {:?}",
                s.at
            );
        }
        // Every kind of the Static the doc gives the Stage is there.
        let kinds: &[&str] = if stage == 0 {
            STATIC_BOTH
        } else {
            &[STATIC_BOTH, STATIC_STAGE_2].concat()
        };
        for kind in kinds {
            assert!(
                cavern.spawns.iter().any(|s| s.kind == *kind),
                "{name}: no {kind}"
            );
        }
    }
}

/// The balance test: a perfect run of each Stage comes to the doc's total
/// (about 30,000 for The Flue and 31,000 for The Sink), so the extra lives
/// land where DESIGN.md wants them.
#[test]
fn a_perfect_stage_comes_to_the_docs_total() {
    let t = t();
    for ((name, cavern), want) in stages().into_iter().zip([30_000.0, 31_000.0]) {
        let total = perfect_stage(&cavern, &t) as f32;
        assert!(
            (total - want).abs() <= want * 0.05,
            "{name}: a perfect Stage is {total}, the doc says about {want}"
        );
        let enemies: u64 = cavern
            .spawns
            .iter()
            .filter_map(|s| enemy_score(&s.kind, &t))
            .sum();
        assert!(enemies > 0, "{name}");
    }
}
