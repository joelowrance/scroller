//! How the Hero runs (`docs/cabinets/2-maze.md`, "The Hero on foot"), as
//! plain data so it is unit-tested: along tile centres, one axis at a time,
//! keeping on until something stops it. A perpendicular press waits (the
//! turn buffer) for the next centre where that way is open, a turn pressed
//! just past a centre snaps back and turns (the corner grace), reversing is
//! instant.

use bevy::math::{IVec2, Vec2};

use super::grid::{Maze, Mover, TILE, cell_center};
use super::tuning::HeroTuning;

#[derive(Clone, Debug, PartialEq)]
pub struct Runner {
    /// The cell it is in, or leaving.
    pub cell: IVec2,
    /// The cell it is moving into, if any.
    pub target: Option<IVec2>,
    /// How far from `cell` to `target`, 0 to 1.
    pub progress: f32,
    /// The way it keeps running; zero before the first press.
    pub heading: IVec2,
    /// The way it faces (its last move, or up at the start).
    pub facing: IVec2,
    /// A perpendicular press waiting for the next open centre, and how long
    /// it still waits.
    buffered: Option<(IVec2, f32)>,
}

impl Runner {
    /// Standing still at `cell`, facing up the maze.
    pub fn at(cell: IVec2) -> Self {
        Self {
            cell,
            target: None,
            progress: 0.0,
            heading: IVec2::ZERO,
            facing: super::grid::UP,
            buffered: None,
        }
    }

    pub fn position(&self) -> Vec2 {
        let from = cell_center(self.cell);
        match self.target {
            Some(to) => from.lerp(cell_center(to), self.progress),
            None => from,
        }
    }

    pub fn is_moving(&self) -> bool {
        self.target.is_some()
    }

    fn reverse(&mut self) {
        if let Some(to) = self.target {
            self.target = Some(self.cell);
            self.cell = to;
            self.progress = 1.0 - self.progress;
        }
        self.heading = -self.heading;
        self.facing = self.heading;
    }

    /// One frame: `wish` is the direction pressed (a grid step, or zero),
    /// `speed` pixels per second. Returns the cells whose centres the Hero
    /// reached, in order.
    pub fn advance(
        &mut self,
        maze: &Maze,
        wish: IVec2,
        dt: f32,
        speed: f32,
        t: &HeroTuning,
    ) -> Vec<IVec2> {
        let mut moved = Vec::new();
        if let Some((_, left)) = &mut self.buffered {
            *left -= dt;
            if *left <= 0.0 {
                self.buffered = None;
            }
        }
        if wish != IVec2::ZERO && wish != self.heading {
            if self.heading != IVec2::ZERO && wish == -self.heading {
                self.reverse();
                self.buffered = None;
            } else if self.target.is_some()
                && self.progress * TILE <= t.corner_grace
                && maze.can_step(self.cell, wish, Mover::Hero)
            {
                // Just past a centre: snap back to it and turn.
                self.target = None;
                self.progress = 0.0;
                self.heading = wish;
                self.buffered = None;
            } else {
                self.buffered = Some((wish, t.turn_buffer_seconds));
            }
        }

        let mut travel = speed * dt / TILE;
        loop {
            match self.target {
                None => {
                    if let Some((way, _)) = self.buffered
                        && maze.can_step(self.cell, way, Mover::Hero)
                    {
                        self.heading = way;
                        self.buffered = None;
                    }
                    if self.heading == IVec2::ZERO
                        || !maze.can_step(self.cell, self.heading, Mover::Hero)
                    {
                        break;
                    }
                    self.target = Some(self.cell + self.heading);
                    self.facing = self.heading;
                }
                // The way ahead closed mid-step: back to the centre it
                // left, and stop there.
                Some(to) if !maze.can_step(self.cell, to - self.cell, Mover::Hero) => {
                    self.reverse();
                    self.heading = IVec2::ZERO;
                }
                Some(_) => {}
            }
            if travel <= 0.0 {
                break;
            }
            let need = 1.0 - self.progress;
            if travel < need {
                self.progress += travel;
                break;
            }
            travel -= need;
            self.cell = self.target.take().expect("moving");
            self.progress = 0.0;
            moved.push(self.cell);
        }
        moved
    }
}

#[cfg(test)]
mod tests {
    use super::super::grid::tests::spec;
    use super::super::grid::{DOWN, LEFT, RIGHT, UP};
    use super::*;

    const DT: f32 = 1.0 / 60.0;
    const SPEED: f32 = 60.0;

    fn t() -> HeroTuning {
        HeroTuning::default()
    }

    /// Runs `frames` frames holding `wish`; returns the cells arrived in.
    fn run(r: &mut Runner, maze: &Maze, wish: IVec2, frames: usize) -> Vec<IVec2> {
        let mut cells = Vec::new();
        for _ in 0..frames {
            cells.extend(r.advance(maze, wish, DT, SPEED, &t()));
        }
        cells
    }

    /// A row from the start at (1, 4) to the far wall, crossed by a column
    /// at (4, 4).
    fn plus() -> Maze {
        Maze::parse(&spec(&[
            "#",
            "#=#",
            "#C#",
            "####.#",
            "#S.....P#",
            "####.#",
            "####.#",
        ]))
        .unwrap()
    }

    #[test]
    fn nothing_moves_before_the_first_press() {
        let m = plus();
        let mut r = Runner::at(m.start);
        assert!(run(&mut r, &m, IVec2::ZERO, 60).is_empty());
        assert_eq!(r.position(), cell_center(m.start));
    }

    #[test]
    fn it_runs_five_tiles_a_second_and_keeps_running_to_a_wall() {
        let m = plus();
        let mut r = Runner::at(m.start);
        // One frame's press, then let go: it keeps running.
        let mut cells = run(&mut r, &m, RIGHT, 1);
        cells.extend(run(&mut r, &m, IVec2::ZERO, 60));
        assert_eq!(cells.len(), 5, "five tiles in a second: {cells:?}");
        cells.extend(run(&mut r, &m, IVec2::ZERO, 120));
        assert_eq!(r.cell, IVec2::new(7, 4), "stopped at the far wall");
        assert!(!r.is_moving());
        assert_eq!(r.facing, RIGHT);
    }

    #[test]
    fn reversing_is_instant() {
        let m = plus();
        let mut r = Runner::at(m.start);
        run(&mut r, &m, RIGHT, 30);
        let x = r.position().x;
        run(&mut r, &m, LEFT, 1);
        assert!(r.position().x < x, "it turned round within one frame");
        assert_eq!(r.heading, LEFT);
    }

    #[test]
    fn a_turn_pressed_early_is_taken_at_the_next_open_centre() {
        let m = plus();
        let mut r = Runner::at(m.start);
        // Run right to just short of the junction at (4, 4)...
        while r.position().x < cell_center(IVec2::new(4, 4)).x - 4.0 {
            run(&mut r, &m, RIGHT, 1);
        }
        // ...tap up once and let go.
        run(&mut r, &m, UP, 1);
        run(&mut r, &m, IVec2::ZERO, 30);
        assert_eq!(r.cell.x, 4, "it turned at the junction");
        assert_eq!(r.heading, UP);
    }

    #[test]
    fn the_turn_buffer_runs_out() {
        let m = plus();
        let mut r = Runner::at(m.start);
        run(&mut r, &m, RIGHT, 1);
        // Tap down at once: the junction is more than 0.25 s away.
        run(&mut r, &m, DOWN, 1);
        run(&mut r, &m, IVec2::ZERO, 120);
        assert_eq!(r.cell, IVec2::new(7, 4), "the press had expired");
    }

    #[test]
    fn a_turn_pressed_just_past_a_centre_snaps_back() {
        let m = plus();
        let mut r = Runner::at(m.start);
        let junction = cell_center(IVec2::new(4, 4));
        while r.position().x < junction.x + 1.0 {
            run(&mut r, &m, RIGHT, 1);
        }
        assert!(r.position().x - junction.x <= 4.0);
        run(&mut r, &m, DOWN, 1);
        assert_eq!(r.position().x, junction.x, "snapped back onto the column");
        assert_eq!(r.heading, DOWN);
    }

    #[test]
    fn too_far_past_a_centre_the_turn_waits_for_the_next() {
        let m = plus();
        let mut r = Runner::at(m.start);
        let junction = cell_center(IVec2::new(4, 4));
        while r.position().x < junction.x + 5.0 {
            run(&mut r, &m, RIGHT, 1);
        }
        run(&mut r, &m, DOWN, 1);
        assert_eq!(r.heading, RIGHT, "no snap back from 5 px");
    }
}
