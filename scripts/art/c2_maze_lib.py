"""Shared helpers for the maze chase's art scripts (scripts/art/c2_maze_*.py,
#233 slice F1, docs/cabinets/2-maze.md, "Art").

Not a script itself: the c2_maze_* scripts import it. A grid is a list of
rows of characters, '.' transparent and '1'-'8' the palette roles (see
assets/sprites/README.md). In Cabinet 2's palette those are:

    1 Dusk   2 Plum   3 Steel   4 Orchid   5 Foam   6 Ember   7 Volt   8 Clay

Everything is seeded, so running a script again writes the same files.
"""

from pathlib import Path

SPRITES = Path(__file__).resolve().parents[2] / "assets" / "sprites"

DUSK, PLUM, STEEL, ORCHID, FOAM, EMBER, VOLT, CLAY = "12345678"

# Facings in the order every sheet uses: north, east, south, west. The same
# order as the autotile mask bits (N=1, E=2, S=4, W=8).
FACINGS = ("N", "E", "S", "W")


def grid(text):
    """A grid from a multi-line string, ignoring blank lines at either end."""
    rows = [list(l) for l in text.strip("\n").splitlines()]
    width = len(rows[0])
    for row in rows:
        assert len(row) == width, f"ragged row {''.join(row)!r}"
    return rows


def blank(w, h, fill="."):
    return [[fill] * w for _ in range(h)]


def copy(g):
    return [row[:] for row in g]


def mirror(g):
    """Flipped left to right."""
    return [row[::-1] for row in g]


def flip(g):
    """Flipped top to bottom."""
    return [row[:] for row in g[::-1]]


def rotate(g):
    """Turned a quarter clockwise: a sprite facing north now faces east."""
    h, w = len(g), len(g[0])
    return [[g[h - 1 - x][y] for x in range(h)] for y in range(w)]


def facing(g, f):
    """A north-facing grid turned to face `f` (one of FACINGS)."""
    for _ in range(FACINGS.index(f)):
        g = rotate(g)
    return g


def put(g, x, y, c):
    if 0 <= y < len(g) and 0 <= x < len(g[0]):
        g[y][x] = c


def recolour(g, mapping):
    return [[mapping.get(c, c) for c in row] for row in g]


def overlay(base, top):
    """`top` drawn over `base`: its transparent pixels let `base` show."""
    return [[t if t != "." else b for b, t in zip(br, tr)] for br, tr in zip(base, top)]


def shift(g, dx, dy):
    """Moved by (dx, dy), filling with transparency."""
    h, w = len(g), len(g[0])
    out = blank(w, h)
    for y in range(h):
        for x in range(w):
            if 0 <= x - dx < w and 0 <= y - dy < h:
                out[y][x] = g[y - dy][x - dx]
    return out


def outline(g, colour, inside=None):
    """Adds a 1 px outline round every opaque pixel. Pixels of `inside`
    (default: anything opaque) are not overwritten."""
    h, w = len(g), len(g[0])
    out = copy(g)
    for y in range(h):
        for x in range(w):
            if g[y][x] != ".":
                continue
            for dx, dy in ((1, 0), (-1, 0), (0, 1), (0, -1)):
                nx, ny = x + dx, y + dy
                if 0 <= nx < w and 0 <= ny < h and g[ny][nx] != ".":
                    out[y][x] = colour
                    break
    return out


def write(name, header, frames, background=False):
    """Writes assets/sprites/<name>.txt: the header as comments, then the
    frames separated by blank lines."""
    sizes = {(len(f[0]), len(f)) for f in frames}
    assert len(sizes) == 1, f"{name}: frames differ in size {sizes}"
    lines = []
    if background:
        lines.append("#! background")
    lines += ["# " + l if l else "#" for l in header.strip("\n").splitlines()]
    lines.append("# Format: see README.md in this folder.")
    body = "\n\n".join("\n".join("".join(r) for r in f) for f in frames)
    (SPRITES / f"{name}.txt").write_text("\n".join(lines) + "\n\n" + body + "\n")
