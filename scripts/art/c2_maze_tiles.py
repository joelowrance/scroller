#!/usr/bin/env python3
"""Draws the maze chase's tiles (#233 slice F1, docs/cabinets/2-maze.md,
"Art"): the autotiled bulkheads, the floors, shutters, flaps, grilles, the
Coil and the cracks. Every tile is 12x12, one maze cell.

The palette rules (checked by `maze_sprites_keep_their_sizes_and_palette_rules`):
Ember only on power (the surge-lit bulkheads, the shutters' lamps), Clay only
on the Sumps' rust and the flaps' arrows, Volt only on the Static (the
cracks, and a grille rattling as Skulk comes up).

    python3 scripts/art/c2_maze_tiles.py
"""

import random

from c2_maze_lib import (
    CLAY, DUSK, EMBER, FACINGS, ORCHID, PLUM, STEEL, VOLT,
    blank, copy, facing, grid, overlay, put, rotate, shift, write,
)

T = 12

# ----------------------------------------------------------------- bulkheads
#
# A bulkhead frame's index is its mask: the sides with a bulkhead next door
# (N=1, E=2, S=4, W=8). The sides that face floor get a lit edge, the
# corners where two lit edges meet are rounded off into Dusk, and rivets run
# two pixels in from each lit edge.


def bulkhead(mask, lit, rng=None):
    g = blank(T, T, PLUM)
    open_n, open_e, open_s, open_w = (not mask & b for b in (1, 2, 4, 8))
    # Rivets first, so lit edges win where they meet.
    for x in (3, 8):
        if open_n:
            put(g, x, 2, STEEL)
        if open_s:
            put(g, x, T - 3, STEEL)
    for y in (3, 8):
        if open_w:
            put(g, 2, y, STEEL)
        if open_e:
            put(g, T - 3, y, STEEL)
    # The shadow just inside each lit edge.
    for i in range(T):
        if open_n:
            put(g, i, 1, DUSK if g[1][i] == PLUM and i % 3 == 1 else g[1][i])
        if open_s:
            put(g, i, T - 2, DUSK if g[T - 2][i] == PLUM and i % 3 == 1 else g[T - 2][i])
    for i in range(T):
        if open_n:
            put(g, i, 0, lit)
        if open_s:
            put(g, i, T - 1, lit)
        if open_w:
            put(g, 0, i, lit)
        if open_e:
            put(g, T - 1, i, lit)
    for (x, y), a, b in [((0, 0), open_n, open_w), ((T - 1, 0), open_n, open_e),
                         ((0, T - 1), open_s, open_w), ((T - 1, T - 1), open_s, open_e)]:
        if a and b:
            put(g, x, y, DUSK)
    if rng is not None:
        rust(g, rng, open_n)
    return g


def rust(g, rng, open_n):
    """The Sumps' rust: drips running down from the top edge and blooms on
    the plate, never over a lit edge or a rivet."""
    for _ in range(rng.randint(1, 2)):
        x = rng.randint(1, T - 2)
        y = 1 if open_n else rng.randint(0, 5)
        for dy in range(rng.randint(2, 4)):
            if 0 < y + dy < T - 1 and g[y + dy][x] in (PLUM, DUSK):
                g[y + dy][x] = CLAY
    for _ in range(rng.randint(0, 1)):
        x, y = rng.randint(2, T - 3), rng.randint(2, T - 3)
        for dx, dy in ((0, 0), (1, 0), (0, 1)):
            if g[y + dy][x + dx] == PLUM:
                g[y + dy][x + dx] = CLAY


def bulkheads():
    rng = random.Random(233)
    stage1 = [bulkhead(m, STEEL) for m in range(16)]
    stage2 = [bulkhead(m, STEEL, rng) for m in range(16)]
    surge = [bulkhead(m, EMBER) for m in range(16)]
    return stage1 + stage2 + surge


# -------------------------------------------------------------------- floors


def deck_plate(variant):
    """Stage 1: Dusk deck plate, a Plum bolt at each corner where four plates
    meet, and a little tread on the second variant."""
    g = blank(T, T, DUSK)
    put(g, 0, 0, PLUM)
    if variant == 1:
        for x, y in [(3, 7), (4, 6), (7, 4), (8, 3)]:
            put(g, x, y, PLUM)
    return g


def sump_grating(variant, rng):
    """Stage 2: a Plum grating over the dark, rust in its joints on the
    second variant."""
    g = blank(T, T, DUSK)
    for i in range(T):
        for k in (0, 4, 8):
            put(g, i, k, PLUM)
            put(g, k, i, PLUM)
    if variant == 1:
        for _ in range(4):
            k, j = rng.choice((0, 4, 8)), rng.choice((0, 4, 8))
            put(g, k, j, CLAY)
            put(g, k + rng.choice((1, -1)) % T, j, CLAY)
    return g


def floors():
    rng = random.Random(2330)
    return [deck_plate(0), deck_plate(1), sump_grating(0, rng), sump_grating(1, rng)]


# ------------------------------------------------------------------ shutters
#
# Drawn for a corridor running east-west: Steel posts at the top and bottom
# of the tile, the lamp on the top post, the leaf dropping from the top post
# to the bottom one. The north-south frames are the same turned a quarter.


def shutter(drop, lamp):
    g = blank(T, T)
    for x in range(3, 9):
        for y in (0, 1, T - 2, T - 1):
            put(g, x, y, STEEL)
    put(g, 3, T - 2, PLUM)
    put(g, 8, T - 2, PLUM)
    put(g, 5, 0, lamp)
    put(g, 6, 0, lamp)
    # The leaf: drop rows below the top post, ribbed, its bottom edge lit and
    # a Dusk shadow under it while it moves.
    for y in range(2, 2 + drop):
        for x in range(4, 8):
            put(g, x, y, PLUM if (y % 2 == 1 and x in (5, 6)) else STEEL)
    if 0 < drop < T - 4:
        for x in range(4, 8):
            put(g, x, 2 + drop, DUSK)
    return g


def shutters():
    out = []
    for turned in (False, True):
        for lamp in (PLUM, EMBER):
            for drop in (0, 3, 6, T - 4):
                g = shutter(drop, lamp)
                out.append(rotate(g) if turned else g)
    return out


# --------------------------------------------------------------------- flaps

FLAP_ARROW = """
............
............
.....88.....
....8888....
...888888...
.....88.....
.....88.....
.....88.....
............
............
............
............
"""


def flap(swing):
    """A one-way grate for the way north, hinged on its north edge: Steel
    rails, Steel slats, a Clay arrow. Swinging squashes it up toward the
    hinge so the floor shows below."""
    g = blank(T, T)
    for y in range(T):
        put(g, 0, y, STEEL)
        put(g, T - 1, y, STEEL)
    for y in (1, 4, 7, 10):
        for x in range(1, T - 1):
            put(g, x, y, STEEL)
    g = overlay(g, grid(FLAP_ARROW))
    if swing == 0:
        return g
    # Squash toward the hinge: keep every row whose source fits.
    keep = T - 3 * swing
    out = blank(T, T)
    for y in range(keep):
        out[y] = g[min(T - 1, round(y * T / keep))][:]
    for y in range(keep, T):
        put(out, 0, y, STEEL)
        put(out, T - 1, y, STEEL)
    return out


def flaps():
    out = []
    for f in FACINGS:
        out += [facing(flap(s), f) for s in (0, 1, 2)]
    return out


# ------------------------------------------------------------------- grilles


def grille(rattle):
    g = blank(T, T)
    for y in range(1, T - 1):
        for x in range(1, T - 1):
            edge = x in (1, T - 2) or y in (1, T - 2)
            g[y][x] = STEEL if edge else (STEEL if x % 2 == 1 else DUSK)
    for x, y in [(1, 1), (T - 2, 1), (1, T - 2), (T - 2, T - 2)]:
        g[y][x] = PLUM
    if rattle == 0:
        return g
    g = shift(g, 1 if rattle == 1 else -1, 0)
    flecks = [(0, 0), (11, 3), (2, 11), (9, 0)] if rattle == 1 else [(11, 11), (0, 5), (5, 0), (10, 9)]
    for x, y in flecks:
        if g[y][x] == ".":
            put(g, x, y, VOLT)
    return g


# ---------------------------------------------------------------------- Coil


def coil_floor(phase):
    """The Coil's floor: Plum, wound with Steel wire. The two hum frames move
    a gap along the windings."""
    g = blank(T, T, PLUM)
    for y in (1, 4, 7, 10):
        for x in range(T):
            on = (x + y + phase * 2) % 6 != 0 if phase else True
            put(g, x, y, STEEL if on else DUSK)
            put(g, x, y + 1, DUSK)
    return g


def coil_door():
    g = blank(T, T)
    for x in range(T):
        put(g, x, 5, ORCHID)
        put(g, x, 6, ORCHID if x % 3 else PLUM)
    return g


# -------------------------------------------------------------------- cracks


def crack_path(rng):
    """Jagged Volt lines from the centre to the middle of each side, so
    cracked tiles join up."""
    pts = []
    for dx, dy in ((0, -1), (1, 0), (0, 1), (-1, 0)):
        x, y = 5, 5
        step = 0
        while 0 <= x < T and 0 <= y < T:
            pts.append((x, y, step))
            step += 1
            if dx:
                x += dx
                y += rng.choice((-1, 0, 0, 1)) if 2 < x < T - 3 else (5 > y) - (y > 5)
            else:
                y += dy
                x += rng.choice((-1, 0, 0, 1)) if 2 < y < T - 3 else (5 > x) - (x > 5)
    return pts


def cracks():
    pts = crack_path(random.Random(23))
    longest = max(s for *_, s in pts)
    out = []
    for k in range(4):
        g = blank(T, T)
        reach = (k + 1) * (longest + 1) / 4
        for x, y, s in pts:
            if s < reach:
                put(g, x, y, VOLT)
        out.append(g)
    return out


def main():
    write(
        "c2_bulkhead",
        """
The bulkheads, the maze's walls, 12x12, autotiled: a frame's index within a
set is its mask of bulkhead neighbours (N=1, E=2, S=4, W=8). Plum plate,
the sides facing floor lit with a 1 px edge and riveted.
Frames 0-15: Stage 1 (Steel edges). 16-31: Stage 2, the Sumps (Clay rust).
32-47: surge-lit (the edges glow Ember).
Not marked background: the surge set glows Ember.
Drawn by scripts/art/c2_maze_tiles.py.
""",
        bulkheads(),
    )
    write(
        "c2_floor",
        """
The maze floors, 12x12, 2 variants a Stage: 0-1 the Pumphall's deck plate
(Dusk, Plum bolts), 2-3 the Sumps' grating (Plum over Dusk, rust on 3).
Drawn by scripts/art/c2_maze_tiles.py.
""",
        floors(),
        background=True,
    )
    write(
        "c2_shutter",
        """
A shutter, 12x12, drawn over the floor: Steel posts either side of the
corridor and a ribbed Steel leaf dropping across it, a lamp on one post.
Frames 0-7 sit in an east-west corridor (posts top and bottom), 8-15 in a
north-south one. In each half, 0-3 lamp off and 4-7 lamp Ember; each four
is open, closing x2, shut.
Drawn by scripts/art/c2_maze_tiles.py.
""",
        shutters(),
    )
    write(
        "c2_flap",
        """
A flap, a one-way grate, 12x12: Steel rails and slats, a Clay arrow the way
it can be entered. Per arrow N (^), E (>), S (v), W (<), 3 frames: still,
then 2 swinging open (squashed up to its hinge).
Drawn by scripts/art/c2_maze_tiles.py.
""",
        flaps(),
    )
    write(
        "c2_grille",
        """
A duct grille in the floor, 12x12: a Steel grate over the dark. 0: still.
1-2: rattling as Skulk comes up, Volt flecking round it.
Drawn by scripts/art/c2_maze_tiles.py.
""",
        [grille(0), grille(1), grille(2)],
    )
    write(
        "c2_coil",
        """
The Coil, the hunters' room, 12x12. 0: its floor, Plum wound with Steel
wire. 1: its door, an Orchid bar across the tile (drawn over the floor).
2-3: the floor humming, a gap running along the windings.
Drawn by scripts/art/c2_maze_tiles.py.
""",
        [coil_floor(0), coil_door(), coil_floor(1), coil_floor(2)],
    )
    write(
        "c2_crack",
        """
A Volt crack across the floor, 12x12, for maze 2-3 and the 2 -> 3 short-out:
4 frames spreading from the centre to the middle of every side, so cracked
tiles join.
Drawn by scripts/art/c2_maze_tiles.py.
""",
        cracks(),
    )


if __name__ == "__main__":
    main()
