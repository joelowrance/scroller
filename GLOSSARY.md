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
The name on a Cabinet's marquee, since each Cabinet is presented as its own arcade machine: STATIC TIDE, GROUND FAULT (the maze chase, which replaced HEADLONG, the top-down driver, in #233), BREACH LINE (the twin-stick arena, which replaced UNDERFIELD, the dig-and-trap tunneler, in #272; a working name until the PM picks) and HIGHWIRE. The game shows it wherever it names a Cabinet.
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
One of the Static's machines that chase the Hero through a maze (Hob, Skulk, Warden, and the Mites); touching one costs a life, and the Arc kills it.
_Avoid_: Ghost, enemy (in Cabinet 2), monster

**Mite**:
The smallest hunter: fast, fragile, and sent out in swarms, mostly by a Pressure step; a killed Mite doesn't come back.
_Avoid_: Minion, swarmer, bug

**Coil**:
The room in a maze where the hunters start and where killed hunters re-form; the Hero can't enter it.
_Avoid_: Pen, house, base

**Arc**:
The maze chase's one verb (A or B): an instant bolt down the corridor the player is pressing toward, which kills every hunter in its range, then recharges for about a second.
_Avoid_: Shot, laser, zap (as the verb's name)

**Pressure**:
How bad the station has got in the current maze: it steps up (ALARM, LOCKDOWN, MELTDOWN) as a quarter, a half and three quarters of the maze's Nodes go out, speeding the hunters up, sending more out and closing the station in.
_Avoid_: Level, wave, difficulty

**Chain**:
The maze chase's score multiplier (×1 to ×8): Nodes and kills keep it going and climbing, and a moment without either drops it to ×1.
_Avoid_: Combo, streak, multiplier (as its name)

**Shutter**:
A door frame in a maze corridor that seals for good at a Pressure step (Stage 1); a sealed one is a wall. In Stage 2 the floor falls instead.
_Avoid_: Gate, hatch

**Arena**:
One screen-sized chamber of BREACH LINE, the twin-stick arena (Cabinet 3), holding one wave; a Stage is five arenas, played in order.
_Avoid_: Room, level, Field (that was UNDERFIELD's)

**Wave**:
The fight in one arena: every enemy that comes out of its Breaches, in surges; the wave is cleared when the last of them is dead.
_Avoid_: Round, level, Formation

**Surge**:
One batch of a wave's enemies, announced by its Breaches glowing; the next comes when the current one is nearly dead, or after a few seconds.
_Avoid_: Sub-wave, spawn, Pressure (that's the maze chase's)

**Breach**:
A crack in an arena's wall or floor where the Static's machines come out; it glows before it opens, and never opens near the Hero.
_Avoid_: Spawner, generator, vent

**Stray**:
One of the people the Static took from the coast, wandering an arena dazed; the Hero saves one by touching it, and a Reeler can drag one away.
_Avoid_: Survivor, human, hostage, civilian

**Reeler**:
The arena's enemy that goes for the Strays, hooks one and drags it to a Breach; shooting it frees the Stray.
_Avoid_: Snatcher, kidnapper

**Cage**:
The Static's freight lift in each arena: its pad is the Hero's start, Restart Point and way out, and the Strays run to it when saved.
_Avoid_: Elevator, exit, Gate

**Blowout**:
The arena's second verb (B): a blast round the Hero that kills small enemies and wipes out shots; it recharges, and each Stray saved half-charges it.
_Avoid_: Bomb, smart bomb, nova

**Stage Card**:
The brief interstitial between a Cabinet's two Stages.
_Avoid_: Loading screen, Stage transition

**Power-up**:
A pickup that improves the Hero's abilities for the rest of the current Cabinet.
_Avoid_: Upgrade, item, buff

**Formation**:
A group of enemies that enter together; destroying every member earns a reward, such as a Power-up.
_Avoid_: Wave (that's the arena's), squad, group

**Practice**:
Playing a single previously cleared Cabinet outside a Run; it never touches the Save or the High Score Table.
_Avoid_: Replay, free play, level select

**Hero**:
The single character the player controls through every Cabinet of a Run, whether piloting a ship or on foot.
_Avoid_: Player (that's the human), protagonist, character

**Restart Point**:
A place within a Stage where the Hero reappears after losing a life (but not the last one).
_Avoid_: Checkpoint, respawn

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
