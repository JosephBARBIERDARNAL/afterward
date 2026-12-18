"""What the art previews share: a GIF writer, and an approximation of the
game's bloom on emissive pixels over the room's dark."""

from __future__ import annotations

from pathlib import Path

import numpy as np
from PIL import Image

BG = np.array([18, 20, 36], dtype=np.float64)


def blur(a: np.ndarray, r: int) -> np.ndarray:
    """A box blur run three times, near enough a gaussian."""
    out = a.astype(np.float64)
    for _ in range(3):
        for axis in (0, 1):
            pad = [(0, 0)] * out.ndim
            pad[axis] = (r + 1, r)
            c = np.cumsum(np.pad(out, pad, mode="constant"), axis=axis)
            hi = np.take(c, range(2 * r + 1, c.shape[axis]), axis=axis)
            lo = np.take(c, range(0, c.shape[axis] - 2 * r - 1), axis=axis)
            out = (hi - lo) / (2 * r + 1)
    return out


def bloom_over(img: np.ndarray, emissive: np.ndarray, bg: np.ndarray, scale: int):
    """The sprite over `bg` (scaled `scale` times), with a glow round its
    emissive pixels."""
    big = img.repeat(scale, 0).repeat(scale, 1).astype(np.float64)
    em = emissive.repeat(scale, 0).repeat(scale, 1)
    a = big[..., 3:4] / 255.0
    out = bg * (1 - a) + big[..., :3] * a
    glow = blur(big[..., :3] * em[..., None], max(2, scale * 2))
    glow2 = blur(big[..., :3] * em[..., None], max(4, scale * 6))
    out = out + glow * 0.9 + glow2 * 0.55
    return np.clip(out, 0, 255).astype(np.uint8)


def save_gif(path: Path, images: list[np.ndarray], fps: float):
    # each frame gets its own octree palette, undithered: a median cut lumps
    # the few pink pixels of the threads with a room's green floor and
    # averages them into yellow
    pil = [
        Image.fromarray(im).quantize(
            colors=255, method=Image.Quantize.FASTOCTREE, dither=Image.Dither.NONE
        )
        for im in images
    ]
    pil[0].save(
        path,
        save_all=True,
        append_images=pil[1:],
        duration=round(1000 / fps),
        loop=0,
        disposal=1,
        optimize=False,
    )
