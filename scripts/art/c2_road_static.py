#!/usr/bin/env python3
"""Draws HEADLONG's Static (#206, docs/cabinets/2-driver.md, The Static)
into assets/sprites/. Everything of the Static is Volt; its cars are Dusk
bodies with Volt veins and a 1 px Foam outline.

- c2_hound (12x20, 4 frames): frames 0-1 the veins pulse as it hunts;
  frames 2-3 it crackles before a lunge, sparks jumping off its flanks.
  Lit from the top left (a Plum rim inside the Foam outline), with Volt
  eye slits and tail lights, and tyres that turn between frames.
- c2_hound_warning (12x8, 2 frames): the Volt chevron that blinks at the
  bottom of the screen in a Hound's lane, pointing up (bright, dim).
- c2_sower (14x28, 4 frames): the Static truck. Frames 0-1 pulse; frame 2
  drops a Spark, its rear hatch blazing; frames 3 and 4 signal a lane
  change with an Orchid indicator on the left and the right. Lit and
  tyred as the Hound is.
- c2_hound_wreck (12x20, 3 frames) and c2_sower_wreck (14x28, 3 frames):
  a Static car wrecked against a rail or smashed while Charged. Frame 0
  overloads (the veins flare Foam, the outline Volt); frame 1 splits
  across the middle with Volt shards flying off and Ember fire in the
  split; frame 2 is the burnt-out hulk, Dusk and Plum under a broken Steel
  outline with no Volt left, so it reads as harmless while it scrolls off;
  frames 3-4 the hulk smouldering, Steel smoke curling up off the split
  and the embers glowing in turn.
- c2_spark (8x8, 6 frames): frames 0-3 crackle on the road, a Dusk
  shadow under them; frames 4-5 fizzle out.
- c2_arc_pylon (8x12, 3 frames): a pylon at the road's edge, at rest, then
  flickering (the warning), then live.
- c2_arc_beam (8x4, 4 frames): a tile of the arc across the road; frames
  0-2 live, frame 3 the faint dotted line while the pylons flicker.
- c2_root_crack (24x24, 2 frames): the cracks across one lane before a Root
  breaks through, dim then glowing.
- c2_root (24x24, 5 frames): frames 0-2 burst up through the asphalt,
  frames 3-4 the standing Root pulsing.
- c2_snarl (24x16, 3 frames): one lane of a Snarl, a writhing tangle; it
  tiles sideways across 1-3 lanes.

    python3 scripts/art/c2_road_static.py

Roles: 1 Dusk, 2 Plum, 3 Steel, 4 Orchid (the Sower's indicator only),
5 Foam, 6 Ember (fire in a wreck only), 7 Volt.
"""

import math
import random

import sys

sys.dont_write_bytecode = True

from c2_road_lib import blank, copy, grid, outline, write

HOUND_MASK = grid("""
............
.....xx.....
....xxxx....
...xxxxxx...
..xxxxxxxx..
..xxxxxxxx..
.xxxxxxxxxx.
.xxxxxxxxxx.
.xxxxxxxxxx.
..xxxxxxxx..
..xxxxxxxx..
..xxxxxxxx..
..xxxxxxxx..
.xxxxxxxxxx.
.xxxxxxxxxx.
.xxxxxxxxxx.
.xxxxxxxxxx.
..xxxxxxxx..
..xxxxxxxx..
............
""")


def veins(body, spine, branches, phase):
    """Volt veins inside a Dusk body: a zigzag spine down the middle and
    branches out toward the flanks on every `branches`-th row, shifted by
    `phase` so successive frames pulse."""
    out = copy(body)
    h, w = len(out), len(out[0])
    for y in range(h):
        x = spine + ((y + phase) // 2) % 2
        if out[y][x] == "1":
            out[y][x] = "7"
        if (y + phase) % branches == 0:
            step = 1 if (y // branches) % 2 else -1
            bx = x + step
            while 0 <= bx < w and out[y][bx] == "1":
                out[y][bx] = "7"
                bx += step
    return out


def lit(mask):
    """A Static car's body from its mask: a Foam outline, a Plum rim inside
    it along the lit top and left, and Dusk elsewhere."""
    body = outline(mask, "1", "5")
    for y, row in enumerate(body):
        for x, c in enumerate(row):
            if c == "1" and ((x > 0 and row[x - 1] == "5") or (y > 0 and body[y - 1][x] == "5")):
                body[y][x] = "2"
    return body


def tyres(frame, spots, roll):
    """Tyres at (x, y) spots outside the body: Dusk with a Plum groove every
    other row; `roll` moves the grooves a row, so the wheels turn."""
    out = copy(frame)
    for x, y in spots:
        assert out[y][x] == ".", (x, y)
        out[y][x] = "2" if (y + roll) % 2 else "1"
    return out


HOUND_TYRES = [(x, y) for x in (0, 11) for y in (6, 7, 8, 13, 14, 15, 16)]


def hound(phase, roll, crackle=False, seed=0):
    """A Hound: veins pulse down its back behind a dark head, its eyes two
    Volt slits angled in, Volt tail lights. Crackling, the veins branch
    tighter, the eyes burn Foam and sparks jump off both flanks."""
    body = lit(HOUND_MASK)
    head = copy(body[:5])
    f = veins(body, 5, 3 if crackle else 4, phase)
    f[:5] = head
    for x, y in ((3, 4), (4, 3), (7, 3), (8, 4)):
        f[y][x] = "7"
    if crackle:
        f[3][4] = f[3][7] = "5"
    f[17][3] = f[17][8] = "7"
    f = tyres(f, HOUND_TYRES, roll)
    if crackle:
        rng = random.Random(seed)
        for _ in range(5):
            y = rng.randrange(3, 19)
            for x in (0, 11):
                if f[y][x] == ".":
                    f[y][x] = "7"
    return f


def hound_frames():
    """0-1 hunting, 2-3 crackling; the tyres turn between each pair."""
    return [hound(0, 0), hound(2, 1), hound(1, 0, True, 1), hound(3, 1, True, 2)]


HOUND_WARNING = grid("""
.....55.....
....5775....
...577775...
..57755775..
.5775..5775.
5775....5775
575......575
.5........5.
""")

SOWER_MASK = grid("""
..............
....xxxxxx....
...xxxxxxxx...
..xxxxxxxxxx..
..xxxxxxxxxx..
..xxxxxxxxxx..
..xxxxxxxxxx..
..xxxxxxxxxx..
...xxxxxxxx...
....xxxxxx....
.xxxxxxxxxxxx.
.xxxxxxxxxxxx.
.xxxxxxxxxxxx.
.xxxxxxxxxxxx.
.xxxxxxxxxxxx.
.xxxxxxxxxxxx.
.xxxxxxxxxxxx.
.xxxxxxxxxxxx.
.xxxxxxxxxxxx.
.xxxxxxxxxxxx.
.xxxxxxxxxxxx.
.xxxxxxxxxxxx.
.xxxxxxxxxxxx.
.xxxxxxxxxxxx.
.xxxxxxxxxxxx.
.xxxxxxxxxxxx.
..xxxxxxxxxx..
..............
""")


SOWER_TYRES = [(x, y) for x in (1, 12) for y in (4, 5, 6)] + [
    (x, y) for x in (0, 13) for y in (11, 12, 13, 14, 20, 21, 22, 23)
]


def sower_frames():
    """0-1 pulsing (the tyres turn between them), 2 dropping a Spark (the
    hatch blazes), 3 and 4 signalling left and right in Orchid."""
    body = lit(SOWER_MASK)
    # The cab's windscreen glows a dim Volt band.
    for x in range(4, 10):
        body[3][x] = "7"
    frames = [tyres(veins(body, 6, 3, p), SOWER_TYRES, p) for p in (0, 1)]
    hatch_rows = range(21, 25)

    def hatch(f, lit):
        f = copy(f)
        for y in hatch_rows:
            for x in range(4, 10):
                edge = y in (21, 24) or x in (4, 9)
                f[y][x] = "7" if edge else ("5" if lit else "1")
        return f

    frames = [hatch(f, False) for f in frames]
    frames.append(hatch(frames[0], True))
    for front, rear in (((2, 3), (1, 25)), ((11, 3), (12, 25))):
        signal = copy(frames[0])
        signal[front[1]][front[0]] = "4"
        signal[rear[1]][rear[0]] = "4"
        frames.append(signal)
    return frames


def wreck_frames(car, split, seed):
    """Three frames of a Static car breaking up, from its first frame `car`.
    `split` is the row it breaks across."""
    rng = random.Random(seed)
    h, w = len(car), len(car[0])

    # 0: overload. Veins flare Foam, the outline turns Volt, sparks fly.
    hot = copy(car)
    for y in range(h):
        for x in range(w):
            c = car[y][x]
            if c == "7":
                hot[y][x] = "5"
            elif c == "5":
                hot[y][x] = "7"
            elif c == "4":
                hot[y][x] = "7"
    for _ in range(6):
        y = rng.randrange(2, h - 2)
        x = rng.choice((0, w - 1))
        if hot[y][x] == ".":
            hot[y][x] = "7"

    # 1: split. The halves pull apart by a row each, fire in the gap,
    # Volt shards thrown out to the sides.
    torn = blank(w, h)
    for y in range(h):
        sy = y - 1 if y <= split else y + 1
        if 0 <= sy < h:
            torn[sy][:] = hot[y][:]
    for y in (split, split + 1):
        torn[y] = ["."] * w
        for x in range(1, w - 1):
            if car[y][x] != "." and rng.random() < 0.85:
                torn[y][x] = "6" if rng.random() < 0.75 else "5"
    for y in range(h):
        for x in range(w):
            if torn[y][x] == "5" and rng.random() < 0.25:
                torn[y][x] = "1"
    for _ in range(8):
        y = rng.randrange(1, h - 1)
        x = rng.choice((0, 1, w - 2, w - 1))
        if torn[y][x] == ".":
            torn[y][x] = "7"

    # 2: the hulk. The body's own shape, burnt: Dusk with Plum scorch,
    # a Steel outline with gaps, a few Ember embers, no Volt.
    hulk = blank(w, h)
    for y in range(h):
        for x in range(w):
            c = car[y][x]
            if c == ".":
                continue
            if c == "5":
                hulk[y][x] = "." if rng.random() < 0.15 else "3"
            else:
                hulk[y][x] = "2" if rng.random() < 0.3 else "1"
    for y in (split, split + 1):
        for x in range(w):
            if hulk[y][x] != "." and rng.random() < 0.5:
                hulk[y][x] = "."
    inside = [(x, y) for y in range(h) for x in range(w) if hulk[y][x] in "12"]
    embers = rng.sample(inside, 3)
    for x, y in embers:
        hulk[y][x] = "6"

    # 3-4: the hulk smouldering (code cycles 2, 3, 4). Steel smoke curls up
    # off the split, and the embers glow and fade in turn.
    smoulder = []
    for k in range(2):
        f = copy(hulk)
        for i, (x, y) in enumerate(embers):
            if (i + k) % 2:
                f[y][x] = "2"
        # Three 2x2 puffs rising from the split, swaying as they go.
        for i in range(3):
            px = w // 2 - 1 + (-1, 1)[(i + k) % 2] * (i % 2 + 1)
            py = split - 1 - 3 * i - 2 * k
            # The lowest puff is whole; higher ones thin out.
            cells = ((0, 0), (1, 0), (0, 1), (1, 1)) if i == 0 else ((0, 0), (1, 0), (0, 1))
            for dx, dy in cells:
                x, y = px + dx, py + dy
                if 0 <= y < h and 0 <= x < w and f[y][x] != "6":
                    f[y][x] = "3"
        smoulder.append(f)
    return [hot, torn, hulk] + smoulder


def shadow(frame):
    """A Dusk shadow a pixel down and right of everything drawn, so it
    sits on the road."""
    out = copy(frame)
    h, w = len(frame), len(frame[0])
    for y in range(h):
        for x in range(w):
            if frame[y][x] != "." and x + 1 < w and y + 1 < h and frame[y + 1][x + 1] == ".":
                out[y + 1][x + 1] = "1"
    return out


def spark_frames():
    """Six jagged rays from a 2x2 Foam core, re-rolled each frame."""
    rng = random.Random(2061)
    frames = []
    for k in range(4):
        f = blank(8, 8)
        for i in range(6):
            ang = i * math.tau / 6 + k * 0.5 + rng.uniform(-0.3, 0.3)
            x, y = 3.5, 3.5
            for _ in range(rng.randint(3, 4)):
                ang += rng.uniform(-0.7, 0.7)
                x += math.cos(ang)
                y += math.sin(ang)
                ix, iy = round(x), round(y)
                if 0 <= ix < 8 and 0 <= iy < 8:
                    f[iy][ix] = "7"
        for x, y in ((3, 2), (4, 5), (2, 4), (5, 3)):
            f[y][x] = "7"
        f[3][3] = f[3][4] = f[4][3] = f[4][4] = "5"
        frames.append(shadow(f))
    frames.append(shadow(grid("""
........
..7..7..
....7...
...57...
..7.....
.....7..
...7....
........
""")))
    frames.append(grid("""
........
........
.....7..
...7....
........
..7.....
........
........
"""))
    return frames


# The pylon's head (rows 0-6) holds the emitter, a ring of Steel round a
# Dusk socket; its mast and footing stand below.
ARC_PYLON = grid("""
..3333..
.311113.
31111113
31111113
.311113.
..3333..
...23...
...23...
...23...
..2333..
.233333.
..2222..
""")
SOCKET = [(x, y) for y in (2, 3) for x in range(2, 6)] + [(3, 1), (4, 1), (3, 4), (4, 4)]


def arc_pylon_frames():
    rest = copy(ARC_PYLON)
    rest[2][3] = rest[3][4] = "7"
    flicker = copy(ARC_PYLON)
    for i, (x, y) in enumerate(SOCKET):
        if i % 2 == 0:
            flicker[y][x] = "7"
    live = copy(ARC_PYLON)
    for x, y in SOCKET:
        live[y][x] = "7"
    live[2][3] = live[2][4] = live[3][3] = live[3][4] = "5"
    for x, y in ((0, 1), (7, 1), (0, 4), (7, 4), (1, 0), (6, 5)):
        live[y][x] = "7"
    return [rest, flicker, live]


def arc_beam_frames():
    frames = []
    for k in range(3):
        f = blank(8, 4)
        for x in range(8):
            y = 1 + ((x + k) // 2 + k) % 2
            f[y][x] = "5"
            other = 1 if y == 2 else 2
            f[other][x] = "7"
            if (x + k) % 3 == 0:
                f[0 if y == 1 else 3][x] = "7"
        frames.append(f)
    frames.append(grid("""
........
........
7..7..7.
........
"""))
    return frames


def crack_paths(seed, w=24, h=24):
    """Branching crack lines across a lane, as a list of pixels."""
    rng = random.Random(seed)
    pixels = []
    for start_y in (7, 16):
        x, y = 0, start_y + rng.randint(-2, 2)
        while x < w:
            pixels.append((x, y))
            x += 1
            y = max(2, min(h - 3, y + rng.choice((-1, 0, 0, 1))))
            if rng.random() < 0.18:
                bx, by, d = x, y, rng.choice((-1, 1))
                for _ in range(rng.randint(2, 4)):
                    by += d
                    bx += rng.choice((0, 1))
                    if 0 <= bx < w and 0 <= by < h:
                        pixels.append((bx, by))
    return pixels


def root_crack_frames():
    pixels = crack_paths(2062)
    dim, lit = blank(24, 24), blank(24, 24)
    for i, (x, y) in enumerate(pixels):
        dim[y][x] = "7" if i % 4 == 0 else "1"
        lit[y][x] = "7"
    for x, y in pixels[::7]:
        lit[y][x] = "5"
    return [dim, lit]


def root_frames():
    rng = random.Random(2063)
    arms = []
    for i in range(6):
        ang = i * math.tau / 6 + rng.uniform(-0.4, 0.4)
        path, x, y = [], 11.5, 11.5
        for _ in range(11):
            ang += rng.uniform(-0.5, 0.5)
            x += math.cos(ang)
            y += math.sin(ang)
            path.append((round(x), round(y)))
        arms.append(path)

    def hole(f, r):
        for y in range(24):
            for x in range(24):
                if (x - 11.5) ** 2 + (y - 11.5) ** 2 <= r * r:
                    f[y][x] = "1"
        # Broken asphalt chunks round the rim.
        for k in range(10):
            a = k * math.tau / 10 + 0.3
            cx, cy = round(11.5 + math.cos(a) * (r + 1)), round(11.5 + math.sin(a) * (r + 1))
            if 0 <= cx < 24 and 0 <= cy < 24:
                f[cy][cx] = "3" if k % 3 == 0 else "2"

    def tendrils(f, length, pulse=None):
        for arm in arms:
            for j, (x, y) in enumerate(arm[:length]):
                if 0 <= x < 24 and 0 <= y < 24:
                    f[y][x] = "5" if pulse is not None and j % 4 == pulse else "7"
                    # Thicker near the base.
                    if j < length // 2 and 0 <= x + 1 < 24:
                        f[y][x + 1] = "7"
        for y in range(10, 14):
            for x in range(10, 14):
                f[y][x] = "7"
        f[11][11] = f[12][12] = "5"

    frames = []
    for r, length in ((4, 3), (6, 7), (7, 11)):
        f = blank(24, 24)
        hole(f, r)
        tendrils(f, length)
        frames.append(f)
    for pulse in (0, 2):
        f = blank(24, 24)
        hole(f, 7)
        tendrils(f, 11, pulse)
        frames.append(f)
    return frames


def snarl_frames():
    w, h = 24, 16
    frames = []
    for k in range(3):
        f = blank(w, h)
        # A Dusk shadow under the tangle, ragged at top and bottom.
        for x in range(w):
            top = 2 + round(math.sin(x * math.tau / 12 + k) * 1.2)
            bot = 13 + round(math.sin(x * math.tau / 8 + 2 * k) * 1.2)
            for y in range(top, bot + 1):
                f[y][x] = "1"
        # Strands: periodic across the tile so lanes join seamlessly.
        strands = [(4, 2, 0.0), (8, 1, 1.7), (11, 3, 3.1), (6, 2, 4.4)]
        for base, amp, ph in strands:
            for x in range(w):
                y = base + round(amp * math.sin(x * math.tau / 24 * 2 + ph + k * 0.9))
                if 0 <= y < h:
                    f[y][x] = "5" if f[y][x] == "7" else "7"
        frames.append(f)
    return frames


def main():
    write(
        "c2_hound",
        """HEADLONG's Hound, 12x20 from above (scripts/art/c2_road_static.py): a Dusk
car with Volt veins, Volt eye slits and a Foam outline, a Plum rim inside
it on the lit top and left. Frames 0-1 pulse as it hunts; frames 2-3
crackle before a lunge, eyes Foam and sparks off its flanks. Its tyres
turn between frames.""",
        hound_frames(),
    )
    write(
        "c2_hound_warning",
        """The Volt chevron that blinks at the bottom of the screen in a Hound's
lane, 12x8, pointing up (scripts/art/c2_road_static.py). Frame 0 bright,
frame 1 dim.""",
        [HOUND_WARNING, [["7" if c == "5" else ("." if c == "7" else c) for c in r] for r in HOUND_WARNING]],
    )
    write(
        "c2_sower",
        """HEADLONG's Sower, 14x28 (scripts/art/c2_road_static.py): a Static truck,
Dusk with Volt veins and a Foam outline, a hatch at the rear. Frames 0-1
pulse; frame 2 drops a Spark (the hatch blazes); frames 3 and 4 signal a
lane change, Orchid on the left and the right. A Plum rim inside the
outline lights it from the top left, and its tyres turn.""",
        sower_frames(),
    )
    write(
        "c2_hound_wreck",
        """A Hound wrecked, 12x20 (scripts/art/c2_road_static.py). Frame 0 overloads
(veins Foam, outline Volt); frame 1 splits across the middle, Ember fire in
the gap and Volt shards flying; frame 2 the burnt-out hulk, Dusk and Plum
under a broken Steel outline, no Volt left; frames 3-4 it smoulders, Steel
smoke curling off the split.""",
        wreck_frames(hound_frames()[0], 9, 2071),
    )
    write(
        "c2_sower_wreck",
        """A Sower wrecked, 14x28 (scripts/art/c2_road_static.py). Frame 0 overloads
(veins Foam, outline Volt); frame 1 splits behind the cab, Ember fire in
the gap and Volt shards flying; frame 2 the burnt-out hulk, Dusk and Plum
under a broken Steel outline, no Volt left; frames 3-4 it smoulders, Steel
smoke curling off the split.""",
        wreck_frames(sower_frames()[0], 12, 2072),
    )
    write(
        "c2_spark",
        """HEADLONG's Spark, 8x8 (scripts/art/c2_road_static.py): a crackle of Volt
round a Foam core. Frames 0-3 crackle; frames 4-5 fizzle out.""",
        spark_frames(),
    )
    write(
        "c2_arc_pylon",
        """An Arc's pylon at the road's edge, 8x12 (scripts/art/c2_road_static.py):
a Steel ring round the emitter's socket on a mast. Frame 0 at rest (two
Volt pixels in the Dusk socket), frame 1 flickering (the warning), frame 2
live, the socket blazing Foam and Volt.""",
        arc_pylon_frames(),
    )
    write(
        "c2_arc_beam",
        """One 8x4 tile of an Arc across the road (scripts/art/c2_road_static.py),
tiled from pylon to pylon. Frames 0-2 live, a Foam core in Volt; frame 3
the faint dotted line while the pylons flicker.""",
        arc_beam_frames(),
    )
    write(
        "c2_root_crack",
        """The cracks across one lane before a Root breaks through, 24x24
(scripts/art/c2_road_static.py). Frame 0 dim, frame 1 glowing Volt.""",
        root_crack_frames(),
    )
    write(
        "c2_root",
        """HEADLONG's Root, 24x24 (scripts/art/c2_road_static.py): Volt tendrils in a
hole of broken asphalt. Frames 0-2 burst up; frames 3-4 the standing Root
pulsing Foam along its arms.""",
        root_frames(),
    )
    write(
        "c2_snarl",
        """One lane of a Snarl, 24x16 (scripts/art/c2_road_static.py): Volt strands
over a Dusk shadow, three writhing frames. It tiles sideways, one tile a
lane, across 1-3 lanes.""",
        snarl_frames(),
    )


if __name__ == "__main__":
    main()
