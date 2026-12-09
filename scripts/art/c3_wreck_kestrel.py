#!/usr/bin/env python3
"""Draws the Kestrel's wreck on Field 1-1's shaft floor (#206, slice G2,
docs/cabinets/2-driver.md, "2 -> 3") into assets/sprites/c3_wreck_kestrel.txt.

The 2 -> 3 Transition flips the Kestrel over the Sink's lip and it crashes
on the shaft floor. This is what lies there when UNDERFIELD opens: the car
side-on and upside down on its crushed roof, wheels in the air, its tail
cocked up on the left where `c3_flame` burns (18 px left of and 9 px above
the sprite's centre) and its nose ploughed into the spoil on the right.

It has the size, place and two-frame fire flicker of `c3_wreck` (the Wren's
wreck, which UPDRAFT's Transition leaves), so `tunneler/view.rs` draws one
or the other at the same spot. Slice H removes the Wren's and renames this
one to `c3_wreck`.

UNDERFIELD's scale is about three times HEADLONG's (its Hero is 12x16 to
the driver's 4x6), so the 12x20 Kestrel is about 46 px long here.

It is a background sprite: Umber, Bark, Ochre and Iron only (roles 1, 2, 3,
8). The paint has burnt off to the Iron shell; Ochre is the fire's light on
its upturned edges.

    python3 scripts/art/c3_wreck_kestrel.py
"""

from pathlib import Path

OUT = Path(__file__).resolve().parents[2] / "assets" / "sprites"
W, H = 64, 26
UMBER, BARK, OCHRE, IRON = "1", "2", "3", "8"


def blank():
    return [["."] * W for _ in range(H)]


def put(g, x, y, c):
    if 0 <= x < W and 0 <= y < H:
        g[y][x] = c


def tilt(x):
    """How far a column is lifted: the tail (left) is cocked up on the
    spoil and the nose (right) ploughed in, about 1 px in 9."""
    return round((x - 34) / 9)


def car(g, flicker):
    # The ground first: the spoil the floor's soil meets, as c3_wreck has
    # it, with the heap the nose ploughed up on the right.
    for x in range(W):
        top = 23 if (x * 7) % 11 > 2 else 22
        for y in range(top, H):
            put(g, x, y, OCHRE if y == top or y == H - 1 else BARK)
    for x in range(44, 62):
        hump = 4 - abs(x - 53) // 2
        for y in range(22 - hump, 23):
            put(g, x, y, OCHRE if y == 22 - hump else BARK)

    # The roof, crushed flat into the floor: a low Iron slab, Umber
    # window slots where the glass was.
    for x in range(14, 46):
        lift = tilt(x)
        for y in range(20, 23):
            put(g, x, y + lift, IRON)
        if 17 <= x <= 22 or 26 <= x <= 33 or 37 <= x <= 41:
            put(g, x, 21 + lift, UMBER)
    # The body above it (the car's underside, now on top): a long Iron
    # shell, Bark along its lower half, the tail and nose rounded.
    for x in range(8, 54):
        lift = tilt(x)
        ends = min(x - 8, 53 - x)
        top = 13 + (2 if ends == 0 else 1 if ends == 1 else 0)
        for y in range(top, 20):
            c = IRON if y < 17 else BARK
            put(g, x, y + lift, c)
        # The fire's light along the upturned underside.
        put(g, x, top + lift, OCHRE if x < 30 or (x * 5) % 7 == 0 else IRON)
    # The sills between body and roof, in shadow.
    for x in range(12, 50):
        put(g, x, 19 + tilt(x), UMBER)
    # Wheels in the air: Umber tyres round Iron hubs, Ochre-lit on the left.
    for cx in (17, 44):
        cy = 10 + tilt(cx)
        for dx in range(-3, 4):
            for dy in range(-3, 4):
                d = dx * dx + dy * dy
                if d <= 2:
                    put(g, cx + dx, cy + dy, IRON)
                elif d <= 10:
                    put(g, cx + dx, cy + dy, OCHRE if dx <= -2 and dy <= 0 else UMBER)
        put(g, cx, cy, UMBER)
        # The axle stub down into the shell.
        put(g, cx, cy + 3, IRON)
    # Torn metal: a sheared panel standing up off the tail, and a few
    # scattered pieces on the floor.
    for i, (x, y) in enumerate([(9, 11), (9, 12), (10, 10), (11, 11)]):
        put(g, x, y + tilt(x), OCHRE if i == 2 else IRON)
    for x, y in [(2, 21), (3, 21), (4, 22), (58, 17), (59, 17), (60, 18)]:
        put(g, x, y, IRON)
    # The fire's glow on the tail, under the flame: it flickers.
    glow = [(11, 12), (13, 12), (12, 13), (15, 13)] if flicker else [(12, 12), (14, 13), (10, 13), (16, 12)]
    for x, y in glow:
        put(g, x, y + tilt(x), OCHRE)
    embers = [(6, 6), (21, 4)] if flicker else [(7, 8), (19, 5), (23, 7)]
    for x, y in embers:
        put(g, x, y, OCHRE)
    return g


def main():
    frames = [car(blank(), False), car(blank(), True)]
    header = (
        "#! background\n"
        "# The Kestrel's wreck on Field 1-1's shaft floor, 64x26 (mid layer, as\n"
        "# c3_wreck): HEADLONG's car side-on and upside down on its crushed roof,\n"
        "# wheels up, its burnt Iron shell lit Ochre by the fire on its tail (c3_flame\n"
        "# burns there). Two frames for the fire. The 2 -> 3 Transition crashes it\n"
        "# here when the driver is on (#206, slice G2).\n"
        "# Drawn by scripts/art/c3_wreck_kestrel.py.\n"
        "# Format: see README.md in this folder.\n"
    )
    body = "\n\n".join("\n".join("".join(r) for r in f) for f in frames)
    (OUT / "c3_wreck_kestrel.txt").write_text(header + "\n" + body + "\n")


if __name__ == "__main__":
    main()
