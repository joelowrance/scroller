//! The arena's rules on the plain-data model (`sim.rs`), without Bevy.

use bevy::math::{IVec2, Vec2};

use super::enemies::Enemy;
use super::grid::tests::{ONE_SURGE, arena, spec};
use super::grid::{Kind, Layout, cell_center};
use super::sim::{Aim, Event, Input, Phase, Sim};
use super::tuning::ArenaTuning;

const DT: f32 = 1.0 / 60.0;

fn t() -> ArenaTuning {
    ArenaTuning::default()
}

fn sim(layouts: Vec<Layout>) -> Sim {
    Sim::new(layouts, 1.0)
}

/// Runs for `seconds` with the same controls; returns every event.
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

fn stick(x: f32, y: f32) -> Input {
    Input {
        stick: Vec2::new(x, y),
        ..Input::default()
    }
}

fn fire() -> Input {
    Input {
        fire: true,
        ..Input::default()
    }
}

/// An enemy already out of its Breach at `at`.
fn lurcher_at(sim: &mut Sim, id: u32, at: Vec2) {
    let t = t();
    let mut e = Enemy::new(id, Kind::Lurcher, at, at, &t);
    e.emerge = 0.0;
    sim.enemies.push(e);
}

/// Started with the wave's surges all announced and their Breaches empty,
/// so only the enemies a test places are in play.
fn quiet(layout: Layout) -> Sim {
    let mut s = sim(vec![layout]);
    s.started = true;
    s.wave.started = s.layout().surges.len();
    s
}

fn kills(events: &[Event]) -> usize {
    events
        .iter()
        .filter(|e| matches!(e, Event::Killed { .. }))
        .count()
}

#[test]
fn nothing_moves_until_the_first_press_then_the_first_surge_glows() {
    let mut s = sim(vec![arena(&[], ONE_SURGE)]);
    let start = s.hero.pos;
    assert_eq!(start, s.layout().pad_center());
    assert!(run(&mut s, Input::default(), 5.0).is_empty());
    assert_eq!(s.wave.started, 0);
    let events = run(&mut s, stick(0.0, 1.0), DT);
    assert!(events.contains(&Event::Started));
    assert!(events.contains(&Event::SurgeWarned {
        surge: 0,
        last: true
    }));
    assert!(events.contains(&Event::BreachWarned { breach: 0 }));
    assert!(s.wave.breaches[0].glowing());
    assert_eq!(s.hero.grace, t().hero.grace_seconds - DT);
}

#[test]
fn a_breach_glows_a_second_then_lets_its_enemies_out_a_gap_apart() {
    let mut s = sim(vec![arena(&[], ONE_SURGE)]);
    run(&mut s, stick(-1.0, 0.0), DT);
    // Standing near the pad, far from the Breach.
    let events = run(&mut s, Input::default(), 0.95);
    assert!(!events.iter().any(|e| matches!(e, Event::Released { .. })));
    let events = run(&mut s, Input::default(), 0.1);
    assert_eq!(
        events
            .iter()
            .filter(|e| matches!(e, Event::Released { .. }))
            .count(),
        1
    );
    run(&mut s, Input::default(), 0.2);
    assert_eq!(s.enemies.len(), 1, "the next waits its 0.3 s gap");
    run(&mut s, Input::default(), 0.15);
    assert_eq!(s.enemies.len(), 2);
    // Each climbs out of the crack to the mouth, untouchable meanwhile.
    let e = &s.enemies[1];
    assert!(!e.is_out());
    assert_eq!(e.from, s.layout().breaches[0].crack);
}

#[test]
fn the_hero_moves_at_its_speed_every_way_and_slides_along_walls() {
    let mut s = sim(vec![arena(&[], ONE_SURGE)]);
    s.started = true;
    let from = s.hero.pos;
    run(&mut s, stick(1.0, 1.0), 0.5);
    let moved = s.hero.pos - from;
    assert!(
        (moved.length() - 36.0).abs() < 0.5,
        "diagonals normalized: {moved}"
    );
    assert!((s.hero.facing - Vec2::new(1.0, 1.0).normalize()).length() < 1e-4);
    // Into the right wall at an angle: it keeps moving up along it.
    run(&mut s, stick(1.0, 0.0), 3.0);
    let x = s.hero.pos.x;
    assert!(x > 130.0 && x < 144.0, "{x}");
    let y = s.hero.pos.y;
    run(&mut s, stick(1.0, 1.0), 0.5);
    assert!((s.hero.pos.x - x).abs() < 0.01);
    assert!(s.hero.pos.y > y + 20.0, "slides along the wall");
}

#[test]
fn a_fires_the_way_the_hero_faces_and_holding_it_locks_the_aim() {
    let t = t();
    let mut s = quiet(arena(&[], ONE_SURGE));
    let events = run(&mut s, fire(), DT);
    let Some(Event::Fired { dir, .. }) = events.first() else {
        panic!("{events:?}")
    };
    assert_eq!(*dir, Vec2::Y, "it starts each arena facing up");
    // Hold A and walk left: the darts keep going up.
    let held = Input {
        stick: Vec2::new(-1.0, 0.0),
        fire: true,
        ..Input::default()
    };
    let events = run(&mut s, held, 0.5);
    for e in &events {
        if let Event::Fired { dir, .. } = e {
            assert_eq!(*dir, Vec2::Y);
        }
    }
    assert_eq!(s.hero.aiming, Vec2::Y, "the sprite shows the lock");
    assert_eq!(s.hero.facing, Vec2::NEG_X);
    // Let go, and the next press takes the new facing.
    run(&mut s, Input::default(), 0.5);
    let events = run(&mut s, fire(), 1.0);
    let fired: Vec<Vec2> = events
        .iter()
        .filter_map(|e| match e {
            Event::Fired { dir, .. } => Some(*dir),
            _ => None,
        })
        .collect();
    assert!(fired.iter().all(|&d| d == Vec2::NEG_X), "{fired:?}");
    // A held for a second fires the stream's rate, the first at once.
    assert_eq!(fired.len(), t.dart.rate as usize);
}

#[test]
fn the_right_stick_aims_any_angle_without_a() {
    let mut s = quiet(arena(&[], ONE_SURGE));
    let way = Vec2::new(1.0, 2.0);
    let input = Input {
        aim: Some(Aim::Stick(way)),
        ..Input::default()
    };
    let events = run(&mut s, input, DT);
    assert!(events.contains(&Event::Fired {
        at: s.hero.pos,
        dir: way.normalize()
    }));
    assert_eq!(s.hero.aiming, way.normalize());
}

#[test]
fn the_mouse_aims_at_its_cursor_and_a_fires_that_way_unassisted() {
    let mut s = quiet(arena(&[], ONE_SURGE));
    let hero = s.hero.pos;
    // An enemy 10° off the cursor's line would pull a key or stick dart.
    lurcher_at(
        &mut s,
        1,
        hero + Vec2::from_angle(100f32.to_radians()) * 80.0,
    );
    let way = Vec2::Y;
    let aiming = Input {
        aim: Some(Aim::Mouse(way)),
        ..Input::default()
    };
    // Aiming alone turns the Hero but doesn't fire.
    let events = run(&mut s, aiming, 0.2);
    assert!(!events.iter().any(|e| matches!(e, Event::Fired { .. })));
    assert_eq!(s.hero.aiming, way);
    let firing = Input {
        fire: true,
        ..aiming
    };
    let events = run(&mut s, firing, DT);
    assert!(
        events.contains(&Event::Fired { at: hero, dir: way }),
        "{events:?}"
    );
}

#[test]
fn the_aim_assist_bends_a_dart_onto_an_enemy_it_nearly_points_at() {
    let mut s = quiet(arena(&[], ONE_SURGE));
    let hero = s.hero.pos;
    // 10° off straight up, 80 px away: pulled.
    let near = hero + Vec2::from_angle(100f32.to_radians()) * 80.0;
    lurcher_at(&mut s, 1, near);
    let events = run(&mut s, fire(), DT);
    let Some(Event::Fired { dir, .. }) = events.first() else {
        panic!()
    };
    assert!((*dir - (near - hero).normalize()).length() < 1e-4);
    // 25° off: not pulled.
    let mut s = quiet(arena(&[], ONE_SURGE));
    lurcher_at(
        &mut s,
        1,
        hero + Vec2::from_angle(115f32.to_radians()) * 80.0,
    );
    let events = run(&mut s, fire(), DT);
    assert!(matches!(events.first(), Some(Event::Fired { dir, .. }) if *dir == Vec2::Y));
    // 10° off but behind cover: not pulled into the wall.
    let mut rows = vec![""; 16];
    rows[12] = "   oooooooooooooooooo";
    let mut s = quiet(arena(&rows, ONE_SURGE));
    lurcher_at(
        &mut s,
        1,
        hero + Vec2::from_angle(100f32.to_radians()) * 80.0,
    );
    let events = run(&mut s, fire(), DT);
    assert!(matches!(events.first(), Some(Event::Fired { dir, .. }) if *dir == Vec2::Y));
}

#[test]
fn darts_kill_lurchers_and_stop_at_cover() {
    let mut s = quiet(arena(&[], ONE_SURGE));
    let hero = s.hero.pos;
    lurcher_at(&mut s, 7, hero + Vec2::new(0.0, 100.0));
    let events = run(&mut s, fire(), 0.5);
    let killed: Vec<&Event> = events
        .iter()
        .filter(|e| matches!(e, Event::Killed { .. }))
        .collect();
    assert_eq!(killed.len(), 1);
    assert!(matches!(
        killed[0],
        Event::Killed {
            id: 7,
            score: 100,
            ..
        }
    ));
    // A pillar between the Hero and a Lurcher stops the darts.
    let mut rows = vec![""; 16];
    rows[10] = "           oo";
    let mut s = quiet(arena(&rows, ONE_SURGE));
    let hero = s.hero.pos;
    lurcher_at(
        &mut s,
        1,
        Vec2::new(hero.x, cell_center(IVec2::new(12, 6)).y),
    );
    let events = run(&mut s, fire(), 0.4);
    assert_eq!(kills(&events), 0);
    assert!(events.iter().any(|e| matches!(e, Event::DartSpent { .. })));
}

#[test]
fn a_lurcher_walks_at_the_hero_round_cover_and_slower_than_it() {
    let mut rows = vec![""; 16];
    rows[6] = "      oooooooooooo";
    let mut s = quiet(arena(&rows, ONE_SURGE));
    let start = cell_center(IVec2::new(12, 3));
    lurcher_at(&mut s, 1, start);
    let mut moved = 0.0;
    let mut last = start;
    let mut reached = false;
    for _ in 0..(60 * 20) {
        run(&mut s, Input::default(), DT);
        let Some(e) = s.enemies.first() else { break };
        let step = e.pos.distance(last);
        assert!(
            step <= 30.0 * DT + 1e-3,
            "never faster than its speed: {step}"
        );
        moved += step;
        last = e.pos;
        if e.pos.distance(s.hero.pos) < 8.0 {
            reached = true;
            break;
        }
    }
    assert!(reached, "it got round the cover to the Hero at {last}");
    assert!(moved > 0.0);
}

#[test]
fn enemies_crowding_the_same_spot_spread_out() {
    let mut s = quiet(arena(&[], ONE_SURGE));
    let at = Vec2::new(0.0, 40.0);
    for id in 0..3 {
        lurcher_at(&mut s, id, at);
    }
    s.hero.pos = Vec2::new(0.0, -90.0);
    run(&mut s, Input::default(), 1.0);
    let p: Vec<Vec2> = s.enemies.iter().map(|e| e.pos).collect();
    assert!(
        p[0].distance(p[1]) > 4.0 && p[1].distance(p[2]) > 4.0,
        "{p:?}"
    );
}

#[test]
fn a_breach_near_the_hero_holds_then_uses_the_surges_furthest() {
    // Two Breaches: the top one (0) and one in the left wall (1).
    let mut s = spec(
        &[],
        "(enemies: [(kind: lurcher, count: 2)], breaches: [0, 1])",
    );
    s.grid[9].replace_range(0..1, "B");
    let layout = Layout::from_spec(&s).unwrap();
    assert_eq!(layout.breaches.len(), 2);
    let mut sim = sim(vec![layout]);
    // Stand right under the top Breach.
    sim.hero.pos = sim.layout().breaches[0].mouth - Vec2::new(0.0, 20.0);
    run(&mut sim, fire(), DT);
    run(&mut sim, Input::default(), 1.0);
    // The left one let its enemy out; the top one is holding.
    assert_eq!(sim.enemies.len(), 1);
    assert_eq!(sim.enemies[0].breach, 1);
    assert_eq!(sim.wave.breaches[0].queue.len(), 1);
    let events = run(&mut sim, Input::default(), 1.05);
    assert!(events.contains(&Event::BreachWarned { breach: 1 }));
    assert!(sim.wave.breaches[0].queue.is_empty());
    run(&mut sim, Input::default(), 1.1);
    assert_eq!(sim.enemies.len(), 2);
    assert!(sim.enemies.iter().all(|e| e.breach == 1));
}

#[test]
fn a_full_arena_holds_its_breaches() {
    let mut s = sim(vec![arena(
        &[],
        "(enemies: [(kind: lurcher, count: 3)], breaches: [0])",
    )]);
    for id in 100..114 {
        lurcher_at(
            &mut s,
            id,
            Vec2::new(-130.0 + (id - 100) as f32 * 12.0, -40.0),
        );
    }
    s.hero.pos = Vec2::new(0.0, -90.0);
    s.hero.grace = 99.0;
    run(&mut s, stick(0.0, 1.0), DT);
    run(&mut s, Input::default(), 2.0);
    assert_eq!(s.wave.breaches[0].queue.len(), 3, "max_alive holds them");
}

#[test]
fn the_next_surge_comes_when_this_one_is_nearly_dead_or_after_its_gap() {
    let two = "(enemies: [(kind: lurcher, count: 3)], breaches: [0]), \
               (enemies: [(kind: lurcher, count: 3)], breaches: [0])";
    // Hiding doesn't stall it: 8 s later the next surge comes anyway.
    let mut s = sim(vec![arena(&[], two)]);
    run(&mut s, stick(-1.0, 0.0), DT);
    let events = run(&mut s, Input::default(), 7.9);
    assert_eq!(s.wave.started, 1, "{events:?}");
    let events = run(&mut s, Input::default(), 0.2);
    assert!(events.contains(&Event::SurgeWarned {
        surge: 1,
        last: true
    }));
    // Killing fast brings it sooner: down to 2 left.
    let mut s = sim(vec![arena(&[], two)]);
    run(&mut s, stick(-1.0, 0.0), DT);
    run(&mut s, Input::default(), 2.0);
    assert_eq!(s.wave.started, 1);
    assert_eq!(s.enemies.len(), 3);
    let first = s.enemies[0].id;
    s.enemies.retain(|e| e.id != first);
    let events = run(&mut s, Input::default(), DT);
    assert!(events.contains(&Event::SurgeWarned {
        surge: 1,
        last: true
    }));
    assert_eq!(s.enemies_left(), 5);
}

#[test]
fn the_last_kill_clears_the_wave_and_the_pad_takes_the_hero_on() {
    let t = t();
    let layouts = vec![arena(&[], ONE_SURGE), arena(&[], ONE_SURGE)];
    let mut s = sim(layouts);
    s.started = true;
    s.wave.started = 1;
    let ahead = s.hero.pos + Vec2::new(0.0, 60.0);
    lurcher_at(&mut s, 1, ahead);
    s.wave_seconds = 0.0;
    let events = run(&mut s, fire(), 0.5);
    // Par 20 s, cleared in about 0.2 s: 19 whole seconds under.
    let bonus = t.score.wave_clear + 19 * t.score.par_bonus;
    assert!(events.contains(&Event::WaveCleared { bonus }), "{events:?}");
    assert!(matches!(s.phase, Phase::Clear { .. }));
    assert!((s.mark() - 0.95).abs() < 1e-4);
    // The Hero walks off the pad and back: the ride starts once it's on
    // the pad and the banner is over.
    run(&mut s, stick(0.0, 1.0), 1.0);
    assert!(matches!(s.phase, Phase::Clear { .. }));
    let events = run(&mut s, stick(0.0, -1.0), 1.0);
    assert!(events.contains(&Event::RideStarted));
    let events = run(&mut s, Input::default(), t.clear.ride_seconds);
    assert!(events.contains(&Event::ArenaChanged));
    assert_eq!(s.index, 1);
    assert_eq!(s.phase, Phase::Play);
    assert!(!s.started, "the next arena waits for a press");
    assert_eq!(s.hero.pos, s.layout().pad_center());
    assert_eq!(s.hero.facing, Vec2::Y);
    assert_eq!(s.mark(), 1.0);
    // The last arena's ride is the Stage clear.
    s.started = true;
    s.wave.started = 1;
    run(&mut s, Input::default(), DT);
    run(&mut s, Input::default(), t.clear.banner_seconds + 0.1);
    let events = run(&mut s, Input::default(), t.clear.ride_seconds + 0.1);
    assert!(events.contains(&Event::StageDone));
    assert_eq!(s.phase, Phase::Done);
    assert_eq!(s.mark(), 2.0);
}

#[test]
fn a_touch_outside_the_grace_hits_the_hero_once_a_step() {
    let mut s = quiet(arena(&[], ONE_SURGE));
    s.hero.grace = 1.0;
    let at = s.hero.pos;
    lurcher_at(&mut s, 1, at);
    lurcher_at(&mut s, 2, at);
    assert!(!run(&mut s, Input::default(), DT).contains(&Event::HeroHit));
    s.hero.grace = 0.0;
    let events = run(&mut s, Input::default(), DT);
    assert_eq!(events.iter().filter(|e| **e == Event::HeroHit).count(), 1);
    // Still climbing out, an enemy can't hurt.
    let mut s = quiet(arena(&[], ONE_SURGE));
    let at = s.hero.pos;
    lurcher_at(&mut s, 1, at);
    s.enemies[0].emerge = 0.2;
    s.enemies[0].from = at;
    s.enemies[0].to = at;
    assert!(!run(&mut s, Input::default(), DT).contains(&Event::HeroHit));
}

#[test]
fn a_respawn_clears_the_pad_and_holds_the_breaches_through_the_grace() {
    let t = t();
    let two = "(enemies: [(kind: lurcher, count: 2)], breaches: [0]), \
               (enemies: [(kind: lurcher, count: 3)], breaches: [0])";
    let mut s = sim(vec![arena(&[], two)]);
    run(&mut s, stick(-1.0, 0.0), DT);
    run(&mut s, Input::default(), 1.5);
    assert_eq!(s.enemies.len(), 2);
    let pad = s.layout().pad_center();
    // One near the pad, one far.
    s.enemies[0].pos = pad + Vec2::new(30.0, 30.0);
    s.enemies[0].emerge = 0.0;
    s.enemies[1].pos = Vec2::new(-120.0, 80.0);
    s.enemies[1].emerge = 0.0;
    s.hero.pos = pad + Vec2::new(30.0, 30.0);
    let near = s.enemies[0].id;
    let queued = s.wave.breaches[0].queue.len();
    let surges = s.wave.started;
    let events = s.restart(&t);
    assert_eq!(events.len(), 1, "one puffs back");
    assert_eq!(s.enemies.len(), 1);
    assert_ne!(s.enemies[0].id, near);
    assert_eq!(
        s.wave.breaches[0].queue.len(),
        queued + 1,
        "it waits in its Breach"
    );
    assert_eq!(s.hero.pos, pad);
    assert!(s.darts.is_empty());
    let left = s.enemies_left();
    // Hidden for the respawn delay, then waiting for a press: nothing moves.
    let far = s.enemies[0].pos;
    run(&mut s, Input::default(), t.hero.respawn_delay_seconds + 2.0);
    assert_eq!(s.enemies[0].pos, far);
    assert!(s.respawn.is_none() && !s.started);
    // The press starts the grace; the Breach holds through it.
    run(&mut s, stick(1.0, 0.0), DT);
    let clock = s.wave.clock;
    run(&mut s, Input::default(), t.hero.grace_seconds - 0.1);
    assert_eq!(s.wave.clock, clock, "the surge clock pauses");
    assert_eq!(s.enemies.len(), 1, "held through the grace");
    assert_eq!(s.wave.started, surges);
    run(&mut s, Input::default(), 0.2);
    assert_eq!(s.enemies.len(), 2, "out once the grace ends");
    assert_eq!(s.enemies_left(), left, "kills and surges so far stay");
}

#[test]
fn the_mark_creeps_up_with_the_waves_kills() {
    let t = t();
    let mut s = sim(vec![arena(&[], ONE_SURGE), arena(&[], ONE_SURGE)]);
    assert_eq!(s.mark(), 0.0);
    run(&mut s, fire(), DT);
    assert_eq!(s.mark(), 0.0);
    let events = s.kill_all(&t);
    assert_eq!(kills(&events), 0, "none were out yet");
    assert!(
        events
            .iter()
            .any(|e| matches!(e, Event::WaveCleared { .. }))
    );
    assert!((s.mark() - 0.95).abs() < 1e-4);
}

#[test]
fn developer_keys_start_a_surge_now() {
    let t = t();
    let three = "(enemies: [(kind: lurcher, count: 3)], breaches: [0]), \
                 (enemies: [(kind: lurcher, count: 3)], breaches: [0]), \
                 (enemies: [(kind: lurcher, count: 3)], breaches: [0])";
    let mut s = sim(vec![arena(&[], three)]);
    let events = s.force_surge(1, &t);
    assert!(s.started);
    assert_eq!(s.wave.started, 2);
    assert!(events.contains(&Event::SurgeWarned {
        surge: 1,
        last: false
    }));
    s.force_surge(3, &t);
    assert_eq!(s.wave.started, 3, "only as many as the wave has");
}

#[test]
fn enemies_sent_back_together_keep_their_order_at_the_front_of_the_queue() {
    let t = t();
    let mut s = quiet(arena(&[], ONE_SURGE));
    let pad = s.layout().pad_center();
    lurcher_at(&mut s, 1, pad + Vec2::new(-20.0, 20.0));
    lurcher_at(&mut s, 2, pad + Vec2::new(20.0, 20.0));
    s.enemies[1].surge = 1;
    s.wave.breaches[0].queue.push_back(super::sim::Queued {
        kind: Kind::Lurcher,
        surge: 2,
        carrier: false,
    });
    s.restart(&t);
    let surges: Vec<usize> = s.wave.breaches[0].queue.iter().map(|q| q.surge).collect();
    assert_eq!(
        surges,
        vec![0, 1, 2],
        "first out, first back; the queue after them"
    );
}
