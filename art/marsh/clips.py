"""Look at the Marsh bodies' moves.


For every clip asked for, writes into `target/marsh-concepts/moves/`:
`<body>_<clip>.gif`, played at the pace the sheet will be read at, and
`<body>_<clip>.png`, a row of every frame with the one an attack lands on
picked out. A looping clip is shown looping; a one-shot holds its last frame
for a beat.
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
OUT = ROOT / "target" / "marsh-concepts" / "moves"
BODIES = ["f_warden", "d_swordsman", "e_duelist", "b_stiltwalker"]
BG = np.array([22, 42, 38], dtype=np.float64)
MARK = np.array([40, 86, 70], dtype=np.float64)  # behind the frame it lands on


def preview(args):
    bodies = [a for a in args if a in BODIES] or BODIES
    wanted = [a for a in args if a not in BODIES]
    OUT.mkdir(parents=True, exist_ok=True)
    for name in bodies:
        mod = importlib.import_module("." + name, __package__)
        clips = getattr(mod, "CLIPS", None)
        if clips is None:
            print(f"{name}: no clips yet, only an idle")
            continue
        palette.use_cell(mod.CELL)
        for clip, (frames, fps, loops) in clips.items():
            if wanted and clip not in wanted:
                continue
            shots = [
                as_pixels(mod.draw(mod.pose_at(clip, i)).render())
                for i in range(frames)
            ]
            side = mod.CELL
            cells = [
                bloom_over(img, em, np.broadcast_to(BG, (side * 3, side * 3, 3)), 3)
                for img, em in shots
            ]
            save_gif(
                OUT / f"{name}_{clip}.gif",
                cells if loops else cells + [cells[-1]] * 4,
                fps,
            )
            strike = getattr(mod, "STRIKE_FRAMES", {}).get(clip)
            row = []
            for i, (img, em) in enumerate(shots):
                back = MARK if i == strike else BG
                row.append(
                    bloom_over(
                        img, em, np.broadcast_to(back, (side * 2,) * 2 + (3,)), 2
                    )
                )
            Image.fromarray(np.concatenate(row, axis=1)).save(
                OUT / f"{name}_{clip}.png"
            )
            print(f"{OUT / name}_{clip}.gif  ({frames} frames, {fps:g} fps)")
