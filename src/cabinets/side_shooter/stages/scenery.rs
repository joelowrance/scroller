//! Parallax backgrounds for both Stages: sprites from `assets/sprites/`
//! (sea stacks, the lighthouse, wave crests, pipes) plus plain lines for the
//! sky bands, furnace glow and girders. Backgrounds use only Night, Slate,
//! Sea and Rust (docs/cabinets/1-side-shooter.md, Palette).
//!
//! Every piece is placed from the scroll position each frame (a [`Parallax`]
//! factor and a wrap width), so it needs no state and survives rewinds.

use bevy::prelude::*;

use crate::cabinets::side_shooter::palette::{RUST, SEA, SLATE};
use crate::display::{HALF_H, HALF_W};
use crate::flow::Screen;
use crate::sprites::Sprites;

/// Moves at `factor` × the scroll speed, wrapping every `wrap` px.
#[derive(Component, Clone, Copy, Debug)]
pub struct Parallax {
    pub base_x: f32,
    pub factor: f32,
    pub wrap: f32,
}

impl Parallax {
    /// Screen x at a scroll position. Pieces wrap so they are always within
    /// `wrap / 2` of the centre.
    pub fn x_at(&self, position: f32) -> f32 {
        let raw = self.base_x - position * self.factor;
        (raw + self.wrap / 2.0).rem_euclid(self.wrap) - self.wrap / 2.0
    }
}

/// A Stage 2 speck that rises up the shaft once the run-out begins.
#[derive(Component, Clone, Copy, Debug)]
pub struct ShaftSpeck {
    pub base: Vec2,
    /// Scroll position where the run-out starts.
    pub from: f32,
}

/// Horizon of the Stage 1 sea.
const HORIZON: f32 = -40.0;
/// Top of the Stage 1 wave strip; the Bellbuoys ride on it.
const WAVE_TOP: f32 = -104.0;

/// Gaps between horizon props, in px; cycled so the spacing never settles
/// into a beat.
const HORIZON_GAPS: [f32; 7] = [150.0, 95.0, 210.0, 130.0, 70.0, 180.0, 240.0];
/// Where the end-of-Stage headland's centre stops, in screen x.
const HEADLAND_X: f32 = 90.0;

/// The `i`th horizon prop and its height: sea stacks of three shapes, low
/// reefs, a wreck, and the lighthouse once.
fn horizon_prop(sprites: &Sprites, i: usize) -> (Sprite, f32) {
    match i {
        3 => (sprites.sprite("lighthouse", 0), 40.0),
        _ => match i % 6 {
            0 | 2 | 5 => (sprites.frame("sea-stack", 0, i % 3), 36.0),
            1 => (sprites.frame("c1_rocks", 0, (i / 6) % 2), 8.0),
            3 => (sprites.frame("c1_rocks", 0, 1 + (i / 6) % 2), 8.0),
            _ => (sprites.sprite("c1_wreck", 0), 14.0),
        },
    }
}

/// Centre height of the Foundry furnaces (120 px tall): their feet are on
/// the bottom edge, so they never float where the floor is open.
const FURNACE_Y: f32 = 60.0 - HALF_H;

fn piece(commands: &mut Commands, color: Color, size: Vec2, at: Vec2, z: f32, p: Parallax) {
    commands.spawn((
        Sprite::from_color(color, size),
        Transform::from_translation(at.extend(z)),
        p,
        DespawnOnExit(Screen::Playing),
    ));
}

fn sprite_piece(commands: &mut Commands, sprite: Sprite, at: Vec2, z: f32, p: Parallax) {
    commands.spawn((
        sprite,
        Transform::from_translation(at.extend(z)),
        p,
        DespawnOnExit(Screen::Playing),
    ));
}

fn fixed(commands: &mut Commands, color: Color, size: Vec2, at: Vec2, z: f32) {
    let still = Parallax {
        base_x: at.x,
        factor: 0.0,
        wrap: 4.0 * HALF_W,
    };
    piece(commands, color, size, at, z, still);
}

/// Low Tide: a dusk sky in thinning bands with drifting clouds, a far coast
/// and then sea stacks, reefs, a wreck and the lighthouse on the horizon, the
/// headland the Foundry is carved into at the very end, and a wave strip
/// along the bottom. `length` is the Stage length in scroll pixels: the
/// horizon props are spread along all of it, so they never visibly repeat.
pub fn spawn_low_tide(commands: &mut Commands, sprites: &Sprites, length: f32) {
    let full = 2.0 * HALF_W;
    // Sky: Slate lines, closer together toward the horizon.
    let mut gap = 2.0;
    let mut y = HORIZON + 2.0;
    while y < HALF_H {
        fixed(
            commands,
            SLATE,
            Vec2::new(full, 1.0),
            Vec2::new(0.0, y),
            0.1,
        );
        y += gap;
        gap += 1.5;
    }
    // Clouds: barely moving, the far ones slowest.
    for (i, (x, y)) in [
        (-130.0, 96.0),
        (-20.0, 70.0),
        (90.0, 102.0),
        (170.0, 52.0),
        (260.0, 84.0),
        (-200.0, 40.0),
    ]
    .into_iter()
    .enumerate()
    {
        let p = Parallax {
            base_x: x,
            factor: if y > 60.0 { 0.04 } else { 0.08 },
            wrap: full + 160.0,
        };
        let cloud = sprites.frame("c1_cloud", 0, i % 4);
        sprite_piece(commands, cloud, Vec2::new(x, y), 0.15, p);
    }
    // Far coast: three different stretches of headland, end to end.
    let coast_width = 320.0;
    for i in 0..3 {
        let x = i as f32 * coast_width;
        let p = Parallax {
            base_x: x,
            factor: 0.12,
            wrap: 3.0 * coast_width,
        };
        let coast = sprites.frame("c1_far_coast", 0, i);
        sprite_piece(commands, coast, Vec2::new(x, HORIZON + 12.0), 0.3, p);
    }
    // Sea: Sea dashes in rows, faster the nearer they are.
    for (row, y) in [-44.0, -50.0, -58.0, -68.0, -80.0, -94.0]
        .into_iter()
        .enumerate()
    {
        let factor = 0.2 + 0.12 * row as f32;
        let spacing = 30.0 - 3.0 * row as f32;
        let mut x = -HALF_W + (row as f32 * 7.0) % spacing;
        while x < HALF_W + 32.0 {
            let p = Parallax {
                base_x: x,
                factor,
                wrap: full + 64.0,
            };
            piece(
                commands,
                SEA,
                Vec2::new(4.0 + row as f32, 1.0),
                Vec2::new(x, y),
                0.2,
                p,
            );
            x += spacing;
        }
    }
    // Horizon props, spread along the whole Stage at uneven gaps.
    let factor = 0.35;
    let travel = length * factor + full;
    let mut x = -120.0;
    let mut i = 0;
    while x < travel - HALF_W {
        let (sprite, height) = horizon_prop(sprites, i);
        let p = Parallax {
            base_x: x,
            factor,
            wrap: travel + full,
        };
        sprite_piece(
            commands,
            sprite,
            Vec2::new(x, HORIZON + height / 2.0 - 2.0),
            0.5,
            p,
        );
        x += HORIZON_GAPS[i % HORIZON_GAPS.len()];
        i += 1;
    }
    // The headland at the end: it rises in over the last few seconds and
    // stops at the right of the screen as the Stage clears.
    let headland = Parallax {
        base_x: HEADLAND_X + length * factor,
        factor,
        // Wider than the whole Stage, so it never wraps back in.
        wrap: 4.0 * (HEADLAND_X + length * factor + full),
    };
    let at = Vec2::new(headland.base_x, HORIZON + 46.0);
    sprite_piece(
        commands,
        sprites.sprite("c1_headland", 0),
        at,
        0.55,
        headland,
    );
    // Wave strip: a Sea band with Slate crests moving at the scroll speed.
    let band = Vec2::new(full, WAVE_TOP + HALF_H);
    fixed(
        commands,
        SEA,
        band,
        Vec2::new(0.0, (WAVE_TOP - HALF_H) / 2.0),
        2.5,
    );
    let mut x = -HALF_W;
    while x < HALF_W + 16.0 {
        let p = Parallax {
            base_x: x,
            factor: 1.0,
            wrap: full + 32.0,
        };
        let crest = Vec2::new(x, WAVE_TOP + 0.5);
        sprite_piece(commands, sprites.sprite("wave-crest", 0), crest, 2.6, p);
        x += 16.0;
    }
}

/// The Foundry: furnace glow in Rust bands, distant furnaces, Slate
/// gantries, then chains and pipes. The terrain is drawn separately.
pub fn spawn_foundry(commands: &mut Commands, sprites: &Sprites, runout_from: f32) {
    let full = 2.0 * HALF_W;
    // Furnace glow: Rust lines, thinning upward.
    let mut gap = 2.0;
    let mut y = -HALF_H + 1.0;
    while y < 20.0 {
        fixed(commands, RUST, Vec2::new(full, 1.0), Vec2::new(0.0, y), 0.1);
        y += gap;
        gap += 1.5;
    }
    // Furnaces far behind the gantries, standing on the bottom edge, barely
    // moving.
    for (i, x) in [-150.0, -10.0, 140.0, 260.0, 400.0].into_iter().enumerate() {
        let p = Parallax {
            base_x: x,
            factor: 0.15,
            wrap: 700.0,
        };
        let furnace = sprites.frame("c1_furnace", 0, i % 2);
        sprite_piece(commands, furnace, Vec2::new(x, FURNACE_Y), 0.15, p);
    }
    // Gantries: girders and cross-beams.
    let wrap = full + 160.0;
    let mut x = -HALF_W;
    while x < HALF_W + 160.0 {
        let p = Parallax {
            base_x: x,
            factor: 0.25,
            wrap,
        };
        piece(
            commands,
            SLATE,
            Vec2::new(4.0, 2.0 * HALF_H),
            Vec2::new(x, 0.0),
            0.2,
            p,
        );
        for beam_y in [44.0, -24.0] {
            let at = Vec2::new(x + 40.0, beam_y);
            let beam = Parallax { base_x: at.x, ..p };
            piece(commands, SLATE, Vec2::new(80.0, 3.0), at, 0.2, beam);
        }
        x += 80.0;
    }
    // Chains hanging from above, and pipes.
    let wrap = full + 80.0;
    for (i, x) in [-140.0, -60.0, 30.0, 110.0, 190.0].into_iter().enumerate() {
        let length = 30.0 + (i as f32 * 23.0) % 50.0;
        let p = Parallax {
            base_x: x,
            factor: 0.5,
            wrap,
        };
        let mut y = HALF_H - 14.0;
        while y > HALF_H - 14.0 - length {
            piece(
                commands,
                SLATE,
                Vec2::new(2.0, 3.0),
                Vec2::new(x, y),
                0.5,
                p,
            );
            y -= 5.0;
        }
        let pipe = Vec2::new(x + 30.0, -40.0 - (i as f32 * 17.0) % 40.0);
        let pipe_sprite = sprites.sprite("pipe", 0);
        let along = Parallax {
            base_x: pipe.x,
            ..p
        };
        sprite_piece(commands, pipe_sprite, pipe, 0.5, along);
    }
    // Specks rising up the shaft in the run-out.
    for i in 0..24 {
        let base = Vec2::new(
            -HALF_W + (i as f32 * 53.0) % full,
            -HALF_H + (i as f32 * 37.0) % (2.0 * HALF_H),
        );
        commands.spawn((
            Sprite::from_color(SEA, Vec2::splat(2.0)),
            Transform::from_translation(base.extend(0.4)),
            Visibility::Hidden,
            ShaftSpeck {
                base,
                from: runout_from,
            },
            DespawnOnExit(Screen::Playing),
        ));
    }
}

pub fn scroll(position: f32, mut pieces: Query<(&Parallax, &mut Transform)>) {
    for (p, mut t) in &mut pieces {
        t.translation.x = p.x_at(position).round();
    }
}

pub fn rise(
    position: f32,
    mut specks: Query<(&ShaftSpeck, &mut Transform, &mut Visibility), Without<Parallax>>,
) {
    for (speck, mut t, mut vis) in &mut specks {
        let into = position - speck.from;
        if into <= 0.0 {
            vis.set_if_neq(Visibility::Hidden);
            continue;
        }
        vis.set_if_neq(Visibility::Inherited);
        let y = (speck.base.y + HALF_H + into * 1.5).rem_euclid(2.0 * HALF_H) - HALF_H;
        let x = (speck.base.x + HALF_W - into * 0.3).rem_euclid(2.0 * HALF_W) - HALF_W;
        t.translation.x = x.round();
        t.translation.y = y.round();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parallax_moves_at_its_factor_and_wraps() {
        let p = Parallax {
            base_x: 0.0,
            factor: 0.5,
            wrap: 400.0,
        };
        assert_eq!(p.x_at(0.0), 0.0);
        assert_eq!(p.x_at(100.0), -50.0);
        // 0.5 × 500 = 250 px left: wrapped back in from the right.
        assert_eq!(p.x_at(500.0), 150.0);
        let still = Parallax { factor: 0.0, ..p };
        assert_eq!(still.x_at(12345.0), 0.0);
    }

    /// The end-of-Stage headland is off screen until the last stretch and
    /// stops at the right of the screen as the Stage clears.
    #[test]
    fn the_headland_arrives_only_at_the_end() {
        let mut app = App::new();
        let length = 4740.0;
        let mut commands_app = app.world_mut().commands();
        spawn_low_tide(&mut commands_app, &Sprites::default(), length);
        app.world_mut().flush();
        let mut q = app.world_mut().query::<(&Parallax, &Transform)>();
        let headland = q
            .iter(app.world())
            .map(|(p, _)| *p)
            .max_by(|a, b| a.wrap.total_cmp(&b.wrap))
            .expect("scenery");
        let edge = HALF_W + 80.0; // its half width
        assert!(headland.x_at(0.0) > edge, "hidden at the start");
        assert!(headland.x_at(length / 2.0) > edge, "hidden mid-Stage");
        assert!((headland.x_at(length) - HEADLAND_X).abs() < 0.5);
    }
}
