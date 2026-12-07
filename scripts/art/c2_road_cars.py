#!/usr/bin/env python3
"""Draws HEADLONG's vehicles (#206, docs/cabinets/2-driver.md), seen from
above with the nose up, into assets/sprites/:

- c2_kestrel (12x20, 10 frames): the Hero's courier car. Frames 0-4 lean
  from two steps left to two steps right (frame 2 is straight, so the
  frame is 2 + lean); frames 5-9 are the same while Charged, the Orchid
  stripe turned Foam. A lean is a one-pixel shear of the nose (and the
  tail, at two steps), the way a car yaws as it changes lanes.
- c2_kestrel_flame (8x10, 3 frames): the Boost flame under the tail while
  Charged, Ember round a Foam core, flickering.
- c2_runabout (10x16, 2 frames) and c2_swerver (10x16, 2 frames): small
  traffic. Frame 1 blinks the left indicator in Orchid; code mirrors the
  sprite for the right.
- c2_hauler (14x36, 1 frame): the long slow truck, a cab and a ribbed
  trailer.
- c2_hero_run (4x6, 4 frames): the Hero on foot from above, for the 1 -> 2
  Transition's run from the Wren to the Kestrel. A two-step stride, frames
  0, 1, 0, 2 then 3 getting in (crouched).

Traffic is Steel and Foam and never Volt, so it can't be mistaken for the
Static; outlines are Dusk so the cars stand off the Plum asphalt.

    python3 scripts/art/c2_road_cars.py

Roles: 1 Dusk, 2 Plum, 3 Steel, 4 Orchid, 5 Foam, 6 Ember.
"""

import sys

sys.dont_write_bytecode = True

from c2_road_lib import grid, mirror, replace, shift_rows, write

# The Kestrel straight: Foam body, Orchid stripe and windscreen, a Dusk
# cockpit with the Hero's Foam helmet, Ember tail lights, Dusk tyres, and
# Steel shading down its right side (light from the top left).
KESTREL = grid("""
....1551....
...155551...
..15544551..
.1555445531.
.1555445531.
.1555445531.
..14444431..
..14111141..
..14155141..
..14111141..
..15544531..
..15544531..
..15544531..
.1555445531.
.1555445531.
.1555445531.
..13544531..
..16544561..
...111111...
............
""")


def kestrel_frames():
    nose, tail = range(0, 7), range(13, 20)
    left1 = shift_rows(KESTREL, nose, -1)
    left2 = shift_rows(left1, tail, 1)
    plain = [left2, left1, KESTREL, mirror_lean(left1), mirror_lean(left2)]
    # Charged: the stripe (not the windscreen or the cockpit rim) goes Foam.
    stripe_rows = [y for y in range(20) if y not in range(6, 10)]
    charged = [replace(f, "4", "5", stripe_rows) for f in plain]
    return plain + charged


def mirror_lean(frame):
    """A left lean turned into the right one, keeping the Steel shading on
    the car's right-hand side: in each mirrored row whose left end is Steel
    and right end Foam, the two swap back."""
    out = mirror(frame)
    for row in out:
        body = [x for x, c in enumerate(row) if c in "345"]
        if body and row[body[0]] == "3" and row[body[-1]] in "45":
            row[body[0]], row[body[-1]] = row[body[-1]], "3"
    return out


FLAME = [
    grid("""
.665566.
.655556.
..6556..
..6556..
..6556..
...65...
..6.66..
...66...
....6...
...6....
"""),
    grid("""
.665566.
.655556.
..6556..
..6556..
...656..
...66...
..66.6..
...6....
...6....
........
"""),
    grid("""
.665566.
.655556.
..6556..
..6556..
..6556..
..6566..
...66...
...6.6..
..6.....
...6....
"""),
]

RUNABOUT = grid("""
...1111...
..133331..
.13333331.
.13333331.
.13555531.
.15555551.
.13333331.
.13333331.
.13333331.
.13333331.
.13555531.
.13333331.
.13333331.
.13333331.
.16333361.
..111111..
""")

# The Swerver: a wedge-nosed coupe with a Foam roof and a long bonnet, so
# it reads apart from the boxy Runabout before it ever blinks.
SWERVER = grid("""
....11....
...1331...
..133331..
.13333331.
.13333331.
.13333331.
.13555531.
.15555551.
.15555551.
.15555551.
.13555531.
.13333331.
.13333331.
.13333331.
.16333361.
..111111..
""")


def indicator(car):
    """The left indicator lit: Orchid at the front and rear left corners."""
    out = [row[:] for row in car]
    for y in (3, 14):
        x = next(x for x, c in enumerate(out[y]) if c != ".")
        out[y][x] = "4"
    return out


HAULER = grid("""
...11111111...
..1333333331..
.133333333331.
.135555555531.
.155555555551.
.133333333331.
.133333333331.
.133333333331.
..1111111111..
...11111111...
.111111111111.
.133333333331.
.132222222231.
.133333333331.
.133333333331.
.132222222231.
.133333333331.
.133333333331.
.132222222231.
.133333333331.
.133333333331.
.132222222231.
.133333333331.
.133333333331.
.132222222231.
.133333333331.
.133333333331.
.132222222231.
.133333333331.
.133333333331.
.132222222231.
.133333333331.
.133333333331.
.163333333361.
.111111111111.
..............
""")

# The Hero on foot from above: an Orchid helmet over Foam shoulders.
HERO_RUN = [
    grid("""
.44.
5445
.55.
.33.
.3..
..3.
"""),
    grid("""
.44.
5445
.55.
.33.
..3.
.3..
"""),
    grid("""
.44.
5445
.55.
.33.
.33.
.33.
"""),
    grid("""
....
.44.
5445
.55.
.33.
....
"""),
]


def main():
    write(
        "c2_kestrel",
        """HEADLONG's Kestrel, 12x20 from above, nose up (scripts/art/c2_road_cars.py).
Frames 0-4 lean two steps left to two steps right (frame 2 + lean);
frames 5-9 are the same while Charged, with the Orchid stripe gone Foam.
Foam body, Orchid stripe and windscreen, the Hero's Foam helmet in a Dusk
cockpit, Ember tail lights, Dusk tyres, Steel shading on the right.""",
        kestrel_frames(),
    )
    write(
        "c2_kestrel_flame",
        """The Kestrel's Boost flame, 8x10, drawn just under its tail while Charged
(scripts/art/c2_road_cars.py). Ember round a Foam core, three flicker frames.""",
        FLAME,
    )
    write(
        "c2_runabout",
        """HEADLONG's Runabout, 10x16 (scripts/art/c2_road_cars.py): a boxy Steel car
with Foam windows and Ember tail lights, outlined in Dusk. Frame 1 blinks
the left indicator in Orchid; code mirrors the sprite for the right.""",
        [RUNABOUT, indicator(RUNABOUT)],
    )
    write(
        "c2_swerver",
        """HEADLONG's Swerver, 10x16 (scripts/art/c2_road_cars.py): a wedge-nosed
Steel coupe with a Foam roof. Frame 1 blinks the left indicator in Orchid
before it changes lane; code mirrors the sprite for the right.""",
        [SWERVER, indicator(SWERVER)],
    )
    write(
        "c2_hauler",
        """HEADLONG's Hauler, 14x36 (scripts/art/c2_road_cars.py): a Steel cab with a
Foam windscreen pulling a ribbed Steel trailer, Ember tail lights.""",
        [HAULER],
    )
    write(
        "c2_hero_run",
        """The Hero on foot from above, 4x6 (scripts/art/c2_road_cars.py), for the
1 -> 2 Transition: an Orchid helmet, Foam shoulders, Steel legs. Frames 0-2
are a stride (play 0, 1, 0, 2); frame 3 crouches to get into the Kestrel.""",
        HERO_RUN,
    )


if __name__ == "__main__":
    main()
