"""Look at the robots' moves.


For every clip of every robot asked for, writes into
`target/robot-concepts/moves/`: `<robot>_<clip>.gif`, played at the pace the
sheet will be read at, and `<robot>_<clip>.png`, a row of every frame (3x)
with the one an attack lands on marked. A looping clip is shown looping; a
one-shot holds its last frame for a beat. `sheet.png` stacks every grid.
"""

from __future__ import annotations

import importlib
from pathlib import Path

import numpy as np
from PIL import Image

from art.hero.render import bloom_over, save_gif
from art.pixels import as_pixels

from . import palette

ROOT = Path(__file__).resolve().parents[2]
OUT = ROOT / "target" / "robot-concepts" / "moves"
ROBOTS = ["cutter", "riveter", "hauler", "welder"]
BG = np.array([18, 20, 36], dtype=np.float64)
MARK = np.array([110, 40, 60], dtype=np.float64)  # behind the frame it lands on


def render(mod, clip):
    palette.use_cell(mod.CELL)
    return [
        as_pixels(mod.draw(mod.pose_at(clip, i)).render())
        for i in range(mod.CLIPS[clip][0])
    ]


def preview(args):
    robots = [a for a in args if a in ROBOTS] or ROBOTS
    wanted = [a for a in args if a not in ROBOTS]
    OUT.mkdir(parents=True, exist_ok=True)
    rows = []
    for name in robots:
        mod = importlib.import_module("." + name, __package__)
        for clip, (frames, fps, loops) in mod.CLIPS.items():
            if wanted and clip not in wanted:
                continue
            shots = render(mod, clip)
            y0 = 40
            cells = [
                bloom_over(
                    img[y0:],
                    em[y0:],
                    np.broadcast_to(BG, ((mod.CELL - y0) * 3, mod.CELL * 3, 3)),
                    3,
                )
                for img, em in shots
            ]
            save_gif(
                OUT / f"{name}_{clip}.gif",
                cells if loops else cells + [cells[-1]] * 6,
                fps,
            )
            strike = mod.STRIKE_FRAMES.get(clip)
            grid = []
            for i, (img, em) in enumerate(shots):
                bg = MARK if i == strike else BG
                grid.append(
                    bloom_over(
                        img[y0:],
                        em[y0:],
                        np.broadcast_to(bg, ((mod.CELL - y0) * 2, mod.CELL * 2, 3)),
                        2,
                    )
                )
            row = np.concatenate(grid, axis=1)
            Image.fromarray(row).save(OUT / f"{name}_{clip}.png")
            rows.append(row)
            print(f"{OUT / name}_{clip}.gif  ({frames} frames, {fps:g} fps)")
    if len(rows) > 1:
        width = max(r.shape[1] for r in rows)
        sheet = np.concatenate(
            [
                np.pad(r, ((0, 0), (0, width - r.shape[1]), (0, 0)), constant_values=12)
                for r in rows
            ]
        )
        Image.fromarray(sheet).save(OUT / "sheet.png")
        print(OUT / "sheet.png")
