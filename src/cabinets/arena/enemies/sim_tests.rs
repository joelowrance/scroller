//! Slice C2's enemies in a running arena (`sim.rs`): the Plodder's split,
//! the Spitter's globs, the Tethers' wires and the dazed Skitters, without
//! Bevy.

use bevy::math::{IVec2, Vec2};

use super::super::grid::tests::{ONE_SURGE, arena, spec};
use super::super::grid::{Kind, Layout, cell_center};
use super::super::sim::{Event, Input, Sim};
use super::super::tuning::ArenaTuning;
use super::Enemy;
use super::tether::WireState;

const DT: f32 = 1.0 / 60.0;

fn t() -> ArenaTuning {
    ArenaTuning::default()
}

fn run(sim: &mut Sim, input: Input, seconds: f32) -> Vec<Event> {
    let t = t();
    let mut events = Vec::new();
    let mut left = seconds;
    while left > 1e-6 {
        let h = left.min(DT);
        events.extend(sim.step(input, h, &t));
        left -= h;
    }
    events
}

/// Started, with the surges all announced and empty, so only the enemies
/// a test places (and the arena's Tethers) are in play.
fn quiet(layout: Layout) -> Sim {
    let mut s = Sim::new(vec![layout], 1.0);
    s.started = true;
    s.wave.started = s.layout().surges.len();
    s
}

fn place(sim: &mut Sim, id: u32, kind: Kind, at: Vec2) {
    let mut e = Enemy::new(id, kind, at, at, &t());
    e.emerge = 0.0;
    sim.enemies.push(e);
}

fn fire_up() -> Input {
    Input {
        fire: true,
        ..Input::default()
    }
}

fn has(events: &[Event], f: impl Fn(&Event) -> bool) -> bool {
    events.iter().any(f)
}

#[test]
fn a_plodder_takes_six_darts_then_splits_into_two_dazed_skitters() {
    let mut s = quiet(arena(&[], ONE_SURGE));
    let above = s.hero.pos + Vec2::new(0.0, 60.0);
    place(&mut s, 100, Kind::Plodder, above);
    s.enemies[0].surge = 0;
    let mut events = Vec::new();
    for _ in 0..200 {
        // Hold it still so every dart lands.
        s.enemies.iter_mut().for_each(|e| {
            if e.kind == Kind::Plodder {
                e.pos = above;
            }
        });
        events.extend(run(&mut s, fire_up(), DT));
        if has(&events, |e| matches!(e, Event::Split { .. })) {
            break;
        }
    }
    let hits = events
        .iter()
        .filter(|e| {
            matches!(
                e,
                Event::DartHit {
                    kind: Kind::Plodder,
                    ..
                }
            )
        })
        .count();
    assert_eq!(hits, 5, "five hits, the sixth kills");
    assert!(has(&events, |e| matches!(
        e,
        Event::Killed {
            kind: Kind::Plodder,
            score: 500,
            ..
        }
    )));
    let skitters: Vec<&Enemy> = s
        .enemies
        .iter()
        .filter(|e| e.kind == Kind::Skitter)
        .collect();
    assert_eq!(skitters.len(), 2);
    assert!(skitters.iter().all(|e| e.dazed() && e.surge == 0));
    assert_eq!(s.enemies_left(), 2, "the Skitters still to kill");
}

#[test]
fn a_dazed_skitter_on_the_hero_does_not_hurt_it() {
    let mut s = quiet(arena(&[], ONE_SURGE));
    let at = s.hero.pos;
    place(&mut s, 1, Kind::Skitter, at);
    s.enemies[0].mind = super::Mind::Skitter(super::skitter::Skitter::dazed(0.5));
    assert!(!has(&run(&mut s, Input::default(), 0.4), |e| *e
        == Event::HeroHit));
    // Once its daze is over it dashes off: back on the Hero, it hurts.
    run(&mut s, Input::default(), 0.2);
    s.enemies[0].pos = s.hero.pos;
    assert!(has(&run(&mut s, Input::default(), DT), |e| *e == Event::HeroHit));
}

#[test]
fn a_spitter_in_its_band_swells_then_its_glob_hits_the_hero() {
    let mut s = quiet(arena(&[], ONE_SURGE));
    let hero = s.hero.pos;
    place(&mut s, 1, Kind::Spitter, hero + Vec2::new(0.0, 120.0));
    let events = run(&mut s, Input::default(), 0.7);
    assert!(has(&events, |e| *e == Event::Swelled { id: 1 }));
    assert!(has(&events, |e| matches!(e, Event::Spat { .. })));
    assert_eq!(s.globs.len(), 1);
    // 120 px at 60 px/s.
    let events = run(&mut s, Input::default(), 2.2);
    assert!(has(&events, |e| *e == Event::HeroHit));
    assert!(
        s.globs.iter().all(|g| g.pos.distance(hero) > 20.0),
        "the glob that hit is gone"
    );
}

#[test]
fn globs_stop_at_cover_pass_the_hero_in_its_grace_and_go_at_a_respawn() {
    let mut s = quiet(arena(&[], ONE_SURGE));
    let hero = s.hero.pos;
    // A Lurcher far off keeps the wave from clearing (which clears globs).
    place(&mut s, 1, Kind::Lurcher, Vec2::new(-140.0, 0.0));
    s.globs.push(super::super::sim::Glob {
        pos: Vec2::new(hero.x, 90.0),
        vel: Vec2::new(0.0, 60.0),
        owner: 9,
    });
    let events = run(&mut s, Input::default(), 0.5);
    assert!(
        has(&events, |e| matches!(e, Event::GlobSpent { .. })),
        "into the top wall"
    );
    assert!(s.globs.is_empty());
    s.hero.grace = 5.0;
    s.globs.push(super::super::sim::Glob {
        pos: hero,
        vel: Vec2::ZERO,
        owner: 9,
    });
    assert!(!has(&run(&mut s, Input::default(), 0.1), |e| *e
        == Event::HeroHit));
    s.restart(&t());
    assert!(s.globs.is_empty());
}

/// A pair of pylons across the middle, either side of x = 0, and a lone
/// one off the pair.
fn pylons() -> Layout {
    let mut sp = spec(
        &[
            "",
            "",
            "",
            "",
            "",
            "",
            "",
            "     t          t",
            "",
            "",
            "",
            " t",
        ],
        ONE_SURGE,
    );
    sp.tethers = vec![(0, 1)];
    Layout::from_spec(&sp).unwrap()
}

#[test]
fn tethers_stand_before_the_first_press_and_count_toward_the_clear() {
    let mut s = Sim::new(vec![pylons()], 1.0);
    assert_eq!(s.enemies_left(), 3 + 3, "the pylons and the surge's three");
    run(&mut s, Input::default(), DT);
    let standing: Vec<&Enemy> = s
        .enemies
        .iter()
        .filter(|e| e.kind == Kind::Tether)
        .collect();
    assert_eq!(standing.len(), 3);
    assert_eq!(standing[0].pos, cell_center(IVec2::new(6, 8)));
    assert_eq!(s.wires().0.len(), 1);
    // They don't hold up the surges, and the wave isn't clear until they
    // fall.
    let mut s = quiet(pylons());
    run(&mut s, Input::default(), DT);
    assert!(s.enemies_left() == 3 && s.wave.started == 1);
    for _ in 0..3 {
        let i = s
            .enemies
            .iter()
            .position(|e| e.kind == Kind::Tether)
            .unwrap();
        let mut ev = Vec::new();
        assert!(s.damage(i, 3, &t(), &mut ev));
    }
    assert!(has(&run(&mut s, Input::default(), DT), |e| matches!(
        e,
        Event::WaveCleared { .. }
    )));
}

#[test]
fn a_live_wire_hurts_the_hero_until_a_pylon_falls() {
    let mut s = quiet(pylons());
    let wire_y = cell_center(IVec2::new(6, 8)).y;
    let t = t();
    // Off for the first second, then a warning, then live.
    let events = run(&mut s, Input::default(), 0.5);
    s.hero.pos = Vec2::new(-20.0, wire_y);
    assert!(!has(&events, |e| *e == Event::HeroHit));
    let events = run(&mut s, Input::default(), 1.0);
    assert!(has(&events, |e| *e == Event::WiresWarned));
    assert!(
        !has(&events, |e| *e == Event::HeroHit),
        "a warning never hurts"
    );
    assert_eq!(s.wires().1, WireState::Warning);
    let events = run(&mut s, Input::default(), 0.4);
    assert!(has(&events, |e| *e == Event::WiresLive));
    assert!(has(&events, |e| *e == Event::HeroHit));
    // Off the wire, nothing.
    s.hero.pos.y += 8.0;
    assert!(!has(&run(&mut s, Input::default(), 0.1), |e| *e
        == Event::HeroHit));
    // A pylon falls: the wire is gone for good, and no more flicker sounds.
    s.hero.pos.y = wire_y;
    let i = s
        .enemies
        .iter()
        .position(|e| e.kind == Kind::Tether)
        .unwrap();
    s.damage(i, t.tether.hp, &t, &mut Vec::new());
    let events = run(&mut s, Input::default(), t.tether.cycle_seconds * 2.0);
    assert!(!has(&events, |e| matches!(
        e,
        Event::HeroHit | Event::WiresWarned | Event::WiresLive
    )));
}

#[test]
fn a_respawn_leaves_the_tethers_standing() {
    let mut sp = spec(
        &[
            "",
            "",
            "",
            "",
            "",
            "",
            "",
            "",
            "",
            "",
            "",
            "",
            "",
            "",
            "    t      t",
        ],
        ONE_SURGE,
    );
    sp.tethers = vec![(0, 1)];
    let mut s = quiet(Layout::from_spec(&sp).unwrap());
    run(&mut s, Input::default(), DT);
    let events = s.restart(&t());
    assert!(events.is_empty(), "no pylon puffs back: {events:?}");
    assert_eq!(
        s.enemies.iter().filter(|e| e.kind == Kind::Tether).count(),
        2
    );
}

#[test]
fn stage_files_name_the_new_kinds_and_keep_tethers_out_of_surges() {
    let ok = "(enemies: [(kind: skitter, count: 4), (kind: spitter, count: 1), (kind: plodder, count: 1)], breaches: [0])";
    let a = Layout::from_spec(&spec(&[], ok)).unwrap();
    assert_eq!(a.enemy_total(), 6);
    let bad = "(enemies: [(kind: tether, count: 2)], breaches: [0])";
    assert!(Layout::from_spec(&spec(&[], bad)).is_err());
    let mut lone = spec(&["  t"], ONE_SURGE);
    lone.tethers = vec![(0, 1)];
    assert!(
        Layout::from_spec(&lone).is_err(),
        "a pair needs two `t` tiles"
    );
}
