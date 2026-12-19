//! A Field as plain data: the 20 × 14 grid of tiles, its struts, puddles,
//! cores and Gate (`docs/cabinets/retired/3-tunneler.md`, "Fields", "Cave-ins" and
//! "Seams"). No Bevy here, so every rule is unit-tested on its own; the
//! Cabinet's systems drive it and draw it.
//!
//! Cells are `IVec2 { x: column, y: row }`, row 0 at the top.

use std::cmp::Ordering;
use std::collections::BinaryHeap;

use bevy::math::{IVec2, Vec2};
use serde::Deserialize;

pub const COLS: i32 = 20;
pub const ROWS: i32 = 14;
/// Tile size in pixels (`tunneler.field.tile`; the grid fills the screen, so
/// the layout code assumes it).
pub const TILE: f32 = 16.0;
/// World position of the grid's top-left corner.
pub const ORIGIN: Vec2 = Vec2::new(-160.0, 104.0);

/// The four steps on the grid.
pub const STEPS: [IVec2; 4] = [IVec2::X, IVec2::NEG_X, IVec2::Y, IVec2::NEG_Y];

/// What a tile is now. Struts, puddles and creatures sit on top of tiles.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tile {
    Tunnel,
    /// The Sink's floor in Field 1-1: open, drawn differently.
    Shaft,
    Soil,
    Clay,
    Seam,
    Rubble,
    Bedrock,
    Core,
    PowerUp(PowerUpKind),
    Gate,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
pub enum PowerUpKind {
    Drill,
    Props,
    Ward,
}

/// How the Hero gets through a tile, which sets its speed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Ground {
    Open,
    Soil,
    Clay,
    Rubble,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
pub enum Exit {
    Down,
    Right,
    Up,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Axis {
    Horizontal,
    Vertical,
}

impl Axis {
    pub fn of(step: IVec2) -> Self {
        if step.x != 0 {
            Axis::Horizontal
        } else {
            Axis::Vertical
        }
    }

    fn unit(self) -> IVec2 {
        match self {
            Axis::Horizontal => IVec2::X,
            Axis::Vertical => IVec2::Y,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
pub enum EnemyKind {
    Creep,
    Seeper,
    Auger,
    Sleeper,
}

/// Where an enemy starts: a den in a tunnel, or a Sleeper's soil tile.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Den {
    pub kind: EnemyKind,
    pub at: IVec2,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Strut {
    pub at: IVec2,
    pub axis: Axis,
    /// Seconds of rumble left once knocked out.
    pub rumble: Option<f32>,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Puddle {
    pub at: IVec2,
    pub left: f32,
}

/// A Field as the Stage file writes it.
#[derive(Clone, Debug, Deserialize)]
pub struct FieldSpec {
    pub name: String,
    pub exit: Exit,
    /// Seconds a decent player takes.
    pub par: f32,
    /// Seeds the wandering enemies, so a replay is the same.
    #[serde(default)]
    pub seed: u64,
    pub rows: Vec<String>,
}

/// A Stage file: its three Fields in order.
#[derive(Clone, Debug, Deserialize)]
pub struct StageSpec {
    pub fields: Vec<FieldSpec>,
}

impl StageSpec {
    pub fn parse(text: &str) -> Result<Self, String> {
        ron::from_str(text).map_err(|e| e.to_string())
    }
}

/// What digging a tile turned up.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Dug {
    pub core: bool,
    pub power_up: Option<PowerUpKind>,
    /// This core was the last, so the Gate is open now.
    pub gate_opened: bool,
}

/// A span that fell in this tick; everything in `cells` is buried.
#[derive(Clone, Debug, PartialEq)]
pub struct CaveIn {
    pub cells: Vec<IVec2>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PropError {
    NotOpen,
    HasStrut,
    NearEntry,
}

#[derive(Clone, Debug)]
// `seed`, `dens` and `cores_total` are for the enemies (#136 S3) and the
// Gate's pips (S4).
#[allow(dead_code)]
pub struct Field {
    tiles: Vec<Tile>,
    pub exit: Exit,
    pub par: f32,
    pub seed: u64,
    pub entry: IVec2,
    pub gate: IVec2,
    pub dens: Vec<Den>,
    pub struts: Vec<Strut>,
    pub puddles: Vec<Puddle>,
    pub cores_total: u32,
    pub cores_left: u32,
}

/// Tiles of a prop's distance from the entry it may not come within.
pub const PROP_ENTRY_GAP: i32 = 2;

impl Field {
    pub fn parse(spec: &FieldSpec) -> Result<Self, String> {
        if spec.rows.len() != ROWS as usize {
            return Err(format!(
                "{}: {} rows, not {ROWS}",
                spec.name,
                spec.rows.len()
            ));
        }
        let mut tiles = Vec::with_capacity((COLS * ROWS) as usize);
        let mut entry = None;
        let mut gate = None;
        let mut dens = Vec::new();
        let mut struts = Vec::new();
        for (y, row) in spec.rows.iter().enumerate() {
            let chars: Vec<char> = row.chars().collect();
            if chars.len() != COLS as usize {
                return Err(format!(
                    "{}: row {y} is {} wide, not {COLS}",
                    spec.name,
                    chars.len()
                ));
            }
            for (x, c) in chars.into_iter().enumerate() {
                let at = IVec2::new(x as i32, y as i32);
                let mut den = |kind| dens.push(Den { kind, at });
                let tile = match c {
                    ' ' => Tile::Tunnel,
                    '~' => Tile::Shaft,
                    '.' => Tile::Soil,
                    ':' => Tile::Clay,
                    '%' => Tile::Seam,
                    '#' => Tile::Bedrock,
                    '*' => Tile::Core,
                    'D' => Tile::PowerUp(PowerUpKind::Drill),
                    'P' => Tile::PowerUp(PowerUpKind::Props),
                    'W' => Tile::PowerUp(PowerUpKind::Ward),
                    '=' | 'H' => {
                        let axis = if c == '=' {
                            Axis::Horizontal
                        } else {
                            Axis::Vertical
                        };
                        struts.push(Strut {
                            at,
                            axis,
                            rumble: None,
                        });
                        Tile::Tunnel
                    }
                    'E' => {
                        if entry.replace(at).is_some() {
                            return Err(format!("{}: more than one entry", spec.name));
                        }
                        Tile::Tunnel
                    }
                    'G' => {
                        if gate.replace(at).is_some() {
                            return Err(format!("{}: more than one Gate", spec.name));
                        }
                        Tile::Gate
                    }
                    'c' => {
                        den(EnemyKind::Creep);
                        Tile::Tunnel
                    }
                    'p' => {
                        den(EnemyKind::Seeper);
                        Tile::Tunnel
                    }
                    'a' => {
                        den(EnemyKind::Auger);
                        Tile::Tunnel
                    }
                    's' => {
                        den(EnemyKind::Sleeper);
                        Tile::Soil
                    }
                    other => {
                        return Err(format!("{}: unknown tile {other:?} at {x},{y}", spec.name));
                    }
                };
                tiles.push(tile);
            }
        }
        let entry = entry.ok_or_else(|| format!("{}: no entry", spec.name))?;
        let gate = gate.ok_or_else(|| format!("{}: no Gate", spec.name))?;
        let cores_total = tiles.iter().filter(|t| **t == Tile::Core).count() as u32;
        Ok(Self {
            tiles,
            exit: spec.exit,
            par: spec.par,
            seed: spec.seed,
            entry,
            gate,
            dens,
            struts,
            puddles: Vec::new(),
            cores_total,
            cores_left: cores_total,
        })
    }

    pub fn in_bounds(at: IVec2) -> bool {
        at.x >= 0 && at.y >= 0 && at.x < COLS && at.y < ROWS
    }

    /// The tile at `at`; outside the grid is bedrock.
    pub fn tile(&self, at: IVec2) -> Tile {
        if Self::in_bounds(at) {
            self.tiles[(at.y * COLS + at.x) as usize]
        } else {
            Tile::Bedrock
        }
    }

    fn set(&mut self, at: IVec2, tile: Tile) {
        if Self::in_bounds(at) {
            self.tiles[(at.y * COLS + at.x) as usize] = tile;
        }
    }

    pub fn gate_open(&self) -> bool {
        self.cores_left == 0
    }

    /// Open: anything can walk it.
    pub fn is_open(&self, at: IVec2) -> bool {
        match self.tile(at) {
            Tile::Tunnel | Tile::Shaft => true,
            Tile::Gate => self.gate_open(),
            _ => false,
        }
    }

    /// How the Hero gets into `at`, or `None` if it can't.
    pub fn hero_ground(&self, at: IVec2) -> Option<Ground> {
        match self.tile(at) {
            Tile::Tunnel | Tile::Shaft => Some(Ground::Open),
            Tile::Gate => self.gate_open().then_some(Ground::Open),
            Tile::Soil | Tile::Seam | Tile::Core | Tile::PowerUp(_) => Some(Ground::Soil),
            Tile::Clay => Some(Ground::Clay),
            Tile::Rubble => Some(Ground::Rubble),
            Tile::Bedrock => None,
        }
    }

    /// Creeps and woken Sleepers walk tunnels and seams.
    #[allow(dead_code)] // the enemies are #136 S3
    pub fn creep_can_enter(&self, at: IVec2) -> bool {
        self.tile(at) != Tile::Gate && (self.is_open(at) || self.tile(at) == Tile::Seam)
    }

    /// The Hero has dug into `at`: it becomes tunnel, and what it held is
    /// returned. Digging an open tile does nothing.
    pub fn dig(&mut self, at: IVec2) -> Dug {
        let mut dug = Dug::default();
        match self.tile(at) {
            Tile::Soil | Tile::Clay | Tile::Seam | Tile::Rubble => {}
            Tile::Core => {
                dug.core = true;
                self.cores_left = self.cores_left.saturating_sub(1);
                dug.gate_opened = self.cores_left == 0;
            }
            Tile::PowerUp(kind) => dug.power_up = Some(kind),
            Tile::Tunnel | Tile::Shaft | Tile::Bedrock | Tile::Gate => return dug,
        }
        self.set(at, Tile::Tunnel);
        dug
    }

    /// An Auger bores through soil only (not clay, seams or bedrock), and
    /// leaves tunnel behind. Returns whether it could.
    #[allow(dead_code)] // the enemies are #136 S3
    pub fn bore(&mut self, at: IVec2) -> bool {
        if self.tile(at) == Tile::Soil {
            self.set(at, Tile::Tunnel);
            true
        } else {
            self.is_open(at)
        }
    }

    pub fn strut_at(&self, at: IVec2) -> Option<&Strut> {
        self.struts.iter().find(|s| s.at == at)
    }

    /// The cells a strut holds up: its own, plus up to `reach` open cells on
    /// each side along its axis, stopping at the first that isn't open.
    pub fn span(&self, strut: &Strut, reach: u32) -> Vec<IVec2> {
        let mut cells = vec![strut.at];
        let unit = strut.axis.unit();
        for dir in [unit, -unit] {
            let mut at = strut.at;
            for _ in 0..reach {
                at += dir;
                if !self.is_open(at) || self.tile(at) == Tile::Gate {
                    break;
                }
                cells.push(at);
            }
        }
        cells
    }

    /// Sets a prop at `at`, across `axis`.
    pub fn place_prop(&mut self, at: IVec2, axis: Axis) -> Result<(), PropError> {
        if !matches!(self.tile(at), Tile::Tunnel | Tile::Shaft) {
            return Err(PropError::NotOpen);
        }
        if self.strut_at(at).is_some() {
            return Err(PropError::HasStrut);
        }
        if manhattan(at, self.entry) <= PROP_ENTRY_GAP {
            return Err(PropError::NearEntry);
        }
        self.struts.push(Strut {
            at,
            axis,
            rumble: None,
        });
        Ok(())
    }

    /// Knocks out the strut at `at`, starting its rumble. Returns whether
    /// there was a standing strut there.
    pub fn knock_out(&mut self, at: IVec2, rumble_seconds: f32) -> bool {
        match self.struts.iter_mut().find(|s| s.at == at) {
            Some(s) if s.rumble.is_none() => {
                s.rumble = Some(rumble_seconds);
                true
            }
            _ => false,
        }
    }

    /// Runs the rumbles and puddles on by `dt`. Spans whose rumble ran out
    /// fall in: their cells become rubble, and struts and puddles in them
    /// are gone.
    pub fn tick(&mut self, dt: f32, reach: u32) -> Vec<CaveIn> {
        for p in &mut self.puddles {
            p.left -= dt;
        }
        self.puddles.retain(|p| p.left > 0.0);

        let mut falling = Vec::new();
        for s in &mut self.struts {
            if let Some(r) = &mut s.rumble {
                *r -= dt;
                if *r <= 0.0 {
                    falling.push(*s);
                }
            }
        }
        let mut caves = Vec::new();
        for strut in falling {
            // A strut buried by an earlier span this tick is already gone.
            if !self.struts.iter().any(|s| s.at == strut.at) {
                continue;
            }
            let cells = self.span(&strut, reach);
            for &at in &cells {
                self.set(at, Tile::Rubble);
            }
            self.struts.retain(|s| !cells.contains(&s.at));
            self.puddles.retain(|p| !cells.contains(&p.at));
            caves.push(CaveIn { cells });
        }
        caves
    }

    /// Every cell a rumbling strut will bury, for drawing the dust.
    pub fn rumbling_cells(&self, reach: u32) -> Vec<IVec2> {
        self.struts
            .iter()
            .filter(|s| s.rumble.is_some())
            .flat_map(|s| self.span(s, reach))
            .collect()
    }

    #[allow(dead_code)] // the Seeper is #136 S3
    pub fn add_puddle(&mut self, at: IVec2, seconds: f32) {
        if let Some(p) = self.puddles.iter_mut().find(|p| p.at == at) {
            p.left = p.left.max(seconds);
        } else {
            self.puddles.push(Puddle { at, left: seconds });
        }
    }

    #[allow(dead_code)] // the Seeper is #136 S3
    pub fn puddle_at(&self, at: IVec2) -> Option<&Puddle> {
        self.puddles.iter().find(|p| p.at == at)
    }

    /// The Hero's cheapest route from `from` to the nearest cell where
    /// `goal` holds, by seconds to cross each tile; `from` is not included.
    pub fn hero_route(
        &self,
        from: IVec2,
        goal: impl Fn(IVec2) -> bool,
        seconds_into: impl Fn(Ground) -> f32,
    ) -> Option<Vec<IVec2>> {
        cheapest_path(from, goal, |at| self.hero_ground(at).map(&seconds_into))
    }

    /// The step a Creep takes from `from` toward `to`, through tunnels and
    /// seams: the first cell of a shortest path, or `None` if there is none.
    #[allow(dead_code)] // the enemies are #136 S3
    pub fn creep_step(&self, from: IVec2, to: IVec2) -> Option<IVec2> {
        cheapest_path(
            from,
            |at| at == to,
            |at| self.creep_can_enter(at).then_some(1.0),
        )
        .and_then(|path| path.first().copied())
    }

    /// Every cell, for checks.
    pub fn cells() -> impl Iterator<Item = IVec2> {
        (0..ROWS).flat_map(|y| (0..COLS).map(move |x| IVec2::new(x, y)))
    }
}

pub fn manhattan(a: IVec2, b: IVec2) -> i32 {
    (a - b).abs().element_sum()
}

/// Centre of a cell in world coordinates.
pub fn cell_center(at: IVec2) -> Vec2 {
    ORIGIN + Vec2::new((at.x as f32 + 0.5) * TILE, -(at.y as f32 + 0.5) * TILE)
}

/// The cell a world position is in (it may be outside the grid).
pub fn cell_at(pos: Vec2) -> IVec2 {
    let local = pos - ORIGIN;
    IVec2::new(
        (local.x / TILE).floor() as i32,
        (-local.y / TILE).floor() as i32,
    )
}

#[derive(PartialEq)]
struct Visit {
    cost: f32,
    at: IVec2,
}

impl Eq for Visit {}

impl Ord for Visit {
    fn cmp(&self, other: &Self) -> Ordering {
        // A min-heap on cost; ties by cell so the order is deterministic.
        other
            .cost
            .total_cmp(&self.cost)
            .then_with(|| (other.at.y, other.at.x).cmp(&(self.at.y, self.at.x)))
    }
}

impl PartialOrd for Visit {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

/// Dijkstra over the grid: the cheapest path from `from` to the nearest cell
/// where `goal` holds, where `enter` is the cost of stepping into a cell
/// (`None`: can't). The path leaves out `from`; an empty path means `from`
/// is already a goal.
pub fn cheapest_path(
    from: IVec2,
    goal: impl Fn(IVec2) -> bool,
    enter: impl Fn(IVec2) -> Option<f32>,
) -> Option<Vec<IVec2>> {
    let index = |at: IVec2| (at.y * COLS + at.x) as usize;
    let size = (COLS * ROWS) as usize;
    let mut best = vec![f32::INFINITY; size];
    let mut came: Vec<Option<IVec2>> = vec![None; size];
    let mut heap = BinaryHeap::new();
    if !Field::in_bounds(from) {
        return None;
    }
    best[index(from)] = 0.0;
    heap.push(Visit {
        cost: 0.0,
        at: from,
    });
    while let Some(Visit { cost, at }) = heap.pop() {
        if cost > best[index(at)] {
            continue;
        }
        if goal(at) {
            let mut path = Vec::new();
            let mut cur = at;
            while cur != from {
                path.push(cur);
                cur = came[index(cur)].expect("every visited cell has a parent");
            }
            path.reverse();
            return Some(path);
        }
        for step in STEPS {
            let next = at + step;
            if !Field::in_bounds(next) {
                continue;
            }
            let Some(c) = enter(next) else { continue };
            let total = cost + c;
            if total < best[index(next)] {
                best[index(next)] = total;
                came[index(next)] = Some(at);
                heap.push(Visit {
                    cost: total,
                    at: next,
                });
            }
        }
    }
    None
}
