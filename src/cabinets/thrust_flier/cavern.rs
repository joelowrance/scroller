//! The cavern a Stage is flown in: the Stage file's tile rows, Pads, route
//! and spawns (`docs/cabinets/2-thrust-flier.md`, "Stage files"), the
//! geometry the Wren collides with, and the vertical camera.
//!
//! **Cavern space.** Gameplay works in cavern space: x as on screen
//! (−160 to +160), and y as height above the cavern's floor, 0 at the bottom
//! of the last row. The rock never moves there; the camera moves past it.
//! [`CavernCamera::to_screen`] and [`CavernCamera::to_cavern`] convert.

use bevy::prelude::*;
use serde::Deserialize;

use crate::display::HALF_W;

/// One tile is 8 px square; a cavern is 40 tiles wide.
pub const TILE: f32 = 8.0;
pub const COLS: usize = 40;
/// Pads are 4 tiles wide.
pub const PAD_TILES: usize = 4;

/// The play area's centre and half height on screen (under the HUD).
pub const PLAY_CENTER_Y: f32 = -6.0;
pub const PLAY_HALF_H: f32 = 114.0;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tile {
    Rock,
    Air,
    /// A Pad's top surface: solid, and the only place to land.
    Pad,
    /// Air in a vent, pushing the Wren this way.
    Wind(Wind),
    /// A gusting vent's air while it rests: still air until it blows again.
    Calm(Wind),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Wind {
    Up,
    Down,
    Left,
    Right,
}

impl Wind {
    pub fn dir(self) -> Vec2 {
        match self {
            Wind::Up => Vec2::Y,
            Wind::Down => Vec2::NEG_Y,
            Wind::Left => Vec2::NEG_X,
            Wind::Right => Vec2::X,
        }
    }
}

impl Tile {
    fn from_char(c: char) -> Option<Self> {
        Some(match c {
            '#' => Tile::Rock,
            '.' | ' ' => Tile::Air,
            '=' => Tile::Pad,
            '^' => Tile::Wind(Wind::Up),
            'v' => Tile::Wind(Wind::Down),
            '<' => Tile::Wind(Wind::Left),
            '>' => Tile::Wind(Wind::Right),
            _ => return None,
        })
    }

    pub fn solid(self) -> bool {
        matches!(self, Tile::Rock | Tile::Pad)
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Deserialize)]
pub enum PadKind {
    #[default]
    Plain,
    Launch,
    Exit,
}

/// A Pad as the Stage file lists it: the tile of its leftmost `=`.
#[derive(Clone, Debug, Deserialize)]
struct PadEntry {
    col: usize,
    row: usize,
    #[serde(default)]
    kind: PadKind,
    #[serde(default)]
    miner: bool,
}

/// A vent that gusts, as the Stage file lists it: any one of its tiles.
/// The whole vent is the run of same-way vent tiles joined to it. `on` and
/// `off` are seconds; left out (or 0), they are
/// `thrust_flier.air.gust_on_seconds` and `gust_off_seconds`. `phase`
/// (seconds) puts vents out of step.
#[derive(Clone, Debug, Deserialize)]
struct VentEntry {
    col: i32,
    row: i32,
    #[serde(default)]
    on: f32,
    #[serde(default)]
    off: f32,
    #[serde(default)]
    phase: f32,
}

/// A gusting vent in a cavern.
#[derive(Clone, Debug, PartialEq)]
pub struct Gust {
    pub wind: Wind,
    /// Its tiles, (column, row).
    pub tiles: Vec<(i32, i32)>,
    /// Seconds blowing and resting; 0 for the tuning's.
    pub on: f32,
    pub off: f32,
    /// Seconds into its cycle; starts at the Stage file's `phase`.
    pub clock: f32,
    /// Whether it blows now.
    pub blowing: bool,
    /// Whether it sputters now, before a switch (for the streaks).
    pub sputter: bool,
}

/// Something placed in the cavern, at a tile position (fractions allowed;
/// `(col, row)` is the tile's top-left corner, so `(3.5, 7.5)` is a tile's
/// centre).
#[derive(Clone, Debug, Deserialize)]
pub struct CavernSpawn {
    pub kind: String,
    pub at: (f32, f32),
    #[serde(default)]
    pub params: ron::Map,
}

/// A Stage file as written.
#[derive(Clone, Debug, Deserialize)]
struct StageFile {
    rows: Vec<String>,
    pads: Vec<PadEntry>,
    /// The way through, as tile positions: the autopilot flies it, and the
    /// Stage checks time it.
    #[serde(default)]
    route: Vec<(f32, f32)>,
    /// Legs of the route, as (first point, last point), that leave the main
    /// way for a Miner or a Power-up.
    #[serde(default)]
    side_passages: Vec<(usize, usize)>,
    #[serde(default)]
    vents: Vec<VentEntry>,
    #[serde(default)]
    spawns: Vec<CavernSpawn>,
    /// The far rock sprite seen through the open air, if any.
    #[serde(default)]
    far: Option<String>,
}

/// A Pad in cavern space.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Pad {
    pub left: f32,
    pub right: f32,
    /// Height of the Pad's top surface.
    pub top: f32,
    pub kind: PadKind,
    pub miner: bool,
}

impl Pad {
    pub fn centre(&self) -> f32 {
        (self.left + self.right) / 2.0
    }

    /// Whether `x` is over the Pad's top.
    pub fn spans(&self, x: f32) -> bool {
        x >= self.left && x <= self.right
    }
}

/// What the Wren's hitbox touched.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Touch {
    /// Pointing out of the solid, toward the Wren.
    pub normal: Vec2,
    /// The Pad touched, if it was a Pad's top tile.
    pub pad: Option<usize>,
}

/// The Stage's cavern, parsed and ready to query.
#[derive(Resource, Clone, Debug)]
pub struct Cavern {
    rows: usize,
    tiles: Vec<Tile>,
    pub pads: Vec<Pad>,
    /// The route in cavern space.
    pub route: Vec<Vec2>,
    /// Route legs off the main way, as (first point, last point).
    pub side_passages: Vec<(usize, usize)>,
    pub spawns: Vec<CavernSpawn>,
    /// The vents that gust; the slice E air system switches them.
    pub gusts: Vec<Gust>,
    /// The far rock sprite behind the open air (`view.rs`), if any.
    pub far: Option<String>,
}

impl Cavern {
    pub fn parse(text: &str) -> Result<Self, String> {
        let file: StageFile = ron::from_str(text).map_err(|e| e.to_string())?;
        let rows = file.rows.len();
        if rows == 0 {
            return Err("a cavern needs rows".into());
        }
        let mut tiles = Vec::with_capacity(rows * COLS);
        for (r, row) in file.rows.iter().enumerate() {
            let chars: Vec<char> = row.chars().collect();
            if chars.len() != COLS {
                return Err(format!("row {r} is {} tiles wide, not {COLS}", chars.len()));
            }
            for (c, ch) in chars.into_iter().enumerate() {
                tiles.push(
                    Tile::from_char(ch)
                        .ok_or(format!("row {r}, column {c}: unknown tile {ch:?}"))?,
                );
            }
        }
        let mut cavern = Self {
            rows,
            tiles,
            pads: Vec::new(),
            route: Vec::new(),
            side_passages: file.side_passages,
            spawns: file.spawns,
            gusts: Vec::new(),
            far: file.far,
        };
        for entry in &file.pads {
            for c in entry.col..entry.col + PAD_TILES {
                if cavern.tile(c as i32, entry.row as i32) != Tile::Pad {
                    return Err(format!(
                        "Pad at column {}, row {}: needs {PAD_TILES} `=` tiles",
                        entry.col, entry.row
                    ));
                }
            }
            let corner = cavern.corner(entry.col as f32, entry.row as f32);
            cavern.pads.push(Pad {
                left: corner.x,
                right: corner.x + PAD_TILES as f32 * TILE,
                top: corner.y,
                kind: entry.kind,
                miner: entry.miner,
            });
        }
        for kind in [PadKind::Launch, PadKind::Exit] {
            if cavern.pads.iter().filter(|p| p.kind == kind).count() != 1 {
                return Err(format!("a cavern needs exactly one {kind:?} Pad"));
            }
        }
        for v in &file.vents {
            let Tile::Wind(wind) = cavern.tile(v.col, v.row) else {
                return Err(format!(
                    "vent at column {}, row {}: not a vent tile",
                    v.col, v.row
                ));
            };
            let tiles = cavern.vent_tiles(v.col, v.row, wind);
            if cavern
                .gusts
                .iter()
                .any(|g| g.tiles.contains(&(v.col, v.row)))
            {
                return Err(format!(
                    "vent at column {}, row {}: listed twice",
                    v.col, v.row
                ));
            }
            cavern.gusts.push(Gust {
                wind,
                tiles,
                on: v.on,
                off: v.off,
                clock: v.phase,
                blowing: true,
                sputter: false,
            });
        }
        cavern.route = file
            .route
            .iter()
            .map(|&(c, r)| cavern.corner(c, r))
            .collect();
        if let Some(&(a, b)) = cavern
            .side_passages
            .iter()
            .find(|&&(a, b)| a >= b || b >= cavern.route.len())
        {
            return Err(format!("side passage ({a}, {b}) is not a leg of the route"));
        }
        Ok(cavern)
    }

    /// The vent tiles blowing `wind` joined to (col, row), side by side.
    fn vent_tiles(&self, col: i32, row: i32, wind: Wind) -> Vec<(i32, i32)> {
        let mut seen = vec![(col, row)];
        let mut i = 0;
        while i < seen.len() {
            let (c, r) = seen[i];
            for n in [(c + 1, r), (c - 1, r), (c, r + 1), (c, r - 1)] {
                if self.tile(n.0, n.1) == Tile::Wind(wind) && !seen.contains(&n) {
                    seen.push(n);
                }
            }
            i += 1;
        }
        seen
    }

    /// Switches a gusting vent on or off.
    pub fn set_gust(&mut self, gust: usize, blowing: bool) {
        let g = &mut self.gusts[gust];
        if g.blowing == blowing {
            return;
        }
        g.blowing = blowing;
        let tile = if blowing {
            Tile::Wind(g.wind)
        } else {
            Tile::Calm(g.wind)
        };
        for &(c, r) in &g.tiles {
            self.tiles[r as usize * COLS + c as usize] = tile;
        }
    }

    pub fn rows(&self) -> usize {
        self.rows
    }

    /// The cavern's height in pixels.
    pub fn height(&self) -> f32 {
        self.rows as f32 * TILE
    }

    /// Cavern-space position of a tile position's top-left corner (tile
    /// positions count columns from the left and rows from the top).
    pub fn corner(&self, col: f32, row: f32) -> Vec2 {
        Vec2::new(-HALF_W + col * TILE, (self.rows as f32 - row) * TILE)
    }

    /// The tile at a column and row (from the top). Beyond the edges is rock.
    pub fn tile(&self, col: i32, row: i32) -> Tile {
        if col < 0 || row < 0 || col >= COLS as i32 || row >= self.rows as i32 {
            return Tile::Rock;
        }
        self.tiles[row as usize * COLS + col as usize]
    }

    /// The column and row of the tile holding a cavern-space point.
    pub fn tile_of(&self, p: Vec2) -> (i32, i32) {
        let col = ((p.x + HALF_W) / TILE).floor() as i32;
        let row = self.rows as i32 - 1 - (p.y / TILE).floor() as i32;
        (col, row)
    }

    pub fn tile_at(&self, p: Vec2) -> Tile {
        let (c, r) = self.tile_of(p);
        self.tile(c, r)
    }

    /// The tile's rectangle in cavern space: (min, max).
    fn rect(&self, col: i32, row: i32) -> (Vec2, Vec2) {
        let min = Vec2::new(
            -HALF_W + col as f32 * TILE,
            (self.rows as i32 - 1 - row) as f32 * TILE,
        );
        (min, min + Vec2::splat(TILE))
    }

    /// Which way the air pushes at a point, if it is in a vent.
    pub fn wind_at(&self, p: Vec2) -> Option<Wind> {
        match self.tile_at(p) {
            Tile::Wind(w) => Some(w),
            _ => None,
        }
    }

    /// The Pad whose top tiles include this tile, if any.
    pub fn pad_at_tile(&self, col: i32, row: i32) -> Option<usize> {
        let (min, max) = self.rect(col, row);
        self.pads
            .iter()
            .position(|p| min.x >= p.left - 0.5 && max.x <= p.right + 0.5 && max.y == p.top)
    }

    /// The deepest touch between a circle and solid tiles, if any.
    pub fn touch(&self, centre: Vec2, radius: f32) -> Option<Touch> {
        let (c0, r0) = self.tile_of(centre + Vec2::new(-radius, radius));
        let (c1, r1) = self.tile_of(centre + Vec2::new(radius, -radius));
        let mut best: Option<(f32, Touch)> = None;
        for row in r0..=r1 {
            for col in c0..=c1 {
                let tile = self.tile(col, row);
                if !tile.solid() {
                    continue;
                }
                let (min, max) = self.rect(col, row);
                let nearest = centre.clamp(min, max);
                let gap = centre - nearest;
                let dist = gap.length();
                if dist >= radius {
                    continue;
                }
                let normal = if dist > 1e-4 {
                    gap / dist
                } else {
                    // The centre is inside the tile: push out the nearest side.
                    let to = [
                        (centre.x - min.x, Vec2::NEG_X),
                        (max.x - centre.x, Vec2::X),
                        (centre.y - min.y, Vec2::NEG_Y),
                        (max.y - centre.y, Vec2::Y),
                    ];
                    to.iter().min_by(|a, b| a.0.total_cmp(&b.0)).unwrap().1
                };
                let depth = radius - dist;
                if best.is_none_or(|(d, _)| depth > d) {
                    let pad = (tile == Tile::Pad)
                        .then(|| self.pad_at_tile(col, row))
                        .flatten();
                    best = Some((depth, Touch { normal, pad }));
                }
            }
        }
        best.map(|(_, t)| t)
    }

    pub fn launch_pad(&self) -> usize {
        self.pads
            .iter()
            .position(|p| p.kind == PadKind::Launch)
            .expect("parse checks for a Launch Pad")
    }

    pub fn exit_pad(&self) -> usize {
        self.pads
            .iter()
            .position(|p| p.kind == PadKind::Exit)
            .expect("parse checks for an Exit Pad")
    }

    /// How far the Wren at height `y` has got from the Launch Pad toward the
    /// Exit Pad, 0 to 1 (Stage 1 climbs, Stage 2 descends).
    pub fn progress(&self, y: f32) -> f32 {
        let from = self.pads[self.launch_pad()].top;
        let to = self.pads[self.exit_pad()].top;
        if (to - from).abs() < 1.0 {
            return 0.0;
        }
        ((y - from) / (to - from)).clamp(0.0, 1.0)
    }

    /// The route's length in pixels, from the Launch Pad along the waypoints.
    pub fn route_length(&self) -> f32 {
        self.route.windows(2).map(|w| w[0].distance(w[1])).sum()
    }
}

/// The camera: the cavern height shown at the play area's centre.
#[derive(Resource, Clone, Copy, Debug, Default, PartialEq)]
pub struct CavernCamera(pub f32);

impl CavernCamera {
    pub fn to_screen(self, p: Vec2) -> Vec2 {
        Vec2::new(p.x, p.y - self.0 + PLAY_CENTER_Y)
    }

    pub fn to_cavern(self, p: Vec2) -> Vec2 {
        Vec2::new(p.x, p.y + self.0 - PLAY_CENTER_Y)
    }

    /// The camera height that keeps the view inside a cavern this tall.
    pub fn clamped(y: f32, height: f32) -> f32 {
        if height <= 2.0 * PLAY_HALF_H {
            return height / 2.0;
        }
        y.clamp(PLAY_HALF_H, height - PLAY_HALF_H)
    }

    /// Follows a target at height `y` moving at `vy`: keeps it within the
    /// dead zone of the centre, led by its speed.
    pub fn follow(self, y: f32, vy: f32, height: f32, t: &super::tuning::CameraTuning) -> Self {
        let lead = (vy * t.lead_seconds).clamp(-t.max_lead, t.max_lead);
        let aim = y + lead;
        let mut cam = self.0;
        if aim > cam + t.dead_zone {
            cam = aim - t.dead_zone;
        } else if aim < cam - t.dead_zone {
            cam = aim + t.dead_zone;
        }
        Self(Self::clamped(cam, height))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tiny() -> Cavern {
        let mut rows = vec!["#".repeat(COLS)];
        for _ in 0..6 {
            rows.push(format!("#{}#", ".".repeat(COLS - 2)));
        }
        rows.push(format!("#..===={}#", ".".repeat(COLS - 8)));
        rows.push(format!("#{}====..#", ".".repeat(COLS - 8)));
        rows.push("#".repeat(COLS));
        let file = format!(
            "(rows: {rows:?}, pads: [(col: 3, row: 7, kind: Exit), (col: 33, row: 8, kind: Launch)])"
        );
        Cavern::parse(&file).unwrap()
    }

    #[test]
    fn rows_count_from_the_top_and_heights_from_the_floor() {
        let c = tiny();
        assert_eq!(c.rows(), 10);
        assert_eq!(c.tile(0, 0), Tile::Rock);
        assert_eq!(c.tile(5, 7), Tile::Pad);
        // Row 7's top edge is 3 tiles up from the floor.
        let exit = c.pads[c.exit_pad()];
        assert_eq!(exit.top, 24.0);
        assert_eq!((exit.left, exit.right), (-136.0, -104.0));
        assert_eq!(c.tile_at(Vec2::new(-130.0, 20.0)), Tile::Pad);
        assert_eq!(c.tile_at(Vec2::new(-130.0, 30.0)), Tile::Air);
        assert_eq!(c.tile(-1, 3), Tile::Rock);
    }

    #[test]
    fn a_gusting_vent_is_its_joined_tiles_and_rests_as_still_air() {
        let mut rows = vec!["#".repeat(COLS)];
        rows.push(format!("#..^^.^{}#", ".".repeat(COLS - 8)));
        rows.push(format!("#..^^.^{}#", ".".repeat(COLS - 8)));
        rows.push(format!("#===={}#", ".".repeat(COLS - 6)));
        rows.push(format!("#{}====#", ".".repeat(COLS - 6)));
        rows.push("#".repeat(COLS));
        let file = format!(
            "(rows: {rows:?}, pads: [(col: 1, row: 3, kind: Exit), (col: 35, row: 4, kind: Launch)], \
             vents: [(col: 4, row: 2, off: 1.5)])"
        );
        let mut c = Cavern::parse(&file).unwrap();
        assert_eq!(c.gusts.len(), 1);
        let mut tiles = c.gusts[0].tiles.clone();
        tiles.sort();
        assert_eq!(tiles, [(3, 1), (3, 2), (4, 1), (4, 2)]);
        assert_eq!((c.gusts[0].on, c.gusts[0].off), (0.0, 1.5));
        let inside = c.corner(3.5, 1.5);
        assert_eq!(c.wind_at(inside), Some(Wind::Up));
        c.set_gust(0, false);
        assert_eq!(c.wind_at(inside), None);
        assert!(!c.tile_at(inside).solid());
        // The vent beside it, not joined, keeps blowing.
        assert_eq!(c.wind_at(c.corner(6.5, 1.5)), Some(Wind::Up));
        assert!(!c.gusts[0].tiles.contains(&(6, 1)));
        c.set_gust(0, true);
        assert_eq!(c.wind_at(inside), Some(Wind::Up));
        // A vent entry must name a vent tile.
        let bad = file.replace("col: 4, row: 2", "col: 5, row: 2");
        assert!(Cavern::parse(&bad).is_err());
    }

    #[test]
    fn a_pad_needs_four_pad_tiles_and_one_launch_and_exit() {
        let rows = vec![".".repeat(COLS); 3];
        let bad = format!("(rows: {rows:?}, pads: [(col: 0, row: 1)])");
        assert!(Cavern::parse(&bad).is_err());
    }

    #[test]
    fn touches_point_out_of_the_rock_and_name_the_pad() {
        let c = tiny();
        // Hanging over the Exit Pad's top, 3 px into it.
        let t = c.touch(Vec2::new(-120.0, 26.0), 5.0).unwrap();
        assert_eq!(t.normal, Vec2::Y);
        assert_eq!(t.pad, Some(c.exit_pad()));
        // Against the left wall.
        let t = c.touch(Vec2::new(-149.0, 50.0), 5.0).unwrap();
        assert_eq!(t.normal, Vec2::X);
        assert_eq!(t.pad, None);
        assert!(c.touch(Vec2::new(0.0, 50.0), 5.0).is_none());
    }

    #[test]
    fn the_camera_leads_and_stays_in_the_cavern() {
        let t = crate::cabinets::thrust_flier::tuning::CameraTuning::default();
        let cam = CavernCamera(400.0);
        // Inside the dead zone: no move.
        assert_eq!(cam.follow(420.0, 0.0, 2000.0, &t).0, 400.0);
        // Rising fast: led by 0.4 s of speed, capped at 56.
        assert_eq!(cam.follow(420.0, 200.0, 2000.0, &t).0, 436.0);
        // Never shows below the floor.
        assert_eq!(cam.follow(0.0, -100.0, 2000.0, &t).0, PLAY_HALF_H);
        assert_eq!(
            CavernCamera(200.0).to_cavern(CavernCamera(200.0).to_screen(Vec2::ONE)),
            Vec2::ONE
        );
    }
}
