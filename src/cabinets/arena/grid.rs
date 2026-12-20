//! An arena as plain data (`docs/cabinets/3-arena.md`, "The arena"): the
//! 26 × 18 tiles parsed from the Stage file, the cage pad, the Breaches and
//! the surges, plus what moving through it needs: sliding along walls, a
//! clear line, and shortest paths over the floor tiles.
//!
//! World coordinates are pixels with y up and the arena centred, so the
//! arena spans x ∈ [−156, 156] and y ∈ [−108, 108]. Cells are (column,
//! row) with row 0 at the top.

use std::cmp::Reverse;
use std::collections::BinaryHeap;

use bevy::math::{IVec2, Vec2};
use serde::Deserialize;

pub const COLS: i32 = 26;
pub const ROWS: i32 = 18;
/// Tile size in pixels (`arena.tile` must match; a test holds it).
pub const TILE: f32 = 12.0;
/// The arena's left and top edges.
pub const LEFT: f32 = -(COLS as f32) * TILE / 2.0;
pub const TOP: f32 = ROWS as f32 * TILE / 2.0;

pub const UP: IVec2 = IVec2::new(0, -1);
pub const DOWN: IVec2 = IVec2::new(0, 1);
pub const LEFT_WAY: IVec2 = IVec2::new(-1, 0);
pub const RIGHT_WAY: IVec2 = IVec2::new(1, 0);

/// The eight steps of a shortest path, in tie-break order: up, left, down,
/// right (the doc's), then the diagonals.
const STEPS: [IVec2; 8] = [
    UP,
    LEFT_WAY,
    DOWN,
    RIGHT_WAY,
    IVec2::new(-1, -1),
    IVec2::new(-1, 1),
    IVec2::new(1, 1),
    IVec2::new(1, -1),
];
/// Path costs: a straight step and a diagonal one (about 1 : √2).
const STRAIGHT: u32 = 5;
const DIAGONAL: u32 = 7;

fn step_cost(step: IVec2) -> u32 {
    if step.x != 0 && step.y != 0 {
        DIAGONAL
    } else {
        STRAIGHT
    }
}

/// The centre of a cell in world pixels.
pub fn cell_center(cell: IVec2) -> Vec2 {
    Vec2::new(
        LEFT + TILE * (cell.x as f32 + 0.5),
        TOP - TILE * (cell.y as f32 + 0.5),
    )
}

/// The cell a world point is in (it may be off the grid).
pub fn cell_of(p: Vec2) -> IVec2 {
    IVec2::new(
        ((p.x - LEFT) / TILE).floor() as i32,
        ((TOP - p.y) / TILE).floor() as i32,
    )
}

/// Every cell, in reading order.
pub fn cells() -> impl Iterator<Item = IVec2> {
    (0..ROWS).flat_map(|y| (0..COLS).map(move |x| IVec2::new(x, y)))
}

fn on_grid(cell: IVec2) -> bool {
    (0..COLS).contains(&cell.x) && (0..ROWS).contains(&cell.y)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tile {
    Floor,
    /// The pit's wall.
    Rock,
    /// A pillar, spoil heap or crate.
    Cover,
    /// The Wren's wreck (arena 1-1): cover.
    Wreck,
    /// The cage pad: floor.
    Pad,
    /// A Breach in a wall: blocks like rock.
    WallBreach,
    /// A Breach in the floor (Stage 2): walkable.
    FloorBreach,
}

impl Tile {
    /// Stops the Hero, the enemies and every shot.
    pub fn blocks(self) -> bool {
        matches!(
            self,
            Tile::Rock | Tile::Cover | Tile::Wreck | Tile::WallBreach
        )
    }
}

/// An enemy kind, as the Stage file names it. Tethers stand on `t` tiles
/// rather than coming in a surge.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Kind {
    Lurcher,
    Skitter,
    Spitter,
    Plodder,
    Tether,
    Reeler,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
pub struct EnemyCount {
    pub kind: Kind,
    pub count: u32,
}

/// One surge as the Stage file lists it.
#[derive(Clone, Debug, PartialEq, Deserialize)]
pub struct SurgeSpec {
    pub enemies: Vec<EnemyCount>,
    /// Indexes into the arena's Breaches, in reading order.
    pub breaches: Vec<usize>,
}

impl SurgeSpec {
    pub fn count(&self) -> u32 {
        self.enemies.iter().map(|e| e.count).sum()
    }

    /// The surge's enemies one by one, each with the Breach it comes out
    /// of: split round-robin between its Breaches in the order listed.
    pub fn releases(&self) -> Vec<(Kind, usize)> {
        let kinds = self
            .enemies
            .iter()
            .flat_map(|e| std::iter::repeat_n(e.kind, e.count as usize));
        kinds
            .enumerate()
            .map(|(i, kind)| (kind, self.breaches[i % self.breaches.len()]))
            .collect()
    }
}

/// The enemy in a surge that carries a capsule (slice D).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
pub struct Carrier {
    pub surge: usize,
    pub index: usize,
}

/// One arena as the Stage file writes it.
#[derive(Clone, Debug, Deserialize)]
pub struct ArenaSpec {
    pub name: String,
    /// Seconds a good player takes to clear the wave.
    pub par: f32,
    pub grid: Vec<String>,
    /// Pairs of `t` tiles, by reading order (slice C2).
    #[serde(default)]
    pub tethers: Vec<(usize, usize)>,
    pub surges: Vec<SurgeSpec>,
    #[serde(default)]
    pub carrier: Option<Carrier>,
}

/// A Stage file: its arenas, in order.
#[derive(Clone, Debug, Deserialize)]
pub struct StageSpec {
    pub arenas: Vec<ArenaSpec>,
}

impl StageSpec {
    pub fn parse(text: &str) -> Result<Self, String> {
        ron::from_str(text).map_err(|e| e.to_string())
    }

    pub fn layouts(&self) -> Result<Vec<Layout>, String> {
        self.arenas
            .iter()
            .map(|a| Layout::from_spec(a).map_err(|e| format!("{}: {e}", a.name)))
            .collect()
    }
}

/// A Breach: one or more adjacent `B` tiles.
#[derive(Clone, Debug, PartialEq)]
pub struct Breach {
    pub tiles: Vec<IVec2>,
    /// Where its enemies stand once they've climbed out.
    pub mouth: Vec2,
    /// Where they climb out from (the crack itself).
    pub crack: Vec2,
    /// In the floor rather than a wall.
    pub floor: bool,
}

/// One arena, ready to play.
#[derive(Clone, Debug)]
pub struct Layout {
    pub name: String,
    pub par: f32,
    tiles: Vec<Tile>,
    /// The cage pad's tiles.
    pub pad: Vec<IVec2>,
    pub breaches: Vec<Breach>,
    /// Where the Strays start (slice C1).
    #[allow(dead_code)]
    pub strays: Vec<IVec2>,
    /// Where the Tether pylons stand.
    pub tethers: Vec<IVec2>,
    /// The pylons wired together, by their index in `tethers`.
    pub tether_pairs: Vec<(usize, usize)>,
    pub surges: Vec<SurgeSpec>,
    #[allow(dead_code)]
    pub carrier: Option<Carrier>,
}

impl Layout {
    pub fn from_spec(spec: &ArenaSpec) -> Result<Self, String> {
        if spec.grid.len() != ROWS as usize {
            return Err(format!("{} rows, not {ROWS}", spec.grid.len()));
        }
        let mut tiles = Vec::with_capacity((COLS * ROWS) as usize);
        let mut pad = Vec::new();
        let mut cracks = Vec::new();
        let mut strays = Vec::new();
        let mut tethers = Vec::new();
        for (y, row) in spec.grid.iter().enumerate() {
            let chars: Vec<char> = row.chars().collect();
            if chars.len() != COLS as usize {
                return Err(format!("row {y} is {} wide, not {COLS}", chars.len()));
            }
            for (x, c) in chars.into_iter().enumerate() {
                let cell = IVec2::new(x as i32, y as i32);
                tiles.push(match c {
                    ' ' => Tile::Floor,
                    '#' => Tile::Rock,
                    'o' => Tile::Cover,
                    'w' => Tile::Wreck,
                    'C' => {
                        pad.push(cell);
                        Tile::Pad
                    }
                    'B' => {
                        cracks.push(cell);
                        Tile::WallBreach
                    }
                    's' => {
                        strays.push(cell);
                        Tile::Floor
                    }
                    't' => {
                        tethers.push(cell);
                        Tile::Floor
                    }
                    other => return Err(format!("unknown tile {other:?} at {x},{y}")),
                });
            }
        }
        let mut layout = Self {
            name: spec.name.clone(),
            par: spec.par,
            tiles,
            pad,
            breaches: Vec::new(),
            strays,
            tethers,
            tether_pairs: spec.tethers.clone(),
            surges: spec.surges.clone(),
            carrier: spec.carrier,
        };
        if layout.pad.is_empty() {
            return Err("no cage pad (C)".into());
        }
        // A `B` with rock beside it is in a wall; one with none is in the
        // floor.
        for &cell in &cracks {
            let in_wall = [UP, DOWN, LEFT_WAY, RIGHT_WAY]
                .iter()
                .any(|&w| layout.tile(cell + w) == Tile::Rock);
            if !in_wall {
                layout.set(cell, Tile::FloorBreach);
            }
        }
        layout.breaches = group_breaches(&layout, &cracks)?;
        if layout.breaches.is_empty() {
            return Err("no Breach (B)".into());
        }
        if layout.surges.is_empty() {
            return Err("no surges".into());
        }
        for (i, s) in layout.surges.iter().enumerate() {
            if s.count() == 0 || s.breaches.is_empty() {
                return Err(format!("surge {i} has no enemies or no Breaches"));
            }
            if let Some(b) = s.breaches.iter().find(|&&b| b >= layout.breaches.len()) {
                return Err(format!("surge {i} names Breach {b}, which isn't there"));
            }
            if s.enemies.iter().any(|e| e.kind == Kind::Tether) {
                return Err(format!("surge {i} lists Tethers, which stand on `t` tiles"));
            }
        }
        for &(a, b) in &layout.tether_pairs {
            if a == b || a.max(b) >= layout.tethers.len() {
                return Err(format!("Tether pair ({a}, {b}) doesn't name two `t` tiles"));
            }
        }
        if let Some(c) = layout.carrier {
            let count = layout.surges.get(c.surge).map_or(0, SurgeSpec::count);
            if c.index as u32 >= count {
                return Err(format!(
                    "the carrier is enemy {} of surge {}, which has {count}",
                    c.index, c.surge
                ));
            }
        }
        Ok(layout)
    }

    pub fn tile(&self, cell: IVec2) -> Tile {
        if on_grid(cell) {
            self.tiles[(cell.y * COLS + cell.x) as usize]
        } else {
            Tile::Rock
        }
    }

    fn set(&mut self, cell: IVec2, tile: Tile) {
        self.tiles[(cell.y * COLS + cell.x) as usize] = tile;
    }

    pub fn walkable(&self, cell: IVec2) -> bool {
        !self.tile(cell).blocks()
    }

    /// The middle of the cage pad: the Hero's start and Restart Point.
    pub fn pad_center(&self) -> Vec2 {
        let sum: Vec2 = self.pad.iter().map(|&c| cell_center(c)).sum();
        sum / self.pad.len() as f32
    }

    /// The way into the arena from the cage pad: up from a pad on the
    /// bottom edge (every Stage 1 pad), down from the top, across from a
    /// side. The Hero faces this way on the pad.
    pub fn way_in(&self) -> Vec2 {
        if self.pad.iter().all(|c| c.x == 1) {
            Vec2::X
        } else if self.pad.iter().all(|c| c.x == COLS - 2) {
            Vec2::NEG_X
        } else if self.pad.iter().all(|c| c.y == 1) {
            Vec2::NEG_Y
        } else {
            Vec2::Y
        }
    }

    /// Whether a point stands on the cage pad.
    pub fn on_pad(&self, p: Vec2) -> bool {
        self.pad.contains(&cell_of(p))
    }

    /// Enemies in the whole wave: the surges' and the Tethers.
    pub fn enemy_total(&self) -> u32 {
        self.surges.iter().map(SurgeSpec::count).sum::<u32>() + self.tethers.len() as u32
    }

    /// Whether a box (centre and half size) overlaps anything that blocks.
    pub fn box_blocked(&self, at: Vec2, half: Vec2) -> bool {
        // Touching an edge exactly isn't overlapping.
        const EPS: f32 = 1e-3;
        let lo = cell_of(Vec2::new(at.x - half.x + EPS, at.y + half.y - EPS));
        let hi = cell_of(Vec2::new(at.x + half.x - EPS, at.y - half.y + EPS));
        (lo.y..=hi.y).any(|y| (lo.x..=hi.x).any(|x| self.tile(IVec2::new(x, y)).blocks()))
    }

    /// Moves a box by `delta`, one axis at a time, stopping each axis at the
    /// first wall, so a move into a wall at an angle slides along it. A
    /// move must be shorter than a tile.
    pub fn slide(&self, at: Vec2, half: Vec2, delta: Vec2) -> Vec2 {
        const GAP: f32 = 1e-3;
        let mut p = at;
        if delta.x != 0.0 {
            p.x += delta.x;
            if self.box_blocked(p, half) {
                p.x = if delta.x > 0.0 {
                    let col = cell_of(Vec2::new(p.x + half.x, p.y)).x;
                    LEFT + col as f32 * TILE - half.x - GAP
                } else {
                    let col = cell_of(Vec2::new(p.x - half.x, p.y)).x;
                    LEFT + (col + 1) as f32 * TILE + half.x + GAP
                };
                if self.box_blocked(p, half) {
                    p.x = at.x;
                }
            }
        }
        if delta.y != 0.0 {
            p.y += delta.y;
            if self.box_blocked(p, half) {
                p.y = if delta.y > 0.0 {
                    let row = cell_of(Vec2::new(p.x, p.y + half.y)).y;
                    TOP - (row + 1) as f32 * TILE - half.y - GAP
                } else {
                    let row = cell_of(Vec2::new(p.x, p.y - half.y)).y;
                    TOP - row as f32 * TILE + half.y + GAP
                };
                if self.box_blocked(p, half) {
                    p.y = at.y;
                }
            }
        }
        p
    }

    /// Whether a box can travel in a straight line from `a` to `b` without
    /// touching anything that blocks.
    pub fn clear_line(&self, a: Vec2, b: Vec2, half: Vec2) -> bool {
        let length = a.distance(b);
        let steps = (length / 3.0).ceil().max(1.0) as i32;
        (0..=steps).all(|i| !self.box_blocked(a.lerp(b, i as f32 / steps as f32), half))
    }

    /// Path cost from every cell to `goal` over the walkable cells, eight
    /// ways, never cutting a blocking tile's corner (`u32::MAX`: no way).
    pub fn distances_to(&self, goal: IVec2) -> Vec<u32> {
        let mut dist = vec![u32::MAX; (COLS * ROWS) as usize];
        if !on_grid(goal) {
            return dist;
        }
        let index = |c: IVec2| (c.y * COLS + c.x) as usize;
        let mut heap = BinaryHeap::new();
        dist[index(goal)] = 0;
        heap.push(Reverse((0u32, goal.y, goal.x)));
        while let Some(Reverse((d, y, x))) = heap.pop() {
            let cell = IVec2::new(x, y);
            if d > dist[index(cell)] {
                continue;
            }
            for step in STEPS {
                let next = cell + step;
                if !self.can_step(cell, step) {
                    continue;
                }
                let nd = d + step_cost(step);
                if nd < dist[index(next)] {
                    dist[index(next)] = nd;
                    heap.push(Reverse((nd, next.y, next.x)));
                }
            }
        }
        dist
    }

    /// Whether one path step from `from` is open: the cell is walkable and,
    /// for a diagonal, so are both cells it passes between.
    fn can_step(&self, from: IVec2, step: IVec2) -> bool {
        let to = from + step;
        on_grid(to)
            && self.walkable(to)
            && (step.x == 0
                || step.y == 0
                || (self.walkable(from + IVec2::new(step.x, 0))
                    && self.walkable(from + IVec2::new(0, step.y))))
    }

    /// The next cell on a shortest path from `from`, by the distances from
    /// [`Self::distances_to`]; ties go up, left, down, right.
    pub fn next_step(&self, dist: &[u32], from: IVec2) -> Option<IVec2> {
        let at = |c: IVec2| {
            if on_grid(c) {
                dist[(c.y * COLS + c.x) as usize]
            } else {
                u32::MAX
            }
        };
        let here = at(from);
        STEPS
            .iter()
            .filter(|&&s| self.can_step(from, s))
            .filter(|&&s| at(from + s) < here)
            .map(|&s| (at(from + s) + step_cost(s), from + s))
            .min_by_key(|&(d, _)| d)
            .map(|(_, c)| c)
    }
}

/// Groups adjacent `B` tiles into Breaches, numbered by their first tile
/// in reading order, and finds each one's mouth.
fn group_breaches(layout: &Layout, cracks: &[IVec2]) -> Result<Vec<Breach>, String> {
    let mut seen = vec![false; cracks.len()];
    let mut out = Vec::new();
    for start in 0..cracks.len() {
        if seen[start] {
            continue;
        }
        seen[start] = true;
        let mut group = vec![cracks[start]];
        let mut k = 0;
        while k < group.len() {
            let cell = group[k];
            for (j, &other) in cracks.iter().enumerate() {
                if !seen[j] && (other - cell).abs().element_sum() == 1 {
                    seen[j] = true;
                    group.push(other);
                }
            }
            k += 1;
        }
        let crack: Vec2 = group.iter().map(|&c| cell_center(c)).sum::<Vec2>() / group.len() as f32;
        let floor = layout.tile(group[0]) == Tile::FloorBreach;
        let mouth = if floor {
            crack
        } else {
            let open: Vec<Vec2> = group
                .iter()
                .flat_map(|&c| [UP, DOWN, LEFT_WAY, RIGHT_WAY].map(|w| c + w))
                .filter(|&n| layout.walkable(n) && !group.contains(&n))
                .map(cell_center)
                .collect();
            if open.is_empty() {
                return Err(format!("the Breach at {:?} opens onto no floor", group[0]));
            }
            open.iter().sum::<Vec2>() / open.len() as f32
        };
        group.sort_by_key(|c| (c.y, c.x));
        out.push(Breach {
            tiles: group,
            mouth,
            crack,
            floor,
        });
    }
    Ok(out)
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;

    /// A 26 × 18 arena: rock round the edge, `rows` drawn in from the top
    /// left corner of the inside (shorter rows are padded with floor), and
    /// the cage pad at the bottom middle. One Breach is in the top wall.
    pub fn arena(rows: &[&str], surges: &str) -> Layout {
        Layout::from_spec(&spec(rows, surges)).unwrap()
    }

    pub fn spec(rows: &[&str], surges: &str) -> ArenaSpec {
        let mut grid = Vec::new();
        for y in 0..ROWS as usize {
            let mut line: Vec<char> = vec![' '; COLS as usize];
            line[0] = '#';
            line[COLS as usize - 1] = '#';
            if y == 0 || y == ROWS as usize - 1 {
                line = vec!['#'; COLS as usize];
            }
            if y == 0 {
                line[12] = 'B';
                line[13] = 'B';
            }
            if y == ROWS as usize - 2 {
                line[12] = 'C';
                line[13] = 'C';
            }
            if (1..ROWS as usize - 1).contains(&y)
                && let Some(row) = rows.get(y - 1)
            {
                for (x, c) in row.chars().enumerate() {
                    line[x + 1] = c;
                }
            }
            grid.push(line.into_iter().collect());
        }
        let text = format!("(name: \"TEST\", par: 20.0, grid: [], surges: [{surges}])");
        let mut spec: ArenaSpec = ron::from_str(&text).unwrap();
        spec.grid = grid;
        spec
    }

    pub const ONE_SURGE: &str = "(enemies: [(kind: lurcher, count: 3)], breaches: [0])";

    #[test]
    fn the_tile_size_matches_the_tuning() {
        assert_eq!(super::super::tuning::ArenaTuning::default().tile, TILE);
    }

    #[test]
    fn cells_and_world_points_round_trip() {
        assert_eq!(cell_center(IVec2::ZERO), Vec2::new(-150.0, 102.0));
        assert_eq!(
            cell_center(IVec2::new(COLS - 1, ROWS - 1)),
            Vec2::new(150.0, -102.0)
        );
        for cell in cells() {
            assert_eq!(cell_of(cell_center(cell)), cell);
        }
    }

    #[test]
    fn a_layout_finds_its_pad_breaches_strays_and_tethers() {
        let a = arena(&["  s", "", "   oo", "      t"], ONE_SURGE);
        assert_eq!(a.pad, vec![IVec2::new(12, 16), IVec2::new(13, 16)]);
        assert_eq!(a.pad_center(), Vec2::new(0.0, -90.0));
        assert_eq!(a.breaches.len(), 1, "two adjacent B tiles are one Breach");
        let b = &a.breaches[0];
        assert!(!b.floor);
        assert_eq!(b.crack, Vec2::new(0.0, 102.0));
        assert_eq!(b.mouth, Vec2::new(0.0, 90.0), "the floor in front of it");
        assert_eq!(a.strays, vec![IVec2::new(3, 1)]);
        assert_eq!(a.tethers, vec![IVec2::new(7, 4)]);
        assert_eq!(a.tile(IVec2::new(4, 3)), Tile::Cover);
        assert_eq!(a.tile(IVec2::new(-1, 3)), Tile::Rock, "off the grid");
        assert_eq!(a.enemy_total(), 4, "the surge's three and the Tether");
    }

    #[test]
    fn a_b_in_the_open_is_a_floor_breach_and_walkable() {
        let a = arena(&["", "", "", "", "     B"], ONE_SURGE);
        assert_eq!(a.breaches.len(), 2);
        let floor = &a.breaches[1];
        assert!(floor.floor);
        assert_eq!(floor.mouth, floor.crack);
        assert!(a.walkable(IVec2::new(6, 5)));
        assert!(!a.walkable(IVec2::new(12, 0)), "a wall Breach blocks");
    }

    #[test]
    fn bad_files_say_what_is_wrong() {
        let mut s = spec(&[], ONE_SURGE);
        s.grid.pop();
        assert!(Layout::from_spec(&s).unwrap_err().contains("17 rows"));
        let mut s = spec(&[], ONE_SURGE);
        s.grid[3].push(' ');
        assert!(Layout::from_spec(&s).unwrap_err().contains("27 wide"));
        let s = spec(&["  ?"], ONE_SURGE);
        assert!(Layout::from_spec(&s).unwrap_err().contains("unknown tile"));
        let mut s = spec(&[], ONE_SURGE);
        s.grid[16] = s.grid[16].replace('C', " ");
        assert!(Layout::from_spec(&s).unwrap_err().contains("cage pad"));
        let s = spec(&[], "(enemies: [(kind: lurcher, count: 1)], breaches: [3])");
        assert!(Layout::from_spec(&s).unwrap_err().contains("Breach 3"));
        let s = spec(&[], "");
        assert!(Layout::from_spec(&s).unwrap_err().contains("no surges"));
        for (surge, index) in [(0, 3), (1, 0)] {
            let mut s = spec(&[], ONE_SURGE);
            s.carrier = Some(Carrier { surge, index });
            assert!(
                Layout::from_spec(&s).unwrap_err().contains("carrier"),
                "carrier {surge}:{index}"
            );
        }
    }

    #[test]
    fn a_surge_splits_round_robin_between_its_breaches() {
        let s: SurgeSpec = ron::from_str(
            "(enemies: [(kind: lurcher, count: 3), (kind: lurcher, count: 2)], breaches: [1, 0])",
        )
        .unwrap();
        let breaches: Vec<usize> = s.releases().iter().map(|r| r.1).collect();
        assert_eq!(breaches, vec![1, 0, 1, 0, 1]);
        assert_eq!(s.count(), 5);
    }

    #[test]
    fn a_box_slides_along_a_wall_instead_of_stopping() {
        let a = arena(&[], ONE_SURGE);
        let half = Vec2::splat(4.0);
        // Against the left wall (its inner edge is x = −144), moving down-left.
        let at = Vec2::new(-139.0, 0.0);
        let moved = a.slide(at, half, Vec2::new(-3.0, -3.0));
        assert!((moved.x - (-140.0)).abs() < 0.01, "{moved}");
        assert_eq!(moved.y, -3.0, "keeps moving along the wall");
        // Straight into the top wall (inner edge y = 96).
        let moved = a.slide(Vec2::new(-60.0, 90.0), half, Vec2::new(0.0, 4.0));
        assert!((moved.y - 92.0).abs() < 0.01, "{moved}");
        assert!(!a.box_blocked(moved, half));
    }

    #[test]
    fn a_clear_line_is_blocked_by_cover() {
        let a = arena(&["", "", "", "", "", "      o"], ONE_SURGE);
        let half = Vec2::splat(2.0);
        let cover = cell_center(IVec2::new(7, 6));
        let left = cover - Vec2::new(30.0, 0.0);
        let right = cover + Vec2::new(30.0, 0.0);
        assert!(!a.clear_line(left, right, half));
        let above = Vec2::new(0.0, 24.0);
        assert!(a.clear_line(left + above, right + above, half));
    }

    #[test]
    fn shortest_paths_go_round_cover_without_cutting_corners() {
        // A wall of cover across most of row 5, open at its right end.
        let a = arena(&["", "", "", "", "oooooooooooooooooooo"], ONE_SURGE);
        let goal = IVec2::new(1, 8);
        let dist = a.distances_to(goal);
        let mut at = IVec2::new(1, 2);
        let mut path = vec![at];
        while at != goal {
            at = a.next_step(&dist, at).expect("a path exists");
            path.push(at);
            assert!(path.len() < 100);
        }
        assert!(
            path.contains(&IVec2::new(21, 5)),
            "through the gap: {path:?}"
        );
        // It never steps diagonally past a cover tile's corner.
        for w in path.windows(2) {
            let step = w[1] - w[0];
            if step.x != 0 && step.y != 0 {
                assert!(a.walkable(w[0] + IVec2::new(step.x, 0)));
                assert!(a.walkable(w[0] + IVec2::new(0, step.y)));
            }
        }
    }

    #[test]
    fn path_ties_go_up_first() {
        let a = arena(&[], ONE_SURGE);
        // From a cell diagonal to it, the diagonal step is shortest.
        let goal = IVec2::new(5, 5);
        let dist = a.distances_to(goal);
        assert_eq!(a.next_step(&dist, IVec2::new(6, 6)), Some(goal));
        // Two cells below: up is the only shortest step.
        assert_eq!(a.next_step(&dist, IVec2::new(5, 7)), Some(IVec2::new(5, 6)));
        // From (7, 6), a step left then the diagonal costs the same as the
        // diagonal then a step left: the straight step goes first.
        assert_eq!(a.next_step(&dist, IVec2::new(7, 6)), Some(IVec2::new(6, 6)));
        assert_eq!(a.next_step(&dist, goal), None, "already there");
    }
}
