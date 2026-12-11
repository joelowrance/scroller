//! The Stage files parse and every maze in them can be played: every Node
//! reached from the start and the start reached back from everywhere, with
//! each lockdown group shut. Slice D's `stage_checks.rs` holds the mazes to
//! the rest of the doc (lengths, counts, beats, the 3 s rule).

use super::grid::{Group, Maze, Mover, StageSpec, TILE, cells};
use super::tuning::MazeTuning;
use super::{GALLERY, STAGES, stage};

/// Every Stage file's mazes and the gallery's, with their names.
fn all_mazes() -> Vec<(String, Maze)> {
    let mut all: Vec<_> = (0..STAGES.len())
        .flat_map(|s| {
            stage(s)
                .into_iter()
                .enumerate()
                .map(move |(i, m)| (format!("{}-{} {}", s + 1, i + 1, m.name), m))
        })
        .collect();
    for m in StageSpec::parse(GALLERY).unwrap().mazes().unwrap() {
        all.push((m.name.clone(), m));
    }
    all
}

#[test]
fn the_gallery_has_one_of_each_hunter_and_every_kind_of_door() {
    use super::grid::{HunterKind, Tile, cells};
    let maze = &StageSpec::parse(GALLERY).unwrap().mazes().unwrap()[0];
    let mut kinds: Vec<_> = maze.hunters.iter().map(|&(k, _)| k).collect();
    kinds.sort();
    assert_eq!(
        kinds,
        vec![
            HunterKind::Hob,
            HunterKind::Warden,
            HunterKind::Latch,
            HunterKind::Skulk
        ]
    );
    assert!(maze.hunters.iter().all(|&(_, release)| release == 0.0));
    assert!(maze.shutters.iter().any(|s| s.lockdown.is_none()));
    assert!(maze.shutters.iter().any(|s| s.lockdown == Some(Group::A)));
    assert!(maze.shutters.iter().any(|s| s.lockdown == Some(Group::B)));
    assert!(cells().any(|c| matches!(maze.tile(c), Tile::Flap(_))));
    assert!(!maze.ducts.is_empty());
}

#[test]
fn both_stage_files_parse() {
    for text in STAGES {
        StageSpec::parse(text).unwrap().mazes().unwrap();
    }
}

#[test]
fn the_tile_size_in_tuning_is_the_grids() {
    assert_eq!(MazeTuning::default().tile, TILE);
    let file = crate::tuning::Tuning::parse(include_str!("../../../assets/tuning.ron")).unwrap();
    assert_eq!(file.maze.tile, TILE);
    assert!(!file.maze.enabled, "HEADLONG stays Cabinet 2 until slice H");
}

/// The maze with lockdown group `shut` shut and the other open (doors open).
fn with_lockdown(maze: &Maze, shut: Group) -> Maze {
    let mut m = maze.clone();
    for s in &mut m.shutters {
        s.shut = s.lockdown == Some(shut);
    }
    m
}

#[test]
fn every_node_can_be_reached_and_left_with_each_lockdown_group_shut() {
    for (name, maze) in all_mazes() {
        for group in [Group::A, Group::B] {
            let m = with_lockdown(&maze, group);
            let from_start = m.distances_to(m.start, Mover::Hero);
            for cell in cells().filter(|&c| m.is_floorish(c)) {
                if m.shutter(cell).is_some_and(|s| s.shut) {
                    continue;
                }
                assert!(
                    from_start[(cell.y * 26 + cell.x) as usize].is_some(),
                    "{name}, {group:?} shut: no way back to the start from {cell}"
                );
                let wanted =
                    m.has_node(cell) || m.breakers.contains(&cell) || cell == m.capsule_spot;
                if wanted {
                    assert!(
                        m.nearest(m.start, Mover::Hero, |c| c == cell).is_some(),
                        "{name}, {group:?} shut: can't reach {cell}"
                    );
                }
            }
        }
    }
}

#[test]
fn maze_1_1_starts_facing_a_straight_run_of_nodes_up_to_a_breaker() {
    let maze = &stage(0)[0];
    assert_eq!(maze.name, "INTAKE");
    let mut at = maze.start;
    let mut run = 0;
    loop {
        at.y -= 1;
        if !maze.has_node(at) {
            break;
        }
        run += 1;
    }
    assert!(run >= 8, "only {run} Nodes up the first run");
    assert!(maze.breakers.contains(&at), "a Breaker tops the run");
    // Only one way out of the start: up.
    let ways = super::grid::STEPS
        .into_iter()
        .filter(|&s| maze.can_step(maze.start, s, Mover::Hero))
        .count();
    assert_eq!(ways, 1);
    let n = maze.nodes_total;
    assert!((90..=110).contains(&n), "{n} Nodes; the doc says about 100");
    assert_eq!(maze.breakers.len(), 2);
    assert_eq!(maze.capsule, 'F');
}
