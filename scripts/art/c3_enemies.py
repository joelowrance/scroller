#!/usr/bin/env python3
"""Draws UNDERFIELD's enemies (#173): c3_creep, c3_seeper, c3_auger and
c3_sleeper in assets/sprites/, 14x14, facing right.

Each awake enemy has a shaded hull (a Foam glint on its lit top, Bark
dithered along its underside), a two-frame idle for when it stands still
(the eye looks round; the Seeper's bead swells; the Auger's drill turns
slowly), a four-frame crawl (the legs step and the body bobs up a pixel
mid-stride) and a stunned frame (the eye shut to a Foam cross). Frame
layouts are in docs/cabinets/retired/3-tunneler.md, "Sprites".

    python3 scripts/art/c3_enemies.py

Roles: 2 Bark, 3 Ochre, 5 Foam, 7 Ice, 8 Iron.
"""

from pathlib import Path

SIZE = 14
OUT = Path(__file__).resolve().parents[2] / "assets" / "sprites"


def canvas():
    return [["."] * SIZE for _ in range(SIZE)]


def paste(g, rows, top, left=0):
    for y, row in enumerate(rows):
        for x, c in enumerate(row):
            if c != "." and 0 <= top + y < SIZE and 0 <= left + x < SIZE:
                g[top + y][left + x] = c


def shade(rows, glints):
    """A Foam glint at each of `glints` (x, y within `rows`), and Bark
    dithered along the hull row just above the Bark underside."""
    rows = [list(r) for r in rows]
    for x, y in glints:
        rows[y][x] = "5"
    for y in range(1, len(rows)):
        if "2" in rows[y] and "3" not in rows[y]:
            above = rows[y - 1]
            for x, c in enumerate(above):
                if c == "3" and x % 2 == 0:
                    above[x] = "2"
            break
    return ["".join(r) for r in rows]


def put_all(g, pixels, c):
    for x, y in pixels:
        g[y][x] = c


def cross(centre):
    x, y = centre
    return [(x - 1, y - 1), (x + 1, y - 1), (x, y), (x - 1, y + 1), (x + 1, y + 1)]


def text(g):
    return "\n".join("".join(r) for r in g)


def crawler(body, top, legs, extra=None):
    """The frames of a walking enemy: idle 0-1, crawl 2-5, then stunned.

    `body` rows sit at `top`; legs hang from the row under them. `legs` is
    (A, B), two leg rows. `extra(g, phase, bobbed)` draws per-frame details
    (eyes, beads, flutes); phase is "idle0", "idle1", "crawl0".."crawl3" or
    "stunned".
    """
    frames = []
    ground = top + len(body)

    def frame(phase, leg, bob):
        g = canvas()
        paste(g, body, top - bob)
        paste(g, [leg], ground)
        if bob:
            # Mid-stride the body rises and the legs reach down to the floor.
            paste(g, [leg], ground - 1)
        if extra:
            extra(g, phase, bob)
        return g

    frames.append(frame("idle0", legs[0], 0))
    frames.append(frame("idle1", legs[0], 0))
    for i, (leg, bob) in enumerate([(legs[0], 0), (legs[0], 1), (legs[1], 0), (legs[1], 1)]):
        frames.append(frame(f"crawl{i}", leg, bob))
    frames.append(frame("stunned", legs[0], 0))
    return frames


# ---------------------------------------------------------------- Creep

CREEP_BODY = shade(
    [
        ".........5555.",
        "...5555.533335",
        "..533335333..5",
        ".5333335333..5",
        ".5333335333335",
        ".5222225222225",
        "..55555.55555.",
    ],
    glints=[(4, 2), (10, 1)],
)
CREEP_TOP = 4


def creep_extra(g, phase, bob):
    y = CREEP_TOP + 2 - bob
    if phase == "stunned":
        put_all(g, [(11, y), (12, y), (11, y + 1), (12, y + 1)], "3")
        put_all(g, cross((11, y + 1)), "5")
        return
    # The eye: two Ice columns at the front; idle1 looks back a pixel.
    x = 10 if phase == "idle1" else 11
    put_all(g, [(11, y), (12, y), (11, y + 1), (12, y + 1)], "3")
    put_all(g, [(x, y), (x + 1, y), (x, y + 1), (x + 1, y + 1)], "7")


def creep():
    return crawler(
        CREEP_BODY,
        CREEP_TOP,
        ("..5.5.5.5..5..", "...5.5.5..5.5."),
        creep_extra,
    )


# ---------------------------------------------------------------- Seeper

SEEPER_BODY = shade(
    [
        ".....55555....",
        "....5333335...",
        "...53333333...",
        "..55333333....",
        "..55333333335.",
        "...5333333335.",
        "...5222222225.",
        "....55555555..",
    ],
    glints=[(5, 1), (6, 2)],
)
SEEPER_TOP = 3


def seeper_extra(g, phase, bob):
    top = SEEPER_TOP - bob
    # The front of the dome, where the eye sits.
    g[top + 2][10] = "5"
    g[top + 3][10] = "3"
    g[top + 3][11] = "5"
    if phase == "stunned":
        put_all(g, [(9, top + 2), (10, top + 3)], "3")
        put_all(g, cross((10, top + 3)), "5")
        g[top + 3][11] = "5"
        return
    put_all(g, [(9, top + 2), (9, top + 3), (10, top + 3)], "7")
    # The bead at the nozzle (the tail, left): it swells while idle.
    g[top + 4][1] = "7"
    if phase == "idle1":
        g[top + 5][1] = "7"
        g[top + 5][0] = "7"
    elif phase in ("crawl1", "crawl3"):
        g[top + 5][1] = "7"


def seeper():
    frames = crawler(
        SEEPER_BODY,
        SEEPER_TOP,
        ("....5.5..5.5..", ".....5.55.5..."),
        seeper_extra,
    )
    # The drip: the bead falls free of the nozzle (shown as it leaves a
    # puddle), between the crawl and the stunned frame.
    drip = [row[:] for row in frames[2]]
    drip[SEEPER_TOP + 4][1] = "."
    drip[SEEPER_TOP + 8][1] = "7"
    drip[SEEPER_TOP + 9][1] = "7"
    drip[SEEPER_TOP + 9][2] = "7"
    frames.insert(6, drip)
    return frames


# ---------------------------------------------------------------- Auger

# The body in the drill's two turns (its Bark flutes move round), and with
# the eye shut for the stunned frame.
AUGER_TURNS = [
    shade(
        [
            "...55555......",
            "..5333335.....",
            ".533333758....",
            ".5333337788...",
            ".53333333288..",
            ".533333382888.",
            ".5222222888...",
            "..555555588...",
        ],
        glints=[(3, 1), (2, 2)],
    ),
    shade(
        [
            "...55555......",
            "..5333335.....",
            ".533333758....",
            ".5333337828...",
            ".53333333888..",
            ".533333388828.",
            ".5222222828...",
            "..555555588...",
        ],
        glints=[(3, 1), (2, 2)],
    ),
]
AUGER_STUNNED = shade(
    [
        "...55555......",
        "..5333335.....",
        ".533335358....",
        ".5333333588...",
        ".53333353288..",
        ".533333382888.",
        ".5222222888...",
        "..555555588...",
    ],
    glints=[(3, 1), (2, 2)],
)
AUGER_TOP = 3


def auger_extra(g, phase, bob):
    top = AUGER_TOP - bob
    turn = {"idle1": 1, "crawl1": 1, "crawl3": 1}.get(phase, 0)
    body = AUGER_STUNNED if phase == "stunned" else AUGER_TURNS[turn]
    for y in range(len(body)):
        for x in range(SIZE):
            g[top + y][x] = "."
    paste(g, body, top)


def auger():
    return crawler(
        AUGER_TURNS[0],
        AUGER_TOP,
        ("..5.5.5.5.....", "...5.5.5.5...."),
        auger_extra,
    )


# ---------------------------------------------------------------- Sleeper

SLEEPER_LUMP = [
    ".....2222.....",
    "...22333322...",
    "..2333333332..",
    ".233333333332.",
    ".233333333332.",
    ".232323232332.",
    "..2333333332..",
    "...22222222...",
]
SLEEPER_BODY = shade(
    [
        "....5.5.5.....",
        "...5353535....",
        "..5333333355..",
        ".5333333333..5",
        ".5333333333..5",
        ".5333333333335",
        ".5222222222225",
        "..555555555555",
    ],
    glints=[(3, 3)],
)
SLEEPER_TOP = 3


def sleeper_extra(g, phase, bob):
    top = SLEEPER_TOP - bob
    y = top + 3
    if phase == "stunned":
        put_all(g, [(11, y), (12, y), (11, y + 1), (12, y + 1)], "3")
        put_all(g, cross((11, y)), "5")
        g[y - 1][12] = "5"
        return
    x = 10 if phase == "idle1" else 11
    put_all(g, [(11, y), (12, y), (11, y + 1), (12, y + 1)], "3")
    put_all(g, [(x, y), (x + 1, y), (x, y + 1), (x + 1, y + 1), (x + 1, y + 1)], "7")
    g[y][13] = "5"
    g[y + 1][13] = "5"


def sleeper():
    # Asleep: the lump, and the lump breathing (a row taller), both with the
    # Ice eye shut. No Foam: it isn't moving yet.
    asleep = canvas()
    paste(asleep, SLEEPER_LUMP, 4)
    put_all(asleep, [(5, 8), (6, 8), (7, 8)], "7")
    breathing = canvas()
    paste(breathing, SLEEPER_LUMP[:3], 3)
    paste(breathing, SLEEPER_LUMP[2:], 5)
    put_all(breathing, [(5, 8), (6, 8), (7, 8)], "7")
    # The wake: the eye opens wide, with one Foam glint.
    wake = canvas()
    paste(wake, SLEEPER_LUMP, 4)
    put_all(wake, [(6, 6), (7, 6), (8, 6), (5, 7), (6, 7), (8, 7), (9, 7), (5, 8), (6, 8), (7, 8), (8, 8), (9, 8), (6, 9), (7, 9), (8, 9)], "7")
    wake[7][7] = "5"
    awake = crawler(
        SLEEPER_BODY,
        SLEEPER_TOP,
        ("..5.5.5..5.5..", "...5.5.5..5.5."),
        sleeper_extra,
    )
    return [asleep, breathing, wake] + awake


# ---------------------------------------------------------------- output

GENERATED = (
    "# Generated by scripts/art/c3_enemies.py (#173); edit freely by hand,\n"
    "# but rerunning the script overwrites the edits.\n"
    "# Code mirrors it to face left and turns it a quarter for up and down.\n"
    "# Stunned: the stun frame, flashed by code, with c3_stun over it.\n"
    "# Format: see README.md in this folder."
)


def write(name, header, frames):
    for f in frames:
        assert len(f) == SIZE and all(len(r) == SIZE for r in f), name
    body = "\n\n".join(text(f) for f in frames)
    (OUT / f"{name}.txt").write_text(header.strip() + "\n" + GENERATED + "\n\n" + body + "\n")


def main():
    write(
        "c3_creep",
        """# Creep, 14x14: the chaser. A low two-segment crawler, Foam outline,
# Ochre hull with a Foam glint on top and Bark undersides, Ice eye, facing
# right. Frames: 0-1 idle (the eye looks round), 2-5 crawl (the legs step,
# the body bobs mid-stride), 6 stunned (the eye shut to a Foam cross).""",
        creep(),
    )
    write(
        "c3_seeper",
        """# Seeper, 14x14: the route closer. A domed crawler with a drip nozzle at its
# tail, Foam outline, Ochre hull, Ice eye and an Ice bead at the nozzle,
# facing right. Frames: 0-1 idle (the bead swells), 2-5 crawl, 6 drip (the
# bead falls; shown as it leaves a puddle), 7 stunned.""",
        seeper(),
    )
    write(
        "c3_auger",
        """# Auger, 14x14: the power check. A heavy crawler with an armoured Iron drill
# at its front (the side a Jolt only sparks on), Foam outline, Ochre hull,
# Ice eye, facing right. Frames: 0-1 idle (the drill turns slowly), 2-5
# drilling (the Bark flutes turn every frame, the legs step), 6 stunned.""",
        auger(),
    )
    write(
        "c3_sleeper",
        """# Sleeper, 14x14: the ambush (Stage 2). Frames: 0-1 asleep, an Ochre lump
# in the soil with a Bark rim and a closed Ice eye, breathing (no Foam
# outline: it isn't moving yet); 2 the eye open wide, for the 0.8 s wake;
# 3-4 awake and idle, 5-8 crawling like a Creep, with a ridged back so the
# two read apart; 9 stunned.""",
        sleeper(),
    )


if __name__ == "__main__":
    main()
