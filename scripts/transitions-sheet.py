#!/usr/bin/env python3
"""Lays the stills from tests/web/transitions.mjs out as slow sheets: for each
Transition, the still nearest every STEP seconds of game time, six to a row,
each labelled with its time. Writes <out>/1to2.png, 2to3.png and 3to4.png.

Usage: scripts/transitions-sheet.py <out> [step seconds, default 0.25]
"""
import sys
from pathlib import Path

from PIL import Image, ImageDraw

out = Path(sys.argv[1])
step = float(sys.argv[2]) if len(sys.argv) > 2 else 0.25
COLUMNS, W, H, LABEL = 6, 320, 240, 12
for name in ["1to2", "2to3", "3to4"]:
    stills = {int(p.stem.split("-")[1]) / 1000: p for p in (out / "stills").glob(f"{name}-*.png")}
    if not stills:
        continue
    picked, t = [], 0.0
    while t <= max(stills) + step / 2:
        best = min(stills, key=lambda s: abs(s - t))
        if not picked or picked[-1] != best:
            picked.append(best)
        t += step
    rows = (len(picked) + COLUMNS - 1) // COLUMNS
    sheet = Image.new("RGB", (COLUMNS * W, rows * (H + LABEL)), (24, 24, 24))
    draw = ImageDraw.Draw(sheet)
    for i, time in enumerate(picked):
        x, y = (i % COLUMNS) * W, (i // COLUMNS) * (H + LABEL)
        still = Image.open(stills[time]).convert("RGB").resize((W, H), Image.NEAREST)
        sheet.paste(still, (x, y + LABEL))
        draw.text((x + 2, y), f"{name}  t={time:.2f}s", fill=(255, 255, 0))
    sheet.save(out / f"{name}.png")
    print(out / f"{name}.png")
