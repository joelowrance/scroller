#!/usr/bin/env python3
"""Draws the maze chase's fight-back and Pressure sprites (#257 slice E,
docs/cabinets/2-maze.md, "Art"): the Mite, the Arc's bolt, the kill
sparks, Stage 2's falling floor and the strip's Arc pip and Pressure lamp.
The Hero's firing frames are in c2_maze_actors.py, with the rest of
`c2_hero`.

The palette rules (checked by `maze_sprites_keep_their_sizes_and_palette_rules`):
Volt only on the Static (the Mite, the kill sparks), Ember only on the
Hero's power and the station's warnings (the Arc, the Arc pip, the lamps,
the falling floor's warning), Clay only on the Sumps' broken floor.

    python3 scripts/art/c2_maze_fight.py
"""

import random

from c2_maze_lib import (
    CLAY, DUSK, EMBER, FACINGS, FOAM, PLUM, STEEL,
    blank, copy, facing, grid, outline, put, recolour, rotate, write,
)

T = 12

# ------------------------------------------------------------------ the Mite
#
# The smallest hunter, 8x8 facing north: a Volt speck with a Dusk stripe
# down its back, Foam eyes at the front, and three pairs of Volt legs that
# skitter. It is the only hunter without a Foam outline: at 8 px an outline
# would turn it into a white blob, and an all-Volt body is what tells a Mite
# from the bigger hunters at a glance.

MITE_SKITTER = [
    """
.7....7.
7.5775.7
.777777.
7.7117.7
.777777.
7.7117.7
...77...
........
""",
    """
7......7
..5775..
77777777
..7117..
77777777
..7117..
.7.77.7.
........
""",
]


def mite_frames():
    walks = [grid(s) for s in MITE_SKITTER]
    out = []
    for f in FACINGS:
        out += [facing(g, f) for g in walks]
    return out


# ------------------------------------------------------------------- the Arc
#
# A jagged Foam core with Ember edges. A bolt tile is drawn east-west; its
# core enters and leaves at row 5 or 6, so tiles in a row join whatever
# their jitter. The north-south tiles are the same turned a quarter.


def bolt_core(rng):
    """The core's row at each column: a zigzag between rows 4 and 7 that
    changes row at most columns, starting and ending on the centre rows."""
    while True:
        ys = [rng.choice((5, 6))]
        for x in range(1, T):
            y = ys[-1] + rng.choice((-1, 1, 1, 0) if ys[-1] < 6 else (1, -1, -1, 0))
            ys.append(max(4, min(7, y)))
        if ys[-1] in (5, 6) and len(set(ys)) > 2:
            return ys


def bolt(rng):
    g = blank(T, T)
    ys = bolt_core(rng)
    for x, y in enumerate(ys):
        put(g, x, y, FOAM)
        # Join a diagonal step so the core is one unbroken line.
        if x and ys[x - 1] != y:
            put(g, x, ys[x - 1], FOAM)
    g = outline(g, EMBER)
    # A couple of loose crackles off the edges.
    for _ in range(2):
        x = rng.randrange(1, T - 1)
        y = ys[x] + rng.choice((-3, 3))
        put(g, x, y, EMBER)
    return g


def muzzle(big):
    """The Arc leaving the lance, drawn firing east on the Hero's tile: a
    flare on the lance tip (the east-facing firing frame's tip is at
    (11, 8)) and the bolt's first pixels running on to the tile's east edge
    at the centre rows. The facings turn it a quarter clockwise at a time,
    as `c2_hero`'s do, so the flare stays on the lance."""
    g = blank(T, T)
    cx, cy = 9, 7
    r = 3 if big else 2
    for dx in range(-r, r + 1):
        for dy in range(-r, r + 1):
            d = abs(dx) + abs(dy)
            if d < r:
                put(g, cx + dx, cy + dy, FOAM)
            elif d == r:
                put(g, cx + dx, cy + dy, EMBER)
    # The bolt's start, up to the centre rows at the edge.
    for x, y in [(10, 6), (11, 6), (11, 5)] if big else [(11, 6), (10, 5), (11, 5)]:
        put(g, x, y, FOAM)
    for x, y in [(11, 4), (10, 4)] if big else [(11, 7), (9, 4)]:
        put(g, x, y, EMBER)
    return g


def end_spark(big):
    """Where the bolt stopped: a starburst, the same from every side."""
    g = blank(T, T)
    c = 5.5
    for y in range(T):
        for x in range(T):
            dx, dy = abs(x - c), abs(y - c)
            if dx + dy <= (1.5 if big else 1.0):
                put(g, x, y, FOAM)
            elif dx + dy <= (2.5 if big else 2.0):
                put(g, x, y, EMBER)
    reach = 5 if big else 4
    for k in range(2, reach + 1):
        for sx, sy in ((1, 0), (-1, 0), (0, 1), (0, -1)):
            # Straight rays, on the centre pair of rows and columns.
            x = int(c + sx * (k + 0.5)) if sx else (5 if big else 6)
            y = int(c + sy * (k + 0.5)) if sy else (6 if big else 5)
            put(g, x, y, EMBER)
        if not big or k < reach:
            for sx, sy in ((1, 1), (-1, 1), (1, -1), (-1, -1)):
                if k <= reach - 2:
                    put(g, int(c + sx * (k + 0.5)), int(c + sy * (k + 0.5)), EMBER)
    return g


def arc_frames():
    rng = random.Random(2570)
    across = [bolt(rng), bolt(rng)]
    along = [rotate(bolt(rng)), rotate(bolt(rng))]
    muzzles = [muzzle(True), muzzle(False)]
    ends = [end_spark(True), end_spark(False)]
    return across + along + muzzles + ends


# ---------------------------------------------------------- the kill sparks
#
# One spark of a kill's burst, 6x6; the engine throws 6-10 of them out from
# the hunter and plays the frames as each flies and fades.

KILL_SPARK = [
    """
..7...
.757..
75557.
.757..
..7...
......
""",
    """
......
..7...
.757..
..7...
......
......
""",
    """
......
.7....
..7...
...7..
......
......
""",
    """
......
......
..7...
......
......
......
""",
]


# ------------------------------------------------------ the falling floor
#
# Stage 2's closing tile: the Sumps' grating (as `c2_floor` 2), cracked.
# It blinks between Ember and Clay cracks as the warning, falls away into
# the Sink, and leaves a hole: no grating, Dusk all the way down, with the
# bars snapped off at its edges and their broken ends Clay, so it reads as
# a pit in the grating and not as more floor.


def grating():
    g = blank(T, T, DUSK)
    for i in range(T):
        for k in (0, 4, 8):
            put(g, i, k, PLUM)
            put(g, k, i, PLUM)
    return g


CRACKS = [(2, 1), (3, 2), (3, 3), (5, 5), (6, 5), (7, 6), (6, 7), (9, 9),
          (10, 10), (2, 9), (3, 8), (4, 7), (9, 2), (10, 3), (7, 4), (5, 3)]


def cracked(colour):
    g = grating()
    for x, y in CRACKS:
        put(g, x, y, colour)
    return g


def rim(rng):
    """The hole: Dusk all the way down, with the grating's bars snapped off
    a pixel or two from the edge and their broken ends Clay."""
    g = blank(T, T, DUSK)
    for k in (0, 4, 8):
        for side in range(4):
            stub = rng.choice((1, 2, 2, 3))
            for i in range(stub):
                # Along a bar from each edge inward.
                x, y = [(k, i), (T - 1 - i, k), (k, T - 1 - i), (i, k)][side]
                put(g, x, y, CLAY if i == stub - 1 else PLUM)
    return g


def falling(rim_g, size):
    """A piece of grating dropping away into the hole, smaller each frame,
    its broken edges Clay."""
    g = copy(rim_g)
    lo = (T - size) // 2
    for y in range(lo, lo + size):
        for x in range(lo, lo + size):
            bar = (x - lo) % 4 == 0 or (y - lo) % 4 == 0 or x == lo + size - 1 or y == lo + size - 1
            if bar:
                put(g, x, y, PLUM)
    for x, y in [(lo, lo), (lo + size - 1, lo), (lo, lo + size - 1), (lo + size - 1, lo + size - 1)]:
        put(g, x, y, CLAY)
    return g


def fall_frames():
    rng = random.Random(2571)
    hole = rim(rng)
    return [cracked(EMBER), cracked(CLAY), falling(hole, 7), falling(hole, 4), hole]


# ---------------------------------------------------------------- the strip

ARC_PIP = """
.66666.
6666166
6661666
6611166
6661666
6616666
.66666.
"""


def arc_pips():
    """Ready: an Ember disc with a dark bolt cut out of it. Recharging: a
    Steel ring with a Plum inside that fills with Steel from the bottom."""
    ready = grid(ARC_PIP)
    out = [ready]
    for filled in (1, 3, 4):
        g = recolour(ready, {EMBER: PLUM})
        for y, row in enumerate(g):
            for x, c in enumerate(row):
                ring = c != "." and (y in (0, 6) or x in (0, 6))
                if ring or (c == PLUM and y >= 6 - filled):
                    g[y][x] = STEEL
        out.append(g)
    return out


LAMP = """
.666.
66566
66666
66666
.666.
33333
.333.
"""


def main():
    write(
        "c2_mite",
        """
A Mite, the smallest hunter, from above, 8x8: a Volt speck with a Dusk
stripe, Foam eyes and three pairs of Volt legs. No Foam outline (too small
for one; all Volt is what marks a Mite). Frames 0-7: facings N, E, S, W,
each 2 skitter frames.
Drawn by scripts/art/c2_maze_fight.py.
""",
        mite_frames(),
    )
    write(
        "c2_arc",
        """
The Arc's bolt, 12x12 a tile: a jagged Foam core with Ember edges. Each
pair is 2 jitter frames. 0-1: across (east-west). 2-3: along (north-south).
4-5: the muzzle on the Hero's tile, drawn firing east (turn it for the
other facings, a quarter clockwise at a time
as c2_hero's are). 6-7: the end spark where the bolt stopped.
Drawn by scripts/art/c2_maze_fight.py.
""",
        arc_frames(),
    )
    write(
        "c2_kill_spark",
        """
One spark of a kill's burst, 6x6, Volt with a Foam core at first; the
engine throws 6-10 out from the hunter. Frames 0-3: bright, smaller, a
streak, a speck.
Drawn by scripts/art/c2_maze_fight.py.
""",
        [grid(s) for s in KILL_SPARK],
    )
    write(
        "c2_fall",
        """
Stage 2's closing floor, 12x12: the Sumps' grating, cracked. 0-1: the
warning, cracks Ember then Clay (the engine blinks them). 2-3: the grating
falling away into the Sink. 4: the hole, a wall to everyone.
Drawn by scripts/art/c2_maze_fight.py.
""",
        fall_frames(),
    )
    write(
        "c2_strip_arc",
        """
The Arc pip in the maze strip, 7x7. 0: ready, an Ember disc with a dark
bolt. 1-3: recharging, a Steel ring filling with Steel from the bottom.
Drawn by scripts/art/c2_maze_fight.py.
""",
        arc_pips(),
    )
    lamp = grid(LAMP)
    write(
        "c2_strip_lamp",
        """
A Pressure lamp in the maze strip, 5x7, a bulb on a Steel base. 0: off.
1: lit Ember (one per Pressure step reached).
Drawn by scripts/art/c2_maze_fight.py.
""",
        [recolour(lamp, {EMBER: PLUM, FOAM: STEEL}), lamp],
    )


if __name__ == "__main__":
    main()
