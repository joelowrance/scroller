//! How the Hero runs (`docs/cabinets/2-maze.md`, "The Hero on foot"), as
//! plain data so it is unit-tested: along tile centres, one axis at a time,
//! keeping on until something stops it. A perpendicular press waits (the
//! turn buffer) for the next centre where that way is open, a turn pressed
//! just past a centre snaps back and turns (the corner grace), reversing is
//! instant, and a duct's `from` grille takes the Hero to its `to` grille.

use bevy::math::{IVec2, Vec2};

use super::grid::{Maze, Mover, TILE, cell_center};
use super::tuning::HeroTuning;

/// The Hero crawling through a duct, unseen and unhurt.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Crawl {
    pub left: f32,
    /// The grille it comes out of.
    pub to: IVec2,
    /// The way it was running, kept on coming out if that way is open.
    pub heading: IVec2,
}

/// Something that happened during one [`Runner::advance`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Moved {
    /// The Hero's centre reached this cell's centre.
    Arrived(IVec2),
    /// It dropped into a duct at this grille.
    DuctIn(IVec2),
    /// It climbed out of a duct at this grille.
    DuctOut(IVec2),
}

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
    pub crawl: Option<Crawl>,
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
            crawl: None,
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
    /// `speed` pixels per second. Returns what happened, in order.
    pub fn advance(
        &mut self,
        maze: &Maze,
        wish: IVec2,
        dt: f32,
        speed: f32,
        t: &HeroTuning,
        crawl_seconds: f32,
    ) -> Vec<Moved> {
        let mut moved = Vec::new();
        if let Some(crawl) = &mut self.crawl {
            crawl.left -= dt;
            if crawl.left > 0.0 {
                return moved;
            }
            let (to, heading) = (crawl.to, crawl.heading);
            *self = Runner::at(to);
            self.heading = if maze.can_step(to, heading, Mover::Hero) {
                heading
            } else {
                maze.exit_step(to)
            };
            self.facing = self.heading;
            moved.push(Moved::DuctOut(to));
            return moved;
        }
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
                // A shutter shut ahead mid-step: back to the centre it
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
            moved.push(Moved::Arrived(self.cell));
            if let Some(to) = maze.duct_from(self.cell) {
                self.crawl = Some(Crawl {
                    left: crawl_seconds,
                    to,
                    heading: self.heading,
                });
                moved.push(Moved::DuctIn(self.cell));
                break;
            }
        }
        moved
    }
}

#[cfg(test)]
mod tests {
    use super::super::grid::tests::{corridor, spec};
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
            for m in r.advance(maze, wish, DT, SPEED, &t(), 0.6) {
                if let Moved::Arrived(c) = m {
                    cells.push(c);
                }
            }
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
        assert!(r.position().x - junction.x <= 3.0);
        run(&mut r, &m, DOWN, 1);
        assert_eq!(r.position().x, junction.x, "snapped back onto the column");
        assert_eq!(r.heading, DOWN);
    }

    #[test]
    fn too_far_past_a_centre_the_turn_waits_for_the_next() {
        let m = plus();
        let mut r = Runner::at(m.start);
        let junction = cell_center(IVec2::new(4, 4));
        while r.position().x < junction.x + 4.0 {
            run(&mut r, &m, RIGHT, 1);
        }
        run(&mut r, &m, DOWN, 1);
        assert_eq!(r.heading, RIGHT, "no snap back from 4 px");
    }

    #[test]
    fn a_shut_shutter_stops_it_and_a_flap_lets_it_through_one_way() {
        let mut m = corridor("#S.D.>.P#");
        m.shutter_mut(IVec2::new(3, 1)).unwrap().shut = true;
        let mut r = Runner::at(m.start);
        run(&mut r, &m, RIGHT, 120);
        assert_eq!(r.cell, IVec2::new(2, 1), "stopped at the shut shutter");
        m.open_doors();
        run(&mut r, &m, RIGHT, 120);
        assert_eq!(r.cell, IVec2::new(7, 1), "through the flap to the end");
        run(&mut r, &m, LEFT, 120);
        assert_eq!(r.cell, IVec2::new(6, 1), "the flap won't take it back");
    }

    #[test]
    fn a_shutter_shutting_ahead_mid_step_sends_it_back() {
        let mut m = corridor("#S.D.P#");
        let mut r = Runner::at(m.start);
        while r.cell.x < 2 || r.target.is_none() {
            run(&mut r, &m, RIGHT, 1);
        }
        m.shutter_mut(IVec2::new(3, 1)).unwrap().shut = true;
        run(&mut r, &m, IVec2::ZERO, 60);
        assert_eq!(r.cell, IVec2::new(2, 1));
        assert!(!r.is_moving());
    }

    #[test]
    fn a_duct_carries_it_unseen_and_out_the_far_grille() {
        let mut s = spec(&["#", "#S1#  2. #", "#=####  P#", "#C#"]);
        s.ducts
            .push(super::super::grid::DuctSpec { from: 1, to: 2 });
        let m = Maze::parse(&s).unwrap();
        let mut r = Runner::at(m.start);
        let mut events = Vec::new();
        for _ in 0..120 {
            let wish = if events.is_empty() {
                RIGHT
            } else {
                IVec2::ZERO
            };
            events.extend(r.advance(&m, wish, DT, SPEED, &t(), 0.6));
            if r.crawl.is_some() {
                assert_eq!(r.position(), cell_center(IVec2::new(2, 1)));
            }
        }
        let grille_in = IVec2::new(2, 1);
        let grille_out = IVec2::new(6, 1);
        assert!(events.contains(&Moved::DuctIn(grille_in)));
        assert!(events.contains(&Moved::DuctOut(grille_out)));
        assert!(events.contains(&Moved::Arrived(IVec2::new(7, 1))));
        assert_eq!(r.cell, IVec2::new(8, 1), "it ran on out of the grille");
    }
}
