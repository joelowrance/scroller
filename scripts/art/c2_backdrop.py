#!/usr/bin/env python3
"""Draws depth into UPDRAFT's backdrops (#172), in assets/sprites/:

- c2_cave_far_a / c2_cave_far_b (160x120, the far rock): shades the lower
  right of every Plum shape, as if lit from the top left like the cavern
  rock. Plum within one pixel of the open void to its east or south is
  dithered half into Dusk, and within two pixels a quarter. This only reads
  the void ('.'), never its own Dusk, so running it again changes nothing.
- c2_cave_deep (160x120, new): the deep rock seen through the far rock's
  gaps (the view composites it in). Faint distant columns: a quarter of
  their pixels Plum on the void, half along their lit edges. Seeded and
  periodic, so it tiles.

    python3 scripts/art/c2_backdrop.py

Roles: 1 Dusk, 2 Plum (background roles only).
"""

import math
import random
from pathlib import Path

SPRITES = Path(__file__).resolve().parents[2] / "assets" / "sprites"
W, H = 160, 120
BAYER = [[0, 8, 2, 10], [12, 4, 14, 6], [3, 11, 1, 9], [15, 7, 13, 5]]


def dither(x, y, share):
    return (BAYER[y % 4][x % 4] + 0.5) / 16 < share


def read(name):
    lines = (SPRITES / f"{name}.txt").read_text().splitlines()
    header = [l for l in lines if l.startswith("#")]
    grid = [list(l) for l in lines if l and not l.startswith("#")]
    return header, grid


def write(name, header, grid):
    body = "\n".join("".join(row) for row in grid)
    (SPRITES / f"{name}.txt").write_text("\n".join(header) + "\n\n" + body + "\n")


def shade_far(name):
    header, g = read(name)
    h, w = len(g), len(g[0])
    void = lambda x, y: g[y % h][x % w] == "."
    out = [row[:] for row in g]
    for y in range(h):
        for x in range(w):
            if g[y][x] != "2":
                continue
            near = void(x + 1, y) or void(x, y + 1) or void(x + 1, y + 1)
            far = void(x + 2, y) or void(x, y + 2) or void(x + 2, y + 2)
            if (near and dither(x, y, 0.5)) or (far and dither(x, y, 0.25)):
                out[y][x] = "1"
    note = "# Its lower-right edges are shaded into Dusk by scripts/art/c2_backdrop.py."
    if note not in header:
        header.insert(len(header) - 1, note)
    write(name, header, out)


def deep():
    rng = random.Random(172)
    # Distant cave columns. Each wobbles and swells along its height with
    # whole periods down the tile (so it tiles), and some break into a
    # hanging point and a rising one where their waist pinches shut.
    columns = []
    x = rng.uniform(0, W)
    for _ in range(6):
        columns.append(
            {
                "cx": x % W,
                "w": rng.uniform(5, 13),
                "sway": rng.uniform(2, 6),
                "k": rng.randint(1, 2),
                "p": rng.uniform(0, 2 * math.pi),
                "swell": rng.uniform(2, 5),
                "k2": rng.randint(1, 3),
                "p2": rng.uniform(0, 2 * math.pi),
                "pinch": rng.random() < 0.6,
            }
        )
        x += rng.uniform(18, 34)

    def inside(x, y):
        for c in columns:
            t = 2 * math.pi * y / H
            cx = c["cx"] + c["sway"] * math.sin(c["k"] * t + c["p"])
            half = (c["w"] + c["swell"] * math.sin(c["k2"] * t + c["p2"])) / 2
            if c["pinch"]:
                # The waist narrows to nothing over a stretch of the column.
                half *= min(1.0, max(0.0, 1.6 * math.sin(t + c["p2"]) + 0.6))
            dx = (x - cx + W / 2) % W - W / 2
            if abs(dx) < half:
                return True
        return False

    solid = [[inside(x, y) for x in range(W)] for y in range(H)]
    g = [["."] * W for _ in range(H)]
    for y in range(H):
        for x in range(W):
            if not solid[y][x]:
                continue
            lit = not solid[(y - 1) % H][x] or not solid[y][(x - 1) % W]
            if dither(x, y, 0.5 if lit else 0.25):
                g[y][x] = "2"
    header = [
        "#! background",
        "# The deep rock behind UPDRAFT's far rock, 160x120: distant cave columns,",
        "# some pinched into hanging and rising points, a quarter Plum on the void",
        "# (half along their lit left edges). The view composites it into the far",
        "# rock's gaps (view::compose_backdrop). Tiles in both directions.",
        "# Drawn by scripts/art/c2_backdrop.py. Format: see README.md in this folder.",
    ]
    write("c2_cave_deep", header, g)
    return sum(row.count("2") for row in g) / (W * H)


def main():
    for name in ["c2_cave_far_a", "c2_cave_far_b"]:
        shade_far(name)
    print(f"deep: {deep():.0%} Plum")


if __name__ == "__main__":
    main()
