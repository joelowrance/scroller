# Retired: Cabinet 3 as UNDERFIELD (dig-and-trap tunneler)

> **Retired by #272.** After the playtest of 2026-12-19 the user wrote "cab
> 2 is good. lets start reworking 3, i just dont like it", and picked a
> twin-stick arena. Cabinet 3 is now the arena in
> [3-arena.md](../3-arena.md). This doc stays as the record of the old
> design, and because the tunneler's code and its tests still read it
> until #272 step 5 removes them.

The design that issue #136 builds. Terms are from [GLOSSARY.md](../../../GLOSSARY.md);
the settled design is [DESIGN.md](../../DESIGN.md). It replaces the run-and-gun
platformer UNDERFIELD used to be, which the user found "the same mechanics
with different sprites" (#136). That design is kept in
[retired/3-run-and-gun.md](3-run-and-gun.md) only because Cabinet 4
still inherits its on-foot rules. The user can override anything here by
commenting on #136.

**Where the numbers live.** Keys starting `tunneler.` go in
`assets/tuning.ron`; the proposed section is at the end. Field layouts,
struts, seams, Power-up spots and enemy dens go in the Stage files
(`assets/stages/3-1.ron` and `3-2.ron`). Sprite sizes live in the sprite
files.

## Premise

> The Sink drops the Hero into the Underfield: the buried spoil under the
> plain, where the Static dumps what it can't use. The spoil is shot
> through with the Static's old service galleries, propped with timber, and
> full of its dead cores, still holding charge. Each gallery is sealed by a
> hatch that wants cores. The Hero digs from gallery to gallery toward the
> roots of the Spire, feeding the hatches, bringing the roof down on
> whatever follows, and breaks out at the foot of the tower.

- **Stage 1 starts underground, on the floor of the Sink's shaft.** The maze
  chase's 2 → 3 Transition (#233) ends with Sinkhead's lowest deck giving
  way and the Hero sliding down the Sink's steep spoil wall to the shaft
  floor ([2-maze.md](../2-maze.md), Premise). The top three rows of Field 1-1
  are that shaft floor, with the wreck burning on the right: the Wren's,
  which went over the Sink's lip in 1 → 2. (HEADLONG's Transition, retired
  in #233, crashed its car on the same spot; UPDRAFT's parachuted the Hero
  down to it.) The Hero lands there and digs down.
- **Stage 2 ends at the foot of the Spire.** The last Gate is in the top
  edge of the last Field. The Hero climbs out of it onto the surface at the
  tower's base, where the 3 → 4 Transition (walk to the wall, climb, pan up)
  starts.

## What makes it feel good

UNDERFIELD is about routing and timing, not aim. The rules behind the
numbers:

1. **The roof is the weapon.** Kills come from cave-ins: knock out a strut
   and its stretch of tunnel fills with rubble, burying whatever is in it.
   The Hero carries props to build new traps, so the core skill is choosing
   where to put a trap and leading enemies into it.
2. **Every trap costs a route.** A cave-in turns a fast tunnel back into
   rubble you have to dig again. Killing is never free.
3. **Digging is slower than chasing.** The Hero walks tunnels faster than
   any enemy but digs slower than a Creep walks. Every new tunnel is a risk,
   and an old tunnel is an escape route.
4. **Every threat is announced.** A cave-in rumbles before it falls, a
   Creep ripples through a seam before it surfaces, a puddle blinks before
   it dries, a Sleeper opens its eye before it moves.
5. **One screen, read at a glance.** Each Field is exactly one screen.
   Every core, strut, seam, Power-up and den is visible from the start, so
   the player can plan a route the moment the Field appears.
6. **A lost life keeps your work.** The tunnels you dug and the cores you
   took stay; the enemies go back to their dens.
7. **The clock is a nudge, not a wall.** No timer kills the Hero. A Field
   that drags on stirs the Static (see [The Stir](#the-stir)).

## Fields

A Stage is three **Fields**: screen-sized dig areas played in order. A Field
is cleared by taking every **core** in it, which opens its **Gate**, and
walking through the Gate.

- **Grid:** 20 × 14 tiles of 16 px, spanning x ∈ [−160, 160] and
  y ∈ [−120, 104], under the shared HUD. The 4 px up to y = 108 are an Iron
  rule line, which also shows the Hero's props left as small ticks.
- **Tiles:**

  | Char | Tile | Behaviour |
  |---|---|---|
  | ` ` | tunnel | open; Hero and enemies walk it |
  | `~` | shaft floor | open, drawn as the Sink's floor (Field 1-1 only) |
  | `.` | soil | dug at the Hero's dig speed |
  | `:` | clay | dug at half the dig speed (Stage 2) |
  | `%` | seam | soil to the Hero; a path for Creeps and Sleepers (see [Seams](#seams)) |
  | `#` | bedrock | never dug, never passed through |
  | `=` `H` | strut | an open tile holding up a horizontal (`=`) or vertical (`H`) span (see [Cave-ins](#cave-ins)) |
  | `*` | core | a soil tile holding a core; digging it takes the core |
  | `D` `P` `W` | Power-up | a soil tile holding that Power-up |
  | `E` | entry | the tunnel tile where the Hero starts; the Field's Restart Point |
  | `G` | Gate | in the Field's edge; solid until open |
  | `c` `p` `a` | den | a tunnel tile where a Creep, Seeper or Auger starts |
  | `s` | Sleeper | a soil tile with a Sleeper in it |

  Rubble (`,`) appears only in play, where a cave-in fell.
- **The Gate** sits in the edge named by the Field's `exit` (`down`, `right`
  or `up`). It shows one Ice pip per core; each pip turns Sprout as a core
  is taken. With every core taken the Gate opens (a sting and a Sprout
  flash). The core count needs no HUD change: the Gate is the counter.
- **Changing Field:** the Hero walks into the open Gate and loses control.
  The view pans one screen in the exit's direction (0.8 s,
  `tunneler.field.pan_seconds`), and the Hero steps out of the next Field's
  entry, on the opposite edge, in line with the Gate it left.
- **The Stage clears** when the Hero walks into the third Field's open Gate.

## The Hero underground

The same pilot in a Foam suit with a Sprout visor, crouched for tunnels: a
new 12×16 sprite (`c3_digger`), drawn from `c3_hero`. `c3_hero` stays for
Cabinet 4, which recolours it.

| Property | Value | Key |
|---|---|---|
| Hitbox vs enemies and puddles | 8×8, centred | `tunneler.hero.hitbox: (8.0, 8.0)` |
| Tunnel speed | 64 px/s | `tunneler.hero.walk_speed: 64.0` |
| Dig speed | soil 32 px/s; clay at half; rubble at 1.5× | `tunneler.hero.dig_speed: 32.0`, `clay_factor: 0.5`, `rubble_factor: 1.5` |
| Turn buffer | a perpendicular press is held 0.15 s and taken at the next tile centre | `tunneler.hero.turn_buffer_seconds: 0.15` |
| Corner snap | a turn within 5 px of a tile centre snaps to it | `tunneler.hero.corner_snap: 5.0` |
| Respawn | at the Field's entry, 1.0 s after the hit | `tunneler.hero.respawn_delay_seconds: 1.0` |
| Invulnerable after respawn | 2.0 s, blinking | `tunneler.hero.respawn_invulnerable_seconds: 2.0` |
| Hit-stop | 0.15 s | `tunneler.hero.hit_stop_seconds: 0.15` |

**Movement is on the grid.** The Hero moves along one axis at a time and
turns only at tile centres. Nothing has gravity. Moving into soil, clay,
seam, rubble, a core or a Power-up digs it, and the tile becomes tunnel
behind the Hero. The Hero can't enter bedrock or a closed Gate.

### Controls

| Input | Action |
|---|---|
| Move | walk tunnels; dig soil, clay, seams and rubble |
| A | **Prop**: set a strut in the tunnel tile the Hero stands in |
| B | **Jolt**: the short-range tool |
| Start | pause |

This departs from DESIGN.md's on-foot row (A jump, B fire): there is
nothing to jump and no gun. B stays the "use your tool" button, as it is
everywhere in the Run, and A is the action that changes the ground. HIGHWIRE
goes back to A jump, B fire. The change is flagged for the user in #140.

**Prop (A).** The Hero stops for 0.4 s (`tunneler.prop.set_seconds`) and
sets a strut in its tile, across the axis it is facing, so the span runs
along the tunnel it is in. It carries 2 props into each Field
(`tunneler.prop.per_field: 2`); the rule line shows what's left. A prop
can't go in a tile that already has a strut, or within 2 tiles of the
entry. A press with no props left just clicks.

**Jolt (B).** An Ember arc from the Hero's front, 24 px long
(`tunneler.jolt.reach: 24.0`), stopped by any solid tile. It lasts 0.15 s
(`tunneler.jolt.active_seconds`) with 0.4 s between Jolts
(`tunneler.jolt.cooldown_seconds`). It hits the first thing in reach:

- **an enemy** is knocked one tile back along the tunnel (if that tile is
  open) and stunned for 1.5 s (`tunneler.jolt.stun_seconds`): frozen,
  flashing and harmless. The Jolt never kills.
- **a strut** is knocked out, starting its cave-in.
- an Auger hit from the front, or anything in a seam, takes nothing (a
  spark).

### Losing a life

The Hero loses a life when it touches an enemy that isn't stunned or in a
seam, touches a puddle, or is buried by a cave-in. A Ward takes the hit
instead; if the hit was a cave-in, the Hero is pushed to the nearest open
tile outside the span.

After the hit-stop, every living enemy goes back to its den in a puff and
waits there until the Hero moves (or 1.0 s, `tunneler.enemy.den_wait_seconds`).
Puddles dry up at once, and a rumbling cave-in finishes. The tunnels, the
rubble, the cores taken, the struts and props, and the Field clock all stay
as they were. The Hero reappears at the entry. Losing the last life is Game
Over.

## Cave-ins

- **A strut holds up a span:** its own tile plus up to 2 open tiles on each
  side along its axis (`tunneler.strut.reach_tiles: 2`), stopping at the
  first tile that isn't open. Struts are drawn as a timber frame in an Iron
  collar; the span's ceiling shows Bark cracks.
- Struts come from the Stage file, or from the Hero's props. Anything can
  walk through a strut's tile.
- **Knocking one out:** a Jolt, or an Auger moving into its tile. The span
  then **rumbles** for 0.8 s (`tunneler.strut.rumble_seconds`): dust falls
  in every span tile and the strut creaks. Then the span **falls in** and
  every span tile becomes rubble.
- **Anything in the span when it falls is buried:** enemies (stunned or
  not) and the Hero. Enemies in seams, and Sleepers still in the soil, are
  out of it.
- Rubble is dug faster than soil, so a cave-in never seals a Field; it
  turns a fast tunnel into a slower one. Every strut works once.

## Seams

Seams are veins of the Static's residue, drawn as Ochre soil with a thin
line of Ice flecks. To the Hero they are soil: dug at soil speed, and a dug
seam tile becomes tunnel. To Creeps and woken Sleepers they are paths, at
24 px/s (`tunneler.seam.speed`). That is how this Cabinet's enemies pass
through earth: only along seams, which the player can see and plan for.

- An enemy in a seam shows as a ripple moving along the flecks. It can't
  touch the Hero, and nothing can touch it.
- It comes out into a tunnel with a 0.4 s bulge
  (`tunneler.seam.surface_seconds`) at the tile where it will appear, and
  never within 2 tiles of the Hero; nearer than that it waits in the seam.
- Digging a seam tile with an enemy in it pushes the enemy out of the seam
  into the new tunnel, after the same bulge.

## Enemies

Original machines of the Static: low, segmented crawlers with a 1 px Foam
outline, an Ochre hull and an Ice eye, 14×14. They start in dens in the
Stage file; nothing spawns mid-Field. A Field clears without killing
anything, so every enemy is a choice between trapping it and routing round
it. The only kill is a cave-in.

| Enemy | First seen | Moves | Threat | Burial base | Keys |
|---|---|---|---|---|---|
| **Creep** | 1-1 | tunnels 40 px/s, seams 24 | contact | 300 | `tunneler.enemies.creep.*` |
| **Seeper** | 1-2 | tunnels 28 px/s | leaves puddles | 400 | `tunneler.enemies.seeper.*` |
| **Auger** | 1-3 | digs soil 16 px/s, tunnels 40 | contact; knocks out struts | 600 | `tunneler.enemies.auger.*` |
| **Sleeper** | 2-1 | as a Creep once awake | contact | 400 | `tunneler.enemies.sleeper.*` |

**Creep: the chaser.** At each tile centre it takes the step that shortens
its path to the Hero through tunnels and seams, so it chases well through
tunnels, gets out-walked there, and cuts corners wherever a seam runs.

**Seeper: the route closer.** It wanders the tunnels, taking a random open
turn at junctions and never reversing unless stuck (seeded per Field, so a
replay is the same). It keeps its distance: when the Hero is within 3 tiles
along the tunnels (`seeper.shy_tiles`), it turns away. Every third tile it
leaves (`seeper.puddle_every_tiles: 3`), it leaves a **puddle**: a 12×12 Ice
slick with a Foam glint that lasts 6 s (`seeper.puddle_seconds`) and blinks
for its last 1 s. Touching one costs a life; enemies ignore them. Seepers
don't use seams. A Seeper doesn't chase you; it shuts the tunnels you want
for a few seconds at a time.

**Auger: the power check.** It tunnels straight for the Hero along the
axis with the bigger gap, digging soil (not clay, seams or bedrock) as it
goes, so its tunnels are real and open new routes. Its drill is armoured, so
a Jolt from the front only sparks; from the side or behind it is stunned as
usual. **Only a cave-in kills it,** and it knocks out any strut it drives
into, which brings the roof down on itself, or on the Hero if the Hero is
in the span. Any Field with an Auger has at least two struts.

**Sleeper: the ambush** (Stage 2). It lies in the soil as an Ochre lump
with a closed Ice eye. It wakes when a tile next to it (up, down, left or
right) opens, or when the Field stirs. Its eye opens for 0.8 s
(`sleeper.wake_seconds`), it digs itself out into the nearest tunnel, and
from then on it moves as a Creep.

**The finer rules** (S3, `src/cabinets/tunneler/enemies/`):

- An enemy is *in* whichever of the two tiles it is between it is nearer
  to. That is the tile a cave-in buries it in and a Jolt finds it in.
- A Creep with no way through to the Hero heads for the tile it can reach
  that is nearest the Hero and waits there, so a sealed-off Creep sits
  against the wall, ready.
- A shy Seeper takes the step that leads furthest from the Hero along the
  tunnels, and may reverse to do it. Otherwise it reverses only at a dead
  end.
- An Auger blocked on both axes (clay, seams, bedrock, a core) takes the
  cheapest way through tunnels and soil instead.
- A Sleeper digs itself out at seam speed (24 px/s), which is slower than
  the Hero digs, so a woken Sleeper is a warning and not an ambush in the
  same breath. The tiles it digs become tunnel. It never digs a core or a
  Power-up.
- Digging a seam tile with an enemy in it pushes the enemy out into that
  tile after the bulge, even next to the Hero. There's no seam left to
  wait in, and the bulge is the warning.
- An enemy waiting in its den is still harmful.

## The Stir

After 40 s in a Field (`tunneler.field.stir_seconds: 40.0`), the Static
stirs: an Ice pulse runs round the Field's edge with a warning sound, every
enemy moves 25% faster (`tunneler.field.stir_speed_factor: 1.25`), and
every Sleeper wakes. It lasts until the Field is cleared. The Field clock
keeps running through a lost life, so dying never resets it. The Stages
slice playtests this: the Creep and Auger already run close to the Hero's
dig speed.

## Power-ups

As in DESIGN.md: they carry from Stage 1 to Stage 2 (the Save records them)
and are cleared at the Cabinet Transition. Each sits in a soil tile at a
fixed spot in the Stage file, shown from the start as the shared Power-up
capsule with its letter, so going for it is a routing choice. Digging the
tile takes it.

| Letter | Power-up | Effect | Max | Key |
|---|---|---|---|---|
| **D** | Drill | dig speed ×1.25 per level | 2 levels | `tunneler.power_up.drill_step: 0.25`, `drill_max: 2` |
| **P** | Props | one more prop per Field, from the next Field on (the current Field gets one at once) | 2 levels | `tunneler.power_up.props_max: 2` |
| **W** | Ward | takes one hit, then breaks | 1 | — |

Taking one already at its max pays 1,000 (`tunneler.score.maxed_power_up`).
A lost life breaks the Ward only; Drill and Props levels stay.

## Scoring

| Event | Points | Key |
|---|---|---|
| Core | 250 | `tunneler.score.core: 250` |
| Cave-in | each enemy buried pays its burial base × the number buried by that cave-in | `tunneler.enemies.<name>.score` |
| Field clear | 1,000, plus 50 per whole second under the Field's par | `tunneler.score.field_clear: 1000`, `tunneler.score.par_bonus: 50` |
| Stage clear | 3,000 | `tunneler.score.stage_clear: 3000` |
| No-miss bonus | 5,000 | `tunneler.score.no_miss: 5000` |

So one Creep buried pays 300, two pay 1,200, and three pay 2,700: herding
enemies into one span is how to score. **Target:** a perfect Stage scores
25–35k, which keeps the Run's extra lives landing about where the old
Cabinet 3 had them (its perfect core was about 50k for both Stages). The
Stage checks measure it from the Stage files: every core; every enemy
buried, two to a cave-in where a Field has a pair; each Field cleared as
fast as the autopilot (which plays with the enemies live, but never herds);
the Stage clear and the no-miss bonus. With the scores above, Stage 1
makes about 26k and Stage 2 about 34k.

## Stages

Each Field has a **par** in its Stage file: the time a decent player takes.
A Stage's pars plus two 0.8 s pans make its pace time, which must land in
2:00–2:30 (DESIGN.md). Layouts are drawn in the Stage files by the Stages
slice, to the beats below and the [checks](#stage-checks).

### Stage 1: The Spoil

Loose spoil under the plain, propped galleries, soil and bedrock. Exits go
**down**: the Hero digs deeper with each Field.

| Field | Beat | Cores | Enemies | Struts | Power-up | Par |
|---|---|---|---|---|---|---|
| 1-1 Shaft floor | **Teach**: dig, the Creep chase, a cave-in. The top 3 rows are the Sink's floor (`~`), the wreck burning on the right; the Hero lands there and digs in. A strut sits on the Creeps' first way to the Hero. | 6 | 3 Creeps | 3 | D | 40 s |
| 1-2 Seams | **Test**: seams let Creeps cut through the earth; Seepers' puddles shut the short ways for a few seconds. | 6 | 2 Creeps, 2 Seepers | 3 | P | 45 s |
| 1-3 The bore | **Twist**: an Auger that only a cave-in kills; set a prop in its way. | 7 | 2 Creeps, 1 Seeper, 1 Auger | 3 | W | 45 s |

Pace time: 130 s + pans ≈ 2:12.

### Stage 2: The Roots

The Spire's footings: the tower's Iron roots run through the ground as
bedrock, seams follow the roots, and bands of clay slow the digging. Exits
go **right**, **right**, then **up** to the surface.

| Field | Beat | Cores | Enemies | Struts | Power-up | Par |
|---|---|---|---|---|---|---|
| 2-1 Footings | **Teach**: Sleepers next to the cores; clay makes some routes slow. | 7 | 3 Sleepers, 2 Creeps | 3 | D | 45 s |
| 2-2 Root maze | **Test**: bedrock roots force long ways round; seams run along them; Seepers puddle the gaps. | 8 | 2 Seepers, 1 Auger, 2 Sleepers, 1 Creep | 4 | — | 45 s |
| 2-3 Breakout | **Everything**: the Gate is in the top edge, the shaft up to the Spire's foot. | 8 | 2 Augers, 2 Creeps, 2 Sleepers, 1 Seeper | 4 | — | 50 s |

Pace time: 140 s + pans ≈ 2:22.

### Stage checks

Tests over both Stage files, as the other Cabinets have:

- every Field is 20 × 14 with one entry and one Gate, and the Gate is in the
  edge its `exit` names; in a Stage's second and third Field the entry
  is on the opposite edge, in line with the Gate before it;
- every core, Power-up and the Gate can be reached from the entry through
  tiles that aren't bedrock;
- no strut's span within 2 tiles of the entry, no seam within 3, and no den
  within 5 (Manhattan);
- every Field with an Auger has at least two struts;
- core counts, enemy counts and pars match this doc, and each Stage's pace
  time is 2:00–2:30;
- **the autopilot clears every Field within par × 2**, with the Hero
  invincible and the enemies, the Stir and cave-ins live, run on the plain
  grid model without Bevy (`autopilot::play_field`). A Field the
  autopilot can't finish fails the test instead of hanging the stages
  script;
- a perfect Stage scores 25–35k (see [Scoring](#scoring)).

## Palette

Cabinet 3's palette is unchanged; its earth tones suit the ground. Foam and
Ember match Cabinets 1 and 2, so the Hero looks the same across the Run.

| # | Name | Hex |
|---|---|---|
| 1 | Umber | `#1A0D00` |
| 2 | Bark | `#4A2A10` |
| 3 | Ochre | `#8C5A2B` |
| 4 | Sprout | `#9CE65A` |
| 5 | Foam | `#F4F4F0` |
| 6 | Ember | `#FFB43C` |
| 7 | Ice | `#66D9FF` |
| 8 | Iron | `#6B6F7A` |

The roles:

| Thing | Colours |
|---|---|
| Tunnels | Umber, with sparse Bark strata on the far earth (`c3_backwall`) |
| Shaft floor (1-1) | Umber with Bark shaft walls; the wreck in Bark and Ochre, its fire an Ember foreground flicker |
| Soil | Ochre with Bark grains |
| Clay | Bark with Ochre streaks |
| Rubble | Bark and Ochre chunks, looser than soil |
| Seams | Ochre soil with a line of Ice flecks |
| Bedrock, the Spire's roots | Iron slabs with Bark joints |
| Struts and props | Ochre timber in an Iron collar; Bark cracks along the span |
| Cores | Sprout gem with a Foam glint |
| Gate | Iron frame; pips Ice (to take) then Sprout (taken) |
| Enemies | Foam outline, Ochre hull, Ice eye; in a seam, an Ice ripple only |
| Hero | Foam suit, Sprout visor; the Jolt is Ember |
| Puddles, warnings, the Stir pulse | Ice (with a Foam glint for puddles) |

Foam outlines mark everything that moves on its own; terrain and struts
never have one. Ice still means "danger": puddles, warnings, the Static in
the seams, and the Gate's pips, which are danger in the sense of "not yet".

### Sprites

The sprite files in `assets/sprites/`, and how the drawing code uses them.
`src/cabinets/tunneler/art_tests.rs` pins every size and frame count below.

| Sprite | Size × frames | Use |
|---|---|---|
| `c3_soil`, `c3_clay`, `c3_rubble` | 16×16 × 48 | three textures of 16 frames each: the frame is the tile's open-neighbour mask, N=1 E=2 S=4 W=8 (open = tunnel, shaft floor, strut, open Gate), plus 16 × the texture. Mask 0 is buried and fills the tile. The texture comes from the tile's position (`view::variant`), never the same three in a row or column. Sides open to the north and west are a lit rim of clean Ochre; sides open to the south and east a shadowed lip (#173) |
| `c3_seam` | 16×16 × 16 | drawn over the seam tile's `c3_soil` frame. Its frame is the mask of neighbouring **seam** tiles, so veins join up |
| `c3_bedrock` | 16×16 × 2 | two variants, laid by `(x + y) % 2` |
| `c3_shaft` | 16×16 × 11 | `~` tiles: 0 left wall, 1 right wall (the shaft's ends at the Field's edges); between them the far wall, 2 + 3 × row + texture: row 0 roots hanging from the roof, 1 strata and Iron stones, 2 scree on the floor (`scripts/art/c3_backdrop.py`) |
| `c3_backwall` | 16×16 × 3 | the far earth behind each Tunnel tile, texture picked like the ground's: Umber with a few Bark strata, kept off the tile's edges so it never hides a span's cracks |
| `c3_wreck`, `c3_flame` | 64×26 × 2, 8×10 × 3 | the Wren's wreck on Field 1-1's shaft floor, centred at (104, 69) with its bottom on the soil at y = 56 and the flame 18 px left of and 9 px above that (`view.rs`): the same files the 2 → 3 crash site uses, so the Transition and the Field match. The run_and_gun removal keeps them |
| `c3_timber` | 16×16 × 4 | a strut or prop: 0 `=`, 1 `H`, 2–3 the same knocked loose (while it rumbles) |
| `c3_crack` | 16×16 × 2 | over each open tile in a span: 0 horizontal, 1 vertical |
| `c3_dustfall` | 16×16 × 3 | over each span tile while it rumbles, looped |
| `c3_cavein` | 16×16 × 3 | a span tile falling in, played once, then `c3_rubble` |
| `c3_dustcloud` | 16×16 × 3 | Iron-grey dust rising off each fallen span tile, played once, with three rubble crumbs thrown up and out and a screen shake (`impact.rs`; `knock_shake` when a strut is knocked loose, up to `fall_shake` as a span falls). Looks only |
| `c3_core` | 16×16 × 4 | over its soil tile: the gem (10×10, centred) in a Sprout halo that swells and fades while the glint moves round, looped at 0.25 s a frame (`scripts/art/c3_glow.py`) |
| `c3_gate`, `c3_pip` | 16×16 × 5, 3×3 × 2 | Gate 0 closed; opening over 0.3 s, 1 a Foam burst then 2 the Sprout ring; open 3–4, its lip pulsing (looped, 0.35 s a frame). Pips (0 Ice, 1 Sprout) sit in the plate in a 3×3 grid, row by row, top-left corners at x, y = 2, 6, 10. Square, so it's the same in every edge |
| `c3_prop_tick` | 3×4 | one per prop left, on the rule line |
| `c3_digger` | 12×16 × 10 | 0–1 walk, 2–5 dig (one stroke of the prod: wind-up, thrust, bite, lift; 0.1 s a frame), 6–7 up or down (from behind), 8 Prop, 9 Jolt. Faces right |
| `c3_crumb` | 3×3 × 3 | crumbs thrown back from the dig face while the Hero digs, and five more when the tile breaks open (`crumbs.rs`): 0 soil, 1 clay, 2 rubble. Looks only |
| `c3_jolt` | 24×8 × 2 | from the prod tip, cropped where a solid tile stops it |
| `c3_creep` | 14×14 × 7 | 0–1 idle (the eye looks round), 2–5 crawl (the legs step, the body bobs mid-stride), 6 stunned |
| `c3_seeper` | 14×14 × 8 | 0–1 idle (the bead swells), 2–5 crawl, 6 drip, 7 stunned |
| `c3_auger` | 14×14 × 7 | 0–1 idle (the drill turns slowly), 2–5 drilling, 6 stunned |
| `c3_sleeper` | 14×14 × 10 | 0–1 asleep (breathing), 2 eye open (the wake), 3–4 idle, 5–8 crawl, 9 stunned |
| `c3_stun` | 14×6 × 2 | over a stunned enemy's top edge, looped; code flashes the enemy too |
| `c3_puff` | 14×14 × 3 | an enemy leaving for its den after a lost life, and arriving there |
| `c3_ripple`, `c3_bulge` | 16×16 × 3, × 2 | an enemy in a seam; the 0.4 s surfacing warning on the tunnel tile |
| `c3_puddle` | 12×12 × 2 | centred in its tile; code blinks it for its last second |

`scripts/art/c3_terrain.py` draws the terrain files (`c3_soil`, `c3_clay`,
`c3_rubble`, `c3_seam`, `c3_bedrock`) from a seed, and
`scripts/art/c3_enemies.py` the four enemies; rerunning either overwrites
hand edits. An enemy shows its idle whenever it isn't moving (waiting in
its den, or sealed off), so nothing walks on the spot.

Movers face right. Code mirrors them for left and turns them a quarter for
up and down; the Digger uses frames 4–5 instead of turning. A Jolt that
takes nothing shows the shared `fx_spark`.

## Sound and music

- **Music:** Cabinet 3's two existing Stage tracks stay. Stage 2's rising
  ending starts when the last Field's Gate opens, not on a scroll position.
  The tunneler cues it with `audio::RunOutCue`.
- **Effects:** dig crunch (soft, per tile; deeper for clay, looser for
  rubble), prop set, Jolt, stun, strut knock, rumble, cave-in fall, bury,
  core chime (rising through the Field), Gate open, seam ripple and
  surface, Seeper drip and puddle fizz, Sleeper wake, the Stir, Power-up
  chirps and the maxed medal, Ward break, life lost and the "STAGE CLEAR"
  sting. Where a Cabinet 3 effect fits (life lost, Ward break, Power-ups,
  stage clear) it is reused. The core chime climbs a pentatonic scale
  from the Field's first core to its last; the seam ripple repeats every
  0.6 s while any enemy is in a seam; a soft whoosh plays over the pan
  between Fields. The retired run-and-gun's own sounds are gone, except the
  on-foot ones Cabinet 4 reuses.

## Transitions, Practice, Demo and Attract

- **2 → 3:** the floor of the maze chase's last deck gives way, and the Hero
  drops through and slides down the Sink's spoil wall to its shaft floor,
  where the Wren lies burning (#233, [2-maze.md](../2-maze.md), Premise).
  (HEADLONG's version, retired in #233, threw the Hero from the car, and
  the wreck was the car's: [retired/2-driver.md](2-driver.md),
  Premise.) The landing
  is on Field 1-1's shaft floor (feet at y = 56, on the soil under its
  three `~` rows), with the wreck where Field 1-1 draws it, so Stage 1
  opens without a cut. The wreck is already there when the Hero drops in
  (in HEADLONG's version the Kestrel crashed onto that spot during the
  drop, with the Field in view, #188). The caption reads "UNDERFIELD / CABINET 3
  DIG-AND-TRAP TUNNELER".
- **3 → 4:** opens with the Hero climbing out of a hole in the ground at
  the Spire's foot, then runs as now (walk to the wall, jump, pan up).
- **Practice:** unchanged.
- **Demo and Attract Mode:** the demo plays Field 1-1 under the autopilot.
  The same autopilot drives `?autopilot` and `scripts/stages-web.sh`: it
  routes to the nearest core by a cheapest path (tunnel 1, rubble 1.5,
  soil and seam 2, clay 4 per tile), then to the Gate. It Jolts an enemy in
  reach ahead, and Jolts a strut when an enemy is in its span and the Hero
  can step back out of it in under ¾ of the rumble (the Jolt reaches 2
  tiles and a span 2 each side, so springing a strut along your own tunnel
  always means stepping back out).
- **The genre string** in `CABINETS` becomes "DIG-AND-TRAP TUNNELER".

## Saved state

Drill level, Props level and the Ward, written when Stage 1 clears, as the
other Cabinets do.

## Building it

- A new module, `src/cabinets/tunneler/`, replaces
  `src/cabinets/run_and_gun/`, which is deleted once the new Cabinet plays
  end to end. `src/cabinets/on_foot/` and `kit::platform` stay: Cabinet 4
  uses them.
- The grid is plain data (`Field`: tiles plus a step function), so digging,
  cave-ins, seams, paths, the autopilot and the checks are unit-tested
  without Bevy.
- The old `run_and_gun.` section of `tuning.ron` goes with the old module,
  and with it the code comments that still name `3-run-and-gun.md`.
- **Gallery:** `assets/stages/3-gallery.ron`, shown with `?debug&gallery`
  (`tunneler.enemy_gallery`), is one Field with the Hero standing at the
  entry. A Creep climbs a seam and surfaces, a Seeper puddles its ring, an
  Auger bores into a strut and buries itself, and a Sleeper waits for the
  Stir at 40 s. `scripts/gallery-web.sh 3` screenshots it.

## Proposed `tuning.ron` section

```ron
tunneler: (
    field: (tile: 16.0, pan_seconds: 0.8, stir_seconds: 40.0, stir_speed_factor: 1.25),
    hero: (
        hitbox: (8.0, 8.0), walk_speed: 64.0, dig_speed: 32.0, clay_factor: 0.5, rubble_factor: 1.5,
        turn_buffer_seconds: 0.15, corner_snap: 5.0,
        respawn_delay_seconds: 1.0, respawn_invulnerable_seconds: 2.0, hit_stop_seconds: 0.15,
    ),
    jolt: (reach: 24.0, active_seconds: 0.15, cooldown_seconds: 0.4, stun_seconds: 1.5),
    prop: (set_seconds: 0.4, per_field: 2),
    strut: (reach_tiles: 2, rumble_seconds: 0.8, knock_shake: 0.25, fall_shake: 0.6),
    seam: (speed: 24.0, surface_seconds: 0.4),
    enemy: (den_wait_seconds: 1.0, hitbox: (10.0, 10.0)),
    enemies: (
        creep: (speed: 40.0, score: 300),
        seeper: (speed: 28.0, shy_tiles: 3, puddle_every_tiles: 3, puddle_seconds: 6.0,
                 puddle_size: (12.0, 12.0), score: 400),
        auger: (dig_speed: 16.0, tunnel_speed: 40.0, score: 600),
        sleeper: (wake_seconds: 0.8, score: 400),
    ),
    power_up: (drill_step: 0.25, drill_max: 2, props_max: 2),
    score: (core: 250, field_clear: 1000, par_bonus: 50,
            maxed_power_up: 1000, stage_clear: 3000, no_miss: 5000),
    debug_autopilot: false,
),
```

## Decisions and reasons

- **Three screen-sized Fields per Stage, not one scrolling field.** A
  single screen holds one plan; three of them reach 2–2.5 minutes, give
  each Field one teach/test/twist beat, and make the Field entries natural
  Restart Points.
- **Cores open the Gate; killing is optional.** "Tactics and routing" means
  the goal is getting somewhere, and the enemies are the cost of the route.
- **Cave-ins, not falling rocks.** Burying a span of tunnel is the
  terrain kill, and it costs the player that tunnel, so every trap is a
  routing decision. Props let the player build traps where the plan needs
  them instead of waiting for the layout to offer one.
- **The Jolt never kills.** It stuns, shoves back a tile and knocks out
  struts: it saves the Hero in a tight spot and springs traps, so the
  terrain stays the only weapon.
- **Phasing only along seams.** The brief wants enemies that sometimes pass
  through earth. Seams make it visible and plannable: the player can see
  where a Creep can cut through, and can dig a seam open to take that path
  away.
- **Rubble is diggable.** A cave-in can never seal a Field, so no soft-lock
  checks are needed beyond reachability.
- **A lost life keeps the tunnels and cores.** It dents rather than wipes
  out, as every other Cabinet does, and resets the enemies so a respawn is
  never a spawn-kill.
- **The Stir instead of a timer.** It keeps Fields near par without a
  death clock, which would clash with a 2–2.5 minute Stage that should
  never end on a technicality.
- **A and B are Prop and Jolt** (#140 for the user). DESIGN.md's on-foot
  row doesn't fit a game with no jump and no gun. B stays the tool button;
  the mapping lives in one place, so a swap is one line.
- **The handoff follows Cabinet 2.** #137 lands the Hero underground at the
  bottom of the Sink, and each Cabinet 2 since (the driver in #206, the maze
  chase in #233) lands the Hero on the same shaft floor, so Field 1-1 opens
  there rather than on the surface.
- **Same palette, same music.** The Underfield's colours were already
  earth tones, and the tracks were written for this place; the switch-up is
  in the play, so the assets that still fit are kept.
- **Originality.** Digging through a tile grid one screen at a time is the
  genre convention the brief names. The first draft of this doc leaned on
  one well-known 1982 digging game (rocks that wobble, fall and crush, a
  chaser that ghosts through dirt, a breath attack down a tunnel, a
  doubling rock bonus, hit-once-then-finish). The review caught it, and all
  of those are gone. **What UNDERFIELD deliberately doesn't do:** no
  falling or rolling rocks, no sliding blocks that crush, no
  inflate-or-pump attack, no enemy that turns into a ghost and drifts
  through dirt, no fire or breath along a tunnel, no fruit or bonus vegetable,
  no gem quota in a scrolling cave, and no hole-digging that traps enemies
  until the hole refills. Its own parts are struts and cave-ins, props the
  Hero sets, seams as the only way through earth, the Seeper's puddles, the
  Auger, the Sleeper, core-fed Gates, the Stir, the burial multiplier and
  every layout.
