# Cabinet 2: GROUND FAULT, the maze chase

The design that issue #233 builds. It replaces HEADLONG, the top-down driver
([retired/2-driver.md](retired/2-driver.md)). After the playtest on #223 the
user wrote "i dont know what we're supposed to be doing here. Rework with a
new idea", and picked a **maze chase**: clear a maze while hunters chase
you, with a power item that turns the tables for a few seconds.

Terms are from [GLOSSARY.md](../../GLOSSARY.md), and the settled design is in
[DESIGN.md](../DESIGN.md). "As in Cabinet 1" means the
[Cabinet 1](1-side-shooter.md) rule applies unchanged. The user can override
anything here by commenting on #233.

**Marquee name.** **GROUND FAULT**, picked by the PM on #233 from the three
proposals in [Marquee name](#marquee-name). This doc also calls it "the maze
chase", and code and tuning use the genre name `maze`, as the other
Cabinets use theirs.

**Where things live.**

- Keys starting `maze.` go in `assets/tuning.ron`. The proposed section is
  at the end of this doc.
- The code goes in `src/cabinets/maze/`.
- The mazes go in `assets/stages/maze-1.ron` and `maze-2.ron`, three to a
  Stage, plus `maze-gallery.ron`.
- Sprite sizes are given here so the sprite files can match them. The sizes
  live in the sprite files, not in tuning.

## The one-line pitch

**Put out every Node in the station before the Static's hunters catch you.
Throw a Breaker and, for a few seconds, they run from you.**

## The five-second test

The issue's bar is that a player knows what to do within 5 seconds without
reading anything. The first maze is built to pass it:

1. The Hero stands at the bottom of the maze, facing a straight corridor
   lined with Nodes. Nothing moves until the first press.
2. The first press runs the Hero up the corridor. Each Node it passes
   goes out with a click, and the big counter in the strip under the maze
   ticks down: **NODES 100, 99, 98**. Clearing them is the goal, and the
   goal is on screen.
3. A hunter sits visibly in its Coil at the top of the maze, and steps out
   3 s after the first press. It is Volt, the colour that kills in every
   Cabinet, so the player runs from it.
4. A Breaker glows beside the first corridor. Running over it lights the
   station up, the hunter turns grey and flees, and touching it scores. One
   use teaches the turn of the tables.

Nothing in that list needs a button but Move. The A/B verb (Slam) only
appears in the second maze, once shutters do.

## Why it's fun (the rules behind every number)

1. **The Hero outruns any walking hunter, but not two.** No hunter ever
   walks faster than 54 px/s, 90% of the Hero's base 60, whatever the
   speed-ups (see [the cap](#the-speed-cap)). Warden's charge is the one
   exception, and it only goes in a straight line, so turning a corner
   beats it. Danger comes from being cut off, doubling back or running into
   a dead end, so the skill is routing, not reflexes.
2. **Each hunter has one rule the player can read.** Hob follows your
   trail. Warden charges down straight lines. Latch shuts doors behind
   itself. Skulk comes out of the ducts. Each is introduced alone, and each
   rule can be beaten once it's understood.
3. **The Breaker turns the tables, briefly.** A few seconds of chasing the
   chasers is the payoff for luring them close first. Using a Breaker early
   to escape is safe; using it late, with the hunters bunched, scores big.
4. **The station changes the maze.** Shutters close (by the Hero's Slam,
   behind Latch, or on the station's lockdown cycle), flaps only open one
   way, and ducts carry the Hero (and Skulk) across the maze. This is the
   twist on the genre, and it fits the story: the Hero is in a sealed
   station whose doors still work.
5. **Everything is announced.** A hunter leaving the Coil steps into its
   doorway first. Warden's eye flares before it charges. A grille rattles
   before Skulk climbs out. Lockdown shutters blink before they swap. The
   surge's last 1.5 s flicker the hunters back to Volt.
6. **Teach, test, twist,** as in Cabinet 1: each maze adds one idea, and the
   last maze of each Stage combines them.
7. **A lost life dents.** Nodes the Hero put out stay out. The Hero goes back
   to the maze's start, and the hunters go back to the Coil.

**What it isn't.** The genre's conventions are a maze of dots to clear, a
pen the hunters leave, hunters that chase, and a power item that makes them
flee. Some features belong to specific maze games and are left out on
purpose: a mouth that eats, a wraparound tunnel at the sides, bonus fruit,
four hunters on a shared scatter-and-chase timer, painting the floor, and
any existing maze's layout. Our hunters each have their own rule, the
station's doors are the twist, and the mazes are our own station decks.

## Premise

> The Wren follows the swarm up the shaft and out over the plain at dusk.
> The swarm is pouring into the **Sink**, a crater the Static has eaten
> into the plain, and over its lip stands **Sinkhead**, the station the
> Static built to work it: sealed, humming, its decks full of the swarm
> settled into **Nodes**, specks of the Static that feed its machines. A bolt
> clips the Wren. It comes down skidding toward the lip; the Hero is thrown
> clear at Sinkhead's hatch, and the Wren goes over the edge. The Hero goes in
> on foot to put the station out, deck by deck. Stage 1 clears the
> **Pumphall**, the upper decks. Stage 2 goes down into the **Sumps**, the
> tanks that hang over the Sink. When the last Node goes out, Sinkhead shorts
> out, and the Sump floor gives way into the Sink.

The Hero is on foot from here to the end of the Run. Cabinet 3 still starts
on the Sink's shaft floor beside a burning wreck; the wreck is now the Wren.

### 1 → 2 (rewritten)

Cabinet 1 ends at the mouth of the vertical shaft. The opening is kept from
HEADLONG's Transition (now `src/screens/transition/shaft.rs`), so the camera
work can be reused:

1. The Wren banks up the shaft, still side-on, and bursts out of the top.
2. As it levels out over the plain, the camera tilts 90° from side-on to
   overhead.
3. A Static bolt clips its wing. It belly-lands and skids across the plain
   toward the Sink's lip, where Sinkhead's roof stands, throwing sparks.
4. At the lip the Hero tumbles out and rolls to a stop by the station's
   hatch. The Wren slides on over the edge and drops out of sight; a glow
   and smoke rise from below.
5. The Hero gets up and runs to the hatch, which opens. The palette
   recolours and the marquee shows.
6. The roof plates slide away from the overhead view, revealing maze 1-1
   below, and the Transition ends on Stage 1's first frame, with the Hero
   standing at the maze's start.

The tilt and the recolour stay; the vehicle swap goes. The Hero runs as the
maze's Hero sprite (`c2_hero`), seen from above.

### 2 → 3 (rewritten)

Stage 2 ends when the last Node of maze 2-3, the Sump floor, goes out.

1. The station shorts out: the walls flash, the lights die, and Volt
   cracks run across the floor from the Coil to the Hero.
2. The floor gives way under the Hero, and the camera tilts back from
   overhead to side-on, which mirrors 1 → 2. The broken Sump hangs over
   the Sink.
3. The Hero drops through, slides down the Sink's spoil wall and lands on
   foot on the shaft floor, beside the Wren, burning on its back.

The landing spot and the wreck's spot are UNDERFIELD's Field 1-1, as now, so
Cabinet 3 opens without a cut. The wreck sprite becomes the Wren's
(`c3_wreck_wren`, replacing `c3_wreck_kestrel`), and the Kestrel no longer
appears anywhere.

## Screen

- The screen is 320×240. The shared HUD strip takes the top 12 px, as in
  every Cabinet.
- **The maze is 26 × 18 tiles of 12 px**: x ∈ [−156, 156], y ∈ [−108, 108].
  The whole maze is on screen at once and the camera never moves, so the
  player can see every Node, hunter and Breaker.
- **The maze strip** is the 12 px band under it (y ∈ [−120, −108]):
  - the maze's number and name at the left ("1-2 VALVE DECK");
  - the Node counter in the middle, in Foam, the brightest thing in the
    strip ("NODES 087"; the name beside it is Steel). Under 20 it turns
    Volt and pulses. It isn't drawn larger: the font is 7 px tall, so
    doubled it wouldn't fit the 12 px strip;
  - the Slam pips at the right (Ember, dark when spent), then the surge bar
    while a surge runs (an Ember bar emptying over its length).
- The shared HUD strip shows the score, the Stage, the Power-ups (F, L and
  S) and lives, as everywhere.

## Palette

Cabinet 2 keeps its palette (`PALETTES[1]`), as HEADLONG did, so the
Transitions' recolour step and the shared art keep working. The roles are
new:

| # | Name | Hex | Used for |
|---|---|---|---|
| 1 | Dusk | `#140019` | the floor, the backdrop, shadows |
| 2 | Plum | `#3A1F4F` | the bulkheads (walls), shading |
| 3 | Steel | `#5A6E8C` | the bulkheads' lit edges and rivets, shutters, grilles, flaps, grounded hunters |
| 4 | Orchid | `#FF66CC` | the Hero's visor and trim, Power-up rims, the Coil's door |
| 5 | Foam | `#F4F4F0` | the Hero's suit, hunters' eyes and outline, text |
| 6 | Ember | `#FFB43C` | Breakers, the surge (lit edges glow Ember), Slam pips, lockdown warning lights |
| 7 | Volt | `#C8FF3C` | **the Static only**: Nodes, hunters, the cracks of 2 → 3 |
| 8 | Clay | `#8C5A3C` | rust and grime on the Sumps' bulkheads (Stage 2), the flaps' arrows |

- **Anything Volt is the Static.** A Volt speck is a Node to put out; a Volt
  shape that moves is a hunter, and touching it costs a life. A hunter
  turned Steel is grounded, and touching it scores.
- **Ember is power:** the Breakers, the surge, and the doors' warning
  lights.

## Controls

| Input | The maze chase |
|---|---|
| Move | run; the Hero keeps running until a wall, and turns at the next opening |
| A (Space, Z) | **Slam**: shut the shutter just behind the Hero |
| B (`;`, X) | Slam (the same as A) |
| A+B together | one Slam (no combo here; in STATIC TIDE it is the Undertow) |
| Start | pause |

There is one verb besides running, and both buttons do it, so a player who
presses anything finds it. A separate B verb was considered and dropped: the
five-second bar wants as little to learn as possible, and the maze's twist
is in the station, not in the Hero's kit.

## The Hero on foot

The same pilot, seen from above: a 12×12 sprite (`c2_hero`), a Foam suit
with an Orchid visor, facing the way it runs.

| Property | Value | Key |
|---|---|---|
| Run speed | 60 px/s (5 tiles a second) | `maze.hero.speed: 60.0` |
| Turn buffer | a perpendicular press is held 0.25 s and taken at the next tile centre where that way is open | `turn_buffer_seconds: 0.25` |
| Corner grace | a turn pressed up to 3 px past a tile centre snaps back and turns | `corner_grace: 3.0` |
| Hitbox | 6×6, centred | `hitbox: (6.0, 6.0)` |
| Hit-stop on losing a life | 0.15 s | `hit_stop_seconds: 0.15` |
| Respawn | at the maze's start, 1.0 s after the hit | `respawn_delay_seconds: 1.0` |

- **Movement is on the grid.** The Hero runs along tile centres, one axis at
  a time. It keeps running in the last direction pressed until a wall, a
  closed shutter or a flap against it stops it. Reversing is instant.
- **Before the first press of each maze, and after a respawn,** the Hero
  stands still at the start, the hunters' release clocks don't run, and
  Warden stands still on its beat. Nothing moves until the first press.
- A Node is put out when the Hero's centre reaches its tile's centre.

## The maze

### Tiles

A maze is a 26 × 18 grid of characters in the Stage file:

| Char | Tile | Behaviour |
|---|---|---|
| `#` | bulkhead | wall; nothing passes |
| `.` | Node | floor with a Node on it |
| ` ` | floor | bare floor |
| `S` | start | bare floor; where the Hero starts and respawns (the Restart Point) |
| `o` | Breaker | floor with a Breaker on it |
| `P` | capsule spot | bare floor; where the maze's Power-up capsule appears |
| `C` | Coil | the hunters' room; hunters only |
| `=` | Coil door | the Coil's doorway; hunters only, and only on the way out |
| `D` | shutter | floor in a door frame; the Hero can Slam it shut |
| `a` `b` | lockdown shutter | a shutter on the station's lockdown cycle (group a or b) |
| `^` `v` `<` `>` | flap | floor that can only be entered moving the way the arrow points |
| `1`–`9` | grille | a duct's end (see [Ducts](#ducts)) |

A Node sits on every `.`; shutters, flaps, grilles, the start and the
capsule spot carry none. The count of `.` tiles is the maze's Node count.

### Shutters and Slam

A shutter is a door frame on a corridor tile: Steel posts either side and a
Steel leaf that drops across the corridor. A closed shutter is a wall to
the Hero and to hunters.

- **Slam (A or B)** shuts the nearest open shutter the Hero passed through
  within its last 3 tiles of travel (`maze.slam.reach_tiles: 3`). It stays
  shut for 4.0 s (`shut_seconds: 4.0`), blinks Ember for its last 0.5 s and
  opens.
- The Hero has 3 Slams per maze (`slams_per_maze: 3`), shown as pips. They
  refill at each new maze, not on a lost life.
- A Slam with no shutter in reach does nothing and costs nothing: a dull
  click and no pip spent. A Slam can't shut lockdown shutters.
- A hunter on the shutter's tile when it shuts is pushed back to the tile it
  came from, and chooses again.
- A Slam never shuts the shutter the Hero is standing on; it takes the next
  one back within reach, or does nothing.

Slam is how the Hero breaks a chase: run through a door, Slam it, and the
hunter behind must go round.

### Lockdown

From maze 2-2, some shutters are on the station's **lockdown cycle**. At any
moment one group (`a` or `b`) is shut and the other open. Every 9.0 s
(`maze.lockdown.period_seconds: 9.0`, per maze in the Stage file) they swap.
For 1.0 s before a swap (`warn_seconds: 1.0`), every lockdown shutter's lamp
blinks Ember and a klaxon sounds. **A shutter never closes on the Hero:**
if the Hero is on its tile at the swap, that shutter waits and shuts the
moment the Hero leaves the tile. A hunter on a closing shutter's tile is
pushed back to the tile it came from. Hunters route with the shutters as
they are. The same rule holds for a shutter Latch shuts behind it.

### Flaps

A flap is a one-way grate (Steel, with a Clay arrow): it can only be entered
moving the way its arrow points, by the Hero and hunters alike. Flaps make
short cuts that can't be used to come back, and they let a Hero shake off a
hunter that would have to go the long way round. From maze 1-3.

### Ducts

From Stage 2, a maze can have **ducts**: pairs of floor grilles listed in the
Stage file as `ducts: [(from: 1, to: 2)]`.

- For the Hero a duct is one-way: running into the `from` grille, the Hero
  drops in, crawls for 0.6 s unseen and unhurt (`maze.duct.crawl_seconds:
  0.6`), and steps out of the `to` grille in its open direction.
- Skulk uses every grille, both ways. No other hunter uses ducts.

## The Coil and the hunters

The **Coil** is the hunters' room, an Orchid-doored cell somewhere in each
maze. Hunters start in it and step out on their own release clocks (seconds
after the Hero's first move, from the Stage file). Warden is the exception:
it starts on the first tile of its beat (see Warden below), and Skulk starts
in the ducts. Before stepping out, a
hunter stands in the doorway for 0.5 s (`maze.hunters.door_seconds`). The
Hero can't enter the Coil.

Hunters are the Static's machines: low, round-backed crawlers, Volt veins
over a Dusk body, a 1 px Foam outline and Foam eyes, 12×12. Each has its own
shape so they can be told apart without colour.

**Rules every hunter keeps:**

- It moves along tile centres and chooses a direction at each centre.
- It never reverses, except at a dead end, when a shutter shuts in its face,
  or when a surge starts or ends.
- Closed shutters are walls, flaps only go one way, and the Coil door only
  lets it out.
- "Shortest path" means through the maze as it is now (shutters included),
  with ties broken up, left, down, right.
- When a maze is down to its last 20 Nodes (`maze.hunters.last_nodes: 20`),
  every hunter moves 10% faster (`last_nodes_factor: 1.1`) and its outline
  flickers. The end of a maze is always the tensest part.
- The Stage file scales every hunter's speed per maze (`speed_factor`).

### The speed cap

A hunter's walking speed is its base speed × the maze's `speed_factor` ×
the last-20-Nodes factor, **capped at 54 px/s** (`maze.hunters.max_speed:
54.0`), 90% of the Hero's base speed. So in Stage 2's last mazes, Hob's
50 × 1.1 × 1.1 = 60.5 is held at 54, and the Hero still pulls away in a
straight corridor. Only Warden's charge (96 px/s) and the earth spark's
run home go faster, and neither turns to follow the Hero. The speed-ups
still matter: they close the gap between the hunters, so the end of a maze
has less room to breathe. A test holds the cap below the Hero's base speed,
and the Stage checks assert that every hunter's walking speed in every
maze, with every speed-up, comes out at or under it.

| Hunter | Its rule | Speed | First seen |
|---|---|---|---|
| **Hob** | follows the Hero's trail | 50 px/s | 1-1 |
| **Warden** | patrols a beat and charges down straight lines | 45, charging 96 | 1-2 |
| **Latch** | chases slowly and shuts every shutter it passes | 46 | 1-3 |
| **Skulk** | rides the ducts and comes up near the Hero | 50 | 2-1 |

**Hob: the tracker.** Every tile the Hero enters is marked with the time.
At each tile centre, Hob takes the open neighbour with the newest mark, if
that mark is under 8 s old (`hob.scent_seconds: 8.0`). Otherwise it takes the
step that shortens its path to the Hero. So while the trail is fresh, Hob
follows the exact route the Hero ran, detours and all; when the Hero gets
well ahead, Hob cuts across. Running in a circle brings Hob round behind
you; doubling back runs into it.

**Warden: the charger.** It walks its **beat**, a loop of tiles from the
Stage file, at 45 px/s. When the Hero is in a straight, clear line from it
along a row or column, within 10 tiles (`warden.sight_tiles: 10`), it stops,
its eye flares Foam for 0.4 s (`warden.warn_seconds: 0.4`), and it charges
along that line at 96 px/s (`warden.charge_speed: 96.0`) until it hits a wall
or a closed shutter. It never turns while charging. It stands dazed for 0.6 s
(`warden.daze_seconds: 0.6`), then walks back to its beat by the shortest
path, and can charge again on the way. Turning a corner beats it; lingering
in its line doesn't.

- **At the start of a maze and after a lost life,** Warden stands on the
  first tile of its beat until the Hero's first move. Then it walks, but it
  doesn't charge for its first 3.0 s (`warden.start_grace_seconds: 3.0`),
  the same 3 s the Stage checks give every hunter.
- **Its beat never sees the start.** The Stage checks assert that no tile of
  a Warden's beat has a clear straight line to the start within
  `sight_tiles`, and that the beat is at least 3 s of walking from the start
  by path. So Warden can't reach the start in the first 3 s even when the
  grace ends.
- **Earthed,** its spark runs to the Coil like any hunter's; it forms again
  there and walks back to its beat by the shortest path.

**Latch: the door shutter.** It chases by the shortest path at 46 px/s,
the slowest hunter. Every shutter it walks through (not lockdown shutters)
shuts behind it for 4.0 s (`latch.shut_seconds: 4.0`), so it leaves a trail
of closed doors that cut off the Hero's routes. Its threat is the maze it
leaves behind it, not its speed.

**Skulk: the duct rider** (Stage 2). It starts in the ducts, unseen, and
can't hurt or be hurt there. Every 7.0 s (`skulk.surface_seconds: 7.0`) it
chooses the grille nearest the Hero by path, but at least 4 tiles away
(`skulk.min_tiles: 4`). That grille rattles Volt for 1.0 s
(`skulk.warn_seconds: 1.0`), then Skulk climbs out and chases by the
shortest path at 50 px/s for 6.0 s (`skulk.hunt_seconds: 6.0`). Then it heads
to the nearest grille and drops back in. Maze 2-1 releases it from the ducts
instead of the Coil.

## Breakers (the turn of the tables)

A **Breaker** is an Ember lever box on the floor. Running over it throws it,
for 50 points, and starts a **surge**:

- The station lights up: the bulkheads' lit edges glow Ember.
- Every hunter out of the Coil and out of the ducts is **grounded** for the
  surge's length: its Volt veins go Steel, it reverses at once, slows to
  30 px/s (`maze.surge.grounded_speed: 30.0`), and at each tile centre takes
  the step that lengthens its path from the Hero. Warden doesn't charge.
- For its last 1.5 s (`maze.surge.warn_seconds: 1.5`) the grounded hunters'
  veins flicker back to Volt.
- **Touching a grounded hunter earths it.** It bursts (the kit's Blast), the
  game freezes for 0.1 s (`maze.surge.earth_freeze_seconds: 0.1`), and it
  scores 300 × its place in this surge's count: 300, 600, 900, 1,200 and
  on (`maze.score.earth: 300`). It becomes a Volt spark that runs back to the
  Coil along the shortest path at 150 px/s, forms again there after 2.0 s
  (`maze.surge.reform_seconds: 2.0`), and steps out un-grounded. An earthed
  Skulk goes back into the ducts instead.
- A second Breaker during a surge restarts its clock; the count carries on.
- A surge lasts 6.0 s in Stage 1 and 5.0 s in Stage 2 (`surge_seconds` in
  each maze's Stage file entry), plus the Long surge Power-up.
- Losing a life ends the surge.

Each maze has 2–3 Breakers. They don't come back after a lost life.

## Power-ups

The shared kit capsule (10×10, Orchid rim, Foam letter). Each maze has one:
it appears on the maze's `P` tile once half the maze's Nodes are out, stays
10.0 s (`maze.capsule.seconds: 10.0`), and blinks for its last 2.0 s. The
Hero takes it by running over it. Power-ups carry from Stage 1 to Stage 2 in
the Save and clear at the Cabinet Transition, as DESIGN.md says.

| Letter | Power-up | Effect | Max |
|---|---|---|---|
| F | Fleet | run speed +4 px/s | 2 (68 px/s) |
| L | Long surge | surge +1.5 s | 2 (+3.0 s) |
| S | Shield | absorbs the next touch by a hunter: the hunter is sent back to the Coil (or the ducts) as if earthed, for no score, and the Hero blinks for 1.0 s | 1 at a time |

Keys: `maze.power_ups.fleet_step: 4.0`, `fleet_max_steps: 2`,
`long_surge_step: 1.5`, `long_surge_max_steps: 2`, `shield_blink_seconds:
1.0`. A Power-up taken when it is already at its max scores 1,000.

Stage 1 places them in the order F, S, L; Stage 2 in the order S, L, F.

## Losing a life and clearing a maze

**Losing a life** (touching a hunter that isn't grounded):

1. Hit-stop, then the Hero bursts.
2. Every hunter goes back where it started: Hob and Latch to the Coil,
   Warden to the first tile of its beat, Skulk to the ducts. Any surge
   ends. Shutters open; the lockdown cycle carries on.
3. After 1.0 s the Hero stands at the maze's start and blinks for
   `kit.invulnerable_seconds`. Nothing moves until the Hero's first move;
   then the release clocks and Warden's grace start again.
4. Nodes put out stay out. Breakers thrown stay thrown. Slams spent stay
   spent. A capsule on the floor stays.

The last life lost is Game Over, as in Cabinet 1. The maze's start is its
only Restart Point, so no Restart Point is more than one maze back.

**Clearing a maze** (the last Node goes out):

1. The hunters freeze and fizzle out. The bulkheads flash Foam three times
   over 1.2 s (`maze.clear.flash_seconds: 1.2`), and the clear bonus scores.
2. The view wipes down to the next deck over 0.8 s (`maze.clear.wipe_seconds:
   0.8`), the next maze's number and name show in the strip, and the Hero
   stands at its start.
3. The third maze's clear is the Stage clear (`StageCleared`). Stage 1's
   leads to the Stage Card; Stage 2's leads into the 2 → 3 Transition.

## Stage 1: The Pumphall

The upper decks: lit, clean Steel-edged bulkheads. Each maze adds one idea.

| Maze | Name | Hunters (release s) | New | Nodes | Breakers | Capsule | Speed factor | Est. time |
|---|---|---|---|---|---|---|---|---|
| 1-1 | INTAKE | Hob (3) | the goal, running, a Breaker | ~100 | 2 | F | 1.0 | 0:32 |
| 1-2 | VALVE DECK | Hob (3), Warden (beat; moves at the first press, charges from 3 s) | shutters and Slam; Warden | ~130 | 3 | S | 1.0 | 0:40 |
| 1-3 | PUMP GALLERY | Hob (3), Warden (beat), Latch (8) | flaps; Latch | ~150 | 3 | L | 1.05 | 0:46 |

With 4 s a maze for the clear and the wipe, Stage 1 is about 2:10.

**How each maze teaches by layout:**

- **1-1 INTAKE.** The start is at the bottom middle, facing a straight run of
  Nodes up to a cross corridor. The Coil is at the top middle with Hob
  visible inside. The first Breaker lies on the route itself: on the cross
  corridor at the top of the first run, one turn from the Coil's door, so a
  Hero who follows the Nodes runs over it just as Hob comes out (the Stages
  slice times Hob's release to the run). The second is in the far corner. Loops are short (3–5 tiles a
  side), so turning comes up at once. No shutters, flaps or ducts.
- **1-2 VALVE DECK.** The first shutter is between the start and the first
  junction, so the Hero runs through a door frame in its first second.
  Warden's beat runs along a long straight in plain view of the start, but
  never in line with it, so its first charge is seen before it matters.
  (Its beat is the top-left loop, along row 5, 14 tiles from the start.)
- **1-3 PUMP GALLERY.** Two flaps lead out of the start area, so the first
  short cut is one the Hero is already using; the way back in is from
  above. Latch's Coil door faces a run of three shutters, so its doors are
  seen closing. Warden walks the top-right loop.

## Stage 2: The Sumps

The tanks under the station, hanging over the Sink: Plum bulkheads streaked
with Clay rust, dimmer light, and a surge that is a second shorter.

| Maze | Name | Hunters (release s) | New | Nodes | Breakers | Capsule | Speed factor | Est. time |
|---|---|---|---|---|---|---|---|---|
| 2-1 | SETTLING TANKS | Hob (3), Warden (beat), Skulk (ducts, 5) | ducts; Skulk | ~105 | 3 | S | 1.05 | 0:44 |
| 2-2 | BULKHEADS | Hob (3), Warden (beat), Latch (6) | the lockdown cycle | ~90 | 3 | L | 1.1 | 0:44 |
| 2-3 | SUMP FLOOR | all four (Hob 2, Latch 5, Skulk 6) | everything combined | ~115 | 2 | F | 1.1 | 0:50 |

With the clears, Stage 2 is about 2:17. Its mazes carry fewer Nodes than
Stage 1's: with three or four sped-up hunters, each Node costs more running
round them (see "Decisions in #248").

- **2-1 SETTLING TANKS.** The start is next to a duct's `from` grille whose
  `to` grille is in plain view, so the first crawl is a short, visible one.
  A second duct runs under the middle tank; Skulk uses all four grilles.
- **2-2 BULKHEADS.** The first lockdown swap happens 4 s after the first
  move, in sight of the start, before any hunter is out. The second
  lockdown pair stands either side of the Coil; Latch's doors are on row 4,
  by its Coil door.
- **2-3 SUMP FLOOR.** Faint Volt cracks spread across the floor as the Node
  count falls (looks only), setting up the 2 → 3 Transition. Only two
  Breakers: the last maze asks the player to run more and turn less. A
  flap into row 4, a lockdown pair on the long verticals, Latch's doors on
  the bottom corridor and two ducts put every station feature in one maze.

## Stage files

`assets/stages/maze-1.ron` and `maze-2.ron` each hold three mazes, in order:

```ron
(
    mazes: [
        (
            name: "INTAKE",
            grid: [
                "##########################",
                // ... 18 rows of 26 characters
            ],
            hunters: [(kind: "hob", release_seconds: 3.0)],
            beats: {},                         // Warden: a loop of (col, row)
            ducts: [],                         // [(from: 1, to: 2)]
            lockdown_seconds: None,            // Some(9.0) from 2-2
            surge_seconds: 6.0,
            speed_factor: 1.0,
            capsule: "F",
        ),
    ],
)
```

`maze-gallery.ron` is one maze with one of each hunter released at once, a
shutter, a lockdown pair, a flap and a duct, shown with `?debug&gallery` and
screenshot by `scripts/gallery-web.sh 2`.

**Stage tests** (`maze/stage_checks.rs`) hold the Stages to this doc:

- Every grid is 26 × 18, walled all round, with one start, one capsule spot,
  one Coil with a door, and only the characters in [Tiles](#tiles).
- **Nothing is cut off.** With every shutter open, and again with each
  lockdown group shut, every Node, Breaker and the capsule spot can be
  reached from the start, and the start can be reached from every floor
  tile (so no flap traps the Hero).
- Every Warden beat is a closed loop of floor tiles; every duct pairs two
  grilles that exist.
- **Length.** A greedy tour from the start, always to the nearest Node by
  path, at the Hero's speed, divided by `maze.stage.reference_efficiency`
  (0.8 for Stage 1 and 0.6 for Stage 2, for detours round hunters), plus
  4 s per maze
  (`maze.stage.per_maze_seconds`), gives each Stage
  between 120 and 150 s (`maze.stage.min_seconds`, `max_seconds`).
- No hunter can reach the start in under 3 s of the first move: by path
  from its Coil door (after its release clock) or from its beat at its
  capped speed.
- **Warden never sees the start:** no tile of a beat has a clear straight
  line to the start within `warden.sight_tiles`.
- **The speed cap holds:** every hunter's walking speed, with the maze's
  `speed_factor` and the last-20-Nodes factor, is at or under
  `maze.hunters.max_speed`, which is below the Hero's base speed.
- The Node counts are within 10% of the tables above; the Breakers,
  capsules and their letters match exactly.
- The autopilot clears both Stages without losing a life.

## Scoring

| Event | Points | Key |
|---|---|---|
| Node | 10 | `maze.score.node: 10` |
| Breaker | 50 | `breaker: 50` |
| Earthing a grounded hunter | 300 × its place in the surge (300, 600, 900, 1,200, and on while Breakers chain) | `earth: 300` |
| Maze clear | 2,000 | `maze_clear: 2000` |
| Power-up taken at its max | 1,000 | `maxed_power_up: 1000` |
| Stage clear | 3,000 | `stage_clear: 3000` |
| No-miss bonus (the Stage without losing a life) | 5,000 | `no_miss: 5000` |

A perfect Stage 1 is about 27,000: Nodes 3,800, Breakers 400, the clears
6,000 and 3,000, no-miss 5,000, and about 8,700 from earthing every hunter
on every surge. Stage 2 has more hunters per maze and comes to about 35,000
at most (Nodes 4,000, Breakers 400, earthing 16,800, the bonuses 14,000),
less in play because Skulk is often in the ducts when a surge starts. That
keeps the third extra life (120,000) around the end of Cabinet 2 for a
perfect player, as before. Those figures earth each hunter once per
Breaker. A re-formed hunter steps out un-grounded, so it can only be
earthed again in the same surge if another Breaker grounds it again, and
the count carries on: chaining a maze's Breakers (2–3 a maze) can push the
places past four. Slice D's balance figure counts that chain, and the
24,000–36,000 band is checked against it before it is enforced. The balance test first **reports** the perfect
total of each Stage from the Stage files and tuning; the 24,000–36,000 band
becomes a hard check once the Stages are tuned.

From slice D's Stage files (`cargo test balance_figure -- --nocapture`):
a perfect Stage 1 is **27,010** earthing each hunter once a Breaker, and
**39,010** chaining every maze's Breakers into one surge; Stage 2 is
**35,090** and **56,090**. Earthing once a Breaker sits inside the band;
the full chain overshoots it, because the places keep climbing (a fourth
hunter on a third chained Breaker is the twelfth place, 3,600 points). The
chain needs every hunter out of the Coil and the ducts and grounded on
every Breaker, so play comes in well under it; whether to cap the places
is left for the tuning pass.

## Art

The sprites are generated by `scripts/art/c2_maze_*.py`, seeded, with sheet
entries in `PALETTES[1]`. A test (`maze_sprites_keep_their_sizes_and_palette_rules`)
holds them to the sizes below and the palette rules: Volt only on the Static
(Nodes, hunters, cracks), Ember only on power (Breakers, surge, Slam and
lockdown lamps), Clay only on the Sumps' rust and the flaps' arrows.

| Sprite | Size | Frames |
|---|---|---|
| `c2_hero` | 12×12 | 4 facings × (stand, run A, run B); 1 hit; 1 crawl into a grille |
| `c2_hob` | 12×12 | 4 facings × 2 walk; a snout down to the floor (it follows a trail) |
| `c2_warden` | 12×12 | 4 facings × 2 walk; 1 eye flare; 4 facings charging; 1 dazed |
| `c2_latch` | 12×12 | 4 facings × 2 walk; a hooked arm that it pulls doors with |
| `c2_skulk` | 12×12 | 4 facings × 2 walk; 3 climbing out of a grille |
| `c2_grounded` | 12×12 | per hunter: 2 walk grounded (Steel veins), 1 flicker (Volt veins) |
| `c2_earth_spark` | 6×6 | 3, the earthed hunter running home |
| `c2_node` | 4×4 on a 12×12 tile | 2 glow; 3 going out |
| `c2_breaker` | 10×10 | 0 armed (lamp pulsing), 1 thrown |
| `c2_bulkhead` | 12×12 | autotiled by neighbours (16 masks), Stage 1 and Stage 2 (rusted) sets, plus a surge-lit set |
| `c2_floor` | 12×12 | 2 variants a Stage (deck plate, Sump grating) |
| `c2_shutter` | 12×12 | open, closing ×2, shut; across and along; lamp off/Ember |
| `c2_flap` | 12×12 | per arrow; 2 swinging |
| `c2_grille` | 12×12 | 0 still, 1–2 rattling |
| `c2_coil` | 12×12 | the floor, the door (Orchid), 2 hum |
| `c2_crack` | 12×12 | 4 spreading (2-3 and 2 → 3) |
| `c2_strip_pips` | 6×7 | the Slam pip: full, spent |
| `c2_sinkhead` | 96×64 | the station's roof from above, for 1 → 2: shut, plates sliding ×2, open |
| `c3_wreck_wren` | 64×26 | the Wren on its back on the shaft floor, 2 frames, replacing `c3_wreck_kestrel` |

Each sprite file's header gives its frame order. Calls made while drawing
them (slice F1):

- Facings run N, E, S, W everywhere, the same order as the bulkhead masks'
  bits. Movers are drawn facing north and turned for the rest.
- A grounded hunter's outline turns Steel as well as its veins, with only
  its eyes left Foam, so it reads as harmless at a glance. Its frames face
  north; the engine turns them to the way it flees.
- A grille rattling as Skulk comes up flecks Volt (it is the Static
  coming), but the Coil hums in Steel and Plum: the room is not the Static
  itself. Sinkhead's roof uses no Volt or Clay, and is a background sprite.
- The bulkheads aren't marked background because the surge-lit set glows
  Ember. The floors are.
- `maze_sprites_keep_their_sizes_and_palette_rules` lives in
  `src/sprites/maze_art_tests.rs` until `src/cabinets/maze/` exists.

Power-ups use the shared `capsule`, and earthing, losing a life and the
2 → 3 floor use the shared `burst`. The Ending's Cabinet 2 vignette
([ending.md](../ending.md)) becomes the Hero in a maze corridor with a
grounded hunter fleeing.

## Sound and music

- **Stage 1 (`Pumphall`):** about 132 BPM, a brisk square-wave lead over a
  pumping bassline, bright and busy.
- **Stage 2 (`Sumps`):** about 126 BPM, minor, with dripping noise hits;
  `SumpsRun`, its thicker run-out, plays once maze 2-3 is down to its last
  30 Nodes (the run-out rule of every Cabinet's second Stage, keyed by Nodes
  here because a maze has no fixed end time).
- **The surge** ducks the Stage track and plays a short Ember loop that
  speeds up for its last 1.5 s.
- **Effects:**
  - The Hero: Node click (its pitch climbs one step for every tenth of the
    maze cleared, so the sound itself says how close the end is), Slam
    clang, the dull click of a Slam with nothing in reach, duct crawl.
  - Hunters: the Coil door's buzz, Warden's flare and charge whine, Latch's
    door clank, Skulk's grille rattle.
  - The station: lockdown klaxon, shutter thud, Breaker throw.
  - Earthing: a zap that rises with its place in the surge.
  - The rest: capsule appears, Power-up chirps (the kit's), Shield break,
    life lost, maze clear jingle, the Stage clear sting, and the short-out
    that opens 2 → 3.
- Repeated sounds (the Node click above all) obey
  `repeated_sounds_sit_under_the_music`.

### Who sends what

The sounds and songs live in `assets/audio/sfx.ron` and `music.ron`; the
cues and the stepped sounds' pickers in `src/audio/maze.rs`. Each sound is
one `PlaySfx(Sfx::…)` message, sent once, on the frame the thing happens.

| Sound | Sent by | When |
|---|---|---|
| `MazeMusic` (resource) | A | inserted when a maze Stage starts, removed when it ends; Cabinet 2 plays `Pumphall` or `Sumps` |
| `MazeMusic.run_out` | A | set every frame from `maze::run_out(stage, maze, mazes, nodes_left)`: `SumpsRun` for maze 2-3's last 30 Nodes |
| `NodeClick1`–`10` | A | a Node goes out: `maze::node_click(out, total)`, with `out` counting this Node |
| `MazeClear` | A | the last Node goes out, with the first Foam flash |
| `SlamClang` | C | a Slam shuts a shutter |
| `SlamDud` | C | a Slam with no shutter in reach |
| `DuctCrawl` | A | the Hero drops into a `from` grille |
| `CoilBuzz` | B | a hunter steps into the Coil door for its 0.5 s |
| `WardenFlare` | B | Warden stops and its eye flares (the 0.4 s warning) |
| `WardenCharge` | B | Warden starts its charge |
| `LatchClank` | B | a shutter shuts behind Latch |
| `GrilleRattle` | B | Skulk's grille starts its 1.0 s rattle |
| `Klaxon` | C | the lockdown warning starts, 1.0 s before a swap |
| `ShutterThud` | C | a lockdown shutter shuts (at the swap, or late when the Hero steps off it); not a Slam or Latch, which have their own |
| `BreakerThrow` | C | the Hero throws a Breaker (also a second one mid-surge) |
| `SurgeCue` (resource) | C | set every frame to `SurgeCue::of(seconds_left, maze.surge.warn_seconds)`: the loop, then the faster loop for the last 1.5 s; the Stage track ducks under it. The audio plugin clears it when the Stage ends; a lost life ends the surge, so it goes `Off` too |
| `Earth1`–`4` | C | a grounded hunter is earthed: `maze::earth_zap(place)`, the same place that scores 300 × place |
| `CapsuleAppear` | C | the capsule appears on `P` |
| `PowerUpSpeed`, `PowerUpSurge`, `PowerUpShield` | C | F, L and S taken; `Medal` instead when it is already at its max |
| `ShieldBreak` | C | the Shield absorbs a touch |
| `LifeLost` | nobody | the audio plugin plays it on the kit's `LifeLost` message |
| Stage clear sting | nobody | the Stage Card after Stage 1 plays `StageClear` already; the 2 → 3 Transition keeps its `BailOut` sting under the short-out |
| `ShortOut` | G2 | the 2 → 3 Transition's first frame, as the station shorts out |

## Attract Mode demo and Practice

- **Demo:** the autopilot plays maze 1-1 from the start for 20 s, through its
  first Breaker. On screen it lasts `attract_demo_seconds`, as every other
  Cabinet's demo does. A test runs it for the full 20 s without a lost life.
- **Autopilot:** it routes to the nearest Node by a path whose tile costs
  rise near a hunter (and on a Warden's line). Before it takes a route it
  plays the real hunters forward along it, and then checks that some way on
  from there keeps the Hero clear for a few seconds more. It heads for a
  Breaker when a hunter is within 5 tiles and the Breaker is nearer than
  the hunter, and chases grounded hunters within 6 tiles while the surge has
  2 s or more left. It Slams when a hunter follows within 3 tiles through a
  shutter. `?autopilot` and `scripts/stages-web.sh` use it too.
- **Practice:** unchanged. Practice starts maze 1-1 with fresh lives and no
  Power-ups.

## Saved state

Fleet, Long surge and the Shield, written when Stage 1 clears, as the other
Cabinets do.

## Building it

- The grid is plain data (`Maze`: tiles, Nodes, shutter states and a step
  function), so movement, the hunters' choices, the surge, the checks and
  the autopilot are unit-tested without Bevy. It is its own module, not
  UNDERFIELD's `Field`: the two grids have different rules (no digging here,
  doors and flaps there), and sharing would couple two Cabinets for little.
- **Behind a switch until ready.** Until slice H, Cabinet 2 ran the maze
  chase only when `maze.enabled` was true or the URL had `?maze`, and
  HEADLONG played otherwise. Slice H made it the only Cabinet 2, removed
  HEADLONG, and set the marquee name and the genre string "MAZE CHASE" in
  `CABINETS`. `?maze` is now ignored, like any unknown key.
- The kit pieces used: the HUD (and its `PowerUpReadout`), the capsule,
  `burst`, `HitStop`, `ImpactFreeze`, the Stage Card, `StageClock`
  (`progress` = Nodes out ÷ the Stage's Nodes), `StageCleared`, `LifeLost`
  and `ScoreGained`. There is no scroll; like UNDERFIELD, the maze ignores
  the kit's timeline.

## Marquee name

**GROUND FAULT**, the PM's pick on #233 (2026-12-11); the user can override
it there. The three proposals were:

- **GROUND FAULT** (recommended): the electrical fault that trips a
  breaker, which is the Cabinet's one trick: the Hero throws a Breaker and
  grounds the Static. Two words, like STATIC TIDE.
- **SINKHEAD**: the station's name. It's about place, like UNDERFIELD, and
  says where the Run has got to: the head of the Sink.
- **LOCKOUT**: the sealed station, its shutters and its lockdown, and the
  Hero shutting the hunters out. One hard word, like HIGHWIRE.

## The `tuning.ron` section

In `assets/tuning.ron` since #233 slice A.

```ron
maze: (
    enabled: false,
    debug_autopilot: false,
    enemy_gallery: false,
    tile: 12.0,
    hero: (speed: 60.0, turn_buffer_seconds: 0.25, corner_grace: 3.0,
           hitbox: (6.0, 6.0), hit_stop_seconds: 0.15,
           respawn_delay_seconds: 1.0),
    slam: (reach_tiles: 3, shut_seconds: 4.0, slams_per_maze: 3),
    lockdown: (warn_seconds: 1.0),
    duct: (crawl_seconds: 0.6),
    hunters: (door_seconds: 0.5, hitbox: (6.0, 6.0), last_nodes: 20,
              last_nodes_factor: 1.1, max_speed: 54.0),
    hob: (speed: 50.0, scent_seconds: 8.0),
    warden: (speed: 45.0, charge_speed: 96.0, sight_tiles: 10,
             warn_seconds: 0.4, daze_seconds: 0.6, start_grace_seconds: 3.0),
    latch: (speed: 46.0, shut_seconds: 4.0),
    skulk: (speed: 50.0, surface_seconds: 7.0, min_tiles: 4,
            warn_seconds: 1.0, hunt_seconds: 6.0),
    surge: (grounded_speed: 30.0, warn_seconds: 1.5, earth_freeze_seconds: 0.1,
            spark_speed: 150.0, reform_seconds: 2.0),
    capsule: (seconds: 10.0, blink_seconds: 2.0),
    power_ups: (fleet_step: 4.0, fleet_max_steps: 2, long_surge_step: 1.5,
                long_surge_max_steps: 2, shield_blink_seconds: 1.0),
    clear: (flash_seconds: 1.2, wipe_seconds: 0.8),
    stage: (reference_efficiency: (0.8, 0.6), per_maze_seconds: 4.0,
            min_seconds: 120.0, max_seconds: 150.0),
    score: (node: 10, breaker: 50, earth: 300, maze_clear: 2000,
            maxed_power_up: 1000, stage_clear: 3000, no_miss: 5000),
)
```

## Decisions and reasons

- **A sealed station, cleared deck by deck.** The issue's suggested twist
  fits the story: the swarm that Cabinet 1 chased up the shaft has settled
  somewhere, and the Hero puts it out. Sinkhead sits on the Sink's lip, so
  the way out of its lowest deck is the way into Cabinet 3.
- **The Hero loses the Wren at the lip, and the Wren is Cabinet 3's wreck.**
  The 1 → 2 crash is kept, but there is no car to swap into: the Hero goes
  on foot from Cabinet 2, and the Wren's fall into the Sink pays off when
  the Hero lands beside it in Field 1-1. Where Cabinet 3 starts doesn't
  move; only the wreck sprite changes.
- **Three mazes a Stage, each one screen.** One screen keeps every Node,
  hunter and Breaker in view, which the five-second bar needs. Three mazes
  of 30–46 s fill the 2–2.5 minute Stage with a fresh layout every 40 s
  or so, so no maze outstays its welcome.
- **The Hero keeps running.** It is the genre's feel, and it's what makes it
  different from UNDERFIELD next door, where the Hero stops, digs and plans.
  Here the player routes on the move.
- **Hunters wait for the first press.** A player who stops to look at the
  screen isn't punished for it, which is the point of the five-second bar.
- **Each hunter has its own rule, and no shared timer.** The genre's best-
  known hunters share a scatter-and-chase rhythm with personalities on top;
  ours each follow one readable rule of their own (trail, line of sight,
  doors, ducts), which keeps the Cabinet original and teachable one hunter
  at a time.
- **Doors are the twist; cave-ins aren't.** Cave-ins are UNDERFIELD's verb.
  Shutters, lockdown, flaps and ducts change the maze without stepping on
  Cabinet 3, and they make the station feel like a station.
- **One verb, on both buttons.** Slam turns the doors into the Hero's tool
  without a second thing to learn. B doing the same as A means no button
  press is wasted.
- **A Slam with nothing in reach costs nothing.** Wasting a limited resource
  on a mistimed press would punish players for experimenting with the only
  button.
- **Nodes stay out after a lost life.** A lost life costs time and position,
  not progress, as UNDERFIELD keeps its tunnels.
- **No wraparound tunnel.** Ducts do its job (a way across the maze) in a
  form that is ours, one-way, and tied to Skulk.
- **Last-20-Nodes speed-up.** Clearing the last few Nodes is where a maze
  could drag; hunters speeding up makes it the climax instead.
- **Same palette.** As with HEADLONG: the Transitions' recolour step and the
  shared art keep working, and Dusk and Plum suit a dark station.

### Decisions in slice A (#233)

- **The kit's timeline is the Stage's Nodes.** One unit per Node, with each
  maze's start a Restart Point where its Nodes begin, so the Stage clock's
  progress is Nodes out ÷ the Stage's Nodes, as "Building it" says, and the
  kit rewinds a lost life to the current maze's start. The mark waits half a
  Node short of the next maze until the flash (and wipe) are over, so the
  Stage clears when the last maze's flash ends, not on its last Node.
- **The wipe swaps the maze half way.** A Dusk curtain drops over the maze
  for the first half of `wipe_seconds` and lifts off the next one in the
  second, so the swap is never seen.
- **Out of a duct, the Hero keeps its heading** if that way is open, else
  takes the grille's first open side. So a crawl reads as one run that
  went under the floor.
- **A shutter shutting ahead of the Hero mid-step** sends it back to the
  centre it left, and it stops there, as at any closed shutter.
- **Lockdown group a starts shut and b open**; slice C runs the cycle.
- **Warden's beat is keyed by kind** in the Stage file: `beats:
  {"warden": [(col, row), ...]}`.
- **After a lost life the Hero is hidden for `respawn_delay_seconds`**, then
  stands at the start and blinks for `kit.invulnerable_seconds`, waiting for
  the first move.
- **Slice A draws flat colour blocks** in the palette roles above until F1's
  sprites land, and hunters only stand where they start (slice B moves
  them).


### Decisions in slice B (#233)

- **The hunters are plain data in one `Pack`** (`maze/hunters.rs`), as
  UNDERFIELD's enemies are: the kit's own contacts would despawn them on a
  lost life, and the rules want testing without Bevy. A touch is the
  hunters' hitbox overlapping the Hero's (both 6 × 6), sent to the kit as
  a `HeroStruck`. As in the kit, an invincible Hero (`?invincible`) and a
  demo's Hero are never touched, and nor is a Hero crawling through a duct.
- **Released, a hunter is in the Coil's doorway at once** and stands there
  for `door_seconds`. Hunters released together share the doorway.
- **Skulk first surfaces at its release time**, then `surface_seconds`
  after each time it drops back in. With no grille far enough from the
  Hero, it waits another `surface_seconds`.
- **With no way to the Hero at all** (doors shut round it), a hunter takes
  any open way on rather than stand, still never straight back unless it
  must.
- **Warden walks back to the nearest tile of its beat**, then round it. Its
  next beat tile may be behind it after a charge; the beat wins over the
  no-reversing rule.
- **A door Latch shuts while the Hero stands in it** shuts (with Latch's
  clank) the moment the Hero steps off, as lockdown shutters do.
- **The hunters vanish as a maze clears** (they "fizzle out" during the
  flash) and the next maze brings its own.
- **The clear's Foam flash is a plate over each bulkhead**, shown on the
  flash's beats, since the autotiled sprites can't be tinted brighter.

### Decisions in slice C (#233)

- **A Slam's reach is the Hero's last cells.** The station keeps the cells
  the Hero arrived in, and a Slam takes the nearest open door among the
  last `reach_tiles + 1` of them, skipping the cell the Hero's centre is
  nearest. A door the Hero still overlaps shuts the moment it is off it,
  as a lockdown shutter does; the clang sounds at the press.
- **With no pips left, a Slam is a dud:** it clicks as a Slam with nothing
  in reach does.
- **The lockdown clock runs while the maze runs:** from the first move,
  not during the wait to respawn, and it carries on across a lost life.
  An optional Stage key, `lockdown_first_seconds`, brings the first swap
  forward (2-2's swap 4 s in); later swaps come every `lockdown_seconds`.
- **The capsule is taken** when the Hero's centre is nearest its tile, and
  its clock runs only while the maze runs.
- **Earthing isn't capped at the fourth place.** A second Breaker keeps the
  count, so a fifth earthing in one surge scores 1,500; the zap tops out at
  its fourth pitch.
- **The surge bar sits between the Node counter and the Slam pips**, and
  is measured against the maze's surge length with Long surge.
- **A Slam before the first move clicks** (the dull click of a Slam with
  nothing in reach), so a player who tries A first hears it register.
  It doesn't click during the respawn wait or the clear.

### Decisions in slice C, part 2 (#233)

- **Grounding is a flag on the hunter**, alongside what it is doing, so
  Skulk keeps its hunt clock and Warden its beat. A Breaker grounds every
  hunter out in the maze (not in the Coil, its doorway or the ducts) and
  turns it round; a hunter that steps out later in the surge isn't
  grounded until another Breaker. Warden stops flaring, charging or
  reeling and walks. The surge's end turns the grounded ones round again.
- **Grounded hunters keep none of their own rules:** they only flee, at
  `grounded_speed`, so Warden doesn't charge, Hob doesn't track and Latch
  shuts no doors. Fleeing takes the open way (never straight back unless it
  must) whose next cell is furthest from the Hero by path, ties up, left,
  down, right.
- **The spark runs into the Coil** by the shortest way (`Mover::Spark`),
  re-forms on the first Coil tile it reaches for `reform_seconds`, then
  stands in the doorway for `door_seconds` (with the door's buzz) before it
  steps out, like a released hunter. Warden then walks back to its beat.
- **An earthed Skulk drops straight into the ducts** where it was touched,
  and surfaces again after `surface_seconds`.
- **The Shield sends home the hunter touching the Hero** as if earthed, for
  no score and no zap; the kit makes the Hero blink.
- **Earthing works on an invincible Hero and in the demo**, since it is the
  Hero scoring, not being hit.
- **The look.** Grounded hunters are drawn from `c2_grounded`, turned the
  way they flee, with the Volt flicker frame on alternate beats in the
  surge's last `warn_seconds`. Earthed ones are `c2_earth_spark`, also
  while they re-form in the Coil. The bulkheads swap to the surge-lit set
  for the surge. A shutter's lamp blinks Ember before a lockdown swap and
  for the last 0.5 s of a Slammed or Latch-shut door.

### Decisions in slice D (#233)

- **The mazes are coarse lattices of 12 px corridors** with 4–12 tile
  blocks between them: about 35% of the deck is floor, which is what the
  tables' Node counts allow. Each maze checks in at: 1-1 108 Nodes, 1-2
  137, 1-3 146, 2-1 127, 2-2 130, 2-3 132; at pace Stage 1 runs 141 s and
  Stage 2 143 s. (#248 later trimmed Stage 2; see "Decisions in #248".) Slice A's 1-1 is unchanged.
- **No dead ends by the Coil door and no long galleries.** Playing the
  Stages under the autopilot showed two traps, and the layouts avoid both:
  a dead-end stub where hunters step out of the Coil, and a long straight
  that Warden's beat looks down (row 4 of 2-3 is broken by a bulkhead so
  the beat can't see along it). 1-3's corridor beyond the `>` flap has a
  second way out, up to row 12, so a flap short cut isn't a trap by itself.
- **A beat never crosses a lockdown shutter**, so Warden can always walk
  it; the Stage checks hold that as well as the doc's beat rules.
- **The 3 s rule counts every hunter at the capped, sped-up speed**, after
  its release and doorway time (Skulk: its release, its rattle and the
  nearest grille it may surface at), with every shutter state.
- **The autopilot plays the real hunters forward.** Routes are planned by
  where each hunter could be (Hob along the Hero's own trail), and the best
  few are played out with the real `Pack` before one is taken. After a
  turn round it holds its line, so it never dithers. It doesn't go for the
  capsule. `?autopilot` uses it as before, and the Hero can still be
  touched (`?invincible` stops that, as `stages-web.sh` plays).
- **Stage 2 under the autopilot was reported, not yet held to "without
  losing a life"**, until #248 (below) brought it there. `cargo test
  stage_report -- --ignored --nocapture` prints both Stages' runs and every
  lost life. The play-throughs run the App on one thread, so they come out
  the same on every machine.

### Decisions in #248 (the autopilot through Stage 2)

- **The play-out looks past the route.** The real hunters, doors and
  lockdown are played along the route for 1.2 s as before. From there, a
  search tries every way on at each junction, playing the hunters as it
  goes, and the route stands only if one of those ways stays clear until
  8 s from now (or reaches a Breaker). Slice D's losses were all traps
  sprung 2–4 s after the Hero committed: a loop that Hob follows into
  while Skulk surfaces at its far end, and the like.
- **With no route clear, it runs the way that lasts longest** by that same
  search, from where the Hero is, rather than the goal that lasted
  longest. A turn round taken just past a centre (within the corner grace)
  presses the new way directly, so the Hero turns there instead of running
  back past the corner.
- **Warden walking its beat is where its beat takes it.** It never chases,
  so its danger is the beat's cells at the times it reaches them, not every
  cell it could walk to. Running along a Warden's line is a cost, not a
  ban, and the play-out (which runs Warden's sight, flare and charge)
  decides. That opened the Nodes on and under the beats, which the Hero
  used to circle the maze for a minute or more before taking.
- **Nodes the careful search won't vouch for are still tried.** When no
  Node passes the search's 3 s and way-out rules (a dead end, a column
  behind a lockdown shutter), the nearest two it can merely reach first
  are offered after the others, for the play-out to accept or turn down.
- **What it costs:** a frame of Stage 2 averages about 1.4 ms in a native
  test build, and 7 ms at worst; the demo's maze 1-1 stays under 3 ms.
- **Stage 2 is trimmed to its 2–2.5 minutes.** With the autopilot losing
  no lives, Stage 1 clears in 123–163 s at frame rates from 30 to 60 Hz,
  but Stage 2 took 169–197 s, against 143 s at pace. The pace's 0.8
  efficiency held for Stage 1 (it measured 0.8–1.0) but not for Stage 2,
  where three and four sped-up hunters cut it to about 0.6 in every maze.
  So the efficiency is per Stage now, (0.8, 0.6), which predicts the old
  Stage 2 at 187 s, as measured; and Stage 2 is trimmed, as DESIGN.md says
  (tighten, never speed up), by leaving whole corridors bare: 2-1's
  top-right loop, the left column under Warden's loop, row 10's middle and
  the column down to row 16 at x19; 2-2's top-right loop, the column
  under it at x24, row 10's right end and the outer lanes of the bottom
  corridor; 2-3's top-right loop,
  the stub above the Coil door, the column at x19 below row 11, and short
  runs at (5,5)–(5,6) and (1,8)–(1,10). Every corridor is still there to
  run round hunters by; the features each maze teaches keep their Nodes
  (2-1's crawl onto the bottom corridor and Warden's loop, 2-2's lockdown
  columns and Latch's row 4, 2-3's flap, lockdown columns and bottom
  doors). Tours went from 165 / 174 / 185 tiles to 120 / 119 / 137, and
  Nodes from 127 / 130 / 132 to 103 / 91 / 113, so Stage 2 runs 137 s at
  pace. Several bare corridors were where the last Nodes used to hold the
  Hero up longest (on Warden's beats and in its lines, by the Coil door).
- **What the autopilot takes now:** Stage 2 clears in 145–186 s at 30–60
  Hz (median about 160 s, against about 186 s before), still with no life
  lost. It plays safe, and the time it spends round hunters didn't shrink
  with the tours (about 25–30 s a maze), so it runs about 10 s over the
  2.5 minutes where the pace says 137 s. Taking more Nodes away buys less
  each time (2-3's x8 column was tried bare and came out no faster), so
  Stage 2 stops here; a player who spends Breakers to clear ground goes
  faster than the autopilot does.
- **The browser check's times are not the pace.** `stages.mjs` plays at
  `time_scale=8`, and a frame is capped at 0.25 game seconds, so in a slow
  headless browser the autopilot steers about four times a game second and
  overruns turnings. Replayed headlessly with 0.25 s frames, the same
  Stages take what the browser reports. Cabinet 2's clear times stay
  unchecked there, as before.

### Decisions in slice G3 (#233)

- **The demo is the Stage's own start.** Attract Mode's Cabinet 2 demo
  starts Stage 1, so it plays maze 1-1 from the start under the autopilot
  (`run_hero` hands the Hero to it whenever a `Demo` is on). A demo's Hero
  is never touched, so the test checks there was nothing to touch: over
  20 s no hunter out in the maze overlaps the Hero, Hob comes out, and the
  first Breaker is thrown. On screen it lasts `attract_demo_seconds` (10 s).
- **The demo names GROUND FAULT** on its marquee while the maze chase is
  behind its switch, as the Transitions do; the HUD's "DEMO HEADLONG"
  comes from `CABINETS` and changes with slice H.
- **The "DEMO  PRESS ANY BUTTON" line sits under the HUD** for the maze
  chase, over the maze's top row of bulkheads, instead of the bottom-right
  corner, where it would cover the strip's Node counter and Slam pips.
- **Practice needed no change:** a Practice Session starts at Stage 1 with
  fresh lives and no Power-ups, so it opens on maze 1-1 (a test holds it).

### Decisions in slice G1 (#233)

- **A file of its own until slice H.** GROUND FAULT's 1 → 2 is
  `src/screens/transition/sinkhead.rs`, played only with `?maze`; HEADLONG's
  stays in `salt.rs` until H deletes it. The shaft opening and the bolt
  they share moved into `shaft.rs`, so neither copy duplicates it.
- **The zoom lands on play's frame.** Maze 1-1 is drawn inside Sinkhead's
  roof by play's own `view::draw_maze`, at a quarter size, and the view
  scales up 4× round the station, so the last frame is the maze exactly
  where play draws it. Everything else fades over the last 0.6 s.
- **The captions sit under the station** (y −56 and −84), so they never
  cover the roof opening. They name GROUND FAULT / MAZE CHASE from
  `maze::MARQUEE` and `maze::GENRE` while `CABINETS` still names HEADLONG.
- **Sounds that outlive HEADLONG.** The bolt is `Lance`, the skid scrape
  `DigRubble`, and the crash below `ExplosionLarge`, not the driver's
  `ArcZap` or `RailScrape`, which slice H removes. 8 s in all, against
  HEADLONG's 7.5.

### Decisions in slice G2 (#233)

- **The side-on half is shared.** GROUND FAULT's 2 → 3 is
  `src/screens/transition/shortout.rs`, played only with `?maze`. Its
  side-on Sink (Field 1-1, the spoil walls, the Hero's slide and landing)
  is `flip.rs`'s, through `spawn_sink`, `stand_sink` and `down_the_wall`,
  on the same tilt, drop and landing times, so slice H deletes only
  flip's road half.
- **It starts where play left the Hero.** `maze::HeroLastSeen` records
  the Hero's spot each frame of a maze Stage; the cracks run from the
  Coil's door to that tile by the maze's corridors (the hunters' shortest
  path), and the floor gives way there. With no Stage played (a debug
  jump or a test) it starts from maze 2-3's start.
- **The flash is the clear's own Foam plates** (`FlashPlate`), then a Dusk
  veil for the lights dying, so the short-out reads as the maze clear
  going wrong.
- **The Wren is already burning on the shaft floor** when the Sink stands
  up: it went over the lip in 1 → 2, so there is no crash here. Field 1-1
  draws `c3_wreck_wren` whenever the maze chase is Cabinet 2
  (`tunneler::view::wreck_sprite`), and `c3_wreck_kestrel` until slice H
  otherwise.
- **The broken Sump** is a slab hanging over the left lip, side-on, with
  the hole the Hero fell through; the Hero drops out of it onto the lip as
  the camera tilts, then slides as in `flip`.
- **Sounds:** `ShortOut` on the first frame (as the doc's table says),
  `Rumble` as the cracks run, `CaveIn` as the floor gives, then flip's
  slide scrape and landing; the `BailOut` sting runs under it.

### Decisions in slice H (#233)

- **The maze chase is Cabinet 2.** `CABINETS[1]` names GROUND FAULT and
  "MAZE CHASE", so the Transitions, Stage Cards, HUD, demo and Ending read
  the name from there like every other Cabinet; `maze::MARQUEE`,
  `maze::GENRE`, `maze_on`, `headlong_on` and `maze.enabled` are gone.
  `?maze` is ignored (old links still work), not an error.
  The Attract demo's marquee and "DEMO" line (slice G3) now key off the
  Cabinet alone.
- **The title row is a pixel tighter.** GROUND FAULT is four letters
  longer than HEADLONG, so the four small marquees no longer fit across
  the title (and the results screen); each small marquee's side padding
  and the gap between them lose 1 px.
- **HEADLONG is deleted:** `src/cabinets/driver/`, `road-*.ron`, its
  `driver:` tuning, the `c2_road_*` art scripts and the 40 sprites only they
  drew, `c3_wreck_kestrel`, HEADLONG's sounds (the engine, Shaves, Boost,
  the Static's cues, `LowFuel`) and songs (`Salt`, `SpireRoad`,
  `SpireRun`), its two Transitions (`salt.rs` and the road half of
  `flip.rs`), and the kit's `Ramming`, which only the Charged Kestrel used.
  Kept: the shaft opening (`shaft.rs`), `FinalHit` (the Ending uses it),
  `ArcHum` (STATIC TIDE's Arc Gates) and `c2_mote` (Cabinets 1 and 4).
- **The side-on Sink is its own file.** What the short-out kept of
  `flip.rs` (the Sink standing up, the spoil walls, the Hero's slide and
  landing) is now `src/screens/transition/sink.rs`, since nothing flips
  any more. The road bed along each lip stays, as Cabinet 2's ground.
- **The music table holds Cabinet 2.** `stage_song` lists `Pumphall`,
  `Sumps` and `SumpsRun` like the other Cabinets; `MazeMusic` only says when
  the run-out starts, the way UNDERFIELD's `RunOutCue` does, and Cabinet 2
  never falls back to the scroll.
