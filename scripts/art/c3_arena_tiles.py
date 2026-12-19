#!/usr/bin/env python3
"""Draws BREACH LINE's arena pieces (#272 slice F, docs/cabinets/3-arena.md,
"Art"): the floor, the pit's rock, cover, the Wren's wreck from above, the
cage and the Breaches. Everything is seen from above, 12 px to a tile.

The palette rules (checked by `src/sprites/arena_art_tests.rs`): the floor,
rock, cover and wreck are background art (Umber, Bark, Ochre and Iron only);
Ice only on a warning or open Breach and the cage's lamp while the wave
runs; Sprout only on the cage's lamp once the wave is clear.

    python3 scripts/art/c3_arena_tiles.py
"""

from c3_arena_lib import (
    BARK, FOAM, ICE, IRON, OCHRE, SPROUT, UMBER,
    blank, copy, disc, grid, mirror, outline, put, rect, rng, write,
)

T = 12

# ------------------------------------------------------------------ floor


def floor(seed):
    """Umber with Bark grit, an Ochre scuff or two and the odd pebble."""
    r = rng(seed)
    g = blank(T, T, UMBER)
    for _ in range(9):
        put(g, r.randrange(T), r.randrange(T), BARK)
    for _ in range(r.randrange(1, 3)):
        x, y = r.randrange(T - 2), r.randrange(T)
        put(g, x, y, OCHRE)
        put(g, x + 1, y, OCHRE if r.random() < 0.5 else BARK)
    if r.random() < 0.7:
        x, y = r.randrange(1, T - 2), r.randrange(1, T - 1)
        put(g, x, y, OCHRE)
        put(g, x + 1, y, BARK)
        put(g, x, y + 1, BARK)
        put(g, x + 1, y + 1, BARK)
    return g


# ------------------------------------------------------------------- rock


def rock(mask):
    """A Bark slab. Sides whose neighbour isn't rock (mask N=1 E=2 S=4 W=8)
    get an edge: lit Ochre on the top and left, Umber shadow on the bottom
    (three rows, the wall's face) and right."""
    g = blank(T, T, BARK)
    # Slab seams in Umber, laid like brick so walls run on without a grid.
    for x in range(T):
        put(g, x, 6, UMBER)
    for y in range(0, 6):
        put(g, 3, y, UMBER)
    for y in range(7, T):
        put(g, 9, y, UMBER)
    # A worn Ochre glint on each slab's top-left.
    for x, y in ((5, 1), (6, 1), (1, 7), (2, 7), (10, 1)):
        put(g, x, y, OCHRE)
    if mask & 4:
        for x in range(T):
            put(g, x, 11, UMBER)
            put(g, x, 10, UMBER)
            put(g, x, 9, UMBER if x % 2 else BARK)
    if mask & 2:
        for y in range(T):
            put(g, 11, y, UMBER)
    if mask & 1:
        for x in range(T):
            put(g, x, 0, OCHRE)
            put(g, x, 1, OCHRE if x % 3 else BARK)
    if mask & 8:
        for y in range(T):
            put(g, 0, y, OCHRE)
    return g


# ------------------------------------------------------------------ cover


def spoil(seed):
    """A heap of dug spoil: lit Ochre on the top-left, Bark body, an Umber
    shadow at the bottom-right, a few stones."""
    r = rng(seed)
    g = blank(T, T)
    cx, cy = 6 + r.uniform(-0.4, 0.4), 6.5 + r.uniform(-0.3, 0.3)
    disc(g, cx, cy, 5.4, BARK)
    for y in range(T):
        for x in range(T):
            if g[y][x] == ".":
                continue
            dx, dy = x + 0.5 - cx, y + 0.5 - cy
            if dx + dy < -3.5:
                g[y][x] = OCHRE
            elif dx + dy > 4.5:
                g[y][x] = UMBER
    for _ in range(5):
        x, y = r.randrange(3, 9), r.randrange(3, 9)
        put(g, x, y, OCHRE if r.random() < 0.6 else UMBER)
    return g


def crate():
    """The Static's crate: an Iron box, Umber rim and cross-brace, Bark
    bolts at the corners and an Ochre glint on the lit edge."""
    g = blank(T, T)
    rect(g, 1, 1, 10, 10, IRON)
    for i in range(1, 11):
        put(g, i, 1, UMBER)
        put(g, i, 10, UMBER)
        put(g, 1, i, UMBER)
        put(g, 10, i, UMBER)
    for i in range(3, 9):
        put(g, i, i, UMBER)
        put(g, 11 - i, i, UMBER)
    for x, y in ((2, 2), (9, 2), (2, 9), (9, 9)):
        put(g, x, y, BARK)
    for x in range(3, 8):
        put(g, x, 2, OCHRE)
    return g


ROOT = grid("""
............
...88.......
..8338...88.
..8.18..8338
.88..88.8.18
.8....8888..
.8.....38...
88....8338..
8.88..8..88.
8..388....8.
..8..888..88
.88.........
""")


def root():
    """An Iron root of the Spire, gnarled across the tile, Ochre lit on its
    upper side and Bark knots."""
    g = [[{"3": OCHRE, "1": UMBER, "8": IRON}.get(c, c) for c in row] for row in ROOT]
    for x, y in ((4, 9), (9, 5)):
        put(g, x, y, BARK)
    return g


# ------------------------------------------------------- the Wren's wreck

WRECK = grid("""
................................................
................................................
...........2.....................3..............
.......................3......2.................
............................88..................
..........................88381.................
...2....................883888..................
.....8.................8388881..................
....838..............8838888....................
....8888...........883888881....................
.....8888.22..3888838888888881111...............
......8888888888388333888838888888888883........
...3..8888888833881113388883888888888888833.....
......8888222222211113332228888888888888888.....
.....8888.2.....2221112222222888888888883.......
....8888...........88112222.11..................
....881............28881222.....................
...................2.2888222....................
.................2..288882......................
.......................2228.....................
............88..........2......3................
...........8.88.................................
..2..............2..........................2...
................................................
""")


def wreck(frame):
    """The Wren from above, nose right, on its belly where it hit: the top
    wing whole, the bottom wing torn off short, the canopy crushed in
    (Umber), the tail half burnt to Bark. Iron shell; the fire on its tail
    (c3_flame, drawn by code) lights it Ochre, flickering between frames."""
    g = copy(WRECK)
    # Fire-light on the tail half: Iron pixels near the tail glint Ochre.
    r = rng(30 + frame)
    for y in range(T * 2):
        for x in range(4, 22):
            if g[y][x] == IRON and r.random() < (0.22 if frame else 0.14):
                g[y][x] = OCHRE
    return g


# --------------------------------------------------------------- the cage

C = 24


def cage(shut, lamp):
    """The cage on its pad from above: an Iron frame of bars round a Bark
    grating, the lamp at the top, the gate in the bottom side."""
    g = blank(C, C, UMBER)
    # The grating.
    rect(g, 3, 3, 20, 20, BARK)
    for i in range(4, 20, 3):
        for j in range(3, 21):
            put(g, i, j, UMBER)
            put(g, j, i, UMBER)
    # Bars: a 2 px Iron frame with Umber gaps between the uprights.
    for i in range(1, 23):
        for k in (1, 2):
            put(g, i, k, IRON)
            put(g, k, i, IRON)
            put(g, 23 - k, i, IRON)
            put(g, i, 23 - k, IRON)
    for i in range(4, 21, 4):
        put(g, i, 2, UMBER)
        put(g, 2, i, UMBER)
        put(g, 21, i, UMBER)
    # The gate, bottom middle.
    if shut:
        for x in range(7, 17):
            put(g, x, 21, IRON if x % 2 else UMBER)
            put(g, x, 22, IRON)
    else:
        for x in range(8, 16):
            put(g, x, 21, BARK if x % 3 else UMBER)
            put(g, x, 22, UMBER)
        # The gate's leaves slid back behind the frame.
        for x in (6, 7, 16, 17):
            put(g, x, 20, IRON)
    # Corner posts, lit on the top-left.
    for x, y in ((1, 1), (21, 1), (1, 21), (21, 21)):
        rect(g, x, y, x + 1, y + 1, IRON)
        put(g, x, y, OCHRE)
    # The lamp, centred on the top bar.
    rect(g, 10, 0, 13, 3, UMBER)
    lit = {"off": IRON, "ice": ICE, "sprout": SPROUT}[lamp]
    rect(g, 11, 1, 12, 2, lit)
    if lamp != "off":
        put(g, 11, 1, FOAM)
        for x, y in ((10, 4), (13, 4), (9, 1), (14, 1)):
            put(g, x, y, lit)
    return g


# ------------------------------------------------------------ the Breach

CRACK = grid("""
............
.....1......
....1.......
....11..1...
...1.11.1...
..1...111...
......11.1..
.....1.1..1.
....1...1...
...1....1...
........1...
............
""")


def breach(stage):
    """0 a shut crack, Umber with Bark lips; 1-2 the crack glowing Ice
    (looped while it warns), 2 brighter and spitting; 3 torn open, an Umber
    hole with an Ice rim."""
    if stage == 3:
        g = blank(T, T)
        disc(g, 6, 6, 5.2, ICE)
        disc(g, 6, 6, 4.2, UMBER)
        for x, y in ((4, 4), (5, 4), (4, 5), (7, 7), (6, 8)):
            put(g, x, y, BARK)
        for x, y in ((0, 6), (11, 5), (6, 0), (5, 11)):
            put(g, x, y, ICE)
        return g
    core = {0: UMBER, 1: ICE, 2: ICE}[stage]
    g = [[core if c == "1" else "." for c in row] for row in CRACK]
    lip = BARK if stage == 0 else UMBER
    g = outline(g, lip)
    if stage == 2:
        # Brighter: a Foam core along the crack and Ice sparks thrown off.
        for x, y in ((4, 3), (5, 4), (6, 5), (7, 6), (8, 8)):
            put(g, x, y, FOAM)
        for x, y in ((1, 2), (10, 3), (2, 9), (10, 10), (7, 0)):
            put(g, x, y, ICE)
    return g


def main():
    write(
        "c3_floor",
        """
BREACH LINE's floor tiles (docs/cabinets/3-arena.md), 12x12 from above:
Umber with Bark grit, Ochre scuffs and the odd pebble. Six frames; code
picks one by position, never the same three in a row.
Drawn by scripts/art/c3_arena_tiles.py.
""",
        [floor(100 + i) for i in range(6)],
        background=True,
    )
    write(
        "c3_rock",
        """
The pit's rock (docs/cabinets/3-arena.md), 12x12 from above: Bark slabs
laid like brick. Frame = the mask of neighbouring tiles that aren't rock
(N=1 E=2 S=4 W=8); those sides get an edge, lit Ochre on the top and left,
an Umber shadow on the right and a three-row Umber face on the bottom.
Drawn by scripts/art/c3_arena_tiles.py.
""",
        [rock(m) for m in range(16)],
        background=True,
    )
    write(
        "c3_cover",
        """
Cover (docs/cabinets/3-arena.md), 12x12 from above. 0-1 spoil heaps
(Stage 1), 2 a Static crate in Iron, 3 an Iron root of the Spire (Stage 2).
Drawn by scripts/art/c3_arena_tiles.py.
""",
        [spoil(200), spoil(201), crate(), root()],
        background=True,
    )
    write(
        "c3_wreck_top",
        """
The Wren's wreck from above (docs/cabinets/3-arena.md), 48x24, nose right:
the top wing whole, the bottom one torn short, the canopy crushed in, the
tail burnt to Bark. Arena 1-1 and the end of the 2 -> 3 Transition draw
c3_flame flickering on its tail; the two frames flicker its Ochre
fire-light to match.
Drawn by scripts/art/c3_arena_tiles.py.
""",
        [wreck(0), wreck(1)],
        background=True,
    )
    write(
        "c3_cage",
        """
The cage on its pad (docs/cabinets/3-arena.md), 24x24 from above: an Iron
frame of bars round a Bark grating, the lamp at the top, the gate at the
bottom. 0 open, lamp off; 1 gate shut, lamp Sprout (riding); 2 open, lamp
Ice (the wave runs); 3 open, lamp Sprout (the wave is clear).
Drawn by scripts/art/c3_arena_tiles.py.
""",
        [cage(False, "off"), cage(True, "sprout"), cage(False, "ice"), cage(False, "sprout")],
    )
    write(
        "c3_breach",
        """
A Breach (docs/cabinets/3-arena.md), 12x12, drawn over a rock or floor
tile. 0 a shut crack; 1-2 glowing Ice, looped while it warns (2 brighter,
with a Foam core and sparks); 3 torn open, an Umber hole with an Ice rim.
Drawn by scripts/art/c3_arena_tiles.py.
""",
        [breach(i) for i in range(4)],
    )


if __name__ == "__main__":
    main()
