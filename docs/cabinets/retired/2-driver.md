# Retired: Cabinet 2 as HEADLONG (top-down driver)

> **Retired by #233.** After the playtest on #223 the user wrote "i dont
> know what we're supposed to be doing here. Rework with a new idea", and
> picked a maze chase. Cabinet 2 is now the maze chase in
> [2-maze.md](../2-maze.md). This doc stays as the record of the old design.
> HEADLONG's code, Stage files, sprites and sounds stay on `main` until #233
> step 5 removes them; until then the code comments that name
> `docs/cabinets/2-driver.md` mean this file.

The design that issue #206 builds. It replaced UPDRAFT, the thrust-and-gravity
flier ([2-thrust-flier.md](2-thrust-flier.md)), which the user rejected as an
idea: "i dont like updraft". When asked what should replace it, they chose a
**top-down chase/driving game**: a high-speed vehicle run seen from above.
The Hero weaves through traffic, rams and dodges the Static, and grabs fuel
and boosts. All speed, no gun-spam.

Terms are from [GLOSSARY.md](../../../GLOSSARY.md), and the settled design is in
[DESIGN.md](../../DESIGN.md). "As in Cabinet 1" means the
[Cabinet 1](../1-side-shooter.md) rule applies unchanged. The user can override
anything here by commenting on #206.

**Marquee name.** HEADLONG, the user's pick (#206; see
[Marquee name](#marquee-name)). Code and tuning use the genre name `driver`,
as the other Cabinets do.

**Where things live.**

- Keys starting `driver.` go in `assets/tuning.ron`. The proposed section is
  at the end of this doc.
- The code goes in `src/cabinets/driver/`.
- Roads, traffic, the Static, pickups and Relays go in
  `assets/stages/road-1.ron` and `road-2.ron`.
- Sprite sizes are given here so the sprite files can match them. The sizes
  live in the sprite files, not in tuning.

## The one-line pitch

**Drive flat out up a one-way highway. Pass traffic close to charge your
Boost, then spend it to smash through the Static.**

## Why it's fun (the rules behind every number)

1. **Speed is the player's choice, and it's the risk.** The Kestrel never
   stops, and with no input it holds cruise speed. Holding the gas goes
   faster, and faster pays: more distance points, more Shaves and less fuel
   burned per mile. It also gives less time to read the road and turns a
   gentle bump into a crash.
2. **Close calls are the engine.** Passing a car within a hair's width at
   speed is a **Shave**. A Shave scores, builds a chain, and charges Boost.
   The best line through traffic is the most dangerous one, and the game
   pays for taking it.
3. **Boost is the only weapon.** B fires the Boost. For one second the
   Kestrel is **Charged**: much faster, and whatever of the Static it hits
   is smashed. There is no gun. Players earn the attack by driving well, so
   the attack never turns into spam.
4. **Static on the road kills, and Static on wheels shoves.** This is the
   rule that keeps contact readable:
   - The Static's hazards (Sparks, Arcs, Roots and Snarls) cost a life on
     touch.
   - The Static's cars (Hounds and Sowers) are solid. They shove and get
     shoved, like traffic. Shoving one into a rail wrecks it.
   - Rear-ending anything too fast is a crash.
5. **Everything is announced.** Before a threat can reach the Kestrel, the
   road shows it first:
   - Signs mark forks and closures.
   - A Volt chevron at the bottom edge means a Hound is coming.
   - Pylons flicker before they arc.
   - Cracks glow before a Root breaks the road.
   - Traffic blinks before it changes lanes.
6. **Running dry is a crisis, not a death.** Fuel burns with time, and a
   tank lasts under half a Stage, so the player needs most of the cans,
   including the risky ones. An empty tank caps the Kestrel at a crawl, but
   Boost still works, and the next can is always on the way.
7. **Teach, test, twist,** as in Cabinet 1. Each threat appears alone on an
   open road, then in traffic, then combined with others.
8. **A lost life dents.** The Kestrel comes back at the last Relay at cruise
   speed, with an empty stretch of road ahead.

**What it isn't.** The genre's conventions are a vertical-scrolling road,
traffic and fuel. Some features belong to specific games and are left out
on purpose: weapon pickups and supply trucks, a car that turns into a boat,
jumping over cars, dropping slicks or smoke behind, a maze map, and flags to
collect. The Kestrel has one verb beyond driving, and it is Boost.

## Premise

> The swarm boils out of the top of the shaft and streams low across the
> Salt, a dead flat plain at dusk. A single causeway runs across it toward
> the Spire, far off on the horizon. The Wren clears the shaft mouth, but
> the swarm clips its wing, and it belly-lands on the causeway beside a
> Relay post where a courier car has been left: the **Kestrel**. The Hero
> takes it. Stage 1 races the swarm across the Salt. Stage 2 runs the Spire
> Road at night, through outskirts the Static has overgrown, to the edge of
> the Sink. There the Static breaks the road.

- **1 → 2 (rewritten from "the ship banks upward and the camera rotates
  90°").** Cabinet 1 ends at the mouth of the vertical shaft.
  1. The Wren banks up the shaft, still side-on, and bursts out of the top.
  2. As it levels out over the plain, the camera tilts 90° from side-on to
     overhead.
  3. A Static bolt clips its wing, and it belly-lands on the causeway,
     skidding in sparks.
  4. It stops beside the parked Kestrel. The Hero, a 4×6 figure, jumps out,
     runs to the car and gets in.
  5. The palette recolours, the marquee shows, and the Kestrel's tail
     lights come on.
  6. The Kestrel pulls away into Stage 1's first frame.

  The rotation (now a tilt, from side-on to overhead) and the recolour stay.
  The flight up the shaft is the same opening the flier's Transition had.

  **As built (slice G1, `src/screens/transition/salt.rs`).** It runs 7.5 s.
  - The tilt is drawn as the Salt unfolding up from the bottom of the
    screen: the overhead road is squashed toward the bottom edge and
    stretches to full height. The horizon and the Spire ride its far edge
    up and off the top.
  - The Wren comes in high, drawn larger, and shrinks to its normal size as
    it touches down. The Wren stays Cabinet 1's sprite throughout: it is
    Cabinet 1's ship; the flier's top-down Wren went with the flier.
  - The bolt is a crackling line in Cabinet 1's Static colour. The scene
    keeps Cabinet 1's colours until the Hero is in the car, then recolours.
  - The wreck lies in the lane to the Kestrel's left. The Kestrel is parked
    so that pulling away evenly brings it to cruise speed exactly at Stage
    1's start line, in its middle lane, at its cruise height on screen.
  - The road is drawn in flat palette colours, as play draws it today. When
    play's road takes the slice F1 art, this should take it too.
  - Sounds: the Arc's zap for the bolt, a small explosion for the clip, rail
    scrapes through the skid and the engine's low steps as the Kestrel pulls
    away, under the `BankUp` sting.
- **2 → 3 (rewritten from "hit, eject, crash, parachute").** Stage 2 ends at
  the finish gantry on the lip of the Sink.
  1. The road ahead cracks Volt, and a Root bursts through under the
     Kestrel.
  2. The Kestrel flips. The Hero is thrown clear, and the car tumbles over
     the lip.
  3. The camera tilts back from overhead to side-on, which mirrors 1 → 2.
  4. The Kestrel crashes and burns on the Sink's shaft floor. The Hero
     slides down the Sink's steep spoil wall after it and lands on foot on
     that floor.

  The landing spot and wreck spot are UNDERFIELD's Field 1-1, as now, so
  Cabinet 3 opens without a cut. The wreck sprite (`c3_wreck`) becomes the
  Kestrel's, and the Hero has no parachute.

  **As built (slice G2, `src/screens/transition/flip.rs`).** It runs 6.5 s.
  - It starts from the Kestrel as play last saw it, on play's own road and
    art, which roll on past the gantry while cracks glow Volt in its lane.
  - The Root bursts up under the Kestrel with a small Blast and a shake.
    The Kestrel is thrown up, drawn larger, rolling and spinning out over
    the open edge, and the Hero is flung clear onto the road.
  - The tilt mirrors 1 → 2: the road folds down into the bottom of the
    screen and the Sink stands up out of it, with spoil walls above Field
    1-1 as play draws it. The colours turn to Cabinet 3's.
  - The view drops down the Sink. The Kestrel hits the shaft floor where
    the wreck lies in play (a large Blast, debris and smoke), and the Hero
    slides down the left spoil wall and hops off onto the spot where play
    starts it.
  - With the driver on, Field 1-1's wreck is `c3_wreck_kestrel`
    (`scripts/art/c3_wreck_kestrel.py`), the Kestrel burnt and on its back.
    Slice H keeps only that one.
  - Sounds: the Root's rumble and burst, a bump as the Hero hits the road,
    the large explosion, rubble down the wall and the Hero's landing,
    under the `BailOut` sting.
- **Stage 1 is open and fast, and Stage 2 is tight and Static-heavy.** Both
  play the same game in two moods: the Salt at dusk is wide, straight and
  full of traffic, and the Spire Road at night has narrow bridges, forks,
  curves and the Static's hazards.

## Screen and camera

- The screen is 320×240, with the play area at y ∈ [−120, +108] under the
  shared HUD, as in Cabinet 1.
- **The road scrolls down the screen at the Kestrel's speed.** The camera
  never moves sideways, and the whole road always fits on screen. The road's
  centre line is allowed to shift up to ±80 px from the screen centre.
- **The faster the Kestrel goes, the more road ahead the player sees.** The
  Kestrel's height on screen eases (over 0.4 s) between three positions:
  - y = −60 at cruise speed and below;
  - y = −84 at top speed;
  - y = −92 while Charged.

  At top speed this shows about 190 px of road ahead, which is 0.85 s.
  Keys: `driver.camera.y_cruise: -60.0`, `y_top: -84.0`, `y_boost: -92.0`,
  `ease_seconds: 0.4`.
- **HUD additions:**
  - A fuel gauge at the bottom left of the play area. It reuses the flier's
    gauge and its rules: Foam in a dark slot, flashing Ember under 20%
    (`driver.fuel.low: 0.2`).
  - The Boost cells beside it: Orchid pips, dark when empty, filling up
    from the bottom as Shaves charge them.
  - A chain popup ("SHAVE ×3") that floats up from the Kestrel.

## Palette

Cabinet 2 keeps its palette (`PALETTES[1]`). Dusk and Plum make a natural
road at dusk and at night, the Cabinet Transitions keep their recolour step
unchanged, and the shared art keeps working. The roles are new:

| # | Name | Hex | Used for |
|---|---|---|---|
| 1 | Dusk | `#140019` | backdrop, night sky, the Salt's shadows, tyres |
| 2 | Plum | `#3A1F4F` | asphalt, road shading, the Spire on the horizon |
| 3 | Steel | `#5A6E8C` | rails, gantries, Relay posts, traffic bodies |
| 4 | Orchid | `#FF66CC` | accent, the Kestrel's stripe and windscreen, Boost pips, Power-up rims, traffic indicators |
| 5 | Foam | `#F4F4F0` | the Kestrel's body, lane dashes, traffic windscreens, text |
| 6 | Ember | `#FFB43C` | tail lights, Boost flame, fuel cans, sparks off the rails, explosions |
| 7 | Volt | `#C8FF3C` | **the Static only**: Hounds, Sowers, Sparks, Arcs, Roots, Snarls |
| 8 | Clay | `#8C5A3C` | sand verges, the Salt's crust and anything that slows the Kestrel |

- **Anything Volt is the Static.** On the road, Volt kills. On a car, it
  marks a car to shove into a rail.
- **Clay is sand.** Clay ground slows the Kestrel. Nothing else is Clay.
- **Traffic is Steel and Foam, and never Volt,** so the player can tell
  neutral cars from Static ones at a glance.

## Controls

| Input | HEADLONG |
|---|---|
| Left / Right | steer |
| Up, or A (Space, Z) | gas: speed up toward top speed (hold) |
| Down | brake: slow toward crawl speed (hold) |
| B (`;`, X) | Boost (spends one cell) |
| Start | pause |

The gas is on both Up and A, so the game can be played with the stick
alone, as UPDRAFT could. Releasing both lets the Kestrel ease back to cruise
speed. It never stops.

## The Kestrel

A small open-topped courier car seen from above. The sprite is 12×20, with
a Foam body and an Orchid stripe and windscreen. The Hero shows as a Foam
helmet pixel, and the tail lights are Ember. It has five frames: straight,
and leaning one or two steps each way (the right-hand frames mirror the
left). A Boost flame, 8×10 in Ember with a Foam core, flickers from the tail
while Charged.

**Graphics pass (#223).** The body is lit from the top left, with Steel down
its right side; the windscreen breaks the stripe, and a Steel spoiler
carries the tail lights. Its four tyres stand out from the body, Dusk with
Plum grooves that step on every 8 px of road (`kestrel::TREAD_STEP`), so
the wheels turn with its speed. Holding the brake lights the tail: the
lights spill onto the outline and glow under the car. While Charged the
tread isn't drawn (the wheels are a blur) and the outline flickers Orchid,
the Boost's colour, every 0.05 s; the flame's tip flicks Orchid too. These
are looks only: the sprite, hitbox and tuning are unchanged, and the look
constants live in the code, not tuning, as no gameplay reads them.

### Driving

| Property | Value | Key |
|---|---|---|
| Cruise speed (no input) | 140 px/s | `driver.kestrel.cruise_speed: 140.0` |
| Top speed (gas held) | 220 px/s | `top_speed: 220.0` |
| Crawl speed (brake held) | 70 px/s | `crawl_speed: 70.0` |
| Speeding up | 110 px/s² | `accel: 110.0` |
| Easing back to cruise | 60 px/s² | `coast: 60.0` |
| Braking | 240 px/s² | `brake: 240.0` |
| Steering, top sideways speed | 130 px/s | `steer_speed: 130.0` |
| Steering, sideways acceleration | 1,000 px/s² | `steer_accel: 1000.0` |
| Steering, settling when released | 1,400 px/s² | `steer_settle: 1400.0` |
| Hitbox | 8×16 rectangle, centred | `hitbox: (8.0, 16.0)` |
| Hit-stop on losing a life | 0.15 s | `hit_stop_seconds: 0.15` |

Steering is crisp and doesn't depend on speed. This is a game about reading
the road, not about wrestling the car. Lean frames follow sideways speed.

### Contact

| What the Kestrel touches | What happens |
|---|---|
| Any car (traffic, Hound, Sower) from the side | Both are pushed apart at 90 px/s sideways (`driver.contact.shove: 90.0`). No crash. |
| Any car from behind, closing at 60 px/s or less | A bump: the Kestrel drops to that car's speed − 20 px/s (`bump_slowdown: 20.0`), and the car is nudged ahead. |
| Any car from behind, closing faster than 60 px/s | **Crash** (`crash_closing_speed: 60.0`). |
| A rail, side-on | A scrape: sparks, a push back onto the road, and the Kestrel loses 120 px/s² while it touches (`scrape_drag: 120.0`). |
| The median's point, where a fork splits | **Crash**, when the Kestrel's centre is on the point. Rubbing the median's side is a scrape, as for a rail. Bridge ends and lane drops taper (see [The road](#the-road)), so their rails slant and only scrape. |
| A cone | It flies off, and the Kestrel loses 30 px/s (`cone_slowdown: 30.0`). |
| Sand | Top speed drops to 90 px/s while the Kestrel's centre is on it (`sand_speed: 90.0`, slowing at `sand_drag: 200.0`). |
| Any Static hazard (Spark, Arc, Root, Snarl) | **Crash**, unless Charged. |

The numbers make a clear gradient. At cruise speed (140 px/s), the Kestrel
closes on a 110 px/s car at only 30 px/s, so a mistake is a bump. At top
speed it closes at 110 px/s, so the same mistake is a crash. Going fast is
a real risk.

A bump, a scrape or a cone breaks the Shave chain.

### Boost

| Property | Value | Key |
|---|---|---|
| Boost cells | start each Stage with 1; at most 3 | `driver.boost.start_cells: 1`, `max_cells: 3` |
| Charge from a Shave | ¼ cell | `shave_charge: 0.25` |
| Speed while Charged | 300 px/s | `speed: 300.0` |
| How long it lasts | 1.0 s, then speed eases back toward top speed | `seconds: 1.0` |

- Pressing B with at least one full cell spends it and Charges the Kestrel.
  Pressing B again while Charged adds another 1.0 s for another cell.
- **While Charged:**
  - The Static's hazards and cars are smashed on contact, for their score.
  - Traffic is knocked aside unharmed, for no score.
  - Cones go flying, with no slowdown.
  - Rails and rail noses still count as normal.
- A Charged Kestrel glows: the Orchid stripe turns Foam, and the flame
  shows.

### Fuel

| Property | Value | Key |
|---|---|---|
| Tank | 60 | `driver.fuel.tank: 60.0` |
| Burn | 1.0 a second (a full tank lasts 60 s) | `burn: 1.0` |
| Fuel can | +35 | `can: 35.0` |
| Speed on an empty tank | top and cruise speed both 90 px/s | `empty_speed: 90.0` |

Each Stage has three cans, placed where the tank has room for all 35, so
none is wasted against the 60 cap. Times are at the reference speed:

| Time | Can | Tank before → after |
|---|---|---|
| 0:00 | start | 60 |
| 0:40 | open road, no risk | 20 → 55 |
| 1:15 | risky: between a Sower's Sparks | 20 → 55 |
| 1:50 | risky: on the fork's harder branch (Stage 1) or in the gauntlet (Stage 2) | 20 → 55 |
| 2:15 | finish | 30 left |

- **Taking all three** finishes with about 30 to spare.
- **Taking only the open-road can** runs dry at 1:35 and crawls from there.
- **Missing one risky can** means a stretch at crawl speed. Missing the
  1:15 can means crawling from 1:35 to the 1:50 can (15 s of road). Missing
  the 1:50 can means crawling the last 5 s of road.

Fuel burns with time, so driving fast also saves fuel.

## Shaves

When the Kestrel passes something, it is a **Shave** if all of these hold:

- the Kestrel is going at least 160 px/s (`driver.shave.min_speed: 160.0`);
- the side gap between the two hitboxes is 6 px or less (`max_gap: 6.0`).

The pass counts at the moment the Kestrel's centre goes by the other's
centre.

- Traffic, Hounds and Sowers all count.
- Static hazards count double: passing within 6 px of a Spark, a Root, a
  Snarl or a live Arc's pylon.
- **The chain:**
  - Each Shave within 2.0 s of the last raises the chain by one
    (`chain_seconds: 2.0`), up to ×4 (`max_chain: 4`).
  - A Shave scores 50 × the chain (`driver.score.shave: 50`).
  - The chain ends after 2.0 s without a Shave, or at any bump, scrape or
    cone.
- Every Shave charges ¼ Boost cell, whatever the chain.
- The sound is a whoosh that rises in pitch with the chain, and the popup
  shows the chain.

## Relays (Restart Points)

A **Relay** is a Steel gantry over the road with an Orchid lamp. Passing
under a Relay makes it the Restart Point, and its lamp turns from blinking
to steady with a chime. Stage 1 has five Relays and Stage 2 has six,
counting the start line. No gap is more than 30 s at the reference speed,
including the gap from the last Relay to the finish.

On losing a life:

1. The Kestrel bursts and hit-stop plays.
2. The Kestrel reappears in the road's middle lane, 200 px past the Restart
   Point, at cruise speed.
3. The road is cleared for 400 px ahead: traffic and the Static's cars there
   are removed. The Static's hazards placed past the Relay are reset.
4. The tank refills to at least 30, half a tank (`driver.relay.min_fuel:
   30.0`), so a lost life doesn't beat finding cans. Boost cells and
   Power-ups are kept.
5. The Kestrel blinks for `kit.invulnerable_seconds`.

The last life lost is Game Over, as in Cabinet 1.

## Traffic

Traffic is neutral: people fleeing the Salt. Every traffic car is slower
than cruise speed, so the Kestrel always catches up from behind. Traffic
never comes the other way, because there is one road and it runs one way.

| Name | What it does | Size | Speed |
|---|---|---|---|
| **Runabout** | Keeps its lane. | 10×16 | 100–120 px/s (per spawn) |
| **Hauler** | Long and slow. Keeps its lane. Shaving one scores double. | 14×36 | 80 px/s |
| **Swerver** | Blinks an Orchid indicator for 0.6 s, then changes one lane (in 0.5 s), every 2–3 s. | 10×16 | 110 px/s |

Traffic is placed in the Stage file by distance and lane. It starts moving
once it comes within 120 px of the top of the screen, so the player always
meets it where the Stage file puts it.

Keys: `driver.traffic.<name>.<property>`.

**Graphics pass (#223).** Traffic is lit as the Kestrel is: a Foam glint on
the leading edge, Plum dithered down the right side, and tyres whose tread
steps with each car's own speed. Each indicator side is drawn rather than
mirrored, so the shading stays on the right when a car signals right.

## The Static

There are six kinds of Static. Like everything of the Static, they are Volt,
with a 1 px Foam outline on the cars. The cars carry Volt veins over a Dusk
body.

| Name | What it does | Size | Score | Stage |
|---|---|---|---|---|
| **Hound** | A car that hunts in packs. A Volt chevron blinks at the bottom of the screen in its lane for 1.0 s. Then it comes up from behind at 260 px/s, matches speed in the next lane, crackles for 0.5 s, and lunges one lane sideways at 160 px/s. It keeps doing this every 1.8 s. After 10 s it speeds off. It can be wrecked by shoving it into a rail, a traffic car or another of the Static, or by ramming it while Charged. | 12×20 | 500 | 1, 2 |
| **Sower** | A slow Static truck (100 px/s) ahead of the Kestrel. Every 0.7 s it drops a Spark in its lane, and it changes lanes every 2 s, signalling first. It can be wrecked the same ways as a Hound. | 14×28 | 600 | 1, 2 |
| **Spark** | A crackle on the road that lasts 5 s and then fizzles. | 8×8 | 50 | 1, 2 |
| **Arc** | A pylon at each road edge. On a 3.0 s cycle they flicker for 0.6 s, arc across the road for 1.0 s, then rest. They can't be destroyed: time the gap, or go through Charged. | beam 4 px tall | — | 2 |
| **Root** | When the Kestrel is within 190 px (the road ahead it can see at top speed), cracks glow Volt across one lane for 0.8 s. Then a Root bursts up and stays. | 24×24 | 300 | 2 |
| **Snarl** | A Static tangle across 1–3 lanes. It always leaves at least one lane open; going through it, rather than around it, needs Boost. | 24 px a lane × 16 | 800 (a big explosion) | 1 (one), 2 |

A Hound's lunge is a shove (see [Contact](#contact)). It kills only by
pushing the Kestrel into something that kills, such as a rail's nose or a
Spark. Hounds are bullies, not instant deaths.

Keys: `driver.enemies.<name>.<property>`, as in the proposed section.

**Graphics pass (#223).** The Hound and the Sower are lit from the top
left: a Plum rim inside the Foam outline on the lit side, Dusk below it.
Their tyres stand out from the body and turn between frames, as traffic's
do. The Hound's head stays dark round two Volt eye slits angled in, which
burn Foam while it crackles, and it has Volt tail lights. The Sower draws
both indicator sides, so its shading stays put when it signals right. A
wreck's hulk no longer lies still: it smoulders for good, Steel smoke
rising off the split every 0.25 s while its embers glow and fade in turn.

## Pickups and Power-ups

- **Fuel can** (8×10, Ember with a Steel cap): +35 fuel.
- **Boost cell** (8×8, an Orchid pip): +1 cell. Stage 1 has two of these
  and Stage 2 has three, placed with some risk.
- **Power-ups** are the shared kit capsule (10×10, Orchid rim, Foam letter),
  and the Kestrel takes one by driving through it. They carry from Stage 1
  to Stage 2 in the Save and clear at the Cabinet Transition, as DESIGN.md
  says.

| Letter | Power-up | Effect | Max |
|---|---|---|---|
| G | Grip | steering speed +20 px/s | 2 (170) |
| C | Cell | Boost cells max +1 | 2 (5 cells) |
| S | Shield | absorbs the next crash: the Kestrel spins once in 0.5 s, keeps its speed less 60 px/s, and blinks for 1 s | 1 at a time |

Keys: `driver.power_ups.grip_step: 20.0`, `grip_max_steps: 2`,
`cell_max_steps: 2`, `shield_spin_seconds: 0.5`, `shield_slowdown: 60.0`,
`shield_blink_seconds: 1.0`. A Power-up taken when it is already at its max
scores 1,000.

- Stage 1 places them in the order G, S, C.
- Stage 2 places them in the order S, C, G.
- In each Stage, one of the three is on a fork's harder branch.

**Graphics pass (#223).** The fuel can is shaded Plum down its right side
and carries a Foam drop on its face; every 1.2 s a thin Foam shine sweeps
across it, so it catches the eye among the cars. The Boost cell is
outlined in Dusk and shaded Plum to the lower right, so it reads as a
round cell on the asphalt with its glint turning round the rim.

## The road

The road is built from **sections**, each of which has:

- a length;
- 2–5 lanes, each 24 px wide;
- a centre shift, which moves the road's centre line sideways over the
  section with a smoothstep;
- an edge on each side: a **rail** (Steel, which scrapes), **sand** (Clay,
  which slows, with a rail beyond it), or **open** (the Salt, which counts
  as sand).

**Kinds of section:**

- **Straight:** any section without a fork, bridge or roadworks.
- **Fork:** the road splits around a railed median for its length, then
  joins again. Each branch has its own lane count. An overhead sign 400 px
  before the median's nose shows the split.
- **Bridge:** rails on both sides, no sand, at most 3 lanes, over a dark
  drop.
- **Roadworks:** a lane closes behind a run of cones. Steel-and-Orchid
  chevron boards stand 300 px before the first cone.

**Rules every road keeps:**

- The centre shift is never steeper than 1 px sideways for every 4 px of
  road (`driver.road.max_slope: 0.25`). At top speed, that is 55 px/s of
  steering, well inside 130.
- Lane counts change only by tapering over 160 px or more.

## Stage 1: The Salt (dusk)

It is about 25,000 px long, which is 2:15 at a decent player's average of
185 px/s. The road is wide and mostly straight, and the danger is traffic
and speed.

| Time | Beat | What happens |
|---|---|---|
| 0:00 | Open road | Four lanes and light Runabouts. The player learns to steer, use the gas and Shave. |
| 0:15 | Traffic | Haulers and Swervers thicken the road, and the first rail edges appear. **Relay** at 0:30. |
| 0:35 | First Hound | One Hound on a wide, railed road with no traffic. It teaches the shove into the rail. Power-up **G**. Fuel can (0:40) on the open road. |
| 0:55 | Roadworks | Lanes close behind cones on gentle curves. **Relay** at 0:55. |
| 1:15 | Sower | A Sower ahead lays Sparks across a three-lane road with Runabouts. Overtake it, or shove it. A fuel can (1:15) between its Sparks. Power-up **S**. **Relay** at 1:20. |
| 1:35 | Fork | The left branch is narrow and railed, with a Boost cell, Power-up **C** and a fuel can (1:50). The right branch is wider, with traffic. **Relay** at 1:45. |
| 1:55 | The twist | A two-lane bridge with traffic and two Hounds. Then one Snarl across two of three lanes: Boost through it, or Shave past it. |
| 2:15 | Finish | The finish gantry is the Stage clear. |

## Stage 2: The Spire Road (night)

It is about 25,000 px long, 2:15 at 185 px/s, with the Spire growing on the
horizon. The road is narrower and curvier, and the Static is everywhere.

| Time | Beat | What happens |
|---|---|---|
| 0:00 | Arcs | A calm three-lane road through one pair of Arcs, then a second pair with Runabouts. |
| 0:20 | Roots | Roots break the road in a staggered pattern on curves. A Boost cell sits between two of them. **Relay** at 0:20. |
| 0:40 | Bridge | A long two-lane bridge with Arcs at both ends and a Hound pack (two) in the middle. A fuel can (0:40) at the bridge's start, clear of the pack. Power-up **S**. **Relay** at 0:40. |
| 1:05 | Sowers | Two Sowers, out of step, lay Sparks on a four-lane road with Swervers. A fuel can (1:15) between the Sparks. **Relay** at 1:05. |
| 1:25 | Fork | The left branch goes through overgrown streets: Roots, a Snarl, a Boost cell and Power-up **C**. The right branch is a railed bypass with Haulers. **Relay** at 1:25. |
| 1:45 | The gauntlet | Snarls staggered across three lanes, Arcs, and a Hound. Every Snarl leaves a lane open. Power-up **G**, a Boost cell and a fuel can (1:50). **Relay** at 1:45. |
| 2:05 | The lip | The road narrows to two lanes at the edge of the Sink. Light traffic. |
| 2:15 | Finish | The finish gantry ends the Stage, and the 2 → 3 Transition starts. |

## Stage files

`assets/stages/road-1.ron` and `road-2.ron` hold:

- `sections`: the road (see [The road](#the-road)), in order;
- `spawns`: traffic, the Static, pickups and Power-ups. Each spawn has a
  distance along the road, a lane (or a branch and a lane on a fork), and
  fields for its kind, such as a Runabout's speed or an Arc's phase;
- `relays`: distances along the road;
- `finish`: the distance of the finish gantry.

**Stage tests** (`driver/stage_checks.rs`) hold the Stages to this doc:

- The finish takes 120–150 s at the reference speed of 185 px/s
  (`driver.road.reference_speed: 185.0`).
- Relays are at most 30 s apart at the reference speed, counting the start
  line as the first and the finish as the last.
- Fuel: the test drives the Stage at the reference speed, burning fuel
  with the 60 cap and slowing to `empty_speed` when the tank is dry,
  rather than summing the cans. Taking every can, the Stage must finish
  with at least 20 to spare. Taking only the open-road can, the tank must
  run dry before the finish.
- No slope is steeper than `max_slope`, and every lane taper is at least
  160 px.
- **There is always a way through without Boost.** At every point, at least
  one lane is free of Snarls and Roots, and Arcs leave a gap at 185 px/s.
- The first 3 s of each Stage are clear of the Static.
- The Power-ups, cans and cells match this doc in number and order.
- The autopilot drives both Stages without losing a life.

## Scoring

| Event | Points | Key |
|---|---|---|
| Distance | 10 per 100 px | `driver.score.per_100px: 10` |
| Shave | 50 × the chain (×1–×4), doubled past the Static and Haulers | `shave: 50` |
| The Static wrecked or smashed | its score (enemy table) | `driver.enemies.<name>.score` |
| Fuel left at the finish | 20 per unit | `fuel_per_unit: 20` |
| Power-up taken at its max | 1,000 | `maxed_power_up: 1000` |
| Stage clear | 3,000 | `stage_clear: 3000` |
| No-miss bonus | 5,000 | `no_miss: 5000` |

The target for a perfect Stage is about 30,000, the same as UPDRAFT's, so
the third extra life (120,000) still lands around the end of Cabinet 2 for a
perfect player. It isn't proven yet. Distance, the clear, the no-miss bonus
and fuel make about 11,700, which leaves about 18,000 for Shaves and the
Static. Whether the Boost economy allows that depends on the Stage files.
So the balance test first **reports** the perfect total, computed from the
Stage files and tuning, with every car Shaved at ×4 and every Static
wrecked. The 26,000–34,000 band becomes a hard check once the Stage files
are tuned to it.

## Art

The sprites are generated by `scripts/art/c2_road_cars.py`,
`c2_road_static.py` and `c2_road_scenery.py` (slice F1). The scripts are seeded, so
running them again writes the same files. A test
(`driver_sprites_keep_their_sizes_and_palette_rules`) holds them to the
sizes below and to the palette rules: Clay only on sand and the Salt,
Volt only on the Static, and the ground drawn in background roles only.
Sprites face up (nose up), and where the notes say "mirrored", the code
flips the sprite for the other side.

| Sprite | Size | Frames |
|---|---|---|
| `c2_kestrel` | 12×20 | 30: lean + 5 × look. Leans 0–4 are −2…+2 (2 straight). Looks: 0 rolling, 1 Charged (stripe Foam), 2 rolling with the tread stepped on, 3 Charged with the outline glowing Orchid, 4–5 braking (tread A, B) |
| `c2_kestrel_flame` | 8×10 | 4 flicker, drawn under the tail while Charged |
| `c2_runabout`, `c2_swerver` | 10×16 | 0 plain, 1 left indicator, 2 right indicator; 3–5 the same with the tread stepped on |
| `c2_hauler` | 14×36 | 0–1 the tread's two steps |
| `c2_hero_run` | 4×6 | the 1 → 2 run: stride 0, 1, 0, 2; 3 getting in |
| `c2_hound` | 12×20 | 0–1 hunting, 2–3 crackle before a lunge (the tyres turn between each pair) |
| `c2_hound_warning` | 12×8 | the chevron: 0 bright, 1 dim |
| `c2_hound_wreck` | 12×20 | 0 overload, 1 splitting, 2 the burnt hulk (no Volt), 3–4 smoke rising off it (the hulk cycles 2, 3, 4) |
| `c2_sower` | 14×28 | 0–1 pulse (the tyres turn between them), 2 dropping a Spark, 3 signalling left, 4 right |
| `c2_sower_wreck` | 14×28 | 0 overload, 1 splitting, 2 the burnt hulk (no Volt), 3–4 smoke rising off it (the hulk cycles 2, 3, 4) |
| `c2_spark` | 8×8 | 0–3 crackle, 4–5 fizzle (a Dusk shadow under it, so it sits on the road) |
| `c2_arc_pylon` | 8×12 | 0 rest, 1 flicker (warning), 2 live |
| `c2_arc_beam` | 8×4, tiles sideways | 0–2 live, 3 the warning's dotted line |
| `c2_root_crack` | 24×24 | 0 dim, 1 glowing |
| `c2_root` | 24×24 | 0–2 bursting, 3–4 standing |
| `c2_snarl` | 24×16, one per lane | 3 writhing |
| `c2_asphalt` | 24×24, tiles | one lane |
| `c2_lane_dash` | 2×24, tiles down | 12 px dash, 12 px gap |
| `c2_rail`, `c2_bridge_edge` | 4×16, tiles down | left edge (mirrored for right) |
| `c2_sand` | 16×16, tiles | the sand verge |
| `c2_salt` | 64×64, tiles | the Salt (Stage 1, open edges and beyond the rails) |
| `c2_verge_night` | 64×64, tiles | the Salt at night (Stage 2); drivable sand stays `c2_sand` |
| `c2_bridge_drop` | 32×32, tiles | under a bridge |
| `c2_rail_nose` | 8×8 | a fork median's nose, pointing up |
| `c2_cone` | 6×6 | 0 standing, 1–3 tumbling |
| `c2_chevron_board` | 12×8 | pointing left (mirrored for right) |
| `c2_fork_sign` | 24×12 | the overhead fork sign |
| `c2_gantry_post`, `c2_gantry_beam` | 6×10, 8×6 (beam tiles sideways) | Relay and finish gantries |
| `c2_relay_lamp` | 6×6 | 0 dark, 1 lit (blink until passed, then lit) |
| `c2_finish_banner` | 8×8, tiles sideways | the finish gantry's chequers |
| `c2_fuel_can` | 8×10 | 0 plain, 1–3 a Foam shine sweeping across (shown for 0.45 s every 1.2 s) |
| `c2_boost_cell` | 8×8 | 4, a glint turning round its Dusk-outlined, Plum-shaded rim |
| `c2_boost_pip` | 6×7 | the HUD's Boost cells: 0–4 empty to full by quarters, 5 full with a glint |
| `c2_edge_line` | 1×24, tiles down | the solid edge line, an Ember reflector every 24 px |
| `c2_shade` | 4×4, tiles | the dithered shadow under gantries and the fork sign |
| `c2_lamp`, `c2_lamp_pool` | 5×5, 36×32 | a Spire Road lamp's head, and its pool of light on the road |
| `c2_delineator` | 3×6 | a marker post along the Salt's open edges |
| `c2_horizon` | 160×20, tiles sideways | the far ridges |
| `c2_spire` | 24×48 | 0–2 small, nearer, near (Stage 2 grows it) |

Power-ups use the shared `capsule`, and explosions use the shared kit
`burst`.

**Depth (#223, `scripts/art/c2_road_depth.py`, `view.rs`).** The light
comes from the horizon ahead, so shadows fall down the screen. All of it
is looks only: no hitbox, distance or timing depends on it.

- A solid Foam **edge line** runs just inside each edge of the asphalt
  (3 px in from a rail, 1 px from sand or the Salt) and along both sides
  of a fork's median, so the road's edge and the fork's split read at top
  speed. The lane dashes are unchanged.
- **The drop under a bridge** is far below, so it scrolls at half the
  road's speed.
- **Gantries, Relay lamps and the fork sign stand above the road.** They
  scroll 1.15× as fast as it, about the Kestrel's line, so each still
  passes over the Kestrel at its own distance. Each casts a dithered Dusk
  shadow 7 px down the road.
- **The Spire Road is lit** (Stage 2): a street lamp every 96 px of road,
  on alternate sides, on any railed edge. Its arm reaches from a post on
  the rail to 8 px over the asphalt, and a pool of dithered Steel light
  lies on the road under it.
- **The Salt** (Stage 1): marker posts with Ember reflectors every 48 px
  along open edges, and specks of salt dust blowing across, passing 1.35×
  as fast as the road because they are nearer the camera.

**Feedback (#223, `feedback.rs`, `hud.rs`).** Looks only, like the depth.

- **Boost:** firing it bursts Orchid sparks off the tail and shakes the
  screen a little. While Charged, Foam speed streaks rush down the screen
  at 1.6× the Kestrel's speed. The HUD's pips are `c2_boost_pip`. They fill
  by quarters, a cell that fills glints for 0.6 s, and full cells twinkle
  every 1.5 s, so a ready Boost catches the eye.
- **Shaves:** the popup reads SHAVE, then the chain past ×1, then the points
  ("SHAVE X3 150"). At the top chain it blinks. Three Foam slipstream lines
  flick past on the side that was shaved.
- **Fuel:** LOW FUEL blinks over the gauge under the low mark, and EMPTY
  (slower) on an empty tank. Fuel coming in (a can, a Relay's refill)
  flashes the gauge's frame Foam.
- **Pickups:** taking one bursts in its colour (an Ember can, an Orchid
  cell, a Foam Power-up). Its name (FUEL, BOOST, GRIP, CELL, SHIELD, or a
  maxed Power-up's points) rises from where it was.

## Sound and music

- **Stage 1:** about 140 BPM. A driving bassline under a bright square
  lead, open and fast.
- **Stage 2:** about 150 BPM, in a minor key, with noise percussion that
  thickens toward the Sink.
- **The engine:** a looped tone whose pitch follows speed, with a roar
  layered on while Charged. It keeps under the music, as UPDRAFT's did: the
  `repeated_sounds_sit_under_the_music` rule applies.
- **Effects:**
  - Driving: tyre chirp on a hard steer at top speed, bump, rail scrape,
    cone knock.
  - Shaves: a whoosh that rises with the chain.
  - Boost: Boost ignition, and a cell charged.
  - Pickups: fuel can, low-fuel beep, the Power-up chirps.
  - The Static: Hound chevron ping, Hound lunge crackle, Sower drop, Arc
    hum and zap, Root rumble and burst, Snarl smash.
  - Relays and endings: Relay chime, Shield break, crash, the "STAGE CLEAR"
    sting, and the Root burst that opens the 2 → 3 Transition.

**As built (slice F2).** The songs are `Salt` (A major, 140 BPM),
`SpireRoad` (G minor, 150 BPM) and `SpireRun`, The Spire Road's A section
over thicker percussion (a hat on every row, a doubled snare, rolling noise
toms). `SpireRun` plays for the last 20 s of Stage 2, the same run-out rule
as every other Cabinet's second Stage, and that is where the percussion
thickens toward the Sink. Decisions:

- **The engine is six pre-rendered pitch steps** (`Motor1` at crawl to
  `Motor6` at top speed, about two and a half semitones apart), each a short
  burst sent every 0.1 s, as UPDRAFT's engine was. The speed picks the step.
  This keeps the mixer as it is: there's no live pitch control.
- **While Charged, `MotorRoar` replaces the engine step.** It is the engine
  one step above `Motor6` with the roar mixed in. Layered on top of `Motor6`,
  the roar had to be too faint to hear before the pair sat under the music.
- **Levels.** Held at its send rate, every engine step is −23 to −24.5 dB RMS
  and `MotorRoar` is −23.5 dB. The rail scrape is −28 dB, sent every 0.15 s.
  All of them are at least 2 dB under the quietest Stage track
  (`repeated_sounds_sit_under_the_music` checks it). The driver's own tracks are louder (`Salt` −17.6 dB,
  `SpireRoad` −19.1 dB), so in this Cabinet the engine sits further under.
- **Reused sounds:** the crash (`LifeLost`, `ExplosionLarge`), the Shield
  (`PowerUpShield`, `ShieldBreak`), the low-fuel beep (`LowFuel`), the Arc's
  flicker (`ArcHum`), a maxed Power-up (`Medal`) and `FinalHit`. They
  stayed when the flier was removed.

**Who sends what.** `driver/sound.rs` paces the Kestrel's own sounds from
its state each frame:

- the engine step, every 0.1 s from the first frame, since the Kestrel never
  stops. Above top speed, which only Boost reaches, it sends `MotorRoar`;
- `TyreChirp` when the sideways speed rises through 60% of the steering speed
  at 95% of top speed or more, once per steer;
- `RailScrape` every 0.15 s while scraping;
- `ConeKnock`, `RelayChime` when the Kestrel passes under a Relay going
  forward, and `ExplosionLarge` on a lost life.

The sound thresholds are constants in `sound.rs`, as UPDRAFT's were, not
tuning. The slices that add the
rest send their sounds where they happen:

- B: `Bump`, `Shave1`–`Shave4` by the chain, `BoostIgnite` and
  `CellCharged`;
- C: the Static's sounds;
- D: `FuelCan`, `LowFuel`, `PowerUpGrip`, `PowerUpCell`, `PowerUpShield`,
  `ShieldBreak` and `Medal`.

## Attract Mode demo and Practice

- **Demo:** the autopilot drives the first 20 s of Stage 1, Shaving traffic
  and building a chain. As in UNDERFIELD, it is an autopilot and not a
  button-timed script, so it copes with a browser's uneven frames. It must
  finish the slice without losing a life on the default tuning, and a test
  runs it. *Decision (slice G3):* on screen the demo lasts
  `attract_demo_seconds` (10 s), the same as every other Cabinet's demo, so
  Attract Mode keeps one rhythm. The test still drives the full 20 s, so a
  longer demo stays safe if that number goes up.
- **Autopilot:** it picks the lane with the most clear road ahead and
  prefers Shaves when they are safe. It Boosts only through a Snarl that
  blocks its lane, and brakes when a car closes faster than the crash speed.
  `?autopilot` and `scripts/stages-web.sh` use it too. While it Shaves a
  car, it doesn't brake for that car once the Kestrel is clear beside it,
  because the Shave's gap sits inside the margin it keeps from everything
  else.
- **Practice:** unchanged. Practice starts Stage 1 with fresh lives, a
  full tank, the starting Boost cells and no Power-ups.

## Marquee name

The user picked **HEADLONG** (#206), from these proposals. One word, like
UPDRAFT and HIGHWIRE. It means fast and reckless, which is the game's one
idea, and it reads well in the marquee font.

The alternatives were:

- **CAUSEWAY**: the road across the Salt. It's about place, like UNDERFIELD.
- **NIGHT RELAY**: the courier car, running Relay to Relay. It's two words,
  like STATIC TIDE.
- **BLACKTOP**: plain road-racing slang, short and hard-sounding.

## Proposed `tuning.ron` section

```ron
driver: (
    debug_autopilot: false,
    camera: (y_cruise: -60.0, y_top: -84.0, y_boost: -92.0, ease_seconds: 0.4),
    kestrel: (
        cruise_speed: 140.0, top_speed: 220.0, crawl_speed: 70.0,
        accel: 110.0, coast: 60.0, brake: 240.0,
        steer_speed: 130.0, steer_accel: 1000.0, steer_settle: 1400.0,
        hitbox: (8.0, 16.0), hit_stop_seconds: 0.15,
    ),
    contact: (shove: 90.0, bump_slowdown: 20.0, crash_closing_speed: 60.0,
              scrape_drag: 120.0, cone_slowdown: 30.0, sand_speed: 90.0,
              sand_drag: 200.0),
    boost: (start_cells: 1, max_cells: 3, shave_charge: 0.25, speed: 300.0,
            seconds: 1.0),
    fuel: (tank: 60.0, burn: 1.0, can: 35.0, empty_speed: 90.0, low: 0.2),
    shave: (min_speed: 160.0, max_gap: 6.0, chain_seconds: 2.0, max_chain: 4),
    relay: (min_fuel: 30.0, respawn_offset: 200.0, clear_ahead: 400.0),
    road: (lane_width: 24.0, max_slope: 0.25, min_taper: 160.0,
           reference_speed: 185.0, sign_lead: 400.0, roadworks_lead: 300.0),
    traffic: (
        runabout: (speed: (100.0, 120.0)),
        hauler: (speed: 80.0),
        swerver: (speed: 110.0, signal_seconds: 0.6, change_seconds: 0.5,
                  interval_seconds: (2.0, 3.0)),
        wake_margin: 120.0,
    ),
    power_ups: (grip_step: 20.0, grip_max_steps: 2, cell_max_steps: 2,
                shield_spin_seconds: 0.5, shield_slowdown: 60.0,
                shield_blink_seconds: 1.0),
    enemies: (
        hound: (score: 500, warn_seconds: 1.0, arrive_speed: 260.0,
                crackle_seconds: 0.5, lunge_speed: 160.0,
                interval_seconds: 1.8, give_up_seconds: 10.0),
        sower: (score: 600, speed: 100.0, drop_seconds: 0.7,
                lane_change_seconds: 2.0),
        spark: (score: 50, life_seconds: 5.0),
        arc: (period_seconds: 3.0, warn_seconds: 0.6, live_seconds: 1.0),
        root: (score: 300, trigger_range: 190.0, warn_seconds: 0.8),
        snarl: (score: 800),
    ),
    score: (per_100px: 10, shave: 50, fuel_per_unit: 20, maxed_power_up: 1000,
            stage_clear: 3000, no_miss: 5000),
)
```

## Decisions and reasons

- **The car holds cruise speed, and the gas only adds speed.** With no
  input the Kestrel still moves, so the game is always going somewhere, and
  the player's choice is how much faster to risk. Down brakes for the rare
  moment when it's needed.
- **Boost-ram is the only attack.** The issue asks for "no gun-spam" and
  for any weapon to be secondary. Shaves earn the attack, so the weapon
  rewards the core skill instead of replacing it.
- **Shaves charge Boost.** The risky line pays twice, in score and in power.
  This is the loop that makes the Cabinet fun, and it plays nothing like the
  other three Cabinets.
- **Static on the road kills, and Static on wheels shoves.** It is a single
  rule the player can read at a glance, and it makes ramming and shoving the
  way to fight.
- **Crash speed depends on closing speed.** This keeps cruise speed safe and
  top speed thrilling, which makes speed itself the difficulty dial.
- **One-way road, no oncoming traffic, steering that doesn't depend on
  speed.** Every threat comes from ahead or is announced from behind, so
  reading the road is fair at 320×240.
- **Same palette, same HUD gauge.** Cabinet 2's palette and its fuel gauge
  stayed when the flier code was removed. That way the Transitions' recolour
  step needs no change, and the gauge doesn't have to be redrawn. Dusk and
  Plum suit a night highway.
- **The Transitions are rewritten, but the story keeps its turns.** In
  1 → 2 the camera now tilts from side-on to overhead, and the Hero swaps
  the downed Wren for the Kestrel. In 2 → 3 there is no ejection and no
  parachute: the Kestrel flips, the Hero is thrown clear, and the Hero
  slides down the Sink's spoil wall to its shaft floor. Where Cabinet 3
  starts, and where its wreck is, don't move. Only the vehicle and how the
  Hero gets down change.
- **Relays at most 30 s apart, including the last one to the finish.** A
  lost life costs a dent, not a replay.
- **Fuel burns with time, not distance, and a tank is under half a Stage.**
  Burning with time rewards speed, which is the point of the Cabinet. A
  small tank makes the risky cans worth the risk. An empty tank slows the
  Kestrel instead of ending the life.
