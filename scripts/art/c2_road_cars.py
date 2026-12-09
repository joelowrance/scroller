#!/usr/bin/env python3
"""Draws HEADLONG's vehicles (#206, docs/cabinets/2-driver.md), seen from
above with the nose up, into assets/sprites/:

- c2_kestrel (12x20, 30 frames): the Hero's courier car, five leans in
  each of six looks (rolling, Charged, braking; see kestrel_frames).
- c2_kestrel_flame (8x10, 4 frames): the Boost flame under the tail while
  Charged, Ember round a Foam core, flickering.
- c2_runabout and c2_swerver (10x16, 6 frames): small traffic, plain and
  with either indicator blinking Orchid, in two tread steps.
- c2_hauler (14x36, 2 frames): the long slow truck, a cab and a ribbed
  trailer, in two tread steps.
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

from c2_road_lib import copy, grid, mirror, replace, shift_rows, write

# The Kestrel straight. 't' is a tyre, drawn with a rolling tread (see
# `tread`). Foam body lit from the top left with Steel down its right side,
# an Orchid stripe broken by the Orchid windscreen, the Hero's Foam helmet
# (Steel-shaded) in a Dusk cockpit, Plum vents behind it, a Steel spoiler
# with Ember tail lights at its ends.
KESTREL = grid("""
....1551....
...155531...
..15544531..
.t15544531t.
.t15544531t.
.t15544531t.
.t15444431t.
..15444431..
..15111131..
..15155131..
..15153131..
..15111131..
..15544531..
.t12544521t.
.t15544531t.
.t15544531t.
.t15544531t.
.1633443361.
..11111111..
............
""")

# Braking: the tail lights spill onto the outline and glow under the tail.
BRAKE_ROWS = {
    18: "..16111161..",
    19: "..6......6..",
}


def tread(frame, roll):
    """Tyres: Dusk with a Plum groove every other row; `roll` (0 or 1)
    moves the grooves a row, so flipping it makes the wheels turn."""
    out = copy(frame)
    for y, row in enumerate(out):
        out[y] = [("2" if (y + roll) % 2 else "1") if c == "t" else c for c in row]
    return out


def glow_outline(frame):
    """The outline turned Orchid wherever it meets the outside (the
    Charged glow); tyres stay dark."""
    out = copy(frame)
    h, w = len(frame), len(frame[0])
    for y in range(h):
        for x in range(w):
            if frame[y][x] != "1":
                continue
            if any(
                not (0 <= x + dx < w and 0 <= y + dy < h) or frame[y + dy][x + dx] == "."
                for dx, dy in ((1, 0), (-1, 0), (0, 1), (0, -1))
            ):
                out[y][x] = "4"
    return out


def leans(frame):
    """Frames 0-4: two steps left to two steps right. A lean is a one-pixel
    shear of the nose (and the tail, at two steps), the way a car yaws as
    it changes lanes."""
    nose, tail = range(0, 7), range(13, 20)
    left1 = shift_rows(frame, nose, -1)
    left2 = shift_rows(left1, tail, 1)
    return [left2, left1, frame, mirror_lean(left1), mirror_lean(left2)]


def kestrel_frames():
    """Six looks of five leans each (frame = lean + 5 * look):
    0 rolling, 1 Charged, 2 rolling (tread moved on), 3 Charged glowing,
    4 braking, 5 braking (tread moved on). The glow and the tread go on
    after the lean, so the lean's shading swap sees only the body."""
    braking = copy(KESTREL)
    for y, row in BRAKE_ROWS.items():
        braking[y] = list(row)
    # Charged: the stripe (not the windscreen) goes Foam.
    stripe_rows = [y for y in range(20) if y not in range(6, 8)]
    charged = replace(KESTREL, "4", "5", stripe_rows)
    looks = [
        [tread(f, 0) for f in leans(KESTREL)],
        [tread(f, 0) for f in leans(charged)],
        [tread(f, 1) for f in leans(KESTREL)],
        [tread(glow_outline(f), 0) for f in leans(charged)],
        [tread(f, 0) for f in leans(braking)],
        [tread(f, 1) for f in leans(braking)],
    ]
    return [f for look in looks for f in look]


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


# The Boost flame: a Foam core at the tail, Ember round it, flicking Orchid
# (the Boost's colour) at its ragged tip.
FLAME = [
    grid("""
.665566.
.655556.
..6556..
..6556..
..6656..
...66...
..6.64..
...6....
..4.....
........
"""),
    grid("""
.665566.
.655556.
.665566.
..6556..
..6566..
...66...
...66...
..4.6...
....4...
........
"""),
    grid("""
.665566.
.655556.
..6556..
..6556..
..6556..
..6656..
...66...
...6.6..
..6...4.
...4....
"""),
    grid("""
.665566.
.655556.
..6556..
..6566..
...66...
...66...
..46....
...6....
........
........
"""),
]

# Traffic, lit from the top left: Steel bodies with a Foam glint on the
# leading edge and Plum dithered down the right side, Foam windows, Ember
# tail lights, Dusk outlines and tyres ('t', rolling as the Kestrel's do).
RUNABOUT = grid("""
..111111..
.15533331.
t15333321t
t13555531t
t13555521t
.13333331.
.15333321.
.15333331.
.13333321.
.13333331.
.13555321.
t13333331t
t13333321t
t13333331t
.16333361.
..111111..
""")

# The Swerver: a wedge-nosed coupe with a Foam roof and a long bonnet, so
# it reads apart from the boxy Runabout before it ever blinks.
SWERVER = grid("""
....11....
...1531...
..153331..
.15333321.
t15333331t
t15333321t
t13555531t
.15555531.
.15555321.
.13555331.
.13333321.
t13333331t
t13333321t
t13333331t
.16333361.
..111111..
""")


def indicator(car, side):
    """An indicator lit: Orchid at the front and rear corners on `side`
    (-1 left, 1 right). Drawn, not mirrored, so the shading stays put."""
    out = copy(car)
    for y in (3, 14) if len(car) == 16 else ():
        xs = [x for x, c in enumerate(out[y]) if c not in ".t"]
        out[y][xs[0] if side < 0 else xs[-1]] = "4"
    return out


def traffic_frames(car):
    """Frames 0-2: plain, left indicator, right indicator; 3-5 the same
    with the tread moved on."""
    looks = [car, indicator(car, -1), indicator(car, 1)]
    return [tread(f, roll) for roll in (0, 1) for f in looks]


def hauler():
    """The long slow truck: a Steel cab with a Foam windscreen, then a
    ribbed trailer on two rear axles, Ember tail lights."""
    cab = [
        "...11111111...",
        "..1553333331..",
        ".155333333321.",
        "t135555555531t",
        "t135555555321t",
        "t133333333331t",
        ".153333333321.",
        ".133333333331.",
        "..1111111111..",
        "...11111111...",
        ".111111111111.",
    ]
    trailer = []
    for i, y in enumerate(range(11, 33)):
        rib = i % 3 == 1
        edge = "t" if y in range(25, 28) or y in range(29, 32) else "."
        inner = "2222222222" if rib else "3333333333"
        # A Foam glint fading down the lit left edge.
        light = "5" if not rib and i < 12 and i % 2 == 0 else ("2" if rib else "3")
        shade = "2" if i % 2 else ("3" if not rib else "2")
        trailer.append(edge + "1" + light + inner[1:-1] + shade + "1" + edge)
    tail = [".163333333361.", ".111111111111.", ".............."]
    return grid("\n".join(cab + trailer + tail))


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
30 frames: frame = lean + 5 * look. Leans 0-4 go two steps left to two
steps right (2 is straight). Looks: 0 rolling, 1 Charged (the Orchid stripe
gone Foam), 2 rolling with the tread moved on, 3 Charged with the outline
glowing Orchid, 4-5 braking (the tail lights spill and glow), tread A and B.
Foam body lit from the top left with Steel down the right, Orchid stripe and
windscreen, the Hero's Foam helmet in a Dusk cockpit, Dusk tyres with Plum
grooves, a Steel spoiler with Ember tail lights.""",
        kestrel_frames(),
    )
    write(
        "c2_kestrel_flame",
        """The Kestrel's Boost flame, 8x10, drawn just under its tail while Charged
(scripts/art/c2_road_cars.py). Ember round a Foam core, flicking Orchid at the
tip; four flicker frames.""",
        FLAME,
    )
    write(
        "c2_runabout",
        """HEADLONG's Runabout, 10x16 (scripts/art/c2_road_cars.py): a boxy Steel car
lit from the top left, Plum down its right side, Foam windows, Ember tail
lights, outlined in Dusk. Frames 0-2: plain, left indicator, right indicator
(Orchid); 3-5 the same with the tyres' tread moved on.""",
        traffic_frames(RUNABOUT),
    )
    write(
        "c2_swerver",
        """HEADLONG's Swerver, 10x16 (scripts/art/c2_road_cars.py): a wedge-nosed
Steel coupe with a Foam roof, lit as the Runabout is. Frames 0-2: plain,
left indicator, right indicator (Orchid) before it changes lane; 3-5 the
same with the tyres' tread moved on.""",
        traffic_frames(SWERVER),
    )
    write(
        "c2_hauler",
        """HEADLONG's Hauler, 14x36 (scripts/art/c2_road_cars.py): a Steel cab with a
Foam windscreen pulling a ribbed Steel trailer on two rear axles, Plum down
its right side, Ember tail lights. Frame 1 moves the tyres' tread on.""",
        [tread(hauler(), 0), tread(hauler(), 1)],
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
