"""Paint the Bloom's scenery twice at once, as ash and alive.

Every stroke of a `Pair` lands on the same pixels of both sheets, each in its
own colour, so the ash and the living ground line up pixel for pixel and the
game can swap one for the other a pixel at a time. A stroke given only an alive
colour paints what the ash lacks (a shoot, a moss cap) and leaves the ash as it
was. Sheets wrap on both axes, so a texture drawn across its edge tiles.
"""

from __future__ import annotations

from pathlib import Path

import numpy as np
from PIL import Image, ImageColor


def rgba(colour):
    if colour is None:
        return None
    if isinstance(colour, tuple):
        return (*colour[:3], colour[3] if len(colour) > 3 else 255)
    return (*ImageColor.getrgb(colour)[:3], 255)


class Pair:
    """An ash sheet and an alive sheet of one size, drawn together."""

    def __init__(self, width, height, ash=None, alive=None, wrap=True):
        self.width, self.height, self.wrap = width, height, wrap
        self.ash = np.zeros((height, width, 4), dtype=np.uint8)
        self.alive = np.zeros((height, width, 4), dtype=np.uint8)
        if ash is not None:
            self.ash[:] = rgba(ash)
            self.alive[:] = rgba(alive if alive is not None else ash)

    def _at(self, x, y):
        x, y = int(x), int(y)
        if self.wrap:
            return x % self.width, y % self.height
        if 0 <= x < self.width and 0 <= y < self.height:
            return x, y
        return None

    def dot(self, x, y, ash, alive=None):
        """`ash` may be None to paint the alive sheet alone; `alive` None
        paints both alike."""
        at = self._at(x, y)
        if at is None:
            return
        x, y = at
        if ash is not None:
            self.ash[y, x] = rgba(ash)
            self.alive[y, x] = rgba(alive if alive is not None else ash)
        elif alive is not None:
            self.alive[y, x] = rgba(alive)

    def alive_dot(self, x, y, colour):
        self.dot(x, y, None, colour)

    def rect(self, x, y, width, height, ash, alive=None):
        for row in range(int(y), int(y + height)):
            for column in range(int(x), int(x + width)):
                self.dot(column, row, ash, alive)

    def fill(self, mask, ash, alive=None):
        """Paint every pixel `mask` (a boolean array of the sheet) is set on."""
        if ash is not None:
            self.ash[mask] = rgba(ash)
            self.alive[mask] = rgba(alive if alive is not None else ash)
        elif alive is not None:
            self.alive[mask] = rgba(alive)

    def clear(self, mask):
        self.ash[mask] = 0
        self.alive[mask] = 0

    def line(self, points, ash, alive=None, width=1):
        """A polyline of whole pixels; `width` thickens it downwards and
        rightwards."""
        for (x0, y0), (x1, y1) in zip(points, points[1:]):
            steps = max(abs(round(x1) - round(x0)), abs(round(y1) - round(y0)), 1)
            for step in range(steps + 1):
                x = round(x0 + (x1 - x0) * step / steps)
                y = round(y0 + (y1 - y0) * step / steps)
                for dx in range(width):
                    for dy in range(width):
                        self.dot(x + dx, y + dy, ash, alive)

    def mirrored(self):
        other = Pair(self.width, self.height, wrap=self.wrap)
        other.ash = self.ash[:, ::-1].copy()
        other.alive = self.alive[:, ::-1].copy()
        return other

    def save(self, path):
        """Write `path` (alive) and its `_ash` twin beside it."""
        path = Path(path)
        path.parent.mkdir(parents=True, exist_ok=True)
        Image.fromarray(self.alive).save(path, optimize=True)
        Image.fromarray(self.ash).save(
            path.with_name(path.stem + "_ash" + path.suffix), optimize=True
        )


def noise(width, height, cells, seed, octaves=3):
    """Value noise in [0, 1] that wraps on both axes: `cells` lattice cells
    across the width for the first octave, as many as fit down the height."""
    rng = np.random.default_rng(seed)
    total = np.zeros((height, width))
    weight, amplitude = 0.0, 1.0
    for octave in range(octaves):
        nx = max(1, cells * 2**octave)
        ny = max(1, round(nx * height / width))
        lattice = rng.random((ny, nx))
        fx = np.arange(width) * nx / width
        fy = np.arange(height) * ny / height
        x0, y0 = np.floor(fx).astype(int), np.floor(fy).astype(int)
        tx, ty = fx - x0, fy - y0
        tx, ty = tx * tx * (3 - 2 * tx), ty * ty * (3 - 2 * ty)
        x1, y1 = (x0 + 1) % nx, (y0 + 1) % ny
        x0, y0 = x0 % nx, y0 % ny
        top = lattice[y0][:, x0] * (1 - tx) + lattice[y0][:, x1] * tx
        bottom = lattice[y1][:, x0] * (1 - tx) + lattice[y1][:, x1] * tx
        total += amplitude * (top * (1 - ty[:, None]) + bottom * ty[:, None])
        weight += amplitude
        amplitude *= 0.5
    return total / weight


def cracks(width, height, cell, seed, jitter=0.85, warp=0.0):
    """Mud cracks: the edges of a wrapped Voronoi of about `cell` pixels.
    Returns the distance gap between the two nearest seeds per pixel, which is
    small along an edge."""
    rng = np.random.default_rng(seed)
    nx, ny = max(1, width // cell), max(1, height // cell)
    offsets = rng.random((ny, nx, 2)) * jitter + (1 - jitter) / 2
    ys, xs = np.mgrid[0:height, 0:width].astype(float)
    if warp:
        xs = (
            xs
            + (noise(width, height, max(1, width // cell * 2), seed + 1) - 0.5) * warp
        )
        ys = (
            ys
            + (noise(width, height, max(1, width // cell * 2), seed + 2) - 0.5) * warp
        )
    cx, cy = xs * nx / width, ys * ny / height
    ix, iy = np.floor(cx).astype(int), np.floor(cy).astype(int)
    first = np.full((height, width), 1e9)
    second = np.full((height, width), 1e9)
    for dy in (-1, 0, 1):
        for dx in (-1, 0, 1):
            jx, jy = ix + dx, iy + dy
            ox = offsets[jy % ny, jx % nx]
            px = (jx + ox[..., 0]) * width / nx
            py = (jy + ox[..., 1]) * height / ny
            d = np.hypot(px - xs, py - ys)
            second = np.where(d < first, first, np.minimum(second, d))
            first = np.minimum(first, d)
    return second - first


def dither(value, x, y):
    """Bayer 4x4 threshold for a pixel, in [0, 1)."""
    bayer = np.array([[0, 8, 2, 10], [12, 4, 14, 6], [3, 11, 1, 9], [15, 7, 13, 5]])
    return (bayer[np.asarray(y) % 4, np.asarray(x) % 4] + 0.5) / 16 < value
