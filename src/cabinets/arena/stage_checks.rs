//! The Stage checks (`docs/cabinets/3-arena.md`, "Stage checks"): the ten
//! arenas and the gallery parse; every arena is ringed with rock with one
//! cage pad; everything is reachable from the pad; Breaches, Strays and
//! wires keep clear of it; the counts match the doc's tables; each Stage's
//! pace lands in its band; the autopilot clears every arena within its par
//! times the factor; the bad autopilot (the human proxy) clears Stage 1
//! losing at most 2 lives; a perfect Stage scores 25–40k; and the Attract
//! Mode demo plays arena 1-1 cleanly.
//!
//! Everything runs on the plain-data model (`arena::sim`), so a stuck
//! arena fails a test instead of hanging the stages script. The speed rule
//! is `enemies::tests::every_enemy_and_every_shot_is_slower_than_the_hero`.

use bevy::math::{IVec2, Vec2};

use super::autopilot::Pilot;
use super::grid::{COLS, Kind, Layout, ROWS, StageSpec, TILE, Tile, cell_center, cell_of, cells};
use super::sim::{self, Event, Phase, Sim};
use super::tuning::ArenaTuning;
use super::{GALLERY, STAGES, pace_seconds, stage, stage_bonus_points};

const DT: f32 = 1.0 / 60.0;

fn t() -> ArenaTuning {
    crate::tuning::Tuning::parse(include_str!("../../../assets/tuning.ron"))
        .unwrap()
        .arena
}

/// One arena as the doc's tables give it.
struct Row {
    name: &'static str,
    par: f32,
    surges: usize,
    strays: usize,
    /// Every kind in the wave, Tethers included, and no others.
    kinds: &'static [Kind],
    /// Counts the doc names: the wave's total of that kind.
    counts: &'static [(Kind, u32)],
    /// The LAST SURGE's whole contents, where the doc names them.
    last: &'static [(Kind, u32)],
    tether_pairs: usize,
    floor_breaches: bool,
    /// The way into the arena from its pad (where the cage comes from).
    into: Vec2,
}

const TABLES: [[Row; 5]; 2] = {
    use Kind::*;
    [
        [
            Row {
                name: "WRECK FLOOR",
                par: 18.0,
                surges: 2,
                strays: 1,
                kinds: &[Lurcher],
                counts: &[(Lurcher, 7)],
                last: &[(Lurcher, 4)],
                tether_pairs: 0,
                floor_breaches: false,
                into: Vec2::Y,
            },
            Row {
                name: "SORTING PIT",
                par: 22.0,
                surges: 3,
                strays: 2,
                kinds: &[Lurcher, Skitter],
                counts: &[(Skitter, 8)],
                last: &[(Skitter, 4)],
                tether_pairs: 0,
                floor_breaches: false,
                into: Vec2::Y,
            },
            Row {
                name: "DRAG LINES",
                par: 24.0,
                surges: 3,
                strays: 3,
                kinds: &[Lurcher, Skitter, Reeler],
                counts: &[(Reeler, 2)],
                last: &[],
                tether_pairs: 0,
                floor_breaches: false,
                into: Vec2::Y,
            },
            Row {
                name: "SPILL HALL",
                par: 24.0,
                surges: 3,
                strays: 2,
                kinds: &[Lurcher, Spitter, Skitter],
                counts: &[(Spitter, 3)],
                last: &[],
                tether_pairs: 0,
                floor_breaches: false,
                into: Vec2::Y,
            },
            Row {
                name: "HOLDING PEN",
                par: 28.0,
                surges: 4,
                strays: 4,
                kinds: &[Lurcher, Skitter, Reeler, Spitter],
                counts: &[],
                last: &[(Skitter, 6), (Reeler, 2)],
                tether_pairs: 0,
                floor_breaches: false,
                into: Vec2::Y,
            },
        ],
        [
            Row {
                name: "ROOT GALLERY",
                par: 22.0,
                surges: 3,
                strays: 2,
                kinds: &[Lurcher, Plodder, Skitter],
                counts: &[(Plodder, 2)],
                last: &[],
                tether_pairs: 0,
                floor_breaches: false,
                into: Vec2::X,
            },
            Row {
                name: "PYLON RUN",
                par: 24.0,
                surges: 3,
                strays: 2,
                kinds: &[Tether, Lurcher, Spitter],
                counts: &[],
                last: &[],
                tether_pairs: 2,
                floor_breaches: false,
                into: Vec2::NEG_X,
            },
            Row {
                name: "CISTERN",
                par: 26.0,
                surges: 3,
                strays: 4,
                kinds: &[Skitter, Reeler, Spitter],
                counts: &[(Reeler, 3)],
                last: &[],
                tether_pairs: 0,
                floor_breaches: true,
                into: Vec2::Y,
            },
            Row {
                name: "CROSSCUT",
                par: 26.0,
                surges: 4,
                strays: 3,
                kinds: &[Tether, Plodder, Spitter, Skitter],
                counts: &[],
                last: &[],
                tether_pairs: 1,
                floor_breaches: false,
                into: Vec2::Y,
            },
            Row {
                name: "THE FOOTING",
                par: 30.0,
                surges: 4,
                strays: 4,
                kinds: &[Lurcher, Skitter, Reeler, Spitter, Plodder, Tether],
                counts: &[],
                last: &[(Plodder, 2), (Skitter, 6), (Reeler, 2)],
                tether_pairs: 1,
                floor_breaches: false,
                into: Vec2::NEG_Y,
            },
        ],
    ]
};

/// Every arena of both Stages, named "1-1 WRECK FLOOR" and so on.
fn all_arenas() -> Vec<(String, usize, Layout)> {
    (0..STAGES.len())
        .flat_map(|s| {
            stage(s)
                .into_iter()
                .enumerate()
                .map(move |(i, a)| (format!("{}-{} {}", s + 1, i + 1, a.name), s, a))
        })
        .collect()
}

fn gallery() -> Vec<Layout> {
    StageSpec::parse(GALLERY).and_then(|s| s.layouts()).unwrap()
}

fn at(cell: IVec2) -> usize {
    (cell.y * COLS + cell.x) as usize
}

/// A wave's total of each kind (Tethers from the grid).
fn total(a: &Layout, kind: Kind) -> u32 {
    if kind == Kind::Tether {
        return a.tethers.len() as u32;
    }
    a.surges
        .iter()
        .flat_map(|s| s.enemies.iter())
        .filter(|e| e.kind == kind)
        .map(|e| e.count)
        .sum()
}

#[test]
fn every_arena_is_ringed_with_rock_with_one_pad_and_a_breach() {
    for (name, _, a) in all_arenas()
        .into_iter()
        .chain(gallery().into_iter().map(|a| (a.name.clone(), 0, a)))
    {
        for c in cells() {
            let edge = c.x == 0 || c.y == 0 || c.x == COLS - 1 || c.y == ROWS - 1;
            if edge {
                let tile = a.tile(c);
                assert!(
                    matches!(tile, Tile::Rock | Tile::WallBreach),
                    "{name}: {c} on the edge is {tile:?}"
                );
            }
        }
        // One pad: its tiles touch.
        assert!(!a.pad.is_empty(), "{name}");
        for p in &a.pad {
            assert!(
                a.pad.len() == 1 || a.pad.iter().any(|q| (*q - *p).abs().element_sum() == 1),
                "{name}: the pad is in pieces"
            );
        }
        assert!(!a.breaches.is_empty(), "{name}: no Breach");
    }
}

#[test]
fn everything_is_reachable_from_the_pad() {
    for (name, _, a) in all_arenas()
        .into_iter()
        .chain(gallery().into_iter().map(|a| (a.name.clone(), 0, a)))
    {
        let dist = a.distances_to(cell_of(a.pad_center()));
        for c in cells() {
            if matches!(a.tile(c), Tile::Floor | Tile::Pad | Tile::FloorBreach) {
                assert!(dist[at(c)] != u32::MAX, "{name}: {c} is cut off");
            }
        }
        for b in &a.breaches {
            let m = cell_of(b.mouth);
            assert!(dist[at(m)] != u32::MAX, "{name}: a Breach mouth is cut off");
        }
    }
}

#[test]
fn breaches_strays_and_wires_keep_clear_of_the_pad() {
    for (name, _, a) in all_arenas() {
        let pad = a.pad_center();
        for b in &a.breaches {
            let tiles = b.mouth.distance(pad) / TILE;
            assert!(
                tiles >= 6.0,
                "{name}: a Breach mouth {tiles:.1} tiles from the pad"
            );
        }
        for &s in &a.strays {
            for &p in &a.pad {
                let d = (s - p).abs();
                assert!(d.x.max(d.y) > 2, "{name}: a Stray at {s} by the pad");
            }
        }
        // No wire through the pad's 3 × 3 tiles (the pad and a tile round).
        let near_pad = |c: IVec2| a.pad.iter().any(|p| (c - *p).abs().max_element() <= 1);
        for &(x, y) in &a.tether_pairs {
            let (from, to) = (cell_center(a.tethers[x]), cell_center(a.tethers[y]));
            for k in 0..=100 {
                let c = cell_of(from.lerp(to, k as f32 / 100.0));
                assert!(!near_pad(c), "{name}: a wire passes {c} by the pad");
            }
        }
    }
}

#[test]
fn the_counts_match_the_docs_tables() {
    for (s, rows) in TABLES.iter().enumerate() {
        let arenas = stage(s);
        assert_eq!(arenas.len(), rows.len(), "Stage {}", s + 1);
        for (row, a) in rows.iter().zip(&arenas) {
            let name = format!("{}-? {}", s + 1, row.name);
            assert_eq!(a.name, row.name);
            assert_eq!(a.par, row.par, "{name}: par");
            assert_eq!(a.surges.len(), row.surges, "{name}: surges");
            assert_eq!(a.strays.len(), row.strays, "{name}: Strays");
            assert_eq!(
                a.tether_pairs.len(),
                row.tether_pairs,
                "{name}: Tether pairs"
            );
            assert_eq!(a.tethers.len(), row.tether_pairs * 2, "{name}: pylons");
            let all = [
                Kind::Lurcher,
                Kind::Skitter,
                Kind::Reeler,
                Kind::Spitter,
                Kind::Plodder,
                Kind::Tether,
            ];
            for kind in all {
                let has = total(a, kind) > 0;
                assert_eq!(has, row.kinds.contains(&kind), "{name}: {kind:?}");
            }
            for &(kind, n) in row.counts {
                assert_eq!(total(a, kind), n, "{name}: {kind:?}");
            }
            if !row.last.is_empty() {
                let last = a.surges.last().unwrap();
                let mut got: Vec<(Kind, u32)> =
                    last.enemies.iter().map(|e| (e.kind, e.count)).collect();
                let mut want = row.last.to_vec();
                got.sort_by_key(|k| format!("{k:?}"));
                want.sort_by_key(|k| format!("{k:?}"));
                assert_eq!(got, want, "{name}: the LAST SURGE");
            }
            let floor = a.breaches.iter().any(|b| b.floor);
            assert_eq!(floor, row.floor_breaches, "{name}: floor Breaches");
            if s == 0 {
                assert!(
                    a.pad.iter().all(|c| c.y == ROWS - 2),
                    "{name}: pad on the bottom edge"
                );
            }
            assert_eq!(a.way_in(), row.into, "{name}: the cage's side");
        }
    }
}

#[test]
fn the_gallery_has_every_kind_two_strays_and_a_tether_pair() {
    let g = gallery();
    assert_eq!(g.len(), 1);
    let a = &g[0];
    for kind in [
        Kind::Lurcher,
        Kind::Skitter,
        Kind::Reeler,
        Kind::Spitter,
        Kind::Plodder,
        Kind::Tether,
    ] {
        assert!(total(a, kind) > 0, "the gallery has no {kind:?}");
    }
    assert_eq!(a.strays.len(), 2);
    assert_eq!(a.tether_pairs.len(), 1);
}

#[test]
fn each_stages_pace_lands_in_its_band() {
    let t = t();
    for s in 0..2 {
        let pace = pace_seconds(&stage(s), &t);
        eprintln!("Stage {} pace: {pace:.0} s", s + 1);
        assert!(
            (t.stage.min_seconds..=t.stage.max_seconds).contains(&pace),
            "Stage {}: {pace} s",
            s + 1
        );
    }
}

/// How a played Stage went.
#[derive(Debug, Default)]
struct Played {
    cleared: bool,
    lives_lost: u32,
    /// Everything the play paid, the Stage bonuses included.
    score: u64,
    /// Each wave's seconds, from the arena's first press to its clear.
    waves: Vec<f32>,
    saved: u32,
    seconds: f32,
}

/// Plays Stage `s` with `pilot` on the plain-data model, for at most
/// `limit` seconds. A lost life restarts the arena as the kit would
/// (without the hit-stop); `invincible` ignores hits instead.
fn play(s: usize, pilot: Pilot, invincible: bool, limit: f32) -> Played {
    play_at(s, pilot, invincible, limit, DT)
}

/// [`play`] at steps of `dt` seconds (the web build's frames vary).
fn play_at(s: usize, mut pilot: Pilot, invincible: bool, limit: f32, dt: f32) -> Played {
    let t = t();
    let mut sim = Sim::new(stage(s), t.stage.speed_factor(s));
    let mut out = Played::default();
    while out.seconds < limit && sim.phase != Phase::Done && out.lives_lost < 20 {
        let input = pilot.input(&sim, &t, dt);
        let events = sim.step(input, dt, &t);
        out.seconds += dt;
        let mut hit = false;
        for e in &events {
            out.score += sim::points(e, &t);
            match e {
                Event::HeroHit if !invincible => hit = true,
                Event::WaveCleared { .. } => out.waves.push(sim.wave_seconds),
                Event::StraySaved { .. } => out.saved += 1,
                Event::StageDone => out.cleared = true,
                _ => {}
            }
        }
        if hit {
            out.lives_lost += 1;
            sim.restart(&t);
        }
    }
    if out.cleared {
        out.score += stage_bonus_points(&t, out.lives_lost);
    }
    out
}

#[test]
fn the_autopilot_clears_every_arena_within_par_times_the_factor() {
    let t = t();
    for s in 0..2 {
        let played = play(s, Pilot::good(), true, 600.0);
        assert!(played.cleared, "Stage {}: {played:?}", s + 1);
        for ((name, _, a), wave) in all_arenas()
            .iter()
            .filter(|(_, st, _)| *st == s)
            .zip(&played.waves)
        {
            let limit = a.par * t.stage.autopilot_par_factor;
            eprintln!("{name}: {wave:.1} s (par {:.0}, limit {limit:.0})", a.par);
            assert!(*wave <= limit, "{name}: {wave:.1} s, over {limit:.1}");
        }
        // At 30 frames a second too, as a slow browser runs it.
        let slow = play_at(s, Pilot::good(), true, 600.0, 1.0 / 30.0);
        assert!(slow.cleared, "Stage {} at 30 fps: {slow:?}", s + 1);
    }
}

#[test]
fn the_human_proxy_clears_stage_1_losing_at_most_two_lives() {
    let t = t();
    let one = play(0, Pilot::bad(), false, 900.0);
    let two = play(1, Pilot::bad(), false, 900.0);
    eprintln!(
        "The bad autopilot: Stage 1 lost {} lives (cleared: {}), Stage 2 lost {} (cleared: {})",
        one.lives_lost, one.cleared, two.lives_lost, two.cleared
    );
    assert!(one.cleared, "{one:?}");
    assert!(
        one.lives_lost <= t.proxy.max_lives_lost,
        "Stage 1 cost the human proxy {} lives",
        one.lives_lost
    );
}

/// A perfect Stage: every enemy killed (a Plodder's split Skitters too),
/// every Stray saved and ALL SAFE in every arena that has Strays, every
/// wave cleared at its par, and the Stage clear and no-miss bonuses. The
/// par bonus is the skill bonus on top (the doc's own count allows only
/// "some"), and capsule medals aren't counted.
fn perfect(s: usize, t: &ArenaTuning) -> u64 {
    let mut score = stage_bonus_points(t, 0);
    for a in &stage(s) {
        for kind in [
            Kind::Lurcher,
            Kind::Skitter,
            Kind::Reeler,
            Kind::Spitter,
            Kind::Plodder,
            Kind::Tether,
        ] {
            score += total(a, kind) as u64 * kind.score(t);
        }
        score += 2 * total(a, Kind::Plodder) as u64 * Kind::Skitter.score(t);
        let strays = a.strays.len() as u64;
        score += strays * t.score.stray;
        if strays > 0 {
            score += t.score.all_safe;
        }
        score += t.score.wave_clear;
    }
    score
}

#[test]
fn a_perfect_stage_scores_25_to_40k() {
    let t = t();
    for s in 0..2 {
        let played = play(s, Pilot::good(), true, 600.0);
        let best = perfect(s, &t);
        eprintln!(
            "Stage {}: perfect {best}, the autopilot scored {} saving {} Strays",
            s + 1,
            played.score,
            played.saved
        );
        assert!((25_000..=40_000).contains(&best), "Stage {}: {best}", s + 1);
    }
}

#[test]
fn the_demo_plays_arena_1_1_cleanly() {
    let t = t();
    let seconds = crate::tuning::Tuning::default().attract_demo_seconds;
    let mut sim = Sim::new(stage(0), t.stage.speed_factor(0));
    let (mut kills, mut saved, mut lost, mut cleared) = (0, 0, 0, false);
    let mut clock = 0.0;
    while clock < seconds {
        let events = sim.step(super::autopilot::input(&sim, &t), DT, &t);
        clock += DT;
        for e in &events {
            match e {
                Event::Killed { .. } => kills += 1,
                Event::StraySaved { .. } => saved += 1,
                Event::HeroHit => lost += 1,
                Event::WaveCleared { .. } => cleared = true,
                _ => {}
            }
        }
    }
    assert_eq!(lost, 0, "the demo lost a life");
    assert!(kills > 0);
    assert!(saved >= 1, "it saves 1-1's Stray");
    assert!(
        cleared || sim.wave.started >= 2,
        "it clears or reaches the second surge"
    );
}
