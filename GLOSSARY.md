# ONE MORE CREDIT

An 80s-arcade mashup: a sequence of original games, each in a classic arcade genre, played as one continuous arcade run.
"Scroller" is only the repository and crate name.

## Language

**Cabinet**:
One of the mashup's original games, in a single classic arcade genre, made up of two Stages.
_Avoid_: Game, mini-game, world

**ONE MORE CREDIT**:
The game's name, shown on the title logo, the window and the web page.
_Avoid_: Scroller (that's the repository and crate)

**Marquee name**:
The name on a Cabinet's marquee, since each Cabinet is presented as its own arcade machine: STATIC TIDE, GROUND FAULT (the maze chase, Cabinet 2 from #233; until it swaps in, HEADLONG, the top-down driver it replaces, still plays), UNDERFIELD and HIGHWIRE. The game shows it wherever it names a Cabinet.
_Avoid_: Title, working name

**Stage**:
One of the two playable sections of a Cabinet.
_Avoid_: Level

**Cabinet Transition**:
The showpiece sequence that plays between one Cabinet and the next.
_Avoid_: Level transition, cutscene

**Maze**:
One screen-sized maze of GROUND FAULT, the maze chase (Cabinet 2); a Stage is three mazes, played in order, and a maze is cleared when its last Node goes out.
_Avoid_: Level, board, room

**Node**:
A speck of the Static on a maze's floor; the Hero puts it out by running over it, and the count of Nodes left is the maze's goal.
_Avoid_: Dot, pellet, pickup

**Hunter**:
One of the Static's machines that chase the Hero through a maze (Hob, Warden, Latch, Skulk); touching one costs a life unless it is grounded.
_Avoid_: Ghost, enemy (in Cabinet 2), monster

**Coil**:
The room in a maze where the hunters start and where earthed hunters re-form; the Hero can't enter it.
_Avoid_: Pen, house, base

**Breaker**:
A lever box on a maze's floor; running over it starts a surge, in which the hunters are grounded (they slow and flee) and touching one earths it for points.
_Avoid_: Power pellet, power-up (that's the capsule), energizer

**Shutter**:
A door in a maze corridor; it shuts when the Hero Slams it (A or B), behind Latch, or on the station's lockdown cycle, and a shut one is a wall.
_Avoid_: Gate (that's UNDERFIELD's), hatch

**Slam**:
The maze chase's one verb (A or B): it shuts the nearest Shutter the Hero has just run through, for a few seconds; three per maze.
_Avoid_: Close, lock, door button

**Surge**:
The few seconds after the Hero throws a Breaker, in which the hunters are grounded: slowed, fleeing, and earthed for points by a touch.
_Avoid_: Power mode, frightened mode, power-up

**Field**:
One screen-sized dig area of an UNDERFIELD Stage; a Stage is three Fields, played in order.
_Avoid_: Room, screen, level

**Core**:
A charged pickup buried in an UNDERFIELD Field; taking every core in a Field opens its Gate.
_Avoid_: Gem, crystal, collectible

**Gate**:
The exit in an UNDERFIELD Field's edge; it opens once the Field's cores are taken, and walking through it clears the Field.
_Avoid_: Door, exit, hatch

**Stage Card**:
The brief interstitial between a Cabinet's two Stages.
_Avoid_: Loading screen, Stage transition

**Power-up**:
A pickup that improves the Hero's abilities for the rest of the current Cabinet.
_Avoid_: Upgrade, item, buff

**Formation**:
A group of enemies that enter together; destroying every member earns a reward, such as a Power-up.
_Avoid_: Wave, squad, group

**Practice**:
Playing a single previously cleared Cabinet outside a Run; it never touches the Save or the High Score Table.
_Avoid_: Replay, free play, level select

**Hero**:
The single character the player controls through every Cabinet of a Run, whether piloting a ship or on foot.
_Avoid_: Player (that's the human), protagonist, character

**Restart Point**:
A place within a Stage where the Hero reappears after losing a life (but not the last one).
_Avoid_: Checkpoint, respawn

**Relay**:
A gantry over the road in HEADLONG, the top-down driver being retired in #233; driving under one makes it the Restart Point. The entry goes when HEADLONG's code does.
_Avoid_: Checkpoint, gate

**Shave**:
Passing a car or a Static hazard at speed with only a hair's gap in HEADLONG (retiring in #233); it scores, builds a chain and charges Boost.
_Avoid_: Near miss, close call

**Boost**:
HEADLONG's only attack (retiring in #233): spending a cell makes the car Charged, a second of extra speed in which it smashes the Static it touches.
_Avoid_: Nitro, turbo, weapon

**Traffic**:
The neutral cars on HEADLONG's road (retiring in #233), slower than the Hero's car; never part of the Static.
_Avoid_: Civilians, NPCs

**Run**:
One playthrough of the Cabinets, starting from the first.
_Avoid_: Playthrough, session, campaign

**Ending**:
The "you finished" sequence shown when a Run clears the final Cabinet; it ends the Run.
_Avoid_: Win screen, finale, credits

**Game Over**:
The end of a Run, reached by losing the last life; a Run that reaches Game Over can never be resumed.
_Avoid_: Death, fail

**High Score Table**:
The local top-ten list of Run scores, each tagged with three initials.
_Avoid_: Leaderboard, rankings

**Attract Mode**:
The self-running title loop shown when nobody is playing, including the High Score Table.
_Avoid_: Demo, idle screen

**Save**:
The record of an unfinished Run, written each time a Stage is cleared and used up as soon as the next Stage begins; it only exists between Stages.
_Avoid_: Checkpoint, savegame, suspend
