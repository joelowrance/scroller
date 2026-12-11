//! Drawing the Field from the sprite files (`docs/cabinets/3-tunneler.md`,
//! "Sprites"): each cell's ground, what it holds, the marks along strut
//! spans, the struts, the Gate and its pips, cave-ins, the props left on the
//! rule line, Field 1-1's wreck, and the pan between Fields.

use std::collections::HashMap;

use bevy::prelude::*;

use super::field::{Axis, Field, ORIGIN, Tile, cell_center};
use super::underground::{CaveInFell, Underground};
use crate::flow::Screen;
use crate::kit::capsule_visual;
use crate::sprites::{SpriteAnimation, Sprites};
use crate::tuning::Tuning;

const CABINET: usize = super::CABINET;
/// How long the Gate shows its opening flash (a burst, then a ring).
const GATE_FLASH_SECONDS: f32 = 0.3;
/// Seconds per frame of the open Gate's pulsing lip.
const GATE_PULSE_SECONDS: f32 = 0.35;
/// Seconds per frame of a core's glow (four frames: the halo swells and
/// fades while the glint moves round), and of the looping dust.
const CORE_SECONDS: f32 = 0.25;
const CORE_FRAMES: usize = 4;
const DUST_SECONDS: f32 = 0.1;
/// The cave-in's three frames play over this long (`c3_cavein`).
const CAVE_IN_SECONDS: f32 = 0.2;
/// Where the wreck sits on Field 1-1's shaft floor: its centre, with its
/// bottom on the soil under the three `~` rows (y = 56), on the right.
pub const WRECK_CENTRE: Vec2 = Vec2::new(104.0, 69.0);
/// The flame over the wreck's burning tail, from the wreck's centre.
const FLAME_OFFSET: Vec2 = Vec2::new(-18.0, 9.0);

/// One frame of one sprite file.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Frame(pub &'static str, pub usize);

/// Holds everything drawn for one Field, so a pan can slide it.
#[derive(Component)]
pub struct FieldRoot(pub usize);

/// What a cell layer draws: its ground, what the tile holds (a seam's
/// veins, a core), or the mark of the span over it (cracks, falling dust).
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Part {
    Ground,
    Item,
    Span,
}

#[derive(Component)]
pub(super) struct CellLayer {
    at: IVec2,
    part: Part,
    shown: Option<Frame>,
}

#[derive(Component)]
pub(super) struct StrutView {
    at: IVec2,
    frame: usize,
}

#[derive(Component)]
pub(super) struct CapsuleView(IVec2);

/// The `n`th of the Gate's pips, one per core.
#[derive(Component)]
pub(super) struct GatePip(u32);

#[derive(Component)]
pub(super) struct PropTick;

#[derive(Component)]
pub(super) struct CaveInDust;

/// The Gate's opening flash, per Field.
#[derive(Default)]
pub(super) struct GateFlash {
    index: usize,
    was_open: bool,
    left: f32,
}

/// Bit set for each neighbour (N=1 E=2 S=4 W=8) where `hit` holds: the
/// frame of the 16-frame tile sprites.
pub fn mask(at: IVec2, hit: impl Fn(IVec2) -> bool) -> usize {
    [
        (IVec2::NEG_Y, 1),
        (IVec2::X, 2),
        (IVec2::Y, 4),
        (IVec2::NEG_X, 8),
    ]
    .into_iter()
    .filter(|(d, _)| hit(at + *d))
    .map(|(_, bit)| bit)
    .sum()
}

/// How many textures each of `c3_soil`, `c3_clay` and `c3_rubble` has: its
/// frames are 16 open-neighbour masks per texture.
pub const GROUND_VARIANTS: usize = 3;

/// The shaft's rows (Field 1-1's top three) and the far-wall textures
/// `c3_shaft` has for each.
const SHAFT_ROWS: i32 = 3;
const SHAFT_TEXTURES: usize = 3;

/// Which texture the ground at `at` uses: the textures cycle along each row
/// and column, and a hash of the position nudges some cells on by one, so
/// the pattern doesn't run in diagonals and never shows the same texture
/// three times in a row or a column.
pub fn variant(at: IVec2) -> usize {
    let mut h = (at.x as u32)
        .wrapping_mul(0x27d4_eb2d)
        .wrapping_add((at.y as u32).wrapping_mul(0x1656_67b1))
        .wrapping_add(0x9e37_79b9);
    h ^= h >> 15;
    h = h.wrapping_mul(0x85eb_ca6b);
    h ^= h >> 13;
    h = h.wrapping_mul(0xc2b2_ae35);
    h ^= h >> 16;
    let cycle = at.x + 2 * at.y + (h % 2) as i32;
    cycle.rem_euclid(GROUND_VARIANTS as i32) as usize
}

/// The cell's ground. Tunnels show the far earth behind them
/// (`c3_backwall`); the shaft its far wall, by row; the Gate
/// is drawn at `gate_frame` (see [`gate_frame`]).
pub fn ground(field: &Field, at: IVec2, gate_frame: usize) -> Option<Frame> {
    let open = |n| field.is_open(n);
    let textured = |name| Some(Frame(name, mask(at, open) + 16 * variant(at)));
    match field.tile(at) {
        Tile::Tunnel => Some(Frame("c3_backwall", variant(at))),
        Tile::Shaft => {
            // The shaft's rock faces are where it meets the Field's edge;
            // between them its far wall: roots under the roof, strata,
            // then scree on the floor.
            let wall = |n| !Field::in_bounds(n);
            let frame = if wall(at + IVec2::NEG_X) {
                0
            } else if wall(at + IVec2::X) {
                1
            } else {
                let row = at.y.clamp(0, SHAFT_ROWS - 1) as usize;
                2 + SHAFT_TEXTURES * row + variant(at) % SHAFT_TEXTURES
            };
            Some(Frame("c3_shaft", frame))
        }
        Tile::Soil | Tile::Seam | Tile::Core | Tile::PowerUp(_) => textured("c3_soil"),
        Tile::Clay => textured("c3_clay"),
        Tile::Rubble => textured("c3_rubble"),
        Tile::Bedrock => Some(Frame("c3_bedrock", ((at.x + at.y) % 2) as usize)),
        Tile::Gate => Some(Frame("c3_gate", gate_frame)),
    }
}

/// The opening Gate's Sprout ring, the first `c3_gate` frame with no
/// plate, and the first of the open Gate's two frames.
const GATE_RING: usize = 2;
const GATE_OPEN: usize = 3;

/// The `c3_gate` frame: 0 closed; as it opens, 1 the burst then 2 the ring
/// over `flash_left` seconds; then open, its lip pulsing between 3 and 4
/// on the clock `now`.
pub fn gate_frame(open: bool, flash_left: f32, now: f32) -> usize {
    if !open {
        0
    } else if flash_left > GATE_FLASH_SECONDS / 2.0 {
        1
    } else if flash_left > 0.0 {
        GATE_RING
    } else {
        GATE_OPEN + (now / GATE_PULSE_SECONDS) as usize % 2
    }
}

/// What the tile holds over its ground: a seam's veins (joined to the
/// seams beside it) or a core at glow frame `glow`.
pub fn item(field: &Field, at: IVec2, glow: usize) -> Option<Frame> {
    match field.tile(at) {
        Tile::Seam => Some(Frame("c3_seam", mask(at, |n| field.tile(n) == Tile::Seam))),
        Tile::Core => Some(Frame("c3_core", glow)),
        _ => None,
    }
}

/// The marks along the struts' spans: cracks over the open cells a
/// standing strut holds up, so the player sees where a cave-in would fall,
/// and falling dust over every cell of a rumbling one.
pub fn span_marks(field: &Field, reach: u32, dust: usize) -> HashMap<IVec2, Frame> {
    let mut marks = HashMap::new();
    for strut in field.struts.iter().filter(|s| s.rumble.is_none()) {
        let crack = match strut.axis {
            Axis::Horizontal => 0,
            Axis::Vertical => 1,
        };
        for at in field.span(strut, reach) {
            if at != strut.at {
                marks.insert(at, Frame("c3_crack", crack));
            }
        }
    }
    for at in field.rumbling_cells(reach) {
        marks.insert(at, Frame("c3_dustfall", dust));
    }
    marks
}

/// The `c3_timber` frame: 0 `=`, 1 `H`, 2–3 the same knocked loose.
fn timber_frame(axis: Axis, rumbling: bool) -> usize {
    let base = match axis {
        Axis::Horizontal => 0,
        Axis::Vertical => 1,
    };
    base + if rumbling { 2 } else { 0 }
}

/// The Gate's pips sit in its plate in a 3×3 grid, row by row; this is pip
/// `n`'s centre from the tile's centre.
fn pip_offset(n: u32) -> Vec2 {
    let corner = |i: u32| 2.0 + 4.0 * i as f32 + 1.5;
    Vec2::new(corner(n % 3) - 8.0, 8.0 - corner(n / 3))
}

/// Puts `frame` on `sprite` (or hides it), only when it changed.
fn show(
    sprites: &Sprites,
    shown: &mut Option<Frame>,
    want: Option<Frame>,
    sprite: &mut Sprite,
    visibility: &mut Visibility,
) {
    if *shown == want {
        return;
    }
    match want {
        Some(Frame(name, frame)) => {
            *sprite = sprites.frame(name, CABINET, frame);
            *visibility = Visibility::Inherited;
        }
        None => *visibility = Visibility::Hidden,
    }
    *shown = want;
}

/// The wreck and its fire, drawn on a Field with a shaft floor. The 2 → 3
/// Transition shows them as the Wren crashes.
#[derive(Component)]
pub struct Wreck;

/// Spawns the view of `field` at `offset`, tagged with its index, and
/// returns its root.
pub fn spawn_field(
    commands: &mut Commands,
    sprites: &Sprites,
    tuning: &Tuning,
    field: &Field,
    index: usize,
    offset: Vec2,
) -> Entity {
    let root = commands
        .spawn((
            FieldRoot(index),
            Transform::from_xyz(offset.x, offset.y, 1.0),
            Visibility::default(),
            DespawnOnExit(Screen::Playing),
        ))
        .id();
    let gate_frame = gate_frame(field.gate_open(), 0.0, 0.0);
    let marks = span_marks(field, tuning.tunneler.strut.reach_tiles, 0);
    for at in Field::cells() {
        let centre = cell_center(at);
        for (part, z, want) in [
            (Part::Ground, 0.0, ground(field, at, gate_frame)),
            (Part::Item, 0.1, item(field, at, 0)),
            (Part::Span, 0.2, marks.get(&at).copied()),
        ] {
            let mut sprite = Sprite::default();
            let mut visibility = Visibility::Hidden;
            let mut shown = None;
            show(sprites, &mut shown, want, &mut sprite, &mut visibility);
            commands.spawn((
                CellLayer { at, part, shown },
                sprite,
                visibility,
                Transform::from_xyz(centre.x, centre.y, z),
                ChildOf(root),
            ));
        }
        if let Tile::PowerUp(kind) = field.tile(at) {
            commands.spawn((
                CapsuleView(at),
                capsule_visual(
                    sprites,
                    CABINET,
                    kind.letter(),
                    tuning.kit.capsule_frame_seconds,
                ),
                Transform::from_xyz(centre.x, centre.y, 0.3),
                ChildOf(root),
            ));
        }
    }

    let gate = cell_center(field.gate);
    let taken = field.cores_total - field.cores_left;
    for n in 0..field.cores_total {
        let at = gate + pip_offset(n);
        commands.spawn((
            GatePip(n),
            sprites.frame("c3_pip", CABINET, usize::from(n < taken)),
            Transform::from_xyz(at.x, at.y, 0.15),
            ChildOf(root),
        ));
    }

    for strut in &field.struts {
        spawn_strut(commands, sprites, root, strut.at, strut.axis);
    }

    if Field::cells().any(|at| field.tile(at) == Tile::Shaft) {
        commands.spawn((
            Wreck,
            sprites.sprite(wreck_sprite(tuning), CABINET),
            SpriteAnimation::looping([0, 1], 0.25),
            Transform::from_xyz(WRECK_CENTRE.x, WRECK_CENTRE.y, 0.05),
            ChildOf(root),
        ));
        let flame = WRECK_CENTRE + FLAME_OFFSET;
        commands.spawn((
            Wreck,
            sprites.sprite("c3_flame", CABINET),
            SpriteAnimation::looping([0, 1, 2], 0.1),
            Transform::from_xyz(flame.x, flame.y, 0.5),
            ChildOf(root),
        ));
    }
    root
}

/// The wreck on Field 1-1's shaft floor: the Kestrel's, flipped there by
/// the 2 → 3 Transition.
pub const WRECK_SPRITE: &str = "c3_wreck_kestrel";

/// The wreck on Field 1-1's shaft floor when the maze chase is Cabinet 2:
/// the Wren, which went over the Sink's lip in the 1 → 2 Transition
/// (`docs/cabinets/2-maze.md`, "2 → 3 (rewritten)").
pub const WREN_WRECK_SPRITE: &str = "c3_wreck_wren";

/// Which wreck lies on Field 1-1: the Wren's with the maze chase, the
/// Kestrel's with HEADLONG (until #233 slice H).
pub fn wreck_sprite(tuning: &Tuning) -> &'static str {
    if tuning.maze.enabled {
        WREN_WRECK_SPRITE
    } else {
        WRECK_SPRITE
    }
}

fn spawn_strut(commands: &mut Commands, sprites: &Sprites, root: Entity, at: IVec2, axis: Axis) {
    let centre = cell_center(at);
    let frame = timber_frame(axis, false);
    commands.spawn((
        StrutView { at, frame },
        sprites.frame("c3_timber", CABINET, frame),
        Transform::from_xyz(centre.x, centre.y, 0.4),
        ChildOf(root),
    ));
}

/// Brings the current Field's view in step with the Field: tiles, marks,
/// spans, struts, the Gate and its pips, and capsules.
#[allow(clippy::type_complexity, clippy::too_many_arguments)]
pub(super) fn sync_field(
    mut commands: Commands,
    time: Res<Time>,
    sprites: Res<Sprites>,
    tuning: Res<Tuning>,
    under: Res<Underground>,
    mut flash: Local<GateFlash>,
    roots: Query<(Entity, &FieldRoot)>,
    mut cells: Query<(&mut CellLayer, &mut Sprite, &mut Visibility, &ChildOf)>,
    mut struts: Query<
        (
            Entity,
            &mut StrutView,
            &mut Sprite,
            &mut Transform,
            &ChildOf,
        ),
        Without<CellLayer>,
    >,
    mut pips: Query<
        (&GatePip, &mut Sprite, &mut Visibility, &ChildOf),
        (Without<CellLayer>, Without<StrutView>),
    >,
    capsules: Query<(Entity, &CapsuleView, &ChildOf)>,
) {
    let Some((root, _)) = roots.iter().find(|(_, r)| r.0 == under.index) else {
        return;
    };
    let field = &under.field;
    let now = time.elapsed_secs();

    // The Gate flashes as it opens, then stands open.
    if flash.index != under.index {
        *flash = GateFlash {
            index: under.index,
            was_open: field.gate_open(),
            left: 0.0,
        };
    }
    if field.gate_open() && !flash.was_open {
        flash.left = GATE_FLASH_SECONDS;
    }
    flash.was_open = field.gate_open();
    flash.left = (flash.left - time.delta_secs()).max(0.0);
    let gate_frame = gate_frame(field.gate_open(), flash.left, now);

    let glow = (now / CORE_SECONDS) as usize % CORE_FRAMES;
    let dust = (now / DUST_SECONDS) as usize % 3;
    let marks = span_marks(field, tuning.tunneler.strut.reach_tiles, dust);
    for (mut layer, mut sprite, mut visibility, parent) in &mut cells {
        if parent.parent() != root {
            continue;
        }
        let want = match layer.part {
            Part::Ground => ground(field, layer.at, gate_frame),
            Part::Item => item(field, layer.at, glow),
            Part::Span => marks.get(&layer.at).copied(),
        };
        show(
            &sprites,
            &mut layer.shown,
            want,
            &mut sprite,
            &mut visibility,
        );
    }

    let taken = field.cores_total - field.cores_left;
    for (pip, mut sprite, mut visibility, parent) in &mut pips {
        if parent.parent() != root {
            continue;
        }
        let frame = usize::from(pip.0 < taken);
        if let Some(atlas) = &mut sprite.texture_atlas
            && atlas.index != frame
        {
            atlas.index = frame;
        }
        // From the ring on, the Gate is a hole: its plate and pips are gone.
        visibility.set_if_neq(if gate_frame >= GATE_RING {
            Visibility::Hidden
        } else {
            Visibility::Inherited
        });
    }

    // Struts: drop the gone, add the new, shake the rumbling.
    for (e, mut view, mut sprite, mut transform, parent) in &mut struts {
        if parent.parent() != root {
            continue;
        }
        match field.strut_at(view.at) {
            None => commands.entity(e).despawn(),
            Some(strut) => {
                let rumbling = strut.rumble.is_some();
                let frame = timber_frame(strut.axis, rumbling);
                if view.frame != frame {
                    view.frame = frame;
                    *sprite = sprites.frame("c3_timber", CABINET, frame);
                }
                let shake = if rumbling { (now * 70.0).sin() } else { 0.0 };
                transform.translation.x = cell_center(strut.at).x + shake;
            }
        }
    }
    for strut in &field.struts {
        let drawn = struts
            .iter()
            .any(|(_, v, _, _, p)| v.at == strut.at && p.parent() == root);
        if !drawn {
            spawn_strut(&mut commands, &sprites, root, strut.at, strut.axis);
        }
    }

    for (e, view, parent) in &capsules {
        if parent.parent() == root && !matches!(field.tile(view.0), Tile::PowerUp(_)) {
            commands.entity(e).despawn();
        }
    }
}

/// A span falls in: each of its cells plays `c3_cavein` once over the new
/// rubble.
pub(super) fn show_cave_ins(
    mut commands: Commands,
    sprites: Res<Sprites>,
    under: Res<Underground>,
    mut fell: MessageReader<CaveInFell>,
    roots: Query<(Entity, &FieldRoot)>,
    dust: Query<(Entity, &SpriteAnimation), With<CaveInDust>>,
) {
    for (e, animation) in &dust {
        if animation.finished() {
            commands.entity(e).despawn();
        }
    }
    let Some((root, _)) = roots.iter().find(|(_, r)| r.0 == under.index) else {
        fell.clear();
        return;
    };
    for cave in fell.read() {
        for &at in &cave.cells {
            let centre = cell_center(at);
            commands.spawn((
                CaveInDust,
                sprites.sprite("c3_cavein", CABINET),
                SpriteAnimation::once([0, 1, 2], CAVE_IN_SECONDS / 3.0),
                Transform::from_xyz(centre.x, centre.y, 0.25),
                ChildOf(root),
            ));
        }
    }
}

/// The props left, as ticks along the rule line over the Field.
pub(super) fn show_props_left(
    mut commands: Commands,
    sprites: Res<Sprites>,
    under: Res<Underground>,
    ticks: Query<Entity, With<PropTick>>,
) {
    let have = ticks.iter().count() as u32;
    if have == under.props_left {
        return;
    }
    for e in &ticks {
        commands.entity(e).despawn();
    }
    for n in 0..under.props_left {
        commands.spawn((
            PropTick,
            sprites.sprite("c3_prop_tick", CABINET),
            Transform::from_xyz(ORIGIN.x + 4.5 + 5.0 * n as f32, ORIGIN.y + 2.0, 2.0),
            DespawnOnExit(Screen::Playing),
        ));
    }
}

/// Slides the Fields during a pan; after it, only the current one is left.
pub(super) fn follow_pan(
    mut commands: Commands,
    sprites: Res<Sprites>,
    tuning: Res<Tuning>,
    under: Res<Underground>,
    mut roots: Query<(Entity, &FieldRoot, &mut Transform)>,
) {
    match &under.pan {
        Some(pan) => {
            let next = under.index + 1;
            if !roots.iter().any(|(_, r, _)| r.0 == next) {
                spawn_field(&mut commands, &sprites, &tuning, &pan.next, next, pan.shift);
            }
            let f = pan.fraction();
            for (_, root, mut transform) in &mut roots {
                let at = if root.0 == next {
                    pan.shift * (1.0 - f)
                } else {
                    -pan.shift * f
                };
                transform.translation.x = at.x;
                transform.translation.y = at.y;
            }
        }
        None => {
            for (e, root, mut transform) in &mut roots {
                if root.0 == under.index {
                    transform.translation.x = 0.0;
                    transform.translation.y = 0.0;
                } else {
                    commands.entity(e).despawn();
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cabinets::tunneler::field::Exit;
    use crate::cabinets::tunneler::field::FieldSpec;

    fn field(rows: &[&str]) -> Field {
        let mut rows: Vec<String> = rows.iter().map(|r| format!("{r:.<20}")).collect();
        while rows.len() < 13 {
            rows.push(".".repeat(20));
        }
        rows.push(format!("{:#<20}", "G"));
        Field::parse(&FieldSpec {
            name: "test".into(),
            exit: Exit::Down,
            par: 40.0,
            seed: 1,
            rows,
        })
        .expect("test field parses")
    }

    #[test]
    fn soil_frames_are_the_open_neighbour_mask() {
        let f = field(&[".....", ". E .", "....."]);
        let soil = |at: IVec2, mask| Some(Frame("c3_soil", mask + 16 * variant(at)));
        // North of the entry: tunnel below it only.
        let at = IVec2::new(2, 0);
        assert_eq!(ground(&f, at, 0), soil(at, 4));
        // The entry is tunnel: the far earth shows.
        let at = IVec2::new(2, 1);
        assert_eq!(ground(&f, at, 0), Some(Frame("c3_backwall", variant(at))));
        // Between two tunnels, east and west.
        let at = IVec2::new(0, 1);
        assert_eq!(ground(&f, at, 0), soil(at, 2));
        // Buried.
        let at = IVec2::new(10, 5);
        assert_eq!(ground(&f, at, 0), soil(at, 0));
    }

    /// Every texture shows up across a Field, and no row or column shows
    /// the same one three times running.
    #[test]
    fn ground_textures_scatter_across_the_field() {
        let mut seen = [0; GROUND_VARIANTS];
        for at in Field::cells() {
            seen[variant(at)] += 1;
        }
        assert!(seen.iter().all(|&n| n > 40), "{seen:?}");
        for y in 0..14 {
            let row: Vec<_> = (0..20).map(|x| variant(IVec2::new(x, y))).collect();
            assert!(
                row.windows(3).all(|w| w.iter().any(|&v| v != w[0])),
                "row {y}: {row:?}"
            );
        }
        for x in 0..20 {
            let col: Vec<_> = (0..14).map(|y| variant(IVec2::new(x, y))).collect();
            assert!(
                col.windows(3).all(|w| w.iter().any(|&v| v != w[0])),
                "column {x}: {col:?}"
            );
        }
    }

    #[test]
    fn seams_join_their_neighbours_and_cores_glint() {
        let f = field(&["E", ".%%%.", "..*.."]);
        assert_eq!(item(&f, IVec2::new(2, 1), 0), Some(Frame("c3_seam", 2 | 8)));
        assert_eq!(item(&f, IVec2::new(1, 1), 0), Some(Frame("c3_seam", 2)));
        assert_eq!(item(&f, IVec2::new(2, 2), 3), Some(Frame("c3_core", 3)));
        assert_eq!(item(&f, IVec2::new(0, 2), 0), None);
    }

    #[test]
    fn the_gate_bursts_then_rings_as_it_opens_then_pulses() {
        assert_eq!(gate_frame(false, 0.0, 5.0), 0);
        assert_eq!(gate_frame(true, GATE_FLASH_SECONDS, 0.0), 1);
        assert_eq!(gate_frame(true, GATE_FLASH_SECONDS / 4.0, 0.0), 2);
        assert_eq!(gate_frame(true, 0.0, 0.0), 3);
        assert_eq!(gate_frame(true, 0.0, GATE_PULSE_SECONDS * 1.5), 4);
        assert_eq!(gate_frame(true, 0.0, GATE_PULSE_SECONDS * 2.5), 3);
    }

    #[test]
    fn spans_crack_then_dust_while_rumbling() {
        let mut f = field(&["E", ".", ".  =  ."]);
        let strut = IVec2::new(3, 2);
        let marks = span_marks(&f, 2, 0);
        assert_eq!(marks.get(&IVec2::new(1, 2)), Some(&Frame("c3_crack", 0)));
        assert_eq!(marks.get(&IVec2::new(5, 2)), Some(&Frame("c3_crack", 0)));
        assert_eq!(marks.get(&strut), None);
        assert!(f.knock_out(strut, 0.8));
        let marks = span_marks(&f, 2, 2);
        assert_eq!(marks.get(&strut), Some(&Frame("c3_dustfall", 2)));
        assert_eq!(marks.len(), 5);
    }

    #[test]
    fn shaft_walls_sit_at_the_shaft_edges() {
        let f = field(&["~~~~~~~~~~~~~~~~~~~~", "~~E~~~~~~~~~~~~~~~~~"]);
        assert_eq!(ground(&f, IVec2::new(0, 0), 0), Some(Frame("c3_shaft", 0)));
        assert_eq!(ground(&f, IVec2::new(19, 0), 0), Some(Frame("c3_shaft", 1)));
        // Between them, and beside the entry's tunnel tile, the far wall of
        // the cell's row.
        let far = |x, y| match ground(&f, IVec2::new(x, y), 0) {
            Some(Frame("c3_shaft", n)) => n,
            other => panic!("({x}, {y}): {other:?}"),
        };
        for x in 1..19 {
            assert!((2..5).contains(&far(x, 0)), "roof row, x {x}");
            if x != 2 {
                assert!((5..8).contains(&far(x, 1)), "middle row, x {x}");
            }
        }
    }

    #[test]
    fn tunnels_show_the_far_earth() {
        let f = field(&["E", ".   ."]);
        for x in 1..4 {
            let at = IVec2::new(x, 1);
            assert_eq!(ground(&f, at, 0), Some(Frame("c3_backwall", variant(at))));
        }
    }

    #[test]
    fn pips_fill_the_plate_row_by_row() {
        assert_eq!(pip_offset(0), Vec2::new(-4.5, 4.5));
        assert_eq!(pip_offset(2), Vec2::new(3.5, 4.5));
        assert_eq!(pip_offset(4), Vec2::new(-0.5, 0.5));
        assert_eq!(pip_offset(8), Vec2::new(3.5, -3.5));
    }
}
