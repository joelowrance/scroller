use bevy::math::{IVec2, Vec2};

use super::stir::{speed_factor, stirred};
use super::*;
use crate::cabinets::tunneler::field::{CaveIn, Exit, FieldSpec};

const DT: f32 = 1.0 / 60.0;

/// A Field of soil with the given marks; an entry and a Gate are added in
/// the bottom-left and bottom-right corners unless `marks` sets them.
fn field(marks: &[(i32, i32, char)]) -> Field {
    let mut rows = vec![vec!['.'; COLS as usize]; ROWS as usize];
    rows[13][0] = 'E';
    rows[13][19] = 'G';
    for &(x, y, c) in marks {
        rows[y as usize][x as usize] = c;
    }
    Field::parse(&FieldSpec {
        name: "test".into(),
        exit: Exit::Down,
        par: 40.0,
        seed: 7,
        rows: rows.into_iter().map(|r| r.into_iter().collect()).collect(),
    })
    .unwrap()
}

fn at(x: i32, y: i32) -> IVec2 {
    IVec2::new(x, y)
}

/// A run of tunnel along row `y` from `x0` to `x1` inclusive.
fn row(y: i32, x0: i32, x1: i32) -> Vec<(i32, i32, char)> {
    (x0..=x1).map(|x| (x, y, ' ')).collect()
}

/// A run of tunnel down column `x` from `y0` to `y1` inclusive.
fn column(x: i32, y0: i32, y1: i32) -> Vec<(i32, i32, char)> {
    (y0..=y1).map(|y| (x, y, ' ')).collect()
}

fn t() -> TunnelerTuning {
    TunnelerTuning::default()
}

/// Runs the enemies for `seconds` with the Hero standing at `hero`.
fn run(enemies: &mut Enemies, f: &mut Field, hero: IVec2, seconds: f32) -> Vec<EnemyEvent> {
    let t = t();
    let mut events = Vec::new();
    for _ in 0..(seconds / DT).round() as usize {
        events.extend(enemies.tick(f, hero, false, 1.0, DT, &t));
    }
    events
}

/// The first enemy of a kind.
fn of(e: &Enemies, kind: EnemyKind) -> &Enemy {
    e.list
        .iter()
        .find(|x| x.kind == kind)
        .expect("that kind is in the Field")
}

fn one(f: &Field) -> Enemies {
    let e = Enemies::from_field(f);
    assert_eq!(e.list.len(), 1);
    e
}

#[test]
fn a_creep_chases_along_the_tunnels() {
    let mut marks = row(5, 2, 15);
    marks.push((15, 5, 'c'));
    let mut f = field(&marks);
    let mut e = one(&f);
    // 40 px/s is 2.5 tiles a second.
    run(&mut e, &mut f, at(2, 5), 2.0);
    assert_eq!(e.list[0].tile(), at(10, 5));
    assert_eq!(e.list[0].facing, IVec2::NEG_X);
    run(&mut e, &mut f, at(2, 5), 4.0);
    assert_eq!(
        e.list[0].tile(),
        at(2, 5),
        "it catches a Hero who stands still"
    );
}

#[test]
fn a_creep_cuts_through_a_seam_slowly_and_untouchably() {
    // A U of tunnel, or a short cut through a seam.
    let mut marks = row(2, 2, 10);
    marks.extend(column(2, 2, 8));
    marks.extend(column(10, 2, 8));
    marks.extend((3..=9).map(|x| (x, 8, '%')));
    marks.push((10, 8, 'c'));
    let mut f = field(&marks);
    let mut e = one(&f);
    let t = t();
    let hero = at(2, 8);
    let mut in_seam_seen = false;
    for _ in 0..60 {
        e.tick(&mut f, hero, false, 1.0, DT, &t);
        let creep = &e.list[0];
        if creep.in_seam(&f) {
            in_seam_seen = true;
            assert!(!creep.harmful(&f), "nothing in a seam can touch the Hero");
        }
    }
    assert!(in_seam_seen);
    // One second in: one tile at 40 px/s... then 24 px/s in the seam.
    let x = e.list[0].position().x;
    let start = cell_center(at(10, 8)).x;
    assert!((start - x - 24.0).abs() < 1.0, "moved {} px", start - x);
}

#[test]
fn an_enemy_surfaces_after_a_bulge_and_never_beside_the_hero() {
    let t = t();
    let mut marks = row(6, 2, 9);
    // The den, a tunnel tile, behind two tiles of seam.
    marks.extend([(10, 6, '%'), (11, 6, '%'), (12, 6, 'c')]);
    let mut f = field(&marks);
    let mut e = one(&f);

    // Far from the Hero: it comes out with a bulge, which lasts 0.4 s.
    let hero = at(2, 6);
    let mut bulged = false;
    for _ in 0..200 {
        if e.tick(&mut f, hero, false, 1.0, DT, &t) == vec![EnemyEvent::Bulge(at(9, 6))] {
            bulged = true;
            break;
        }
    }
    assert!(bulged);
    run(&mut e, &mut f, hero, t.seam.surface_seconds - 0.05);
    assert!(matches!(e.list[0].state, State::Surfacing { .. }));
    assert_eq!(e.list[0].tile(), at(10, 6), "still in the seam");
    run(&mut e, &mut f, hero, 0.5);
    assert!(e.list[0].tile().x <= 9, "out in the tunnel");
    assert!(e.list[0].harmful(&f));

    // Within 2 tiles of the Hero it waits in the seam.
    let mut f = field(&marks);
    let mut e = one(&f);
    let events = run(&mut e, &mut f, at(8, 6), 3.0);
    assert!(!events.iter().any(|ev| matches!(ev, EnemyEvent::Bulge(_))));
    assert_eq!(e.list[0].tile(), at(10, 6));
    assert!(e.list[0].in_seam(&f));
}

#[test]
fn a_creep_with_no_way_through_waits_at_the_nearest_point() {
    let mut marks = row(3, 5, 12);
    marks.push((12, 3, 'c'));
    let mut f = field(&marks);
    let mut e = one(&f);
    run(&mut e, &mut f, at(2, 8), 5.0);
    assert_eq!(e.list[0].tile(), at(5, 3));
}

#[test]
fn a_seeper_wanders_the_same_way_each_replay_and_never_reverses_in_a_corridor() {
    let mut marks = row(4, 1, 18);
    marks.extend(column(9, 4, 11));
    marks.extend(row(11, 3, 15));
    marks.push((9, 11, 'p'));
    let walk = || {
        let mut f = field(&marks);
        let mut e = one(&f);
        let mut cells = Vec::new();
        for _ in 0..600 {
            e.tick(&mut f, at(0, 13), false, 1.0, DT, &t());
            let c = e.list[0].tile();
            if cells.last() != Some(&c) {
                cells.push(c);
            }
        }
        cells
    };
    let a = walk();
    assert_eq!(a, walk(), "seeded, so a replay is the same");
    // It only turns back at a dead end.
    for w in a.windows(3) {
        if w[0] == w[2] {
            let dead_end = STEPS
                .iter()
                .filter(|&&s| field(&marks).is_open(w[1] + s))
                .count()
                == 1;
            assert!(dead_end, "reversed at {:?}", w[1]);
        }
    }
}

#[test]
fn a_seeper_leaves_a_puddle_every_third_tile() {
    let mut marks = row(4, 1, 18);
    marks.push((18, 4, 'p'));
    let mut f = field(&marks);
    let mut e = one(&f);
    let t = t();
    // 28 px/s: 7 tiles in 4 s.
    let events = run(&mut e, &mut f, at(0, 13), 4.0);
    let puddles: Vec<_> = events
        .iter()
        .filter_map(|ev| match ev {
            EnemyEvent::Puddle(p) => Some(*p),
            _ => None,
        })
        .collect();
    assert_eq!(puddles, vec![at(16, 4), at(13, 4)]);
    assert!(f.puddle_at(at(16, 4)).is_some());
    let left = f.puddle_at(at(16, 4)).unwrap().left;
    assert!(left <= t.enemies.seeper.puddle_seconds && left > 0.0);
}

#[test]
fn a_seeper_keeps_its_distance() {
    let mut marks = row(4, 1, 18);
    marks.push((10, 4, 'p'));
    let mut f = field(&marks);
    let mut e = one(&f);
    e.list[0].facing = IVec2::NEG_X;
    // The Hero 2 tiles to its left: it turns and goes right.
    run(&mut e, &mut f, at(8, 4), 1.0);
    assert!(e.list[0].tile().x > 10, "at {:?}", e.list[0].tile());
}

#[test]
fn an_auger_bores_straight_at_the_hero_through_soil_but_not_clay() {
    let mut f = field(&[(15, 6, 'a')]);
    let mut e = one(&f);
    let t = t();
    // 16 px/s in soil: one tile a second.
    let events = run(&mut e, &mut f, at(5, 6), 3.0);
    assert_eq!(e.list[0].tile(), at(12, 6));
    assert!(events.contains(&EnemyEvent::Bored(at(14, 6))));
    assert_eq!(f.tile(at(13, 6)), Tile::Tunnel, "its tunnels are real");
    // The bigger gap is the axis it takes.
    let mut f = field(&[(10, 2, 'a')]);
    let mut e = one(&f);
    run(&mut e, &mut f, at(9, 12), 1.0);
    assert_eq!(e.list[0].facing, IVec2::Y);
    // Clay stops it on that axis, so it goes round.
    let mut f = field(&[(10, 6, 'a'), (9, 6, ':')]);
    let mut e = one(&f);
    run(&mut e, &mut f, at(2, 6), 0.5);
    assert_ne!(e.list[0].facing, IVec2::NEG_X);
    assert_eq!(f.tile(at(9, 6)), Tile::Clay);
    let _ = t;
}

#[test]
fn an_auger_knocks_out_a_strut_it_drives_into() {
    let mut marks = row(6, 2, 12);
    marks.extend([(6, 6, '='), (12, 6, 'a')]);
    let mut f = field(&marks);
    let mut e = one(&f);
    let events = run(&mut e, &mut f, at(2, 6), 3.0);
    assert!(events.contains(&EnemyEvent::StrutKnocked(at(6, 6))));
    assert!(f.strut_at(at(6, 6)).unwrap().rumble.is_some());
}

#[test]
fn a_sleeper_wakes_when_a_tile_beside_it_opens_then_hunts_like_a_creep() {
    let t = t();
    let mut f = field(&[(8, 6, 's')]);
    let mut e = one(&f);
    assert!(e.list[0].in_soil());
    assert!(!e.list[0].harmful(&f));
    run(&mut e, &mut f, at(2, 2), 2.0);
    assert_eq!(e.list[0].state, State::Asleep, "nothing near it opened");

    // The Hero digs next to it.
    f.dig(at(8, 7));
    f.dig(at(8, 8));
    let events = run(&mut e, &mut f, at(8, 8), DT);
    assert!(events.contains(&EnemyEvent::Woke(at(8, 6))));
    run(
        &mut e,
        &mut f,
        at(8, 8),
        t.enemies.sleeper.wake_seconds - 0.1,
    );
    assert!(matches!(e.list[0].state, State::Waking { .. }), "eye open");
    run(&mut e, &mut f, at(8, 8), 0.2);
    assert_eq!(e.list[0].state, State::Active);
    assert_eq!(f.tile(at(8, 6)), Tile::Tunnel, "it dug itself out");
    run(&mut e, &mut f, at(8, 8), 1.0);
    assert_eq!(e.list[0].tile(), at(8, 8), "and came for the Hero");
}

#[test]
fn the_jolt_stuns_and_knocks_back_but_sparks_off_an_augers_drill() {
    let t = t();
    let mut marks = row(6, 2, 12);
    marks.push((6, 6, 'c'));
    let f = field(&marks);
    let mut e = one(&f);
    // The Hero at (4, 6) facing right: the Jolt covers (5, 6) and (6, 6).
    let hit = e.jolt(&[at(5, 6), at(6, 6)], IVec2::X, &f, &t);
    assert_eq!(hit, Some(JoltHit::Stunned(0)));
    assert_eq!(e.list[0].cell, at(7, 6), "knocked a tile back");
    assert!(!e.list[0].harmful(&f));
    let mut f = f;
    run(&mut e, &mut f, at(4, 6), t.jolt.stun_seconds - 0.1);
    assert_eq!(e.list[0].cell, at(7, 6), "frozen");
    run(&mut e, &mut f, at(4, 6), 0.2);
    assert_eq!(e.list[0].state, State::Active);

    // Not knocked into soil.
    let mut marks = row(6, 2, 6);
    marks.push((6, 6, 'c'));
    let f = field(&marks);
    let mut e = one(&f);
    e.jolt(&[at(5, 6), at(6, 6)], IVec2::X, &f, &t);
    assert_eq!(e.list[0].cell, at(6, 6));

    // An Auger facing the Hero takes nothing; from behind it is stunned.
    let mut marks = row(6, 2, 12);
    marks.push((6, 6, 'a'));
    let f = field(&marks);
    let mut e = one(&f);
    e.list[0].facing = IVec2::NEG_X;
    assert_eq!(
        e.jolt(&[at(5, 6), at(6, 6)], IVec2::X, &f, &t),
        Some(JoltHit::Spark(0))
    );
    e.list[0].facing = IVec2::X;
    assert_eq!(
        e.jolt(&[at(5, 6), at(6, 6)], IVec2::X, &f, &t),
        Some(JoltHit::Stunned(0))
    );
    // Nothing in reach: no hit.
    assert_eq!(e.jolt(&[at(3, 6)], IVec2::X, &f, &t), None);
}

#[test]
fn a_cave_in_buries_whatever_is_in_the_span_and_pays_by_the_crowd() {
    let t = t();
    assert_eq!(burial_points(&[EnemyKind::Creep], &t), 300);
    assert_eq!(burial_points(&[EnemyKind::Creep; 2], &t), 1200);
    assert_eq!(burial_points(&[EnemyKind::Creep; 3], &t), 2700);
    assert_eq!(
        burial_points(&[EnemyKind::Creep, EnemyKind::Auger], &t),
        (300 + 600) * 2
    );

    let mut marks = row(6, 2, 12);
    marks.extend([
        (5, 6, 'c'),
        (6, 6, 'p'),
        (7, 5, '%'),
        (7, 4, 's'),
        (7, 5, '%'),
    ]);
    let f = field(&marks);
    let mut e = Enemies::from_field(&f);
    // A Creep sits in the seam above the span.
    e.list.push(Enemy::new(EnemyKind::Creep, at(7, 5), 1));
    let cave = CaveIn {
        cells: vec![
            at(4, 6),
            at(5, 6),
            at(6, 6),
            at(7, 6),
            at(8, 6),
            at(7, 5),
            at(7, 4),
        ],
    };
    let buried = e.bury(&cave, &f);
    assert_eq!(buried, vec![EnemyKind::Creep, EnemyKind::Seeper]);
    assert_eq!(
        e.list.len(),
        2,
        "the Sleeper in the soil and the seam Creep live"
    );
}

#[test]
fn after_a_lost_life_the_enemies_wait_in_their_dens_until_the_hero_moves() {
    let t = t();
    let mut marks = row(6, 2, 15);
    marks.extend([(15, 6, 'c'), (3, 3, 's')]);
    let mut f = field(&marks);
    let mut e = Enemies::from_field(&f);
    run(&mut e, &mut f, at(2, 6), 1.5);
    assert_ne!(of(&e, EnemyKind::Creep).tile(), at(15, 6));
    e.send_home(&t);
    assert_eq!(of(&e, EnemyKind::Creep).tile(), at(15, 6));
    assert_eq!(
        of(&e, EnemyKind::Sleeper).state,
        State::Asleep,
        "a sleeping Sleeper stays put"
    );
    run(&mut e, &mut f, at(2, 6), t.enemy.den_wait_seconds - 0.1);
    assert_eq!(of(&e, EnemyKind::Creep).tile(), at(15, 6), "waits");
    e.tick(&mut f, at(2, 6), true, 1.0, DT, &t);
    assert_eq!(
        of(&e, EnemyKind::Creep).state,
        State::Active,
        "the Hero moved"
    );
    // Or the wait runs out.
    e.send_home(&t);
    run(&mut e, &mut f, at(2, 6), t.enemy.den_wait_seconds + 0.1);
    assert_eq!(of(&e, EnemyKind::Creep).state, State::Active);
}

#[test]
fn digging_into_a_seam_pushes_its_enemy_out_after_the_bulge() {
    let t = t();
    let mut marks: Vec<_> = (4..=12).map(|x| (x, 6, '%')).collect();
    marks.push((8, 6, 'c'));
    let mut f = field(&marks);
    let mut e = Enemies::from_field(&f);
    // Den tiles are tunnels; put it in the seam to begin with.
    e.list[0] = Enemy::new(EnemyKind::Creep, at(8, 6), 1);
    f.dig(at(8, 5));
    f.dig(at(8, 6));
    let events = e.dug(at(8, 6), &t);
    assert_eq!(events, vec![EnemyEvent::Bulge(at(8, 6))]);
    assert!(!e.list[0].harmful(&f), "harmless while it bulges");
    run(&mut e, &mut f, at(8, 2), t.seam.surface_seconds + DT);
    assert!(e.list[0].harmful(&f));
}

#[test]
fn the_field_stirs_after_forty_seconds() {
    let t = t();
    assert!(!stirred(39.9, &t.field));
    assert!(stirred(40.0, &t.field));
    assert_eq!(speed_factor(10.0, &t.field), 1.0);
    assert_eq!(speed_factor(41.0, &t.field), 1.25);

    // Every Sleeper wakes, and every enemy moves faster.
    let mut marks = row(6, 2, 15);
    marks.extend([(15, 6, 'c'), (3, 2, 's')]);
    let mut f = field(&marks);
    let mut e = Enemies::from_field(&f);
    let events = e.stir(&t);
    assert_eq!(events, vec![EnemyEvent::Woke(at(3, 2))]);
    let mut slow = e.clone();
    let mut f2 = f.clone();
    for _ in 0..60 {
        e.tick(&mut f, at(2, 6), false, 1.25, DT, &t);
        slow.tick(&mut f2, at(2, 6), false, 1.0, DT, &t);
    }
    let gone = |e: &Enemies| cell_center(at(15, 6)).x - of(e, EnemyKind::Creep).position().x;
    assert!((gone(&e) - 50.0).abs() < 1.0, "{}", gone(&e));
    assert!((gone(&slow) - 40.0).abs() < 1.0, "{}", gone(&slow));
}

#[test]
fn touching_counts_only_harmful_enemies_by_hitbox() {
    let t = t();
    let mut marks = row(6, 2, 12);
    marks.push((6, 6, 'c'));
    let f = field(&marks);
    let mut e = one(&f);
    let hero_box = Vec2::from(t.hero.hitbox);
    let creep = cell_center(at(6, 6));
    // Boxes of 8 and 10 touch when centres are under 9 px apart.
    assert!(e.touching(&f, creep + Vec2::new(8.5, 0.0), hero_box, &t));
    assert!(!e.touching(&f, creep + Vec2::new(9.5, 0.0), hero_box, &t));
    e.list[0].state = State::Stunned { left: 1.0 };
    assert!(!e.touching(&f, creep, hero_box, &t));
}

/// The debug gallery (`assets/stages/3-gallery.ron`) shows what its comments
/// promise, played on the plain model with the Hero standing at the entry:
/// the Creep surfaces from the seam, the Seeper puddles, the Auger buries
/// itself under its strut, and the Sleeper wakes only with the Stir.
#[test]
fn the_gallery_shows_each_enemy_at_work() {
    use crate::cabinets::tunneler::field::StageSpec;
    let t = t();
    let spec = StageSpec::parse(crate::cabinets::tunneler::GALLERY).unwrap();
    assert_eq!(spec.fields.len(), 1);
    let mut f = Field::parse(&spec.fields[0]).unwrap();
    let mut e = Enemies::from_field(&f);
    let mut kinds: Vec<_> = e.list.iter().map(|x| x.kind).collect();
    kinds.sort_by_key(|k| *k as u8);
    assert_eq!(
        kinds,
        [
            EnemyKind::Creep,
            EnemyKind::Seeper,
            EnemyKind::Auger,
            EnemyKind::Sleeper
        ]
    );
    let hero = f.entry;
    let (mut bulged, mut puddles, mut knocked, mut buried) = (false, 0, false, Vec::new());
    let mut woke_at = None;
    let mut seconds = 0.0;
    while seconds < t.field.stir_seconds + 5.0 {
        let was_stirred = stirred(seconds, &t.field);
        seconds += DT;
        let mut events = Vec::new();
        if stirred(seconds, &t.field) && !was_stirred {
            events.extend(e.stir(&t));
        }
        events.extend(e.tick(&mut f, hero, false, speed_factor(seconds, &t.field), DT, &t));
        for event in events {
            match event {
                EnemyEvent::Bulge(_) => bulged = true,
                EnemyEvent::Puddle(_) => puddles += 1,
                EnemyEvent::StrutKnocked(_) => knocked = true,
                EnemyEvent::Woke(_) => woke_at = woke_at.or(Some(seconds)),
                EnemyEvent::Bored(_) => {}
            }
        }
        for cave in f.tick(DT, t.strut.reach_tiles) {
            buried.extend(e.bury(&cave, &f));
        }
    }
    assert!(bulged, "the Creep never surfaced");
    assert!(puddles >= 3, "the Seeper left {puddles} puddles");
    assert!(knocked, "the Auger never reached its strut");
    assert_eq!(buried, [EnemyKind::Auger]);
    let woke = woke_at.expect("the Sleeper never woke");
    assert!(
        woke >= t.field.stir_seconds,
        "the Sleeper woke at {woke:.1} s, before the Stir"
    );
    let sleeper = of(&e, EnemyKind::Sleeper);
    assert!(
        !sleeper.in_soil(),
        "the Sleeper is still in the soil after the Stir"
    );
}

#[test]
fn a_burial_blast_is_sized_by_what_the_enemy_paid() {
    let tuning = crate::tuning::Tuning::default();
    // Alone, a Creep (300) and an Auger (600) go up medium; in a crowd of
    // two an Auger pays 1,200 and a crowd of three Creeps 900 each: large.
    assert_eq!(
        burial_blast(EnemyKind::Creep, 1, &tuning),
        BlastSize::Medium
    );
    assert_eq!(
        burial_blast(EnemyKind::Auger, 1, &tuning),
        BlastSize::Medium
    );
    assert_eq!(
        burial_blast(EnemyKind::Creep, 2, &tuning),
        BlastSize::Medium
    );
    assert_eq!(burial_blast(EnemyKind::Auger, 2, &tuning), BlastSize::Large);
    assert_eq!(burial_blast(EnemyKind::Creep, 3, &tuning), BlastSize::Large);
}

/// An enemy standing still shows its idle, a moving one its crawl, and a
/// stunned one its stunned frame (#173).
#[test]
fn enemies_idle_when_still_and_crawl_when_moving() {
    use super::play::look;
    let f = field(&row(5, 2, 8));
    let frames = |kind, state: State, moving: bool| -> Vec<usize> {
        let mut e = Enemy::new(kind, at(4, 5), 1);
        e.state = state;
        e.target = moving.then(|| at(5, 5));
        (0..40).map(|i| look(&e, &f, i as f32 * 0.05).1).collect()
    };
    let only = |frames: &[usize], allowed: &[usize]| frames.iter().all(|f| allowed.contains(f));
    for (kind, stunned) in [
        (EnemyKind::Creep, 6),
        (EnemyKind::Seeper, 7),
        (EnemyKind::Auger, 6),
    ] {
        let idle = frames(kind, State::Active, false);
        assert!(
            only(&idle, &[0, 1]) && idle.contains(&1),
            "{kind:?} idle {idle:?}"
        );
        let crawl = frames(kind, State::Active, true);
        assert!(only(&crawl, &[2, 3, 4, 5]), "{kind:?} crawl {crawl:?}");
        assert!(
            (2..6).all(|n| crawl.contains(&n)),
            "{kind:?} crawl {crawl:?}"
        );
        let waiting = frames(kind, State::DenWait { left: 1.0 }, false);
        assert!(only(&waiting, &[0, 1]), "{kind:?} waits idle {waiting:?}");
        let stun = frames(kind, State::Stunned { left: 1.0 }, false);
        assert!(only(&stun, &[stunned]), "{kind:?} stunned {stun:?}");
    }
    let sleeper = |state, moving| frames(EnemyKind::Sleeper, state, moving);
    let asleep = sleeper(State::Asleep, false);
    assert!(
        only(&asleep, &[0, 1]) && asleep.contains(&1),
        "breathing {asleep:?}"
    );
    assert!(only(&sleeper(State::Waking { left: 0.5 }, false), &[2]));
    assert!(only(&sleeper(State::Active, false), &[3, 4]));
    assert!(only(&sleeper(State::Active, true), &[5, 6, 7, 8]));
    assert!(only(&sleeper(State::Stunned { left: 1.0 }, false), &[9]));
}
