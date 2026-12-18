"""Chapter 2's skyline: the old quarter at dusk, its bell tower over the mist.

Reads the city pack's `pink-dusk/` and `plum-dusk/` rows, which no chapter
plays, and reworks them into `background/haunted/`. The masses and the streets
between them are the pack's. Their railings and lit windows are filed off, the
longest blocks broken into houses, and steep roofs, spires and lancets added.

A row is the two packs' side by side, so a tile is 48 H wide and nothing comes
round twice in a view. The tower stands near the left of its tile: a far layer
barely moves, so that is the part every room looks out on. It is built of the
pack's tallest block, with the stopped clock of the chapter's own boss and the
bell of the Drowned Bell, pixel for pixel.

Now and then the bell rings by itself. Its layer, just over the tower's and
moving with it, is a loop of frames cut to the part of the tile it covers (see
`ringing`), so the rows about it stay still images. Most of the loop nothing
moves. Then the bell swings two or three heavy arcs that die away, a pendulum's:
quick through the bottom, hanging at the top of each, its clapper a moment
behind. As it starts the crows burst off the spire, wheel once round it in a
ragged group, hidden behind it on the far side, and come back down in ones and
twos, beating their wings at a crow's pace. The stopped clock's minute hand
jumps a notch on during the ring and slips back once it is over.

As in Chapter 1, a row is darkest at its roofline and dissolves downward into
pale mist, since the bodies in front of it are near black.

The game lights any pixel that stands out bright against dark ones (the lit
windows of `shaders/city_lights.wesl`). There are none here, so what is see-
through is kept pale under its alpha, the sky changes in small steps, and the
crows are darker than any stone they cross.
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

from .tiles import pointed

ROOT = Path(__file__).resolve().parents[2]
ASSETS = ROOT / "src/assets"
CITY = ASSETS / "background/city"
SIZE = (1152, 324)
HALF = SIZE[0] // 2

# From the top of the sky to the horizon. Only its low bands are rose.
SKY = ["#77738F", "#8B83A0", "#A294AC", "#BCA3AE", "#D0AEB0", "#DEBBB0", "#E6CDBD"]
MOON = ("#C3B2BC", "#D6C6C6", "#EFE6DC", "#DDD1CC")
MIST = "#CFC8CB"
# For each row: its two sources, the stone's dark and light, the rows its mist
# starts and is full at, how thick it gets, and how far the row is lowered.
ROWS = [
    ("pink-dusk/layer-3", "plum-dusk/layer-2", "#AC97A6", "#B7A3AE", 90, 215, 0.9, 10),
    ("plum-dusk/layer-3", "pink-dusk/layer-4", "#837C96", "#918AA0", 120, 245, 0.88, 12),
    ("pink-dusk/layer-5", "plum-dusk/layer-4", "#646480", "#75748C", 150, 275, 0.86, 14),
    ("plum-dusk/layer-5", "pink-dusk/layer-6", "#4C5068", "#5E6077", 195, 312, 0.84, 34),
]  # fmt: skip
TOWER_X, TOWER_BASE = 104, 324
# Where the clock's face and the bell's pivot are on the tile.
DIAL = (TOWER_X - 19, 190)
PIVOT = (TOWER_X, 128)
TOWER = ("#50506A", "#5F5E77", "#716F88", "#7F7C93")
VERDIGRIS = ("#4E6A68", "#6C8A82", "#93ABA0")
# The crows' body and wing edge: darker than any stone they cross.
CROWS = ("#2C2939", "#403C52")
# The ringing layer: a loop of `FRAMES` at `FPS`. The bell swings `LEAN` rad
# a full swing every `SWING_S` s and is still by `RING_S`; the minute hand is a
# notch on between `NOTCH_S`; the crows wheel once in `WHEEL_S`, beat their
# wings `BEATS_HZ` times a second and are back on the tower at `LANDINGS`.
FPS, FRAMES, COLUMNS = 12, 240, 16
LEAN, SWING_S, RING_S = 0.3, 2.6, 7.0
NOTCH_S = (0.7, 8.0)
WHEEL_S, BEATS_HZ = 4.2, 3.0
LANDINGS = (4.4, 6.9, 5.3, 4.4, 8.4, 6.0, 7.6)


def dither():
    return np.tile(BAYER, (SIZE[1] // 4, SIZE[0] // 4))


def steps(amount, count):
    """`amount` from 0 to 1 in `count` flat steps, dithered into each other."""
    return np.clip(np.floor(amount * count + 0.5 + (dither() - 0.5) * 0.5), 0, count)


def sky():
    """The pack's own banks of cloud over a graded dusk, and a veiled moon."""
    tones = np.array([rgb(colour) for colour in SKY])
    between = (tones[:-1] + tones[1:]) / 2
    palette = np.insert(tones, range(1, len(tones)), between, axis=0)
    rows = np.arange(SIZE[1])[:, None] / 225 * (len(palette) - 1)
    band = np.clip(np.floor(rows + (dither() - 0.5) * 0.45), 0, len(palette) - 1)
    source = np.asarray(
        Image.open(CITY / "pink-dusk/layer-1.png").convert("RGB")
    ).astype(float)
    value = source @ np.array([0.3, 0.59, 0.11])
    # A cloud is where the pack's sky leaves its own row's usual tone.
    cloud = value - np.median(value, axis=1, keepdims=True)
    cloud = np.hstack([cloud, cloud[:, ::-1]])
    colours = palette[band.astype(int)]
    # Low banks only, and faint: the towers are what is drawn on this sky.
    banks = (np.abs(cloud) > 2) & (np.arange(SIZE[1])[:, None] > 64)
    lit = palette[np.clip(band + np.sign(cloud) * 2, 0, len(palette) - 1).astype(int)]
    colours[banks] += (lit[banks] - colours[banks]) * 0.5
    ys, xs = np.mgrid[0 : SIZE[1], 0 : SIZE[0]]
    far = np.hypot(xs - 150, ys - 112)
    for radius, colour, amount in (
        (112, MOON[0], 0.18),
        (94, MOON[0], 0.22),
        (78, MOON[1], 0.24),
        (64, MOON[1], 0.3),
    ):
        inside = far + (dither() - 0.5) * 20 < radius
        colours[inside] += (rgb(colour) - colours[inside]) * amount
    disc = far < 52
    colours[disc] = rgb(MOON[2])
    for x, y, radius in ((134, 98, 11), (170, 126, 14), (158, 82, 6), (181, 98, 8)):
        sea = (np.hypot(xs - x, ys - y) + (dither() - 0.5) * 3 < radius) & disc
        colours[sea] = rgb(MOON[3])
    # Two strips of cloud lie across it.
    for y, left, right, thick in ((128, 120, 216, 4), (140, 148, 262, 3)):
        for x in range(left, right):
            reach = min(x - left, right - x) / 14
            half = min(thick, reach) + np.sin(x / 9) * 0.8
            top, low = round(y - half / 2), round(y + half / 2)
            colours[top : max(top, low), x] = rgb(SKY[3])
    return Image.fromarray(colours.round().astype(np.uint8)).convert("RGBA")


def misted(rgba, start, full, thickness):
    depth = np.clip((np.arange(SIZE[1])[:, None] - start) / (full - start), 0, 1)
    step = steps(np.broadcast_to(depth, (SIZE[1], SIZE[0])), 7) / 7 * thickness
    colours = rgba[..., :3].astype(float)
    colours += (rgb(MIST) - colours) * step[..., None]
    rgba[..., :3] = colours.round().astype(np.uint8)


def masses(path):
    """The pack's buildings as solid blocks: the railings, aerials and cables
    under 5 px across gone, the windows filled."""
    solid = np.asarray(Image.open(CITY / f"{path}.png").convert("RGBA"))[..., 3] > 127
    wide = np.zeros_like(solid)
    for shift in range(5):
        run = np.ones_like(solid)
        for step in range(5):
            run &= np.roll(solid, shift - step, axis=1)
        wide |= run
    # What a roofline covers is wall down to the street.
    return np.logical_or.accumulate(wide, axis=0)


def blocks(solid):
    """The runs of columns that share a roofline."""
    tops = rooflines(solid)
    runs, start = [], 0
    for x in range(1, len(tops) + 1):
        if x == len(tops) or abs(int(tops[x]) - int(tops[start])) > 2:
            runs.append((start, x, int(tops[start:x].min())))
            start = x
    return runs


def houses(solid, rng):
    """Break a long flat block into houses of different heights."""
    for left, right, top in blocks(solid):
        if right - left < 84 or top > SIZE[1] - 40:
            continue
        x = left
        while x < right:
            end = x + rng.randrange(26, 58)
            end = right if right - end < 24 else end
            solid[: top + rng.randrange(0, 26), x:end] = False
            x = end


def roof(solid, shade, rng, left, right, top):
    """A steep roof on a block: a spire if it is narrow, else a gable between
    pinnacles, a hipped ridge, or a gable the weather has opened."""
    width = right - left
    middle = (left + right) / 2
    kind = rng.choice(("gable", "ridge", "open")) if width > 26 else "spire"
    height = round(width * rng.uniform(1.3, 1.9)) if kind == "spire" else 0
    height = height or round(min(width, 64) * rng.uniform(0.5, 0.75))
    for row in range(height):
        t = (row + 1) / height
        half = width / 2 * t
        if kind == "ridge":
            half = width / 2 * (0.55 + 0.45 * t)
        y = top - height + row
        if y < 0:
            continue
        a, b = round(middle - half), round(middle + half)
        if kind == "open" and row < height * 0.45:
            # What is left of the peak: one slope of it, ragged.
            b = round(middle - half * 0.2) + rng.randrange(0, 3)
        a, b = max(a, left), min(b, right)
        solid[y, a:b] = True
        shade[y, a : a + max(1, (b - a) // 3)] = 1
    solid[top : top + 3, left:right] = True
    if kind == "spire":
        solid[max(0, top - height - 5) : top - height + 1, int(middle)] = True
        solid[max(0, top - height - 3), int(middle) - 1 : int(middle) + 2] = True
    if kind in ("gable", "open") and width > 34:
        for x in (left + 1, right - 4):
            solid[max(0, top - 12) : top, x : x + 3] = True
            solid[max(0, top - 16) : top - 12, x + 1] = True


def lancets(shade, solid, rng, left, right, top):
    """Pairs and threes of dark pointed windows, few and unevenly kept."""
    width = right - left
    if width < 14:
        return
    y = top + rng.randrange(8, 15)
    for _ in range(rng.randrange(1, 4)):
        count = min(rng.choice((1, 2, 2, 3)), (width - 8) // 7)
        tall = rng.randrange(9, 15)
        x = left + (width - count * 7) // 2 + rng.randrange(-2, 3)
        for light in range(count):
            for row, inset in enumerate(pointed(4, tall)):
                cut = slice(x + light * 7 + inset, x + light * 7 + 4 - inset)
                if y + row < SIZE[1] and solid[y + row, cut].all():
                    shade[y + row, cut] = 2
        y += tall + rng.randrange(12, 26)


def row_of(index):
    first, second, dark, light, start, full, thickness, lowered = ROWS[index]
    rng = random.Random(240 + index)
    solid = np.hstack([masses(first), masses(second)])
    solid = np.vstack([np.zeros((lowered, SIZE[0]), bool), solid[:-lowered]])
    # The packs stop some rows short of the bottom; the mist hides where.
    tops = rooflines(solid)
    for x in range(SIZE[0]):
        if tops[x] < SIZE[1]:
            solid[max(tops[x], SIZE[1] - 70) :, x] = True
    if index >= 2:
        # The streets before the tower are low, so it is seen whole.
        near = slice(max(0, TOWER_X - 74), TOWER_X + 92)
        solid[: (276, 284)[index - 2], near] = False
    houses(solid, rng)
    shade = np.zeros(solid.shape, dtype=int)
    for left, right, top in blocks(solid):
        # A block's own light side, so the row is not one flat cut-out.
        if right - left > 12 and top < SIZE[1] - 34:
            shade[top:, left : left + (right - left) // 3] = 1
            if rng.random() < 0.86:
                roof(solid, shade, rng, left, right, top)
            lancets(shade, solid, rng, left, right, top)
    rgba = np.zeros((*solid.shape, 4), np.uint8)
    for tone, colour in enumerate((rgb(dark), rgb(light), rgb(dark) * 0.8)):
        rgba[solid & (shade == tone), :3] = colour.round()
    rgba[solid, 3] = 255
    misted(rgba, start, full, thickness)
    return rgba


def toned(pixels, tones):
    """A sprite's own light and dark, in this many of the tower's tones."""
    value = pixels[..., :3] @ np.array([0.3, 0.59, 0.11])
    solid = pixels[..., 3] > 127
    low, high = np.percentile(value[solid], (4, 97))
    level = np.clip((value - low) / max(1, high - low), 0, 0.999)
    colours = np.array([rgb(tone) for tone in tones])
    return colours[(level * len(tones)).astype(int)].astype(np.uint8), solid


def bell():
    """The Drowned Bell's body without its yoke, lamps or legs."""
    sheet = Image.open(ASSETS / "enemies/drowned_bell/idle.png").convert("RGBA")
    body = sheet.crop((76, 76, 220, 220))
    pixels = np.asarray(body.resize((42, 42), Image.Resampling.BOX)).copy()
    colours, _ = toned(pixels, VERDIGRIS)
    # Its eye is in the right half: take the left one twice, in shadow.
    colours[:, 21:] = colours[:, 20::-1] * 0.86
    solid = np.zeros((42, 42), bool)
    # A bell's own profile, cut out of the sprite: crown, waist and lip.
    for row in range(38):
        if row < 6:
            half = 6 + row * 1.5
        else:
            half = 14 + (row - 6) * 0.1 + max(0, row - 28) * 0.45
        solid[row, round(21 - half) : round(21 + half)] = True
    solid[38:41, 19:23] = True
    return colours, solid


def tower():
    """The landmark: buttressed stages of the pack's tallest block, a clock
    that stopped, an open belfry with its bell, and half a spire."""
    rng = random.Random(251)
    width, height = SIZE
    rgba = np.zeros((height, width, 4), np.uint8)
    tone = np.full((height, width), -1)
    middle = TOWER_X

    def fill(left, top, right, bottom, value):
        tone[max(0, top) : bottom, left:right] = value

    # Stages, wider toward the ground: left and right edge, top and bottom.
    for half, top, bottom in ((35, 106, 180), (40, 180, 250), (46, 250, TOWER_BASE)):
        fill(middle - half, top, middle + half, bottom, 1)
        fill(middle - half, top, middle - half // 3, bottom, 2)
        fill(middle + half - 9, top, middle + half, bottom, 0)
        # Buttresses, each stepping out under a sloped cap.
        for x in (middle - half - 5, middle + half - 3):
            fill(x, top + 12, x + 8, bottom, 1 if x > middle else 2)
            for step in range(8):
                fill(x + step // 2, top + 4 + step, x + 8 - step // 2, top + 13, 1)
        # The string course over it.
        fill(middle - half - 3, top, middle + half + 3, top + 2, 3)
        fill(middle - half - 2, top + 2, middle + half + 2, top + 5, 0)
    # Courses of stone, only where the light catches them.
    for _ in range(260):
        x, y = rng.randrange(middle - 44, middle + 40), rng.randrange(110, 300)
        run = rng.randrange(3, 8)
        if (tone[y, x : x + run] >= 0).all():
            tone[y, x : x + run] = np.clip(
                tone[y, x : x + run] + rng.choice((-1, 1)), 0, 2
            )
    # The belfry: two open arches the sky shows through, the bell in them.
    for row, inset in enumerate(pointed(48, 60)):
        tone[114 + row, middle - 24 + inset : middle + 24 - inset] = -1
    for row, inset in enumerate(pointed(54, 64)):
        for x in (middle - 27 + inset, middle + 26 - inset):
            for thick in range(2):
                column = x + (thick if x < middle else -thick)
                if tone[111 + row, column] >= 0:
                    tone[111 + row, column] = 3
    fill(middle - 25, 123, middle + 25, 126, 0)
    fill(middle - 2, 126, middle + 2, 130, 0)
    # The parapet's corners, one of them down.
    for x, tall in ((middle - 40, 30), (middle + 33, 12)):
        fill(x, 108 - tall, x + 7, 108, 2 if x < middle else 1)
        if tall > 20:
            for step in range(16):
                fill(
                    x + step // 5, 92 - 30 + 16 - step, x + 7 - step // 5, 79 - step, 2
                )
    # The spire: whole to a third of its height, then one torn side of it.
    for row in range(76):
        y, half = 105 - row, 32 * (1 - row / 84)
        left, right = round(middle - half), round(middle + half)
        if row > 34:
            right = round(middle + half - (row - 34) * 1.1) + rng.randrange(-1, 2)
        if right > left:
            fill(left, y, right, y + 1, 1)
            fill(left, y, left + max(1, (right - left) // 3), y + 1, 2)
            if row % 13 == 5:
                fill(left - 1, y, left + 2, y + 1, 3)
    # Tall lancets below, and one slit under the clock.
    for x, y, wide, tall in (
        (middle - 19, 262, 11, 44), (middle + 8, 262, 11, 44), (middle - 2, 234, 4, 11),
    ):  # fmt: skip
        for row, inset in enumerate(pointed(wide, tall)):
            tone[y + row, x + inset : x + wide - inset] = 4
    colours = np.array([*map(rgb, TOWER), rgb(TOWER[0]) * 0.72])
    solid = tone >= 0
    rgba[solid, :3] = colours[tone[solid]].round()
    rgba[solid, 3] = 255
    # The clock and the bell are the ringing layer's, which draws them over
    # this one: the arches show the sky, and the face is drawn there too.
    face = dial(0)
    place = rgba[DIAL[1] : DIAL[1] + 38, DIAL[0] : DIAL[0] + 38]
    place[face[..., 3] > 0] = face[face[..., 3] > 0]
    misted(rgba, 180, 300, 0.86)
    return rgba


def dial(notches):
    """The boss's clock, its hands where they stopped, the minute hand this
    many minutes on."""
    sheet = Image.open(ASSETS / "enemies/belfry/idle.png").convert("RGBA")
    face = np.asarray(
        sheet.crop((96, 97, 148, 149)).resize((38, 38), Image.Resampling.NEAREST)
    )
    ys, xs = np.mgrid[0:38, 0:38] - 18.5
    far = np.hypot(xs, ys)
    white = (face[..., :3].min(axis=-1) > 120) & (far < 14)
    # The minute hand is the white of the column over the hub.
    minute = np.zeros_like(white)
    minute[:17, 18] = white[:17, 18]
    white &= ~minute
    angle = notches * np.pi / 30
    for row, column in zip(*np.nonzero(minute)):
        x, y = column + 0.5 - 18.5, row + 0.5 - 19
        x, y = (
            x * np.cos(angle) - y * np.sin(angle),
            x * np.sin(angle) + y * np.cos(angle),
        )
        white[int(np.floor(19 + y)), int(np.floor(18.5 + x))] = True
    rgba = np.zeros((38, 38, 4), np.uint8)
    rgba[far < 19] = (*(rgb(TOWER[0]) * 0.8).astype(int), 255)
    rgba[far < 17] = (*rgb("#A9A2B0").astype(int), 255)
    rgba[white] = (*rgb(TOWER[0]).astype(int), 255)
    for hour in range(12):
        x, y = np.cos(hour * np.pi / 6) * 14, np.sin(hour * np.pi / 6) * 14
        rgba[round(18.5 + y), round(18.5 + x)] = (*rgb(TOWER[0]).astype(int), 255)
    return rgba


def swing(time):
    """The bell's lean, in radians, `time` s into the ring: a pendulum, so it
    passes the bottom quickly and hangs at the top of each arc, set going
    hard and each arc about half the one before, then held still."""
    if time <= 0 or time >= RING_S:
        return 0.0
    start = 1 - np.exp(-time / 0.3)
    end = np.clip((RING_S - time) / 1.5, 0, 1)
    return float(
        LEAN * np.sin(math.tau * time / SWING_S) * np.exp(-time / 1.9) * start * end
    )


def turned(colours, shape, angle, pivot):
    """A sprite turned `angle` about `pivot` (its own pixels), as the pixels
    of the tile it covers when its pivot is `PIVOT`: rows, columns, colours."""
    rows, columns = np.mgrid[-12:56, -30:30]
    x, y = columns + 0.5, rows + 0.5
    cos, sin = np.cos(angle), np.sin(angle)
    u = np.floor(x * cos + y * sin + pivot[0]).astype(int)
    v = np.floor(-x * sin + y * cos + pivot[1]).astype(int)
    inside = (u >= 0) & (v >= 0) & (u < shape.shape[1]) & (v < shape.shape[0])
    inside[inside] = shape[v[inside], u[inside]]
    return (
        rows[inside] + PIVOT[1],
        columns[inside] + PIVOT[0],
        colours[v[inside], u[inside]],
    )


# A crow facing right, `x` its body and `o` its wing's edge, a little lighter.
# A perched one stands on its last row; a flying one's body is its third.
CROW = {
    "perched": ("....xx.", "...xxxx", ".xxxxx.", "xx.ox..", "....x.."),
    "up": ("o.....o", ".x...x.", "..xxxxx", ".......", "......."),
    "level": (".......", "ox...xo", "..xxxxx", ".......", "......."),
    "down": (".......", ".......", "..xxxxx", ".x...x.", "o.....o"),
    "glide": (".......", "o.....o", ".xxxxxx", ".......", "......."),
}
FLAP = ("up", "level", "down", "level")
# Where the flock sits on the tower: the spire's torn edge and its corners,
# and which way each faces there.
PERCHES = [(67, 63, 1), (93, 51, -1), (98, 55, 1), (108, 62, -1), (116, 67, 1),
           (121, 71, 1), (140, 96, -1)]  # fmt: skip


def crow(rgba, kind, x, y, facing, behind=None):
    """Draw one crow at its feet or its body, `behind` the solid pixels of
    this mask if given."""
    shape = np.array([[c != "." for c in row] for row in CROW[kind]])
    edge = np.array([[c == "o" for c in row] for row in CROW[kind]])
    if facing < 0:
        shape, edge = shape[:, ::-1], edge[:, ::-1]
    top = round(y) - (shape.shape[0] - 1 if kind == "perched" else 2)
    left = round(x) - shape.shape[1] // 2
    for row, column in zip(*np.nonzero(shape)):
        ty, tx = top + row, left + column
        if behind is not None and behind[ty, tx]:
            continue
        rgba[ty, tx] = (*rgb(CROWS[int(edge[row, column])]).astype(int), 255)


def flock(time):
    """Each crow `time` s into the ring: what it shows, where, which way it
    faces and whether the tower hides it. They burst off as the bell first
    moves, wheel once round the spire as a ragged group, and come back down
    in ones and twos."""
    rng = random.Random(262)
    birds = []
    for index, (perch_x, perch_y, facing) in enumerate(PERCHES):
        rise = 0.08 + rng.random() * 0.4
        settle = LANDINGS[index]
        spread = rng.uniform(-0.55, 0.55)
        reach = 40 + rng.uniform(-6, 10)
        height = 76 + rng.uniform(-9, 8)
        beat = rng.random()

        def wheel(at):
            # Round the spire, seen from a little below: the near side higher.
            turn = -0.6 + math.tau * (at - 0.6) / WHEEL_S + spread
            wobble = 2 * np.sin(math.tau * at / 1.4 + beat * 6)
            return (
                TOWER_X + reach * np.sin(turn),
                height - 7 * np.cos(turn) + wobble,
                np.cos(turn),
            )

        def place(at):
            if at <= rise or at >= settle + 1.3:
                return perch_x, perch_y - 1, 1.0, "perched"
            x, y, depth = wheel(at)
            if at < rise + 1.0:
                # Off the ledge in a hop, then out to the others.
                part = (at - rise) / 1.0
                ease = 1 - (1 - part) ** 2.5
                x = perch_x + (x - perch_x) * ease
                y = perch_y - 3 + (y - perch_y + 3) * ease - 6 * np.sin(np.pi * part)
                depth = 1 + (depth - 1) * ease
            if at > settle:
                part = (at - settle) / 1.3
                ease = part * part * (3 - 2 * part)
                x = x + (perch_x - x) * ease
                y = y + (perch_y - 3 - y) * ease
                depth = depth + (1 - depth) * ease
            return x, y, depth, None

        x, y, depth, kind = place(time)
        if kind is None:
            onward = place(time + 0.05)[0] - x
            gliding = np.sin(math.tau * time / 2.3 + beat * 6) < -0.4
            landing = time > settle + 1.05
            if landing:
                kind = "up"
            elif gliding and time > rise + 0.8:
                kind = "glide"
            else:
                kind = FLAP[int((time * BEATS_HZ + beat) * 4) % 4]
            facing = 1 if onward >= 0 else -1
        birds.append((kind, x, y, facing, depth < -0.15))
    return birds


def ringing(still):
    """The bell ringing by itself now and then, the crows off the tower, the
    minute hand a notch on: `FRAMES` frames at `FPS`, most of them still.

    Every frame is the whole picture this layer adds, over the tower's
    `still` image: the clock, the bell and its clapper turned about their
    pivot, behind the arch's jambs, and the crows, the tower before them on
    the far side of the spire. Only the box they cover is kept, the frames
    laid `COLUMNS` to a row: the profile's `animation` gives that box as
    `region_px`. Returns the grid and that box.
    """
    colours, shape = bell()
    # The clapper's end, under the lip, swings after the bell.
    clapper = np.zeros_like(shape)
    clapper[38:41] = shape[38:41]
    shape = shape & ~clapper
    tower = still[..., 3] > 0
    jambs = tower.copy()
    jambs[: PIVOT[1] + 3] = False
    pivot = (21, PIVOT[1] - 129)
    frames = []
    for index in range(FRAMES):
        time = index / FPS
        rgba = np.zeros((SIZE[1], SIZE[0], 4), np.uint8)
        face = dial(1 if NOTCH_S[0] <= time < NOTCH_S[1] else 0)
        place = rgba[DIAL[1] : DIAL[1] + 38, DIAL[0] : DIAL[0] + 38]
        place[face[..., 3] > 0] = face[face[..., 3] > 0]
        birds = flock(time)
        for kind, x, y, facing, hidden in birds:
            if hidden:
                crow(rgba, kind, x, y, facing, behind=tower)
        lean = swing(time)
        for part, angle in ((clapper, swing(time - 0.22)), (shape, lean)):
            rows, columns, tones = turned(colours, part, angle, pivot)
            keep = ~jambs[rows, columns]
            rgba[rows[keep], columns[keep], :3] = tones[keep]
            rgba[rows[keep], columns[keep], 3] = 255
        for kind, x, y, facing, hidden in birds:
            if not hidden:
                crow(rgba, kind, x, y, facing)
        misted(rgba, 180, 300, 0.86)
        frames.append(rgba)
    drawn = np.any([frame[..., 3] > 0 for frame in frames], axis=0)
    rows, columns = np.nonzero(drawn.any(axis=1))[0], np.nonzero(drawn.any(axis=0))[0]
    # Two pixels of air round it, for the lights' look at their neighbours.
    left, top = int(columns.min()) - 2, int(rows.min()) - 2
    right, bottom = int(columns.max()) + 3, int(rows.max()) + 3
    width, height = right - left, bottom - top
    grid = np.zeros((height * -(-FRAMES // COLUMNS), width * COLUMNS, 4), np.uint8)
    for index, frame in enumerate(frames):
        row, column = divmod(index, COLUMNS)
        grid[
            row * height : (row + 1) * height, column * width : (column + 1) * width
        ] = frame[top:bottom, left:right]
    return grid, (left, top, width, height)


def export(output):
    output = Path(output)
    output.mkdir(parents=True, exist_ok=True)
    still = tower()
    rung, (left, top, width, height) = ringing(still)
    layers = [np.asarray(sky()), row_of(0), row_of(1), still, rung]
    layers += [row_of(2), row_of(3)]
    preview = Image.new("RGBA", SIZE)
    for number, rgba in enumerate(layers, start=1):
        rgba = rgba.copy()
        rgba[rgba[..., 3] == 0, :3] = rgb(MIST)
        layer = Image.fromarray(rgba)
        layer.save(output / f"layer-{number}.png", optimize=True)
        if rgba.shape[:2] != (SIZE[1], SIZE[0]):
            first = Image.new("RGBA", SIZE)
            first.paste(layer.crop((0, 0, width, height)), (left, top))
            layer = first
        preview.alpha_composite(layer)
    print(
        f"ringing: frames {FRAMES}, fps {FPS}, columns {COLUMNS}, "
        f"region_px {{ x: {left}, y: {top}, width: {width}, height: {height} }}"
    )
    save_preview(preview, f"backdrop-{Path(output).name}")
    (output / "license.txt").write_text(
        "Derived from background/city/pink-dusk and plum-dusk by\n"
        "art/haunted/backdrop.py. The pack's own licence governs it.\n"
        "\n"
        "https://craftpix.net/file-licenses/\n"
    )
