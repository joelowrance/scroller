#!/usr/bin/env python3
"""Draws BREACH LINE's Hero side and the Strays (#272 slice F,
docs/cabinets/3-arena.md, "Art"): the Hero from above, the darts, the
Blowout's ring, the Strays and their "!", and the arena strip's icons.

The Hero (`c3_hero_top`) is GROUND FAULT's Hero (`c2_hero`, drawn by
c2_maze_actors.py) with an Ember dart gun at the right hand, so the Hero
looks the same across the Run. c2_hero has four facings; the diagonals are
its frames turned 45 degrees and outlined again.

The palette rules (checked by `src/sprites/arena_art_tests.rs`): Ember only
on the Hero's gun, the darts and the Blowout; Sprout on the Hero's visor,
the Strays and the safe "!"; Ice only on the hunted "!" and the surge pip
still to come.

    python3 scripts/art/c3_arena_actors.py
"""

import math

from c2_maze_lib import SPRITES
from c3_arena_lib import (
    BARK, EMBER, FOAM, ICE, IRON, OCHRE, SPROUT, UMBER,
    blank, grid, mirror, outline, put, recolour, ring, rotate, write,
)

# ------------------------------------------------------------- the Hero


def sprite_frames(name):
    frames, cur = [], []
    for line in (SPRITES / f"{name}.txt").read_text().splitlines():
        if line.startswith("#"):
            continue
        if not line.strip():
            if cur:
                frames.append(cur)
            cur = []
            continue
        cur.append(list(line.rstrip()))
    if cur:
        frames.append(cur)
    return frames


def interior(g):
    """The sprite without its Bark (role 2) outline."""
    return [[c if c not in ".2" else "." for c in row] for row in g]


def turn45(g):
    """Turned 45 degrees clockwise about the middle. Each pixel samples a
    4x4 grid within itself and takes the commonest colour if at least half
    the samples land on the sprite; the visor and the gun win any tie so
    they survive the turn."""
    h, w = len(g), len(g[0])
    out = blank(w, h)
    a = math.radians(-45)
    n = 4
    for y in range(h):
        for x in range(w):
            votes = {}
            for j in range(n):
                for i in range(n):
                    dx = x + (i + 0.5) / n - w / 2
                    dy = y + (j + 0.5) / n - h / 2
                    sx = dx * math.cos(a) - dy * math.sin(a) + w / 2
                    sy = dx * math.sin(a) + dy * math.cos(a) + h / 2
                    ix, iy = math.floor(sx), math.floor(sy)
                    c = g[iy][ix] if 0 <= ix < w and 0 <= iy < h else "."
                    votes[c] = votes.get(c, 0) + 1
            opaque = n * n - votes.pop(".", 0)
            if opaque * 2 >= n * n:
                rank = {SPROUT: 2, EMBER: 2}
                out[y][x] = max(votes, key=lambda c: (votes[c] + rank.get(c, 0), c))
    return out


def with_gun(g):
    """The dart gun: an Ember barrel ahead of the right shoulder of a
    north-facing Hero."""
    g = [row[:] for row in g]
    put(g, 8, 1, EMBER)
    put(g, 8, 2, EMBER)
    put(g, 8, 3, FOAM)
    return g


def hero_frames():
    """8 facings clockwise from north (N, NE, E, SE, S, SW, W, NW), each
    stand then step. Ochre legs (c2's Steel), Bark outline, Sprout visor."""
    c2 = sprite_frames("c2_hero")
    north = [interior(c2[0]), interior(c2[1])]
    north = [with_gun(g) for g in north]
    out = []
    for f in range(8):
        for pose in north:
            g = pose
            for _ in range(f // 2):
                g = rotate(g)
            if f % 2:
                g = turn45(g)
            g = outline(g, BARK)
            out.append(recolour(g, {"3": OCHRE}))
    return out


# -------------------------------------------------------------- the dart

DART = [
    grid("""
.66.
6556
6556
.66.
"""),
    grid("""
6666
6556
6556
6666
"""),
]


# ----------------------------------------------------------- the Blowout


def blowout(frame):
    """The ring growing out to the Blowout's 56 px radius: an Ember band
    with a Foam leading edge, and an Ember wake dithered inside it."""
    size = 112
    g = blank(size, size)
    outer = (16, 30, 44, 56)[frame]
    width = (7, 6, 4, 3)[frame]
    c = size / 2
    ring(g, c, c, outer - width - 4, outer - width,
         EMBER, keep=lambda x, y: (x + y) % 2 == 0)
    ring(g, c, c, outer - width, outer - 1, EMBER)
    ring(g, c, c, outer - 1, outer, FOAM)
    return g


# ------------------------------------------------------------ the Strays

STAND = grid("""
..HHHH..
.HHHHHH.
.HFEFEH.
..FFFF..
.SSSSSS.
SSSSSSSS
F.SSSS.F
..SSSS..
..L..L..
..L..L..
""")

WAVE = grid("""
F.HHHH.F
SHHHHHHS
SHFEFEHS
S.FFFF.S
.SSSSSS.
..SSSS..
..SSSS..
..SSSS..
..L..L..
..L..L..
""")

RUN = grid("""
..HHHH..
.HHHHHH.
.HFEFEH.
..FFFF..
.SSSSSS.
FSSSSSS.
..SSSSSF
..SSSS..
.L...L..
L.....L.
""")

# The four looks: hair, shirt detail.
LOOKS = [
    {"H": OCHRE},
    {"H": BARK, "stripe": FOAM},
    {"H": IRON},
    {"H": OCHRE, "cap": SPROUT},
]


def stray(pose, look):
    g = [row[:] for row in pose]
    spec = LOOKS[look]
    if "cap" in spec:
        for y in (0, 1):
            for x in range(8):
                if g[y][x] == "H":
                    g[y][x] = spec["cap"]
        # The cap's brim, Foam, over the eyes.
        for x in range(2, 6):
            if g[1][x] == spec["cap"]:
                g[1][x] = FOAM if x < 4 else spec["cap"]
    if "stripe" in spec:
        for x in range(8):
            if g[5][x] == "S" and 2 <= x <= 5:
                g[5][x] = spec["stripe"]
    return [[{"H": spec["H"], "F": FOAM, "E": UMBER, "S": SPROUT, "L": IRON}.get(c, c)
             for c in row] for row in g]


# --------------------------------------------------------------- the "!"


def bang(colour):
    return [[{"C": colour, "1": UMBER}.get(c, c) for c in row] for row in grid("""
.1CC1.
.1CC1.
.1CC1.
..11..
.1CC1.
.1CC1.
""")]


# -------------------------------------------------------- the strip icons

STRIP_STRAY = grid("""
..55..
..55..
.4444.
4.44.4
..44..
.4..4.
""")

STRIP_ENEMY = grid("""
.5555.
588885
578875
588885
585585
.5..5.
""")


def pip(colour):
    return [[colour if c == "X" else c for c in row] for row in grid("""
.XX.
XXXX
XXXX
.XX.
""")]


def main():
    write(
        "c3_hero_top",
        """
BREACH LINE's Hero from above (docs/cabinets/3-arena.md), 12x12: GROUND
FAULT's Hero (c2_hero) with an Ember dart gun at the right hand. Foam
suit, Sprout visor, Ochre legs, Bark outline. The facing is the aim.
Frames: 8 facings clockwise from north (N, NE, E, SE, S, SW, W, NW), each
stand then step, so frame = facing * 2 + step.
Drawn by scripts/art/c3_arena_actors.py.
""",
        hero_frames(),
    )
    write(
        "c3_dart",
        """
The Hero's dart (docs/cabinets/3-arena.md), 4x4: Ember with a Foam core,
a two-frame shimmer.
Drawn by scripts/art/c3_arena_actors.py.
""",
        DART,
    )
    write(
        "c3_blowout",
        """
The Blowout (docs/cabinets/3-arena.md), 112x112: the ring growing out to
its 56 px radius over four frames, an Ember band with a Foam leading edge
and an Ember wake. Drawn additive over the floor.
Drawn by scripts/art/c3_arena_actors.py.
""",
        [blowout(i) for i in range(4)],
    )
    write(
        "c3_stray",
        """
A Stray (docs/cabinets/3-arena.md), 8x10: Foam face, Sprout clothes, Iron
legs. 4 looks (Ochre hair; Bark hair and a Foam-striped shirt; Iron hair;
a Sprout cap) x (stand, wave, run), so frame = look * 3 + pose. Faces
right when running; code mirrors.
Drawn by scripts/art/c3_arena_actors.py.
""",
        [stray(p, look) for look in range(4) for p in (STAND, WAVE, RUN)],
    )
    write(
        "c3_bang",
        """
The "!" over a Stray (docs/cabinets/3-arena.md), 6x6 with an Umber edge:
0 Sprout, 1 Ice (a Reeler is after it).
Drawn by scripts/art/c3_arena_actors.py.
""",
        [bang(SPROUT), bang(ICE)],
    )
    write(
        "c3_strip_stray",
        """
The arena strip's Stray icon (docs/cabinets/3-arena.md), 6x6: a small
figure in Sprout with a Foam head.
Drawn by scripts/art/c3_arena_actors.py.
""",
        [STRIP_STRAY],
    )
    write(
        "c3_strip_enemy",
        """
The arena strip's enemy icon (docs/cabinets/3-arena.md), 6x6: an Iron
hull with Ice eyes and a Foam outline.
Drawn by scripts/art/c3_arena_actors.py.
""",
        [STRIP_ENEMY],
    )
    write(
        "c3_strip_surge",
        """
The arena strip's surge pip (docs/cabinets/3-arena.md), 4x4: 0 Ice (the
surge is to come), 1 Foam (it has come).
Drawn by scripts/art/c3_arena_actors.py.
""",
        [pip(ICE), pip(FOAM)],
    )


if __name__ == "__main__":
    main()
