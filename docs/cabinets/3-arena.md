# Cabinet 3: BREACH LINE, the twin-stick arena

The design that issue #272 builds. It replaces UNDERFIELD, the dig-and-trap
tunneler ([retired/3-tunneler.md](retired/3-tunneler.md)), after the
playtest of 2026-12-19: "cab 2 is good. lets start reworking 3, i just dont
like it." The user picked a **twin-stick arena** from the ideas in #232.

Terms are from [GLOSSARY.md](../../GLOSSARY.md), and the settled design is in
[DESIGN.md](../DESIGN.md). "As in Cabinet 2" means the
[GROUND FAULT](2-maze.md) rule applies unchanged. The user can override
anything here by commenting on #272.

**Marquee name.** **BREACH LINE**, picked by the project manager on #272
from the three names the design PR offered (the others were **DEADLIFT**
and **TAKEBACK**; see [Marquee name](#marquee-name)). This doc also calls
it "the arena", and code and tuning use the genre name `arena`, as the
other Cabinets use theirs.

**Where things live.**

- Keys starting `arena.` go in `assets/tuning.ron`. The section is at the
  end of this doc. Inside an enemy's own section, keys are written short:
  `lurcher.speed` means `arena.lurcher.speed`.
- The code goes in `src/cabinets/arena/`, behind `?arena` until the
  Transitions slice makes it Cabinet 3 for everyone.
- The arenas go in `assets/stages/arena-1.ron` and `arena-2.ron`, five to a
  Stage, plus `arena-gallery.ron`.
- Sprite sizes are given here so the sprite files can match them. The sizes
  live in the sprite files, not in tuning.

## What the last Cabinets taught

GROUND FAULT was reworked twice (#257, #269) before the user called it
good. Its lessons are hard rules here, from the first build:

- **The five-second rule.** The goal is obvious within 5 seconds without
  reading anything. #233's version passed this; HEADLONG (#223) didn't.
- **Tension from escalation and juice, not from unfairness.** #257 made
  GROUND FAULT tense with Pressure steps, kills and the Chain; then #269
  had to halve it, because "enemies move faster than you do and box you
  in".
- **Fair from the first play:**
  - **No enemy is faster than the Hero,** at any point, unless the move is
    telegraphed and short. Enemy shots are slower than the Hero too. A test
    holds every speed times the Stage's speed factor below the Hero's.
  - **No cheap spawns.** Every enemy arrives through a Breach that glows
    for a second first, and a Breach never opens near the Hero.
  - **Blinking safety after a respawn,** and the enemies near the Restart
    Point are cleared away before the Hero reappears.
  - **No boxing in.** Enemies are slow, few at a time (a cap on how many
    are alive), and the Blowout clears a ring round the Hero on demand.
- **A human proxy, not just an autopilot.** "The autopilot clearing it
  proves nothing about a human" (#269). A deliberately bad autopilot must
  clear Stage 1 losing at most 2 lives.

UNDERFIELD itself was never liked in play, so nothing of its gameplay
carries over. Its place in the story, its palette and its wreck do.

## The one-line pitch

**Drop into the Static's holding pits, gun down everything that crawls out
of the Breaches, and get the Strays it took to the cage before its Reelers
drag them under.**

## The five-second test

Arena 1-1 is built so a player knows what to do within 5 seconds without
reading anything:

1. The Hero stands on the cage pad at the bottom of the arena, facing up
   into the open floor. The Wren's wreck burns at the right. Nothing moves
   until the first press.
2. At the first press, a Breach in the top wall glows Ice and rumbles, and
   a second later three Lurchers shuffle out of it, slowly, straight at the
   Hero: Foam-outlined hulls with Ice eyes. Ice is the colour of the Static
   and of danger, so they read as the enemy.
3. A player who presses A, the obvious button, fires a stream of Ember
   darts the way the Hero faces, which is up, at the Lurchers. They flash,
   burst and pop their scores. The enemy counter in the strip ticks down:
   **3, 2, 1**.
4. A Stray stands to the left, a small figure waving its arms in Sprout,
   the colour of everything safe, with a bobbing "!" over it. Walking into
   it sends it running to the cage with a chime and a "+500". That's the
   other half of the game, and it's two steps from where the Hero starts.
5. When the last enemy bursts, the cage's lamp turns Sprout and an arrow
   points at it. The Hero steps on, and the cage drops to the next arena.

## Why it's fun (the rules behind every number)

1. **Shooting is always on tap.** Holding A fires a fast stream of darts.
   Kills are frequent, quick and loud: a flash, a burst, a score pop-up,
   and a short freeze on the big ones.
2. **Aim is a choice, not a fight with the controls.** The darts go where
   the Hero faces; holding A locks that aim so the Hero can back off or
   strafe while firing. A gamepad's right stick aims freely, as a true twin
   stick. A gentle aim assist bends a dart onto an enemy it nearly points
   at.
3. **The arena gets worse in surges.** Each wave comes in two to four
   surges, each announced by Breaches glowing, and each bigger than the
   last. The end of every wave is its busiest part.
4. **The Strays are a reason to move.** Standing in a corner and firing
   is safe-ish; the Strays are out on the floor, and the Reelers go for
   them. Saving them pays points, charges the Blowout, and saving every
   Stray in a wave drops a Power-up.
5. **The Blowout is the way out of a bad spot.** B blasts a ring round the
   Hero that kills the small enemies, hurts the big ones and wipes out
   shots. It recharges slowly, and every Stray saved half-fills it, so
   rescuing feeds survival.
6. **Each enemy has one rule the player can read:** Lurchers walk at you,
   Skitters dart in loose flocks, Reelers go for the Strays, Spitters keep
   their distance and spit, Plodders soak up shots and split, and Tethers
   string a live wire across the floor.
7. **Everything is announced.** A Breach glows before it opens, a Spitter
   swells before it spits, a Tether's wire flickers before it goes live,
   and a surge sounds a horn.
8. **A lost life dents.** Kills, rescues and surges so far stay; the Hero
   comes back on the cage pad, blinking, with the area round it cleared and
   the Blowout full.

**What it isn't.** The genre's conventions are a single-screen arena, an
eight-way Hero who shoots in any direction, waves of enemies, and people to
rescue for points. Some features belong to specific arena shooters and are
left out on purpose: no enemy that turns rescued people into monsters, no
indestructible giants that wander the arena, no electrified posts strewn in
the opening seconds, no rescue bonus that climbs a fixed ladder through the
wave, no prizes or keys on a game-show floor, no multiplier tokens dropped
by kills, no neon grid, and no specific game's enemies, rooms or layouts.
Ours has its own enemies, a rescue tied to the Blowout and the Power-ups, the
cage between arenas, Reelers dragging Strays to a Breach, and its own pits.

## Premise

> The Sink isn't just a crater. Under its floor the Static has dug its
> **holding pits**: chambers where its machines bring what they take, and
> what they took from the coast includes people. The Hero lands on the
> Sink's floor beside the burning Wren, beside one of the Static's freight
> cages, and rides it down into the pits. Arena by arena, the Hero guns
> down what comes out of the walls and gets the **Strays**, dazed and
> wandering, into the cage. Stage 1 clears the **Holding Pits** under the
> Sink. Stage 2 goes through the **Root Halls**, the chambers the Static
> has dug round the Spire's footings. The last cage rides up a shaft beside
> the tower and opens at its foot.

The Hero keeps the lance from GROUND FAULT, rewired to fire a stream of
darts instead of one bolt (the Arc was the lance's charge fired all at
once). The place is still called **the Underfield**: Cabinet 4 says "with
the Underfield's floor just below", and that stays true.

### 2 → 3

The start of GROUND FAULT's 2 → 3 Transition stays as it is: the last Node
of maze 2-3 goes out, the station shorts out, the floor gives way, the
camera tilts to side-on and the Hero slides down the Sink's spoil wall to
its floor, where the Wren lies burning (`src/screens/transition/shortout.rs`
and `sink.rs`). Two things change at the end:

- **The floor is the arena's.** When the Hero lands, the camera tilts back
  from side-on to overhead (the 1 → 2 tilt, run the same way), and the
  shaft floor folds down into arena 1-1 seen from above: the Wren's wreck
  at the right (`c3_wreck_top`), the cage pad below the Hero.
- **The caption** reads "BREACH LINE / CABINET 3 TWIN-STICK ARENA".

Then Cabinet 3's Stage Card, and Stage 1 opens on arena 1-1 without a cut.

### 3 → 4

The Transition's opening changes; the rest runs as now
(`src/screens/transition/climb.rs`):

- **Side-on, at the Spire's foot,** the cage rises out of a shaft in the
  ground and stops with a clank. Its gate slides open and the Hero steps
  out. The Strays saved in Stage 2 (up to six, drawn small) climb out
  behind it and scatter off to the left, away from the tower, which is
  what the rescue was for.
- Then, as now: the Hero runs to the wall, jumps, grabs hold, and the view
  pans up into HIGHWIRE's colours. The first caption is BREACH LINE's lit
  marquee over "CLEAR!".

## Screen

- The screen is 320×240. The shared HUD strip takes the top 12 px, as in
  every Cabinet.
- **The arena is 26 × 18 tiles of 12 px**, x ∈ [−156, 156],
  y ∈ [−108, 108], the same frame as GROUND FAULT's maze. The tiles are for
  laying out walls and cover; the Hero and the enemies move freely, not on
  the grid. The whole arena is on screen and the camera never moves (it
  only shakes).
- **The arena strip** is the 12 px band under it (y ∈ [−120, −108]), left
  to right:
  - the arena's number and name ("1-2 SORTING PIT");
  - the **surge pips**: one per surge in the wave, Ice until that surge has
    come, then Foam;
  - the **enemy counter**: a small enemy icon (`c3_strip_enemy`) and "07",
    the enemies left in the wave, counting surges still to come. Under 4 it turns Ember and pulses;
  - the **Stray counter**: a small Stray icon and "2/3", saved of the
    wave's total;
  - the **Blowout meter** at the right: a bar that fills Ember, and flashes
    Foam with a blip when it's full.
- **Pop-ups:** a kill's score floats up from where it died in Foam for
  0.6 s. A Stray saved pops "+500" in Sprout; a Stray lost to a Reeler pops
  "LOST" in Ice.
- **The surge banner:** a short horn and the arena walls flash Ice for
  0.3 s; the last surge of a wave also shows **LAST SURGE** across the
  middle in the large font, Ember on an Umber band, for 1.0 s. Play doesn't
  stop under it.

## Palette

Cabinet 3 keeps its palette (`PALETTES[2]`): its earth tones suit the pits,
and a new one would only be a recolour. Foam and Ember match the other
Cabinets, so the Hero looks the same across the Run.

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
| Floor | Umber, with Bark grit and Ochre scuffs |
| Walls, the pit's rock | Bark slabs with Ochre lit edges on top and left |
| Cover (pillars, spoil heaps, crates) | Ochre and Bark; Iron for the Static's crates and the Spire's roots (Stage 2) |
| The cage and its pad | Iron frame; its lamp Ice while the wave runs, Sprout once it's clear |
| Breaches | Bark cracks in a wall or the floor; Ice glow while they warn |
| Hero | Foam suit, Sprout visor; the darts and the Blowout are Ember |
| Strays | Foam faces, Sprout clothes; the "!" over them is Sprout, Ice when a Reeler is after them |
| Enemies | Ochre or Iron hull with a Foam outline and Ice eyes and seams |
| Enemy shots, Tether wires, warnings | Ice (with a Foam core for shots) |
| Power-up capsules | the shared kit capsule |

- **Ice is the Static and danger:** enemies' eyes and seams, shots, live
  wires, glowing Breaches.
- **Sprout is safe:** the Strays, a cleared cage, the Hero's visor.
- **Ember is the Hero's:** the darts, the Blowout, the meter.
- Foam outlines mark everything that moves on its own; walls and cover
  never have one.

## Controls

| Input | The arena |
|---|---|
| Move (WASD/arrows, D-pad, left stick) | move in eight directions (any direction on a stick) |
| A (Space, Z) | **fire**: hold for a stream; while held, the aim stays locked |
| B (`;`, X) | **Blowout**: a blast round the Hero, when charged |
| A+B together | both at once; nothing special |
| Right stick (gamepad) | aim and fire in that direction, any angle |
| Mouse (desktop and web, optional) | point to aim; left button fires, right button sets off the Blowout |
| Start | pause |

**Aim with Move, A and B only** (keyboard, D-pad, left stick):

- The Hero faces the last way it moved, in eight directions (any angle on
  a stick). It starts each arena facing up.
- **Pressing A fires that way.** A tap fires one dart; holding A fires a
  stream at 7 darts a second.
- **While A is held, the aim is locked** to the way the Hero faced when A
  went down. The Hero can move anywhere, including backwards, and the
  stream keeps going the locked way. The Hero's sprite keeps facing the
  aim, so the lock is visible. Releasing A unlocks it; the next press
  takes the Hero's current facing.
- **Aim assist:** a dart fired within 15° of an enemy that is within
  160 px goes straight at the nearest such enemy instead
  (`arena.aim.assist_degrees: 15.0`, `assist_range: 160.0`). It makes
  eight-way aim forgiving on keyboard, where diagonals are coarse.

**The right stick** is a true twin stick: past half-way, the Hero fires a
stream in the stick's direction, at any angle, whatever the left stick does
and whether A is held or not. The sprite faces the stick. The aim assist
uses 6° for the stick (`aim.stick_assist_degrees: 6.0`). With the right
stick idle, A works as above.

**The mouse** (desktop and web, its own slice, the first thing cut if it
causes trouble): once the mouse moves over the canvas, the aim points from
the Hero to the cursor, drawn as a small Ember crosshair; the left button
fires and the right button sets off the Blowout. The A key or any pad
input takes the aim back, and the crosshair hides until the mouse moves
again. The direction keys don't, so WASD and the mouse play together, as
on any desktop twin-stick (decided in slice B). The mouse also lets go
when the cursor leaves the canvas. No aim assist.

**Why this aim, and not firing the way the Hero moves.** Firing always the
way you move means you can't run from what you're shooting, which turns a
twin-stick arena into a game of backing into corners. A held-lock gives a
keyboard player the strafe, and it's still one button: a player who never
learns the lock fires the way they face, which is the five-second
behaviour. The issue named this scheme as an example; it fits.

**Why B is the Blowout, and not a second fire button.** Two buttons that do
the same thing (GROUND FAULT's Arc) suit a game with one verb. Here
firing is constant, so the second button earns its place as the panic
button, the thing that makes a crowd survivable and ties the Strays to
survival.

This Cabinet departs from DESIGN.md's old on-foot row (A jump, B fire):
there is nothing to jump. The Controls table in DESIGN.md gives it its own
column.

## The Hero

The same pilot from above, a 12×12 sprite (`c3_hero_top`), drawn from
GROUND FAULT's `c2_hero` and recoloured (Foam suit, Sprout visor), with
eight facings.

| Property | Value | Key |
|---|---|---|
| Speed | 72 px/s, the same in every direction (diagonals normalized) | `arena.hero.speed: 72.0` |
| Hitbox | 5×5, centred, smaller than the sprite | `hitbox: (5.0, 5.0)` |
| Hit-stop on losing a life | 0.15 s | `hit_stop_seconds: 0.15` |
| Respawn | on the cage pad, 0.8 s after the hit | `respawn_delay_seconds: 0.8` |
| Grace | blinking and untouchable for 2.0 s from its first move in an arena and after a respawn | `grace_seconds: 2.0` |

- The Hero slides along walls and cover rather than stopping dead, so a
  diagonal into a wall keeps moving along it.
- **Before the first press of each arena, and after a respawn,** nothing
  moves until the first press. The first surge's Breaches start to glow at
  the first press.
- The Hero passes through Strays (and saves them) and through its own
  darts. Enemies block nothing; touching one costs a life.

## Darts

| Property | Value | Key |
|---|---|---|
| Rate | 7 a second while A is held (or the right stick is out) | `arena.dart.rate: 7.0` |
| Speed | 260 px/s | `speed: 260.0` |
| Damage | 1 | `damage: 1` |
| Size and hitbox | 4×4 sprite, 4×4 hitbox | `hitbox: (4.0, 4.0)` |
| Lifetime | until it hits an enemy, a wall or cover | — |

A dart that hits flashes the enemy white (the kit's hit flash) and stops.
Darts never pierce, Spread's included, so a crowd takes a stream to clear.
Darts pass over Strays.

## The Blowout

- **B fires it** when the meter is full: an Ember ring expands from the
  Hero to 56 px over 0.2 s (`arena.blowout.radius: 56.0`,
  `grow_seconds: 0.2`).
- **Everything inside the ring** takes 3 damage (`blowout.damage: 3`), so it
  kills Lurchers, Skitters, Reelers and Spitters outright, and dents a
  Plodder or a Tether. Enemy shots inside it vanish.
- **The meter** recharges from empty in 15 s (`blowout.recharge_seconds:
  15.0`). Each Stray saved adds half a meter (`blowout.stray_charge: 0.5`).
  The meter is full at the start of every arena and after every respawn.
- A press with the meter not full does nothing but a dry click.
- Juice: a 0.05 s freeze, a 3 px shake for 0.2 s, and a Foam flash on the
  Hero.

## The arena

### Tiles

Each arena is a 26 × 18 grid of 12 px tiles in its Stage file, drawn with
one character a tile:

| Char | Tile | Behaviour |
|---|---|---|
| ` ` | floor | open |
| `#` | rock | the pit's wall; blocks everything |
| `o` | cover | a pillar, spoil heap or crate; blocks the Hero, enemies and every shot |
| `w` | wreck | the Wren's wreck (arena 1-1 only); cover, drawn as the wreck and its flames |
| `C` | cage pad | floor; the cage stands here. The Hero's start and Restart Point, and the way out |
| `B` | Breach | a crack in a wall tile (or the floor) where enemies come out; numbered in the file's `breaches:` list by reading order, `B0` first |
| `s` | Stray | floor; a Stray starts here |
| `t` | Tether | floor; a Tether pylon stands here from the start of the wave |

The outer ring of every arena is rock, with Breaches in it. Floor Breaches
are allowed in Stage 2.

### Waves and surges

An arena holds one **wave**. The wave comes in **surges**, listed in the
Stage file:

```ron
surges: [
    (enemies: [(kind: "lurcher", count: 3)], breaches: [0]),
    (enemies: [(kind: "lurcher", count: 3), (kind: "skitter", count: 4)], breaches: [1, 2]),
],
```

- **The first surge** starts at the Hero's first move.
- **The next surge** starts when the current one is down to 2 enemies or
  fewer (`arena.surge.next_at_left: 2`), or 8 s after the current one
  started (`surge.max_gap_seconds: 8.0`), whichever comes first. So a
  player who kills fast brings the next surge sooner, and a player who
  hides doesn't stall the wave.
- **A surge is announced:** its Breaches glow Ice and rumble for 1.0 s
  (`breach.warn_seconds: 1.0`), and the horn sounds. Then each Breach lets
  its share of the surge's enemies out, one every 0.3 s
  (`breach.release_gap_seconds: 0.3`), split round-robin between the
  surge's Breaches in the order listed.
- **No Breach opens near the Hero.** A Breach within 72 px of the Hero
  (`breach.min_hero_distance: 72.0`) when it would release holds its
  enemies until the Hero is further away; if the Hero is still near after
  1.0 s, they come out of the surge's furthest Breach from the Hero instead,
  after its own 1.0 s glow.
- **At most 14 enemies are alive at once** (`arena.max_alive: 14`). A
  Breach holds its enemies while the arena is full. Stage files are drawn
  so this is a backstop, not a rule the player meets.
- **The wave is cleared** when its last surge has come out and every
  enemy is dead, Tethers included.

### Clearing a wave

1. The last enemy bursts with a bigger freeze (0.08 s). The Breaches crack
   shut. Any Strays still on the floor walk to the cage by themselves
   (scoring nothing). Capsules on the floor stay until they time out.
2. The clear bonus scores, and "CLEAR" shows over the arena for 1.0 s. The
   cage's lamp turns Sprout and an Ember arrow bobs over the pad.
3. **The Hero walks onto the pad** whenever the player likes. The cage's
   gate shuts, it drops (or, at the end of Stage 2, rises) and the view
   wipes to the next arena over 1.2 s (`arena.clear.ride_seconds: 1.2`).
   The Hero stands on the next arena's cage pad, facing up.
4. The fifth arena's ride is the Stage clear (`StageCleared`): Stage 1's
   leads to the Stage Card, Stage 2's into the 3 → 4 Transition.

The cage pad is always on the arena's bottom edge in Stage 1 (the cage
comes down through the roof of the next pit and stands at its foot) and on
any edge in Stage 2.

## Strays

The people the Static took from the coast, dazed, in work-worn Sprout
clothes: 8×10 sprites (`c3_stray`, four looks).

- A Stray **wanders slowly** round its start tile (12 px/s,
  `arena.stray.speed: 12.0`, within 2 tiles, `wander_tiles: 2`), waving
  now and then. A Sprout "!" bobs over it.
- **The Hero saves a Stray by touching it.** It chimes, pops "+500", and
  the Stray runs for the cage at 60 px/s (`stray.run_speed: 60.0`), safe,
  and climbs in. The Blowout meter gains half a charge.
- Only Reelers can take a Stray. Nothing else hurts it, and shots pass
  over it.
- **Saving every Stray in a wave** (none lost) drops a Power-up capsule
  where the last one was saved, and "ALL SAFE" pops in Sprout with a
  bonus.
- The Strays saved in each arena ride in the cage, and the 3 → 4
  Transition shows Stage 2's coming out of it at the Spire's foot.

## Enemies

The Static's machines in the pits: crawling, scuttling shapes of Ochre or
Iron hull, Foam outline, Ice eyes and seams. Every one comes out of a
Breach, except Tethers, which stand in the arena from the start.

| Enemy | Its rule | Speed | HP | Score | First seen |
|---|---|---|---|---|---|
| **Lurcher** | walks straight at the Hero | 30 px/s | 1 | 100 | 1-1 |
| **Skitter** | darts at the Hero in loose flocks | 52 | 1 | 150 | 1-2 |
| **Reeler** | goes for the Strays and drags them to a Breach | 40 (dragging 20) | 2 | 300 | 1-3 |
| **Spitter** | keeps its distance and spits a slow glob | 26 | 2 | 250 | 1-4 |
| **Plodder** | slow, tough, splits into two Skitters | 22 | 6 | 300 | 2-1 |
| **Tether** | a pylon; with its partner, strings a live wire | — | 3 | 200 | 2-2 |

**Rules every enemy keeps:**

- It moves freely and slides round walls and cover by steering toward the
  next tile of its shortest path to its target (the floor tiles' grid,
  eight-way, cover and rock as walls), so nothing gets stuck on a pillar.
- Enemies keep a little apart: each is pushed gently away from any other
  closer than 10 px (`arena.enemy.spacing: 10.0`), so a crowd spreads out
  instead of stacking into one sprite.
- **Speed:** its base speed × the Stage's speed factor (`arena.stage.
  speed_factors: [1.0, 1.1]`). The fastest, a Skitter in Stage 2, moves
  52 × 1.1 ≈ 57 px/s, below the Hero's 72. A test holds every base speed
  times the top factor below the Hero's speed, and every shot speed too.
- Hitboxes are smaller than the sprites (a third smaller each way).
- A killed enemy bursts with the kit's burst (Ice and Foam sparks) and pops
  its score.

**Lurcher: the walker.** 12×12. At every step it heads for the Hero by
its shortest path. It's slow enough to outwalk with ease, and dangerous
only in numbers. It's the first enemy and the most common.

**Skitter: the flock.** 10×10. It moves in darts: 0.5 s of travel toward
the Hero at 52 px/s, then a 0.25 s stop (`skitter.dash_seconds: 0.5`,
`pause_seconds: 0.25`). At each new dash it picks its heading toward the
Hero turned by up to 35° either way from the Stage's seeded random stream
(`skitter.wobble_degrees: 35.0`), so a flock spreads and comes in from a
fan of angles, loosely. It comes in fours and sixes, and a stream of darts
across a flock is a big score.

**Reeler: the snatcher.** 14×12, with a hooked Iron arm. It heads for the
nearest Stray not already being taken (one Reeler a Stray). When it
reaches it, it hooks on (the Stray's "!" turns Ice and flashes) and drags
the Stray toward its nearest Breach at 20 px/s
(`reeler.drag_speed: 20.0`). If it gets there, both drop into the Breach:
the Stray is lost ("LOST" in Ice, a falling tone). **Shooting the Reeler
dead at any point frees the Stray,** who is saved on the spot (the usual
+500 and Blowout charge, plus 200 for the rescue, `arena.score.snatch_save:
200`). With no Strays left to take, a Reeler walks at the Hero like a
Lurcher. Touching a Reeler costs the Hero a life, as with any enemy.

**Spitter: the gunner.** 14×14, a squat body with an Ice sac. It walks to
keep 100–140 px from the Hero (`spitter.range: (100.0, 140.0)`) along
its shortest path. When it's in that band and has a clear line, it stops,
swells for 0.6 s (`spitter.warn_seconds: 0.6`: the sac glows and grows),
and spits one Ice glob at where the Hero is now. The glob flies at 60 px/s
(`spitter.shot_speed: 60.0`), slower than the Hero, until it hits a wall
or cover. Then 2.0 s until it can spit again (`spitter.reload_seconds:
2.0`). At most two of its globs are in the air at once.

**Plodder: the tank.** 20×20, an Iron dome. It walks at the Hero at
22 px/s and takes 6 hits, flashing each time, with cracks showing from
3 hits down. When it dies it bursts into two Skitters, which stand
dazed for 0.5 s (`plodder.split_daze_seconds: 0.5`) before they dart, so
the split is never a cheap hit. The Skitters pay their own scores.

**Tether: the wire.** 12×12, an Iron pylon with an Ice cap, standing on a
`t` tile from the start of the wave. Tethers come in pairs (listed in the
Stage file's `tethers: [(0, 1)]`). Every 3.0 s (`tether.cycle_seconds:
3.0`) a pair's wire flickers as a dotted Ice line for 0.8 s
(`tether.warn_seconds: 0.8`), then is live, solid and crackling, for
1.2 s (`tether.live_seconds: 1.2`). A live wire costs the Hero a life on
touch; enemies, darts and Strays pass through it. Killing either pylon
breaks the wire for good. A pylon doesn't move or shoot.

**The finer rules** (for the enemies slice):

- "Shortest path" is through the arena's floor tiles as they are, eight-way,
  never cutting a cover tile's corner, with ties broken up, left, down,
  right.
- Enemies come out of a Breach facing into the arena, and can't be hit or
  hurt the Hero for the first 0.2 s, while they climb out
  (`arena.breach.emerge_seconds: 0.2`).
- An enemy can't go back into a Breach except a Reeler with a Stray.
- A Spitter with no line to the Hero in its band walks its path until it
  has one.
- A Reeler whose Stray is saved by the Hero before it arrives picks the
  next nearest free Stray.

## Power-ups

The shared kit capsule (10×10, in Cabinet 3's colours, with its letter). A capsule drops in
two ways:

- **ALL SAFE:** saving every Stray in a wave drops one where the last
  Stray was saved.
- **Marked enemies:** a Stage file can mark one enemy in a surge as a
  carrier (it flashes Sprout); killing it drops a capsule. Waves with no
  Strays use this so they still give a Power-up.

A capsule stays 8.0 s (`arena.capsule.seconds: 8.0`) and blinks for its
last 2.0 s. The Hero takes it by walking over it. The letter is the next
in the cycle S, R, W, skipping any already at its max. Power-ups carry from
Stage 1 to Stage 2 in the Save and clear at the Cabinet Transition, as
DESIGN.md says.

| Letter | Power-up | Effect | Max | Key |
|---|---|---|---|---|
| **S** | Spread | level 1: three darts at −10°, 0, +10°; level 2: five, at ±10° and ±20° | 2 levels | `arena.power_ups.spread_degrees: 10.0`, `spread_max: 2` |
| **R** | Rapid | fire rate +2 darts a second per level | 2 levels | `rapid_step: 2.0`, `rapid_max: 2` |
| **W** | Ward | takes one hit, then breaks (a Foam ring round the Hero) | 1 | `ward_blink_seconds: 1.0` |

A capsule already at its max pays 1,000 (`arena.score.maxed_power_up`). A
lost life breaks the Ward only; Spread and Rapid levels stay. The HUD's
`PowerUpReadout` shows the letters and levels.

## Losing a life

The Hero loses a life on touching an enemy, an enemy's glob or a live
Tether wire. A Ward takes the hit instead, and the Hero blinks for 1.0 s.

1. Hit-stop, then the Hero bursts. Every enemy shot vanishes.
2. During the 0.8 s respawn delay, every enemy within 80 px of the cage
   pad (`arena.respawn.clear_radius: 80.0`) puffs back to the Breach it
   came from and waits there; Tethers stay where they are. Breaches hold
   their releases until the Hero's grace ends, and the surge clock pauses.
3. The Hero stands on the cage pad, blinking, facing up, with the Blowout
   meter full. Nothing moves until the first press; then the grace runs
   for 2.0 s and the wave carries on.
4. Kills, saved Strays, the surges so far and capsules on the floor stay.
   A Stray being dragged stays hooked. Tether wires keep their cycle.

The last life lost is Game Over, as in every Cabinet. The cage pad is each
arena's Restart Point.

## Stage 1: The Holding Pits

Under the Sink's floor: raw pits dug into spoil, with Ochre spoil heaps and
the Static's Iron crates for cover. Every cage goes down.

| Arena | Beat | Surges | Enemies | Strays | Par |
|---|---|---|---|---|---|
| 1-1 Wreck Floor | **Teach**: shoot, a Stray two steps away, the cage. The Sink's floor, the Wren burning at the right. One Breach in the top wall | 2 | 3 then 4 Lurchers | 1 | 18 s |
| 1-2 Sorting Pit | **Teach**: Skitter flocks; four pillars for cover; the lock-and-strafe pays | 3 | Lurchers, then two flocks of 4 Skitters | 2 | 22 s |
| 1-3 Drag Lines | **Twist**: Reelers go for the Strays scattered round the edges; choose who to save | 3 | Lurchers, Skitters, 2 Reelers | 3 | 24 s |
| 1-4 Spill Hall | **Test**: Spitters behind spoil heaps; close in or dodge the globs | 3 | Lurchers, 3 Spitters, Skitters | 2 | 24 s |
| 1-5 Holding Pen | **Everything**: the Stage's busiest wave, the pen's Strays in the middle, Breaches on three sides | 4 | all four kinds, LAST SURGE a flock of 6 Skitters and 2 Reelers | 4 | 28 s |

Pace time: 116 s of pars + 5 rides of 1.2 s + 5 clears of 1.0 s +
walking to the cage (about 1 s each) ≈ 2:12.

## Stage 2: The Root Halls

The chambers round the Spire's footings: the tower's Iron roots run
through the walls and across the floor as cover, there are floor Breaches,
and the enemies move 10% faster. The cages go across, across, down, down,
and the last one up the shaft to the surface.

| Arena | Beat | Surges | Enemies | Strays | Par |
|---|---|---|---|---|---|
| 2-1 Root Gallery | **Teach**: the Plodder soaks shots and splits; a capsule carrier in the first surge | 3 | Lurchers, 2 Plodders, Skitters | 2 | 22 s |
| 2-2 Pylon Run | **Teach**: Tethers wire the floor in two pairs; break a pylon to open the way | 3 | 2 Tether pairs, Lurchers, Spitters | 2 | 24 s |
| 2-3 Cistern | **Test**: floor Breaches in the middle; Reelers from below | 3 | Skitters, 3 Reelers, Spitters | 4 | 26 s |
| 2-4 Crosscut | **Test**: two long root walls split the hall into three lanes; Tethers across the lanes | 4 | Tether pair, Plodders, Spitters, Skitters | 3 | 26 s |
| 2-5 The Footing | **Everything**: the foot of the Spire, the cage at the top edge to ride up | 4 | every kind; LAST SURGE 2 Plodders, a flock of 6 and 2 Reelers | 4 | 30 s |

Pace time: 128 s + 13 s of rides, clears and walks ≈ 2:21.

## Stage files

`assets/stages/arena-1.ron` and `arena-2.ron`, five arenas each, in order:

```ron
(
    arenas: [
        (
            name: "WRECK FLOOR",
            par: 18.0,
            grid: [
                "##########BB##############",
                "#                        #",
                // ... 18 rows of 26 characters
            ],
            breaches: [],          // optional per-Breach overrides, by index
            tethers: [],           // pairs of `t` tiles by reading order
            surges: [
                (enemies: [(kind: "lurcher", count: 3)], breaches: [0]),
                (enemies: [(kind: "lurcher", count: 4)], breaches: [0]),
            ],
            carrier: None,         // or Some((surge: 0, index: 1))
        ),
    ],
)
```

A Breach drawn as two adjacent `B` tiles is one Breach.

### Stage checks

Tests over both Stage files, as the other Cabinets have:

- every arena is 26 × 18, ringed with rock, with one cage pad and at
  least one Breach;
- every floor tile, Stray, Tether and Breach mouth can be reached from the
  cage pad;
- no Breach mouth within 6 tiles of the cage pad, no Stray within 2, no
  Tether wire through the pad's 3 × 3 tiles;
- every surge names Breaches that exist, and every arena's enemy counts
  and Stray counts match this doc's tables;
- Stage 1's cage pads are on the bottom edge;
- **speeds:** every enemy's base speed × the top Stage factor, and every
  shot's speed, is below the Hero's speed;
- **pace:** each Stage's pars plus its rides, clears and walks land in
  2:00–2:30, and the autopilot clears every arena within par × 1.5 with
  the Hero invincible;
- **the human proxy:** the bad autopilot clears Stage 1 losing at most 2
  lives, and the check prints its number for Stage 2;
- **a perfect Stage scores 25–40k** (see [Scoring](#scoring)).

The checks run on the plain-data model without Bevy
(`arena::sim`), so a stuck arena fails a test instead of hanging the
stages script.

## Scoring

| Event | Points | Key |
|---|---|---|
| Kill | the enemy's score (table above) | `arena.<enemy>.score` |
| Stray saved | 500 | `arena.score.stray: 500` |
| Stray freed from a Reeler | +200 | `arena.score.snatch_save: 200` |
| ALL SAFE | 1,000 | `arena.score.all_safe: 1000` |
| Wave clear | 1,000, plus 50 per whole second under par | `arena.score.wave_clear: 1000`, `par_bonus: 50` |
| Stage clear | 3,000 | `arena.score.stage_clear: 3000` |
| No-miss bonus | 5,000 | `arena.score.no_miss: 5000` |
| Capsule at max | 1,000 | `arena.score.maxed_power_up: 1000` |

**Target:** a perfect Stage scores 25–40k, as UNDERFIELD's did, so the
Run's extra lives keep landing where they do. A rough count for Stage 1:
about 55 kills at 150 average (8k), 12 Strays (6k), 5 ALL SAFE (5k), 5
wave clears with some par bonus (6k), plus the Stage clear and no-miss
(8k) ≈ 33k. There is no multiplier: GROUND FAULT has the Chain, and this
Cabinet's score comes from rescues instead.

## Art

The sprite files in `assets/sprites/`, for the art slice. Movers face
right unless they have facings; code mirrors and rotates the rest.

| Sprite | Size × frames | Use |
|---|---|---|
| `c3_floor` | 12×12 × 6 | floor tiles: Umber with grit, picked by position, never the same three in a row |
| `c3_rock` | 12×12 × 16 | the pit's wall, by the mask of neighbouring non-rock tiles (N=1 E=2 S=4 W=8), lit edges on top and left |
| `c3_cover` | 12×12 × 4 | 0–1 spoil heaps (Stage 1), 2 Static crate, 3 Iron root (Stage 2) |
| `c3_wreck_top` | 48×24 × 2 | the Wren's wreck from above for arena 1-1 and the end of 2 → 3, with `c3_flame` (reused) flickering on it |
| `c3_cage` | 24×24 × 4 | 0 open, 1 gate shut, 2–3 the lamp (Ice, Sprout) |
| `c3_breach` | 12×12 × 4 | 0 shut crack, 1–2 glowing (looped while warning), 3 open |
| `c3_hero_top` | 12×12 × 16 | 8 facings × (stand, step); the facing is the aim |
| `c3_dart` | 4×4 × 2 | Ember with a Foam core, two-frame shimmer |
| `c3_blowout` | 112×112 × 4 | the ring growing; drawn additive over the floor |
| `c3_stray` | 8×10 × 12 | 4 looks × (stand, wave, run) |
| `c3_bang` | 6×6 × 2 | the "!" over a Stray: 0 Sprout, 1 Ice |
| `c3_lurcher` | 12×12 × 4 | 0–3 walk |
| `c3_skitter` | 10×10 × 3 | 0–1 dash, 2 pause |
| `c3_reeler` | 14×12 × 5 | 0–3 walk, 4 hooked (dragging) |
| `c3_spitter` | 14×14 × 5 | 0–1 walk, 2–3 swell, 4 spit |
| `c3_glob` | 6×6 × 2 | the Spitter's shot |
| `c3_plodder` | 20×20 × 6 | 0–3 walk, 4–5 cracked (3 hits or fewer left) |
| `c3_tether` | 12×12 × 3 | 0 idle, 1 warning, 2 live |
| `c3_wire` | 4×4 × 3 | wire segment, tiled along the line: 0–1 dotted warning, 2 live |
| `c3_strip_stray`, `c3_strip_enemy`, `c3_strip_surge` | 6×6, 6×6, 4×4 × 2 | the strip's icons; the surge pip's frames are Ice (to come) and Foam (come) |

`c3_flame` was UNDERFIELD's and stays. The tunneler's other `c3_` sprites
went with the tunneler (step 5), apart from the ones the Transitions draw.
`c3_hero` stays for Cabinet 4, which recolours it.

## Sound and music

- **Music:** two new Stage tracks for the shared sequencer (art and audio
  step): Stage 1 driving and low, Stage 2 faster and brighter. Each wave's
  surges add a layer, as GROUND FAULT's Pressure does (#257, F2), and the
  LAST SURGE brings in the top layer. Stage 2's run-out starts when arena
  2-5's LAST SURGE is announced, cued with `audio::RunOutCue`.
- **Effects:** dart (a short soft tick, so 7 a second isn't tiring), dart
  hit, kill (small and big), the Blowout and the dry click, the meter full
  blip, Breach rumble and open, surge horn, LAST SURGE stinger, Stray saved
  chime (rising through the wave), Stray hooked (a warning yelp), Stray
  lost (a falling tone), Spitter swell and spit, Tether flicker and live
  crackle, Plodder hit and split, cage ride clank, Power-up chirps and the
  maxed medal, Ward break, life lost and the "CLEAR" sting. Where a
  Cabinet 1 or 2 effect fits (life lost, Ward break, Power-ups, stage
  clear) it's reused.
- **As built (#272, slice G):**
  - **The songs:** `HoldingPits` (D minor, 128 BPM, about 64 s a loop),
    `RootHalls` (G major, 156 BPM, about 52 s) and Stage 2's run-out
    `RootHallsRun` (156 BPM, 8 bars climbing a step a bar), in
    `assets/audio/music.ron`.
  - **The layers:** a song's channels can sit on layers, and
    `audio::MusicLayer` picks how many play. All of them are rendered at
    start-up at one shared scale, and the swap happens at the same place
    in the song, as the Pressure's tempo swap does, so a layer only adds.
    Layer 0 is the bass, kick, hat and lead; 1 adds the arpeggio; 2 the
    snare and toms; 3, the top, a high riff. `audio::arena::surge_layer`
    maps the wave's surges onto them: the base before the first surge, one
    layer more for each surge, and the top for the LAST SURGE, so a wave of
    two surges goes 1 then 3 and one of four goes 1, 2, 2, 3. A new arena
    starts back at the base. A lost life and the clear keep the layer.
    GROUND FAULT's Pressure speeds its song up instead. Layers suit the
    arena better, because the surges come every few seconds, and a tempo
    change that often would wobble.
  - **The run-out:** the arena sets `audio::RunOutCue` from
    `audio::arena::run_out`, and the Stage music plays Stage 2's run-out
    on it.
  - **Reused effects:** Spread chirps as `PowerUpGun`, Rapid as
    `PowerUpCharge` and Ward as `PowerUpWard`, plus `Medal`, `WardBreak`,
    the shared lost life and the Stage-clear sting. Every other effect is
    new: `Dart`, `DartHit`, `KillSmall`, `KillBig`, `Blowout`,
    `BlowoutDry`, `BlowoutReady`, `BreachRumble`, `BreachOpen`,
    `SurgeHorn`, `LastSurge`, `StraySaved1`–`4` (see
    `audio::arena::stray_chime`), `StrayHooked`, `StrayLost`,
    `SpitterSwell`, `SpitterSpit`, `TetherFlicker`, `TetherLive`,
    `PlodderHit`, `PlodderSplit`, `CageClank` and `WaveClear` (the "CLEAR"
    sting).
  - **The dart and the Breach** sit under the music at their fastest: 11
    darts a second (Rapid at its max) and a release every 0.3 s.
- **Wired so far (#272, slices A and the audio hookup):** `arena/play.rs`
  sends `Dart`, `DartHit`, `KillSmall`, `BreachRumble`, `BreachOpen`,
  `SurgeHorn`, `LastSurge`, `WaveClear` and `CageClank` from the sim's
  events; the shared audio plays the lost life and the Stage-clear sting.
  `cue_music` sets the surge layer and the run-out, and a headless test
  (`play_tests.rs`) checks the Stage songs, each surge's layer and the
  reset in a new arena. Still to wire, with the slices that add their
  events: `KillBig` and the Plodder's sounds, the Stray and Spitter and
  Tether sounds (C1, C2), and the Blowout, Power-ups, Ward and medal (D).

## Juice

| Event | Freeze | Shake | Other |
|---|---|---|---|
| Dart hits | — | — | the kit's hit flash |
| Kill (small) | — | — | burst, score pop-up |
| Kill (Plodder, Tether) | 0.04 s | 2 px, 0.15 s | bigger burst |
| Last kill of a wave | 0.08 s | 2 px, 0.2 s | "CLEAR" |
| Blowout | 0.05 s | 3 px, 0.2 s | the ring, a Foam flash on the Hero |
| Surge | — | 1 px, 0.2 s | walls flash Ice, the horn; LAST SURGE banner |
| Stray saved | — | — | chime, "+500", a Sprout sparkle |
| Life lost | 0.15 s | 4 px, 0.3 s | the kit's burst |

The shake moves the camera only, never more than 4 px.

## Attract Mode demo and Practice

- **Demo:** the autopilot plays arena 1-1 from the start for the Attract
  Mode's demo time. A test runs it without a lost life and checks that it
  kills, saves the Stray and clears the wave or reaches its second surge.
- **Autopilot** (`arena::autopilot`): steers away from the nearest threats
  (a sum of repulsions from enemies, shots and live wires, plus the walls)
  toward the nearest free Stray, or the arena's middle with none; fires at
  the nearest enemy in line of sight; sets off the Blowout when three or
  more enemies are within its radius or a shot is about to hit; walks to the
  cage after the clear. `?autopilot`, the demo and `scripts/stages-web.sh`
  use it.
- **The bad autopilot** (stage checks only): the same, but it reacts to
  what it saw 0.25 s ago (`arena.proxy.reaction_seconds: 0.25`), aims with
  up to 15° of seeded error, and sets off the Blowout only when an enemy
  is already within touching distance.
- **Practice:** Practice starts arena 1-1 with fresh lives and no
  Power-ups.

## Saved state

Spread level, Rapid level and the Ward, written when Stage 1 clears, as the
other Cabinets do. The Strays saved in Stage 1 aren't saved; the 3 → 4
Transition shows only Stage 2's.

## Building it

- **A new module, `src/cabinets/arena/`,** reached with `?arena` until the
  Transitions step routes Cabinet 3 to it. The tunneler stays until the
  arena plays end to end, then goes (#272, step 5).
- **The arena, the Hero, the enemies, surges, the Blowout and the Strays are
  plain data with a step function** (`arena::sim`), unit-tested without
  Bevy, as GROUND FAULT's grid is. The Bevy side draws it and feeds it the
  controls.
- **Input:** `Controls` gains an aim: `Controls::aim() -> Option<Vec2>`,
  from the right stick (with the same trust-and-rest rules as the left
  stick, #90) or the mouse. Other Cabinets ignore it.
- **The kit's timeline is the Stage's waves:** one unit per wave, with each
  arena's cage pad a Restart Point, so the `StageClock` and the stages
  script work as in Cabinet 2.
- **Developer keys** (with `debug_keys`): `N` kills every enemy (clears the
  wave), `1`–`4` start that surge now, for screenshots and the gallery.
- **Gallery:** `assets/stages/arena-gallery.ron`, shown with
  `?debug&gallery&arena` (`arena.enemy_gallery`): one arena with every
  enemy kind, two Strays and a Tether pair, the Hero invincible on the pad.
  `scripts/gallery-web.sh 3` screenshots it.
- **The kit pieces used:** the HUD and its `PowerUpReadout`, the capsule,
  `burst`, `HitStop`, `ImpactFreeze`, the camera shake, the Stage Card,
  `StageClock`, `StageCleared`, `LifeLost` and `ScoreGained`.
- **The genre string** in `CABINETS` becomes "TWIN-STICK ARENA", and the
  marquee the picked name, in the Transitions step (so the Run doesn't
  name a Cabinet it can't yet play).

## The `tuning.ron` section

```ron
arena: (
    debug_autopilot: false,
    enemy_gallery: false,
    debug_snaps: false,
    tile: 12.0,
    max_alive: 14,
    hero: (speed: 72.0, hitbox: (5.0, 5.0), hit_stop_seconds: 0.15,
           respawn_delay_seconds: 0.8, grace_seconds: 2.0),
    aim: (assist_degrees: 15.0, stick_assist_degrees: 6.0, assist_range: 160.0,
          stick_threshold: 0.5),
    dart: (rate: 7.0, speed: 260.0, damage: 1, hitbox: (4.0, 4.0)),
    blowout: (radius: 56.0, grow_seconds: 0.2, damage: 3, recharge_seconds: 15.0,
            stray_charge: 0.5),
    surge: (next_at_left: 2, max_gap_seconds: 8.0),
    breach: (warn_seconds: 1.0, release_gap_seconds: 0.3, min_hero_distance: 72.0,
             emerge_seconds: 0.2),
    respawn: (clear_radius: 80.0),
    enemy: (spacing: 10.0),
    stray: (speed: 12.0, wander_tiles: 2, run_speed: 60.0),
    lurcher: (speed: 30.0, hp: 1, score: 100),
    skitter: (speed: 52.0, hp: 1, score: 150, dash_seconds: 0.5, pause_seconds: 0.25,
              wobble_degrees: 35.0),
    reeler: (speed: 40.0, drag_speed: 20.0, hp: 2, score: 300),
    spitter: (speed: 26.0, hp: 2, score: 250, range: (100.0, 140.0), warn_seconds: 0.6,
              shot_speed: 60.0, reload_seconds: 2.0, max_shots: 2),
    plodder: (speed: 22.0, hp: 6, score: 300, split_daze_seconds: 0.5),
    tether: (hp: 3, score: 200, cycle_seconds: 3.0, warn_seconds: 0.8, live_seconds: 1.2),
    capsule: (seconds: 8.0, blink_seconds: 2.0),
    power_ups: (spread_degrees: 10.0, spread_max: 2, rapid_step: 2.0, rapid_max: 2,
                ward_blink_seconds: 1.0),
    clear: (banner_seconds: 1.0, ride_seconds: 1.2),
    stage: (speed_factors: [1.0, 1.1], min_seconds: 120.0, max_seconds: 150.0,
            autopilot_par_factor: 1.5, walk_seconds: 1.0),
    proxy: (reaction_seconds: 0.25, aim_error_degrees: 15.0, max_lives_lost: 2),
    juice: (big_kill_freeze: 0.04, clear_freeze: 0.08, blowout_freeze: 0.05,
            big_kill_shake: 0.5, blowout_shake: 0.7, life_lost_shake: 0.3,
            pop_up_seconds: 0.6),
    score: (stray: 500, snatch_save: 200, all_safe: 1000, wave_clear: 1000, par_bonus: 50,
            stage_clear: 3000, no_miss: 5000, maxed_power_up: 1000),
)
```

## Marquee name

Three original names for the project manager to pick from (#272):

1. **BREACH LINE** (picked): the enemies come through the Breaches,
   and the Hero holds the line between them and the Strays. Two words, like
   STATIC TIDE and GROUND FAULT.
2. **DEADLIFT**: the cage that carries the Hero down through the pits and
   the Strays out of them. One hard word, like HIGHWIRE.
3. **TAKEBACK**: the Hero takes back the people the Static took.

None is the name of a well-known arcade game. All three fit the marquee's
large font at the widths the other names use (11, 8 and 8 letters; GROUND
FAULT is 12).

## Decisions and reasons

- **Waves in arenas, not one arena for the Stage.** The issue asks for one
  arena per wave. Five arenas a Stage give each wave one teach, test or
  twist beat, a fresh layout to read, and a natural Restart Point, and
  five waves of 18–30 s fill the 2–2.5 minutes.
- **Kill-all clears a wave; the Strays are optional.** "Shoot everything"
  is the goal a player gets in five seconds. The Strays make the player
  move and give the score and the Blowout their shape, but never block the
  way on.
- **Surges, not one dump of enemies.** The escalation GROUND FAULT's
  Pressure gives, in the arena's terms: each surge is bigger, announced,
  and comes sooner if the player kills fast. The 8 s gap stops a player
  hiding in a corner from stalling a wave.
- **Everything slower than the Hero** (#269's hard rule). The Hero at
  72 px/s crosses the arena in about 4 s; the fastest enemy tops out near
  57. The pressure is numbers and angles, which the Blowout and the darts
  answer.
- **The Blowout recharges, and Strays charge it.** A bomb count would add a
  number to track; a recharge is always coming back. Tying it to the
  Strays makes rescuing a survival move, not just points.
- **A held-lock aim with an assist** (see [Controls](#controls)).
  Keyboard players get strafing with one button; pad players get the real
  twin stick; nobody has to learn it in the first five seconds.
- **Reelers are the only threat to Strays.** One enemy, one readable rule:
  if a Stray is in trouble, it's because a hooked Iron arm has it, and
  shooting that arm frees it. Strays dying to stray fire would punish the
  player for shooting, which is the whole game.
- **The cage pad is the start, the Restart Point and the exit.** One spot
  per arena that means "safe", so a respawn never lands in a crowd, and the
  way out is where the player came in.
- **Same palette.** UNDERFIELD's earth tones fit pits under the Sink, and
  keeping them leaves the palette test and the Cabinet's colour in the
  Run's look unchanged. Ice keeps meaning danger.
- **The 2 → 3 Transition keeps its slide and adds a tilt.** The drop into
  the Sink beside the Wren is already built and tells the story; the arena
  is overhead like GROUND FAULT, so the end tilts back from side-on, as
  1 → 2 tilts from side-on to overhead.
- **The 3 → 4 Transition opens with the cage.** The last arena's cage rides
  up the shaft beside the Spire, so the Hero arrives at the tower's foot
  the way it travelled all Cabinet, and the Strays it saved get a moment.
- **Originality.** Single-screen arenas, eight-way shooting, waves and
  rescuing people are the genre's conventions, and the issue names them.
  What this Cabinet deliberately doesn't do is listed under "What it
  isn't" in [Why it's fun](#why-its-fun-the-rules-behind-every-number). Its own parts are Breaches and
  surges, the held-lock aim, the Blowout charged by rescues, the Reelers'
  drag to a Breach, the Tethers' timed wires, the Plodder's split, the cage
  between arenas, ALL SAFE, and every arena layout.

## Decisions in slice A

Made while building the core arena (#272, slice A); the user can override
any of them on #272.

- **The whole `arena:` tuning section is declared at once,** the keys of
  later slices included, so C1, C2 and D read their keys instead of each
  adding to the same structs. Slice A adds a few keys of its own:
  `hero.body: (8.0, 8.0)` (the box walls and cover stop, smaller than the
  12 px sprite so the Hero fits a one-tile gap; the 5×5 hitbox is only
  for what hurts it), `breach.hold_seconds: 1.0` (how long a Breach waits
  with the Hero near before its enemies go to the furthest one), and the
  juice timings `surge_shake`, `clear_shake`, `surge_flash_seconds`,
  `last_surge_seconds` and `hit_flash_seconds`. `stage.speed_factors` is
  a list.
- **A `B` with rock beside it is a wall Breach,** which blocks like rock;
  a `B` with none is a floor Breach, which is walkable. Enemies climb out
  from the crack to the floor tile in front of it.
- **"Shortest path" costs 5 a straight step and 7 a diagonal,** with ties
  going up, left, down, right, then the diagonals. An enemy that can go
  straight to its target without touching a wall does; otherwise it heads
  for the next tile's centre.
- **An enemy's speed caps everything it does,** the spacing push included,
  so a crowd shoving can't make anything faster than its speed.
- **The cage takes the Hero once "CLEAR" is over and it stands on the
  pad,** even if it never stepped off.
- **The kit's timeline is one unit per arena;** within an arena the mark
  creeps up with the wave's kills (to 0.9), and holds at 0.95 through the
  clear and the ride, so a lost life rewinds to the arena's own pad.
- **Enemies sent back for a respawn go to the front of their Breach's
  queue,** and come out first once the grace ends.
- **Scoring already pays** kills, the wave clear with its par bonus, the
  Stage clear and the no-miss bonus; slice D adds the rest of the table.
- **Developer key `N`** kills every enemy without scoring them.
- **The sim steps in slices of at most 1/120 s,** so a dart never skips
  through a wall or an enemy, even with a sped-up debug clock.
- **Slice A sends slice G's sounds for its events** (dart, dart hit,
  small kill, Breach rumble and open, surge horn, LAST SURGE stinger, wave
  clear, cage clank) and cues the music: `ArenaMusic` while the Stage
  runs, a layer per surge, and Stage 2's run-out.
- **The right stick and the mouse reach the sim through `Input.aim`**
  (slice B's `Aim`). The arena holds `FreeAim` while its Stage runs. The
  stick fires its way with the 6° assist whatever A does. The mouse turns
  the Hero to the cursor, and A (its left button) fires that way with no
  assist. The Ember crosshair shows at the cursor while the mouse owns the
  aim. The aim assist also needs a clear line to the enemy, so it never
  bends a dart into a wall.
- **The stand-in autopilot fires through the aim,** as a right stick
  would; slice E replaces it with the doc's.
- **The HUD and the Stage Card still say UNDERFIELD under `?arena`;** the
  name changes in `CABINETS` in step 4, as GROUND FAULT's did.


## Decisions in slice C2

Made while building the Skitter, Spitter, Plodder and Tether (#272, slice
C2); the user can override any of them on #272.

- **Tethers stand from the arena's first step,** before the first press,
  with their HP and score from the tuning. They belong to no surge, so they
  never hold up the next one. They count in the strip's enemy counter and
  toward the clear. A lost life doesn't send them back, and touching a
  pylon costs a life, as with any enemy.
- **Every pair's wire keeps one clock,** and each cycle runs off, then
  warning, then live: 1.0 s off, 0.8 s flickering, 1.2 s live. The first
  live wire always follows a full warning. The clock runs only while the
  wave runs, so it stops before the first press and through the respawn
  delay, and a lost life doesn't reset it. A wire is 2 px thick to touch
  (a new key, `tether.wire_width: 2.0`). Once a pair is broken, its wire
  makes no more sounds.
- **The Spitter backs straight off** when the Hero is closer than its band
  with a clear line, sliding along walls. Once it starts to swell it always
  spits, at where the Hero is at that moment. A glob passes through the
  Hero during its grace. Globs vanish at a lost life and at the wave
  clear.
- **The Plodder's split Skitters keep its surge and Breach,** land 5 px
  either side of it (on its spot if that's in a wall), and while dazed they
  can be shot but can't hurt the Hero. The counter counts a Plodder as
  one, and its split adds two.
- **The Skitter's wobble comes from the Stage's random stream:** an
  xorshift seeded from the Stage's arena names, so a Stage plays the same
  way for the same inputs.
- **`Sim::damage` is the one way an enemy dies** (darts now, the Blowout in
  slice C1), so the Plodder always splits and every kill scores the same
  way.
- **Drawn with slice F's sprites:**
  - the Skitter's dash frames while it dashes, and its pause frame while
    paused or dazed;
  - the Spitter's two swell frames over its swell, and its spit frame for
    0.15 s after;
  - the Plodder's cracked frames from 3 hits left;
  - a Tether's cap frame follows its wire's state; a pylon is never
    mirrored;
  - `c3_glob` for the globs;
  - `c3_wire` tiled every 4 px from pylon to pylon: the two dotted frames
    blink while the wire warns, and the live frame shows while it's live.

## Decisions in slice D

Made while building the Power-ups and the Save (#272, slice D); the user
can override any of them on #272.

- **The Power-ups and the capsules live in the sim** (`arena::power_ups`,
  stepped by `arena::sim`), so the Stage checks play Spread, Rapid and the
  Ward without the engine. The Bevy side copies them into
  `Session.power_ups` (`{ "spread", "rapid", "ward" }`) and the HUD's
  `PowerUpReadout` each frame, and the flow's Save at the Stage 1 clear
  records them. A Save from another Cabinet reads as fresh.
- **A capsule's letter is fixed when it drops,** the next in the cycle
  S, R, W skipping any at its max. With all three at their max it shows
  the next letter anyway and pays the medal. If two capsules are out and
  the first one takes a Power-up to its max, the second still shows its
  letter and pays the medal.
- **Spread fans the aimed shot:** the aim assist bends the middle dart,
  and the others fan out at ±10° (and ±20°) round it. One shot is one
  `Fired` event, so the dart sound doesn't triple.
- **The Ward is checked in `Sim::hurt_hero`,** which every hazard goes
  through (C2's globs and live wires, and C1's hazards too). It breaks with Cabinet 1's
  Ward break sound and gives the Hero the 1.0 s blink as its grace. It
  shows as a ring of eight Foam dots turning round the Hero.
- **A carrier is marked by its index in its surge's release order**
  (`carrier: Some((surge: 1, index: 0))` in the Stage file), checked when
  the Stage file loads. It keeps its mark when it's sent back to its
  Breach for a respawn, and flashes Sprout four times a second. Arena 1-1
  has a provisional carrier until slice E places them for good.
- **A carrier drops its capsule in `Sim::damage`,** so it drops however
  it dies (a dart, or the Blowout in slice C1). A carrier Plodder drops it
  as it splits; its Skitters don't carry.
- **Capsules stay through the clear and the respawn,** and go when the
  cage's gate shuts for the ride.
- **ALL SAFE's capsule and the Stray scores belong to slice C1:** at ALL
  SAFE it calls `Sim::drop_capsule` where the last Stray was saved, and
  pays `score.stray`, `snatch_save` and `all_safe` from the tuning that's
  already declared.

## Decisions in slice C1

Made while building the Strays, the Reelers and the Blowout (#272, slice
C1); the user can override any of them on #272.

- **A hooked Stray is saved only by killing its Reeler,** not by touching
  it. That keeps one readable rule: a hooked Iron arm has it, and shooting
  the arm frees it.
- **A Reeler dragging a Stray isn't sent back on a respawn,** even near the
  pad, so the Stray stays hooked, as "Losing a life" says.
- **A Reeler that drops into a Breach with its Stray leaves the wave:** the
  enemy counter goes down as for a kill, with no score.
- **"Nearest" Stray is by straight distance; "nearest" Breach is by
  path.** Strays are never far apart; a Breach can be close but behind a
  wall.
- **The Blowout kills through `Sim::damage`,** slice C2's one way an
  enemy dies, so a Plodder it kills splits, and a dead Reeler's Stray is
  freed. The Skitters a Plodder splits into are spared by the ring that
  split it, so the split is never a cheap kill either. Spitter globs inside
  the ring vanish.
- **The ring grows from where the Hero set it off** and hurts each enemy it
  reaches once. Enemies still climbing out of a Breach are untouched, as
  they are by darts.
- **The meter recharges only while the wave runs;** it is full at every
  arena's start anyway. B still works after the clear.
- **C1 pays the Stray (500), the snatch save (+200) and ALL SAFE (1000)**,
  so the pop-ups show real points, and ALL SAFE drops slice D's capsule
  (`Sim::drop_capsule`) where the last Stray was saved. The Hero is
  standing there, so it usually takes the capsule at once.
- **New juice keys:** `all_safe_seconds` (how long "ALL SAFE" floats up),
  `meter_flash_seconds` (the meter's Foam flash when full) and
  `blowout_flash_seconds` (the Hero's Foam flash).
- **1-1's Stray stands 3 tiles from the pad,** not 2, to keep the Stage
  check's "no Stray within 2"; it is still a few steps away.
- **A provisional 1-3 DRAG LINES** (Lurchers and 2 Reelers, 3 Strays round
  the edges) shows the Reelers until slice E draws the real one.
- **The stand-in autopilot** goes for the nearest free Stray and sets the
  Blowout off with three enemies inside its radius or one at point blank.

## Decisions in slice E

Made while drawing the ten arenas and building the autopilots and the
Stage checks (#272, slice E); the user can override any of them on #272.

- **The arenas follow the Stage tables** (beats, surges, Stray counts,
  pars and the counts the tables name), and `stage_checks.rs` holds every
  one of them to the doc. The counts the tables leave open are mine:
  Stage 1 has 65 enemies, Stage 2 has 55, plus its pylons. Stage 2's
  surges are smaller, because its enemies are tougher and 10% faster.
- **Stage 2's pads follow its cage rides:** 2-1's pad is on the left edge
  and 2-2's on the right (the cage comes across), 2-3's and 2-4's on the
  bottom, and 2-5's on the top (the last ride goes up). Pads stay inside
  the rock ring. The Hero starts each arena facing into it from its pad
  (`Layout::way_in`): up from every Stage 1 pad.
- **2-4 CROSSCUT's root walls** have a 2-tile gap at the Tether pair's
  row, so the pair's wire crosses all three lanes through the gaps.
- **Big enemies step round the corners of narrow gaps**
  (`enemies::step_round`): an enemy whose move gets almost nowhere steps
  sideways, up to 8 px, to where a step forward is free. A Plodder steered
  at a gap's tile centre used to clip the wall corner and stick.
- **The Plodder pays 300 and the Tether 200** (were 500 and 400), so a
  perfect Stage 2 lands in the 25–40k target. Stage 2's 15 Strays, its
  five ALL SAFEs and clears, and the Stage bonuses come to 25.5k, so the
  Plodders, the two Tether pairs and 2-5's LAST SURGE that the tables
  require left no room at the old scores. A Plodder's split still pays
  its two Skitters, so it is worth 600 in all.
- **A "perfect" Stage clears every wave at its par:** every kill, every
  Stray, every ALL SAFE, every clear, and the Stage clear and no-miss
  bonuses; no par bonus or capsule medals. The par bonus is the skill
  bonus on top; the doc's own count allows only "some". Stage 1's perfect
  is 33,350, Stage 2's 39,000. The autopilot (the Hero invincible) scores
  about 37k and 38k, par bonus included.
- **One kill in the score:** `sim::points(event)` is what an event pays,
  and both the Bevy side and the Stage checks score through it.
- **The autopilot** is the doc's: pushes from the threats (enemies,
  globs, wires that flicker or are live, walls) plus a path to its goal
  (the nearest free Stray, then a capsule, then an enemy it can't see, then
  the floor nearest the middle). It fires at a dragging Reeler first.
- **The bad autopilot's** controls land 0.25 s late, its aim is off by up
  to 15° (a new error every 0.4 s from a seeded stream), and it sets the
  Blowout off only at touching distance. It clears both Stages losing no
  lives, inside the doc's limit of 2 for Stage 1.
- **The gallery** (`arena-gallery.ron`) has every kind in one surge, two
  Strays and a Tether pair, and its Hero can't be hit. Until step 4 it is
  reached with `?debug&gallery&arena` (`GALLERY_QUERY=arena
  scripts/gallery-web.sh 3`).


## Decisions in step 4

Made while routing Cabinet 3 to BREACH LINE and building its Transitions
(#272, step 4); the user can override any of them on #272.

- **BREACH LINE is Cabinet 3 for everyone.** `arena.enabled` is on by
  default, so `?arena` isn't needed (old links still work), and the HUD,
  the Stage Card, Practice, the Attract Mode demo and the Ending all name
  and show it. The switch stays until step 5 removes the tunneler:
  `?arena=0` still plays UNDERFIELD for comparison, and the tunneler's own
  tests turn it off.
- **The marquees' word gap is half a font cell** (3 px), so the four
  small marquees still fit in a row on the title with BREACH LINE, the
  widest name.
- **2 → 3 runs 7.3 s.** The Sink's side-on floor is drawn by the
  Transition itself (the floor, the bank the spoil walls stand on, the
  Wren on its back and its flames), no longer by the tunneler. The
  side-on Hero is `c3_hero`, which Cabinet 4 keeps. After the Hero lands
  beside the Wren, the camera tilts overhead over 1.0 s, as 1 → 2 does:
  the Sink folds down into the bottom of the screen and arena 1-1, drawn
  by play's own `arena::view::draw_layout`, unfolds up out of it, the
  Hero on the cage pad facing up. BREACH LINE's marquee and caption show
  once it lies flat, so Stage 1 opens on the same picture.
- **3 → 4 opens with the cage:** it rises out of a shaft in the ground,
  stops with a clank (`CageClank`), its gate slides up, and the Hero steps
  out. The Strays the cages carried out in Stage 2 (`StraysCarried`,
  counted as each cage goes, the ones that walked in after a clear too; at
  most six) climb out behind it and scatter left at their own speeds. The
  rest runs as before. With the Stages skipped by the developer key C, no
  Strays come out.
- **The Ending's Cabinet 3 panel** is the Hero in an arena firing a stream
  of darts at a Lurcher, with a Stray waving behind it.
- **C1's parts use slice F's sprites now:** `c3_stray` (by look; a
  wandering Stray waves for 0.5 s every 2.5 s, a saved one runs, facing
  its way), `c3_bang` (Sprout, Ice when chased), `c3_blowout` (its four
  frames over the ring's growth, then a 0.15 s fade; drawn normally, since
  sprites here have no additive blend) and `c3_strip_stray`.

## Decisions in step 5

Made while removing the tunneler (#272, step 5); the user can override any
of them on #272.

- **Gone:** `src/cabinets/tunneler/`, the `tunneler:` tuning section,
  `assets/stages/3-*.ron`, its songs (Wreckfall, The Roots, The Climb),
  its effects, its `c3_` sprites and the art scripts that drew only them.
  The `arena.enabled` switch and the `?arena` query key are gone too; an
  old link that still carries `?arena` just ignores it.
- **Kept for the Transitions:** the sprites `c3_dust`, `c3_ground`,
  `c3_ledge`, `c3_tower_wall`, `c3_wreck_wren` and `c3_flame`, `c3_hero`
  (and `c3_shot` for the Ending), and the effects `DigRubble`, `Rumble`,
  `CaveIn` and `GateOpen`, which 1 → 2 and 2 → 3 play. They keep their
  names.
- **No more `ArenaMusic`:** Cabinet 3 always plays the arena's songs, and
  its run-out comes only from `RunOutCue`, never from the scroll, as the
  maze chase's comes from its own cue.
- **Cabinet 3's palette keeps its place and colours** (`PALETTES[2]`);
  only its comment changes.
