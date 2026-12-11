//! The hunters in play: the [`Pack`] runs once the Hero has moved, its
//! cues become sounds, a touch costs a life, and a lost life sends every
//! hunter home (`docs/cabinets/2-maze.md`, "The Coil and the hunters",
//! "Losing a life").

use bevy::prelude::*;

use super::hunters::{Cue, HeroSeen, Pack};
use super::station::{Phase, Station};
use crate::audio::{PlaySfx, Sfx};
use crate::kit::combat::hero_invincible;
use crate::kit::{HeroStruck, StageRestarted};
use crate::tuning::Tuning;

/// Where the Hero is, for the hunters: the cell its centre is nearest, and
/// the cells it is in.
pub fn hero_seen(station: &Station) -> HeroSeen {
    let r = &station.runner;
    let cell = match r.target {
        Some(to) if r.progress >= 0.5 => to,
        _ => r.cell,
    };
    let mut cells = vec![r.cell];
    cells.extend(r.target);
    HeroSeen { cell, cells }
}

/// Whether the maze is running: the Hero has moved, isn't waiting to
/// respawn, and the maze isn't clearing.
pub fn maze_running(station: &Station) -> bool {
    station.started && station.respawn.is_none() && station.phase == Phase::Play
}

/// A new maze gets its own hunters.
pub(super) fn follow_maze(station: Res<Station>, mut pack: ResMut<Pack>) {
    if pack.maze_index != station.index {
        *pack = Pack::new(station.maze(), station.index);
    }
}

/// Runs the hunters and the doors' clocks, and plays their cues.
pub(super) fn run_hunters(
    time: Res<Time>,
    tuning: Res<Tuning>,
    mut station: ResMut<Station>,
    mut pack: ResMut<Pack>,
    mut sfx: MessageWriter<PlaySfx>,
) {
    if !maze_running(&station) || pack.maze_index != station.index {
        return;
    }
    let dt = time.delta_secs();
    let hero = hero_seen(&station);
    let maze = station.maze_mut();
    let cues = pack.step(maze, &hero, dt, &tuning.maze);
    let late = maze.tick_doors(dt, &hero.cells);
    for cue in cues {
        sfx.write(PlaySfx(match cue {
            Cue::Door(_) => Sfx::CoilBuzz,
            Cue::Flare(_) => Sfx::WardenFlare,
            Cue::Charge(_) => Sfx::WardenCharge,
            Cue::Clank(_) => Sfx::LatchClank,
            Cue::Rattle(_) => Sfx::GrilleRattle,
        }));
    }
    // A door Latch shut while the Hero stood in it shuts as it steps off.
    for _ in late {
        sfx.write(PlaySfx(Sfx::LatchClank));
    }
}

/// A hunter out in the maze touching the Hero costs a life; the kit does
/// the rest (the Shield, the hit-stop, the restart). Not while the Hero
/// crawls through a duct, nor in a demo, as in the kit's contacts.
pub(super) fn hit_the_hero(
    tuning: Res<Tuning>,
    demo: Option<Res<crate::demo::Demo>>,
    station: Res<Station>,
    pack: Res<Pack>,
    mut struck: MessageWriter<HeroStruck>,
) {
    if !maze_running(&station)
        || station.runner.crawl.is_some()
        || hero_invincible(&tuning)
        || demo.is_some()
        || pack.maze_index != station.index
    {
        return;
    }
    if pack
        .touching(station.runner.position(), &tuning.maze)
        .is_some()
    {
        struck.write(HeroStruck { from: None });
    }
}

/// After a lost life every hunter goes back where it started, and the
/// clocks wait for the Hero's first move.
pub(super) fn send_home(
    mut restarted: MessageReader<StageRestarted>,
    station: Res<Station>,
    mut pack: ResMut<Pack>,
) {
    if restarted.read().last().is_some() {
        pack.reset(station.maze());
    }
}
