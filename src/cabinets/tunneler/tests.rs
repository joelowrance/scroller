use bevy::math::{IVec2, Vec2};

use super::autopilot::{play_field, route, strut_to_spring};
use super::field::*;
use super::tuning::TunnelerTuning;

/// A Field of soil with the given marks, exiting down. `marks` are
/// `(x, y, char)` in the Stage file's alphabet.
fn spec(marks: &[(i32, i32, char)]) -> FieldSpec {
    let mut rows = vec![vec!['.'; COLS as usize]; ROWS as usize];
    for &(x, y, c) in marks {
        rows[y as usize][x as usize] = c;
    }
    FieldSpec {
        name: "test".into(),
        exit: Exit::Down,
        par: 40.0,
        seed: 0,
        rows: rows.into_iter().map(|r| r.into_iter().collect()).collect(),
    }
}

fn field(marks: &[(i32, i32, char)]) -> Field {
    Field::parse(&spec(marks)).unwrap()
}

fn at(x: i32, y: i32) -> IVec2 {
    IVec2::new(x, y)
}

/// A horizontal run of tunnel on row `y` from `x0` to `x1` inclusive.
fn tunnel(y: i32, x0: i32, x1: i32) -> Vec<(i32, i32, char)> {
    (x0..=x1).map(|x| (x, y, ' ')).collect()
}

const ENTRY: (i32, i32, char) = (0, 0, 'E');
const GATE: (i32, i32, char) = (10, 13, 'G');

#[test]
fn parses_the_marks() {
    let f = field(&[
        ENTRY,
        GATE,
        (3, 3, '*'),
        (4, 3, '*'),
        (5, 5, 'c'),
        (6, 5, 's'),
        (7, 5, '='),
        (8, 5, 'H'),
        (9, 5, 'W'),
    ]);
    assert_eq!(f.entry, at(0, 0));
    assert_eq!(f.gate, at(10, 13));
    assert_eq!((f.cores_total, f.cores_left), (2, 2));
    assert_eq!(f.dens.len(), 2);
    assert_eq!(f.dens[1].kind, EnemyKind::Sleeper);
    assert_eq!(f.tile(at(6, 5)), Tile::Soil, "a Sleeper lies in soil");
    assert_eq!(f.tile(at(7, 5)), Tile::Tunnel, "a strut stands in a tunnel");
    assert_eq!(f.strut_at(at(8, 5)).unwrap().axis, Axis::Vertical);
    assert_eq!(f.tile(at(9, 5)), Tile::PowerUp(PowerUpKind::Ward));
    assert_eq!(f.tile(at(-1, 0)), Tile::Bedrock, "outside is bedrock");
}

#[test]
fn rejects_bad_layouts() {
    let mut s = spec(&[ENTRY, GATE]);
    s.rows[2].push('.');
    assert!(Field::parse(&s).unwrap_err().contains("row 2"));
    assert!(
        Field::parse(&spec(&[GATE]))
            .unwrap_err()
            .contains("no entry")
    );
    assert!(
        Field::parse(&spec(&[ENTRY]))
            .unwrap_err()
            .contains("no Gate")
    );
    assert!(Field::parse(&spec(&[ENTRY, GATE, (1, 1, 'E')])).is_err());
    assert!(Field::parse(&spec(&[ENTRY, GATE, (1, 1, '?')])).is_err());
}

#[test]
fn the_last_core_opens_the_gate() {
    let mut f = field(&[ENTRY, GATE, (3, 3, '*'), (4, 3, '*'), (5, 3, 'D')]);
    assert_eq!(f.hero_ground(f.gate), None, "a closed Gate is solid");
    let first = f.dig(at(3, 3));
    assert!(first.core && !first.gate_opened);
    assert_eq!(f.dig(at(5, 3)).power_up, Some(PowerUpKind::Drill));
    assert!(f.dig(at(4, 3)).gate_opened);
    assert!(f.gate_open());
    assert_eq!(f.hero_ground(f.gate), Some(Ground::Open));
    assert_eq!(f.tile(at(3, 3)), Tile::Tunnel);
    assert_eq!(f.dig(at(3, 3)), Dug::default(), "nothing left to dig");
}

#[test]
fn the_hero_digs_everything_but_bedrock() {
    let f = field(&[ENTRY, GATE, (1, 1, ':'), (2, 1, '%'), (3, 1, '#')]);
    assert_eq!(f.hero_ground(at(1, 1)), Some(Ground::Clay));
    assert_eq!(
        f.hero_ground(at(2, 1)),
        Some(Ground::Soil),
        "a seam is soil to the Hero"
    );
    assert_eq!(f.hero_ground(at(3, 1)), None);
    let t = TunnelerTuning::default();
    assert_eq!(t.hero.speed_into(Ground::Open, 0, 0.25), 64.0);
    assert_eq!(t.hero.speed_into(Ground::Clay, 0, 0.25), 16.0);
    assert_eq!(t.hero.speed_into(Ground::Rubble, 0, 0.25), 48.0);
    assert_eq!(
        t.hero.speed_into(Ground::Soil, 2, 0.25),
        48.0,
        "Drill ×1.25 per level"
    );
}

#[test]
fn a_span_reaches_two_open_tiles_each_way() {
    let mut marks = vec![ENTRY, GATE];
    marks.extend(tunnel(5, 2, 9));
    marks.push((5, 5, '='));
    let f = field(&marks);
    let span = f.span(f.strut_at(at(5, 5)).unwrap(), 2);
    let mut xs: Vec<i32> = span.iter().map(|c| c.x).collect();
    xs.sort();
    assert_eq!(xs, [3, 4, 5, 6, 7]);

    // Near the end of the tunnel it stops at the soil.
    let mut marks = vec![ENTRY, GATE];
    marks.extend(tunnel(5, 2, 9));
    marks.push((8, 5, '='));
    let f = field(&marks);
    assert_eq!(f.span(f.strut_at(at(8, 5)).unwrap(), 2).len(), 4);
}

#[test]
fn props_go_only_in_open_tiles_away_from_the_entry() {
    let mut marks = vec![(0, 5, 'E'), GATE];
    marks.extend(tunnel(5, 1, 9));
    let mut f = field(&marks);
    assert_eq!(
        f.place_prop(at(5, 4), Axis::Horizontal),
        Err(PropError::NotOpen)
    );
    assert_eq!(
        f.place_prop(at(2, 5), Axis::Horizontal),
        Err(PropError::NearEntry)
    );
    assert_eq!(f.place_prop(at(5, 5), Axis::Horizontal), Ok(()));
    assert_eq!(
        f.place_prop(at(5, 5), Axis::Vertical),
        Err(PropError::HasStrut)
    );
}

#[test]
fn a_knocked_out_strut_rumbles_then_falls_in() {
    let mut marks = vec![ENTRY, GATE];
    marks.extend(tunnel(5, 2, 9));
    marks.push((5, 5, '='));
    let mut f = field(&marks);
    f.add_puddle(at(4, 5), 6.0);
    f.add_puddle(at(9, 5), 6.0);
    assert!(f.knock_out(at(5, 5), 0.8));
    assert!(!f.knock_out(at(5, 5), 0.8), "already rumbling");
    assert!(!f.knock_out(at(9, 5), 0.8), "no strut there");
    assert_eq!(f.rumbling_cells(2).len(), 5);

    assert!(f.tick(0.5, 2).is_empty());
    let caves = f.tick(0.5, 2);
    assert_eq!(caves.len(), 1);
    assert_eq!(caves[0].cells.len(), 5);
    for x in 3..=7 {
        assert_eq!(f.tile(at(x, 5)), Tile::Rubble);
    }
    assert_eq!(f.tile(at(2, 5)), Tile::Tunnel);
    assert!(f.struts.is_empty());
    assert!(f.puddle_at(at(4, 5)).is_none(), "the puddle is buried");
    assert!(f.puddle_at(at(9, 5)).is_some());
    assert_eq!(
        f.hero_ground(at(5, 5)),
        Some(Ground::Rubble),
        "rubble never seals"
    );
}

#[test]
fn a_strut_in_another_span_goes_down_with_it() {
    let mut marks = vec![ENTRY, GATE];
    marks.extend(tunnel(5, 2, 9));
    marks.push((4, 5, '='));
    marks.push((6, 5, '='));
    let mut f = field(&marks);
    f.knock_out(at(4, 5), 0.8);
    f.knock_out(at(6, 5), 0.8);
    let caves = f.tick(1.0, 2);
    assert_eq!(caves.len(), 1, "the second strut was buried by the first");
    assert!(f.struts.is_empty());
}

#[test]
fn puddles_dry_up() {
    let mut f = field(&[ENTRY, GATE]);
    f.add_puddle(at(1, 1), 1.0);
    f.add_puddle(at(1, 1), 0.5);
    f.tick(0.9, 2);
    assert!(
        f.puddle_at(at(1, 1)).is_some(),
        "re-wetting keeps the longer time"
    );
    f.tick(0.2, 2);
    assert!(f.puddle_at(at(1, 1)).is_none());
}

#[test]
fn creeps_cut_through_seams_but_not_soil() {
    // Two tunnels joined only by a seam.
    let mut marks = vec![ENTRY, GATE];
    marks.extend(tunnel(3, 1, 5));
    marks.extend(tunnel(7, 1, 5));
    let mut no_seam = marks.clone();
    let f = field(&no_seam);
    assert_eq!(f.creep_step(at(1, 3), at(1, 7)), None);

    marks.extend((4..=6).map(|y| (5, y, '%')));
    let f = field(&marks);
    assert_eq!(f.creep_step(at(5, 3), at(5, 7)), Some(at(5, 4)));

    no_seam.push((5, 4, '#'));
    assert_eq!(field(&no_seam).creep_step(at(5, 3), at(5, 7)), None);
}

#[test]
fn the_route_prefers_a_tunnel_when_it_is_cheaper() {
    // A core two soil tiles below the entry (cost 4) or round a tunnel of
    // three open tiles then one soil (cost 5): it digs straight down.
    let f = field(&[ENTRY, GATE, (0, 2, '*')]);
    let path = route(&f, f.entry).unwrap();
    assert_eq!(path, [at(0, 1), at(0, 2)]);

    // With clay in the way (cost 4 + 2 = 6), the tunnel round wins.
    let f = field(&[
        ENTRY,
        GATE,
        (0, 1, ':'),
        (0, 2, '*'),
        (1, 0, ' '),
        (1, 1, ' '),
        (1, 2, ' '),
    ]);
    let path = route(&f, f.entry).unwrap();
    assert_eq!(path.last(), Some(&at(0, 2)));
    assert_eq!(path[0], at(1, 0));
}

#[test]
fn the_autopilot_clears_a_field_and_times_it() {
    let t = TunnelerTuning::default();
    let f = field(&[ENTRY, (0, 13, 'G'), (0, 4, '*'), (0, 8, '*')]);
    // Thirteen soil tiles straight down at 32 px/s, then into the Gate.
    let seconds = play_field(&f, &t, 600.0).unwrap().seconds;
    let expected = 12.0 * 16.0 / 32.0 + 16.0 / 64.0;
    assert!((seconds - expected).abs() < 1e-4, "{seconds} vs {expected}");
}

#[test]
fn the_autopilot_reports_a_core_it_cannot_reach() {
    let t = TunnelerTuning::default();
    let f = field(&[
        ENTRY,
        GATE,
        (10, 5, '*'),
        (9, 5, '#'),
        (11, 5, '#'),
        (10, 4, '#'),
        (10, 6, '#'),
    ]);
    assert_eq!(play_field(&f, &t, 600.0), None);
}

#[test]
fn the_autopilot_springs_a_strut_it_can_step_back_out_of() {
    let t = TunnelerTuning::default();
    let mut marks = vec![ENTRY, GATE];
    marks.extend(tunnel(5, 1, 12));
    marks.push((8, 5, '='));
    let f = field(&marks);
    // The span is x 6..=10. From x = 6 the strut is 2 tiles ahead, in reach;
    // one step back (0.25 s) clears the span well inside the 0.8 s rumble.
    let enemy = [at(10, 5)];
    assert_eq!(
        strut_to_spring(&f, at(6, 5), IVec2::X, &enemy, &t),
        Some(at(8, 5))
    );
    assert_eq!(
        strut_to_spring(&f, at(7, 5), IVec2::X, &enemy, &t),
        Some(at(8, 5))
    );
    assert_eq!(
        strut_to_spring(&f, at(5, 5), IVec2::X, &enemy, &t),
        None,
        "out of reach"
    );
    assert_eq!(
        strut_to_spring(&f, at(6, 5), IVec2::X, &[], &t),
        None,
        "nobody to bury"
    );
    assert_eq!(
        strut_to_spring(&f, at(6, 5), IVec2::X, &[at(12, 5)], &t),
        None,
        "the enemy is past the span"
    );

    // With soil right behind the Hero there is no way out: hold off.
    let mut marks = vec![ENTRY, GATE];
    marks.extend(tunnel(5, 6, 12));
    marks.push((8, 5, '='));
    let f = field(&marks);
    assert_eq!(strut_to_spring(&f, at(6, 5), IVec2::X, &enemy, &t), None);
}

#[test]
fn cells_map_to_the_screen() {
    assert_eq!(cell_center(at(0, 0)), Vec2::new(-152.0, 96.0));
    assert_eq!(cell_center(at(19, 13)), Vec2::new(152.0, -112.0));
    for c in Field::cells() {
        assert_eq!(cell_at(cell_center(c)), c);
    }
    assert_eq!(manhattan(at(1, 2), at(4, 0)), 5);
}
