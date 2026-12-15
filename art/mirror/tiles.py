"""Chapter 9's platforms: the polished stone, silver frames and glass of a
city of mirrors, a thin film of still water over every floor.

The `mirror` colorway puts these in place of the shared sci-fi tiles, at the
same 32 px to the H. The wall, 32 H by 24 H, is dark polished stone laid in
tall slabs, veined like marble, with mirror panels set into it in silver
frames, a few of them cracked. The floor, 24 H long, is a walkway of glass and
stone tiles in a silver band, and still water lies over it: its pale film is
the floor's lip, the line one stands on.

Stone is a cold blue-black so the bodies of the cast read against the pale
sky, and only glass and water are light. Nothing here is warm: crimson is the
reflections' alone.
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

INK = "#10151E"
STONE = ("#212A37", "#252F3D", "#293443", "#2D3848")
STONE_LIT = "#3A4758"
STONE_LOW = "#1A212C"
VEIN = ("#3E4C5F", "#56677C", "#7D90A6")
SILVER = ("#454E5C", "#78838F", "#B0BAC6", "#E0E6EE")
GLASS = ("#4F6984", "#6F8DAA", "#9CB8CF", "#CFE1EE")
WATER = ("#86A9C0", "#B8D2E2", "#E9F4FB")
SHEEN = "#F4FAFF"
LIGHT = ("#BFE6FF", "#EAF7FF")


def veins(sheet, rng, left, top, width, height, count):
    """Pale veins wandering down across a slab, as in polished marble."""
    for _ in range(count):
        x = left + rng.randrange(width)
        y = top + rng.randrange(max(1, height // 3))
        drift = rng.choice((-1, 1)) * rng.uniform(0.3, 1.1)
        for step in range(rng.randrange(height // 3, height)):
            if top + 1 < y < top + height - 1 and left < x < left + width - 1:
                sheet.dot(x, y, VEIN[0] if step % 7 else VEIN[1])
            y += 1
            x += round(drift + math.sin(step / 5) * 0.6)


def mirror_panel(sheet, rng, x, y, width, height, cracked=False):
    """A mirror set into the stone: silver frame, the pale sky in its glass,
    two streaks of sheen across it; a cracked one shows where it broke."""
    sheet.rect(x - 1, y - 1, width + 2, height + 2, INK)
    sheet.rect(x, y, width, height, SILVER[1])
    sheet.rect(x, y, width, 1, SILVER[3])
    sheet.rect(x, y, 1, height, SILVER[2])
    sheet.rect(x + width - 1, y, 1, height, SILVER[0])
    sheet.rect(x, y + height - 1, width, 1, SILVER[0])
    inner = (x + 2, y + 2, width - 4, height - 4)
    sheet.rect(inner[0] - 1, inner[1] - 1, inner[2] + 2, inner[3] + 2, INK)
    for row in range(inner[3]):
        along = row / max(1, inner[3] - 1)
        tone = GLASS[3 - min(3, int(along * 3.6))]
        sheet.rect(inner[0], inner[1] + row, inner[2], 1, tone)
    for offset in (inner[2] // 4, inner[2] // 2 + 2):
        for step in range(inner[3]):
            column = inner[0] + offset + step // 3
            if inner[0] <= column < inner[0] + inner[2] and step % 9 < 6:
                sheet.dot(column, inner[1] + inner[3] - 1 - step, SHEEN)
    if cracked:
        cx = inner[0] + rng.randrange(2, max(3, inner[2] - 2))
        cy = inner[1] + rng.randrange(inner[3] // 4, inner[3] * 3 // 4)
        for _ in range(5):
            angle = rng.uniform(0, math.tau)
            length = rng.randrange(inner[3] // 4, inner[3] // 2 + 2)
            for step in range(length):
                px = round(cx + math.cos(angle) * step)
                py = round(cy + math.sin(angle) * step)
                if (
                    inner[0] <= px < inner[0] + inner[2]
                    and inner[1] <= py < inner[1] + inner[3]
                ):
                    sheet.dot(px, py, INK if step % 4 else SHEEN)
                angle += rng.uniform(-0.15, 0.15)


def slabs(width, height, seed, rows=96):
    """Tall slabs of polished stone, coursed with staggered joints."""
    rng = random.Random(seed)
    sheet = Sheet(width, height, STONE[0])
    placed = []
    for top in range(0, height, rows):
        x = rng.randrange(0, 60)
        while x < width + 60:
            run = rng.randrange(72, 176)
            tone = rng.choice(STONE)
            sheet.rect(x, top, run, rows, tone)
            sheet.rect(x, top, run, 1, STONE_LIT)
            sheet.rect(x, top + 1, 1, rows - 1, STONE_LIT)
            sheet.rect(x, top + rows - 1, run, 1, INK)
            sheet.rect(x + run - 1, top, 1, rows, INK)
            veins(
                sheet, rng, x % width, top, min(run, width), rows, rng.randrange(1, 4)
            )
            placed.append((x % width, top, run, rows))
            x += run
    return sheet, placed, rng


def wall():
    """The mass of the city: slabs of stone, a few mirrors set in them, and
    water left running down from the floors above."""
    sheet, placed, rng = slabs(*WALL_SIZE, 901)
    width, height = WALL_SIZE
    # Thin bands of silver along some courses, the line of a frieze.
    for top in (192, 480):
        sheet.rect(0, top - 3, width, 1, INK)
        sheet.rect(0, top - 2, width, 1, SILVER[2])
        sheet.rect(0, top - 1, width, 1, SILVER[0])
    rng.shuffle(placed)
    panels = 0
    for left, top, run, rows in placed:
        if panels >= 16 or run < 60:
            continue
        panel_w = rng.choice((22, 26, 30, 36))
        panel_h = rng.choice((44, 56, 64))
        x = left + rng.randrange(8, run - panel_w - 6)
        y = top + rng.randrange(10, rows - panel_h - 8)
        if y + panel_h >= height - 2 or x + panel_w >= width - 2:
            continue
        mirror_panel(sheet, rng, x, y, panel_w, panel_h, cracked=rng.random() < 0.35)
        panels += 1
    # Damp streaks down the stone.
    for _ in range(90):
        x, y = rng.randrange(width), rng.randrange(height)
        for step in range(rng.randrange(10, 46)):
            if step % 5 != 4:
                sheet.dot(x, y + step, STONE_LOW)
    return sheet


def floor():
    """A walkway of glass and stone tiles in a silver band, still water over
    it: the water's pale film is the line one stands on."""
    rng = random.Random(907)
    length = FLOOR_LENGTH
    sheet = Sheet(length, TILE, STONE[1])
    # Under the band: the stone, its joints and veins.
    x = 0
    while x < length:
        run = rng.randrange(36, 96)
        sheet.rect(x, 8, run, 8, rng.choice(STONE))
        sheet.rect(x, 8, 1, 8, INK)
        if rng.random() < 0.5:
            for step in range(6):
                sheet.dot(
                    x + rng.randrange(4, max(5, run - 4)) + step, 9 + step, VEIN[0]
                )
        x += run
    # The tiles: glass and stone by turns, the glass holding the sky.
    x = 0
    glass = False
    while x < length:
        run = rng.randrange(18, 42)
        if glass:
            sheet.rect(x, 2, run, 3, GLASS[2])
            sheet.rect(x, 4, run, 1, GLASS[1])
            for step in range(0, run, 7):
                sheet.dot(x + step + 2, 3, SHEEN)
        else:
            sheet.rect(x, 2, run, 3, STONE_LIT)
            sheet.rect(x, 4, run, 1, STONE[3])
        sheet.rect(x, 2, 1, 3, INK)
        glass = not glass or rng.random() < 0.3
        x += run
    # The water's film over it all, glinting.
    sheet.rect(0, 0, length, 1, WATER[2])
    sheet.rect(0, 1, length, 1, WATER[1])
    for _ in range(40):
        sheet.rect(rng.randrange(length), 1, rng.randrange(3, 12), 1, SHEEN)
    # The silver band holding the walkway, and its studs.
    sheet.rect(0, 5, length, 1, SILVER[3])
    sheet.rect(0, 6, length, 1, SILVER[1])
    sheet.rect(0, 7, length, 1, INK)
    for x in range(6, length, 32):
        sheet.dot(x, 6, SILVER[3])
    # Water spilling over the edge here and there.
    for _ in range(14):
        x = rng.randrange(length)
        for step in range(rng.randrange(3, 9)):
            sheet.dot(x, 5 + step, WATER[0] if step % 3 else WATER[1])
    return sheet


def ceiling():
    """The underside: a silver moulding with its dentils, and drops of water
    gathering under it."""
    rng = random.Random(911)
    length = CEILING_LENGTH
    sheet = Sheet(length, TILE, STONE_LOW)
    sheet.rect(0, 3, length, 1, INK)
    sheet.rect(0, 4, length, 1, SILVER[2])
    sheet.rect(0, 5, length, 2, SILVER[1])
    sheet.rect(0, 7, length, 1, SILVER[0])
    for x in range(0, length, 8):
        sheet.rect(x + 1, 8, 5, 3, SILVER[1])
        sheet.rect(x + 1, 8, 5, 1, SILVER[2])
        sheet.rect(x + 6, 8, 1, 3, INK)
    sheet.rect(0, 11, length, 3, STONE[0])
    sheet.rect(0, 14, length, 2, INK)
    for _ in range(26):
        x = rng.randrange(length)
        sheet.dot(x, 14, WATER[0])
        sheet.dot(x, 15, WATER[1])
    return sheet


def side(mirrored=False):
    """A wall's outer face: a silver pilaster before the stone, inlaid with
    small diamonds of mirror."""
    rng = random.Random(919 + mirrored)
    sheet = Sheet(TILE, SIDE_LENGTH, STONE[1])
    for y in range(0, SIDE_LENGTH, 32):
        sheet.rect(8, y + rng.randrange(0, 10), 8, 1, INK)
    sheet.rect(0, 0, 1, SIDE_LENGTH, SILVER[3])
    sheet.rect(1, 0, 2, SIDE_LENGTH, SILVER[2])
    sheet.rect(3, 0, 3, SIDE_LENGTH, SILVER[1])
    sheet.rect(6, 0, 1, SIDE_LENGTH, SILVER[0])
    sheet.rect(7, 0, 1, SIDE_LENGTH, INK)
    for y in range(20, SIDE_LENGTH, 48):
        for row, half in enumerate((0, 1, 2, 1, 0)):
            sheet.rect(3 - half, y + row, 2 * half + 1, 1, GLASS[3 - row % 2])
        sheet.dot(3, y - 1, INK)
        sheet.dot(3, y + 5, INK)
    if mirrored:
        sheet.rgba = sheet.rgba[:, ::-1].copy()
    return sheet


def corner():
    """Where edges meet: a silver boss with a round mirror in it."""
    sheet = Sheet(TILE, TILE, INK)
    sheet.rect(1, 1, 14, 14, SILVER[1])
    sheet.rect(1, 1, 14, 1, WATER[2])
    sheet.rect(1, 2, 1, 13, SILVER[2])
    sheet.rect(14, 2, 1, 13, SILVER[0])
    ys, xs = np.mgrid[0:TILE, 0:TILE] - 7.5
    far = np.hypot(xs, ys)
    sheet.rgba[(far < 5.2) & (far >= 4.2)] = (*ImageColor.getrgb(INK), 255)
    sheet.rgba[far < 4.2] = (*ImageColor.getrgb(GLASS[2]), 255)
    sheet.rgba[(far < 4.2) & (ys < -1)] = (*ImageColor.getrgb(GLASS[3]), 255)
    sheet.dot(6, 5, SHEEN)
    sheet.dot(7, 6, SHEEN)
    return sheet


def ledge():
    """The floating ledge: a slab of glass in a silver frame, water on it."""
    sheet = Sheet(48, TILE)
    sheet.rect(0, 0, 48, 16, GLASS[1])
    sheet.rect(0, 0, 48, 1, WATER[2])
    sheet.rect(0, 1, 48, 1, WATER[1])
    sheet.rect(0, 2, 48, 4, GLASS[2])
    for x in range(4, 48, 11):
        for step in range(5):
            sheet.dot(x + step, 6 - step, SHEEN)
    sheet.rect(0, 6, 48, 1, SILVER[3])
    sheet.rect(0, 7, 48, 7, SILVER[1])
    sheet.rect(0, 13, 48, 3, SILVER[0])
    for x in range(3, 48, 9):
        sheet.dot(x, 9, SILVER[3])
    alpha = np.asarray(Image.open(PACK / "green_slab.png").convert("RGBA"))[..., 3]
    sheet.rgba[..., 3] = alpha
    filled = alpha > 0
    below = np.vstack([filled[1:], np.zeros((1, 48), bool)])
    sheet.rgba[filled & ~below, :3] = ImageColor.getrgb(INK)
    return sheet


GROWN = 32
STANDING = 14


def shard(sheet, x, base, height, lean, width=3):
    """A splinter of glass standing out of the floor, lit down one side."""
    for step in range(height):
        k = step / max(1, height - 1)
        half = max(0, round(width * (1 - k)))
        middle = round(x + lean * step)
        y = base - step
        sheet.rect(middle - half - 1, y, 1, 1, INK)
        sheet.rect(middle + half + 1, y, 1, 1, INK)
        sheet.rect(middle - half, y, 2 * half + 1, 1, GLASS[1])
        sheet.dot(middle - half, y, GLASS[3] if step % 5 else SHEEN)
    sheet.dot(round(x + lean * height), base - height, INK)


def frost(sheet, rng, middle, blades, tall):
    """Pale grass of fine glass, bending."""
    for _ in range(blades):
        x = middle + rng.randrange(-6, 7)
        height = rng.randrange(tall // 2, tall)
        bend = rng.uniform(-0.25, 0.25)
        for step in range(height):
            sheet.dot(round(x + bend * step * step / height), 31 - step,
                      SILVER[2] if step < height - 2 else SHEEN)  # fmt: skip


def standing():
    """What stands along a floor: shards, broken mirrors, glass grass, a
    lamp, a bell jar, panes leant on one another."""
    rng = random.Random(929)
    sheet = Sheet(GROWN * STANDING, GROWN)
    middles = [cell * GROWN + 16 for cell in range(STANDING)]
    for cell, splinters in (
        (0, ((0, 18, 0.1, 3), (-5, 10, -0.25, 2), (5, 8, 0.3, 2))),
        (1, ((-2, 12, 0.15, 2), (3, 7, -0.2, 2))),
        (2, ((1, 24, -0.08, 3), (-6, 14, -0.3, 2), (6, 11, 0.2, 2), (-1, 6, 0.5, 1))),
        (3, ((0, 9, 0.0, 2),)),
    ):
        for dx, height, lean, width in splinters:
            shard(sheet, middles[cell] + dx, 31, height, lean, width)
    # A broken mirror leant on nothing, and one lying in pieces.
    x = middles[4]
    sheet.rect(x - 7, 13, 12, 19, INK)
    sheet.rect(x - 6, 14, 10, 17, SILVER[1])
    sheet.rect(x - 4, 16, 6, 13, GLASS[2])
    sheet.rect(x - 4, 16, 6, 3, GLASS[3])
    for step in range(9):
        sheet.dot(x - 3 + step // 2, 27 - step, INK if step % 3 else SHEEN)
    x = middles[5]
    for dx, wide in ((-9, 6), (-2, 5), (4, 7)):
        sheet.rect(x + dx, 29, wide, 3, INK)
        sheet.rect(x + dx + 1, 29, wide - 2, 2, GLASS[2])
        sheet.dot(x + dx + 1, 29, SHEEN)
    frost(sheet, rng, middles[6], 9, 14)
    frost(sheet, rng, middles[7], 6, 9)
    frost(sheet, rng, middles[8], 11, 18)
    # A lamp of glass on a silver stem, lit cold.
    x = middles[9]
    sheet.rect(x, 12, 1, 20, SILVER[1])
    sheet.rect(x - 3, 30, 7, 2, SILVER[1])
    sheet.rect(x - 3, 6, 7, 7, INK)
    sheet.rect(x - 2, 7, 5, 5, LIGHT[0])
    sheet.rect(x - 1, 8, 3, 3, LIGHT[1])
    # A bell jar with a shard kept under it.
    x = middles[10]
    for row, half in enumerate((2, 4, 5, 6, 6, 6, 6, 6, 6, 6, 6, 6, 6, 7)):
        sheet.dot(x - half, 18 + row, INK)
        sheet.dot(x + half, 18 + row, INK)
        sheet.dot(x - half + 1, 18 + row, GLASS[3])
    sheet.rect(x - 2, 17, 5, 1, INK)
    shard(sheet, x, 30, 7, 0.1, 1)
    sheet.rect(x - 8, 31, 17, 1, SILVER[1])
    # A piece of a silver frame, fallen flat, glass still in it.
    x = middles[11]
    for column in range(-10, 11):
        lift = round(3 * (1 - (column / 10) ** 2))
        sheet.rect(x + column, 27 - lift, 1, 5, INK)
        sheet.rect(x + column, 28 - lift, 1, 2, SILVER[2] if column % 4 else SILVER[3])
        if -7 < column < 6:
            sheet.dot(x + column, 26 - lift, GLASS[3] if column % 3 else SHEEN)
    sheet.rect(x - 10, 31, 21, 1, INK)
    # Panes leant one on another.
    x = middles[12]
    for dx, height in ((-6, 17), (-1, 21), (4, 14)):
        for step in range(height):
            column = x + dx + step // 6
            sheet.dot(column - 1, 31 - step, INK)
            sheet.dot(column, 31 - step, GLASS[2] if step % 6 else SHEEN)
            sheet.dot(column + 1, 31 - step, INK)
    # A small still pool, the sky in it.
    x = middles[13]
    sheet.rect(x - 9, 30, 18, 2, INK)
    sheet.rect(x - 8, 30, 16, 1, WATER[1])
    sheet.rect(x - 4, 30, 5, 1, SHEEN)
    return sheet


HANG = (32, 64)
HANGING = 12


def drip(sheet, x, length, width=2):
    """A long drop of glass hanging from the edge, like an icicle."""
    for y in range(length):
        k = y / max(1, length - 1)
        half = max(0, round(width * (1 - k)))
        sheet.rect(x - half - 1, y, 1, 1, INK)
        sheet.rect(x + half + 1, y, 1, 1, INK)
        sheet.rect(x - half, y, 2 * half + 1, 1, GLASS[2])
        sheet.dot(x - half, y, GLASS[3] if y % 4 else SHEEN)
    sheet.dot(x, length, INK)


def thread(sheet, x, length):
    for y in range(length):
        sheet.dot(x, y, SILVER[1] if y % 3 else SILVER[2])


def hung_shard(sheet, x, top, size):
    """A shard of mirror turning on its thread."""
    thread(sheet, x, top)
    for row in range(size * 2):
        half = size - abs(size - row) // 2 - 1
        half = max(0, half)
        sheet.rect(x - half - 1, top + row, 2 * half + 3, 1, INK)
        sheet.rect(
            x - half,
            top + row,
            2 * half + 1,
            1,
            GLASS[3 - min(3, row * 4 // (size * 2))],
        )
    sheet.dot(x - 1, top + 2, SHEEN)


def chain(sheet, x, length):
    for y in range(length):
        sheet.dot(x, y, SILVER[2] if y % 4 < 2 else SILVER[0])
        if y % 4 == 1:
            sheet.dot(x - 1, y, SILVER[1])
            sheet.dot(x + 1, y, SILVER[1])


def prism(sheet, x, top):
    for row, half in enumerate((0, 1, 2, 3, 3, 2, 1, 0)):
        sheet.rect(x - half - 1, top + row, 2 * half + 3, 1, INK)
        sheet.rect(
            x - half, top + row, 2 * half + 1, 1, LIGHT[0] if row < 4 else GLASS[2]
        )
    sheet.dot(x, top + 2, LIGHT[1])


def hanging():
    """What hangs under a floor: drops of glass, shards of mirror on silver
    threads, chains with prisms, water running off."""
    sheet = Sheet(HANG[0] * HANGING, HANG[1])
    middles = [cell * HANG[0] + 16 for cell in range(HANGING)]
    for cell, drops in (
        (0, ((-6, 14, 1), (0, 26, 2), (6, 10, 1))),
        (1, ((-3, 20, 2), (5, 12, 1))),
        (2, ((-8, 8, 1), (-1, 34, 2), (7, 18, 1))),
    ):
        for dx, length, width in drops:
            drip(sheet, middles[cell] + dx, length, width)
    hung_shard(sheet, middles[3], 14, 5)
    hung_shard(sheet, middles[4] - 5, 8, 4)
    hung_shard(sheet, middles[4] + 6, 22, 3)
    hung_shard(sheet, middles[5], 30, 6)
    chain(sheet, middles[6], 20)
    prism(sheet, middles[6], 20)
    chain(sheet, middles[7] - 6, 10)
    chain(sheet, middles[7] + 5, 28)
    prism(sheet, middles[7] + 5, 28)
    # Water running off in threads, beading as it goes.
    for cell, falls in ((8, ((-5, 30), (2, 44), (7, 18))), (9, ((-2, 24), (4, 36)))):
        for dx, length in falls:
            for y in range(length):
                if y % 7 < 5:
                    sheet.dot(middles[cell] + dx, y, WATER[0] if y % 7 else WATER[1])
            sheet.dot(middles[cell] + dx, length + 2, WATER[1])
    # A broken frame hanging by one corner.
    x = middles[10]
    thread(sheet, x, 6)
    for step in range(20):
        sheet.rect(x - 1 + step // 3, 6 + step, 3, 1, INK)
        sheet.dot(x + step // 3, 6 + step, SILVER[2])
    for step in range(10):
        sheet.rect(x + 6 - step, 26 + step // 3, 1, 3, INK)
        sheet.dot(x + 6 - step, 27 + step // 3, SILVER[1])
    # Lace of frost.
    x = middles[11]
    for y in range(22):
        for dx in (-6, -2, 3, 7):
            if (y + dx) % 5 < 3 and y < 22 - abs(dx):
                sheet.dot(x + dx + (y // 4) % 2, y, SILVER[2] if y % 2 else SHEEN)
    return sheet


def porthole():
    """In place of the fan in a wall: a round mirror in a silver frame, a
    sheen crossing it over the fan's four frames."""
    sheet = Sheet(128, 32)
    ys, xs = np.mgrid[0:32, 0:32] - 15.5
    far, turn = np.hypot(xs, ys), np.arctan2(ys, xs)
    for frame in range(4):
        cell = Sheet(32, 32)
        for radius, colour in (
            (15.4, INK),
            (14.6, SILVER[1]),
            (11.6, INK),
            (10.8, GLASS[1]),
        ):
            cell.rgba[far < radius] = (*ImageColor.getrgb(colour), 255)
        studs = (np.abs((turn / math.tau * 12) % 1) < 0.1) & (far > 12) & (far < 14)
        cell.rgba[studs, :3] = ImageColor.getrgb(SILVER[3])
        upper = (far < 10.8) & (ys < 0)
        cell.rgba[upper, :3] = ImageColor.getrgb(GLASS[2])
        top = (far < 10.8) & (ys < -5)
        cell.rgba[top, :3] = ImageColor.getrgb(GLASS[3])
        band = np.abs(xs + ys - (frame * 10 - 15)) < 1.6
        cell.rgba[band & (far < 10.8), :3] = ImageColor.getrgb(SHEEN)
        sheet.rgba[:, frame * 32 : frame * 32 + 32] = cell.rgba
    return sheet


def light_bar():
    """In place of the tube under a platform: a bar of glass lit cold, on
    two silver brackets."""
    sheet = Sheet(48, TILE)
    for x in (5, 42):
        sheet.rect(x - 1, 0, 3, 4, SILVER[1])
        sheet.dot(x, 0, SILVER[3])
    sheet.rect(2, 4, 44, 5, INK)
    sheet.rect(3, 5, 42, 3, LIGHT[0])
    sheet.rect(5, 6, 38, 1, LIGHT[1])
    return sheet


def prism_lamp():
    """In place of the caged lamp: a lamp of cut glass on a silver chain."""
    sheet = Sheet(32, 64)
    chain(sheet, 16, 30)
    sheet.rect(10, 30, 13, 2, SILVER[1])
    for row, half in enumerate((5, 7, 8, 8, 8, 8, 7, 6, 5, 4, 3, 2, 1)):
        sheet.rect(16 - half - 1, 32 + row, 2 * half + 3, 1, INK)
        sheet.rect(16 - half, 32 + row, 2 * half + 1, 1, LIGHT[0])
        if row % 3 == 1:
            sheet.rect(16 - half, 32 + row, 2 * half + 1, 1, GLASS[3])
    sheet.rect(14, 34, 5, 5, LIGHT[1])
    sheet.rect(16, 46, 1, 6, SILVER[2])
    return sheet


def facade():
    """The buildings a gangway runs between, at 48 px to the H: 16 H of the
    same stone in larger slabs, tall mirrors set in it."""
    sheet, placed, rng = slabs(768, 576, 937, rows=144)
    for x, y, width, height in (
        (70, 40, 54, 96), (250, 190, 46, 120), (430, 30, 60, 100),
        (610, 210, 50, 110), (140, 330, 44, 90), (520, 400, 56, 120),
    ):  # fmt: skip
        mirror_panel(sheet, rng, x, y, width, height, cracked=rng.random() < 0.4)
    for top in (288,):
        sheet.rect(0, top - 3, 768, 1, INK)
        sheet.rect(0, top - 2, 768, 1, SILVER[2])
        sheet.rect(0, top - 1, 768, 1, SILVER[0])
    return sheet


def export(output):
    """Write the surfaces, the replaced props and the growth under `output`."""
    surfaces = Path(output) / "surfaces/textures/mirror"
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
    props = Path(output) / "props/mirror"
    for name, sheet in (
        ("corner", corner()),
        ("ledge", ledge()),
        ("porthole", porthole()),
        ("light_bar", light_bar()),
        ("prism_lamp", prism_lamp()),
        ("facade", facade()),
    ):
        sheet.save(props / f"{name}.png")
