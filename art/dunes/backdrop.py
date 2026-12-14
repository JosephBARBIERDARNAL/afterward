"""Chapter 5's skyline: palaces under the sand at midday, and their last king.

Every fight stands in front of the low half of this picture and every body in
the chapter is dark, so it is built pale from the horizon down and kept just
short of white: the brightest values are for shots and telegraphs. The sky is a
bleached blue, deepest at the top where the interface is. Sand is buff in the
sun and cool grey on its lee side, and the air between the rows is cool too, so
the picture is never one wash of orange.

The buildings are the city pack's `blue-morning/` blocks, which no chapter
plays. They are let down into the dunes, their walls battered and corniced into
palace fronts, and some carry domes of glass the heat made and then let slump:
round, sagging, and clear enough to see the rows behind through. The front of
dust on the horizon is the pack's own bank of cloud (`blue-day/`). The landmark
is the Sand King of `boss_sandking.py`, a boss that was drawn and never used, as
a colossus buried to the waist before his broken sun disc. The columns at his
feet are the platforms' own (`tiles.py`).

`rooflines` and `erode` are shared with the skylines of other chapters.

The game lights any pixel that stands out bright against dark ones
(`shaders/city_lights.wgsl`). There are none here, so what is see-through is
kept pale under its alpha, and neighbouring tones stay close.
"""

from __future__ import annotations

import math
import random
from pathlib import Path

import numpy as np
from PIL import Image, ImageColor, ImageFilter

ROOT = Path(__file__).resolve().parents[2]
CITY = ROOT / "src/assets/background/city"
SIZE = (1152, 324)
BAYER = (
    np.array([[0, 8, 2, 10], [12, 4, 14, 6], [3, 11, 1, 9], [15, 7, 13, 5]]) + 0.5
) / 16

# From the top of the sky to the horizon.
SKY = ["#6A90A8", "#7B9FB1", "#90B0BA", "#A7BFC1", "#BDCCC5", "#CED4C7", "#D8D7C6"]
HORIZON = 200
DUST = "#D6D2C3"
STORM = ("#B9BFBC", "#C6C8C0", "#CFCEC2")
GLASS = ("#7FAAA8", "#A5C8C0", "#CFE0D4")
# Its darkest is pale enough that the game takes none of its edges for lights.
KING = ("#94959C", "#9D9B96", "#A8A294", "#BDB299", "#D0C5AA")
# Sand in the sun, in its own shadow, along a crest.
DUNE = ("#CFC3A3", "#A9A9A8", "#DED4B6")


def rgb(tone):
    return np.array(ImageColor.getrgb(tone), dtype=float)


def rooflines(alpha: np.ndarray) -> np.ndarray:
    """For each column, the topmost row with anything on it (the height if
    the column is empty)."""
    filled = alpha.any(axis=0)
    return np.where(filled, alpha.argmax(axis=0), alpha.shape[0])


def erode(rgba: np.ndarray, count: int, depth, seed: int) -> None:
    """Break the tops off the `count` tallest towers along a jagged diagonal:
    a stepped line from one side of the roof down to the other."""
    alpha = rgba[..., 3] > 0
    tops = rooflines(alpha)
    width = len(tops)
    # Towers are runs of columns with roughly one roofline.
    runs, start = [], 0
    for x in range(1, width + 1):
        if x == width or abs(int(tops[x]) - int(tops[start])) > 3:
            if x - start >= 14:
                runs.append((start, x))
            start = x
    runs.sort(key=lambda run: tops[run[0] : run[1]].min())
    rng = random.Random(seed)
    for left, right in runs[:count]:
        roof = int(tops[left:right].min())
        high, low = rng.randrange(*depth), rng.randrange(*depth)
        if rng.random() < 0.5:
            high, low = low, high
        # Rubble breaks in steps of a few columns, not on a ruler.
        x = left
        while x < right:
            run = rng.randrange(2, 7)
            t = (x + run / 2 - left) / max(1, right - left)
            y = int(roof + high + (low - high) * t) + rng.choice((-2, 0, 0, 2))
            rgba[: max(0, y), x : min(right, x + run), 3] = 0
            x += run


def rows():
    return np.broadcast_to(np.arange(SIZE[1])[:, None], (SIZE[1], SIZE[0]))


def dither():
    return np.tile(BAYER, (SIZE[1] // 4, SIZE[0] // 4))


def blank():
    return np.zeros((SIZE[1], SIZE[0], 4), np.uint8)


def paint(rgba, mask, tone, amount=1.0):
    """Colour `mask`; where the row was still clear, it becomes solid."""
    value = np.array(tone, dtype=float) if not isinstance(tone, str) else rgb(tone)
    clear = mask & (rgba[..., 3] == 0)
    rgba[clear, :3] = value.round()
    rgba[mask, :3] = (
        rgba[mask, :3] + (value - rgba[mask, :3].astype(float)) * amount
    ).round()
    rgba[mask, 3] = 255


def haze(rgba, start, full, thickness, air):
    """The air over a row, then the dust blowing along its foot, in steps."""
    body = rgba[..., 3] > 0
    depth = np.clip((rows() - start) / (full - start), 0, 1) * 7
    step = np.clip(np.floor(depth + 0.5 + (dither() - 0.5) * 0.45), 0, 7) / 7
    amount = air + (thickness - air) * step
    colours = rgba[..., :3].astype(float)
    colours += (rgb(DUST) - colours) * amount[..., None]
    rgba[body, :3] = colours[body].round()


def sky():
    """Bleached blue in flat bands, a veiled sun, and the halo dust puts
    round it at noon."""
    tones = np.array([rgb(tone) for tone in SKY])
    between = (tones[:-1] + tones[1:]) / 2
    tones = np.insert(tones, range(1, len(tones)), between, axis=0)
    last = len(tones) - 1
    along = np.clip(rows() / HORIZON, 0, 1) * last
    band = np.clip(np.floor(along + 0.5 + (dither() - 0.5) * 0.4), 0, last)
    colours = tones[band.astype(int)]
    ys, xs = np.mgrid[0 : SIZE[1], 0 : SIZE[0]]
    far = np.hypot(xs - 520, ys - 62)
    soft = far + (dither() - 0.5) * 9
    for mask, tone, amount in (
        (soft < 74, SKY[4], 0.22),
        ((far > 72) & (far < 75), SKY[6], 0.4),
        (soft < 44, SKY[5], 0.35),
        (soft < 27, SKY[6], 0.6),
        (far < 17, "#E9E4D2", 1),
    ):
        colours[mask] += (rgb(tone) - colours[mask]) * amount
    # High thin cloud, drawn out by the wind.
    rng = random.Random(571)
    for _ in range(17):
        y, x = rng.randrange(18, 128), rng.randrange(SIZE[0])
        run, rise = rng.randrange(70, 230), rng.uniform(-0.05, 0.02)
        for column in range(run):
            edge = min(column, run - column) / 40
            thick = round(min(1, edge) * (1.6 + math.sin(column / 17 + y)))
            for row in range(max(0, thick)):
                spot = colours[round(y + column * rise) + row, (x + column) % SIZE[0]]
                spot += (tones[min(last, y * last // HORIZON + 3)] - spot) * 0.45
    rgba = blank()
    rgba[..., :3] = colours.round()
    rgba[..., 3] = 255
    return rgba


def storm(rgba):
    """The front of a sandstorm along the horizon, from the pack's clouds."""
    source = np.asarray(Image.open(CITY / "blue-day/layer-2.png").convert("RGBA"))
    tops = rooflines(source[..., 3] > 127)
    tops = np.concatenate([tops, tops[::-1]])
    for depth, (lift, squash) in enumerate(((0, 0.62), (9, 0.5), (19, 0.36))):
        line = np.roll(tops, depth * 137)
        line = HORIZON - 4 - (tops.max() - line) * squash + lift
        paint(rgba, rows() >= line[None, :], STORM[depth])


def ridge(rgba, crest, top, left, right, foot, tones, seed):
    """One dune: a long windward slope in the sun, a short lee side in its own
    shadow, parted by a crest line that winds down toward us."""
    rng = random.Random(seed)
    lit, lee, edge = (rgb(tone) for tone in tones)
    sway, turn = rng.uniform(6, 15), rng.uniform(0, math.tau)
    for x in range(left, right):
        t = (x - left) / (crest - left) if x < crest else (right - x) / (right - crest)
        level = round(foot - (foot - top) * (t**1.55 if x < crest else t**1.1))
        for y in range(level, SIZE[1]):
            down = y - top
            line = (
                crest
                + down * 0.3
                + sway * (math.sin(down / 21 + turn) - math.sin(turn))
            )
            if x > line:
                tone = lee
            elif x > line - 2:
                tone = edge
            else:
                tone = lit
                # Wind ripples, close to the sand's own tone.
                if (
                    y * 3 + round(5 * math.sin(x / 17 + y / 9))
                ) % 17 == 0 and x % 23 < 15:
                    tone = lit + (lee - lit) * 0.16
            if y == level and x <= line:
                tone = edge
            rgba[y, x % SIZE[0]] = (*tone.round().astype(int), 255)


def ground(rgba, level, tone):
    """The flat between dunes, its edge drifted over their feet."""
    along = np.arange(SIZE[0]) / SIZE[0] * math.tau
    edge = level + 3.4 * np.sin(along * 7 + level) + 2.2 * np.sin(along * 17 + 1)
    paint(rgba, rows() > edge[None, :], tone)


def pool(rgba, x, y, half, tall):
    """Sand fused where the sun lay longest: a still, round-edged sheet."""
    ys, xs = np.mgrid[0 : SIZE[1], 0 : SIZE[0]]
    across = (xs - x + SIZE[0] // 2) % SIZE[0] - SIZE[0] // 2
    far = np.hypot(across / half, (ys - y) / tall)
    far += 0.07 * np.sin(across / 9 + y)
    ground = rgba[..., 3] > 0
    paint(rgba, ground & (far < 1), GLASS[0], 0.6)
    paint(rgba, ground & (far < 0.86), GLASS[1], 0.7)
    paint(rgba, ground & (far < 1) & (far > 0.86) & (ys < y), GLASS[2], 0.8)
    for row, reach, shift in ((-0.3, 0.4, -0.2), (0.2, 0.3, 0.25)):
        streak = (ys == round(y + tall * row)) & (
            np.abs(across - half * shift) < half * reach
        )
        paint(rgba, ground & streak, GLASS[2], 0.75)


def dome(rgba, rng, middle, half, base):
    """A dome of glass on a roof, slumped to one side. It is really clear:
    what is behind the row shows through it."""
    lean, squat = rng.choice((-1, 1)) * rng.uniform(0.1, 0.3), rng.uniform(0.72, 0.95)
    tall = round(half * squat)
    for x in range(-half, half + 1):
        t = x / half
        sag = 1 + lean * t
        up = round(tall * math.sqrt(max(0, 1 - t * t)) * sag)
        # It ran a little down the wall it stood on.
        run = max(0, round(3 + 3 * math.sin(x / 2.6 + middle) - abs(t) * 2))
        for row in range(-run, up + 1):
            y, column = base - row, (middle + x) % SIZE[0]
            if not 0 <= y < SIZE[1]:
                continue
            rim = row >= up - 1 or abs(x) == half
            gleam = -0.62 < t < -0.4 and up * 0.25 < row < up * 0.8
            tone = GLASS[2] if rim or gleam else GLASS[1] if t < 0.3 else GLASS[0]
            alpha = 235 if rim or gleam or row < 0 else 140
            rgba[y, column] = (*rgb(tone).astype(int), alpha)


def palaces(name, seed, dark, light, lowered, keep, domes, flip=False):
    """A row of the pack's blocks turned to palace fronts: battered walls, a
    cornice, a few tall slots, gaps where whole blocks are gone."""
    from art.haunted.backdrop import blocks, masses

    rng = random.Random(seed)
    solid = masses(f"blue-morning/{name}")
    other = solid[:, ::-1]
    solid = np.hstack([other, np.roll(solid, 190, axis=1)] if flip else [solid, other])
    solid = np.vstack([np.zeros((lowered, SIZE[0]), bool), solid[:-lowered]])
    rgba = blank()
    low, high = rgb(dark), rgb(light)
    for left, right, top in blocks(solid):
        width = right - left
        if width < 16 or top > SIZE[1] - 40 or rng.random() > keep:
            continue
        # A long block is a court between two towers, not one slab.
        parts = [(left, right, top)]
        if width > 70:
            third = width // 3
            parts = [
                (left + third - 4, right - third + 4, top + rng.randrange(18, 34)),
                (left, left + third, top),
                (right - third, right, top + rng.choice((0, 0, 9))),
            ]
        for a, b, roof in parts:
            broken = rng.random() < 0.4
            side = rng.random() < 0.5
            fall = rng.randrange(8, 26) if broken else 0
            for x in range(a, b):
                across = (x - a) / (b - a)
                worn = round(fall * (across if side else 1 - across) ** 2)
                worn += rng.choice((0, 0, 1, 2)) if broken and x % 3 == 0 else 0
                for y in range(roof + worn, SIZE[1]):
                    batter = max(0, 6 - (y - roof) // 13)
                    if y - roof > 5 and not a + batter <= x < b - batter:
                        continue
                    tone = high if across < 0.38 else low
                    if not broken and y - roof < 2:
                        tone = high + (rgb(DUST) - high) * 0.4
                    elif not broken and y - roof in (5, 6):
                        tone = low * 0.94
                    elif (y - roof) % 31 == 24:
                        tone = tone * 0.965
                    rgba[y, x] = (*tone.round().astype(int), 255)
            count = (b - a - 18) // 13
            for slot in range(count):
                x = a + 11 + slot * 13
                if rng.random() < 0.6:
                    rgba[roof + 32 : roof + 50, x : x + 4, :3] = (low * 0.88).round()
            if domes and not broken and b - a > 22 and rng.random() < domes:
                dome(rgba, rng, (a + b) // 2, min(24, (b - a) // 2 - 4), roof - 1)
    return rgba


def far():
    """The furthest palaces, hardly more than tone, the storm behind them."""
    row = palaces("layer-2", 577, "#A5B0B4", "#B4BBB8", 62, 0.8, 0)
    haze(row, 150, 214, 0.8, 0.1)
    rgba = blank()
    storm(rgba)
    solid = row[..., 3] > 0
    rgba[solid] = row[solid]
    tones = ("#CCC8B6", "#B7BAB5", "#D6D2C0")
    for number, (crest, top, left, right) in enumerate((
        (250, 190, -60, 420), (700, 186, 380, 860), (1040, 194, 800, 1240),
    )):  # fmt: skip
        ridge(rgba, crest, top, left, right, 226, tones, 580 + number)
    ground(rgba, 220, DUST)
    haze(rgba, 196, 244, 0.85, 0.12)
    return rgba


def middle():
    """Palaces near enough to have walls, in dunes to their upper floors."""
    rgba = palaces("layer-3", 587, "#8C949C", "#AEABA1", 66, 0.74, 0.75, flip=True)
    tones = ("#CBC0A3", "#A7A9A9", "#D9D0B5")
    for number, (crest, top, left, right) in enumerate((
        (96, 222, -130, 250), (470, 214, 160, 640), (790, 226, 560, 960),
        (1060, 212, 820, 1260),
    )):  # fmt: skip
        ridge(rgba, crest, top, left, right, 268, tones, 590 + number)
    ground(rgba, 261, tones[0])
    for x, y, half, tall in ((640, 258, 58, 7), (262, 262, 40, 5)):
        pool(rgba, x, y, half, tall)
    haze(rgba, 206, 296, 0.82, 0.1)
    return rgba


def joined(solid):
    """What joins up with its lowest row."""
    body = np.zeros_like(solid)
    body[-1] = solid[-1]
    while True:
        wide = np.pad(body, 1)
        wide = wide[:-2, 1:-1] | wide[2:, 1:-1] | wide[1:-1, :-2] | wide[1:-1, 2:]
        wide = (wide | body) & solid
        if (wide == body).all():
            return body
        body = wide


KING_X = 292
KING_BASE = 262


def colossus():
    """The landmark. The rig's own drawing, grown to eight H from the waist up
    and cut to five tones of stone, its staff snapped off above the fist."""
    from .boss_sandking import CELL, draw, pose_at
    from .palette import use_cell

    use_cell(CELL)
    pixels = draw(pose_at("idle", 0)).render().rgba.copy()
    pixels[:234, 226:, 3] = 0
    pixels[:160, 221:, 3] = 0
    solid = pixels[..., 3] > 127
    value = pixels[..., :3] @ np.array([0.3, 0.59, 0.11])
    # Blue glass is as pale as linen once the colour is gone: keep it dull.
    value[pixels[..., 2] > pixels[..., 0].astype(int) + 20] = 60
    spread = np.where(solid, value, 0).astype(np.float32)
    part = slice(136, 300), slice(96, 262)
    size = round(166 * 1.55), round(164 * 1.55)

    def grown(plane):
        image = Image.fromarray(plane[part].astype(np.float32))
        image = image.resize(size, Image.Resampling.BICUBIC)
        return np.asarray(image.rotate(5, Image.Resampling.BICUBIC, fillcolor=0))

    cover = grown(solid.astype(np.float32))
    shade = grown(spread) / np.maximum(cover, 0.2)
    stone = joined(cover > 0.5)
    # Broad planes only: the rig's fine lines are noise at this size.
    level = np.digitize(shade, (26, 46, 66, 104)).astype(np.uint8)
    level = np.asarray(Image.fromarray(level).filter(ImageFilter.ModeFilter(3)))
    rgba = blank()
    left, top = KING_X - size[0] // 2, KING_BASE - round(size[1] * 0.8)
    # His sun disc: two rings and the rays between them, a third of it down.
    ys, xs = np.mgrid[0 : SIZE[1], 0 : SIZE[0]]
    dx, dy = xs - (KING_X - 14), ys - (top + 66)
    away, turn = np.hypot(dx, dy), np.arctan2(dy, dx)
    torn = 0.05 * np.sin(away * 0.9)
    up = (turn < -0.62 + torn) | (turn > 0.5 + torn)
    ring = ((away > 100) & (away < 109)) | ((away > 72) & (away < 78))
    ray = np.abs((turn / math.tau * 24) % 1 - 0.5) * away * math.tau / 24 < 2.4
    disc = up & (ring | (ray & (away > 76) & (away < 102)))
    paint(rgba, disc, KING[1])
    paint(
        rgba,
        disc & (((away > 106.5) & (away < 109)) | ((away > 76) & (away < 78))),
        KING[3],
    )
    body = rgba[top : top + size[1], left : left + size[0]]
    tones = np.array([rgb(tone) for tone in KING])
    body[stone, :3] = tones[level[stone]].round()
    body[stone, 3] = 255
    tones = ("#CABFA1", "#A3A5A6", "#DAD0B3")
    ridge(
        rgba, KING_X + 44, KING_BASE - 24, KING_X - 280, KING_X + 250, 296, tones, 603
    )
    ridge(rgba, KING_X - 96, KING_BASE - 12, KING_X - 300, KING_X + 60, 298, tones, 605)
    haze(rgba, 190, 300, 0.78, 0.1)
    return rgba


def toned(pixels, dark, light):
    """One of the platforms' pieces, in a row's own pair of tones."""
    value = pixels[..., :3] @ np.array([0.3, 0.59, 0.11]) / 210
    amount = np.clip(np.round((value - 0.2) * 6) / 5, 0, 1)
    return (rgb(dark) + (rgb(light) - rgb(dark)) * amount[..., None]).round()


def near():
    """A hall with its roof gone, a few last palaces, sheets of glass."""
    from . import tiles

    rgba = palaces("layer-4", 607, "#84878D", "#AAA393", 112, 0.34, 0.6)
    # The colossus is left in the open.
    rgba[:, KING_X - 190 : KING_X + 200] = 0
    for x, base, count, seed in ((736, 286, 5, 611), (40, 290, 2, 613)):
        sheet = tiles.Sheet(340, 160)
        tiles.colonnade(sheet, random.Random(seed), 30, 20, count, 120)
        piece = sheet.rgba.copy()
        # Open air between the columns, and no lintel over half of them.
        stone = np.zeros(piece.shape[:2], bool)
        for number in range(count + 1):
            a = 30 + number * 46
            stone[20:150, a - 5 : a + 24] = True
        stone[12:20, 22 : 30 + count * 27] = True
        gap = np.abs(piece[..., :3].astype(int) - ImageColor.getrgb("#5C5760")).sum(-1)
        ink = np.abs(piece[..., :3].astype(int) - ImageColor.getrgb(tiles.INK)).sum(-1)
        stone &= (piece[..., 3] > 0) & (gap > 24) & (ink > 0)
        place = rgba[base - 140 : base + 20, x : x + 340]
        place[stone, :3] = toned(piece, "#7F7F84", "#C4B99F")[stone]
        place[stone, 3] = 255
    tones = ("#CFC4A7", "#AAAAA9", "#DDD4BA")
    for number, (crest, top, left, right) in enumerate((
        (150, 262, -120, 420), (560, 266, 330, 800), (900, 258, 640, 1120),
        (1110, 268, 940, 1290),
    )):  # fmt: skip
        ridge(rgba, crest, top, left, right, 302, tones, 620 + number)
    ground(rgba, 295, tones[0])
    for x, y, half, tall in ((420, 296, 74, 8), (1004, 292, 52, 6)):
        pool(rgba, x, y, half, tall)
    haze(rgba, 240, 316, 0.7, 0.06)
    return rgba


def nearest():
    """The last dune before the fight, all but lost in blowing sand."""
    rgba = blank()
    tones = ("#D2C8AE", "#B7B5AF", "#DED6BF")
    for number, (crest, top, left, right) in enumerate((
        (260, 286, -90, 520), (690, 292, 420, 930), (1080, 284, 800, 1300),
    )):  # fmt: skip
        ridge(rgba, crest, top, left, right, 318, tones, 640 + number)
    haze(rgba, 270, 318, 0.7, 0.25)
    return rgba


def export(output):
    output = Path(output)
    output.mkdir(parents=True, exist_ok=True)
    layers = [sky(), far(), middle(), colossus(), near(), nearest()]
    preview = Image.new("RGBA", SIZE)
    for number, rgba in enumerate(layers, start=1):
        rgba[rgba[..., 3] == 0, :3] = rgb(DUST)
        layer = Image.fromarray(rgba)
        layer.save(output / f"layer-{number}.png", optimize=True)
        preview.alpha_composite(layer)
    preview.save(output / "preview.png", optimize=True)
    (output / "license.txt").write_text(
        "Derived from background/city/blue-morning and blue-day by\n"
        "art/dunes/backdrop.py. The pack's own licence governs it.\n"
        "\n"
        "https://craftpix.net/file-licenses/\n"
    )
