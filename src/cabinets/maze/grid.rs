//! A maze as plain data (`docs/cabinets/2-maze.md`, "The maze"): the 26 × 18
//! grid of tiles, its Nodes and the Coil, who may step where, and shortest
//! paths. No Bevy systems here, so every
//! rule is unit-tested on its own.
//!
//! Cells are `IVec2 { x: column, y: row }`, row 0 at the top, so [`UP`] is
//! `y - 1`.

use std::collections::{BTreeMap, VecDeque};

use bevy::math::{IVec2, Vec2};
use serde::Deserialize;

pub const COLS: i32 = 26;
pub const ROWS: i32 = 18;
/// Tile size in pixels (`maze.tile`; the maze fills the screen under the
/// HUD, so the layout assumes it).
pub const TILE: f32 = 12.0;
/// World position of the grid's top-left corner.
pub const ORIGIN: Vec2 = Vec2::new(-156.0, 108.0);

pub const UP: IVec2 = IVec2::new(0, -1);
pub const LEFT: IVec2 = IVec2::new(-1, 0);
pub const DOWN: IVec2 = IVec2::new(0, 1);
pub const RIGHT: IVec2 = IVec2::new(1, 0);
/// The four steps, in the order that breaks ties: up, left, down, right.
pub const STEPS: [IVec2; 4] = [UP, LEFT, DOWN, RIGHT];

/// The centre of a cell, in world pixels.
pub fn cell_center(cell: IVec2) -> Vec2 {
    Vec2::new(
        ORIGIN.x + (cell.x as f32 + 0.5) * TILE,
        ORIGIN.y - (cell.y as f32 + 0.5) * TILE,
    )
}

/// The cell a world point is in. (Only its test uses it so far.)
#[cfg_attr(not(test), allow(dead_code))]
pub fn cell_at(p: Vec2) -> IVec2 {
    IVec2::new(
        ((p.x - ORIGIN.x) / TILE).floor() as i32,
        ((ORIGIN.y - p.y) / TILE).floor() as i32,
    )
}

pub fn in_bounds(cell: IVec2) -> bool {
    (0..COLS).contains(&cell.x) && (0..ROWS).contains(&cell.y)
}

pub fn index(cell: IVec2) -> usize {
    (cell.y * COLS + cell.x) as usize
}

/// Every cell, row by row.
pub fn cells() -> impl Iterator<Item = IVec2> {
    (0..ROWS).flat_map(|y| (0..COLS).map(move |x| IVec2::new(x, y)))
}

/// What a tile is. Nodes, the start and the capsule spot sit on floor.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tile {
    Wall,
    Floor,
    Coil,
    CoilDoor,
    /// A closing tile the station has closed (a shut seal in Stage 1, a
    /// hole in Stage 2): a wall to everyone, drawn as itself.
    Closed,
}

/// Who is moving, which sets where it may step.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mover {
    Hero,
    /// A hunter walking: out of the Coil through its door, never back in.
    Hunter,
    /// A killed hunter's spark, running home into the Coil.
    Spark,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum HunterKind {
    Hob,
    Warden,
    Skulk,
    /// The swarm: small, fast and wobbly; a killed one doesn't come back.
    Mite,
}

impl HunterKind {
    pub fn parse(name: &str) -> Option<Self> {
        Some(match name {
            "hob" => Self::Hob,
            "warden" => Self::Warden,
            "skulk" => Self::Skulk,
            "mite" => Self::Mite,
            _ => return None,
        })
    }
}

/// Hunters a Pressure step sends out, as the Stage file lists them.
#[derive(Clone, Debug, Deserialize)]
pub struct StepHunters {
    pub kind: String,
    #[serde(default = "one")]
    pub count: u32,
}

fn one() -> u32 {
    1
}

/// What a Pressure step (ALARM, LOCKDOWN, MELTDOWN) adds, as the Stage
/// file writes it. Its closing tiles are the grid's digits.
#[derive(Clone, Debug, Default, Deserialize)]
pub struct StepSpec {
    #[serde(default)]
    pub hunters: Vec<StepHunters>,
}

/// The Pressure steps after step 0: ALARM, LOCKDOWN and MELTDOWN.
pub const PRESSURE_STEPS: usize = 3;

/// A hunter as the Stage file lists it.
#[derive(Clone, Debug, Deserialize)]
pub struct HunterSpec {
    pub kind: String,
    /// Seconds after the Hero's first move before it steps out.
    #[serde(default)]
    pub release_seconds: f32,
}

/// A maze as the Stage file writes it.
#[derive(Clone, Debug, Deserialize)]
pub struct MazeSpec {
    pub name: String,
    /// 18 rows of 26 characters (see the doc's Tiles table).
    pub grid: Vec<String>,
    #[serde(default)]
    pub hunters: Vec<HunterSpec>,
    /// Warden's beat, a loop of `(col, row)`, keyed by hunter kind.
    #[serde(default)]
    pub beats: BTreeMap<String, Vec<(i32, i32)>>,
    /// What each Pressure step adds: ALARM, LOCKDOWN, MELTDOWN (up to
    /// three; missing steps add nobody).
    #[serde(default)]
    pub steps: Vec<StepSpec>,
    /// Warden stands still on its beat until this Pressure step (1 to 3).
    #[serde(default)]
    pub warden_wakes_at: Option<usize>,
    /// The lights fail at MELTDOWN (Stage 2's last two mazes).
    #[serde(default)]
    pub blackout: bool,
    /// The letter of the maze's Power-up capsule: F, L or S.
    pub capsule: String,
}

/// A Stage file: its mazes in order.
#[derive(Clone, Debug, Deserialize)]
pub struct StageSpec {
    pub mazes: Vec<MazeSpec>,
}

impl StageSpec {
    pub fn parse(text: &str) -> Result<Self, String> {
        let spec: Self = ron::from_str(text).map_err(|e| e.to_string())?;
        if spec.mazes.is_empty() {
            return Err("a Stage needs at least one maze".into());
        }
        Ok(spec)
    }

    /// Every maze, parsed.
    pub fn mazes(&self) -> Result<Vec<Maze>, String> {
        self.mazes
            .iter()
            .map(|m| Maze::parse(m).map_err(|e| format!("{}: {e}", m.name)))
            .collect()
    }
}

/// A maze as it plays.
#[derive(Clone, Debug)]
pub struct Maze {
    pub name: String,
    tiles: Vec<Tile>,
    nodes: Vec<bool>,
    /// The Pressure step (1 to 3) each closing tile closes at, 0 elsewhere.
    closing: Vec<u8>,
    pub nodes_total: u32,
    pub nodes_left: u32,
    /// Where the Hero starts and respawns: the maze's Restart Point.
    pub start: IVec2,
    pub capsule_spot: IVec2,
    pub coil: Vec<IVec2>,
    pub coil_door: IVec2,
    pub hunters: Vec<(HunterKind, f32)>,
    /// The hunters each Pressure step sends out, by step: `steps[0]` is
    /// ALARM's.
    pub steps: [Vec<(HunterKind, u32)>; PRESSURE_STEPS],
    /// Warden's beat, empty when the maze has no Warden.
    pub beat: Vec<IVec2>,
    /// Warden stands still on its beat until this Pressure step.
    pub warden_wakes_at: Option<usize>,
    /// The lights fail at MELTDOWN.
    pub blackout: bool,
    pub capsule: char,
}

impl Maze {
    pub fn parse(spec: &MazeSpec) -> Result<Self, String> {
        if spec.grid.len() != ROWS as usize {
            return Err(format!("{} rows, not {ROWS}", spec.grid.len()));
        }
        let mut m = Maze {
            name: spec.name.clone(),
            tiles: vec![Tile::Wall; (COLS * ROWS) as usize],
            nodes: vec![false; (COLS * ROWS) as usize],
            closing: vec![0; (COLS * ROWS) as usize],
            nodes_total: 0,
            nodes_left: 0,
            start: IVec2::ZERO,
            capsule_spot: IVec2::ZERO,
            coil: Vec::new(),
            coil_door: IVec2::ZERO,
            hunters: Vec::new(),
            steps: Default::default(),
            beat: Vec::new(),
            warden_wakes_at: None,
            blackout: false,
            capsule: 'F',
        };
        let (mut starts, mut spots, mut doors) = (0, 0, 0);
        for (y, row) in spec.grid.iter().enumerate() {
            let chars: Vec<char> = row.chars().collect();
            if chars.len() != COLS as usize {
                return Err(format!("row {y} is {} wide, not {COLS}", chars.len()));
            }
            for (x, c) in chars.into_iter().enumerate() {
                let at = IVec2::new(x as i32, y as i32);
                let edge = x == 0 || y == 0 || x as i32 == COLS - 1 || y as i32 == ROWS - 1;
                if edge && c != '#' {
                    return Err(format!("{at} is on the edge but not a bulkhead"));
                }
                let tile = match c {
                    '#' => Tile::Wall,
                    '.' => {
                        m.nodes[index(at)] = true;
                        m.nodes_total += 1;
                        Tile::Floor
                    }
                    ' ' => Tile::Floor,
                    'S' => {
                        starts += 1;
                        m.start = at;
                        Tile::Floor
                    }
                    'P' => {
                        spots += 1;
                        m.capsule_spot = at;
                        Tile::Floor
                    }
                    'C' => {
                        m.coil.push(at);
                        Tile::Coil
                    }
                    '=' => {
                        doors += 1;
                        m.coil_door = at;
                        Tile::CoilDoor
                    }
                    '1'..='3' => {
                        m.closing[index(at)] = c as u8 - b'0';
                        Tile::Floor
                    }
                    other => return Err(format!("unknown tile {other:?} at {at}")),
                };
                m.tiles[index(at)] = tile;
            }
        }
        if starts != 1 {
            return Err(format!("{starts} starts, not 1"));
        }
        if spots != 1 {
            return Err(format!("{spots} capsule spots, not 1"));
        }
        if m.coil.is_empty() || doors != 1 {
            return Err("needs a Coil and one Coil door".into());
        }
        if !STEPS.iter().any(|&s| m.tile(m.coil_door + s) == Tile::Coil) {
            return Err("the Coil door doesn't open onto the Coil".into());
        }
        if m.nodes_total == 0 {
            return Err("no Nodes".into());
        }
        m.nodes_left = m.nodes_total;
        for h in &spec.hunters {
            let kind =
                HunterKind::parse(&h.kind).ok_or_else(|| format!("unknown hunter {:?}", h.kind))?;
            m.hunters.push((kind, h.release_seconds));
        }
        if spec.steps.len() > PRESSURE_STEPS {
            return Err(format!(
                "{} Pressure steps, not {PRESSURE_STEPS}",
                spec.steps.len()
            ));
        }
        for (k, step) in spec.steps.iter().enumerate() {
            for h in &step.hunters {
                let kind = HunterKind::parse(&h.kind)
                    .filter(|&k| k != HunterKind::Warden)
                    .ok_or_else(|| format!("step {}: can't send out {:?}", k + 1, h.kind))?;
                m.steps[k].push((kind, h.count));
            }
        }
        if let Some(beat) = spec.beats.get("warden") {
            m.beat = beat.iter().map(|&(x, y)| IVec2::new(x, y)).collect();
        }
        if m.hunters.iter().any(|(k, _)| *k == HunterKind::Warden) && m.beat.is_empty() {
            return Err("Warden without a beat".into());
        }
        if let Some(&bad) = m.beat.iter().find(|&&at| !m.is_floorish(at)) {
            return Err(format!("Warden's beat crosses {bad}, which isn't floor"));
        }
        m.warden_wakes_at = spec.warden_wakes_at;
        m.blackout = spec.blackout;
        if let Some(k) = m.warden_wakes_at {
            if !(1..=PRESSURE_STEPS).contains(&k) {
                return Err(format!(
                    "Warden wakes at step {k}, not 1 to {PRESSURE_STEPS}"
                ));
            }
            if m.beat.is_empty() {
                return Err("warden_wakes_at without a Warden".into());
            }
        }
        m.capsule = match spec.capsule.as_str() {
            "F" => 'F',
            "L" => 'L',
            "S" => 'S',
            other => return Err(format!("unknown capsule {other:?}")),
        };
        Ok(m)
    }

    pub fn tile(&self, cell: IVec2) -> Tile {
        if in_bounds(cell) {
            self.tiles[index(cell)]
        } else {
            Tile::Wall
        }
    }

    /// Floor of any kind a walker can stand on: not a bulkhead, a closed
    /// tile or the Coil.
    pub fn is_floorish(&self, cell: IVec2) -> bool {
        self.tile(cell) == Tile::Floor
    }

    /// The Pressure step (1 to 3) at which `cell` closes, if it is a
    /// closing tile.
    pub fn closes_at(&self, cell: IVec2) -> Option<usize> {
        let step = if in_bounds(cell) {
            self.closing[index(cell)]
        } else {
            0
        };
        (step > 0).then_some(step as usize)
    }

    /// Every closing tile with the step it closes at, row by row.
    pub fn closing_tiles(&self) -> impl Iterator<Item = (IVec2, usize)> + '_ {
        cells().filter_map(|c| self.closes_at(c).map(|k| (c, k)))
    }

    /// The station closes `cell` for good: a wall to everyone.
    pub fn close(&mut self, cell: IVec2) {
        if self.closes_at(cell).is_some() {
            self.tiles[index(cell)] = Tile::Closed;
        }
    }

    pub fn has_node(&self, cell: IVec2) -> bool {
        in_bounds(cell) && self.nodes[index(cell)]
    }

    /// Puts out the Node at `cell`, if there is one.
    pub fn put_out(&mut self, cell: IVec2) -> bool {
        if !self.has_node(cell) {
            return false;
        }
        self.nodes[index(cell)] = false;
        self.nodes_left -= 1;
        true
    }

    pub fn nodes_out(&self) -> u32 {
        self.nodes_total - self.nodes_left
    }

    pub fn is_cleared(&self) -> bool {
        self.nodes_left == 0
    }

    /// Whether `who` may step from `from` by `step` with the maze as it is
    /// now: bulkheads are walls, the Hero never enters the Coil, and
    /// hunters only leave it.
    pub fn can_step(&self, from: IVec2, step: IVec2, who: Mover) -> bool {
        let to = from + step;
        match self.tile(to) {
            Tile::Wall | Tile::Closed => false,
            Tile::Coil | Tile::CoilDoor => match who {
                Mover::Hero => false,
                Mover::Hunter => self.tile(from) == Tile::Coil,
                Mover::Spark => true,
            },
            Tile::Floor => true,
        }
    }

    /// Steps from every cell to `goal` for `who`, by the maze as it is now
    /// (`None`: it can't get there).
    pub fn distances_to(&self, goal: IVec2, who: Mover) -> Vec<Option<u32>> {
        let mut dist = vec![None; (COLS * ROWS) as usize];
        if !in_bounds(goal) {
            return dist;
        }
        dist[index(goal)] = Some(0);
        let mut queue = VecDeque::from([goal]);
        while let Some(at) = queue.pop_front() {
            let d = dist[index(at)].expect("queued cells have a distance");
            for step in STEPS {
                let from = at - step;
                if in_bounds(from) && dist[index(from)].is_none() && self.can_step(from, step, who)
                {
                    dist[index(from)] = Some(d + 1);
                    queue.push_back(from);
                }
            }
        }
        dist
    }

    /// The first step of a shortest path from `from` to `goal`, ties broken
    /// up, left, down, right; never `not` (a hunter's reverse). `None` when
    /// no allowed step gets nearer.
    pub fn step_toward(
        &self,
        from: IVec2,
        goal: IVec2,
        who: Mover,
        not: Option<IVec2>,
    ) -> Option<IVec2> {
        let dist = self.distances_to(goal, who);
        STEPS
            .into_iter()
            .filter(|&s| Some(s) != not && self.can_step(from, s, who))
            .filter_map(|s| dist[index(from + s)].map(|d| (d, s)))
            .min_by_key(|&(d, _)| d)
            .map(|(_, s)| s)
    }

    /// The nearest cell `want` accepts, reached from `from` by `who`: the
    /// cell, the first step there and the steps it takes. Ties go to the
    /// first found, searching up, left, down, right.
    pub fn nearest(
        &self,
        from: IVec2,
        who: Mover,
        want: impl Fn(IVec2) -> bool,
    ) -> Option<(IVec2, IVec2, u32)> {
        let mut first: Vec<Option<(IVec2, u32)>> = vec![None; (COLS * ROWS) as usize];
        let mut seen = vec![false; (COLS * ROWS) as usize];
        seen[index(from)] = true;
        let mut queue = VecDeque::new();
        for step in STEPS {
            let to = from + step;
            if self.can_step(from, step, who) && !seen[index(to)] {
                seen[index(to)] = true;
                first[index(to)] = Some((step, 1));
                queue.push_back(to);
            }
        }
        while let Some(at) = queue.pop_front() {
            let (step0, d) = first[index(at)].expect("queued cells have a first step");
            if want(at) {
                return Some((at, step0, d));
            }
            for step in STEPS {
                let to = at + step;
                if self.can_step(at, step, who) && !seen[index(to)] {
                    seen[index(to)] = true;
                    first[index(to)] = Some((step0, d + 1));
                    queue.push_back(to);
                }
            }
        }
        None
    }

    /// Tiles the Hero runs putting out every Node, always going to the
    /// nearest one next (the Stage checks' greedy tour). `None` if a Node
    /// can't be reached.
    pub fn greedy_tour_tiles(&self) -> Option<u32> {
        let mut maze = self.clone();
        let mut at = maze.start;
        let mut tiles = 0;
        while !maze.is_cleared() {
            let (node, _, d) = maze.nearest(at, Mover::Hero, |c| maze.has_node(c))?;
            // Every Node passed on the way goes out too.
            let mut walk = at;
            while walk != node {
                let step = maze.step_toward(walk, node, Mover::Hero, None)?;
                walk += step;
                maze.put_out(walk);
            }
            tiles += d;
            at = node;
        }
        Some(tiles)
    }
}

#[cfg(test)]
pub mod tests {
    use super::*;

    /// A maze spec with the given rows, padded to 18 rows of 26 with
    /// bulkheads, and no hunters.
    pub fn spec(rows: &[&str]) -> MazeSpec {
        let mut grid: Vec<String> = rows.iter().map(|r| format!("{r:#<26}")).collect();
        while grid.len() < ROWS as usize {
            grid.push("#".repeat(COLS as usize));
        }
        MazeSpec {
            name: "TEST".into(),
            grid,
            hunters: Vec::new(),
            beats: BTreeMap::new(),
            steps: Vec::new(),
            warden_wakes_at: None,
            blackout: false,
            capsule: "F".into(),
        }
    }

    /// A corridor along row 1 from the start, with the Coil below it.
    pub fn corridor(row: &str) -> Maze {
        Maze::parse(&spec(&["#", row, "#=#", "#C#"])).unwrap()
    }

    #[test]
    fn cells_map_to_pixels_and_back() {
        assert_eq!(cell_center(IVec2::ZERO), Vec2::new(-150.0, 102.0));
        assert_eq!(cell_center(IVec2::new(25, 17)), Vec2::new(150.0, -102.0));
        for cell in [IVec2::ZERO, IVec2::new(7, 11), IVec2::new(25, 17)] {
            assert_eq!(cell_at(cell_center(cell)), cell);
        }
    }

    #[test]
    fn a_maze_parses_its_tiles() {
        let m = Maze::parse(&spec(&["#", "#S..  P #", "#=#", "#C#"])).unwrap();
        assert_eq!(m.start, IVec2::new(1, 1));
        assert_eq!(m.nodes_total, 2);
        assert_eq!(m.nodes_left, 2);
        assert!(m.has_node(IVec2::new(2, 1)) && !m.has_node(IVec2::new(1, 1)));
        assert_eq!(m.capsule_spot, IVec2::new(6, 1));
        assert_eq!(m.coil_door, IVec2::new(1, 2));
        assert_eq!(m.coil, vec![IVec2::new(1, 3)]);
        assert_eq!(m.tile(IVec2::new(4, 1)), Tile::Floor);
    }

    #[test]
    fn a_bad_maze_says_why() {
        let bad = |rows: &[&str]| Maze::parse(&spec(rows)).unwrap_err();
        assert!(bad(&["#", "#..#", "#=#", "#C#"]).contains("starts"));
        assert!(bad(&["#", "#S.#", "#=#", "#C#"]).contains("capsule"));
        assert!(bad(&["#", "#SP.#", "#.#", "#C#"]).contains("Coil"));
        assert!(bad(&["#", "#SP.X#", "#=#", "#C#"]).contains("unknown tile"));
        for cut in ["o", "D", "a", "^", "4"] {
            let row = format!("#SP.{cut}#");
            assert!(
                bad(&["#", &row, "#=#", "#C#"]).contains("unknown tile"),
                "{cut} was cut in #257"
            );
        }
        let mut open_edge = spec(&["#", "#SP.#", "#=#", "#C#"]);
        open_edge.grid[0] = format!("{:#<26}", "#.");
        assert!(Maze::parse(&open_edge).unwrap_err().contains("edge"));
        let mut warden = spec(&["#", "#SP.#", "#=#", "#C#"]);
        warden.hunters.push(HunterSpec {
            kind: "warden".into(),
            release_seconds: 0.0,
        });
        assert!(Maze::parse(&warden).unwrap_err().contains("beat"));
        warden.hunters[0].kind = "ghost".into();
        assert!(Maze::parse(&warden).unwrap_err().contains("unknown hunter"));
    }

    #[test]
    fn closing_tiles_are_floor_until_the_station_closes_them() {
        let mut m = Maze::parse(&spec(&["#", "#S.1.2.3P#", "#=#", "#C#"])).unwrap();
        assert_eq!(m.nodes_total, 3, "closing tiles carry no Node");
        let one = IVec2::new(3, 1);
        assert_eq!(m.closes_at(one), Some(1));
        assert_eq!(m.closes_at(IVec2::new(2, 1)), None);
        let all: Vec<_> = m.closing_tiles().map(|(_, k)| k).collect();
        assert_eq!(all, vec![1, 2, 3]);
        assert!(m.can_step(IVec2::new(2, 1), RIGHT, Mover::Hero));
        m.close(one);
        assert_eq!(m.tile(one), Tile::Closed);
        assert!(!m.is_floorish(one));
        for who in [Mover::Hero, Mover::Hunter, Mover::Spark] {
            assert!(
                !m.can_step(IVec2::new(2, 1), RIGHT, who),
                "a wall to everyone"
            );
        }
        m.close(IVec2::new(2, 1));
        assert_eq!(
            m.tile(IVec2::new(2, 1)),
            Tile::Floor,
            "only closing tiles close"
        );
    }

    #[test]
    fn the_steps_list_the_hunters_they_send_out() {
        let mut s = spec(&["#", "#S..P#", "#=#", "#C#"]);
        s.steps = vec![
            StepSpec {
                hunters: vec![StepHunters {
                    kind: "mite".into(),
                    count: 2,
                }],
            },
            StepSpec::default(),
            StepSpec {
                hunters: vec![
                    StepHunters {
                        kind: "hob".into(),
                        count: 1,
                    },
                    StepHunters {
                        kind: "mite".into(),
                        count: 3,
                    },
                ],
            },
        ];
        let m = Maze::parse(&s).unwrap();
        assert_eq!(m.steps[0], vec![(HunterKind::Mite, 2)]);
        assert!(m.steps[1].is_empty());
        assert_eq!(
            m.steps[2],
            vec![(HunterKind::Hob, 1), (HunterKind::Mite, 3)]
        );
        s.steps[1].hunters.push(StepHunters {
            kind: "warden".into(),
            count: 1,
        });
        assert!(Maze::parse(&s).unwrap_err().contains("can't send out"));
        s.steps = vec![StepSpec::default(); 4];
        assert!(Maze::parse(&s).unwrap_err().contains("Pressure steps"));
        s.steps.clear();
        s.warden_wakes_at = Some(1);
        assert!(Maze::parse(&s).unwrap_err().contains("without a Warden"));
    }

    #[test]
    fn walls_block_everyone() {
        let m = corridor("#SP.#");
        for who in [Mover::Hero, Mover::Hunter, Mover::Spark] {
            assert!(!m.can_step(IVec2::new(1, 1), UP, who), "bulkhead");
            assert!(m.can_step(IVec2::new(2, 1), RIGHT, who), "floor");
            assert!(!m.can_step(IVec2::new(3, 1), RIGHT, who), "bulkhead");
        }
    }

    #[test]
    fn hunters_only_leave_the_coil_and_the_hero_never_enters() {
        let m = corridor("#SP.#");
        let (door, coil, outside) = (IVec2::new(1, 2), IVec2::new(1, 3), IVec2::new(1, 1));
        assert!(!m.can_step(outside, DOWN, Mover::Hero));
        assert!(m.can_step(coil, UP, Mover::Hunter), "Coil to door");
        assert!(m.can_step(door, UP, Mover::Hunter), "door to the maze");
        assert!(!m.can_step(outside, DOWN, Mover::Hunter), "never back in");
        assert!(m.can_step(outside, DOWN, Mover::Spark), "a spark runs home");
        assert!(m.can_step(door, DOWN, Mover::Spark));
    }

    #[test]
    fn shortest_paths_break_ties_up_left_down_right() {
        // A ring: from the bottom-left corner, up and right tie.
        let m = Maze::parse(&spec(&["#", "#...#", "#.#.#", "#S..#", "#P=#", "##C#"])).unwrap();
        let from = IVec2::new(1, 3);
        let goal = IVec2::new(3, 1);
        assert_eq!(m.step_toward(from, goal, Mover::Hero, None), Some(UP));
        assert_eq!(
            m.step_toward(from, goal, Mover::Hero, Some(UP)),
            Some(RIGHT)
        );
        let dist = m.distances_to(goal, Mover::Hero);
        assert_eq!(dist[index(from)], Some(4));
        assert_eq!(
            m.step_toward(from, IVec2::new(2, 2), Mover::Hero, None),
            None
        );
    }

    #[test]
    fn the_nearest_node_is_found_with_its_first_step() {
        let m = corridor("#. S  ..P#");
        let (at, step, d) = m.nearest(m.start, Mover::Hero, |c| m.has_node(c)).unwrap();
        assert_eq!((at, step, d), (IVec2::new(1, 1), LEFT, 2));
    }

    #[test]
    fn the_greedy_tour_counts_every_tile_run() {
        // Left 2 to the first Node, right 4 to the next and 1 more.
        let m = corridor("#. S ..P#");
        assert_eq!(m.greedy_tour_tiles(), Some(7));
        // A Node the Hero can't get to (beyond the Coil) is unreachable.
        let cut = Maze::parse(&spec(&["#", "#SP#", "#=##", "#C.#"])).unwrap();
        assert_eq!(cut.greedy_tour_tiles(), None);
    }
}
