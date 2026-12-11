//! A short HP bar under a big enemy, so the player can see it is being worn
//! down. Put a [`HealthBar`] on an entity with [`Health`]; the kit draws the
//! bar under it, a pale "just lost" stretch draining behind the live HP, and
//! takes the bar away when the entity is destroyed or gone.

use bevy::prelude::*;

use super::combat::Health;
use super::effects::cabinet;
use crate::flow::Screen;
use crate::run::Session;
use crate::sprites::palette::{self, PALETTES};

/// Draw an HP bar `width` pixels wide, `below` pixels under the entity's
/// centre, measuring its [`Health`] against `full`.
#[derive(Component, Clone, Copy, Debug)]
pub struct HealthBar {
    pub full: u32,
    pub width: f32,
    pub below: f32,
}

impl HealthBar {
    /// How full the bar is, 0 to 1.
    pub fn fraction(&self, health: &Health) -> f32 {
        (health.0 as f32 / self.full.max(1) as f32).clamp(0.0, 1.0)
    }
}

/// The bar itself, following `owner`.
#[derive(Component)]
pub(super) struct Bar {
    owner: Entity,
    /// The pale stretch: HP lost recently, draining toward the live HP.
    lag: f32,
}

#[derive(Component)]
pub(super) struct BarFill;

#[derive(Component)]
pub(super) struct BarLag;

/// How fast the "just lost" stretch drains, in bars per second. A look.
const LAG_DRAIN: f32 = 0.6;
/// Over enemies, under explosions.
const BAR_Z: f32 = 28.0;
/// The fill's height. Round it go a 1 px dark gap and a 1 px bright frame,
/// so the bar reads over the night sky and over the ship alike.
const FILL_H: f32 = 2.0;

pub(super) fn add_health_bars(
    mut commands: Commands,
    session: Option<Res<Session>>,
    added: Query<(Entity, &HealthBar), Added<HealthBar>>,
) {
    let colors = PALETTES[cabinet(session.as_deref()).min(PALETTES.len() - 1)];
    for (owner, bar) in &added {
        let fill = |color, z| {
            (
                Sprite::from_color(colors.color(color), Vec2::new(bar.width, FILL_H)),
                Transform::from_xyz(0.0, 0.0, z),
            )
        };
        commands
            .spawn((
                Bar { owner, lag: 1.0 },
                Sprite::from_color(
                    colors.color(palette::BRIGHT),
                    Vec2::new(bar.width + 4.0, FILL_H + 4.0),
                ),
                Transform::from_xyz(0.0, 0.0, BAR_Z),
                Visibility::Hidden,
                DespawnOnExit(Screen::Playing),
            ))
            .with_children(|c| {
                c.spawn((
                    Sprite::from_color(
                        colors.color(palette::BACKDROP),
                        Vec2::new(bar.width + 2.0, FILL_H + 2.0),
                    ),
                    Transform::from_xyz(0.0, 0.0, 0.05),
                ));
                c.spawn((BarLag, fill(palette::BRIGHT, 0.1)));
                c.spawn((BarFill, fill(palette::DANGER, 0.2)));
            });
    }
}

/// Where a fill of `fraction` of a `width` bar sits and how wide it is: it
/// keeps to the bar's left end.
pub fn fill_layout(width: f32, fraction: f32) -> (f32, f32) {
    let w = (width * fraction.clamp(0.0, 1.0)).round();
    (-width / 2.0 + w / 2.0, w)
}

#[allow(clippy::type_complexity)]
pub(super) fn run_health_bars(
    mut commands: Commands,
    time: Res<Time>,
    owners: Query<
        (&Transform, &Health, &HealthBar),
        (Without<Bar>, Without<BarFill>, Without<BarLag>),
    >,
    mut bars: Query<(Entity, &mut Bar, &mut Transform, &mut Visibility, &Children)>,
    mut fills: Query<
        (&mut Sprite, &mut Transform, Has<BarLag>),
        (Or<(With<BarFill>, With<BarLag>)>, Without<Bar>),
    >,
) {
    for (entity, mut bar, mut transform, mut visibility, children) in &mut bars {
        let Ok((owner, health, spec)) = owners.get(bar.owner) else {
            commands.entity(entity).try_despawn();
            continue;
        };
        let at = owner.translation.truncate() - Vec2::Y * spec.below;
        transform.translation.x = at.x.round();
        transform.translation.y = at.y.round();
        visibility.set_if_neq(Visibility::Inherited);
        let live = spec.fraction(health);
        bar.lag = (bar.lag - LAG_DRAIN * time.delta_secs()).max(live);
        for child in children.iter() {
            let Ok((mut sprite, mut transform, is_lag)) = fills.get_mut(child) else {
                continue;
            };
            let (x, w) = fill_layout(spec.width, if is_lag { bar.lag } else { live });
            sprite.custom_size = Some(Vec2::new(w, FILL_H));
            transform.translation.x = x;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_fill_keeps_to_the_left_end() {
        assert_eq!(fill_layout(32.0, 1.0), (0.0, 32.0));
        assert_eq!(fill_layout(32.0, 0.5), (-8.0, 16.0));
        assert_eq!(fill_layout(32.0, 0.0), (-16.0, 0.0));
        assert_eq!(fill_layout(32.0, 2.0), (0.0, 32.0));
    }

    #[test]
    fn the_bar_measures_health_against_full() {
        let bar = HealthBar {
            full: 300,
            width: 32.0,
            below: 20.0,
        };
        assert_eq!(bar.fraction(&Health(300)), 1.0);
        assert_eq!(bar.fraction(&Health(75)), 0.25);
        assert_eq!(bar.fraction(&Health(0)), 0.0);
    }
}
