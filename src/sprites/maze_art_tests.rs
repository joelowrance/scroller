//! The maze chase's sprite files (#233 slice F1): the sizes and frame counts
//! in `docs/cabinets/2-maze.md` ("Art") and its palette rules. They live here
//! until `src/cabinets/maze/` exists, which can take them over.

use super::{is_background, sprite_text};

/// Every sprite the maze chase draws: name, width, height, frames.
const SPRITES: &[(&str, usize, usize, usize)] = &[
    // 4 facings x (stand, run A, run B), hit, crawl, 4 facings x firing.
    ("c2_hero", 12, 12, 18),
    ("c2_hob", 12, 12, 8),
    // 4 facings x 2 walk, flare, 4 charging, dazed.
    ("c2_warden", 12, 12, 14),
    ("c2_latch", 12, 12, 8),
    // 4 facings x 2 walk, 3 climbing out.
    ("c2_skulk", 12, 12, 11),
    // 4 hunters x (2 walk grounded, 1 flicker).
    ("c2_grounded", 12, 12, 12),
    ("c2_earth_spark", 6, 6, 3),
    ("c2_node", 12, 12, 5),
    ("c2_breaker", 10, 10, 2),
    // 16 masks x (Stage 1, Stage 2, surge-lit).
    ("c2_bulkhead", 12, 12, 48),
    ("c2_floor", 12, 12, 4),
    // 2 corridors x 2 lamps x (open, closing x2, shut).
    ("c2_shutter", 12, 12, 16),
    // 4 arrows x (still, 2 swinging).
    ("c2_flap", 12, 12, 12),
    ("c2_grille", 12, 12, 3),
    ("c2_coil", 12, 12, 4),
    ("c2_crack", 12, 12, 4),
    ("c2_strip_pips", 6, 7, 2),
    ("c2_sinkhead", 96, 64, 4),
    // #257: the fight back and the Pressure.
    // 4 facings x 2 skitter.
    ("c2_mite", 8, 8, 8),
    // (across, along, muzzle, end spark) x 2 jitter.
    ("c2_arc", 12, 12, 8),
    ("c2_kill_spark", 6, 6, 4),
    // Warn x2 (Ember, Clay), falling x2, the hole.
    ("c2_fall", 12, 12, 5),
    // Ready, recharging x3.
    ("c2_strip_arc", 7, 7, 4),
    // Off, lit.
    ("c2_strip_lamp", 5, 7, 2),
    ("c3_wreck_wren", 64, 26, 2),
];

const STEEL: char = '3';
const FOAM: char = '5';
const EMBER: char = '6';
const VOLT: char = '7';
const CLAY: char = '8';

/// The first of `c2_hero`'s firing frames (N, E, S, W).
const HERO_FIRING: usize = 14;

/// The frames of the bulkhead sets: Stage 1, Stage 2 (rusted), surge-lit.
const BULKHEAD_SETS: [std::ops::Range<usize>; 3] = [0..16, 16..32, 32..48];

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

/// Whether a sprite's frame may use one of the ruled roles (Volt, Ember, Clay).
fn allowed(role: char, name: &str, frame: usize) -> bool {
    match role {
        // The Static: Nodes, hunters, the earth spark, the cracks, and a
        // grille rattling as Skulk comes up. Grounded hunters are Steel
        // except in their flicker frame.
        VOLT => match name {
            "c2_node" | "c2_hob" | "c2_warden" | "c2_latch" | "c2_skulk" | "c2_earth_spark"
            | "c2_crack" | "c2_mite" | "c2_kill_spark" => true,
            "c2_grounded" => frame % 3 == 2,
            "c2_grille" => frame > 0,
            _ => false,
        },
        // Power: Breakers, the surge, Slam pips and the shutters' lamps;
        // since #257 the Hero's power (the lance tip, the Arc, the ready
        // Arc pip) and the station's warnings (Pressure lamps, the falling
        // floor's Ember blink).
        EMBER => match name {
            "c2_breaker" | "c2_strip_pips" | "c2_arc" => true,
            "c2_hero" => frame >= HERO_FIRING,
            "c2_strip_arc" | "c2_fall" => frame == 0,
            "c2_strip_lamp" => frame == 1,
            "c2_bulkhead" => BULKHEAD_SETS[2].contains(&frame),
            "c2_shutter" => frame % 8 >= 4,
            _ => false,
        },
        // The Sumps' rust and the flaps' arrows. (c3_wreck_wren is drawn in
        // UNDERFIELD's palette, where role 8 is its Iron.)
        CLAY => match name {
            "c2_flap" | "c3_wreck_wren" | "c2_fall" => true,
            "c2_bulkhead" => BULKHEAD_SETS[1].contains(&frame),
            "c2_floor" => frame >= 2,
            _ => false,
        },
        _ => unreachable!(),
    }
}

#[test]
fn maze_sprites_keep_their_sizes_and_palette_rules() {
    for &(name, width, height, count) in SPRITES {
        let frames = frames(name);
        assert_eq!(frames.len(), count, "{name} frames");
        for (i, frame) in frames.iter().enumerate() {
            assert_eq!(frame.len(), height, "{name} frame {i} height");
            assert!(
                frame.iter().all(|row| row.len() == width),
                "{name} frame {i} width"
            );
            if name.starts_with("c2_") {
                for role in [VOLT, EMBER, CLAY] {
                    assert!(
                        !has(frame, role) || allowed(role, name, i),
                        "{name} frame {i} uses role {role} where the palette rules forbid it"
                    );
                }
            }
        }
    }
    // The rules that need a colour, not just allow one.
    for (i, frame) in frames("c2_bulkhead").iter().enumerate() {
        let lit = if BULKHEAD_SETS[2].contains(&i) {
            EMBER
        } else {
            STEEL
        };
        assert!(
            has(frame, lit) || i % 16 == 15,
            "c2_bulkhead frame {i} lit edges"
        );
    }
    for name in ["c2_node", "c2_crack"] {
        assert!(
            frames(name).iter().take(2).all(|f| has(f, VOLT)),
            "{name} is Volt"
        );
    }
    assert!(
        frames("c2_flap").iter().all(|f| has(f, CLAY)),
        "flap arrows are Clay"
    );
    // #257's sprites.
    for (i, frame) in frames("c2_hero").iter().enumerate().skip(HERO_FIRING) {
        assert!(
            has(frame, EMBER),
            "c2_hero firing frame {i}: Ember lance tip"
        );
    }
    for (i, frame) in frames("c2_mite").iter().enumerate() {
        assert!(count(frame, VOLT) > 10, "c2_mite frame {i} is Volt");
        assert_eq!(count(frame, FOAM), 2, "c2_mite frame {i}: two Foam eyes");
    }
    for (i, frame) in frames("c2_arc").iter().enumerate() {
        assert!(
            has(frame, FOAM) && has(frame, EMBER),
            "c2_arc frame {i}: Foam core, Ember edges"
        );
    }
    assert!(
        frames("c2_kill_spark").iter().all(|f| has(f, VOLT)),
        "kill sparks are Volt"
    );
    let pip = frames("c2_strip_arc");
    assert!(has(&pip[0], EMBER), "the ready Arc pip is Ember");
    for (i, frame) in pip.iter().enumerate().skip(1) {
        assert!(has(frame, STEEL), "c2_strip_arc frame {i}: Steel filling");
    }
    assert!(
        has(&frames("c2_strip_lamp")[1], EMBER),
        "a lit lamp is Ember"
    );
    let fall = frames("c2_fall");
    assert!(
        has(&fall[0], EMBER) && has(&fall[1], CLAY),
        "the floor blinks Ember and Clay"
    );
}

/// The Arc is drawn a tile at a time, so a bolt tile's core leaves every
/// side on one of the centre rows (or columns), and the next tile picks it
/// up whatever their jitter frames.
#[test]
fn arc_bolts_join_tile_to_tile() {
    let arc = frames("c2_arc");
    let centre = |line: Vec<char>| line[5] == FOAM || line[6] == FOAM;
    for (i, frame) in arc[0..2].iter().enumerate() {
        assert!(
            centre(frame.iter().map(|r| r[0]).collect()),
            "across {i} west"
        );
        assert!(
            centre(frame.iter().map(|r| r[11]).collect()),
            "across {i} east"
        );
    }
    for (i, frame) in arc[2..4].iter().enumerate() {
        assert!(centre(frame[0].clone()), "along {i} north");
        assert!(centre(frame[11].clone()), "along {i} south");
    }
    for (i, frame) in arc[4..6].iter().enumerate() {
        assert!(
            centre(frame.iter().map(|r| r[11]).collect()),
            "muzzle {i} east"
        );
    }
}

/// Everything that moves on its own has a Foam outline; a grounded hunter's
/// outline turns Steel and only its eyes stay Foam.
#[test]
fn movers_are_outlined_and_grounded_hunters_are_not() {
    for name in ["c2_hob", "c2_warden", "c2_latch", "c2_skulk"] {
        for (i, frame) in frames(name).iter().enumerate() {
            assert!(count(frame, FOAM) > 10, "{name} frame {i} Foam outline");
        }
    }
    for (i, frame) in frames("c2_grounded").iter().enumerate() {
        assert!(count(frame, FOAM) <= 4, "c2_grounded frame {i}: eyes only");
        assert!(
            count(frame, STEEL) > 10,
            "c2_grounded frame {i}: Steel outline"
        );
    }
    for (i, frame) in frames("c2_hero").iter().enumerate() {
        assert!(count(frame, FOAM) > 10, "c2_hero frame {i} Foam suit");
    }
}

#[test]
fn backgrounds_are_marked() {
    for name in ["c2_floor", "c2_sinkhead", "c3_wreck_wren"] {
        assert!(is_background(name), "{name} is marked background");
    }
}

/// A bulkhead's lit edge runs along every side that faces floor and none
/// that faces another bulkhead (mask N=1, E=2, S=4, W=8), so neighbouring
/// walls join without a seam. Walls and floors fill their tile.
#[test]
fn bulkheads_light_the_sides_that_face_floor() {
    let bulkheads = frames("c2_bulkhead");
    for set in BULKHEAD_SETS {
        let lit = if set.start == 32 { EMBER } else { STEEL };
        for (mask, frame) in bulkheads[set].iter().enumerate() {
            assert!(
                frame.iter().flatten().all(|&c| c != '.'),
                "mask {mask} solid"
            );
            for (bit, side) in [
                (1, frame[0][2..10].to_vec()),
                (2, frame[2..10].iter().map(|r| r[11]).collect()),
                (4, frame[11][2..10].to_vec()),
                (8, frame[2..10].iter().map(|r| r[0]).collect()),
            ] {
                let all_lit = side.iter().all(|&c| c == lit);
                assert_eq!(all_lit, mask & bit == 0, "mask {mask} side {bit}");
            }
        }
    }
    for (i, frame) in frames("c2_floor").iter().enumerate() {
        assert!(
            frame.iter().flatten().all(|&c| c != '.'),
            "c2_floor {i} solid"
        );
    }
}

/// A Node is 4x4 in the middle of its tile, and a crack reaches the middle
/// of every side by its last frame, so cracked tiles join.
#[test]
fn nodes_sit_in_the_middle_and_cracks_join() {
    for (i, frame) in frames("c2_node").iter().enumerate() {
        for (y, row) in frame.iter().enumerate() {
            for (x, &c) in row.iter().enumerate() {
                let middle = (4..8).contains(&x) && (4..8).contains(&y);
                assert!(middle || c == '.', "c2_node frame {i} pixel ({x}, {y})");
            }
        }
    }
    let crack = &frames("c2_crack")[3];
    let near_middle = |line: Vec<char>| line[4..8].contains(&VOLT);
    assert!(near_middle(crack[0].clone()), "top");
    assert!(near_middle(crack[11].clone()), "bottom");
    assert!(near_middle(crack.iter().map(|r| r[0]).collect()), "left");
    assert!(near_middle(crack.iter().map(|r| r[11]).collect()), "right");
}

/// Sinkhead's roof covers the maze when shut and shows it when open.
#[test]
fn sinkhead_opens_onto_the_maze() {
    let roof = frames("c2_sinkhead");
    let middle = |f: &Frame| {
        f[20..44]
            .iter()
            .flat_map(|r| &r[20..76])
            .copied()
            .collect::<Vec<_>>()
    };
    assert!(middle(&roof[0]).iter().all(|&c| c != '.'), "shut");
    assert!(middle(&roof[3]).iter().all(|&c| c == '.'), "open");
}
