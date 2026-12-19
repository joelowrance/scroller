# Cabinet 2: GROUND FAULT, the maze chase

The design that issue #233 built and #257 reworks. GROUND FAULT replaced
HEADLONG, the top-down driver ([retired/2-driver.md](retired/2-driver.md)),
when the user asked for a **maze chase**. The first build's gameplay is kept
as a record in [retired/2-maze-233.md](retired/2-maze-233.md).

Terms are from [GLOSSARY.md](../../GLOSSARY.md), and the settled design is in
[DESIGN.md](../DESIGN.md). "As in Cabinet 1" means the
[Cabinet 1](1-side-shooter.md) rule applies unchanged. The user can override
anything here by commenting on #257.

**Marquee name.** **GROUND FAULT**. This doc also calls it "the maze chase",
and code and tuning use the genre name `maze`, as the other Cabinets use
theirs.

**Where things live.**

- Keys starting `maze.` go in `assets/tuning.ron`. The new section is at the
  end of this doc.
- The code goes in `src/cabinets/maze/`.
- The mazes go in `assets/stages/maze-1.ron` and `maze-2.ron`, three to a
  Stage, plus `maze-gallery.ron`.
- Sprite sizes are given here so the sprite files can match them. The sizes
  live in the sprite files, not in tuning.

## What changes in #269, and why

The playtests of 2026-12-18 and 2026-12-19, after #257: "ok thats fucking
impossible", then "its still impossible, enemies move faster than you do
and box you in". Everything was too hard: the speed, the number of hunters
and the Arc. #269 halves the difficulty, to be tuned back up only if a
human playtest asks. Its hard rules:

- **No hunter is ever faster than the Hero,** at any Pressure step, Mites
  and Warden's charge included. A test holds every base speed times the top
  Pressure factor below the Hero's speed.
- **Hunters don't box the Hero in.** Only one hunter at a time, the
  chaser, hunts the Hero; the others patrol the maze's corners and turn
  away from the Hero when it comes near (see [the Coil and the
  hunters](#the-coil-and-the-hunters)). A deliberately bad autopilot (a
  quarter-second reaction, fumbled turns) must clear Stage 1 losing at most
  2 lives.

| Was (#257) | Now (#269) |
|---|---|
| Hero 96 px/s (8 tiles a second) | **64 px/s** (about 5.3), easy to steer |
| Hob and Skulk 72, Warden 60 (charging 180), Mites 84 | **Hob and Skulk 42, Warden 36 (charging 54), Mites 50**, all capped at 58 |
| Pressure speed factors 1.0 / 1.1 / 1.2 / 1.33 | **1.0 / 1.05 / 1.1 / 1.15** |
| Up to 5 hunters at the start and 11 by MELTDOWN; Mites everywhere | **At most 2 at the start and 4 by MELTDOWN; Mites only in 2-3** |
| Hunters leave the Coil 0.3 s apart, the first at 1.5 s | **1.0 s apart, the first at 3 s** |
| Only Warden had a start grace | **The Hero blinks, untouchable, for 2 s** from its first move in a maze and after each respawn |
| 6×6 hitboxes | **4×4** (Mites 3×3), smaller than the sprites |
| The Arc: 8 tiles, 1.2 s recharge | **10 tiles, 0.6 s**, with a flash of the pip and a blip as it comes ready, and auto-aim |
| Blackout in 2-2 and 2-3, radius 5 tiles | **2-3 only, radius 7** |

The Run's extra lives are the kit's (`first_extra_life`, `extra_life_every`
in `tuning.ron`), so a good Stage of this Cabinet earns one.

## What changes in #257, and why

The playtest of 2026-12-14: "I don't like GROUND FAULT. The premise is fine,
but the gameplay is ass." What was worst: **boring, no tension**. It's just
walking corridors picking up dots, and the Breakers and the surge don't make
it exciting. The direction the user picked is a mix of **speed and
escalation** and **fighting back**.

Playing the build (`?cabinet=2&debug&invincible`, and the autopilot) shows
why it is flat:

- **It's slow.** The Hero runs 5 tiles a second, so crossing the screen
  takes 5 s, and every hunter is held below the Hero's speed on purpose.
  Nothing can catch a Hero who keeps running, so there is little to fear.
- **It never gets worse.** Maze 1-1 has one Hob for its whole 40 s. The
  only escalation is a 10% speed-up for the last 20 Nodes, which the speed
  cap mostly swallows.
- **The Hero can't act.** The only verb, Slam, shuts a door behind you
  three times a maze; the Breaker turns the tables for 6 s, two or three
  times a maze. For the other 30-odd seconds the player only steers.
- **Too many quiet systems.** Flaps, ducts, the lockdown cycle and Latch's
  doors each need explaining, and each changes the maze a little and
  slowly. None of them is loud.
- **Long empty walks.** After a maze's first half, the Hero crosses bare
  corridors to reach the last Nodes, which is the walking the user hated.

So #257 changes the gameplay, and keeps the premise, the story, the
Transitions, the Coil, the palette, most of the art and the Cabinet's place
in the Run:

| Was | Now | Why |
|---|---|---|
| Hero 60 px/s; hunters capped at 54 | **Hero 96 px/s**; hunters start at 75% of it and climb to match it | Speed is the excitement; the cap took the fear away |
| One speed-up, for the last 20 Nodes | **Pressure:** three loud steps, at a quarter, a half and three quarters of the Nodes. Each one speeds the hunters up, sends more out, and closes the station in | Escalation the player can see and hear, every 8–10 s |
| Slam (3 a maze) and Breakers (2–3 a maze) | **The Arc** on A and B: a bolt down the corridor that kills every hunter in it, on a 1.2 s recharge | The player is always choosing between running and turning to fight |
| Earthing only in a surge | **Kills all the time**, each with a freeze, sparks and a score pop-up; a killed hunter re-forms in the Coil and comes back | Fighting is frequent and satisfying, and the maze never empties |
| Score is flat | **The Chain:** keep putting Nodes out and killing, and a multiplier climbs to ×8; stop, and it drops | Rewards speed and aggression, punishes walking bare corridors |
| Flaps, ducts, lockdown, Latch | **Cut.** Shutters stay only as seals that close for good | Fewer systems, each one loud |
| Hob follows a trail; Skulk rides ducts | Hob chases; Skulk cuts ahead; Warden still charges; new **Mites** swarm, fast and fragile | Rules that read in one look and that the Arc answers |
| Mazes 30–46 s of coarse loops | 35–40 s mazes of short loops, with Nodes on nearly every floor tile | Frantic, and no long walk to the last Nodes |
| — | **Blackout** (Stage 2's last step): the lights fail | Tension for the end, where it fits the story; the first thing cut if it fights the speed |

Each Stage stays three mazes and 2–2.5 minutes, as DESIGN.md says. The
five-second rule from #233 still applies.

## The one-line pitch

**Tear through the station putting out its Nodes while the Static's hunters
pour after you. Turn and fire the Arc to blast them, and keep the Chain
going: every Node you take makes the station worse.**

## The five-second test

The first maze is built so a player knows what to do within 5 seconds
without reading anything:

1. The Hero stands at the bottom of the maze, facing a straight corridor
   lined with Nodes. Nothing moves until the first press.
2. The first press sends the Hero darting up the corridor. Each Node it
   passes goes out with a click, the counter under the maze ticks down
   (**NODES 124, 123, 122**), and the Chain beside it lights up: **×1**,
   then **×2**. The goal and the reward are on screen.
3. Hob steps out of the Coil at the top 1.5 s after the first press and
   comes after the Hero, so within a couple of seconds it is in the
   corridor behind it, in line. It is Volt, the colour that kills in every
   Cabinet.
4. A player who presses A or B, the only other thing to press, throws a
   crackling Arc down the corridor (the way they are pressing, so back at
   Hob). Hob bursts into sparks, the game freezes for a beat, and its score
   pops up where it died. A player who runs instead
   gets away: the Hero is faster, for now.
5. A quarter of the Nodes in, a klaxon sounds, the maze flashes Ember and
   **ALARM** fills the screen for a second: more hunters come out, faster.
   The player sees that taking Nodes makes things worse, and that the
   answer is to go faster.

## Why it's fun (the rules behind every number)

1. **The Hero always outruns them.** No hunter is ever as fast as the
   Hero, at any Pressure step (#269). The Pressure makes them quicker and
   more numerous, so running gets harder, but a clean pair of heels always
   works.
2. **The Arc is always nearly ready.** It recharges in 0.6 s, so the
   choice between running and turning to fire comes up every few seconds.
   It fires in a straight line, so lining a hunter up is the skill: lure
   them into a corridor, turn, fire.
3. **Killing is frequent and loud.** Every kill freezes the game for a
   beat, throws sparks and pops its score. A killed hunter re-forms in the
   Coil and comes back, so there is always another to kill.
4. **Taking Nodes makes it worse.** Pressure is counted in Nodes, not time.
   Each step is announced with a klaxon, a flash and a word on screen, and
   it changes three things at once: hunters speed up, more come out, and
   the station closes in. The end of every maze is the tensest part.
5. **The Chain pays for speed.** Nodes taken in a stream and kills keep
   the multiplier climbing; a second without either drops it to ×1. Bare
   corridors and dithering cost points.
6. **Each hunter has one rule the player can read,** and the Arc answers
   each one: Hob comes at you (shoot it in the corridor behind you), Skulk
   comes round to cut you off (shoot ahead), Warden charges down straight
   lines (a charging Warden is a sitting target), and Mites come in fast,
   wobbly swarms (one Arc down a corridor of them is a big Chain).
7. **Everything is announced.** A hunter leaving the Coil steps into its
   doorway first. Warden's eye flares before it charges. A Pressure step's
   klaxon and banner come a second before its seals shut or its floor
   falls, and the tiles that will go blink first.
8. **A lost life dents.** Nodes put out stay out, and so does the
   Pressure. The Hero goes back to the maze's start and the hunters to the
   Coil, and the Chain drops to ×1.

**What it isn't.** The genre's conventions are a maze of dots to clear, a
pen the hunters leave, and hunters that chase. Some features belong to
specific maze games and are left out on purpose: a mouth that eats, a
wraparound tunnel at the sides, bonus fruit, a power item that makes the
hunters flee, four hunters on a shared scatter-and-chase timer, and any
existing maze's layout. Ours has a Hero who shoots back down corridors, a
station that gets worse as you clear it, and its own decks.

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

The Hero salvaged the Wren's arc cell on the way out of the crash and wired
it to a hand lance: that is the Arc. Every Node the Hero puts out tells the
station something is wrong, and the station fights back harder.

The Hero is on foot from here to the end of the Run. Cabinet 3 still starts
on the Sink's shaft floor beside the Wren's burning wreck.

### 1 → 2 and 2 → 3

Unchanged by #257. Both Transitions are as #233 built them
(`src/screens/transition/sinkhead.rs` and `shortout.rs`; the design is in
[retired/2-maze-233.md](retired/2-maze-233.md#1--2-rewritten)). In short:
the Wren comes up the shaft, the camera tilts overhead, the Wren is clipped
and skids to Sinkhead's lip, the Hero is thrown clear at the hatch, and the
roof slides away onto maze 1-1. At the end, the last Node of 2-3 goes out,
the station shorts out, Volt cracks run from the Coil to the Hero, the
floor gives way, and the Hero slides down into the Sink beside the Wren.
Stage 2's collapsing floor now sets that up all through the Stage.

## Screen

- The screen is 320×240. The shared HUD strip takes the top 12 px, as in
  every Cabinet.
- **The maze is 26 × 18 tiles of 12 px**: x ∈ [−156, 156], y ∈ [−108, 108].
  The whole maze is on screen and the camera never moves (it only shakes).
- **The maze strip** is the 12 px band under it (y ∈ [−120, −108]), left to
  right:
  - the maze's number and name ("1-2 VALVE DECK");
  - the Node counter in Foam ("NODES 087"); under 20 it turns Volt and
    pulses;
  - the **Pressure lamps**: three Ember lamps, lit one per step reached;
  - the **Chain**: "×4" in Ember, with a short bar under it that drains
    over the Chain's window and refills on every Node or kill. At ×1 it is
    Steel and has no bar;
  - the **Arc pip** at the right: Ember when ready, Steel and filling while
    it recharges.
- **Pop-ups** in the maze: a kill's score floats up from where it died in
  Foam (Ember from ×4 up) for 0.6 s. Nodes don't pop; the counter and Chain
  carry them.
- **The Pressure banner:** ALARM, LOCKDOWN or MELTDOWN across the middle of
  the maze in the large font, Ember on a Dusk band, for 1.0 s. Play doesn't
  stop under it.

## Palette

Cabinet 2 keeps its palette (`PALETTES[1]`). The roles:

| # | Name | Hex | Used for |
|---|---|---|---|
| 1 | Dusk | `#140019` | the floor, the backdrop, shadows, the dark in a Blackout |
| 2 | Plum | `#3A1F4F` | the bulkheads (walls), shading |
| 3 | Steel | `#5A6E8C` | the bulkheads' lit edges and rivets, seals, the Arc pip recharging |
| 4 | Orchid | `#FF66CC` | the Hero's visor and trim, Power-up rims, the Coil's door |
| 5 | Foam | `#F4F4F0` | the Hero's suit, the Arc's core, hunters' eyes and outline, text |
| 6 | Ember | `#FFB43C` | **the Hero's power and the station's alarm:** the Arc's edges, the Chain, the Arc pip, Pressure lamps, the banner, blinking seal and collapse warnings |
| 7 | Volt | `#C8FF3C` | **the Static only**: Nodes, hunters, Mites, kill sparks, the cracks of 2 → 3 |
| 8 | Clay | `#8C5A3C` | rust and grime on the Sumps' bulkheads, the collapsing floor's broken edges (Stage 2) |

- **Anything Volt is the Static.** A Volt speck is a Node; a Volt shape that
  moves is a hunter, and touching it costs a life.
- **Ember is what the Hero has and what the station warns with:** the Arc,
  the Chain, and the lamps that blink before a step closes something.

## Controls

| Input | The maze chase |
|---|---|
| Move | run; the Hero keeps running until a wall, and turns at the next opening |
| A (Space, Z) | **Arc**: fire down the corridor |
| B (`;`, X) | Arc (the same as A) |
| A+B together | one Arc |
| Start | pause |

One verb besides running, on both buttons, as before: a player who presses
anything finds it, and the five-second bar has nothing else to learn. A
second verb (a short blast round the Hero) was considered and left out: the
Arc's straight line is what makes the player line hunters up, and a blast
would make standing still safe.

## The Hero on foot

The same pilot, seen from above: a 12×12 sprite (`c2_hero`), a Foam suit
with an Orchid visor, facing the way it runs.

| Property | Value | Key |
|---|---|---|
| Run speed | 64 px/s (about 5.3 tiles a second) | `maze.hero.speed: 64.0` |
| Turn buffer | a perpendicular press is held 0.25 s and taken at the next tile centre where that way is open | `turn_buffer_seconds: 0.25` |
| Corner grace | a turn pressed up to 4 px past a tile centre snaps back and turns | `corner_grace: 4.0` |
| Hitbox | 4×4, centred, smaller than the sprite | `hitbox: (4.0, 4.0)` |
| Hit-stop on losing a life | 0.15 s | `hit_stop_seconds: 0.15` |
| Respawn | at the maze's start, 0.6 s after the hit | `respawn_delay_seconds: 0.6` |
| Grace | blinking and untouchable for 2 s from its first move in a maze and after a respawn | `grace_seconds: 2.0` |

- **Movement is on the grid,** as before: the Hero runs along tile centres,
  one axis at a time, keeps running the last way pressed until a wall or a
  seal stops it, and reverses instantly. At 5.3 tiles a second the turn
  buffer covers more than a tile, so a turn pressed a little early is still
  taken.
- **Before the first press of each maze, and after a respawn,** nothing
  moves until the first press.
- A Node is put out when the Hero's centre reaches its tile's centre.

## The Arc

The Hero's one weapon: a bolt from the Hero's lance straight down the
corridor.

- **Press A or B** and the Arc fires at once along **the way the player is
  pressing**. So a player running away presses back and A together and
  fires behind, and a player at a junction can fire down the side corridor
  without turning.
- **Auto-aim** (#269): with no direction held, or a wall pressed, it fires
  the way the Hero faces if a hunter is in that line within range;
  otherwise down any other open corridor from the Hero's tile with a hunter
  in it; otherwise the way the Hero faces.
- **It is instant.** The Arc runs from the Hero's tile along open floor up
  to **10 tiles** (`maze.arc.range_tiles: 10`), stopping at a bulkhead, a
  seal, a hole or the Coil's door. Every hunter whose centre is on a tile
  it crosses is killed (forgiving: the whole tile, not the small contact
  hitbox). It goes through every hunter in its line, so a corridor full of
  Mites dies to one shot.
- **The bolt shows for 0.12 s** (`bolt_seconds: 0.12`): a jagged Foam core
  with Ember edges, tile by tile, ending in a spark where it stopped. In a
  Blackout it lights its corridor for 0.3 s (`blackout_light_seconds:
  0.3`).
- **It recharges in 0.6 s** (`recharge_seconds: 0.6`), shown by the Arc pip,
  which flashes big and white for 0.25 s with a blip as it comes ready.
  A press while it recharges does nothing but a dry click, and costs
  nothing. There is no ammunition.
- **It can't be fired** before the first press of a maze, during the
  respawn wait or during the clear. A press before the first move clicks,
  so a player who tries A first hears it register, as before.
- **Warden caught mid-charge is a counter:** it scores triple (see
  Scoring) and has its own bigger burst.

Why a line and not a blast: the maze is corridors, and a line makes the
player choose where to stand and when to turn. The range is over half the
maze's short side, so a hunter has to be lined up, but not close.

## The maze

### Tiles

A maze is a 26 × 18 grid of characters in the Stage file:

| Char | Tile | Behaviour |
|---|---|---|
| `#` | bulkhead | wall; nothing passes |
| `.` | Node | floor with a Node on it |
| ` ` | floor | bare floor |
| `S` | start | bare floor; where the Hero starts and respawns (the Restart Point) |
| `P` | capsule spot | bare floor; where the maze's Power-up capsule appears |
| `C` | Coil | the hunters' room; hunters only |
| `=` | Coil door | the Coil's doorway; hunters only, and only on the way out |
| `1` `2` `3` | closing tile | bare floor that the station closes for good at Pressure step 1, 2 or 3 |

Cut since #233: `o` (Breaker), `D` (shutter), `a` `b` (lockdown),
`^` `v` `<` `>` (flaps), and the grille digits (ducts). The digits now mean
closing tiles.

A Node sits on every `.`. Closing tiles, the start and the capsule spot carry
none. The count of `.` tiles is the maze's Node count.

**Layout rules** (held by the Stage checks): corridors are one tile wide;
loops are short, 2–5 tiles a side, so a junction comes up every few tiles;
Nodes are on nearly every floor tile, so there are no long bare walks; and
there are a few longer straights (6–10 tiles) where hunters can be lined up
for the Arc. No dead ends, and no dead-end stubs by the Coil door.

### Closing in

At each Pressure step, that step's closing tiles close for good: the station
shrinks round the Hero as the maze goes on.

- **Stage 1, the Pumphall: seals.** A closing tile is a door frame (the old
  shutter art). At the step it blinks Ember for 1.0 s (`maze.closing.
  warn_seconds: 1.0`), then its leaf slams down with a clang, and it is a
  wall for the rest of the maze.
- **Stage 2, the Sumps: the floor falls.** A closing tile is a cracked
  grating. It blinks Ember and Clay for 1.0 s, then falls into the Sink
  with a crunch and leaves a hole, which is a wall to everyone.
- **The station never closes on the Hero:** if the Hero is on the tile when
  it would close, it waits and closes the moment the Hero leaves.
- **A hunter on a seal's tile when it shuts** is pushed back to the tile it
  came from. **A hunter on a falling tile falls** into the Sink and dies:
  it scores as a kill and adds to the Chain, so luring hunters onto
  blinking floor is a trick worth learning.
- A closed tile stays closed after a lost life. A new maze starts open.

## The Coil and the hunters

The **Coil** is the hunters' room, an Orchid-doored cell in each maze.
Hunters start in it and step out on release clocks (seconds after the
Hero's first move, from the Stage file), and the hunters each Pressure step
adds step out from it too. Warden is the exception: it starts on the first
tile of its beat. Before stepping out, a hunter stands in the doorway for
1.0 s (`maze.hunters.door_seconds: 1.0`). Hunters released together leave
one by one, 1.0 s apart. The Hero can't enter the Coil.

Hunters are the Static's machines: low, round-backed crawlers, Volt veins
over a Dusk body, a 1 px Foam outline and Foam eyes, 12×12 (Mites 8×8).
Each has its own shape so they can be told apart without colour.

**One chaser, the rest patrol** (#269). Only one hunter at a time hunts
the Hero by its own rule below: **the chaser**. It is the walking hunter
nearest the Hero by path when there is no chaser (Warden never is), and it
stays the chaser until it is killed or a life is lost; then the nearest
takes over. Every other Hob, Skulk or Mite **patrols**: it walks to its
corner of the maze (the floor tile nearest it, a different one each, in
turn), then to the next corner, never stepping within 5 tiles of the Hero
by path (`maze.hunters.keep_away_tiles: 5`). If the Hero comes within that
of a patroller, it takes the way that gets furthest from the Hero, turning
straight back if it must. So two hunters never close in from both sides,
and the way the Hero isn't being chased from is always open. Warden keeps
its beat and its flared, slower-than-the-Hero charge.

**Rules every hunter keeps:**

- It moves along tile centres and chooses a direction at each centre.
- It never reverses, except at a dead end, when a seal shuts in its face,
  or, as a patroller, to turn away from the Hero.
- Seals and holes are walls, and the Coil door only lets it out.
- "Shortest path" means through the maze as it is now, with ties broken
  up, left, down, right.
- Its speed is its base speed × the current Pressure step's factor (see
  [Pressure](#pressure)), capped at 58 px/s (`maze.hunters.max_speed:
  58.0`), below the Hero's 64, for every hunter, Mites and Warden's charge
  included. The base speeds are set so the cap is a backstop: the fastest
  base speed times the top factor is already below the Hero's (a test
  holds it).

**Killed** (by the Arc, or by falling), a hunter bursts into Volt sparks
and becomes a spark (`c2_earth_spark`) that runs back into the Coil along
the shortest path at 240 px/s (`maze.hunters.spark_speed: 240.0`). It
forms again there after 2.0 s (`reform_seconds: 2.0`), stands in the
doorway, and steps out at the current Pressure's speed. A killed Mite
doesn't come back; its step's Mites are spent.

| Hunter | Its rule | Speed at step 0 | First seen |
|---|---|---|---|
| **Hob** | chases the Hero by the shortest path | 42 px/s | 1-1 |
| **Skulk** | heads for the tile 4 ahead of the Hero, to cut it off | 42 | 1-2 |
| **Warden** | patrols a beat, and charges down straight lines | 36, charging 54 | 1-3 |
| **Mite** | swarms: wobbly, from a Pressure step | 50 | 2-3 (LOCKDOWN) |

**Hob: the tracker.** As the chaser, at each tile centre it takes the step that shortens
its path to the Hero. It's the hunter that is always behind you, which is
why the Arc fires backwards. (Its trail-following from #233 is cut: at
these speeds following the exact route reads the same as chasing, and it
let a Hero circle forever.)

**Skulk: the cutter.** As the chaser, at each tile centre it takes the step that shortens
its path to the tile 4 ahead of the Hero along the Hero's heading (the
furthest open tile short of that, if a wall comes first;
`maze.skulk.lead_tiles: 4`). Within 3 tiles of the Hero (`close_tiles: 3`)
it chases the Hero itself. So it comes round the block to meet you, and
you see it in front of you, where the Arc is already pointing. (Its ducts
are cut with the ducts.)

**Warden: the charger.** As in #233, at its new speeds: it walks its
**beat**, a loop of tiles from the Stage file, at 36 px/s. When the Hero is
in a straight, clear line from it within 10 tiles (`warden.sight_tiles:
10`), it stops, its eye flares Foam for 0.4 s (`warden.warn_seconds: 0.4`),
and it charges along that line at 54 px/s (`warden.charge_speed: 54.0`,
not raised by the Pressure, and slower than the Hero, so the flare and a
corner always beat it)
until it hits a wall or a seal. It never turns while charging. It stands
dazed for 0.6 s (`warden.daze_seconds: 0.6`), then walks back to its beat
and can charge again on the way. Turning a corner beats it; so does firing
down its line during the flare or the charge, for triple points. Before the
Hero's first move and for 2.0 s after it (`warden.start_grace_seconds:
2.0`) it doesn't charge, and its beat never sees the start (see the Stage
checks).

**Mite: the swarm.** Small (8×8, hitbox 3×3): 50 px/s at step 0, the
quickest hunter but still slower than the Hero. Since #269 they are only
in 2-3, two of them from LOCKDOWN. At each tile centre a Mite takes the step that
shortens its path to the Hero, except that 30% of the time
(`maze.mite.wobble: 0.3`) it takes the second-best open way instead, from
the Stage's seeded random stream. So a swarm spreads through the maze and
comes at the Hero from several sides, loosely. Mites go through each other
and through other hunters. They are the Arc's best targets.

Why these four: each answers to the Arc in a different direction (behind,
ahead, down a line, everywhere), and each reads in one look. Latch (doors
behind it) and the old Skulk (ducts) needed the doors and ducts that #257
cuts.

## Pressure

Each maze runs through four Pressure steps, counted in Nodes put out:

| Step | Starts at | Banner | Speed factor | What happens |
|---|---|---|---|---|
| 0 | the first move | — | 1.0 | the maze's opening hunters come out |
| 1 | 25% of the maze's Nodes out | **ALARM** | 1.05 | the step's hunters come out; its closing tiles close |
| 2 | 50% | **LOCKDOWN** | 1.1 | the same, more |
| 3 | 75% | **MELTDOWN** | 1.15 | the same, and in 2-3 the lights fail (see [Blackout](#blackout)) |

Keys: `maze.pressure.thresholds: [0.25, 0.5, 0.75]`, `speed_factors: [1.0,
1.05, 1.1, 1.15]`, `banner_seconds: 1.0`.

- **A step is announced and then happens:** the klaxon and banner, a short
  Ember flash over the bulkheads and a 3 px shake for 0.25 s, all at once.
  The speed-up is at once. The step's hunters start their doorway wait at
  once. Its closing tiles blink for `closing.warn_seconds` and then close.
- **What each step adds is in the Stage file** per maze: which hunters come
  out (Hob, Skulk or Mites) and which closing tiles it uses (`1`, `2`,
  `3`). At step 3 Hob and Skulk walk 42 × 1.15 ≈ 48 px/s and Mites 57.5,
  all slower than the Hero's 64.
- **The Pressure stays after a lost life,** since it is counted in Nodes
  out. The hunters that come back after a respawn are the opening hunters
  plus every step's so far, less the Mites already killed, released 1.0 s
  apart from the first move.
- **The music climbs with it:** see [Sound and music](#sound-and-music).

Why Nodes and not time: the player controls it. Going faster brings the
steps sooner, and the Chain pays for going faster, so the pressure is the
price of points, not a clock.

### Blackout

Stage 2's last maze, 2-3, kills the lights at MELTDOWN as well: the
station is dying. (2-2 had one too until #269.)

- Everything further than 7 tiles from the Hero (`maze.blackout.
  radius_tiles: 7`) goes to Dusk with a soft 1-tile edge. The bulkheads
  near the edge show only their lit Steel rims.
- **Still visible everywhere:** Nodes (as faint Volt specks), hunters' Foam
  eyes, Warden's flare, Mites' eyes, kill sparks and the Arc, which lights
  its whole corridor for 0.3 s. So the player can always see what's coming,
  but not the shape of the maze far off.
- A lost life during a Blackout keeps it.

The Blackout is the first thing to cut or soften if it fights the speed:
the light radius is a tuning number, and the implementation keeps it behind
a per-maze Stage file flag (`blackout: true`).

## The Chain

A score multiplier that rewards keeping moving and killing.

- **It starts at ×1.** Every Node put out and every kill refreshes the
  Chain's window, 1.2 s (`maze.chain.window_seconds: 1.2`). If the window
  runs out, the Chain drops straight to ×1 with a falling buzz.
- **It climbs** one step for every 12 Nodes taken in an unbroken Chain
  (`nodes_per_step: 12`) and one step for every kill (`kill_steps: 1`), up
  to ×8 (`max: 8`).
- **Everything scored while it runs is multiplied:** Nodes, kills and the
  capsule. The maze, Stage and no-miss bonuses aren't.
- **Losing a life ends it.** So does clearing the maze; the next maze starts
  at ×1.
- At 8 tiles a second the window covers about 10 tiles of bare floor, so
  crossing a cleared corridor or two keeps a Chain alive, but going back
  over the maze doesn't.

Why: the Chain turns "go faster" into the scoring rule, and it ties the two
halves together: Nodes feed it, kills feed it, and a kill buys the time to
cross bare floor.

## Power-ups

The shared kit capsule (10×10, Orchid rim, Foam letter). Each maze has one:
it appears on the maze's `P` tile at the ALARM step, stays 8.0 s
(`maze.capsule.seconds: 8.0`), and blinks for its last 2.0 s. The Hero
takes it by running over it. Power-ups carry from Stage 1 to Stage 2 in the
Save and clear at the Cabinet Transition, as DESIGN.md says. The letters
stay F, L and S, so the HUD and the Save keep their shape:

| Letter | Power-up | Effect | Max |
|---|---|---|---|
| F | Fast charge | Arc recharge −0.25 s | 2 (0.7 s) |
| L | Long arc | Arc range +2 tiles | 2 (12 tiles) |
| S | Shield | absorbs the next touch by a hunter: the hunter dies (no score) and the Hero blinks for 1.0 s | 1 at a time |

Keys: `maze.power_ups.fast_charge_step: 0.25`, `fast_charge_max_steps: 2`,
`long_arc_step: 2`, `long_arc_max_steps: 2`, `shield_blink_seconds: 1.0`.
A Power-up taken when it is already at its max scores 1,000 (multiplied
by the Chain).

Fleet (run speed) and Long surge are cut: the Hero is already fast, and
there is no surge. Stage 1 places them in the order F, S, L; Stage 2 in
the order S, L, F.

## Losing a life and clearing a maze

**Losing a life** (touching a hunter):

1. Hit-stop, then the Hero bursts, and the Chain drops to ×1.
2. Every hunter goes back where it started: Hob, Skulk and the step
   hunters to the Coil, Warden to the first tile of its beat. Killed Mites
   stay killed.
3. After 0.6 s the Hero stands at the maze's start, blinking. Nothing
   moves until the Hero's first move; it then blinks, untouchable, for
   `maze.hero.grace_seconds` (2.0), the hunters come out again, 1.0 s
   apart, and Warden's grace starts again.
4. Nodes put out stay out. The Pressure step, its closed tiles and a
   Blackout stay. A capsule on the floor stays. The Arc is ready.

The last life lost is Game Over, as in Cabinet 1. The maze's start is its
only Restart Point.

**Clearing a maze** (the last Node goes out):

1. The hunters freeze and fizzle out. The bulkheads flash Foam three times
   over 1.0 s (`maze.clear.flash_seconds: 1.0`), and the clear bonus scores.
2. The view wipes down to the next deck over 0.6 s (`maze.clear.
   wipe_seconds: 0.6`), the next maze's number and name show in the strip,
   and the Hero stands at its start.
3. The third maze's clear is the Stage clear (`StageCleared`). Stage 1's
   leads to the Stage Card; Stage 2's leads into the 2 → 3 Transition.

## Stage 1: The Pumphall

The upper decks: lit, clean, Steel-edged bulkheads. Closing tiles are
seals. Each maze adds one hunter. Since #269 no maze opens with more than
two hunters or has more than four by MELTDOWN.

| Maze | Name | Opening hunters (release s) | ALARM | LOCKDOWN | MELTDOWN | New | Nodes | Est. time |
|---|---|---|---|---|---|---|---|---|
| 1-1 | INTAKE | Hob (3) | — | Hob | seals | the Arc, the Chain, Pressure | ~140 | 1:01 |
| 1-2 | VALVE DECK | Hob (3), Skulk (8) | seals | — | Hob, seals | Skulk; seals at every step | ~140 | 0:58 |
| 1-3 | PUMP GALLERY | Hob (3), Warden (beat) | seals | Skulk, seals | seals | Warden | ~140 | 1:01 |

With about 3 s a maze for the clear and the wipe, Stage 1 is about 3:00
at pace (the autopilot clears it in about 2:04).

- **1-1 INTAKE.** The start is at the bottom middle, facing a straight run
  of Nodes up to a cross corridor; the Coil is at the top middle. The Hero
  reaches the cross corridor before Hob is out, and the loops either side
  are long straights, so Hob is soon behind the Hero in a line: the first
  Arc has a target. Its MELTDOWN seals shut the middle's links on row 8,
  so the spine is reached only from the top and bottom and the last Nodes
  are fought for in a smaller maze.
- **1-2 VALVE DECK.** Skulk comes out 8 s in, on the far side, so it is
  seen coming round to meet the Hero. A seal closes at every step (the
  middle connector, then a top-left link, then a bottom-right one), so
  routes get longer and more crowded.
- **1-3 PUMP GALLERY.** Warden's beat runs along a long straight in plain
  view of the start, but never in line with it, so its first charge is seen
  before it matters, and the straight is where the player learns to shoot
  it head on. The five tiles under the Coil's door on that straight are
  bare, so the last Nodes are never where the hunters come out.

## Stage 2: The Sumps

The tanks under the station, hanging over the Sink: Plum bulkheads streaked
with Clay rust, dimmer light. Closing tiles are floor that falls. The
mazes open harder.

| Maze | Name | Opening hunters (release s) | ALARM | LOCKDOWN | MELTDOWN | New | Nodes | Est. time |
|---|---|---|---|---|---|---|---|---|
| 2-1 | SETTLING TANKS | Hob (3), Warden (beat) | Skulk, floor | floor | Hob, floor | the floor falls; hunters fall with it | ~125 | 1:00 |
| 2-2 | BULKHEADS | Hob (3), Warden (beat) | Warden's beat wakes, floor | Skulk, floor | Hob, floor | a sleeping Warden | ~130 | 0:56 |
| 2-3 | SUMP FLOOR | Hob (3), Warden (beat) | floor | 2 Mites, floor | floor, Blackout | Mites, the Blackout | ~140 | 1:04 |

"Warden's beat wakes" means 2-2's Warden stands still on its beat, eye
dark, until ALARM. With the clears, Stage 2 is about 3:00 at pace (the
autopilot clears it in about 2:00).

- **2-1 SETTLING TANKS.** Its ALARM floor falls along a corridor the
  opening hunters use, so a hunter is likely to fall in the first time the
  player sees it, which teaches the trick.
- **2-2 BULKHEADS.** Warden sleeps on its beat until ALARM, then Skulk and
  Hob join it as the floor falls.
- **2-3 SUMP FLOOR.** Faint Volt cracks spread across the floor as the
  Node count falls (looks only), setting up the 2 → 3 Transition. Two
  Mites come out at LOCKDOWN, every step drops floor, and the last Nodes
  are fought for in the dark on what is left of the Sump.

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
            // Opening hunters: kind and release seconds after the first move.
            hunters: [(kind: "hob", release_seconds: 3.0)],
            // What each Pressure step adds: ALARM, LOCKDOWN, MELTDOWN.
            steps: [
                (hunters: []),
                (hunters: [(kind: "hob", count: 1)]),
                (hunters: []),
            ],
            beats: {},                // Warden: {"warden": [(col, row), ...]}
            warden_wakes_at: None,    // Some(1): stands still until that step
            blackout: false,          // Stage 2's last maze
            capsule: "F",
        ),
    ],
)
```

The closing tiles are the grid's `1`, `2` and `3`, so the step a tile closes
at is where it is drawn. Stage 1's close as seals and Stage 2's as falling
floor; the Stage, not the file, picks the look. `speed_factor`,
`surge_seconds`, `ducts` and `lockdown_seconds` are gone.

`maze-gallery.ron` is one maze with one of each hunter released at once and
a closing tile of each step, shown with `?debug&gallery` and screenshot by
`scripts/gallery-web.sh 2`. Its Pressure steps can be forced with the
developer keys (see Building it).

**Stage tests** (`maze/stage_checks.rs`) hold the Stages to this doc:

- Every grid is 26 × 18, walled all round, with one start, one capsule spot,
  one Coil with a door, and only the characters in [Tiles](#tiles).
- **Nothing is cut off, at any step.** With the closing tiles of steps up
  to k closed, for k = 0 to 3, every Node, the capsule spot and the start
  can be reached from every floor tile that is still open. No closing tile
  carries a Node, and none is the start, the capsule spot or next to the
  Coil door.
- **No dead ends,** and no corridor wider than one tile; loops are 2–5
  tiles a side except the beats and the lined-up straights; at most 10% of
  the open floor is bare (the start, the capsule spot and closing tiles
  aside).
- Every Warden beat is a closed loop of floor tiles that crosses no
  closing tile.
- **Length.** A greedy tour from the start, always to the nearest Node by
  path, at the Hero's speed, divided by `maze.stage.reference_efficiency`
  (per Stage, for fighting and dodging), plus `per_maze_seconds` per maze,
  gives each Stage between 120 and 150 s (`min_seconds`, `max_seconds`),
  and each maze between 30 and 45 s (`maze_min_seconds`,
  `maze_max_seconds`).
- **The start is safe.** No hunter can reach the start in under 2 s of the
  first move (`maze.stage.safe_start_seconds: 2.0`): by path from its Coil
  door, after its release and doorway time, at its step-0 speed, or from
  its beat. Warden never sees the start: no tile of a beat has a clear
  straight line to the start within `sight_tiles`.
- **No hunter is ever faster than the Hero** (#269): every base speed,
  Warden's charge included, times the top Pressure factor is below the
  Hero's speed, in the defaults and in `tuning.ron`. Every hunter speeds up
  with each step.
- **Few hunters:** at most 2 open a maze and at most 4 by MELTDOWN, and
  Mites are only in 2-3.
- **Every maze has a line:** a straight of 6 or more tiles where the Arc
  can reach that the opening hunters walk through.
- The Node counts are within 10% of the tables above; the capsules, the
  hunters per step and the Blackout flags match exactly.
- The autopilot clears both Stages without losing a life.
- **The bad autopilot** (#269, a human-play proxy): the autopilot with its
  presses landing 0.25 s late and one turn in four a further 0.15 s late
  clears Stage 1 losing at most 2 lives. Like a careful slow player, it
  plans from where the Hero will be when its press lands, and keeps that
  much further from the hunters. At #269 it clears Stage 1 losing none and
  Stage 2 losing 5 (`stage_report` prints both).

## Scoring

Every score but the bonuses is multiplied by the Chain at the moment it
scores.

| Event | Points | Key |
|---|---|---|
| Node | 10 | `maze.score.node: 10` |
| Hob, Skulk or Warden killed | 30 | `kill: 30` |
| Mite killed | 20 | `mite: 20` |
| Warden killed while flaring or charging | 90 (triple) | `counter: 90` |
| A hunter falls (Stage 2) | as killed by the Arc | — |
| Power-up taken at its max | 1,000 | `maxed_power_up: 1000` |
| Maze clear (not multiplied) | 1,000 | `maze_clear: 1000` |
| Stage clear (not multiplied) | 3,000 | `stage_clear: 3000` |
| No-miss bonus (the Stage without losing a life; not multiplied) | 5,000 | `no_miss: 5000` |

**About what a Stage pays.** A good Stage is about 400 Nodes at an average
of ×5 (20,000), about 80 kills at about 25 points × ×5 (9,500) and the
bonuses (11,000): 38,000–43,000. A player who loses a life or two loses
the no-miss bonus and the Chain each time, and lands nearer 30,000. That
is a little over #233's 27,000 and 35,000, which keeps the extra lives
(20,000, then every 50,000) coming at about the same places in the Run.
**The balance check** holds the autopilot's play of each Stage (no life
lost) to 25,000–45,000 (`BALANCE_BAND` in `stage_checks.rs`), on the
autopilot clear tests' own play-throughs: 42,430 for Stage 1 and 39,550
for Stage 2 after the tuning pass.

## Art

The sprites are generated by `scripts/art/c2_maze_*.py`, seeded, with sheet
entries in `PALETTES[1]`. `maze_sprites_keep_their_sizes_and_palette_rules`
holds them to the sizes below and the palette rules: Volt only on the
Static (Nodes, hunters, Mites, sparks, cracks), Ember only on the Hero's
power and the station's warnings, Clay only on the Sumps' rust and broken
floor.

**Kept from #233:** `c2_hero` (the crawl frame is unused), `c2_hob`,
`c2_warden`, `c2_skulk` (the climbing frames are unused), `c2_earth_spark`
(the killed hunter running home), `c2_node`, `c2_bulkhead` (the surge-lit
set becomes the Pressure flash), `c2_floor`, `c2_coil`, `c2_crack`,
`c2_shutter` (as the seal: open, closing ×2, shut; lamp off/Ember),
`c2_sinkhead`, `c3_wreck_wren`.

**New:**

| Sprite | Size | Frames |
|---|---|---|
| `c2_hero` (added frames) | 12×12 | 4 facings × 1 firing (the lance thrust out) |
| `c2_mite` | 8×8 | 4 facings × 2 skitter; a small, many-legged speck, Volt with Foam eyes |
| `c2_arc` | 12×12 | the bolt: across, along, the muzzle at the Hero, the end spark; 2 jitter frames each |
| `c2_kill_spark` | 6×6 | 4, the burst of Volt sparks thrown out by a kill (6–10 per kill) |
| `c2_fall` | 12×12 | Stage 2's closing floor: cracked (warn ×2, Ember and Clay), falling ×2, the hole |
| `c2_strip_arc` | 7×7 | the Arc pip: ready (Ember), recharging ×3 (Steel filling) |
| `c2_strip_lamp` | 5×7 | the Pressure lamp: off, lit |

The new sprites are drawn by `scripts/art/c2_maze_fight.py` (the Hero's
firing frames by `c2_maze_actors.py`, as `c2_hero` 14–17). Two calls made
drawing them (#257 slice E): the Mite has **no Foam outline**, since at 8 px
an outline turns it into a white blob, and being all Volt is what tells it
from the bigger hunters; and the Arc's muzzle is drawn **firing east only**,
with its flare on the east-facing lance tip, so the engine turns it a
quarter clockwise per facing, as `c2_hero`'s facings are turned. A bolt
tile's core leaves every side on the centre rows (or columns), so tiles
join whatever their jitter frames (`arc_bolts_join_tile_to_tile`).

**Cut:** `c2_latch`, `c2_grounded`, `c2_breaker`, `c2_flap`, `c2_grille`,
`c2_strip_pips`, deleted with the code that drew them.

The banner, the Chain and the pop-ups use the shared fonts. The Blackout is
drawn as a Dusk mask with a round hole at the Hero, with Nodes, eyes,
sparks and the Arc drawn over it.

The Ending's Cabinet 2 vignette ([ending.md](../ending.md)) becomes the Hero
firing the Arc down a maze corridor into a hunter.

## Sound and music

- **Stage 1 (`Pumphall`):** faster, about 150 BPM, a driving square-wave
  lead over a pumping bassline.
- **Stage 2 (`Sumps`):** about 144 BPM, minor, with dripping noise hits.
- **The music climbs with the Pressure.** Each step raises the Stage
  track's tempo by 6% (`maze.pressure.tempo_step: 0.06`), and MELTDOWN
  switches to the Stage's run-out song (`PumphallRun`, new, and
  `SumpsRun`), in every maze. A new maze starts back at the base tempo. If
  the sequencer can't change a song's tempo mid-play, the slice adds that
  (a tempo factor on the playing song) rather than writing more songs.
- **Effects:**
  - The Hero: Node click (its pitch climbs one step for every tenth of the
    maze cleared), the Arc's crack (bright noise and a falling square), the
    dry click of an Arc still recharging, the Arc's ready blip (quiet).
  - Kills: a burst whose pitch rises with the Chain (`Kill1`–`8`, ×1 to
    ×8), a heavier one for a Warden counter, a lighter tick for a Mite.
  - The Chain: a rising chime on each step up, a falling buzz when it
    breaks from ×3 or more.
  - Pressure: the klaxon and a stinger per step (three, rising); a seal's
    clang; the floor's crunch and fall; a hunter falling (a fading
    whine); the Blackout's power-down.
  - Hunters: the Coil door's buzz, Warden's flare and charge whine, the
    Mites' skitter as a group comes out.
  - The rest: capsule appears, Power-up chirps, Shield break, life lost,
    maze clear jingle, the Stage clear sting, the short-out that opens
    2 → 3.
- **Cut:** `SlamClang`, `SlamDud`, `DuctCrawl`, `LatchClank`,
  `GrilleRattle`, `BreakerThrow`, `Earth1`–`4`, `PowerUpSurge` and the
  surge loop. The lockdown `Klaxon` stays as the Pressure klaxon, and
  `ShutterThud` for Sinkhead's hatch in 1 → 2.
- Repeated sounds (the Node click and the Arc above all) obey
  `repeated_sounds_sit_under_the_music`.

## Juice

The feel pass (#257 step 3) tunes these; the slices that add each event put
in the first version of its juice, so nothing lands silent or still.

| Event | Freeze | Shake | Other |
|---|---|---|---|
| Arc fired | — | — | the bolt; a 1-frame Foam flash on the Hero |
| Kill | 0.04 s (`maze.juice.kill_freeze: 0.04`) | 1 px, 0.1 s | 6–10 Volt sparks, the score pop-up |
| Two or more kills in one Arc | 0.08 s | 2 px, 0.15 s | the pop-ups stack, "×2 KILL" in Ember |
| Warden counter | 0.1 s | 3 px, 0.2 s | a bigger burst |
| Pressure step | — | 3 px, 0.25 s | the banner, an Ember flash over the bulkheads (0.4 s) |
| A seal slams / the floor falls | — | 1 px, 0.1 s | dust (Steel) or falling grating (Clay) |
| Chain step up | — | — | the Chain's digit pops bigger for 0.15 s |
| Life lost | 0.15 s (as now) | 4 px, 0.3 s (the kit's 0.7 plus `juice.life_lost_shake: 0.3`) | the kit's burst |

The shake moves the camera only and never more than 4 px; the
presentation's crisp-pixel scaling stays.

## Attract Mode demo and Practice

- **Demo:** the autopilot plays maze 1-1 from the start for 20 s. A test
  runs it for 20 s without a lost life, and checks that it fires the Arc
  and kills at least once and reaches ALARM.
- **Autopilot:** it routes to the nearest Node by a path whose tile costs
  rise near a hunter, and plays the real hunters forward along a route
  before taking it, as in #248. New for #257: it **fires** whenever the
  Arc is ready and a hunter is in its range along any open way from the
  Hero's tile (Warden only while flaring or charging, or within 4 tiles),
  and it treats a hunter it can shoot as a smaller cost than one it can't.
  It doesn't go for the capsule. `?autopilot`, the demo and
  `scripts/stages-web.sh` use it.
- **Practice:** unchanged. Practice starts maze 1-1 with fresh lives and no
  Power-ups.

## Saved state

Fast charge, Long arc and the Shield, written when Stage 1 clears, in the
three counts the Save already keeps for Cabinet 2 (F, L, S).

## Building it

- The grid, the hunters, Pressure, the Chain and the Arc are plain data
  with a step function, so they are unit-tested without Bevy, as in #233.
- **The kit's timeline is the Stage's Nodes**, as in #233: one unit per
  Node, with each maze's start a Restart Point.
- **Developer keys** (with `debug_keys`): `1`/`2`/`3` force that Pressure
  step in the current maze, for screenshots and the gallery.
- **Screenshots for the issue:** `stages-web.sh 2` takes one at each
  Pressure step of each maze (the banner showing), and one with the Arc's
  bolt on screen, so the PRs can show the ramp and the fight-back tool.
- The kit pieces used: the HUD (and its `PowerUpReadout`), the capsule,
  `burst`, `HitStop`, `ImpactFreeze`, the Stage Card, `StageClock`,
  `StageCleared`, `LifeLost` and `ScoreGained`. The camera shake is
  UNDERFIELD's; if it lives in the tunneler, the slice that first needs it
  here moves it to the kit.

## The `tuning.ron` section

Replaces #233's section. #269 halved the difficulty; tune up from here
only if a human playtest asks.

```ron
maze: (
    debug_autopilot: false,
    enemy_gallery: false,
    tile: 12.0,
    hero: (speed: 64.0, turn_buffer_seconds: 0.25, corner_grace: 4.0,
           hitbox: (4.0, 4.0), hit_stop_seconds: 0.15,
           respawn_delay_seconds: 0.6, grace_seconds: 2.0),
    arc: (range_tiles: 10, recharge_seconds: 0.6, bolt_seconds: 0.12,
          blackout_light_seconds: 0.3),
    hunters: (door_seconds: 1.0, hitbox: (4.0, 4.0), max_speed: 58.0,
              spark_speed: 240.0, reform_seconds: 2.0, keep_away_tiles: 5),
    hob: (speed: 42.0),
    skulk: (speed: 42.0, lead_tiles: 4, close_tiles: 3),
    warden: (speed: 36.0, charge_speed: 54.0, sight_tiles: 10,
             warn_seconds: 0.4, daze_seconds: 0.6, start_grace_seconds: 2.0),
    mite: (speed: 50.0, hitbox: (3.0, 3.0), wobble: 0.3),
    pressure: (thresholds: [0.25, 0.5, 0.75], speed_factors: [1.0, 1.05, 1.1, 1.15],
               banner_seconds: 1.0, tempo_step: 0.06),
    closing: (warn_seconds: 1.0),
    blackout: (radius_tiles: 7),
    chain: (window_seconds: 1.2, nodes_per_step: 12, kill_steps: 1, max: 8),
    juice: (kill_freeze: 0.04, multi_kill_freeze: 0.08, counter_freeze: 0.1,
            kill_shake: 0.5, multi_kill_shake: 0.7, counter_shake: 0.85,
            kill_sparks: 8, counter_sparks: 14, pop_up_seconds: 0.6,
            life_lost_shake: 0.3),
    capsule: (seconds: 8.0, blink_seconds: 2.0),
    power_ups: (fast_charge_step: 0.25, fast_charge_max_steps: 2,
                long_arc_step: 2, long_arc_max_steps: 2,
                shield_blink_seconds: 1.0),
    clear: (flash_seconds: 1.0, wipe_seconds: 0.6),
    stage: (reference_efficiency: (0.6, 0.55), per_maze_seconds: 3.0,
            min_seconds: 165.0, max_seconds: 200.0,
            maze_min_seconds: 50.0, maze_max_seconds: 70.0,
            safe_start_seconds: 2.0),
    score: (node: 10, kill: 30, mite: 20, counter: 90, maxed_power_up: 1000,
            maze_clear: 1000, stage_clear: 3000, no_miss: 5000),
)
```

Cut keys: `slam`, `lockdown`, `duct`, `latch`, `surge`, `hob.scent_seconds`,
`skulk`'s duct timings, `hunters.last_nodes` and `last_nodes_factor`,
`power_ups.fleet_*` and `long_surge_*`.

## Decisions and reasons (#269, second PR: no boxing in)

- **One sticky chaser, picked by path.** Re-picking the nearest hunter
  every step would hand the chase back and forth, which looks like two
  hunters closing in. So the chaser keeps the job until it dies or a life
  is lost.
- **Patrollers go to corners, not at random.** The autopilot's play-outs
  run the real pack, so a patrol it can foresee keeps its checks honest,
  and corner to corner reads as a beat to the player.
- **Patrollers turn away rather than stop.** One standing in a corridor
  would still close it. Turning straight back is allowed for this one
  reason.
- **The bad autopilot looks ahead.** Delaying the perfect autopilot's
  presses by 0.25 s made it dither (it replans every frame from where the
  Hero is, and its presses land after the Hero has moved on), so it lost
  lives a person wouldn't. A slow player anticipates instead, so it plans
  from where its last press will have carried the Hero and adds its lag to
  every margin. Without the fumbles, at 0.25 s it loses one life in
  Stage 1.
- **Stage 2 is still hard for a slow player:** the bad autopilot loses 5
  lives there, mostly to Hob and Skulk in 2-1 and 2-2. It is reported,
  not checked, as #269 asks; the next playtest decides.

## Decisions and reasons (#269, first PR: the numbers)

- **The rule tests run at the #257 numbers.** The hunters', the Arc's and
  the station's unit tests time things to the frame (a hunter steps out
  0.3 s after its release, Hob walks 72 px/s). They now use
  `maze::tuning::rules()`, a fixed copy of those numbers, so they keep
  testing the rules while the balance moves. The shipped numbers are held
  by the Stage checks, the autopilot's play-throughs and
  `no_hunter_is_ever_faster_than_the_hero`.
- **The cap covers everything.** `hunters.max_speed` (58) now caps Mites
  and Warden's charge too, but the base speeds are set so it never bites:
  the test checks the raw numbers, so a later retune can't hide behind the
  cap.
- **Warden's charge is slow, not cut.** At 54 px/s it is still half as fast
  again as Warden walks, and it still has its flare, so it reads as a
  charge, but the Hero always outruns it.
- **The grace is the Hero's blinking.** "The start grace for every hunter"
  is done on the Hero's side: it blinks, untouchable, for 2 s from its
  first move in a maze and after a respawn, held full while it stands so
  waiting doesn't use it up. One rule covers both the maze start and the
  respawn.
- **The Arc strikes a whole tile.** Smaller contact hitboxes would also
  have made the bolt narrower, so the bolt now strikes any hunter whose
  centre is on a tile it crosses: forgiving both ways.
- **Auto-aim only looks along corridors from the Hero's tile.** It never
  fires round a corner, so lining up still matters; it only saves a player
  who forgot to press the way.
- **The Stage runs longer.** The layouts are unchanged, so a Hero a third
  slower takes about 3:00 a Stage at pace (the autopilot about 2:00). The
  length bands moved to match (`stage.min_seconds` 165 to `max_seconds`
  200, 50 to 70 a maze).
- **Mazes kept their shapes.** Only the hunters, release clocks and the
  Blackout flag changed in the Stage files. 1-1 no longer teaches Mites;
  2-3 does, with two.

## Decisions and reasons (#257)

- **Speed first.** The Hero goes from 5 to 8 tiles a second. 8 is about as
  fast as a 12 px grid stays readable on a 320×240 screen (a tile every
  0.125 s, several frames per tile at 60 Hz), and the turn buffer keeps
  cornering forgiving at that speed.
- **Hunters catch up rather than start fast.** Starting slower than the
  Hero keeps the five-second test fair and the first 10 s readable; the
  Pressure steps make the danger something the player causes and watches
  arrive.
- **The Arc, not a trap or a door.** A trap or a door slam asks the player
  to plan ahead; an Arc asks them to turn and act, which is the "running
  versus turning to fight" the issue wants. It's a line, not a blast, so
  aiming is routing. Unlimited, on a short recharge, so it's used all the
  time and never hoarded.
- **Fire where you press.** Letting the held direction aim the Arc means
  firing behind is one move, not a turn and a wait, which at 8 tiles a
  second would be too late.
- **Breakers and the surge are cut.** The Arc does their job (turning on
  the hunters) all the time instead of for 6 s a few times a maze, which
  was the part the user called not exciting.
- **Slam, lockdown, flaps, ducts and Latch are cut.** Each was a quiet,
  slow change to the maze that needed explaining. Closing tiles keep the
  idea that the station changes, but one-way (it only gets smaller), loud
  (klaxon, banner, blink, clang) and tied to the Pressure.
- **Mites are the swarm.** Speed and more hunters need something fast and
  numerous that dies easily, or the screen would fill with hunters the
  player can only run from. Mites are faster than the Hero but die to any
  Arc and don't come back, so a swarm is a threat and then a payoff.
- **Pressure counted in Nodes.** A clock would punish care, and the player
  couldn't do anything about it. Counting Nodes makes the tension the price
  of progress, and the Chain makes going fast worth that price.
- **The Pressure stays after a lost life.** Undoing it would make dying a
  relief valve, and the steps would replay their banners. Hunters go back
  to the Coil, so the respawn still gives breathing room.
- **Blackout only at Stage 2's MELTDOWN, and behind a flag.** Darkness
  adds tension but hides the routes the speed needs; at the very end of
  the darker Sumps' mazes it fits the station dying and the 2 → 3 short
  out, with everything dangerous still lit. The flag makes it cheap to cut.
- **Three mazes a Stage, 35–42 s each.** The issue asks for 30–40 s mazes
  and DESIGN.md for 2–2.5 minute Stages: three mazes of about 38 s plus
  short clears is about 2:05–2:10. The clear and wipe are shortened (1.0 s
  and 0.6 s) so the pace never drops for long.
- **Power-up letters kept.** Keeping F, L and S, now about the Arc, keeps
  the HUD readout and the Save's shape unchanged.
- **DESIGN.md's controls row and the glossary change with this doc.** The
  user asked for the fight-back tool in #257, so the Controls table names
  the Arc, and the glossary gains Arc, Chain, Pressure and Mite and drops
  Breaker, Slam and Surge.

### Decisions in slice A (#257: cut and speed up)

- **What went:** Slam and its pips, the lockdown cycle, flaps, ducts and
  the Hero's crawl, Latch, Breakers, the surge (grounding, fleeing,
  earthing and its bar), Hob's trail, the old Skulk's ducts, the speed cap
  below the Hero and the last-20-Nodes speed-up, with their tuning, tests
  and Stage-file keys (`ducts`, `lockdown_seconds`,
  `lockdown_first_seconds`, `surge_seconds`, `speed_factor`). The Stage
  files' cut tiles became Nodes. Sprites `c2_latch`, `c2_breaker`,
  `c2_flap`, `c2_grille` and `c2_strip_pips` are deleted. Sounds
  `SlamClang`, `SlamDud`, `DuctCrawl`, `LatchClank`, `GrilleRattle`,
  `BreakerThrow`, `Earth1`–`4` and `PowerUpSurge` are deleted (F1's
  `ArcDry`, `Kill1`–`8` and `PowerUpReach` replace the last three), and so
  are the `Surge` and `SurgeEnd` loops and the mixer's ducking, which only
  the surge loop used. F and L chirp with F1's `PowerUpCharge` and
  `PowerUpReach`.
- **`c2_grounded` went too**, once slice E's Ending vignette stopped
  drawing it. **What stayed for later slices:** `Klaxon` (the Pressure
  klaxon) and `ShutterThud` (Sinkhead's hatch in 1 → 2). Shutters came back as closing tiles in slice C.
- **A killed hunter** is a spark that runs home and forms again
  (`Pack::kill`, `HunterMode::Killed`). Only the Shield kills for now; the
  Arc (slice B) is the other way.
- **Skulk starts in the Coil** like Hob, and cuts ahead of the Hero as
  "Skulk: the cutter" says. Hob chases by the shortest path.
- **Latch's places in the Stage files** went to Skulk (1-3, 2-2) or a
  second Hob (2-3), and the release times are 1.5 s for the first Hob and
  2.5–4 s for the rest, so every maze has its hunters out early. Slice G
  sets the tables' hunters per step.
- **Power-ups:** the Save's keys are `fast_charge`, `long_arc` and
  `shield` now, so a Save from before #257 reads as fresh (its `fleet` and
  `long_surge` keys are unknown), as a HEADLONG Save did. F and L count
  their steps and show on the HUD but change nothing until slice B gives
  the Arc its recharge and range. The capsule still appears at half the
  Nodes until slice C moves it to ALARM.
- **The strip** shows the maze's name and the Node counter only; the Slam
  pips and surge bar are gone, and slices B and D add the Arc pip and the
  Chain. The counter's "under 20" pulse is a view constant now that the
  last-20-Nodes speed-up is gone.
- **The length check is held off until slice G.** #233's layouts at the
  new speed are short: at pace Stage 1 is 1:51 (1-1 28 s) and Stage 2
  1:54, and the autopilot clears them in 1:26 and 2:09. The check is
  `#[ignore]`d with that reason, and `stage_report` prints the numbers.
  Slice G lays out mazes for the doc's tables. Until then a Stage plays
  short of DESIGN.md's 2 minutes.
- **The autopilot** no longer models Hob's trail; every chaser counts by
  its shortest path. Warden's charge is nearly twice the Hero's speed now
  (180 px/s), so the Hero keeps 0.9 s clear of a charge lane instead of
  0.3 s. With that, both Stages clear with no life lost (2-3's right-hand
  column, under Warden's beat with Hob coming up it, was where the old
  margin lost one).

### Decisions in slice B (#257: the Arc)

- **The Arc is `arc.rs`** (the rules as plain data, and the systems) and
  **`arc_view.rs`** (the bolt, the sparks, the pop-ups and the strip's
  Arc pip). It fires before the hunters move, so a hunter it kills can't
  touch the Hero that frame.
- **Where it fires from:** the tile the Hero's centre is nearest. The bolt
  runs along that tile's centre line, from the tile itself to the far
  edge of the last tile it reaches, and a hunter dies if its 6 × 6 hitbox
  crosses that line. So a hunter more than half way out of a side
  corridor into the bolt's row is hit, and one still mostly in the side
  corridor isn't. Only hunters out in the maze die; ones in the Coil,
  its doorway or already sparks are left alone.
- **The bolt stops** at anything the Hero can't step onto: a bulkhead or
  the Coil's door. Slice C adds seals and holes, which are walls, so they
  stop it too with no change here.
- **The aim** is the way the stick or keys point, if that way is open from
  the Hero's tile, else the way the Hero faces. A press while recharging,
  and one before the first move of a maze, plays `ArcDry` and costs
  nothing; one during the respawn wait or the clear does nothing at all.
  The quiet `ArcReady` blip sounds when the recharge ends.
- **A lost life or a new maze leaves it ready**, with no bolt showing.
- **Juice** (all in `maze.juice`): a kill freezes 0.04 s (two or more by
  one bolt 0.08 s, a Warden counter 0.1 s) through the kit's
  `ImpactFreeze`, and shakes through the kit's `Shake`, whose strength is
  squared times 4 px, so 0.5, 0.7 and 0.85 give about 1, 2 and 3 px.
  It throws 8 Volt sparks (14 for a counter) out round a circle, and its
  score floats up 12 px over 0.6 s, Foam for a kill and Ember for a
  counter. Two or more kills by one bolt stack their pop-ups and add
  "X2 KILL" in Ember; the font has no ×. The sound is the burst for the
  Chain's multiplier as it scores (`Kill1` at ×1 to `Kill8` at ×8, since
  slice D), `MiteKill` for a Mite and `WardenCounter` for a counter.
- **The Hero's firing frame** (`c2_hero` 14–17, by the bolt's way) shows
  while the bolt does, and the muzzle (`c2_arc` 4–5) is turned from east
  to the way it fired.
- **Fast charge and Long arc work now:** the recharge is 1.2 s less
  0.25 s a step (0.7 s at the max), and the range is 8 tiles plus 2 a
  step (12 at the max).
- **The autopilot fires** whenever the Arc is ready and a hunter is in
  reach down any open way from the Hero's tile, the way that kills the
  most. Warden counts only while flaring or charging, or within 4 tiles,
  so it isn't shot walking its beat far off. It doesn't yet treat a
  hunter it can shoot as less of a danger when routing; its routes are as
  careful as slice A's. With it, both Stages still clear with no life
  lost: Stage 1 in 89.6 s with 23 kills, Stage 2 in 128.2 s with 35
  (`stage_report` now counts kills). The demo test also checks that the
  demo fires and kills in its 20 s.

### Decisions in slice D (#257: the Chain)

- **The Chain is plain data** (`maze/chain.rs`): the scoring path scores
  with `chain.points(base)` and then feeds it with `on_node` or
  `on_kill`, so the Node or kill that steps it up still scores at the old
  multiplier (the 12th Node is ×1, the 13th ×2). B landed first, so D
  wired the Arc's kills: each scores at the multiplier, picks
  `kill_burst(multiplier)`, then steps the Chain up; two kills in one bolt
  score at successive multipliers. The pop-up is Ember from ×4 up.
- **Multiplied:** Nodes, kills and the maxed Power-up's 1,000. Not the maze,
  Stage or no-miss bonuses. The Shield's kill scores nothing, so it
  doesn't feed the Chain either.
- **The window only runs while the maze runs:** it stands still while the
  Hero waits for the first press or to respawn. A lost life or the clear's
  flash ends the Chain, so each maze starts at ×1.
- **A ×1 Chain still has a window:** Nodes toward the first step are lost
  if it runs out, so the first step needs 12 Nodes in a stream too. Only a
  break from ×3 or more buzzes (`ChainBreak`); each step up chimes
  (`ChainUp`). Those two cues went in with this slice because they are
  one line each where the Chain changes; F2 wires the rest.
- **The strip:** "X4" (the font has no ×) right of the Node counter at
  x = 112, leaving room for slice C's lamps between them and slice B's Arc
  pip at the right. Ember from ×2 up with a 14 px bar under it that drains
  to its left; Steel and no bar at ×1. The digits pop to double size for
  0.15 s on a step up.
- **The balance figure** counts each maze's Nodes taken in one unbroken
  Chain (without kills): Stage 1 is 36,320 and Stage 2 30,640. An
  autopilot-played figure with kills, as "Scoring" asks, is left for the
  step 3 tuning pass.

### Decisions in slice C (#257: Pressure, Mites and closing tiles)

- **Pressure is `maze/pressure.rs`**: `Pressure` is plain data (the
  step, the banner, the flash and each closing tile's state), and
  `run_pressure` plays it after the Hero moves and before the hunters do.
  A step is due once `out ≥ threshold × total`, so a 130-Node maze reaches
  ALARM at its 33rd Node. Two steps due at once (only with the developer
  keys) come one after the other, each with its own hunters and tiles, and
  the banner shows the last.
- **What a step does, all at once:** `Klaxon` and its stinger, the banner
  for 1.0 s (Ember on a 22 px Dusk band, the large font at double size),
  an Ember flash over the bulkheads that fades over 0.4 s (0.25 s until step 3)
  (`pressure.flash_seconds`), and a 3 px shake (`pressure.shake: 0.87` in
  the kit's squared trauma). The speed-up is immediate, the step's
  hunters start their doorway wait, and its closing tiles start to blink.
  The strip's three lamps (`c2_strip_lamp`) sit at x = 40–56, between the
  Node counter and the Chain.
- **Speeds:** every walking hunter's speed is its own times the step's
  factor, capped at 96 px/s except for Mites. Warden's charge (180) and
  the sparks (240) don't change with Pressure.
- **The step's hunters** start in the Coil and leave one by one,
  `door_seconds` apart, the first at once. After a lost life every hunter
  the steps sent out comes back too, `door_seconds` apart after the last
  opening hunter's release, so the start stays as safe as the Stage check
  says; killed Mites stay spent. `Pack::reset` keeps the step and the dice.
- **Mites** are a fourth `HunterKind`, allowed in the opening hunters and
  in any step (Warden only opens). At each centre a Mite rolls the pack's
  dice (xorshift, seeded `0x5EED +` the maze's index); on a wobble it takes
  the second-best open way, by path length to the Hero, never straight
  back. Its hitbox is 4 × 4. A killed Mite is `Doing::Spent`: hidden and
  harmless for the rest of the maze. The Arc scores a Mite 20 with
  `MiteKill`; `MiteSkitter` plays when a step sends Mites out.
- **Closing tiles** parse as floor with the step they close at. Closed,
  a tile is `Tile::Closed`, a wall to everyone that isn't a bulkhead (so it
  doesn't change the bulkheads' autotiling, and the Arc stops at it). A
  tile closes when its blink is over, unless the Hero is in it or stepping
  into it; then it waits (`Closing::Held`) and closes as the Hero leaves.
  A new maze starts open; a lost life keeps what has closed.
- **The look:** Stage 1's seal (`c2_shutter`) shows its open frame from the
  start, blinks its Ember lamp at 8 Hz, then slams through its two closing
  frames to shut (0.06 s a frame). The seal's half is picked by the walls
  above the tile: an east-west corridor uses frames 0–7. Stage 2's cracked
  floor looks like plain grating until its step, so the player sees it
  only when it starts to blink (Ember and Clay, `c2_fall` 0–1), then it
  falls (2–3) and is a hole (4). `SealClang` or `FloorFall` and a 1 px
  shake as it closes. The Stage, not the file, picks the look.
- **A seal shutting on a hunter:** one stepping into the tile goes back to
  the centre it left and turns round; one stepping out carries on to where
  it was going; one standing on it is pushed back the way it came. A
  flaring or charging Warden stops. **A falling floor** kills every hunter
  on or entering the tile: it scores as a kill (Mites 20) at the Chain's
  multiplier, steps the Chain up, and sends `Killed`, so it gets the kill's
  sparks and pop-up, plus `HunterFall`.
- **The capsule appears at ALARM** instead of at half the Nodes.
- **Developer keys** `1`–`3` (with `debug_keys`) raise the Pressure to
  that step, even before the first move.
- **The Stage files** now list each maze's `steps:` from the tables
  (2-2's ALARM sends nobody until slice G's Warden wake-up). The six #233
  layouts get no closing tiles: slice G lays out new mazes with their
  tiles per step. The gallery has one closing tile per step and a Mite, and
  its steps send 2 Mites, a Hob and 3 Mites.
- **The Stage checks** now check reachability at every step (with the
  closing tiles of steps up to k closed, every open floor tile still gets
  back to the start, and the Coil still opens onto the maze), that no
  closing tile carries a Node, is the start or the capsule spot, sits next
  to the Coil door or lies on Warden's beat, and the ramp
  (`the_ramp_holds` in the hunters' tests).
- **The autopilot fights back in its play-outs.** With Hob and Skulk at the
  Hero's speed from MELTDOWN, slice B's autopilot could no longer clear
  2-1: its play-outs never fired, so every route to the last Node (a
  one-tile stub under the Coil door) was vetoed, and it circled for
  minutes. Now the play-outs fire the Arc by the same rule as the real
  shot whenever their copy of its charge allows, so a hunter it can shoot
  costs less than one it can't (the doc's "Attract Mode demo" rule). The
  play-outs' Mites don't wobble (`Pack::steady`), since the real dice
  can't be known ahead and a different guess each frame made the Hero
  dither. `VETO_SECONDS` went from 1.2 to 1.5 and `SPARE` from 0.3 to 0.4
  for the faster Mites. Both Stages clear with no life lost, but the
  margins are thin: nearby values lose a life or two. Slice G should
  re-check them on its new layouts.
- **Left for F2:** the tempo rising with each step (`pressure_tempo`) and
  the run-out song at MELTDOWN.

### Decisions in step 3 (#257: the juice and feel pass)

- **The balance band is a hard check now.** The autopilot's play of each
  Stage, no life lost, must pay 25,000–45,000 (`BALANCE_BAND`), checked on
  the two autopilot clear tests' own play-throughs, so no Stage is played
  twice. Before the pass it paid 50,650 and 47,290: it kills 75–85 hunters
  a Stage, not the 60 "Scoring" guessed, at ×4–×8. **Kills pay 30 (not 50),
  the Warden counter 90 (still triple) and a maze clear 1,000 (not
  2,000)**, and the autopilot now pays 42,430 and 39,550. The Chain is
  untouched: it is the Cabinet's main reward. `stage_report` prints the
  score, its kill share, and the old unbroken-Chain figure beside it;
  `Played.kills` counts every `Killed` (it missed multiplied kills).
- **What was missing from the Juice table, now in `maze/juice.rs`:**
  the one-frame Foam flash on the Hero's tile as the Arc fires; six Steel
  motes puffing out of a slamming seal, or six Clay bits of grating
  shrinking into the Sink where the floor falls (a new `TileClosed`
  message from `run_pressure`); and a lost life topped up from the kit's
  ~2 px shake to the table's 4 px.
- **2-3's spreading Volt cracks** (left by slice C): 36 floor tiles, picked
  evenly by path distance out from the Coil's door, crack in that order as
  the Nodes go out, each growing through `c2_crack`'s four frames at 45%
  alpha, over the floor and under the Nodes. They run from the Coil, as
  the 2 → 3 short-out's do, so the Transition picks up what the maze
  started. Looks only.
- **Tuned:** the Pressure flash lasts 0.4 s (0.25 s was gone before it
  read at speed), and kill sparks fly at 90 px/s for 0.35 s (70 and 0.3),
  so the burst clears the 12 px tile. The freezes, shakes and pop-ups stay
  as slice B set them: they read well in the held frames, and a freeze's
  length changes the autopilot's play.
- **Held frames for the screenshots.** `?snap` (with `?debug`) makes the
  game pause its clock on the first frame of each Pressure step and of the
  first bolt that kills in each Stage, and write `scroller.debug.snap`;
  `tests/web/stages.mjs` adds it for Cabinet 2, screenshots each held
  frame (`stages-2-1-alarm.png` … `stages-2-2-arc.png`), clears the key,
  and fails if any of the eight is missing. It holds the very frame,
  since at the test's 8× a frame is ~0.13 game seconds, longer than the
  flash and the bolt (`maze/snaps.rs`).

### Decisions in slice F2 (#257: the audio wiring)

- **Most cues were already sent** by the slices that added their events
  (B: the Arc's crack, dry click and ready blip, the kill bursts, the
  counter and the Mite tick; C: the klaxon, the stingers, the Mite skitter,
  the seal clang, the floor's fall and the hunter falling; D: Chain up and
  break). F2 checked each against "Sound and music" and the `Sfx` list:
  every rework sound but `PowerDown` has a sender, and `PowerDown` waits
  for slice H's Blackout.
- **The music follows the Pressure step, read every frame**
  (`station::cue_music`): `MusicTempo` is `1 + step × tempo_step` (1.0,
  1.06, 1.12, then 1.18 under the run-out song), and `MazeMusic.run_out` is
  on from MELTDOWN, in every maze of either Stage. Read from the step
  rather than sent as the step starts, so a new maze (back at step 0) and
  a lost life (which keeps the step) come out right with no extra code.
  The #233 rule (the Sumps' run-out for 2-3's last 30 Nodes,
  `RUN_OUT_NODES`) is gone.
- **The run-out song plays at 1.18, not its written tempo:** the climb
  carries on through MELTDOWN instead of dropping back.
- **The three faster renderings are made as the Stage starts**
  (`audio::maze::tempos_to_prepare` and `AudioBank::prepare`), so no
  Pressure step stalls a frame. That costs about 0.1 s natively, once a
  Stage, while the screen switches to the Stage.

### Decisions in slice G (#257: the six mazes)

- **New layouts for all six mazes**, built on a lattice of one-tile
  corridors round bulkhead blocks 2–4 tiles across one way (so loops are
  2–5 tiles a side that way), with full-width rows of 18–22 tiles as the
  straights to line hunters up in. Each maze has its own shape: 1-1 a
  spine under a top Coil, 1-2 a middle Coil, 1-3 a long beat loop under a
  top Coil, 2-1 a bottom Coil with the start at the top, 2-2 tall bands,
  2-3 a single-row Coil in the middle.
- **Closing tiles fill whole links** between two junctions (one to four
  tiles), so closing them never leaves a stub. A new check holds it: no
  dead ends at any step (the start aside, since 1-1's has one way out).
- **Nodes, at pace** (the greedy tour over the reference efficiency, plus
  3 s): 1-1 141 (41.5 s), 1-2 142 (39.7 s), 1-3 134 (41.5 s); 2-1 125
  (40.7 s), 2-2 127 (38.2 s), 2-3 142 (43.7 s). Stage 1 is 122.7 s and
  Stage 2 122.6 s. The tables' "Nodes" are now about what the layouts
  hold. The first guesses (~150 for the third mazes) didn't fit 45 s a
  maze at pace, and Stage 2's first layouts took the autopilot about
  2:40, so 2-1 and 2-2 lost about ten Nodes each.
- **`warden_wakes_at`** is in the Stage file: 2-2's Warden stands still on
  the first tile of its beat until ALARM (`Pack::asleep`), and the
  autopilot counts it only where it stands. Blackout's flag waits for
  slice H.
- **1-3's five tiles under the Coil's door are bare.** The autopilot left
  those Nodes for last and then circled for over a minute: they are on
  Warden's beat, where every killed hunter comes back out.
- **The Stage checks** now hold the layout rules: no dead ends at any
  step, corridors one tile wide, every inner bulkhead block at most 4 tiles
  across one way and 12 the other, at most a tenth of the floor bare, and
  a straight of 6 or more. The tables check each step's hunters and
  Warden's wake-up. The length check is no longer ignored.
- **The autopilot** gets a 3 px margin round the Hero in its play-outs
  (`TOUCH_MARGIN`): the real Mites wobble away from the play-outs' steady
  ones, and near misses there were the pincers that cost it lives.
  `VETO_SECONDS` is 1.2 again and `SPARE` 0.5. Both Stages clear with no
  life lost, Stage 1 in 130.2 s (34 kills) and Stage 2 in 134.3 s (68
  kills). The margins are still thin: SPARE 0.4 or 0.6, or VETO 1.5,
  each lose a life or two. Holding the Arc until a hunter is close made it
  worse and was dropped.
- **Not done here:** 2-3's spreading Volt cracks (looks only) are left
  for the juice pass, and the gallery keeps its #233 layout (its stubs are
  outside the layout rules, which hold the six Stage mazes only).

### Decisions in slice H (#257: the Blackout)

- **The flag** is `blackout: true` in the Stage file, on 2-2 and 2-3 (and
  the gallery, so the key `3` shows it). `Station::dark` is a Blackout
  maze at MELTDOWN, so a lost life keeps the dark, as the Pressure is kept,
  and the next maze starts lit. `PowerDown` sounds as MELTDOWN starts in a
  Blackout maze. During the wipe the lights are on.
- **The dark is a mask** (`maze/blackout.rs`) of 6 px Dusk cells over the
  maze and the hunters (z 4.5), under the Hero (5), the Arc's bolt and kill
  sparks (5.5–5.6), the capsule (6), the banner and the strip. A cell's
  darkness is 0 within 4 tiles of the Hero, rising to 1 at 5 tiles
  (`maze.blackout.radius_tiles: 5.0`, `edge_tiles: 1.0`). Half-tile cells
  make the hole round enough at 320×240 and keep it to 1,872 sprites.
- **Above the dark:** each Node left shows as a 2 px Volt speck at 45%
  (`node_alpha: 0.45`), so the maze's shape is still hinted by its Nodes;
  each hunter out in the maze shows as two Foam eye dots ahead of its
  centre (closer together for a Mite), and a flaring Warden's eyes double
  in size. The bulkheads' Steel rims at the edge aren't drawn separately:
  the soft edge shows them dimmed, and that read well enough.
- **The Arc lights its corridor** for 0.3 s (`maze.arc.blackout_light_seconds`):
  the Hero's tile, every tile the bolt crossed, and the tiles either side
  of them, so the corridor's walls show and not only the bolt.
- **The autopilot doesn't see the dark:** it is drawn only, so the
  Stage checks and the autopilot's play-throughs are as in slice G.
- **Does it read at speed?** In the browser at MELTDOWN (2-3 in a full
  Stage run, and the gallery with `3`), the lit circle, the Node specks and
  the eyes read clearly: the player can see where the Nodes left are and
  where the hunters are coming from, but not the routes far off, which is
  the tension the doc wants. Cutting it is one flag per maze.

## Still true from #233

The first build's decisions that #257 doesn't touch, in short (the full
text is in [retired/2-maze-233.md](retired/2-maze-233.md)):

- **A sealed station, cleared deck by deck,** and the Hero loses the Wren
  at the lip, where Cabinet 3 finds it.
- **One screen a maze,** so every Node and hunter is in view.
- **The Hero keeps running,** unlike UNDERFIELD next door, where the Hero
  stops, digs and plans.
- **Hunters wait for the first press,** so a player who stops to look isn't
  punished.
- **Each hunter has its own rule, and no shared timer.**
- **Nodes stay out after a lost life.**
- **No wraparound tunnel.**
- **The hunters are plain data in one `Pack`** (`maze/hunters.rs`); a touch
  is the hunters' hitbox overlapping the Hero's, sent to the kit as a
  `HeroStruck`. An invincible Hero (`?invincible`) and a demo's Hero are
  never touched; a demo's Hero still fires and kills.
- **With no way to the Hero at all,** a hunter takes any open way on rather
  than stand.
- **The wipe swaps the maze half way,** behind a Dusk curtain.
- **The clear's Foam flash is a plate over each bulkhead** (`FlashPlate`).
- **The autopilot plays the real hunters forward** and looks past the
  route for a way that stays clear (#248); play-throughs run the App on one
  thread, so they come out the same on every machine.
- **The browser check's times are not the pace:** `stages.mjs` plays at
  `time_scale=8`, so Cabinet 2's clear times stay unchecked there.
- **The Transitions** (slices G1 and G2), **the demo** (G3) and **the
  marquee and HEADLONG's removal** (H) stand as built.
