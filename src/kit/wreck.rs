//! A big enemy's death: instead of vanishing in one blast, an enemy with a
//! [`Wreck`] stays on screen as a husk while a chain of blasts runs across
//! its hull, then goes out in a final blast with a shake and a hit-stop.
//! Its points rise from where it died.
//!
//! The kill itself lands at once ([`EnemyDestroyed`](super::EnemyDestroyed)
//! and the score are sent on the killing hit): the husk has no
//! [`Health`](super::Health) or [`Layer`](super::Layer), so nothing can hit
//! it or be hit by it. A Cabinet should stop the husk's AI while it has
//! [`Wrecking`].

use bevy::prelude::*;

use super::effects::{Blast, BlastSize, EffectRng, Flash, ImpactFreeze, Shake, Spark, cabinet};
use crate::display::{HALF_H, HALF_W};
use crate::flow::Screen;
use crate::font::PixelText;
use crate::run::Session;
use crate::sprites::palette::{self, PALETTES};
use crate::tuning::{KitTuning, Tuning};

/// Put on an enemy to give it a big death: `blasts` blasts across an area
/// of `area` (its sprite size) before the final one.
#[derive(Component, Clone, Copy, Debug)]
pub struct Wreck {
    pub blasts: u32,
    pub area: Vec2,
}

/// A destroyed [`Wreck`] whose chain of blasts is running.
#[derive(Component, Clone, Debug)]
pub struct Wrecking {
    blasts_left: u32,
    /// Seconds to the next blast.
    next: f32,
    area: Vec2,
    points: u64,
}

impl Wrecking {
    pub fn new(wreck: &Wreck, points: u64) -> Self {
        Self {
            blasts_left: wreck.blasts,
            next: 0.0,
            area: wreck.area,
            points,
        }
    }

    /// Seconds from the kill to the final blast.
    pub fn seconds(&self, k: &KitTuning) -> f32 {
        self.blasts_left as f32 * k.wreck.blast_seconds
    }
}

/// What a wreck does on one step of its chain.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum WreckStep {
    /// A chain blast at this offset from the wreck's centre.
    Blast(Vec2),
    /// The final blast: the wreck goes.
    Final,
}

impl Wrecking {
    /// Advances by `dt` and says what happens now, if anything. `roll`
    /// gives numbers in 0..1 for where on the hull a blast lands.
    pub fn step(
        &mut self,
        dt: f32,
        k: &KitTuning,
        mut roll: impl FnMut() -> f32,
    ) -> Option<WreckStep> {
        self.next -= dt;
        if self.next > 0.0 {
            return None;
        }
        if self.blasts_left == 0 {
            return Some(WreckStep::Final);
        }
        self.blasts_left -= 1;
        self.next += k.wreck.blast_seconds.max(0.01);
        // Within the middle 80% of the hull, so fireballs sit on the ship.
        let offset = Vec2::new(roll() - 0.5, roll() - 0.5) * self.area * 0.8;
        Some(WreckStep::Blast(offset))
    }

    /// Whether this was worth a big explosion (shake and hit-stop).
    fn big(&self, k: &KitTuning) -> bool {
        self.points >= k.big_explosion_score
    }
}

/// Runs each wreck's chain: blasts across the hull, each with a flash and a
/// spark, then the final blast, shake and hit-stop.
#[allow(clippy::too_many_arguments)]
pub(super) fn run_wrecks(
    mut commands: Commands,
    time: Res<Time>,
    tuning: Res<Tuning>,
    mut rng: ResMut<EffectRng>,
    mut freeze: ResMut<ImpactFreeze>,
    mut wrecks: Query<(Entity, &mut Wrecking, &Transform)>,
    mut blasts: MessageWriter<Blast>,
    mut sparks: MessageWriter<Spark>,
    mut flashes: MessageWriter<Flash>,
    mut shake: MessageWriter<Shake>,
) {
    let k = &tuning.kit;
    for (entity, mut wreck, transform) in &mut wrecks {
        let at = transform.translation.truncate();
        let big = wreck.big(k);
        match wreck.step(time.delta_secs(), k, || rng.next()) {
            None => {}
            Some(WreckStep::Blast(offset)) => {
                let size = if big {
                    BlastSize::Medium
                } else {
                    BlastSize::Small
                };
                blasts.write(Blast {
                    at: at + offset,
                    size,
                });
                sparks.write(Spark { at: at + offset });
                flashes.write(Flash(entity));
                if big {
                    shake.write(Shake(k.shake_on_big_explosion * 0.3));
                }
            }
            Some(WreckStep::Final) => {
                commands.entity(entity).try_despawn();
                let size = match BlastSize::for_score(wreck.points, k) {
                    BlastSize::Small => BlastSize::Medium,
                    size => size,
                };
                blasts.write(Blast { at, size });
                if big {
                    shake.write(Shake(k.wreck.final_shake));
                    freeze.0 = freeze.0.max(k.wreck.final_hit_stop);
                }
            }
        }
    }
}

/// The points a wreck was worth, rising from where it died.
#[derive(Component)]
pub(super) struct WreckScore {
    age: f32,
    from: Vec2,
}

/// Over the fireballs and debris.
const SCORE_Z: f32 = 33.0;

/// Shows the points of each new wreck where it died.
pub(super) fn show_wreck_scores(
    mut commands: Commands,
    session: Option<Res<Session>>,
    wrecks: Query<(&Wrecking, &Transform), Added<Wrecking>>,
) {
    let colors = PALETTES[cabinet(session.as_deref()).min(PALETTES.len() - 1)];
    for (wreck, transform) in &wrecks {
        if wreck.points == 0 {
            continue;
        }
        let at = transform.translation.truncate();
        let text = PixelText::new(wreck.points.to_string(), colors.color(palette::BRIGHT))
            .shadowed(colors.color(palette::BACKDROP));
        commands.spawn((
            WreckScore { age: 0.0, from: at },
            text,
            Transform::from_translation(score_position(at, 0.0).extend(SCORE_Z)),
            DespawnOnExit(Screen::Playing),
        ));
    }
}

/// Where the points show, `rise` pixels over where the wreck died, kept
/// on screen and clear of the HUD along the top.
pub fn score_position(from: Vec2, rise: f32) -> Vec2 {
    const HUD: f32 = 24.0;
    const MARGIN: f32 = 16.0;
    Vec2::new(
        from.x.clamp(-HALF_W + MARGIN, HALF_W - MARGIN),
        (from.y + rise).clamp(-HALF_H + MARGIN, HALF_H - HUD),
    )
    .round()
}

/// The points rise, blink at the end, then go.
pub(super) fn rise_wreck_scores(
    mut commands: Commands,
    time: Res<Time>,
    tuning: Res<Tuning>,
    mut scores: Query<(Entity, &mut WreckScore, &mut Transform, &mut Visibility)>,
) {
    let w = &tuning.kit.wreck;
    for (entity, mut score, mut transform, mut visibility) in &mut scores {
        score.age += time.delta_secs();
        let t = score.age / w.score_seconds.max(0.01);
        if t >= 1.0 {
            commands.entity(entity).try_despawn();
            continue;
        }
        let at = score_position(score.from, w.score_rise * t);
        transform.translation.x = at.x;
        transform.translation.y = at.y;
        let on = t < 0.7 || ((score.age * 16.0) as u32).is_multiple_of(2);
        visibility.set_if_neq(if on {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every step up to and including the final blast, and when each came.
    fn steps(wreck: &mut Wrecking, k: &KitTuning, dt: f32) -> Vec<(f32, WreckStep)> {
        let mut out = Vec::new();
        for frame in 0..1000 {
            if let Some(step) = wreck.step(dt, k, || 0.5) {
                out.push((frame as f32 * dt, step));
                if step == WreckStep::Final {
                    break;
                }
            }
        }
        out
    }

    #[test]
    fn a_wreck_blasts_its_hull_then_goes_out() {
        let k = KitTuning::default();
        let wreck = Wreck {
            blasts: 4,
            area: Vec2::new(48.0, 32.0),
        };
        let mut w = Wrecking::new(&wreck, 2000);
        let seconds = w.seconds(&k);
        let out = steps(&mut w, &k, 1.0 / 60.0);
        assert_eq!(out.len(), 5);
        assert!(
            out[..4]
                .iter()
                .all(|(_, s)| matches!(s, WreckStep::Blast(_)))
        );
        // The first blast goes off on the kill, the final one on time.
        assert_eq!(out[0].0, 0.0);
        assert_eq!(out[4].1, WreckStep::Final);
        assert!((out[4].0 - seconds).abs() < 0.02, "final at {}", out[4].0);
        assert!(w.big(&k));
    }

    #[test]
    fn chain_blasts_land_on_the_hull() {
        let k = KitTuning::default();
        let area = Vec2::new(20.0, 14.0);
        let mut w = Wrecking::new(&Wreck { blasts: 3, area }, 500);
        let mut rolls = [0.0, 1.0, 0.999, 0.0, 0.3, 0.7].into_iter().cycle();
        for _ in 0..3 {
            let step = w.step(1.0, &k, || rolls.next().unwrap());
            let Some(WreckStep::Blast(offset)) = step else {
                panic!("expected a blast, got {step:?}");
            };
            assert!(offset.x.abs() <= area.x / 2.0 && offset.y.abs() <= area.y / 2.0);
        }
        assert!(!w.big(&k), "a Lamplighter is not worth a big explosion");
    }

    #[test]
    fn the_points_stay_on_screen_and_clear_of_the_hud() {
        assert_eq!(
            score_position(Vec2::new(10.0, 0.0), 14.0),
            Vec2::new(10.0, 14.0)
        );
        let top = score_position(Vec2::new(HALF_W + 20.0, HALF_H - 2.0), 14.0);
        assert!(top.y <= HALF_H - 24.0 && top.x < HALF_W);
        assert!(score_position(Vec2::new(0.0, -HALF_H - 30.0), 0.0).y > -HALF_H);
    }
}
