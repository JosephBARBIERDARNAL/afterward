"""Chapter 9's skyline: a city of glass standing in still water, and the
cracked mirror over it.

Reads the city pack's `night-stars/` and `neon-pink/` rows and reworks them
into `background/mirror/`. The towers are the pack's, side by side, turned to
pale glass: each takes the sky's own colour, a sheen running down one side
and its windows as panes a shade off. Every row stands at a waterline of its
own, lower in the picture the nearer it is, and the water under it is still:
the row's reflection lies there whole, only a faint line of ripple through
it now and then, fading into the pale surface.

The landmark is a mirror eight H tall in a silver frame, standing in the
water, cracked from corner to corner, a piece of it gone; in the crack, the
faintest thread of crimson, for the reflections are waking.

All of it is pale: a silver sky, silver water, glass between. The near-black
bodies of the cast, and the crimson of the reflections, are what stand out.
"""

from __future__ import annotations

import math
import random
from pathlib import Path

import numpy as np
from PIL import Image

from art.dunes.backdrop import rooflines
from art.ruins.backdrop import BAYER, rgb

ROOT = Path(__file__).resolve().parents[2]
CITY = ROOT / "src/assets/background/city"
SIZE = (1152, 324)

SKY = ["#7F94AD", "#93A7BD", "#A9BACB", "#BECBD8", "#D2DCE5", "#E3E9EF"]
HORIZON = 196
WATER = ["#DCE4EC", "#CFD9E3", "#C3CFDB", "#B9C7D4", "#B2C1CF"]
# For each row: its two sources, its glass dark and light, how far it is let
# down, its waterline, how many towers are gone, and its haze.
ROWS = [
    (
        "night-stars/layer-2",
        "neon-pink/layer-2",
        "#A6B5C6",
        "#C4D0DC",
        6,
        200,
        0.1,
        0.5,
    ),
    (
        "night-stars/layer-3",
        "neon-pink/layer-3",
        "#94A5B8",
        "#B5C3D2",
        18,
        214,
        0.15,
        0.32,
    ),
    (
        "night-stars/layer-4",
        "neon-pink/layer-4",
        "#8094A9",
        "#A6B6C7",
        26,
        242,
        0.25,
        0.16,
    ),
    (
        "night-stars/layer-5",
        "neon-pink/layer-6",
        "#6F8399",
        "#97A9BC",
        30,
        290,
        0.35,
        0.04,
    ),
]
MIRROR_X = 330
MIRROR_LINE = 228
FRAME = ["#4A5463", "#6E7988", "#9AA5B3", "#C7CFD9", "#EEF2F6"]
CRIMSON = ("#8E1A2E", "#D0203E", "#FF5A6E")


def dither():
    return np.tile(BAYER, (SIZE[1] // 4, SIZE[0] // 4))


def rows():
    return np.broadcast_to(np.arange(SIZE[1])[:, None], (SIZE[1], SIZE[0]))


def ramp(colours, along):
    """`along` from 0 to 1 through `colours`, in flat dithered bands."""
    tones = np.array([rgb(colour) for colour in colours])
    between = (tones[:-1] + tones[1:]) / 2
    tones = np.insert(tones, range(1, len(tones)), between, axis=0)
    band = np.floor(along * (len(tones) - 1) + 0.5 + (dither() - 0.5) * 0.45)
    return tones[np.clip(band, 0, len(tones) - 1).astype(int)]


def surface():
    return ramp(WATER, np.clip((rows() - HORIZON) / (SIZE[1] - HORIZON), 0, 1))


def sky():
    """A high, even overcast, silver, with long bars of brighter cloud and
    the water under it."""
    colours = np.where(
        (rows() < HORIZON)[..., None],
        ramp(SKY, np.clip(rows() / HORIZON, 0, 1)),
        surface(),
    )
    rng = random.Random(941)
    for _ in range(26):
        y = rng.randrange(40, HORIZON - 10)
        x, run = rng.randrange(SIZE[0]), rng.randrange(60, 240)
        for column in range(run):
            thick = min(column, run - column) / 22
            for row in range(round(min(2, thick))):
                spot = colours[y + row, (x + column) % SIZE[0]]
                spot += (rgb(SKY[-1]) - spot) * 0.35
    still(colours, HORIZON, 947, 70)
    rgba = np.zeros((*colours.shape[:2], 4), np.uint8)
    rgba[..., :3] = colours.round()
    rgba[..., 3] = 255
    return rgba


def still(colours, below, seed, count):
    """The few long, faint lines still water shows."""
    rng = random.Random(seed)
    for _ in range(count):
        depth = rng.random() ** 1.4
        y = round(below + 3 + depth * (SIZE[1] - below - 4))
        run = round(20 + depth * rng.uniform(30, 120))
        x = rng.randrange(SIZE[0])
        way = rng.choice((6, 6, -5))
        for column in range(x, x + run):
            spot = colours[min(y, SIZE[1] - 1), column % SIZE[0]]
            spot[:] = np.clip(spot + way, 0, 255)


def source(left, right):
    """Two rows of the pack side by side: what is solid, and its windows."""
    halves = []
    for name in (left, right):
        pixels = np.asarray(Image.open(CITY / f"{name}.png").convert("RGBA"))
        value = pixels[..., :3] @ np.array([0.3, 0.59, 0.11])
        solid = pixels[..., 3] > 127
        tones, counts = np.unique(value[solid].round(), return_counts=True)
        halves.append((solid, np.abs(value - tones[counts.argmax()]) > 8))
    return [np.hstack(pair) for pair in zip(*halves, strict=True)]


def towers(solid, line):
    tops = rooflines(solid)
    start = 0
    for x in range(1, len(tops) + 1):
        if x == len(tops) or abs(int(tops[x]) - int(tops[start])) > 6:
            top = int(tops[start:x].min())
            if x - start > 4 and top < line - 6:
                yield start, x, top
            start = x


def reflected(rgba, line, strength=0.7):
    """What stands over `line`, laid under it upside down and whole, as
    still water shows it, fading as it deepens; a faint ripple now and then."""
    water = surface()
    height = SIZE[1]
    for y in range(line, height):
        depth = y - line
        above = line - 1 - depth
        if above < 0:
            break
        row = rgba[above]
        if depth > 3 and depth % 13 == 7:
            row = np.roll(row, 1, axis=0)
        amount = strength * max(0.0, 1 - depth / 110)
        steps = np.floor(amount * 8 + dither()[y % 4][: SIZE[0]]) / 8
        there = (row[:, 3] > 0) & (steps > 0)
        blend = water[y] + (row[:, :3].astype(float) - water[y]) * steps[:, None]
        rgba[y, there, :3] = blend[there].round()
        rgba[y, there, 3] = 255


def row_of(index):
    left, right, dark, light, lowered, line, gone, haze = ROWS[index]
    rng = random.Random(950 + index)
    solid, window = source(left, right)
    blank = np.zeros((lowered, SIZE[0]), bool)
    solid = np.vstack([blank, solid[:-lowered]])
    window = np.vstack([blank, window[:-lowered]])
    rgba = np.zeros((SIZE[1], SIZE[0], 4), np.uint8)
    glass, lit = rgb(dark), rgb(light)
    pane = glass * 0.93 + rgb(SKY[0]) * 0.07
    for start, end, top in towers(solid, line):
        # The landmark is seen whole: nothing near stands in front of it.
        near = index >= 2 and start < MIRROR_X + 80 and end > MIRROR_X - 80
        if near or rng.random() < gone:
            continue
        sheen = rng.uniform(0.15, 0.35)
        bright = rng.random() < 0.3
        for x in range(start, end):
            across = (x - start) / (end - start)
            for y in range(max(0, top - 2), line):
                if not solid[y, x]:
                    continue
                tone = lit if abs(across - sheen) < 0.07 else glass
                if across < 0.05:
                    tone = lit
                if window[y, x]:
                    tone = pane
                    if bright and hash((x // 4, y // 6, index)) % 97 < 2:
                        tone = rgb("#F4FAFF")
                rgba[y, x] = (*np.asarray(tone).round().astype(int), 255)
    body = rgba[..., 3] > 0
    damp = np.clip((rows() - (line - 80)) / 80, 0, 1)
    damp = np.floor(damp * 6 + dither() * 0.9) / 6 * 0.35 + haze * 0.5
    colours = rgba[..., :3].astype(float)
    colours += (rgb(WATER[0]) - colours) * damp[..., None]
    rgba[body, :3] = colours[body].round()
    reflected(rgba, line)
    return rgba


def mirror():
    """The landmark: a mirror eight H tall in a silver frame, stood in the
    water, cracked across, a piece of it gone, crimson in the crack."""
    rgba = np.zeros((SIZE[1], SIZE[0], 4), np.uint8)
    rng = random.Random(971)
    width, height = 112, 188
    left, bottom = MIRROR_X - width // 2, MIRROR_LINE
    top = bottom - height
    ys, xs = np.mgrid[0 : SIZE[1], 0 : SIZE[0]]
    # An arched frame: straight sides, a round head.
    cx = MIRROR_X
    arch = top + width // 2

    def inside(margin):
        within_sides = (xs >= left + margin) & (xs < left + width - margin)
        under = (ys >= arch) & (ys < bottom - margin // 2)
        head = (np.hypot(xs - cx, ys - arch) < width / 2 - margin) & (ys < arch)
        return within_sides & under | head

    frame, glass = inside(0), inside(9)
    lip = inside(7) & ~glass
    rgba[frame] = (*rgb(FRAME[1]).astype(int), 255)
    rgba[frame & ~inside(2)] = (*rgb(FRAME[0]).astype(int), 255)
    rgba[lip] = (*rgb(FRAME[0]).astype(int), 255)
    # The frame's light down its left, and studs round it.
    shine = frame & ~inside(3) & (xs < cx - 20)
    rgba[shine] = (*rgb(FRAME[3]).astype(int), 255)
    for k in range(26):
        angle = math.pi * k / 25
        sx = round(cx - math.cos(angle) * (width / 2 - 4))
        sy = round(arch - math.sin(angle) * (width / 2 - 4))
        rgba[sy, sx] = (*rgb(FRAME[4]).astype(int), 255)
    for sy in range(arch, bottom - 4, 12):
        for sx in (left + 4, left + width - 5):
            rgba[sy, sx] = (*rgb(FRAME[4]).astype(int), 255)
    # The glass: the sky turned over, brighter, two long streaks of sheen.
    along = np.clip((ys - top) / height, 0, 1)
    sky_in = ramp(list(reversed(SKY)), along)
    rgba[glass, :3] = sky_in[glass].round()
    rgba[glass, 3] = 255
    for offset in (-26, -10):
        streak = glass & (np.abs((xs - cx) + (ys - arch) * 0.35 - offset) < 3)
        rgba[streak, :3] = rgb("#F2F6FA").astype(int)
    # The crack, from the head down across to the foot, forking; a piece
    # gone from beside it, and crimson in it.
    path = []
    x, y = cx + 30, arch - 34
    while y < bottom - 12:
        path.append((round(x), round(y)))
        x += rng.uniform(-1.6, 0.3)
        y += 1
    for px, py in path:
        for dx in (0, 1):
            if glass[py, px + dx]:
                rgba[py, px + dx, :3] = rgb(FRAME[0]).astype(int)
        if glass[py, px + 1] and (py * 7) % 9 < 2:
            rgba[py, px + 1, :3] = rgb(CRIMSON[1]).astype(int)
    for fork in range(6):
        fx, fy = path[rng.randrange(10, len(path) - 10)]
        way = rng.choice((-1, 1))
        for step in range(rng.randrange(10, 30)):
            fx += way * rng.uniform(0.6, 1.4)
            fy += rng.uniform(-0.6, 0.9)
            px, py = round(fx), round(fy)
            if not glass[py, px]:
                break
            rgba[py, px, :3] = rgb(FRAME[0] if step % 6 else FRAME[4]).astype(int)
        del fork
    # The missing piece: a wedge by the crack, the sky showing through.
    gx, gy = path[len(path) // 3]
    gone = glass & (np.abs(xs - gx - 6) + np.abs(ys - gy) * 0.6 < 12) & (xs > gx)
    rgba[gone] = 0
    edge = (
        glass & ~gone & (np.abs(xs - gx - 6) + np.abs(ys - gy) * 0.6 < 13.5) & (xs > gx)
    )
    rgba[edge, :3] = rgb(FRAME[0]).astype(int)
    rgba[edge, 3] = 255
    # Shards of it fallen into the water at its foot.
    for _ in range(9):
        sx = cx + rng.randrange(-60, 60)
        sy = bottom - rng.randrange(0, 3)
        for step in range(rng.randrange(2, 6)):
            rgba[sy - step, sx + step // 2] = (*rgb(FRAME[3]).astype(int), 255)
    reflected(rgba, MIRROR_LINE, strength=0.75)
    return rgba


def export(output):
    output = Path(output)
    output.mkdir(parents=True, exist_ok=True)
    layers = [sky(), row_of(0), row_of(1), mirror(), row_of(2), row_of(3)]
    preview = Image.new("RGBA", SIZE)
    for number, rgba in enumerate(layers, start=1):
        rgba = rgba.copy()
        rgba[rgba[..., 3] == 0, :3] = rgb(WATER[1]).astype(int)
        layer = Image.fromarray(rgba)
        layer.save(output / f"layer-{number}.png", optimize=True)
        preview.alpha_composite(layer)
    preview.save(output / "preview.png", optimize=True)
    (output / "license.txt").write_text(
        "Derived from background/city/night-stars and neon-pink by\n"
        "art/mirror/backdrop.py. The pack's own licence governs it.\n"
        "\n"
        "https://craftpix.net/file-licenses/\n"
    )
