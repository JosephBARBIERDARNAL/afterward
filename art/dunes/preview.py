"""Render a Glass Dunes design's idle into target/dunes-concepts/.

`preview("a_burrower")` writes `<name>.gif` (4x, on the chapter's pale sand,
with bloom on emissive pixels) and `<name>_still.png`, and returns the GIF
path. It prints the drawn height against the design's `HEIGHT_H`.

A design module provides TITLE, HEIGHT_H, CELL, CLIPS (at least "idle":
(frames, fps, loops)), `pose_at(clip, i)` and `draw(pose)` -> tinyworld Canvas.
"""

from __future__ import annotations

import importlib
from pathlib import Path

import numpy as np
from PIL import Image

from art.hero.render import bloom_over, save_gif
from art.pixels import as_pixels

from . import palette
from .palette import PREVIEW_BG, PX_PER_H

ROOT = Path(__file__).resolve().parents[2]
OUT = ROOT / "target" / "dunes-concepts"
BG = np.array(PREVIEW_BG, dtype=np.float64)


def frames_of(name: str, clip: str = "idle"):
    mod = importlib.import_module("art.dunes." + name)
    palette.use_cell(mod.CELL)
    count = mod.CLIPS[clip][0]
    return mod, [
        as_pixels(mod.draw(mod.pose_at(clip, i)).render()) for i in range(count)
    ]


def preview(name: str, clip: str = "idle", scale: int = 4) -> Path:
    mod, frames = frames_of(name, clip)
    side = mod.CELL
    seen = np.zeros((side, side), dtype=bool)
    for img, _ in frames:
        seen |= img[..., 3] > 0
    ys, xs = np.nonzero(seen)
    y0, y1 = max(0, ys.min() - 4), min(side, ys.max() + 5)
    x0, x1 = max(0, xs.min() - 4), min(side, xs.max() + 5)

    def over(img, em, k):
        h, w = img.shape[:2]
        return bloom_over(img, em, np.broadcast_to(BG, (h * k, w * k, 3)), k)

    cut = [(i[y0:y1, x0:x1], e[y0:y1, x0:x1]) for i, e in frames]
    OUT.mkdir(parents=True, exist_ok=True)
    gif = OUT / f"{name}{'' if clip == 'idle' else '_' + clip}.gif"
    save_gif(gif, [over(i, e, scale) for i, e in cut], mod.CLIPS[clip][1])
    Image.fromarray(over(*cut[0], scale + 1)).save(OUT / f"{name}_still.png")
    drawn = (ys.max() + 1 - ys.min()) / PX_PER_H
    print(f"{gif}  ({mod.TITLE}: declared {mod.HEIGHT_H:.2f} H, drawn {drawn:.2f} H)")
    return gif
