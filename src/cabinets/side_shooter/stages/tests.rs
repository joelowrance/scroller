//! Checks on the Stage files against the design doc and the fairness rules.

use super::*;
use crate::cabinets::side_shooter::enemies::{SpawnParams, kind_for};
use crate::display::HALF_W;
use crate::kit::SpawnRequested;
use crate::kit::timeline::SpawnEntry;

fn params(spawn: &SpawnEntry) -> SpawnParams {
    SpawnRequested {
        kind: spawn.kind.clone(),
        pos: Vec2::ZERO,
        params: spawn.params.clone(),
    }
    .params()
    .unwrap()
}

/// Scroll position under screen x `x` when a spawn at `at` fires.
fn under(at: f32, x: f32) -> f32 {
    terrain::scroll_at(x, at)
}

#[test]
fn both_stages_last_just_under_two_minutes() {
    // #134: STATIC TIDE's scroll is about 1:56 (2:00 to 2:30 after #97); a
    // decent player's lost lives replay a Restart Point's worth on top.
    // Provisional: below DESIGN.md's 2:00-2:30 until the user answers #139.
    let one = timeline(0).duration();
    let two = timeline(1).duration();
    assert!((110.0..=120.0).contains(&one), "Stage 1 takes {one} s");
    assert!((110.0..=120.0).contains(&two), "Stage 2 takes {two} s");
}

#[test]
fn every_spawn_is_a_known_enemy_with_valid_params() {
    for stage in 0..2 {
        for spawn in &timeline(stage).spawns {
            assert!(kind_for(&spawn.kind).is_some(), "{}", spawn.kind);
            let p = params(spawn);
            if let Some(drop) = &p.drop {
                assert!(
                    ["G", "D", "T", "S", "W", "B"].contains(&drop.as_str()),
                    "{drop}"
                );
            }
        }
    }
}

#[test]
fn power_ups_arrive_in_the_designed_order() {
    let drops = |stage| -> String {
        timeline(stage)
            .spawns
            .iter()
            .filter_map(|s| params(s).drop)
            .collect()
    };
    assert_eq!(drops(0), "GDSGBWDG");
    assert_eq!(drops(1), "TSGWDB");
}

#[test]
fn restart_points_match_the_pacing_outline() {
    let at = |stage| -> Vec<f32> {
        let t = timeline(stage);
        t.restart_points
            .iter()
            .map(|r| {
                let mut cut = t.clone();
                cut.length = r.at.max(0.001);
                (cut.duration() * 10.0).round() / 10.0
            })
            .collect()
    };
    assert_eq!(at(0), [0.0, 32.0, 68.0]);
    assert_eq!(at(1), [0.0, 29.8, 63.4, 93.6]);
}

#[test]
fn the_corridor_is_never_narrower_than_the_minimum() {
    let ground = terrain(1);
    let min_gap = Tuning::default().side_shooter.terrain.min_gap;
    let length = timeline(1).length;
    let mut s = -2.0 * HALF_W;
    while s <= length + 2.0 * HALF_W {
        let (floor, ceiling) = ground.heights_at(s);
        assert!(ceiling - floor >= min_gap, "gap {} at {s}", ceiling - floor);
        s += 2.0;
    }
}

#[test]
fn the_hero_reappears_clear_of_terrain() {
    let ground = terrain(1);
    for point in &timeline(1).restart_points {
        let hero = point.hero_pos();
        // Where the Hero stands, and the next 3 s ahead of it at 32 px/s.
        let from = under(point.at, hero.x - 8.0);
        let (floor, ceiling) = ground.corridor(from, from + 100.0);
        assert!(
            hero.y - 12.0 > floor && hero.y + 12.0 < ceiling,
            "Restart Point at {} puts the Hero at {} in {floor}..{ceiling}",
            point.at,
            hero.y
        );
    }
}

#[test]
fn barnacles_and_pylons_sit_on_the_terrain() {
    let ground = terrain(1);
    for spawn in &timeline(1).spawns {
        let (floor, ceiling) = ground.heights_at(under(spawn.at, spawn.pos.0));
        match spawn.kind.as_str() {
            "barnacle" => {
                let want = if params(spawn).ceiling {
                    ceiling - 5.0
                } else {
                    floor + 5.0
                };
                assert_eq!(spawn.pos.1, want, "Barnacle at {}", spawn.at);
                // The ground under it stays put while it is on screen.
                let gone = under(spawn.at, -HALF_W);
                let (f2, c2) = ground.heights_at(gone + 2.0 * HALF_W + 16.0);
                assert_eq!((f2, c2), (floor, ceiling), "Barnacle at {}", spawn.at);
            }
            "arc_gate" => {
                let p = params(spawn);
                assert_eq!(p.floor_y, Some(floor + 8.0), "Arc Gate at {}", spawn.at);
                assert_eq!(p.ceiling_y, Some(ceiling - 8.0), "Arc Gate at {}", spawn.at);
            }
            _ => {}
        }
    }
}

/// The floor pieces (#231): each `(s, half width, bottom, top)` in scroll
/// pixels, where `s` is the terrain position under its centre.
fn ground_pieces(stage: usize) -> Vec<(f32, f32, f32, f32, String)> {
    use crate::cabinets::side_shooter::enemies::look;
    timeline(stage)
        .spawns
        .iter()
        .filter_map(|spawn| {
            let kind = kind_for(&spawn.kind)?;
            let on_floor = matches!(spawn.kind.as_str(), "cask" | "spout")
                || (spawn.kind == "barnacle" && !params(spawn).ceiling);
            let size = look::size(kind);
            on_floor.then(|| {
                (
                    under(spawn.at, spawn.pos.0),
                    size.x / 2.0,
                    spawn.pos.1 - size.y / 2.0,
                    spawn.pos.1 + size.y / 2.0,
                    format!("{} at {}", spawn.kind, spawn.at),
                )
            })
        })
        .collect()
}

/// The terrain columns under `s - half .. s + half`, by their centres.
fn columns_under(s: f32, half: f32) -> impl Iterator<Item = f32> {
    let first = ((s - half) / terrain::TILE).floor() as i32;
    let last = ((s + half - 0.01) / terrain::TILE).floor() as i32;
    (first..=last).map(|c| c as f32 * terrain::TILE + terrain::TILE / 2.0)
}

#[test]
fn ground_pieces_stand_on_flat_floor() {
    let ground = terrain(1);
    let pieces = ground_pieces(1);
    assert!(pieces.iter().any(|p| p.4.starts_with("cask")));
    assert!(pieces.iter().any(|p| p.4.starts_with("spout")));
    for (s, half, bottom, _, name) in pieces {
        for c in columns_under(s, half) {
            let floor = ground.heights_at(c).0;
            assert_eq!(
                floor, bottom,
                "{name}: the floor under it at {c} is {floor}"
            );
        }
    }
}

#[test]
fn the_corridor_over_ground_pieces_is_never_narrower_than_the_minimum() {
    // docs/cabinets/1-side-shooter.md, Cask and Spout: the 72 px minimum is
    // measured from their tops. (Floor Barnacles came before #231; the
    // gauntlet's are held to the terrain minimum, above.)
    let ground = terrain(1);
    let min_gap = Tuning::default().side_shooter.terrain.min_gap;
    let pieces = ground_pieces(1).into_iter();
    for (s, half, _, top, name) in pieces.filter(|p| !p.4.starts_with("barnacle")) {
        for c in columns_under(s, half) {
            let ceiling = ground.heights_at(c).1;
            assert!(ceiling - top >= min_gap, "{name}: {} px", ceiling - top);
        }
    }
}

#[test]
fn stage_two_has_a_floor_from_the_cliff_mouth_to_the_run_out() {
    let ground = terrain(1);
    let run_out = 3280.0;
    let mut s = 64.0;
    while s <= run_out {
        assert!(ground.heights_at(s).0 > -120.0, "no floor at {s}");
        s += 4.0;
    }
}

/// The bomb runs (#231): stretches where the ceiling is down to 88 px above
/// the floor, with Spouts and Casks in them.
#[test]
fn stage_two_has_two_bomb_runs_with_spouts_and_casks() {
    let ground = terrain(1);
    let length = timeline(1).length;
    let mut runs: Vec<(f32, f32)> = Vec::new();
    let mut s = 0.0;
    while s <= length {
        let (floor, ceiling) = ground.heights_at(s);
        if ceiling - floor <= 88.0 && floor <= -96.0 {
            match runs.last_mut() {
                Some(run) if s - run.1 <= 4.0 => run.1 = s,
                _ => runs.push((s, s)),
            }
        }
        s += 4.0;
    }
    assert_eq!(runs.len(), 2, "{runs:?}");
    let pieces = ground_pieces(1);
    for (from, to) in runs {
        let inside = |kind: &str| {
            pieces
                .iter()
                .filter(|p| p.4.starts_with(kind) && (from..=to).contains(&p.0))
                .count()
        };
        assert!(inside("spout") >= 2, "Spouts in {from}..{to}");
        assert!(inside("cask") >= 2, "Casks in {from}..{to}");
    }
}

#[test]
fn hooks_only_come_where_the_corridor_is_wide() {
    let ground = terrain(1);
    for spawn in timeline(1).spawns.iter().filter(|s| s.kind == "hook") {
        let left = under(spawn.at, -HALF_W);
        let (floor, ceiling) = ground.corridor(left, left + 2.0 * HALF_W + 120.0);
        let wide = Tuning::default().side_shooter.terrain.hook_min_gap;
        assert!(ceiling - floor >= wide, "Hook at {}", spawn.at);
    }
}

#[test]
fn the_tile_grid_matches_the_tuning() {
    assert_eq!(Tuning::default().side_shooter.terrain.tile_size, TILE);
}

#[test]
fn stage_one_has_no_terrain() {
    assert!(terrain(0).is_empty());
    assert!(!terrain(1).is_empty());
}

mod playthrough {
    use std::time::Duration;

    use bevy::state::app::StatesPlugin;
    use bevy::time::TimeUpdateStrategy;

    use super::*;
    use crate::cabinets::side_shooter::enemies::EnemiesPlugin;
    use crate::display::GameCamera;
    use crate::flow::Paused;
    use crate::kit::{Hero, Invulnerable, KitPlugin, projectile};

    #[derive(Resource, Default)]
    struct Done {
        cleared: bool,
        score: u64,
    }

    fn watch(
        mut done: ResMut<Done>,
        mut cleared: MessageReader<StageCleared>,
        mut score: MessageReader<ScoreGained>,
    ) {
        done.cleared |= cleared.read().count() > 0;
        done.score += score.read().map(|s| s.0).sum::<u64>();
    }

    /// An invincible Hero that fires straight ahead every frame.
    fn fire(mut commands: Commands, hero: Single<&Transform, With<Hero>>) {
        let at = hero.translation.truncate() + Vec2::X * 8.0;
        commands.spawn(projectile(
            Layer::HeroShot,
            at,
            Vec2::X * 360.0,
            Vec2::new(8.0, 2.0),
            Color::WHITE,
            2.0,
        ));
    }

    /// Plays a whole Stage with the enemies, terrain and scenery, at a frame
    /// step of `dt`, and returns the points scored and the game seconds it
    /// took to clear.
    fn play(stage: usize, dt: f32, time_scale: f32) -> (u64, f32) {
        let tuning = Tuning {
            debug_keys: true,
            invincible_hero: true,
            time_scale,
            ..Tuning::default()
        };
        let mut session = Session::new_run(&tuning);
        session.stage = stage;
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, StatesPlugin))
            .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_secs_f32(
                dt,
            )))
            .insert_resource(tuning)
            .insert_resource(session)
            .init_resource::<Paused>()
            .init_resource::<Done>()
            .init_resource::<crate::sprites::Sprites>()
            .init_resource::<ButtonInput<KeyCode>>()
            .insert_state(Screen::Playing)
            .add_message::<ScoreGained>()
            .add_message::<LifeLost>()
            .add_message::<StageCleared>()
            .add_message::<crate::audio::PlaySfx>()
            .add_plugins((KitPlugin, EnemiesPlugin, StagesPlugin))
            .add_systems(Update, fire.before(KitSet::Move))
            .add_systems(Last, watch)
            .insert_resource(StageRun::new(timeline(stage)));
        app.world_mut().spawn((GameCamera, Transform::default()));
        app.world_mut().spawn((
            Hero,
            Invulnerable(0.0),
            Hitbox::new(4.0, 4.0),
            Layer::Hero,
            Transform::from_xyz(-110.0, 0.0, 0.0),
        ));
        // Generous: enough for the whole Stage even if the scale is ignored.
        let frames = (300.0 / dt.min(0.25)) as usize;
        for _ in 0..frames {
            app.update();
            if app.world().resource::<Done>().cleared {
                break;
            }
        }
        let done = app.world().resource::<Done>();
        assert!(done.cleared, "Stage {} did not clear", stage + 1);
        (
            done.score,
            app.world().resource::<crate::kit::StageClock>().seconds,
        )
    }

    #[test]
    fn both_stages_play_through_at_normal_speed() {
        // Measured, not computed: the clear comes when the designed length
        // is up, within a couple of frames.
        for (stage, length) in [(0, 116.0), (1, 115.5)] {
            let (score, seconds) = play(stage, 1.0 / 60.0, 1.0);
            assert!(score >= 3000, "Stage {} scored {score}", stage + 1);
            assert!(
                (seconds - length).abs() < 0.05,
                "Stage {} took {seconds} s",
                stage + 1
            );
        }
    }

    #[test]
    fn stage_two_follows_stage_one_through_the_stage_card() {
        let tuning = Tuning {
            debug_keys: true,
            invincible_hero: true,
            time_scale: 8.0,
            ..Tuning::default()
        };
        let session = Session::new_run(&tuning);
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, StatesPlugin))
            .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_secs_f32(
                0.1,
            )))
            .insert_resource(tuning)
            .insert_resource(session)
            .init_resource::<Paused>()
            .init_resource::<Done>()
            .init_resource::<crate::sprites::Sprites>()
            .init_resource::<ButtonInput<KeyCode>>()
            .insert_state(Screen::Playing)
            .add_message::<ScoreGained>()
            .add_message::<LifeLost>()
            .add_message::<StageCleared>()
            .add_message::<crate::audio::PlaySfx>()
            .add_plugins((KitPlugin, EnemiesPlugin, StagesPlugin))
            .add_systems(Update, fire.before(KitSet::Move))
            .add_systems(Last, watch)
            .insert_resource(StageRun::new(timeline(0)));
        app.world_mut().spawn((GameCamera, Transform::default()));
        app.world_mut().spawn((
            Hero,
            Invulnerable(0.0),
            Hitbox::new(4.0, 4.0),
            Layer::Hero,
            Transform::from_xyz(-110.0, 0.0, 0.0),
        ));
        for stage in 0..2 {
            for _ in 0..3000 {
                app.update();
                if app.world().resource::<Done>().cleared {
                    break;
                }
            }
            assert!(
                app.world().resource::<Done>().cleared,
                "Stage {}",
                stage + 1
            );
            // The flow: Stage Card, then the next Stage.
            app.world_mut()
                .resource_mut::<NextState<Screen>>()
                .set(Screen::StageCard);
            app.update();
            app.update();
            app.world_mut().resource_mut::<Session>().stage = 1;
            app.world_mut().insert_resource(StageRun::new(timeline(1)));
            app.world_mut().resource_mut::<Done>().cleared = false;
            app.world_mut()
                .resource_mut::<NextState<Screen>>()
                .set(Screen::Playing);
            app.update();
        }
    }

    #[test]
    fn both_stages_play_through_in_big_steps() {
        // What a slow browser does at time_scale 8: game frames of up to 2 s.
        for dt in [0.05, 0.1, 0.25] {
            for stage in 0..2 {
                play(stage, dt, 8.0);
            }
        }
    }
}

/// The most a perfect Stage can score, by source (bombed bullets left out:
/// they depend on how much is on screen when the Undertow goes off).
#[derive(Debug, Default)]
pub(crate) struct ScoreBudget {
    enemies: u64,
    formation_bonus: u64,
    /// Skiffs a Ferry launches if it is left alive until it sinks.
    ferry_skiffs: u64,
    /// Every Power-up picked up when already maxed.
    maxed_power_ups: u64,
    clear_and_no_miss: u64,
}

impl ScoreBudget {
    /// A perfect Stage without the extras (maxed Power-ups, milked Ferries).
    pub(crate) fn core(&self) -> u64 {
        self.enemies + self.formation_bonus + self.clear_and_no_miss
    }

    pub(crate) fn total(&self) -> u64 {
        self.enemies
            + self.formation_bonus
            + self.ferry_skiffs
            + self.maxed_power_ups
            + self.clear_and_no_miss
    }
}

pub(crate) fn score_budget(stage: usize) -> ScoreBudget {
    use crate::cabinets::side_shooter::enemies::{Kind, layout};
    let tuning = Tuning::default();
    let s = &tuning.side_shooter;
    let t = &s.enemies;
    let mut budget = ScoreBudget {
        clear_and_no_miss: s.score.stage_clear + s.score.no_miss,
        ..default()
    };
    for spawn in &timeline(stage).spawns {
        let kind = kind_for(&spawn.kind).unwrap();
        let params = params(spawn);
        let pos = Vec2::from(spawn.pos);
        let members = layout(kind, pos, &params, None, t).len() as u64;
        let score = match kind {
            Kind::Skiff => t.skiff.score,
            Kind::Gull => t.gull.score,
            Kind::Bellbuoy => t.bellbuoy.score,
            Kind::Lamplighter => t.lamplighter.score,
            Kind::Hook => t.hook.score,
            Kind::Ferry => t.ferry.score,
            Kind::Barnacle => t.barnacle.score,
            Kind::Clam => t.clam.score,
            Kind::Mote => t.mote.score,
            Kind::ArcPylon => t.arc_gate.score,
            Kind::Cask => t.cask.score,
            Kind::Spout => t.spout.score,
        };
        budget.enemies += members * score;
        if params.drop.is_some() {
            budget.maxed_power_ups += s.score.maxed_power_up;
        } else if members > 1 && kind != Kind::ArcPylon {
            budget.formation_bonus += members * s.score.formation_bonus_per_enemy;
        }
        if kind == Kind::Ferry {
            let f = &t.ferry;
            let alive = (pos.x - f.hold_x) / f.speed + f.hold_seconds;
            let launches = ((alive - f.first_launch_delay) / f.launch_interval).floor() as u64 + 1;
            budget.ferry_skiffs += launches * u64::from(f.launch_count) * t.skiff.score;
        }
    }
    budget
}

#[test]
fn extra_lives_land_where_the_design_doc_says() {
    let tuning = Tuning::default();
    let [one, two] = [score_budget(0), score_budget(1)];
    println!("Stage 1: {} = {one:?}", one.total());
    println!("Stage 2: {} = {two:?}", two.total());
    // The measured totals the design doc's Scoring section quotes.
    assert!((35_000..=47_000).contains(&one.total()), "Stage 1");
    assert!((32_000..=42_000).contains(&two.total()), "Stage 2");
    // Without the extras (maxed Power-ups, Ferries milked for Skiffs), a
    // flawless Stage 1 still passes the first extra life...
    let core = ScoreBudget::core;
    assert!(core(&one) >= tuning.first_extra_life);
    // ...and only a player squeezing out the extras gets the second one
    // before Cabinet 2.
    let second = tuning.first_extra_life + tuning.extra_life_every;
    assert!(core(&one) + core(&two) < second);
    assert!(one.total() + two.total() >= second);
}

/// Terrain detail tiles: each column keeps its variant as it scrolls, and a
/// run of columns uses every variant rather than one repeating tile.
#[test]
fn terrain_detail_varies_by_column_but_holds_still() {
    use super::variant;
    for depth in 0..3 {
        let picks: Vec<usize> = (0..48).map(|c| variant(c, depth, 6)).collect();
        assert!(picks.iter().all(|&v| v < 6));
        for v in 0..6 {
            assert!(picks.contains(&v), "depth {depth}: variant {v} never used");
        }
        assert_eq!(
            picks,
            (0..48).map(|c| variant(c, depth, 6)).collect::<Vec<_>>()
        );
    }
    assert_eq!(variant(5, 1, 1), 0);
    assert_eq!(variant(5, 1, 0), 0);
}

/// A step in the terrain shows an edge on the taller column's side only.
#[test]
fn a_terrain_step_shows_an_edge_on_the_taller_side() {
    use super::exposed_side;
    // Floors: mine rises to -40, the neighbour's to -60.
    assert_eq!(
        exposed_side(false, (-120.0, -40.0), (-120.0, -60.0)),
        Some((-60.0, -40.0))
    );
    assert_eq!(exposed_side(false, (-120.0, -60.0), (-120.0, -40.0)), None);
    assert_eq!(exposed_side(false, (-120.0, -40.0), (-120.0, -40.0)), None);
    // Ceilings: mine hangs down to 50, the neighbour's to 70.
    assert_eq!(
        exposed_side(true, (50.0, 112.0), (70.0, 112.0)),
        Some((50.0, 70.0))
    );
    assert_eq!(exposed_side(true, (70.0, 112.0), (50.0, 112.0)), None);
    // A neighbour with no block at all exposes my whole block.
    assert_eq!(
        exposed_side(false, (-120.0, -40.0), (-120.0, -120.0)),
        Some((-120.0, -40.0))
    );
}
