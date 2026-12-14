"""Chapter 4's platforms: the cut rock of the Cobalt Quarry.

The `quarry` colorway puts these in place of the shared sci-fi tiles, at the
same 32 px to the H. The wall, 32 H by 24 H, is living rock rather than masonry:
beds of uneven thickness, bent and broken by faults, with faces sawn flat across
them that still carry their drill holes. Galleries, bolts, cramps and surveyors'
chalk are what the miners left. The floor, 24 H long, is dressed stone with a
tram rail let into it here and there.

Rock is slate and plain grey by turns, between the near-black golems and the
pale dust behind them. The crystal left in it is thin and dull: the seam in a
golem is the only bright blue, or orange, in the chapter.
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

INK = "#14181F"
DEEP = "#1F252E"
JOINT = "#2B323C"
STONE = ("#454F5D", "#4C5562", "#545961", "#58565A", "#495465", "#51555C")
STONE_LIT = "#717981"
STONE_LOW = "#39414D"
SAWN = ("#5E666F", "#6C747B", "#4A525E")
SLAB = ("#5F666E", "#7A8085", "#9B9E9D")
LIP = "#DAD9D0"
IRON = ("#1B1E24", "#3B4149", "#6F767D", "#B9BEC0")
RUST = ("#443C39", "#6A5B52")
WOOD = ("#292626", "#443F3B", "#615A52", "#847B6F")
VEIN = ("#2F415C", "#425C80", "#6380A3")
CHALK = "#9DA1A0"
LAMP = ("#CDBD97", "#F1E9D2")


def waves(length, rng, reach, count=4):
    """A line that wanders by about `reach` and meets itself at both ends."""
    along = np.arange(length) / length * math.tau
    line = np.zeros(length)
    for _ in range(count):
        turns = rng.randrange(1, 7)
        line += np.sin(along * turns + rng.uniform(0, math.tau)) / math.sqrt(turns)
    return line * reach / math.sqrt(count)


def broken_line(length, rng, reach):
    """A line in straight runs, each off at its own slant, closed on itself."""
    stops = [0]
    while stops[-1] < length - 60:
        stops.append(stops[-1] + rng.randrange(24, 90))
    drift = [0.0] + [rng.uniform(-reach, reach) for _ in stops[1:]]
    return np.interp(np.arange(length), [*stops, length], [*drift, 0.0])


def rock(width, height, seed, thickness=(12, 46), faults=5):
    """A sheet of bedded rock, every bed its own tone, stepped at each fault."""
    rng = random.Random(seed)
    sheet = Sheet(width, height, STONE[0])
    ys, xs = np.mgrid[0:height, 0:width]
    level = ys + waves(width, rng, 9)[None, :]
    throws = [rng.choice((-1, 1)) * rng.randrange(9, 24) for _ in range(faults - 1)]
    throws.append(-sum(throws))
    broken = np.zeros((height, width), bool)
    for number, throw in enumerate(throws):
        middle = (number + rng.uniform(0.2, 0.8)) * width / faults
        # A fault leans, and comes back to where it was at the foot of the sheet.
        line = middle + broken_line(height, rng, 22)
        level = level + np.where(xs >= line[:, None], throw, 0)
        broken |= np.abs(xs - line[:, None]) < 0.9
    beds = [0]
    while beds[-1] < height - thickness[1]:
        beds.append(beds[-1] + rng.randrange(*thickness))
    level = np.floor(level).astype(int) % height
    bed = np.searchsorted(beds, level, side="right") - 1
    into = level - np.array(beds)[bed]
    picks, last = [], -1
    for _ in beds:
        last = rng.choice([tone for tone in range(len(STONE)) if tone != last])
        picks.append(last)
    tones = np.array([ImageColor.getrgb(tone) for tone in STONE])
    sheet.rgba[..., :3] = tones[np.array(picks)[bed]]
    # Some beds are finely leaved; the others are plain.
    leaved = np.array([rng.random() < 0.4 for _ in beds])[bed]
    spacing = np.array([rng.choice((4, 5, 7)) for _ in beds])[bed]
    noise = np.random.default_rng(seed).random((height, width // 12 + 1))
    dashes = np.repeat(noise, 12, axis=1)[:, :width] < 0.55
    sheet.rgba[leaved & dashes & (into % spacing == 3), :3] = ImageColor.getrgb(
        STONE_LOW
    )
    sheet.rgba[into == 1, :3] = ImageColor.getrgb(STONE_LIT)
    sheet.rgba[(into == 0) | broken, :3] = ImageColor.getrgb(JOINT)
    # Upright joints, each held to the one bed it splits.
    for _ in range(width * height // 9000):
        x, y = rng.randrange(width), rng.randrange(height)
        home = bed[y, x]
        for way in (-1, 1):
            row = y
            while bed[row % height, x] == home and abs(row - y) < 60:
                sheet.dot(x, row, JOINT)
                sheet.dot(x + 1, row, STONE_LIT)
                row += way
    for _ in range(width * height // 260):
        sheet.rect(
            rng.randrange(width), rng.randrange(height), rng.randrange(1, 4), 1,
            rng.choice((STONE_LOW, STONE_LOW, STONE_LIT)),
        )  # fmt: skip
    return sheet


def sawn(sheet, rng, x, y, width, height, spacing=8):
    """A face cut back flat across the beds, in two or three bays that stop at
    benches of their own. The beds still show in it, paler for being fresh, and
    so does the half of each drill hole it was split along."""
    left = x
    while left < x + width:
        wide = rng.randrange(38, 80)
        if x + width - left - wide < 30:
            wide = x + width - left
        tall = round(height * rng.choice((0.55, 0.7, 0.85, 1)))
        rows = np.arange(y, y + tall) % sheet.height
        columns = np.arange(left, left + wide) % sheet.width
        face = sheet.rgba[np.ix_(rows, columns)].astype(float)
        fresh = np.array(ImageColor.getrgb(SAWN[0]))
        face[..., :3] += (fresh - face[..., :3]) * 0.62
        sheet.rgba[np.ix_(rows, columns)] = face.round().astype(np.uint8)
        for _ in range(wide * tall // 60):
            column = left + rng.randrange(wide - 4)
            row = y + rng.randrange(2, tall - 5)
            tone = rng.choice((SAWN[2], SAWN[1]))
            for step in range(rng.randrange(2, 5)):
                sheet.dot(column + step, row + step, tone)
        hole = left + rng.randrange(4, spacing + 2)
        while hole < left + wide - 4:
            # Holes were drilled a row at a time, so most begin at the top and
            # a few only start again lower down.
            start = 0 if rng.random() < 0.8 else tall // 3
            deep = round((tall - start) * rng.choice((0.25, 0.4, 0.6, 0.8)))
            sheet.rect(hole, y + start, 1, deep, STONE_LOW)
            sheet.rect(hole + 1, y + start, 1, deep, SAWN[1])
            hole += spacing * rng.choice((1, 1, 1, 2)) + rng.choice((-1, 0, 1))
        sheet.rect(left, y - 1, wide, 2, INK)
        sheet.rect(left, y + 1, wide, 2, SAWN[2])
        sheet.rect(left, y, 1, tall, INK)
        sheet.rect(left + wide - 1, y, 1, tall, STONE_LIT)
        sheet.rect(left, y + tall, wide, 1, SLAB[1])
        sheet.rect(left, y + tall + 1, wide, 2, SLAB[0])
        sheet.rect(left, y + tall + 3, wide, 1, INK)
        if rng.random() < 0.6:
            # A block or two squared off and never sent up.
            block = left + rng.randrange(3, max(4, wide - 34))
            for _ in range(rng.randrange(1, 3)):
                run, rise = rng.randrange(12, 19), rng.randrange(8, 14)
                sheet.rect(block - 1, y + tall - rise - 1, run + 2, rise + 1, INK)
                sheet.rect(block, y + tall - rise, run, rise, SLAB[0])
                sheet.rect(block, y + tall - rise, run, 1, SLAB[1])
                sheet.rect(block + run - 2, y + tall - rise, 2, rise, STONE[1])
                block += run + 1
        left += wide


def vein(sheet, rng, x, y, length, slope):
    """A thread of crystal across the beds, swelling to a blunt pocket."""
    pocket = rng.randrange(18, 40)
    for step in range(length):
        sheet.dot(x, y, VEIN[1])
        sheet.dot(x, y + 1, VEIN[0])
        if rng.random() < 0.14:
            sheet.dot(x, y, VEIN[2])
        pocket -= 1
        if pocket == 0:
            half = rng.randrange(2, 4)
            sheet.rect(x - half, y - half + 1, 2 * half + 1, 2 * half, VEIN[0])
            sheet.rect(x - half + 1, y - half + 1, half, 2 * half - 1, VEIN[1])
            sheet.rect(x - half + 1, y - half + 1, half, 1, VEIN[2])
            pocket = rng.randrange(30, 80)
        x += 1
        if rng.random() < abs(slope):
            y += 1 if slope > 0 else -1


def prop_set(sheet, x, y, width, height, post=6):
    """Two props and the cap across them, wedged tight."""
    for left in (x, x + width - post):
        sheet.rect(left - 1, y + 5, post + 2, height - 5, INK)
        sheet.rect(left, y + 5, post, height - 5, WOOD[1])
        sheet.rect(left + 1, y + 5, post - 3, height - 5, WOOD[2])
        sheet.rect(left + 1, y + 5, 1, height - 5, WOOD[3])
        for mark in range(y + 12, y + height - 4, 11):
            sheet.rect(left + 2 + mark % 2, mark, 1, 5, WOOD[1])
    sheet.rect(x - 4, y - 1, width + 8, 8, INK)
    sheet.rect(x - 3, y, width + 6, 6, WOOD[1])
    sheet.rect(x - 3, y, width + 6, 1, WOOD[3])
    sheet.rect(x - 3, y + 1, width + 6, 3, WOOD[2])
    for left in (x + 1, x + width - post + 1):
        sheet.rect(left, y, 3, 6, IRON[1])
        sheet.rect(left, y, 3, 1, IRON[2])


def gallery(sheet, rng, x, y, kind):
    """The mouth of a gallery: open on the next set of props, boarded, or
    fallen in."""
    width, height = 40, 42
    sheet.rect(x + 5, y + 5, width - 10, height - 5, INK)
    if kind == "open":
        for inset, tone in ((9, WOOD[1]), (14, WOOD[0])):
            sheet.rect(x + inset, y + inset - 1, 2, height - 2 * inset + 9, tone)
            sheet.rect(x + width - inset - 2, y + inset - 1, 2, 51 - 2 * inset, tone)
            sheet.rect(x + inset - 1, y + inset - 2, width - 2 * inset + 2, 2, tone)
        for step in range(10):
            for way in (-1, 1):
                sheet.dot(x + 20 + way * (2 + step // 2), y + 32 + step, IRON[2])
    elif kind == "boarded":
        for top in (10, 18, 25, 34):
            lean = rng.choice((-2, -1, 1, 2))
            for column in range(34):
                level = y + top + round(lean * column / 33)
                sheet.rect(x + 3 + column, level, 1, 5, WOOD[1])
                sheet.dot(x + 3 + column, level, WOOD[3])
                sheet.dot(x + 3 + column, level + 5, INK)
            for nail in (6, 33):
                sheet.dot(x + nail, y + top + 2, IRON[2])
    else:
        for _ in range(34):
            left = rng.randrange(6, width - 12)
            rise = round(24 - abs(left - 16) * 0.8)
            top = y + height - 4 - rng.randrange(0, max(1, rise))
            tone = rng.choice(STONE[:4])
            sheet.rect(x + left, top, 6, 4, tone)
            sheet.rect(x + left, top, 5, 1, STONE_LIT)
            sheet.rect(x + left, top + 4, 6, 1, INK)
    prop_set(sheet, x, y, width, height)
    sheet.rect(x - 2, y + height, width + 4, 2, SLAB[0])
    sheet.rect(x - 2, y + height, width + 4, 1, SLAB[1])


def bolt(sheet, x, y):
    """A rock bolt's plate, the rust run out from under it."""
    sheet.rect(x, y, 7, 7, INK)
    sheet.rect(x + 1, y + 1, 5, 5, IRON[1])
    sheet.rect(x + 1, y + 1, 5, 1, IRON[2])
    sheet.rect(x + 3, y + 3, 2, 2, IRON[2])
    sheet.rect(x + 3, y + 7, 1, 6, RUST[0])


def cramp(sheet, x, y, length=15):
    """An iron staple across a crack."""
    sheet.rect(x, y, length, 3, INK)
    sheet.rect(x, y, length, 2, IRON[1])
    sheet.rect(x, y, length, 1, IRON[2])
    for end in (x, x + length - 2):
        sheet.rect(end, y, 2, 5, IRON[1])


def ladder(sheet, x, y, length):
    """Rungs stapled up a face, one or two gone."""
    for rail in (x, x + 9):
        sheet.rect(rail, y, 1, length, IRON[2])
        sheet.rect(rail + 1, y, 1, length, INK)
    for number, rung in enumerate(range(y + 3, y + length, 6)):
        if number % 7 != 4:
            sheet.rect(x + 2, rung, 7, 1, IRON[2])
            sheet.rect(x + 2, rung + 1, 7, 1, INK)


def chalk(sheet, rng, x, y, kind):
    """Surveyors' marks: a level, a tally, a block to take out."""
    if kind == "level":
        sheet.rect(x, y + 5, 26, 1, CHALK)
        for step in range(5):
            sheet.rect(x + 9 + step, y + step, 9 - 2 * step, 1, CHALK)
    elif kind == "tally":
        for mark in range(4):
            sheet.rect(x + mark * 4, y + mark % 2, 1, 9, CHALK)
        for step in range(15):
            sheet.dot(x - 1 + step, y + 7 - step // 3, CHALK)
    else:
        for column in range(0, 34, 5):
            sheet.rect(x + column, y, 3, 1, CHALK)
            sheet.rect(x + column, y + 20, 3, 1, CHALK)
        for row in range(0, 20, 5):
            sheet.rect(x, y + row, 1, 3, CHALK)
            sheet.rect(x + 34, y + row, 1, 3, CHALK)
        for step in range(7):
            sheet.dot(x + 14 + step, y + 7 + step, CHALK)
            sheet.dot(x + 20 - step, y + 7 + step, CHALK)


def wall():
    """The mass of the quarry. The sawn faces are placed by hand, the rest is
    scattered over a loose grid between them, and most of the rock stays bare."""
    rng = random.Random(404)
    width, height = WALL_SIZE
    sheet = rock(width, height, 404)
    for x, y, length, slope in (
        (40, 250, 250, 0.32), (560, 130, 210, -0.4), (330, 560, 280, 0.2),
        (760, 690, 190, -0.3), (860, 330, 130, 0.5),
    ):  # fmt: skip
        vein(sheet, rng, x, y, length, slope)
    faces = (
        (90, 40, 150, 88), (418, 96, 92, 120), (700, 22, 196, 62),
        (232, 330, 178, 74), (592, 350, 110, 104), (884, 470, 104, 136),
        (40, 560, 128, 92), (470, 640, 206, 70),
    )  # fmt: skip
    taken = []
    for x, y, wide, tall in faces:
        sawn(sheet, rng, x, y, wide, tall, rng.choice((7, 8, 9, 11)))
        taken.append((x, y, x + wide, y + tall))
    for x, y, length in ((262, 34, 118), (812, 120, 92), (430, 452, 150)):
        ladder(sheet, x, y, length)
        taken.append((x, y, x + 12, y + length))
    cells = [(column * 73, row * 64) for row in range(12) for column in range(14)]
    rng.shuffle(cells)
    things = (
        ["open"] * 4 + ["boarded"] * 3 + ["fallen"] * 3 + ["bolt"] * 13
        + ["cramp"] * 9 + ["level"] * 3 + ["tally"] * 3 + ["block"] * 3
    )  # fmt: skip
    for left, top in cells:
        if not things:
            break
        x, y = left + rng.randrange(4, 24), top + rng.randrange(4, 18)
        if any(a - 50 < x < c + 8 and b - 50 < y < d + 8 for a, b, c, d in taken):
            continue
        thing = things.pop(0)
        if thing in ("open", "boarded", "fallen"):
            gallery(sheet, rng, x, y, thing)
        elif thing == "bolt":
            bolt(sheet, x + 8, y + 8)
            if rng.random() < 0.5:
                bolt(sheet, x + 30, y + 12)
        elif thing == "cramp":
            crack(sheet, rng, x + 18, y + 2, 34, INK)
            cramp(sheet, x + 10, y + 12)
        else:
            chalk(sheet, rng, x, y + 6, thing)
    return sheet


def rail(sheet, rng, start, width):
    """A tram rail let into the floor: it is what one stands on there."""
    sheet.rect(start, 0, width, 1, IRON[3])
    sheet.rect(start, 1, width, 1, "#8F969B")
    sheet.rect(start, 2, width, 1, IRON[1])
    # Ballast between the sleepers, close to them in tone: stripes would read
    # as a warning painted on the edge.
    sheet.rect(start, 3, width, 5, STONE[0])
    for _ in range(width // 2):
        left, top = start + rng.randrange(width - 2), rng.randrange(3, 8)
        sheet.rect(left, top, 2, 1, rng.choice((STONE_LOW, STONE_LIT, SLAB[0])))
    x = start + 3
    while x < start + width - 9:
        sheet.rect(x, 3, 9, 5, "#57524D")
        sheet.rect(x, 3, 9, 1, WOOD[3])
        sheet.rect(x, 7, 9, 1, WOOD[1])
        sheet.rect(x + 3, 2, 3, 2, IRON[2])
        x += rng.choice((14, 15, 17))
    for x in range(start + 40, start + width - 20, 71):
        sheet.rect(x, 0, 1, 2, INK)
        sheet.rect(x - 4, 1, 9, 2, IRON[2])
    for end in (start - 1, start + width):
        sheet.rect(end, 0, 1, 9, INK)


def floor():
    """Dressed blocks at any length, a pale dusty lip, half drill holes down
    the edge of some, the tram's rail along others."""
    rng = random.Random(411)
    length = FLOOR_LENGTH
    sheet = Sheet(length, TILE, STONE[0])
    sheet.rgba[9:] = rock(length, 256, 411, (4, 9), 3).rgba[40:47]
    sheet.rect(0, 0, length, 2, LIP)
    sheet.rect(0, 2, length, 1, SLAB[2])
    x = 0
    while x < length:
        run = rng.randrange(26, 96)
        if length - x - run < 26:
            run = length - x
        face = rng.choice((SLAB[0], "#666B70", "#6C6C6C", SLAB[0]))
        sheet.rect(x, 3, run, 5, face)
        if rng.random() < 0.55:
            for hole in range(x + 4, x + run - 3, 6):
                deep = rng.choice((3, 4, 5, 5))
                sheet.rect(hole, 3, 1, deep, STONE_LOW)
                sheet.rect(hole + 1, 3, 1, deep, SLAB[1])
        else:
            for _ in range(run // 6):
                left = x + rng.randrange(1, run - 3)
                for step in range(3):
                    sheet.dot(left + step, 4 + step, rng.choice((SLAB[1], STONE[2])))
        sheet.rect(x, 1, 1, 8, INK)
        sheet.rect(x + 1, 2, 1, 6, SLAB[2])
        if rng.random() < 0.3:
            for column in range(6):
                sheet.rect(x + run - 1 - column, 2, 1, 6 - column, DEEP)
        x += run
    sheet.rect(0, 8, length, 1, INK)
    for x, reach in ((66, 15), (318, 11), (604, 17)):
        # A vein running out through the edge.
        for step in range(reach):
            sheet.dot(x + step, 3 + step * 12 // reach, VEIN[1])
            sheet.dot(x + step, 4 + step * 12 // reach, VEIN[0])
    for start, width in ((128, 166), (430, 118), (664, 74)):
        rail(sheet, rng, start, width)
    return sheet


def ceiling():
    """The underside: rock broken off along its beds, held up by lagging
    boards and bolts, the drill holes of the next cut showing as dots."""
    rng = random.Random(417)
    length = CEILING_LENGTH
    sheet = Sheet(length, TILE, STONE_LOW)
    sheet.rgba[:] = rock(length, 256, 417, (5, 11), 3).rgba[80:96]
    x = 0
    while x < length:
        run = rng.randrange(16, 62)
        if length - x - run < 16:
            run = length - x
        low = rng.choice((0, 1, 1, 2))
        sheet.rect(x, 9, run, 6, rng.choice((SLAB[0], STONE_LIT, "#565C64")))
        sheet.rect(x, 9, run, 1, SLAB[1])
        sheet.rect(x, 8, run, 1, INK)
        sheet.rect(x, 15 - low, run, 1 + low, INK)
        sheet.rect(x, 9, 1, 7, INK)
        for hole in range(x + 5, x + run - 3, 7):
            if rng.random() < 0.5:
                sheet.rect(hole, 11, 2, 2, INK)
        x += run
    for start, width in ((54, 96), (262, 62), (404, 128)):
        sheet.rect(start, 7, width, 9, INK)
        sheet.rect(start, 8, width, 3, WOOD[2])
        sheet.rect(start, 8, width, 1, WOOD[3])
        board = start
        while board < start + width - 3:
            run = min(rng.randrange(5, 12), start + width - board)
            sheet.rect(board, 11, run - 1, 4, rng.choice((WOOD[1], WOOD[2])))
            board += run
        for end in (start + 3, start + width - 8):
            sheet.rect(end, 6, 5, 9, IRON[1])
            sheet.rect(end, 6, 1, 9, IRON[2])
            sheet.dot(end + 2, 12, IRON[3])
    for x in (20, 196, 352, 570, 610):
        sheet.rect(x, 7, 8, 8, INK)
        sheet.rect(x + 1, 8, 6, 6, IRON[1])
        sheet.rect(x + 1, 8, 6, 1, IRON[2])
        sheet.rect(x + 3, 10, 2, 3, IRON[2])
    return sheet


def side(mirrored=False):
    """A wall's outer face: split down its drill holes, so it stands fluted,
    and broken at every bench."""
    rng = random.Random(431 + mirrored)
    sheet = Sheet(TILE, SIDE_LENGTH, STONE[0])
    sheet.rgba[:] = rock(256, SIDE_LENGTH, 431 + mirrored, (9, 30), 2).rgba[:, 60:76]
    y = 0
    while y < SIDE_LENGTH:
        height = rng.randrange(22, 62)
        if SIDE_LENGTH - y - height < 22:
            height = SIDE_LENGTH - y
        shift = rng.choice((0, 0, 1))
        for x, tone in enumerate(
            (SLAB[2], SLAB[1], SLAB[0], STONE_LOW, SLAB[1], SLAB[0], STONE_LOW)
        ):
            sheet.rect(x + shift, y, 1, height, tone)
        if shift:
            sheet.rect(0, y, 1, height, SLAB[1])
        # The hole stopped short, and below it the rock broke as it liked.
        short = rng.randrange(6, 15)
        sheet.rect(2, y + height - short, 6, short, SLAB[0])
        for _ in range(short // 2):
            sheet.rect(
                rng.randrange(1, 6), y + height - rng.randrange(1, short), 2, 1,
                rng.choice((STONE_LOW, SLAB[1])),
            )  # fmt: skip
        sheet.rect(7 + shift, y, 1, height, INK)
        sheet.rect(0, y, 8, 1, INK)
        sheet.rect(0, y + 1, 7, 1, SLAB[2])
        y += height
    for y in (88, 290):
        sheet.rect(0, y, 11, 5, INK)
        sheet.rect(0, y + 1, 10, 3, IRON[1])
        sheet.rect(0, y + 1, 10, 1, IRON[2])
        sheet.rect(7, y + 2, 2, 1, IRON[3])
    for step in range(13):
        sheet.rect(step // 2, 190 + step, 2, 1, VEIN[1])
    if mirrored:
        sheet.rgba = sheet.rgba[:, ::-1].copy()
    return sheet


def corner():
    """Where edges meet: a squared block, strapped, with the iron eye it was
    lowered by."""
    sheet = Sheet(TILE, TILE, INK)
    sheet.rect(1, 1, 14, 14, SLAB[0])
    sheet.rect(1, 1, 14, 1, LIP)
    sheet.rect(1, 2, 1, 13, SLAB[2])
    sheet.rect(14, 2, 1, 13, STONE_LOW)
    sheet.rect(2, 14, 13, 1, STONE_LOW)
    for x, y in ((4, 3), (10, 12), (3, 12), (11, 4)):
        sheet.rect(x, y, 2, 1, SLAB[1])
    sheet.rect(1, 6, 14, 4, IRON[1])
    sheet.rect(1, 6, 14, 1, IRON[2])
    sheet.rect(1, 10, 14, 1, INK)
    sheet.rect(6, 4, 4, 8, INK)
    sheet.rect(7, 5, 2, 6, IRON[2])
    sheet.dot(7, 5, IRON[3])
    sheet.rect(7, 7, 2, 2, INK)
    return sheet


def ledge():
    """The floating ledge: one block left in its straps."""
    sheet = Sheet(48, TILE)
    sheet.rgba[:] = rock(256, 256, 443, (5, 9), 2).rgba[60:76, 20:68]
    sheet.rect(0, 0, 48, 2, LIP)
    sheet.rect(0, 2, 48, 1, SLAB[2])
    sheet.rect(0, 3, 48, 6, SLAB[0])
    for hole in range(3, 47, 6):
        sheet.rect(hole, 3, 1, 6, STONE_LOW)
        sheet.rect(hole + 1, 3, 1, 6, SLAB[1])
    sheet.rect(0, 9, 48, 1, INK)
    for x in (8, 36):
        sheet.rect(x - 1, 2, 6, 14, INK)
        sheet.rect(x, 2, 4, 14, IRON[1])
        sheet.rect(x, 2, 1, 14, IRON[2])
        sheet.dot(x + 2, 5, IRON[3])
        sheet.dot(x + 2, 11, IRON[3])
    alpha = np.asarray(Image.open(PACK / "green_slab.png").convert("RGBA"))[..., 3]
    sheet.rgba[..., 3] = alpha
    filled = alpha > 0
    below = np.vstack([filled[1:], np.zeros((1, 48), bool)])
    sheet.rgba[filled & ~below, :3] = ImageColor.getrgb(INK)
    return sheet


GROWN = 32
STANDING = 14


def rubble(sheet, rng, middle, stones):
    """Broken stones heaped on a floor, each lit along its top."""
    for offset, up, wide, tall in stones:
        x, y = middle + offset, 32 - up - tall
        tone = rng.choice((SLAB[0], "#6C6C6C", STONE_LIT))
        sheet.rect(x, y, wide, tall, tone)
        sheet.rect(x + 1, y - 1, wide - 2, 1, SLAB[2])
        sheet.rect(x, y + tall - 1, wide, 1, STONE_LOW)
        sheet.rect(x + wide - 1, y, 1, tall, STONE[1])


def cluster(sheet, middle, stubs):
    """Crystal still in its rock: short, flat-topped, dull."""
    for offset, tall, half in stubs:
        x = middle + offset
        sheet.rect(x - half, 29 - tall, half, tall, VEIN[1])
        sheet.rect(x, 29 - tall, half, tall, VEIN[0])
        sheet.rect(x - half + 1, 28 - tall, 2 * half - 2, 1, VEIN[2])
    sheet.rect(middle - 8, 29, 17, 3, STONE_LIT)
    sheet.rect(middle - 7, 29, 12, 1, SLAB[1])
    sheet.rect(middle - 9, 31, 19, 1, STONE_LOW)


def haft(sheet, x, y, length, lean):
    """A tool's handle, from its foot up."""
    for step in range(length):
        column = x + round(step * lean)
        sheet.dot(column, y - step, WOOD[3])
        sheet.dot(column + 1, y - step, WOOD[2])
    return x + round(length * lean), y - length


def standing():
    """What lies along a floor: stones, dull crystal, broken tools."""
    rng = random.Random(447)
    sheet = Sheet(GROWN * STANDING, GROWN)
    middles = [cell * GROWN + 16 for cell in range(STANDING)]
    for cell, stones in (
        (0, ((-10, 0, 8, 4), (-3, 0, 9, 6), (5, 0, 6, 3), (-5, 4, 6, 3))),
        (1, ((-6, 0, 6, 3), (2, 0, 5, 2))),
        (2, ((-11, 0, 6, 3), (-6, 0, 11, 8), (4, 0, 8, 5), (-1, 8, 7, 3))),
        (3, ((-9, 0, 5, 2), (-2, 0, 7, 4), (7, 0, 4, 2))),
    ):
        rubble(sheet, rng, middles[cell], stones)
    cluster(sheet, middles[4], ((-4, 5, 2), (0, 8, 3), (4, 4, 2)))
    cluster(sheet, middles[5], ((-3, 4, 2), (2, 6, 2)))
    # A pick left leaning on a stone, one of its points gone.
    x = middles[6]
    top = haft(sheet, x - 6, 31, 15, 0.45)
    for step in range(-6, 5):
        sheet.rect(top[0] + step, top[1] + step * step // 14 + 1, 1, 2, IRON[2])
    rubble(sheet, rng, x, ((2, 0, 9, 5),))
    # A shovel, upright in a heap of dust.
    x = middles[7]
    haft(sheet, x - 1, 28, 18, 0.08)
    sheet.rect(x - 2, 9, 6, 2, WOOD[3])
    for row, half in enumerate((3, 6, 9, 11)):
        sheet.rect(x - half, 28 + row, 2 * half, 1, SLAB[1 + (row < 2)])
    # A hammer on its side, its haft snapped.
    x = middles[8]
    sheet.rect(x - 8, 26, 6, 6, IRON[1])
    sheet.rect(x - 8, 26, 6, 1, IRON[2])
    sheet.rect(x - 2, 29, 12, 2, WOOD[2])
    sheet.rect(x - 2, 29, 11, 1, WOOD[3])
    sheet.rect(x + 10, 28, 1, 2, WOOD[3])
    # Wedges still in the block they were to split.
    x = middles[9]
    rubble(sheet, rng, x, ((-10, 0, 20, 8),))
    for offset in (-7, -2, 3, 7):
        sheet.rect(x + offset, 20, 2, 6, IRON[1])
        sheet.rect(x + offset - 1, 20, 4, 1, IRON[2])
    # A bucket of stone.
    x = middles[10]
    for row in range(9):
        half = 5 - row // 4
        sheet.rect(x - half, 23 + row, 2 * half, 1, IRON[1])
        sheet.dot(x - half, 23 + row, IRON[2])
    sheet.rect(x - 5, 23, 10, 1, IRON[2])
    rubble(sheet, rng, x, ((-4, 9, 4, 2), (0, 9, 4, 3)))
    # A tram wheel off its axle.
    x = middles[11]
    ys, xs = np.mgrid[0:GROWN, 0 : sheet.width]
    far = np.hypot(xs - x, ys - 25)
    for radius, colour in ((6.6, INK), (6, IRON[2]), (4.4, INK), (1.8, IRON[2])):
        sheet.rgba[far < radius] = (*ImageColor.getrgb(colour), 255)
    for step in range(-4, 5):
        sheet.dot(x + step, 25, IRON[2])
        sheet.dot(x, 25 + step, IRON[2])
    # Lengths of old rail, and a coil of cable.
    x = middles[12]
    for row, (left, run) in enumerate(((-12, 22), (-9, 21))):
        sheet.rect(x + left, 30 - row * 3, run, 2, RUST[0])
        sheet.rect(x + left, 29 - row * 3, run, 1, RUST[1])
    x = middles[13]
    for row in range(4):
        sheet.rect(x - 7 + row % 2, 24 + row * 2, 14, 1, IRON[2])
        sheet.rect(x - 7 + row % 2, 25 + row * 2, 14, 1, IRON[0])
    sheet.rect(x - 3, 23, 6, 1, IRON[1])
    return sheet


HANG = (32, 64)
HANGING = 12


def chain(sheet, x, length, top=0):
    for y in range(top, top + length):
        link = y % 7
        if link < 5:
            sheet.dot(x - 1, y, IRON[2])
            sheet.dot(x + 1, y, IRON[1])
            if link in (0, 4):
                sheet.dot(x, y, IRON[2])
        else:
            sheet.rect(x, y, 1, 1, IRON[1])


def hook(sheet, x, y):
    """A crane's hook, its block above it."""
    sheet.rect(x - 3, y, 7, 5, IRON[1])
    sheet.rect(x - 3, y, 7, 1, IRON[2])
    sheet.rect(x, y + 5, 2, 3, IRON[2])
    for column, row in (
        (2, 8), (3, 9), (3, 10), (2, 11), (1, 12), (0, 12), (-1, 12), (-2, 11), (-3, 10),
    ):  # fmt: skip
        sheet.rect(x + column, y + row, 2, 2, IRON[1])
        sheet.dot(x + column, y + row, IRON[2])


def pulley(sheet, x, y, radius=5):
    for row in range(-radius, radius + 1):
        for column in range(-radius, radius + 1):
            far = math.hypot(row, column)
            if far <= radius + 0.3:
                tone = IRON[2] if far > radius - 1.2 else IRON[1]
                sheet.dot(x + column, y + row, INK if far < 1.3 else tone)


def drips(sheet, middle, lobes):
    """Lime run down from the joints and set in round lobes, never in points:
    nothing under a floor may look as if it could hurt."""
    for offset, length, half in lobes:
        for x in range(-half, half):
            t = (x + 0.5) / half
            reach = round(length * math.sqrt(1 - t * t))
            tone = SLAB[1] if t < -0.45 else SLAB[0] if t < 0.4 else STONE[2]
            sheet.rect(middle + offset + x, 0, 1, reach, tone)
            sheet.dot(middle + offset + x, reach, STONE_LOW)


def hanging():
    """What hangs under a floor: the hoists' chains and blocks, and lime."""
    sheet = Sheet(HANG[0] * HANGING, HANG[1])
    middles = [cell * HANG[0] + 16 for cell in range(HANGING)]
    for cell, length in ((0, 30), (1, 14)):
        chain(sheet, middles[cell], length)
        hook(sheet, middles[cell], length)
    chain(sheet, middles[2] - 5, 44)
    chain(sheet, middles[2] + 4, 19)
    # A pulley, the cable run off one side of it.
    x = middles[3]
    sheet.rect(x, 0, 1, 10, IRON[2])
    pulley(sheet, x, 14)
    sheet.rect(x - 5, 14, 1, 33, IRON[2])
    sheet.rect(x + 5, 14, 1, 12, IRON[2])
    sheet.rect(x - 6, 47, 3, 3, IRON[1])
    # Stone tongs, shut on nothing.
    x = middles[4]
    chain(sheet, x, 17)
    for step in range(17):
        bow = round(7 * math.sin(step / 16 * math.pi))
        for way in (-1, 1):
            sheet.rect(x + way * (bow + 1), 17 + step, 2, 1, IRON[1 + (way < 0)])
    sheet.rect(x - 1, 17, 4, 3, IRON[2])
    for cell, stones in (
        (5, ((-7, 5, 5), (6, 4, 6), (0, 10, 5))),
        (6, ((4, 4, 6), (-3, 7, 5))),
        (7, ((-9, 4, 5), (9, 5, 5), (-2, 8, 5), (4, 12, 4))),
    ):
        drips(sheet, middles[cell], stones)
    # Cable left slung between two staples.
    for cell, drop in ((8, 12), (9, 20)):
        for step in range(-13, 14):
            y = round(drop * (1 - (step / 13) ** 2))
            sheet.rect(middles[cell] + step, y, 1, 1, IRON[2])
            sheet.rect(middles[cell] + step, y + 1, 1, 1, IRON[0])
    chain(sheet, middles[9] + 8, 26)
    # A kibble: the bucket men and stone went up in.
    x = middles[10]
    chain(sheet, x, 24)
    for step in range(7):
        for way in (-1, 1):
            sheet.dot(x + way * step, 24 + step, IRON[2])
    for row in range(13):
        half = (6, 7, 7, 7, 7, 7, 7, 7, 7, 6, 6, 6, 5)[row]
        sheet.rect(x - half, 31 + row, 2 * half + 1, 1, IRON[2 if row in (0, 5) else 1])
        sheet.dot(x - half, 31 + row, IRON[2])
        sheet.dot(x + half, 31 + row, INK)
    # The end of a ladder that went further.
    x = middles[11]
    for rail_x, length in ((x - 5, 34), (x + 5, 26)):
        sheet.rect(rail_x, 0, 2, length, WOOD[2])
        sheet.rect(rail_x, 0, 1, length, WOOD[3])
    for rung in (5, 12, 19):
        sheet.rect(x - 3, rung, 8, 2, WOOD[2])
        sheet.rect(x - 3, rung, 8, 1, WOOD[3])
    return sheet


def sheave():
    """In place of the fan in a wall: a winding wheel let into the rock, a
    quarter of the way from one spoke to the next each frame."""
    sheet = Sheet(128, 32)
    ys, xs = np.mgrid[0:32, 0:32] - 15.5
    far, turn = np.hypot(xs, ys), np.arctan2(ys, xs)
    for frame in range(4):
        cell = Sheet(32, 32, INK)
        cell.rect(1, 1, 30, 30, SAWN[0])
        cell.rect(1, 1, 30, 1, SLAB[1])
        cell.rect(1, 1, 1, 30, STONE_LIT)
        for x, y in ((3, 3), (26, 3), (3, 26), (26, 26)):
            cell.rect(x, y, 3, 3, IRON[1])
            cell.dot(x, y, IRON[2])
        for radius, colour in (
            (13.6, INK),
            (12.4, IRON[2]),
            (11.2, IRON[1]),
            (9.8, DEEP),
        ):
            cell.rgba[far < radius, :3] = ImageColor.getrgb(colour)
        spoke = (turn / math.tau * 6 - frame / 4) % 1
        cell.rgba[(np.abs(spoke - 0.5) * far < 1.1) & (far < 10), :3] = (
            ImageColor.getrgb(IRON[2])
        )
        cell.rgba[far < 3.2, :3] = ImageColor.getrgb(IRON[1])
        cell.rgba[far < 1.5, :3] = ImageColor.getrgb(IRON[3])
        sheet.rgba[:, frame * 32 : frame * 32 + 32] = cell.rgba
    return sheet


def lamp(sheet, x, y):
    """A miner's lamp: small, yellowed, caged, nothing like a seam."""
    sheet.rect(x - 4, y, 9, 2, INK)
    sheet.rect(x - 3, y, 7, 1, IRON[2])
    sheet.rect(x - 3, y + 2, 7, 5, INK)
    sheet.rect(x - 2, y + 2, 5, 5, LAMP[0])
    sheet.rect(x - 1, y + 3, 3, 2, LAMP[1])
    sheet.rect(x - 3, y + 7, 7, 1, IRON[1])


def lamp_rail():
    """In place of the tube under a platform: a length of rail, three lamps."""
    sheet = Sheet(48, TILE)
    for x in (4, 42):
        sheet.rect(x, 0, 2, 4, IRON[1])
    sheet.rect(1, 4, 46, 3, IRON[1])
    sheet.rect(1, 4, 46, 1, IRON[2])
    sheet.rect(1, 6, 46, 1, IRON[0])
    for x in (10, 24, 38):
        lamp(sheet, x, 7)
    return sheet


def safety_lamp():
    """In place of the caged lamp: one large miner's lamp on its chain."""
    sheet = Sheet(32, 64)
    chain(sheet, 16, 34)
    for row, half in enumerate((2, 4, 6, 6)):
        sheet.rect(16 - half, 34 + row, 2 * half + 1, 1, IRON[1 + (row == 2)])
    sheet.rect(11, 38, 11, 13, LAMP[0])
    sheet.rect(13, 41, 7, 8, LAMP[1])
    for x in (10, 14, 18, 22):
        sheet.rect(x, 38, 1, 13, INK)
    sheet.rect(9, 51, 15, 4, IRON[1])
    sheet.rect(9, 51, 15, 1, IRON[2])
    sheet.rect(11, 55, 11, 1, IRON[0])
    return sheet


def facade():
    """The cut a gangway crosses, at 48 px to the H: 16 H of the same rock in
    thicker beds, with tall sawn faces."""
    rng = random.Random(453)
    sheet = rock(768, 576, 453, (22, 70), 4)
    vein(sheet, rng, 250, 130, 260, 0.3)
    vein(sheet, rng, 20, 420, 190, -0.3)
    for x, y, wide, tall in (
        (40, 60, 190, 130), (540, 190, 150, 190), (270, 400, 230, 104),
    ):  # fmt: skip
        sawn(sheet, rng, x, y, wide, tall, 12)
    for x, y, kind in (
        (330, 230, "open"),
        (70, 300, "boarded"),
        (610, 470, "open"),
        (440, 40, "fallen"),
    ):
        gallery(sheet, rng, x, y, kind)
    ladder(sheet, 246, 60, 170)
    for x, y in ((300, 60), (420, 320), (150, 230), (700, 100), (560, 430)):
        bolt(sheet, x, y)
    return sheet


def export(output):
    """Write the surfaces, the replaced props and the growth under `output`."""
    surfaces = Path(output) / "surfaces/textures/quarry"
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
    props = Path(output) / "props/quarry"
    for name, sheet in (
        ("corner", corner()),
        ("ledge", ledge()),
        ("sheave", sheave()),
        ("lamp_rail", lamp_rail()),
        ("safety_lamp", safety_lamp()),
        ("facade", facade()),
    ):
        sheet.save(props / f"{name}.png")
