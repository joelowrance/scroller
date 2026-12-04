//! The Static's rules alone, then in a headless App flying the enemy
//! gallery (`assets/stages/2-static.ron`).

use bevy::prelude::*;

use super::brain::{self, SpitterEvent, SpitterState};
use super::{Bolt, Kind, Static};
use crate::cabinets::thrust_flier::cavern::{Cavern, TILE};
use crate::cabinets::thrust_flier::tests::{DT, Log, app_with, pilot, seconds};
use crate::cabinets::thrust_flier::tuning::{BloomTuning, DrifterTuning, SpitterTuning};
use crate::cabinets::thrust_flier::{GALLERY, InCavern};
use crate::kit::{HeroStruck, Hurt};
use crate::tuning::Tuning;

fn gallery() -> Cavern {
    Cavern::parse(GALLERY).unwrap()
}

#[test]
fn a_pulse_bloom_flickers_then_swells_then_shrinks() {
    let t = BloomTuning::default();
    let at = |s| brain::pulse(s, &t);
    assert_eq!((at(0.0).big, at(0.0).flicker), (false, false));
    assert_eq!((at(1.9).big, at(1.9).flicker), (false, false));
    // 0.5 s of warning before the swell.
    assert_eq!((at(2.1).big, at(2.1).flicker), (false, true));
    assert_eq!((at(2.6).big, at(2.6).flicker), (true, false));
    assert_eq!((at(5.1).big, at(5.1).flicker), (false, false));
    // A phase of one period puts a pair out of step.
    assert_ne!(at(2.6).big, at(2.6 + 2.5).big);
    assert_eq!(brain::bloom_size(true, 12.0, &t), 18.0);
}

#[test]
fn a_drifter_wakes_in_range_and_stops_at_rock() {
    let c = gallery();
    let t = DrifterTuning::default();
    let at = c.corner(20.0, 30.0);
    // Out of range: asleep and still.
    let far = at + Vec2::new(0.0, t.wake_range + 10.0);
    assert_eq!(
        brain::drifter_step(at, false, far, 0.1, &c, &t),
        (at, false)
    );
    // In range: awake, and 18 px/s toward the Wren.
    let near = at + Vec2::new(0.0, 50.0);
    let (moved, awake) = brain::drifter_step(at, false, near, 0.5, &c, &t);
    assert!(awake);
    assert!((moved - (at + Vec2::new(0.0, 9.0))).length() < 1e-3);
    // Pressed against the left wall by a Wren beyond it: it doesn't go in.
    let mut p = c.corner(8.0, 30.0) + Vec2::new(brain::DRIFTER_RADIUS + 0.5, 0.0);
    let behind = p + Vec2::new(-60.0, 0.0);
    for _ in 0..100 {
        p = brain::drifter_step(p, true, behind, 0.1, &c, &t).0;
    }
    assert!(c.touch(p, brain::DRIFTER_RADIUS).is_none(), "{p}");
}

#[test]
fn rock_blocks_the_line_of_sight() {
    let c = gallery();
    let a = c.corner(12.0, 20.0);
    assert!(brain::line_of_sight(&c, a, c.corner(28.0, 20.0)));
    // Through the ledge under the Exit Pad.
    let below = c.corner(11.0, 7.0);
    assert!(!brain::line_of_sight(&c, below, c.corner(11.0, 2.0)));
}

#[test]
fn a_spitter_glows_then_spits_every_interval_while_it_sees_the_wren() {
    let t = SpitterTuning::default();
    let mut s = SpitterState::Idle { wait: 0.0 };
    let mut events = Vec::new();
    let dt = 0.01;
    for i in 0..600 {
        let (next, e) = brain::spitter_step(s, true, dt, &t);
        s = next;
        if e != SpitterEvent::None {
            events.push((i as f32 * dt, e));
        }
    }
    let spits: Vec<f32> = events
        .iter()
        .filter(|(_, e)| *e == SpitterEvent::Spat)
        .map(|(at, _)| *at)
        .collect();
    assert_eq!(events[0], (0.0, SpitterEvent::Glowed));
    assert!((spits[0] - t.glow_seconds).abs() < 0.02, "{spits:?}");
    assert!(
        (spits[1] - spits[0] - t.interval_seconds).abs() < 0.03,
        "{spits:?}"
    );
    // Out of sight it waits.
    let (s, e) = brain::spitter_step(SpitterState::Idle { wait: 0.0 }, false, dt, &t);
    assert_eq!(
        (s, e),
        (SpitterState::Idle { wait: 0.0 }, SpitterEvent::None)
    );
    assert_eq!(brain::bolt_speed(0, &t), 60.0);
    assert_eq!(brain::bolt_speed(1, &t), 70.0);
}

#[test]
fn a_veil_spans_its_passage_from_the_core() {
    let c = gallery();
    let span = brain::veil_span(&c, (8, 9), (1, 0));
    assert_eq!(span.first(), Some(&(9, 9)));
    assert_eq!(span.last(), Some(&(31, 9)));
    assert_eq!(span.len() as f32 * TILE, 23.0 * TILE);
    assert!(brain::veil_span(&c, (8, 9), (-1, 0)).is_empty());
}

fn gallery_app(autopilot: bool) -> App {
    let mut t = Tuning {
        debug_keys: true,
        invincible_hero: autopilot,
        ..Tuning::default()
    };
    t.thrust_flier.enemy_gallery = true;
    t.thrust_flier.debug_autopilot = autopilot;
    t.thrust_flier.wren.hit_stop_seconds = 0.0;
    let mut app = app_with(t);
    app.update();
    app
}

fn kinds(app: &mut App) -> Vec<Kind> {
    let mut q = app.world_mut().query::<&Static>();
    let mut v: Vec<Kind> = q.iter(app.world()).map(|s| s.0).collect();
    v.sort_by_key(|k| *k as u8);
    v
}

fn count(app: &mut App, kind: Kind) -> usize {
    kinds(app).into_iter().filter(|&k| k == kind).count()
}

#[test]
fn the_gallery_spawns_every_kind_of_the_static() {
    let mut app = gallery_app(false);
    assert_eq!(count(&mut app, Kind::Bloom), 3);
    assert_eq!(count(&mut app, Kind::PulseBloom), 2);
    assert_eq!(count(&mut app, Kind::Drifter), 2);
    assert_eq!(count(&mut app, Kind::Spitter), 2);
    assert_eq!(count(&mut app, Kind::VeilCore), 1);
    assert_eq!(count(&mut app, Kind::VeilSheet), 23);
    // The Spitters face out of their walls, turned to match.
    let mut q = app
        .world_mut()
        .query::<(&super::Spitter, &Transform, &crate::kit::Hitbox)>();
    let mut facings = Vec::new();
    for (s, t, hitbox) in q.iter(app.world()) {
        let up = (t.rotation * Vec3::Y).truncate();
        assert!((up - s.facing).length() < 1e-4, "{up} vs {}", s.facing);
        assert_eq!(hitbox.size, Vec2::new(10.0, 14.0));
        facings.push(s.facing.x);
    }
    facings.sort_by(f32::total_cmp);
    assert_eq!(facings, [-1.0, 1.0]);
}

fn veil_core(app: &mut App) -> Entity {
    let mut q = app.world_mut().query::<(Entity, &Static)>();
    q.iter(app.world())
        .find(|(_, s)| s.0 == Kind::VeilCore)
        .unwrap()
        .0
}

#[test]
fn shooting_the_core_drops_the_whole_sheet_and_a_lost_life_brings_it_back() {
    let mut app = gallery_app(false);
    let before = kinds(&mut app);
    let core = veil_core(&mut app);
    app.world_mut().write_message(Hurt {
        target: core,
        damage: 1,
    });
    app.update();
    assert_eq!(
        count(&mut app, Kind::VeilSheet),
        23,
        "one hit is not enough"
    );
    app.world_mut().write_message(Hurt {
        target: core,
        damage: 2,
    });
    seconds(&mut app, 0.1);
    assert_eq!(count(&mut app, Kind::VeilCore), 0);
    assert_eq!(count(&mut app, Kind::VeilSheet), 0);

    // A lost life puts every one of the Static back, once.
    app.world_mut().write_message(HeroStruck { from: None });
    seconds(&mut app, 0.2);
    assert_eq!(app.world().resource::<Log>().lost, 1);
    assert_eq!(kinds(&mut app), before);
}

#[derive(Resource, Default)]
struct BoltsSeen(usize);

fn count_bolts(mut seen: ResMut<BoltsSeen>, new: Query<(), (Added<Bolt>, With<InCavern>)>) {
    seen.0 += new.iter().count();
}

/// The autopilot climbs the whole gallery (invincible): the Spitters see it
/// and spit, the Drifters wake, and it reaches the Exit Pad.
#[test]
fn the_gallery_flies_through_with_spitters_spitting() {
    let mut app = gallery_app(true);
    app.init_resource::<BoltsSeen>()
        .add_systems(Update, count_bolts);
    let mut steps = 0;
    while steps < (150.0 / DT) as usize && app.world().resource::<Log>().cleared == 0 {
        app.update();
        steps += 1;
    }
    let flight = pilot(&mut app).flight;
    assert_eq!(app.world().resource::<Log>().cleared, 1, "at {flight:?}");
    let bolts = app.world().resource::<BoltsSeen>().0;
    assert!(bolts >= 2, "{bolts} bolts");
    let mut q = app.world_mut().query::<&super::Drifter>();
    assert!(q.iter(app.world()).all(|d| d.awake));
}

#[test]
fn every_gallery_spawn_is_a_known_kind_with_readable_params() {
    for s in &gallery().spawns {
        assert!(super::KINDS.contains(&s.kind.as_str()), "{}", s.kind);
        let req = crate::kit::SpawnRequested {
            kind: s.kind.clone(),
            pos: Vec2::ZERO,
            params: s.params.clone(),
        };
        let p: super::Params = req.params().unwrap_or_else(|e| panic!("{}: {e}", s.kind));
        for dir in [&p.facing, &p.dir] {
            assert!(dir.is_empty() || brain::named_dir(dir).is_some(), "{dir}");
        }
    }
}
