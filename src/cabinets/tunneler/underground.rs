//! The Stage as it plays: the current Field, its clock and props, cave-ins,
//! leaving through the Gate and the pan to the next Field, and restarts
//! (`docs/cabinets/retired/3-tunneler.md`, "Fields", "Cave-ins", "Losing a life").
//!
//! The kit runs the Stage on a timeline one unit long per Field. Its cursor
//! follows [`Underground::mark`] (through [`DrivenScroll`], the kit's
//! per-frame limit): taking cores moves the mark through the Field's unit
//! (up to [`CORES_SHARE`] of it), and leaving through the Gate to the next.
//! So the kit clears the Stage after the last Gate, rewinds a lost life to
//! the current Field's Restart Point (its entry), and reports progress as
//! Fields and cores done.

use bevy::prelude::*;

use super::field::{
    COLS, Exit, Field, FieldSpec, ROWS, TILE, Tile, cell_at, cell_center, cheapest_path,
};
use super::hero::Digger;
use super::power_ups::PowerUps;
use super::tuning::TunnelerTuning;
use crate::audio::{PlaySfx, Sfx};
use crate::cabinets::ScoreGained;
use crate::kit::timeline::{RestartPoint, SpeedKey};
use crate::kit::{
    DrivenScroll, Explode, Hero, HeroStruck, Invulnerable, Shield, ShieldAbsorbed, StageRestarted,
    StageRun, StageTimeline, combat::hero_invincible,
};
use crate::tuning::Tuning;

/// How fast the timeline runs to the next Field's mark once driven.
const DRIVE_SPEED: f32 = 1000.0;
/// The share of a Field's unit of the timeline its cores fill; the Gate
/// fills the rest.
pub const CORES_SHARE: f32 = 0.9;

/// The Stage underway.
#[derive(Resource)]
pub struct Underground {
    pub fields: Vec<FieldSpec>,
    /// Which Field is playing.
    pub index: usize,
    pub field: Field,
    /// Seconds played in this Field.
    pub seconds: f32,
    pub props_left: u32,
    /// The Hero walked into the open Gate this frame or earlier.
    pub leaving: bool,
    /// Where the kit's timeline should be (see [`drive_to`]).
    pub mark: f32,
    pub pan: Option<Pan>,
}

/// The view sliding to the next Field.
pub struct Pan {
    pub left: f32,
    pub total: f32,
    /// Where the next Field sits relative to this one, in world pixels.
    pub shift: Vec2,
    pub next: Field,
}

impl Pan {
    /// 0 at the start, 1 at the end, eased.
    pub fn fraction(&self) -> f32 {
        let f = 1.0 - (self.left / self.total).clamp(0.0, 1.0);
        f * f * (3.0 - 2.0 * f)
    }
}

/// A Jolt went off: S3's enemies are stunned by it.
#[derive(Message, Clone, Debug)]
pub struct Jolted {
    pub from: IVec2,
    pub facing: IVec2,
    pub cells: Vec<IVec2>,
    /// It knocked out a strut.
    pub took_strut: bool,
    /// Where its arc ends, in world pixels: a Jolt that takes nothing
    /// sparks there.
    pub arc_end: Vec2,
}

/// A span fell in: everything in `cells` is buried (S3 buries the enemies).
#[derive(Message, Clone, Debug)]
#[allow(dead_code)]
pub struct CaveInFell {
    pub cells: Vec<IVec2>,
}

impl Underground {
    pub fn new(fields: Vec<FieldSpec>, power: &PowerUps, t: &TunnelerTuning) -> Self {
        let field = Field::parse(&fields[0]).expect("Stage files are checked by the tests");
        Self {
            fields,
            index: 0,
            field,
            seconds: 0.0,
            props_left: power.props_per_field(t),
            leaving: false,
            mark: 0.0,
            pan: None,
        }
    }

    pub fn is_last(&self) -> bool {
        self.index + 1 >= self.fields.len()
    }

    /// The kit's timeline: one unit per Field, with each Field's entry as
    /// its Restart Point.
    pub fn timeline(fields: &[FieldSpec]) -> StageTimeline {
        StageTimeline {
            length: fields.len() as f32,
            speed: vec![SpeedKey {
                from: 0.0,
                speed: DRIVE_SPEED,
            }],
            restart_points: fields
                .iter()
                .enumerate()
                .map(|(i, spec)| {
                    let entry = Field::parse(spec).expect("checked").entry;
                    let at = cell_center(entry);
                    RestartPoint {
                        at: i as f32,
                        hero: (at.x, at.y),
                    }
                })
                .collect(),
            spawns: Vec::new(),
        }
    }

    /// Seconds the Stage takes at pace: its pars plus the pans between
    /// Fields.
    pub fn pace_seconds(fields: &[FieldSpec], t: &TunnelerTuning) -> f32 {
        let pars: f32 = fields.iter().map(|f| f.par).sum();
        pars + fields.len().saturating_sub(1) as f32 * t.field.pan_seconds
    }
}

/// Where the timeline stands: Fields done plus this Field's cores.
pub fn drive_to(index: usize, field: &Field, leaving: bool) -> f32 {
    if leaving {
        return (index + 1) as f32;
    }
    let taken = field.cores_total - field.cores_left;
    let share = if field.cores_total == 0 {
        0.0
    } else {
        taken as f32 / field.cores_total as f32
    };
    index as f32 + CORES_SHARE * share
}

/// Points for clearing a Field `seconds` into it.
pub fn field_clear_points(t: &TunnelerTuning, par: f32, seconds: f32) -> u64 {
    let under = (par - seconds).max(0.0).floor() as u64;
    t.score.field_clear + t.score.par_bonus * under
}

/// The world offset from one Field to the next through `exit`.
pub fn shift(exit: Exit) -> Vec2 {
    let (w, h) = (COLS as f32 * TILE, ROWS as f32 * TILE);
    match exit {
        Exit::Down => Vec2::new(0.0, -h),
        Exit::Right => Vec2::new(w, 0.0),
        Exit::Up => Vec2::new(0.0, h),
    }
}

/// The Field clock and the rumbles. A span falling on the Hero is a hit.
#[allow(clippy::too_many_arguments)]
pub(super) fn run_field(
    time: Res<Time>,
    tuning: Res<Tuning>,
    mut under: ResMut<Underground>,
    hero: Single<&Transform, With<Hero>>,
    mut struck: MessageWriter<HeroStruck>,
    mut fell: MessageWriter<CaveInFell>,
    mut sfx: MessageWriter<PlaySfx>,
) {
    if under.pan.is_some() {
        return;
    }
    let dt = time.delta_secs();
    under.seconds += dt;
    let reach = tuning.tunneler.strut.reach_tiles;
    let hero_cell = cell_at(hero.translation.truncate());
    if under.field.puddles.iter().any(|p| p.left <= dt) {
        sfx.write(PlaySfx(Sfx::PuddleFizz));
    }
    for cave in under.field.tick(dt, reach) {
        sfx.write(PlaySfx(Sfx::CaveIn));
        if cave.cells.contains(&hero_cell) && !hero_invincible(&tuning) {
            struck.write(HeroStruck { from: None });
        }
        fell.write(CaveInFell { cells: cave.cells });
    }
}

/// The Hero reached the open Gate: pay the Field and drive the timeline one
/// Field on. On the last Field the kit then clears the Stage; otherwise the
/// view pans to the next Field.
pub(super) fn leave_through_gate(
    tuning: Res<Tuning>,
    mut under: ResMut<Underground>,
    mut score: MessageWriter<ScoreGained>,
    mut sfx: MessageWriter<PlaySfx>,
) {
    if !under.leaving || under.pan.is_some() {
        return;
    }
    let t = &tuning.tunneler;
    let par = under.field.par;
    score.write(ScoreGained(field_clear_points(t, par, under.seconds)));
    under.mark = drive_to(under.index, &under.field, true);
    if under.is_last() {
        // The kit clears the Stage as the timeline reaches its end.
        return;
    }
    let next = Field::parse(&under.fields[under.index + 1]).expect("checked by the tests");
    let shift = shift(under.field.exit);
    under.pan = Some(Pan {
        left: t.field.pan_seconds,
        total: t.field.pan_seconds,
        shift,
        next,
    });
    sfx.write(PlaySfx(Sfx::FieldPan));
}

/// Lets the kit's timeline move only as far as the mark: [`DrivenScroll`]
/// is how far it may move this frame. Runs before the kit's timeline step.
pub(super) fn drive_timeline(
    under: Res<Underground>,
    stage: Res<StageRun>,
    mut driven: ResMut<DrivenScroll>,
) {
    driven.0 = (under.mark - stage.cursor.position).max(0.0);
}

/// Runs the pan; at its end the next Field plays from its entry.
pub(super) fn run_pan(
    time: Res<Time>,
    tuning: Res<Tuning>,
    power: Res<PowerUps>,
    mut under: ResMut<Underground>,
    mut hero: Single<(&mut Digger, &mut Transform), With<Hero>>,
) {
    let Some(pan) = &mut under.pan else { return };
    pan.left -= time.delta_secs();
    let (digger, transform) = &mut *hero;
    if pan.left > 0.0 {
        let at = digger.position() - pan.shift * pan.fraction();
        transform.translation.x = at.x;
        transform.translation.y = at.y;
        return;
    }
    let pan = under.pan.take().expect("matched above");
    under.index += 1;
    under.field = pan.next;
    under.seconds = 0.0;
    under.leaving = false;
    under.props_left = power.props_per_field(&tuning.tunneler);
    let facing = digger.facing;
    **digger = Digger::at(under.field.entry);
    digger.facing = facing;
    let at = digger.position();
    transform.translation.x = at.x;
    transform.translation.y = at.y;
}

/// After a lost life the Hero is back at the Field's entry. The tunnels,
/// cores, struts and clock stay; puddles dry up.
pub(super) fn after_restart(
    tuning: Res<Tuning>,
    mut restarted: MessageReader<StageRestarted>,
    mut under: ResMut<Underground>,
    mut hero: Single<(&mut Digger, &mut Transform, &mut Invulnerable), With<Hero>>,
) {
    if restarted.read().last().is_none() {
        return;
    }
    under.field.puddles.clear();
    under.leaving = false;
    let (digger, transform, invulnerable) = &mut *hero;
    **digger = Digger::at(under.field.entry);
    let at = digger.position();
    transform.translation.x = at.x;
    transform.translation.y = at.y;
    invulnerable.0 = tuning.tunneler.hero.respawn_invulnerable_seconds;
}

/// The Ward took the hit: it's gone. If the hit was a cave-in, the Hero is
/// pushed out of the rubble to the nearest open tile.
pub(super) fn ward_absorbed(
    mut absorbed: MessageReader<ShieldAbsorbed>,
    mut power: ResMut<PowerUps>,
    under: Res<Underground>,
    mut hero: Single<(&mut Digger, &mut Transform), With<Hero>>,
    mut explode: MessageWriter<Explode>,
    mut sfx: MessageWriter<PlaySfx>,
) {
    if absorbed.read().count() == 0 {
        return;
    }
    power.ward = false;
    sfx.write(PlaySfx(Sfx::WardBreak));
    let (digger, transform) = &mut *hero;
    explode.write(Explode {
        at: transform.translation.truncate(),
        color: super::palette::SPROUT,
    });
    let cell = cell_at(transform.translation.truncate());
    if under.field.tile(cell) == Tile::Rubble
        && let Some(out) = nearest_open(&under.field, cell)
    {
        **digger = Digger::at(out);
        let at = digger.position();
        transform.translation.x = at.x;
        transform.translation.y = at.y;
    }
}

/// The nearest open cell, counting steps through anything but bedrock.
pub fn nearest_open(field: &Field, from: IVec2) -> Option<IVec2> {
    cheapest_path(
        from,
        |at| field.is_open(at) && field.tile(at) != Tile::Gate,
        |at| field.hero_ground(at).map(|_| 1.0),
    )
    .and_then(|p| p.last().copied())
}

/// Keeps the Hero's Ward charge in step with the Power-ups.
pub(super) fn sync_shield(power: Res<PowerUps>, mut shield: Single<&mut Shield, With<Hero>>) {
    if power.is_changed() {
        shield.charges = power.ward as u32;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_field_clear_pays_for_whole_seconds_under_par() {
        let t = TunnelerTuning::default();
        assert_eq!(field_clear_points(&t, 40.0, 30.5), 1000 + 50 * 9);
        assert_eq!(field_clear_points(&t, 40.0, 41.0), 1000);
    }

    #[test]
    fn cores_and_gates_drive_the_timeline() {
        use crate::cabinets::tunneler::field::FieldSpec;
        let mut rows = vec![".".repeat(20); 14];
        rows[0] = "E*..*...............".into();
        rows[13] = "G...................".into();
        let spec = FieldSpec {
            name: "t".into(),
            exit: Exit::Down,
            par: 40.0,
            seed: 0,
            rows,
        };
        let mut f = Field::parse(&spec).unwrap();
        assert_eq!(drive_to(1, &f, false), 1.0);
        f.dig(IVec2::new(1, 0));
        assert_eq!(drive_to(1, &f, false), 1.45);
        f.dig(IVec2::new(4, 0));
        assert_eq!(drive_to(1, &f, false), 1.9);
        assert_eq!(drive_to(1, &f, true), 2.0);
    }

    #[test]
    fn each_pan_moves_one_field_over() {
        assert_eq!(shift(Exit::Down), Vec2::new(0.0, -224.0));
        assert_eq!(shift(Exit::Right), Vec2::new(320.0, 0.0));
        assert_eq!(shift(Exit::Up), Vec2::new(0.0, 224.0));
    }
}
