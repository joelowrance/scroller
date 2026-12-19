//! The autopilot (`docs/cabinets/2-maze.md`, "Attract Mode demo and
//! Practice"), for `?autopilot`, the Stage checks and the demo. Plain data:
//! [`plan`] reads the maze, the Hero and the hunters, and says which way to
//! press. Its numbers are the autopilot's own, not the game's, so they live
//! here rather than in tuning, as in the other Cabinets' autopilots.
//!
//! **Where the hunters can be.** Each dangerous hunter gets a map of the
//! soonest it could be in every cell: by path at its speed, never turning
//! straight back, after any wait (a hunter in the Coil's doorway, or about
//! to step into it). Warden is walked along its beat, its charge lane is
//! timed at the charge speed, and its lines of sight are marked.
//!
//! **Where the Hero can go.** A search walks out from the Hero at its run
//! speed, through cells it reaches with time to spare before every hunter.
//! A cell also needs a way out: some end of its corridor still clear by the
//! time the Hero would get there. Cells near a hunter cost more.
//!
//! **What it goes for**, in order: the cheapest Node; and failing that, the
//! cell with the most time to spare.
//!
//! **Checking the route.** The best few goals, on ahead or turning round,
//! are each played out: the real [`Pack`] runs forward while the Hero
//! follows the route, and a touch within [`VETO_SECONDS`] rules it out.
//! From there a search tries every way on, junction by junction, still
//! playing the hunters, and the route stands only if one keeps clear until
//! [`ESCAPE_SECONDS`]. With no route standing, it runs whichever way that
//! search says lasts longest. A turn round is held until the Hero has run
//! through the cell it turned for, so it never dithers.
//!
//! **Firing.** Whenever the Arc is ready and a hunter is in its reach
//! along any open way from the Hero's tile, it fires that way (the way
//! that kills most). Warden only counts while it flares or charges, or
//! within [`WARDEN_SHOOT_TILES`]: walking its beat far off, it is no
//! threat worth the recharge. The play-outs fire it too, by the same rule
//! as its charge allows, so a hunter it can shoot on the way is less of a
//! threat than one it can't (#257 slice C: at MELTDOWN the chasers are as
//! fast as the Hero, and only the Arc gets it to a Node they guard).
//!
//! When no Node passes the search's rules (one in a dead end, say), the
//! nearest it can reach first are tried after the others, for the play-out
//! to judge.

use std::cmp::Ordering;
use std::collections::{BinaryHeap, VecDeque};

use bevy::math::{IVec2, Vec2};

use super::arc;
use super::grid::{COLS, HunterKind, Maze, Mover, ROWS, STEPS, TILE, cell_center, in_bounds};
use super::hunters::{Doing, HeroSeen, Hunter, HunterMode, Pack, walk_speed};
use super::runner::Runner;
use super::tuning::MazeTuning;

/// Seconds the Hero must reach a cell ahead of every hunter.
const SPARE: f32 = 0.5;
/// Extra seconds a way out must be clear by, per tile to it: the further
/// ahead, the less sure the guess of where the hunters will be.
const EXIT_SPARE_PER_TILE: f32 = 0.05;
/// Within this many seconds of a hunter a cell costs more.
const CROWD: f32 = 2.0;
/// Extra cost (in tiles) per second of crowding.
const CROWD_COST: f32 = 3.0;
/// Extra seconds to be clear of a Warden's charge lane by. Its charge is
/// nearly twice the Hero's speed (#257), so the Hero has to be well clear.
const LANE_SPARE: f32 = 0.9;
/// Extra cost of crossing a Warden's line.
const LINE_COST: f32 = 2.0;
/// And of running along one: it charges faster than the Hero runs, so only
/// when the play-out says the charge can't catch it.
const ALONG_LINE_COST: f32 = 4.0;
/// How far ahead (seconds) a route is played out, at least.
const ROUTE_SECONDS: f32 = 1.2;
/// And at most (past the goal, to the next junction).
const ROUTE_MAX_SECONDS: f32 = 3.0;
/// Trouble within this many seconds vetoes a route.
const VETO_SECONDS: f32 = 1.2;
/// After the veto, some way on must keep clear of the hunters until this
/// many seconds from now.
const ESCAPE_SECONDS: f32 = 8.0;
/// The sim steps that search for a way on may take, per route.
const ESCAPE_BUDGET: u32 = 3000;
/// The step of that play-out.
const SIM_STEP: f32 = 1.0 / 20.0;
/// Routes tried a frame, at most.
const MAX_TRIES: usize = 6;
/// Warden walking its beat is only worth a shot this close, in tiles.
const WARDEN_SHOOT_TILES: i32 = 4;
/// How much cheaper (in tiles) a goal behind must be to turn round for it.
const REVERSE_COST: f32 = 6.0;
/// A hunter released within this many seconds counts from the Coil door.
const SOON_SECONDS: f32 = 1.5;

/// The kinds of goal, best first: a Node, a Node only the play-out can
/// vouch for (see [`plan`]), and the cell with most time to spare.
const RANK_NODE: u8 = 0;
const RANK_NODE_RISKY: u8 = 1;
const RANK_FAR: u8 = 2;

/// What the autopilot presses this frame.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Plan {
    pub wish: IVec2,
    /// Fire the Arc this way this frame.
    pub fire: Option<IVec2>,
    /// It turned round, heading back to this cell: keep it in
    /// [`View::committed`] so it doesn't turn again before getting there.
    pub turned_to: Option<IVec2>,
}

/// Everything the autopilot looks at.
pub struct View<'a> {
    pub maze: &'a Maze,
    pub runner: &'a Runner,
    /// The maze's hunters (with their clock), if any.
    pub pack: Option<&'a Pack>,
    /// The Arc as the Hero has it, if it has one.
    pub arc: Option<ArcSeen>,
    /// The cell it last turned round to head for (from [`Plan::turned_to`]).
    pub committed: Option<IVec2>,
    pub hero_speed: f32,
    /// Seconds its presses land late ([`Handicap`]): added to every margin,
    /// as a slow player keeps further from the hunters. 0 for the demo.
    pub lag: f32,
    pub t: &'a MazeTuning,
}

/// The Arc, as the autopilot sees it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ArcSeen {
    /// Its reach, in tiles.
    pub range: u32,
    /// Seconds until it is ready (0 when it is).
    pub left: f32,
    /// Seconds a recharge takes.
    pub full: f32,
}

impl View<'_> {
    fn hunters(&self) -> &[Hunter] {
        self.pack.map_or(&[], |p| &p.hunters)
    }

    /// The pack's clock: seconds since the first move (release clocks).
    fn clock(&self) -> f32 {
        self.pack.map_or(0.0, |p| p.clock)
    }

    /// The pack's Pressure step, which sets the hunters' speeds.
    fn pack_step(&self) -> usize {
        self.pack.map_or(0, |p| p.step)
    }
}

fn index(cell: IVec2) -> usize {
    (cell.y * COLS + cell.x) as usize
}

const CELLS: usize = (COLS * ROWS) as usize;

/// The soonest (in seconds) anything dangerous can be in each cell.
struct Danger {
    soonest: Vec<f32>,
    /// Cells along a Warden's line of sight, by the line's axis.
    lines: Vec<Option<IVec2>>,
}

impl Danger {
    fn at(&self, cell: IVec2) -> f32 {
        if in_bounds(cell) {
            self.soonest[index(cell)]
        } else {
            0.0
        }
    }
}

/// Steps from `from` to every cell for `who`, with the maze as it is now,
/// never first stepping `not` (a hunter doesn't turn straight back).
fn distances_from(maze: &Maze, from: IVec2, who: Mover, not: Option<IVec2>) -> Vec<Option<u32>> {
    let mut dist = vec![None; CELLS];
    if !in_bounds(from) {
        return dist;
    }
    dist[index(from)] = Some(0);
    let mut queue = VecDeque::from([from]);
    while let Some(at) = queue.pop_front() {
        let d = dist[index(at)].expect("queued cells have a distance");
        for step in STEPS {
            if at == from && Some(step) == not {
                continue;
            }
            let to = at + step;
            if in_bounds(to) && dist[index(to)].is_none() && maze.can_step(at, step, who) {
                dist[index(to)] = Some(d + 1);
                queue.push_back(to);
            }
        }
    }
    dist
}

/// A dangerous hunter: the cell it moves on from, the seconds before it
/// does, its speed, and the way it won't turn (straight back).
struct Threat {
    from: IVec2,
    wait: f32,
    speed: f32,
    not: Option<IVec2>,
}

/// The threat a hunter poses, or `None` if it is harmless for now.
fn threat(v: &View, h: &Hunter) -> Option<Threat> {
    let t = v.t;
    let speed = walk_speed(t, h.kind, v.pack_step());
    let tile = TILE / speed;
    let back = (h.heading != IVec2::ZERO).then_some(-h.heading);
    let moving = |wait_cap: f32| match h.target {
        Some(to) => Threat {
            from: to,
            wait: ((1.0 - h.progress) * tile).min(wait_cap),
            speed,
            not: back,
        },
        None => Threat {
            from: h.cell,
            wait: 0.0,
            speed,
            not: back,
        },
    };
    let at = |from: IVec2, wait: f32| Threat {
        from,
        wait,
        speed,
        not: None,
    };
    match h.mode() {
        HunterMode::Out => Some(moving(f32::INFINITY)),
        HunterMode::InCoil => match h.doing {
            Doing::Door { left } => Some(at(v.maze.coil_door, left)),
            Doing::Wait if h.release_seconds - v.clock() < SOON_SECONDS => Some(at(
                v.maze.coil_door,
                (h.release_seconds - v.clock()).max(0.0) + t.hunters.door_seconds,
            )),
            _ => None,
        },
        HunterMode::Killed => match h.doing {
            Doing::Reform { left } if left < SOON_SECONDS => {
                Some(at(v.maze.coil_door, left + t.hunters.door_seconds))
            }
            _ => None,
        },
        HunterMode::Spent => None,
    }
}

fn danger(v: &View) -> Danger {
    let mut soonest = vec![f32::INFINITY; CELLS];
    let mut lines = vec![None; CELLS];
    for (i, h) in v.hunters().iter().enumerate() {
        // A Warden asleep on its beat is only where it stands.
        if v.pack.is_some_and(|p| p.asleep(i, v.maze)) {
            let at = index(h.cell);
            soonest[at] = 0.0;
            continue;
        }
        // Warden's charge: its lane is deadly, and its lines are risky.
        if h.kind == HunterKind::Warden && h.mode() == HunterMode::Out {
            match h.doing {
                Doing::Flare { way, .. } | Doing::Charge { way } => {
                    // Down its lane at the charge speed, after the flare.
                    let (mut at, mut when) = match h.doing {
                        Doing::Flare { left, .. } => (h.cell, left),
                        _ => (
                            h.cell,
                            -h.progress * TILE / super::hunters::charge_speed(v.t),
                        ),
                    };
                    while v.maze.can_step(at, way, Mover::Hunter) {
                        at += way;
                        when += TILE / super::hunters::charge_speed(v.t);
                        // The Hero has to be across the lane, not just in
                        // it, before the charge comes through.
                        let i = index(at);
                        soonest[i] = soonest[i].min((when - LANE_SPARE).max(0.0));
                    }
                }
                Doing::Walk if v.clock() + 0.5 >= v.t.warden.start_grace_seconds => {
                    let from = [Some(h.cell), h.target];
                    for (way, start) in STEPS.into_iter().flat_map(|w| from.map(|f| (w, f))) {
                        let Some(mut at) = start else { continue };
                        for _ in 0..v.t.warden.sight_tiles {
                            if !v.maze.can_step(at, way, Mover::Hunter) {
                                break;
                            }
                            at += way;
                            lines[index(at)] = Some(way.abs());
                        }
                    }
                }
                _ => {}
            }
        }
        let Some(th) = threat(v, h) else {
            continue;
        };
        let mark = |soonest: &mut Vec<f32>, dist: &[Option<u32>], wait: f32| {
            for (i, d) in dist.iter().enumerate() {
                if let Some(d) = d {
                    soonest[i] = soonest[i].min(wait + *d as f32 * TILE / th.speed);
                }
            }
        };
        // Warden walking its beat never chases: it is where its beat takes
        // it, when. (Its charges are for the play-out, which runs it.)
        if h.kind == HunterKind::Warden
            && h.mode() == HunterMode::Out
            && h.doing == Doing::Walk
            && let Some(k) = v.maze.beat.iter().position(|&c| c == th.from)
        {
            let beat = &v.maze.beat;
            for j in 0..beat.len() * 2 {
                let i = index(beat[(k + j) % beat.len()]);
                soonest[i] = soonest[i].min(th.wait + j as f32 * TILE / th.speed);
            }
            continue;
        }
        mark(
            &mut soonest,
            &distances_from(v.maze, th.from, Mover::Hunter, th.not),
            th.wait,
        );
    }
    Danger { soonest, lines }
}

/// For every cell, the ways out of the corridor it is in: the junctions at
/// its ends and the steps to each (a junction is its own way out; a dead
/// end has none).
fn exits(maze: &Maze) -> Vec<Vec<(IVec2, u32)>> {
    let ways = |c: IVec2| -> Vec<IVec2> {
        STEPS
            .into_iter()
            .filter(|&s| maze.can_step(c, s, Mover::Hero))
            .collect()
    };
    let is_out = |c: IVec2| ways(c).len() > 2;
    let mut all = vec![Vec::new(); CELLS];
    for cell in super::grid::cells().filter(|&c| maze.is_floorish(c)) {
        if is_out(cell) {
            all[index(cell)] = vec![(cell, 0)];
            continue;
        }
        for first in ways(cell) {
            let (mut at, mut came, mut k) = (cell + first, first, 1);
            loop {
                if is_out(at) {
                    all[index(cell)].push((at, k));
                    break;
                }
                let on: Vec<IVec2> = ways(at).into_iter().filter(|&s| s != -came).collect();
                if on.len() != 1 || at == cell || k > 40 {
                    break;
                }
                came = on[0];
                at += came;
                k += 1;
            }
        }
    }
    all
}

/// The cell the Hero's centre is nearest (where the hunters see it).
fn hero_cell(r: &Runner) -> IVec2 {
    match r.target {
        Some(to) if r.progress >= 0.5 => to,
        _ => r.cell,
    }
}

#[derive(Clone, Copy, PartialEq)]
struct Entry {
    cost: f32,
    cell: IVec2,
}

impl Eq for Entry {}

impl Ord for Entry {
    fn cmp(&self, other: &Self) -> Ordering {
        other
            .cost
            .total_cmp(&self.cost)
            .then_with(|| (other.cell.y, other.cell.x).cmp(&(self.cell.y, self.cell.x)))
    }
}

impl PartialOrd for Entry {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

/// Where the Hero's search starts: a cell it reaches `when` seconds from
/// now at `cost`, never first stepping `not`. `back` marks the seed behind
/// a running Hero (reaching anything from it means turning round).
struct Seed {
    cell: IVec2,
    when: f32,
    cost: f32,
    not: Option<IVec2>,
    back: bool,
}

/// The Hero's search: for every cell reached in time, its cost, arrival
/// time, the first step out of its seed, and whether that seed was behind.
struct Search {
    cost: Vec<f32>,
    when: Vec<f32>,
    first: Vec<IVec2>,
    back: Vec<bool>,
    /// The cell each was reached from (`None` for a seed).
    prev: Vec<Option<IVec2>>,
}

impl Search {
    fn reached(&self, cell: IVec2) -> bool {
        in_bounds(cell) && self.cost[index(cell)].is_finite()
    }
}

/// Searches out from the seeds through the cells the Hero reaches with
/// time to spare.
fn search(v: &View, d: &Danger, seeds: &[Seed], strict: bool) -> Search {
    let tile = TILE / v.hero_speed;
    let exits = exits(v.maze);
    // From `to`, reached at `when`, some way out is still clear in time.
    let way_out = |to: IVec2, when: f32| {
        let ways = &exits[index(to)];
        // No junction anywhere this way (a lone corridor): only safe if no
        // hunter can get there at all.
        if ways.is_empty() {
            return d.at(to).is_infinite();
        }
        ways.iter().any(|&(j, k)| {
            d.at(j) - (when + k as f32 * tile) > SPARE + v.lag + EXIT_SPARE_PER_TILE * k as f32
        })
    };
    let mut s = Search {
        cost: vec![f32::INFINITY; CELLS],
        when: vec![f32::INFINITY; CELLS],
        first: vec![IVec2::ZERO; CELLS],
        back: vec![false; CELLS],
        prev: vec![None; CELLS],
    };
    let mut heap = BinaryHeap::new();
    for seed in seeds {
        let i = index(seed.cell);
        if !in_bounds(seed.cell) || d.at(seed.cell) <= seed.when + (SPARE + v.lag) * 0.5 {
            continue;
        }
        if seed.cost < s.cost[i] {
            s.cost[i] = seed.cost;
            s.when[i] = seed.when;
            s.back[i] = seed.back;
            s.prev[i] = None;
            heap.push(Entry {
                cost: seed.cost,
                cell: seed.cell,
            });
        }
    }
    while let Some(Entry { cost, cell }) = heap.pop() {
        if cost > s.cost[index(cell)] {
            continue;
        }
        let now = s.when[index(cell)];
        let seed = seeds
            .iter()
            .find(|x| x.cell == cell && s.first[index(cell)] == IVec2::ZERO);
        for step in STEPS {
            if seed.is_some_and(|x| x.not == Some(step)) {
                continue;
            }
            let to = cell + step;
            let when = now + tile;
            if !v.maze.can_step(cell, step, Mover::Hero) {
                continue;
            }
            let spare = d.at(to) - when;
            if strict {
                if spare <= SPARE + v.lag || !way_out(to, when) {
                    continue;
                }
            } else if spare <= 0.05 {
                continue;
            }
            // Never run along a Warden's line: it charges faster than the
            // Hero runs. Crossing one is quick enough.
            let mut extra = (CROWD - spare).max(0.0) * CROWD_COST;
            if let Some(axis) = d.lines[index(to)] {
                extra += if axis == step.abs() {
                    ALONG_LINE_COST
                } else {
                    LINE_COST
                };
            }
            let c = cost + 1.0 + extra;
            let i = index(to);
            if c < s.cost[i] {
                s.cost[i] = c;
                s.when[i] = when;
                s.first[i] = if seed.is_some() {
                    step
                } else {
                    s.first[index(cell)]
                };
                s.back[i] = s.back[index(cell)];
                s.prev[i] = Some(cell);
                heap.push(Entry { cost: c, cell: to });
            }
        }
    }
    s
}

/// A goal the search reached: its rank (lower is better), its cost, and
/// the cell.
#[derive(Clone, Copy, Debug)]
struct Goal {
    rank: u8,
    cost: f32,
    cell: IVec2,
}

/// The goals worth trying, best first, by the rules in order. A few of each
/// kind, so that if the best one's route is cut off another can be tried.
fn candidates(v: &View, d: &Danger, s: &Search) -> Vec<Goal> {
    let maze = v.maze;
    let mut goals = Vec::new();
    // The cell it is running into counts too (its Node goes out as it
    // arrives), but not the one it stands on.
    let here = (v.runner.target.is_none()).then_some(v.runner.cell);
    let mut add = |rank: u8, want: &dyn Fn(IVec2) -> bool, most: usize| {
        let mut found: Vec<Goal> = super::grid::cells()
            .filter(|&c| s.reached(c) && Some(c) != here && want(c))
            .map(|c| Goal {
                rank,
                cost: s.cost[index(c)],
                cell: c,
            })
            .collect();
        found.sort_by(|a, b| a.cost.total_cmp(&b.cost));
        // One goal per first step, so the tries differ.
        let mut steps = Vec::new();
        for g in found {
            let step = s.first[index(g.cell)];
            if !steps.contains(&step) {
                steps.push(step);
                goals.push(g);
                if steps.len() >= most {
                    break;
                }
            }
        }
    };
    // 1. Nodes.
    add(RANK_NODE, &|c| maze.has_node(c), 4);
    // 2. Cells with the most time to spare.
    let mut far: Vec<Goal> = super::grid::cells()
        .filter(|&c| s.reached(c) && s.prev[index(c)].is_some())
        .map(|c| Goal {
            rank: RANK_FAR,
            cost: -(d.at(c) - s.when[index(c)]).min(10.0),
            cell: c,
        })
        .collect();
    far.sort_by(|a, b| a.cost.total_cmp(&b.cost));
    let mut steps = Vec::new();
    for g in far {
        let step = s.first[index(g.cell)];
        if !steps.contains(&step) {
            steps.push(step);
            goals.push(g);
        }
    }
    goals
}

/// Where the Hero is: its position and the cells it is in.
type Spot = (Vec2, Vec<IVec2>);

/// The Hero along a route: where it is when (cell centres and the seconds
/// it reaches them).
struct Route {
    points: Vec<(Vec2, f32, IVec2)>,
}

impl Route {
    /// From where the Hero is now, through `seed`, to `goal` in search `s`,
    /// then on a little way if that is soon, so the check sees past it.
    fn new(v: &View, s: &Search, goal: IVec2) -> Self {
        let r = v.runner;
        let tile = TILE / v.hero_speed;
        let mut cells = vec![goal];
        let mut at = goal;
        while let Some(p) = s.prev[index(at)] {
            cells.push(p);
            at = p;
        }
        cells.reverse();
        let now = r.target.map_or(r.cell, |_| hero_cell(r));
        let mut points = vec![(r.position(), 0.0, now)];
        let mut last = cells[0];
        for &c in &cells {
            points.push((cell_center(c), s.when[index(c)], c));
            last = c;
        }
        // On past the goal, straight on where it can, to the next junction
        // and for a second at least: a route into a corridor is only safe
        // if the Hero gets out of the far end.
        let mut came = cells
            .len()
            .checked_sub(2)
            .map_or(IVec2::ZERO, |k| cells[k + 1] - cells[k]);
        let mut when = s.when[index(goal)];
        let junction = |c: IVec2| {
            STEPS
                .into_iter()
                .filter(|&st| v.maze.can_step(c, st, Mover::Hero))
                .count()
                > 2
        };
        while when < ROUTE_SECONDS || (!junction(last) && when < ROUTE_MAX_SECONDS) {
            let next = std::iter::once(came)
                .chain(STEPS)
                .filter(|&st| st != IVec2::ZERO && st != -came)
                .find(|&st| v.maze.can_step(last, st, Mover::Hero));
            let Some(st) = next else { break };
            last += st;
            came = st;
            when += tile;
            points.push((cell_center(last), when, last));
        }
        Self { points }
    }

    /// Where the Hero is at `t`: its position and the cells it is in.
    fn at(&self, t: f32) -> Spot {
        let p = &self.points;
        let k = p.iter().position(|q| q.1 > t).unwrap_or(p.len());
        if k == 0 {
            return (p[0].0, vec![p[0].2]);
        }
        if k == p.len() {
            let q = p[p.len() - 1];
            return (q.0, vec![q.2]);
        }
        let (a, b) = (p[k - 1], p[k]);
        let f = ((t - a.1) / (b.1 - a.1).max(1e-4)).clamp(0.0, 1.0);
        (a.0.lerp(b.0, f), vec![a.2, b.2])
    }

    fn seconds(&self) -> f32 {
        self.points.last().map_or(0.0, |q| q.1)
    }
}

/// The hunters played forward from now, `t` seconds on, while a Hero's
/// route is tried against them.
#[derive(Clone)]
struct Sim {
    pack: Pack,
    t: f32,
    /// The way the Hero last ran, which Skulk heads off.
    heading: IVec2,
    /// Seconds until the Arc is ready, or `None` with no Arc.
    arc_left: Option<f32>,
}

impl Sim {
    fn new(v: &View) -> Option<Self> {
        let mut pack = v.pack?.clone();
        pack.steady = true;
        Some(Self {
            pack,
            t: 0.0,
            heading: v.runner.heading,
            arc_left: v.arc.map(|a| a.left),
        })
    }

    /// One step with the Hero at `spot`. Whether that is trouble: a hunter
    /// touching it.
    fn step(&mut self, v: &View, (pos, cells): Spot) -> bool {
        self.t += SIM_STEP;
        if let [from, to] = cells[..]
            && from != to
        {
            self.heading = to - from;
        }
        let seen = HeroSeen {
            cell: super::grid::cell_at(pos),
            heading: self.heading,
        };
        self.pack.step(v.maze, &seen, SIM_STEP, v.t);
        self.fire(v, seen.cell);
        touched(&self.pack, pos, v.t)
    }

    /// The Arc fires in the play-out as [`plan`] would fire it: when it is
    /// ready and a hunter worth a shot is in reach.
    fn fire(&mut self, v: &View, from: IVec2) {
        let (Some(left), Some(arc)) = (self.arc_left, v.arc) else {
            return;
        };
        let left = left - SIM_STEP;
        self.arc_left = Some(left);
        if left > 0.0 {
            return;
        }
        if let Some((_, hit)) = best_shot(v.maze, &self.pack, from, arc.range, v.t) {
            for i in hit {
                self.pack.kill(i);
            }
            self.arc_left = Some(arc.full);
        }
    }

    /// The Hero runs one tile, from `from` to the next cell by `step`. The
    /// cell it ends in, or `None` on trouble.
    fn leg(&mut self, v: &View, from: IVec2, step: IVec2) -> Option<IVec2> {
        let to = from + step;
        let tile = TILE / v.hero_speed;
        let (a, b) = (cell_center(from), cell_center(to));
        let start = self.t;
        while self.t - start < tile - 1e-4 {
            let f = ((self.t + SIM_STEP - start) / tile).min(1.0);
            let cells = if f < 1.0 { vec![from, to] } else { vec![to] };
            if self.step(v, (a.lerp(b, f), cells)) {
                return None;
            }
        }
        Some(to)
    }
}

/// Plays the hunters forward while the Hero runs `route`
/// for [`VETO_SECONDS`], then looks for any way on from there that keeps
/// clear of them until [`ESCAPE_SECONDS`]. The seconds the Hero lasts on
/// the best of those (infinite if it gets clear).
fn first_trouble(v: &View, d: &Danger, route: &Route) -> f32 {
    let Some(mut sim) = Sim::new(v) else {
        return f32::INFINITY;
    };
    let p = &route.points;
    let horizon = route.seconds().min(VETO_SECONDS);
    // Along the route to the first cell centre at or past the horizon.
    let last = p.iter().position(|q| q.1 >= horizon).unwrap_or(p.len() - 1);
    while sim.t < p[last].1 {
        if sim.step(v, route.at(sim.t + SIM_STEP)) {
            return sim.t;
        }
    }
    let came = if last == 0 {
        IVec2::ZERO
    } else {
        p[last].2 - p[last - 1].2
    };
    let mut tree = Tree {
        budget: ESCAPE_BUDGET,
        tried: Vec::new(),
    };
    let (lasted, _) = escape_tree(v, d, sim, p[last].2, came, true, &mut tree);
    if lasted >= ESCAPE_SECONDS {
        f32::INFINITY
    } else {
        lasted
    }
}

/// The search for a way on: the sim steps it has left, and the junctions
/// (cell, way, and tenth of a second) it has already tried from, since
/// getting to one by another way leaves the hunters much the same.
struct Tree {
    budget: u32,
    tried: Vec<(IVec2, IVec2, i32)>,
}

/// From `cell`, come by `came`, the longest the Hero can keep clear of
/// the hunters (to [`ESCAPE_SECONDS`]), trying every way at each junction:
/// straight on along a corridor, choosing at a junction, turning round only
/// at the start. Out of budget, the
/// way counts as cut off. Also the way it first goes out of `cell` on the
/// best of them (zero if none).
fn escape_tree(
    v: &View,
    d: &Danger,
    mut sim: Sim,
    mut cell: IVec2,
    mut came: IVec2,
    root: bool,
    tree: &mut Tree,
) -> (f32, IVec2) {
    let steps_per_tile = (TILE / v.hero_speed / SIM_STEP).ceil() as u32;
    let mut first = root;
    let mut out: Option<IVec2> = None;
    loop {
        if sim.t >= ESCAPE_SECONDS {
            return (ESCAPE_SECONDS, out.unwrap_or(IVec2::ZERO));
        }
        if tree.budget == 0 {
            return (sim.t, out.unwrap_or(IVec2::ZERO));
        }
        let mut ways: Vec<IVec2> = STEPS
            .into_iter()
            .filter(|&s| (first || s != -came) && v.maze.can_step(cell, s, Mover::Hero))
            .collect();
        first = false;
        if ways.is_empty() {
            // A dead end: wait there.
            while sim.t < ESCAPE_SECONDS {
                if sim.step(v, (cell_center(cell), vec![cell])) {
                    return (sim.t, out.unwrap_or(IVec2::ZERO));
                }
            }
            return (ESCAPE_SECONDS, out.unwrap_or(IVec2::ZERO));
        }
        tree.budget = tree.budget.saturating_sub(steps_per_tile);
        if ways.len() == 1 {
            came = ways[0];
            out = Some(out.unwrap_or(came));
            match sim.leg(v, cell, came) {
                Some(to) => cell = to,
                None => return (sim.t, out.unwrap_or(came)),
            }
            continue;
        }
        // The safest-looking way first.
        ways.sort_by(|a, b| d.at(cell + *b).total_cmp(&d.at(cell + *a)));
        let mut best = (sim.t, out.unwrap_or(ways[0]));
        for way in ways {
            let key = (cell, way, (sim.t * 10.0).round() as i32);
            if tree.tried.contains(&key) {
                continue;
            }
            tree.tried.push(key);
            let mut branch = sim.clone();
            let lasted = match branch.leg(v, cell, way) {
                Some(to) => escape_tree(v, d, branch, to, way, false, tree).0,
                None => branch.t,
            };
            if lasted >= ESCAPE_SECONDS {
                return (lasted, out.unwrap_or(way));
            }
            if lasted > best.0 {
                best = (lasted, out.unwrap_or(way));
            }
        }
        return best;
    }
}

/// With no goal's route clear: the way that keeps the Hero clear longest,
/// from where it is (on, or turned round), by the same search. Whether it
/// turns round, the way out of the cell it then reaches, and how long it
/// lasts.
fn flee(v: &View, d: &Danger) -> Option<(bool, IVec2, f32)> {
    let r = v.runner;
    let sim = Sim::new(v)?;
    let tile = TILE / v.hero_speed;
    let mut tree = Tree {
        budget: ESCAPE_BUDGET,
        tried: Vec::new(),
    };
    let mut options = Vec::new();
    match r.target {
        None => options.push((false, r.cell, IVec2::ZERO, 0.0)),
        Some(to) => {
            options.push((false, to, r.heading, (1.0 - r.progress) * tile));
            options.push((true, r.cell, -r.heading, r.progress * tile));
        }
    }
    let mut best: Option<(bool, IVec2, f32)> = None;
    for (back, cell, came, seconds) in options {
        let mut sim = sim.clone();
        let (from, goal) = (r.position(), cell_center(cell));
        let mut cut = None;
        while sim.t < seconds - 1e-4 {
            let f = ((sim.t + SIM_STEP) / seconds.max(1e-4)).min(1.0);
            let cells = r.target.map_or(vec![r.cell], |to| vec![r.cell, to]);
            if sim.step(v, (from.lerp(goal, f), cells)) {
                cut = Some(sim.t);
                break;
            }
        }
        let (lasted, way) = match cut {
            Some(t) => (t, came),
            None => escape_tree(v, d, sim, cell, came, came == IVec2::ZERO, &mut tree),
        };
        if best.is_none_or(|b| lasted > b.2) {
            best = Some((back, way, lasted));
        }
    }
    best
}

/// The press that turns the Hero round to head out of the cell it just
/// left by `way`: straight into `way` while it is still within the corner
/// grace (it snaps back and turns), otherwise back the way it came.
fn turn_round(v: &View, way: IVec2) -> IVec2 {
    let r = v.runner;
    let perpendicular = way != IVec2::ZERO && way != r.heading && way != -r.heading;
    if perpendicular
        && r.progress * TILE <= v.t.hero.corner_grace
        && v.maze.can_step(r.cell, way, Mover::Hero)
    {
        way
    } else {
        -r.heading
    }
}

/// Extra pixels round the Hero that count as a touch in the play-outs: the
/// real hunters stray from them (Mites wobble), so a near miss there is
/// trouble.
const TOUCH_MARGIN: f32 = 3.0;

/// Whether a hunter out in the maze is within [`TOUCH_MARGIN`] of a touch.
fn touched(pack: &Pack, hero: Vec2, t: &MazeTuning) -> bool {
    pack.hunters.iter().any(|h| {
        let reach = (super::hunters::hitbox(t, h.kind) + Vec2::from(t.hero.hitbox)) / 2.0
            + Vec2::splat(TOUCH_MARGIN);
        let d = (h.position() - hero).abs();
        h.mode() == HunterMode::Out && d.x < reach.x && d.y < reach.y
    })
}

/// Which way the Hero should press.
pub fn plan(v: &View) -> Plan {
    let fire = shoot(v);
    let r = v.runner;
    let d = danger(v);
    let tile = TILE / v.hero_speed;
    let seeds = match r.target {
        None => vec![Seed {
            cell: r.cell,
            when: 0.0,
            cost: 0.0,
            not: None,
            back: false,
        }],
        Some(to) => {
            let ahead = Seed {
                cell: to,
                when: (1.0 - r.progress) * tile,
                cost: 1.0 - r.progress,
                not: Some(-r.heading),
                back: false,
            };
            let back = Seed {
                cell: r.cell,
                when: r.progress * tile,
                cost: r.progress + REVERSE_COST,
                not: Some(r.heading),
                back: true,
            };
            // After a turn it is committed until it has run through the
            // cell it turned for, so it can't dither.
            if v.committed
                .is_some_and(|c| Some(c) == r.target || c == r.cell)
            {
                vec![ahead]
            } else {
                vec![ahead, back]
            }
        }
    };
    // Every goal from either side, best first; the first whose route the
    // hunters can't cut off wins (or failing all, the one cut off last).
    let mut tries: Vec<(Goal, usize, &Search)> = Vec::new();
    let searches: Vec<Search> = seeds
        .iter()
        .map(|seed| search(v, &d, std::slice::from_ref(seed), true))
        .collect();
    for (k, s) in searches.iter().enumerate() {
        for mut g in candidates(v, &d, s) {
            if seeds[k].back {
                g.cost += REVERSE_COST;
            }
            tries.push((g, k, s));
        }
    }
    // No Node the careful search vouches for (they are in a dead end, or
    // round a Warden's beat): Nodes it only has to reach first, for the
    // play-out to judge.
    let risky: Vec<Search> = if tries.iter().any(|t| t.0.rank == RANK_NODE) {
        Vec::new()
    } else {
        seeds
            .iter()
            .map(|seed| search(v, &d, std::slice::from_ref(seed), false))
            .collect()
    };
    for (k, s) in risky.iter().enumerate() {
        let mut nodes: Vec<Goal> = super::grid::cells()
            .filter(|&c| s.reached(c) && s.prev[index(c)].is_some() && v.maze.has_node(c))
            .map(|c| Goal {
                rank: RANK_NODE_RISKY,
                cost: s.cost[index(c)] + if seeds[k].back { REVERSE_COST } else { 0.0 },
                cell: c,
            })
            .collect();
        nodes.sort_by(|a, b| a.cost.total_cmp(&b.cost));
        tries.extend(nodes.into_iter().take(2).map(|g| (g, k, s)));
    }
    tries.sort_by(|a, b| {
        (a.0.rank, a.0.cost)
            .partial_cmp(&(b.0.rank, b.0.cost))
            .unwrap()
    });
    let mut chosen: Option<(usize, IVec2, f32)> = None;
    for (n, (g, k, s)) in tries.iter().enumerate() {
        if n >= MAX_TRIES {
            break;
        }
        let route = Route::new(v, s, g.cell);
        let lasted = first_trouble(v, &d, &route);
        // The cell it is running into: carry on.
        let first = if s.prev[index(g.cell)].is_some() {
            s.first[index(g.cell)]
        } else {
            r.heading
        };
        if lasted.is_infinite() {
            chosen = Some((*k, first, lasted));
            break;
        }
        if chosen.is_none_or(|c| lasted > c.2) {
            chosen = Some((*k, first, lasted));
        }
    }
    let mut turned_to = None;
    // No goal's route clear: whatever way keeps the Hero clear longest.
    let fled = match chosen {
        Some((_, _, lasted)) if lasted.is_infinite() => None,
        _ => flee(v, &d).filter(|f| chosen.is_none_or(|c| f.2 > c.2)),
    };
    if let Some((back, way, _)) = fled {
        let wish = if back {
            turned_to = Some(r.cell);
            turn_round(v, way)
        } else if r.target.is_none() {
            way
        } else if r.progress < 0.5 || way == IVec2::ZERO {
            r.heading
        } else {
            way
        };
        return Plan {
            wish,
            fire,
            turned_to,
        };
    }
    let wish = match chosen {
        None => {
            let way = escape(v, &d);
            if r.target.is_some() && way == -r.heading {
                turned_to = Some(r.cell);
            }
            way
        }
        Some((k, step, _)) if seeds[k].back => {
            turned_to = Some(r.cell);
            turn_round(v, step)
        }
        Some((_, step, _)) if r.target.is_none() => step,
        // Carry on: press the turn once past half way, so the turn buffer
        // holds it for the next centre and the corner grace can't take it
        // early.
        Some((_, step, _)) => {
            if r.progress < 0.5 {
                r.heading
            } else {
                step
            }
        }
    };
    Plan {
        wish,
        fire,
        turned_to,
    }
}

/// The way to fire the Arc, if it is ready and would kill something worth
/// a shot: the open way from the Hero's tile that kills the most.
fn shoot(v: &View) -> Option<IVec2> {
    let arc = v.arc.filter(|a| a.left <= 0.0)?;
    let pack = v.pack?;
    best_shot(v.maze, pack, hero_cell(v.runner), arc.range, v.t).map(|(way, _)| way)
}

/// The open way from `from` whose Arc kills the most hunters worth a shot,
/// with every hunter it would kill.
fn best_shot(
    maze: &Maze,
    pack: &Pack,
    from: IVec2,
    range: u32,
    t: &MazeTuning,
) -> Option<(IVec2, Vec<usize>)> {
    STEPS
        .into_iter()
        .filter_map(|way| {
            let cells = arc::reach(maze, from, way, range);
            let hit = arc::struck(pack, from, way, cells.len(), t);
            let worth = hit
                .iter()
                .filter(|&&i| {
                    let h = &pack.hunters[i];
                    h.kind != HunterKind::Warden
                        || arc::is_counter(pack, i)
                        || (h.cell - from).abs().element_sum() <= WARDEN_SHOOT_TILES
                })
                .count();
            (worth > 0).then_some(((worth, cells.len()), way, hit))
        })
        // Most kills, then the longest reach: a hunter on the Hero's own
        // tile dies whichever way it fires, so fire down the open way.
        .max_by_key(|&(key, _, _)| key)
        .map(|(_, way, hit)| (way, hit))
}

/// Cornered: the open way whose next cell a hunter reaches last.
fn escape(v: &View, d: &Danger) -> IVec2 {
    let r = v.runner;
    let from = r.target.unwrap_or(r.cell);
    let options = [(from, false), (r.cell, true)];
    options
        .into_iter()
        .flat_map(|(at, back)| {
            STEPS
                .into_iter()
                .filter(move |&s| v.maze.can_step(at, s, Mover::Hero))
                .map(move |s| (d.at(at + s), back, s))
        })
        .max_by(|a, b| a.0.total_cmp(&b.0))
        .map_or(r.heading, |(_, back, s)| {
            if back && r.target.is_some() {
                -r.heading
            } else {
                s
            }
        })
}

/// A human-play proxy for the Stage checks (#269): the autopilot's presses
/// reach the Hero `reaction_seconds` late, and a `fumble` share of its
/// turns a further `fumble_seconds` late, so it overshoots junctions and
/// reacts slowly, as a so-so player does. A Stage check inserts it; the
/// game never does.
#[derive(bevy::prelude::Resource, Clone, Debug)]
pub struct Handicap {
    pub reaction_seconds: f32,
    pub fumble: f32,
    pub fumble_seconds: f32,
    clock: f32,
    /// Presses on their way: when each lands, the way, and the Arc's way.
    queue: VecDeque<(f32, IVec2, Option<IVec2>)>,
    /// The way last pressed (as planned) and the way held now (as landed).
    planned: IVec2,
    held: IVec2,
    dice: super::hunters::Dice,
}

impl Handicap {
    /// The bad autopilot: a quarter-second reaction, and one turn in four a
    /// further 0.15 s late.
    #[cfg(test)]
    pub fn bad() -> Self {
        Self {
            reaction_seconds: 0.25,
            fumble: 0.25,
            fumble_seconds: 0.15,
            clock: 0.0,
            queue: VecDeque::new(),
            planned: IVec2::ZERO,
            held: IVec2::ZERO,
            dice: super::hunters::Dice::new(0xBAD),
        }
    }

    /// The way last planned, which will be held once it lands.
    pub fn planned(&self) -> IVec2 {
        self.planned
    }

    /// How late a press can land: the reaction and a fumble.
    pub fn lag(&self) -> f32 {
        self.reaction_seconds + self.fumble_seconds
    }

    /// This frame's plan goes in; out comes the press that lands now, and
    /// the way to fire if a shot lands now.
    pub fn delay(&mut self, dt: f32, wish: IVec2, fire: Option<IVec2>) -> (IVec2, Option<IVec2>) {
        self.clock += dt;
        if wish != self.planned || fire.is_some() {
            let mut lands = self.clock + self.reaction_seconds;
            if wish != self.planned && self.dice.next() < self.fumble {
                lands += self.fumble_seconds;
            }
            // In order: a fumbled turn holds up what comes after it.
            if let Some(&(last, _, _)) = self.queue.back() {
                lands = lands.max(last);
            }
            self.queue.push_back((lands, wish, fire));
            self.planned = wish;
        }
        let mut shot = None;
        while let Some(&(lands, way, fire)) = self.queue.front() {
            if lands > self.clock {
                break;
            }
            self.held = way;
            shot = fire.or(shot);
            self.queue.pop_front();
        }
        (self.held, shot)
    }
}

/// The autopilot with no hunters about (the tests' small mazes):
/// `committed` carries its turn from frame to frame, as the station does.
#[cfg(test)]
pub fn wish(maze: &Maze, runner: &Runner, committed: &mut Option<IVec2>) -> IVec2 {
    let t = MazeTuning::default();
    let plan = plan(&View {
        maze,
        runner,
        pack: None,
        arc: None,
        committed: *committed,
        hero_speed: t.hero.speed,
        lag: 0.0,
        t: &t,
    });
    if plan.turned_to.is_some() {
        *committed = plan.turned_to;
    }
    plan.wish
}

#[cfg(test)]
mod tests {
    use super::super::grid::tests::spec;
    use super::super::tuning::HeroTuning;
    use super::*;

    #[test]
    fn the_handicap_lands_presses_late() {
        let mut h = Handicap::bad();
        h.fumble = 0.0;
        let dt = 1.0 / 60.0;
        let mut landed = None;
        for f in 0..60 {
            let (way, _) = h.delay(dt, super::super::grid::UP, None);
            if way != IVec2::ZERO && landed.is_none() {
                landed = Some(f as f32 * dt);
            }
        }
        let at = landed.expect("it lands");
        assert!((at - 0.25).abs() < 0.02, "landed at {at:.3} s");
        // A shot lands late too, once.
        let mut h = Handicap::bad();
        let shots = (0..60)
            .filter(|&f| {
                let fire = (f == 0).then_some(super::super::grid::LEFT);
                h.delay(dt, IVec2::ZERO, fire).1.is_some()
            })
            .count();
        assert_eq!(shots, 1);
    }

    #[test]
    fn the_autopilot_puts_out_every_node_of_a_maze() {
        let maze = Maze::parse(&spec(&[
            "#",
            "#.....#....#",
            "#.###.#.##.#",
            "#....S.....#",
            "#.#.###.##.#",
            "#.#..P#....#",
            "##=##",
            "##C##",
        ]))
        .unwrap();
        let t = HeroTuning::default();
        let tour = maze.greedy_tour_tiles().unwrap() as f32 * 12.0 / t.speed;
        let mut maze = maze;
        let mut r = Runner::at(maze.start);
        let mut seconds = 0.0;
        let mut committed = None;
        while !maze.is_cleared() && seconds < 60.0 {
            let w = wish(&maze, &r, &mut committed);
            for c in r.advance(&maze, w, 1.0 / 60.0, t.speed, &t) {
                maze.put_out(c);
            }
            seconds += 1.0 / 60.0;
        }
        assert!(maze.is_cleared(), "{} Nodes left", maze.nodes_left);
        // It plans from the cell ahead, so it can run a little past the
        // greedy tour's turns.
        assert!(
            seconds <= tour * 1.25,
            "{seconds:.2} s against the greedy tour's {tour:.2} s"
        );
    }
}
