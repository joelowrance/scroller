#!/usr/bin/env python3
"""Draws the maze chase's moving and pickup sprites (#233 slice F1,
docs/cabinets/2-maze.md, "Art"): the Hero, the four hunters and their
grounded frames, the earth spark, Nodes, Breakers and the Slam pips.

Everything is seen from above. Movers are drawn facing north and turned for
the other facings, in the order N, E, S, W.

The palette rules (checked by `maze_sprites_keep_their_sizes_and_palette_rules`):
Volt only on the Static (Nodes, hunters, the earth spark), Ember only on
power (Breakers, Slam pips), Foam outlines on everything that moves.

    python3 scripts/art/c2_maze_actors.py
"""

from c2_maze_lib import (
    DUSK, EMBER, FACINGS, FOAM, ORCHID, PLUM, STEEL, VOLT,
    blank, copy, facing, grid, mirror, outline, put, recolour, shift, write,
)

# ---------------------------------------------------------------- the Hero


def hero_pose(left_arm, right_arm, left_leg, right_leg, arms_out=False):
    """The Hero from above, facing north: Orchid visor at the front of a Foam
    helmet, Foam shoulders, Steel legs trailing behind, a Plum outline.
    Arms start `*_arm` rows down; legs are `*_leg` px long behind."""
    g = blank(12, 12)
    # Helmet, visor at the front.
    for x in range(4, 8):
        for y in range(1, 4):
            put(g, x, y, FOAM)
    for x in range(4, 8):
        put(g, x, 1, ORCHID)
    put(g, 5, 2, ORCHID)
    put(g, 6, 2, ORCHID)
    # Shoulders and back, the pack a Steel band.
    for y in range(4, 8):
        for x in range(3, 9):
            put(g, x, y, FOAM)
    for x in range(4, 8):
        put(g, x, 8, FOAM)
        put(g, x, 7, STEEL)
    # Arms.
    if arms_out:
        for x in (0, 1, 2, 9, 10, 11):
            put(g, x, 5, FOAM)
    else:
        for y in range(left_arm, left_arm + 3):
            put(g, 2, y, FOAM)
        for y in range(right_arm, right_arm + 3):
            put(g, 9, y, FOAM)
    # Legs.
    for y in range(9, 9 + left_leg):
        put(g, 4, y, STEEL)
    for y in range(9, 9 + right_leg):
        put(g, 7, y, STEEL)
    return outline(g, PLUM)


def hero_firing():
    """Firing the Arc (#257), facing north: feet braced, both hands on the
    lance, thrust out past the helmet on the right, its tip Ember (the
    Hero's power)."""
    g = hero_pose(5, 5, 3, 1)
    for y in range(5, 8):
        put(g, 2, y, ".")
        put(g, 9, y, ".")
    # Both arms reach forward to the lance.
    for x, y in [(2, 4), (2, 3), (3, 3), (9, 4), (9, 3), (9, 2)]:
        put(g, x, y, FOAM)
    for y in range(1, 5):
        put(g, 8, y, STEEL)
    put(g, 8, 0, EMBER)
    return outline([[c if c != PLUM else "." for c in row] for row in g], PLUM)


def hero_crawl():
    """Crouched to drop into a grille: head down (no visor showing), knees
    out, everything pulled in."""
    g = blank(12, 12)
    for y in range(3, 9):
        for x in range(3, 9):
            put(g, x, y, FOAM)
    for x in range(4, 8):
        put(g, x, 2, FOAM)
        put(g, x, 9, FOAM)
        put(g, x, 6, STEEL)
    for y in (4, 7):
        put(g, 2, y, STEEL)
        put(g, 9, y, STEEL)
    return outline(g, PLUM)


def hero_frames():
    stand = hero_pose(5, 5, 2, 2)
    run_a = hero_pose(3, 6, 3, 0)
    run_b = mirror(run_a)
    frames = []
    for f in FACINGS:
        frames += [facing(stand, f), facing(run_a, f), facing(run_b, f)]
    hit = hero_pose(5, 5, 3, 3, arms_out=True)
    # Knocked flat: the visor goes dark.
    hit = [[PLUM if (c == ORCHID) else c for c in row] for row in hit]
    frames += [hit, hero_crawl()]
    frames += [facing(hero_firing(), f) for f in FACINGS]
    return frames


# ------------------------------------------------------------- the hunters
#
# Interiors are drawn facing north without their outline: Dusk body (1),
# Volt veins (7), Foam eyes (5). `body()` adds the 1 px outline as 'o' and
# the legs as 'o' too, so the grounded frames can recolour outline and veins
# without touching the eyes.

HOB = """
............
.....11.....
.....11.....
....1111....
...151151...
...117711...
..11171111..
..11711711..
..11171111..
...117711...
....1111....
............
"""
# Legs at the sides, two walk frames.
HOB_LEGS = ([(0, 6), (11, 8), (1, 9), (10, 5)], [(0, 8), (11, 6), (1, 5), (10, 9)])

WARDEN = """
............
............
...111111...
..11155111..
..17155171..
..11711711..
..17177171..
..11711711..
..17111171..
...111111...
............
............
"""
# Horns forward and feet, two walk frames.
WARDEN_HORNS = [(2, 1), (9, 1), (2, 0), (9, 0)]
WARDEN_LEGS = ([(0, 4), (11, 7), (1, 10)], [(0, 7), (11, 4), (10, 10)])

LATCH = """
............
............
...11111....
..1511151...
..1117111...
..1171711...
..1711171...
..1117111...
...11111....
............
............
............
"""
# The hooked arm on its right (a crook at the top), and feet. The arm
# reaches higher in the second walk frame.
LATCH_ARM = [(10, y) for y in range(3, 8)] + [(11, 2), (11, 1)]
LATCH_LEGS = (
    LATCH_ARM + [(0, 4), (0, 7), (3, 10)],
    [(x, y - 1) for x, y in LATCH_ARM] + [(0, 6), (0, 3), (7, 10)],
)

SKULK = """
............
............
............
...111111...
..15111151..
..17711771..
..11111111..
..17711771..
...111111...
............
............
............
"""
SKULK_LEGS = (
    [(0, 3), (11, 5), (0, 7), (11, 9), (1, 10), (4, 1), (3, 0), (7, 1), (8, 0)],
    [(0, 5), (11, 3), (0, 9), (11, 7), (10, 10), (4, 1), (4, 0), (7, 1), (7, 0)],
)


def body(interior, legs, extra=()):
    g = grid(interior) if isinstance(interior, str) else interior
    g = outline(g, "o")
    for x, y in list(legs) + list(extra):
        put(g, x, y, "o")
    return g


def lit(g):
    """A hunter as the Static: Foam outline."""
    return recolour(g, {"o": FOAM})


def grounded(g):
    """Grounded by a surge: Steel veins and outline, only the eyes Foam."""
    return recolour(g, {"o": STEEL, VOLT: STEEL})


def flicker(g):
    """The surge running out: the Volt veins come back through the Steel."""
    return recolour(g, {"o": STEEL})


def walks(interior, legs, extra=()):
    return [body(interior, l, extra) for l in legs]


def four_facings(frames):
    out = []
    for f in FACINGS:
        out += [lit(facing(g, f)) for g in frames]
    return out


def warden_extra():
    """The eye flare, the charge (one per facing) and the daze."""
    flare = copy(grid(WARDEN))
    for x in range(4, 8):
        put(flare, x, 3, FOAM)
        put(flare, x, 4, FOAM)
    flare = lit(body(flare, WARDEN_LEGS[0], WARDEN_HORNS))
    for x, y in [(5, 0), (6, 0), (3, 1), (8, 1)]:
        if flare[y][x] == ".":
            put(flare, x, y, VOLT)

    # Charging: head down, pushed forward, eye a slit, legs swept back and
    # Volt streaks behind.
    charge = shift(copy(grid(WARDEN)), 0, -1)
    for x in range(4, 8):
        put(charge, x, 3, FOAM)
    put(charge, 5, 2, DUSK)
    put(charge, 6, 2, DUSK)
    charge = body(charge, [(1, 10), (10, 10), (0, 9), (11, 9)], [(2, 0), (9, 0)])
    for x, y in [(3, 10), (5, 11), (6, 10), (8, 11)]:
        if charge[y][x] == ".":
            put(charge, x, y, VOLT)
    charge = lit(charge)
    charges = [facing(charge, f) for f in FACINGS]

    # Dazed: eye crossed out, Foam stars over its head.
    dazed = copy(grid(WARDEN))
    put(dazed, 5, 3, DUSK)
    put(dazed, 6, 3, DUSK)
    put(dazed, 5, 4, FOAM)
    put(dazed, 6, 4, DUSK)
    put(dazed, 4, 4, DUSK)
    put(dazed, 7, 4, DUSK)
    dazed = lit(body(dazed, WARDEN_LEGS[0], WARDEN_HORNS[:2]))
    for x, y in [(1, 0), (5, 0), (10, 1)]:
        put(dazed, x, y, FOAM)
    return [flare] + charges + [dazed]


def skulk_climb():
    """Climbing out of a grille: more of it shows each frame, the rest still
    below the grate's rim (a Steel bar under it)."""
    whole = lit(body(SKULK, SKULK_LEGS[0]))
    out = []
    for shown in (4, 7, 10):
        g = blank(12, 12)
        for y in range(shown):
            g[y + 12 - shown - 1] = whole[y][:]
        for x in range(1, 11):
            put(g, x, 11, STEEL)
        out.append(g)
    return out


def grounded_frames():
    out = []
    for interior, legs in [(HOB, HOB_LEGS), (WARDEN, WARDEN_LEGS), (LATCH, LATCH_LEGS), (SKULK, SKULK_LEGS)]:
        extra = WARDEN_HORNS[:2] if interior is WARDEN else ()
        a, b = walks(interior, legs, extra)
        out += [grounded(a), grounded(b), flicker(a)]
    return out


# ------------------------------------------------------------------ pickups

SPARK = [
    """
..7...
.757..
75557.
.757..
..7...
......
""",
    """
....7.
7..7..
.555..
..557.
.7..7.
......
""",
    """
......
.7..7.
..55..
.755..
7...7.
...7..
""",
]

NODE_GLOW = [
    """
.77.
7777
7777
.77.
""",
    """
..7.
.777
777.
.7..
""",
]
NODE_OUT = [
    """
.77.
7..7
7..7
.77.
""",
    """
....
.77.
.77.
....
""",
    """
....
..2.
.2..
....
""",
]


def node(small):
    g = blank(12, 12)
    for y, row in enumerate(grid(small)):
        for x, c in enumerate(row):
            if c != ".":
                put(g, 4 + x, 4 + y, c)
    return g


BREAKER = """
.33333333.
3222222223
3266225523
3266225523
3222223223
3222223223
3222222223
3626262623
3222222223
.33333333.
"""


# Thrown: the lamp dark, the handle down at the bottom of its slot.
BREAKER_THROWN = """
.33333333.
3222222223
3211223223
3211223223
3222223223
3222225523
3222225523
3626262623
3222222223
.33333333.
"""


PIP = """
.6666.
666666
622226
666666
622226
666666
.6666.
"""


def main():
    write(
        "c2_hero",
        """
The Hero on foot from above (docs/cabinets/2-maze.md), 12x12: a Foam suit,
an Orchid visor at the front of the helmet, Steel legs trailing, a Plum
outline. Frames 0-11: facings N, E, S, W, each stand, run A, run B (play
A, stand, B, stand). 12: hit, knocked flat, visor dark. 13: crouched to
crawl into a grille. 14-17: firing the Arc, facing N, E, S, W, the lance
thrust out with its Ember tip.
Drawn by scripts/art/c2_maze_actors.py.
""",
        hero_frames(),
    )
    for name, interior, legs, extra, notes in [
        ("c2_hob", HOB, HOB_LEGS, (), "Hob, the tracker: narrow, its snout down to the floor."),
        ("c2_warden", WARDEN, WARDEN_LEGS, WARDEN_HORNS, "Warden, the charger: armoured, two horns, one big eye."),
        ("c2_latch", LATCH, LATCH_LEGS, (), "Latch, the door shutter: a hooked arm on its right that pulls doors."),
        ("c2_skulk", SKULK, SKULK_LEGS, (), "Skulk, the duct rider: flat and wide, three pairs of legs, feelers."),
    ]:
        frames = four_facings(walks(interior, legs, extra))
        tail = "Frames 0-7: facings N, E, S, W, each 2 walk frames."
        if name == "c2_warden":
            frames += warden_extra()
            tail += " 8: eye flare. 9-12: charging N, E, S, W. 13: dazed."
        if name == "c2_skulk":
            frames += skulk_climb()
            tail += " 8-10: climbing out of a grille, facing N, its rim under it."
        write(
            name,
            f"""
{notes}
A hunter from above, 12x12: a Dusk body with Volt veins, a Foam outline
and Foam eyes. {tail}
Drawn by scripts/art/c2_maze_actors.py.
""",
            frames,
        )
    write(
        "c2_grounded",
        """
The hunters grounded by a surge, 12x12, facing N (they turn to flee, so the
engine may rotate them): Steel veins and outline, only the eyes Foam.
Per hunter, 3 frames: 2 walk grounded, then 1 flicker (the Volt veins back
through the Steel) for the surge's end. Hob 0-2, Warden 3-5, Latch 6-8,
Skulk 9-11.
Drawn by scripts/art/c2_maze_actors.py.
""",
        grounded_frames(),
    )
    write(
        "c2_earth_spark",
        """
An earthed hunter running home to the Coil, 6x6: a Volt spark with a
Foam core, 3 frames.
Drawn by scripts/art/c2_maze_actors.py.
""",
        [grid(s) for s in SPARK],
    )
    write(
        "c2_node",
        """
A Node, a speck of the Static, 4x4 in Volt centred on a 12x12 tile.
Frames 0-1: glow. 2-4: going out (a ring, a speck, a wisp of Plum).
Drawn by scripts/art/c2_maze_actors.py.
""",
        [node(s) for s in NODE_GLOW + NODE_OUT],
    )
    write(
        "c2_breaker",
        """
A Breaker, 10x10: a Steel-rimmed lever box, an Ember lamp and hazard
stripe, a Foam handle. 0: armed, handle up (the engine pulses it). 1:
thrown, handle down, lamp dark.
Drawn by scripts/art/c2_maze_actors.py.
""",
        [grid(BREAKER), grid(BREAKER_THROWN)],
    )
    pip = grid(PIP)
    write(
        "c2_strip_pips",
        """
The Slam pip in the maze strip, 6x7, a little shutter: 0 full (Ember),
1 spent (dark).
Drawn by scripts/art/c2_maze_actors.py.
""",
        [pip, recolour(pip, {EMBER: PLUM, PLUM: DUSK})],
    )


if __name__ == "__main__":
    main()
