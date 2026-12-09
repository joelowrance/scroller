#!/usr/bin/env python3
"""Draws HEADLONG's road, its furniture, the pickups and the horizon (#206,
docs/cabinets/2-driver.md) into assets/sprites/. Seeded, so running it
again writes the same files.

The ground (all `#! background`, roles 1, 2, 3 and 8 only):

- c2_asphalt (24x24): a lane of Plum asphalt with Dusk and a little Steel
  aggregate; tiles both ways.
- c2_sand (16x16): a Clay sand verge with Dusk ripples. Clay is sand: it
  slows the Kestrel, and nothing else is Clay.
- c2_salt (64x64): the Salt at dusk, a Clay crust broken into wide plates
  by thin Plum cracks (Stage 1's open edges and the plain beyond the
  rails).
- c2_verge_night (64x64): the Salt at night beside the Spire Road (Stage
  2), the same plates in Dusk with Clay catching the light along their
  edges. Drivable sand at night is still c2_sand, so it reads as sand.
- c2_rail (4x16): a rail along the road's left edge, Steel with a post
  every 8 px and its Dusk shadow falling onto the road; code mirrors it for
  the right edge.
- c2_bridge_edge (4x16): the deck's girder outside a bridge rail, on the
  left (mirrored for the right).
- c2_bridge_drop (32x32): the dark drop under a bridge, Dusk with faint
  Plum girders far below.

Road furniture and paint (any role):

- c2_lane_dash (2x24): a Foam dash 12 px long and a 12 px gap; tiles down.
- c2_rail_nose (8x8): where a fork's median rails meet, pointing up,
  striped Foam and Dusk because hitting it is a crash.
- c2_cone (6x6, 4 frames): a roadworks cone standing (0) and tumbling as
  it flies off (1-3).
- c2_chevron_board (12x8): the Steel-and-Orchid board before roadworks,
  chevrons pointing left (code mirrors it for a right merge).
- c2_fork_sign (24x12): the overhead sign before a fork, a Foam arrow
  splitting round a median on a Dusk face.
- c2_gantry_post (6x10), c2_gantry_beam (8x6, tiles sideways): the Steel
  gantry a Relay and the finish are built from.
- c2_relay_lamp (6x6, 2 frames): a Relay's lamp, dark (0) and lit Orchid
  (1); it blinks until passed, then stays lit.
- c2_finish_banner (8x8, tiles sideways): the finish gantry's chequered
  Foam-and-Dusk banner.

Pickups:

- c2_fuel_can (8x10, 4 frames): an Ember can with a Steel cap and a Foam
  drop, shaded Plum on the right; frames 1-3 sweep a shine across it.
- c2_boost_cell (8x8, 4 frames): an Orchid pip outlined in Dusk, shaded
  Plum to the lower right, with a Foam glint that turns round it.

The HUD:

- c2_boost_pip (6x7, 6 frames): one Boost cell in the HUD, beside the fuel
  gauge. A Steel frame round a Dusk slot that fills with Orchid from the
  bottom: frames 0-4 empty, a quarter, half, three quarters, full (one
  frame per Shave's charge); frame 5 full with a Foam glint, which code
  blinks with frame 4 for a moment when a cell fills.

The horizon (background):

- c2_horizon (160x20): far ridges in Plum under a Dusk sky, a Steel haze
  line along their foot; tiles sideways.
- c2_spire (24x48, 3 frames): the Spire on the horizon, small, nearer,
  near (Stage 2 shows it growing), Plum with a Steel lit edge.

    python3 scripts/art/c2_road_scenery.py

Roles: 1 Dusk, 2 Plum, 3 Steel, 4 Orchid, 5 Foam, 6 Ember, 8 Clay.
"""

import math
import random

import sys

sys.dont_write_bytecode = True

from c2_road_lib import blank, copy, dither, grid, write


def asphalt():
    rng = random.Random(2064)
    f = [["2"] * 24 for _ in range(24)]
    for y in range(24):
        for x in range(24):
            r = rng.random()
            if r < 0.07:
                f[y][x] = "1"
            elif r < 0.08:
                f[y][x] = "3"
    return f


def sand():
    f = [["8"] * 16 for _ in range(16)]
    for y in range(16):
        for x in range(16):
            # Ripples: a wave periodic in the tile, darker in its troughs.
            wave = math.sin((y + 2 * math.sin(x * math.tau / 16)) * math.tau / 8)
            if wave > 0.85 or (wave > 0.55 and dither(x, y, 0.25)):
                f[y][x] = "1"
    return f


SALT = 64


def cracks(seed):
    """Where the Salt's crust cracks into plates: the borders of a tiling
    Voronoi, as a set of pixels."""
    rng = random.Random(seed)
    seeds = [(rng.uniform(0, SALT), rng.uniform(0, SALT)) for _ in range(11)]
    out = set()
    for y in range(SALT):
        for x in range(SALT):
            d = sorted(
                (x + 0.5 - sx - ox) ** 2 + (y + 0.5 - sy - oy) ** 2
                for sx, sy in seeds
                for ox in (-SALT, 0, SALT)
                for oy in (-SALT, 0, SALT)
            )
            if math.sqrt(d[1]) - math.sqrt(d[0]) < 0.8:
                out.add((x, y))
    return out


def salt():
    """Wide Clay plates with thin Plum cracks and a few Dusk pits."""
    rng = random.Random(2066)
    lines = cracks(2065)
    f = [["8"] * SALT for _ in range(SALT)]
    for y in range(SALT):
        for x in range(SALT):
            if (x, y) in lines:
                f[y][x] = "2"
            elif rng.random() < 0.015:
                f[y][x] = "1"
    return f


def salt_night():
    """The same plates in the dark: Dusk, with Plum cracks and a Clay rim
    along each plate's upper-left edge where the last light catches it."""
    rng = random.Random(2067)
    lines = cracks(2065)
    f = [["1"] * SALT for _ in range(SALT)]
    for y in range(SALT):
        for x in range(SALT):
            if (x, y) in lines:
                f[y][x] = "2"
            elif ((x - 1) % SALT, y) in lines or (x, (y - 1) % SALT) in lines:
                f[y][x] = "8"
            elif rng.random() < 0.03:
                f[y][x] = "8"
    return f


RAIL = grid("""
3331
2331
2331
2331
2331
2331
2331
2331
3331
2331
2331
2331
2331
2331
2331
2331
""")

BRIDGE_EDGE = grid("""
1332
1322
1332
1332
1322
1332
1332
1322
1332
1332
1322
1332
1332
1322
1332
1332
""")


def bridge_drop():
    f = [["1"] * 32 for _ in range(32)]
    for y in range(32):
        for x in range(32):
            on_girder = (x - y) % 16 == 0 or (x + y) % 16 == 0 or y % 16 == 0
            if on_girder and dither(x, y, 0.5):
                f[y][x] = "2"
    return f


LANE_DASH = [["5", "5"] for _ in range(12)] + [[".", "."] for _ in range(12)]

RAIL_NOSE = grid("""
...33...
..3553..
.351153.
.311553.
35511553
31155113
35511553
33333333
""")

CONES = [
    grid("""
..44..
..55..
.4444.
.5555.
144441
.1111.
"""),
    grid("""
......
.4....
.454..
..4544
...414
....1.
"""),
    grid("""
......
.1441.
455554
.4444.
......
......
"""),
    grid("""
....4.
..454.
4454..
414...
.1....
......
"""),
]

def chevron_board():
    """Three bold Orchid chevrons pointing left on a Dusk panel."""
    f = [["3"] * 12] + [["3"] + ["1"] * 10 + ["3"] for _ in range(5)] + [["3"] * 12]
    f.append(list("..2......2.."))
    for ox in (2, 5, 8):
        for d in range(3):
            for y in (3 - d, 3 + d):
                f[y][ox + d] = "4"
    return f

def fork_sign():
    """A Foam stem splitting into two arrowheads, up-left and up-right."""
    f = [["3"] * 24] + [["3"] + ["1"] * 22 + ["3"] for _ in range(9)] + [["3"] * 24]
    f.append(list(".......2..........2....."))
    left = [(5, 2), (6, 2), (7, 2), (5, 3), (5, 4), (6, 3), (7, 4), (8, 5), (9, 6), (10, 7),
            (6, 4), (7, 5), (8, 6), (9, 7)]
    for x, y in left:
        f[y][x] = "5"
        f[y][23 - x] = "5"
    for y in (7, 8, 9):
        f[y][11] = f[y][12] = "5"
    return f

GANTRY_POST = grid("""
.3333.
333333
332233
332233
333333
.3333.
..22..
..22..
.2222.
......
""")

GANTRY_BEAM = grid("""
33333333
.3....3.
..3..3..
...33...
.3....3.
33333333
""")

RELAY_LAMP = [
    grid("""
.3333.
311113
311113
311113
311113
.3333.
"""),
    grid("""
.3333.
344443
345543
345543
344443
.3333.
"""),
]

FINISH_BANNER = grid("""
33333333
55115511
55115511
11551155
11551155
55115511
55115511
33333333
""")

# The fuel can: Ember, Plum down its shaded right side, a Steel cap, a
# Foam drop on its face, outlined in Dusk.
FUEL_CAN = grid("""
..131...
.13331..
16666621
16665621
16655621
16555521
16555521
16655621
16666621
.111111.
""")


def fuel_can_frames():
    """0 plain; 1-3 a thin Foam shine sweeping across the Ember."""
    frames = [FUEL_CAN]
    for k in range(3):
        f = copy(FUEL_CAN)
        for y, row in enumerate(f):
            for x, c in enumerate(row):
                if c == "6" and x + y - 2 == 1 + 3 * k:
                    f[y][x] = "5"
        frames.append(f)
    return frames


# The Boost cell: an Orchid pip outlined in Dusk round a Dusk core, Plum
# shading its lower right.
BOOST_CELL = grid("""
..1111..
.144441.
14444441
14411441
14411421
14444421
.144221.
..1111..
""")


def boost_cell_frames():
    """A Foam glint turning round the rim."""
    ring = [(2, 1), (5, 1), (6, 4), (2, 6)]
    frames = []
    for gx, gy in ring:
        f = copy(BOOST_CELL)
        f[gy][gx] = "5"
        frames.append(f)
    return frames


def boost_pip_frames():
    """A 6x7 Steel frame round a 4x5 slot; quarters fill it from the bottom
    (rows 5, 4, 3, then 2 and 1 together, so full reads as full)."""
    frame = grid("""
.3333.
311113
311113
311113
311113
311113
.3333.
""")
    fill_rows = [[5], [4], [3], [1, 2]]
    frames = []
    for quarters in range(5):
        f = copy(frame)
        for rows in fill_rows[:quarters]:
            for y in rows:
                for x in range(1, 5):
                    f[y][x] = "4"
        frames.append(f)
    glint = copy(frames[4])
    glint[1][1] = glint[2][1] = "5"
    frames.append(glint)
    return frames


def horizon():
    w, h = 160, 20
    f = blank(w, h)
    for x in range(w):
        t = x * math.tau / w
        ridge = 11 + 3 * math.sin(3 * t) + 2 * math.sin(7 * t + 1.3) + math.sin(13 * t + 0.4)
        for y in range(h):
            if y >= ridge:
                f[y][x] = "2"
            elif y >= ridge - 1 and dither(x, y, 0.5):
                f[y][x] = "2"
            else:
                f[y][x] = "1"
        # A haze of Steel where the ridges meet the plain.
        if dither(x, h - 2, 0.5):
            f[h - 2][x] = "3"
        f[h - 1][x] = "3"
    return f


def spire_frames():
    frames = []
    for scale in (0.45, 0.7, 1.0):
        f = blank(24, 48)
        top = round(48 - 46 * scale)
        for y in range(top, 48):
            t = (y - top) / max(1, 48 - top)
            half = 0.5 + 6 * scale * t ** 1.6
            # The bulb, a third of the way down.
            bulb = 3.2 * scale * math.exp(-((t - 0.3) ** 2) / 0.004)
            half = max(half, bulb)
            for x in range(24):
                dx = x - 11.5
                if abs(dx) <= half:
                    lit = dx < -half + 1.2
                    f[y][x] = "3" if lit else "2"
        frames.append(f)
    return frames


def main():
    bg = dict(background=True)
    write("c2_asphalt", """One lane of HEADLONG's asphalt, 24x24 (scripts/art/c2_road_scenery.py):
Plum with Dusk and a little Steel aggregate. Tiles both ways.""", [asphalt()], **bg)
    write("c2_sand", """A sand verge, 16x16 (scripts/art/c2_road_scenery.py): Clay with Dusk
ripples. Clay is sand, so it slows the Kestrel. Tiles both ways.""", [sand()], **bg)
    write("c2_salt", """The Salt at dusk, 64x64 (scripts/art/c2_road_scenery.py): a Clay crust in
wide plates, thin Plum cracks, a few Dusk pits. Open road edges are the
Salt and count as sand. Tiles both ways.""", [salt()], **bg)
    write("c2_verge_night", """The Salt at night beside the Spire Road, 64x64
(scripts/art/c2_road_scenery.py): the same plates in Dusk, Plum cracks,
Clay catching the light along each plate's upper-left edge. Drivable sand
at night is still c2_sand. Tiles both ways.""", [salt_night()], **bg)
    write("c2_rail", """A rail along the road's left edge, 4x16 (scripts/art/c2_road_scenery.py):
a Steel bar with a post cap every 8 px and its Dusk shadow on the road
side. Code mirrors it for the right edge. Tiles down.""", [RAIL], **bg)
    write("c2_bridge_edge", """A bridge deck's girder outside its left rail, 4x16
(scripts/art/c2_road_scenery.py): Steel with Plum ribs, Dusk where it
drops away. Code mirrors it for the right. Tiles down.""", [BRIDGE_EDGE], **bg)
    write("c2_bridge_drop", """The drop under a bridge, 32x32 (scripts/art/c2_road_scenery.py): Dusk,
with faint Plum girders far below. Tiles both ways.""", [bridge_drop()], **bg)
    write("c2_lane_dash", """A lane dash, 2x24 (scripts/art/c2_road_scenery.py): 12 px of Foam, then a
12 px gap. Tiles down.""", [LANE_DASH])
    write("c2_rail_nose", """Where a fork's median rails meet, 8x8, pointing up
(scripts/art/c2_road_scenery.py): Steel, striped Foam and Dusk, since
hitting it is a crash.""", [RAIL_NOSE])
    write("c2_cone", """A roadworks cone, 6x6 (scripts/art/c2_road_scenery.py): Orchid with a
Foam band. Frame 0 stands; frames 1-3 tumble as it flies off.""", CONES)
    write("c2_chevron_board", """The board before roadworks, 12x8 (scripts/art/c2_road_scenery.py):
Steel, with Orchid chevrons pointing left on Dusk, on two Plum legs. Code
mirrors it for a merge to the right.""", [chevron_board()])
    write("c2_fork_sign", """The overhead sign before a fork, 24x12 (scripts/art/c2_road_scenery.py):
a Steel-framed Dusk face with a Foam arrow splitting round the median.""", [fork_sign()])
    write("c2_gantry_post", """A gantry post seen from above, 6x10 (scripts/art/c2_road_scenery.py):
Steel, with its Plum shadow below. Relays and the finish stand on two.""", [GANTRY_POST])
    write("c2_gantry_beam", """A gantry's Steel truss, 8x6 (scripts/art/c2_road_scenery.py), tiled
sideways between its posts; the road shows through.""", [GANTRY_BEAM])
    write("c2_relay_lamp", """A Relay's lamp on its gantry, 6x6 (scripts/art/c2_road_scenery.py). Frame
0 dark, frame 1 lit Orchid; it blinks until passed, then stays lit.""", RELAY_LAMP)
    write("c2_finish_banner", """The finish gantry's banner, 8x8 (scripts/art/c2_road_scenery.py):
Foam-and-Dusk chequers between Steel edges. Tiles sideways.""", [FINISH_BANNER])
    write("c2_fuel_can", """A fuel can, 8x10 (scripts/art/c2_road_scenery.py): Ember with a Steel cap
and a Foam drop, Plum down its right side, outlined in Dusk. Frame 0 plain;
frames 1-3 sweep a Foam shine across it.""", fuel_can_frames())
    write("c2_boost_cell", """A Boost cell, 8x8 (scripts/art/c2_road_scenery.py): an Orchid pip outlined in
Dusk round a Dusk core, Plum to the lower right, with a Foam glint turning
round it, four frames.""", boost_cell_frames())
    write("c2_boost_pip", """One Boost cell in the HUD, 6x7 (scripts/art/c2_road_scenery.py): a Steel
frame round a Dusk slot that fills with Orchid from the bottom. Frames 0-4
empty, a quarter, half, three quarters, full; frame 5 full with a Foam
glint, blinked with frame 4 when a cell fills.""", boost_pip_frames())
    write("c2_horizon", """HEADLONG's horizon, 160x20 (scripts/art/c2_road_scenery.py): far Plum
ridges under a Dusk sky, a Steel haze along their foot. Tiles sideways.""", [horizon()], **bg)
    write("c2_spire", """The Spire on the horizon, 24x48 (scripts/art/c2_road_scenery.py): a Plum
needle with a bulb, lit Steel down its left. Frames 0-2 small, nearer and
near, so Stage 2 can show it growing.""", spire_frames(), **bg)


if __name__ == "__main__":
    main()
