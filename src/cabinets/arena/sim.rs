//! The arena as plain data with a step function (`docs/cabinets/3-arena.md`,
//! "Building it"): the Hero moving and firing darts, the wave's surges
//! coming out of the Breaches, the enemies, losing a life, the clear and
//! the cage ride to the next arena. It knows nothing of Bevy's world, so
//! it's tested directly, and the Stage checks (slice E) run whole Stages on
//! it without the engine.
//!
//! [`Sim::step`] takes the controls and returns what happened as
//! [`Event`]s; the Bevy side (`play.rs`) turns those into score, sounds,
//! the kit's lost lives and juice. A lost life itself is the kit's: the
//! Bevy side calls [`Sim::restart`] when the kit restarts the Stage.

use std::collections::VecDeque;

use bevy::math::Vec2;

use super::blowout::{Blowout, Pressed};
use super::enemies::spitter::{self, Act};
use super::enemies::tether::{self, Wire, WireState};
use super::enemies::{self, Enemy, Flow, Rng, plodder, reeler, skitter};
use super::grid::{Kind, Layout};
use super::power_ups::{Capsule, Collected, PowerUps};
use super::strays::{Stray, StrayState};
use super::tuning::ArenaTuning;
pub use crate::input::Aim;

/// The longest slice of time one internal step covers, so fast darts and a
/// sped-up debug clock never skip through a wall or an enemy.
const MAX_DT: f32 = 1.0 / 120.0;

/// The Hero's facing before it's put on a pad, where it faces into the
/// arena ([`Layout::way_in`]): up, as from every Stage 1 pad.
pub const FACING_START: Vec2 = Vec2::Y;

/// This step's controls.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Input {
    /// Move: any direction (eight on keys), not normalized.
    pub stick: Vec2,
    /// A is held.
    pub fire: bool,
    /// B is held (the Blowout, slice C1).
    pub blowout: bool,
    /// The right stick's or the mouse's aim, when one is out
    /// ([`Controls::aim_from`](crate::input::Controls::aim_from)).
    pub aim: Option<Aim>,
}

impl Input {
    fn pressed(&self) -> bool {
        self.stick != Vec2::ZERO || self.fire || self.blowout || self.aim.is_some()
    }
}

/// What happened in a step, for the score, sounds, juice and the view.
#[derive(Clone, Debug, PartialEq)]
pub enum Event {
    /// The first press of an arena, or after a respawn.
    Started,
    /// A surge is announced: its Breaches start to glow.
    SurgeWarned {
        surge: usize,
        last: bool,
    },
    /// A Breach starts to glow (a surge's, or one taking over from a Breach
    /// the Hero stood by).
    BreachWarned {
        breach: usize,
    },
    /// An enemy starts to climb out of a Breach.
    Released {
        breach: usize,
    },
    Fired {
        at: Vec2,
        dir: Vec2,
    },
    /// A dart hit an enemy without killing it.
    DartHit {
        id: u32,
        kind: Kind,
        at: Vec2,
    },
    /// A Spitter starts to swell: it spits in a moment.
    Swelled {
        id: u32,
    },
    /// A Spitter spat a glob.
    Spat {
        at: Vec2,
    },
    /// A glob hit a wall or cover.
    GlobSpent {
        at: Vec2,
    },
    /// The Tethers' wires start to flicker.
    WiresWarned,
    /// The Tethers' wires go live.
    WiresLive,
    /// A Plodder burst into two Skitters.
    Split {
        at: Vec2,
    },
    /// A dart hit a wall or cover.
    DartSpent {
        at: Vec2,
    },
    Killed {
        id: u32,
        kind: Kind,
        at: Vec2,
        score: u64,
    },
    /// Something touched the Hero outside its grace.
    HeroHit,
    /// The Ward took a hit instead of the Hero, and broke.
    WardBroke,
    /// A capsule dropped (from a carrier, or ALL SAFE).
    CapsuleDropped {
        at: Vec2,
        letter: char,
    },
    /// The Hero took a capsule: its Power-up, or the medal's `points` when
    /// that one was already at its max (0 otherwise).
    CapsuleTaken {
        at: Vec2,
        letter: char,
        points: u64,
    },
    /// An enemy near the pad went back to its Breach for the respawn.
    PuffedBack {
        at: Vec2,
    },
    /// The wave's last enemy died: the clear bonus with its par bonus.
    WaveCleared {
        bonus: u64,
    },
    /// The Hero stepped on the pad after the clear: the cage goes.
    RideStarted,
    /// Half way through the ride: the next arena is in.
    ArenaChanged,
    /// The last arena's ride is over: the Stage is clear.
    StageDone,
    /// The Hero saved a Stray (`rescued` from a Reeler by killing it);
    /// `count` is how many it has saved in this wave, this one included.
    StraySaved {
        id: u32,
        at: Vec2,
        rescued: bool,
        count: u32,
    },
    /// A Reeler hooked a Stray.
    StrayHooked {
        id: u32,
        at: Vec2,
    },
    /// A Reeler dragged a Stray into a Breach.
    StrayLost {
        id: u32,
        at: Vec2,
    },
    /// Every Stray in the wave saved, none lost.
    AllSafe {
        at: Vec2,
    },
    /// B set the Blowout off.
    Blowout {
        at: Vec2,
    },
    /// B with the meter not full.
    BlowoutDry,
    /// The Blowout's meter is full again.
    BlowoutReady,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Phase {
    Play,
    /// The wave is clear: "CLEAR" shows, then the cage takes the Hero when
    /// it stands on the pad.
    Clear {
        banner: f32,
    },
    /// The cage ride's wipe; the next arena swaps in half way.
    Ride {
        left: f32,
        swapped: bool,
    },
    /// The Stage is clear.
    Done,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Hero {
    pub pos: Vec2,
    /// The way it last moved (eight ways on keys).
    pub facing: Vec2,
    /// While A is held, the aim stays the way it faced when A went down.
    pub lock: Option<Vec2>,
    /// The way the sprite faces: the aim while firing, otherwise the facing.
    pub aiming: Vec2,
    /// Seconds until the next dart.
    pub cooldown: f32,
    /// Seconds left of the blinking grace.
    pub grace: f32,
    /// It moved this step, for its walk frames.
    pub moving: bool,
}

impl Hero {
    /// Standing on `layout`'s pad, facing into the arena.
    fn on_pad(layout: &Layout) -> Self {
        let mut hero = Self::at(layout.pad_center());
        hero.facing = layout.way_in();
        hero.aiming = hero.facing;
        hero
    }

    fn at(pos: Vec2) -> Self {
        Self {
            pos,
            facing: FACING_START,
            lock: None,
            aiming: FACING_START,
            cooldown: 0.0,
            grace: 0.0,
            moving: false,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Dart {
    pub pos: Vec2,
    pub vel: Vec2,
}

/// A Spitter's glob in the air.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Glob {
    pub pos: Vec2,
    pub vel: Vec2,
    /// The Spitter that spat it.
    pub owner: u32,
}

/// An enemy waiting in a Breach to come out.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Queued {
    pub kind: Kind,
    pub surge: usize,
    /// It drops a capsule when it dies.
    pub carrier: bool,
}

/// A Breach in play.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct BreachState {
    /// Seconds of glow left before it lets anything out.
    pub warn: f32,
    /// Who's still to come out, in order.
    pub queue: VecDeque<Queued>,
    /// Seconds until the next one may come out.
    pub gap: f32,
    /// Seconds the Hero has stood near it while it had someone to let out.
    pub held: f32,
}

impl BreachState {
    pub fn glowing(&self) -> bool {
        self.warn > 0.0
    }
}

/// The wave in the current arena.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Wave {
    /// Surges announced so far.
    pub started: usize,
    /// Seconds since the last surge was announced.
    pub clock: f32,
    pub breaches: Vec<BreachState>,
    /// Seconds the Tethers' wires have cycled.
    pub tether_clock: f32,
}

impl Wave {
    fn new(layout: &Layout) -> Self {
        Self {
            started: 0,
            clock: 0.0,
            breaches: vec![BreachState::default(); layout.breaches.len()],
            tether_clock: 0.0,
        }
    }

    fn queued(&self) -> impl Iterator<Item = &Queued> {
        self.breaches.iter().flat_map(|b| b.queue.iter())
    }
}

/// A Stage of arenas in play.
#[derive(Clone, Debug)]
pub struct Sim {
    pub arenas: Vec<Layout>,
    /// The arena playing.
    pub index: usize,
    /// Every enemy's speed is its base speed times this (the Stage's).
    pub speed_factor: f32,
    pub hero: Hero,
    /// The Hero has pressed something since the arena began or the last
    /// respawn. Until it does, nothing moves.
    pub started: bool,
    /// Seconds until the Hero stands on the pad again after a lost life.
    pub respawn: Option<f32>,
    /// The Hero came back from a lost life and hasn't pressed yet: its
    /// grace will hold the Breaches too.
    respawned: bool,
    /// Seconds the Breaches and the surge clock still hold after a respawn.
    pub hold: f32,
    pub phase: Phase,
    pub wave: Wave,
    pub enemies: Vec<Enemy>,
    pub darts: Vec<Dart>,
    pub globs: Vec<Glob>,
    /// Seconds the wave has run, for the par bonus.
    pub wave_seconds: f32,
    /// The Hero's Power-ups, carried from arena to arena (and, through the
    /// Save, from Stage 1 to Stage 2).
    pub power: PowerUps,
    /// Capsules on the floor.
    pub capsules: Vec<Capsule>,
    /// Where the next capsule's letter starts looking in the cycle.
    next_letter: usize,
    /// The arena's Strays, and how many of them the Hero has saved and the
    /// Reelers have taken.
    pub strays: Vec<Stray>,
    pub saved: u32,
    pub lost: u32,
    pub blowout: Blowout,
    next_id: u32,
    flow: Flow,
    rng: Rng,
    /// The Tethers' wires' state this step.
    wire_state: WireState,
    /// The arena's pylons haven't taken their places yet.
    tethers_due: bool,
}

impl Sim {
    pub fn new(arenas: Vec<Layout>, speed_factor: f32) -> Self {
        let wave = Wave::new(&arenas[0]);
        let hero = Hero::on_pad(&arenas[0]);
        let names: String = arenas.iter().map(|a| a.name.as_str()).collect();
        let strays = Stray::for_arena(&arenas[0]);
        let mut sim = Self {
            arenas,
            index: 0,
            speed_factor,
            hero,
            started: false,
            respawn: None,
            respawned: false,
            hold: 0.0,
            phase: Phase::Play,
            wave,
            enemies: Vec::new(),
            darts: Vec::new(),
            globs: Vec::new(),
            wave_seconds: 0.0,
            power: PowerUps::default(),
            capsules: Vec::new(),
            next_letter: 0,
            strays,
            saved: 0,
            lost: 0,
            blowout: Blowout::default(),
            next_id: 0,
            flow: Flow::default(),
            rng: Rng::seeded(&names),
            wire_state: WireState::Off,
            tethers_due: true,
        };
        sim.tethers_due = true;
        sim
    }

    /// The arena's Tether pylons take their places for the wave, at the
    /// first step in it (so before the first press, and with the tuning).
    fn stand_tethers(&mut self, t: &ArenaTuning) {
        if !std::mem::take(&mut self.tethers_due) {
            return;
        }
        let pylons = tether::stand(&self.arenas[self.index], self.next_id, t);
        self.next_id += pylons.len() as u32;
        self.enemies.extend(pylons);
    }

    /// The wires still strung, and where they are in their cycle.
    pub fn wires(&self) -> (Vec<Wire>, WireState) {
        (tether::wires(self.layout(), &self.enemies), self.wire_state)
    }

    /// The same Stage, starting with these Power-ups (from the Save).
    pub fn with_power(mut self, power: PowerUps) -> Self {
        self.power = power;
        self
    }

    pub fn layout(&self) -> &Layout {
        &self.arenas[self.index]
    }

    pub fn is_last(&self) -> bool {
        self.index + 1 >= self.arenas.len()
    }

    /// The Hero is on screen and can move (not respawning or riding).
    pub fn hero_shown(&self) -> bool {
        self.respawn.is_none() && !matches!(self.phase, Phase::Ride { .. } | Phase::Done)
    }

    /// Enemies left in the wave: alive, waiting in a Breach, or in surges
    /// still to come (the strip's counter).
    pub fn enemies_left(&self) -> u32 {
        let later: u32 = self.layout().surges[self.wave.started..]
            .iter()
            .map(|s| s.count())
            .sum();
        let due = if self.tethers_due {
            self.layout().tethers.len() as u32
        } else {
            0
        };
        self.enemies.len() as u32 + self.wave.queued().count() as u32 + later + due
    }

    /// Where the kit's timeline should be: one unit per arena, crept up as
    /// the wave's enemies die, held just short of the next arena's Restart
    /// Point until the ride swaps it in, and at the end once the last
    /// ride is over.
    pub fn mark(&self) -> f32 {
        let at = self.index as f32;
        match self.phase {
            Phase::Done => self.arenas.len() as f32,
            Phase::Ride { swapped: true, .. } => at,
            Phase::Clear { .. } | Phase::Ride { .. } => at + 0.95,
            Phase::Play => {
                let total = self.layout().enemy_total().max(1) as f32;
                at + 0.9 * (1.0 - self.enemies_left() as f32 / total)
            }
        }
    }

    /// Runs the arena for `dt` seconds with these controls.
    pub fn step(&mut self, input: Input, dt: f32, t: &ArenaTuning) -> Vec<Event> {
        let mut events = Vec::new();
        let mut left = dt;
        while left > 0.0 {
            let h = left.min(MAX_DT);
            left -= h;
            self.tick(input, h, t, &mut events);
        }
        // One hit a step is plenty: the kit takes one a frame.
        let mut hit = false;
        events.retain(|e| match e {
            Event::HeroHit if hit => false,
            Event::HeroHit => {
                hit = true;
                true
            }
            _ => true,
        });
        events
    }

    fn tick(&mut self, input: Input, h: f32, t: &ArenaTuning, events: &mut Vec<Event>) {
        self.stand_tethers(t);
        if self.run_ride(h, t, events) {
            return;
        }
        if let Some(r) = self.respawn {
            let r = r - h;
            self.respawn = (r > 0.0).then_some(r);
            return;
        }
        if !self.started {
            if !input.pressed() {
                return;
            }
            self.started = true;
            self.hero.grace = t.hero.grace_seconds;
            if std::mem::take(&mut self.respawned) {
                self.hold = t.hero.grace_seconds;
            }
            events.push(Event::Started);
            if self.phase == Phase::Play && self.wave.started == 0 {
                self.start_surge(t, events);
            }
        }
        self.hero.grace = (self.hero.grace - h).max(0.0);
        self.move_hero(input, h, t);
        self.fire(input, h, t, events);
        match self.phase {
            Phase::Play => {
                self.wave_seconds += h;
                self.run_wave(h, t, events);
                self.run_wires(h, t, events);
                self.run_blowout(input, h, t, events);
                self.move_enemies(h, t, events);
                self.run_reelers(events);
                self.move_darts(h, t, events);
                self.move_globs(h, t, events);
                self.run_capsules(h, t, events);
                self.run_strays(h, t, events);
                self.touch_hero(t, events);
                self.check_clear(t, events);
            }
            Phase::Clear { banner } => {
                self.run_blowout(input, h, t, events);
                self.move_darts(h, t, events);
                self.run_capsules(h, t, events);
                self.run_strays(h, t, events);
                let banner = banner - h;
                if banner <= 0.0 && self.layout().on_pad(self.hero.pos) {
                    self.darts.clear();
                    self.capsules.clear();
                    // Strays still walking to the cage are in it as it goes.
                    for s in &mut self.strays {
                        if matches!(s.state, StrayState::Running { .. }) {
                            s.state = StrayState::Aboard;
                        }
                    }
                    self.phase = Phase::Ride {
                        left: t.clear.ride_seconds,
                        swapped: false,
                    };
                    events.push(Event::RideStarted);
                } else {
                    self.phase = Phase::Clear { banner };
                }
            }
            Phase::Ride { .. } | Phase::Done => {}
        }
    }

    /// The cage ride, if one is on; returns whether it is (nothing else
    /// moves during it).
    fn run_ride(&mut self, h: f32, t: &ArenaTuning, events: &mut Vec<Event>) -> bool {
        match self.phase {
            Phase::Done => true,
            Phase::Ride { left, swapped } => {
                let left = left - h;
                let mut swapped = swapped;
                if !swapped && !self.is_last() && left <= t.clear.ride_seconds / 2.0 {
                    self.next_arena();
                    swapped = true;
                    events.push(Event::ArenaChanged);
                }
                self.phase = if left > 0.0 {
                    Phase::Ride { left, swapped }
                } else if self.is_last() && !swapped {
                    events.push(Event::StageDone);
                    Phase::Done
                } else {
                    Phase::Play
                };
                true
            }
            _ => false,
        }
    }

    fn next_arena(&mut self) {
        self.index += 1;
        self.hero = Hero::on_pad(self.layout());
        self.started = false;
        self.respawned = false;
        self.hold = 0.0;
        self.wave = Wave::new(self.layout());
        self.enemies.clear();
        self.darts.clear();
        self.globs.clear();
        self.wire_state = WireState::Off;
        self.tethers_due = true;
        self.wave_seconds = 0.0;
        self.strays = Stray::for_arena(self.layout());
        self.saved = 0;
        self.lost = 0;
        self.blowout.refill();
    }

    /// After a lost life (the kit's hit-stop is over): the Hero back on the
    /// pad, hidden for the respawn delay, then waiting for a press; every
    /// enemy near the pad back in its Breach; shots gone. Kills and surges
    /// so far stay.
    pub fn restart(&mut self, t: &ArenaTuning) -> Vec<Event> {
        self.blowout.ring = None;
        let mut events = Vec::new();
        let pad = self.layout().pad_center();
        self.hero = Hero::on_pad(self.layout());
        self.darts.clear();
        self.globs.clear();
        self.respawn = Some(t.hero.respawn_delay_seconds);
        self.started = false;
        self.respawned = true;
        self.blowout.refill();
        // A Reeler dragging a Stray keeps it, wherever it is.
        let (near, far): (Vec<Enemy>, Vec<Enemy>) = std::mem::take(&mut self.enemies)
            .into_iter()
            .partition(|e| {
                e.kind != Kind::Tether
                    && e.hooked.is_none()
                    && e.pos.distance(pad) < t.respawn.clear_radius
            });
        self.enemies = far;
        for e in near.into_iter().rev() {
            events.push(Event::PuffedBack { at: e.pos });
            self.wave.breaches[e.breach].queue.push_front(Queued {
                kind: e.kind,
                surge: e.surge,
                carrier: e.carrier,
            });
        }
        for b in &mut self.wave.breaches {
            b.held = 0.0;
        }
        events
    }

    fn move_hero(&mut self, input: Input, h: f32, t: &ArenaTuning) {
        let way = input.stick.try_normalize();
        self.hero.moving = way.is_some();
        let Some(way) = way else { return };
        self.hero.facing = way;
        let half = Vec2::new(t.hero.body.0, t.hero.body.1) / 2.0;
        let layout = &self.arenas[self.index];
        self.hero.pos = layout.slide(self.hero.pos, half, way * t.hero.speed * h);
    }

    /// Darts: the right stick fires its way whatever A does; the mouse aims
    /// at its cursor and A (its left button) fires that way, with no assist;
    /// otherwise A fires the way the Hero faces, and holding A keeps that
    /// aim.
    fn fire(&mut self, input: Input, h: f32, t: &ArenaTuning, events: &mut Vec<Event>) {
        let hero = &mut self.hero;
        hero.cooldown = (hero.cooldown - h).max(0.0);
        let aim = input.aim.and_then(|a| {
            let d = a.direction().try_normalize()?;
            Some(match a {
                Aim::Stick(_) => Aim::Stick(d),
                Aim::Mouse(_) => Aim::Mouse(d),
            })
        });
        let (dir, assist) = match aim {
            Some(Aim::Stick(d)) => {
                hero.lock = None;
                (Some(d), t.aim.stick_assist_degrees)
            }
            Some(Aim::Mouse(d)) => {
                hero.lock = None;
                hero.aiming = d;
                (input.fire.then_some(d), 0.0)
            }
            None if input.fire => (
                Some(*hero.lock.get_or_insert(hero.facing)),
                t.aim.assist_degrees,
            ),
            None => {
                hero.lock = None;
                (None, 0.0)
            }
        };
        hero.aiming = match aim {
            Some(Aim::Mouse(d)) => d,
            _ => dir.unwrap_or(hero.facing),
        };
        let Some(dir) = dir else { return };
        if hero.cooldown > 0.0 {
            return;
        }
        hero.cooldown = 1.0 / self.power.rate(t);
        let at = hero.pos;
        let layout = &self.arenas[self.index];
        let half = Vec2::new(t.dart.hitbox.0, t.dart.hitbox.1) / 2.0;
        let dir = assisted(
            layout,
            &self.enemies,
            at,
            dir,
            assist,
            t.aim.assist_range,
            half,
        );
        for way in self.power.spread(dir, &t.power_ups) {
            self.darts.push(Dart {
                pos: at,
                vel: way * t.dart.speed,
            });
        }
        events.push(Event::Fired { at, dir });
    }

    /// Announces the next surge: its enemies queue in its Breaches,
    /// round-robin, and each Breach glows.
    fn start_surge(&mut self, t: &ArenaTuning, events: &mut Vec<Event>) {
        let k = self.wave.started;
        let surges = &self.arenas[self.index].surges;
        let Some(surge) = surges.get(k) else { return };
        let last = k + 1 == surges.len();
        let carrier = self.arenas[self.index]
            .carrier
            .filter(|c| c.surge == k)
            .map(|c| c.index);
        for (i, (kind, b)) in surge.releases().into_iter().enumerate() {
            self.wave.breaches[b].queue.push_back(Queued {
                kind,
                surge: k,
                carrier: carrier == Some(i),
            });
        }
        for &b in &surge.breaches {
            let state = &mut self.wave.breaches[b];
            if !state.glowing() {
                state.warn = t.breach.warn_seconds;
                events.push(Event::BreachWarned { breach: b });
            }
        }
        self.wave.started = k + 1;
        self.wave.clock = 0.0;
        events.push(Event::SurgeWarned { surge: k, last });
    }

    /// Enemies of surge `k` alive or still to come out.
    fn left_in_surge(&self, k: usize) -> usize {
        self.enemies.iter().filter(|e| e.surge == k).count()
            + self.wave.queued().filter(|q| q.surge == k).count()
    }

    /// The surges and the Breaches: the next surge comes when this one is
    /// nearly dead or has run long enough; each Breach glows, then lets its
    /// enemies out a gap apart, holding while the Hero is near or the arena
    /// is full.
    fn run_wave(&mut self, h: f32, t: &ArenaTuning, events: &mut Vec<Event>) {
        if self.hold > 0.0 {
            self.hold = (self.hold - h).max(0.0);
            return;
        }
        if self.wave.started == 0 {
            self.start_surge(t, events);
        }
        self.wave.clock += h;
        let surges = self.arenas[self.index].surges.len();
        if self.wave.started < surges
            && (self.wave.clock >= t.surge.max_gap_seconds
                || self.left_in_surge(self.wave.started - 1) <= t.surge.next_at_left as usize)
        {
            self.start_surge(t, events);
        }
        for b in 0..self.wave.breaches.len() {
            self.run_breach(b, h, t, events);
        }
    }

    fn run_breach(&mut self, b: usize, h: f32, t: &ArenaTuning, events: &mut Vec<Event>) {
        let layout = &self.arenas[self.index];
        let state = &mut self.wave.breaches[b];
        let Some(&next) = state.queue.front() else {
            state.held = 0.0;
            state.gap = 0.0;
            return;
        };
        if state.warn > 0.0 {
            state.warn -= h;
            return;
        }
        state.gap -= h;
        if state.gap > 0.0 || self.enemies.len() >= t.max_alive as usize {
            return;
        }
        let breach = &layout.breaches[b];
        if self.hero.pos.distance(breach.mouth) < t.breach.min_hero_distance {
            state.held += h;
            if state.held < t.breach.hold_seconds {
                return;
            }
            state.held = 0.0;
            // The surge's Breach furthest from the Hero takes them, after
            // its own glow.
            let hero = self.hero.pos;
            let far = layout.surges[next.surge]
                .breaches
                .iter()
                .copied()
                .max_by(|&x, &y| {
                    let dx = layout.breaches[x].mouth.distance(hero);
                    let dy = layout.breaches[y].mouth.distance(hero);
                    dx.total_cmp(&dy)
                })
                .unwrap_or(b);
            if far != b {
                let moved: Vec<Queued> = state.queue.drain(..).collect();
                let target = &mut self.wave.breaches[far];
                target.queue.extend(moved);
                if !target.glowing() {
                    target.warn = t.breach.warn_seconds;
                    events.push(Event::BreachWarned { breach: far });
                }
            }
            return;
        }
        state.held = 0.0;
        state.queue.pop_front();
        state.gap = t.breach.release_gap_seconds;
        let mut enemy = Enemy::new(self.next_id, next.kind, breach.crack, breach.mouth, t);
        self.next_id += 1;
        enemy.breach = b;
        enemy.surge = next.surge;
        enemy.carrier = next.carrier;
        self.enemies.push(enemy);
        events.push(Event::Released { breach: b });
    }

    fn move_enemies(&mut self, h: f32, t: &ArenaTuning, events: &mut Vec<Event>) {
        let layout = &self.arenas[self.index];
        let hero = self.hero.pos;
        let dist = self.flow.toward(layout, self.index, hero).to_vec();
        reeler::choose_targets(&mut self.enemies, &self.strays);
        let pushes = enemies::spacing_pushes(&self.enemies, t.enemy.spacing);
        let (flow, strays, index) = (&mut self.flow, &self.strays, self.index);
        for (e, push) in self.enemies.iter_mut().zip(pushes) {
            e.flash = (e.flash - h).max(0.0);
            e.age += h;
            if e.kind == Kind::Tether {
                continue;
            }
            if e.emerge > 0.0 {
                e.emerge = (e.emerge - h).max(0.0);
                let done = 1.0 - e.emerge / t.breach.emerge_seconds.max(1e-6);
                e.pos = e.from.lerp(e.to, done);
                continue;
            }
            let wish = match e.kind {
                Kind::Lurcher => enemies::lurcher::wish(layout, &dist, e, hero),
                Kind::Plodder => plodder::wish(layout, &dist, e, hero),
                Kind::Skitter => skitter::wish(layout, &dist, e, hero, &mut self.rng, h, t),
                Kind::Spitter => {
                    let id = e.id;
                    let out = self.globs.iter().filter(|g| g.owner == id).count();
                    let (wish, act) = spitter::think(layout, &dist, e, hero, out, h, t);
                    match act {
                        Some(Act::Swell) => events.push(Event::Swelled { id }),
                        Some(Act::Spit(way)) => {
                            self.globs.push(Glob {
                                pos: e.pos,
                                vel: way * t.spitter.shot_speed,
                                owner: id,
                            });
                            events.push(Event::Spat { at: e.pos });
                        }
                        None => {}
                    }
                    wish
                }
                Kind::Tether => Vec2::ZERO,
                Kind::Reeler => reeler::wish(layout, flow, index, e, strays, hero),
            };
            let speed = e.speed(t) * self.speed_factor;
            let vel = enemies::capped(wish, push, speed);
            if let Some(way) = wish.try_normalize() {
                e.facing = way;
            }
            e.pos = enemies::step_round(layout, e.pos, e.kind.hitbox() / 2.0, vel * h);
        }
    }

    fn move_darts(&mut self, h: f32, t: &ArenaTuning, events: &mut Vec<Event>) {
        let half = Vec2::new(t.dart.hitbox.0, t.dart.hitbox.1) / 2.0;
        let mut kept = Vec::with_capacity(self.darts.len());
        for mut dart in std::mem::take(&mut self.darts) {
            dart.pos += dart.vel * h;
            if self.arenas[self.index].box_blocked(dart.pos, half) {
                events.push(Event::DartSpent { at: dart.pos });
                continue;
            }
            let hit = self
                .enemies
                .iter()
                .position(|e| e.is_out() && e.touches(dart.pos, half));
            let Some(i) = hit else {
                kept.push(dart);
                continue;
            };
            if !self.damage(i, t.dart.damage, t, events) {
                let e = &self.enemies[i];
                events.push(Event::DartHit {
                    id: e.id,
                    kind: e.kind,
                    at: dart.pos,
                });
            }
        }
        self.darts = kept;
    }

    /// Enemy `i` takes `amount` damage and flashes; returns whether it
    /// died. A dead Plodder bursts into two dazed Skitters.
    pub fn damage(
        &mut self,
        i: usize,
        amount: u32,
        t: &ArenaTuning,
        events: &mut Vec<Event>,
    ) -> bool {
        let e = &mut self.enemies[i];
        e.hp = e.hp.saturating_sub(amount);
        e.flash = t.juice.hit_flash_seconds;
        if e.hp > 0 {
            return false;
        }
        let e = self.enemies.remove(i);
        events.push(Event::Killed {
            id: e.id,
            kind: e.kind,
            at: e.pos,
            score: e.kind.score(t),
        });
        if e.carrier {
            self.drop_capsule(e.pos, t, events);
        }
        self.rescue(e.hooked, t, events);
        if e.kind == Kind::Plodder {
            let ids = [self.next_id, self.next_id + 1];
            self.next_id += 2;
            let layout = &self.arenas[self.index];
            self.enemies.extend(plodder::split(layout, &e, ids, t));
            events.push(Event::Split { at: e.pos });
        }
        true
    }

    /// The Tethers' wires cycle while the wave runs (a lost life doesn't
    /// reset them).
    fn run_wires(&mut self, h: f32, t: &ArenaTuning, events: &mut Vec<Event>) {
        self.wave.tether_clock += h;
        let state = tether::state_at(self.wave.tether_clock, t);
        if state == self.wire_state {
            return;
        }
        self.wire_state = state;
        if tether::wires(self.layout(), &self.enemies).is_empty() {
            return;
        }
        match state {
            WireState::Warning => events.push(Event::WiresWarned),
            WireState::Live => events.push(Event::WiresLive),
            WireState::Off => {}
        }
    }

    /// Globs fly until they hit a wall, cover or the Hero (outside its
    /// grace, where they pass through it).
    fn move_globs(&mut self, h: f32, t: &ArenaTuning, events: &mut Vec<Event>) {
        let layout = &self.arenas[self.index];
        let half = spitter::glob_half();
        let hero = Vec2::new(t.hero.hitbox.0, t.hero.hitbox.1) / 2.0 + half;
        let open = self.hero.grace <= 0.0;
        let mut hurt = false;
        self.globs.retain_mut(|g| {
            g.pos += g.vel * h;
            if layout.box_blocked(g.pos, half) {
                events.push(Event::GlobSpent { at: g.pos });
                return false;
            }
            let d = (g.pos - self.hero.pos).abs();
            if open && !hurt && d.x < hero.x && d.y < hero.y {
                hurt = true;
                return false;
            }
            true
        });
        if hurt {
            self.hurt_hero(t, events);
        }
    }

    fn touch_hero(&mut self, t: &ArenaTuning, events: &mut Vec<Event>) {
        if self.hero.grace > 0.0 {
            return;
        }
        let half = Vec2::new(t.hero.hitbox.0, t.hero.hitbox.1) / 2.0;
        let touched = self
            .enemies
            .iter()
            .any(|e| e.harmful() && e.touches(self.hero.pos, half));
        let wired = self.wire_state == WireState::Live
            && tether::wires(self.layout(), &self.enemies)
                .iter()
                .any(|w| w.touches(self.hero.pos, half, t.tether.wire_width));
        if touched || wired {
            self.hurt_hero(t, events);
        }
    }

    /// Something hurt the Hero outside its grace: the Ward takes it and
    /// breaks, with a short blink, or the Hero is hit. Every hazard (an
    /// enemy, a glob, a live wire) comes through here.
    pub fn hurt_hero(&mut self, t: &ArenaTuning, events: &mut Vec<Event>) {
        if std::mem::take(&mut self.power.ward) {
            self.hero.grace = t.power_ups.ward_blink_seconds;
            events.push(Event::WardBroke);
        } else {
            events.push(Event::HeroHit);
        }
    }

    /// Drops a capsule at `at` with the next letter in the cycle: where a
    /// carrier died, or where an ALL SAFE wave's last Stray was saved.
    pub fn drop_capsule(&mut self, at: Vec2, t: &ArenaTuning, events: &mut Vec<Event>) {
        let (letter, next) = self.power.next_letter(self.next_letter, &t.power_ups);
        self.next_letter = next;
        self.capsules.push(Capsule {
            id: self.next_id,
            pos: at,
            letter,
            left: t.capsule.seconds,
        });
        self.next_id += 1;
        events.push(Event::CapsuleDropped { at, letter });
    }

    /// Capsules time out, or the Hero walks over them: its Power-up, or the
    /// medal's points if that one is already at its max.
    fn run_capsules(&mut self, h: f32, t: &ArenaTuning, events: &mut Vec<Event>) {
        let half = Vec2::new(t.hero.body.0, t.hero.body.1) / 2.0;
        let hero = self.hero.pos;
        let power = &mut self.power;
        self.capsules.retain_mut(|c| {
            if c.touches(hero, half) {
                let points = match power.collect(c.letter, &t.power_ups) {
                    Collected::Upgraded => 0,
                    Collected::Maxed => t.score.maxed_power_up,
                };
                events.push(Event::CapsuleTaken {
                    at: c.pos,
                    letter: c.letter,
                    points,
                });
                return false;
            }
            c.left -= h;
            c.left > 0.0
        });
    }

    fn check_clear(&mut self, t: &ArenaTuning, events: &mut Vec<Event>) {
        if self.phase != Phase::Play || self.enemies_left() > 0 {
            return;
        }
        self.globs.clear();
        let under = (self.layout().par - self.wave_seconds).max(0.0).floor() as u64;
        // Strays still on the floor walk to the cage by themselves.
        for s in &mut self.strays {
            if s.is_free() {
                s.state = StrayState::Running { scored: false };
            }
        }
        self.phase = Phase::Clear {
            banner: t.clear.banner_seconds,
        };
        events.push(Event::WaveCleared {
            bonus: t.score.wave_clear + t.score.par_bonus * under,
        });
    }

    /// A dead Reeler's Stray (`hooked`) is freed and saved on the spot.
    fn rescue(&mut self, hooked: Option<u32>, t: &ArenaTuning, events: &mut Vec<Event>) {
        if let Some(sid) = hooked
            && let Some(k) = self.strays.iter().position(|s| s.id == sid)
        {
            self.save(k, true, t, events);
        }
    }

    /// The Hero saves Stray `k`: it runs for the cage, charges the Blowout,
    /// and the last of the wave's, with none lost, is ALL SAFE.
    fn save(&mut self, k: usize, rescued: bool, t: &ArenaTuning, events: &mut Vec<Event>) {
        let s = &mut self.strays[k];
        s.state = StrayState::Running { scored: true };
        let at = s.pos;
        self.saved += 1;
        events.push(Event::StraySaved {
            id: s.id,
            at,
            rescued,
            count: self.saved,
        });
        if self.blowout.charge(t.blowout.stray_charge) {
            events.push(Event::BlowoutReady);
        }
        if self.lost == 0 && self.saved as usize == self.strays.len() {
            events.push(Event::AllSafe { at });
            self.drop_capsule(at, t, events);
        }
    }

    /// The Strays: the free ones wander until the Hero touches them, the
    /// saved ones run for the cage.
    fn run_strays(&mut self, h: f32, t: &ArenaTuning, events: &mut Vec<Event>) {
        let layout = &self.arenas[self.index];
        let pad = self
            .flow
            .toward(layout, self.index, layout.pad_center())
            .to_vec();
        let half = Vec2::new(t.hero.body.0, t.hero.body.1) / 2.0;
        let saving = self.phase == Phase::Play;
        let mut saved = Vec::new();
        for (k, s) in self.strays.iter_mut().enumerate() {
            s.age += h;
            match s.state {
                StrayState::Wandering if saving && s.touches(self.hero.pos, half) => saved.push(k),
                StrayState::Wandering => s.wander(layout, h, t, &mut self.rng),
                StrayState::Running { .. } => {
                    s.run_to_cage(layout, &pad, h, t);
                }
                _ => {}
            }
        }
        for k in saved {
            self.save(k, false, t, events);
        }
    }

    /// Reelers hook the Stray they reach and drag it; one that gets its
    /// Stray to a Breach drops into it, and the Stray is lost.
    fn run_reelers(&mut self, events: &mut Vec<Event>) {
        let layout = &self.arenas[self.index];
        let mut gone = Vec::new();
        for e in self.enemies.iter_mut() {
            if e.kind != Kind::Reeler || !e.is_out() {
                continue;
            }
            if let Some(sid) = e.hooked {
                let Some(s) = self.strays.iter_mut().find(|s| s.id == sid) else {
                    continue;
                };
                s.pos = e.pos - e.facing * 6.0;
                let mouth = reeler::nearest_mouth(layout, &mut self.flow, self.index, e.pos);
                if mouth.is_some_and(|m| e.pos.distance(m) <= reeler::INTO_BREACH) {
                    s.state = StrayState::Lost;
                    self.lost += 1;
                    gone.push(e.id);
                    events.push(Event::StrayLost { id: sid, at: s.pos });
                }
            } else if let Some(sid) = e.target
                && let Some(s) = self.strays.iter_mut().find(|s| s.id == sid)
                && s.is_free()
                && s.touches(e.pos, e.kind.hitbox() / 2.0)
            {
                s.state = StrayState::Hooked(e.id);
                e.hooked = Some(sid);
                e.target = None;
                events.push(Event::StrayHooked { id: sid, at: s.pos });
            }
        }
        self.enemies.retain(|e| !gone.contains(&e.id));
    }

    /// B: the Blowout goes off when full (a dry click when not); the meter
    /// recharges while the wave runs; the ring hurts each enemy it reaches
    /// once.
    fn run_blowout(&mut self, input: Input, h: f32, t: &ArenaTuning, events: &mut Vec<Event>) {
        match self.blowout.press(input.blowout, self.hero.pos) {
            Pressed::Fired => events.push(Event::Blowout { at: self.hero.pos }),
            Pressed::Dry => events.push(Event::BlowoutDry),
            Pressed::Nothing => {}
        }
        if self.phase == Phase::Play
            && self
                .blowout
                .charge(h / t.blowout.recharge_seconds.max(1e-6))
        {
            events.push(Event::BlowoutReady);
        }
        let Some(ring) = self.blowout.grow(h, t) else {
            return;
        };
        let (at, radius) = (ring.at, ring.radius(t));
        let reached: Vec<u32> = self
            .enemies
            .iter()
            .filter(|e| e.is_out() && !ring.hit.contains(&e.id))
            .filter(|e| e.pos.distance(at) <= radius + e.kind.hitbox().x / 2.0)
            .map(|e| e.id)
            .collect();
        ring.hit.extend(&reached);
        let before: Vec<u32> = self.enemies.iter().map(|e| e.id).collect();
        // Enemy shots inside the ring vanish.
        self.globs.retain(|g| g.pos.distance(at) > radius);
        for id in reached {
            let Some(i) = self.enemies.iter().position(|e| e.id == id) else {
                continue;
            };
            self.damage(i, t.blowout.damage, t, events);
        }
        // A Plodder's split Skitters are spared by the ring that split it.
        if let Some(ring) = self.blowout.ring.as_mut() {
            ring.hit.extend(
                self.enemies
                    .iter()
                    .map(|e| e.id)
                    .filter(|id| !before.contains(id)),
            );
        }
    }

    /// Developer key `N`: every enemy dies and the rest never come, so the
    /// wave clears (no score for them).
    pub fn kill_all(&mut self, t: &ArenaTuning) -> Vec<Event> {
        let mut events = Vec::new();
        if self.phase != Phase::Play {
            return events;
        }
        self.started = true;
        self.respawn = None;
        self.wave.started = self.layout().surges.len();
        for b in &mut self.wave.breaches {
            *b = BreachState::default();
        }
        for e in std::mem::take(&mut self.enemies) {
            events.push(Event::Killed {
                id: e.id,
                kind: e.kind,
                at: e.pos,
                score: 0,
            });
            self.rescue(e.hooked, t, &mut events);
        }
        self.check_clear(t, &mut events);
        events
    }

    /// Developer keys `1`–`4`: announce surge `k` (0-based) now, with any
    /// before it that haven't come yet.
    pub fn force_surge(&mut self, k: usize, t: &ArenaTuning) -> Vec<Event> {
        let mut events = Vec::new();
        if self.phase != Phase::Play || self.respawn.is_some() {
            return events;
        }
        if !self.started {
            self.started = true;
            self.hero.grace = t.hero.grace_seconds;
            events.push(Event::Started);
        }
        while self.wave.started <= k && self.wave.started < self.layout().surges.len() {
            self.start_surge(t, &mut events);
        }
        events
    }
}

/// The points an event pays (the doc's Scoring table, less the Stage clear
/// and no-miss bonuses, which `mod.rs` pays at the Stage clear). The Bevy
/// side and the Stage checks both score through this.
pub fn points(event: &Event, t: &ArenaTuning) -> u64 {
    match event {
        Event::Killed { score, .. } => *score,
        Event::CapsuleTaken { points, .. } => *points,
        Event::WaveCleared { bonus } => *bonus,
        Event::StraySaved { rescued, .. } => {
            t.score.stray + if *rescued { t.score.snatch_save } else { 0 }
        }
        Event::AllSafe { .. } => t.score.all_safe,
        _ => 0,
    }
}

/// The aim assist: a dart fired within `degrees` of an enemy that's within
/// `range`, with nothing in the way, goes straight at the nearest such
/// enemy instead (`dart` is a dart's half size, for the clear line). No
/// assist at all for 0°.
pub fn assisted(
    layout: &Layout,
    enemies: &[Enemy],
    from: Vec2,
    dir: Vec2,
    degrees: f32,
    range: f32,
    dart: Vec2,
) -> Vec2 {
    if degrees <= 0.0 {
        return dir;
    }
    let cos = degrees.to_radians().cos();
    enemies
        .iter()
        .filter(|e| e.is_out())
        .filter_map(|e| {
            let to = e.pos - from;
            let d = to.length();
            (d > 0.0
                && d <= range
                && to.dot(dir) / d >= cos
                && layout.clear_line(from, e.pos, dart))
            .then_some((d, to / d))
        })
        .min_by(|a, b| a.0.total_cmp(&b.0))
        .map_or(dir, |(_, way)| way)
}
