"""Chapter 3's skyline: the quarter the water took, and the lantern over it.

Reads the city pack's `teal-evening/` and `blue-day/` rows, which no chapter
plays, and reworks them into `background/lantern_marsh/`. The towers are the
pack's: each row is let down into the water to its upper floors, thinned out,
and its towers lean as their footings gave. The landmark is the stone lantern
of `stone_lantern.py`, made eight H tall, its
pedestal under water and its light still burning.

Every row stands at a waterline of its own, lower in the picture the nearer it
is, and everything under that line is water: the row's reflection, broken by
ripples and fading into a pale surface. So the low part of the view, where the
fights are, is the light one, and the near-black bodies, the ivory ones, the
jade blades and the crimson ones all stand out from it. Night is at the top.

The game lights pixels that are bright against dark ones
(`shaders/city_lights.wesl`): here those are the lanterns and the few windows
still lit, and nothing else.
"""

from __future__ import annotations

import math
import random
from pathlib import Path

import numpy as np
from PIL import Image

from art.dunes.backdrop import rooflines
from art.pixels import save_preview
from art.ruins.backdrop import BAYER, rgb

from .stone_lantern import stone_lantern

ROOT = Path(__file__).resolve().parents[2]
ASSETS = ROOT / "src/assets"
CITY = ASSETS / "background/city"
SIZE = (1152, 324)

# From the top of the sky to the horizon: night, then the last green light.
SKY = ["#46556E", "#506679", "#617C87", "#7A9795", "#9AB1A4", "#BAC7AE", "#D3D5B6"]
HORIZON = 186
# The surface, from the horizon to the foot of the picture.
WATER = ["#BFCDB8", "#AFC3B5", "#A0B8AE", "#95AFA8", "#8DA8A3", "#89A4A0"]
GOLD = ("#B98A4C", "#E9B45C", "#FFE7A6")
# For each row: its two sources, its dark and light, how far it is let down,
# its waterline, how many of its towers are gone, how far they may lean, and
# how much of the night's haze lies over it.
ROWS = [
    ("layer-2", "#7F9C9B", "#8FABA5", 26, 190, 0.0, 0.02, 0.35),
    ("layer-3", "#5F7F85", "#749494", 44, 206, 0.08, 0.07, 0.22),
    ("layer-4", "#456370", "#587A80", 40, 238, 0.3, 0.12, 0.12),
    ("layer-5", "#37525F", "#4B6A72", 74, 284, 0.4, 0.15, 0.06),
]
SHRINE_X = 296
SHRINE_LINE = 226
# The lantern's stone, dark to light.
SHRINE = ["#2E4450", "#3F5962", "#557076", "#6F8987", "#93A89B"]
# The ferryman: the near row's waterline, where he starts, how far a push takes
# him, and how a push is timed: the pole planted, the push over, and the pole
# hauled up and ready to swing forward again.
FERRY_LINE = ROWS[2][4]
FERRY_X = 215
FERRY_STRIDE = 24
FERRY_FRAMES = 48
FERRY_COLUMNS = 8
POLE = 30
PLANT, PUSH, HAULED = 0.08, 0.38, 0.75


def dither():
    return np.tile(BAYER, (SIZE[1] // 4, SIZE[0] // 4))


def ramp(colours, along):
    """`along` from 0 to 1 through `colours`, in flat dithered bands."""
    tones = np.array([rgb(colour) for colour in colours])
    between = (tones[:-1] + tones[1:]) / 2
    tones = np.insert(tones, range(1, len(tones)), between, axis=0)
    band = np.floor(along * (len(tones) - 1) + 0.5 + (dither() - 0.5) * 0.45)
    return tones[np.clip(band, 0, len(tones) - 1).astype(int)]


def rows():
    return np.broadcast_to(np.arange(SIZE[1])[:, None], (SIZE[1], SIZE[0]))


def surface():
    """The water with nothing in it, as every row shares it."""
    return ramp(WATER, np.clip((rows() - HORIZON) / (300 - HORIZON), 0, 1))


def ripples(colours, below, seed, count):
    """Long thin strokes of light and shade, closer together far off."""
    rng = random.Random(seed)
    for _ in range(count):
        depth = rng.random() ** 1.5
        y = round(below + 3 + depth * (SIZE[1] - below - 4))
        run = round(5 + depth * rng.uniform(8, 46))
        x, way = rng.randrange(SIZE[0]), rng.choice((9, 9, -8))
        for column in range(x, x + run):
            spot = colours[min(y, SIZE[1] - 1), column % SIZE[0]]
            spot[:] = np.clip(spot + way, 0, 255)


def sky():
    """A clear evening, thin cloud lying along the horizon, a few stars."""
    colours = np.where(
        (rows() < HORIZON)[..., None],
        ramp(SKY, np.clip(rows() / HORIZON, 0, 1)),
        surface(),
    )
    rng = random.Random(361)
    for _ in range(30):
        y = rng.randrange(84, HORIZON - 8)
        x, run = rng.randrange(SIZE[0]), rng.randrange(40, 190)
        lit = rng.random() < 0.6
        for column in range(run):
            thick = min(column, run - column) / 18 * (1 + 0.4 * math.sin(column / 11))
            for row in range(round(min(3, thick))):
                spot = colours[y + row, (x + column) % SIZE[0]]
                spot += (rgb(SKY[-1] if lit else SKY[2]) - spot) * (0.3 if lit else 0.2)
    for _ in range(46):
        x, y = rng.randrange(SIZE[0]), round(rng.random() ** 1.7 * 92)
        colours[y, x] += (rgb("#DCE6DA") - colours[y, x]) * rng.uniform(0.25, 0.7)
    ripples(colours, HORIZON, 367, 130)
    rgba = np.zeros((*colours.shape[:2], 4), np.uint8)
    rgba[..., :3] = colours.round()
    rgba[..., 3] = 255
    return rgba


def source(name):
    """One row of both packs, side by side: what is solid, and how bright."""
    halves = []
    for pack in ("teal-evening", "blue-day"):
        image = Image.open(CITY / pack / f"{name}.png").convert("RGBA")
        pixels = np.asarray(image)
        value = pixels[..., :3] @ np.array([0.3, 0.59, 0.11])
        solid = pixels[..., 3] > 127
        # The towers' own tone is the commonest; what differs is a window.
        tones, counts = np.unique(value[solid].round(), return_counts=True)
        halves.append((solid, np.abs(value - tones[counts.argmax()]) > 6))
    return [np.hstack(pair) for pair in zip(*halves, strict=True)]


def towers(solid, line):
    """The runs of columns under one roofline, where it clears the water."""
    tops = rooflines(solid)
    start = 0
    for x in range(1, len(tops) + 1):
        if x == len(tops) or abs(int(tops[x]) - int(tops[start])) > 6:
            top = int(tops[start:x].min())
            if x - start > 9 and top < line - 5:
                yield start, x, top
            start = x


def reflected(rgba, line, seed, strength=0.62, reach=1.0):
    """Lay under `line` what stands over it, upside down: each row of it slid
    a little by the ripples, with gaps of plain water, fading as it deepens."""
    rng = random.Random(seed)
    water = surface()
    height, width = SIZE[1], SIZE[0]
    for y in range(line, height):
        depth = y - line
        above = line - 1 - round(depth * reach)
        if above < 0:
            break
        slide = round(math.sin(depth * 0.9) * (0.6 + depth / 26)) + rng.choice(
            (0, 0, 1)
        )
        row = np.roll(rgba[above], slide, axis=0)
        amount = strength * max(0, 1 - depth / 92)
        # A gap every few rows, wider apart close under the wall.
        if depth > 5 and (depth * 7 + seed) % 11 < 2 + depth // 30:
            amount *= 0.25
        steps = np.floor(amount * 8 + dither()[y % 4][:width]) / 8
        there = (row[:, 3] > 0) & (steps > 0)
        blend = water[y] + (row[:, :3].astype(float) - water[y]) * steps[:, None]
        rgba[y, there, :3] = blend[there].round()
        rgba[y, there, 3] = 255


def foam(rgba, line, rng):
    """The pale edge where a wall goes into the water: dashes of it, some a
    row lower, hardly lighter than the water itself."""
    water = surface()[line]
    feet = rgba[line - 1, :, 3] > 0
    x = 0
    while x < SIZE[0]:
        run, lower = rng.randrange(3, 13), rng.choice((0, 0, 1))
        for column in range(x, min(SIZE[0], x + run)):
            if feet[column]:
                tone = water[column] + (rgb(WATER[0]) - water[column]) * 0.55
                rgba[line + lower, column] = (*tone.round().astype(int), 255)
        x += run + rng.randrange(1, 9)


def row_of(index):
    name, dark, light, lowered, line, gone, lean, haze = ROWS[index]
    rng = random.Random(370 + index)
    solid, window = source(name)
    blank = np.zeros((lowered, SIZE[0]), bool)
    solid = np.vstack([blank, solid[:-lowered]])
    window = np.vstack([blank, window[:-lowered]])
    rgba = np.zeros((SIZE[1], SIZE[0], 4), np.uint8)
    wall, lit = rgb(dark), rgb(light)
    hole = wall * 0.84
    for left, right, top in towers(solid, line):
        # The landmark is seen whole: nothing near stands in front of it.
        near = index >= 2 and left < SHRINE_X + 96 and right > SHRINE_X - 96
        # A column with no wall down to the water was a bridge to the next.
        stands = solid[max(0, top) : line, left:right].mean(axis=0) > 0.7
        if near or stands.sum() < (10, 14, 30, 30)[index] or rng.random() < gone:
            continue
        slope = rng.choice((-1, 1)) * rng.uniform(0.3, 1) * lean
        glow = rng.random() < 0.5
        broken = [rng.randrange(0, 5) for _ in range(right - left)]
        bite = rng.randrange(6, 26) if rng.random() < 0.5 and index else 0
        side = rng.random() < 0.5
        for y in range(max(0, top - 4), line):
            shift = round(slope * (line - y))
            for x in range(left, right):
                if not (solid[y, x] and stands[x - left]):
                    continue
                across = (x - left) / (right - left)
                worn = bite * (across if side else 1 - across) ** 2
                if y < top + worn + (broken[x - left] if bite else 0):
                    continue
                tone = lit if across < 0.3 else wall
                if window[y, x]:
                    tone = hole
                    # A few rooms still have a lantern in them.
                    pane = hash((x // 5, y // 7, index)) % 100
                    if glow and index and pane < 5 and line - y > 8:
                        tone = rgb(GOLD[1])
                rgba[y, (x + shift) % SIZE[0]] = (*tone.round().astype(int), 255)
    # The night's air over a row, then paler toward the water it stands in.
    body = rgba[..., 3] > 0
    damp = np.clip((rows() - (line - 70)) / 70, 0, 1)
    damp = np.floor(damp * 6 + dither() * 0.9) / 6 * 0.5 + haze * 0.4
    colours = rgba[..., :3].astype(float)
    gold = (colours[..., 0] - colours[..., 2]) > 60
    damp = np.where(gold, damp * 0.3, damp)
    colours += (rgb(WATER[1]) - colours) * damp[..., None]
    rgba[body, :3] = colours[body].round()
    reflected(rgba, line, 380 + index)
    foam(rgba, line, rng)
    return rgba


def doubled(image):
    """Scale2x: twice the size, its diagonals kept as clean steps."""
    image = np.pad(image, ((1, 1), (1, 1), (0, 0)), mode="edge")
    middle = image[1:-1, 1:-1]
    up, down = image[:-2, 1:-1], image[2:, 1:-1]
    left, right = image[1:-1, :-2], image[1:-1, 2:]

    def same(one, other):
        return (one == other).all(axis=-1)

    out = np.repeat(np.repeat(middle, 2, axis=0), 2, axis=1)
    free = ~same(up, down) & ~same(left, right)
    for (dy, dx), one, other in (
        ((0, 0), left, up), ((0, 1), up, right),
        ((1, 0), left, down), ((1, 1), down, right),
    ):  # fmt: skip
        take = free & same(one, other)
        out[dy::2, dx::2][take] = one[take]
    return out


def shrine():
    """The landmark: the stone lantern, four times over, weathered, roped for
    the gods, and leaning into the water that took its pedestal."""
    rng = random.Random(389)
    small = np.asarray(stone_lantern().render().rgba)
    body = doubled(doubled(small))
    height, width = body.shape[:2]
    value = body[..., :3] @ np.array([0.3, 0.59, 0.11])
    solid = body[..., 3] > 127
    flame = solid & (body[..., 0].astype(int) - body[..., 2] > 90)
    moss = solid & (body[..., 1] > body[..., 0].astype(int) + 4)
    level = np.digitize(value, (82, 108, 136, 168))
    colours = np.array([rgb(tone) for tone in SHRINE])[level]
    ys, xs = np.mgrid[0:height, 0:width]
    # Tiles down the roof, courses in the shaft, none of it whole.
    roof = solid & (ys > 30) & (ys < 58) & (level > 0)
    fan = np.round((xs - 78) / (1 + (ys - 20) / 30))
    colours[roof & (fan % 5 == 0)] = rgb(SHRINE[1])
    stones = solid & (ys >= 60) & (level > 0) & ~flame
    course = (ys % 13 == 0) | ((xs + ys // 13 * 11) % 27 == 0)
    colours[stones & course] = rgb(SHRINE[1])
    for _ in range(260):
        x, y = rng.randrange(width - 4), rng.randrange(height)
        run = slice(x, x + rng.randrange(1, 4))
        if solid[y, run].all() and not flame[y, run].any():
            colours[y, run] += rng.choice((-14, 12))
    colours[moss] = rgb("#5F7F6C")
    colours[flame] = rgb(GOLD[1])
    heart = np.hypot((xs - 76) / 13, (ys - 94) / 15)
    colours[flame & (heart < 0.95)] = rgb("#F7CE7C")
    colours[flame & (heart < 0.6)] = rgb(GOLD[2])
    canvas = np.zeros((height + 16, width + 40, 4), np.uint8)
    canvas[16:, 20:-20, :3] = np.clip(colours, 0, 255).round()
    canvas[16:, 20:-20, 3] = np.where(solid, 255, 0)
    # The sprite stops at a stump: close it with the jewel such a roof carries.
    canvas[:34, 20:-20] = 0
    for row in range(34):
        if row < 24:
            t = row / 23
            half = 13 * math.sin(math.pi * t**1.5) ** 0.8 + 1
        else:
            half = 11 + (row - 24) * 0.5
        a, b = round(98 - half), round(98 + half)
        canvas[row, a:b] = (*map(int, rgb(SHRINE[1])), 255)
        canvas[row, a : a + round((b - a) * 0.4), :3] = rgb(SHRINE[2])
        if row in (24, 25):
            canvas[row, a - 3 : b + 3] = (*map(int, rgb(SHRINE[0])), 255)
    # The eaves' tips curl up, as a shrine's do.
    for tip, way in ((41, -1), (155, 1)):
        for step in range(13):
            y, x = 72 - round(step**1.6 / 5), tip + way * step
            canvas[y : y + max(2, 8 - step // 2), x] = (*map(int, rgb(SHRINE[0])), 255)
            canvas[y, x, :3] = rgb(SHRINE[3])
    # The straw rope under its eaves, and the folded papers on it.
    for x in range(64, 130):
        t = (x - 97) / 33
        y = 82 + round(7 * (1 - t * t))
        canvas[y : y + 4, x] = (*map(int, rgb("#B9AE8A")), 255)
        canvas[y + (x // 2) % 4, x, :3] = rgb("#7F7A66")
        if x in (74, 119):
            for fold in range(4):
                shift = x + fold % 2 * 3
                top = y + 4 + fold * 5
                canvas[top : top + 5, shift : shift + 4] = (218, 222, 205, 255)
    leaning = Image.fromarray(canvas).rotate(-8, Image.Resampling.NEAREST, expand=True)
    layer = Image.new("RGBA", SIZE)
    left = SHRINE_X - leaning.width // 2
    layer.paste(leaning, (left, SHRINE_LINE + 24 - leaning.height))
    rgba = np.asarray(layer).copy()
    rgba[SHRINE_LINE:] = 0
    body = rgba[..., 3] > 0
    colours = rgba[..., :3].astype(float)
    damp = np.clip((rows() - 130) / 96, 0, 1)
    damp = np.floor(damp * 6 + dither() * 0.9) / 6 * 0.42 + 0.04
    damp = np.where(colours[..., 0] - colours[..., 2] > 60, 0, damp)
    colours += (rgb(WATER[1]) - colours) * damp[..., None]
    rgba[body, :3] = colours[body].round()
    reflected(rgba, SHRINE_LINE, 397, strength=0.7)
    foam(rgba, SHRINE_LINE, rng)
    return rgba


def line_of_lanterns(rgba, rng, left, right, height, line):
    """Two crooked poles out of the water, and lanterns strung between them."""
    wood = (*map(int, rgb("#3E4B4C")), 255)
    tops = []
    for x, tall in ((left, height), (right, height - rng.randrange(0, 9))):
        bend = rng.uniform(-0.1, 0.1)
        for step in range(tall):
            rgba[line - 1 - step, (x + round(bend * step)) % SIZE[0]] = wood
            rgba[line - 1 - step, (x + 1 + round(bend * step)) % SIZE[0]] = wood
        tops.append((x + round(bend * tall), line - tall))
    (x0, y0), (x1, y1) = tops
    for x in range(x0, x1):
        t = (x - x0) / (x1 - x0)
        y = round(y0 + (y1 - y0) * t + 11 * 4 * t * (1 - t)) + 2
        rgba[y, x % SIZE[0]] = wood
    for number in range(1, 5):
        t = number / 5
        x = round(x0 + (x1 - x0) * t)
        y = round(y0 + (y1 - y0) * t + 11 * 4 * t * (1 - t)) + 3
        if rng.random() < 0.2:
            continue
        for row in range(5):
            for column in range(-1, 3) if row in (0, 4) else range(-2, 4):
                tone = GOLD[2] if row in (1, 2, 3) and 0 <= column < 2 else GOLD[1]
                rgba[y + row, (x + column) % SIZE[0]] = (*map(int, rgb(tone)), 255)


def reeds(rgba, rng, line):
    """Beds of reed standing in the nearest water, thin and pale."""
    for _ in range(9):
        middle, width = rng.randrange(SIZE[0]), rng.randrange(18, 60)
        for _ in range(width // 2):
            x = middle + round(rng.gauss(0, width / 4))
            tall, lean = rng.randrange(8, 30), rng.uniform(-0.15, 0.15)
            tone = (*map(int, rgb(rng.choice(("#4F6C67", "#5E7B70", "#708A7A")))), 255)
            for step in range(tall):
                rgba[line - step, (x + round(lean * step)) % SIZE[0]] = tone


def poling(time):
    """How far on the punt has gone, from 0 to 1, `time` of the way through a
    push: almost still, then driven on by the push, then gliding on less and
    less while the pole comes back."""

    def speed(at):
        if at < PLANT:
            return 0.01
        if at < PUSH:
            return 0.01 + math.sin(math.pi / 2 * (at - PLANT) / (PUSH - PLANT)) ** 2
        return 0.01 + math.exp(-6 * (at - PUSH))

    steps = 400
    total = sum(speed((step + 0.5) / steps) for step in range(steps))
    done = sum(speed((step + 0.5) / steps) for step in range(round(time * steps)))
    return done / total, speed(time)


def plot(rgba, points, tone, line):
    """A stroke through `points` of the punt's own frame: x on along the water,
    y up from the waterline."""
    for (x0, y0), (x1, y1) in zip(points, points[1:]):
        count = max(1, math.ceil(max(abs(x1 - x0), abs(y1 - y0))))
        for step in range(count + 1):
            x = round(x0 + (x1 - x0) * step / count)
            y = round(y0 + (y1 - y0) * step / count)
            if y >= 0:
                rgba[line - 1 - y, x % SIZE[0]] = (*map(int, rgb(tone)), 255)


def ferry_frame(time, water):
    """The ferryman `time` of the way through a push, as a whole layer: the
    punt, its lantern, the pole, the reflection and the wake."""
    line = FERRY_LINE
    rgba = np.zeros((SIZE[1], SIZE[0], 4), np.uint8)
    origin = FERRY_X + round(FERRY_STRIDE * poling(time)[0])
    planted = FERRY_X + round(FERRY_STRIDE * poling(PLANT)[0]) + 1
    pushed = planted - (FERRY_X + round(FERRY_STRIDE * poling(PUSH)[0]))

    def ease(u):
        u = min(1.0, max(0.0, u))
        return u * u * (3 - 2 * u)

    def between(a, b, u):
        return tuple(p + (q - p) * ease(u) for p, q in zip(a, b, strict=True))

    # The pole: where its foot is, and the hand that leads it.
    hauls = 0.0
    if time < PLANT:
        u = time / PLANT
        tip, top_hand, lean = between((1, 0), (1, -3), u), (0, 14 - 2 * u), 0.5
    elif time < PUSH:
        u = ease((time - PLANT) / (PUSH - PLANT))
        tip = (planted - origin, -3)
        top_hand, lean = (-3 * u, 12 - 3 * u), 0.5 + 2 * u
    elif time < HAULED:
        # Hand over hand, three hauls: the pole goes up in steps.
        u = (time - PUSH) / (HAULED - PUSH)
        hauls = min(2.999, u * 3)
        risen = (int(hauls) + ease(hauls % 1 * 1.4)) / 3
        tip = (pushed + (-4 - pushed) * ease(u * 1.5), -3 + 10 * risen)
        top_hand, lean = (
            (-3 + 2 * ease(u * 2), 9 + 3 * ease(hauls % 1) + 2 * u),
            2.5 - 2.5 * ease(u * 3),
        )
    else:
        u = (time - HAULED) / (1 - HAULED)
        tip = between((-4, 7), (1, 0), u)
        top_hand, lean = between((-1, 14), (0, 14), u), 0.5 * ease(u)
    tip = (tip[0], tip[1])
    run = (top_hand[0] - tip[0], top_hand[1] - tip[1])
    length = math.hypot(*run)
    way = (run[0] / length, run[1] / length)
    top = (tip[0] + way[0] * POLE, tip[1] + way[1] * POLE)
    # The other hand a little down the pole, or, hauling, reaching past.
    low = 4 if time < PUSH or time >= HAULED else 4 - 8 * ease(hauls % 1 * 2 - 0.4)
    other = (top_hand[0] - way[0] * low, top_hand[1] - way[1] * low)

    def at(x, y):
        return (origin + x, y)

    body, hat, hull, edge = "#22353E", "#53675E", "#2A3E45", "#4F6A6E"
    # The punt: flat, its ends raked, the gunwale catching the last light.
    for y, (start, end) in enumerate(((-12, 13), (-13, 14), (-14, 15))):
        plot(rgba, [at(start, y), at(end, y)], edge if y == 2 else hull, line)
    plot(rgba, [at(-14, 2), at(-14, 3)], hull, line)
    # The lantern off the stern, swinging back as the push takes the punt on.
    swing = round(min(1.0, poling(time)[1]) * -1.4) if PLANT < time < 0.6 else 0
    plot(rgba, [at(-13, 3), at(-13, 9), at(-15, 10), at(-16, 10)], body, line)
    hang = -16 + swing
    plot(rgba, [at(hang, 9), at(hang, 9)], body, line)
    plot(rgba, [at(hang, 8), at(hang, 7)], GOLD[2], line)
    plot(rgba, [at(hang - 1, 8), at(hang - 1, 7)], GOLD[1], line)
    plot(rgba, [at(hang - 1, 6), at(hang, 6)], body, line)
    # The ferryman, leaning into the pole as it bites.
    hips = (-6 + lean * 0.4, 7)
    neck = (-6 + lean, 11.5 - lean * 0.3)
    plot(rgba, [at(-8, 3), at(*hips), at(-4, 3)], body, line)
    for shift in (0, -1):
        plot(rgba, [at(hips[0] + shift, 7), at(neck[0] + shift, neck[1])], body, line)
    # A straw cape over the shoulders, wider than the body.
    plot(rgba, [at(neck[0] - 2, neck[1] - 2), at(neck[0] + 1, neck[1])], body, line)
    plot(rgba, [at(*top_hand), at(*neck), at(*other)], body, line)
    plot(rgba, [at(*tip), at(*top)], "#3E4B4C", line)
    head = (neck[0] + 0.3, neck[1] + 1)
    plot(rgba, [at(head[0] - 1, head[1]), at(head[0], head[1])], body, line)
    plot(rgba, [at(head[0] - 3, head[1] + 1), at(head[0] + 2, head[1] + 1)], hat, line)
    plot(rgba, [at(head[0] - 1, head[1] + 2), at(head[0], head[1] + 2)], hat, line)
    # As damp as the row it is in, its lantern spared.
    solid = rgba[..., 3] > 0
    colours = rgba[..., :3].astype(float)
    damp = np.clip((rows() - (line - 70)) / 70, 0, 1)
    damp = np.floor(damp * 6 + dither() * 0.9) / 6 * 0.3
    damp = np.where(colours[..., 0] - colours[..., 2] > 60, 0, damp)
    colours += (rgb(WATER[1]) - colours) * damp[..., None]
    rgba[solid, :3] = colours[solid].round()
    reflected(rgba, line, 409 + 2, strength=0.7)
    # Where the hull meets the water, a pale line, longer at the bow when fast.
    bow = round(3 * poling(time)[1])
    for x in range(-12, 14 + bow):
        spot = water[line, (origin + x) % SIZE[0]]
        tone = spot + (rgb(WATER[0]) - spot) * (0.8 if x > 13 else 0.5)
        rgba[line, (origin + x) % SIZE[0]] = (*tone.round().astype(int), 255)
    # The wake: each moment of the push leaves a stroke behind the stern that
    # drifts nearer and longer as it spreads, and fades.
    for back in range(1, 40):
        then = time - back / 48
        if then < PLANT:
            break
        strength = min(1.0, poling(then)[1]) * (1 - back / 40)
        if strength < 0.25:
            continue
        stern = FERRY_X + round(FERRY_STRIDE * poling(then)[0]) - 13
        y = line + 1 + round(back / 6)
        for side in (-1, 1):
            spread = round(back / 3) * side
            for x in range(stern - 1 + spread - 1, stern + spread + 1):
                if y < SIZE[1]:
                    spot = water[y, x % SIZE[0]]
                    tone = spot + (rgb(WATER[0]) - spot) * strength * 0.9
                    rgba[y, x % SIZE[0]] = (*tone.round().astype(int), 255)
    # The ring the pole leaves where it comes out.
    if PUSH < time < PUSH + 0.3:
        age = (time - PUSH) / 0.3
        reach = 1 + round(4 * age)
        for x in (
            planted - reach - 1,
            planted - reach,
            planted + reach,
            planted + reach + 1,
        ):
            spot = water[line + 1, x % SIZE[0]]
            tone = spot + (rgb(WATER[0]) - spot) * (1 - age)
            rgba[line + 1, x % SIZE[0]] = (*tone.round().astype(int), 255)
    return rgba


def ferryman():
    """A lone ferryman poling a punt between the near row's towers, slowly.

    One push a cycle, `FERRY_FRAMES` frames: the punt goes on in the frames
    themselves, its pole's foot held still while it bites, and the game moves
    the layer on `FERRY_STRIDE` as each push starts again (`stride_px`). Only
    the part of the tile it covers is kept, the frames laid `FERRY_COLUMNS`
    to a row; returns that grid and the box, the profile's `region_px`.
    """
    water = surface()
    frames = [ferry_frame(index / FERRY_FRAMES, water) for index in range(FERRY_FRAMES)]
    drawn = np.any([frame[..., 3] > 0 for frame in frames], axis=0)
    rows_, columns = np.nonzero(drawn.any(axis=1))[0], np.nonzero(drawn.any(axis=0))[0]
    # Two pixels of air round it, for the lights' look at their neighbours.
    left, top = int(columns.min()) - 2, int(rows_.min()) - 2
    right, bottom = int(columns.max()) + 3, int(rows_.max()) + 3
    width, height = right - left, bottom - top
    count = -(-FERRY_FRAMES // FERRY_COLUMNS)
    grid = np.zeros((height * count, width * FERRY_COLUMNS, 4), np.uint8)
    for index, frame in enumerate(frames):
        row, column = divmod(index, FERRY_COLUMNS)
        grid[
            row * height : (row + 1) * height, column * width : (column + 1) * width
        ] = frame[top:bottom, left:right]
    return grid, (left, top, width, height)


def export(output):
    output = Path(output)
    output.mkdir(parents=True, exist_ok=True)
    far, middle, near, nearest = (row_of(index) for index in range(4))
    rng = random.Random(401)
    for rgba, strings, line in (
        (near, ((470, 548, 46), (900, 968, 42)), ROWS[2][4]),
        (nearest, ((96, 186, 60), (700, 796, 64)), ROWS[3][4]),
    ):
        clean = rgba.copy()
        clean[line:] = 0
        for left, right, height in strings:
            line_of_lanterns(clean, rng, left, right, height, line)
        if line == ROWS[3][4]:
            reeds(clean, rng, line - 1)
        reflected(clean, line, 409 + line)
        foam(clean, line, rng)
        rgba[:] = clean
    poled, (left, top, width, height) = ferryman()
    layers = [sky(), far, middle, shrine(), poled, near, nearest]
    preview = Image.new("RGBA", SIZE)
    for number, rgba in enumerate(layers, start=1):
        rgba = rgba.copy()
        rgba[rgba[..., 3] == 0, :3] = rgb(WATER[1])
        layer = Image.fromarray(rgba)
        layer.save(output / f"layer-{number}.png", optimize=True)
        if rgba.shape[:2] != (SIZE[1], SIZE[0]):
            first = Image.new("RGBA", SIZE)
            first.paste(layer.crop((0, 0, width, height)), (left, top))
            layer = first
        preview.alpha_composite(layer)
    print(
        f"ferryman: frames {FERRY_FRAMES}, columns {FERRY_COLUMNS}, "
        f"stride_px {FERRY_STRIDE}, "
        f"region_px {{ x: {left}, y: {top}, width: {width}, height: {height} }}"
    )
    save_preview(preview, f"backdrop-{Path(output).name}")
    (output / "license.txt").write_text(
        "Derived from background/city/teal-evening and blue-day by\n"
        "art/lantern_marsh/backdrop.py. The pack's own licence governs it.\n"
        "\n"
        "https://craftpix.net/file-licenses/\n"
    )
