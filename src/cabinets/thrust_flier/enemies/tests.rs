//! The Static's rules alone, then in a headless App flying the enemy
//! gallery (`assets/stages/2-static.ron`).

use bevy::prelude::*;

use super::brain::{self, ShaleState, SpitterEvent, SpitterState};
use super::{Bolt, Kind, Static, rock};
use crate::cabinets::thrust_flier::cavern::{Cavern, TILE};
use crate::cabinets::thrust_flier::tests::{DT, Log, app_with, pilot, seconds};
use crate::cabinets::thrust_flier::tuning::{
    BloomTuning, CrusherTuning, DrifterTuning, ShaleTuning, SpitterTuning,
};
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
    }
    let stages = [
        gallery(),
        crate::cabinets::thrust_flier::stage_cavern(0),
        crate::cabinets::thrust_flier::stage_cavern(1),
    ];
    for c in &stages {
        statics_read_and_sit_right(c);
    }
}

/// Every one of the Static in `c` has params it can read, a direction
/// where it needs one, and sits in air (a Crusher's face in rock; a Bloom
/// anywhere).
fn statics_read_and_sit_right(c: &Cavern) {
    for s in c
        .spawns
        .iter()
        .filter(|s| super::KINDS.contains(&s.kind.as_str()))
    {
        // Blooms grow on rock, so they may sit on its edge.
        if !s.kind.ends_with("bloom") {
            let at = c.corner(s.at.0, s.at.1);
            let rock = c.touch(at, 0.5).is_some();
            assert_eq!(rock, s.kind == "crusher", "{} at {:?}", s.kind, s.at);
        }
        let req = crate::kit::SpawnRequested {
            kind: s.kind.clone(),
            pos: Vec2::ZERO,
            params: s.params.clone(),
        };
        let p: super::Params = req.params().unwrap_or_else(|e| panic!("{}: {e}", s.kind));
        for dir in [&p.facing, &p.dir] {
            assert!(dir.is_empty() || brain::named_dir(dir).is_some(), "{dir}");
        }
        let needs = match s.kind.as_str() {
            "spitter" => Some(&p.facing),
            "veil" | "crusher" => Some(&p.dir),
            _ => None,
        };
        if let Some(dir) = needs {
            assert!(
                !dir.is_empty(),
                "{} at {:?} needs a direction",
                s.kind,
                s.at
            );
        }
    }
}

#[test]
fn a_crusher_dusts_then_slams_out_then_dusts_then_draws_back() {
    let t = CrusherTuning::default();
    let at = |s| brain::crusher(s, &t);
    // In its wall, still, until the dust 0.6 s before the slam at 2 s.
    assert_eq!((at(0.0).out, at(0.0).dust), (0.0, false));
    assert_eq!((at(1.3).out, at(1.3).dust), (0.0, false));
    assert_eq!((at(1.5).out, at(1.5).dust), (0.0, true));
    // A fast slam, then across the passage.
    assert!(at(2.1).out > 0.0 && at(2.1).out < 1.0);
    assert_eq!((at(2.3).out, at(2.3).dust), (1.0, false));
    // Dust again before it draws back, slower than it slammed, to be home
    // as the cycle ends at 4 s.
    assert_eq!((at(3.0).out, at(3.0).dust), (1.0, true));
    assert!(at(3.7).out > 0.0 && at(3.7).out < 1.0);
    assert_eq!((at(4.1).out, at(4.1).dust), (0.0, false));
    // Two seconds of phase put a pair out of step.
    assert_eq!(at(2.5).out, 1.0 - at(2.5 + 2.0).out);
}

#[test]
fn shale_shakes_when_the_wren_passes_below_then_falls() {
    let c = gallery();
    let t = ShaleTuning::default();
    let at = c.corner(16.5, 70.5);
    // Beside it, or above the ledge: nothing.
    assert!(!brain::under_shale(&c, at, at + Vec2::new(20.0, -10.0), &t));
    assert!(!brain::under_shale(&c, at, at + Vec2::new(0.0, 16.0), &t));
    assert!(brain::under_shale(&c, at, at + Vec2::new(8.0, -24.0), &t));
    let (s, p) = brain::shale_step(ShaleState::Hanging, at, true, 45.0, DT, &t);
    assert_eq!((s, p), (ShaleState::Shaking { left: 0.6 }, at));
    // 0.6 s of shaking, then it falls under gravity.
    let mut s = s;
    let mut p = at;
    let mut shook = 0.0;
    while matches!(s, ShaleState::Shaking { .. }) {
        (s, p) = brain::shale_step(s, p, false, 45.0, DT, &t);
        shook += DT;
    }
    assert!((shook - 0.6).abs() < 0.02, "{shook}");
    for _ in 0..60 {
        (s, p) = brain::shale_step(s, p, false, 45.0, DT, &t);
    }
    // About ½·45·1² = 22.5 px in the first second.
    assert!((at.y - p.y - 22.5).abs() < 1.0, "{}", at.y - p.y);
}

#[test]
fn a_gusting_vent_blows_rests_and_sputters_before_each_switch() {
    let look = |s| brain::gust(s, 3.0, 2.0, 0.6);
    assert_eq!(
        look(0.0),
        brain::GustLook {
            on: true,
            sputter: false
        }
    );
    assert_eq!(
        look(2.5),
        brain::GustLook {
            on: true,
            sputter: true
        }
    );
    assert_eq!(
        look(3.5),
        brain::GustLook {
            on: false,
            sputter: false
        }
    );
    assert_eq!(
        look(4.5),
        brain::GustLook {
            on: false,
            sputter: true
        }
    );
    assert_eq!(
        look(5.1),
        brain::GustLook {
            on: true,
            sputter: false
        }
    );
}

fn crusher_faces(app: &mut App) -> Vec<f32> {
    let mut q = app
        .world_mut()
        .query::<(&rock::CrusherPiece, &super::CavernPos)>();
    let mut v: Vec<f32> = q
        .iter(app.world())
        .filter(|(p, _)| p.back == 0)
        .map(|(_, pos)| pos.0.x)
        .collect();
    v.sort_by(f32::total_cmp);
    v
}

#[test]
fn the_gallery_crushers_slam_across_and_back_out_of_step() {
    let mut app = gallery_app(false);
    // Two Crushers, 2 tiles across: a face and an 8-tile shaft per row.
    assert_eq!(count(&mut app, Kind::Crusher), 2);
    assert_eq!(count(&mut app, Kind::CrusherPiece), 2 * 2 * 9);
    let mut q = app.world_mut().query::<&rock::Crusher>();
    for k in q.iter(app.world()) {
        assert_eq!(k.reach, 8.0 * TILE);
    }
    let c = gallery();
    let x = |col: f32| c.corner(col, 0.0).x;
    let near = |got: Vec<f32>, want: [f32; 4]| {
        assert!(
            got.iter().zip(want).all(|(g, w)| (g - w).abs() < 0.5),
            "{got:?} vs {want:?}"
        );
    };
    // The left one rests in its wall while the right one is across, its
    // face against the left wall's face.
    seconds(&mut app, 1.0);
    near(
        crusher_faces(&mut app),
        [x(15.5), x(15.5), x(16.5), x(16.5)],
    );
    // Two seconds later they have swapped.
    seconds(&mut app, 2.0);
    near(
        crusher_faces(&mut app),
        [x(23.5), x(23.5), x(24.5), x(24.5)],
    );
}

#[test]
fn the_gallery_shale_falls_on_the_wren_and_the_gust_switches() {
    let mut app = gallery_app(false);
    assert_eq!(count(&mut app, Kind::Shale), 3);
    // Put the Wren hovering under the middle piece.
    let under = gallery().corner(16.5, 73.0);
    {
        let mut q = app
            .world_mut()
            .query_filtered::<&mut crate::cabinets::thrust_flier::wren::Pilot, With<crate::cabinets::thrust_flier::wren::Wren>>();
        let mut p = q.single_mut(app.world_mut()).unwrap();
        p.flight.pos = under;
        p.flight.state = crate::cabinets::thrust_flier::flight::State::Flying;
    }
    app.update();
    let mut q = app.world_mut().query::<&rock::Shale>();
    let shaking = q
        .iter(app.world())
        .filter(|s| matches!(s.state, brain::ShaleState::Shaking { .. }))
        .count();
    assert_eq!(shaking, 1);
    // The updraft blows, rests after 3 s, and blows again.
    let vent = gallery().corner(14.5, 75.5);
    let wind = |app: &App| app.world().resource::<Cavern>().wind_at(vent);
    assert!(wind(&app).is_some());
    seconds(&mut app, 3.2);
    assert!(wind(&app).is_none());
    seconds(&mut app, 2.0);
    assert!(wind(&app).is_some());
}

#[test]
fn falling_shale_breaks_on_rock_and_is_gone() {
    // Invincible, so a brush with rock costs no life and no restart.
    let mut t = Tuning {
        debug_keys: true,
        invincible_hero: true,
        ..Tuning::default()
    };
    t.thrust_flier.enemy_gallery = true;
    t.thrust_flier.wren.hit_stop_seconds = 0.0;
    let mut app = app_with(t);
    app.update();
    let under = gallery().corner(16.5, 73.0);
    let away = gallery().corner(4.5, 73.0);
    let place = |app: &mut App, at: Vec2| {
        let mut q = app
            .world_mut()
            .query_filtered::<&mut crate::cabinets::thrust_flier::wren::Pilot, With<crate::cabinets::thrust_flier::wren::Wren>>();
        let mut p = q.single_mut(app.world_mut()).unwrap();
        p.flight.pos = at;
        p.flight.vel = Vec2::ZERO;
        p.flight.state = crate::cabinets::thrust_flier::flight::State::Flying;
    };
    // Wake the middle piece, then hold the Wren well clear of it.
    place(&mut app, under);
    app.update();
    for _ in 0..(3.0 / DT) as usize {
        place(&mut app, away);
        app.update();
    }
    // It fell to the floor below, broke and is gone; the others still hang.
    assert_eq!(count(&mut app, Kind::Shale), 2);
    let mut q = app.world_mut().query::<&rock::Shale>();
    assert!(
        q.iter(app.world())
            .all(|s| matches!(s.state, brain::ShaleState::Hanging))
    );
}

/// The Static's looks (#172): a Spitter breathes while idle, pulses its
/// glow through the warning and opens up to spit; a Drifter opens its eye
/// once awake.
#[test]
fn a_spitter_breathes_pulses_its_warning_and_spits_and_a_drifter_wakes() {
    use super::{drifter_frames, spitter_frame};
    let idle: Vec<usize> = (0..4)
        .map(|i| spitter_frame(false, false, i as f32 * 0.5 + 0.01))
        .collect();
    assert_eq!(idle, [0, 1, 0, 1]);
    let glow: Vec<usize> = (0..4)
        .map(|i| spitter_frame(false, true, i as f32 * 0.1 + 0.01))
        .collect();
    assert_eq!(glow, [2, 3, 2, 3]);
    assert_eq!(spitter_frame(true, true, 0.3), 4);
    assert_eq!(drifter_frames(false), [0, 1]);
    assert_eq!(drifter_frames(true), [2, 3]);
}

/// The rock hazards' looks (#172): a Crusher's head strains while it sheds
/// dust before moving and rests otherwise; the hazards stay Clay rock and
/// the bolt crackles through four frames.
#[test]
fn a_crusher_head_strains_while_it_sheds_dust() {
    use super::brain::CrusherLook;
    use super::rock::head_frame;
    assert_eq!(
        head_frame(CrusherLook {
            out: 0.0,
            dust: false
        }),
        0
    );
    assert_eq!(
        head_frame(CrusherLook {
            out: 0.0,
            dust: true
        }),
        1
    );
    assert_eq!(
        head_frame(CrusherLook {
            out: 1.0,
            dust: true
        }),
        1
    );
    assert_eq!(
        head_frame(CrusherLook {
            out: 0.5,
            dust: false
        }),
        0
    );
    let frames = |name| {
        crate::sprites::sprite_pixels(name, super::CABINET)
            .unwrap()
            .frames
    };
    assert_eq!(frames("c2_crusher_head"), 2);
    assert_eq!(frames("c2_bolt") as usize, super::CRACKLE_FRAMES.len());
}
