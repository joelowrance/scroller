//! The road: a Stage file's sections, and the road's shape at any distance
//! (docs/cabinets/2-driver.md, "The road"). Plain data, so it tests alone.
//!
//! **Distance** is how far along the road, in pixels, from the start line.
//! **x** is screen x: the camera never moves sideways, so a point on the
//! road has the same x on screen as in the road.
//!
//! A Stage file looks like this:
//!
//! ```ron
//! (
//!     finish: 25000.0,
//!     relays: [5500.0, 10200.0],
//!     sections: [
//!         (length: 1200.0, lanes: 4, left: Sand, right: Open),
//!         (length: 900.0, lanes: 4, centre: -40.0, kind: Roadworks(lane: 0)),
//!         (length: 1600.0, kind: Fork(left: 2, right: 2, median: 32.0)),
//!         (length: 1000.0, lanes: 2, kind: Bridge),
//!     ],
//! )
//! ```
//!
//! Each section's lanes, median and edges hold from its start, except that
//! the road's width tapers to them over the first `min_taper` pixels, from
//! the previous section's. Its `centre` is where the centre line ends up by
//! the section's end, eased in with a smoothstep from where it was.

use serde::Deserialize;

/// Width of the sand strip between the asphalt and a [`Edge::Sand`] rail.
pub const SAND_WIDTH: f32 = 24.0;
/// The play area's half width: [`Edge::Open`] runs out to here.
pub const HALF_WIDTH: f32 = 160.0;
/// Cones stand this far apart along a closed lane.
pub const CONE_SPACING: f32 = 32.0;
/// Length of the diagonal run of cones that closes a lane.
pub const CONE_TAPER: f32 = 96.0;

/// What lies beyond the asphalt on one side.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Deserialize)]
pub enum Edge {
    /// A Steel rail right at the asphalt's edge.
    #[default]
    Rail,
    /// A strip of sand, then a rail.
    Sand,
    /// The Salt: sand out to the edge of the screen.
    Open,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Deserialize)]
pub enum Kind {
    #[default]
    Straight,
    /// The road splits round a railed median: `left` and `right` lanes.
    Fork { left: u32, right: u32, median: f32 },
    /// Rails on both sides and no sand, over a dark drop.
    Bridge,
    /// The lane `lane` (0 is the leftmost) is closed behind cones.
    Roadworks { lane: u32 },
}

#[derive(Clone, Debug, Deserialize)]
pub struct Section {
    pub length: f32,
    /// Lanes, when not a fork. A fork counts its branches' lanes.
    #[serde(default = "default_lanes")]
    pub lanes: u32,
    /// The centre line's x at the end of the section; the last one's if
    /// left out.
    #[serde(default)]
    pub centre: Option<f32>,
    #[serde(default)]
    pub left: Edge,
    #[serde(default)]
    pub right: Edge,
    #[serde(default)]
    pub kind: Kind,
}

fn default_lanes() -> u32 {
    3
}

/// A Stage file as written.
#[derive(Clone, Debug, Deserialize)]
pub struct RoadFile {
    pub finish: f32,
    #[serde(default)]
    pub relays: Vec<f32>,
    pub sections: Vec<Section>,
    /// Traffic, the Static and pickups, for the slices that place them.
    #[serde(default)]
    pub spawns: Vec<RoadSpawn>,
}

/// Something placed on the road: `kind` at `distance`, in `lane` (counted
/// from the left across the whole road, both branches of a fork included).
#[derive(Clone, Debug, PartialEq, Deserialize)]
pub struct RoadSpawn {
    pub at: f32,
    pub kind: String,
    #[serde(default)]
    pub lane: u32,
    #[serde(default)]
    pub params: ron::Map,
}

/// The road's width parameters, relative to its centre line: what tapers
/// from one section to the next.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Widths {
    /// Offset of the asphalt's left edge (negative).
    left: f32,
    /// Offset of the asphalt's right edge.
    right: f32,
    /// Half the median's width; 0 when the road doesn't fork.
    median: f32,
}

impl Widths {
    fn lerp(self, to: Widths, t: f32) -> Widths {
        let l = |a: f32, b: f32| a + (b - a) * t;
        Widths {
            left: l(self.left, to.left),
            right: l(self.right, to.right),
            median: l(self.median, to.median),
        }
    }
}

/// The road across, at one distance.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Profile {
    pub centre: f32,
    /// Screen x of the asphalt's outer edges.
    pub asphalt: (f32, f32),
    /// Screen x of the median's edges, when there is one.
    pub median: Option<(f32, f32)>,
    /// Screen x of the rails (or of the screen's edge, for open ground).
    pub rails: (f32, f32),
    pub edges: (Edge, Edge),
    pub bridge: bool,
}

impl Profile {
    /// Whether `x` is on sand (between the asphalt and a rail).
    pub fn on_sand(&self, x: f32) -> bool {
        x < self.asphalt.0 || x > self.asphalt.1
    }

    /// The asphalt as one or two spans (a fork has two).
    pub fn carriageways(&self) -> Vec<(f32, f32)> {
        match self.median {
            Some((m0, m1)) if m1 - m0 > 0.5 => {
                vec![(self.asphalt.0, m0), (m1, self.asphalt.1)]
            }
            _ => vec![self.asphalt],
        }
    }
}

/// A Stage's road, ready to ask about (a Resource while a Stage plays).
#[derive(Clone, Debug, bevy::prelude::Resource)]
pub struct Road {
    pub finish: f32,
    pub relays: Vec<f32>,
    /// Read by the slices that add traffic, the Static and pickups (#206).
    #[allow(dead_code)]
    pub spawns: Vec<RoadSpawn>,
    sections: Vec<Placed>,
    lane_width: f32,
    taper: f32,
}

#[derive(Clone, Debug)]
struct Placed {
    start: f32,
    section: Section,
    widths: Widths,
    /// The previous section's, which this one tapers from.
    from: Widths,
    centre_from: f32,
    centre_to: f32,
}

/// A cone: where it stands.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ConeSpot {
    pub distance: f32,
    pub x: f32,
}

impl Road {
    pub fn parse(text: &str, lane_width: f32, taper: f32) -> Result<Self, String> {
        // `centre: 40.0` rather than `centre: Some(40.0)`.
        let options = ron::Options::default()
            .with_default_extension(ron::extensions::Extensions::IMPLICIT_SOME);
        let file: RoadFile = options.from_str(text).map_err(|e| e.to_string())?;
        Self::build(file, lane_width, taper)
    }

    pub fn build(file: RoadFile, lane_width: f32, taper: f32) -> Result<Self, String> {
        if file.sections.is_empty() {
            return Err("a road needs at least one section".into());
        }
        let mut sections = Vec::with_capacity(file.sections.len());
        let mut start = 0.0;
        let mut centre = 0.0;
        let mut previous: Option<Widths> = None;
        for (i, section) in file.sections.into_iter().enumerate() {
            if section.length <= 0.0 {
                return Err(format!("section {i} has no length"));
            }
            let widths = widths_of(&section, lane_width)?;
            if let Kind::Roadworks { lane } = section.kind
                && lane >= section.lanes
            {
                return Err(format!(
                    "section {i} closes lane {lane} of {}",
                    section.lanes
                ));
            }
            let centre_to = section.centre.unwrap_or(centre);
            let length = section.length;
            sections.push(Placed {
                start,
                widths,
                from: previous.unwrap_or(widths),
                centre_from: centre,
                centre_to,
                section,
            });
            previous = Some(widths);
            centre = centre_to;
            start += length;
        }
        if file.finish > start {
            return Err(format!(
                "the finish ({}) is past the road's end ({start})",
                file.finish
            ));
        }
        let mut relays = file.relays;
        relays.sort_by(f32::total_cmp);
        let mut spawns = file.spawns;
        spawns.sort_by(|a, b| a.at.total_cmp(&b.at));
        let road = Self {
            finish: file.finish,
            relays,
            spawns,
            sections,
            lane_width,
            taper,
        };
        road.check_snarls()?;
        Ok(road)
    }

    /// Each Snarl is one to three lanes, stays on the road, and always
    /// leaves at least one lane open.
    fn check_snarls(&self) -> Result<(), String> {
        for spawn in self.spawns.iter().filter(|s| s.kind == "snarl") {
            let lanes = super::hazards::param(spawn, "lanes", 1.0);
            let road_lanes = self.section_at(spawn.at).lanes;
            if !(1.0..=3.0).contains(&lanes) || lanes.fract() != 0.0 {
                return Err(format!("the Snarl at {} is {lanes} lanes", spawn.at));
            }
            let lanes = lanes as u32;
            if spawn.lane + lanes > road_lanes || lanes >= road_lanes {
                return Err(format!(
                    "the Snarl at {} (lanes {}..{}) leaves no lane open of {road_lanes}",
                    spawn.at,
                    spawn.lane,
                    spawn.lane + lanes
                ));
            }
        }
        Ok(())
    }

    fn placed_at(&self, distance: f32) -> &Placed {
        let i = self
            .sections
            .partition_point(|p| p.start <= distance)
            .saturating_sub(1);
        &self.sections[i]
    }

    /// The section a distance falls in.
    pub fn section_at(&self, distance: f32) -> &Section {
        &self.placed_at(distance).section
    }

    /// The road's centre line at a distance.
    pub fn centre(&self, distance: f32) -> f32 {
        let p = self.placed_at(distance);
        let t = ((distance - p.start) / p.section.length).clamp(0.0, 1.0);
        p.centre_from + (p.centre_to - p.centre_from) * smoothstep(t)
    }

    /// The road across, at a distance.
    pub fn profile(&self, distance: f32) -> Profile {
        let p = self.placed_at(distance);
        let into = (distance - p.start).max(0.0);
        let t = if self.taper > 0.0 {
            smoothstep((into / self.taper).min(1.0))
        } else {
            1.0
        };
        let w = p.from.lerp(p.widths, t);
        let centre = self.centre(distance);
        let asphalt = (centre + w.left, centre + w.right);
        let median = (w.median > 0.0).then_some((centre - w.median, centre + w.median));
        let bridge = p.section.kind == Kind::Bridge;
        let (le, re) = if bridge {
            (Edge::Rail, Edge::Rail)
        } else {
            (p.section.left, p.section.right)
        };
        let rail = |edge: Edge, at: f32, out: f32| match edge {
            Edge::Rail => at,
            Edge::Sand => at + out * SAND_WIDTH,
            Edge::Open => out * HALF_WIDTH,
        };
        Profile {
            centre,
            asphalt,
            median,
            rails: (
                rail(le, asphalt.0, -1.0).max(-HALF_WIDTH),
                rail(re, asphalt.1, 1.0).min(HALF_WIDTH),
            ),
            edges: (le, re),
            bridge,
        }
    }

    /// Screen x of the middle of `lane` at a distance, counting lanes from
    /// the left across both branches of a fork.
    pub fn lane_x(&self, distance: f32, lane: u32) -> f32 {
        let profile = self.profile(distance);
        let mut lane = lane as f32;
        for (a, b) in profile.carriageways() {
            let count = ((b - a) / self.lane_width).round().max(1.0);
            if lane < count {
                return a + (lane + 0.5) * (b - a) / count;
            }
            lane -= count;
        }
        let (a, b) = profile.asphalt;
        (a + b) / 2.0
    }

    /// The lanes of the carriageway `lane` is in at a distance, first and
    /// last: all of them, or one branch of a fork. Traffic changes lanes
    /// only within them.
    pub fn branch_lanes(&self, distance: f32, lane: u32) -> (u32, u32) {
        let mut first = 0;
        let ways = self.profile(distance).carriageways();
        let last_way = ways.len() - 1;
        for (i, (a, b)) in ways.into_iter().enumerate() {
            let count = ((b - a) / self.lane_width).round().max(1.0) as u32;
            if lane < first + count || i == last_way {
                return (first, first + count - 1);
            }
            first += count;
        }
        (0, 0)
    }

    pub fn lane_width(&self) -> f32 {
        self.lane_width
    }

    /// Lanes at a distance (once any taper is over).
    pub fn lanes(&self, distance: f32) -> u32 {
        self.section_at(distance).lanes
    }

    /// Where the Kestrel reappears after a Relay: the middle lane of the
    /// road (of the left branch, in a fork).
    pub fn middle_lane_x(&self, distance: f32) -> f32 {
        let lanes = match self.section_at(distance).kind {
            Kind::Fork { left, .. } => left,
            _ => self.lanes(distance),
        };
        self.lane_x(distance, lanes / 2)
    }

    /// Every cone: a diagonal run across the closed lane at the start of
    /// each roadworks section, then a line along the lane's inner side.
    pub fn cones(&self) -> Vec<ConeSpot> {
        let mut cones = Vec::new();
        for p in &self.sections {
            let Kind::Roadworks { lane } = p.section.kind else {
                continue;
            };
            let lanes = p.section.lanes;
            // The closed lane's side that faces the open lanes.
            let inner = if lane < lanes / 2 { lane + 1 } else { lane };
            let outer = if lane < lanes / 2 { lane } else { lane + 1 };
            let edge = |d: f32, boundary: u32| {
                let (a, b) = self.profile(d).asphalt;
                a + (b - a) * boundary as f32 / lanes as f32
            };
            let start = p.start + self.taper;
            let end = p.start + p.section.length;
            let mut d = start;
            while d < end {
                let t = ((d - start) / CONE_TAPER).min(1.0);
                let x = edge(d, outer) + (edge(d, inner) - edge(d, outer)) * t;
                cones.push(ConeSpot { distance: d, x });
                d += CONE_SPACING;
            }
        }
        cones
    }

    /// Where each fork's median comes to its point: the fork section's start.
    pub fn fork_points(&self) -> Vec<f32> {
        self.sections
            .iter()
            .filter(|p| matches!(p.section.kind, Kind::Fork { .. }))
            .map(|p| p.start)
            .collect()
    }

    /// Each roadworks closure: where its cones start, the closed lane and
    /// the lanes across.
    pub fn closures(&self) -> Vec<(f32, u32, u32)> {
        self.sections
            .iter()
            .filter_map(|p| match p.section.kind {
                Kind::Roadworks { lane } => Some((p.start + self.taper, lane, p.section.lanes)),
                _ => None,
            })
            .collect()
    }

    /// The steepest the centre line gets: sideways pixels per pixel along.
    #[cfg(test)]
    pub fn max_slope(&self) -> f32 {
        // A smoothstep's steepest is 1.5 times its average.
        self.sections
            .iter()
            .map(|p| 1.5 * (p.centre_to - p.centre_from).abs() / p.section.length)
            .fold(0.0, f32::max)
    }
}

fn widths_of(section: &Section, lane_width: f32) -> Result<Widths, String> {
    Ok(match section.kind {
        Kind::Fork {
            left,
            right,
            median,
        } => {
            if left == 0 || right == 0 || median <= 0.0 {
                return Err("a fork needs lanes on both sides and a median".into());
            }
            let half = median / 2.0;
            Widths {
                left: -(half + left as f32 * lane_width),
                right: half + right as f32 * lane_width,
                median: half,
            }
        }
        _ => {
            if section.lanes < 2 {
                return Err("a road has at least two lanes".into());
            }
            let half = section.lanes as f32 * lane_width / 2.0;
            Widths {
                left: -half,
                right: half,
                median: 0.0,
            }
        }
    })
}

fn smoothstep(t: f32) -> f32 {
    t * t * (3.0 - 2.0 * t)
}

#[cfg(test)]
mod tests {
    use super::*;

    const LANE: f32 = 24.0;
    const TAPER: f32 = 160.0;

    fn road(text: &str) -> Road {
        Road::parse(text, LANE, TAPER).unwrap()
    }

    #[test]
    fn a_straight_road_is_its_lanes_wide_round_the_centre() {
        let r = road("(finish: 500.0, sections: [(length: 1000.0, lanes: 4)])");
        let p = r.profile(300.0);
        assert_eq!(p.asphalt, (-48.0, 48.0));
        assert_eq!(p.rails, (-48.0, 48.0));
        assert_eq!(p.median, None);
        assert_eq!(r.lane_x(300.0, 0), -36.0);
        assert_eq!(r.lane_x(300.0, 3), 36.0);
    }

    #[test]
    fn sand_puts_the_rail_further_out_and_open_ground_runs_to_the_screen_edge() {
        let r = road(
            "(finish: 500.0, sections: [(length: 1000.0, lanes: 2, left: Sand, right: Open)])",
        );
        let p = r.profile(10.0);
        assert_eq!(p.rails, (-24.0 - SAND_WIDTH, HALF_WIDTH));
        assert!(p.on_sand(-30.0));
        assert!(!p.on_sand(0.0));
    }

    #[test]
    fn the_centre_eases_to_its_new_place_over_the_section() {
        let r = road(
            "(finish: 500.0, sections: [(length: 400.0, lanes: 3), (length: 400.0, lanes: 3, centre: 40.0)])",
        );
        assert_eq!(r.centre(399.0), 0.0);
        assert!((r.centre(600.0) - 20.0).abs() < 0.01);
        assert_eq!(r.centre(800.0), 40.0);
        assert!((r.max_slope() - 0.15).abs() < 1e-6);
    }

    #[test]
    fn a_change_of_lanes_tapers_over_the_taper_length() {
        let r = road(
            "(finish: 500.0, sections: [(length: 400.0, lanes: 4), (length: 400.0, lanes: 2)])",
        );
        assert_eq!(r.profile(400.0).asphalt, (-48.0, 48.0));
        let half_way = r.profile(480.0).asphalt;
        assert!((half_way.1 - 36.0).abs() < 0.01, "{half_way:?}");
        assert_eq!(r.profile(400.0 + TAPER).asphalt, (-24.0, 24.0));
    }

    #[test]
    fn a_fork_opens_a_median_from_a_point() {
        let r = road(
            "(finish: 500.0, sections: [(length: 400.0, lanes: 4), (length: 800.0, kind: Fork(left: 2, right: 2, median: 32.0))])",
        );
        let nose = r.profile(400.0);
        assert_eq!(nose.median, None);
        let open = r.profile(400.0 + TAPER);
        assert_eq!(open.median, Some((-16.0, 16.0)));
        assert_eq!(open.carriageways(), vec![(-64.0, -16.0), (16.0, 64.0)]);
        assert_eq!(r.lane_x(700.0, 0), -52.0);
        assert_eq!(r.lane_x(700.0, 3), 52.0);
        assert_eq!(r.middle_lane_x(700.0), -28.0);
    }

    #[test]
    fn a_bridge_has_rails_both_sides_whatever_its_edges_say() {
        let r = road(
            "(finish: 500.0, sections: [(length: 600.0, lanes: 2, left: Open, right: Sand, kind: Bridge)])",
        );
        let p = r.profile(100.0);
        assert!(p.bridge);
        assert_eq!(p.rails, (-24.0, 24.0));
    }

    #[test]
    fn roadworks_close_their_lane_with_a_diagonal_then_a_line_of_cones() {
        let r = road(
            "(finish: 500.0, sections: [(length: 200.0, lanes: 3), (length: 800.0, lanes: 3, kind: Roadworks(lane: 0))])",
        );
        let cones = r.cones();
        let first = cones[0];
        assert_eq!(first.distance, 200.0 + TAPER);
        assert!((first.x - -36.0).abs() < 0.01, "starts at the outer edge");
        let last = cones.last().unwrap();
        assert!((last.x - -12.0).abs() < 0.01, "ends on the inner edge");
        assert!(cones.iter().all(|c| c.distance < 1000.0));
    }

    #[test]
    fn a_fork_has_two_sets_of_lanes_to_change_between() {
        let r = road(
            "(finish: 500.0, sections: [(length: 400.0, lanes: 4), (length: 800.0, kind: Fork(left: 2, right: 3, median: 32.0))])",
        );
        assert_eq!(r.branch_lanes(100.0, 3), (0, 3));
        assert_eq!(r.branch_lanes(800.0, 1), (0, 1));
        assert_eq!(r.branch_lanes(800.0, 2), (2, 4));
    }

    #[test]
    fn forks_and_closures_are_listed_where_they_start() {
        let r = road(
            "(finish: 500.0, sections: [(length: 400.0, lanes: 4), (length: 800.0, kind: Fork(left: 2, right: 2, median: 32.0)), (length: 600.0, lanes: 3, kind: Roadworks(lane: 2))])",
        );
        assert_eq!(r.fork_points(), vec![400.0]);
        assert_eq!(r.closures(), vec![(1200.0 + TAPER, 2, 3)]);
    }

    #[test]
    fn bad_roads_are_refused() {
        assert!(Road::parse("(finish: 10.0, sections: [])", LANE, TAPER).is_err());
        assert!(
            Road::parse(
                "(finish: 10.0, sections: [(length: 100.0, lanes: 1)])",
                LANE,
                TAPER
            )
            .is_err()
        );
        assert!(Road::parse("(finish: 900.0, sections: [(length: 100.0)])", LANE, TAPER).is_err());
        assert!(
            Road::parse(
                "(finish: 10.0, sections: [(length: 100.0, lanes: 2, kind: Roadworks(lane: 2))])",
                LANE,
                TAPER
            )
            .is_err()
        );
    }

    #[test]
    fn a_snarl_must_fit_the_road_and_leave_a_lane_open() {
        let road = |spawn: &str| {
            Road::parse(
                &format!(
                    "(finish: 10.0, sections: [(length: 100.0, lanes: 3)], spawns: [{spawn}])"
                ),
                LANE,
                TAPER,
            )
        };
        assert!(road(r#"(at: 50.0, kind: "snarl", lane: 0, params: {"lanes": 2})"#).is_ok());
        assert!(road(r#"(at: 50.0, kind: "snarl", lane: 1, params: {"lanes": 2})"#).is_ok());
        // Past the rail, the whole road, and a lane count out of range.
        assert!(road(r#"(at: 50.0, kind: "snarl", lane: 2, params: {"lanes": 2})"#).is_err());
        assert!(road(r#"(at: 50.0, kind: "snarl", lane: 0, params: {"lanes": 3})"#).is_err());
        assert!(road(r#"(at: 50.0, kind: "snarl", lane: 0, params: {"lanes": 0})"#).is_err());
    }
}
