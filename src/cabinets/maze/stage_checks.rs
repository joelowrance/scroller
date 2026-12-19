//! The Stage checks (`docs/cabinets/2-maze.md`, "Stage files"): the six
//! mazes and the gallery parse, nothing is cut off at any Pressure step,
//! the closing tiles are placed fairly, the beats are sound,
//! each Stage and maze runs its length at pace, no hunter reaches the start
//! too soon, Warden never sees the start, every hunter starts slower than
//! the Hero, and the counts match the tables below. The autopilot's
//! play-through and the balance figure are at the end.
//!
//! The layout rules (#257 slice G) hold the six Stage mazes, not the
//! gallery: no dead ends at any step, corridors one tile wide, short
//! loops, Nodes on nearly every floor tile, and a straight to line hunters
//! up in.

use bevy::math::IVec2;

use super::grid::{HunterKind, Maze, Mover, STEPS, StageSpec, TILE, cells};
use super::hunters::{line_of_sight, walk_speed};
use super::station::Station;
use super::tuning::MazeTuning;
use super::{GALLERY, STAGES, stage};

/// Every Stage file's mazes and the gallery's, with their names.
fn all_mazes() -> Vec<(String, Maze)> {
    let mut all = stage_mazes();
    for m in StageSpec::parse(GALLERY).unwrap().mazes().unwrap() {
        all.push((m.name.clone(), m));
    }
    all
}

/// The six Stage mazes, named "1-1 INTAKE" and so on.
fn stage_mazes() -> Vec<(String, Maze)> {
    (0..STAGES.len())
        .flat_map(|s| {
            stage(s)
                .into_iter()
                .enumerate()
                .map(move |(i, m)| (format!("{}-{} {}", s + 1, i + 1, m.name), m))
        })
        .collect()
}

fn at(cell: IVec2) -> usize {
    (cell.y * 26 + cell.x) as usize
}

/// Each maze as the doc's tables give it: name, opening hunters with their
/// release seconds (Warden has none), what each Pressure step sends out,
/// the step Warden wakes at, about how many Nodes, and the capsule.
struct Row {
    name: &'static str,
    hunters: &'static [(HunterKind, f32)],
    steps: [&'static [(HunterKind, u32)]; 3],
    wakes: Option<usize>,
    nodes: u32,
    capsule: char,
}

const TABLES: [[Row; 3]; 2] = {
    use HunterKind::*;
    [
        [
            Row {
                name: "INTAKE",
                hunters: &[(Hob, 3.0)],
                steps: [&[], &[(Hob, 1)], &[]],
                wakes: None,
                nodes: 140,
                capsule: 'F',
            },
            Row {
                name: "VALVE DECK",
                hunters: &[(Hob, 3.0), (Skulk, 8.0)],
                steps: [&[], &[], &[(Hob, 1)]],
                wakes: None,
                nodes: 140,
                capsule: 'S',
            },
            Row {
                name: "PUMP GALLERY",
                hunters: &[(Hob, 3.0), (Warden, 0.0)],
                steps: [&[], &[(Skulk, 1)], &[]],
                wakes: None,
                nodes: 140,
                capsule: 'L',
            },
        ],
        [
            Row {
                name: "SETTLING TANKS",
                hunters: &[(Hob, 3.0), (Warden, 0.0)],
                steps: [&[(Skulk, 1)], &[], &[(Hob, 1)]],
                wakes: None,
                nodes: 125,
                capsule: 'S',
            },
            Row {
                name: "BULKHEADS",
                hunters: &[(Hob, 3.0), (Warden, 0.0)],
                steps: [&[], &[(Skulk, 1)], &[(Hob, 1)]],
                wakes: Some(1),
                nodes: 130,
                capsule: 'L',
            },
            Row {
                name: "SUMP FLOOR",
                hunters: &[(Hob, 3.0), (Warden, 0.0)],
                steps: [&[], &[(Mite, 2)], &[]],
                wakes: None,
                nodes: 140,
                capsule: 'F',
            },
        ],
    ]
};

/// The most hunters a maze opens with, and the most it has by MELTDOWN
/// (#269: fewer hunters).
const MAX_OPENING: usize = 2;
const MAX_HUNTERS: usize = 4;

#[test]
fn few_hunters_and_mites_only_in_the_last_maze() {
    for (i, (name, maze)) in stage_mazes().into_iter().enumerate() {
        let opening = maze.hunters.len();
        let all = opening
            + maze
                .steps
                .iter()
                .flatten()
                .map(|&(_, n)| n as usize)
                .sum::<usize>();
        assert!(opening <= MAX_OPENING, "{name}: opens with {opening}");
        assert!(all <= MAX_HUNTERS, "{name}: {all} hunters by MELTDOWN");
        let mites = maze.hunters.iter().any(|&(k, _)| k == HunterKind::Mite)
            || maze
                .steps
                .iter()
                .flatten()
                .any(|&(k, _)| k == HunterKind::Mite);
        assert_eq!(mites, i == 5, "{name}: Mites only in 2-3");
    }
}

#[test]
fn both_stage_files_parse_into_three_mazes_each() {
    for text in STAGES {
        assert_eq!(StageSpec::parse(text).unwrap().mazes().unwrap().len(), 3);
    }
}

#[test]
fn each_maze_matches_the_table() {
    for (s, rows) in TABLES.iter().enumerate() {
        for (maze, row) in stage(s).iter().zip(rows) {
            let name = format!("{}: {}", s + 1, row.name);
            assert_eq!(maze.name, row.name);
            assert_eq!(maze.hunters, row.hunters, "{name}: hunters");
            let (lo, hi) = (row.nodes as f32 * 0.9, row.nodes as f32 * 1.1);
            let n = maze.nodes_total as f32;
            assert!(
                (lo..=hi).contains(&n),
                "{name}: {n} Nodes, the table says about {}",
                row.nodes
            );
            assert_eq!(maze.capsule, row.capsule, "{name}: capsule");
            for (k, want) in row.steps.iter().enumerate() {
                assert_eq!(maze.steps[k], *want, "{name}: step {}", k + 1);
            }
            assert_eq!(maze.warden_wakes_at, row.wakes, "{name}: Warden wakes");
        }
    }
}

#[test]
fn the_blackout_is_stage_2s_last_maze_only() {
    let flags = |s| stage(s).iter().map(|m| m.blackout).collect::<Vec<_>>();
    assert_eq!(flags(0), vec![false, false, false]);
    assert_eq!(flags(1), vec![false, false, true]);
}

#[test]
fn the_power_ups_come_in_the_docs_order() {
    let letters = |s| stage(s).iter().map(|m| m.capsule).collect::<String>();
    assert_eq!(letters(0), "FSL");
    assert_eq!(letters(1), "SLF");
}

#[test]
fn the_gallery_has_one_of_each_hunter() {
    let maze = &StageSpec::parse(GALLERY).unwrap().mazes().unwrap()[0];
    let mut kinds: Vec<_> = maze.hunters.iter().map(|&(k, _)| k).collect();
    kinds.sort();
    assert_eq!(
        kinds,
        vec![
            HunterKind::Hob,
            HunterKind::Warden,
            HunterKind::Skulk,
            HunterKind::Mite
        ]
    );
    let steps: Vec<usize> = maze.closing_tiles().map(|(_, k)| k).collect();
    for k in 1..=3 {
        assert!(steps.contains(&k), "no closing tile for step {k}");
        assert!(!maze.steps[k - 1].is_empty(), "step {k} sends nobody");
    }
    assert!(maze.hunters.iter().all(|&(_, release)| release == 0.0));
}

#[test]
fn the_tile_size_in_tuning_is_the_grids() {
    assert_eq!(MazeTuning::default().tile, TILE);
    let file = crate::tuning::Tuning::parse(include_str!("../../../assets/tuning.ron")).unwrap();
    assert_eq!(file.maze.tile, TILE);
}

/// `maze` with the closing tiles of steps up to `step` closed.
fn closed_to(maze: &Maze, step: usize) -> Maze {
    let mut m = maze.clone();
    let shut: Vec<IVec2> = m
        .closing_tiles()
        .filter(|&(_, k)| k <= step)
        .map(|(c, _)| c)
        .collect();
    for c in shut {
        m.close(c);
    }
    m
}

#[test]
fn nothing_is_cut_off_at_any_step() {
    for (name, maze) in all_mazes() {
        for step in 0..=3 {
            let m = closed_to(&maze, step);
            let back = m.distances_to(m.start, Mover::Hero);
            for cell in cells().filter(|&c| m.is_floorish(c)) {
                assert!(
                    back[at(cell)].is_some(),
                    "{name} at step {step}: no way back to the start from {cell}"
                );
            }
            // Every hunter can get out of the Coil to the Hero.
            let out = m.distances_to(m.start, Mover::Hunter);
            assert!(
                out[at(m.coil_door)].is_some(),
                "{name} at step {step}: the Coil is shut in"
            );
        }
    }
}

#[test]
fn no_dead_ends_at_any_step() {
    // The start is the exception: 1-1's has one way out, up (the doc's
    // five-second test). A closing tile fills a whole link between
    // junctions, so closing it leaves no stub behind.
    for (name, maze) in stage_mazes() {
        for step in 0..=3 {
            let m = closed_to(&maze, step);
            for cell in cells().filter(|&c| m.is_floorish(c) && c != m.start) {
                let ways = STEPS
                    .into_iter()
                    .filter(|&s| m.is_floorish(cell + s))
                    .count();
                assert!(ways >= 2, "{name} at step {step}: a dead end at {cell}");
            }
        }
    }
}

#[test]
fn corridors_are_one_tile_wide() {
    for (name, m) in stage_mazes() {
        for cell in cells() {
            let block = [IVec2::ZERO, IVec2::X, IVec2::Y, IVec2::ONE];
            assert!(
                !block.iter().all(|&d| m.is_floorish(cell + d)),
                "{name}: open floor two tiles wide at {cell}"
            );
        }
    }
}

/// The bulkhead blocks inside a maze (not the outer wall or the Coil's),
/// as their width and height in tiles.
fn wall_blocks(m: &Maze) -> Vec<(i32, i32)> {
    use super::grid::{COLS, ROWS, Tile, in_bounds};
    let mut seen = vec![false; (COLS * ROWS) as usize];
    let mut blocks = Vec::new();
    for c in cells() {
        if m.tile(c) != Tile::Wall || seen[at(c)] {
            continue;
        }
        let (mut lo, mut hi) = (c, c);
        let mut outer = false;
        let mut todo = vec![c];
        seen[at(c)] = true;
        while let Some(a) = todo.pop() {
            lo = lo.min(a);
            hi = hi.max(a);
            outer |= a.x == 0 || a.y == 0 || a.x == COLS - 1 || a.y == ROWS - 1;
            for s in STEPS {
                let b = a + s;
                if !in_bounds(b) {
                    continue;
                }
                match m.tile(b) {
                    Tile::Coil | Tile::CoilDoor => outer = true,
                    Tile::Wall if !seen[at(b)] => {
                        seen[at(b)] = true;
                        todo.push(b);
                    }
                    _ => {}
                }
            }
        }
        if !outer {
            blocks.push((hi.x - lo.x + 1, hi.y - lo.y + 1));
        }
    }
    blocks
}

#[test]
fn loops_are_short() {
    // A loop round a block is the block plus a tile each side, so a block
    // no more than 4 tiles across one way keeps the loop to 2–5 tiles a
    // side that way; the long way is a straight to line hunters up in.
    for (name, m) in stage_mazes() {
        for (w, h) in wall_blocks(&m) {
            assert!(w.min(h) <= 4, "{name}: a {w} × {h} block of bulkhead");
            assert!(w.max(h) <= 12, "{name}: a {w} × {h} block of bulkhead");
        }
    }
}

#[test]
fn nodes_are_on_nearly_every_floor_tile() {
    for (name, m) in stage_mazes() {
        let floor: Vec<IVec2> = cells().filter(|&c| m.is_floorish(c)).collect();
        let bare = floor
            .iter()
            .filter(|&&c| {
                !m.has_node(c) && c != m.start && c != m.capsule_spot && m.closes_at(c).is_none()
            })
            .count();
        assert!(
            bare * 10 <= floor.len(),
            "{name}: {bare} of {} floor tiles are bare",
            floor.len()
        );
    }
}

#[test]
fn every_maze_has_a_line_to_shoot_down() {
    for (name, m) in stage_mazes() {
        let longest = cells()
            .flat_map(|c| [IVec2::X, IVec2::Y].map(|way| (c, way)))
            .map(|(c, way)| (0..).take_while(|&k| m.is_floorish(c + way * k)).count())
            .max()
            .unwrap_or(0);
        assert!(longest >= 6, "{name}: the longest straight is {longest}");
    }
}

#[test]
fn closing_tiles_stay_clear_of_the_start_the_capsule_and_the_coil_door() {
    for (name, m) in all_mazes() {
        for (c, _) in m.closing_tiles() {
            assert!(!m.has_node(c), "{name}: a Node on closing tile {c}");
            assert!(
                c != m.start && c != m.capsule_spot,
                "{name}: {c} closes on the start or the capsule"
            );
            assert!(
                (c - m.coil_door).abs().element_sum() > 1,
                "{name}: {c} is next to the Coil door"
            );
            assert!(!m.beat.contains(&c), "{name}: Warden's beat crosses {c}");
        }
    }
}

#[test]
fn every_warden_beat_is_a_closed_loop_it_can_walk() {
    for (name, maze) in all_mazes() {
        let beat = &maze.beat;
        let has_warden = maze.hunters.iter().any(|(k, _)| *k == HunterKind::Warden);
        assert_eq!(
            has_warden,
            !beat.is_empty(),
            "{name}: a beat only with Warden"
        );
        if beat.is_empty() {
            continue;
        }
        assert!(beat.len() >= 4, "{name}: a beat of {}", beat.len());
        for (k, &from) in beat.iter().enumerate() {
            let to = beat[(k + 1) % beat.len()];
            assert!(
                STEPS.contains(&(to - from)) && maze.can_step(from, to - from, Mover::Hunter),
                "{name}: Warden can't walk its beat from {from} to {to}"
            );
        }
        let mut sorted = beat.clone();
        sorted.sort_by_key(|c| (c.y, c.x));
        sorted.dedup();
        assert_eq!(sorted.len(), beat.len(), "{name}: the beat crosses itself");
    }
}

/// The soonest a hunter can reach the start after the Hero's first move:
/// from its Coil door after its release and doorway time, or from its
/// beat, at its walking speed.
fn soonest_at_start(t: &MazeTuning, maze: &Maze, kind: HunterKind, release: f32) -> f32 {
    let speed = walk_speed(t, kind, 0);
    let dist = maze.distances_to(maze.start, Mover::Hunter);
    let (tiles, head) = match kind {
        HunterKind::Warden => (maze.beat.iter().filter_map(|&c| dist[at(c)]).min(), 0.0),
        HunterKind::Hob | HunterKind::Skulk | HunterKind::Mite => {
            (dist[at(maze.coil_door)], release + t.hunters.door_seconds)
        }
    };
    tiles.map_or(f32::INFINITY, |n| head + n as f32 * TILE / speed)
}

#[test]
fn no_hunter_can_reach_the_start_too_soon() {
    let t = MazeTuning::default();
    for (name, maze) in stage_mazes() {
        for &(kind, release) in &maze.hunters {
            let soonest = soonest_at_start(&t, &maze, kind, release);
            assert!(
                soonest >= t.stage.safe_start_seconds,
                "{name}: {kind:?} can reach the start {soonest:.2} s in"
            );
        }
    }
}

#[test]
fn warden_never_sees_the_start() {
    let t = MazeTuning::default();
    for (name, maze) in stage_mazes() {
        for &c in &maze.beat {
            assert!(
                line_of_sight(&maze, c, maze.start, t.warden.sight_tiles).is_none(),
                "{name}: Warden sees the start from {c}"
            );
        }
    }
}

#[test]
fn every_hunter_in_every_maze_starts_slower_than_the_hero() {
    let t = MazeTuning::default();
    assert!(t.hunters.max_speed < t.hero.speed);
    for (name, maze) in stage_mazes() {
        for &(kind, _) in &maze.hunters {
            let speed = walk_speed(&t, kind, 0);
            assert!(speed < t.hero.speed, "{name}: {kind:?} walks {speed} px/s");
        }
    }
}

#[test]
fn each_stage_and_maze_runs_its_length_at_pace() {
    let t = MazeTuning::default();
    for s in 0..2 {
        let mazes = stage(s);
        let pace = Station::pace_seconds(&mazes, s, &t);
        assert!(
            (t.stage.min_seconds..=t.stage.max_seconds).contains(&pace),
            "Stage {}: {pace:.1} s",
            s + 1
        );
        for m in &mazes {
            let pace = Station::maze_pace(m, s, &t);
            assert!(
                (t.stage.maze_min_seconds..=t.stage.maze_max_seconds).contains(&pace),
                "{}: {pace:.1} s",
                m.name
            );
        }
    }
}

#[test]
fn maze_1_1_starts_facing_a_straight_run_of_nodes_up_to_the_coil() {
    let maze = &stage(0)[0];
    assert_eq!(maze.name, "INTAKE");
    let mut at = maze.start;
    let mut run = 0;
    while maze.has_node(at + IVec2::NEG_Y) {
        at.y -= 1;
        run += 1;
    }
    assert!(run >= 8, "only {run} Nodes up the first run");
    // The run's top is one turn from the Coil's door, where Hob comes out.
    let from_door = maze.distances_to(at, Mover::Hunter)[self::at(maze.coil_door)];
    assert!(
        from_door.is_some_and(|d| d <= 3),
        "the run's top at {at} is {from_door:?} steps from the Coil's door"
    );
    // Only one way out of the start: up.
    let ways = STEPS
        .into_iter()
        .filter(|&s| maze.can_step(maze.start, s, Mover::Hero))
        .count();
    assert_eq!(ways, 1);
}

/// What happened when the autopilot played a Stage.
#[derive(Debug, Default)]
pub struct Played {
    pub seconds: f32,
    pub cleared: bool,
    /// Each lost life: the maze, the Nodes left, and the hunters touching.
    pub losses: Vec<String>,
    /// Seconds spent in each maze, flash and wipe included.
    pub mazes: Vec<f32>,
    /// The slowest frame and all frames together, in milliseconds (this
    /// machine's, in a test build).
    pub worst_ms: f32,
    pub total_ms: f32,
    /// Hunters killed (by the Arc, or by falling).
    pub kills: usize,
    /// The score the Stage paid, bonuses included, and the part of it
    /// kills paid.
    pub score: u64,
    pub kill_points: u64,
}

/// Runs the App's frame schedules on one thread, so systems with no order
/// between them run in the same order on every machine and every run.
fn single_threaded(app: &mut bevy::app::App) {
    use bevy::ecs::schedule::SingleThreadedExecutor;
    use bevy::prelude::{First, Last, PostUpdate, PreUpdate, Update};
    app.edit_schedule(First, |s| {
        s.set_executor(SingleThreadedExecutor::new());
    })
    .edit_schedule(PreUpdate, |s| {
        s.set_executor(SingleThreadedExecutor::new());
    })
    .edit_schedule(Update, |s| {
        s.set_executor(SingleThreadedExecutor::new());
    })
    .edit_schedule(PostUpdate, |s| {
        s.set_executor(SingleThreadedExecutor::new());
    })
    .edit_schedule(Last, |s| {
        s.set_executor(SingleThreadedExecutor::new());
    });
}

/// Plays Stage `s` under the autopilot in the headless App, as
/// `?autopilot` plays it, with lives to spare so a lost life is
/// counted rather than ending the Run.
pub fn play_stage(s: usize, limit: f32) -> Played {
    play_stage_with(s, limit, None)
}

/// [`play_stage`], with the autopilot slowed by `handicap` (#269: the bad
/// autopilot, a human-play proxy).
pub fn play_stage_with(
    s: usize,
    limit: f32,
    handicap: Option<super::autopilot::Handicap>,
) -> Played {
    use super::hunters::Pack;
    use super::play_tests::{DT, Log, build, station, tuning};
    let mut app = build(tuning(true), s, None);
    single_threaded(&mut app);
    if let Some(h) = handicap {
        app.insert_resource(h);
    }
    app.world_mut().resource_mut::<crate::run::Session>().lives = 99;
    let mut played = Played::default();
    let (mut lost, mut maze, mut since) = (0, 0, 0.0);
    while played.seconds < limit {
        let before = {
            let st = station(&app);
            let pack = app.world().resource::<Pack>();
            let hero = st.runner.position();
            let near: Vec<String> = pack
                .hunters
                .iter()
                .filter(|h| h.position().distance(hero) < 14.0)
                .map(|h| format!("{:?} {:?} at {}", h.kind, h.doing, h.cell))
                .collect();
            format!(
                "maze {} with {} Nodes left, Hero at {}: {}",
                st.index + 1,
                st.maze().nodes_left,
                st.runner.cell,
                near.join("; ")
            )
        };
        let clock = std::time::Instant::now();
        app.update();
        let ms = clock.elapsed().as_secs_f32() * 1000.0;
        played.worst_ms = played.worst_ms.max(ms);
        played.total_ms += ms;
        played.seconds += DT;
        since += DT;
        let log = app.world().resource::<Log>();
        played.kills = log.killed.len();
        if log.lives_lost > lost {
            lost = log.lives_lost;
            played.losses.push(before);
        }
        if log.cleared > 0 {
            played.cleared = true;
            played.mazes.push(since);
            // The Stage clear and no-miss bonuses are paid off the clear.
            app.update();
            app.update();
            break;
        }
        let index = station(&app).index;
        if index != maze {
            maze = index;
            played.mazes.push(since);
            since = 0.0;
        }
    }
    let log = app.world().resource::<Log>();
    played.score = log.score.iter().sum();
    played.kill_points = log.killed.iter().map(|k| k.points).sum();
    played
}

/// What a good Stage pays ("Scoring"): the autopilot's play of each Stage
/// must land in it, so the extra lives keep coming at about the same
/// places in the Run.
pub const BALANCE_BAND: std::ops::RangeInclusive<u64> = 25_000..=45_000;

/// The balance check, on the clear tests' own play-throughs.
fn assert_in_band(s: usize, p: &Played) {
    assert!(
        BALANCE_BAND.contains(&p.score),
        "Stage {} paid {} under the autopilot ({} kills), outside {:?}",
        s + 1,
        p.score,
        p.kills,
        BALANCE_BAND
    );
}

#[test]
fn the_autopilot_clears_stage_1_without_losing_a_life() {
    let p = play_stage(0, 400.0);
    assert!(p.cleared, "not cleared in {:.0} s", p.seconds);
    assert!(
        p.losses.is_empty(),
        "lost {} lives: {:#?}",
        p.losses.len(),
        p.losses
    );
    assert_in_band(0, &p);
}

#[test]
fn the_autopilot_clears_stage_2_without_losing_a_life() {
    let p = play_stage(1, 600.0);
    assert!(p.cleared, "not cleared in {:.0} s", p.seconds);
    assert!(
        p.losses.is_empty(),
        "lost {} lives: {:#?}",
        p.losses.len(),
        p.losses
    );
    assert_in_band(1, &p);
}

/// #269's human-play proxy: the bad autopilot (a quarter-second reaction
/// and fumbled turns) clears Stage 1 losing at most 2 lives.
pub const BAD_AUTOPILOT_MAX_LOSSES: usize = 2;

#[test]
fn the_bad_autopilot_clears_stage_1_losing_at_most_2_lives() {
    let p = play_stage_with(0, 600.0, Some(super::autopilot::Handicap::bad()));
    assert!(p.cleared, "not cleared in {:.0} s", p.seconds);
    assert!(
        p.losses.len() <= BAD_AUTOPILOT_MAX_LOSSES,
        "lost {} lives: {:#?}",
        p.losses.len(),
        p.losses
    );
}

/// A perfect Stage's score from the Stage files and tuning ("Scoring"):
/// every Node, each maze's taken in one unbroken Chain, every clear, and
/// the Stage clear and no-miss bonuses, with no kills. `stage_report`
/// prints it beside the autopilot's score.
pub fn perfect_score(s: usize, t: &MazeTuning) -> u64 {
    let sc = &t.score;
    let mut score = sc.stage_clear + sc.no_miss;
    for maze in stage(s) {
        score += super::chain::unbroken_nodes_points(maze.nodes_total, t) + sc.maze_clear;
    }
    score
}

/// `cargo test stage_report -- --ignored --nocapture` prints each maze's
/// numbers, for tuning the layouts.
#[test]
#[ignore]
fn stage_report() {
    let t = MazeTuning::default();
    for (name, maze) in stage_mazes() {
        let tour = maze.greedy_tour_tiles().unwrap();
        let s = usize::from(!name.starts_with('1'));
        let pace = Station::maze_pace(&maze, s, &t);
        let soonest: Vec<String> = maze
            .hunters
            .iter()
            .map(|&(k, r)| format!("{k:?} {:.1}", soonest_at_start(&t, &maze, k, r)))
            .collect();
        println!(
            "{name}: {} Nodes, tour {tour} tiles, {pace:.1} s; at the start: {}",
            maze.nodes_total,
            soonest.join(", ")
        );
    }
    for s in 0..2 {
        println!(
            "Stage {}: {:.1} s at pace, {} points with every Node in one Chain and no kills",
            s + 1,
            Station::pace_seconds(&stage(s), s, &t),
            perfect_score(s, &t)
        );
        let p = play_stage(s, 600.0);
        println!(
            "  autopilot: cleared {} in {:.1} s {:?}, {} kills, {} points ({} for kills), {} lives lost; frames {:.2} ms on average, {:.1} ms at worst",
            p.cleared,
            p.seconds,
            p.mazes
                .iter()
                .map(|m| format!("{m:.1}"))
                .collect::<Vec<_>>(),
            p.kills,
            p.score,
            p.kill_points,
            p.losses.len(),
            p.total_ms / (p.seconds / super::play_tests::DT),
            p.worst_ms
        );
        for l in &p.losses {
            println!("    {l}");
        }
        let bad = play_stage_with(s, 600.0, Some(super::autopilot::Handicap::bad()));
        println!(
            "  bad autopilot: cleared {} in {:.1} s, {} lives lost",
            bad.cleared,
            bad.seconds,
            bad.losses.len()
        );
        for l in &bad.losses {
            println!("    {l}");
        }
    }
}

/// For working on the autopilot: plays a Stage and, at each lost life,
/// prints the frames before it. `STAGE` (0 or 1) picks the Stage, `MAZE`
/// skips losses before that maze, `EVERY=1` prints a frame a second, and
/// `FRAMES` caps the run: `STAGE=1 cargo test autopilot_trace -- --ignored
/// --nocapture`.
#[test]
#[ignore]
fn autopilot_trace() {
    use super::hunters::Pack;
    use super::play_tests::{Log, build, station, tuning};
    let stage_n: usize = std::env::var("STAGE").map_or(1, |v| v.parse().unwrap());
    let mut app = build(tuning(true), stage_n, None);
    single_threaded(&mut app);
    app.world_mut().resource_mut::<crate::run::Session>().lives = 99;
    let mut lost = 0;
    let mut ring = std::collections::VecDeque::new();
    let frames: usize = std::env::var("FRAMES").map_or(36000, |v| v.parse().unwrap());
    for f in 0..frames {
        app.update();
        let st = station(&app);
        let p = app.world().resource::<Pack>();
        let few: Vec<IVec2> = if st.maze().nodes_left <= 5 {
            super::grid::cells()
                .filter(|&c| st.maze().has_node(c))
                .collect()
        } else {
            Vec::new()
        };
        ring.push_back(format!(
            "{f} m{} left {} {few:?} hero {} -> {:?} {:.2} head {} | {:?}",
            st.index,
            st.maze().nodes_left,
            st.runner.cell,
            st.runner.target,
            st.runner.progress,
            st.runner.heading,
            p.hunters
                .iter()
                .map(|h| format!("{:?}@{}->{:?} {:?}", h.kind, h.cell, h.target, h.doing))
                .collect::<Vec<_>>()
        ));
        if std::env::var("EVERY").is_ok() && f % 60 == 0 {
            println!("{}", ring.back().unwrap());
        }
        if ring.len() > 45 {
            ring.pop_front();
        }
        let log = app.world().resource::<Log>();
        if log.cleared > 0 {
            println!("CLEARED at {f}");
            break;
        }
        if log.lives_lost > lost {
            lost = log.lives_lost;
            let want: usize = std::env::var("MAZE").map_or(0, |v| v.parse().unwrap());
            if station(&app).index < want {
                continue;
            }
            println!("==== LOSS {lost}");
            for (k, l) in ring.iter().enumerate() {
                if k % 3 == 0 || k > 38 {
                    println!("{l}");
                }
            }
            if lost >= 6 {
                break;
            }
        }
    }
}
