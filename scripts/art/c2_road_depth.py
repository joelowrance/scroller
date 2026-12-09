#!/usr/bin/env python3
"""Draws the depth pieces of HEADLONG's road (#223, docs/cabinets/2-driver.md,
"Art") into assets/sprites/. Seeded, so running it again writes the same
files. The light comes from the horizon ahead (the top of the screen), so
lit faces look up the screen and shadows fall down it.

- c2_edge_line (1x24): the solid Foam line just inside the asphalt's edge,
  with an Ember reflector every 24 px. Tiles down.
- c2_lamp (5x5): a Spire Road street lamp's head seen from above (Stage
  2): a Foam lens with an Ember filament in a Steel hood. Code draws its
  arm, a Steel line from the post on the rail out over the road.
- c2_lamp_pool (36x32, `#! background`): the light a lamp throws onto the
  asphalt, a soft oval of dithered Steel, densest under the lens.
- c2_shade (4x4, `#! background`): a shadow on the road, every other pixel
  Dusk; tiled under gantries and signs, which stand above the road.
- c2_delineator (3x6): a short Steel marker post with an Ember reflector on
  top, along the Salt's open edges (Stage 1), where there is no rail.

    python3 scripts/art/c2_road_depth.py

Roles: 1 Dusk, 2 Plum, 3 Steel, 5 Foam, 6 Ember.
"""

import sys

sys.dont_write_bytecode = True

from c2_road_lib import blank, dither, grid, write

EDGE_LINE = [["6"]] + [["5"]] * 23

LAMP = grid("""
.313.
35553
15651
35553
.313.
""")

DELINEATOR = grid("""
.6.
363
333
.3.
.3.
.1.
""")


SHADE = grid("""
1.1.
.1.1
1.1.
.1.1
""")


def lamp_pool():
    """Dithered Steel, thickest under the lens (upper middle) and fading to
    nothing at the rim; the lower half is longer, as the light spills
    toward the viewer."""
    w, h = 36, 32
    f = blank(w, h)
    cx, cy = w / 2, 12
    for y in range(h):
        for x in range(w):
            ry = 12 if y < cy else 20
            d = ((x + 0.5 - cx) / 18) ** 2 + ((y + 0.5 - cy) / ry) ** 2
            if d < 1 and dither(x, y, 0.6 * (1 - d)):
                f[y][x] = "3"
    return f


def main():
    write("c2_edge_line", """The edge line, 1x24 (scripts/art/c2_road_depth.py): solid Foam just inside
the asphalt's edge, with an Ember reflector every 24 px. Tiles down.""", [EDGE_LINE])
    write("c2_lamp", """A Spire Road street lamp's head from above, 5x5 (scripts/art/c2_road_depth.py):
a Foam lens with an Ember filament in a Steel hood. Code draws its arm.""", [LAMP])
    write("c2_lamp_pool", """A street lamp's pool of light on the asphalt, 36x32
(scripts/art/c2_road_depth.py): dithered Steel, densest under the lens.""",
          [lamp_pool()], background=True)
    write("c2_shade", """A shadow on the road, 4x4 (scripts/art/c2_road_depth.py): every other
pixel Dusk. Tiled under what stands above the road.""", [SHADE], background=True)
    write("c2_delineator", """A marker post along the Salt's open edge, 3x6
(scripts/art/c2_road_depth.py): Steel with an Ember reflector on top.""", [DELINEATOR])


if __name__ == "__main__":
    main()
