"""Shared helpers for BREACH LINE's art scripts (scripts/art/c3_arena_*.py,
#272 slice F, docs/cabinets/3-arena.md, "Art").

Not a script itself: the c3_arena_* scripts import it. The grid helpers
come from c2_maze_lib (a grid is a list of rows of characters, '.'
transparent and '1'-'8' the palette roles). In Cabinet 3's palette those
roles are:

    1 Umber   2 Bark   3 Ochre   4 Sprout   5 Foam   6 Ember   7 Ice   8 Iron

The palette's rules: Ice is the Static and danger, Sprout is safe (the
Strays, a cleared cage, the Hero's visor), Ember is the Hero's (the darts,
the Blowout), and Foam outlines mark everything that moves on its own.

Everything is seeded, so running a script again writes the same files.
"""

import math
import random

from c2_maze_lib import (  # noqa: F401  (re-exported for the c3_arena scripts)
    blank, copy, flip, grid, mirror, outline, overlay, put, recolour, rotate,
    shift, write,
)

UMBER, BARK, OCHRE, SPROUT, FOAM, EMBER, ICE, IRON = "12345678"


def rng(seed):
    return random.Random(seed)


def rect(g, x0, y0, x1, y1, c):
    """Fills the inclusive rectangle (x0, y0)-(x1, y1)."""
    for y in range(y0, y1 + 1):
        for x in range(x0, x1 + 1):
            put(g, x, y, c)


def disc(g, cx, cy, r, c):
    """Fills every pixel whose centre is within `r` of (cx, cy)."""
    for y in range(len(g)):
        for x in range(len(g[0])):
            if (x + 0.5 - cx) ** 2 + (y + 0.5 - cy) ** 2 <= r * r:
                g[y][x] = c


def ring(g, cx, cy, r_in, r_out, c, keep=None):
    """Fills the pixels between radii `r_in` and `r_out`. With `keep`, a
    pixel is filled only where keep(x, y) is true."""
    for y in range(len(g)):
        for x in range(len(g[0])):
            d = math.hypot(x + 0.5 - cx, y + 0.5 - cy)
            if r_in <= d < r_out and (keep is None or keep(x, y)):
                g[y][x] = c


def paste(g, top, x0, y0):
    """Draws `top`'s opaque pixels onto `g` with its corner at (x0, y0)."""
    for y, row in enumerate(top):
        for x, c in enumerate(row):
            if c != ".":
                put(g, x0 + x, y0 + y, c)


def turn_back(g):
    """Turned a quarter anticlockwise."""
    return rotate(rotate(rotate(g)))
