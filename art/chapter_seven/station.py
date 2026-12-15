"""Chapter 7's platforms: the dead power station under the city.

The `power_station` colorway puts these in place of the shared sci-fi tiles, at
the same 32 px to the H. Nothing here is seen but in a light that passes, so the
steel stands lighter than any other chapter's: the light brings it down, and the
colour too, which is why it is nearly grey. Nothing here is as pale as
`HINTED` of `shaders/lighting.wgsl`: the game lays a paler lip along the real
floors alone, which is all that shows of them once the light has gone
(`blackout.edge_hint` of the chapter).

The game lets a pixel both bright and saturated burn in the dark by itself
(`lighting.emissive` of `config/gameplay.yaml`). Nothing in a dead station may,
so the paint of the warnings is worn down to under 150 in every channel.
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

INK = "#14151A"
DEEP = "#24262D"
PLATE = ("#4A4E57", "#50545D", "#565A63", "#5C6069")
PLATE_LIT = "#858A92"
PLATE_LOW = "#383B44"
SLAB = "#7C8087"
SLAB_LIT = "#A6A8AB"
LIP = "#CAC7BD"
COPPER = ("#5A4438", "#7E6250", "#957A66")
RUBBER = ("#1D1E24", "#34363E", "#5B5E68")
CERAMIC = ("#7D7F80", "#B1B1AC", "#C2C1B8")
PAINT = ("#5E5128", "#94803A")
RED = ("#5A3230", "#7F4A44")
GLASS = ("#2C3238", "#59636B")


def rivet(sheet, x, y):
    sheet.rect(x, y, 2, 2, PLATE_LIT)
    sheet.dot(x + 1, y + 1, INK)


def plate(sheet, rng, x, y, width, height):
    """One riveted plate: a lit top edge, a seam, rivets along its rim."""
    tone = rng.choice(PLATE)
    sheet.rect(x, y, width, height, tone)
    sheet.rect(x, y, width, 1, PLATE_LIT)
    sheet.rect(x, y, 1, height, PLATE[3])
    sheet.rect(x, y + height - 1, width, 1, INK)
    sheet.rect(x + width - 1, y, 1, height, INK)
    for step in range(5, width - 5, 10):
        rivet(sheet, x + step, y + 3)
        rivet(sheet, x + step, y + height - 6)
    for _ in range(width * height // 130):
        sheet.rect(
            x + rng.randrange(2, width - 5),
            y + rng.randrange(6, height - 7),
            rng.randrange(1, 5),
            1,
            rng.choice((PLATE_LOW, PLATE[0], PLATE[3])),
        )
    if rng.random() < 0.35:  # rust let down from a rivet
        left = x + 5 + 10 * rng.randrange(max(1, (width - 10) // 10))
        for step in range(rng.randrange(6, height - 8)):
            if step % 4 != 3:
                sheet.dot(left, y + 5 + step, COPPER[0])


def insulator(sheet, x, y, discs, lit=True):
    """A stack of ceramic discs, `x` its middle."""
    for disc in range(discs):
        top = y + disc * 5
        sheet.rect(x - 1, top, 3, 5, RUBBER[1])
        sheet.rect(x - 5, top + 1, 11, 2, CERAMIC[1])
        sheet.rect(x - 4, top + 3, 9, 1, CERAMIC[0])
        if lit:
            sheet.rect(x - 4, top + 1, 4, 1, CERAMIC[2])


def cable(sheet, x0, y0, x1, y1, sag, thick=3):
    """A rubber cable slung between two points."""
    span = max(1, x1 - x0)
    for step in range(span + 1):
        t = step / span
        y = round(y0 + (y1 - y0) * t + sag * 4 * t * (1 - t))
        sheet.rect(x0 + step, y, 1, thick, RUBBER[1])
        sheet.dot(x0 + step, y, RUBBER[2])
        sheet.dot(x0 + step, y + thick, INK)


def pipe(sheet, x, y, length, thick, upright, tones=(PLATE_LOW, PLATE[2], PLATE_LIT)):
    """A pipe with a flange every so often."""
    low, mid, lit = tones

    def lay(along, across, long, wide, colour):
        if upright:
            sheet.rect(x + across, y + along, wide, long, colour)
        else:
            sheet.rect(x + along, y + across, long, wide, colour)

    lay(0, -1, length, thick + 2, INK)
    lay(0, 0, length, thick, mid)
    lay(0, 1, length, 1, lit)
    lay(0, thick - 2, length, 2, low)
    for along in range(20, length, 64):
        lay(along, -3, 6, thick + 6, INK)
        lay(along + 1, -2, 4, thick + 4, mid)
        lay(along + 1, -2, 1, thick + 4, lit)


def warning(sheet, x, y):
    """The triangle and its bolt, the paint half gone."""
    for row in range(22):
        half = row // 2 + 1
        sheet.rect(x + 12 - half, y + row, 2 * half, 1, PAINT[1])
        sheet.dot(x + 12 - half, y + row, INK)
        sheet.dot(x + 11 + half, y + row, INK)
    sheet.rect(x, y + 22, 24, 1, INK)
    for row, (left, wide) in enumerate(
        ((12, 2), (11, 3), (11, 2), (10, 5), (12, 3), (12, 2), (11, 2), (11, 1))
    ):
        sheet.rect(x + left, y + 9 + row, wide, 1, INK)


def stripes(sheet, rng, x, y, width, height):
    for column in range(width):
        worn = min(column, width - column) / 12
        for row in range(height):
            if rng.random() < min(0.95, 0.4 + worn):
                yellow = (column + row) // 6 % 2
                sheet.dot(x + column, y + row, PAINT[1] if yellow else INK)


def gauge(sheet, x, y, radius=9):
    """A dial stopped wherever it stood."""
    for dy in range(-radius, radius + 1):
        for dx in range(-radius, radius + 1):
            far = math.hypot(dx, dy)
            if far <= radius:
                colour = INK if far > radius - 1 else CERAMIC[0]
                if far <= radius - 1 and far > radius - 3:
                    colour = PLATE_LIT
                sheet.dot(x + dx, y + dy, colour)
    for step in range(radius - 3):
        sheet.dot(x - step, y + step // 2, INK)
    sheet.rect(x - 1, y - 1, 3, 3, RED[1])


def breaker(sheet, x, y):
    """A switch cabinet: three throws down, the wires out of its foot."""
    sheet.rect(x, y, 34, 42, INK)
    sheet.rect(x + 1, y + 1, 32, 40, PLATE[1])
    sheet.rect(x + 1, y + 1, 32, 1, PLATE_LIT)
    for throw in range(3):
        left = x + 5 + throw * 9
        sheet.rect(left, y + 7, 6, 18, DEEP)
        sheet.rect(left + 2, y + 16, 2, 10, COPPER[2])
        sheet.rect(left, y + 24, 6, 3, RED[1])
    sheet.rect(x + 5, y + 32, 24, 4, CERAMIC[0])
    for wire in (8, 16, 24):
        sheet.rect(x + wire, y + 42, 2, 14, RUBBER[1])


def coil(sheet, x, y, turns=8):
    """A winding laid bare behind its missing cover."""
    sheet.rect(x, y, 44, turns * 5 + 8, INK)
    for turn in range(turns):
        top = y + 4 + turn * 5
        sheet.rect(x + 4, top, 36, 4, COPPER[1])
        sheet.rect(x + 4, top, 36, 1, COPPER[2])
        sheet.rect(x + 4, top + 3, 36, 1, COPPER[0])
    sheet.rect(x + 18, y, 8, turns * 5 + 8, PLATE_LOW)
    sheet.rect(x + 19, y, 1, turns * 5 + 8, PLATE_LIT)


def grille(sheet, x, y):
    sheet.rect(x, y, 40, 26, INK)
    for row in range(2, 25, 4):
        sheet.rect(x + 2, y + row, 36, 1, PLATE_LIT)
        sheet.rect(x + 2, y + row + 1, 36, 1, PLATE_LOW)


def wall():
    """The mass of the station: plates of every size, with its works on them."""
    rng = random.Random(707)
    width, height = WALL_SIZE
    sheet = Sheet(width, height, PLATE[0])
    y = 0
    while y < height:
        tall = rng.choice((32, 48, 64))
        if height - y - tall < 32:
            tall = height - y
        start = x = rng.randrange(width)
        while x < start + width:
            wide = rng.randrange(40, 108)
            if start + width - x - wide < 40:
                wide = start + width - x
            plate(sheet, rng, x, y, wide, tall)
            x += wide
        y += tall
    for x, thick in ((92, 9), (402, 6), (414, 6), (800, 11)):
        pipe(sheet, x, 0, height, thick, True)
    for y, thick in ((196, 8), (580, 10)):
        pipe(sheet, 0, y, width, thick, False)
    # Cables slung from clamp to clamp, in bundles.
    for y in (70, 330, 466, 700):
        x = 0
        while x < width:
            span = min(rng.choice((64, 96, 128)), width - x)
            for strand in range(3):
                cable(
                    sheet, x, y + strand * 4, x + span, y + strand * 4, 5 + 4 * strand
                )
            sheet.rect(x - 2, y - 3, 5, 18, INK)
            sheet.rect(x - 1, y - 2, 3, 16, PLATE_LIT)
            x += span
    cells = [
        (c * 64, 8 + r * 64) for r in range(height // 64) for c in range(width // 64)
    ]
    rng.shuffle(cells)
    things = (
        ["warning"] * 13 + ["gauge"] * 12 + ["breaker"] * 11 + ["coil"] * 9
        + ["grille"] * 12 + ["insulators"] * 14 + ["stripes"] * 8
    )  # fmt: skip
    for (left, top), thing in zip(cells, things, strict=False):
        x, y = left + rng.randrange(4, 18), top + rng.randrange(2, 12)
        if thing == "warning":
            warning(sheet, x + 4, y + 6)
        elif thing == "gauge":
            gauge(sheet, x + 14, y + 16)
            gauge(sheet, x + 34, y + 18, 7)
        elif thing == "breaker":
            breaker(sheet, x, y)
        elif thing == "coil":
            coil(sheet, x, y)
        elif thing == "grille":
            grille(sheet, x, y + 8)
        elif thing == "insulators":
            for number in range(3):
                insulator(sheet, x + 8 + number * 14, y + 4, 6)
            cable(sheet, x + 2, y + 35, x + 42, y + 35, 4)
        else:
            stripes(sheet, rng, x - 4, y + 18, 52, 10)
    return sheet


def floor():
    """The deck: a pale worn lip, chequer plate, and the cable tray under it."""
    rng = random.Random(719)
    length = FLOOR_LENGTH
    sheet = Sheet(length, TILE, PLATE[0])
    sheet.rect(0, 0, length, 2, LIP)
    sheet.rect(0, 2, length, 1, SLAB_LIT)
    sheet.rect(0, 3, length, 5, SLAB)
    for x in range(length):  # the chequer's lugs, leaning by turns
        if x % 6 < 3:
            sheet.dot(x, 4 + (x % 6 if x // 6 % 2 else 2 - x % 6), SLAB_LIT)
    sheet.rect(0, 8, length, 1, PLATE_LOW)
    sheet.rect(0, 9, length, 1, INK)
    sheet.rect(0, 10, length, 6, DEEP)
    sheet.rect(0, 11, length, 2, RUBBER[2])
    sheet.rect(0, 14, length, 1, COPPER[1])
    x = 0
    while x < length - 24:
        wide = rng.randrange(34, 96)
        sheet.rect(x, 1, 1, 9, INK)
        sheet.rect(x + 1, 3, 1, 5, SLAB_LIT)
        for side in (4, -6):
            rivet(sheet, x + side, 5)
        sheet.rect(x + wide // 2, 10, 4, 6, PLATE[2])
        sheet.rect(x + wide // 2, 10, 4, 1, PLATE_LIT)
        x += wide
    for start, wide in ((96, 56), (330, 40), (560, 72)):
        stripes(sheet, rng, start, 3, wide, 5)
    for start in (210, 455, 700):  # grating let into the deck
        sheet.rect(start, 3, 34, 5, INK)
        for bar in range(0, 34, 4):
            sheet.rect(start + bar, 3, 2, 5, SLAB_LIT)
    return sheet


def ceiling():
    """The underside: a girder's flange, and the tray of cables it carries."""
    rng = random.Random(727)
    length = CEILING_LENGTH
    sheet = Sheet(length, TILE, PLATE[0])
    sheet.rect(0, 2, length, 1, INK)
    sheet.rect(0, 3, length, 1, PLATE_LIT)
    sheet.rect(0, 4, length, 4, PLATE[2])
    sheet.rect(0, 8, length, 5, DEEP)
    sheet.rect(0, 9, length, 1, RUBBER[2])
    sheet.rect(0, 11, length, 1, COPPER[1])
    sheet.rect(0, 13, length, 2, SLAB)
    sheet.rect(0, 15, length, 1, INK)
    for x in range(6, length, 16):
        rivet(sheet, x, 5)
    x = 10
    while x < length - 14:
        sheet.rect(x, 3, 3, 12, PLATE[3])
        sheet.rect(x, 3, 1, 12, PLATE_LIT)
        sheet.rect(x + 3, 3, 1, 12, INK)
        x += rng.randrange(30, 84)
    return sheet


def side(mirrored=False):
    """A wall's outer face: a bolted flange, and the conduit up it."""
    rng = random.Random(733 + mirrored)
    sheet = Sheet(TILE, SIDE_LENGTH, PLATE[0])
    sheet.rect(0, 0, 1, SIDE_LENGTH, SLAB_LIT)
    sheet.rect(1, 0, 5, SIDE_LENGTH, SLAB)
    sheet.rect(6, 0, 1, SIDE_LENGTH, INK)
    sheet.rect(8, 0, 4, SIDE_LENGTH, RUBBER[1])
    sheet.rect(9, 0, 1, SIDE_LENGTH, RUBBER[2])
    sheet.rect(12, 0, 1, SIDE_LENGTH, INK)
    for y in range(8, SIDE_LENGTH, 16):
        rivet(sheet, 3, y)
    y = 14
    while y < SIDE_LENGTH - 12:
        sheet.rect(7, y, 7, 5, INK)
        sheet.rect(7, y + 1, 6, 3, PLATE_LIT)
        if rng.random() < 0.35:
            stripes(sheet, rng, 1, y + 10, 5, 20)
        y += rng.randrange(40, 76)
    for y in (0, 128, 256):
        sheet.rect(0, y, 7, 1, INK)
        sheet.rect(0, y + 1, 6, 1, SLAB_LIT)
    if mirrored:
        sheet.rgba = sheet.rgba[:, ::-1].copy()
    return sheet


def corner():
    """Where edges meet: a gusset with four heavy bolts."""
    sheet = Sheet(TILE, TILE, INK)
    sheet.rect(1, 1, 14, 14, SLAB)
    sheet.rect(1, 1, 14, 1, LIP)
    sheet.rect(1, 2, 1, 13, SLAB_LIT)
    sheet.rect(4, 4, 8, 8, PLATE[1])
    sheet.rect(4, 4, 8, 1, INK)
    for x in (2, 12):
        for y in (3, 12):
            rivet(sheet, x, y)
    for step in range(6):
        sheet.rect(5 + step, 10 - step, 1, 1, PAINT[1])
    return sheet


def ledge():
    """The floating ledge: a length of deck on its own."""
    sheet = Sheet(48, TILE)
    sheet.rgba[:] = floor().rgba[:, 260:308]
    sheet.rect(0, 1, 1, 8, INK)
    sheet.rect(47, 1, 1, 8, INK)
    alpha = np.asarray(Image.open(PACK / "green_slab.png").convert("RGBA"))[..., 3]
    sheet.rgba[..., 3] = alpha
    filled = alpha > 0
    below = np.vstack([filled[1:], np.zeros((1, 48), bool)])
    sheet.rgba[filled & ~below, :3] = ImageColor.getrgb(INK)
    return sheet


def lip():
    """The edge the game lays along a floor to stand on: the one thing here
    paler than `HINTED`, so all that is left of a floor in the dark. Worn, never
    broken: its first row is whole from end to end, for a jump to be judged by."""
    rng = random.Random(751)
    sheet = Sheet(FLOOR_LENGTH, 2, "#F2EEE2")
    x = 0
    while x < FLOOR_LENGTH:
        run = rng.randrange(3, 26)
        sheet.rect(x, 0, run, 1, rng.choice(("#F2EEE2", "#E9E5DA", "#E2DED3")))
        if rng.random() < 0.55:
            sheet.rect(x + run // 3, 1, max(1, run // 2), 1, SLAB_LIT)
        x += run
    return sheet


STANDING, HANGING = 12, 10


def standing():
    """What stands along a floor, all of it low: bushings, boxes, dead cable."""
    rng = random.Random(739)
    sheet = Sheet(32 * STANDING, 32)
    middles = [cell * 32 + 16 for cell in range(STANDING)]
    for cell, discs in ((0, (3,)), (1, (2, 4)), (2, (3, 3, 2))):
        for number, count in enumerate(discs):
            x = middles[cell] + round((number - (len(discs) - 1) / 2) * 9)
            insulator(sheet, x, 30 - count * 5, count)
            sheet.rect(x - 3, 30, 7, 2, PLATE_LOW)
            sheet.rect(x, 28 - count * 5, 1, 2, COPPER[2])
    x = middles[3]  # a junction box, its lid hanging
    sheet.rect(x - 8, 18, 16, 14, INK)
    sheet.rect(x - 7, 19, 14, 12, PLATE[2])
    sheet.rect(x - 7, 19, 14, 1, PLATE_LIT)
    sheet.rect(x - 4, 22, 8, 6, DEEP)
    for wire in (-3, 0, 2):
        sheet.rect(x + wire, 22, 1, 5, COPPER[2])
    for cell, rings in ((4, 4), (5, 2)):  # cable left in a coil
        for ring in range(rings):
            half = 11 - ring
            sheet.rect(middles[cell] - half, 29 - ring * 3, 2 * half, 3, RUBBER[1])
            sheet.rect(middles[cell] - half, 29 - ring * 3, 2 * half, 1, RUBBER[2])
    for cell, stubs in ((6, 5), (7, 3)):  # conductors cut off at the floor
        for stub in range(stubs):
            x = middles[cell] + (stub - stubs // 2) * 4
            tall = rng.randrange(5, 13)
            lean = rng.choice((-2, 0, 2))
            for step in range(tall):
                sheet.rect(x + lean * step // tall, 31 - step, 2, 1, RUBBER[1])
            sheet.rect(x + lean, 30 - tall, 2, 2, COPPER[2])
    x = middles[8]  # a valve
    sheet.rect(x - 2, 20, 4, 12, PLATE[2])
    sheet.rect(x - 8, 17, 16, 3, RED[1])
    sheet.rect(x - 8, 17, 16, 1, PLATE_LIT)
    sheet.rect(x - 5, 29, 10, 3, PLATE_LOW)
    x = middles[9]  # a fallen disc or two
    for offset in (-7, 2):
        sheet.rect(x + offset, 29, 10, 3, CERAMIC[0])
        sheet.rect(x + offset, 29, 10, 1, CERAMIC[2])
    for cell in (10, 11):
        for _ in range(16):
            sheet.rect(
                middles[cell] + rng.randrange(-12, 11),
                31 - rng.randrange(0, 3),
                rng.randrange(1, 4),
                1,
                rng.choice((PLATE[1], PLATE_LOW, COPPER[1], CERAMIC[0])),
            )
    return sheet


def hanging():
    """What hangs under a slab: cables by the bundle, strings of insulators."""
    sheet = Sheet(32 * HANGING, 64)

    def drop(x, length, sway, bare=True):
        bend = 0
        for y in range(length):
            bend = round(sway * math.sin(y / length * 2.6))
            sheet.rect(x + bend, y, 2, 1, RUBBER[1])
            sheet.dot(x + bend, y, RUBBER[2])
        if bare:
            for strand in (-1, 0, 2):
                sheet.rect(x + bend + strand, length, 1, 3, COPPER[2])

    for cell, drops in (
        (0, ((-5, 34, 3), (1, 20, -2), (5, 44, 2))),
        (1, ((-2, 28, 4),)),
        (2, ((-8, 18, 2), (-3, 50, 3), (2, 30, -3), (7, 22, 2))),
        (3, ((-4, 14, 1), (3, 24, -2))),
    ):
        for offset, length, sway in drops:
            drop(cell * 32 + 16 + offset, length, sway)
    for cell, discs in ((4, 5), (5, 8), (6, 3)):
        x = cell * 32 + 16
        sheet.rect(x, 0, 1, 4, PLATE_LIT)
        insulator(sheet, x, 4, discs)
        drop(x, 0 + 1, 0, bare=False)
        sheet.rect(x - 1, 4 + discs * 5, 3, 4, COPPER[1])
    for cell, reach in ((7, 14), (8, 20)):  # a loop, both ends up in the tray
        left = cell * 32 + 5
        for step in range(22):
            y = round(reach * math.sin(step / 21 * math.pi))
            after = round(reach * math.sin((step + 1) / 21 * math.pi))
            top, tall = min(y, after), abs(after - y) + 2
            sheet.rect(left + step, top, 1, tall, RUBBER[1])
            sheet.dot(left + step, top, RUBBER[2])
    for y in range(40):  # a chain and its hook
        if y % 5 != 4:
            sheet.rect(9 * 32 + 15, y, 2, 1, PLATE_LIT if y % 5 == 0 else PLATE[1])
    for x, y in ((14, 40), (14, 41), (14, 42), (15, 43), (16, 43), (17, 42), (17, 41)):
        sheet.rect(9 * 32 + x, y, 2, 1, PLATE_LIT)
    return sheet


def rotor():
    """In place of the fan in a wall: a small dead turbine, still in its ring.
    The sheet keeps the fan's four frames, all alike."""
    cell = Sheet(32, 32, INK)
    cell.rect(1, 1, 30, 30, PLATE[1])
    cell.rect(1, 1, 30, 1, PLATE_LIT)
    for x, y in ((3, 3), (27, 3), (3, 27), (27, 27)):
        rivet(cell, x, y)
    ys, xs = np.mgrid[0:32, 0:32] - 15.5
    far, angle = np.hypot(xs, ys), np.arctan2(ys, xs)
    for radius, colour in ((14.5, INK), (13.5, SLAB), (11.6, INK)):
        cell.rgba[far < radius] = (*ImageColor.getrgb(colour), 255)
    sweep = np.mod(angle + far * 0.09, math.tau / 12) / (math.tau / 12)
    cell.rgba[(far < 11) & (sweep < 0.62), :3] = ImageColor.getrgb(PLATE[0])
    cell.rgba[(far < 11) & (sweep < 0.2), :3] = ImageColor.getrgb(PLATE_LIT)
    cell.rgba[far < 4, :3] = ImageColor.getrgb(SLAB)
    cell.rgba[far < 2, :3] = ImageColor.getrgb(INK)
    sheet = Sheet(128, 32)
    sheet.rgba[:] = np.tile(cell.rgba, (1, 4, 1))
    return sheet


def dead_tube():
    """In place of the tube under a platform: its glass grey, one end down."""
    sheet = Sheet(48, TILE)
    sheet.rect(0, 0, 48, 4, INK)
    sheet.rect(1, 0, 46, 2, PLATE[2])
    sheet.rect(1, 0, 46, 1, PLATE_LIT)
    for x in range(4, 44):
        y = 4 + (x - 4) // 14
        sheet.rect(x, y, 1, 3, GLASS[1])
        sheet.dot(x, y, CERAMIC[1])
    sheet.rect(3, 3, 3, 5, PLATE[1])
    sheet.rect(42, 3, 3, 7, PLATE[1])
    return sheet


def dead_lamp():
    """In place of the caged lamp: the cage, and a bulb gone black."""
    sheet = Sheet(32, 64)
    sheet.rect(15, 0, 2, 35, RUBBER[2])
    for row in range(7):
        sheet.rect(15 - row, 35 + row, 2 + 2 * row, 1, PLATE[2])
        sheet.dot(15 - row, 35 + row, PLATE_LIT)
    sheet.rect(10, 42, 12, 13, GLASS[0])
    sheet.rect(12, 44, 2, 6, GLASS[1])
    for x in (9, 15, 22):
        sheet.rect(x, 42, 1, 14, PLATE_LIT)
    sheet.rect(9, 48, 14, 1, PLATE_LIT)
    sheet.rect(9, 55, 14, 2, PLATE[1])
    return sheet


def export(output):
    """Write the surfaces, the replaced props and the growth under `output`."""
    output = Path(output)
    for name, sheet in (
        ("wall", wall()),
        ("floor", floor()),
        ("lip", lip()),
        ("ceiling", ceiling()),
        ("side_left", side()),
        ("side_right", side(mirrored=True)),
        ("standing", standing()),
        ("hanging", hanging()),
    ):
        sheet.save(output / f"surfaces/textures/power_station/{name}.png")
    for name, sheet in (
        ("corner", corner()),
        ("ledge", ledge()),
        ("rotor", rotor()),
        ("dead_tube", dead_tube()),
        ("dead_lamp", dead_lamp()),
    ):
        sheet.save(output / f"props/power_station/{name}.png")
