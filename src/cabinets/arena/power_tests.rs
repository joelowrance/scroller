//! Slice D's rules on the plain-data model: carriers and their capsules,
//! taking a capsule (or its medal), Spread, Rapid and the Ward.

use bevy::math::Vec2;

use super::enemies::Enemy;
use super::grid::tests::{ONE_SURGE, arena};
use super::grid::{Carrier, Kind, Layout};
use super::power_ups::PowerUps;
use super::sim::{Event, Input, Phase, Sim};
use super::tuning::ArenaTuning;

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

fn fire() -> Input {
    Input {
        fire: true,
        ..Input::default()
    }
}

/// Started, with every surge announced and the Breaches empty.
fn quiet(layout: Layout) -> Sim {
    let mut s = Sim::new(vec![layout], 1.0);
    s.started = true;
    s.wave.started = s.layout().surges.len();
    s
}

fn lurcher_at(sim: &mut Sim, id: u32, at: Vec2, carrier: bool) {
    let mut e = Enemy::new(id, Kind::Lurcher, at, at, &t());
    e.emerge = 0.0;
    e.carrier = carrier;
    sim.enemies.push(e);
}

fn count(events: &[Event], f: impl Fn(&Event) -> bool) -> usize {
    events.iter().filter(|e| f(e)).count()
}

#[test]
fn the_stage_files_carrier_is_marked_and_keeps_its_mark_through_a_respawn() {
    let mut layout = arena(&[], ONE_SURGE);
    layout.carrier = Some(Carrier { surge: 0, index: 1 });
    let mut s = Sim::new(vec![layout], 1.0);
    run(
        &mut s,
        Input {
            stick: Vec2::Y,
            ..Input::default()
        },
        DT,
    );
    let marks: Vec<bool> = s.wave.breaches[0].queue.iter().map(|q| q.carrier).collect();
    assert_eq!(marks, [false, true, false]);
    // Out of its Breach and back again for a respawn, it's still the one.
    let mut s = quiet(arena(&[], ONE_SURGE));
    let pad = s.layout().pad_center();
    lurcher_at(&mut s, 1, pad + Vec2::new(0.0, 20.0), true);
    s.restart(&t());
    assert!(s.wave.breaches[0].queue[0].carrier);
}

#[test]
fn a_carrier_drops_a_capsule_where_it_dies() {
    let mut s = quiet(arena(&[], ONE_SURGE));
    let at = s.hero.pos + Vec2::new(0.0, 100.0);
    lurcher_at(&mut s, 1, at, true);
    lurcher_at(&mut s, 2, at + Vec2::new(60.0, 0.0), false);
    let events = run(&mut s, fire(), 0.6);
    let died = events
        .iter()
        .find_map(|e| match e {
            Event::Killed { id: 1, at, .. } => Some(*at),
            _ => None,
        })
        .expect("the carrier dies");
    assert!(events.contains(&Event::CapsuleDropped {
        at: died,
        letter: 'S'
    }));
    assert_eq!(s.capsules.len(), 1);
    assert_eq!(s.capsules[0].pos, died);
    assert_eq!(
        count(&events, |e| matches!(e, Event::CapsuleDropped { .. })),
        1,
        "only the carrier drops one"
    );
}

#[test]
fn walking_over_a_capsule_takes_it_and_a_maxed_one_pays_the_medal() {
    let t = t();
    let mut s = quiet(arena(&[], ONE_SURGE));
    let at = s.hero.pos;
    let mut events = Vec::new();
    for _ in 0..3 {
        s.drop_capsule(at, &t, &mut events);
    }
    let letters: Vec<char> = s.capsules.iter().map(|c| c.letter).collect();
    assert_eq!(letters, ['S', 'R', 'W'], "the cycle");
    let events = run(&mut s, Input::default(), DT);
    assert_eq!(
        count(&events, |e| matches!(
            e,
            Event::CapsuleTaken { points: 0, .. }
        )),
        3
    );
    assert_eq!(
        s.power,
        PowerUps {
            spread: 1,
            rapid: 1,
            ward: true
        }
    );
    assert!(s.capsules.is_empty());

    // Everything at its max: the next letter anyway, and 1,000 points.
    s.power = PowerUps {
        spread: 2,
        rapid: 2,
        ward: true,
    };
    let mut events = Vec::new();
    s.drop_capsule(at, &t, &mut events);
    let events = run(&mut s, Input::default(), DT);
    assert!(
        events
            .iter()
            .any(|e| matches!(e, Event::CapsuleTaken { points: 1000, .. }))
    );
}

#[test]
fn a_capsule_left_on_the_floor_times_out_and_none_ride_the_cage() {
    let t = t();
    let mut s = quiet(arena(&[], ONE_SURGE));
    let away = s.hero.pos + Vec2::new(0.0, 120.0);
    // An enemy keeps the wave going; the Hero is untouchable meanwhile.
    lurcher_at(&mut s, 1, away + Vec2::new(100.0, 0.0), false);
    s.hero.grace = 100.0;
    let mut events = Vec::new();
    s.drop_capsule(away, &t, &mut events);
    run(&mut s, Input::default(), t.capsule.seconds - 0.1);
    assert_eq!(s.capsules.len(), 1, "still there just before its time");
    run(&mut s, Input::default(), 0.2);
    assert!(s.capsules.is_empty(), "gone after it");

    // One still out at the clear stays through it, but not the ride.
    let mut s = Sim::new(vec![arena(&[], ONE_SURGE), arena(&[], ONE_SURGE)], 1.0);
    s.started = true;
    let away = s.hero.pos + Vec2::new(0.0, 120.0);
    s.drop_capsule(away, &t, &mut events);
    s.kill_all(&t);
    run(&mut s, Input::default(), t.clear.banner_seconds / 2.0);
    assert!(matches!(s.phase, Phase::Clear { .. }));
    assert_eq!(s.capsules.len(), 1);
    run(&mut s, Input::default(), t.clear.banner_seconds);
    assert!(matches!(s.phase, Phase::Ride { .. }));
    assert!(s.capsules.is_empty(), "the cage leaves them behind");
}

#[test]
fn the_ward_takes_one_hit_then_the_hero_blinks() {
    let t = t();
    let mut s = quiet(arena(&[], ONE_SURGE));
    s.power.ward = true;
    let at = s.hero.pos;
    lurcher_at(&mut s, 1, at, false);
    let events = run(&mut s, Input::default(), DT);
    assert!(events.contains(&Event::WardBroke));
    assert!(!events.contains(&Event::HeroHit));
    assert!(!s.power.ward);
    assert!(s.hero.grace > t.power_ups.ward_blink_seconds - 2.0 * DT);
    let events = run(
        &mut s,
        Input::default(),
        t.power_ups.ward_blink_seconds - 0.1,
    );
    assert!(!events.contains(&Event::HeroHit), "blinking");
    let events = run(&mut s, Input::default(), 0.2);
    assert!(events.contains(&Event::HeroHit), "then it's hit");
}

#[test]
fn spread_fans_each_shot_and_rapid_fires_faster() {
    let darts_per_shot = |spread: u32| {
        let mut s = quiet(arena(&[], ONE_SURGE));
        s.power.spread = spread;
        run(&mut s, fire(), DT);
        s.darts.len()
    };
    assert_eq!(darts_per_shot(0), 1);
    assert_eq!(darts_per_shot(1), 3);
    assert_eq!(darts_per_shot(2), 5);

    let shots_a_second = |rapid: u32| {
        let mut s = quiet(arena(&[], ONE_SURGE));
        s.power.rapid = rapid;
        let events = run(&mut s, fire(), 1.0);
        count(&events, |e| matches!(e, Event::Fired { .. }))
    };
    assert_eq!(shots_a_second(0), 7);
    assert_eq!(shots_a_second(2), 11);
}

#[test]
fn a_carrier_plodder_drops_its_capsule_as_it_splits() {
    let t = t();
    let mut s = quiet(arena(&[], ONE_SURGE));
    let at = s.hero.pos + Vec2::new(0.0, 60.0);
    let mut e = Enemy::new(1, Kind::Plodder, at, at, &t);
    e.emerge = 0.0;
    e.carrier = true;
    s.enemies.push(e);
    let mut events = Vec::new();
    assert!(s.damage(0, 1000, &t, &mut events));
    assert!(events.contains(&Event::CapsuleDropped { at, letter: 'S' }));
    assert!(events.contains(&Event::Split { at }));
    assert!(
        s.enemies.iter().all(|e| !e.carrier),
        "its Skitters don't carry"
    );
}

#[test]
fn the_ward_takes_a_glob_too() {
    let mut s = quiet(arena(&[], ONE_SURGE));
    s.power.ward = true;
    let at = s.hero.pos;
    lurcher_at(&mut s, 1, at + Vec2::new(0.0, 120.0), false);
    s.globs.push(super::sim::Glob {
        pos: at,
        vel: Vec2::ZERO,
        owner: 99,
    });
    let events = run(&mut s, Input::default(), DT);
    assert!(events.contains(&Event::WardBroke));
    assert!(!events.contains(&Event::HeroHit));
    assert!(s.globs.is_empty());
}
