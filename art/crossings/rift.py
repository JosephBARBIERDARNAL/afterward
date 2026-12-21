"""The dust rift in the Hub, a run's way in: a tear standing on the floor, torn
open on the dark, its edges burning violet and the dust round it drawn in.

Drawn at the hero's own 68 px to the H, its loop exact: everything in it turns
a whole number of times over the clip.
"""

import math
from pathlib import Path

import numpy as np

from tinyworld import Animation, Style

W, H = 112, 176
FRAMES, FPS = 24, 12
TAU = math.tau
MIDDLE = 55.5
TOP, FLOOR = 8, 174
YY, XX = np.mgrid[0:H, 0:W].astype(float)


def rgb(*colors):
    return np.array([[int(c[i : i + 2], 16) for i in (1, 3, 5)] for c in colors])


LINE = rgb("#0a0614")[0]
# From the dark behind the tear out to its lip.
DEEP = rgb("#0d0818", "#1a0f33", "#2c1450", "#4a1c6b")
LIP = rgb("#6f3fc4", "#8b5cf6", "#c4a8ff", "#fff4e6")
EMBER = rgb("#a52546", "#ff4d6a")


def lean(y, t):
    """How far the tear stands off the middle at height `y`."""
    return 4 * np.sin(y * 0.045 + 0.6) + 1.5 * np.sin(y * 0.11 + TAU * t)


def half_width(y, side, t):
    """How far the tear opens to one side at height `y`: an almond, ragged."""
    along = np.clip((y - TOP) / (FLOOR - TOP), 0, 1)
    almond = np.sin(math.pi * along**0.8) ** 0.75
    ragged = (
        2.6 * np.sin(y * 0.21 + side * 1.7 + TAU * t)
        + 1.8 * np.sin(y * 0.47 - side * 2.3 - TAU * t)
        + 1.6 * np.sign(np.sin(y * 0.33 + side * 4.1))
    )
    breath = 1 + 0.06 * math.sin(TAU * t)
    return almond * (23 * breath + ragged)


def draw(canvas, t):
    off = XX - MIDDLE - lean(YY, t)
    width = np.where(off < 0, half_width(YY, -1, t), half_width(YY, 1, t))
    inside = width - np.abs(off)
    standing = (YY >= TOP) & (YY <= FLOOR) & (width > 0.6)
    colors = np.zeros((H, W, 3), int)

    # The dark behind it, wound round its heart in slow bands.
    cy = (YY - 92) / 3.1
    reach, turn = np.hypot(off, cy), np.arctan2(cy, off)
    bands = np.sin(turn * 2 + reach * 0.42 + TAU * t)
    level = np.clip(np.floor(1.4 + 1.3 * bands - 0.05 * (inside - 8)), 0, 3)
    colors[:] = DEEP[level.astype(int)]
    # The light at its heart, small and pale.
    for size, color in ((7.5, LIP[0]), (5, LIP[1]), (3, LIP[2]), (1.4, LIP[3])):
        colors[reach < size * (1 + 0.14 * math.sin(TAU * t))] = color
    # Its lip: hot at the edge, cooling inward.
    for depth, color in ((6.0, LIP[0]), (4.2, LIP[1]), (2.4, LIP[2])):
        flicker = 0.9 * np.sin(YY * 0.6 + TAU * 2 * t)
        colors[inside < depth + flicker] = color
    tear = standing & (inside > 0)
    rim = standing & (inside > -1.8) & ~tear

    # The dust it stands on, heaped where it meets the floor.
    heap = (
        7
        * np.clip(1 - np.abs(XX - MIDDLE) / 40, 0, 1) ** 0.7
        * (0.8 + 0.2 * np.sin(XX * 0.45 + TAU * t))
    )
    pool = YY > H - 1 - heap
    shade = np.clip((YY - (H - 1 - heap)) // 2, 0, 2).astype(int)
    pile = DEEP[3 - shade]

    canvas.paint(rim, np.broadcast_to(LINE, colors.shape))
    canvas.paint(tear, colors, emissive=True)
    canvas.paint(pool, pile)

    # Specks of dust drawn in from all round, quicker as they come.
    rng = np.random.default_rng(7)
    for index in range(44):
        side = 1 if index % 2 else -1
        y0, far, start = 14 + 150 * rng.random(), 14 + 18 * rng.random(), rng.random()
        u = (t + start) % 1.0
        y = y0 + (92 - y0) * 0.35 * u**2
        edge = float(half_width(np.array(y), side, t)) + 2
        x = MIDDLE + float(lean(y, t)) + side * (edge + far * (1 - u**2))
        length = 1 + round(2 * u)
        color = EMBER[index % 2] if index % 7 == 0 else LIP[min(2, int(u * 3))]
        speck = [(round(x) + side * step, round(y)) for step in range(length)]
        mask = np.zeros((H, W), bool)
        for px, py in speck:
            if 0 <= px < W and 0 <= py < H:
                mask[py, px] = True
        canvas.paint(mask, np.broadcast_to(color, colors.shape), emissive=True)


rift = Animation(
    draw,
    size=(W, H),
    style=Style(outline="#0a0614", rim_strength=0),
    frames=FRAMES,
    fps=FPS,
    loop=True,
)


def export(destination):
    destination = Path(destination)
    destination.mkdir(parents=True, exist_ok=True)
    rift.save_sheet(destination / "rift.png")
