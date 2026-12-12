//! The Stage checks (`docs/cabinets/2-maze.md`, "Stage files"): the six
//! mazes and the gallery parse, nothing is cut off with any shutter state,
//! no flap traps the Hero, the beats and ducts are sound, each Stage runs
//! its length at pace, no hunter reaches the start in its first 3 s, Warden
//! never sees the start, the speed cap holds, and the counts match the
//! doc's tables. Each maze's layout-teaching note has a check of its own.
//! The autopilot's play-through and the balance figure are at the end.

use bevy::math::IVec2;

use super::grid::{Group, HunterKind, Maze, Mover, STEPS, StageSpec, TILE, Tile, cells};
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

/// The doc's tables ("Stage 1", "Stage 2"): name, hunters with their
/// release seconds (Warden has none), Nodes, Breakers, capsule.
struct Row {
    name: &'static str,
    hunters: &'static [(HunterKind, f32)],
    nodes: u32,
    breakers: usize,
    capsule: char,
}

const TABLES: [[Row; 3]; 2] = {
    use HunterKind::*;
    [
        [
            Row {
                name: "INTAKE",
                hunters: &[(Hob, 3.0)],
                nodes: 100,
                breakers: 2,
                capsule: 'F',
            },
            Row {
                name: "VALVE DECK",
                hunters: &[(Hob, 3.0), (Warden, 0.0)],
                nodes: 130,
                breakers: 3,
                capsule: 'S',
            },
            Row {
                name: "PUMP GALLERY",
                hunters: &[(Hob, 3.0), (Warden, 0.0), (Latch, 8.0)],
                nodes: 150,
                breakers: 3,
                capsule: 'L',
            },
        ],
        [
            Row {
                name: "SETTLING TANKS",
                hunters: &[(Hob, 3.0), (Warden, 0.0), (Skulk, 5.0)],
                nodes: 105,
                breakers: 3,
                capsule: 'S',
            },
            Row {
                name: "BULKHEADS",
                hunters: &[(Hob, 3.0), (Warden, 0.0), (Latch, 6.0)],
                nodes: 90,
                breakers: 3,
                capsule: 'L',
            },
            Row {
                name: "SUMP FLOOR",
                hunters: &[(Hob, 2.0), (Warden, 0.0), (Latch, 5.0), (Skulk, 6.0)],
                nodes: 115,
                breakers: 2,
                capsule: 'F',
            },
        ],
    ]
};

#[test]
fn both_stage_files_parse_into_three_mazes_each() {
    for text in STAGES {
        assert_eq!(StageSpec::parse(text).unwrap().mazes().unwrap().len(), 3);
    }
}

#[test]
fn each_maze_matches_the_docs_table() {
    for (s, rows) in TABLES.iter().enumerate() {
        for (maze, row) in stage(s).iter().zip(rows) {
            let name = format!("{}: {}", s + 1, row.name);
            assert_eq!(maze.name, row.name);
            assert_eq!(maze.hunters, row.hunters, "{name}: hunters");
            let (lo, hi) = (row.nodes as f32 * 0.9, row.nodes as f32 * 1.1);
            let n = maze.nodes_total as f32;
            assert!(
                (lo..=hi).contains(&n),
                "{name}: {n} Nodes, the doc says about {}",
                row.nodes
            );
            assert_eq!(maze.breakers.len(), row.breakers, "{name}: Breakers");
            assert_eq!(maze.capsule, row.capsule, "{name}: capsule");
            let surge = if s == 0 { 6.0 } else { 5.0 };
            assert_eq!(maze.surge_seconds, surge, "{name}: surge");
        }
    }
}

#[test]
fn the_power_ups_come_in_the_docs_order() {
    let letters = |s| stage(s).iter().map(|m| m.capsule).collect::<String>();
    assert_eq!(letters(0), "FSL");
    assert_eq!(letters(1), "SLF");
}

#[test]
fn the_gallery_has_one_of_each_hunter_and_every_kind_of_door() {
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
fn the_tile_size_in_tuning_is_the_grids() {
    assert_eq!(MazeTuning::default().tile, TILE);
    let file = crate::tuning::Tuning::parse(include_str!("../../../assets/tuning.ron")).unwrap();
    assert_eq!(file.maze.tile, TILE);
}

/// The maze with every door open and lockdown group `shut` shut (or every
/// shutter open for `None`).
fn with_shutters(maze: &Maze, shut: Option<Group>) -> Maze {
    let mut m = maze.clone();
    for s in &mut m.shutters {
        s.shut = shut.is_some() && s.lockdown == shut;
    }
    m
}

/// Every shutter state the checks try: all open, then each lockdown group
/// shut (doors open in each).
const STATES: [Option<Group>; 3] = [None, Some(Group::A), Some(Group::B)];

#[test]
fn nothing_is_cut_off_and_no_flap_traps_the_hero_with_any_shutters_shut() {
    for (name, maze) in all_mazes() {
        for state in STATES {
            let m = with_shutters(&maze, state);
            let back = m.distances_to(m.start, Mover::Hero);
            for cell in cells().filter(|&c| m.is_floorish(c)) {
                if m.shutter(cell).is_some_and(|s| s.shut) {
                    continue;
                }
                assert!(
                    back[at(cell)].is_some(),
                    "{name}, {state:?} shut: no way back to the start from {cell}"
                );
                let wanted =
                    m.has_node(cell) || m.breakers.contains(&cell) || cell == m.capsule_spot;
                if wanted {
                    assert!(
                        m.nearest(m.start, Mover::Hero, |c| c == cell).is_some(),
                        "{name}, {state:?} shut: can't reach {cell}"
                    );
                }
            }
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
        let open = with_shutters(&maze, None);
        for (k, &from) in beat.iter().enumerate() {
            let to = beat[(k + 1) % beat.len()];
            assert!(
                STEPS.contains(&(to - from)) && open.can_step(from, to - from, Mover::Hunter),
                "{name}: Warden can't walk its beat from {from} to {to}"
            );
            // A lockdown shutter would stop it on its beat half the time.
            assert!(
                maze.shutter(from).is_none_or(|s| s.lockdown.is_none()),
                "{name}: a lockdown shutter on the beat at {from}"
            );
        }
        let mut sorted = beat.clone();
        sorted.sort_by_key(|c| (c.y, c.x));
        sorted.dedup();
        assert_eq!(sorted.len(), beat.len(), "{name}: the beat crosses itself");
    }
}

#[test]
fn every_duct_pairs_two_grilles_and_skulk_has_some() {
    for (name, maze) in all_mazes() {
        for &(from, to) in &maze.ducts {
            assert_ne!(from, to, "{name}: a duct into itself");
            assert!(matches!(maze.tile(from), Tile::Grille(_)));
            assert!(matches!(maze.tile(to), Tile::Grille(_)));
            // The Hero comes out of the `to` grille into the maze.
            assert_ne!(maze.exit_step(to), IVec2::ZERO, "{name}: {to} is shut in");
        }
        let skulk = maze.hunters.iter().any(|(k, _)| *k == HunterKind::Skulk);
        if skulk {
            assert!(maze.grilles.len() >= 2, "{name}: Skulk needs grilles");
        }
        assert_eq!(
            maze.grilles.len(),
            maze.ducts.len() * 2,
            "{name}: a grille with no duct"
        );
    }
}

/// The 3 s every hunter is held back from the start (Warden's start grace).
fn three_seconds(t: &MazeTuning) -> f32 {
    t.warden.start_grace_seconds
}

/// The fastest a hunter of `kind` walks anywhere in `maze`: with the
/// maze's `speed_factor` and the last-Nodes factor, under the cap.
fn top_speed(t: &MazeTuning, kind: HunterKind, maze: &Maze) -> f32 {
    let mut late = maze.clone();
    late.nodes_left = 0;
    walk_speed(t, kind, &late)
}

/// The soonest a hunter can reach the start after the Hero's first move,
/// with every shutter state (the hunter's speed capped and sped up).
fn soonest_at_start(t: &MazeTuning, maze: &Maze, kind: HunterKind, release: f32) -> f32 {
    let speed = top_speed(t, kind, maze);
    STATES
        .iter()
        .filter_map(|&state| {
            let m = with_shutters(maze, state);
            let dist = m.distances_to(m.start, Mover::Hunter);
            let tiles = match kind {
                HunterKind::Warden => m.beat.iter().filter_map(|&c| dist[at(c)]).min(),
                HunterKind::Hob | HunterKind::Latch => dist[at(m.coil_door)],
                // Skulk surfaces at a grille at least `min_tiles` from the
                // Hero, after its grille rattles.
                HunterKind::Skulk => m
                    .grilles
                    .iter()
                    .filter_map(|&(_, g)| dist[at(g)])
                    .filter(|&d| d >= t.skulk.min_tiles)
                    .min(),
            }?;
            let head = match kind {
                HunterKind::Warden => 0.0,
                HunterKind::Skulk => release + t.skulk.warn_seconds,
                HunterKind::Hob | HunterKind::Latch => release + t.hunters.door_seconds,
            };
            Some(head + tiles as f32 * TILE / speed)
        })
        .fold(f32::INFINITY, f32::min)
}

#[test]
fn no_hunter_can_reach_the_start_in_its_first_three_seconds() {
    let t = MazeTuning::default();
    for (name, maze) in stage_mazes() {
        for &(kind, release) in &maze.hunters {
            let soonest = soonest_at_start(&t, &maze, kind, release);
            assert!(
                soonest >= three_seconds(&t),
                "{name}: {kind:?} can reach the start {soonest:.2} s in"
            );
        }
    }
}

#[test]
fn warden_never_sees_the_start() {
    let t = MazeTuning::default();
    for (name, maze) in stage_mazes() {
        let open = with_shutters(&maze, None);
        for &c in &maze.beat {
            assert!(
                line_of_sight(&open, c, maze.start, t.warden.sight_tiles).is_none(),
                "{name}: Warden sees the start from {c}"
            );
        }
    }
}

#[test]
fn the_speed_cap_holds_in_every_maze() {
    let t = MazeTuning::default();
    assert!(t.hunters.max_speed < t.hero.speed);
    for (name, maze) in stage_mazes() {
        for &(kind, _) in &maze.hunters {
            let speed = top_speed(&t, kind, &maze);
            assert!(
                speed <= t.hunters.max_speed,
                "{name}: {kind:?} walks {speed} px/s"
            );
        }
    }
}

#[test]
fn each_stage_runs_two_to_two_and_a_half_minutes_at_pace() {
    let t = MazeTuning::default();
    for s in 0..2 {
        let pace = Station::pace_seconds(&stage(s), s, &t);
        assert!(
            (t.stage.min_seconds..=t.stage.max_seconds).contains(&pace),
            "Stage {}: {pace:.1} s",
            s + 1
        );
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
    // One turn from the Coil's door: a few steps for the hunter coming out.
    let from_door = maze.distances_to(at, Mover::Hunter)[self::at(maze.coil_door)];
    assert!(
        from_door.is_some_and(|d| d <= 3),
        "the Breaker at {at} is {from_door:?} steps from the Coil's door"
    );
    // Only one way out of the start: up. No shutters, flaps or ducts.
    let ways = STEPS
        .into_iter()
        .filter(|&s| maze.can_step(maze.start, s, Mover::Hero))
        .count();
    assert_eq!(ways, 1);
    assert!(maze.shutters.is_empty() && maze.grilles.is_empty());
    assert!(!cells().any(|c| matches!(maze.tile(c), Tile::Flap(_))));
}

/// The cells the Hero runs through from the start, straight on, until the
/// first junction (a cell with more than two ways).
fn run_to_first_junction(maze: &Maze) -> Vec<IVec2> {
    let open = with_shutters(maze, None);
    let ways = |c: IVec2| {
        STEPS
            .into_iter()
            .filter(|&s| open.can_step(c, s, Mover::Hero))
            .collect::<Vec<_>>()
    };
    let mut path = vec![maze.start];
    let mut came = IVec2::ZERO;
    loop {
        let here = *path.last().unwrap();
        let on: Vec<_> = ways(here).into_iter().filter(|&s| s != -came).collect();
        if on.len() != 1 || path.len() > 30 {
            return path;
        }
        came = on[0];
        path.push(here + came);
    }
}

#[test]
fn maze_1_2_puts_a_shutter_between_the_start_and_the_first_junction() {
    let maze = &stage(0)[1];
    let run = run_to_first_junction(maze);
    assert!(
        run.iter()
            .any(|&c| maze.shutter(c).is_some_and(|s| s.lockdown.is_none())),
        "no door on the way out: {run:?}"
    );
    assert!(
        run.len() <= 6,
        "the first junction is {} tiles out",
        run.len()
    );
}

#[test]
fn maze_1_3_leads_out_of_the_start_by_two_flaps_and_latch_faces_three_doors() {
    let maze = &stage(0)[2];
    // The flaps within 5 tiles of the start along its row, pointing away.
    let flaps: Vec<_> = cells()
        .filter(|c| c.y == maze.start.y && (c.x - maze.start.x).abs() <= 5)
        .filter(
            |c| matches!(maze.tile(*c), Tile::Flap(way) if way.x == (c.x - maze.start.x).signum()),
        )
        .collect();
    assert_eq!(flaps.len(), 2, "flaps out of the start area: {flaps:?}");
    // The run straight out of the Coil's door is three doors.
    let out = STEPS
        .into_iter()
        .find(|&s| maze.is_floorish(maze.coil_door + s))
        .unwrap();
    let doors = (1..=3)
        .filter(|&k| maze.shutter(maze.coil_door + out * k).is_some())
        .count();
    assert_eq!(doors, 3, "Latch's door faces {doors} shutters");
}

#[test]
fn maze_2_1_starts_beside_a_ducts_from_grille() {
    let maze = &stage(1)[0];
    let beside = STEPS
        .into_iter()
        .filter_map(|s| maze.duct_from(maze.start + s))
        .next();
    assert!(beside.is_some(), "no `from` grille beside the start");
}

#[test]
fn maze_2_2_swaps_its_lockdown_four_seconds_in_beside_the_start() {
    let maze = &stage(1)[1];
    assert_eq!(maze.lockdown_first_seconds, Some(4.0));
    assert!(maze.lockdown_seconds.is_some());
    let open = with_shutters(maze, None);
    let dist = open.distances_to(maze.start, Mover::Hero);
    for group in [Group::A, Group::B] {
        let near = maze
            .shutters
            .iter()
            .filter(|s| s.lockdown == Some(group))
            .filter_map(|s| dist[at(s.at)])
            .min()
            .unwrap();
        assert!(near <= 8, "group {group:?} is {near} tiles from the start");
    }
}

#[test]
fn maze_2_3_combines_everything() {
    let maze = &stage(1)[2];
    assert!(maze.shutters.iter().any(|s| s.lockdown.is_none()));
    assert!(maze.shutters.iter().any(|s| s.lockdown.is_some()));
    assert!(maze.lockdown_seconds.is_some());
    assert!(cells().any(|c| matches!(maze.tile(c), Tile::Flap(_))));
    assert!(!maze.ducts.is_empty());
    assert_eq!(maze.hunters.len(), 4);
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
    use super::hunters::Pack;
    use super::play_tests::{DT, Log, build, station, tuning};
    let mut app = build(tuning(true), s, None);
    single_threaded(&mut app);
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
        if log.lives_lost > lost {
            lost = log.lives_lost;
            played.losses.push(before);
        }
        if log.cleared > 0 {
            played.cleared = true;
            played.mazes.push(since);
            break;
        }
        let index = station(&app).index;
        if index != maze {
            maze = index;
            played.mazes.push(since);
            since = 0.0;
        }
    }
    played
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
}

/// A perfect Stage's score from the Stage files and tuning ("Scoring"):
/// every Node, Breaker and clear, the Stage clear and no-miss bonuses, and
/// every hunter earthed on every Breaker. `chained` counts the doc's chain:
/// each maze's Breakers thrown inside one surge, so the places carry on
/// (300, 600, 900, ...), instead of a fresh count per Breaker.
pub fn perfect_score(s: usize, t: &MazeTuning, chained: bool) -> u64 {
    let sc = &t.score;
    let mut score = sc.stage_clear + sc.no_miss;
    for maze in stage(s) {
        score += u64::from(maze.nodes_total) * sc.node
            + maze.breakers.len() as u64 * sc.breaker
            + sc.maze_clear;
        let hunters = maze.hunters.len() as u64;
        let breakers = maze.breakers.len() as u64;
        let places = |n: u64| n * (n + 1) / 2;
        score += sc.earth
            * if chained {
                places(hunters * breakers)
            } else {
                breakers * places(hunters)
            };
    }
    score
}

/// The balance figure, reported and not yet enforced (the doc: the
/// 24,000–36,000 band becomes a hard check once the Stages are tuned).
/// `cargo test balance_figure -- --nocapture` prints it.
#[test]
fn balance_figure() {
    let t = MazeTuning::default();
    for s in 0..2 {
        let once = perfect_score(s, &t, false);
        let chained = perfect_score(s, &t, true);
        println!(
            "Stage {}: perfect {once} earthing once a Breaker, {chained} chaining every Breaker",
            s + 1
        );
        assert!(once <= chained);
    }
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
        let pace = Station::pace_seconds(std::slice::from_ref(&maze), s, &t);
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
            "Stage {}: {:.1} s at pace",
            s + 1,
            Station::pace_seconds(&stage(s), s, &t)
        );
        let p = play_stage(s, 600.0);
        println!(
            "  autopilot: cleared {} in {:.1} s {:?}, {} lives lost; frames {:.2} ms on average, {:.1} ms at worst",
            p.cleared,
            p.seconds,
            p.mazes
                .iter()
                .map(|m| format!("{m:.1}"))
                .collect::<Vec<_>>(),
            p.losses.len(),
            p.total_ms / (p.seconds / super::play_tests::DT),
            p.worst_ms
        );
        for l in &p.losses {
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
            super::grid::cells().filter(|&c| st.maze().has_node(c)).collect()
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
