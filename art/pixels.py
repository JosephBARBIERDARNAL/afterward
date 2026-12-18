"""Pixel arrays and per-family geometry for authored procedural parts.

Rendering, materials, lighting and shape rasterization belong to tinyworld.
Each family owns a Space so importing another palette cannot resize its art.
"""

from __future__ import annotations

from pathlib import Path

import numpy as np

from tinyworld import Canvas, Frame, Style


class Space:
    def __init__(self, width=128, height=128):
        self.resize(width, height)

    def resize(self, width, height, ground=None):
        size = (width, height)
        ground = height - 0.5 if ground is None else ground
        if getattr(self, "size", None) == size and self.ground == ground:
            return
        self.size = size
        self.width, self.height = self.size
        self.ground = ground
        self.geometry = Canvas(self.size).geometry
        light = np.array(Style().light)
        self.light = light / np.linalg.norm(light)


def as_pixels(frame: Frame):
    """Expose a rendered frame to the game's NumPy postprocessing passes."""
    return frame.rgba, frame.emissive


def shift(array, dx, dy, fill):
    """Translate an image or mask without wrapping at the cell's edges."""
    height, width = array.shape[:2]
    result = np.full_like(array, fill)
    if abs(dx) >= width or abs(dy) >= height:
        return result
    result[max(0, dy) : height + min(0, dy), max(0, dx) : width + min(0, dx)] = array[
        max(0, -dy) : height + min(0, -dy), max(0, -dx) : width + min(0, -dx)
    ]
    return result


PREVIEWS = Path(__file__).resolve().parents[1] / "target/art-previews"


def save_preview(image, name: str) -> Path:
    """Saves `image`, a PIL image to look at rather than load, as
    `target/art-previews/<name>.png`."""
    PREVIEWS.mkdir(parents=True, exist_ok=True)
    path = PREVIEWS / f"{name}.png"
    image.save(path, optimize=True)
    return path
