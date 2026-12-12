//! The station's doors (`docs/cabinets/2-maze.md`, "Shutters and Slam" and
//! "Lockdown"): the Hero's Slam, the doors' clocks, and the lockdown cycle
//! that swaps groups `a` and `b`. The rules are plain data so they are
//! unit-tested; the systems at the bottom run them.
//!
//! A door shut for a while (by a Slam, or behind Latch) runs on its own
//! clock in [`Maze::tick_doors`]; lockdown shutters run on [`Lockdown`].
//! Neither ever shuts on the Hero: a shutter asked to shut while the Hero
//! is on its tile waits and shuts the moment the Hero is off it.

use bevy::prelude::*;

use super::grid::{Group, Maze};
use super::station::Station;
use crate::audio::{PlaySfx, Sfx};
use crate::input::{Button, Controls};
use crate::tuning::Tuning;

/// The door a Slam shuts: the nearest open door (not a lockdown shutter)
/// the Hero passed through within its last `reach` tiles of travel, never
/// the one it stands on. `trail` is the cells it arrived in, oldest first;
/// `standing` is the cell its centre is nearest.
pub fn slam_target(maze: &Maze, trail: &[IVec2], standing: IVec2, reach: u32) -> Option<IVec2> {
    trail
        .iter()
        .rev()
        .take(reach as usize + 1)
        .copied()
        .filter(|&at| at != standing)
        .find(|&at| {
            maze.shutter(at)
                .is_some_and(|s| s.lockdown.is_none() && !s.shut && s.waiting.is_none())
        })
}

/// Something the doors did that has a sound.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DoorCue {
    /// The lockdown warning started, before a swap.
    Klaxon,
    /// Lockdown shutters dropped shut.
    Thud,
}

/// The lockdown cycle of one maze: one group shut and the other open,
/// swapping every `lockdown_seconds`, with a warning before each swap.
#[derive(Clone, Debug, PartialEq)]
pub struct Lockdown {
    /// The group that is shut (or about to be, for shutters the Hero is on).
    pub shut: Group,
    /// Seconds to the next swap; `None` in a maze with no lockdown.
    pub left: Option<f32>,
    /// The warning for the coming swap has sounded.
    warned: bool,
    /// Shutters of the shut group waiting for the Hero to step off.
    pub waiting: Vec<IVec2>,
}

impl Lockdown {
    /// The cycle as a maze begins: group `a` shut (as the grid parses it),
    /// the first swap `lockdown_first_seconds` (or a full period) after the
    /// first move.
    pub fn new(maze: &Maze) -> Self {
        Self {
            shut: Group::A,
            left: maze
                .lockdown_seconds
                .map(|period| maze.lockdown_first_seconds.unwrap_or(period)),
            warned: false,
            waiting: Vec::new(),
        }
    }

    /// Whether the lamps blink: a swap is at most `warn` seconds away.
    pub fn warning(&self, warn: f32) -> bool {
        self.left.is_some_and(|left| left <= warn)
    }

    /// Runs the cycle for `dt` seconds. `hero` is the cells the Hero is in,
    /// which no shutter shuts on.
    pub fn tick(&mut self, maze: &mut Maze, dt: f32, warn: f32, hero: &[IVec2]) -> Vec<DoorCue> {
        let mut cues = Vec::new();
        let before = self.waiting.len();
        self.waiting.retain(|&at| {
            if hero.contains(&at) {
                return true;
            }
            if let Some(s) = maze.shutter_mut(at) {
                s.shut = true;
            }
            false
        });
        if self.waiting.len() < before {
            cues.push(DoorCue::Thud);
        }
        let (Some(left), Some(period)) = (self.left, maze.lockdown_seconds) else {
            return cues;
        };
        let mut left = left - dt;
        if left <= warn && !self.warned {
            self.warned = true;
            cues.push(DoorCue::Klaxon);
        }
        if left <= 0.0 {
            left += period.max(f32::EPSILON);
            self.warned = false;
            self.shut = match self.shut {
                Group::A => Group::B,
                Group::B => Group::A,
            };
            self.waiting.clear();
            let mut thud = false;
            for s in maze.shutters.iter_mut() {
                let Some(group) = s.lockdown else { continue };
                if group != self.shut {
                    s.shut = false;
                } else if hero.contains(&s.at) {
                    self.waiting.push(s.at);
                } else {
                    s.shut = true;
                    thud = true;
                }
            }
            if thud && !cues.contains(&DoorCue::Thud) {
                cues.push(DoorCue::Thud);
            }
        }
        self.left = Some(left);
        cues
    }
}

/// The cells the Hero is in (one, or two between centres), and the one its
/// centre is nearest.
pub fn hero_cells(station: &Station) -> (Vec<IVec2>, IVec2) {
    let r = &station.runner;
    let near = match r.target {
        Some(to) if r.progress >= 0.5 => to,
        _ => r.cell,
    };
    let mut cells = vec![r.cell];
    cells.extend(r.target);
    (cells, near)
}

/// A or B (or both at once) Slams the door just behind the Hero, for a
/// pip; with no door in reach, or before the first move, it clicks and
/// costs nothing.
pub(super) fn slam(
    tuning: Res<Tuning>,
    controls: Res<Controls>,
    mut station: ResMut<Station>,
    mut sfx: MessageWriter<PlaySfx>,
) {
    let auto = std::mem::take(&mut station.auto_slam);
    if !(controls.just_pressed(Button::A) || controls.just_pressed(Button::B) || auto) {
        return;
    }
    // Before the first move (or while the Hero waits to respawn, or the
    // maze clears) there is nothing behind it: a press still clicks, so a
    // player who tries A first hears it register.
    if !station.is_running() {
        if station.phase == super::station::Phase::Play && station.respawn.is_none() {
            sfx.write(PlaySfx(Sfx::SlamDud));
        }
        return;
    }
    let t = &tuning.maze.slam;
    let (cells, near) = hero_cells(&station);
    let target = (station.slams_left > 0)
        .then(|| slam_target(station.maze(), &station.trail, near, t.reach_tiles))
        .flatten();
    let Some(at) = target else {
        sfx.write(PlaySfx(Sfx::SlamDud));
        return;
    };
    station.maze_mut().shut_door(at, t.shut_seconds, &cells);
    station.slams_left -= 1;
    sfx.write(PlaySfx(Sfx::SlamClang));
}

/// Runs the lockdown cycle (its klaxon and thud) while the maze runs.
pub(super) fn run_doors(
    time: Res<Time>,
    tuning: Res<Tuning>,
    mut station: ResMut<Station>,
    mut sfx: MessageWriter<PlaySfx>,
) {
    if !station.is_running() {
        return;
    }
    let (cells, _) = hero_cells(&station);
    let Station {
        mazes,
        index,
        lockdown,
        ..
    } = &mut *station;
    // The doors' own clocks (a Slam's, Latch's) run with the hunters, in
    // `play::run_hunters`.
    let maze = &mut mazes[*index];
    let dt = time.delta_secs();
    let cues = lockdown.tick(maze, dt, tuning.maze.lockdown.warn_seconds, &cells);
    for cue in cues {
        sfx.write(PlaySfx(match cue {
            DoorCue::Klaxon => Sfx::Klaxon,
            DoorCue::Thud => Sfx::ShutterThud,
        }));
    }
}

#[cfg(test)]
mod tests {
    use super::super::grid::tests::{corridor, spec};
    use super::*;

    fn cells(xs: &[i32]) -> Vec<IVec2> {
        xs.iter().map(|&x| IVec2::new(x, 1)).collect()
    }

    #[test]
    fn a_slam_shuts_the_nearest_door_behind_within_reach() {
        let m = corridor("#S.D.D...P#");
        // Ran 1 → 7: through doors at 3 and 5; standing on 7.
        let trail = cells(&[1, 2, 3, 4, 5, 6, 7]);
        let at = IVec2::new(7, 1);
        assert_eq!(slam_target(&m, &trail, at, 3), Some(IVec2::new(5, 1)));
        // Two tiles on, the door at 5 is 4 tiles back: out of reach.
        let trail = cells(&[1, 2, 3, 4, 5, 6, 7, 8, 9]);
        assert_eq!(slam_target(&m, &trail, IVec2::new(9, 1), 3), None);
    }

    #[test]
    fn a_slam_skips_the_door_underfoot_shut_doors_and_lockdown() {
        let mut m = corridor("#S.D.Db..P#");
        let trail = cells(&[1, 2, 3, 4, 5]);
        assert_eq!(
            slam_target(&m, &trail, IVec2::new(5, 1), 3),
            Some(IVec2::new(3, 1)),
            "not the door it stands on"
        );
        m.shutter_mut(IVec2::new(3, 1)).unwrap().shut = true;
        assert_eq!(slam_target(&m, &trail, IVec2::new(5, 1), 3), None);
        let trail = cells(&[5, 6, 7]);
        assert_eq!(
            slam_target(&m, &trail, IVec2::new(7, 1), 3),
            Some(IVec2::new(5, 1)),
            "a lockdown shutter can't be Slammed"
        );
    }

    #[test]
    fn a_slammed_door_waits_for_the_hero_to_step_off() {
        let mut m = corridor("#S.D.P#");
        let door = IVec2::new(3, 1);
        // Just past the door's centre, still overlapping it.
        assert!(!m.shut_door(door, 4.0, &[door, IVec2::new(4, 1)]));
        assert!(!m.shutter(door).unwrap().shut);
        assert_eq!(m.tick_doors(0.1, &[IVec2::new(4, 1)]), vec![door]);
        assert!(m.shutter(door).unwrap().shut);
        m.tick_doors(4.0, &[]);
        assert!(!m.shutter(door).unwrap().shut, "open again after 4 s");
    }

    fn lockdown_maze(period: f32, first: Option<f32>) -> Maze {
        let mut s = spec(&["#", "#S.a.b.P#", "#=#", "#C#"]);
        s.lockdown_seconds = Some(period);
        s.lockdown_first_seconds = first;
        Maze::parse(&s).unwrap()
    }

    fn shut(m: &Maze, x: i32) -> bool {
        m.shutter(IVec2::new(x, 1)).unwrap().shut
    }

    #[test]
    fn lockdown_swaps_the_groups_after_a_klaxon() {
        let mut m = lockdown_maze(9.0, None);
        let mut l = Lockdown::new(&m);
        assert!(shut(&m, 3) && !shut(&m, 5), "a starts shut");
        let far = cells(&[1]);
        assert!(l.tick(&mut m, 7.9, 1.0, &far).is_empty());
        assert!(!l.warning(1.0));
        assert_eq!(l.tick(&mut m, 0.2, 1.0, &far), vec![DoorCue::Klaxon]);
        assert!(l.warning(1.0));
        assert!(l.tick(&mut m, 0.5, 1.0, &far).is_empty(), "one klaxon");
        assert_eq!(l.tick(&mut m, 0.5, 1.0, &far), vec![DoorCue::Thud]);
        assert!(!shut(&m, 3) && shut(&m, 5), "swapped");
        assert_eq!(l.shut, Group::B);
        let left = l.left.unwrap();
        assert!(
            (left - 8.9).abs() < 1e-4,
            "the next swap a period on: {left}"
        );
    }

    #[test]
    fn the_first_swap_can_come_early() {
        let mut m = lockdown_maze(9.0, Some(4.0));
        let mut l = Lockdown::new(&m);
        l.tick(&mut m, 4.0, 1.0, &cells(&[1]));
        assert_eq!(l.shut, Group::B);
        assert_eq!(l.left, Some(9.0));
    }

    #[test]
    fn a_lockdown_shutter_never_closes_on_the_hero() {
        let mut m = lockdown_maze(2.0, None);
        let mut l = Lockdown::new(&m);
        let on_b = cells(&[5]);
        l.tick(&mut m, 2.0, 1.0, &on_b);
        assert!(!shut(&m, 3), "a opened");
        assert!(!shut(&m, 5), "b waits while the Hero is on it");
        assert!(l.tick(&mut m, 0.1, 1.0, &on_b).is_empty());
        assert_eq!(l.tick(&mut m, 0.1, 1.0, &cells(&[6])), vec![DoorCue::Thud]);
        assert!(shut(&m, 5), "shut the moment the Hero stepped off");
    }

    #[test]
    fn a_maze_without_lockdown_has_no_cycle() {
        let mut m = corridor("#S.D.P#");
        let mut l = Lockdown::new(&m);
        assert_eq!(l.left, None);
        assert!(l.tick(&mut m, 100.0, 1.0, &[]).is_empty());
        assert!(!l.warning(1.0));
    }
}
