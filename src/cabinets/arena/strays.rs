//! The Strays as plain data (`docs/cabinets/3-arena.md`, "Strays"): the
//! people the Static took, wandering dazed round where they start until
//! the Hero touches one, which sends it running for the cage. Only a
//! Reeler can take one (`enemies/reeler.rs`).

use bevy::math::Vec2;

use super::enemies::{Rng, heading};
use super::grid::{Layout, TILE, cell_center, cell_of};
use super::tuning::ArenaTuning;

/// A Stray's size in pixels (the doc's Art table): what the Hero touches.
pub const SIZE: Vec2 = Vec2::new(8.0, 10.0);
/// Close enough to the pad's middle to climb into the cage.
const ABOARD: f32 = 3.0;
/// Seconds a wandering Stray stands still between walks: the shortest,
/// and how much longer it can be.
const PAUSE: (f32, f32) = (1.0, 1.5);

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum StrayState {
    /// Dazed, wandering round its start.
    Wandering,
    /// Hooked by the Reeler with this id and being dragged to a Breach.
    Hooked(u32),
    /// Running for the cage; `scored` unless it walked there by itself
    /// after the clear.
    Running { scored: bool },
    /// In the cage.
    Aboard,
    /// Dragged into a Breach.
    Lost,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Stray {
    /// Its place in the arena's Stray list, for the view.
    pub id: u32,
    pub pos: Vec2,
    /// The middle of the tile it started on.
    pub home: Vec2,
    pub state: StrayState,
    /// Where it's wandering to.
    goal: Vec2,
    /// Seconds it stands still before the next walk.
    pause: f32,
    /// Seconds since the arena began, for its frames.
    pub age: f32,
}

impl Stray {
    pub fn new(id: u32, home: Vec2) -> Self {
        Self {
            id,
            pos: home,
            home,
            state: StrayState::Wandering,
            goal: home,
            pause: PAUSE.0 * (1.0 + id as f32 * 0.37),
            age: 0.0,
        }
    }

    /// The arena's Strays, on their start tiles.
    pub fn for_arena(layout: &Layout) -> Vec<Self> {
        layout
            .strays
            .iter()
            .enumerate()
            .map(|(i, &c)| Self::new(i as u32, cell_center(c)))
            .collect()
    }

    /// On the floor and free: the Hero can save it, a Reeler can take it.
    pub fn is_free(&self) -> bool {
        self.state == StrayState::Wandering
    }

    /// Whether a box at `at` of half size `half` touches it.
    pub fn touches(&self, at: Vec2, half: Vec2) -> bool {
        let reach = SIZE / 2.0 + half;
        let d = (self.pos - at).abs();
        d.x < reach.x && d.y < reach.y
    }

    /// Wanders slowly round its home: a walk to a spot within
    /// `wander_tiles`, a pause, another.
    pub fn wander(&mut self, layout: &Layout, h: f32, t: &ArenaTuning, rng: &mut Rng) {
        if self.pause > 0.0 {
            self.pause -= h;
            if self.pause <= 0.0 {
                self.goal = self.pick_goal(layout, t, rng);
            }
            return;
        }
        let to = self.goal - self.pos;
        let step = t.stray.speed * h;
        if to.length() <= step {
            self.pos = self.goal;
            self.pause = PAUSE.0 + rng.next() * PAUSE.1;
            return;
        }
        let half = SIZE / 2.0;
        let next = layout.slide(self.pos, half, to.normalize() * step);
        if next == self.pos {
            // Stuck on something: stand and pick again.
            self.pause = PAUSE.0;
        }
        self.pos = next;
    }

    fn pick_goal(&self, layout: &Layout, t: &ArenaTuning, rng: &mut Rng) -> Vec2 {
        let reach = t.stray.wander_tiles as f32 * TILE;
        for _ in 0..6 {
            let offset = Vec2::new(rng.next() * 2.0 - 1.0, rng.next() * 2.0 - 1.0) * reach;
            let goal = self.home + offset;
            if layout.walkable(cell_of(goal))
                && !layout.box_blocked(goal, SIZE / 2.0)
                && layout.clear_line(self.pos, goal, SIZE / 2.0)
            {
                return goal;
            }
        }
        self.home
    }

    /// Runs for the cage by its shortest path; returns whether it climbed
    /// in.
    pub fn run_to_cage(&mut self, layout: &Layout, dist: &[u32], h: f32, t: &ArenaTuning) -> bool {
        let pad = layout.pad_center();
        if self.pos.distance(pad) <= ABOARD.max(t.stray.run_speed * h) {
            self.pos = pad;
            self.state = StrayState::Aboard;
            return true;
        }
        let half = SIZE / 2.0;
        let way = heading(layout, dist, self.pos, pad, half);
        self.pos = layout.slide(self.pos, half, way * t.stray.run_speed * h);
        false
    }
}

#[cfg(test)]
mod tests {
    use super::super::grid::tests::{ONE_SURGE, arena};
    use super::*;

    #[test]
    fn a_stray_wanders_slowly_and_stays_near_home() {
        let t = ArenaTuning::default();
        let a = arena(&["", "", "", "", "     s"], ONE_SURGE);
        let mut s = Stray::for_arena(&a).remove(0);
        let home = s.home;
        let mut rng = Rng::seeded("WANDER");
        let mut moved = false;
        let mut last = s.pos;
        for _ in 0..(60 * 30) {
            s.wander(&a, 1.0 / 60.0, &t, &mut rng);
            let step = s.pos.distance(last);
            assert!(step <= t.stray.speed / 60.0 + 1e-3, "{step}");
            moved |= step > 0.0;
            last = s.pos;
            let reach = (t.stray.wander_tiles as f32 + 0.01) * TILE * 2f32.sqrt();
            assert!(
                s.pos.distance(home) <= reach,
                "{} from home",
                s.pos.distance(home)
            );
        }
        assert!(moved);
    }

    #[test]
    fn a_saved_stray_runs_to_the_cage_and_climbs_in() {
        let t = ArenaTuning::default();
        let a = arena(&["", "", "", "", "", "", "", "", "", "", "  s"], ONE_SURGE);
        let mut s = Stray::for_arena(&a).remove(0);
        s.state = StrayState::Running { scored: true };
        let dist = a.distances_to(cell_of(a.pad_center()));
        let mut seconds = 0.0;
        while !s.run_to_cage(&a, &dist, 1.0 / 60.0, &t) {
            seconds += 1.0 / 60.0;
            assert!(seconds < 5.0, "stuck at {}", s.pos);
        }
        assert_eq!(s.state, StrayState::Aboard);
        assert_eq!(s.pos, a.pad_center());
    }
}
