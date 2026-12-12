#!/usr/bin/env python3
"""Draws the Wren's wreck on Field 1-1's shaft floor (#233 slice F1,
docs/cabinets/2-maze.md, "2 -> 3 (rewritten)") into
assets/sprites/c3_wreck_wren.txt.

In the maze chase the Wren goes over the Sink's lip in the 1 -> 2
Transition, and the Hero lands beside it at the end of 2 -> 3. This is what
lies there when UNDERFIELD opens: the Wren side-on and on its back, its
canopy crushed into the spoil, its belly fin standing up, its tail and
engine cocked up on the left where `c3_flame` burns (18 px left of and 9 px
above the sprite's centre) and its nose ploughed into a heap on the right.

It takes the size and place of the retired `c3_wreck_kestrel` (HEADLONG's
wreck, removed in #233 slice H), so `tunneler/view.rs` draws it at that
spot.

A background sprite: Umber, Bark, Ochre and Iron only (roles 1, 2, 3, 8).
The paint has burnt off to the Iron shell; Ochre is the fire's light.

    python3 scripts/art/c3_wreck_wren.py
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
    """How far a column is lifted: the tail (left) up on the spoil, the nose
    (right) down in it, about 1 px in 8."""
    return round((x - 34) / 8)


def wren(g, flicker):
    # The ground: the spoil the floor's soil meets, and the heap the nose
    # ploughed up on the right.
    for x in range(W):
        top = 23 if (x * 7) % 11 > 2 else 22
        for y in range(top, H):
            put(g, x, y, OCHRE if y == top or y == H - 1 else BARK)
    for x in range(46, 63):
        hump = 5 - abs(x - 54) // 2
        for y in range(22 - hump, 23):
            put(g, x, y, OCHRE if y == 22 - hump else BARK)

    # The fuselage, a long teardrop on its back: the old belly (now on top)
    # Iron, lit Ochre toward the burning tail; the old top (now underneath)
    # in Bark shadow.
    for x in range(10, 56):
        lift = tilt(x)
        tail = max(0, 16 - x) // 2  # thin at the tail
        nose = max(0, x - 46)  # tapers to the nose
        top = 12 + tail + nose // 2
        bottom = 20 - tail - (nose + 1) // 2
        for y in range(top, bottom + 1):
            c = IRON if y < 17 else BARK
            put(g, x, y + lift, c)
        put(g, x, top + lift, OCHRE if x < 28 or (x * 5) % 7 == 0 else IRON)
        put(g, x, bottom + lift, UMBER)
    # The canopy, crushed into the floor: an Umber slot, Iron frame bars.
    for x in range(30, 44):
        put(g, x, 21 + tilt(x), UMBER if x % 4 else IRON)
    # The belly fin, standing up off the hull: swept back toward the tail.
    for i in range(7):
        y = 11 - i
        for x in range(14 + i // 2, 25 - i):
            put(g, x, y + tilt(x), IRON)
        put(g, 14 + i // 2, y + tilt(14), OCHRE)
    # The engine: a nozzle at the tail, an Umber mouth in an Iron ring.
    for y in range(13, 19):
        put(g, 8, y + tilt(8), IRON)
        put(g, 9, y + tilt(9), UMBER if 14 <= y <= 17 else IRON)
    for y in range(14, 18):
        put(g, 7, y + tilt(7), IRON)
    # Torn metal on the floor.
    for x, y in [(2, 21), (3, 21), (4, 22), (59, 15), (60, 15), (61, 16)]:
        put(g, x, y, IRON)
    # The fire's glow round the fin's root under the flame: it flickers.
    glow = [(11, 10), (13, 9), (12, 11), (16, 10)] if flicker else [(12, 10), (14, 9), (10, 11), (15, 11)]
    for x, y in glow:
        put(g, x, y + tilt(x), OCHRE)
    embers = [(6, 5), (21, 2)] if flicker else [(7, 7), (19, 3), (23, 5)]
    for x, y in embers:
        put(g, x, y, OCHRE)
    return g


def main():
    frames = [wren(blank(), False), wren(blank(), True)]
    header = (
        "#! background\n"
        "# The Wren's wreck on Field 1-1's shaft floor, 64x26 (mid layer): the\n"
        "# Wren side-on and on its back, canopy crushed into the spoil, belly fin\n"
        "# up, its burnt Iron shell lit Ochre by the fire at its tail (c3_flame\n"
        "# burns there). Two frames for the fire. The maze chase's 2 -> 3\n"
        "# Transition lands the Hero beside it (#233).\n"
        "# Drawn by scripts/art/c3_wreck_wren.py.\n"
        "# Format: see README.md in this folder.\n"
    )
    body = "\n\n".join("\n".join("".join(r) for r in f) for f in frames)
    (OUT / "c3_wreck_wren.txt").write_text(header + "\n" + body + "\n")


if __name__ == "__main__":
    main()
