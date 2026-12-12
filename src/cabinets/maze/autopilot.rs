//! The autopilot (`docs/cabinets/2-maze.md`, "Attract Mode demo and
//! Practice"), for `?autopilot`, the Stage checks and the demo. Plain data:
//! [`plan`] reads the maze, the Hero and the hunters, and says which way to
//! press and whether to Slam. Its numbers are the autopilot's own, not the
//! game's, so they live here rather than in tuning, as in the other
//! Cabinets' autopilots.
//!
//! **Where the hunters can be.** Each dangerous hunter gets a map of the
//! soonest it could be in every cell: by path at its speed, never turning
//! straight back, after any wait (a hunter in the Coil's doorway, Skulk's
//! grille rattling or about to). Hob is walked along the Hero's own trail
//! while it is fresh, since that is where it goes, and Warden along its
//! beat. Warden's charge lane is timed at the charge speed, and its lines
//! of sight are marked.
//!
//! **Where the Hero can go.** A search walks out from the Hero at its run
//! speed, through cells it reaches with time to spare before every hunter,
//! with doors and lockdown shutters as they will be when it gets there. A
//! cell also needs a way out: some end of its corridor still clear by the
//! time the Hero would get there (judged
//! without Hob's trail round a loop, since Hob follows rather than cuts
//! off, but with it into a dead end). Cells near a hunter cost more, and so
//! does running over a Breaker by the way, so they are kept for when they
//! are needed.
//!
//! **What it goes for**, in order: grounded hunters within 6 tiles while a
//! surge has 2 s or more left; a Breaker it can reach first when a hunter
//! is within 5 tiles (or, with the last 15 Nodes to go and hunters about,
//! to clear them under the surge); the cheapest Node; and failing all, the
//! cell with the most time to spare.
//!
//! **Checking the route.** The best few goals, on ahead or turning round,
//! are each played out: the real [`Pack`] and doors run forward while the
//! Hero follows the route, and trouble within [`VETO_SECONDS`] (a touch, or
//! a door shutting in its way) rules it out. From there a search tries
//! every way on, junction by junction, still playing the hunters, and the
//! route stands only if one keeps clear until [`ESCAPE_SECONDS`]. With no
//! route standing, it runs whichever way that search says lasts longest.
//! A turn round is held until the Hero has run through the cell it turned
//! for, so it never dithers.
//!
//! When no Node passes the search's rules (one in a dead end, say), the
//! nearest it can reach first are tried after the others, for the play-out
//! to judge.
//!
//! It Slams when a hunter follows within 3 tiles behind a door it just ran
//! through.

use std::cmp::Ordering;
use std::collections::{BinaryHeap, VecDeque};

use bevy::math::{IVec2, Vec2};

use super::doors::{Lockdown, slam_target};
use super::grid::{COLS, HunterKind, Maze, Mover, ROWS, STEPS, TILE, cell_center, in_bounds};
use super::hunters::{Doing, HeroSeen, Hunter, HunterMode, Pack, surfacing_grille, walk_speed};
use super::runner::Runner;
use super::tuning::MazeTuning;

/// Seconds the Hero must reach a cell ahead of every hunter.
const SPARE: f32 = 0.3;
/// Extra seconds a way out must be clear by, per tile to it: the further
/// ahead, the less sure the guess of where the hunters will be.
const EXIT_SPARE_PER_TILE: f32 = 0.05;
/// Within this many seconds of a hunter a cell costs more.
const CROWD: f32 = 2.0;
/// Extra cost (in tiles) per second of crowding.
const CROWD_COST: f32 = 3.0;
/// Extra seconds to be clear of a Warden's charge lane by.
const LANE_SPARE: f32 = 0.3;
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
/// A surge needs this long left to chase grounded hunters.
const CHASE_SECONDS: f32 = 2.0;
const CHASE_TILES: u32 = 6;
/// A hunter this near sends it for a Breaker.
const BREAKER_TILES: f32 = 5.0;
/// With this few Nodes left and a hunter this near, it throws a Breaker to
/// finish the maze under the surge.
const LATE_NODES: u32 = 15;
const LATE_TILES: f32 = 8.0;
/// What running over a Breaker by the way costs (in tiles), so they are
/// kept for when they are needed.
const BREAKER_COST: f32 = 6.0;
/// In a surge's last seconds, grounded hunters count as dangerous again.
const UNGROUND_SECONDS: f32 = 1.0;
/// How much cheaper (in tiles) a goal behind must be to turn round for it.
const REVERSE_COST: f32 = 6.0;
/// A hunter released within this many seconds counts from the Coil door.
const SOON_SECONDS: f32 = 1.5;

/// The kinds of goal, best first: grounded hunters to chase, a Breaker
/// wanted now, a Node, a Node only the play-out can vouch for (see
/// [`plan`]), a Breaker by default, and the cell with most time to spare.
const RANK_PREY: u8 = 0;
const RANK_BREAKER_NOW: u8 = 1;
const RANK_NODE: u8 = 2;
const RANK_NODE_RISKY: u8 = 3;
const RANK_BREAKER: u8 = 4;
const RANK_FAR: u8 = 5;

/// What the autopilot presses this frame.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Plan {
    pub wish: IVec2,
    pub slam: bool,
    /// It turned round, heading back to this cell: keep it in
    /// [`View::committed`] so it doesn't turn again before getting there.
    pub turned_to: Option<IVec2>,
}

/// Everything the autopilot looks at.
pub struct View<'a> {
    pub maze: &'a Maze,
    pub runner: &'a Runner,
    /// The maze's hunters (with their clock and Hob's trail), if any.
    pub pack: Option<&'a Pack>,
    /// Seconds of surge left (0: none).
    pub surge_left: f32,
    pub lockdown: &'a Lockdown,
    /// The cells the Hero arrived in lately, oldest first.
    pub trail: &'a [IVec2],
    pub slams_left: u32,
    /// The cell it last turned round to head for (from [`Plan::turned_to`]).
    pub committed: Option<IVec2>,
    pub hero_speed: f32,
    pub t: &'a MazeTuning,
}

impl View<'_> {
    fn hunters(&self) -> &[Hunter] {
        self.pack.map_or(&[], |p| &p.hunters)
    }

    /// The pack's clock: seconds since the first move (release clocks).
    fn clock(&self) -> f32 {
        self.pack.map_or(0.0, |p| p.clock)
    }
}

fn index(cell: IVec2) -> usize {
    (cell.y * COLS + cell.x) as usize
}

const CELLS: usize = (COLS * ROWS) as usize;

/// The soonest (in seconds) anything dangerous can be in each cell.
struct Danger {
    soonest: Vec<f32>,
    /// The same, leaving out Hob's walk along the trail: Hob follows the
    /// Hero round a loop rather than cutting it off, so this is what the
    /// ways out of a corridor are judged by.
    cutoff: Vec<f32>,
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

    fn cut_at(&self, cell: IVec2) -> f32 {
        if in_bounds(cell) {
            self.cutoff[index(cell)]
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
    let speed = walk_speed(t, h.kind, v.maze);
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
        // A grounded hunter turns round when the surge ends.
        HunterMode::Grounded if v.surge_left < UNGROUND_SECONDS => Some(Threat {
            not: None,
            ..moving(v.surge_left)
        }),
        HunterMode::Grounded => None,
        HunterMode::InCoil => match h.doing {
            Doing::Door { left } => Some(at(v.maze.coil_door, left)),
            Doing::Wait if h.release_seconds - v.clock() < SOON_SECONDS => Some(at(
                v.maze.coil_door,
                (h.release_seconds - v.clock()).max(0.0) + t.hunters.door_seconds,
            )),
            _ => None,
        },
        HunterMode::InDucts => match h.doing {
            Doing::Rattle { at: grille, left } => Some(at(grille, left)),
            // Skulk comes up soon at the grille nearest the Hero (but not
            // too near), after its rattle.
            Doing::Under { left } if left < SOON_SECONDS + t.skulk.warn_seconds => {
                surfacing_grille(v.maze, hero_cell(v.runner), t.skulk.min_tiles)
                    .map(|g| at(g, left + t.skulk.warn_seconds))
            }
            _ => None,
        },
        HunterMode::Earthed => match h.doing {
            Doing::Reform { left } if left < SOON_SECONDS => {
                Some(at(v.maze.coil_door, left + t.hunters.door_seconds))
            }
            _ => None,
        },
    }
}

fn danger(v: &View) -> Danger {
    let mut soonest = vec![f32::INFINITY; CELLS];
    let mut trail = vec![f32::INFINITY; CELLS];
    let mut lines = vec![None; CELLS];
    for h in v.hunters() {
        // Warden's charge: its lane is deadly, and its lines are risky.
        if h.kind == HunterKind::Warden && h.mode() == HunterMode::Out {
            match h.doing {
                Doing::Flare { way, .. } | Doing::Charge { way } => {
                    // Down its lane at the charge speed, after the flare.
                    let (mut at, mut when) = match h.doing {
                        Doing::Flare { left, .. } => (h.cell, left),
                        _ => (h.cell, -h.progress * TILE / v.t.warden.charge_speed),
                    };
                    while v.maze.can_step(at, way, Mover::Hunter) {
                        at += way;
                        when += TILE / v.t.warden.charge_speed;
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
        if h.kind == HunterKind::Hob
            && h.mode() == HunterMode::Out
            && let Some(pack) = v.pack
        {
            // Hob walks the Hero's own trail while it is fresh. Caught up
            // with the Hero, it only follows on behind (and the Hero is
            // faster); where the trail goes cold, it cuts across.
            let (walked, left_at, when) = hob_trail(v, pack, &th);
            for &(cell, t) in &walked {
                let i = index(cell);
                trail[i] = trail[i].min(t);
            }
            if left_at != hero_cell(v.runner) {
                mark(
                    &mut soonest,
                    &distances_from(v.maze, left_at, Mover::Hunter, None),
                    when,
                );
            }
            continue;
        }
        mark(
            &mut soonest,
            &distances_from(v.maze, th.from, Mover::Hunter, th.not),
            th.wait,
        );
    }
    let cutoff = soonest.clone();
    for (s, t) in soonest.iter_mut().zip(trail) {
        *s = s.min(t);
    }
    Danger {
        soonest,
        cutoff,
        lines,
    }
}

/// For every cell, the ways out of the corridor it is in: the junctions at
/// its ends and the steps to each (a junction is its own way out; a dead
/// end has none). A `from` grille and a Breaker count as ways out. A
/// lockdown shutter counts as shut: it may be by the time the Hero gets
/// there.
fn exits(maze: &Maze) -> Vec<Vec<(IVec2, u32)>> {
    let ways = |c: IVec2| -> Vec<IVec2> {
        STEPS
            .into_iter()
            .filter(|&s| {
                maze.can_step(c, s, Mover::Hero)
                    && maze.shutter(c + s).is_none_or(|sh| sh.lockdown.is_none())
            })
            .collect()
    };
    let is_out =
        |c: IVec2| maze.duct_from(c).is_some() || maze.breakers.contains(&c) || ways(c).len() > 2;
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

/// Hob along the Hero's trail, as it walks it: the cells it passes and
/// when, and where (and when) it leaves the trail: at the Hero's cell, or
/// where the trail goes cold.
fn hob_trail(v: &View, pack: &Pack, th: &Threat) -> (Vec<(IVec2, f32)>, IVec2, f32) {
    let tile = TILE / th.speed;
    let fresh = v.t.hob.scent_seconds;
    let hero = hero_cell(v.runner);
    let (mut at, mut when, mut back) = (th.from, th.wait, th.not);
    let mut walked = vec![(at, when)];
    for _ in 0..60 {
        if at == hero {
            break;
        }
        let next = STEPS
            .into_iter()
            .filter(|&s| Some(s) != back && v.maze.can_step(at, s, Mover::Hunter))
            .filter_map(|s| pack.scent_at(at + s).map(|m| (m, s)))
            .filter(|&(m, _)| pack.clock + when - m < fresh)
            .max_by(|a, b| a.0.total_cmp(&b.0));
        let Some((_, step)) = next else { break };
        at += step;
        when += tile;
        back = Some(-step);
        walked.push((at, when));
    }
    (walked, at, when)
}

/// Whether the Hero can step from `from` by `step`, arriving at `when`
/// seconds from now: doors as they will be then.
fn passable(v: &View, from: IVec2, step: IVec2, when: f32) -> bool {
    let to = from + step;
    let Some(s) = v.maze.shutter(to) else {
        return v.maze.can_step(from, step, Mover::Hero);
    };
    let shut = match s.lockdown {
        Some(group) => match v.lockdown.left {
            Some(left) if when > left - 0.25 && when < left + 0.1 => return false,
            Some(left) if when >= left + 0.1 => group != v.lockdown.shut,
            _ => s.shut,
        },
        None if s.waiting.is_some() => true,
        None => s.shut && s.open_in.is_none_or(|o| o > when - 0.05),
    };
    !shut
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
/// time to spare. A Breaker may be reached with barely any, since throwing
/// it grounds the hunters.
fn search(v: &View, d: &Danger, seeds: &[Seed], strict: bool) -> Search {
    let tile = TILE / v.hero_speed;
    let exits = exits(v.maze);
    // From `to`, reached at `when`, some way out is still clear in time.
    // With only one way out (a dead end), even Hob following on behind
    // shuts it.
    let way_out = |to: IVec2, when: f32| {
        let ways = &exits[index(to)];
        // No junction anywhere this way (a lone corridor): only safe if no
        // hunter can get there at all.
        if ways.is_empty() {
            return d.at(to).is_infinite();
        }
        let danger = |j| {
            if ways.len() == 1 {
                d.at(j)
            } else {
                d.cut_at(j)
            }
        };
        ways.iter().any(|&(j, k)| {
            danger(j) - (when + k as f32 * tile) > SPARE + EXIT_SPARE_PER_TILE * k as f32
        })
    };
    let crawl = v.t.duct.crawl_seconds;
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
        if !in_bounds(seed.cell) || d.at(seed.cell) <= seed.when + SPARE * 0.5 {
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
            let mut to = cell + step;
            let mut when = now + tile;
            if !passable(v, cell, step, when) {
                continue;
            }
            let spare = d.at(to) - when;
            let breaker = v.maze.breakers.contains(&to);
            if strict {
                if spare <= if breaker { 0.05 } else { SPARE } || !(breaker || way_out(to, when)) {
                    continue;
                }
            } else if d.cut_at(to) - when <= 0.05 {
                continue;
            }
            // Never run along a Warden's line: it charges faster than the
            // Hero runs. Crossing one is quick enough.
            let mut extra = (CROWD - spare).max(0.0) * CROWD_COST;
            if let Some(axis) = d.lines[index(to)] {
                extra += if axis == step.abs() && !breaker {
                    ALONG_LINE_COST
                } else {
                    LINE_COST
                };
            }
            // A `from` grille carries the Hero to its `to` grille, unseen.
            if let Some(out) = v.maze.duct_from(to) {
                to = out;
                when += crawl;
                if d.at(to) - when <= SPARE {
                    continue;
                }
            }
            if breaker {
                extra += BREAKER_COST;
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
    // 1. Grounded hunters near enough to catch while the surge lasts.
    if v.surge_left >= CHASE_SECONDS {
        let prey: Vec<IVec2> = v
            .hunters()
            .iter()
            .filter(|h| h.mode() == HunterMode::Grounded)
            .flat_map(|h| [Some(h.cell), h.target].into_iter().flatten())
            .collect();
        add(
            RANK_PREY,
            &|c| prey.contains(&c) && s.cost[index(c)] <= CHASE_TILES as f32 * 2.0,
            2,
        );
    }
    // 2. A Breaker, with a hunter close and the Breaker nearer than it; or
    //    near the end, with hunters about, to clear the last Nodes under
    //    the surge.
    let tiles_away = d.at(v.runner.cell) * v.t.hunters.max_speed / TILE;
    let late = maze.nodes_left <= LATE_NODES && v.surge_left <= 0.0 && tiles_away <= LATE_TILES;
    if tiles_away <= BREAKER_TILES || late {
        let soon = d.at(v.runner.cell).max(0.5) + 1.0;
        add(
            RANK_BREAKER_NOW,
            &|c| maze.breakers.contains(&c) && (late || s.when[index(c)] < soon),
            2,
        );
    }
    // 3. Nodes, and failing those, a Breaker.
    add(RANK_NODE, &|c| maze.has_node(c), 4);
    add(RANK_BREAKER, &|c| maze.breakers.contains(&c), 2);
    // 4. Cells with the most time to spare.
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

/// Where the Hero is: its position, the cells it is in, and whether it is
/// crawling through a duct.
type Spot = (Vec2, Vec<IVec2>, bool);

/// The Hero along a route: where it is when (cell centres and the seconds
/// it reaches them), each leg marked hidden if it is a crawl through a duct.
struct Route {
    points: Vec<(Vec2, f32, IVec2, bool)>,
}

impl Route {
    /// From where the Hero is now, through `seed`, to `goal` in search `s`,
    /// then on a little way if that is soon, so the check sees past it.
    fn new(v: &View, s: &Search, seed: &Seed, goal: IVec2) -> Self {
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
        let mut points = vec![(r.position(), 0.0, now, false)];
        // Into a duct: the ahead seed is its `to` grille, not the next cell.
        let hidden_seed = !seed.back && r.target.is_some_and(|to| to != seed.cell);
        let mut last = cells[0];
        for (k, &c) in cells.iter().enumerate() {
            let hidden = if k == 0 {
                hidden_seed
            } else {
                (c - last).abs().element_sum() != 1
            };
            points.push((cell_center(c), s.when[index(c)], c, hidden));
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
            points.push((cell_center(last), when, last, false));
        }
        Self { points }
    }

    /// Where the Hero is at `t`: its position, the cells it is in, and
    /// whether it is crawling through a duct (unseen and unhurt, where it
    /// went in).
    fn at(&self, t: f32) -> Spot {
        let p = &self.points;
        let k = p.iter().position(|q| q.1 > t).unwrap_or(p.len());
        if k == 0 {
            return (p[0].0, vec![p[0].2], false);
        }
        if k == p.len() {
            let q = p[p.len() - 1];
            return (q.0, vec![q.2], false);
        }
        let (a, b) = (p[k - 1], p[k]);
        if b.3 {
            return (a.0, vec![a.2], true);
        }
        let f = ((t - a.1) / (b.1 - a.1).max(1e-4)).clamp(0.0, 1.0);
        (a.0.lerp(b.0, f), vec![a.2, b.2], false)
    }

    fn seconds(&self) -> f32 {
        self.points.last().map_or(0.0, |q| q.1)
    }
}

/// The hunters, the doors and the lockdown cycle played forward from now,
/// `t` seconds on, while a Hero's route is tried against them.
#[derive(Clone)]
struct Sim {
    pack: Pack,
    maze: Maze,
    lockdown: Lockdown,
    t: f32,
    unground: bool,
}

impl Sim {
    fn new(v: &View) -> Option<Self> {
        Some(Self {
            pack: v.pack?.clone(),
            maze: v.maze.clone(),
            lockdown: v.lockdown.clone(),
            t: 0.0,
            unground: v.surge_left > 0.0,
        })
    }

    /// One step with the Hero at `spot`. Whether that is trouble: a hunter
    /// touching it, or a door shut on it.
    fn step(&mut self, v: &View, (pos, cells, hidden): Spot) -> bool {
        self.t += SIM_STEP;
        if self.unground && self.t >= v.surge_left {
            self.pack.unground();
            self.unground = false;
        }
        let seen = HeroSeen {
            cell: super::grid::cell_at(pos),
            cells: cells.clone(),
        };
        self.pack.step(&mut self.maze, &seen, SIM_STEP, v.t);
        self.maze.tick_doors(SIM_STEP, &cells);
        self.lockdown
            .tick(&mut self.maze, SIM_STEP, v.t.lockdown.warn_seconds, &cells);
        !hidden
            && (self.pack.touching(pos, v.t).is_some()
                || cells
                    .iter()
                    .any(|&c| self.maze.shutter(c).is_some_and(|s| s.shut)))
    }

    /// The Hero runs one tile, from `from` to the next cell by `step` (or,
    /// into a `from` grille, crawls on to its `to` grille). The cell it
    /// ends in, or `None` on trouble.
    fn leg(&mut self, v: &View, from: IVec2, step: IVec2) -> Option<IVec2> {
        let to = from + step;
        let tile = TILE / v.hero_speed;
        let (a, b) = (cell_center(from), cell_center(to));
        let start = self.t;
        while self.t - start < tile - 1e-4 {
            let f = ((self.t + SIM_STEP - start) / tile).min(1.0);
            let cells = if f < 1.0 { vec![from, to] } else { vec![to] };
            if self.step(v, (a.lerp(b, f), cells, false)) {
                return None;
            }
        }
        let Some(out) = self.maze.duct_from(to) else {
            return Some(to);
        };
        let start = self.t;
        while self.t - start < v.t.duct.crawl_seconds {
            self.step(v, (b, vec![to], true));
        }
        Some(out)
    }
}

/// Plays the hunters (and the doors) forward while the Hero runs `route`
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
    let last = p
        .iter()
        .position(|q| q.1 >= horizon)
        .unwrap_or(p.len() - 1);
    while sim.t < p[last].1 {
        if sim.step(v, route.at(sim.t + SIM_STEP)) {
            return sim.t;
        }
    }
    let came = if last == 0 || p[last].3 {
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
/// at the start. Reaching a Breaker counts as clear. Out of budget, the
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
        if sim.t >= ESCAPE_SECONDS || sim.maze.breakers.contains(&cell) {
            return (ESCAPE_SECONDS, out.unwrap_or(IVec2::ZERO));
        }
        if tree.budget == 0 {
            return (sim.t, out.unwrap_or(IVec2::ZERO));
        }
        let mut ways: Vec<IVec2> = STEPS
            .into_iter()
            .filter(|&s| (first || s != -came) && sim.maze.can_step(cell, s, Mover::Hero))
            .collect();
        first = false;
        if ways.is_empty() {
            // A dead end: wait there.
            while sim.t < ESCAPE_SECONDS {
                if sim.step(v, (cell_center(cell), vec![cell], false)) {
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
            if sim.step(v, (from.lerp(goal, f), cells, false)) {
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

/// Which way the Hero should press, and whether to Slam.
pub fn plan(v: &View) -> Plan {
    let r = v.runner;
    if r.crawl.is_some() {
        return Plan::default();
    }
    let d = danger(v);
    let tile = TILE / v.hero_speed;
    let mut ducted = false;
    let seeds = match r.target {
        None => vec![Seed {
            cell: r.cell,
            when: 0.0,
            cost: 0.0,
            not: None,
            back: false,
        }],
        Some(to) => {
            let mut ahead = Seed {
                cell: to,
                when: (1.0 - r.progress) * tile,
                cost: 1.0 - r.progress,
                not: Some(-r.heading),
                back: false,
            };
            // Into a `from` grille: it comes up out of the `to` grille and
            // carries on its way, so there's nothing to press until then.
            if let Some(out) = v.maze.duct_from(to) {
                ahead.cell = out;
                ahead.when += v.t.duct.crawl_seconds;
                ahead.not = None;
                ducted = true;
            }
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
    let risky: Vec<Search> = if tries.iter().any(|t| t.0.rank <= RANK_NODE) {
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
        let route = Route::new(v, s, &seeds[*k], g.cell);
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
        _ if ducted => None,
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
            slam: should_slam(v, &d),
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
            if r.progress < 0.5 || ducted {
                r.heading
            } else {
                step
            }
        }
    };
    Plan {
        wish,
        slam: should_slam(v, &d),
        turned_to,
    }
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

/// Slam when a hunter follows within reach behind a door just run through.
fn should_slam(v: &View, d: &Danger) -> bool {
    if v.slams_left == 0 || v.runner.crawl.is_some() {
        return false;
    }
    let r = v.runner;
    let near = match r.target {
        Some(to) if r.progress >= 0.5 => to,
        _ => r.cell,
    };
    let Some(door) = slam_target(v.maze, v.trail, near, v.t.slam.reach_tiles) else {
        return false;
    };
    let reach = v.t.slam.reach_tiles as f32;
    v.hunters().iter().any(|h| {
        h.mode() == HunterMode::Out && {
            let from = h.target.unwrap_or(h.cell);
            let to_door = distances_from(v.maze, from, Mover::Hunter, None)[index(door)];
            let hero_side = (from - near).abs().element_sum() > (door - near).abs().element_sum();
            to_door.is_some_and(|n| n as f32 <= reach) && hero_side && d.at(door) < 2.0
        }
    })
}

/// The autopilot with no hunters about (the tests' small mazes):
/// `committed` carries its turn from frame to frame, as the station does.
#[cfg(test)]
pub fn wish(maze: &Maze, runner: &Runner, committed: &mut Option<IVec2>) -> IVec2 {
    let t = MazeTuning::default();
    let mut lockdown = Lockdown::new(maze);
    lockdown.left = None;
    let plan = plan(&View {
        maze,
        runner,
        pack: None,
        committed: *committed,
        surge_left: 0.0,
        lockdown: &lockdown,
        trail: &[],
        slams_left: 0,
        hero_speed: t.hero.speed,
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
        let tour = maze.greedy_tour_tiles().unwrap() as f32 * 12.0 / 60.0;
        let mut maze = maze;
        let mut r = Runner::at(maze.start);
        let t = HeroTuning::default();
        let mut seconds = 0.0;
        let mut committed = None;
        while !maze.is_cleared() && seconds < 60.0 {
            let w = wish(&maze, &r, &mut committed);
            for m in r.advance(&maze, w, 1.0 / 60.0, 60.0, &t, 0.6) {
                if let super::super::runner::Moved::Arrived(c) = m {
                    maze.put_out(c);
                }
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
