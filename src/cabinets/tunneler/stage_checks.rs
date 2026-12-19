//! The checks over Cabinet 3's Stage files (`docs/cabinets/retired/3-tunneler.md`,
//! "Stage checks"), and the score a perfect Stage makes ("Scoring").

use std::collections::VecDeque;

use bevy::math::IVec2;

use super::autopilot::{Played, play_field};
use super::field::{COLS, EnemyKind, Exit, Field, PowerUpKind, ROWS, STEPS, Tile, manhattan};
use super::tuning::TunnelerTuning;
use super::underground::Underground;

fn fields(stage: usize) -> Vec<Field> {
    super::stage(stage)
        .fields
        .iter()
        .map(|spec| Field::parse(spec).unwrap_or_else(|e| panic!("Stage {}: {e}", stage + 1)))
        .collect()
}

/// "Stage 1 Field 2" for messages.
fn name(stage: usize, field: usize) -> String {
    format!("Field {}-{}", stage + 1, field + 1)
}

/// One row of the doc's Stage tables.
struct Beat {
    cores: u32,
    /// Creeps, Seepers, Augers, Sleepers.
    enemies: [usize; 4],
    struts: usize,
    power_up: Option<PowerUpKind>,
    par: f32,
}

const fn beat(
    cores: u32,
    enemies: [usize; 4],
    struts: usize,
    power_up: Option<PowerUpKind>,
    par: f32,
) -> Beat {
    Beat {
        cores,
        enemies,
        struts,
        power_up,
        par,
    }
}

/// The doc's "Stage 1: The Spoil" and "Stage 2: The Roots" tables.
const BEATS: [[Beat; 3]; 2] = {
    use PowerUpKind::{Drill, Props, Ward};
    [
        [
            beat(6, [3, 0, 0, 0], 3, Some(Drill), 40.0),
            beat(6, [2, 2, 0, 0], 3, Some(Props), 45.0),
            beat(7, [2, 1, 1, 0], 3, Some(Ward), 45.0),
        ],
        [
            beat(7, [2, 0, 0, 3], 3, Some(Drill), 45.0),
            beat(8, [1, 2, 1, 2], 4, None, 45.0),
            beat(8, [2, 1, 2, 2], 4, None, 50.0),
        ],
    ]
};

const KINDS: [EnemyKind; 4] = [
    EnemyKind::Creep,
    EnemyKind::Seeper,
    EnemyKind::Auger,
    EnemyKind::Sleeper,
];

fn power_ups(f: &Field) -> Vec<PowerUpKind> {
    Field::cells()
        .filter_map(|at| match f.tile(at) {
            Tile::PowerUp(kind) => Some(kind),
            _ => None,
        })
        .collect()
}

/// Every tile reachable from the entry through tiles that aren't bedrock.
fn reachable(f: &Field) -> Vec<bool> {
    let index = |at: IVec2| (at.y * COLS + at.x) as usize;
    let mut seen = vec![false; (COLS * ROWS) as usize];
    let mut queue = VecDeque::from([f.entry]);
    seen[index(f.entry)] = true;
    while let Some(at) = queue.pop_front() {
        for step in STEPS {
            let next = at + step;
            if Field::in_bounds(next) && !seen[index(next)] && f.tile(next) != Tile::Bedrock {
                seen[index(next)] = true;
                queue.push_back(next);
            }
        }
    }
    seen
}

#[test]
fn each_stage_has_three_fields_that_parse() {
    for stage in 0..2 {
        assert_eq!(fields(stage).len(), 3, "Stage {}", stage + 1);
    }
}

#[test]
fn each_gate_is_in_its_exit_edge_and_the_next_entry_lines_up() {
    for stage in 0..2 {
        let fs = fields(stage);
        for (i, f) in fs.iter().enumerate() {
            let g = f.gate;
            let on_edge = match f.exit {
                Exit::Down => g.y == ROWS - 1,
                Exit::Right => g.x == COLS - 1,
                Exit::Up => g.y == 0,
            };
            assert!(on_edge, "{}: Gate {g} not on its edge", name(stage, i));
            if let Some(next) = fs.get(i + 1) {
                let want = match f.exit {
                    Exit::Down => g.with_y(0),
                    Exit::Right => g.with_x(0),
                    Exit::Up => g.with_y(ROWS - 1),
                };
                assert_eq!(next.entry, want, "{}", name(stage, i + 1));
            }
        }
    }
}

#[test]
fn the_stage_exits_go_down_then_right_right_up() {
    let exits: Vec<Vec<Exit>> = (0..2)
        .map(|s| fields(s).iter().map(|f| f.exit).collect())
        .collect();
    assert_eq!(exits[0], [Exit::Down; 3]);
    assert_eq!(exits[1], [Exit::Right, Exit::Right, Exit::Up]);
}

#[test]
fn every_core_power_up_and_gate_can_be_reached_from_the_entry() {
    for stage in 0..2 {
        for (i, f) in fields(stage).iter().enumerate() {
            let seen = reachable(f);
            for at in Field::cells() {
                let goal = matches!(f.tile(at), Tile::Core | Tile::PowerUp(_) | Tile::Gate);
                assert!(
                    !goal || seen[(at.y * COLS + at.x) as usize],
                    "{}: {at} ({:?}) can't be reached",
                    name(stage, i),
                    f.tile(at)
                );
            }
        }
    }
}

#[test]
fn nothing_dangerous_starts_near_the_entry() {
    let t = TunnelerTuning::default();
    for stage in 0..2 {
        for (i, f) in fields(stage).iter().enumerate() {
            let near = |at: IVec2| manhattan(at, f.entry);
            for s in &f.struts {
                for at in f.span(s, t.strut.reach_tiles) {
                    assert!(
                        near(at) > 2,
                        "{}: strut {} spans {at}",
                        name(stage, i),
                        s.at
                    );
                }
            }
            for at in Field::cells().filter(|&at| f.tile(at) == Tile::Seam) {
                assert!(near(at) > 3, "{}: seam at {at}", name(stage, i));
            }
            for den in &f.dens {
                assert!(
                    near(den.at) > 5,
                    "{}: {:?} den at {}",
                    name(stage, i),
                    den.kind,
                    den.at
                );
            }
        }
    }
}

#[test]
fn every_field_with_an_auger_has_two_struts() {
    for stage in 0..2 {
        for (i, f) in fields(stage).iter().enumerate() {
            if f.dens.iter().any(|d| d.kind == EnemyKind::Auger) {
                assert!(f.struts.len() >= 2, "{}", name(stage, i));
            }
        }
    }
}

#[test]
fn each_field_matches_its_beat() {
    for (stage, beats) in BEATS.iter().enumerate() {
        for (i, (f, beat)) in fields(stage).iter().zip(beats).enumerate() {
            let n = name(stage, i);
            assert_eq!(f.cores_total, beat.cores, "{n}: cores");
            let enemies = KINDS.map(|k| f.dens.iter().filter(|d| d.kind == k).count());
            assert_eq!(
                enemies, beat.enemies,
                "{n}: Creeps, Seepers, Augers, Sleepers"
            );
            assert_eq!(f.struts.len(), beat.struts, "{n}: struts");
            assert_eq!(
                power_ups(f),
                Vec::from_iter(beat.power_up),
                "{n}: Power-ups"
            );
            assert_eq!(f.par, beat.par, "{n}: par");
        }
    }
}

#[test]
fn the_shaft_floor_is_only_the_top_of_field_1_1() {
    for stage in 0..2 {
        for (i, f) in fields(stage).iter().enumerate() {
            for at in Field::cells() {
                let shaft = (stage, i) == (0, 0) && at.y < 3 && at != f.entry;
                assert_eq!(
                    f.tile(at) == Tile::Shaft,
                    shaft,
                    "{} at {at}",
                    name(stage, i)
                );
            }
        }
    }
}

#[test]
fn each_stage_runs_two_to_two_and_a_half_minutes_at_pace() {
    let t = TunnelerTuning::default();
    for stage in 0..2 {
        let pace = Underground::pace_seconds(&super::stage(stage).fields, &t);
        assert!(
            (120.0..=150.0).contains(&pace),
            "Stage {}: {pace} s",
            stage + 1
        );
    }
}

/// Plays every Field of a Stage under the autopilot, enemies live and the
/// Hero invincible, stopping a Field that runs past 4 × par.
fn played(stage: usize, t: &TunnelerTuning) -> Vec<Played> {
    fields(stage)
        .iter()
        .enumerate()
        .map(|(i, f)| {
            play_field(f, t, 4.0 * f.par)
                .unwrap_or_else(|| panic!("{}: the autopilot is stuck", name(stage, i)))
        })
        .collect()
}

#[test]
fn the_autopilot_clears_every_field_within_twice_its_par() {
    let t = TunnelerTuning::default();
    for stage in 0..2 {
        for (i, (f, p)) in fields(stage).iter().zip(played(stage, &t)).enumerate() {
            assert!(
                p.seconds <= 2.0 * f.par,
                "{}: {:.1} s, par {}",
                name(stage, i),
                p.seconds,
                f.par
            );
        }
    }
}

/// What a perfect Stage scores ("Scoring"): every core; every enemy buried,
/// two to a cave-in where the Field has a pair (the doc's "herding enemies
/// into one span is how to score"); each Field cleared as fast as the
/// autopilot, which never herds; the Stage clear and the no-miss bonus.
fn perfect_score(stage: usize, t: &TunnelerTuning) -> u64 {
    let s = &t.score;
    let mut score = s.stage_clear + s.no_miss;
    for (f, p) in fields(stage).iter().zip(played(stage, t)) {
        score += u64::from(f.cores_total) * s.core + s.field_clear;
        score += (f.par - p.seconds).max(0.0) as u64 * s.par_bonus;
        let mut kinds: Vec<EnemyKind> = f.dens.iter().map(|d| d.kind).collect();
        kinds.sort_by_key(|&k| std::cmp::Reverse(super::enemies::burial_points(&[k], t)));
        for pair in kinds.chunks(2) {
            score += super::enemies::burial_points(pair, t);
        }
    }
    score
}

#[test]
fn a_perfect_stage_scores_25_to_35_thousand() {
    let t = TunnelerTuning::default();
    for stage in 0..2 {
        let score = perfect_score(stage, &t);
        assert!(
            (25_000..=35_000).contains(&score),
            "Stage {}: {score}",
            stage + 1
        );
    }
}

/// `cargo test stage_report -- --ignored --nocapture` prints what the
/// autopilot did in each Field, for tuning the layouts.
#[test]
#[ignore]
fn stage_report() {
    let t = TunnelerTuning::default();
    for stage in 0..2 {
        for (i, (f, p)) in fields(stage).iter().zip(played(stage, &t)).enumerate() {
            println!(
                "{}: {:.1} s (par {}), burials {:?}",
                name(stage, i),
                p.seconds,
                f.par,
                p.burials
            );
        }
        println!("Stage {} perfect: {}", stage + 1, perfect_score(stage, &t));
    }
}
