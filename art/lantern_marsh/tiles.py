"""Chapter 3's platforms: the boardwalks and sea walls of a drowned quarter.

The `lantern_marsh` colorway puts these in place of the shared sci-fi tiles, at
the same 32 px to the H. The wall, 32 H by 24 H, is fitted fieldstone: no two
stones alike and no joint level, so it reads as neither Chapter 1's panels nor
Chapter 2's courses. Old tides crossed it and left pale lines, algae hangs from
those, and a few timbers lashed with rope hold it up. The floor, 24 H long, is
plank walkway laid over that stone, and turns to bare wet slab here and there.

Stone is a cold grey-green and timber a grey-brown, both between the near-black
bodies and the pale water behind them. The only saturated thing is lantern
light, and there is little of it.
"""

from __future__ import annotations

import math
import random
from pathlib import Path

import numpy as np
from PIL import Image, ImageColor

from art.ruins.tiles import PACK, TILE, Sheet

WALL_SIZE = (1024, 768)
FLOOR_LENGTH = 768
CEILING_LENGTH = 640
SIDE_LENGTH = 384

INK = "#10191C"
JOINT = "#1C2B31"
STONE = ("#34484E", "#394E53", "#3F5457", "#3C4D55", "#465453")
STONE_LIT = "#5A706F"
STONE_LOW = "#2C3F45"
SLAB = ("#4E6363", "#5E7572", "#7C9690")
WET = "#C9DED3"
WOOD = ("#2A2625", "#41392F", "#5C5142", "#7B6E58", "#A09274")
LIP = "#D2C8A6"
ROPE = ("#3D3427", "#857250", "#BBA77A")
ALGAE = ("#233D35", "#36574A", "#567860", "#7F9C78")
TIDE = "#6E8680"
PAPER = ("#9FA496", "#D9D8C6")
GOLD = ("#8C5A2B", "#E0A040", "#FFDF94")
REED = ("#2F3F33", "#54664A", "#82906A", "#B3B88C")
CATTAIL = ("#3F2E26", "#6B4A35")
LILY = ("#2C4A44", "#4A7465", "#779C84")
PETAL = ("#B98F97", "#E5CBC8")


def lantern(sheet, middle, top, half, tall, glow=GOLD):
    """A paper lantern: lit from inside, ribbed, capped in dark wood."""
    for row in range(tall):
        t = (row + 0.5) / tall * 2 - 1
        reach = max(1, round(half * (1 - 0.35 * t**4)))
        for x in range(-reach, reach):
            edge = abs(x + 0.5) / reach
            tone = glow[2] if edge < 0.45 and abs(t) < 0.7 else glow[1]
            if edge > 0.82 or row % 3 == 2:
                tone = glow[0] if edge > 0.82 else glow[1]
            sheet.dot(middle + x, top + row, tone)
    cap = max(1, round(half * 0.65))
    for y in (top - 2, top + tall):
        sheet.rect(middle - cap, y, 2 * cap, 2, WOOD[0])
        sheet.rect(middle - cap, y, 2 * cap, 1, WOOD[2])


def lashing(sheet, x, y, width, height, upright=True):
    """Turns of rope round a timber, each with its own light and shadow."""
    for row in range(height):
        for column in range(width):
            turn = (row + column // 3) if upright else (column + row // 3)
            tone = ROPE[(2, 1, 0)[turn % 3]]
            sheet.dot(x + column, y + row, tone)


def grain(sheet, rng, x, y, length, upright=False, count=3):
    """Dark and light streaks down a length of timber `count` px across."""
    for _ in range(length * count // 18):
        along, across = rng.randrange(length), rng.randrange(count)
        run = rng.randrange(3, 12)
        tone = rng.choice((WOOD[1], WOOD[1], WOOD[3]))
        for step in range(min(run, length - along)):
            if upright:
                sheet.dot(x + across, y + along + step, tone)
            else:
                sheet.dot(x + along + step, y + across, tone)


def fieldstone(width, height, spacing, seed):
    """Which stone each pixel belongs to, how far it lies from a joint, and
    each stone's number. Stones are wider than tall, and wrap both ways."""
    rng = np.random.default_rng(seed)
    columns, rows = width // spacing[0], height // spacing[1]
    middles = [
        (
            (column + 0.5 * (row % 2) + rng.uniform(0.08, 0.92)) * width / columns,
            (row + rng.uniform(0.08, 0.92)) * height / rows,
        )
        for row in range(rows)
        for column in range(columns)
    ]
    ys, xs = np.mgrid[0:height, 0:width].astype(float)
    nearest = np.full((height, width), np.inf)
    second = nearest.copy()
    stone = np.zeros((height, width), int)
    for number, (x, y) in enumerate(middles):
        dx = np.abs(xs - x) % width
        dy = np.abs(ys - y) % height
        far = np.hypot(
            np.minimum(dx, width - dx),
            np.minimum(dy, height - dy) * spacing[0] / spacing[1],
        )
        closer = far < nearest
        second = np.where(closer, nearest, np.minimum(second, far))
        stone[closer] = number
        nearest = np.where(closer, far, nearest)
    return stone, second - nearest


def masonry(width, height, spacing, seed):
    """A sheet of fitted stones, lit along the top of each."""
    rng = random.Random(seed)
    stone, gap = fieldstone(width, height, spacing, seed)
    sheet = Sheet(width, height, JOINT)
    tones = np.array([ImageColor.getrgb(tone) for tone in STONE])
    pick = np.array([rng.randrange(len(STONE)) for _ in range(stone.max() + 1)])
    joint = gap < 2.6
    sheet.rgba[..., :3] = tones[pick[stone]]
    above = np.roll(joint, 1, axis=0)
    below = np.roll(joint, -1, axis=0)
    sheet.rgba[above & ~joint, :3] = ImageColor.getrgb(STONE_LIT)
    sheet.rgba[below & ~joint, :3] = ImageColor.getrgb(STONE_LOW)
    sheet.rgba[joint, :3] = ImageColor.getrgb(JOINT)
    for _ in range(width * height // 240):
        x, y, run = rng.randrange(width), rng.randrange(height), rng.randrange(1, 4)
        if not joint[y, np.arange(x, x + run) % width].any():
            sheet.rect(x, y, run, 1, rng.choice((STONE_LOW, STONE_LIT, STONE_LOW)))
    return sheet, joint


def tide(sheet, rng, level, depth):
    """Where the water stood: a broken pale line, darker stone and algae
    under it, thinning out before the next dry stones."""
    low, high = np.array(ImageColor.getrgb(ALGAE[0])), sheet.height
    around = sheet.width / math.tau
    for x in range(sheet.width):
        wave = 2 * math.sin(x / around * 5) + 4 * math.sin(x / around * 2 + level)
        y = level + round(wave)
        # The line itself only lasted in stretches.
        kept = math.sin(x / around * 7 + level) + math.sin(x / around * 3)
        if rng.random() < 0.35 + 0.4 * kept:
            sheet.dot(x, y, TIDE)
        if rng.random() < 0.3:
            sheet.dot(x, y + 2, STONE_LIT)
        for step in range(1, depth):
            amount = 0.5 * (1 - step / depth)
            spot = sheet.rgba[(y + step) % high, x]
            spot[:3] = (spot[:3] * (1 - amount) + low * amount).astype(np.uint8)
    x = 0
    while x < sheet.width:
        width = rng.randrange(6, 34)
        if rng.random() < 0.5:
            for column in range(width):
                reach = min(column, width - 1 - column, 5) + rng.randrange(1, 9)
                for step in range(reach):
                    tone = ALGAE[2] if step < 2 else ALGAE[1] if step < reach - 2 else 0
                    place = (x + column) / around
                    wave = 2 * math.sin(place * 5) + 4 * math.sin(place * 2 + level)
                    sheet.dot(
                        x + column, level + round(wave) + 1 + step, tone or ALGAE[0]
                    )
        x += width + rng.randrange(4, 40)


def post(sheet, rng, x, top, length):
    """An upright timber let into the wall, lashed where it is held."""
    sheet.rect(x, top, 14, length, WOOD[1])
    sheet.rect(x + 2, top, 8, length, WOOD[2])
    sheet.rect(x + 2, top, 1, length, WOOD[3])
    sheet.rect(x - 1, top, 1, length, INK)
    sheet.rect(x + 13, top, 2, length, INK)
    grain(sheet, rng, x + 3, top, length, upright=True, count=8)
    sheet.rect(x - 1, top, 16, 1, INK)
    sheet.rect(x, top + 1, 13, 2, WOOD[4])
    sheet.rect(x - 1, top + length - 1, 16, 1, INK)
    y = top + rng.randrange(12, 26)
    while y < top + length - 14:
        lashing(sheet, x - 1, y, 15, rng.choice((7, 9, 12)))
        y += rng.randrange(56, 120)


def beam(sheet, rng, x, y, length):
    """A level timber, its two ends lashed."""
    sheet.rect(x, y, length, 10, WOOD[1])
    sheet.rect(x, y + 1, length, 6, WOOD[2])
    sheet.rect(x, y + 1, length, 1, WOOD[3])
    sheet.rect(x, y - 1, length, 1, INK)
    sheet.rect(x, y + 10, length, 1, INK)
    grain(sheet, rng, x, y + 2, length, count=5)
    for end in (x, x + length - 1):
        sheet.rect(end, y - 1, 1, 12, INK)
    for left in (x + 5, x + length - 14):
        lashing(sheet, left, y - 1, 9, 12, upright=False)


def recess(sheet, x, y, lit):
    """A wayside shrine let into the stone: a little roof, a dark hollow, and
    a lantern or a bowl left in it."""
    sheet.rect(x, y + 6, 24, 26, INK)
    sheet.rect(x + 2, y + 8, 20, 22, "#132024")
    for x_post in (x, x + 22):
        sheet.rect(x_post, y + 6, 2, 26, WOOD[2])
    for row in range(6):
        reach = 8 + row + (3 if row == 5 else 0)
        sheet.rect(x + 12 - reach, y + row, 2 * reach, 1, WOOD[3 if row == 0 else 1])
    for end, way in ((x - 4, -1), (x + 27, 1)):
        sheet.rect(end, y + 4, 1, 2, WOOD[3])
        sheet.dot(end + way, y + 3, WOOD[3])
    sheet.rect(x - 3, y + 31, 30, 3, SLAB[0])
    sheet.rect(x - 3, y + 31, 30, 1, SLAB[1])
    sheet.rect(x - 3, y + 34, 30, 1, INK)
    if lit:
        lantern(sheet, x + 12, y + 15, 4, 9)
        sheet.rect(x + 12, y + 8, 1, 5, ROPE[1])
    else:
        sheet.rect(x + 8, y + 26, 9, 1, SLAB[2])
        sheet.rect(x + 9, y + 27, 7, 3, SLAB[1])
        for stick, tall in ((10, 7), (12, 10), (15, 6)):
            sheet.rect(x + stick, y + 26 - tall, 1, tall, WOOD[2])


def lattice(sheet, rng, x, y):
    """A drowned house's window: a wooden lattice, some of its paper left."""
    sheet.rect(x - 2, y - 2, 40, 30, INK)
    sheet.rect(x - 1, y - 1, 38, 28, WOOD[2])
    sheet.rect(x - 1, y - 1, 38, 1, WOOD[3])
    sheet.rect(x + 1, y + 1, 34, 24, "#142125")
    for column in range(5):
        for row in range(3):
            if rng.random() < 0.3:
                sheet.rect(x + 2 + column * 7, y + 2 + row * 8, 5, 7, "#4B5E5B")
                sheet.rect(x + 2 + column * 7, y + 2 + row * 8, 5, 1, "#5D716B")
    for column in range(1, 5):
        sheet.rect(x + column * 7, y + 1, 1, 24, WOOD[1])
    for row in range(1, 3):
        sheet.rect(x + 1, y + row * 8, 34, 1, WOOD[1])


def charms(sheet, rng, x, y):
    """Paper charms pasted on the stone, the damp lifting them."""
    for number in range(rng.randrange(2, 5)):
        left, top = x + number * 9, y + rng.randrange(0, 5)
        tall = rng.randrange(12, 17)
        sheet.rect(left, top, 6, tall, PAPER[0])
        sheet.rect(left, top, 5, 1, PAPER[1])
        for mark in range(2, tall - 3, 3):
            sheet.rect(left + 2, top + mark, rng.randrange(1, 4), 2, "#4A4A46")
        sheet.dot(left + 5, top + tall - 1, STONE_LOW)


def ring(sheet, x, y):
    """A mooring ring, its rope still through it."""
    for step in range(24):
        turn = step / 24 * math.tau
        sheet.dot(x + 5.5 * math.cos(turn), y + 5.5 * math.sin(turn), SLAB[0])
    sheet.rect(x - 2, y - 8, 4, 4, INK)
    sheet.rect(x - 1, y - 8, 2, 2, SLAB[1])
    for step in range(30):
        lean = round(3 * math.sin(step / 9))
        sheet.rect(x + lean, y + 5 + step, 2, 1, ROPE[1 + step % 2])


def wall():
    """The mass of the quarter. What stands in it is scattered over a loose
    grid, so no row or column of it shows, and most stones are left bare."""
    rng = random.Random(303)
    width, height = WALL_SIZE
    sheet, _ = masonry(width, height, (40, 28), 303)
    for level, depth in ((96, 70), (288, 46), (452, 80), (655, 52)):
        tide(sheet, rng, level, depth)
    # Water still running out of the joints.
    for _ in range(170):
        x, y = rng.randrange(width), rng.randrange(height)
        for step in range(rng.randrange(8, 40)):
            if step % 4 != 3:
                sheet.dot(x, y + step, STONE_LOW)
    # Timber frames: two piles and the beam across their heads, never a cross.
    taken = []
    for x, y, wide, left_leg, right_leg in (
        (64, 150, 168, 216, 128),
        (594, 60, 132, 96, 190),
        (330, 506, 206, 170, 262),
        (820, 356, 150, 244, 150),
    ):
        post(sheet, rng, x + 10, y + 8, left_leg)
        post(sheet, rng, x + wide - 26, y + 8, right_leg)
        beam(sheet, rng, x, y, wide)
        taken += [
            (x, y, x + wide, y + 12),
            (x + 8, y, x + 26, y + left_leg + 10),
            (x + wide - 28, y, x + wide - 10, y + right_leg + 10),
        ]
    cells = [(column * 73, row * 64) for row in range(12) for column in range(14)]
    rng.shuffle(cells)
    things = (
        ["lattice"] * 9 + ["lantern"] * 2 + ["bowl"] * 4 + ["charms"] * 7
        + ["ring"] * 7
    )  # fmt: skip
    for left, top in cells:
        if not things:
            break
        x, y = left + rng.randrange(6, 26), top + rng.randrange(6, 22)
        if any(a - 44 < x < c + 6 and b - 44 < y < d + 6 for a, b, c, d in taken):
            continue
        thing = things.pop()
        if thing == "lattice":
            lattice(sheet, rng, x, y)
        elif thing in ("lantern", "bowl"):
            recess(sheet, x, y, thing == "lantern")
        elif thing == "charms":
            charms(sheet, rng, x, y)
        else:
            ring(sheet, x + 8, y + 10)
    return sheet


def floor():
    """A plank walkway on wet stone. The walkway's boards run along it, butted
    at any distance; bearers stick out under them, some lashed on. Where the
    boards have gone, the slab below is what one walks on."""
    rng = random.Random(311)
    length = FLOOR_LENGTH
    sheet = Sheet(length, TILE, STONE[0])
    # The stone under everything.
    sheet.rect(0, 9, length, 7, STONE_LOW)
    x = 0
    while x < length:
        run = rng.randrange(14, 40)
        sheet.rect(x, 10, run, 5, rng.choice(STONE))
        sheet.rect(x, 10, run, 1, STONE_LIT)
        sheet.rect(x, 9, 1, 7, JOINT)
        x += run
    slabs = ((128, 78), (356, 46), (586, 98))
    for x in range(length):
        sheet.rect(x, 0, 1, 2, LIP)
        sheet.rect(x, 2, 1, 1, WOOD[4])
        sheet.rect(x, 3, 1, 3, WOOD[3])
        sheet.rect(x, 6, 1, 1, WOOD[1])
        sheet.rect(x, 7, 1, 2, INK)
    grain(sheet, rng, 0, 3, length, count=3)
    x = rng.randrange(8, 30)
    while x < length - 12:
        # Where two boards meet: a gap, its nails, one end standing proud.
        sheet.rect(x, 0, 1, 7, INK)
        sheet.rect(x + 1, 2, 1, 4, WOOD[4])
        sheet.dot(x - 3, 4, INK)
        sheet.dot(x + 4, 4, INK)
        if rng.random() < 0.4:
            sheet.rect(x - 7, 1, 7, 1, WOOD[4])
        x += rng.randrange(26, 83)
    x = 10
    while x < length - 14:
        # A bearer's end, and the rope that holds the boards to it.
        sheet.rect(x, 7, 9, 7, INK)
        sheet.rect(x + 1, 7, 7, 6, WOOD[2])
        sheet.rect(x + 2, 8, 5, 4, WOOD[3])
        sheet.rect(x + 3, 9, 3, 2, WOOD[1])
        if rng.random() < 0.45:
            lashing(sheet, x + 1, 2, 7, 6, upright=False)
        x += rng.randrange(34, 92)
    for start, width in slabs:
        sheet.rect(start, 0, width, 9, SLAB[1])
        sheet.rect(start, 0, width, 2, "#B9CABD")
        sheet.rect(start, 2, width, 1, SLAB[2])
        sheet.rect(start, 7, width, 1, SLAB[0])
        sheet.rect(start, 8, width, 1, INK)
        for _ in range(width // 3):
            sheet.rect(
                start + rng.randrange(1, width - 4), rng.randrange(3, 7),
                rng.randrange(1, 4), 1, SLAB[0],
            )  # fmt: skip
        joint = start
        while joint < start + width:
            sheet.rect(joint, 0, 1, 9, INK)
            joint += rng.randrange(19, 42)
        sheet.rect(start + width, 0, 1, 9, INK)
        # Algae let down over its edge, never along the line one stands on.
        for column in range(2, width - 2):
            reach = rng.randrange(0, 7) if (column // 9) % 3 else 0
            for step in range(reach):
                sheet.dot(start + column, 6 + step, ALGAE[2 if step < 2 else 1])
    # Water standing on the boards.
    for x in (52, 236, 310, 470, 548, 722):
        sheet.rect(x, 0, rng.randrange(9, 22), 1, WET)
    return sheet


def ceiling():
    """The underside: a long bearer, the ends of the joists it carries, turns
    of rope, and the slime the water left."""
    rng = random.Random(317)
    length = CEILING_LENGTH
    sheet = Sheet(length, TILE, STONE_LOW)
    sheet.rect(0, 3, length, 1, INK)
    sheet.rect(0, 4, length, 1, WOOD[3])
    sheet.rect(0, 5, length, 8, WOOD[2])
    sheet.rect(0, 12, length, 2, WOOD[1])
    sheet.rect(0, 14, length, 2, INK)
    grain(sheet, rng, 0, 6, length, count=6)
    x = 12
    while x < length - 16:
        kind = rng.random()
        if kind < 0.42:
            sheet.rect(x, 5, 10, 11, INK)
            sheet.rect(x + 1, 6, 8, 9, WOOD[3])
            sheet.rect(x + 2, 7, 6, 7, WOOD[2])
            sheet.rect(x + 4, 9, 3, 3, WOOD[1])
            sheet.rect(x + 1, 6, 8, 1, WOOD[4])
        elif kind < 0.75:
            lashing(sheet, x, 4, rng.choice((8, 11, 15)), 11, upright=False)
        else:
            sheet.rect(x, 4, 1, 10, INK)
            sheet.rect(x + 1, 5, 1, 7, WOOD[3])
        x += rng.randrange(22, 74)
    for _ in range(19):
        left, width = rng.randrange(length), rng.randrange(6, 26)
        for column in range(width):
            reach = min(column, width - 1 - column, 3) + rng.randrange(0, 3)
            sheet.rect(left + column, 15 - reach, 1, reach + 1, ALGAE[1])
            if rng.random() < 0.35:
                sheet.dot(left + column, 15 - reach, ALGAE[2])
    return sheet


def side(mirrored=False):
    """A wall's outer face: a pile standing in front of the stone, roped,
    with the water's old levels across it."""
    rng = random.Random(331 + mirrored)
    sheet = Sheet(TILE, SIDE_LENGTH, STONE[0])
    for y in range(0, SIDE_LENGTH, 24):
        sheet.rect(9, y + rng.randrange(0, 8), 7, 1, JOINT)
    sheet.rect(0, 0, 1, SIDE_LENGTH, WOOD[4])
    sheet.rect(1, 0, 2, SIDE_LENGTH, WOOD[3])
    sheet.rect(3, 0, 3, SIDE_LENGTH, WOOD[2])
    sheet.rect(6, 0, 1, SIDE_LENGTH, WOOD[1])
    sheet.rect(7, 0, 2, SIDE_LENGTH, INK)
    grain(sheet, rng, 1, 0, SIDE_LENGTH, upright=True, count=5)
    for y, tall in ((34, 9), (131, 14), (214, 7), (318, 11)):
        lashing(sheet, 0, y, 8, tall)
    for level, depth in ((72, 44), (256, 52)):
        sheet.rect(0, level, 7, 1, TIDE)
        for step in range(1, depth):
            for x in range(7):
                if rng.random() < 0.75 * (1 - step / depth):
                    sheet.dot(x, level + step, ALGAE[1 + (rng.random() < 0.25)])
    for y in (112, 178, 352):
        sheet.rect(0, y, 8, 1, INK)
        sheet.rect(0, y + 1, 6, 1, WOOD[4])
    if mirrored:
        sheet.rgba = sheet.rgba[:, ::-1].copy()
    return sheet


def corner():
    """Where edges meet: a timber's sawn end, held by two turns of rope."""
    sheet = Sheet(TILE, TILE, INK)
    sheet.rect(1, 1, 14, 14, WOOD[2])
    sheet.rect(1, 1, 14, 1, LIP)
    sheet.rect(1, 2, 1, 13, WOOD[3])
    sheet.rect(14, 2, 1, 13, WOOD[1])
    for inset, tone in ((3, WOOD[3]), (4, WOOD[2]), (5, WOOD[3]), (6, WOOD[1])):
        sheet.rect(inset, inset, 16 - 2 * inset, 16 - 2 * inset, tone)
    sheet.rect(9, 8, 4, 1, INK)
    for step in range(1, 15):
        sheet.dot(step, 4 if step % 3 else 3, ROPE[2 - step % 3 // 2])
        sheet.dot(step, 5, ROPE[1 if step % 3 else 0])
        sheet.dot(step, 12, ROPE[2 - step % 3 // 2])
        sheet.dot(step, 13, ROPE[1 if step % 3 else 0])
    return sheet


def ledge():
    """The floating ledge: a length of boardwalk, adrift and roped round."""
    sheet = Sheet(48, TILE)
    sheet.rect(0, 0, 48, 16, WOOD[2])
    sheet.rect(0, 0, 48, 2, LIP)
    sheet.rect(0, 2, 48, 1, WOOD[4])
    sheet.rect(0, 3, 48, 3, WOOD[3])
    grain(sheet, random.Random(337), 0, 3, 48, count=3)
    sheet.rect(0, 6, 48, 1, INK)
    sheet.rect(19, 0, 1, 6, INK)
    for x in range(0, 48, 8):
        sheet.rect(x, 7, 7, 8, WOOD[2])
        sheet.rect(x + 1, 7, 5, 1, WOOD[3])
        sheet.rect(x + 7, 7, 1, 8, INK)
    for x in (7, 34):
        lashing(sheet, x, 1, 7, 14, upright=False)
    alpha = np.asarray(Image.open(PACK / "green_slab.png").convert("RGBA"))[..., 3]
    sheet.rgba[..., 3] = alpha
    filled = alpha > 0
    below = np.vstack([filled[1:], np.zeros((1, 48), bool)])
    sheet.rgba[filled & ~below, :3] = ImageColor.getrgb(INK)
    return sheet


GROWN = 32
STANDING = 14


def reeds(sheet, rng, middle, stems, tall, heads):
    """Straight stems rising out of the water, one leaf folded over on some,
    and a brown head on the ones that flowered."""
    for stem in range(stems):
        x = middle + round((stem - (stems - 1) / 2) * 3.2 + rng.uniform(-1, 1))
        height = round(tall * rng.uniform(0.6, 1))
        lean = rng.choice((-1, 0, 0, 1))
        for step in range(height):
            tone = REED[min(2, step * 3 // height)]
            sheet.dot(x + (lean if step > height * 0.6 else 0), 31 - step, tone)
        tip = x + lean
        if heads and stem % 2 == 0:
            sheet.rect(tip, 31 - height, 2, 6, CATTAIL[1])
            sheet.rect(tip + 1, 32 - height, 1, 5, CATTAIL[0])
            sheet.rect(tip, 29 - height, 1, 2, REED[2])
        elif rng.random() < 0.7:
            way = rng.choice((-1, 1))
            fold = height * 2 // 3
            for step in range(5):
                sheet.dot(x + way * (step + 1), 31 - fold + step // 2, REED[2])


def lilies(sheet, middle, stems):
    """Stems with a pad held up on each, and a closed flower or an open one."""
    for offset, tall, kind in stems:
        x = middle + offset
        for step in range(tall):
            bend = round(
                math.sin(step / max(1, tall) * 2.4) * (1 if offset > 0 else -1)
            )
            sheet.dot(x + bend, 31 - step, LILY[0 if step < tall // 2 else 1])
        top = 31 - tall
        if kind == "pad":
            sheet.rect(x - 4, top, 9, 1, LILY[2])
            sheet.rect(x - 5, top + 1, 11, 1, LILY[1])
            sheet.rect(x - 2, top + 2, 5, 1, LILY[0])
        elif kind == "bud":
            sheet.rect(x - 1, top - 3, 2, 4, PETAL[0])
            sheet.dot(x - 1, top - 3, PETAL[1])
        else:
            sheet.rect(x - 3, top - 1, 7, 2, PETAL[0])
            sheet.rect(x - 1, top - 3, 3, 3, PETAL[1])
            for way in (-3, 3):
                sheet.dot(x + way, top - 2, PETAL[1])


def standing():
    """What stands along a floor: reeds and lilies, and what people left."""
    rng = random.Random(347)
    sheet = Sheet(GROWN * STANDING, GROWN)
    middles = [cell * GROWN + 16 for cell in range(STANDING)]
    for cell, stems, tall, heads in (
        (0, 5, 22, True),
        (1, 7, 15, False),
        (2, 4, 26, True),
        (3, 6, 19, True),
        (4, 3, 12, False),
    ):
        reeds(sheet, rng, middles[cell], stems, tall, heads)
    lilies(sheet, middles[5], ((-7, 7, "pad"), (1, 13, "open"), (8, 5, "pad")))
    lilies(sheet, middles[6], ((-5, 10, "bud"), (4, 6, "pad")))
    lilies(sheet, middles[7], ((-8, 4, "pad"), (0, 9, "pad"), (7, 14, "bud")))
    # Stones piled by a passer-by.
    for cell, pile in ((8, ((6, 4), (4, 3), (3, 3), (2, 2))), (9, ((5, 3), (3, 3)))):
        y = 32
        for number, (half, tall) in enumerate(pile):
            y -= tall
            x = middles[cell] - half + number % 2
            sheet.rect(x, y, 2 * half, tall, SLAB[1])
            sheet.rect(x + 1, y, 2 * half - 2, 1, SLAB[2])
            sheet.rect(x, y + tall - 1, 2 * half, 1, SLAB[0])
    # A bowl of incense, burnt down.
    x = middles[10]
    for offset, tall in ((-2, 8), (0, 11), (3, 7)):
        sheet.rect(x + offset, 27 - tall, 1, tall, WOOD[3])
        sheet.dot(x + offset, 26 - tall, PAPER[1])
    sheet.rect(x - 5, 26, 11, 1, SLAB[2])
    sheet.rect(x - 4, 27, 9, 3, SLAB[1])
    sheet.rect(x - 2, 30, 5, 2, SLAB[0])
    # A jar with its paper tag, a cup beside it.
    x = middles[11]
    for row, half in enumerate((2, 2, 1, 3, 4, 5, 5, 5, 5, 4, 4)):
        sheet.rect(x - half, 21 + row, 2 * half, 1, WOOD[2])
        sheet.dot(x - half, 21 + row, WOOD[4])
    sheet.rect(x - 2, 24, 4, 1, ROPE[2])
    sheet.rect(x - 1, 26, 3, 4, PAPER[1])
    sheet.rect(x + 7, 29, 4, 3, PAPER[0])
    # A lantern gone out, as nothing gold may lie on a floor but a pickup, and
    # reeds with a charm tied to them.
    lantern(sheet, middles[12], 21, 4, 8, glow=("#5F655C", "#8F9486", "#A9AD9C"))
    sheet.rect(middles[12] - 4, 31, 8, 1, WOOD[1])
    reeds(sheet, rng, middles[13], 5, 18, False)
    sheet.rect(middles[13] - 1, 18, 3, 7, PAPER[1])
    sheet.rect(middles[13], 20, 1, 3, "#5A5A52")
    return sheet


HANG = (32, 64)
HANGING = 12


def rope(sheet, x, length, knot=True):
    for y in range(length):
        sheet.dot(x, y, ROPE[1 + y % 2])
        sheet.dot(x + 1, y, ROPE[y % 2])
    if knot:
        sheet.rect(x - 1, length - 1, 4, 4, ROPE[1])
        sheet.dot(x - 1, length - 1, ROPE[2])
        for way in (-1, 1, 2):
            sheet.rect(x + way, length + 3, 1, 3, ROPE[0])


def slack(sheet, left, right, drop, tags=()):
    """A rope hung from its two ends; paper folded in steps at `tags`."""
    for x in range(left, right + 1):
        t = (x - left) / (right - left) * 2 - 1
        y = round(drop * (1 - t * t))
        sheet.rect(x, y, 1, 2, ROPE[1 + x % 2])
        sheet.dot(x, y + 2, ROPE[0])
        if x in tags:
            for fold in range(3):
                shift = fold % 2 * 2
                sheet.rect(x - 1 + shift, y + 3 + fold * 4, 3, 4, PAPER[1])
                sheet.rect(x + 1 + shift, y + 4 + fold * 4, 1, 3, PAPER[0])


def prop_root(sheet, rng, x, length, way):
    """A root that came through the boards and turned down to the water,
    thick at the top, forking once like a mangrove's."""
    for y in range(length):
        bow = round(5 * way * math.sin(min(1, y / length) * math.pi * 0.8))
        wide = 3 if y < length * 0.4 else 2 if y < length * 0.75 else 1
        sheet.rect(x + bow, y, wide, 1, WOOD[2])
        sheet.dot(x + bow, y, WOOD[3])
        if y == length // 2:
            for step in range(length // 3):
                sheet.dot(x + bow - way * (1 + step // 2), y + step, WOOD[2])
    for _ in range(3):
        sheet.dot(x + rng.randrange(0, 3), rng.randrange(2, 9), ALGAE[2])


def net(sheet, left, width, length):
    """A fishing net thrown over the edge: open mesh, cork along its hem."""
    for x in range(width):
        t = x / (width - 1) * 2 - 1
        hem = round(length * (0.55 + 0.45 * (1 - t * t)))
        for y in range(hem):
            if (x + y) % 6 == 0 or (x - y) % 6 == 0:
                sheet.dot(left + x, y, ROPE[1])
        sheet.dot(left + x, hem, ROPE[2])
        if x % 7 == 3:
            sheet.rect(left + x - 1, hem, 3, 3, WOOD[3])
            sheet.rect(left + x - 1, hem, 2, 1, WOOD[4])


def weed(sheet, rng, middle, strands):
    """Wet weed in flat ribbons, left by the water when it went down."""
    for offset, length in strands:
        for y in range(length):
            x = middle + offset + round(math.sin(y / 6 + offset) * 1.2)
            sheet.rect(x, y, 2 if y < length - 4 else 1, 1, ALGAE[1])
            if y % 5 < 2:
                sheet.dot(x, y, ALGAE[2])
        sheet.dot(middle + offset, rng.randrange(1, 4), ALGAE[3])


def hanging():
    """What hangs under a floor: roots, rope, nets, weed, paper charms."""
    rng = random.Random(349)
    sheet = Sheet(HANG[0] * HANGING, HANG[1])
    middles = [cell * HANG[0] + 16 for cell in range(HANGING)]
    for cell, roots in (
        (0, ((-8, 30, 1), (0, 44, -1), (6, 22, 1))),
        (1, ((-4, 24, -1), (4, 34, 1))),
        (2, ((-9, 18, 1), (-2, 52, 1), (7, 36, -1))),
    ):
        for offset, length, way in roots:
            prop_root(sheet, rng, middles[cell] + offset, length, way)
    rope(sheet, middles[3] - 3, 34)
    rope(sheet, middles[3] + 5, 16, knot=False)
    slack(sheet, middles[4] - 14, middles[4] + 14, 13)
    rope(sheet, middles[4] + 3, 13, knot=False)
    slack(sheet, middles[5] - 14, middles[5] + 14, 8, (middles[5] - 7, middles[5] + 6))
    middle = middles[6]
    slack(sheet, middle - 15, middle + 15, 5, (middle - 10, middle, middle + 9))
    net(sheet, middles[7] - 13, 27, 26)
    net(sheet, middles[8] - 10, 21, 36)
    weed(sheet, rng, middles[9], ((-8, 16), (-3, 28), (2, 20), (7, 12)))
    weed(sheet, rng, middles[10], ((-5, 22), (0, 38), (5, 26)))
    # One charm on its own long string, turning over the water.
    middle = middles[11]
    sheet.rect(middle, 0, 1, 20, ROPE[1])
    sheet.rect(middle - 3, 20, 7, 15, PAPER[1])
    sheet.rect(middle + 3, 21, 1, 14, PAPER[0])
    for mark in range(23, 32, 3):
        sheet.rect(middle - 1, mark, 3, 2, "#5A5A52")
    sheet.rect(middle, 35, 1, 5, ROPE[2])
    return sheet


def culvert():
    """In place of the fan in a wall: a round drain with the marsh still
    running out of it, over the fan's four frames."""
    sheet = Sheet(128, 32)
    ys, xs = np.mgrid[0:32, 0:32] - 15.5
    far, turn = np.hypot(xs, ys), np.arctan2(ys, xs)
    for frame in range(4):
        cell = Sheet(32, 32)
        for radius, colour in (
            (15.4, INK),
            (14.6, SLAB[0]),
            (10.6, INK),
            (9.6, "#0D1619"),
        ):
            cell.rgba[far < radius] = (*ImageColor.getrgb(colour), 255)
        blocks = (np.abs((turn / math.tau * 11) % 1) < 0.09) & (far > 10.6)
        cell.rgba[blocks & (far < 14.6), :3] = ImageColor.getrgb(INK)
        lit = (far < 14.6) & (far > 13.4) & (ys < -3)
        cell.rgba[lit, :3] = ImageColor.getrgb(SLAB[1])
        cell.rect(11, 22, 10, 3, "#3C5C5C")
        cell.rect(11, 22, 10, 1, SLAB[2])
        for x in range(12, 20):
            for y in range(23, 32):
                bright = (y * 2 - frame * 2 + x * 5) % 8
                tone = (
                    WET if bright == 0 and 13 < x < 18 else SLAB[2 if bright < 3 else 1]
                )
                cell.dot(x, y, tone)
        sheet.rgba[:, frame * 32 : frame * 32 + 32] = cell.rgba
    return sheet


def lantern_pole():
    """In place of the tube under a platform: a pole with three lanterns."""
    sheet = Sheet(48, TILE)
    for x in (5, 42):
        sheet.rect(x, 0, 1, 3, ROPE[1])
    sheet.rect(1, 3, 46, 2, WOOD[1])
    sheet.rect(1, 3, 46, 1, WOOD[4])
    for x, half, tall in ((10, 3, 6), (24, 4, 7), (38, 3, 6)):
        lantern(sheet, x, 7, half, tall)
    return sheet


def hung_lantern():
    """In place of the caged lamp: one large paper lantern on its rope."""
    sheet = Sheet(32, 64)
    rope(sheet, 15, 36, knot=False)
    lantern(sheet, 16, 38, 8, 17)
    sheet.rect(16, 57, 1, 6, ROPE[2])
    return sheet


def facade():
    """The quays a gangway runs between, at 48 px to the H: 16 H of the same
    stone in larger blocks, timbered, the tide marks across it."""
    rng = random.Random(353)
    sheet, _ = masonry(768, 576, (64, 44), 353)
    for level, depth in ((150, 70), (410, 90)):
        tide(sheet, rng, level, depth)
    for x, top, length in ((120, 190, 260), (560, 30, 220)):
        post(sheet, rng, x, top, length)
    beam(sheet, rng, 80, 236, 180)
    for x, y in ((300, 70), (420, 300), (660, 470), (210, 500)):
        lattice(sheet, rng, x, y)
    charms(sheet, rng, 470, 180)
    recess(sheet, 330, 450, lit=True)
    ring(sheet, 700, 330)
    return sheet


def export(output):
    """Write the surfaces, the replaced props and the growth under `output`."""
    surfaces = Path(output) / "surfaces/textures/lantern_marsh"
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
    props = Path(output) / "props/lantern_marsh"
    for name, sheet in (
        ("corner", corner()),
        ("ledge", ledge()),
        ("culvert", culvert()),
        ("lantern_pole", lantern_pole()),
        ("hung_lantern", hung_lantern()),
        ("facade", facade()),
    ):
        sheet.save(props / f"{name}.png")
