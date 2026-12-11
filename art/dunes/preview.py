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


def reel(name: str, scale: int = 3) -> Path:
    """Every clip of a design, one after another, in one GIF with its name
    written over it: loops play twice, one-shots hold their last frame."""
    from PIL import ImageDraw

    mod = importlib.import_module("art.dunes." + name)
    clips = {clip: frames_of(name, clip)[1] for clip in mod.CLIPS}
    side = mod.CELL
    seen = np.zeros((side, side), dtype=bool)
    for frames in clips.values():
        for img, _ in frames:
            seen |= img[..., 3] > 0
    ys, xs = np.nonzero(seen)
    y0, y1 = max(0, ys.min() - 4), min(side, ys.max() + 5)
    x0, x1 = max(0, xs.min() - 4), min(side, xs.max() + 5)
    images, durations = [], []
    for clip, frames in clips.items():
        count, fps, loops = mod.CLIPS[clip]
        step = round(1000 / fps)
        order = list(range(count)) * (2 if loops else 1)
        for n, k in enumerate(order):
            img, em = frames[k]
            img, em = img[y0:y1, x0:x1], em[y0:y1, x0:x1]
            h, w = img.shape[:2]
            out = bloom_over(
                img, em, np.broadcast_to(BG, (h * scale, w * scale, 3)), scale
            )
            pic = Image.fromarray(np.ascontiguousarray(out, dtype=np.uint8))
            ImageDraw.Draw(pic).text((6, 4), clip, fill=(40, 26, 14))
            images.append(pic)
            last = not loops and n == len(order) - 1
            durations.append(step + (600 if last else 0))
    pal = [
        im.quantize(
            colors=255, method=Image.Quantize.FASTOCTREE, dither=Image.Dither.NONE
        )
        for im in images
    ]
    OUT.mkdir(parents=True, exist_ok=True)
    path = OUT / f"{name}_reel.gif"
    pal[0].save(path, save_all=True, append_images=pal[1:], duration=durations, loop=0)
    print(path)
    return path
