"""Shared helpers for HEADLONG's art scripts (scripts/art/c2_road_*.py, #206).

Not a script itself: the c2_road_* scripts import it. Grids are lists of
rows of characters, '.' transparent and '1'-'8' the palette roles (see
assets/sprites/README.md). Everything is seeded, so running a script again
writes the same files.
"""

from pathlib import Path

SPRITES = Path(__file__).resolve().parents[2] / "assets" / "sprites"
BAYER = [[0, 8, 2, 10], [12, 4, 14, 6], [3, 11, 1, 9], [15, 7, 13, 5]]


def dither(x, y, share):
    """True for `share` of the pixels, spread in a 4x4 ordered pattern."""
    return (BAYER[y % 4][x % 4] + 0.5) / 16 < share


def grid(text):
    """A grid from a multi-line string, ignoring blank lines at either end."""
    rows = [list(l) for l in text.strip("\n").splitlines()]
    width = len(rows[0])
    for row in rows:
        assert len(row) == width, f"ragged row {''.join(row)!r}"
    return rows


def blank(w, h):
    return [["."] * w for _ in range(h)]


def copy(g):
    return [row[:] for row in g]


def mirror(g):
    return [row[::-1] for row in g]


def shift_rows(g, rows, dx):
    """Moves the given rows sideways by dx, filling with transparency."""
    out = copy(g)
    w = len(g[0])
    for y in rows:
        out[y] = ["."] * w
        for x, c in enumerate(g[y]):
            if 0 <= x + dx < w:
                out[y][x + dx] = c
            else:
                assert c == ".", f"row {y} would lose a pixel"
    return out


def replace(g, old, new, rows=None):
    out = copy(g)
    for y, row in enumerate(out):
        if rows is not None and y not in rows:
            continue
        out[y] = [new if c == old else c for c in row]
    return out


def outline(mask, inside, edge):
    """Fills a mask ('x' cells): `edge` on cells touching the outside
    (4-neighbours), `inside` elsewhere."""
    h, w = len(mask), len(mask[0])
    out = blank(w, h)
    for y in range(h):
        for x in range(w):
            if mask[y][x] != "x":
                continue
            border = any(
                not (0 <= x + dx < w and 0 <= y + dy < h) or mask[y + dy][x + dx] != "x"
                for dx, dy in ((1, 0), (-1, 0), (0, 1), (0, -1))
            )
            out[y][x] = edge if border else inside
    return out


def write(name, notes, frames, background=False):
    """Writes assets/sprites/<name>.txt: the notes as comments, then the
    frames separated by blank lines."""
    sizes = {(len(f[0]), len(f)) for f in frames}
    assert len(sizes) == 1, f"{name}: frames differ in size {sizes}"
    lines = []
    if background:
        lines.append("#! background")
    lines += ["# " + l if l else "#" for l in notes.strip("\n").splitlines()]
    lines.append("# Format: see README.md in this folder.")
    body = "\n\n".join("\n".join("".join(r) for r in f) for f in frames)
    (SPRITES / f"{name}.txt").write_text("\n".join(lines) + "\n\n" + body + "\n")
