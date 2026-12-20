//! The autopilot (`docs/cabinets/3-arena.md`, "Attract Mode demo and
//! Practice"): it plays for `?autopilot`, the Attract Mode demo,
//! `scripts/stages-web.sh` and the Stage checks, on the plain-data model.
//!
//! - It steers away from the nearest threats, a sum of pushes from enemies,
//!   globs, flickering or live wires and the walls, toward a goal by its
//!   shortest path: the nearest free Stray, a capsule, an enemy it can't
//!   see yet (so a pylon behind cover still gets shot), or the floor nearest
//!   the arena's middle; and onto the pad after the clear.
//! - It fires at a Reeler dragging a Stray first, otherwise at the nearest
//!   enemy in line of sight, through the aim as a right stick would.
//! - It sets the Blowout off with three enemies inside its radius, a glob
//!   about to hit, or an enemy at point blank.
//!
//! **The bad autopilot** ([`Pilot::bad`], the Stage checks' human proxy)
//! plays the same plan, but its controls land `proxy.reaction_seconds`
//! late, its aim is off by up to `proxy.aim_error_degrees` (from a seeded
//! stream), and it sets the Blowout off only once an enemy is touching.

use std::collections::VecDeque;

use bevy::math::{IVec2, Vec2};

use super::enemies::{Rng, heading, tether::WireState};
use super::grid::{self, Kind, cell_center, cell_of};
use super::sim::{Aim, Input, Phase, Sim};
use super::tuning::ArenaTuning;

/// Enemies closer than this, pixels, push it away.
const ENEMY_REACH: f32 = 64.0;
/// Globs closer than this, coming its way, push it aside.
const GLOB_REACH: f32 = 60.0;
/// Wires closer than this, while they flicker or are live, push it away.
const WIRE_REACH: f32 = 30.0;
/// How far ahead it feels for walls, pixels.
const WALL_FEEL: f32 = 10.0;
/// How much the threats weigh against the goal.
const THREAT_WEIGHT: f32 = 2.0;
/// Close enough to its goal to stand still.
const AT_GOAL: f32 = 3.0;
/// The Blowout goes off with this many enemies inside its radius...
const CROWD: usize = 3;
/// ...or one this close, or a glob this close coming its way.
const POINT_BLANK: f32 = 16.0;
const GLOB_CLOSE: f32 = 24.0;
/// How long the bad autopilot keeps one aim error before picking another.
#[cfg_attr(not(test), allow(dead_code))]
const ERROR_HOLD_SECONDS: f32 = 0.4;

/// The good autopilot's controls for this step (it has no memory).
pub fn input(sim: &Sim, t: &ArenaTuning) -> Input {
    plan(sim, t, false)
}

/// An autopilot with a memory: the good one, or the bad one that reacts
/// late and aims badly (the Stage checks run both).
#[cfg_attr(not(test), allow(dead_code))]
#[derive(Clone, Debug)]
pub struct Pilot {
    bad: bool,
    clock: f32,
    /// Plans made, waiting out the reaction time.
    queue: VecDeque<(f32, Input)>,
    /// The controls it's acting on now.
    now: Input,
    rng: Rng,
    /// Its aim error, in radians, and seconds until it picks another.
    error: f32,
    hold: f32,
}

#[cfg_attr(not(test), allow(dead_code))]
impl Pilot {
    pub fn good() -> Self {
        Self::new(false)
    }

    pub fn bad() -> Self {
        Self::new(true)
    }

    fn new(bad: bool) -> Self {
        Self {
            bad,
            clock: 0.0,
            queue: VecDeque::new(),
            now: Input::default(),
            rng: Rng::seeded("THE HUMAN PROXY"),
            error: 0.0,
            hold: 0.0,
        }
    }

    /// The controls for this step of `dt` seconds.
    pub fn input(&mut self, sim: &Sim, t: &ArenaTuning, dt: f32) -> Input {
        if !self.bad {
            return plan(sim, t, false);
        }
        self.clock += dt;
        self.hold -= dt;
        if self.hold <= 0.0 {
            self.hold = ERROR_HOLD_SECONDS;
            self.error = self.rng.signed() * t.proxy.aim_error_degrees.to_radians();
        }
        let mut planned = plan(sim, t, true);
        if let Some(Aim::Stick(d)) = planned.aim {
            planned.aim = Some(Aim::Stick(Vec2::from_angle(self.error).rotate(d)));
        }
        self.queue.push_back((self.clock, planned));
        while let Some(&(at, input)) = self.queue.front() {
            if at > self.clock - t.proxy.reaction_seconds {
                break;
            }
            self.now = input;
            self.queue.pop_front();
        }
        self.now
    }
}

/// What the autopilot does this step, from what it sees now.
fn plan(sim: &Sim, t: &ArenaTuning, bad: bool) -> Input {
    let layout = sim.layout();
    let hero = sim.hero.pos;
    let body = Vec2::new(t.hero.body.0, t.hero.body.1) / 2.0;
    let dart = Vec2::new(t.dart.hitbox.0, t.dart.hitbox.1) / 2.0;
    let seen = |at: Vec2| layout.clear_line(hero, at, dart);
    let nearest = |a: &Vec2, b: &Vec2| a.distance(hero).total_cmp(&b.distance(hero));

    // Fire: a Reeler with a Stray first, then the nearest enemy in sight.
    let out = || sim.enemies.iter().filter(|e| e.is_out());
    let target = out()
        .filter(|e| e.hooked.is_some() && seen(e.pos))
        .map(|e| e.pos)
        .min_by(nearest)
        .or_else(|| out().filter(|e| seen(e.pos)).map(|e| e.pos).min_by(nearest));
    let aim = target
        .and_then(|at| (at - hero).try_normalize())
        .map(Aim::Stick);

    // The goal.
    let goal = match sim.phase {
        Phase::Play => {
            let stray = sim
                .strays
                .iter()
                .filter(|s| s.is_free())
                .map(|s| s.pos)
                .min_by(nearest);
            let capsule = sim.capsules.iter().map(|c| c.pos).min_by(nearest);
            let hidden = if target.is_none() {
                out().map(|e| e.pos).min_by(nearest)
            } else {
                None
            };
            stray
                .into_iter()
                .chain(capsule)
                .min_by(nearest)
                .or(hidden)
                .unwrap_or_else(|| middle(layout))
        }
        _ => layout.pad_center(),
    };

    // The threats.
    let mut push = Vec2::ZERO;
    for e in sim.enemies.iter().filter(|e| e.harmful()) {
        let away = hero - e.pos;
        let d = away.length();
        if d < ENEMY_REACH && d > 0.0 {
            let w = (ENEMY_REACH - d) / ENEMY_REACH;
            push += away / d * w * w * 3.0;
        }
    }
    let mut glob_close = false;
    for g in &sim.globs {
        let to_hero = hero - g.pos;
        let d = to_hero.length();
        let coming = g.vel.dot(to_hero) > 0.0;
        if d < GLOB_REACH && coming {
            glob_close |= d < GLOB_CLOSE;
            // Step off its line.
            let side = g.vel.perp().normalize_or_zero();
            let sign = if side.dot(to_hero) >= 0.0 { 1.0 } else { -1.0 };
            push += side * sign * (GLOB_REACH - d) / GLOB_REACH * 3.0;
        }
    }
    let (wires, state) = sim.wires();
    if state != WireState::Off {
        for w in &wires {
            let ab = w.to - w.from;
            let k = ((hero - w.from).dot(ab) / ab.length_squared().max(1e-6)).clamp(0.0, 1.0);
            let away = hero - (w.from + ab * k);
            let d = away.length();
            if d < WIRE_REACH && d > 0.0 {
                let w = (WIRE_REACH - d) / WIRE_REACH;
                push += away / d * w * w * 4.0;
            }
        }
    }
    for k in 0..8 {
        let way = Vec2::from_angle(k as f32 * std::f32::consts::FRAC_PI_4);
        if layout.box_blocked(hero + way * WALL_FEEL, body) {
            push -= way * 0.4;
        }
    }

    let to_goal = if hero.distance(goal) > AT_GOAL {
        let dist = layout.distances_to(cell_of(goal));
        heading(layout, &dist, hero, goal, body)
    } else {
        Vec2::ZERO
    };
    let wish = to_goal + push * THREAT_WEIGHT;
    let stick = if wish.length() < 0.15 {
        Vec2::ZERO
    } else {
        wish.normalize()
    };

    // The Blowout.
    let blowout = sim.blowout.is_full()
        && if bad {
            sim.enemies.iter().filter(|e| e.harmful()).any(|e| {
                let reach =
                    e.kind.hitbox() / 2.0 + Vec2::new(t.hero.hitbox.0, t.hero.hitbox.1) / 2.0;
                let d = (e.pos - hero).abs();
                d.x < reach.x + 2.0 && d.y < reach.y + 2.0
            })
        } else {
            let harmful = || {
                sim.enemies
                    .iter()
                    .filter(|e| e.harmful() && e.kind != Kind::Tether)
            };
            harmful()
                .filter(|e| e.pos.distance(hero) <= t.blowout.radius)
                .count()
                >= CROWD
                || harmful().any(|e| e.pos.distance(hero) < POINT_BLANK)
                || glob_close
        };

    Input {
        stick,
        fire: false,
        blowout,
        aim,
    }
}

/// The floor tile nearest the arena's middle.
fn middle(layout: &grid::Layout) -> Vec2 {
    grid::cells()
        .filter(|&c| layout.walkable(c) && !layout.on_pad(cell_center(c)))
        .min_by_key(|c| {
            let d = *c * 2 - IVec2::new(grid::COLS - 1, grid::ROWS - 1);
            d.x * d.x + d.y * d.y
        })
        .map_or(Vec2::ZERO, cell_center)
}
