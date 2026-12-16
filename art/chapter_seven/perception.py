"""What the blackout's bodies hear, and the two attacks that are all noise and light.

- `heard`: rings of sound going out from where the hero was heard.
- `lost`: a pale question mark over a body that has lost the hero.
- `gust`: the Bellows Snail's blast of air, streaks drawn flying right.
- `flare` and `flare_burst`: the Puffskull's flare shell and its bursting.

All of it is drawn unlit over the dark, so it reads with no light about.
"""

from math import cos, pi, sin

import numpy as np
from PIL import Image

# Ramps from the dark outline to the bright core.
SOUND = ((70, 52, 8), (255, 228, 77), (255, 246, 196))
LOST = ((14, 22, 64), (96, 140, 255), (206, 222, 255))
WIND = ((255, 228, 140), (255, 252, 236))
FLARE = ((255, 154, 30), (255, 238, 170), (255, 255, 255))

QUESTION = [
    ".####.",
    "##..##",
    "##..##",
    "...##.",
    "..##..",
    "..##..",
    "......",
    "..##..",
    "..##..",
]


def _frame(size):
    return np.zeros((size[1], size[0], 4), dtype=np.uint8)


def _put(cel, x, y, color, alpha=255):
    if 0 <= y < cel.shape[0] and 0 <= x < cel.shape[1]:
        cel[y, x] = (*color, alpha)


def _outline(cel, color):
    """A one-pixel line round everything drawn, outside it."""
    filled = cel[..., 3] > 0
    grown = filled.copy()
    grown[1:] |= filled[:-1]
    grown[:-1] |= filled[1:]
    grown[:, 1:] |= filled[:, :-1]
    grown[:, :-1] |= filled[:, 1:]
    cel[grown & ~filled] = (*color, 255)


def lost(index, count=10):
    """The question mark rises into place, bobs and fades over its last frames."""
    cel = _frame((28, 28))
    top = 3 + max(0, 3 - 2 * index) + round(sin(pi * index / (count - 1)))
    left = (28 - 2 * len(QUESTION[0])) // 2
    for y, row in enumerate(QUESTION):
        for x, mark in enumerate(row):
            if mark != "#":
                continue
            for dy in range(2):
                for dx in range(2):
                    shade = LOST[2] if dx == dy == 0 else LOST[1]
                    _put(cel, left + 2 * x + dx, top + 2 * y + dy, shade)
    _outline(cel, LOST[0])
    fade = min(1.0, (index + 1) / 2, (count - index) / 3)
    cel[..., 3] = (cel[..., 3] * fade).astype(np.uint8)
    return cel


def heard(index, count=8):
    """Three arcs on each side, going out and thinning as they go."""
    size = 40
    cel = _frame((size, size))
    middle = (size - 1) / 2
    ys, xs = np.mgrid[0:size, 0:size]
    dx, dy = xs - middle, ys - middle
    distance = np.hypot(dx, dy)
    sideways = np.abs(dx) > np.abs(dy) * 0.9
    for ring in range(3):
        radius = 4 + 2.2 * index + 4 * ring
        if radius > middle:
            continue
        band = np.abs(distance - radius) < 0.75
        left = 1 - index / count
        alpha = int(255 * left * (1 - 0.25 * ring))
        color = SOUND[2] if ring == 0 else SOUND[1]
        cel[band & sideways] = (*color, alpha)
    return cel


def gust(index, count=8):
    """Streaks of air thrown right, two pixels thick, lengthening as they go,
    each led by a brighter head."""
    width, height = 96, 32
    cel = _frame((width, height))
    lanes = [
        (4, 0.3),
        (8, 0.0),
        (12, 0.45),
        (16, 0.1),
        (20, 0.35),
        (24, 0.05),
        (28, 0.5),
    ]
    for lane, (y, lag) in enumerate(lanes):
        head = (index / (count - 1) - lag * 0.35) * (width + 24)
        length = 16 + 34 * (index / (count - 1))
        tail = head - length
        for x in range(max(0, int(tail)), min(width, int(head))):
            along = (x - tail) / max(length, 1)
            alpha = max(
                0, int(255 * min(1.0, 0.25 + along) * (1 - 0.5 * index / count))
            )
            wave = round(1.5 * sin(x / 9 + lane))
            color = WIND[1] if along > 0.75 else WIND[0]
            for thick in range(2):
                _put(cel, x, y + wave + thick, color, alpha)
    return cel


def flare(index, count=6):
    """A bright shell, its core flickering."""
    cel = _frame((16, 16))
    ys, xs = np.mgrid[0:16, 0:16]
    distance = np.hypot(xs - 7.5, ys - 7.5)
    radius = 4.5 + 0.6 * cos(2 * pi * index / count)
    cel[distance < radius + 1.5] = (*FLARE[0], 200)
    cel[distance < radius] = (*FLARE[1], 255)
    cel[distance < radius * 0.5] = (*FLARE[2], 255)
    return cel


def flare_burst(index, count=8):
    """Rays thrown out of a white flash, which shrinks as they fly."""
    size = 64
    cel = _frame((size, size))
    middle = (size - 1) / 2
    ys, xs = np.mgrid[0:size, 0:size]
    distance = np.hypot(xs - middle, ys - middle)
    flash = 12 * (1 - index / count)
    cel[distance < flash + 2] = (*FLARE[0], 220)
    cel[distance < flash] = (*FLARE[2], 255)
    reach = 8 + 22 * index / (count - 1)
    for ray in range(8):
        angle = ray * pi / 4 + pi / 8
        for step in np.arange(reach * 0.5, reach, 0.5):
            x = round(middle + cos(angle) * step)
            y = round(middle + sin(angle) * step)
            color = FLARE[1] if step < reach * 0.8 else FLARE[0]
            _put(cel, x, y, color, int(255 * (1 - index / count)))
    return cel


def _sheet(cels, output):
    height, width = cels[0].shape[:2]
    sheet = Image.new("RGBA", (len(cels) * width, height))
    for index, cel in enumerate(cels):
        sheet.paste(Image.fromarray(cel), (index * width, 0))
    output.parent.mkdir(parents=True, exist_ok=True)
    sheet.save(output)


SHEETS = {
    "heard": (heard, 8),
    "lost": (lost, 10),
    "gust": (gust, 8),
    "flare": (flare, 6),
    "flare_burst": (flare_burst, 8),
}


def export(output):
    for name, (draw, count) in SHEETS.items():
        cels = [draw(index, count) for index in range(count)]
        _sheet(cels, output / "effects" / "chapter_seven" / f"{name}.png")
