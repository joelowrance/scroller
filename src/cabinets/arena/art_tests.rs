//! BREACH LINE's sprite files (#272 slice F): the sizes and frame counts in
//! `docs/cabinets/3-arena.md` ("Art") and its palette rules, and the frame
//! picks the view makes from them.

use super::grid::{self, COLS, ROWS};
use super::view::{enemy_frame, floor_frames, hero_facing, rock_mask, wire_segments};
use crate::sprites::{is_background, sprite_text};
use bevy::prelude::*;

/// Every sprite the arena draws: name, width, height, frames.
const SPRITES: &[(&str, usize, usize, usize)] = &[
    ("c3_floor", 12, 12, 6),
    // One frame per mask of non-rock neighbours (N=1 E=2 S=4 W=8).
    ("c3_rock", 12, 12, 16),
    // Spoil heaps x2, Static crate, Iron root.
    ("c3_cover", 12, 12, 4),
    ("c3_wreck_top", 48, 24, 2),
    // Open, shut, open with the lamp Ice, open with the lamp Sprout.
    ("c3_cage", 24, 24, 4),
    // Shut, glowing x2, open.
    ("c3_breach", 12, 12, 4),
    // 8 facings clockwise from north x (stand, step).
    ("c3_hero_top", 12, 12, 16),
    ("c3_dart", 4, 4, 2),
    ("c3_blowout", 112, 112, 4),
    // 4 looks x (stand, wave, run).
    ("c3_stray", 8, 10, 12),
    ("c3_bang", 6, 6, 2),
    ("c3_lurcher", 12, 12, 4),
    ("c3_skitter", 10, 10, 3),
    ("c3_reeler", 14, 12, 5),
    ("c3_spitter", 14, 14, 5),
    ("c3_glob", 6, 6, 2),
    ("c3_plodder", 20, 20, 6),
    ("c3_tether", 12, 12, 3),
    ("c3_wire", 4, 4, 3),
    ("c3_strip_stray", 6, 6, 1),
    ("c3_strip_enemy", 6, 6, 1),
    ("c3_strip_surge", 4, 4, 2),
];

/// Floor, rock, cover and the wreck: drawn behind everything that moves.
const BACKGROUNDS: &[&str] = &["c3_floor", "c3_rock", "c3_cover", "c3_wreck_top"];

/// The Static: every enemy, drawn with a Foam outline and Ice eyes.
const ENEMIES: &[&str] = &[
    "c3_lurcher",
    "c3_skitter",
    "c3_reeler",
    "c3_spitter",
    "c3_plodder",
    "c3_tether",
];

const UMBER: char = '1';
const OCHRE: char = '3';
const SPROUT: char = '4';
const FOAM: char = '5';
const EMBER: char = '6';
const ICE: char = '7';

/// The Hero's facings in `c3_hero_top`'s order, as screen directions
/// (y down): N, NE, E, SE, S, SW, W, NW.
const FACINGS: [(f32, f32); 8] = [
    (0.0, -1.0),
    (1.0, -1.0),
    (1.0, 0.0),
    (1.0, 1.0),
    (0.0, 1.0),
    (-1.0, 1.0),
    (-1.0, 0.0),
    (-1.0, -1.0),
];

type Frame = Vec<Vec<char>>;

/// A sprite file's frames as rows of characters.
fn frames(name: &str) -> Vec<Frame> {
    let text = sprite_text(name).unwrap_or_else(|| panic!("no sprite {name}"));
    let mut out = vec![Vec::new()];
    for line in text.lines().filter(|l| !l.starts_with('#')) {
        if line.trim().is_empty() {
            if !out.last().unwrap().is_empty() {
                out.push(Vec::new());
            }
        } else {
            out.last_mut()
                .unwrap()
                .push(line.trim_end().chars().collect());
        }
    }
    out.retain(|f| !f.is_empty());
    out
}

fn has(frame: &Frame, role: char) -> bool {
    frame.iter().flatten().any(|&c| c == role)
}

fn count(frame: &Frame, role: char) -> usize {
    frame.iter().flatten().filter(|&&c| c == role).count()
}

/// The mean position of a role's pixels, relative to the frame's middle.
fn centroid(frame: &Frame, role: char) -> (f32, f32) {
    let (w, h) = (frame[0].len() as f32, frame.len() as f32);
    let (mut sx, mut sy, mut n) = (0.0, 0.0, 0.0);
    for (y, row) in frame.iter().enumerate() {
        for (x, &c) in row.iter().enumerate() {
            if c == role {
                sx += x as f32 + 0.5 - w / 2.0;
                sy += y as f32 + 0.5 - h / 2.0;
                n += 1.0;
            }
        }
    }
    (sx / n, sy / n)
}

/// Whether a sprite's frame may use one of the ruled roles.
fn allowed(role: char, name: &str, frame: usize) -> bool {
    match role {
        // Ice is the Static and danger.
        ICE => {
            ENEMIES.contains(&name)
                || matches!(name, "c3_glob" | "c3_wire" | "c3_strip_enemy")
                || match name {
                    "c3_breach" => frame >= 1,
                    "c3_bang" => frame == 1,
                    "c3_cage" => frame == 2,
                    "c3_strip_surge" => frame == 0,
                    _ => false,
                }
        }
        // Sprout is safe: the Strays, the Hero's visor, a cleared cage.
        SPROUT => {
            matches!(name, "c3_stray" | "c3_hero_top" | "c3_strip_stray")
                || match name {
                    "c3_bang" => frame == 0,
                    "c3_cage" => frame == 1 || frame == 3,
                    _ => false,
                }
        }
        // Ember is the Hero's.
        EMBER => matches!(name, "c3_hero_top" | "c3_dart" | "c3_blowout"),
        _ => unreachable!(),
    }
}

#[test]
fn arena_sprites_keep_their_sizes_and_palette_rules() {
    for &(name, width, height, count) in SPRITES {
        let frames = frames(name);
        assert_eq!(frames.len(), count, "{name} frames");
        for (i, frame) in frames.iter().enumerate() {
            assert_eq!(frame.len(), height, "{name} frame {i} height");
            assert!(
                frame.iter().all(|row| row.len() == width),
                "{name} frame {i} width"
            );
            for role in [ICE, SPROUT, EMBER] {
                assert!(
                    !has(frame, role) || allowed(role, name, i),
                    "{name} frame {i} uses role {role} where the palette rules forbid it"
                );
            }
        }
    }
    for name in BACKGROUNDS {
        assert!(is_background(name), "{name} is marked background");
    }
}

/// Everything that moves on its own has a Foam outline, and the Static's
/// eyes and seams are Ice.
#[test]
fn the_static_is_outlined_in_foam_with_ice_eyes() {
    for name in ENEMIES {
        for (i, frame) in frames(name).iter().enumerate() {
            let size = frame.len() * frame[0].len();
            assert!(
                count(frame, FOAM) * 8 > size,
                "{name} frame {i} Foam outline"
            );
            assert!(has(frame, ICE), "{name} frame {i} Ice eyes");
        }
    }
    for name in ["c3_glob", "c3_dart"] {
        for (i, frame) in frames(name).iter().enumerate() {
            assert!(has(frame, FOAM), "{name} frame {i} Foam core");
        }
    }
    for (i, frame) in frames("c3_glob").iter().enumerate() {
        assert!(has(frame, ICE), "c3_glob frame {i} is Ice");
    }
    for (i, frame) in frames("c3_dart").iter().enumerate() {
        assert!(has(frame, EMBER), "c3_dart frame {i} is Ember");
    }
}

/// The Hero's facing is the aim, so each facing's frames put the Sprout
/// visor and the Ember gun on that side of the Hero, in the order the code
/// indexes them (frame = facing * 2 + step).
#[test]
fn the_hero_faces_the_way_its_frame_says() {
    let hero = frames("c3_hero_top");
    for (i, frame) in hero.iter().enumerate() {
        let (fx, fy) = FACINGS[i / 2];
        for role in [SPROUT, EMBER] {
            let (cx, cy) = centroid(frame, role);
            assert!(
                cx * fx + cy * fy > 0.5,
                "c3_hero_top frame {i}: role {role} at ({cx:.1}, {cy:.1}) isn't toward ({fx}, {fy})"
            );
        }
        assert!(count(frame, FOAM) > 20, "c3_hero_top frame {i} Foam suit");
    }
}

/// A rock tile's lit edge runs along each side that faces a non-rock tile
/// and no other (mask N=1 E=2 S=4 W=8), so neighbouring rock joins without
/// a seam. Rock and floor fill their tile.
#[test]
fn rock_edges_face_the_floor() {
    for (mask, frame) in frames("c3_rock").iter().enumerate() {
        assert!(
            frame.iter().flatten().all(|&c| c != '.'),
            "mask {mask} solid"
        );
        for (bit, side, edge) in [
            (1, frame[0][2..10].to_vec(), OCHRE),
            (2, frame[2..10].iter().map(|r| r[11]).collect(), UMBER),
            (4, frame[11][2..10].to_vec(), UMBER),
            (8, frame[2..10].iter().map(|r| r[0]).collect(), OCHRE),
        ] {
            let all_edge = side.iter().all(|&c| c == edge);
            assert_eq!(all_edge, mask & bit != 0, "mask {mask} side {bit}");
        }
    }
    for (i, frame) in frames("c3_floor").iter().enumerate() {
        assert!(
            frame.iter().flatten().all(|&c| c != '.'),
            "c3_floor {i} solid"
        );
    }
}

/// The lamps and glows the doc gives a colour, not just allow one.
#[test]
fn lamps_and_warnings_show_their_colours() {
    let cage = frames("c3_cage");
    assert!(!has(&cage[0], ICE) && !has(&cage[0], SPROUT), "lamp off");
    assert!(
        has(&cage[1], SPROUT),
        "shut cage rides with the lamp Sprout"
    );
    assert!(has(&cage[2], ICE), "the lamp is Ice while the wave runs");
    assert!(has(&cage[3], SPROUT), "the lamp is Sprout once it's clear");
    let breach = frames("c3_breach");
    for (i, frame) in breach.iter().enumerate().skip(1) {
        assert!(has(frame, ICE), "c3_breach frame {i} glows Ice");
    }
    let bang = frames("c3_bang");
    assert!(
        has(&bang[0], SPROUT) && has(&bang[1], ICE),
        "the \"!\" colours"
    );
    let pip = frames("c3_strip_surge");
    assert!(has(&pip[0], ICE) && has(&pip[1], FOAM), "surge pips");
    for (i, frame) in frames("c3_stray").iter().enumerate() {
        assert!(
            has(frame, SPROUT) && has(frame, FOAM),
            "c3_stray frame {i}: Sprout clothes, Foam face"
        );
    }
}

/// The Blowout's ring grows frame by frame and ends at its 56 px radius.
#[test]
fn the_blowout_ring_grows_to_its_radius() {
    let mut last = 0.0;
    for (i, frame) in frames("c3_blowout").iter().enumerate() {
        let reach = frame
            .iter()
            .enumerate()
            .flat_map(|(y, row)| {
                row.iter()
                    .enumerate()
                    .filter(|(_, c)| **c != '.')
                    .map(move |(x, _)| (x as f32 + 0.5 - 56.0).hypot(y as f32 + 0.5 - 56.0))
            })
            .fold(0.0, f32::max);
        assert!(reach > last, "frame {i} grows");
        last = reach;
    }
    assert!((55.0..=56.0).contains(&last), "ends at 56 px, got {last}");
}

/// A live wire segment reaches both ends of its tile, so the tiled line
/// has no gaps.
#[test]
fn live_wire_segments_join() {
    let live = &frames("c3_wire")[2];
    assert!(live.iter().any(|r| r.iter().all(|&c| c != '.')), "unbroken");
}

/// The view picks a `c3_hero_top` facing for every aim, matching the
/// frame order the art test above checks.
#[test]
fn the_view_turns_the_aim_into_a_facing() {
    for (i, &(x, y)) in FACINGS.iter().enumerate() {
        // FACINGS is in screen space (y down); the sim's aim is y up.
        let aim = Vec2::new(x, -y).normalize();
        assert_eq!(hero_facing(aim), i, "aim {aim}");
        let nudged = Vec2::from_angle(0.3).rotate(aim);
        assert_eq!(hero_facing(nudged), i, "nudged aim {nudged}");
    }
}

/// A rock tile's mask has a bit for each side that isn't rock, and the
/// pit's edge (off the grid) counts as rock.
#[test]
fn rock_masks_mark_the_open_sides() {
    let inside = |c: IVec2| c.x <= 2 || c.y <= 2 || c.x >= COLS || c.y >= ROWS;
    assert_eq!(rock_mask(inside, IVec2::new(2, 5)), 2, "the open is east");
    assert_eq!(rock_mask(inside, IVec2::new(5, 2)), 4, "the open is south");
    assert_eq!(
        rock_mask(inside, IVec2::new(2, 2)),
        0,
        "a corner in the rock"
    );
    assert_eq!(rock_mask(|_| false, IVec2::new(5, 5)), 15, "a lone pillar");
    assert_eq!(rock_mask(|c| c == grid::UP, IVec2::ZERO), 14, "rock above");
}

/// Floor tiles never repeat the same frame three in a row, either way.
#[test]
fn floor_frames_never_run_three_alike() {
    let picks = floor_frames();
    let at = |x: i32, y: i32| picks[(y * COLS + x) as usize];
    let count = frames("c3_floor").len();
    for y in 0..ROWS {
        for x in 0..COLS {
            assert!(at(x, y) < count);
            if x >= 2 {
                assert!(!(at(x, y) == at(x - 1, y) && at(x, y) == at(x - 2, y)));
            }
            if y >= 2 {
                assert!(!(at(x, y) == at(x, y - 1) && at(x, y) == at(x, y - 2)));
            }
        }
    }
}

/// Every frame the view picks for an enemy is one its sprite has, and each
/// state picks the frame the Art table names.
#[test]
fn enemy_frames_follow_the_art_table() {
    use super::enemies::tether::WireState;
    use super::enemies::{Enemy, Mind, skitter::Skitter, spitter::Spitter};
    use super::grid::Kind;
    let tuning = crate::tuning::Tuning::default();
    let t = &tuning.arena;
    let count = |name: &str| SPRITES.iter().find(|s| s.0 == name).unwrap().3;
    let make = |kind| Enemy::new(0, kind, Vec2::ZERO, Vec2::ZERO, t);
    let mut picked: Vec<(&str, usize)> = Vec::new();
    for walk in 0..4 {
        for (kind, name) in [
            (Kind::Lurcher, "c3_lurcher"),
            (Kind::Skitter, "c3_skitter"),
            (Kind::Spitter, "c3_spitter"),
            (Kind::Plodder, "c3_plodder"),
            (Kind::Tether, "c3_tether"),
        ] {
            for state in [WireState::Off, WireState::Warning, WireState::Live] {
                let e = make(kind);
                picked.push((name, enemy_frame(&e, walk, true, state, &tuning)));
            }
        }
    }
    for (name, frame) in &picked {
        assert!(*frame < count(name), "{name} frame {frame}");
    }
    let frame = |e: &Enemy| enemy_frame(e, 1, true, WireState::Off, &tuning);
    let mut skitter = make(Kind::Skitter);
    assert_eq!(frame(&skitter), 2, "paused");
    skitter.mind = Mind::Skitter(Skitter {
        dashing: true,
        ..Skitter::default()
    });
    assert_eq!(frame(&skitter), 1, "dashing");
    let mut spitter = make(Kind::Spitter);
    spitter.mind = Mind::Spitter(Spitter {
        reload: 0.0,
        swell: Some(t.spitter.warn_seconds),
    });
    assert_eq!(frame(&spitter), 2, "starting to swell");
    spitter.mind = Mind::Spitter(Spitter {
        reload: 0.0,
        swell: Some(0.01),
    });
    assert_eq!(frame(&spitter), 3, "about to spit");
    spitter.mind = Mind::Spitter(Spitter {
        reload: t.spitter.reload_seconds,
        swell: None,
    });
    assert_eq!(frame(&spitter), 4, "just spat");
    let mut plodder = make(Kind::Plodder);
    assert!(frame(&plodder) < 4);
    plodder.hp = 3;
    assert!((4..6).contains(&frame(&plodder)), "cracked");
    let pylon = make(Kind::Tether);
    assert_eq!(enemy_frame(&pylon, 0, true, WireState::Live, &tuning), 2);
    assert_eq!(enemy_frame(&pylon, 0, true, WireState::Warning, &tuning), 1);
    assert_eq!(
        enemy_frame(&pylon, 0, false, WireState::Live, &tuning),
        0,
        "partner gone"
    );
}

/// A wire's segments run from pylon to pylon, between them, and only
/// while the wire warns or is live.
#[test]
fn wire_segments_run_between_the_pylons() {
    use super::grid::{
        Layout, cell_center,
        tests::{ONE_SURGE, spec},
    };
    use super::sim::{Input, Sim};
    let mut sp = spec(&["", "", "", "", "", " t          t"], ONE_SURGE);
    sp.tethers = vec![(0, 1)];
    let mut sim = Sim::new(vec![Layout::from_spec(&sp).unwrap()], 1.0);
    sim.started = true;
    sim.wave.started = 1;
    let t = crate::tuning::Tuning::default().arena;
    sim.step(Input::default(), 0.1, &t);
    assert!(wire_segments(&sim, true).is_empty(), "off at first");
    sim.step(Input::default(), 1.0, &t);
    let warning = wire_segments(&sim, true);
    let (from, to) = (
        cell_center(IVec2::new(2, 6)),
        cell_center(IVec2::new(13, 6)),
    );
    assert!(!warning.is_empty());
    assert!(
        warning
            .iter()
            .all(|(at, f)| *f == 1 && at.y == from.y && at.x > from.x + 6.0 && at.x < to.x - 6.0)
    );
    sim.step(Input::default(), 0.8, &t);
    assert!(
        wire_segments(&sim, false).iter().all(|(_, f)| *f == 2),
        "live"
    );
}
