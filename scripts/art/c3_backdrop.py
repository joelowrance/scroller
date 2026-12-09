#!/usr/bin/env python3
"""Draws UNDERFIELD's backgrounds (#173): c3_backwall and c3_shaft in
assets/sprites/, 16x16 each.

c3_backwall is the far earth seen through a dug tunnel: Umber with a few
Bark strata dashes and grit, kept to the middle of the tile (x 3-12,
y 5-13) so it never sits under a span's cracks (c3_crack draws along the
roof and both walls) or a tunnel's lit edges. VARIANTS textures; the view
picks one from the cell's position.

c3_shaft is the Sink's shaft (Field 1-1's top three rows, `~`): frames 0
and 1 are its rock faces at the Field's left and right edges; frames
2 + 3 * row + v are the open far wall for shaft row 0 (roots hanging from
the roof), 1 (strata and Iron stones) and 2 (scree on the floor), in three
textures v each. Strata sit at the same heights in every texture of a
row, so they run on from tile to tile.

Seeded, so a run always writes the same files.

    python3 scripts/art/c3_backdrop.py

Roles: 1 Umber, 2 Bark, 3 Ochre, 8 Iron.
"""

import math
import random
from pathlib import Path

SIZE = 16
VARIANTS = 3
OUT = Path(__file__).resolve().parents[2] / "assets" / "sprites"


def blank(c="1"):
    return [[c] * SIZE for _ in range(SIZE)]


def put(g, x, y, c):
    if 0 <= x < SIZE and 0 <= y < SIZE:
        g[y][x] = c


def dashes(g, rng, y, density, c="2", x0=0, x1=SIZE):
    """A broken stratum along row y (wobbling a pixel), `density` 0-1."""
    x = x0
    while x < x1:
        if rng.random() < density:
            run = rng.randint(2, 4)
            wob = rng.choice([0, 0, 0, 1])
            for i in range(run):
                if x + i < x1:
                    put(g, x + i, y + (wob if i == run - 1 else 0), c)
            x += run + rng.randint(1, 3)
        else:
            x += 1


def backwall(v):
    rng = random.Random(f"backwall-{v}")
    g = blank()
    # One or two short strata in the middle band.
    for y in rng.sample([6, 8, 10, 12], 2):
        dashes(g, rng, y, 0.35, x0=3, x1=13)
    # A little grit.
    for _ in range(3):
        put(g, rng.randint(3, 12), rng.randint(5, 13), "2")
    if v == 1:
        put(g, rng.randint(5, 10), rng.randint(7, 11), "8")
    return g


def stone(g, x, y):
    """A small Iron stone, lit top left, Bark shadow bottom right."""
    put(g, x, y, "8")
    put(g, x + 1, y, "8")
    put(g, x, y + 1, "8")
    put(g, x + 1, y + 1, "2")
    put(g, x + 2, y + 1, "2")


def shaft_open(row, v):
    rng = random.Random(f"shaft-{row}-{v}")
    g = blank()
    if row == 0:
        # Roots hanging from the roof, Bark with an Ochre tip: two, one or
        # none, so they don't comb the roof.
        for x in rng.sample(range(1, 15), [2, 1, 0][v]):
            length = rng.randint(3, 9)
            for y in range(length):
                put(g, x + (1 if y > length // 2 and x % 2 else 0), y, "2")
            put(g, x + (1 if x % 2 else 0), length, "3")
        dashes(g, rng, 12, 0.3)
    elif row == 1:
        dashes(g, rng, 3, 0.35)
        dashes(g, rng, 10, 0.2)
        if v == 1:
            stone(g, rng.randint(2, 11), rng.randint(5, 12))
    else:
        dashes(g, rng, 4, 0.3)
        # Scree piled on the shaft floor in a lumpy heap, thickest at the
        # bottom, with Ochre chips on its lit side.
        top = [9 + int(2.5 * (1 + math.sin((x + 5 * v) / 2.3))) for x in range(SIZE)]
        for x in range(SIZE):
            for y in range(top[x], SIZE):
                deep = (y - top[x]) / max(1, SIZE - top[x])
                if rng.random() < 0.25 + 0.6 * deep:
                    put(g, x, y, "2")
            if rng.random() < 0.25:
                put(g, x, top[x], "3")
        if v == 2:
            stone(g, rng.randint(2, 11), 13)
    return g


def shaft_wall(left):
    rng = random.Random(f"shaft-wall-{left}")
    g = blank()
    for y in range(SIZE):
        depth = 3 + rng.choice([0, 0, 1, 1, 2])
        for i in range(depth):
            c = "2"
            if i == depth - 1:
                c = "3"
            elif rng.random() < 0.15:
                c = "8" if rng.random() < 0.3 else "3"
            put(g, i if left else SIZE - 1 - i, y, c)
    return g


def text(g):
    return "\n".join("".join(r) for r in g)


def write(name, header, frames):
    (OUT / f"{name}.txt").write_text(header + "\n" + "\n\n".join(text(f) for f in frames) + "\n")


def main():
    write(
        "c3_backwall",
        "#! background\n"
        "# The far earth behind a dug tunnel, 16x16, one per Tunnel tile: Umber\n"
        "# with a few Bark strata dashes and grit, and an Iron fleck in texture\n"
        f"# 1. {VARIANTS} textures; the texture is kept off the tile's edges, where\n"
        "# c3_crack and the ground's lit rims go, so it never hides a span.\n"
        "# Drawn by scripts/art/c3_backdrop.py (#173).\n"
        "# Format: see README.md in this folder.\n",
        [backwall(v) for v in range(VARIANTS)],
    )
    write(
        "c3_shaft",
        "#! background\n"
        "# The Sink's shaft floor (`~`, Field 1-1's top three rows), 16x16. Frames:\n"
        "# 0 the shaft's left wall and 1 its right wall (rock faces at the Field's\n"
        "# edges); then the open far wall, 2 + 3 * row + texture, for shaft row 0\n"
        "# (roots hanging from the roof), 1 (strata and Iron stones) and 2 (scree\n"
        "# on the floor), three textures each. The wreck burning on the right is\n"
        "# c3_wreck_kestrel with c3_flame, as in the 2 -> 3 Transition.\n"
        "# Drawn by scripts/art/c3_backdrop.py (#173).\n"
        "# Format: see README.md in this folder.\n",
        [shaft_wall(True), shaft_wall(False)]
        + [shaft_open(row, v) for row in range(3) for v in range(3)],
    )


if __name__ == "__main__":
    main()
