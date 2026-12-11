# Retired: Cabinet 2 as UPDRAFT (thrust-and-gravity flier)

> **Retired by #206.** The user rejected UPDRAFT, and Cabinet 2 is now
> HEADLONG, the top-down driver in [2-driver.md](2-driver.md), itself retired by #233 for the maze chase in [2-maze.md](../2-maze.md). This doc
> stays as the record of the old design. Its code, Stage files, sprites,
> sounds and music were removed in #206 (slice H); the names below are
> history. The driver kept its palette, the low-fuel beep and the
> Shield's sounds.

The design that issue #135 builds. It replaces the vertical shooter that
used to be Cabinet 2 (the old design is kept in
[retired/2-vertical-shooter.md](2-vertical-shooter.md)). Terms are from
[GLOSSARY.md](../../../GLOSSARY.md); the settled design is
[DESIGN.md](../../DESIGN.md). Where this doc says "as in Cabinet 1", the
[Cabinet 1](../1-side-shooter.md) rule applies unchanged. The user can override
anything here by commenting on #135.

**Why it changed.** The user, 2026-12-03: Cabinet 2 "is kind of derivative",
and by Cabinet 3 the Run is "the same mechanics with different sprites".
UPDRAFT is now a piloting game: the Wren has weight and inertia, the threat is
mostly the cavern itself, and shooting is rare and costs fuel.

**Where the numbers live.**

- Keys starting `thrust_flier.` go in `assets/tuning.ron`. The proposed
  section is at the end of this doc.
- The caverns, Pads, Miners, vents, enemies and Power-ups go in the Stage
  files (`assets/stages/2-1.ron` and `2-2.ron`).
- Sprite sizes are given here so the sprite files match. They live in the
  sprite files, not in tuning.

## Premise

> The swarm hauls what it has taken up the shaft and into the Flue, a
> hollow mountain where hot air from deep vents roars upward. Miners from
> the old workings are stranded on its ledges. The Wren climbs the Flue
> after the swarm, picking up Miners on the way, then follows it over the
> crest and down the Sink, the pit that drops to the Underfield, where the
> Static grows the roots of the Spire. At the bottom of the Sink the Static
> finally hits the Wren.

- **1 → 2 (DESIGN.md: the ship banks upward and the camera rotates 90°).**
  This still fits as written. Cabinet 1's level shaft turns 90° into the
  vertical shaft at the foot of the Flue, the Wren's nose points up, and the
  Transition ends with the Wren standing on Stage 1's Launch Pad. The
  overhead cloud-sea ending of the old Transition goes.
- **2 → 3 (DESIGN.md: hit, eject, crash, parachute).** Also kept as
  written. Stage 2 ends when the Wren lands on the Exit Pad at the bottom of
  the Sink. A Static bolt hits it on the Pad, the Pad gives way, the Hero
  ejects, and the Wren falls to crash on the shaft floor below. The Hero
  parachutes down the last of the shaft into the Underfield, so Cabinet 3
  starts on foot, underground (#136 owns what happens next).
- **Stage 1 climbs, Stage 2 descends.** Climbing is a fight against gravity
  and fuel; descending is a fight to brake. The same controls, two different
  feels.

## What makes it feel good (the rules behind the numbers)

1. **The cavern is the enemy, so it must be fair.**
   - Every passage on the route is at least 5 tiles (40 px) wide; the Wren's
     hitbox is 10 px across. Only optional side passages to Miners go down
     to 4 tiles (32 px). A Stage test checks this.
   - Nothing kills on sight: every hazard is visible, or announced, before
     it can reach the Wren.
2. **The Wren obeys simple physics, every time.** Gravity, thrust along the
   nose, a little drag, wind from vents. No hidden assists, except that a
   tap of left or right turns exactly one step, and Down levels the Wren.
3. **Fuel is the clock.** There is no timer. Thrust and every shot burn
   fuel, and Pads refill it. A player who dawdles runs dry; a player who
   rides the updrafts flies further on a tank.
4. **Running dry is a crisis, not a death.** With an empty tank the engine
   still gives a quarter of its thrust: not enough to hover, enough to slow
   a fall onto a Pad.
5. **Shots are a tool, not the game.** One shot at a time, slow to repeat,
   each costing fuel. Most threats can be flown around; some are quicker to
   shoot, and Veils have to be shot.
6. **Landing is the skill check, and it is generous.** A landing counts when
   the Wren is about upright and slow (see [Landing](#landing)). The gentle
   ones score more.
7. **Teach, test, twist,** as in Cabinet 1: each Stage meets a new hazard
   alone and safely, then in a tight spot, then combined.
8. **A lost life dents.** The Wren returns landed on the last Pad it
   touched, with a full tank. Miners already picked up stay rescued.

## Screen and camera

- 320×240, play area y ∈ [−120, +108] under the shared HUD, as in Cabinet 1.
- **Each Stage is a shaft one screen wide** (40 tiles of 8 px) and much
  taller than the screen. The camera only moves vertically, so there is no
  sideways scroll to manage.
- The camera keeps the Wren within ±40 px of the play area's centre and leads
  it by its vertical speed × 0.4 s (at most 56 px), so the player sees more
  of where they are falling or climbing to
  (`thrust_flier.camera.dead_zone: 40.0`, `lead_seconds: 0.4`,
  `max_lead: 56.0`).
- The camera stops at the top and bottom of the cavern.
- **HUD additions:** a fuel gauge (bar, bottom-left of the play area, where
  Cabinet 1 shows bombs) that flashes under 20% (`thrust_flier.fuel.low: 0.2`), and "MINERS n/m" beside it.
  The bar is Foam in a dark slot inside a Steel frame, so a low tank reads as
  a short bar in a long slot; under 20% it turns Ember as it flashes, and
  while a Pad refills it an Orchid tick blinks at its end (#172).

## Palette

Cabinet 2's palette stays as it is (#4, `PALETTES[1]`), with new roles:

| # | Name | Hex | Used for |
|---|---|---|---|
| 1 | Dusk | `#140019` | backdrop, cavern void |
| 2 | Plum | `#3A1F4F` | far rock layer, rock shading |
| 3 | Steel | `#5A6E8C` | Pads, vent grilles, wind streaks, Miners' overalls |
| 4 | Orchid | `#FF66CC` | accent, Hero canopy, Pad lights, Miner helmets, Power-up rims |
| 5 | Foam | `#F4F4F0` | Hero body, enemy outlines, Miners' faces, text |
| 6 | Ember | `#FFB43C` | Hero engine flame, Hero shots, explosions |
| 7 | Volt | `#C8FF3C` | **the Static only**: Blooms, Drifters, Spitters, Veils and their bolts |
| 8 | Clay | `#8C5A3C` | cavern rock |

- **Solid rock is Clay with Plum shading; nothing else is Clay.** Anything
  Clay is a wall.
- How the rock reads (#172): lit from the top left. A face open to the
  north or west keeps a clean Clay rim. A face open to the south or east has
  a Plum shade band, two pixels solid and one dithered. A few Plum cracks sit
  inside the rims, in three variants scattered by tile position. Deeper from
  the air, Plum is dithered into the Clay, up to a quarter of the pixels, so
  thick rock reads as deep but stays Clay. `c2_rock` (drawn by
  `scripts/art/c2_rock.py`) holds the edge frames. The view bakes the rock
  into one image per 32 rows when a cavern is drawn
  (`src/cabinets/thrust_flier/rock_art.rs`).
- The backdrop behind the open air (#172):
  - The far rock (the Stage's `far` sprite) scrolls at half the camera's
    speed. It is Plum, with its lower-right edges dithered into Dusk, so its
    shapes have the same top-left light as the cavern rock.
  - The deep rock (`c2_cave_deep`) shows through the far rock's gaps: faint
    distant columns, a quarter Plum on the void. Further back reads darker.
  - The view composites the deep rock into the far rock's image when it
    draws a cavern, so it scrolls with the far rock. A separate, slower
    layer was tried, but drawing another full screen of mostly empty pixels
    every frame measured about 1 ms slower in the browser.
  - `scripts/art/c2_backdrop.py` draws both.
- **Anything Volt is the Static and kills on touch.**
- Wind streaks are thin Steel dashes moving with the air: up in an updraft,
  down in a downdraft, sideways in a crosswind.

## Controls

| Input | UPDRAFT |
|---|---|
| Left / Right | turn the Wren one step (22.5°) per tap; hold to keep turning |
| Up | thrust (same as A) |
| Down | level out: turn back toward upright, twice as fast |
| A (Space, Z) | thrust (hold) |
| B (`;`, X) | fire one shot along the nose (costs fuel) |
| Start | pause |

Up thrusts as well as A so the game can be flown with the stick alone; A is
there because a button is easier to feather than a stick.

## The Wren

The same craft as Cabinet 1, side-on, nose up at rest. The sprite is the
existing Cabinet 2 nose-up Wren (10×16, Foam body, Orchid canopy), with an
Ember flame under the tail that flickers only while thrusting. It has 16
headings; heading 0 is nose up.

How it reads (#172, looks only): the flame (`c2_wren_flame`, 24×24 so it
has room to reach past the tail) is Ember with a white-hot Foam core and an
Orchid tip, flickering through three lengths. With an empty tank it shrinks
to a short, coreless sputter, so the player sees the engine is down to its
quarter thrust before the gauge tells them. Thrusting within 14 px of a
Pad's top blows Steel dust off it, sideways and harder the lower the Wren
is, and a touchdown kicks up a puff either side.

The body (`c2_wren_heading`, drawn by `scripts/art/c2_wren.py`) is Foam,
shaded to the lower right with a dithered Steel band, with an Orchid canopy
and a Plum outline. The light turns with the craft, because 11 of the 16
headings are mirrored or turned copies. Each of the five drawn headings has
three looks:

- at rest;
- a canopy glint, a Foam pixel for 0.12 s every 2.4 s;
- thrusting, with its nozzle glowing Ember.

`wren::body_frame` picks the look. Transitions and the Ending draw the
resting look.

| Property | Value | Key |
|---|---|---|
| Gravity | 45 px/s² down | `thrust_flier.wren.gravity: 45.0` |
| Thrust | 120 px/s² along the nose | `thrust_flier.wren.thrust: 120.0` |
| Thrust when the tank is empty | 25% | `thrust_flier.wren.empty_thrust: 0.25` |
| Drag | velocity × (1 − 0.15 per s) | `thrust_flier.wren.drag: 0.15` |
| Top speed | 140 px/s | `thrust_flier.wren.max_speed: 140.0` |
| Turn | one 22.5° step per tap; repeats every 0.08 s when held, after 0.18 s | `turn_repeat_seconds: 0.08`, `turn_first_repeat_seconds: 0.18` |
| Hitbox vs rock and the Static | circle, radius 5, centred on the sprite | `thrust_flier.wren.hitbox_radius: 5.0` |
| Hitbox vs bolts | circle, radius 3 | `thrust_flier.wren.bolt_hitbox_radius: 3.0` |
| Invulnerability after a lost life | 2.0 s from the first thrust, blinking; rock still counts | `thrust_flier.wren.respawn_invulnerable_seconds: 2.0` |
| Hit-stop on losing a life | 0.15 s | `thrust_flier.wren.hit_stop_seconds: 0.15` |

### Fuel

| Property | Value | Key |
|---|---|---|
| Tank | 100 | `thrust_flier.fuel.tank: 100.0` |
| Burn while thrusting | 7 per s (about 14 s of thrust a tank) | `thrust_flier.fuel.burn: 7.0` |
| Cost of a shot | 4 | `thrust_flier.fuel.shot_cost: 4.0` |
| Refill while landed on a Pad | 60 per s | `thrust_flier.fuel.refill: 60.0` |

Hovering takes thrust about 40% of the time, so a tank lasts about 35 s of
hovering, and much longer when riding updrafts. Pads on the route are at
most about 25 s of flying apart.

### Landing

**Which point decides it.** A landing is judged at the moment the Wren's
*underside*, 8 px below its centre (`thrust_flier.wren.underside: 8.0`),
comes down to a Pad's top while the Wren's *centre* is over the Pad (Pads
are 4 tiles, 32 px, wide). It lands if all of these hold:

- heading 0 or one step either side (`thrust_flier.landing.max_heading_steps: 1`),
- falling at 45 px/s or less (`max_fall_speed: 45.0`),
- moving sideways at 30 px/s or less (`max_side_speed: 30.0`).

If any of them fails, it is a crash. Any other touch of a Pad (the hitbox
circle clipping its ends or underside, with the centre not over the top) is
also a crash, the same as touching rock.

Once landed it snaps upright and stops, and refuels. Thrust takes off.
Landing at 15 px/s or less (`thrust_flier.landing.soft_speed: 15.0`) is a
**soft landing** and scores (once per Pad).

### Shots

| Property | Value | Key |
|---|---|---|
| Speed | 200 px/s along the nose, plus the Wren's velocity | `thrust_flier.shot.speed: 200.0` |
| Range | 0.6 s, then it fizzles | `thrust_flier.shot.life_seconds: 0.6` |
| Repeat | one shot on screen, and at least 0.35 s apart | `thrust_flier.shot.cooldown_seconds: 0.35` |
| Damage | 1 | `thrust_flier.shot.damage: 1` |

Shots stop at rock.

### Losing a life

Touching rock, a Pad badly, or anything Volt costs a life, unless the Shield
takes it (see [Power-ups](#power-ups)). The Wren bursts, hit-stop, then it
reappears landed on its Restart Point with a full tank. If that was the last
life, it is Game Over as in Cabinet 1.

## Pads and Restart Points

A **Pad** is a flat Steel platform with two Orchid lights, built into the
cavern. Pads are the only safe surfaces.

- **Landing on a Pad makes it the Restart Point** (DESIGN.md: "the nearest
  Restart Point in the current Stage"). Its lights turn from blinking to
  steady. Until the first landing, the Restart Point is the Launch Pad.
- **The Launch Pad** starts each Stage; the Wren starts landed on it.
- **The Exit Pad** ends the Stage: landing on it is the Stage clear. In
  Stage 1 it is at the top of the Flue, in Stage 2 at the bottom of the Sink.
- Each Stage has 6–7 Pads between Launch and Exit, so no Pad on the route
  is more than 25 s from the next (see [Stage files](#stage-files)).

How a Pad reads (#172, looks only): the deck fills its row of `=` tiles
(32×8), so its top row is the landing surface. It's a Steel deck with Plum
plate seams over a tapering truss, and the Exit Pad adds Orchid chevrons
along the deck face. Each end carries a lamp post, a Steel post whose lamp
goes dark and lit while it blinks, so the Pad's ends always show. While a
Pad refills the Wren's tank, a pair of lights runs along its deck face
(Orchid, or Foam on the Exit Pad's chevrons).

## Miners

A Miner is a small figure (5×8: Orchid helmet, Foam face, Steel overalls)
waiting on a Pad and waving. Land on that Pad and the Miner runs aboard
(0.6 s, `thrust_flier.miner.board_seconds: 0.6`); taking off earlier leaves
them waiting. Once aboard they are rescued for good, even if the Wren is
lost later.

- Stage 1 has 5 Miners, Stage 2 has 6. About half are on the route; the
  rest are up side passages that cost fuel and nerve.
- Miners are the Stage's goal for score, not to clear it: the Exit Pad
  always ends the Stage.
- How a Miner moves (#172, looks only): they wave slowly, and faster with a
  1 px hop while the Wren is within 64 px. They run aboard with a four-step
  stride. They stand 7 px in from the Pad's left end, clear of its lamp.

## Air: updrafts, downdrafts and crosswinds

Vents are tile regions in the Stage file. Inside one, the air pushes the
Wren as an extra acceleration, shown by the Steel streaks:

| Air | Push | Key |
|---|---|---|
| Updraft | 70 px/s² up (more than gravity: the Wren rises without thrust) | `thrust_flier.air.updraft: 70.0` |
| Downdraft | 55 px/s² down | `thrust_flier.air.downdraft: 55.0` |
| Crosswind (Stage 2) | 45 px/s² sideways | `thrust_flier.air.crosswind: 45.0` |

**The air has a top speed.** A vent stops pushing once the Wren is already
moving 60 px/s its way (`thrust_flier.air.max_wind_speed: 60.0`). Without
the cap, updraft minus gravity (25 px/s²) against the drag would carry the
Wren to about 167 px/s, past its top speed, in a 5-tile chimney. With the
cap, an updraft lifts at a steady, steerable pace.

Some vents **gust**: on for 3 s, off for 2 s, and they sputter for 0.6 s
before switching (per vent in the Stage file; defaults
`thrust_flier.air.gust_on_seconds: 3.0`, `gust_off_seconds: 2.0`,
`gust_warn_seconds: 0.6`).

How vents read (#172, looks only): Steel streaks cover every vent tile, one
streak to two tiles, out of step with their neighbours. As a streak crosses
its two tiles, it grows from a dot to a 6 px dash, runs, and breaks up. The
air reads as a steady flow, with no pop where a streak starts again. A
streak stays put and steps its frames (`c2_wind`, one per pixel of travel),
so there are no more streaks than before and none of them move. Where a vent's air comes out of
rock, that rock face has a grille (`c2_vent`): Steel slats in a Plum frame,
turned to face the air. A grille's slots stir while its vent blows. It shuts
to a solid plate while a gusting vent rests and flickers through the
sputter, like the streaks.

## The Static (enemies and hazards)

Few, slow, and placed by hand. All are Volt with a 1 px Foam outline.
Contact with any of them costs a life.

| Name | What it does | Size | HP | Score | Stage |
|---|---|---|---|---|---|
| **Bloom** | A crackling growth on rock. Pulse Blooms swell by 6 px every 2.5 s, flickering 0.5 s first. | 12×12 | 2 | 100 | 1, 2 |
| **Drifter** | A spore that floats toward the Wren at 18 px/s once within 120 px, and stops at rock. | 8×8 | 1 | 150 | 1, 2 |
| **Spitter** | Set in rock. When it can see the Wren it glows for 0.8 s, then spits one bolt at it; every 2.5 s. Bolts: 60 px/s in Stage 1, 70 in Stage 2. | 14×10 | 3 | 400 | 1, 2 |
| **Veil** | A crackling sheet across a passage with a Volt core at one end. Shoot the core to drop the whole sheet. | passage-wide, core 8×8 | 3 | 500 | 1, 2 |
| **Crusher** | A rock piston that slams across a passage and back on a 4 s cycle, shedding dust for 0.6 s before it moves. Can't be destroyed. | 2–3 tiles deep | — | — | 2 |
| **Shale** | Loose rock on the ceiling. When the Wren passes below, it shakes for 0.6 s and falls under gravity. Can't be destroyed. | 8×8 | — | — | 2 |

Crusher and Shale are rock, so they are Clay, not Volt; their dust is Steel.

How the Static reads (#172, looks only): each is lit from the top left, with
a Foam glint, and shaded to the bottom right with Plum dithered into the
Volt, inside its Foam outline. Blooms (both sizes), the Veil's sheet and its
core crackle through four frames. A Drifter's filaments turn as it drifts,
and its eye opens once it has seen the Wren. A Spitter's vents breathe while
it is idle, its glow pulses through the 0.8 s warning, and its mouth opens
to spit.

How the rock hazards and the bolt read (#172, looks only):

- **Crusher:** its head and shaft are Clay lit like the cavern rock, with a
  clean rim on the lit sides and a Plum shade band. The head has a toothed
  Plum striking face. While the Crusher sheds dust before it moves, the
  head strains: its cracks open to Dusk and its teeth judder.
- **Shale:** dithered Plum along its lower right. When it shakes, its crack
  opens.
- **Bolt:** crackles through four frames round a hot Foam core.
- `scripts/art/c2_hazards.py` draws all four.

How they move, as built:

- A **Crusher** rests in its wall for the first half of its cycle and is
  across the passage for the second. It slams out in `slam_seconds` (0.2 s)
  and draws back in `retract_seconds` (0.6 s), so that it is home as the
  cycle ends. The quick slam gives the dust its meaning, and the slower
  return gives the player time to see the gap opening. Each Crusher's
  `depth` (tiles across the passage, default 2) and `phase` (seconds into
  its cycle at the start, so that two Crushers can be out of step) are
  fields of its spawn in the Stage file. A lost life restarts its clock at
  `phase`, so the player meets the same timing at every try.
- **Shale** falls under the Wren's own gravity (`wren.gravity`), so it
  drops as the player expects the Wren to, and breaks to dust on the rock it
  lands on.
- A **Spitter** only looks for the Wren while it is on screen, so it never
  fires from out of sight.
Keys: `thrust_flier.enemies.<name>.<property>`, as in the proposed section.

## Power-ups

Power-ups float in the cavern (a 10×10 Orchid-rimmed capsule with a Foam
letter); fly through one to take it. They carry from Stage 1 to Stage 2 in the
Save and clear at the Cabinet Transition, as DESIGN.md says.

| Letter | Power-up | Effect | Max |
|---|---|---|---|
| F | Fuel tank | tank +25 | 2 (tank 150) |
| T | Thrust | thrust +15 px/s² | 2 (thrust 150) |
| S | Shield | the next crash is absorbed: the Wren bounces off at 60 px/s with 1 s of blinking, and the Shield is gone | 1 at a time |

Keys: `thrust_flier.power_ups.tank_step: 25.0`, `tank_max_steps: 2`,
`thrust_step: 15.0`, `thrust_max_steps: 2`, `shield_bounce_speed: 60.0`,
`shield_blink_seconds: 1.0`. A Power-up taken when already at its max scores 1,000. Stage 1 places T, S, F
in that order; Stage 2 places F, S, T. One of each Stage's three is on a side
passage.

## Stage 1: The Flue (climb)

About 1,960 px tall (245 rows), 2:00–2:30 for a decent player. Rows count up
from the Launch Pad. The rows below are the beats as designed; the built
cavern (#135 slice F) shortens the straight stretches to fit the 2:30, so its
rows are fewer.

| Beat | Rows | What happens |
|---|---|---|
| Launch | 0–30 | A wide, calm chamber: learn thrust, turning, landing. A Miner on a Pad a short hop up and left. |
| First updraft | 30–70 | A tall chimney with a steady updraft: ride it up. Power-up T at the top. Pad. |
| Blooms | 70–110 | A dogleg lined with Blooms, then a Pulse Bloom pair. A side passage to a Miner. |
| Drifters | 110–150 | A wide hall where Drifters wake: fly round them or spend a shot. Power-up S. Pad with a Miner. |
| Downdraft | 150–190 | A downdraft shaft that eats fuel; a side route through a gusting updraft is cheaper if timed. Power-up F up a side passage. |
| Spitters | 190–235 | A gallery with two Spitters covering a narrow climb. Pad with a Miner. |
| Veil | 235–265 | A Veil across the way on; a Spitter covers it. |
| Final climb | 265–300 | A last updraft, with Blooms at its edges, to the Exit Pad. One Miner on a ledge Pad near the top. |

## Stage 2: The Sink (descent)

About 2,040 px deep (255 rows), 2:00–2:30. Gravity now helps, so the skill
is braking, and the twist is moving rock. As for Stage 1, the built cavern's
straight stretches are shorter than the rows below.

| Beat | Rows (from the top) | What happens |
|---|---|---|
| Launch | 0–25 | The Launch Pad over the drop. A Miner on a Pad off to the right. |
| Free fall | 25–70 | A long open drop with a Pad on the wall: learn to brake. A Miner on that Pad. Power-up F. |
| Crosswinds | 70–115 | Crosswind bands push across a staggered descent. Pad with a Miner. |
| Shale | 115–150 | A low-ceilinged run under Shale. Power-up S just past it, up the Crushers' side passage. |
| Crushers | 150–195 | Two Crushers out of step across a narrowing pit. Pad with a Miner (and S) up a side passage. |
| Updraft brake | 195–235 | An updraft rising out of the depths: dive through it, or ride it to hover. Drifters. Pad with a Miner, with Power-up T just over it. |
| The roots | 235–285 | Static everywhere: Blooms, two Spitters and a Veil above the Exit Pad. A last Miner beside it. |

The Stage ends on the Exit Pad, which starts the 2 → 3 Transition.

## Stage files

Each Stage file holds the cavern as rows of 40 characters, top row first,
one character per 8 px tile, plus lists of placed things:

- tiles: `#` rock, `.` air, `^` updraft, `v` downdraft, `<` `>`
  crosswind (on air tiles), `=` Pad top (4 in a row);
- `pads`: each Pad's tile position, and whether it is the Launch Pad, the
  Exit Pad, or has a Miner;
- `route`: the way through as tile positions, from the Launch Pad to the
  Exit Pad, landing on every Pad; the autopilot flies it and the Stage tests
  time it. `side_passages` names the legs of it that leave the main way;
- `vents`: gusting settings for vents that gust;
- `spawns`: enemies, Power-ups and scenery, by tile position, with
  per-kind fields (a Crusher's `dir`, `depth` and `phase`; see The Static).

**Stage tests** (`thrust_flier/stage_checks.rs`) check that every passage on
the route between Pads is at least 5 tiles wide (side passages to Miners and
Power-ups at least 4), that Pads on the route are at most 25 s apart at a
reference speed of 30 px/s along the route, that every Pad top has air above
it, and that the route's total time estimate (30 px/s plus 4 s a landing) is
120–150 s. They also hold the Miners, the Power-ups' order and places, and a
perfect Stage's points to this doc, and the autopilot must fly both Stages
without losing a life.

## Scoring

| Event | Points | Key |
|---|---|---|
| Miner rescued | 2,000 | `thrust_flier.score.miner: 2000` |
| Every Miner in the Stage | 5,000 | `thrust_flier.score.all_miners: 5000` |
| The Static destroyed | its score (enemy table) | `thrust_flier.enemies.<name>.score` |
| Soft landing (once per Pad) | 200 | `thrust_flier.score.soft_landing: 200` |
| Fuel left on the Exit Pad | 20 per unit | `thrust_flier.score.fuel_per_unit: 20` |
| Power-up taken at its max | 1,000 | `thrust_flier.score.maxed_power_up: 1000` |
| Stage clear | 3,000 | `thrust_flier.score.stage_clear: 3000` |
| No-miss bonus | 5,000 | `thrust_flier.score.no_miss: 5000` |

A perfect Stage should come to about 30,000 (Stage 1) and 31,000 (Stage 2),
so the third extra life (120,000) still lands around the end of Cabinet 2 for
a perfect player and early in Cabinet 3 for a decent one, as before. A
balance test recomputes the totals from the Stage files and tuning.

## Sound and music

- **Stage 1:** about 120 BPM, airy and rising, a square lead that climbs.
  Quieter than a shooter's tracks: the engine is part of the music.
- **Stage 2:** about 100 BPM, low and heavy, with noise percussion that
  thickens toward the bottom.
- **Effects:** engine (a looped noise rumble while thrusting, rougher when
  empty), turn tick, shot, landing clunk and soft-landing chime, refuel
  burble, low-fuel beep, Miner boarding chirp, wind hiss in vents, Bloom
  crackle, Spitter glow and spit, Veil break, Crusher dust and slam, Shale
  rumble, Shield break, crash, Power-up chirps, the "STAGE CLEAR" sting, and
  the final hit (the 2 → 3 Transition's first sound).
- **The Wren's own sounds** (#197, `thrust_flier/sound.rs`). Until #197,
  the engine, turn tick, shot, refuel, low-fuel beep and vent hiss were
  never sent. Each steady sound is a short burst on a beat while its
  condition lasts, and the first burst goes at once:
  - the engine every 0.1 s while thrusting (`EngineEmpty` on an empty tank)
  - the refuel burble every 0.3 s while the tank fills on a Pad
  - the low-fuel beep once a second in flight below `fuel.low`
  - the hiss once a second in moving air

  The turn tick sounds on each heading step in flight (not when a landing
  sets the Wren upright), and the shot on each shot.
- **The engine sits under the music.** Held, the engine measured
  −18.2 dB RMS, louder than the Flue itself (−20.8 dB). It was trimmed to
  −23.3 dB, refuelling to −23.0 dB and the empty engine to −24.3 dB. A
  test now keeps every sound sent on a beat at least 2 dB under the
  quietest Stage track (`repeated_sounds_sit_under_the_music`).

## Attract Mode demo and Practice

- **Demo:** the Wren takes off from the Launch Pad, rides the first
  updraft and lands on the next Pad. The Stage autopilot flies it, not a
  button-timed script: flying a cavern means reading the terrain, and the
  autopilot copes with a browser's uneven frames where fixed timings would
  drift (UNDERFIELD's demo does the same). It must land safely with the
  default tuning, and a test runs it.
- **Practice:** unchanged. Practice starts Stage 1 with fresh lives.

## Proposed `tuning.ron` section

```ron
thrust_flier: (
    debug_autopilot: false,
    camera: (dead_zone: 40.0, lead_seconds: 0.4, max_lead: 56.0),
    wren: (
        gravity: 45.0, thrust: 120.0, empty_thrust: 0.25, drag: 0.15,
        max_speed: 140.0, turn_repeat_seconds: 0.08,
        turn_first_repeat_seconds: 0.18, hitbox_radius: 5.0,
        bolt_hitbox_radius: 3.0, underside: 8.0,
        respawn_invulnerable_seconds: 2.0, hit_stop_seconds: 0.15,
        debug_bounce_speed: 40.0,
    ),
    fuel: (tank: 100.0, burn: 7.0, shot_cost: 4.0, refill: 60.0, low: 0.2),
    landing: (max_heading_steps: 1, max_fall_speed: 45.0, max_side_speed: 30.0,
              soft_speed: 15.0),
    shot: (speed: 200.0, life_seconds: 0.6, cooldown_seconds: 0.35, damage: 1),
    miner: (board_seconds: 0.6),
    air: (updraft: 70.0, downdraft: 55.0, crosswind: 45.0, max_wind_speed: 60.0,
          gust_on_seconds: 3.0, gust_off_seconds: 2.0, gust_warn_seconds: 0.6),
    power_ups: (tank_step: 25.0, tank_max_steps: 2, thrust_step: 15.0,
                thrust_max_steps: 2, shield_bounce_speed: 60.0,
                shield_blink_seconds: 1.0),
    enemies: (
        bloom: (hp: 2, score: 100, pulse_grow: 6.0, pulse_seconds: 2.5,
                pulse_warn_seconds: 0.5),
        drifter: (hp: 1, score: 150, speed: 18.0, wake_range: 120.0),
        spitter: (hp: 3, score: 400, glow_seconds: 0.8, interval_seconds: 2.5,
                  bolt_speed: (60.0, 70.0)),
        veil: (core_hp: 3, score: 500),
        crusher: (period_seconds: 4.0, warn_seconds: 0.6, slam_seconds: 0.2,
                  retract_seconds: 0.6),
        shale: (warn_seconds: 0.6, trigger_width: 24.0),
    ),
    score: (miner: 2000, all_miners: 5000, soft_landing: 200,
            fuel_per_unit: 20, maxed_power_up: 1000, stage_clear: 3000,
            no_miss: 5000),
)
```

## Decisions and reasons

- **Rotate-and-thrust, not eight-way thrust.** Turning the nose is what makes
  it piloting; eight-way thrust would play like the old shooter's movement
  with gravity added. Tap-to-step turning and Down-to-level keep it fair on
  keys and a pad.
- **No time limit; fuel is the pressure.** A timer would fight the careful
  flying the Cabinet is about. Fuel rewards flying well (riding updrafts)
  instead of fast.
- **Screen-wide shafts, vertical camera only.** Keeps the camera simple and
  readable at 320×240, and keeps each Stage a single route with side
  passages instead of a maze.
- **Rock kills, at any speed.** The genre's tension comes from walls that
  matter. The generous hitbox (radius 5 on a 10×16 sprite), 5-tile passages
  and the Shield make it fair.
- **Pads are the Restart Points.** Landing is the core skill, so progress is
  saved by landing, and a lost life puts the Wren back somewhere safe and
  still, with no entry animation needed.
- **Miners for score, not to clear.** Making them required would force
  backtracking and push Stages past 2.5 minutes.
- **Same palette and Wren sprite.** The look of Cabinet 2 doesn't change
  colours, so the Transitions keep their recolour step and the Wren stays
  recognisable. Rock takes over Clay.
- **Both DESIGN.md Transitions kept as written.** Only their scenery
  changes: 1 → 2 ends on the Launch Pad instead of over clouds; 2 → 3 starts
  on the Exit Pad at the bottom of the Sink instead of over the yard.
  As built, both draw the Stage's own cavern (and 2 → 3 also draws Field
  1-1) with the code play uses, so each Transition starts and ends on a
  frame play could show. 1 → 2 brakes the Wren onto the Flue's Launch Pad.
  In 2 → 3, a bolt from the Sink's left wall hits the Wren on the Exit Pad,
  the Pad drops away, and the view follows the parachuting Hero down while
  the Sink rises away and Field 1-1 rises into place. The Hero lands on the
  Field's entry. The old flak, cloud sea and cloud lid are gone.
- **Transition polish (#188).** Both Transitions were brought up to the
  3 → 4 one's finish:
  - 1 → 2: the shaft walls are a riveted panel over three rows of rock,
    each darker than the last, then the wall's shadowed body. The rock is
    part of the `shaft_wall` sprite (dithered into Slate) rather than tiles
    of its own, because about 770 extra tile sprites made the Transition
    measurably slower in the browser. The Flue's
    far rock scrolls behind the streaks at about a third of the walls'
    speed, faint in Cabinet 1's colours. As the cavern arrives the walls
    slide apart off the screen instead of fading, because a fading wall
    double-exposed over the cavern. Dust blows off the Launch Pad as the
    Wren touches down.
  - 2 → 3, beat by beat: the bolt (now the Spitter's crackling `c2_bolt`
    with a short trail), a medium Blast on the Wren with a shake, the Hero
    ejects, and then the Pad gives way. The Sink's floor breaks outward
    from the Pad, and the Sink's walls run on down to the Field, so no
    empty band shows between them. The walls are drawn from a copy of the
    Sink's cavern with rows added under it, which continue its last room's
    rock. Play's drawing code then shades them like the rest of the rock,
    and the far rock shows between them. The Wren no longer drops out of sight.
    It falls, tumbling and trailing smoke, onto the spot where Field 1-1
    draws its wreck (`tunneler::view::WRECK_CENTRE`). It lands there with
    the Field in view, 1 s into the drop, as a large Blast whose debris
    falls back onto the shaft floor, with a big shake and smoke rising
    from the wreck after. The Hero lands with a puff of dust either side,
    and the canopy collapses by frames instead of being squashed.
  - The Transitions' Blasts are scripted (`screens/transition/fx.rs`): the
    same fireball frames, `fx_*` sprites and `blast` tuning as a Blast in
    play, but every piece is placed from its own age. This keeps the
    sequence on cue and repeatable, so tests can check it. The kit's
    message-driven effects only run in play.
  - Slow sheets: `scripts/transitions-web.sh` plays both Transitions at
    `?transition_time_scale=0.05` (a debug aid, needs `?debug`) and lays
    the stills out a quarter second apart.
- **Originality.** Thrust-against-gravity flying, fuel and landing pads are
  genre conventions. Nothing here copies a specific game: no towed cargo on a
  line, no planets to pick from, no score multipliers on pads; the vents,
  Miners, the Static's growths and the two Stages are original.
