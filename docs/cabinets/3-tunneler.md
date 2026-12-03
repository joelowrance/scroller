# Cabinet 3: UNDERFIELD (dig-and-trap tunneler)

The design that issue #136 builds. Terms are from [GLOSSARY.md](../../GLOSSARY.md);
the settled design is [DESIGN.md](../DESIGN.md). It replaces the run-and-gun
platformer UNDERFIELD used to be, which the user found "the same mechanics
with different sprites" (#136). That design is kept in
[retired/3-run-and-gun.md](retired/3-run-and-gun.md) only because Cabinet 4
still inherits its on-foot rules. The user can override anything here by
commenting on #136.

**Where the numbers live.** Keys starting `tunneler.` go in
`assets/tuning.ron`; the proposed section is at the end. Field layouts,
Power-up spots and enemy dens go in the Stage files (`assets/stages/3-1.ron`
and `3-2.ron`). Sprite sizes live in the sprite files.

## Premise

> The Wren comes down on the Underfield, the spoil plain where the Static
> dumps what it can't use. The plain is swept by the Static's lamps, but the
> spoil underneath is full of its dead cores, still holding charge, and the
> Static's own service hatches run under the plain toward the Spire. The
> Hero goes under: digs down from the crash site, feeds each hatch the
> cores it needs to open, and breaks out at the foot of the tower.

- **Stage 1 starts on the surface at the crash site.** The 2 → 3 Transition
  ends with the Hero landing under a parachute on the top of the first
  Field, the wreck burning far off to the right. The Hero digs down.
- **Stage 2 ends at the foot of the Spire.** The last Gate is in the top
  edge of the last Field. The Hero climbs out of it onto the surface at the
  tower's base, where the 3 → 4 Transition (walk to the wall, climb, pan up)
  starts.

## What makes it feel good

UNDERFIELD is about routing and timing, not aim. The rules behind the
numbers:

1. **The ground is the weapon.** Most kills come from dropping a boulder.
   The Hero's tool, the Jolt, only stuns at first; a second Jolt finishes a
   stunned enemy, but a boulder pays more, and the Auger can only be beaten
   with one.
2. **Digging is slower than chasing.** The Hero walks tunnels faster than
   any enemy but digs slower than a Creep walks. Every new tunnel is a risk,
   and an old tunnel is an escape route. That is the whole tension.
3. **Every threat is announced.** A boulder wobbles before it falls, a Creep
   flickers before it phases and before it turns solid again, a Hisser
   glows before it spits, a Sleeper opens its eye before it moves.
4. **One screen, read at a glance.** Each Field is exactly one screen. Every
   core, boulder, Power-up and enemy den is visible from the start, so the
   player can plan a route the moment the Field appears.
5. **A lost life keeps your work.** The tunnels you dug and the cores you
   took stay; the enemies go back to their dens. The Field gets easier, not
   harder, after a mistake.
6. **The clock is a nudge, not a wall.** No timer kills the Hero. A Field
   that drags on stirs the Static: enemies speed up (see
   [The Stir](#the-stir)).

## Fields

A Stage is three **Fields**: screen-sized dig areas played in order. A Field
is cleared by taking every **core** in it, which opens its **Gate**, and
walking through the Gate.

- **Grid:** 20 × 14 tiles of 16 px, spanning x ∈ [−160, 160] and
  y ∈ [−120, 104], under the shared HUD. The last 4 px up to y = 108 are an
  Iron rule line.
- **Tiles:**

  | Char | Tile | Behaviour |
  |---|---|---|
  | ` ` | tunnel | open; Hero and enemies walk it |
  | `~` | sky | open, drawn as the surface sky (Stage 1, Field 1 only) |
  | `.` | soil | dug at the Hero's dig speed |
  | `:` | clay | dug at half the dig speed (Stage 2) |
  | `#` | bedrock | never dug, never phased through |
  | `O` | boulder | see [Boulders](#boulders) |
  | `*` | core | a soil tile holding a core; digging it takes the core |
  | `D` `J` `W` | Power-up | a soil tile holding that Power-up |
  | `E` | entry | the tunnel tile where the Hero starts; the Field's Restart Point |
  | `G` | Gate | in the Field's edge; solid until open |
  | `c` `h` `a` | den | a tunnel tile where a Creep, Hisser or Auger starts |
  | `s` | Sleeper | a soil tile with a Sleeper in it |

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
| Hitbox vs enemies and sparks | 8×8, centred | `tunneler.hero.hitbox: (8.0, 8.0)` |
| Tunnel speed | 64 px/s | `tunneler.hero.walk_speed: 64.0` |
| Dig speed (soil) | 32 px/s; clay at half | `tunneler.hero.dig_speed: 32.0`, `tunneler.hero.clay_factor: 0.5` |
| Turn buffer | a perpendicular press is held 0.15 s and taken at the next tile centre | `tunneler.hero.turn_buffer_seconds: 0.15` |
| Corner snap | a turn within 5 px of a tile centre snaps to it | `tunneler.hero.corner_snap: 5.0` |
| Respawn | at the Field's entry, 1.0 s after the hit | `tunneler.hero.respawn_delay_seconds: 1.0` |
| Invulnerable after respawn | 2.0 s, blinking | `tunneler.hero.respawn_invulnerable_seconds: 2.0` |
| Hit-stop | 0.15 s | `tunneler.hero.hit_stop_seconds: 0.15` |

**Movement is on the grid.** The Hero moves along one axis at a time and
turns only at tile centres. There is no gravity for the Hero or the
enemies; only boulders fall. Moving into soil, clay, a core or a Power-up
digs it, and the tile becomes tunnel behind the Hero. The Hero can't enter
bedrock, a boulder or a closed Gate.

### Controls

| Input | Action |
|---|---|
| Move | walk tunnels, dig soil and clay |
| A | **Shove**: push the boulder in the next tile ahead one tile further, if the tile beyond it is open |
| B | **Jolt**: the short-range tool |
| Start | pause |

**Shove (A).** Only sideways (left or right). The boulder slides one tile
in 0.25 s (`tunneler.boulder.shove_seconds: 0.25`); the Hero stays put. If
the boulder lands over an open tile, it wobbles and falls as usual. A shove
with nothing to push, or a blocked boulder, just thunks.

**Jolt (B).** An Ember arc from the Hero's front, 24 px long
(`tunneler.jolt.reach: 24.0`), stopped by any solid tile. It lasts 0.15 s
(`tunneler.jolt.active_seconds`) with 0.4 s between Jolts
(`tunneler.jolt.cooldown_seconds`). It hits the first enemy in reach:

- a solid enemy is **stunned** for 2.5 s (`tunneler.jolt.stun_seconds`):
  frozen, flashing and harmless;
- a stunned enemy is **shorted out**: destroyed, for its score;
- a phased Creep, and an Auger hit from the front, take nothing (a spark);
- a Hisser's spark is snuffed out (10 points).

### Losing a life

The Hero loses a life when it touches a solid, unstunned enemy, is hit by a
Hisser's spark, or is under a falling boulder. A Ward takes the hit instead.

After the hit-stop, every living enemy goes back to its den in a puff and
waits there until the Hero moves (or 1.0 s, `tunneler.enemy.den_wait_seconds`).
Phased Creeps turn solid in their dens, and stunned ones wake. The tunnels,
the cores taken, the boulders and the Field clock all stay as they were. The
Hero reappears at the entry. Losing the last life is Game Over.

## Boulders

- A boulder rests on anything that isn't open: soil, clay, bedrock, another
  boulder, a core or a Power-up. Creatures don't hold one up.
- When the tile under it opens, it **wobbles** for 0.6 s
  (`tunneler.boulder.wobble_seconds`), then **falls** at 128 px/s
  (`tunneler.boulder.fall_speed`) until something holds it.
- Everything whose hitbox it passes through is **crushed**: enemies
  (stunned, solid or not yet woken), and the Hero.
- **Every boulder falls once.** On landing it breaks into rubble (0.3 s)
  and is gone. So a boulder is a one-shot trap, nothing can be blocked by a
  fallen boulder, and a Field can never be sealed off.
- Undermining a boulder from right below it is how the player gets crushed:
  the wobble is the warning to step aside.

## Enemies

Original machines of the Static: low, segmented crawlers with a 1 px Foam
outline, an Ochre hull and an Ice eye, 14×14. They start in dens in the
Stage file; nothing spawns mid-Field. A Field clears without killing
anything, so every enemy is a choice between trapping it and routing round
it.

| Enemy | First seen | Moves | Threat | Score (shorted) | Keys |
|---|---|---|---|---|---|
| **Creep** | 1-1 | tunnels, 40 px/s; phases | contact | 200 | `tunneler.enemies.creep.*` |
| **Hisser** | 1-2 | tunnels, 28 px/s | sparks along a tunnel | 300 | `tunneler.enemies.hisser.*` |
| **Auger** | 1-3 | digs, 16 px/s in soil, 40 in tunnels | contact; undermines boulders | (boulder only) | `tunneler.enemies.auger.*` |
| **Sleeper** | 2-1 | as a Creep once awake | contact | 300 | `tunneler.enemies.sleeper.*` |

**Creep: the chaser.** At each tile centre it takes the open neighbour
that shortens its path to the Hero through open tiles, so it chases well
through tunnels and is out-walked there.

- **Phasing.** When it has no open path to the Hero, or hasn't got closer
  for 6 s (`creep.phase_after_seconds: 6.0`), it flickers for 0.5 s
  (`creep.phase_warning_seconds`) and phases: only its Foam outline and Ice
  eye show, it drifts through soil and clay (never bedrock or boulders) at
  24 px/s (`creep.phase_speed`), straight for the Hero, and it can't hurt or
  be hurt. It turns solid, with a 0.4 s flicker
  (`creep.solidify_warning_seconds`), on the first tunnel tile it enters
  that is at least 2 tiles from the Hero; nearer than that it hovers,
  phased.
- **Only one Creep is phased at a time** in a Field, and each waits 4 s
  after turning solid before it can phase again (`creep.phase_cooldown_seconds`).

**Hisser: the line holder.** It wanders the tunnels, taking a random open
turn at junctions and never reversing unless stuck (seeded per Field, so a
replay is the same). When the Hero is in its row or column, within 6 tiles
(`hisser.range_tiles`) with only open tiles between, it stops, glows Ice for
0.6 s (`hisser.warning_seconds`), and spits a spark: 6×6 Ice with a Foam
core at 64 px/s (`hisser.spark_speed`) along that line until it reaches a
solid tile. Then 2.5 s (`hisser.cooldown_seconds`) before the next. It
never phases. Dodge by leaving the line; the spark can't turn.

**Auger: the power check.** It tunnels straight for the Hero along the
axis with the bigger gap, digging soil (not clay or bedrock) as it goes, so
its tunnels are real: they open new routes, and they can undermine a
boulder onto itself or onto the Hero. Its drill is armoured, so a Jolt from
the front only sparks; a Jolt from the side or behind stuns it as usual, but
a stunned Auger can't be shorted out. **Only a boulder kills it**
(1,000 points as usual). It never phases. Any Field with an Auger has at
least two boulders it can be lured under.

**Sleeper: the ambush** (Stage 2). It lies in the soil as an Ochre lump
with a closed Ice eye. It wakes when a tile next to it (up, down, left or
right) opens, or when the Field stirs. Its eye opens for 0.8 s
(`sleeper.wake_seconds`), it digs itself out, and from then on it is a Creep
that phases after 3 s (`sleeper.phase_after_seconds`). A boulder crushes it
asleep or awake.

## The Stir

After 40 s in a Field (`tunneler.field.stir_seconds: 40.0`), the Static
stirs: an Ice pulse runs round the Field's edge with a warning sound, every
enemy moves 25% faster (`tunneler.field.stir_speed_factor: 1.25`), Creeps
phase after half their usual wait, and every Sleeper wakes. It lasts until
the Field is cleared. The Field clock keeps running through a lost life, so
dying never resets it.

## Power-ups

As in DESIGN.md: they carry from Stage 1 to Stage 2 (the Save records them)
and are cleared at the Cabinet Transition. Each sits in a soil tile at a
fixed spot in the Stage file, shown from the start as the shared Power-up
capsule with its letter, so going for it is a routing choice. Digging the
tile takes it.

| Letter | Power-up | Effect | Max | Key |
|---|---|---|---|---|
| **D** | Drill | dig speed ×1.25 per level | 2 levels | `tunneler.power_up.drill_step: 0.25`, `drill_max: 2` |
| **J** | Jolt | reach 24 → 40 px and stun 2.5 → 3.5 s | 1 level | `tunneler.power_up.jolt_reach: 40.0`, `jolt_stun_seconds: 3.5` |
| **W** | Ward | takes one hit, then breaks | 1 | — |

Taking one already at its max pays 1,000 (`tunneler.score.maxed_power_up`).
A lost life breaks the Ward only; Drill and Jolt levels stay.

## Scoring

| Event | Points | Key |
|---|---|---|
| Core | 250 | `tunneler.score.core: 250` |
| Enemy shorted out by a Jolt | its score (table above) | `tunneler.enemies.<name>.score` |
| Crush, by one boulder | 1,000 for the first, 2,000 the second, 4,000 each after | `tunneler.score.crush: [1000, 2000, 4000]` |
| Spark snuffed | 10 | `tunneler.score.spark: 10` |
| Field clear | 1,000, plus 50 per whole second under the Field's par | `tunneler.score.field_clear: 1000`, `tunneler.score.par_bonus: 50` |
| Stage clear | 3,000 | `tunneler.score.stage_clear: 3000` |
| No-miss bonus | 5,000 | `tunneler.score.no_miss: 5000` |

Boulder kills pay five times a Jolt kill, so trapping is the way to score.
**Target:** a perfect Stage scores 25–35k, which keeps the Run's extra
lives landing about where the old Cabinet 3 had them (its perfect core was
about 50k for both Stages). The Stages slice measures it from the Stage
files and tunes the scores, not the layouts, to hit it.

## Stages

Each Field has a **par** in its Stage file: the time a decent player takes.
A Stage's pars plus two 0.8 s pans make its pace time, which must land in
2:00–2:30 (DESIGN.md). Layouts are drawn in the Stage files by the Stages
slice, to the beats below and the [checks](#stage-checks).

### Stage 1: The Spoil

Loose grey-brown spoil under the crash site. Soil and bedrock only.
Exits go **down**: the Hero digs deeper with each Field.

| Field | Beat | Cores | Enemies | Boulders | Power-up | Par |
|---|---|---|---|---|---|---|
| 1-1 Crash site | **Teach**: dig, the Creep chase, a boulder drop. The top 3 rows are sky (`~`) with the wreck burning on the right; the Hero lands on the surface and digs in. | 6 | 3 Creeps | 4 | D | 40 s |
| 1-2 Seams | **Test**: long straight tunnels that Hissers hold; cross them, don't walk them. | 6 | 2 Creeps, 2 Hissers | 4 | J | 45 s |
| 1-3 The bore | **Twist**: an Auger that can only be trapped; lure it under a boulder. | 7 | 2 Creeps, 1 Hisser, 1 Auger | 5 | W | 45 s |

Pace time: 130 s + pans ≈ 2:12.

### Stage 2: The Roots

The Spire's footings: the tower's Iron roots run through the ground as
bedrock, and bands of clay slow the digging. Exits go **right**, **right**,
then **up** to the surface.

| Field | Beat | Cores | Enemies | Boulders | Power-up | Par |
|---|---|---|---|---|---|---|
| 2-1 Footings | **Teach**: Sleepers next to the cores; clay makes some routes slow. | 7 | 3 Sleepers, 2 Creeps | 4 | D | 45 s |
| 2-2 Root maze | **Test**: bedrock roots force long ways round; Hissers watch the gaps. | 8 | 2 Hissers, 1 Auger, 2 Sleepers, 1 Creep | 5 | — | 45 s |
| 2-3 Breakout | **Everything**: the Gate is in the top edge, the shaft up to the Spire's foot. | 8 | 2 Augers, 2 Creeps, 2 Sleepers, 1 Hisser | 6 | — | 50 s |

Pace time: 140 s + pans ≈ 2:22.

### Stage checks

Tests over both Stage files, as the other Cabinets have:

- every Field is 20 × 14 with one entry and one Gate, and the Gate is in the
  edge its `exit` names; in a Stage's second and third Field the entry
  is on the opposite edge, in line with the Gate before it;
- every core, Power-up and the Gate can be reached from the entry through
  tiles that aren't bedrock or boulders;
- no boulder in the entry's column within 3 tiles above it, and no den
  within 5 tiles (Manhattan) of the entry;
- every Field with an Auger has at least two boulders;
- core counts, enemy counts and pars match this doc, and each Stage's pace
  time is 2:00–2:30.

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
| Tunnels | Umber (the backdrop) |
| Sky (1-1) | Umber, with a Bark cloud lid; the wreck in Bark and Ochre, its fire an Ember foreground flicker |
| Soil | Ochre with Bark grains |
| Clay | Bark with Ochre streaks |
| Bedrock, the Spire's roots | Iron slabs with Bark seams |
| Boulders | Iron, round, Bark shading, Umber outline |
| Cores | Sprout gem with a Foam glint |
| Gate | Iron frame; pips Ice (to take) then Sprout (taken) |
| Enemies | Foam outline, Ochre hull, Ice eye; a phased Creep is outline and eye only |
| Hero | Foam suit, Sprout visor; the Jolt is Ember |
| Hisser sparks, warnings, the Stir pulse | Ice (with a Foam core for sparks) |

Foam outlines mark everything that moves on its own; terrain and boulders
never have one. Ice still means "danger" and nothing else, apart from the
Gate pips, which are danger in the sense of "not yet".

## Sound and music

- **Music:** Cabinet 3's two existing Stage tracks stay. Stage 2's rising
  ending starts when the last Field's Gate opens, not on a scroll position.
- **Effects:** dig crunch (soft, per tile; deeper for clay), boulder wobble,
  fall whistle, crush thud, rubble, shove and thunk, Jolt, stun, short-out,
  core chime (rising through the Field), Gate open, Creep phase and
  solidify, Hisser warning and spark, Sleeper wake, the Stir, Power-up
  chirps and the maxed medal, Ward break, life lost and the "STAGE CLEAR"
  sting. Where a Cabinet 3 effect fits (life lost, Ward break, Power-ups,
  stage clear) it is reused.

## Transitions, Practice, Demo and Attract

- **2 → 3:** as now, except the Hero lands on Field 1-1's surface (feet
  at y = 56, on the soil under its three sky rows) and the ground is drawn
  as the Field's top soil, so Stage 1 opens without a cut. The caption reads
  "UNDERFIELD / CABINET 3  DIG-AND-TRAP TUNNELER".
- **3 → 4:** opens with the Hero climbing out of a hole in the ground at
  the Spire's foot, then runs as now (walk to the wall, jump, pan up).
- **Practice:** unchanged.
- **Demo and Attract Mode:** the demo plays Field 1-1 under the autopilot.
  The same autopilot drives `?autopilot` and `scripts/stages-web.sh`: it
  routes to the nearest core by a cheapest path (tunnel 1, soil 2, clay 4
  per tile), then to the Gate, and Jolts anything in reach ahead.
- **The genre string** in `CABINETS` becomes "DIG-AND-TRAP TUNNELER".

## Saved state

Drill level, Jolt level and the Ward, written when Stage 1 clears, as the
other Cabinets do.

## Building it

- A new module, `src/cabinets/tunneler/`, replaces
  `src/cabinets/run_and_gun/`, which is deleted once the new Cabinet plays
  end to end. `src/cabinets/on_foot/` and `kit::platform` stay: Cabinet 4
  uses them.
- The grid is plain data (`Field`: tiles plus a step function), so digging,
  boulders, paths and the checks are unit-tested without Bevy.
- The old `run_and_gun.` section of `tuning.ron` goes with the old module.

## Proposed `tuning.ron` section

```ron
tunneler: (
    field: (tile: 16.0, pan_seconds: 0.8, stir_seconds: 40.0, stir_speed_factor: 1.25),
    hero: (
        hitbox: (8.0, 8.0), walk_speed: 64.0, dig_speed: 32.0, clay_factor: 0.5,
        turn_buffer_seconds: 0.15, corner_snap: 5.0,
        respawn_delay_seconds: 1.0, respawn_invulnerable_seconds: 2.0, hit_stop_seconds: 0.15,
    ),
    jolt: (reach: 24.0, active_seconds: 0.15, cooldown_seconds: 0.4, stun_seconds: 2.5),
    boulder: (wobble_seconds: 0.6, fall_speed: 128.0, shove_seconds: 0.25, rubble_seconds: 0.3),
    enemy: (den_wait_seconds: 1.0, hitbox: (10.0, 10.0)),
    enemies: (
        creep: (speed: 40.0, phase_after_seconds: 6.0, phase_warning_seconds: 0.5,
                phase_speed: 24.0, solidify_warning_seconds: 0.4, phase_cooldown_seconds: 4.0, score: 200),
        hisser: (speed: 28.0, range_tiles: 6, warning_seconds: 0.6, spark_speed: 64.0,
                 spark_size: (6.0, 6.0), cooldown_seconds: 2.5, score: 300),
        auger: (dig_speed: 16.0, tunnel_speed: 40.0),
        sleeper: (wake_seconds: 0.8, phase_after_seconds: 3.0, score: 300),
    ),
    power_up: (drill_step: 0.25, drill_max: 2, jolt_reach: 40.0, jolt_stun_seconds: 3.5),
    score: (core: 250, crush: [1000, 2000, 4000], spark: 10, field_clear: 1000, par_bonus: 50,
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
- **A stun-then-short Jolt, not a weapon.** It saves the Hero in a tight
  spot and sets up a trap (stun under a wobbling boulder), but it pays a
  fifth of a crush, so the terrain stays the main tool.
- **Boulders fall once.** It removes every way of sealing a Field, so no
  soft-lock checks are needed beyond reachability.
- **A lost life keeps the tunnels and cores.** It dents rather than wipes
  out, as every other Cabinet does, and resets the enemies so a respawn is
  never a spawn-kill.
- **The Stir instead of a timer.** It keeps Fields near par without a
  death clock, which would clash with a 2–2.5 minute Stage that should
  never end on a technicality.
- **A and B are Shove and Jolt.** DESIGN.md's on-foot row (A jump, B fire)
  doesn't fit a game with no jumping. B stays the "use the tool" button
  across the Run; A becomes the action that changes the terrain.
- **Same palette, same music.** The Underfield's colours were already
  earth tones, and the tracks were written for this place; the switch-up is
  in the play, so the assets that still fit are kept.
- **Originality.** Digging tunnels, falling rocks and enemies that pass
  through earth are genre conventions the brief names. UNDERFIELD's own
  parts are the core-fed Gates, the stun-then-short Jolt, the sideways
  Shove, boulders that break after one fall, the Auger, the Sleeper, the
  Stir and every layout. Nothing is taken from any specific game.
