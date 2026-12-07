#!/usr/bin/env python3
"""Draws UPDRAFT's rock hazards and the Spitter's bolt (#172), in
assets/sprites/:

- c2_crusher_head (8x8, 2 frames): the piston's striking face, facing right
  (the view turns it to slam its way). It's lit like the cavern rock: a clean
  Clay rim on the top and left, a Plum shade band (solid, then dithered) on
  the bottom, a toothed Plum face on the right and a few cracks. Frame 1 is
  strained: the cracks open to Dusk and the teeth judder a row. The view
  shows it while the Crusher sheds dust before it moves.
- c2_crusher_body (8x8): the shaft behind the head, lit the same, with Plum
  ribs. Tiles along its length.
- c2_shale (8x8, 2 frames): a slab hanging from the ceiling, lit the same.
  Frame 1 is shaking: shifted a pixel, its crack opened to Dusk.
- c2_bolt (5x5, 4 frames): a Volt spark in a Foam outline that crackles,
  its arms flickering round a hot Foam core.

    python3 scripts/art/c2_hazards.py

Roles: 1 Dusk, 2 Plum, 5 Foam, 7 Volt, 8 Clay. Rock is Clay; only the bolt
is Volt.
"""

from pathlib import Path

SPRITES = Path(__file__).resolve().parents[2] / "assets" / "sprites"


def grid(w, h, fill="8"):
    return [[fill] * w for _ in range(h)]


def put(g, cells, c):
    for x, y in cells:
        if 0 <= y < len(g) and 0 <= x < len(g[0]):
            g[y][x] = c


def write(name, header, frames):
    text = ["\n".join("".join(r) for r in f) for f in frames]
    (SPRITES / f"{name}.txt").write_text(header + "\n" + "\n\n".join(text) + "\n")


def lit_block(w=8, h=8):
    """Clay lit from the top left: a shade band along the bottom."""
    g = grid(w, h)
    for x in range(w):
        g[h - 1][x] = "2"
        if x % 2 == 1:
            g[h - 2][x] = "2"
    return g


def crusher_head(strained):
    g = lit_block()
    # The toothed striking face on the right, a shade column behind it.
    for y in range(8):
        tooth = (y + strained) % 2 == 0
        g[y][7] = "2" if tooth else "8"
        if y % 2 == 1:
            g[y][6] = "2"
    # Cracks inside the rim; strained, they open to the dark.
    cracks = [(3, 2), (2, 3), (4, 4), (3, 5)]
    put(g, cracks, "2")
    if strained:
        put(g, [(3, 3), (3, 4)], "1")
        put(g, [(4, 2), (2, 4), (5, 5)], "2")
    # Lit rim: the top two rows and the left column stay clean, but for the
    # face's teeth.
    for x in range(6):
        g[0][x] = "8"
    for y in range(6):
        g[y][0] = "8"
    put(g, [(7, 0), (7, 7)], ".")
    return g


def crusher_body():
    g = lit_block()
    # Ribs across the shaft, every four pixels.
    for x in (3, 7):
        for y in range(1, 7):
            g[y][x] = "2"
    for x in range(8):
        g[0][x] = "8"
    return g


SHALE = [
    "88888888",
    "88888888",
    "88888888",
    ".888888.",
    ".888888.",
    "..8888..",
    "..888...",
    "...8....",
]


def shale(shaking):
    g = [list(r) for r in SHALE]
    w = 8
    # Shade the lower right edge of the slab: Clay next to open air below or
    # to the right is dithered Plum, so the narrow slab stays Clay.
    open_ = lambda x, y: not (0 <= x < w and 0 <= y < 8) or SHALE[y][x] == "."
    for y in range(1, 8):
        for x in range(w):
            if SHALE[y][x] == "8" and (open_(x + 1, y) or open_(x, y + 1)):
                if (x + y) % 2 == 0 or y == 7 - x % 2:
                    g[y][x] = "2"
    # Its crack.
    put(g, [(4, 1), (3, 2), (4, 3)], "2")
    if shaking:
        put(g, [(3, 2), (4, 3)], "1")
        put(g, [(2, 1), (5, 2)], "2")
        g = [["."] + r[:-1] for r in g]
    return g


BOLT = [
    # A hot core with arms that flicker round it.
    ["..5..", ".575.", "57575", ".575.", "..5.."],
    [".5.5.", "57.75", ".757.", "57.75", ".5.5."],
    ["..5..", ".777.", "57575", ".777.", "..5.."],
    ["5...5", ".575.", ".757.", ".575.", "5...5"],
]


def main():
    write(
        "c2_crusher_head",
        "# Cabinet 2 Crusher head, 8x8: the piston's striking face, facing right\n"
        "# (the view turns it to slam its way). Rock, so Clay, lit like the cavern\n"
        "# rock: a clean rim top and left, a Plum shade band below, a toothed Plum\n"
        "# face. Frame 1 is strained (cracks open to Dusk, the teeth judder), shown\n"
        "# while it sheds dust before it moves. Drawn by scripts/art/c2_hazards.py.\n"
        "# Format: see README.md in this folder.\n",
        [crusher_head(0), crusher_head(1)],
    )
    write(
        "c2_crusher_body",
        "# Cabinet 2 Crusher body, 8x8: the piston's shaft behind its head, Clay\n"
        "# lit like the cavern rock, with Plum ribs. Tiles horizontally. Drawn by\n"
        "# scripts/art/c2_hazards.py. Format: see README.md in this folder.\n",
        [crusher_body()],
    )
    write(
        "c2_shale",
        "# Cabinet 2 Shale, 8x8: a loose slab of rock hanging from the ceiling,\n"
        "# Clay lit like the cavern rock, dithered Plum along its lower right, a\n"
        "# crack. Frame 0 still; frame 1 shaking (shifted a pixel, the crack open\n"
        "# to Dusk), shown for the warning before it falls. Drawn by\n"
        "# scripts/art/c2_hazards.py. Format: see README.md in this folder.\n",
        [shale(False), shale(True)],
    )
    write(
        "c2_bolt",
        "# Cabinet 2 Spitter bolt, 5x5: a Volt spark with a Foam outline and a hot\n"
        "# Foam core. Four frames: it crackles. Drawn by scripts/art/c2_hazards.py.\n"
        "# Format: see README.md in this folder.\n",
        [[list(r) for r in f] for f in BOLT],
    )


if __name__ == "__main__":
    main()
