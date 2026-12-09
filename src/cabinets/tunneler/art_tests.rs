//! UNDERFIELD's sprite files (S4 of #136): the sizes and frame counts the
//! drawing code relies on, and the palette rules in
//! `docs/cabinets/3-tunneler.md`.

use super::view::GROUND_VARIANTS;
use crate::sprites::{is_background, sprite_text};

/// Every sprite this Cabinet draws: name, width, height, frames.
const SPRITES: &[(&str, usize, usize, usize)] = &[
    ("c3_digger", 12, 16, 10),
    ("c3_crumb", 3, 3, 3),
    ("c3_soil", 16, 16, 16 * GROUND_VARIANTS),
    ("c3_clay", 16, 16, 16 * GROUND_VARIANTS),
    ("c3_rubble", 16, 16, 16 * GROUND_VARIANTS),
    ("c3_seam", 16, 16, 16),
    ("c3_bedrock", 16, 16, 2),
    ("c3_cavein", 16, 16, 3),
    ("c3_shaft", 16, 16, 11),
    ("c3_backwall", 16, 16, GROUND_VARIANTS),
    ("c3_wreck", 64, 26, 2),
    ("c3_wreck_kestrel", 64, 26, 2),
    ("c3_flame", 8, 10, 3),
    ("c3_timber", 16, 16, 4),
    ("c3_crack", 16, 16, 2),
    ("c3_dustfall", 16, 16, 3),
    ("c3_dustcloud", 16, 16, 3),
    ("c3_core", 16, 16, 4),
    ("c3_gate", 16, 16, 5),
    ("c3_pip", 3, 3, 2),
    ("c3_prop_tick", 3, 4, 1),
    ("c3_creep", 14, 14, 7),
    ("c3_seeper", 14, 14, 8),
    ("c3_auger", 14, 14, 7),
    ("c3_sleeper", 14, 14, 10),
    ("c3_stun", 14, 6, 2),
    ("c3_puff", 14, 14, 3),
    ("c3_ripple", 16, 16, 3),
    ("c3_bulge", 16, 16, 2),
    ("c3_puddle", 12, 12, 2),
    ("c3_jolt", 24, 8, 2),
];

/// Terrain, struts and their effects: drawn behind everything that moves.
const TERRAIN: &[&str] = &[
    "c3_soil",
    "c3_clay",
    "c3_rubble",
    "c3_bedrock",
    "c3_cavein",
    "c3_shaft",
    "c3_backwall",
    "c3_wreck",
    "c3_wreck_kestrel",
    "c3_timber",
    "c3_crack",
    "c3_dustfall",
    "c3_dustcloud",
    "c3_prop_tick",
    "c3_crumb",
];

const FOAM: char = '5';
const EMBER: char = '6';
const ICE: char = '7';

/// A sprite file's frames as rows of characters.
fn frames(name: &str) -> Vec<Vec<Vec<char>>> {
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

fn uses(name: &str, role: char) -> bool {
    frames(name).iter().flatten().flatten().any(|&c| c == role)
}

#[test]
fn every_sprite_keeps_its_size_and_frame_count() {
    for &(name, width, height, count) in SPRITES {
        let frames = frames(name);
        assert_eq!(frames.len(), count, "{name} frames");
        for frame in &frames {
            assert_eq!(frame.len(), height, "{name} height");
            assert!(frame.iter().all(|row| row.len() == width), "{name} width");
        }
    }
}

#[test]
fn terrain_is_background_art_with_no_outline() {
    for name in TERRAIN {
        assert!(is_background(name), "{name} is marked background");
        assert!(!uses(name, FOAM), "{name} has no Foam");
    }
}

/// A Field tile is one 16 px cell, and a buried tile covers all of it, so
/// no backdrop shows through solid ground.
#[test]
fn buried_ground_fills_its_tile() {
    for name in ["c3_soil", "c3_clay", "c3_rubble"] {
        for variant in 0..GROUND_VARIANTS {
            let frame = &frames(name)[16 * variant];
            assert!(
                frame.iter().flatten().all(|&c| c != '.'),
                "{name} texture {variant} buried is solid"
            );
        }
    }
    for frame in frames("c3_bedrock") {
        assert!(frame.iter().flatten().all(|&c| c != '.'), "c3_bedrock");
    }
}

/// A seam frame's vein reaches every side its mask names (N=1, E=2, S=4,
/// W=8), so neighbouring seam tiles join into one line.
#[test]
fn seam_veins_reach_the_sides_their_mask_names() {
    let frames = frames("c3_seam");
    for (mask, frame) in frames.iter().enumerate() {
        // Whether the vein has an Ice fleck in the two rows or columns at a side.
        let reaches = |bit: usize| {
            (0..16).any(|i| {
                [0, 1, 14, 15].iter().any(|&j| {
                    let (y, x) = if bit == 1 || bit == 4 { (j, i) } else { (i, j) };
                    let at_side = match bit {
                        1 => y <= 1,
                        2 => x >= 14,
                        4 => y >= 14,
                        _ => x <= 1,
                    };
                    at_side && frame[y][x] == ICE
                })
            })
        };
        for bit in [1, 2, 4, 8] {
            assert_eq!(
                reaches(bit),
                mask & bit != 0,
                "c3_seam frame {mask}, side {bit}"
            );
        }
    }
}

/// The palette's roles: Ice means danger, Ember is the Hero's, and Foam
/// outlines mark everything that moves on its own.
#[test]
fn the_palette_rules_hold() {
    let ice = [
        "c3_seam",
        "c3_ripple",
        "c3_bulge",
        "c3_puddle",
        "c3_pip",
        "c3_creep",
        "c3_seeper",
        "c3_auger",
        "c3_sleeper",
    ];
    let ember = ["c3_digger", "c3_jolt", "c3_stun", "c3_flame"];
    for &(name, ..) in SPRITES {
        assert_eq!(uses(name, ICE), ice.contains(&name), "{name}: Ice");
        assert_eq!(uses(name, EMBER), ember.contains(&name), "{name}: Ember");
    }
    for name in ["c3_digger", "c3_creep", "c3_seeper", "c3_auger"] {
        for (i, frame) in frames(name).iter().enumerate() {
            assert!(
                frame.iter().flatten().any(|&c| c == FOAM),
                "{name} frame {i}"
            );
        }
    }
    // A Sleeper has no outline until it wakes and moves.
    let sleeper = frames("c3_sleeper");
    for (i, frame) in sleeper.iter().enumerate() {
        let foam = frame.iter().flatten().filter(|&&c| c == FOAM).count();
        if i < 3 {
            assert!(foam <= 1, "asleep frame {i} has no Foam outline");
        } else {
            assert!(foam > 10, "awake frame {i} has a Foam outline");
        }
    }
}

/// The Gate's pips sit in its plate in a 3x3 grid at 2, 6 and 10, so even
/// a Field's 9th core would fit.
#[test]
fn the_gate_plate_holds_nine_pips() {
    let gate = &frames("c3_gate")[0];
    let plate = gate[2][2];
    for (y, row) in gate.iter().enumerate() {
        for (x, &cell) in row.iter().enumerate() {
            let in_slot = |i: usize| [2, 6, 10].iter().any(|&s| (s..s + 3).contains(&i));
            if in_slot(y) && in_slot(x) {
                assert_eq!(cell, plate, "pip slot pixel ({x}, {y})");
            }
        }
    }
}
