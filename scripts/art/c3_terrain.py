#!/usr/bin/env python3
"""Draws UNDERFIELD's terrain tiles (#173): c3_soil, c3_clay, c3_rubble,
c3_seam and c3_bedrock in assets/sprites/.

Seeded, so a run always writes the same files. Edit the tiles by hand
afterwards if you like; rerunning this overwrites them.

    python3 scripts/art/c3_terrain.py

Roles (assets/sprites/README.md): 1 Umber, 2 Bark, 3 Ochre, 8 Iron, 7 Ice
(seams only). Terrain is lit from the top left: a side open to the north or
west is a lit rim of clean Ochre, a side open to the south or east is a
shadowed lip, and the corner between two open sides is rounded off.

Soil, clay and rubble have VARIANTS textures each; frame = mask + 16 *
variant, where mask is the open-neighbour mask N=1 E=2 S=4 W=8. The view
picks the variant from the tile's position so the ground doesn't repeat.
"""

import random
from pathlib import Path

N, E, S, W = 1, 2, 4, 8
SIZE = 16
VARIANTS = 3
OUT = Path(__file__).resolve().parents[2] / "assets" / "sprites"


def blank(c):
    return [[c] * SIZE for _ in range(SIZE)]


def copy(g):
    return [row[:] for row in g]


def put(g, x, y, c):
    if 0 <= x < SIZE and 0 <= y < SIZE:
        g[y][x] = c


def round_corners(g, mask, cut="."):
    """Rounds off the outer corner between two open sides."""
    corners = [
        (N | W, [(0, 0), (1, 0), (0, 1)]),
        (N | E, [(15, 0), (14, 0), (15, 1)]),
        (S | W, [(0, 15), (1, 15), (0, 14)]),
        (S | E, [(15, 15), (14, 15), (15, 14)]),
    ]
    for bits, pixels in corners:
        if mask & bits == bits:
            for x, y in pixels:
                g[y][x] = cut


def side_cells(side, depth):
    """The (x, y) of each pixel `depth` in from `side` (0 is the edge)."""
    for i in range(SIZE):
        if side == N:
            yield i, depth
        elif side == S:
            yield i, SIZE - 1 - depth
        elif side == W:
            yield depth, i
        else:
            yield SIZE - 1 - depth, i


# ---------------------------------------------------------------- soil


def soil_body(rng):
    """Ochre mottled with Bark: soft dithered patches, grains in clumps, the
    odd Iron pebble with a Bark shadow, and Umber pores."""
    g = blank("3")
    # Mottling: a soft patch dithered a quarter Bark, so the body sits a
    # shade under the clean Ochre of a lit rim without getting busy.
    cx, cy = rng.uniform(3, SIZE - 3), rng.uniform(3, SIZE - 3)
    r = rng.uniform(3.0, 4.5)
    for y in range(SIZE):
        for x in range(SIZE):
            near = (x + 0.5 - cx) ** 2 + (y + 0.5 - cy) ** 2 <= r * r
            if near and y % 2 == 0 and (x + y // 2) % 2 == 0:
                g[y][x] = "2"
    # Grains: short Bark dashes.
    for _ in range(rng.randint(12, 15)):
        x, y = rng.randrange(SIZE), rng.randrange(SIZE)
        put(g, x, y, "2")
        if rng.random() < 0.5:
            put(g, x + 1, y, "2")
    # Pebbles: Iron, with Bark under and to the right (lit from top left).
    for _ in range(rng.choice([0, 1, 1, 2])):
        x, y = rng.randrange(2, SIZE - 3), rng.randrange(3, SIZE - 3)
        w = rng.choice([1, 2, 3])
        for dx in range(w):
            put(g, x + dx, y, "8")
        if w == 3:
            put(g, x + 1, y - 1, "8")
        for dx in range(1, w + 1):
            put(g, x + dx, y + 1, "2")
    # Pores.
    for _ in range(rng.randint(0, 2)):
        x, y = rng.randrange(1, SIZE - 1), rng.randrange(1, SIZE - 1)
        put(g, x, y, "1")
        put(g, x + 1, y, "1")
    return g


def soil_edges(body, mask, rng):
    g = copy(body)
    for side in (N, W):
        if mask & side:
            # The lit rim: three rows of clean Ochre, then a thinned row.
            for depth in (0, 1, 2):
                for x, y in side_cells(side, depth):
                    g[y][x] = "3"
            for x, y in side_cells(side, 3):
                if g[y][x] != "3" and rng.random() < 0.6:
                    g[y][x] = "3"
    for side in (S, E):
        if mask & side:
            # The shadowed lip: an Umber edge under a Bark band, and Bark
            # root ends hanging from a ceiling.
            for x, y in side_cells(side, 0):
                g[y][x] = "1"
            for x, y in side_cells(side, 1):
                g[y][x] = "2"
            for i, (x, y) in enumerate(side_cells(side, 2)):
                if i % 2 == 0:
                    g[y][x] = "2"
            if side == S:
                for x, y in side_cells(S, 0):
                    if rng.random() < 0.3:
                        g[y][x] = "2"
    round_corners(g, mask)
    return g


# ---------------------------------------------------------------- clay

# Strata rows, fixed across variants so bands carry on from tile to tile.
STRATA = (3, 8, 12)


def clay_body(rng):
    """Bark with wavy Ochre strata and Umber pits: darker and denser than
    soil, as it digs at half speed."""
    g = blank("2")
    for row in STRATA:
        phase = rng.randrange(SIZE)
        gap = rng.randrange(SIZE)
        for x in range(SIZE):
            if (x - gap) % SIZE < 2:
                continue
            y = row + (1 if (x + phase) % 8 < 3 else 0)
            put(g, x, y, "3")
            # The band thickens here and there.
            if (x + phase) % 11 == 0:
                put(g, x, y - 1, "3")
    for _ in range(rng.randint(2, 4)):
        x, y = rng.randrange(SIZE), rng.randrange(SIZE)
        if g[y][x] == "2":
            put(g, x, y, "1")
    # A fleck of Iron grit.
    x, y = rng.randrange(1, SIZE - 1), rng.randrange(1, SIZE - 1)
    put(g, x, y, "8")
    return g


def clay_edges(body, mask, rng):
    g = copy(body)
    for side in (N, W):
        if mask & side:
            for x, y in side_cells(side, 0):
                g[y][x] = "3"
            for i, (x, y) in enumerate(side_cells(side, 1)):
                if i % 2 == 0:
                    g[y][x] = "3"
    for side in (S, E):
        if mask & side:
            for x, y in side_cells(side, 0):
                g[y][x] = "1"
            for i, (x, y) in enumerate(side_cells(side, 1)):
                if i % 4 == 2:
                    g[y][x] = "1"
    round_corners(g, mask)
    return g


# ---------------------------------------------------------------- rubble


def rubble_body(rng):
    """Loose chunks in Umber gaps: each chunk Ochre on its lit top left and
    Bark on its shaded bottom right; a few are Iron stones."""
    g = blank("1")
    placed = 0
    tries = 0
    while placed < 9 and tries < 200:
        tries += 1
        cx, cy = rng.uniform(-1, SIZE), rng.uniform(-1, SIZE)
        rx, ry = rng.uniform(2.0, 3.6), rng.uniform(1.6, 3.0)
        stone = rng.random() < 0.06
        cells = []
        for y in range(SIZE):
            for x in range(SIZE):
                dx, dy = (x + 0.5 - cx) / rx, (y + 0.5 - cy) / ry
                if dx * dx + dy * dy <= 1.0:
                    cells.append((x, y, dx, dy))
        if not cells:
            continue
        # Chunks may touch but mostly keep a gap.
        overlap = sum(1 for x, y, *_ in cells if g[y][x] != "1")
        if overlap > len(cells) // 3:
            continue
        for x, y, dx, dy in cells:
            if dx + dy > 0.55:
                c = "2"
            elif dx + dy < -0.7:
                c = "3"
            else:
                c = "8" if stone else "3"
            if stone and c == "3":
                c = "8"
            g[y][x] = c
        placed += 1
    # Make sure the gaps aren't too wide: fill lone big holes with dust.
    for y in range(SIZE):
        for x in range(SIZE):
            if g[y][x] == "1" and rng.random() < 0.12:
                g[y][x] = "2"
    return g


def rubble_edges(body, mask, rng):
    g = copy(body)
    for side in (N, E, S, W):
        if mask & side:
            # Open sides crumble: gaps at the edge open up to the tunnel.
            for depth in (0, 1):
                for x, y in side_cells(side, depth):
                    if g[y][x] == "1" or (depth == 0 and rng.random() < 0.3):
                        g[y][x] = "."
            if side in (S, E):
                for x, y in side_cells(side, 0):
                    if g[y][x] == "3":
                        g[y][x] = "2"
    round_corners(g, mask)
    return g


# ---------------------------------------------------------------- seams


def seam_frame(mask, rng):
    """A vein of Static residue over the soil: a Bark bed with Ice flecks
    along it, from the tile's centre out to each side the mask names. With
    no seam beside it, a small pocket."""
    g = blank(".")
    cx, cy = 7, 7
    arms = []
    if mask & N:
        arms.append([(cx + wob(rng, y), y) for y in range(0, cy + 1)])
    if mask & S:
        arms.append([(cx + 1 + wob(rng, y), y) for y in range(cy, SIZE)])
    if mask & W:
        arms.append([(x, cy + wob(rng, x)) for x in range(0, cx + 1)])
    if mask & E:
        arms.append([(x, cy + 1 + wob(rng, x)) for x in range(cx, SIZE)])
    if not arms:
        arms.append([(x, cy + (x % 3 == 0)) for x in range(4, 12)])
    line = [p for arm in arms for p in arm]
    # The bed: Bark under and beside the line.
    for x, y in line:
        for dx in (-1, 0, 1):
            for dy in (-1, 0, 1):
                if (dx, dy) == (0, 0) or (x + y + dx * 3 + dy) % 4 != 0:
                    put(g, x + dx, y + dy, "2")
    for x, y in line:
        put(g, x, y, "2")
    # The flecks: Ice on every other pixel of the line, so it glints.
    for arm in arms:
        for i, (x, y) in enumerate(arm):
            if i % 2 == 0 or i == len(arm) - 1:
                put(g, x, y, "7")
    return g


def wob(rng, i):
    """A gentle wobble, the same from both ends of the arm's edge pixel so
    joined veins meet."""
    if i in (0, 1, 14, 15, 7, 8):
        return 0
    return 1 if (i * 5 + rng.randrange(3)) % 7 < 2 else 0


# ---------------------------------------------------------------- bedrock


def bedrock_frame(rng, offset):
    """Iron slabs in courses with Bark joints, each slab's underside shaded
    Bark, Umber where joints cross, and the odd Ochre rust stain."""
    g = blank("8")
    joints = [0, 6, 11] if offset == 0 else [0, 5, 11]
    for row in joints:
        for x in range(SIZE):
            g[row][x] = "2"
    courses = joints + [SIZE]
    for i, top in enumerate(joints):
        bottom = courses[i + 1]
        # Vertical joints, staggered course by course.
        start = (offset * 5 + i * 7) % 9 + 2
        verticals = [start, start + 8] if start + 8 < SIZE else [start]
        for vx in verticals:
            for y in range(top + 1, bottom):
                g[y][vx] = "2"
            g[top][vx] = "1"
        # Cracks and rust.
        for _ in range(2):
            x, y = rng.randrange(1, SIZE - 1), rng.randrange(top + 1, max(top + 2, bottom - 1))
            if g[y][x] == "8":
                g[y][x] = "2"
                if y + 1 < bottom - 1 and x + 1 < SIZE and g[y + 1][x + 1] == "8":
                    g[y + 1][x + 1] = "2"
        x, y = rng.randrange(1, SIZE - 1), rng.randrange(top + 1, max(top + 2, bottom - 1))
        if g[y][x] == "8":
            g[y][x] = "3"
    return g


# ---------------------------------------------------------------- output


def text(rows):
    return "\n".join("".join(r) for r in rows)


def write(name, header, frames):
    body = "\n\n".join(text(f) for f in frames)
    (OUT / f"{name}.txt").write_text(header.strip() + "\n\n" + body + "\n")


GENERATED = (
    "# Generated by scripts/art/c3_terrain.py (#173); edit freely by hand,\n"
    "# but rerunning the script overwrites the edits.\n"
    "# Format: see README.md in this folder."
)


def masked(name, body_fn, edges_fn, seed):
    frames = []
    for variant in range(VARIANTS):
        rng = random.Random(f"{name}-{seed}-{variant}")
        body = body_fn(rng)
        for mask in range(16):
            edge_rng = random.Random(f"{name}-{seed}-{variant}-{mask}")
            frames.append(edges_fn(body, mask, edge_rng))
    return frames


def main():
    write(
        "c3_soil",
        f"""#! background
# UNDERFIELD soil, 16x16. Frames are {VARIANTS} textures x 16 open-neighbour
# masks: frame = mask + 16 * variant, mask N=1 E=2 S=4 W=8 (open = tunnel,
# shaft floor, strut or Gate); mask 0 is buried soil. Ochre with Bark
# grains, Iron pebbles and Umber pores, lit from the top left: a side open
# to the north or west is a clean Ochre rim, one open to the south or east
# a Bark lip with root ends, and the corner between two open sides is
# rounded off. Seams, cores, Power-ups and Sleepers sit on it.
{GENERATED}""",
        masked("soil", soil_body, soil_edges, 1),
    )
    write(
        "c3_clay",
        f"""#! background
# UNDERFIELD clay, 16x16, {VARIANTS} textures x 16 masks as c3_soil. Bark
# with wavy Ochre strata that carry on from tile to tile, and Umber pits,
# so it reads darker and denser than soil: it digs at half speed. Open
# sides get an Ochre rim (north, west) or an Umber lip (south, east).
{GENERATED}""",
        masked("clay", clay_body, clay_edges, 1),
    )
    write(
        "c3_rubble",
        f"""#! background
# UNDERFIELD rubble, 16x16, {VARIANTS} textures x 16 masks as c3_soil. Where
# a cave-in fell: loose chunks in Umber gaps, each Ochre on its lit top left
# and Bark on its shaded bottom right, some of them Iron stones. Open sides
# crumble instead of taking a rim.
{GENERATED}""",
        masked("rubble", rubble_body, rubble_edges, 1),
    )
    write(
        "c3_seam",
        f"""# UNDERFIELD seam veins, 16x16, drawn over the seam tile's c3_soil frame.
# The frame is the mask of neighbouring seam tiles (N=1 E=2 S=4 W=8), so
# veins join up: a Bark bed with Ice flecks of the Static's residue along
# it. Not background art: its Ice is a warning.
{GENERATED}""",
        [seam_frame(mask, random.Random(f"seam-{mask}")) for mask in range(16)],
    )
    write(
        "c3_bedrock",
        f"""#! background
# UNDERFIELD bedrock and the Spire's roots, 16x16: Iron slabs in courses with
# Bark joints, shaded undersides, Umber where joints cross and a little
# Ochre rust. Two variants, laid in a checkerboard ((x + y) % 2) so the
# courses don't line up into a grid. Never dug, so it has no edge mask.
{GENERATED}""",
        [bedrock_frame(random.Random(f"bedrock-{v}"), v) for v in range(2)],
    )


if __name__ == "__main__":
    main()
