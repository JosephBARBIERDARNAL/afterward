"""Chapter 2's platforms: the masonry of a haunted quarter.

The `haunted` colorway puts these in place of the shared sci-fi tiles, at the
same 32 px to the H: a wall of uneven ashlar 32 H by 24 H, a floor of worn
flagstones 24 H long, a corbel table under it, and quoins up the sides. The
pieces are of different lengths, so what is broken, carved or missing never
lines up twice in a view.

Stone is kept between the near-black bodies and the mist behind them, and
close to grey: the plum of the dusk is the sky's. Candles are the only warm
thing here.
"""

from __future__ import annotations

import math
import random
from pathlib import Path

import numpy as np
from PIL import Image, ImageColor

from art.ruins.tiles import PACK, TILE, Sheet, crack

WALL_SIZE = (1024, 768)
FLOOR_LENGTH = 768
CEILING_LENGTH = 640
SIDE_LENGTH = 384

INK = "#17151D"
DEEP = "#211F29"
MORTAR = "#282630"
STONE = ("#322F3A", "#36333E", "#3A3742", "#3E3B45")
STONE_LIT = "#4A4650"
STONE_LOW = "#2C2A34"
SLAB = "#696470"
SLAB_LOW = "#55505C"
SLAB_LIT = "#8C858B"
LIP = "#C9C0BC"
IRON = ("#1B1B22", "#34353E", "#5A5B64")
LICHEN = ("#5B665F", "#7E8A7C")
BRONZE = ("#31423F", "#4C655D", "#7A9486")
WAX = ("#A79C8E", "#DDD2BE")
FLAME = ("#E8873A", "#FFD98A")
STRAW = ("#4B4347", "#75685F", "#A39378", "#C6B795")
CLOTH = ("#4A3B47", "#6B5563", "#8C727D")
BONE = "#B9AEA6"


def ashlar(sheet, rng, x, y, width, height):
    """One dressed block: its face, the light on its top, the joint round it."""
    sheet.rect(x, y, width, height, MORTAR)
    tone = rng.choice(STONE)
    sheet.rect(x, y, width - 1, height - 1, tone)
    sheet.rect(x, y, width - 1, 1, STONE_LIT)
    sheet.rect(x, y + height - 2, width - 1, 1, STONE_LOW)
    # Corners knocked off, so the joints are not ruled.
    for corner in ((x, y), (x + width - 2, y), (x, y + height - 2)):
        if rng.random() < 0.45:
            sheet.dot(*corner, MORTAR)
    for _ in range(width * height // 70):
        sheet.rect(
            x + rng.randrange(1, max(2, width - 4)),
            y + rng.randrange(2, max(3, height - 2)),
            rng.randrange(1, 4),
            1,
            rng.choice((STONE_LOW, STONE_LIT)),
        )


def courses(sheet, rng, heights, widths):
    """Cover a sheet in blocks, every course its own height and bonding."""
    y = 0
    while y < sheet.height:
        height = rng.randrange(*heights)
        if sheet.height - y - height < heights[0]:
            height = sheet.height - y
        start = x = rng.randrange(sheet.width)
        while x < start + sheet.width:
            width = rng.randrange(*widths)
            if start + sheet.width - x - width < widths[0]:
                width = start + sheet.width - x
            ashlar(sheet, rng, x, y, width, height)
            x += width
        y += height


def pointed(width, height):
    """A lancet's rows: for each, how far in from either side it starts."""
    half = width / 2
    rise = min(height - 1, round(width * 0.85))
    for row in range(height):
        if row >= rise:
            yield 0
        else:
            t = 1 - (row + 0.5) / rise
            # Each side is an arc struck from the other springing point.
            yield max(0, round(half - (math.sqrt(1 - (t * 0.866) ** 2) * width - half)))


def lancet(sheet, x, y, width, height, inside=INK, frame=SLAB_LOW):
    """A pointed opening in a thin dressed surround, with its sill."""
    for row, inset in enumerate(pointed(width + 4, height + 3)):
        sheet.rect(x - 2 + inset, y - 3 + row, width + 4 - 2 * inset, 1, frame)
    for row, inset in enumerate(pointed(width, height)):
        sheet.rect(x + inset, y + row, width - 2 * inset, 1, inside)
    sheet.rect(x - 4, y + height, width + 8, 2, frame)
    sheet.rect(x - 4, y + height, width + 8, 1, SLAB)
    sheet.rect(x - 3, y + height + 2, width + 6, 1, INK)


def candle(sheet, x, base, tall, lit=True):
    """Two pixels of wax, its drip, and its flame."""
    sheet.rect(x, base - tall, 2, tall, WAX[1])
    sheet.rect(x + 1, base - tall + 1, 1, tall - 1, WAX[0])
    sheet.dot(x - 1, base - tall + 2, WAX[0])
    if lit:
        sheet.rect(x, base - tall - 3, 1, 3, FLAME[0])
        sheet.dot(x, base - tall - 1, FLAME[1])
        sheet.dot(x, base - tall - 2, FLAME[1])
    else:
        sheet.dot(x, base - tall - 1, INK)


def window(sheet, rng, x, y, kind):
    """Barred, bricked up, or broken with a little glass left in it."""
    lancet(sheet, x, y, 16, 38)
    if kind == "barred":
        for bar in (4, 8, 12):
            top = list(pointed(16, 38))
            first = next(row for row in range(38) if top[row] <= bar < 16 - top[row])
            sheet.rect(x + bar, y + first, 1, 38 - first, IRON[2])
        for rail in (14, 26):
            sheet.rect(x, y + rail, 16, 1, IRON[1])
    elif kind == "bricked":
        for row, inset in enumerate(pointed(16, 38)):
            for column in range(inset, 16 - inset):
                joint = row % 6 == 5 or (column + row // 6 % 2 * 4) % 9 == 8
                sheet.dot(x + column, y + row, INK if joint else STONE_LOW)
    else:
        sheet.rect(x + 7, y + 2, 2, 36, STONE_LOW)
        for pane in range(5):
            px, py = x + rng.choice((1, 9)), y + 12 + pane * 5
            for step in range(4):
                sheet.rect(px, py + step, 5 - step, 1, rng.choice(CLOTH[:2]))


def niche(sheet, rng, x, y, held):
    """A shallow recess: a saint with no head, an urn, or burnt candles."""
    lancet(sheet, x, y, 14, 28, inside=DEEP, frame=STONE_LIT)
    if held == "saint":
        for row in range(17):
            half = 2 + row // 5 if row > 3 else 3
            sheet.rect(x + 7 - half, y + 10 + row, 2 * half, 1, SLAB_LOW)
            sheet.dot(x + 7 - half, y + 10 + row, SLAB)
        sheet.rect(x + 6, y + 15, 1, 11, STONE_LOW)
        sheet.rect(x + 2, y + 26, 10, 2, STONE_LIT)
    elif held == "urn":
        for row, half in enumerate((2, 1, 3, 4, 4, 4, 3, 2, 1, 3)):
            sheet.rect(x + 7 - half, y + 17 + row, 2 * half, 1, SLAB_LOW)
            sheet.dot(x + 7 - half, y + 17 + row, SLAB)
    else:
        for offset, tall in ((2, 6), (6, 10), (10, 4)):
            candle(sheet, x + offset, y + 28, tall, lit=offset == 6)
        sheet.rect(x + 1, y + 27, 12, 1, WAX[0])


def anchor(sheet, x, y):
    """An iron tie-plate, the cross that holds an old wall up."""
    for step in range(-7, 8):
        for way in (1, -1):
            sheet.rect(x + step, y + step * way, 2, 2, IRON[0])
    for step in range(-6, 7):
        sheet.dot(x + step, y + step, IRON[2])
        sheet.dot(x + step, y - step, IRON[1])
    sheet.rect(x - 1, y - 1, 4, 4, IRON[0])
    sheet.rect(x, y, 2, 2, IRON[2])
    sheet.rect(x, y + 8, 1, 9, STONE_LOW)


def hole(sheet, rng, x, y):
    """Blocks fallen out of the wall, and the rubble core behind them."""
    for row in range(22):
        left = abs(row - 11) // 3 + rng.randrange(0, 3)
        right = abs(row - 10) // 3 + rng.randrange(0, 3)
        sheet.rect(x + left, y + row, 30 - left - right, 1, DEEP)
        sheet.dot(x + left, y + row, INK)
        sheet.dot(x + 30 - right, y + row, STONE_LIT)
    for _ in range(11):
        sheet.rect(x + rng.randrange(6, 21), y + rng.randrange(5, 18), 4, 2, STONE_LOW)


def wall():
    """The mass of the old quarter. Features stand on a loose grid, shuffled so
    that no row or column of them shows, and half its cells stay bare."""
    rng = random.Random(202)
    width, height = WALL_SIZE
    sheet = Sheet(width, height, MORTAR)
    courses(sheet, rng, (13, 23), (20, 47))
    # Damp, and the soot of two centuries, run down from the joints.
    for _ in range(270):
        x, y = rng.randrange(width), rng.randrange(height)
        for step in range(rng.randrange(8, 34)):
            if step % 3 != 2:
                sheet.dot(x, y + step, STONE_LOW)
    # String courses, at heights that share no rhythm.
    belts = (118, 331, 486, 702)
    for y in belts:
        sheet.rect(0, y, width, 1, INK)
        sheet.rect(0, y + 1, width, 1, SLAB)
        sheet.rect(0, y + 2, width, 3, SLAB_LOW)
        sheet.rect(0, y + 5, width, 2, DEEP)
        for _ in range(52):
            sheet.rect(rng.randrange(width), y + 1, rng.randrange(2, 7), 3, STONE[0])
    rows = [
        y
        for y in range(6, height - 60, 62)
        if not any(y - 8 < belt < y + 58 for belt in belts)
    ]
    cells = [(column * 64, row) for row in rows for column in range(width // 64)]
    rng.shuffle(cells)
    things = (
        ["barred"] * 6 + ["bricked"] * 7 + ["broken"] * 6 + ["saint"] * 4
        + ["urn"] * 3 + ["candles"] * 4 + ["anchor"] * 9 + ["hole"] * 7
        + ["crack"] * 20
    )  # fmt: skip
    for (left, y), thing in zip(cells, things, strict=False):
        x = left + rng.randrange(8, 30)
        if thing in ("barred", "bricked", "broken"):
            window(sheet, rng, x, y + 4, thing)
        elif thing in ("saint", "urn", "candles"):
            niche(sheet, rng, x, y + 8, thing)
        elif thing == "anchor":
            anchor(sheet, x + 10, y + 18)
        elif thing == "hole":
            hole(sheet, rng, x, y + 10)
        else:
            crack(sheet, rng, x, y, rng.randrange(22, 48))
    return sheet


def floor():
    """Flagstones: a pale worn lip, joints at any distance, and a carved band
    under it that comes and goes."""
    rng = random.Random(211)
    length = FLOOR_LENGTH
    sheet = Sheet(length, TILE, STONE[0])
    sheet.rect(0, 0, length, 2, LIP)
    sheet.rect(0, 2, length, 1, SLAB_LIT)
    sheet.rect(0, 3, length, 5, SLAB)
    sheet.rect(0, 8, length, 1, SLAB_LOW)
    sheet.rect(0, 9, length, 1, INK)
    sheet.rect(0, 10, length, 5, STONE_LOW)
    sheet.rect(0, 15, length, 1, MORTAR)
    x, flags = 0, []
    while x < length - 22:
        flags.append(x)
        x += rng.randrange(22, 74)
    for start, end in zip(flags, [*flags[1:], length], strict=True):
        worn = rng.random()
        if worn < 0.3:
            sheet.rect(start, 3, end - start, 5, "#625D69")
        elif worn < 0.45:
            sheet.rect(start, 3, end - start, 5, "#716B74")
        sheet.rect(start, 1, 1, 8, INK)
        sheet.rect(start + 1, 2, 1, 5, SLAB_LIT)
        # A step worn in the middle, or a corner gone.
        if worn > 0.8:
            middle = (start + end) // 2
            sheet.rect(middle - 6, 0, 12, 1, SLAB_LIT)
        elif worn > 0.62:
            for column in range(5):
                sheet.rect(end - 1 - column, 2, 1, 5 - column, DEEP)
    for _ in range(230):
        sheet.rect(
            rng.randrange(length),
            rng.randrange(3, 8),
            rng.randrange(1, 4),
            1,
            rng.choice((SLAB_LOW, "#77717A")),
        )
    # The carved band: a run of small pointed arches, or nothing.
    for start, count in ((40, 9), (216, 5), (395, 12), (610, 7)):
        for arch in range(count):
            left = start + arch * 8
            if rng.random() < 0.12:
                continue
            sheet.rect(left, 10, 7, 5, SLAB_LOW)
            sheet.rect(left + 2, 11, 3, 4, INK)
            sheet.dot(left + 3, 10, INK)
    for start, width in ((150, 34), (330, 26), (540, 44)):
        for column in range(0, width, 4):
            sheet.rect(start + column, 10, 2, 4, IRON[1])
            sheet.dot(start + column, 10, IRON[2])
    for _ in range(9):
        crack(sheet, rng, rng.randrange(length), 2, 7, INK, 9)
    # Lichen in the joints, and wax that ran over the edge.
    for _ in range(17):
        left = rng.randrange(length)
        for column in range(rng.randrange(4, 15)):
            sheet.dot(left + column, rng.randrange(1, 4), LICHEN[rng.random() < 0.5])
    for left in (106, 287, 489, 702):
        for column in range(rng.randrange(6, 11)):
            sheet.rect(left + column, 0, 1, rng.randrange(1, 6), WAX[1])
        sheet.rect(left + 2, 4, 1, 4, WAX[0])
    return sheet


def ceiling():
    """The underside: a corbel table, broken off here and there."""
    rng = random.Random(223)
    length = CEILING_LENGTH
    sheet = Sheet(length, TILE, STONE[0])
    sheet.rect(0, 3, length, 1, INK)
    sheet.rect(0, 4, length, 1, SLAB)
    sheet.rect(0, 5, length, 2, SLAB_LOW)
    sheet.rect(0, 7, length, 7, STONE_LOW)
    sheet.rect(0, 14, length, 1, SLAB_LOW)
    sheet.rect(0, 15, length, 1, INK)
    x = 0
    while x < length - 60:
        arches = rng.randrange(3, 8)
        for _ in range(arches):
            if x >= length - 12:
                break
            sheet.rect(x, 7, 12, 8, SLAB_LOW)
            sheet.rect(x, 7, 12, 1, SLAB)
            for row, inset in enumerate(pointed(8, 7)):
                sheet.rect(x + 2 + inset, 8 + row, 8 - 2 * inset, 1, INK)
            sheet.rect(x, 14, 2, 1, SLAB_LIT)
            if rng.random() < 0.16:
                sheet.rect(x, 8, 12, 7, DEEP)
                sheet.rect(x + rng.randrange(2, 6), 8, 4, 2, STONE_LIT)
            x += 12
        plain = rng.randrange(18, 70)
        if plain > 40:
            # An iron strap where the stone was mended.
            sheet.rect(x + plain // 2, 4, 5, 11, IRON[0])
            sheet.rect(x + plain // 2 + 1, 4, 2, 11, IRON[1])
            sheet.dot(x + plain // 2 + 1, 6, IRON[2])
            sheet.dot(x + plain // 2 + 1, 12, IRON[2])
        x += plain
    for _ in range(10):
        crack(sheet, rng, rng.randrange(length), 5, 9, INK, 15)
    return sheet


def side(mirrored=False):
    """Quoins up a wall's outer face, long and short."""
    rng = random.Random(227 + mirrored)
    sheet = Sheet(TILE, SIDE_LENGTH, STONE[0])
    y, long = 0, True
    while y < SIDE_LENGTH:
        height = rng.randrange(11, 19)
        if SIDE_LENGTH - y - height < 11:
            height = SIDE_LENGTH - y
        width = rng.randrange(8, 11) if long else rng.randrange(4, 6)
        sheet.rect(0, y, TILE, height, STONE[1 + long])
        sheet.rect(0, y, width, height - 1, SLAB_LOW)
        sheet.rect(0, y, width, 1, SLAB)
        sheet.rect(0, y, 1, height - 1, SLAB_LIT)
        sheet.rect(width, y, 1, height, DEEP)
        sheet.rect(0, y + height - 1, TILE, 1, INK)
        for _ in range(3):
            sheet.rect(
                rng.randrange(1, 4), y + rng.randrange(2, height - 2), 2, 1, STONE_LIT
            )
        if rng.random() < 0.2:
            sheet.rect(0, y + height - 5, 3, 4, DEEP)
        if rng.random() < 0.25:
            for row in range(height - 2):
                sheet.dot(rng.randrange(0, 3), y + row, LICHEN[0])
        y, long = y + height, not long
    if mirrored:
        sheet.rgba = sheet.rgba[:, ::-1].copy()
    return sheet


def corner():
    """Where edges meet: a carved boss, four petals worn nearly flat."""
    sheet = Sheet(TILE, TILE, INK)
    sheet.rect(1, 1, 14, 14, SLAB_LOW)
    sheet.rect(1, 1, 14, 1, SLAB_LIT)
    sheet.rect(1, 2, 1, 13, SLAB)
    sheet.rect(3, 3, 10, 10, STONE[2])
    sheet.rect(3, 3, 10, 1, DEEP)
    for x, y in ((6, 4), (6, 9), (4, 6), (9, 6)):
        sheet.rect(x, y, 4 if x == 6 else 3, 3 if x == 6 else 4, SLAB_LOW)
    for x, y in ((6, 4), (4, 6), (9, 6), (6, 9)):
        sheet.dot(x, y, SLAB)
    sheet.rect(7, 7, 2, 2, INK)
    sheet.dot(14, 14, INK)
    sheet.dot(13, 14, STONE[0])
    return sheet


def ledge():
    """The floating ledge: a stone bracketed off a wall no longer there."""
    sheet = Sheet(48, TILE)
    sheet.rgba[:] = floor().rgba[:, 396:444]
    sheet.rect(0, 1, 1, 8, INK)
    sheet.rect(47, 1, 1, 8, INK)
    alpha = np.asarray(Image.open(PACK / "green_slab.png").convert("RGBA"))[..., 3]
    sheet.rgba[..., 3] = alpha
    filled = alpha > 0
    below = np.vstack([filled[1:], np.zeros((1, 48), bool)])
    sheet.rgba[filled & ~below, :3] = ImageColor.getrgb(INK)
    return sheet


GROWN = 32
STANDING = 12


def weeds(sheet, rng, middle, blades, tall, heads):
    """Dry stalks, dark at the root, bending over toward their tips."""
    for blade in range(blades):
        x = middle + (blade - blades / 2) * 1.7
        height = max(4, round(tall * rng.uniform(0.45, 1)))
        lean = rng.uniform(-0.55, 0.55) + (blade / blades - 0.5) * 0.8
        # However far it bends, its tip stays over its own cell.
        reach = lean * (height - 1) ** 2 / height
        if abs(x + reach - middle) > 13:
            lean *= max(0, 13 - abs(x - middle)) / abs(reach)
        last = round(x)
        for step in range(height):
            tone = STRAW[min(2, step * 3 // height)]
            column = round(x + lean * step * step / height)
            # A stalk is one line: no gap where it bends.
            low, high = sorted((last, column))
            sheet.rect(low, 31 - step, high - low + 1, 1, tone)
            last = column
        if heads and blade % 2:
            sheet.rect(last - 1, 30 - height, 3, 2, STRAW[2])
            sheet.dot(last, 29 - height, STRAW[1])


def grave(sheet, middle, kind):
    """Small, pale and low: a body standing before one is still taller."""
    face, lit, low = "#77717A", "#A39B9C", "#544F5A"
    if kind == "cross":
        sheet.rect(middle - 1, 17, 3, 14, face)
        sheet.rect(middle - 4, 20, 9, 3, face)
        sheet.rect(middle - 1, 17, 1, 14, lit)
        sheet.rect(middle - 4, 20, 9, 1, lit)
    else:
        for row in range(13):
            half = (2, 4, 5)[min(row, 2)]
            lean = (12 - row) // 5 if kind == "leaning" else 0
            sheet.rect(middle - half + lean, 18 + row, 2 * half, 1, face)
            sheet.dot(middle - half + lean, 18 + row, lit)
            sheet.dot(middle + half - 1 + lean, 18 + row, low)
            if row in (4, 6, 8):
                sheet.rect(middle - 3 + lean, 18 + row, 5, 1, low)
        sheet.rect(middle - 2 + (2 if kind == "leaning" else 0), 18, 4, 1, lit)
    sheet.rect(middle - 6, 30, 13, 2, low)
    sheet.rect(middle - 5, 30, 4, 1, STRAW[1])


def standing():
    """What stands along a floor: mostly dead weeds, a few graves, candles."""
    rng = random.Random(229)
    sheet = Sheet(GROWN * STANDING, GROWN)
    middles = [cell * GROWN + 16 for cell in range(STANDING)]
    for cell, blades, tall, heads in (
        (0, 8, 13, False),
        (1, 11, 18, True),
        (2, 7, 10, False),
        (3, 9, 22, True),
        (4, 13, 12, False),
    ):
        weeds(sheet, rng, middles[cell], blades, tall, heads)
    for cell, kind in ((5, "round"), (6, "leaning"), (7, "cross")):
        grave(sheet, middles[cell], kind)
        weeds(sheet, rng, middles[cell] + 7, 3, 6, False)
    for cell, candles in (
        (8, ((-5, 4), (-1, 8), (4, 5))),
        (9, ((-2, 5), (2, 3))),
        (10, ((-7, 3), (-3, 6), (1, 10), (5, 5))),
    ):
        middle = middles[cell]
        for offset, tall in candles:
            candle(sheet, middle + offset, 31, tall, lit=tall != 3)
        sheet.rect(middle - 7, 31, 15, 1, WAX[0])
        sheet.rect(middle - 4, 30, 8, 1, WAX[0])
    # Dead leaves, blown into a heap.
    for _ in range(26):
        offset = rng.randrange(-11, 12)
        sheet.rect(
            middles[11] + offset,
            31 - rng.randrange(0, max(1, 5 - abs(offset) // 3)),
            2,
            1,
            rng.choice((*STRAW[:3], CLOTH[1])),
        )
    return sheet


HANG = (32, 64)
HANGING = 10


def chain(sheet, x, length):
    for y in range(length):
        link = y % 6
        if link < 4:
            sheet.dot(x - 1, y, IRON[1])
            sheet.dot(x + 1, y, IRON[0])
            if link in (0, 3):
                sheet.dot(x, y, IRON[2])
        else:
            sheet.dot(x, y, IRON[1])


def root(sheet, rng, x, length):
    for y in range(length):
        sheet.dot(x, y, STRAW[0])
        if y < length * 0.6:
            sheet.dot(x + 1, y, STRAW[1])
        if rng.random() < 0.35:
            x += rng.choice((-1, 1))
        if rng.random() < 0.13:
            way = rng.choice((-1, 1))
            for step in range(rng.randrange(3, 8)):
                sheet.dot(x + way * step, y + step, STRAW[0])


def cloth(sheet, rng, left, width, length):
    """A rag nailed up by its corners: it sags, narrows and ends in tatters."""
    hem = [0] * width
    tatter = length
    for column in range(width):
        if column % 3 == 0:
            tatter = length - rng.randrange(0, length // 2)
        edge = min(column, width - 1 - column) / (width / 2)
        hem[column] = round(tatter * (0.35 + 0.65 * min(1, edge * 1.8)))
    for column in range(width):
        across = column / (width - 1) * 2 - 1
        sag = round(3 * (1 - across * across))
        for y in range(sag, hem[column] + sag):
            # It drifts to one side as it falls, as if the air moved.
            x = left + column + round(math.sin(y / 11) * y / 12)
            fold = (column + y // 9) % 6
            sheet.dot(x, y, CLOTH[2 if fold < 1 else 0 if fold > 3 else 1])
    sheet.rect(left - 1, 0, 2, 2, IRON[2])
    sheet.rect(left + width - 1, 0, 2, 2, IRON[2])


def hanging():
    """What hangs under a slab: chains, roots, torn cloth, a web."""
    rng = random.Random(233)
    sheet = Sheet(HANG[0] * HANGING, HANG[1])
    middles = [cell * HANG[0] + 16 for cell in range(HANGING)]
    chain(sheet, middles[0] - 3, 40)
    chain(sheet, middles[0] + 5, 22)
    chain(sheet, middles[1], 30)
    # A hand bell on the end of it, green with age.
    for row, half in enumerate((2, 3, 4, 4, 4, 4, 5, 7)):
        sheet.rect(middles[1] - half, 30 + row, 2 * half + 1, 1, BRONZE[1])
        sheet.dot(middles[1] - half, 30 + row, BRONZE[2])
        sheet.dot(middles[1] + half, 30 + row, BRONZE[0])
    sheet.rect(middles[1], 38, 1, 2, IRON[0])
    chain(sheet, middles[2], 54)
    for cell, roots in (
        (3, ((-6, 20), (-1, 34), (4, 15), (8, 25))),
        (4, ((-3, 14), (2, 22))),
        (5, ((-8, 12), (-4, 28), (1, 44), (5, 30), (9, 10))),
    ):
        for offset, length in roots:
            root(sheet, rng, middles[cell] + offset, length)
    cloth(sheet, rng, middles[6] - 10, 19, 30)
    cloth(sheet, rng, middles[7] - 8, 15, 40)
    cloth(sheet, rng, middles[8] - 12, 23, 20)
    # A web slung from three threads, sagging between them.
    web, middle = "#8F8892", middles[9]
    for offset in (-12, 0, 12):
        for y in range(18 if offset == 0 else 12):
            sheet.dot(middle + offset * (1 - y / 18), y, web)
    for level, reach in ((3, 10), (7, 7), (11, 4)):
        for x in range(-reach, reach + 1):
            sag = round(3 * math.sin(abs(x) / reach * math.pi))
            sheet.dot(middle + x, level + sag, web)
    return sheet


def oculus():
    """In place of the fan in a wall: a round window in its square of dressed
    stone, the tracery whole and the glass gone. The sheet keeps the fan's
    four frames, all alike."""
    cell = Sheet(32, 32, INK)
    cell.rect(1, 1, 30, 30, STONE[3])
    cell.rect(1, 1, 30, 1, SLAB_LOW)
    cell.rect(1, 1, 1, 30, STONE_LIT)
    for x, y in ((3, 3), (27, 3), (3, 27), (27, 27)):
        cell.rect(x, y, 2, 2, DEEP)
    ys, xs = np.mgrid[0:32, 0:32] - 15.5
    far = np.hypot(xs, ys)
    for radius, colour in (
        (15.6, INK),
        (14.6, SLAB_LOW),
        (12.6, STONE_LOW),
        (11.4, INK),
    ):
        cell.rgba[far < radius] = (*ImageColor.getrgb(colour), 255)
    lit = (far < 14.6) & (far >= 13.4) & (xs + ys < -4)
    cell.rgba[lit, :3] = ImageColor.getrgb(SLAB)
    angle = np.arctan2(ys, xs)
    petals = np.abs(np.hypot(xs, ys) - 7.4 - 2.6 * np.cos(4 * angle)) < 0.75
    spokes = (np.minimum(np.abs(xs), np.abs(ys)) < 0.9) & (far > 9.6)
    cell.rgba[(petals | spokes) & (far < 11.8), :3] = ImageColor.getrgb(SLAB_LOW)
    cell.rgba[far < 2.4, :3] = ImageColor.getrgb(SLAB_LOW)
    sheet = Sheet(128, 32)
    sheet.rgba[:] = np.tile(cell.rgba, (1, 4, 1))
    return sheet


def candle_bar():
    """In place of the tube under a platform: an iron bar of candles."""
    sheet = Sheet(48, TILE)
    for x in (6, 24, 41):
        sheet.rect(x, 0, 1, 10, IRON[1])
    sheet.rect(2, 10, 44, 2, IRON[0])
    sheet.rect(3, 10, 42, 1, IRON[2])
    for x, tall in ((4, 3), (11, 5), (18, 4), (28, 5), (35, 3), (43, 4)):
        candle(sheet, x, 10, tall)
        sheet.rect(x - 1, 12, 4, 1, IRON[1])
    return sheet


def lantern():
    """In place of the caged lamp: a pointed iron lantern on its chain."""
    sheet = Sheet(32, 64)
    chain(sheet, 16, 36)
    for row in range(6):
        sheet.rect(16 - row, 35 + row, 2 * row + 1, 1, IRON[0])
        sheet.dot(16 - row, 35 + row, IRON[2])
    sheet.rect(10, 41, 13, 1, IRON[2])
    sheet.rect(11, 42, 11, 13, IRON[0])
    for x in (12, 17):
        sheet.rect(x, 44, 4, 10, FLAME[0])
        sheet.rect(x + 1, 43, 2, 1, FLAME[0])
        sheet.rect(x + 1, 47, 2, 6, FLAME[1])
    sheet.rect(10, 55, 13, 2, IRON[1])
    sheet.rect(14, 57, 5, 1, IRON[0])
    return sheet


def facade():
    """The buildings a gangway runs between, at 48 px to the H: 16 H of them
    before they come round again, most of it blind wall."""
    rng = random.Random(239)
    sheet = Sheet(768, 576, MORTAR)
    courses(sheet, rng, (16, 27), (26, 58))
    cells = [(column * 96, row * 96) for row in range(6) for column in range(8)]
    rng.shuffle(cells)
    things = (
        ["barred"] * 3 + ["broken"] * 3 + ["bricked"] * 4
        + ["candles"] * 2 + ["saint"] + ["crack"] * 9
    )  # fmt: skip
    for (left, top), thing in zip(cells, things, strict=False):
        x, y = left + rng.randrange(10, 60), top + rng.randrange(6, 34)
        if thing in ("candles", "saint"):
            niche(sheet, rng, x, y, thing)
        elif thing == "crack":
            crack(sheet, rng, x, y, rng.randrange(24, 52))
        else:
            window(sheet, rng, x, y, thing)
    return sheet


def export(output):
    """Write the surfaces, the replaced props and the growth under `output`."""
    surfaces = Path(output) / "surfaces/textures/haunted"
    for name, sheet in (
        ("wall", wall()),
        ("floor", floor()),
        ("ceiling", ceiling()),
        ("side_left", side()),
        ("side_right", side(mirrored=True)),
        ("standing", standing()),
        ("hanging", hanging()),
    ):
        sheet.save(surfaces / f"{name}.png")
    props = Path(output) / "props/haunted"
    for name, sheet in (
        ("corner", corner()),
        ("ledge", ledge()),
        ("oculus", oculus()),
        ("candle_bar", candle_bar()),
        ("lantern", lantern()),
        ("facade", facade()),
    ):
        sheet.save(props / f"{name}.png")
