//! First checks over Cabinet 3's Stage files (`docs/cabinets/3-tunneler.md`,
//! "Stage checks"). S5 adds the rest as it settles the layouts.

use super::autopilot::clear_time;
use super::field::{COLS, Exit, Field, ROWS};
use super::tuning::TunnelerTuning;
use super::underground::Underground;

fn fields(stage: usize) -> Vec<Field> {
    super::stage(stage)
        .fields
        .iter()
        .map(|spec| Field::parse(spec).unwrap_or_else(|e| panic!("Stage {}: {e}", stage + 1)))
        .collect()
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
            assert!(
                on_edge,
                "Stage {} Field {}: Gate {g} not on its edge",
                stage + 1,
                i + 1
            );
            if let Some(next) = fs.get(i + 1) {
                let want = match f.exit {
                    Exit::Down => g.with_y(0),
                    Exit::Right => g.with_x(0),
                    Exit::Up => g.with_y(ROWS - 1),
                };
                assert_eq!(next.entry, want, "Stage {} Field {}", stage + 1, i + 2);
            }
        }
    }
}

#[test]
fn the_autopilot_clears_every_field_within_twice_its_par() {
    let t = TunnelerTuning::default();
    for stage in 0..2 {
        for (i, f) in fields(stage).iter().enumerate() {
            let seconds = clear_time(f, &t)
                .unwrap_or_else(|| panic!("Stage {} Field {}: stuck", stage + 1, i + 1));
            assert!(
                seconds <= 2.0 * f.par,
                "Stage {} Field {}: {seconds:.1} s, par {}",
                stage + 1,
                i + 1,
                f.par
            );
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
