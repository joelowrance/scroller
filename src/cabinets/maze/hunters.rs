//! The Static's hunters (`docs/cabinets/2-maze.md`, "The Coil and the
//! hunters") and the surge. Slice A only places them: each hunter stands
//! where it starts (Hob and Latch in the Coil, Warden on its beat, Skulk in
//! the ducts) and is drawn as a flat Volt block. Slice B moves them and
//! makes them hit; slice C grounds and earths them and runs [`Surge`].
//! Shortest paths are [`Maze::step_toward`](super::grid::Maze::step_toward).

use bevy::prelude::*;

use super::CABINET;
use super::grid::{HunterKind, Maze, cell_center};
use crate::flow::Screen;
use crate::sprites::palette::{BRIGHT, DANGER, PALETTES};

/// What a hunter is doing.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HunterMode {
    /// Waiting in the Coil for its release clock.
    InCoil,
    /// Out in the maze, dangerous.
    Out,
    /// Out during a surge: slow, fleeing, earthed by a touch.
    Grounded,
    /// A spark running home to re-form.
    Earthed,
    /// Skulk under the floor, unseen and harmless.
    InDucts,
}

/// One of the Static's hunters.
#[derive(Component, Clone, Debug)]
pub struct Hunter {
    pub kind: HunterKind,
    pub mode: HunterMode,
    /// Where it starts, and goes back to after a lost life.
    pub home: IVec2,
    /// Seconds after the Hero's first move before it steps out.
    pub release_seconds: f32,
}

impl Hunter {
    /// Where `kind` starts in `maze`, and how: Hob and Latch in the Coil
    /// (the `nth` of them on the `nth` Coil tile), Warden on the first tile
    /// of its beat, Skulk in the ducts.
    pub fn starting(maze: &Maze, kind: HunterKind, release_seconds: f32, nth: usize) -> Self {
        let (home, mode) = match kind {
            HunterKind::Warden => (maze.beat[0], HunterMode::Out),
            HunterKind::Skulk => (
                maze.grilles.first().map_or(maze.coil[0], |(_, at)| *at),
                HunterMode::InDucts,
            ),
            HunterKind::Hob | HunterKind::Latch => {
                (maze.coil[nth % maze.coil.len()], HunterMode::InCoil)
            }
        };
        Self {
            kind,
            mode,
            home,
            release_seconds,
        }
    }

    /// Every hunter of `maze`, as it starts.
    pub fn all_starting(maze: &Maze) -> Vec<Self> {
        let mut in_coil = 0;
        maze.hunters
            .iter()
            .map(|&(kind, release)| {
                let h = Self::starting(maze, kind, release, in_coil);
                if h.mode == HunterMode::InCoil {
                    in_coil += 1;
                }
                h
            })
            .collect()
    }
}

/// The surge after a Breaker is thrown (slice C runs it).
#[derive(Resource, Clone, Copy, Debug, Default, PartialEq)]
pub struct Surge {
    /// Seconds left; 0 when no surge is running.
    pub left: f32,
    /// Hunters earthed in this surge so far (the score's multiplier).
    pub earthed: u32,
}

impl Surge {
    pub fn is_on(&self) -> bool {
        self.left > 0.0
    }
}

/// Spawns `maze`'s hunters where they start, as stand-in blocks: Volt with
/// Foam eyes, each with its own eye spacing so they differ without colour.
pub fn spawn_hunters(commands: &mut Commands, maze: &Maze) {
    let palette = &PALETTES[CABINET];
    for hunter in Hunter::all_starting(maze) {
        let at = cell_center(hunter.home);
        let visibility = if hunter.mode == HunterMode::InDucts {
            Visibility::Hidden
        } else {
            Visibility::Inherited
        };
        let eyes = match hunter.kind {
            HunterKind::Hob => 2.0,
            HunterKind::Warden => 0.0,
            HunterKind::Latch => 3.0,
            HunterKind::Skulk => 1.0,
        };
        commands
            .spawn((
                hunter,
                Sprite::from_color(palette.color(DANGER), Vec2::splat(10.0)),
                Transform::from_xyz(at.x, at.y, 4.0),
                visibility,
                DespawnOnExit(Screen::Playing),
            ))
            .with_children(|body| {
                for side in [-1.0, 1.0] {
                    body.spawn((
                        Sprite::from_color(palette.color(BRIGHT), Vec2::splat(2.0)),
                        Transform::from_xyz(side * (eyes + 1.0), 1.0, 0.1),
                    ));
                }
            });
    }
}

#[cfg(test)]
mod tests {
    use super::super::grid::tests::spec;
    use super::*;

    #[test]
    fn hunters_start_in_the_coil_on_the_beat_or_in_the_ducts() {
        let mut s = spec(&["#", "#S.P..1#", "#=#.#", "#CC..#"]);
        for kind in ["hob", "warden", "latch", "skulk"] {
            s.hunters.push(super::super::grid::HunterSpec {
                kind: kind.into(),
                release_seconds: 3.0,
            });
        }
        s.beats.insert("warden".into(), vec![(3, 2), (3, 3)]);
        let maze = Maze::parse(&s).unwrap();
        let all = Hunter::all_starting(&maze);
        let starts: Vec<_> = all.iter().map(|h| (h.kind, h.mode, h.home)).collect();
        assert_eq!(
            starts,
            vec![
                (HunterKind::Hob, HunterMode::InCoil, IVec2::new(1, 3)),
                (HunterKind::Warden, HunterMode::Out, IVec2::new(3, 2)),
                (HunterKind::Latch, HunterMode::InCoil, IVec2::new(2, 3)),
                (HunterKind::Skulk, HunterMode::InDucts, IVec2::new(6, 1)),
            ]
        );
    }

    #[test]
    fn no_surge_runs_until_a_breaker_starts_one() {
        assert!(!Surge::default().is_on());
    }
}
