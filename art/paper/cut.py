"""Cut paper: sheets laid over one another, each with its grain, the light on
its cut edge and the shadow it throws on what lies beneath.

Chapter 6's platforms (`theatre.py`) and backdrop (`stage.py`) are built from
it. Tones are greys from 0 to 255. `Stock` turns them into colours: plain
neutral paper, or warm and cool papers with one ink.
"""

from __future__ import annotations

import math
from dataclasses import dataclass
from functools import cache
from pathlib import Path

import numpy as np
from PIL import Image, ImageDraw, ImageFilter

SOURCES = Path(__file__).parent / "sources"
# Shapes are drawn this many times larger, then brought down, for clean cuts.
FINE = 3


@dataclass(frozen=True)
class Stock:
    """What colour a grey, and the ink written on it, come out in."""

    paper: tuple[float, float, float] = (1.0, 1.0, 1.0)
    ink: tuple[float, float, float] = (1.0, 1.0, 1.0)

    def dye(self, grey, inked=0.0):
        """`grey` (an array) in this stock, `inked` of it in the ink."""
        grey = np.asarray(grey, float)[..., None]
        inked = np.asarray(inked, float)
        inked = inked[..., None] if inked.ndim else inked
        tint = np.array(self.paper) * (1 - inked) + np.array(self.ink) * inked
        return np.clip(grey * tint, 0, 255)


NEUTRAL = Stock()
# The papers keep their grey's brightness, so the values stay split; the ink is a
# little deeper.
INK = (0.6, 0.86, 1.28)
WARM = Stock((1.018, 1.0, 0.952), INK)
COOL = Stock((0.98, 1.0, 1.04), INK)


@cache
def fibers():
    """The approved cotton stock's grain, about 0."""
    grain = np.asarray(Image.open(SOURCES / "stock.png").convert("L"), float)
    # What is smooth over a hand's width is light, not grain.
    wide = np.asarray(
        Image.fromarray(grain.astype(np.uint8)).filter(ImageFilter.GaussianBlur(24)),
        float,
    )
    # Finer than the screen shows, it would only weigh the textures down.
    fine = Image.fromarray((grain - wide + 128).round().astype(np.uint8))
    return np.asarray(fine.filter(ImageFilter.GaussianBlur(0.9)), float) - 128


def grain(height, width, at=(0, 0), strength=1.0):
    source = fibers()
    rows = (np.arange(height) + at[0]) % source.shape[0]
    columns = (np.arange(width) + at[1]) % source.shape[1]
    return source[np.ix_(rows, columns)] * strength


def blur(mask, radius):
    """`mask` (0 to 1) softened."""
    image = Image.fromarray((np.clip(mask, 0, 1) * 255).astype(np.uint8))
    return np.asarray(image.filter(ImageFilter.GaussianBlur(radius)), float) / 255


def shifted(mask, x, y):
    """`mask` moved by whole pixels, nothing coming in."""
    out = np.zeros_like(mask)
    h, w = mask.shape
    out[max(0, y) : h + min(0, y), max(0, x) : w + min(0, x)] = mask[
        max(0, -y) : h - max(0, y), max(0, -x) : w - max(0, x)
    ]
    return out


def wander(length, rng, scale, reach):
    """A smooth line about 0, `reach` either way, that joins its own start."""
    count = max(3, round(length / scale))
    knots = rng.uniform(-reach, reach, count)
    at = np.arange(length) / length * count
    left = at.astype(int)
    part = at - left
    part = part * part * (3 - 2 * part)
    return knots[left % count] * (1 - part) + knots[(left + 1) % count] * part


class Pen:
    """Draws into a mask `FINE` times as large."""

    def __init__(self, width, height):
        self.size = (width, height)
        self.image = Image.new("L", (width * FINE, height * FINE))
        self.draw = ImageDraw.Draw(self.image)

    def polygon(self, points, fill=255):
        self.draw.polygon([(x * FINE, y * FINE) for x, y in points], fill=fill)
        return self

    def line(self, points, width=2.0, fill=255):
        self.draw.line(
            [(x * FINE, y * FINE) for x, y in points],
            fill=fill, width=max(1, round(width * FINE)), joint="curve",
        )  # fmt: skip
        return self

    def rect(self, x, y, width, height, fill=255):
        return self.polygon(
            [(x, y), (x + width, y), (x + width, y + height), (x, y + height)], fill
        )

    def ellipse(self, x, y, across, down=None, fill=255):
        down = across if down is None else down
        self.draw.ellipse(
            [(x - across) * FINE, (y - down) * FINE,
             (x + across) * FINE, (y + down) * FINE], fill=fill,
        )  # fmt: skip
        return self

    def mask(self):
        small = self.image.resize(self.size, Image.Resampling.BOX)
        return np.asarray(small, float) / 255


def torn(points, rng, reach=4.0, step=5.0):
    """The outline through `points` as a hand tears it."""
    out = []
    for (ax, ay), (bx, by) in zip(points, points[1:] + points[:1]):
        length = math.hypot(bx - ax, by - ay)
        count = max(1, round(length / step))
        broad = wander(count + 1, rng, 9, reach)
        for index in range(count):
            part = index / count
            off = broad[index] + rng.uniform(-reach, reach) * 0.35
            out.append(
                (
                    ax + (bx - ax) * part - (by - ay) / length * off,
                    ay + (by - ay) * part + (bx - ax) / length * off,
                )
            )
    return out


class Board:
    """A picture built of laid paper. One that `wraps` tiles both ways."""

    def __init__(self, width, height, stock=NEUTRAL, *, wraps=False, seed=0):
        self.width, self.height = width, height
        self.stock, self.wraps = stock, wraps
        self.rgb = np.zeros((height, width, 3))
        self.alpha = np.zeros((height, width))
        self.rng = np.random.default_rng(seed)

    def pen(self):
        return Pen(self.width, self.height)

    def _at(self, x, y, shape):
        """The board's cells under a patch at (x, y), and the patch's own."""
        rows, columns = np.arange(shape[0]) + y, np.arange(shape[1]) + x
        if self.wraps:
            return np.ix_(rows % self.height, columns % self.width), np.ix_(
                np.arange(shape[0]), np.arange(shape[1])
            )
        row = (rows >= 0) & (rows < self.height)
        column = (columns >= 0) & (columns < self.width)
        return np.ix_(rows[row], columns[column]), np.ix_(
            np.flatnonzero(row), np.flatnonzero(column)
        )

    def blend(self, mask, rgb, x=0, y=0):
        """Covers what is under `mask` with `rgb`, as far as it says."""
        cells, own = self._at(x, y, mask.shape)
        mask = mask[own]
        rgb = np.broadcast_to(rgb, (*own[0].shape[:1], own[1].shape[1], 3)) if (
            np.ndim(rgb) < 3
        ) else rgb[own]  # fmt: skip
        under = self.alpha[cells]
        alpha = mask + under * (1 - mask)
        share = np.divide(mask, alpha, out=np.zeros_like(mask), where=alpha > 0)
        self.rgb[cells] += (rgb - self.rgb[cells]) * share[..., None]
        self.alpha[cells] = alpha

    def ink(self, mask, tone, x=0, y=0, strength=1.0, inked=1.0):
        self.blend(
            mask * strength, self.stock.dye(np.full(mask.shape, tone), inked), x, y
        )

    def shadow(self, mask, x=0, y=0, *, drop=(4, 7), soft=6, strength=0.45, tone=30):
        """What `mask` throws on the paper under it, outside itself too."""
        pad = soft * 3 + max(map(abs, drop))
        wide = np.pad(mask, pad)
        cast = blur(shifted(wide, *drop), soft) * strength
        self.blend(
            cast * (1 - wide), self.stock.dye(np.full(wide.shape, tone)), x - pad, y - pad
        )  # fmt: skip

    def lay(
        self, mask, tone, x=0, y=0, *,
        drop=(4, 7), soft=6, strength=0.45, lit=14, low=26, rough=1.0, inked=0.0,
        at=None,
    ):  # fmt: skip
        """Lays a sheet cut to `mask`: its shadow, its face, and its cut edge,
        lit from the upper left. `tone` is a grey or one per pixel. `at` is
        where in the stock its grain is taken from, a random place unless said:
        a sheet drawn again moved keeps its grain by moving `at` back as far."""
        if strength:
            self.shadow(mask, x, y, drop=drop, soft=soft, strength=strength)
        # A sheet running off its board has no cut there.
        wide = np.pad(mask, 2, mode="edge")
        upper = np.clip(wide - shifted(wide, 2, 2), 0, 1)[2:-2, 2:-2]
        under = np.clip(wide - shifted(wide, -2, -2), 0, 1)[2:-2, 2:-2]
        drawn = tuple(int(value) for value in self.rng.integers(0, 1200, 2))
        at = drawn if at is None else at
        face = (
            tone
            + grain(mask.shape[0], mask.shape[1], at, rough)
            + upper * lit
            - under * low
        )
        self.blend(mask, self.stock.dye(face, inked), x, y)

    def image(self):
        out = np.zeros((self.height, self.width, 4), np.uint8)
        # A little coarser than it was drawn: the grain packs far smaller.
        out[..., :3] = np.clip(np.round(self.rgb / 3) * 3, 0, 255)
        out[..., 3] = np.round(np.clip(self.alpha, 0, 1) * 51) * 5
        out[self.alpha < 0.01] = 0
        return Image.fromarray(out)
