"""Chapter 1's platforms: the concrete of an abandoned city.

The shared sci-fi tiles are 16 px squares, so a floor repeats every half H.
These replace them through the `ruins` colorway with strips up to 768 px long
(24 H) and a wall 512 px square, drawn at the same 32 px per H, so cracks, rebar, worn hazard
paint and broken windows land irregularly. Every sheet tiles on itself.

Concrete stays in the middle of the range: lighter than the near-black
bodies that cross it, darker than the misty skyline behind it. Its top lip is
the lightest line in a room, because it is where one stands.
"""

from __future__ import annotations

import random
from pathlib import Path

import numpy as np
from PIL import Image, ImageColor

ROOT = Path(__file__).resolve().parents[2]
PACK = ROOT / "src/assets/props/sci_fi"
PERIOD = 256
WALL_SIZE = 512
FLOOR_LENGTH = 768
TILE = 16

INK = "#151A20"
DEEP = "#1E252C"
WALL = "#28313A"
WALL_LIT = "#313C45"
PANEL = "#3C4850"
SLAB = "#59666A"
SLAB_LIT = "#7F8C89"
LIP = "#C3C8B6"
RUST = ("#4A2E28", "#7A4330", "#B0643A")
# Hazard paint, aged to a dull ochre: scenery, well under the armor's gold and
# the orange of an enemy winding up.
PAINT = ("#8F7B4E", "#A08A58")
# The glass of a routine tube, dimmed with grime, one end of it dead.
TUBE_GLASS = ("#B98A3C", "#DDBB76", "#4A4640")
MOSS = ("#2E4A38", "#4C6F41", "#7F9C4C", "#B2C267")
BRICK = ("#4B3433", "#62423C")


class Sheet:
    """Whole pixels on a sheet that wraps on both axes."""

    def __init__(self, width, height, colour=None):
        self.width, self.height = width, height
        self.rgba = np.zeros((height, width, 4), dtype=np.uint8)
        if colour:
            self.rect(0, 0, width, height, colour)

    def dot(self, x, y, colour):
        self.rgba[int(y) % self.height, int(x) % self.width] = (
            *ImageColor.getrgb(colour),
            255,
        )

    def rect(self, x, y, width, height, colour):
        for row in range(int(y), int(y + height)):
            for column in range(int(x), int(x + width)):
                self.dot(column, row, colour)

    def save(self, path):
        path.parent.mkdir(parents=True, exist_ok=True)
        Image.fromarray(self.rgba).save(path, optimize=True)


def crack(sheet, rng, x, y, length, colour=INK, limit=None):
    """A crack wandering down from (x, y), forking now and then."""
    for step in range(length):
        if limit is not None and y + step >= limit:
            break
        sheet.dot(x, y + step, colour)
        if rng.random() < 0.55:
            x += rng.choice((-1, 1))
            sheet.dot(x, y + step, colour)
        if rng.random() < 0.12:
            for fork in range(rng.randrange(2, 5)):
                sheet.dot(x + fork, y + step + fork // 2, colour)


def bricks(sheet, rng, x, y, width, height):
    """Plaster fallen off in a ragged patch, the brick showing through."""
    for row in range(height):
        inset = rng.randrange(0, 4) + abs(row - height // 2) // 4
        for column in range(inset, width - inset):
            joint = row % 4 == 3 or (column + (row // 4 % 2) * 4) % 8 == 7
            lit = (column // 8 + row // 4 * 3) % 5 == 0
            sheet.dot(x + column, y + row, DEEP if joint else BRICK[lit])
        sheet.dot(x + inset - 1, y + row, INK)
        sheet.dot(x + width - inset, y + row, WALL_LIT)


def window(sheet, rng, x, y):
    """A dead window: an empty frame, a shard or two, or boards across it."""
    sheet.rect(x - 1, y - 1, 22, 28, INK)
    sheet.rect(x, y, 20, 26, "#10151B")
    sheet.rect(x - 2, y + 27, 24, 2, PANEL)
    sheet.rect(x + 9, y, 2, 26, DEEP)
    sheet.rect(x, y + 12, 20, 1, DEEP)
    kind = rng.randrange(3)
    if kind == 0:
        for top in (4, 11, 19):
            lean = rng.choice((-2, 0, 2))
            for column in range(22):
                level = y + top + round(lean * column / 21)
                sheet.rect(x - 1 + column, level, 1, 4, "#453B35")
                sheet.dot(x - 1 + column, level, "#5B4C41")
    else:
        for pane in ((0, 0), (11, 13)) if kind == 1 else ((11, 0),):
            for row in range(9):
                for column in range(9 - row):
                    sheet.dot(x + pane[0] + column, y + pane[1] + row, "#33464E")
            for step in range(6):
                sheet.dot(x + pane[0] + 6 - step, y + pane[1] + step, "#54707A")


def wall():
    """The mass of a building: cast panels, stained, with what it lost. Each
    64 px panel holds one thing at most, and most hold nothing."""
    rng = random.Random(11)
    size = WALL_SIZE
    sheet = Sheet(size, size, WALL)
    cells = [(column, row) for row in range(8) for column in range(8)]
    for column, row in cells:
        x, y = column * 64, row * 64
        if rng.random() < 0.4:
            sheet.rect(x, y, 64, 64, "#2B353E")
        sheet.rect(x, y, 64, 1, INK)
        sheet.rect(x, y, 1, 64, INK)
        sheet.rect(x + 1, y + 1, 63, 1, WALL_LIT)
        for hole in ((6, 7), (57, 7), (6, 57), (57, 57)):
            sheet.rect(x + hole[0], y + hole[1], 2, 2, INK)
            sheet.dot(x + hole[0], y + hole[1] + 2, WALL_LIT)
    for _ in range(1600):
        sheet.rect(
            rng.randrange(size),
            rng.randrange(size),
            rng.randrange(1, 4),
            1,
            rng.choice((DEEP, WALL_LIT)),
        )
    # Damp run down from the panel joints.
    for _ in range(100):
        x, y = rng.randrange(size), rng.randrange(8) * 64 + 2
        for step in range(rng.randrange(5, 22)):
            if step % 3 != 2:
                sheet.dot(x, y + step, DEEP)
    rng.shuffle(cells)
    for column, row in cells[:13]:
        window(sheet, rng, column * 64 + 22, row * 64 + 18)
    for column, row in cells[13:21]:
        width, height = rng.randrange(28, 48), rng.randrange(16, 34)
        bricks(sheet, rng, column * 64 + 8, row * 64 + 14, width, height)
    for column, row in cells[21:38]:
        crack(
            sheet,
            rng,
            column * 64 + rng.randrange(10, 54),
            row * 64 + 2,
            rng.randrange(14, 44),
        )
    # Two pipes the whole way down, clamped, rust run out of the clamps.
    for pipe in (134, 390):
        for y in range(size):
            for offset, colour in enumerate((INK, DEEP, PANEL, WALL_LIT, INK)):
                sheet.dot(pipe + offset, y, colour)
        for y in range(pipe % 64 + 24, size + 24, 64):
            sheet.rect(pipe - 2, y, 9, 4, RUST[0])
            sheet.rect(pipe - 1, y, 7, 1, RUST[1])
            sheet.rect(pipe + 2, y + 4, 1, rng.randrange(6, 16), RUST[0])
    return sheet


def floor(hazard=True):
    """The top of a slab: a worn pale lip, moss in the dips, a chipped edge."""
    rng = random.Random(23)
    length = FLOOR_LENGTH
    sheet = Sheet(length, TILE, WALL)
    sheet.rect(0, 0, length, 2, LIP)
    sheet.rect(0, 2, length, 1, SLAB_LIT)
    sheet.rect(0, 3, length, 6, SLAB)
    sheet.rect(0, 9, length, 1, PANEL)
    sheet.rect(0, 10, length, 1, INK)
    for _ in range(280):
        sheet.rect(
            rng.randrange(length),
            rng.randrange(3, 9),
            rng.randrange(1, 4),
            1,
            rng.choice((PANEL, "#647174")),
        )
    if hazard:
        for start, width in ((148, 62), (520, 40)):
            for x in range(start, start + width):
                worn = min(x - start, start + width - x) / 14
                for y in range(4, 8):
                    if rng.random() < min(0.8, 0.2 + worn):
                        stripe = (x + y) // 5 % 2
                        sheet.dot(x, y, PAINT[(x // 3 + y) % 2] if stripe else PANEL)
    x = 0
    while x < length - 30:
        sheet.rect(x, 1, 1, 9, INK)
        sheet.rect(x + 1, 3, 1, 6, SLAB_LIT)
        x += rng.randrange(58, 118)
    # Bites out of the edge, the rebar showing at the bottom of them.
    for x in (84, 262, 344, 470, 618, 702):
        width = rng.randrange(8, 19)
        for column in range(width):
            depth = 3 + min(column, width - 1 - column, 3)
            sheet.rect(x + column, 3, 1, depth, DEEP)
        sheet.rect(x + 1, 6, width - 2, 1, RUST[1])
        sheet.dot(x + width // 2, 6, RUST[2])
    for _ in range(11):
        crack(sheet, rng, rng.randrange(length), 2, 8, INK, 10)
    x = 6
    while x < length - 50:
        width = rng.choice((8, 14, 22, 30, 46))
        for column in range(width):
            depth = min(column, width - 1 - column, 3) + rng.randrange(0, 3)
            sheet.dot(x + column, 0, MOSS[3] if rng.random() < 0.5 else MOSS[2])
            sheet.rect(x + column, 1, 1, 1 + depth // 2, MOSS[2])
            sheet.rect(x + column, 2 + depth // 2, 1, depth // 2 + 1, MOSS[1])
            if rng.random() < 0.3:
                sheet.dot(x + column, 4 + depth // 2, MOSS[0])
        x += width + rng.randrange(16, 92)
    return sheet


def ceiling():
    """The underside: a riveted steel beam, rusting, under the slab."""
    rng = random.Random(37)
    sheet = Sheet(PERIOD, TILE, WALL)
    sheet.rect(0, 5, PERIOD, 1, INK)
    sheet.rect(0, 6, PERIOD, 1, SLAB)
    sheet.rect(0, 7, PERIOD, 5, PANEL)
    sheet.rect(0, 12, PERIOD, 1, DEEP)
    sheet.rect(0, 13, PERIOD, 2, SLAB)
    sheet.rect(0, 15, PERIOD, 1, INK)
    for x in range(6, PERIOD, 16):
        sheet.rect(x, 9, 2, 2, INK)
        sheet.dot(x, 8, SLAB_LIT)
    for start, width in ((18, 38), (100, 22), (160, 52), (238, 14)):
        for x in range(start, start + width):
            reach = min(x - start, start + width - 1 - x, 4)
            for y in range(12 - reach, 15):
                if y != 12 and rng.random() < 0.8:
                    sheet.dot(x, y, RUST[1] if rng.random() < 0.75 else RUST[2])
    for x in (64, 192):
        sheet.rect(x, 6, 2, 9, INK)
        sheet.rect(x + 2, 6, 1, 9, SLAB_LIT)
    return sheet


def side(mirrored=False):
    """A wall's outer face, on the left of the tile; mirrored for the right."""
    rng = random.Random(53)
    sheet = Sheet(TILE, PERIOD, WALL)
    sheet.rect(0, 0, 1, PERIOD, SLAB_LIT)
    sheet.rect(1, 0, 4, PERIOD, SLAB)
    sheet.rect(5, 0, 1, PERIOD, PANEL)
    sheet.rect(6, 0, 1, PERIOD, INK)
    for _ in range(70):
        sheet.rect(rng.randrange(1, 4), rng.randrange(256), 2, 1, PANEL)
    for y in (0, 64, 128, 192):
        sheet.rect(0, y, 6, 1, INK)
        sheet.rect(0, y + 1, 5, 1, SLAB_LIT)
    for y, height in ((20, 22), (100, 16), (206, 28)):
        for row in range(height):
            wide = 2 + min(row, height - 1 - row, 3)
            sheet.rect(0, y + row, wide, 1, BRICK[row // 4 % 2])
            if row % 4 == 3:
                sheet.rect(0, y + row, wide, 1, DEEP)
    for y, height in ((46, 26), (150, 34)):
        for row in range(height):
            wide = 1 + min(row, height - 1 - row, 3) // 2 + rng.randrange(2)
            sheet.rect(0, y + row, wide, 1, MOSS[1])
            sheet.dot(0, y + row, MOSS[2])
    if mirrored:
        sheet.rgba = sheet.rgba[:, ::-1].copy()
    return sheet


def corner():
    """The joint where edges meet: an iron bracket bolted over the slab."""
    sheet = Sheet(TILE, TILE, INK)
    sheet.rect(1, 1, 14, 14, PANEL)
    sheet.rect(1, 1, 14, 1, SLAB_LIT)
    sheet.rect(1, 2, 1, 13, SLAB)
    sheet.rect(3, 4, 10, 9, WALL_LIT)
    sheet.rect(3, 4, 10, 1, DEEP)
    for x in (4, 10):
        for y in (6, 10):
            sheet.rect(x, y, 2, 2, INK)
            sheet.dot(x, y, SLAB_LIT)
    sheet.rect(1, 13, 8, 2, RUST[0])
    sheet.rect(2, 13, 4, 1, RUST[1])
    sheet.rect(12, 12, 3, 3, RUST[1])
    return sheet


def tube():
    """The tube let into a slab's underside, as the city left it: a grimy
    housing, its glass dulled and one end gone dark."""
    sheet = Sheet(48, TILE)
    sheet.rect(0, 0, 48, 5, INK)
    sheet.rect(1, 0, 46, 2, PANEL)
    sheet.rect(1, 0, 46, 1, SLAB)
    sheet.rect(3, 3, 30, 2, TUBE_GLASS[0])
    sheet.rect(9, 3, 18, 1, TUBE_GLASS[1])
    sheet.rect(33, 3, 12, 2, TUBE_GLASS[2])
    sheet.dot(37, 3, DEEP)
    return sheet


def ledge():
    """The floating ledge: a broken length of kerb, rebar out of both ends."""
    strip = floor(hazard=False).rgba[:, 250:298].copy()
    sheet = Sheet(48, TILE)
    alpha = np.asarray(Image.open(PACK / "green_slab.png").convert("RGBA"))[..., 3]
    sheet.rgba[:] = strip
    sheet.rgba[..., 3] = alpha
    filled = alpha > 0
    below = np.vstack([filled[1:], np.zeros((1, 48), bool)])
    sheet.rgba[filled & ~below, :3] = ImageColor.getrgb(INK)
    return sheet


TUFT = 32


def tufts():
    """Eight plants to stand along a floor, rooted on the cell's last row."""
    rng = random.Random(71)
    sheet = Sheet(TUFT * 8, TUFT)
    for cell in range(8):
        middle = cell * TUFT + 16
        blades = (5, 7, 9, 6, 11, 8, 5, 12)[cell]
        tall = (6, 8, 10, 13, 8, 15, 5, 11)[cell]
        for blade in range(blades):
            x = middle + (blade - blades / 2) * 1.6
            height = max(3, round(tall * rng.uniform(0.5, 1)))
            lean = rng.uniform(-0.35, 0.35) + (blade / blades - 0.5) * 0.5
            for step in range(height):
                tone = MOSS[min(3, 1 + step * 3 // max(1, height))]
                sheet.dot(x + lean * step * step / height, 31 - step, tone)
        if cell in (3, 5):  # seed heads, and a small pale flower
            for offset in (-3, 2, 5):
                sheet.rect(middle + offset, 32 - tall, 2, 2, "#E4D9A8")
                sheet.rect(middle + offset, 34 - tall, 1, tall - 2, MOSS[1])
    return sheet


HANG = (32, 64)


def hangings():
    """Eight things to hang under a slab: ivy, torn cable, bent rebar."""
    rng = random.Random(89)
    sheet = Sheet(HANG[0] * 8, HANG[1])
    for cell in range(8):
        middle = cell * 32 + 16
        if cell in (0, 1, 3, 4, 6):
            for offset in range(-8, 9, 4):
                x = middle + offset + rng.randrange(-1, 2)
                for y in range(rng.randrange(9, (24, 34, 0, 44, 20, 0, 30)[cell])):
                    if rng.random() < 0.18:
                        x += rng.choice((-1, 1))
                    sheet.dot(x, y, MOSS[0])
                    if y % 3 == offset % 3:
                        way = rng.choice((-1, 1))
                        sheet.rect(x + min(way, 0), y, 2, 2, MOSS[1])
                        sheet.dot(x + way, y, MOSS[2])
        elif cell in (2, 7):
            for offset, length in ((-4, 38), (1, 24), (4, 50 if cell == 7 else 30)):
                bend = 0
                for y in range(length):
                    bend = round(2 * np.sin(y / 9 + offset))
                    sheet.dot(middle + offset + bend, y, INK)
                    sheet.dot(middle + offset + bend + 1, y, PANEL)
                sheet.rect(middle + offset + bend, length, 2, 2, RUST[2])
        else:
            for offset, length, bend in ((-6, 12, -1), (0, 17, 1), (5, 10, 1)):
                for y in range(length):
                    x = middle + offset + bend * max(0, y - length + 6)
                    sheet.dot(x, y, RUST[1])
                    sheet.dot(x + 1, y, RUST[0])
    return sheet


def export(output):
    """Write the surfaces, the replaced props and the growth under `output`."""
    surfaces = output / "surfaces/textures/ruins"
    for name, sheet in (
        ("wall", wall()),
        ("floor", floor()),
        ("ceiling", ceiling()),
        ("side_left", side()),
        ("side_right", side(mirrored=True)),
        ("tufts", tufts()),
        ("hangings", hangings()),
    ):
        sheet.save(surfaces / f"{name}.png")
    corner().save(output / "props/ruins/corner.png")
    ledge().save(output / "props/ruins/ledge.png")
    tube().save(output / "props/ruins/tube_light.png")
