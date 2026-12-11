//! The hunters' rules, one at a time (`docs/cabinets/2-maze.md`, "The Coil
//! and the hunters").

use super::super::grid::tests::spec;
use super::super::grid::{DOWN, DuctSpec, HunterSpec, LEFT, Maze, RIGHT, UP, cell_center};
use super::*;

const DT: f32 = 1.0 / 60.0;

fn t() -> MazeTuning {
    MazeTuning::default()
}

fn hero_at(cell: IVec2) -> HeroSeen {
    HeroSeen {
        cell,
        cells: vec![cell],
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
fn run(pack: &mut Pack, maze: &mut Maze, hero: IVec2, seconds: f32) -> Vec<Cue> {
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
fn hunters_start_in_the_coil_on_the_beat_or_in_the_ducts() {
    let mut s = with_hunters(
        &["#", "#S.P..1#", "#=#.#", "#CC..#"],
        &[
            ("hob", 3.0),
            ("warden", 0.0),
            ("latch", 3.0),
            ("skulk", 3.0),
        ],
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
            (HunterKind::Latch, HunterMode::InCoil, IVec2::new(2, 3)),
            (HunterKind::Skulk, HunterMode::InDucts, IVec2::new(6, 1)),
        ]
    );
}

#[test]
fn a_hunter_waits_out_its_release_clock_then_stands_in_the_door_then_steps_out() {
    let mut maze = Maze::parse(&with_hunters(&RING, &[("hob", 3.0)])).unwrap();
    let mut pack = Pack::new(&maze, 0);
    let far = IVec2::new(13, 7);
    let cues = run(&mut pack, &mut maze, far, 2.9);
    assert!(cues.is_empty());
    assert_eq!(pack.hunters[0].doing, Doing::Wait);
    let mut cues = Vec::new();
    while cues.is_empty() {
        cues = pack.step(&mut maze, &hero_at(far), DT, &t());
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
    run(&mut pack, &mut maze, far, 0.45);
    assert!(matches!(pack.hunters[0].doing, Doing::Door { .. }));
    run(&mut pack, &mut maze, far, 0.6);
    assert_eq!(pack.hunters[0].mode(), HunterMode::Out);
    assert_eq!(pack.hunters[0].cell.y, 3, "out on the ring");
}

#[test]
fn no_hunter_walks_as_fast_as_the_hero() {
    let tuning = t();
    assert!(tuning.hunters.max_speed < tuning.hero.speed);
    let mut maze = Maze::parse(&with_hunters(&RING, &[])).unwrap();
    maze.speed_factor = 1.1;
    for kind in [
        HunterKind::Hob,
        HunterKind::Warden,
        HunterKind::Latch,
        HunterKind::Skulk,
    ] {
        assert!(walk_speed(&tuning, kind, &maze) <= tuning.hunters.max_speed);
    }
    // Hob: 50 x 1.1 = 55, held at 54; and 50 at the start of a normal maze.
    assert_eq!(walk_speed(&tuning, HunterKind::Hob, &maze), 54.0);
    maze.speed_factor = 1.0;
    assert_eq!(walk_speed(&tuning, HunterKind::Hob, &maze), 50.0);
    // The last 20 Nodes speed everyone up by 10%.
    maze.nodes_left = 20;
    let latch = walk_speed(&tuning, HunterKind::Latch, &maze);
    assert!((latch - 50.6).abs() < 1e-4, "{latch}");
}

#[test]
fn a_hunter_never_turns_back_except_at_a_dead_end() {
    // A corridor with a dead end to the right of the door.
    let mut maze = Maze::parse(&with_hunters(
        &["#", "##C#", "##=#", "#S.....P#"],
        &[("latch", 0.0)],
    ))
    .unwrap();
    let mut pack = Pack::new(&maze, 0);
    // Heading right, away from the Hero on the left: it won't turn back
    // until the dead end.
    pack.hunters[0].cell = IVec2::new(5, 3);
    pack.hunters[0].heading = RIGHT;
    pack.hunters[0].doing = Doing::Walk;
    let mut xs = Vec::new();
    // 1.5 s: to the dead end and most of the way back.
    for _ in 0..90 {
        pack.step(&mut maze, &hero_at(IVec2::new(1, 3)), DT, &t());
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
fn hob_follows_a_fresh_trail_round_the_long_way_and_cuts_across_a_cold_one() {
    let mut maze = Maze::parse(&with_hunters(&RING, &[("hob", 0.0)])).unwrap();
    let mut pack = Pack::new(&maze, 0);
    // Out of the door onto the top side at (6, 3).
    run(&mut pack, &mut maze, IVec2::new(1, 7), 0.6);
    assert_eq!(pack.hunters[0].cell, IVec2::new(6, 2));
    // A fresh trail runs right from (7, 3) and round; the Hero is at the
    // bottom left, nearer by the left.
    for x in 7..14 {
        pack.mark(IVec2::new(x, 3));
    }
    let hero = IVec2::new(1, 7);
    run(&mut pack, &mut maze, hero, 0.5);
    assert_eq!(pack.hunters[0].heading, RIGHT, "along the trail");

    // The same, with the trail 8 s old: it takes the short way.
    let mut maze = Maze::parse(&with_hunters(&RING, &[("hob", 0.0)])).unwrap();
    let mut pack = Pack::new(&maze, 0);
    run(&mut pack, &mut maze, IVec2::new(1, 7), 0.6);
    for x in 7..14 {
        pack.mark(IVec2::new(x, 3));
    }
    pack.clock += 8.0;
    run(&mut pack, &mut maze, hero, 0.5);
    assert_eq!(pack.hunters[0].heading, LEFT, "the trail is cold");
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
    let mut maze = warden_maze();
    let mut pack = Pack::new(&maze, 0);
    // The Hero in line with the beat's top row, within sight, during the
    // grace: Warden walks on.
    let cues = run(&mut pack, &mut maze, IVec2::new(1, 4), 2.9);
    assert!(!cues.contains(&Cue::Flare(0)));
    assert_ne!(pack.hunters[0].cell, maze.beat[0], "it walked");
    assert!(maze.beat.contains(&pack.hunters[0].cell), "on its beat");
}

#[test]
fn warden_flares_charges_to_a_wall_is_dazed_and_goes_back_to_its_beat() {
    let mut maze = warden_maze();
    let mut pack = Pack::new(&maze, 0);
    // After the grace; the Hero out of its sight unless said otherwise.
    let hidden = IVec2::new(2, 3);
    pack.clock = 3.0;
    pack.hunters[0].cell = IVec2::new(7, 2);
    pack.hunters[0].heading = DOWN;
    // The Hero at the bottom of the right side, in line, 2 tiles down.
    let hero = IVec2::new(7, 4);
    let cues = run(&mut pack, &mut maze, hero, 0.1);
    assert_eq!(cues, vec![Cue::Flare(0)]);
    assert!(matches!(
        pack.hunters[0].doing,
        Doing::Flare { way: DOWN, .. }
    ));
    let cues = run(&mut pack, &mut maze, hero, 0.35);
    assert_eq!(cues, vec![Cue::Charge(0)]);
    // It charges down to the wall below row 4 and is dazed there.
    run(&mut pack, &mut maze, hidden, 0.25);
    assert!(matches!(pack.hunters[0].doing, Doing::Daze { .. }));
    assert_eq!(pack.hunters[0].cell, IVec2::new(7, 4));
    run(&mut pack, &mut maze, hidden, 1.0);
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
fn latch_shuts_each_door_behind_it_but_never_on_the_hero() {
    let mut maze = Maze::parse(&with_hunters(
        &["#", "##C#", "##=#", "#S.D.D.a..P#"],
        &[("latch", 0.0)],
    ))
    .unwrap();
    let mut pack = Pack::new(&maze, 0);
    // The Hero far right: Latch walks through both doors.
    let hero = IVec2::new(10, 3);
    let mut cues = run(&mut pack, &mut maze, hero, 0.6);
    // The lockdown shutter at (7, 3) starts shut; open it for the walk.
    maze.shutter_mut(IVec2::new(7, 3)).unwrap().shut = false;
    cues.extend(run(&mut pack, &mut maze, hero, 2.0));
    assert!(cues.contains(&Cue::Clank(IVec2::new(3, 3))));
    assert!(cues.contains(&Cue::Clank(IVec2::new(5, 3))));
    assert!(maze.shutter(IVec2::new(3, 3)).unwrap().shut);
    assert!(
        !cues.contains(&Cue::Clank(IVec2::new(7, 3))),
        "lockdown shutters aren't Latch's"
    );

    // With the Hero standing in the doorway Latch walks through, it waits.
    let mut maze = Maze::parse(&with_hunters(
        &["#", "##C#", "##=#", "#S.D....P#"],
        &[("latch", 0.0)],
    ))
    .unwrap();
    let mut pack = Pack::new(&maze, 0);
    let door = IVec2::new(3, 3);
    pack.hunters[0].cell = IVec2::new(2, 3);
    pack.hunters[0].doing = Doing::Walk;
    let seen = HeroSeen {
        cell: IVec2::new(6, 3),
        cells: vec![door],
    };
    for _ in 0..40 {
        pack.step(&mut maze, &seen, DT, &t());
    }
    assert!(!maze.shutter(door).unwrap().shut);
    assert!(maze.shutter(door).unwrap().waiting.is_some());
}

#[test]
fn a_door_shut_in_a_hunters_face_turns_it_back() {
    let mut maze = Maze::parse(&with_hunters(
        &["#", "##C#", "##=#", "#S.D....P#"],
        &[("hob", 0.0)],
    ))
    .unwrap();
    let mut pack = Pack::new(&maze, 0);
    pack.hunters[0].cell = IVec2::new(5, 3);
    pack.hunters[0].doing = Doing::Walk;
    let hero = IVec2::new(1, 3);
    run(&mut pack, &mut maze, hero, 0.2);
    assert_eq!(pack.hunters[0].heading, LEFT);
    // It walks into the door's tile; the door shuts on it.
    while pack.hunters[0].cell.x > 4 || pack.hunters[0].target.is_none() {
        pack.step(&mut maze, &hero_at(hero), DT, &t());
    }
    maze.shut_door(IVec2::new(3, 3), 4.0, &[hero]);
    run(&mut pack, &mut maze, hero, 0.5);
    let h = &pack.hunters[0];
    assert!(h.cell.x >= 4, "kept off the shut door: {}", h.cell);
}

/// Grilles 1 and 2 at either end of a long corridor, Skulk's ducts.
fn skulk_maze() -> Maze {
    let mut s = with_hunters(
        &["#", "##C#", "##=#", "#1S..............2P#"],
        &[("skulk", 2.0)],
    );
    s.ducts.push(DuctSpec { from: 1, to: 2 });
    Maze::parse(&s).unwrap()
}

#[test]
fn skulk_surfaces_at_the_nearest_grille_far_enough_away_after_a_rattle() {
    let mut maze = skulk_maze();
    let mut pack = Pack::new(&maze, 0);
    // The Hero next to grille 1: Skulk comes up at grille 2.
    let hero = IVec2::new(3, 3);
    let cues = run(&mut pack, &mut maze, hero, 2.05);
    assert_eq!(cues, vec![Cue::Rattle(IVec2::new(17, 3))]);
    assert_eq!(
        pack.hunters[0].mode(),
        HunterMode::InDucts,
        "harmless while it rattles"
    );
    run(&mut pack, &mut maze, hero, 1.0);
    assert!(matches!(pack.hunters[0].doing, Doing::Hunt { .. }));
    assert_eq!(pack.hunters[0].mode(), HunterMode::Out);
    run(&mut pack, &mut maze, hero, 0.5);
    assert_eq!(pack.hunters[0].heading, LEFT, "it hunts the Hero");
    // After 6 s of hunting it dives into the nearest grille.
    run(&mut pack, &mut maze, IVec2::new(16, 3), 5.6);
    assert!(
        !matches!(pack.hunters[0].doing, Doing::Hunt { .. }),
        "6 s is up"
    );
    run(&mut pack, &mut maze, IVec2::new(16, 3), 3.0);
    assert!(matches!(pack.hunters[0].doing, Doing::Under { .. }));
}

#[test]
fn skulk_never_surfaces_too_close() {
    let maze = skulk_maze();
    assert_eq!(
        surfacing_grille(&maze, IVec2::new(3, 3), 4),
        Some(IVec2::new(17, 3))
    );
    assert_eq!(
        surfacing_grille(&maze, IVec2::new(15, 3), 4),
        Some(IVec2::new(1, 3))
    );
    assert_eq!(surfacing_grille(&maze, IVec2::new(9, 3), 9), None);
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
    let mut maze = Maze::parse(&with_hunters(&RING, &[("hob", 0.0)])).unwrap();
    let mut pack = Pack::new(&maze, 0);
    run(&mut pack, &mut maze, IVec2::new(1, 7), 3.0);
    assert_eq!(pack.hunters[0].mode(), HunterMode::Out);
    pack.reset(&maze);
    assert_eq!(
        pack.hunters[0],
        Hunter::starting(&maze, HunterKind::Hob, 0.0, 0)
    );
    assert_eq!(pack.clock, 0.0);
    assert_eq!(pack.hunters[0].facing(), UP);
}

// The surge (slice C): grounding, fleeing, earthing and re-forming.

/// Hob out on the ring, walking: released at once and run until clear of
/// the doorway.
fn hob_out_on_the_ring(hero: IVec2) -> (Maze, Pack) {
    let mut maze = Maze::parse(&with_hunters(&RING, &[("hob", 0.0)])).unwrap();
    let mut pack = Pack::new(&maze, 0);
    run(&mut pack, &mut maze, hero, 1.0);
    assert_eq!(pack.hunters[0].mode(), HunterMode::Out);
    (maze, pack)
}

/// Path length walked over `seconds`.
fn walked(pack: &mut Pack, maze: &mut Maze, hero: IVec2, seconds: f32) -> f32 {
    let seen = hero_at(hero);
    let mut at = pack.hunters[0].position();
    let mut path = 0.0;
    let mut s = 0.0;
    while s < seconds {
        pack.step(maze, &seen, DT, &t());
        let now = pack.hunters[0].position();
        path += (now - at).length();
        at = now;
        s += DT;
    }
    path
}

#[test]
fn a_surge_grounds_the_hunters_out_in_the_maze_and_turns_them_round() {
    let hero = IVec2::new(1, 7);
    let (mut maze, mut pack) = hob_out_on_the_ring(hero);
    let heading = pack.hunters[0].heading;
    pack.ground();
    let h = &pack.hunters[0];
    assert_eq!(h.mode(), HunterMode::Grounded);
    assert_eq!(h.heading, -heading, "it turned round at once");
    let path = walked(&mut pack, &mut maze, hero, 1.0);
    assert!((path - 30.0).abs() < 1.0, "30 px/s grounded, walked {path}");
    pack.unground();
    assert_eq!(pack.hunters[0].mode(), HunterMode::Out);
}

#[test]
fn a_hunter_in_the_coil_or_the_ducts_is_not_grounded() {
    let mut maze = skulk_maze();
    let mut pack = Pack::new(&maze, 0);
    pack.ground();
    assert_eq!(pack.hunters[0].mode(), HunterMode::InDucts);
    let ring = Maze::parse(&with_hunters(&RING, &[("hob", 3.0)])).unwrap();
    let mut coil = Pack::new(&ring, 0);
    coil.ground();
    assert_eq!(coil.hunters[0].mode(), HunterMode::InCoil);
    run(&mut pack, &mut maze, IVec2::new(3, 3), 0.1);
}

#[test]
fn a_grounded_hunter_flees_down_the_longer_way() {
    // A corridor: with the Hero to its left, the way away is right.
    let maze = Maze::parse(&spec(&["#", "#S........P#", "#=#", "#C#"])).unwrap();
    let from = IVec2::new(5, 1);
    assert_eq!(flee(&maze, from, IVec2::new(2, 1), None), Some(RIGHT));
    assert_eq!(flee(&maze, from, IVec2::new(9, 1), None), Some(LEFT));
    // Never straight back unless it must: a dead end sends it back.
    assert_eq!(flee(&maze, from, IVec2::new(2, 1), Some(RIGHT)), Some(LEFT));
    // At the far end, having run right, the only way is back.
    let end = IVec2::new(10, 1);
    assert_eq!(flee(&maze, end, IVec2::new(2, 1), Some(LEFT)), Some(LEFT));
}

#[test]
fn a_grounded_warden_stops_its_charge_and_walks() {
    let mut maze = warden_maze();
    let mut pack = Pack::new(&maze, 0);
    pack.hunters[0].doing = Doing::Charge { way: DOWN };
    pack.ground();
    assert_eq!(pack.hunters[0].doing, Doing::Walk);
    assert_eq!(pack.hunters[0].mode(), HunterMode::Grounded);
    pack.clock = 5.0;
    // In line and in sight, but grounded: no flare.
    let cues = run(&mut pack, &mut maze, IVec2::new(7, 4), 1.0);
    assert!(!cues.iter().any(|c| matches!(c, Cue::Flare(_))));
}

#[test]
fn an_earthed_hunter_runs_home_as_a_spark_and_re_forms_un_grounded() {
    let hero = IVec2::new(1, 7);
    let (mut maze, mut pack) = hob_out_on_the_ring(hero);
    pack.ground();
    pack.earth(0, &t());
    assert_eq!(pack.hunters[0].mode(), HunterMode::Earthed);
    assert!(
        pack.touching_in(HunterMode::Out, cell_center(hero), &t())
            .is_none()
    );
    // Home through the door to the Coil, fast (it is only a few tiles).
    let mut s = 0.0;
    while !matches!(pack.hunters[0].doing, Doing::Reform { .. }) && s < 2.0 {
        run(&mut pack, &mut maze, hero, DT);
        s += DT;
    }
    assert!(s < 0.5, "a spark runs home at 150 px/s, took {s:.2} s");
    assert_eq!(maze.tile(pack.hunters[0].cell), Tile::Coil);
    let cues = run(&mut pack, &mut maze, hero, 2.05);
    assert_eq!(cues, vec![Cue::Door(0)], "formed again in 2 s, at the door");
    run(&mut pack, &mut maze, hero, 0.6);
    let h = &pack.hunters[0];
    assert_eq!(h.mode(), HunterMode::Out, "out and un-grounded");
    assert!(!h.grounded);
}

#[test]
fn an_earthed_skulk_drops_back_into_the_ducts() {
    let mut maze = skulk_maze();
    let mut pack = Pack::new(&maze, 0);
    let hero = IVec2::new(3, 3);
    run(&mut pack, &mut maze, hero, 3.2);
    assert!(matches!(pack.hunters[0].doing, Doing::Hunt { .. }));
    pack.ground();
    pack.earth(0, &t());
    assert_eq!(pack.hunters[0].mode(), HunterMode::InDucts);
    assert!(!pack.hunters[0].grounded);
}

#[test]
fn a_grounded_latch_shuts_no_doors() {
    let mut maze = Maze::parse(&with_hunters(
        &["#", "#=#", "#C#", "#.#", "#.D...S..P#"],
        &[("latch", 0.0)],
    ))
    .unwrap();
    let mut pack = Pack::new(&maze, 0);
    pack.hunters[0].doing = Doing::Walk;
    pack.hunters[0].cell = IVec2::new(1, 4);
    pack.hunters[0].grounded = true;
    // The Hero to its left would make it flee right, through the door.
    let cues = run(&mut pack, &mut maze, IVec2::new(0, 4), 0.0);
    assert!(cues.is_empty());
    let cues = run(&mut pack, &mut maze, IVec2::new(1, 3), 1.0);
    assert!(!cues.iter().any(|c| matches!(c, Cue::Clank(_))), "{cues:?}");
    assert!(pack.hunters[0].cell.x >= 3, "it fled through the door");
}
