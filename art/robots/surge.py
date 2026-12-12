"""The Welder's surge: the charge it earths into the deck comes up out of the
floor where its lamp is aimed.

One sheet, as wide as the patch and standing on the floor (the bottom row).
The frames before `RISE_FRAME` are the warning: a seam opens along the floor
and brightens, prongs of charge pricking up out of it, so the patch reads
from across the room. From `RISE_FRAME` on, bolts tear up out of the seam to
the patch's full height, hold crackling, then sink back into the floor.
Written by `art.assets.export_robots()`.
"""

from __future__ import annotations

import math
from pathlib import Path

import numpy as np
from PIL import Image

from tinyworld import Canvas, Material, Style

from . import palette

# 128 x 64 px: drawn over a 2.6 H patch, it stands 1.3 H tall.
WIDTH, HEIGHT = 128, 64
FRAMES = 16
RISE_FRAME = 8
FPS = 16.0
BOLTS = 7

SEAM = Material(["#1f3a8a", "#4f8cf0"], emissive=True)
SEAM_HOT = Material(["#4f8cf0", "#ffef9a"], emissive=True)
# The warning's last frames turn the robots' wind-up red.
SEAM_WARN = Material(["#b81e1e", "#ff3a2a"], emissive=True)


def _bolt(canvas, x, top, seed, width):
    """A jagged bolt from the floor up to `top`, a blue halo round a pale
    core."""
    rng = np.random.default_rng(seed)
    floor = HEIGHT - 1.0
    steps = max(2, int((floor - top) / 6))
    points = [(x, floor)]
    for i in range(1, steps + 1):
        y = floor - (floor - top) * i / steps
        points.append((x + rng.uniform(-4.0, 4.0) * (i < steps), y))
    for a, b in zip(points, points[1:]):
        canvas.capsule(a, b, width + 1.8, palette.ARC_HALO, group="halo")
    for a, b in zip(points, points[1:]):
        canvas.capsule(
            a, b, max(0.8, width * 0.7), palette.ARC, group="core", outline=False
        )
    # A fork off the upper half now and then.
    if len(points) > 3 and rng.random() < 0.6:
        a = points[len(points) // 2]
        side = rng.choice([-1.0, 1.0])
        b = (a[0] + side * rng.uniform(5.0, 9.0), a[1] - rng.uniform(4.0, 8.0))
        canvas.capsule(a, b, 1.0, palette.ARC_HALO, group="fork", outline=False)


def frame(i: int) -> np.ndarray:
    canvas = Canvas(
        size=(WIDTH, HEIGHT),
        style=Style(rim=palette.RIM, rim_strength=0.0, outline=palette.OUTLINE),
    )
    floor = HEIGHT - 2.0
    xs = [WIDTH * (j + 0.5) / BOLTS for j in range(BOLTS)]
    if i < RISE_FRAME:
        # The warning: a seam along the floor, opening and brightening, the
        # prongs rising out of it a little more every frame.
        k = (i + 1) / RISE_FRAME
        half = WIDTH / 2.0 * (0.55 + 0.45 * k)
        seam = SEAM_WARN if k > 0.5 else SEAM
        canvas.capsule(
            (WIDTH / 2.0 - half + 3, floor - 1),
            (WIDTH / 2.0 + half - 3, floor - 1),
            1.5 + 1.5 * k,
            seam,
        )
        # The tips of what is coming, pricking up where each bolt will be.
        for j, x in enumerate(xs):
            tip = 3.0 + 10.0 * k * (0.75 + 0.25 * math.sin(i * 1.7 + j * 2.3) ** 2)
            canvas.polygon([(x - 3.5, floor), (x + 3.5, floor), (x, floor - tip)], seam)
        # Sparks crawling over the seam.
        rng = np.random.default_rng(100 + i)
        sparks = [
            (rng.uniform(4, WIDTH - 4), floor - rng.uniform(3.0, 6.0 + 8.0 * k))
            for _ in range(int(6 + 10 * k))
        ]
        canvas.pixels(sparks, palette.SPARK, outline=False)
    else:
        # The surge: up to full height in a frame, held, then sunk back.
        u = (i - RISE_FRAME) / (FRAMES - RISE_FRAME - 1)
        reach = 1.0 if u < 0.6 else max(0.0, 1.0 - (u - 0.6) / 0.4)
        if i == RISE_FRAME:
            reach = 0.85
        canvas.capsule(
            (2.0, floor), (WIDTH - 2.0, floor), 2.2 * max(reach, 0.4), SEAM_HOT
        )
        for j, x in enumerate(xs):
            height = (HEIGHT - 6.0) * (0.78 + 0.22 * ((j * 5 + i) % 3) / 2.0) * reach
            if height > 3.0:
                _bolt(
                    canvas, x, HEIGHT - 1.0 - height, i * 31 + j, 2.0 * max(reach, 0.5)
                )
        if u < 0.25:
            canvas.ellipse(
                (WIDTH / 2.0, floor),
                (WIDTH / 2.0 - 4.0, 3.0),
                palette.FLASH,
                outline=False,
            )
    return canvas.render().rgba


def export(output: Path):
    """`welder_surge.png` in `output` (the game's `effects/robots/`)."""
    output.mkdir(parents=True, exist_ok=True)
    sheet = np.concatenate([frame(i) for i in range(FRAMES)], axis=1)
    Image.fromarray(sheet).save(output / "welder_surge.png")
    print(
        f"welder_surge: {WIDTH}x{HEIGHT}, {FRAMES} frames at {FPS}, rise_frame {RISE_FRAME}"
    )
