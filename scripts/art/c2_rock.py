#!/usr/bin/env python3
"""Draws UPDRAFT's cavern rock edges (#172): assets/sprites/c2_rock.txt,
8x8. Three crack variants of 16 frames each; within a variant the frame is
the mask of the tile's open sides (N=1, E=2, S=4, W=8). The cavern view
picks the variant by tile position.

Lit from the top left. A side open to the north or west keeps a clean Clay
rim. A side open to the south or east has a Plum shade band: two rows solid,
the next dithered. A corner between two open sides is knocked off. A
few Plum cracks sit inside the rims. Frame 0 (buried rock) is plain Clay:
the cavern view shades rock deeper from the air with a dither of its own
(src/cabinets/thrust_flier/rock_art.rs), which covers buried tiles.

    python3 scripts/art/c2_rock.py

Roles: 2 Plum, 8 Clay (background roles only).
"""

from pathlib import Path

SIZE = 8
OUT = Path(__file__).resolve().parents[2] / "assets" / "sprites" / "c2_rock.txt"
N, E, S, W = 1, 2, 4, 8

# Crack variants, inside the rims and shade bands.
CRACKS = [
    [(5, 2), (4, 3), (4, 4), (3, 5)],
    [(2, 3), (3, 3), (4, 4)],
    [],
]

HEADER = """#! background
# Cabinet 2 cavern rock, 8x8, one frame per tile: three crack variants of 16
# frames each (the view picks one by position). Within a variant the frame is
# the mask of the tile's air neighbours: N=1, E=2, S=4, W=8 (frame 0 is buried
# rock). Clay with Plum cracks, lit from the top left: a side open to the north
# or west keeps a clean Clay rim, one open to the south or east has a Plum
# shade band (two rows solid, then one dithered), and a corner between two
# open sides is knocked off. The view dithers Plum into deeper rock.
# Drawn by scripts/art/c2_rock.py. Format: see README.md in this folder.
"""


def frame(mask, cracks):
    g = [["8"] * SIZE for _ in range(SIZE)]
    if mask:
        for x, y in cracks:
            g[y][x] = "2"
    # Shade bands: two rows solid on the open side, then one dithered.
    if mask & S:
        for x in range(SIZE):
            g[7][x] = g[6][x] = "2"
            if x % 2 == 1:
                g[5][x] = "2"
    if mask & E:
        for y in range(SIZE):
            g[y][7] = g[y][6] = "2"
            if y % 2 == 0:
                g[y][5] = "2"
    # Lit rims stay clean Clay, even where a shade band meets them.
    if mask & N:
        for x in range(SIZE - (1 if mask & E else 0)):
            g[0][x] = g[1][x] = "8"
    if mask & W:
        for y in range(SIZE - (1 if mask & S else 0)):
            g[y][0] = g[y][1] = "8"
    # Knock off the corner between two open sides.
    for a, b, x, y in [(N, E, 7, 0), (E, S, 7, 7), (S, W, 0, 7), (W, N, 0, 0)]:
        if mask & a and mask & b:
            g[y][x] = "."
    return "\n".join("".join(row) for row in g)


def main():
    frames = [frame(m, cracks) for cracks in CRACKS for m in range(16)]
    OUT.write_text(HEADER + "\n" + "\n\n".join(frames) + "\n")


if __name__ == "__main__":
    main()
