#!/usr/bin/env python3
"""Draws UNDERFIELD's glowing things (#173): c3_core and c3_gate in
assets/sprites/, 16x16 each.

The core is the faceted Sprout gem in its Bark setting (10x10, centred),
now inside a Sprout halo dithered over the soil that pulses out and back
over four frames while the Foam glint moves round the gem.

The Gate keeps its closed plate (frame 0) and gains a two-step opening
flash (1 a Foam burst in a Sprout frame, 2 the Sprout ring) and an open
hole whose lip pulses (3 and 4). Frame layouts are in
docs/cabinets/retired/3-tunneler.md, "Sprites".

    python3 scripts/art/c3_glow.py

Roles: 2 Bark, 4 Sprout, 5 Foam, 8 Iron.
"""

from pathlib import Path

SIZE = 16
OUT = Path(__file__).resolve().parents[2] / "assets" / "sprites"

GEM = [
    "...2222...",
    "..244442..",
    ".24444442.",
    "2444444442",
    "2444444442",
    "2444444442",
    "2444444442",
    ".24444442.",
    "..244442..",
    "...2222...",
]

# Where the glint sits in each frame (gem coordinates): it travels from
# the upper left facet round to the lower right and back.
GLINTS = [
    [(3, 2), (2, 3), (3, 3)],
    [(4, 2), (3, 3), (4, 3)],
    [(6, 5), (6, 6), (5, 6)],
    [(5, 4), (5, 5), (6, 5)],
]

# The halo in each frame: (inner radius, outer radius, dither phase or
# None for every pixel). It swells out from the setting and fades.
HALOS = [
    [(5.6, 6.4, 0)],
    [(5.6, 6.6, None)],
    [(5.6, 6.6, None), (6.6, 7.6, 1)],
    [(6.4, 7.6, 0)],
]


def canvas(fill="."):
    return [[fill] * SIZE for _ in range(SIZE)]


def core_frame(n):
    g = canvas()
    c = (SIZE - 1) / 2
    for inner, outer, phase in HALOS[n]:
        for y in range(SIZE):
            for x in range(SIZE):
                d = ((x - c) ** 2 + (y - c) ** 2) ** 0.5
                if inner <= d < outer and (phase is None or (x + y) % 2 == phase):
                    g[y][x] = "4"
    top = (SIZE - len(GEM)) // 2
    for y, row in enumerate(GEM):
        for x, ch in enumerate(row):
            if ch != ".":
                g[top + y][top + x] = ch
    for x, y in GLINTS[n]:
        g[top + y][top + x] = "5"
    return g


def gate_frames():
    closed = canvas("2")
    for i in range(SIZE):
        for j in (0, SIZE - 1):
            closed[j][i] = closed[i][j] = "8"

    burst = canvas("5")
    for i in range(SIZE):
        for j in (0, SIZE - 1):
            burst[j][i] = burst[i][j] = "4"
    # Sprout sparks in the white, thickest near the rim.
    for y in range(1, SIZE - 1):
        for x in range(1, SIZE - 1):
            edge = min(x, y, SIZE - 1 - x, SIZE - 1 - y)
            if edge == 1 and (x + y) % 2 == 0:
                burst[y][x] = "4"

    ring = canvas(".")
    for y in range(SIZE):
        for x in range(SIZE):
            edge = min(x, y, SIZE - 1 - x, SIZE - 1 - y)
            ring[y][x] = {0: "4", 1: "5", 2: "4"}.get(edge, ".")

    hole = canvas(".")
    for y in range(SIZE):
        for x in range(SIZE):
            edge = min(x, y, SIZE - 1 - x, SIZE - 1 - y)
            hole[y][x] = {0: "8", 1: "4"}.get(edge, ".")

    lit = [row[:] for row in hole]
    for y in range(SIZE):
        for x in range(SIZE):
            edge = min(x, y, SIZE - 1 - x, SIZE - 1 - y)
            if edge == 0 and (x + y) % 3 == 0:
                lit[y][x] = "4"
            if edge == 1:
                lit[y][x] = "5" if (x + y) % 2 == 0 else "4"
            if edge == 2 and (x + y) % 2 == 1:
                lit[y][x] = "4"
    return [closed, burst, ring, hole, lit]


def write(name, header, frames):
    body = "\n\n".join("\n".join("".join(r) for r in f) for f in frames)
    (OUT / f"{name}.txt").write_text(header + "\n" + body + "\n")


def main():
    write(
        "c3_core",
        "# A core, 16x16, drawn over its soil tile: a Sprout gem cut in facets\n"
        "# with a Bark setting, in a Sprout halo that pulses out and back while\n"
        "# the Foam glint moves round the gem. Four frames, looped.\n"
        "# Drawn by scripts/art/c3_glow.py (#173).\n"
        "# Format: see README.md in this folder.\n",
        [core_frame(n) for n in range(4)],
    )
    write(
        "c3_gate",
        "# The Gate, 16x16, in its tile on the Field's edge. Frames: 0 closed\n"
        "# (an Iron hatch, a Bark plate holding the pips), 1-2 opening (a Foam\n"
        "# burst, then the Sprout ring), 3-4 open (the frame round an Umber\n"
        "# hole whose Sprout lip pulses, looped). Pips (c3_pip) go in the plate\n"
        "# in a 3x3 grid, row by row, their top-left corners at x and y = 2, 6,\n"
        "# 10 from the tile's top-left. Square, so code draws it the same in\n"
        "# any edge. Drawn by scripts/art/c3_glow.py (#173).\n"
        "# Format: see README.md in this folder.\n",
        gate_frames(),
    )


if __name__ == "__main__":
    main()
