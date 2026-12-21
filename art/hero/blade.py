"""The Sword's blade, drawn by the game over a blow as it connects
(`effect_blade_sweep`, `effect_blade_thrust` of `effect_sheets.rs`).

The game stretches each frame over the blow's hitbox, which reaches further
the more dust the hero holds, so the blade is seen as long as it cuts. Both
are drawn facing right, in the threads' colours of the hero's own dust
(`q_rig.cool`): white-hot at the edge, cooling to a violet ember.

- `blade_sweep.png`: 6 frames of 96 by 80, a crescent swept from high
  behind down across the front, then falling apart. Turned upside down, it
  is the rising arc.
- `blade_thrust.png`: 5 frames of 96 by 24, a long blade driven to its
  point, then falling apart.
"""

from __future__ import annotations

import math
from pathlib import Path

import numpy as np
from PIL import Image

from art.pixels import as_pixels
from tinyworld import Canvas, Style

from .q_rig import cool

SWEEP = (96, 80, 6)
THRUST = (96, 24, 5)
STYLE = Style(outline="#030207")


def _frame(size, points):
    """A frame of `size` with each of `points` [((x, y), age)] painted in the
    colour its age cools it to, the coolest first so the hot edge lies on
    top."""
    f = Canvas(size, style=STYLE)
    by_shade: dict[int, list] = {}
    for at, age in points:
        by_shade.setdefault(int(age * 64), []).append(at)
    for shade in sorted(by_shade, reverse=True):
        f.pixels(by_shade[shade], cool(shade / 64), group="blade", outline=False)
    return as_pixels(f.render())[0]


def _dissolving(k, seed):
    """Whether a pixel numbered `k` is still there `seed` frames into falling
    apart: fewer each frame, never the same ones."""
    return (k * 2654435761 + seed * 40503) % 97 > seed * 38


def sweep_frame(i):
    w, h, _ = SWEEP
    cx, cy, rx, ry = 18.0, 44.0, 74.0, 40.0
    start, end = math.radians(115), math.radians(-75)
    head = start + (end - start) * min(1.0, (1 - (1 - min(i, 3) / 3) ** 2))
    span = math.radians(120)
    falling = max(0, i - 3)
    points = []
    k = 0
    steps = 160
    for s in range(steps + 1):
        a = head + span * s / steps  # from the head back along the tail
        if a > start:
            break
        u = 1 - s / steps  # 1 at the head
        width = 1 + 6 * math.sin(math.pi * min(1.0, 0.15 + 0.85 * u)) * u**0.5
        for d in range(int(width) + 1):
            k += 1
            x = cx + (rx - d) * math.cos(a)
            y = cy - (ry - d * ry / rx) * math.sin(a)
            if not (0 <= x < w and 0 <= y < h):
                continue
            if falling and not _dissolving(k, falling):
                continue
            age = (1 - u) * 0.65 + d / max(1.0, width) * 0.3 + falling * 0.15
            points.append(((x, y + falling * 1.5 * (1 - u)), min(0.99, age)))
    return _frame((w, h), points)


def thrust_frame(i):
    w, h, _ = THRUST
    reach = (0.45, 1.0, 1.0, 1.0, 1.0)[i]
    falling = max(0, i - 2)
    tip = 2 + (w - 4) * reach
    points = []
    k = 0
    for x in range(1, int(tip)):
        u = x / (w - 2)  # 0 at the hilt, 1 at the point
        half = 2.6 * (1 - u) ** 0.6 + 0.3
        for dy in range(-int(half), int(half) + 1):
            k += 1
            if falling and not _dissolving(k, falling):
                continue
            edge = abs(dy) / max(1.0, half)
            age = 0.05 + edge * 0.45 + (1 - u) * 0.2 + falling * 0.18
            points.append(((x + 0.5, h / 2 + dy + falling * 0.8 * u), min(0.99, age)))
    return _frame((w, h), points)


def export(output: Path):
    output.mkdir(parents=True, exist_ok=True)
    for name, (w, h, n), draw in (
        ("blade_sweep", SWEEP, sweep_frame),
        ("blade_thrust", THRUST, thrust_frame),
    ):
        sheet = np.concatenate([draw(i) for i in range(n)], axis=1)
        Image.fromarray(sheet).save(output / f"{name}.png")
        print(f"{name}: {w}x{h}, frames {n}")
