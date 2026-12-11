//! The autopilot, for `?autopilot`, the play tests and (later) the demo.
//! Slice A's is the plain greedy run: always to the nearest Node. Slice D
//! adds routing round hunters, Breakers, chasing and Slams
//! (`docs/cabinets/2-maze.md`, "Attract Mode demo and Practice").

use bevy::math::IVec2;

use super::grid::{Maze, Mover};
use super::runner::Runner;

/// The direction the autopilot presses this frame. While running, it plans
/// from the cell ahead once past half way (so the turn buffer holds the
/// press for that cell's centre, and the corner grace can't take it early).
pub fn wish(maze: &Maze, runner: &Runner) -> IVec2 {
    let from = match runner.target {
        None => runner.cell,
        Some(_) if runner.progress < 0.5 => return runner.heading,
        // Its Node goes out on arrival: keep going.
        Some(to) if maze.has_node(to) => return runner.heading,
        Some(to) => to,
    };
    maze.nearest(from, Mover::Hero, |c| maze.has_node(c))
        .map_or(IVec2::ZERO, |(_, step, _)| step)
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
        while !maze.is_cleared() && seconds < 60.0 {
            let w = wish(&maze, &r);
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
