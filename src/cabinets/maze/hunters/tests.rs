//! The hunters' rules, one at a time (`docs/cabinets/2-maze.md`, "The Coil
//! and the hunters").

use super::super::grid::tests::spec;
use super::super::grid::{DOWN, HunterSpec, LEFT, Maze, RIGHT, UP, cell_center};
use super::*;

const DT: f32 = 1.0 / 60.0;

fn t() -> MazeTuning {
    super::super::tuning::rules()
}

fn hero_at(cell: IVec2) -> HeroSeen {
    HeroSeen {
        cell,
        heading: IVec2::ZERO,
    }
}

fn with_hunters(rows: &[&str], hunters: &[(&str, f32)]) -> super::super::grid::MazeSpec {
    let mut s = spec(rows);
    for &(kind, release_seconds) in hunters {
        s.hunters.push(HunterSpec {
            kind: kind.into(),
            release_seconds,
        });
    }
    s
}

/// Runs the pack for `seconds` with the Hero standing at `hero`.
fn run(pack: &mut Pack, maze: &Maze, hero: IVec2, seconds: f32) -> Vec<Cue> {
    let seen = hero_at(hero);
    let mut cues = Vec::new();
    let mut s = 0.0;
    while s < seconds {
        cues.extend(pack.step(maze, &seen, DT, &t()));
        s += DT;
    }
    cues
}

/// A ring of corridor round a block, the Coil above it with its door
/// opening onto the ring's top side.
const RING: [&str; 9] = [
    "#",
    "#####CC#",
    "######=#",
    "#S...........P#",
    "#.###########.#",
    "#.###########.#",
    "#.###########.#",
    "#.............#",
    "#",
];

#[test]
fn hunters_start_in_the_coil_or_on_the_beat() {
    let mut s = with_hunters(
        &["#", "#S.P...#", "#=#.#", "#CC..#"],
        &[("hob", 3.0), ("warden", 0.0), ("skulk", 3.0)],
    );
    s.beats.insert("warden".into(), vec![(3, 2), (3, 3)]);
    let maze = Maze::parse(&s).unwrap();
    let starts: Vec<_> = Hunter::all_starting(&maze)
        .iter()
        .map(|h| (h.kind, h.mode(), h.home))
        .collect();
    assert_eq!(
        starts,
        vec![
            (HunterKind::Hob, HunterMode::InCoil, IVec2::new(1, 3)),
            (HunterKind::Warden, HunterMode::Out, IVec2::new(3, 2)),
            (HunterKind::Skulk, HunterMode::InCoil, IVec2::new(2, 3)),
        ]
    );
}

#[test]
fn a_hunter_waits_out_its_release_clock_then_stands_in_the_door_then_steps_out() {
    let maze = Maze::parse(&with_hunters(&RING, &[("hob", 3.0)])).unwrap();
    let mut pack = Pack::new(&maze, 0);
    let far = IVec2::new(13, 7);
    let cues = run(&mut pack, &maze, far, 2.9);
    assert!(cues.is_empty());
    assert_eq!(pack.hunters[0].doing, Doing::Wait);
    let mut cues = Vec::new();
    while cues.is_empty() {
        cues = pack.step(&maze, &hero_at(far), DT, &t());
    }
    assert!(
        (pack.clock - 3.0).abs() < 0.02,
        "released at {:.2} s",
        pack.clock
    );
    assert_eq!(cues, vec![Cue::Door(0)]);
    assert_eq!(pack.hunters[0].cell, maze.coil_door);
    assert_eq!(
        pack.hunters[0].mode(),
        HunterMode::InCoil,
        "harmless in the door"
    );
    run(&mut pack, &maze, far, 0.25);
    assert!(matches!(pack.hunters[0].doing, Doing::Door { .. }));
    run(&mut pack, &maze, far, 0.3);
    assert_eq!(pack.hunters[0].mode(), HunterMode::Out);
    assert_eq!(pack.hunters[0].cell.y, 3, "out on the ring");
}

#[test]
fn every_hunter_starts_slower_than_the_hero_and_none_walks_faster() {
    let tuning = MazeTuning::default();
    assert!(tuning.hunters.max_speed < tuning.hero.speed);
    for kind in ALL_KINDS {
        let speed = walk_speed(&tuning, kind, 0);
        assert!(speed < tuning.hero.speed, "{kind:?} at {speed}");
        for step in 0..=3 {
            assert!(walk_speed(&tuning, kind, step) <= tuning.hunters.max_speed);
        }
    }
    let mut fast = t();
    fast.hob.speed = 200.0;
    assert_eq!(
        walk_speed(&fast, HunterKind::Hob, 0),
        fast.hunters.max_speed
    );
}

/// The doc's ramp ("Why it's fun", rule 1, and "Pressure"): every hunter
/// speeds up with the Pressure, and none is ever as fast as the Hero.
#[test]
fn the_ramp_holds() {
    let t = t();
    let at = |kind, step| walk_speed(&t, kind, step);
    for kind in ALL_KINDS {
        for step in 1..=3 {
            assert!(at(kind, step) >= at(kind, step - 1), "{kind:?} speeds up");
        }
    }
}

const ALL_KINDS: [HunterKind; 4] = [
    HunterKind::Hob,
    HunterKind::Skulk,
    HunterKind::Warden,
    HunterKind::Mite,
];

/// #269's hard rule: no hunter is ever faster than the Hero, at any
/// Pressure step, Warden's charge included. Held on the raw numbers (each
/// base speed times the top factor), not only through the cap, in the
/// defaults and in `assets/tuning.ron`.
#[test]
fn no_hunter_is_ever_faster_than_the_hero() {
    let file = crate::tuning::Tuning::parse(include_str!("../../../../assets/tuning.ron"))
        .unwrap()
        .maze;
    for t in [MazeTuning::default(), file] {
        let top = t.pressure.speed_factors.iter().copied().fold(0.0, f32::max);
        let fastest = [
            t.hob.speed,
            t.skulk.speed,
            t.warden.speed,
            t.mite.speed,
            t.warden.charge_speed,
        ]
        .into_iter()
        .fold(0.0, f32::max);
        assert!(
            fastest * top < t.hero.speed,
            "{fastest} px/s × {top} is not below the Hero's {}",
            t.hero.speed
        );
        assert!(t.hunters.max_speed < t.hero.speed);
        for kind in ALL_KINDS {
            for step in 0..=3 {
                assert!(
                    walk_speed(&t, kind, step) < t.hero.speed,
                    "{kind:?} at {step}"
                );
            }
        }
        assert!(super::charge_speed(&t) < t.hero.speed);
    }
}

#[test]
fn a_hunter_never_turns_back_except_at_a_dead_end() {
    // A corridor with a dead end to the right of the door.
    let maze = Maze::parse(&with_hunters(
        &["#", "##C#", "##=#", "#S.....P#"],
        &[("hob", 0.0)],
    ))
    .unwrap();
    let mut pack = Pack::new(&maze, 0);
    // Heading right, away from the Hero on the left: it won't turn back
    // until the dead end.
    pack.hunters[0].cell = IVec2::new(5, 3);
    pack.hunters[0].heading = RIGHT;
    pack.hunters[0].doing = Doing::Walk;
    let mut xs = Vec::new();
    // To the dead end and most of the way back.
    for _ in 0..60 {
        pack.step(&maze, &hero_at(IVec2::new(1, 3)), DT, &t());
        xs.push(pack.hunters[0].position().x);
    }
    let end = cell_center(IVec2::new(7, 3)).x;
    let turn = (0..xs.len())
        .max_by(|&a, &b| xs[a].total_cmp(&xs[b]))
        .unwrap();
    assert!(
        (xs[turn] - end).abs() < 1.0,
        "turned at {} not {end}",
        xs[turn]
    );
    assert!(
        xs[..turn].windows(2).all(|w| w[1] >= w[0]),
        "straight on first"
    );
    assert!(xs[turn + 1..].windows(2).all(|w| w[1] < w[0]), "then back");
}

#[test]
fn hob_chases_by_the_shortest_way() {
    let maze = Maze::parse(&with_hunters(&RING, &[("hob", 0.0)])).unwrap();
    let mut pack = Pack::new(&maze, 0);
    // Out of the door onto the top side at (6, 3).
    run(&mut pack, &maze, IVec2::new(1, 7), 0.4);
    assert_eq!(pack.hunters[0].cell, IVec2::new(6, 2));
    // The Hero at the bottom left is nearer by the left.
    run(&mut pack, &maze, IVec2::new(1, 7), 0.4);
    assert_eq!(pack.hunters[0].heading, LEFT);
    // At the bottom right, by the right.
    let maze = Maze::parse(&with_hunters(&RING, &[("hob", 0.0)])).unwrap();
    let mut pack = Pack::new(&maze, 0);
    run(&mut pack, &maze, IVec2::new(13, 7), 0.8);
    assert_eq!(pack.hunters[0].heading, RIGHT);
}

#[test]
fn skulk_heads_for_the_tile_ahead_of_the_hero_then_chases_it() {
    // A long corridor: the Hero runs right toward the end.
    let maze = Maze::parse(&spec(&["#", "##C#", "##=#", "#S.........P#"])).unwrap();
    let seen = |cell: IVec2, heading: IVec2| HeroSeen { cell, heading };
    assert_eq!(
        lead_cell(&maze, &seen(IVec2::new(3, 3), RIGHT), 4),
        IVec2::new(7, 3)
    );
    // A wall comes first: the furthest open tile short of it.
    assert_eq!(
        lead_cell(&maze, &seen(IVec2::new(9, 3), RIGHT), 4),
        IVec2::new(11, 3)
    );
    assert_eq!(
        lead_cell(&maze, &seen(IVec2::new(3, 3), IVec2::ZERO), 4),
        IVec2::new(3, 3)
    );

    // On the ring, with the Hero on the bottom row running right: Hob would
    // chase by the left, the Hero's short way, but Skulk goes right to
    // meet it coming.
    let ring = |kind: &str| {
        let maze = Maze::parse(&with_hunters(&RING, &[(kind, 0.0)])).unwrap();
        let mut pack = Pack::new(&maze, 0);
        pack.hunters[0].cell = IVec2::new(6, 3);
        pack.hunters[0].doing = Doing::Walk;
        (maze, pack)
    };
    let hero = seen(IVec2::new(6, 7), RIGHT);
    let (maze, mut pack) = ring("hob");
    pack.step(&maze, &hero, DT, &t());
    assert_eq!(pack.hunters[0].heading, LEFT, "Hob takes the short way");
    let (maze, mut pack) = ring("skulk");
    pack.step(&maze, &hero, DT, &t());
    assert_eq!(pack.hunters[0].heading, RIGHT, "Skulk heads it off");
    // Within 3 tiles it chases the Hero itself.
    let (maze, mut pack) = ring("skulk");
    pack.step(&maze, &seen(IVec2::new(4, 3), RIGHT), DT, &t());
    assert_eq!(pack.hunters[0].heading, LEFT, "within 3 tiles it chases");
}

/// Warden on a beat round the top-right of a corridor, the Hero below.
fn warden_maze() -> Maze {
    let mut s = with_hunters(
        &["#", "#=#.....#", "#C#.###.#", "##..###.#", "#S......P#"],
        &[("warden", 0.0)],
    );
    s.beats.insert(
        "warden".into(),
        vec![
            (3, 1),
            (4, 1),
            (5, 1),
            (6, 1),
            (7, 1),
            (7, 2),
            (7, 3),
            (7, 4),
            (6, 4),
            (5, 4),
            (4, 4),
            (3, 4),
            (3, 3),
            (3, 2),
        ],
    );
    Maze::parse(&s).unwrap()
}

#[test]
fn warden_walks_its_beat_and_holds_its_charge_for_the_grace() {
    let maze = warden_maze();
    let mut pack = Pack::new(&maze, 0);
    // The Hero in line with the beat's top row, within sight, during the
    // grace: Warden walks on.
    let cues = run(&mut pack, &maze, IVec2::new(1, 4), 1.9);
    assert!(!cues.contains(&Cue::Flare(0)));
    assert_ne!(pack.hunters[0].cell, maze.beat[0], "it walked");
    assert!(maze.beat.contains(&pack.hunters[0].cell), "on its beat");
}

#[test]
fn warden_flares_charges_to_a_wall_is_dazed_and_goes_back_to_its_beat() {
    let maze = warden_maze();
    let mut pack = Pack::new(&maze, 0);
    // After the grace; the Hero out of its sight unless said otherwise.
    let hidden = IVec2::new(2, 3);
    pack.clock = 3.0;
    pack.hunters[0].cell = IVec2::new(7, 2);
    pack.hunters[0].heading = DOWN;
    // The Hero at the bottom of the right side, in line, 2 tiles down.
    let hero = IVec2::new(7, 4);
    let cues = run(&mut pack, &maze, hero, 0.1);
    assert_eq!(cues, vec![Cue::Flare(0)]);
    assert!(matches!(
        pack.hunters[0].doing,
        Doing::Flare { way: DOWN, .. }
    ));
    let cues = run(&mut pack, &maze, hero, 0.35);
    assert_eq!(cues, vec![Cue::Charge(0)]);
    // It charges down to the wall below row 4 and is dazed there.
    run(&mut pack, &maze, hidden, 0.15);
    assert!(matches!(pack.hunters[0].doing, Doing::Daze { .. }));
    assert_eq!(pack.hunters[0].cell, IVec2::new(7, 4));
    run(&mut pack, &maze, hidden, 1.0);
    assert_eq!(pack.hunters[0].doing, Doing::Walk);
}

#[test]
fn warden_cannot_see_through_a_bulkhead_or_past_its_sight() {
    let maze = warden_maze();
    assert_eq!(
        line_of_sight(&maze, IVec2::new(3, 1), IVec2::new(7, 1), 10),
        Some(RIGHT)
    );
    assert_eq!(
        line_of_sight(&maze, IVec2::new(3, 1), IVec2::new(7, 1), 3),
        None
    );
    assert_eq!(
        line_of_sight(&maze, IVec2::new(4, 1), IVec2::new(4, 4), 10),
        None
    );
    assert_eq!(
        line_of_sight(&maze, IVec2::new(3, 1), IVec2::new(4, 4), 10),
        None
    );
}

#[test]
fn only_a_hunter_out_in_the_maze_touches_the_hero() {
    let maze = Maze::parse(&with_hunters(&RING, &[("hob", 0.0)])).unwrap();
    let mut pack = Pack::new(&maze, 0);
    let coil = cell_center(pack.hunters[0].cell);
    assert_eq!(pack.touching(coil, &t()), None, "in the Coil");
    pack.hunters[0].doing = Doing::Walk;
    assert_eq!(pack.touching(coil + Vec2::new(5.0, 0.0), &t()), Some(0));
    assert_eq!(pack.touching(coil + Vec2::new(6.0, 0.0), &t()), None);
}

#[test]
fn a_reset_sends_every_hunter_home_and_restarts_the_clocks() {
    let maze = Maze::parse(&with_hunters(&RING, &[("hob", 0.0)])).unwrap();
    let mut pack = Pack::new(&maze, 0);
    run(&mut pack, &maze, IVec2::new(1, 7), 3.0);
    assert_eq!(pack.hunters[0].mode(), HunterMode::Out);
    pack.reset(&maze, &t());
    assert_eq!(
        pack.hunters[0],
        Hunter::starting(&maze, HunterKind::Hob, 0.0, 0)
    );
    assert_eq!(pack.clock, 0.0);
    assert_eq!(pack.hunters[0].facing(), UP);
}

// Killed hunters: a spark home, and formed again.

#[test]
fn a_killed_hunter_runs_home_as_a_spark_and_forms_again() {
    let hero = IVec2::new(1, 7);
    let maze = Maze::parse(&with_hunters(&RING, &[("hob", 0.0)])).unwrap();
    let mut pack = Pack::new(&maze, 0);
    run(&mut pack, &maze, hero, 0.8);
    assert_eq!(pack.hunters[0].mode(), HunterMode::Out);
    pack.kill(0);
    assert_eq!(pack.hunters[0].mode(), HunterMode::Killed);
    assert!(
        pack.touching_in(HunterMode::Out, pack.hunters[0].position(), &t())
            .is_none()
    );
    // Home through the door to the Coil, fast (it is only a few tiles).
    let mut s = 0.0;
    while !matches!(pack.hunters[0].doing, Doing::Reform { .. }) && s < 2.0 {
        run(&mut pack, &maze, hero, DT);
        s += DT;
    }
    assert!(s < 0.4, "a spark runs home at 240 px/s, took {s:.2} s");
    assert_eq!(maze.tile(pack.hunters[0].cell), Tile::Coil);
    let cues = run(&mut pack, &maze, hero, 2.05);
    assert_eq!(cues, vec![Cue::Door(0)], "formed again in 2 s, at the door");
    run(&mut pack, &maze, hero, 0.4);
    assert_eq!(pack.hunters[0].mode(), HunterMode::Out);
}

// Pressure's hunters and closing tiles.

#[test]
fn a_step_sends_its_hunters_out_one_by_one() {
    let mut s = with_hunters(&RING, &[("hob", 0.0)]);
    s.steps = vec![super::super::grid::StepSpec {
        hunters: vec![super::super::grid::StepHunters {
            kind: "mite".into(),
            count: 2,
        }],
    }];
    let maze = Maze::parse(&s).unwrap();
    let mut pack = Pack::new(&maze, 0);
    let far = IVec2::new(1, 7);
    run(&mut pack, &maze, far, 1.0);
    pack.send_out(&maze, 2, &t());
    assert_eq!(pack.hunters.len(), 1, "LOCKDOWN sends nobody here");
    pack.send_out(&maze, 1, &t());
    assert_eq!(pack.hunters.len(), 3);
    assert!(pack.hunters[1..].iter().all(|h| h.kind == HunterKind::Mite
        && h.from_step == 1
        && maze.tile(h.cell) == Tile::Coil));
    let cues = run(&mut pack, &maze, far, DT);
    assert_eq!(cues, vec![Cue::Door(1)], "the first at once");
    let cues = run(&mut pack, &maze, far, t().hunters.door_seconds);
    assert_eq!(cues, vec![Cue::Door(2)], "the next a doorway later");
}

#[test]
fn a_mite_wobbles_but_comes_for_the_hero() {
    // A grid of short loops: a Mite takes the second-best way now and then
    // yet still reaches the Hero.
    let rows = [
        "#",
        "#####CC#",
        "######=#",
        "#S...........P#",
        "#.#.#.#.#.#.#.#",
        "#.............#",
        "#.#.#.#.#.#.#.#",
        "#.............#",
        "#",
    ];
    let maze = Maze::parse(&with_hunters(&rows, &[("mite", 0.0)])).unwrap();
    let hero = IVec2::new(1, 7);
    let mut wobbles = 0;
    for seed in 0..8 {
        let mut pack = Pack::new(&maze, seed);
        let mut s = 0.0;
        let mut was = pack.hunters[0].cell;
        let mut steps = Vec::new();
        while pack.touching(cell_center(hero), &t()).is_none() && s < 6.0 {
            run(&mut pack, &maze, hero, DT);
            s += DT;
            if pack.hunters[0].cell != was {
                steps.push(pack.hunters[0].cell);
                was = pack.hunters[0].cell;
            }
        }
        assert!(s < 6.0, "seed {seed}: the Mite never got there");
        // The shortest way is 2 out of the door, then 6 along and 4 down.
        if steps.len() > 13 {
            wobbles += 1;
        }
    }
    assert!(wobbles > 0, "the Mites never wobbled");
}

#[test]
fn a_killed_mite_is_spent_and_stays_spent_after_a_lost_life() {
    let maze = Maze::parse(&with_hunters(&RING, &[("hob", 0.0), ("mite", 0.0)])).unwrap();
    let mut pack = Pack::new(&maze, 0);
    run(&mut pack, &maze, IVec2::new(1, 7), 1.5);
    pack.kill(1);
    assert_eq!(pack.hunters[1].mode(), HunterMode::Spent);
    let at = pack.hunters[1].position();
    assert_eq!(pack.touching_in(HunterMode::Out, at, &t()), None);
    run(&mut pack, &maze, IVec2::new(1, 7), 5.0);
    assert_eq!(
        pack.hunters[1].mode(),
        HunterMode::Spent,
        "never comes back"
    );
    pack.reset(&maze, &t());
    assert_eq!(pack.hunters[1].mode(), HunterMode::Spent);
    assert_eq!(pack.hunters[0].mode(), HunterMode::InCoil);
}

#[test]
fn a_lost_life_keeps_the_pressure_and_its_hunters() {
    let mut s = with_hunters(&RING, &[("hob", 1.5)]);
    s.steps = vec![super::super::grid::StepSpec {
        hunters: vec![
            super::super::grid::StepHunters {
                kind: "skulk".into(),
                count: 1,
            },
            super::super::grid::StepHunters {
                kind: "mite".into(),
                count: 2,
            },
        ],
    }];
    let maze = Maze::parse(&s).unwrap();
    let mut pack = Pack::new(&maze, 0);
    run(&mut pack, &maze, IVec2::new(1, 7), 2.0);
    pack.step = 1;
    pack.send_out(&maze, 1, &t());
    run(&mut pack, &maze, IVec2::new(1, 7), 2.0);
    pack.kill(2);
    pack.reset(&maze, &t());
    assert_eq!(pack.step, 1, "the Pressure stays");
    assert_eq!(pack.clock, 0.0);
    let kinds: Vec<_> = pack.hunters.iter().map(|h| (h.kind, h.mode())).collect();
    assert_eq!(
        kinds,
        vec![
            (HunterKind::Hob, HunterMode::InCoil),
            (HunterKind::Skulk, HunterMode::InCoil),
            (HunterKind::Mite, HunterMode::Spent),
            (HunterKind::Mite, HunterMode::InCoil),
        ]
    );
    // Back out after the opening hunters, a doorway apart.
    let releases: Vec<f32> = pack.hunters.iter().map(|h| h.release_seconds).collect();
    let door = t().hunters.door_seconds;
    assert_eq!(releases[0], 1.5);
    assert!((releases[1] - (1.5 + door)).abs() < 1e-5);
    assert!((releases[3] - (1.5 + 2.0 * door)).abs() < 1e-5);
}

#[test]
fn a_seal_pushes_a_hunter_back_and_a_falling_floor_kills_it() {
    let maze = Maze::parse(&with_hunters(&RING, &[("hob", 0.0), ("mite", 0.0)])).unwrap();
    let mut pack = Pack::new(&maze, 0);
    for h in &mut pack.hunters {
        h.doing = Doing::Walk;
        h.cell = IVec2::new(5, 3);
        h.heading = RIGHT;
    }
    // Hob steps toward (6, 3) and the seal there shuts: back it goes.
    pack.hunters[0].target = Some(IVec2::new(6, 3));
    pack.hunters[0].progress = 0.4;
    pack.hunters[1].cell = IVec2::new(9, 3);
    assert!(pack.tile_closed(&maze, IVec2::new(6, 3), false).is_empty());
    let hob = &pack.hunters[0];
    assert_eq!(
        (hob.cell, hob.target, hob.heading),
        (IVec2::new(5, 3), None, LEFT)
    );
    // Standing on a tile as it seals: pushed off the way it came.
    pack.hunters[0].cell = IVec2::new(6, 3);
    pack.hunters[0].heading = RIGHT;
    pack.tile_closed(&maze, IVec2::new(6, 3), false);
    assert_eq!(pack.hunters[0].cell, IVec2::new(5, 3));
    // The floor falls under the Mite and Hob: both fall.
    pack.hunters[0].cell = IVec2::new(9, 3);
    assert_eq!(pack.tile_closed(&maze, IVec2::new(9, 3), true), vec![0, 1]);
    assert_eq!(pack.hunters[0].mode(), HunterMode::Killed);
    assert_eq!(pack.hunters[1].mode(), HunterMode::Spent);
}

#[test]
fn hunters_speed_up_with_the_pressure() {
    let maze = Maze::parse(&with_hunters(&RING, &[("hob", 0.0)])).unwrap();
    let travelled = |step: usize| {
        let mut pack = Pack::new(&maze, 0);
        pack.step = step;
        run(&mut pack, &maze, IVec2::new(1, 7), 0.4);
        let start = pack.hunters[0].position();
        run(&mut pack, &maze, IVec2::new(1, 7), 0.5);
        pack.hunters[0].position().distance(start)
    };
    assert!(
        travelled(3) > travelled(0) * 1.2,
        "{} vs {}",
        travelled(3),
        travelled(0)
    );
}

#[test]
fn a_sleeping_warden_stands_on_its_beat_until_its_step() {
    let mut maze = warden_maze();
    maze.warden_wakes_at = Some(1);
    let mut pack = Pack::new(&maze, 0);
    let home = pack.hunters[0].cell;
    // The Hero in plain sight down its line, after the grace: still asleep.
    run(&mut pack, &maze, IVec2::new(7, 4), 3.0);
    assert!(pack.asleep(0, &maze));
    assert_eq!(
        (pack.hunters[0].cell, pack.hunters[0].doing),
        (home, Doing::Walk)
    );
    // ALARM wakes it, and it walks on.
    pack.step = 1;
    assert!(!pack.asleep(0, &maze));
    run(&mut pack, &maze, IVec2::new(1, 4), 1.0);
    assert_ne!(pack.hunters[0].cell, home);
}

/// Two Hobs out on the ring, both heading for the Hero at the bottom left:
/// A along the top side, B along the bottom, nearer.
fn two_hobs() -> (Maze, Pack) {
    let maze = Maze::parse(&with_hunters(&RING, &[("hob", 0.0), ("hob", 0.0)])).unwrap();
    let mut pack = Pack::new(&maze, 0);
    for (h, cell) in pack
        .hunters
        .iter_mut()
        .zip([IVec2::new(6, 3), IVec2::new(8, 7)])
    {
        h.cell = cell;
        h.heading = LEFT;
        h.doing = Doing::Walk;
    }
    (maze, pack)
}

fn path(maze: &Maze, from: IVec2, to: IVec2) -> u32 {
    maze.distances_to(to, Mover::Hunter)[super::super::grid::index(from)].unwrap()
}

/// #269: one hunter hunts the Hero; the other keeps out of its way.
#[test]
fn only_the_nearest_hunter_chases_and_the_other_keeps_away() {
    let (maze, mut pack) = two_hobs();
    let hero = IVec2::new(1, 7);
    let keep = t().hunters.keep_away_tiles;
    let mut caught = false;
    for _ in 0..(3.0 / DT) as usize {
        pack.step(&maze, &hero_at(hero), DT, &t());
        assert_eq!(pack.chaser, Some(1), "B, the nearer, chases");
        let a = pack.hunters[0].cell;
        assert!(path(&maze, a, hero) > keep, "A came within {keep} at {a}");
        caught |= pack.touching(cell_center(hero), &t()) == Some(1);
    }
    assert!(caught, "B reaches the Hero");
}

#[test]
fn a_killed_chaser_hands_over_to_the_next_nearest() {
    let (maze, mut pack) = two_hobs();
    let hero = hero_at(IVec2::new(1, 7));
    pack.step(&maze, &hero, DT, &t());
    assert_eq!(pack.chaser, Some(1));
    pack.kill(1);
    pack.step(&maze, &hero, DT, &t());
    assert_eq!(pack.chaser, Some(0));
    pack.reset(&maze, &t());
    assert_eq!(pack.chaser, None, "a lost life clears it");
}

#[test]
fn a_patroller_near_the_hero_turns_back_rather_than_close_its_way() {
    let (maze, mut pack) = two_hobs();
    // The Hero on the top side, A two tiles right of it heading at it; B
    // is the chaser.
    let hero = IVec2::new(4, 3);
    pack.hunters[0].cell = IVec2::new(6, 3);
    pack.chaser = Some(1);
    run(&mut pack, &maze, hero, 0.6);
    assert_eq!(pack.hunters[0].heading, RIGHT, "turned back");
    assert!(path(&maze, pack.hunters[0].cell, hero) > 2);
}

#[test]
fn warden_is_never_the_chaser() {
    let mut s = with_hunters(&RING, &[("warden", 0.0)]);
    s.beats
        .insert("warden".into(), vec![(9, 3), (10, 3), (11, 3), (12, 3)]);
    let maze = Maze::parse(&s).unwrap();
    let mut pack = Pack::new(&maze, 0);
    run(&mut pack, &maze, IVec2::new(1, 7), 1.0);
    assert_eq!(pack.chaser, None);
}
