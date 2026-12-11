#!/usr/bin/env python3
"""Draws Sinkhead's roof from above (#233 slice F1, docs/cabinets/2-maze.md,
"1 -> 2 (rewritten)") into assets/sprites/c2_sinkhead.txt.

The 1 -> 2 Transition ends with the Hero at the station's hatch; the roof
plates slide apart and maze 1-1 shows below. 96x64, 4 frames: shut, the two
plates sliding apart (x2), open (the rim alone, the middle transparent so the
maze shows through).

A background sprite: Dusk, Plum and Steel only. The station is the Static's
own, but nothing on its roof is alive, so no Volt.

    python3 scripts/art/c2_maze_sinkhead.py
"""

from c2_maze_lib import DUSK, PLUM, STEEL, blank, put, write

W, H = 96, 64
RIM = 4  # the parapet round the roof
INNER = (RIM, W - RIM, RIM, H - RIM)  # x0, x1, y0, y1 of the plates' opening
HALF = (W - 2 * RIM) // 2  # one plate's width


def rim(g):
    for y in range(H):
        for x in range(W):
            if RIM <= x < W - RIM and RIM <= y < H - RIM:
                continue
            outer = x in (0, W - 1) or y in (0, H - 1)
            inner = x in (RIM - 1, W - RIM) or y in (RIM - 1, H - RIM)
            g[y][x] = STEEL if outer else DUSK if inner else PLUM
    # Rivets along the parapet, and its corners capped.
    for x in range(6, W - 6, 8):
        put(g, x, 1, STEEL)
        put(g, x, H - 2, STEEL)
    for y in range(6, H - 6, 8):
        put(g, 1, y, STEEL)
        put(g, W - 2, y, STEEL)
    for cx, cy in [(1, 1), (W - 3, 1), (1, H - 3), (W - 3, H - 3)]:
        for dx in range(2):
            for dy in range(2):
                put(g, cx + dx, cy + dy, STEEL)
    # The hatch, in the middle of the south parapet: a Steel door with a
    # Dusk seam down it and a step out onto the plain.
    for x in range(42, 54):
        for y in range(H - RIM - 1, H):
            g[y][x] = STEEL
    for y in range(H - RIM - 1, H):
        put(g, 47, y, DUSK)
        put(g, 48, y, DUSK)
    for x in (43, 52):
        put(g, x, H - 2, PLUM)
    return g


def plate(right):
    """One roof plate, HALF wide and the opening's height, as rows: Plum
    sheet, Steel panel seams, vents, a pipe run and a stack. The two plates
    mirror each other's layout but not their details."""
    w, h = HALF, H - 2 * RIM
    g = blank(w, h, PLUM)
    # Panel seams.
    for y in range(h):
        for x in range(w):
            if x % 11 == 10 or y % 14 == 13:
                g[y][x] = DUSK
    # The meeting edge: a Steel lip.
    edge = 0 if right else w - 1
    for y in range(h):
        g[y][edge] = STEEL
    # Vents: Dusk boxes with Steel slats.
    vents = [(5, 4), (24, 30)] if not right else [(10, 8), (28, 36)]
    for vx, vy in vents:
        for y in range(vy, vy + 6):
            for x in range(vx, vx + 9):
                g[y][x] = STEEL if y in (vy, vy + 5) or x in (vx, vx + 8) else (STEEL if y % 2 == 0 else DUSK)
    # A pipe run along the plate, with its brackets.
    py = 20 if not right else 24
    for x in range(2, w - 3):
        g[py][x] = STEEL
        g[py + 1][x] = DUSK
        if x % 6 == 0:
            g[py - 1][x] = STEEL
    # A stack: a ring seen from above.
    sx, sy = (32, 44) if not right else (9, 46)
    for y in range(-3, 4):
        for x in range(-3, 4):
            d = x * x + y * y
            if d <= 2:
                g[sy + y][sx + x] = DUSK
            elif d <= 10:
                g[sy + y][sx + x] = STEEL
    return g


def roof(slide):
    """`slide` px of each plate has slid under the parapet."""
    g = blank(W, H)
    x0, x1, y0, y1 = INNER
    left, right = plate(False), plate(True)
    for y in range(y1 - y0):
        for x in range(HALF):
            lx = x0 + x - slide
            if x0 <= lx < x0 + HALF:
                g[y0 + y][lx] = left[y][x]
            rx = x0 + HALF + x + slide
            if x0 + HALF <= rx < x1:
                g[y0 + y][rx] = right[y][x]
    return rim(g)


def main():
    write(
        "c2_sinkhead",
        """
Sinkhead, the Static's station, its roof seen from above, 96x64, for the
1 -> 2 Transition: a riveted parapet with the hatch in its south side, and
two roof plates. Frames: 0 shut, 1-2 the plates sliding apart, 3 open (the
parapet alone; maze 1-1 shows through the middle).
Drawn by scripts/art/c2_maze_sinkhead.py.
""",
        [roof(0), roof(14), roof(30), roof(HALF)],
        background=True,
    )


if __name__ == "__main__":
    main()
