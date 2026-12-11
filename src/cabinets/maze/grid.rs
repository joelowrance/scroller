//! A maze as plain data (`docs/cabinets/2-maze.md`, "The maze"): the 26 × 18
//! grid of tiles, its Nodes, Breakers, shutters, flaps, ducts and the Coil,
//! who may step where, and shortest paths. No Bevy systems here, so every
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

fn index(cell: IVec2) -> usize {
    (cell.y * COLS + cell.x) as usize
}

/// Every cell, row by row.
pub fn cells() -> impl Iterator<Item = IVec2> {
    (0..ROWS).flat_map(|y| (0..COLS).map(move |x| IVec2::new(x, y)))
}

/// The two lockdown groups: at any moment one is shut and the other open.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Group {
    A,
    B,
}

/// What a tile is. Nodes, Breakers, the start and the capsule spot sit on
/// floor; a shutter's state is in [`Maze::shutters`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tile {
    Wall,
    Floor,
    Coil,
    CoilDoor,
    Shutter,
    /// A one-way flap: it can only be entered moving this way.
    Flap(IVec2),
    /// A duct's end, by its number in the grid.
    Grille(u8),
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Shutter {
    pub at: IVec2,
    /// `None` for a door the Hero can Slam; otherwise its lockdown group.
    pub lockdown: Option<Group>,
    pub shut: bool,
    /// A door shut for a while (by Latch, or a Slam): seconds until it opens.
    pub open_in: Option<f32>,
    /// A door asked to shut while the Hero stood on it: it shuts for this
    /// many seconds the moment the Hero leaves its tile.
    pub waiting: Option<f32>,
}

/// Who is moving, which sets where it may step.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mover {
    Hero,
    /// A hunter walking: out of the Coil through its door, never back in.
    Hunter,
    /// An earthed hunter's spark, running home into the Coil.
    Spark,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum HunterKind {
    Hob,
    Warden,
    Latch,
    Skulk,
}

impl HunterKind {
    pub fn parse(name: &str) -> Option<Self> {
        Some(match name {
            "hob" => Self::Hob,
            "warden" => Self::Warden,
            "latch" => Self::Latch,
            "skulk" => Self::Skulk,
            _ => return None,
        })
    }
}

/// A hunter as the Stage file lists it.
#[derive(Clone, Debug, Deserialize)]
pub struct HunterSpec {
    pub kind: String,
    /// Seconds after the Hero's first move before it steps out.
    #[serde(default)]
    pub release_seconds: f32,
}

#[derive(Clone, Copy, Debug, Deserialize)]
pub struct DuctSpec {
    pub from: u8,
    pub to: u8,
}

fn one() -> f32 {
    1.0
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
    #[serde(default)]
    pub ducts: Vec<DuctSpec>,
    /// Seconds between lockdown swaps, for a maze with lockdown shutters.
    #[serde(default)]
    pub lockdown_seconds: Option<f32>,
    /// Seconds from the first move to the first lockdown swap, when it
    /// comes sooner than `lockdown_seconds` (2-2 swaps 4 s in, in sight of
    /// the start).
    #[serde(default)]
    pub lockdown_first_seconds: Option<f32>,
    pub surge_seconds: f32,
    #[serde(default = "one")]
    pub speed_factor: f32,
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
    pub nodes_total: u32,
    pub nodes_left: u32,
    /// The Breakers not yet thrown.
    pub breakers: Vec<IVec2>,
    /// Where the Hero starts and respawns: the maze's Restart Point.
    pub start: IVec2,
    pub capsule_spot: IVec2,
    pub coil: Vec<IVec2>,
    pub coil_door: IVec2,
    pub shutters: Vec<Shutter>,
    /// Each grille's number and cell.
    pub grilles: Vec<(u8, IVec2)>,
    /// Ducts as `(from, to)` grille cells: one-way for the Hero.
    pub ducts: Vec<(IVec2, IVec2)>,
    pub hunters: Vec<(HunterKind, f32)>,
    /// Warden's beat, empty when the maze has no Warden.
    pub beat: Vec<IVec2>,
    pub lockdown_seconds: Option<f32>,
    /// Seconds to the first swap; `lockdown_seconds` when not given.
    pub lockdown_first_seconds: Option<f32>,
    pub surge_seconds: f32,
    pub speed_factor: f32,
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
            nodes_total: 0,
            nodes_left: 0,
            breakers: Vec::new(),
            start: IVec2::ZERO,
            capsule_spot: IVec2::ZERO,
            coil: Vec::new(),
            coil_door: IVec2::ZERO,
            shutters: Vec::new(),
            grilles: Vec::new(),
            ducts: Vec::new(),
            hunters: Vec::new(),
            beat: Vec::new(),
            lockdown_seconds: spec.lockdown_seconds,
            lockdown_first_seconds: spec.lockdown_first_seconds,
            surge_seconds: spec.surge_seconds,
            speed_factor: spec.speed_factor,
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
                    'o' => {
                        m.breakers.push(at);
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
                    'D' | 'a' | 'b' => {
                        let lockdown = match c {
                            'a' => Some(Group::A),
                            'b' => Some(Group::B),
                            _ => None,
                        };
                        m.shutters.push(Shutter {
                            at,
                            lockdown,
                            // Group a starts shut, b open; doors start open.
                            shut: lockdown == Some(Group::A),
                            open_in: None,
                            waiting: None,
                        });
                        Tile::Shutter
                    }
                    '^' => Tile::Flap(UP),
                    'v' => Tile::Flap(DOWN),
                    '<' => Tile::Flap(LEFT),
                    '>' => Tile::Flap(RIGHT),
                    '1'..='9' => {
                        let n = c as u8 - b'0';
                        if m.grilles.iter().any(|(g, _)| *g == n) {
                            return Err(format!("grille {n} appears twice"));
                        }
                        m.grilles.push((n, at));
                        Tile::Grille(n)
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
        for duct in &spec.ducts {
            let find = |n: u8| {
                m.grilles
                    .iter()
                    .find(|(g, _)| *g == n)
                    .map(|(_, at)| *at)
                    .ok_or_else(|| format!("duct to grille {n}, which isn't in the grid"))
            };
            let pair = (find(duct.from)?, find(duct.to)?);
            m.ducts.push(pair);
        }
        for h in &spec.hunters {
            let kind =
                HunterKind::parse(&h.kind).ok_or_else(|| format!("unknown hunter {:?}", h.kind))?;
            m.hunters.push((kind, h.release_seconds));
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

    /// Floor of any kind a walker can stand on: not a bulkhead or the Coil.
    pub fn is_floorish(&self, cell: IVec2) -> bool {
        !matches!(self.tile(cell), Tile::Wall | Tile::Coil | Tile::CoilDoor)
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

    pub fn shutter(&self, cell: IVec2) -> Option<&Shutter> {
        self.shutters.iter().find(|s| s.at == cell)
    }

    pub fn shutter_mut(&mut self, cell: IVec2) -> Option<&mut Shutter> {
        self.shutters.iter_mut().find(|s| s.at == cell)
    }

    /// Opens every door shutter (a lost life); lockdown keeps its cycle.
    pub fn open_doors(&mut self) {
        for s in self.shutters.iter_mut().filter(|s| s.lockdown.is_none()) {
            s.shut = false;
            s.open_in = None;
            s.waiting = None;
        }
    }

    /// Shuts the door at `at` for `seconds`, or, if the Hero is on its tile
    /// (`hero` is the cells it is in), as soon as the Hero leaves. A shut
    /// door's clock starts again. Returns whether it shut now.
    pub fn shut_door(&mut self, at: IVec2, seconds: f32, hero: &[IVec2]) -> bool {
        let Some(s) = self.shutter_mut(at).filter(|s| s.lockdown.is_none()) else {
            return false;
        };
        if hero.contains(&at) {
            s.waiting = Some(seconds);
            return false;
        }
        s.shut = true;
        s.open_in = Some(seconds);
        true
    }

    /// Runs the doors' clocks: a timed door opens when its time is up, and
    /// a waiting one shuts once the Hero is off it. Returns the doors that
    /// shut.
    pub fn tick_doors(&mut self, dt: f32, hero: &[IVec2]) -> Vec<IVec2> {
        let mut shut = Vec::new();
        for s in self.shutters.iter_mut().filter(|s| s.lockdown.is_none()) {
            if let Some(left) = s.open_in {
                let left = left - dt;
                if left > 0.0 {
                    s.open_in = Some(left);
                } else {
                    s.open_in = None;
                    s.shut = false;
                }
            }
            if let Some(seconds) = s.waiting
                && !hero.contains(&s.at)
            {
                s.waiting = None;
                s.shut = true;
                s.open_in = Some(seconds);
                shut.push(s.at);
            }
        }
        shut
    }

    /// The grille a duct from `cell` comes out of, if `cell` is a duct's
    /// `from` grille.
    pub fn duct_from(&self, cell: IVec2) -> Option<IVec2> {
        self.ducts
            .iter()
            .find(|(from, _)| *from == cell)
            .map(|(_, to)| *to)
    }

    /// The way out of a grille: its first open side, in tie order.
    pub fn exit_step(&self, grille: IVec2) -> IVec2 {
        STEPS
            .into_iter()
            .find(|&s| self.can_step(grille, s, Mover::Hero))
            .unwrap_or(IVec2::ZERO)
    }

    /// Whether `who` may step from `from` by `step` with the maze as it is
    /// now: bulkheads and shut shutters are walls, flaps only go one way,
    /// the Hero never enters the Coil, and hunters only leave it.
    pub fn can_step(&self, from: IVec2, step: IVec2, who: Mover) -> bool {
        let to = from + step;
        match self.tile(to) {
            Tile::Wall => false,
            Tile::Shutter => self.shutter(to).is_none_or(|s| !s.shut),
            Tile::Flap(way) => step == way,
            Tile::Coil | Tile::CoilDoor => match who {
                Mover::Hero => false,
                Mover::Hunter => self.tile(from) == Tile::Coil,
                Mover::Spark => true,
            },
            Tile::Floor | Tile::Grille(_) => true,
        }
    }

    /// Steps from every cell to `goal` for `who`, by the maze as it is now
    /// (`None`: it can't get there). Ducts aren't counted.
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
            ducts: Vec::new(),
            lockdown_seconds: None,
            lockdown_first_seconds: None,
            surge_seconds: 6.0,
            speed_factor: 1.0,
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
        let m = Maze::parse(&spec(&["#", "#S..o P D a b ^v<> 1 2#", "#=#", "#C#"])).unwrap();
        assert_eq!(m.start, IVec2::new(1, 1));
        assert_eq!(m.nodes_total, 2);
        assert_eq!(m.nodes_left, 2);
        assert!(m.has_node(IVec2::new(2, 1)) && !m.has_node(IVec2::new(1, 1)));
        assert_eq!(m.breakers, vec![IVec2::new(4, 1)]);
        assert_eq!(m.capsule_spot, IVec2::new(6, 1));
        assert_eq!(m.coil_door, IVec2::new(1, 2));
        assert_eq!(m.coil, vec![IVec2::new(1, 3)]);
        let kinds: Vec<_> = m.shutters.iter().map(|s| (s.lockdown, s.shut)).collect();
        assert_eq!(
            kinds,
            vec![
                (None, false),
                (Some(Group::A), true),
                (Some(Group::B), false)
            ]
        );
        assert_eq!(m.tile(IVec2::new(14, 1)), Tile::Flap(UP));
        assert_eq!(m.tile(IVec2::new(17, 1)), Tile::Flap(RIGHT));
        assert_eq!(
            m.grilles,
            vec![(1, IVec2::new(19, 1)), (2, IVec2::new(21, 1))]
        );
    }

    #[test]
    fn a_bad_maze_says_why() {
        let bad = |rows: &[&str]| Maze::parse(&spec(rows)).unwrap_err();
        assert!(bad(&["#", "#..#", "#=#", "#C#"]).contains("starts"));
        assert!(bad(&["#", "#S.#", "#=#", "#C#"]).contains("capsule"));
        assert!(bad(&["#", "#SP.#", "#.#", "#C#"]).contains("Coil"));
        assert!(bad(&["#", "#SP.X#", "#=#", "#C#"]).contains("unknown tile"));
        assert!(bad(&["#", "#SP 1 1#", "#=#", "#C#"]).contains("twice"));
        let mut open_edge = spec(&["#", "#SP.#", "#=#", "#C#"]);
        open_edge.grid[0] = format!("{:#<26}", "#.");
        assert!(Maze::parse(&open_edge).unwrap_err().contains("edge"));
        let mut duct = spec(&["#", "#SP.1#", "#=#", "#C#"]);
        duct.ducts.push(DuctSpec { from: 1, to: 2 });
        assert!(Maze::parse(&duct).unwrap_err().contains("grille 2"));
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
    fn walls_and_shut_shutters_block_everyone() {
        let mut m = corridor("#SP.D.a#");
        let door = IVec2::new(4, 1);
        let lock = IVec2::new(6, 1);
        for who in [Mover::Hero, Mover::Hunter, Mover::Spark] {
            assert!(!m.can_step(IVec2::new(1, 1), UP, who), "bulkhead");
            assert!(m.can_step(IVec2::new(3, 1), RIGHT, who), "open door");
            assert!(
                !m.can_step(IVec2::new(5, 1), RIGHT, who),
                "lockdown a starts shut"
            );
        }
        m.shutter_mut(door).unwrap().shut = true;
        assert!(!m.can_step(IVec2::new(3, 1), RIGHT, Mover::Hero));
        m.open_doors();
        assert!(m.can_step(IVec2::new(3, 1), RIGHT, Mover::Hero));
        assert!(m.shutter(lock).unwrap().shut, "lockdown keeps its cycle");
    }

    #[test]
    fn flaps_are_entered_only_the_way_they_point() {
        let m = corridor("#SP.>.#");
        let flap = IVec2::new(4, 1);
        assert!(m.can_step(flap + LEFT, RIGHT, Mover::Hero));
        assert!(!m.can_step(flap + RIGHT, LEFT, Mover::Hero));
        assert!(!m.can_step(flap + RIGHT, LEFT, Mover::Hunter));
        assert!(m.can_step(flap, RIGHT, Mover::Hero), "leaving is free");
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
    fn paths_go_round_shut_shutters() {
        let mut m = Maze::parse(&spec(&[
            "#", "#.....#", "#.###.#", "#S.D..#", "#P=#", "##C#",
        ]))
        .unwrap();
        let from = IVec2::new(2, 3);
        let goal = IVec2::new(5, 3);
        assert_eq!(m.step_toward(from, goal, Mover::Hunter, None), Some(RIGHT));
        m.shutter_mut(IVec2::new(3, 3)).unwrap().shut = true;
        assert_eq!(m.step_toward(from, goal, Mover::Hunter, None), Some(LEFT));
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
        // A Node behind a flap the Hero can't get through is unreachable.
        let cut = corridor("#S<.P#");
        assert_eq!(cut.greedy_tour_tiles(), None);
    }

    #[test]
    fn a_duct_leads_from_its_from_grille() {
        let mut s = spec(&["#", "#S1.P2 .#", "#=#", "#C#"]);
        s.ducts.push(DuctSpec { from: 1, to: 2 });
        let m = Maze::parse(&s).unwrap();
        assert_eq!(m.duct_from(IVec2::new(2, 1)), Some(IVec2::new(5, 1)));
        assert_eq!(m.duct_from(IVec2::new(5, 1)), None, "one-way for the Hero");
        assert_eq!(m.exit_step(IVec2::new(5, 1)), LEFT);
    }

    #[test]
    fn a_door_shuts_for_a_while_but_never_on_the_hero() {
        let mut m = corridor("#S.D.P#");
        let door = IVec2::new(3, 1);
        assert!(m.shut_door(door, 1.0, &[IVec2::new(1, 1)]));
        assert!(m.shutter(door).unwrap().shut);
        assert!(m.tick_doors(0.6, &[]).is_empty());
        assert!(m.shutter(door).unwrap().shut);
        m.tick_doors(0.6, &[]);
        assert!(!m.shutter(door).unwrap().shut, "open after its second");
        // The Hero on it: it waits, then shuts as the Hero steps off.
        assert!(!m.shut_door(door, 1.0, &[door]));
        assert!(m.tick_doors(0.5, &[door]).is_empty());
        assert!(!m.shutter(door).unwrap().shut);
        assert_eq!(m.tick_doors(0.1, &[IVec2::new(4, 1)]), vec![door]);
        assert!(m.shutter(door).unwrap().shut);
        m.open_doors();
        assert!(!m.shutter(door).unwrap().shut);
    }
}
