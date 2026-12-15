"""Chapter 7's backdrop: the hall the station stands in, hundreds of H deep.

It is black but for a few seconds now and then, when a swell of light goes by
far behind the room (`blackout.glimpse` of the chapter). What it passes over is
the sci-fi pack's industrial skyline (`background/sci_fi/`), which no chapter
plays, stood underground: a row of it far off, a nearer one with the pylons that
fed the city marching through it, and the rotor of a dead turbine, ten H across.

The far wall is the light thing here and the machines are the dark ones, with
no lit top on any of them: a pale level edge is what a floor looks like in this
chapter, and nothing back here may be taken for one. For the same reason the
rotor is round, the pylons taper and every row is cut off by the dark below.
"""

from __future__ import annotations

import math
from pathlib import Path

import numpy as np
from PIL import Image, ImageDraw

from art.ruins.backdrop import BAYER, rgb

ROOT = Path(__file__).resolve().parents[2]
PACK = ROOT / "src/assets/background/sci_fi"
# Two of the pack's tiles side by side, at its own 20 px to the H.
SIZE = (960, 270)
TURBINE_X = 90

WALL = ("#8D9299", "#767B83", "#5C616A", "#42464F", "#2C2F37", "#1B1D23")
FAR, MIDDLE, TURBINE, NEAR = "#585D67", "#3C4049", "#2B2E36", "#16181D"


def blank():
    return np.zeros((SIZE[1], SIZE[0], 4), np.uint8)


def hall():
    """The far wall: light in the middle of its height and lost at both ends,
    ribbed by the arches that hold the roof."""
    ys, xs = np.mgrid[0 : SIZE[1], 0 : SIZE[0]]
    depth = np.abs(ys - 118) / 152 * (len(WALL) - 1)
    rib = np.abs((xs % 120) - 60) < 4 + np.clip(90 - ys, 0, 90) ** 2 / 190
    noise = np.tile(BAYER, (SIZE[1] // 4 + 1, SIZE[0] // 4))[: SIZE[1]]
    # Wide flat bands, hardly dithered: dots would pass for lit windows.
    step = np.floor(depth + rib * 0.9 + 0.5 + (noise - 0.5) * 0.3)
    tones = np.array([rgb(colour) for colour in WALL])
    rgba = blank()
    rgba[..., :3] = tones[np.clip(step, 0, len(WALL) - 1).astype(int)].round()
    rgba[..., 3] = 255
    return rgba


def skyline(number, colour, lowered, mirrored):
    """One of the pack's rows in one tone, the second half turned round so it
    does not come back within a view, sinking into the dark at its foot."""
    solid = np.asarray(Image.open(PACK / f"layer-{number}.png").convert("RGBA"))[..., 3]
    solid = np.roll(solid > 127, lowered, axis=0)
    solid[:lowered] = False
    half = solid[:, ::-1] if mirrored else solid
    solid = np.hstack([solid, half])
    rgba = blank()
    rows = np.arange(SIZE[1])[:, None] / SIZE[1]
    sunk = np.clip(np.floor((rows - 0.62) / 0.38 * 6) / 6, 0, 1)
    tone = rgb(colour) + (rgb("#0B0C10") - rgb(colour)) * sunk[..., None]
    rgba[..., :3] = np.broadcast_to(tone, (*rgba.shape[:2], 3)).round()
    rgba[..., 3] = solid * 255
    return rgba


def pylon(draw, x, foot, tall, tone):
    """A lattice tower: splayed legs, crossed braces, three pairs of arms."""

    def leg(t):
        return 3 + 17 * (1 - t) ** 1.7

    last = 0.0
    for step in (0.2, 0.38, 0.54, 0.68, 0.8, 0.9, 1.0):
        low, high = foot - tall * last, foot - tall * step
        a, b = leg(last), leg(step)
        for way in (-1, 1):
            draw.line((x + way * a, low, x + way * b, high), fill=tone, width=2)
            draw.line((x + way * a, low, x - way * b, high), fill=tone)
        last = step
    for share, reach in ((0.62, 27), (0.76, 34), (0.9, 24)):
        y = round(foot - tall * share)
        for way in (-1, 1):
            draw.line((x, y - 7, x + way * reach, y), fill=tone, width=2)
            draw.line((x, y + 1, x + way * reach, y), fill=tone)
            draw.line((x + way * reach, y, x + way * reach, y + 8), fill=tone, width=2)


def pylons(rgba, tone):
    """The line that fed the city, its wires sagging from arm to arm."""
    image = Image.fromarray(rgba)
    draw = ImageDraw.Draw(image)
    gap = SIZE[0] // 4
    for number in range(-1, 5):
        x = 116 + number * gap
        pylon(draw, x, 236, 186, tone)
        for share, reach in ((0.62, 27), (0.76, 34), (0.9, 24)):
            y = round(236 - 186 * share) + 8
            for way in (-1, 1):
                points = [
                    (x + way * reach + gap * t / 16, y + 88 * (t / 16) * (1 - t / 16))
                    for t in range(17)
                ]
                draw.line(points, fill=tone)
    return np.asarray(image).copy()


def turbine():
    """The landmark: a turbine's rotor on its side, its casing half gone. It
    stands where a far layer, which barely moves, has it whole in most views:
    drawn clear of the tile's edges, then rolled round to `TURBINE_X`."""
    image = Image.fromarray(blank())
    draw = ImageDraw.Draw(image)
    x, y, radius = 330, 132, 104
    dark, mid, pale = TURBINE, "#3B3F48", "#4B505A"
    draw.ellipse((x - 118, y - 118, x + 118, y + 118), fill=dark)
    draw.ellipse((x - 106, y - 106, x + 106, y + 106), fill="#5A5F69")
    for blade in range(30):
        if blade in (4, 5, 17):  # thrown, long ago
            continue
        angle = blade / 30 * math.tau
        rim = [
            (
                x + math.cos(angle + turn) * far,
                y + math.sin(angle + turn) * far,
            )
            for turn, far in ((0, 34), (0.16, 66), (0.3, radius), (0.43, radius),
                              (0.27, 66), (0.12, 34))
        ]  # fmt: skip
        draw.polygon(rim, fill=mid if blade % 3 else dark)
    for far, tone in ((46, dark), (38, mid), (26, pale), (14, dark)):
        draw.ellipse((x - far, y - far, x + far, y + far), fill=tone)
    for bolt in range(10):
        angle = bolt / 10 * math.tau
        bx, by = x + math.cos(angle) * 32, y + math.sin(angle) * 32
        draw.ellipse((bx - 2, by - 2, bx + 2, by + 2), fill=dark)
    # The shaft and the cradle, going down into nothing.
    draw.polygon(
        ((x - 84, SIZE[1]), (x - 58, y + 92), (x + 58, y + 92), (x + 84, SIZE[1])),
        fill=dark,
    )
    for pipe in (-112, -96, 98):
        draw.rectangle((x + pipe, y + 30, x + pipe + 11, SIZE[1]), fill=dark)
    return np.roll(np.asarray(image), TURBINE_X - x, axis=1)


def export(output):
    output = Path(output)
    output.mkdir(parents=True, exist_ok=True)
    layers = [
        hall(),
        skyline(2, FAR, 0, mirrored=True),
        pylons(blank(), MIDDLE),
        turbine(),
        skyline(4, NEAR, 46, mirrored=True),
    ]
    preview = Image.new("RGBA", SIZE)
    for number, rgba in enumerate(layers, start=1):
        rgba[rgba[..., 3] == 0, :3] = rgb(FAR)
        layer = Image.fromarray(rgba)
        layer.save(output / f"layer-{number}.png", optimize=True)
        preview.alpha_composite(layer)
    preview.save(output / "preview.png", optimize=True)
