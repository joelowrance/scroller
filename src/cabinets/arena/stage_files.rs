//! The Stage files parse and hold the slice A basics (slice E grows these
//! into the doc's full Stage checks).

use bevy::math::IVec2;

use super::grid::{COLS, ROWS, Tile, cell_of};
use super::*;

#[test]
fn both_stage_files_parse_with_arenas_ringed_in_rock() {
    for (i, text) in STAGES.iter().enumerate() {
        let layouts = StageSpec::parse(text)
            .and_then(|s| s.layouts())
            .unwrap_or_else(|e| panic!("Stage {}: {e}", i + 1));
        assert!(!layouts.is_empty());
        for a in &layouts {
            for x in 0..COLS {
                for y in [0, ROWS - 1] {
                    assert!(a.tile(IVec2::new(x, y)).blocks(), "{} at {x},{y}", a.name);
                }
            }
            for y in 0..ROWS {
                for x in [0, COLS - 1] {
                    assert!(a.tile(IVec2::new(x, y)).blocks(), "{} at {x},{y}", a.name);
                }
            }
        }
    }
}

#[test]
fn every_floor_tile_and_breach_mouth_is_reachable_from_the_pad() {
    for i in 0..2 {
        for a in stage(i) {
            let pad = cell_of(a.pad_center());
            let dist = a.distances_to(pad);
            for cell in grid::cells() {
                if matches!(a.tile(cell), Tile::Floor | Tile::Pad) {
                    let d = dist[(cell.y * COLS + cell.x) as usize];
                    assert!(d != u32::MAX, "{}: {cell} is cut off", a.name);
                }
            }
            for b in &a.breaches {
                let m = cell_of(b.mouth);
                assert!(dist[(m.y * COLS + m.x) as usize] != u32::MAX, "{}", a.name);
            }
        }
    }
}

#[test]
fn no_breach_mouth_is_near_the_pad_and_stage_1_pads_are_at_the_bottom() {
    for i in 0..2 {
        for a in stage(i) {
            let pad = a.pad_center();
            for b in &a.breaches {
                let tiles = b.mouth.distance(pad) / grid::TILE;
                assert!(
                    tiles >= 6.0,
                    "{}: a Breach {tiles} tiles from the pad",
                    a.name
                );
            }
            if i == 0 {
                assert!(a.pad.iter().all(|c| c.y == ROWS - 2), "{}", a.name);
            }
        }
    }
}

#[test]
fn the_provisional_arenas_are_1_1_and_1_2_with_lurchers() {
    let s1 = stage(0);
    assert_eq!(s1[0].name, "WRECK FLOOR");
    assert_eq!(s1[0].enemy_total(), 7, "3 then 4 Lurchers");
    assert_eq!(s1[0].surges.len(), 2);
    assert_eq!(s1[1].name, "SORTING PIT");
    assert_eq!(s1[1].surges.len(), 3);
}

#[test]
fn provisional_1_3_brings_the_reelers_and_strays_round_the_edges() {
    let a = &stage(0)[2];
    assert_eq!(a.name, "DRAG LINES");
    assert_eq!(a.strays.len(), 3);
    let reelers: u32 = a
        .surges
        .iter()
        .flat_map(|s| s.enemies.iter())
        .filter(|e| e.kind == grid::Kind::Reeler)
        .map(|e| e.count)
        .sum();
    assert_eq!(reelers, 2);
}

#[test]
fn no_stray_starts_within_2_tiles_of_the_pad() {
    for i in 0..2 {
        for a in stage(i) {
            for &s in &a.strays {
                for &p in &a.pad {
                    let d = (s - p).abs();
                    assert!(d.x.max(d.y) > 2, "{}: a Stray at {s} by the pad", a.name);
                }
            }
        }
    }
}
