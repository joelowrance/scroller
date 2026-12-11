# Design decisions

The settled design from the first design session (2026-11). Terms are defined
in [GLOSSARY.md](../GLOSSARY.md). Per-Cabinet designs live in
[`docs/cabinets/`](cabinets/). Changing a decision here is the user's call.

## Originality

Every Cabinet is an original game in a classic 80s arcade *genre*. Mechanics
may feel familiar; names, characters, art, audio and level layouts are all
original. No ROM assets, no recreations of specific existing games, even
renamed.

## The Run

- Four Cabinets in a fixed order, two Stages each:
  1. Side-scrolling shooter (ship)
  2. Maze chase, GROUND FAULT (on foot, clears a sealed station one maze at
     a time; it replaces HEADLONG, the top-down driver, in #233, which had
     replaced the thrust-and-gravity flier in #206)
  3. Dig-and-trap tunneler (on foot, underground, one screen at a time)
  4. Vertical climber (on foot, scrolls upward)
- One Hero for the whole Run: pilots the ship in Cabinet 1, crash-lands at
  the start of Cabinet 2, and is on foot from there to the end.
- One score and one pool of lives across the Run. 3 lives at the start, an
  extra life at 20,000 then every 50,000, capped at 5.
- Losing a life puts the Hero back at the nearest Restart Point in the
  current Stage, not the Stage start.
- Losing the last life is Game Over: final, the Save is gone.
- After Cabinet 4 the Ending plays and the Run is over. No second lap.
- One fixed difficulty, no difficulty menu. Every gameplay number lives in
  `assets/tuning.ron` so it can be tuned without code changes.

## Stages

- A Stage takes a decent player 2–2.5 minutes, in every Cabinet, so a Run is
  about 20. Anything longer gets boring (the user, #67, then #98). A Stage is
  trimmed by cutting or tightening beats, never by speeding up the scroll.
- No bosses. A Stage ends when the Hero reaches the end of its scroll. The
  two Cabinets that don't scroll are played one screen at a time, three
  screens a Stage: in the maze chase a Stage ends when the last Node of its
  third maze goes out, and in UNDERFIELD when the Hero leaves the Stage's
  third Field through its Gate.
- A Stage Card plays between a Cabinet's two Stages.

## Save

- Written only when a Stage is cleared; used up as soon as the next Stage
  begins. There is no save-and-quit from pause; the safe place to stop is
  the Stage Card ("B: QUIT, RESUME LATER").
- Only one Save exists. New Run asks before abandoning it.

## Power-ups

Power-ups belong to their Cabinet: they carry from Stage 1 to Stage 2 (the
Save records them) and are cleared at each Cabinet Transition.

## Cabinet Transitions

Each is its own unique sequence that connects the two Cabinets as one story:

1. **1 → 2:** the ship banks up the shaft and out onto the plain, the camera
   tilts 90° from side-on to overhead, and the ship, clipped by the Static,
   skids to the lip of the Sink. The Hero is thrown clear at the hatch of
   Sinkhead, the Static's station, and the ship goes over the edge. The
   Hero goes in on foot.
2. **2 → 3:** the last Node goes out and the station shorts out. The floor
   of its lowest deck gives way, the camera tilts back to side-on, and the
   Hero slides down the Sink's spoil wall to its shaft floor, where the
   ship lies burning.
3. **3 → 4:** the Hero breaks out of the ground at the foot of a huge tower
   and starts climbing; the view pans upward.

## Practice

A Cabinet cleared in any Run is unlocked for Practice permanently. Practice
gives fresh lives, shows a score, and never touches the Save or the High
Score Table.

## High Score Table and Attract Mode

Local top ten with three initials, recorded at Game Over or after the
Ending. Attract Mode cycles title, a gameplay demo, then the High Score Table.
The demo plays a scripted slice of one Cabinet (a different one each round,
Practice-locked ones included) through the real game systems, with the
Session in `Mode::Demo`: no Save, score, High Score or Progress is written.
Any button returns to the title menu.

## Controls

Two buttons plus Start, the same everywhere, plus gamepad support. No touch
controls in version 1.

| Input              | STATIC TIDE     | GROUND FAULT (maze chase)         | On-foot Cabinets |
|--------------------|-----------------|-----------------------------------|------------------|
| Move (WASD/arrows) | move            | run (keeps running to a wall)     | move / climb     |
| A (Space, Z)       | fire            | Slam (shut the shutter behind)    | jump             |
| B (`;`, X)         | drop bomblets   | Slam (the same as A)              | fire             |
| A+B together       | the Undertow    | Slam (once)                       | —                |
| Start (Enter, Esc) | pause           | pause                             | pause            |

In STATIC TIDE, B drops ground bombs (bomblets, unlimited and
rate-limited) and pressing A and B together sets off the Undertow, its
screen-clearing bomb (the user's decision on #231).

UNDERFIELD (Cabinet 3) has no jump and no gun: there A sets a prop and B is
the Jolt, its short-range tool (#136; for the user's call in #140). The maze
chase (#233) has one verb, Slam, on both buttons, so the five-second bar
has as little to learn as possible ([cabinets/2-maze.md](cabinets/2-maze.md),
Controls).

## Look and sound

- 320×240 internal resolution, integer-scaled with crisp pixels, 4:3.
- Each Cabinet has its own limited palette, so the look changes at every
  Cabinet Transition.
- Art and audio are generated in code first (pixel grids; square/noise chip
  sounds and a small chiptune sequencer). Any piece can later be swapped for
  a CC0 asset. The user does not draw.

## Platforms

Browser first (GitHub Pages, rebuilt on every push to `main`), desktop too.
Saves and scores work in both.

## Naming

The game is **ONE MORE CREDIT**. "Scroller" is only the repository and crate
name. Each Cabinet is presented as its own arcade machine with a marquee
name, shown wherever the game names the Cabinet (Stage Cards, Cabinet
Transitions, the HUD, Practice, the Attract Mode demo and the Ending):

1. **STATIC TIDE**, the side-scrolling shooter
2. **GROUND FAULT**, the maze chase (#233; the PM picked the name from the
   proposals in [cabinets/2-maze.md](cabinets/2-maze.md#marquee-name)). It replaces
   HEADLONG, the top-down driver (retired in
   [cabinets/retired/2-driver.md](cabinets/retired/2-driver.md)), which had
   replaced UPDRAFT, the thrust-and-gravity flier (retired in
   [cabinets/retired/2-thrust-flier.md](cabinets/retired/2-thrust-flier.md)).
   HEADLONG still plays until #233 step 5 swaps it out; until then
   `?maze` on the web URL (or `maze.enabled`) plays GROUND FAULT instead.
3. **UNDERFIELD**, the dig-and-trap tunneler
4. **HIGHWIRE**, the vertical climber
