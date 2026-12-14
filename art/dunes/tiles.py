"""Chapter 5's platforms: the palaces the Glass Dunes took.

The `glass_dunes` colorway puts these in place of the shared sci-fi tiles, at
the same 32 px to the H. The wall, 32 H by 24 H, is sandstone laid in great
uneven courses, its own slanted bedding showing in the stones, with what is left
of a sun cult on it: worn friezes, sun discs, bronze bands, cloth the light has
bleached. Sand has got in wherever it could lie. Here and there the heat ran the
stone to glass, which is always rounded, see-through and soft at the edge.

Sandstone is buff and grey by turns with mauve in its shadows, so the rooms do
not go orange. It sits between the scorched bodies and the pale desert behind
them. The glass is a dull sea green: the bright blue is the enemies' own, and
amethyst is kept for the stronger ones.
"""

from __future__ import annotations

import math
import random
from functools import cache
from pathlib import Path

import numpy as np
from PIL import Image, ImageColor, ImageDraw

from art.ruins.tiles import PACK, TILE, Sheet, crack

WALL_SIZE = (1024, 768)
FLOOR_LENGTH = 768
CEILING_LENGTH = 640
SIDE_LENGTH = 384

INK = "#2B2A32"
DEEP = "#3D3B43"
JOINT = "#55505A"
STONE = ("#7F7465", "#867A69", "#776F69", "#827468", "#736E6E", "#8A7F6C")
STONE_LIT = "#A1957E"
STONE_LOW = "#655E64"
SLAB = ("#948872", "#B0A488", "#CBBF9F")
LIP = "#E2D8B8"
SAND = ("#A99A7B", "#C6B68F", "#DACCA6")
BRONZE = ("#37302B", "#645239", "#8D7650", "#BCA677")
VERDIGRIS = ("#53766F", "#7C9C92")
BLUE = ("#4D5E72", "#6D8196", "#93A5B0")
MADDER = ("#6B5454", "#8F706A")
GLASS = ("#41686C", "#5F9090", "#8DBBB1", "#CDE4D6")
LAMP = ("#D8C38F", "#F2E8CB")


def colour(tone):
    return np.array(ImageColor.getrgb(tone), dtype=float)


def grain(width, height, seed, scale):
    """Smooth noise from 0 to 1, about `scale` px to a lump, that tiles."""
    across, down = max(2, width // scale), max(2, height // scale)
    coarse = np.random.default_rng(seed).random((down, across))
    ys = np.arange(height) / height * down
    xs = np.arange(width) / width * across
    top, left = ys.astype(int), xs.astype(int)
    y, x = (ys - top)[:, None], (xs - left)[None, :]
    y, x = y * y * (3 - 2 * y), x * x * (3 - 2 * x)

    def at(row, column):
        return coarse[np.ix_((top + row) % down, (left + column) % across)]

    upper = at(0, 0) * (1 - x) + at(0, 1) * x
    lower = at(1, 0) * (1 - x) + at(1, 1) * x
    return upper * (1 - y) + lower * y


def blend(sheet, mask, x, y, tone, amount=1.0):
    """Colour the pixels of `mask`, laid at (x, y), by `amount`."""
    rows, columns = np.nonzero(mask)
    at = ((rows + y) % sheet.height, (columns + x) % sheet.width)
    under = sheet.rgba[at][:, :3].astype(float)
    sheet.rgba[(*at, slice(0, 3))] = (under + (colour(tone) - under) * amount).round()
    sheet.rgba[(*at, 3)] = 255


def stone(sheet, rng, x, y, width, height):
    """One sandstone block, its edges rounded by the wind."""
    face = np.ones((height, width), bool)
    for row, inset in enumerate((3, 1, 1)):
        for level in (row, height - 2 - row):
            face[level, :inset] = face[level, width - 1 - inset :] = False
    face[:, -1] = face[-1] = False
    blend(sheet, np.ones_like(face), x, y, JOINT)
    blend(sheet, face, x, y, rng.choice(STONE))
    ys, xs = np.mgrid[0:height, 0:width]
    if rng.random() < 0.3:
        # A dune laid this stone down, and its beds still lean: short straight
        # runs of them, in one corner.
        lean = rng.choice((-0.7, -0.5, 0.5, 0.7))
        bed = np.floor(ys - xs * lean).astype(int)
        start = rng.randrange(0, max(1, width // 2))
        part = face & (xs > start) & (xs < start + width * 0.45)
        part &= (ys > 4) & (ys < height - 5) & ((xs + bed * 3) % 23 < 15)
        blend(sheet, part & (bed % 7 == 0), x, y, STONE_LOW, 0.5)
        blend(sheet, part & (bed % 7 == 1), x, y, STONE_LIT, 0.35)
    for _ in range(width * height // 130):
        blend(
            sheet, np.ones((1, rng.randrange(1, 4)), bool),
            x + rng.randrange(2, width - 5), y + rng.randrange(2, height - 2),
            rng.choice((STONE_LOW, STONE_LIT)), 0.5,
        )  # fmt: skip
    above = np.vstack([np.zeros((1, width), bool), face[:-1]])
    below = np.vstack([face[1:], np.zeros((1, width), bool)])
    before = np.hstack([np.zeros((height, 1), bool), face[:, :-1]])
    after = np.hstack([face[:, 1:], np.zeros((height, 1), bool)])
    blend(sheet, face & (~below | ~after), x, y, STONE_LOW, 0.85)
    blend(sheet, face & ~before, x, y, STONE_LIT, 0.4)
    blend(sheet, face & ~above, x, y, STONE_LIT, 0.85)
    if height > 22 and width > 34 and rng.random() < 0.16:
        # Hollows the wind wore in it, each with a lit lower lip.
        for _ in range(rng.randrange(3, 8)):
            left = x + rng.randrange(5, width - 12)
            top = y + rng.randrange(5, height - 9)
            wide = rng.randrange(4, 8)
            sheet.rect(left + 1, top, wide - 2, 1, DEEP)
            sheet.rect(left, top + 1, wide, 2, STONE_LOW)
            sheet.rect(left + 1, top + 3, wide - 2, 1, STONE_LIT)


def courses(width, height, seed, thickness, run):
    """A sheet of masonry: courses of any height, no two joints in line."""
    rng = random.Random(seed)
    sheet = Sheet(width, height, JOINT)
    y = 0
    while y < height:
        tall = rng.randrange(*thickness)
        if height - y - tall < thickness[0]:
            tall = height - y
        start = x = rng.randrange(0, run[1])
        while x < start + width:
            wide = rng.randrange(*run)
            if start + width - x - wide < run[0]:
                wide = start + width - x
            stone(sheet, rng, x, y, wide, tall)
            x += wide
        y += tall
    # The whole face is stained in slow patches, warm here and cool there.
    stain = grain(width, height, seed + 1, 96)
    full = np.ones((height, width), bool)
    blend(sheet, full & (stain > 0.62), 0, 0, "#8D7F68", 0.16)
    blend(sheet, full & (stain < 0.36), 0, 0, "#5C5C68", 0.22)
    return sheet


def carve(sheet, glyph, x, y, seed, wear=0.4):
    """Cut a drawing into the stone, then wear about `wear` of it away: each
    line is a shadow with the light caught along its lower right."""
    mask = np.asarray(glyph) > 127
    height, width = mask.shape
    kept = grain(width, height, seed, 9) > wear
    cut = mask & kept
    shifted = np.zeros_like(cut)
    shifted[1:, 1:] = cut[:-1, :-1]
    blend(sheet, cut, x, y, DEEP, 0.78)
    blend(sheet, shifted & ~mask, x, y, SLAB[1], 0.65)


def sun_glyph(radius, rays=14):
    """The sun as they cut it: a disc, its ring, rays that end in hands."""
    size = radius * 2 + 4
    image = Image.new("L", (size, size))
    draw = ImageDraw.Draw(image)
    middle = size / 2
    for share in (0.3, 0.44):
        reach = radius * share
        draw.ellipse(
            (middle - reach, middle - reach, middle + reach, middle + reach),
            outline=255,
        )
    for ray in range(rays):
        turn = math.tau * ray / rays
        reach = radius * (0.96 if ray % 2 else 0.78)
        a = (
            middle + math.cos(turn) * radius * 0.53,
            middle + math.sin(turn) * radius * 0.53,
        )
        b = middle + math.cos(turn) * reach, middle + math.sin(turn) * reach
        draw.line((*a, *b), fill=255)
        draw.ellipse((b[0] - 1, b[1] - 1, b[0] + 1, b[1] + 1), fill=255)
    return image


def wing_glyph():
    """A winged disc, for over a door."""
    image = Image.new("L", (94, 24))
    draw = ImageDraw.Draw(image)
    draw.ellipse((40, 4, 54, 18), outline=255)
    draw.ellipse((44, 8, 50, 14), outline=255)
    for way in (-1, 1):
        for feather in range(3):
            a = 47 + way * 9, 6 + feather * 5
            b = 47 + way * (45 - feather * 10), 5 + feather * 6
            draw.line((*a, *b), fill=255)
        for barb in range(16, 44, 6):
            draw.line((47 + way * barb, 6, 47 + way * (barb - 3), 15), fill=255)
    return image


@cache
def king_figure(tall):
    """The chapter's old king in profile, from the rig that drew him: his
    outline to sink into the wall, and the lines within it."""
    from .boss_sandking import CELL, draw, pose_at
    from .palette import use_cell

    use_cell(CELL)
    frame = draw(pose_at("idle", 0)).render().rgba[140:]
    solid = frame[..., 3] > 127
    solid[:, 246:] = False
    # The falling sand is not part of him.
    columns = np.nonzero(solid.sum(axis=0) > 12)[0]
    part = slice(columns[0], columns[-1] + 1)
    size = round((part.stop - part.start) * tall / len(frame)), tall
    value = np.where(solid, frame[..., :3] @ np.array([0.3, 0.59, 0.11]), 255)[:, part]
    body = Image.fromarray((solid[:, part] * 255).astype(np.uint8))
    lines = Image.fromarray(((value < 34) * 255).astype(np.uint8))
    return tuple(
        np.asarray(image.resize(size, Image.Resampling.BOX)) > limit
        for image, limit in ((body, 120), (lines, 120))
    )


def king(sheet, x, y, tall, seed, wear):
    """The king, sunk into the stone and worn like the rest of it."""
    body, lines = king_figure(tall)
    height, width = body.shape
    kept = grain(width, height, seed, 9) > wear
    blend(sheet, body & kept, x, y, STONE_LOW, 0.75)
    blend(sheet, lines & kept, x, y, DEEP, 0.75)
    up = np.zeros_like(body)
    up[1:, 1:] = body[:-1, :-1]
    blend(sheet, body & ~up & kept, x, y, DEEP, 0.85)
    blend(sheet, up & ~body & kept, x, y, SLAB[1], 0.7)
    return width


def signs(rng, width, height):
    """A block of writing nobody reads any more, in upright columns."""
    image = Image.new("L", (width, height))
    draw = ImageDraw.Draw(image)
    for left in range(0, width - 9, 12):
        draw.line((left, 0, left, height), fill=255)
        y = 3
        while y < height - 8:
            kind = rng.randrange(6)
            x = left + 3
            if kind == 0:
                draw.ellipse((x, y, x + 5, y + 5), outline=255)
            elif kind == 1:
                draw.line((x, y + 2, x + 2, y, x + 4, y + 2, x + 6, y), fill=255)
                draw.line(
                    (x, y + 5, x + 2, y + 3, x + 4, y + 5, x + 6, y + 3), fill=255
                )
            elif kind == 2:
                draw.rectangle((x, y, x + 6, y + 4), outline=255)
            elif kind == 3:
                draw.line((x, y + 5, x + 6, y + 5), fill=255)
                draw.arc((x, y, x + 6, y + 8), 180, 360, fill=255)
            elif kind == 4:
                draw.line((x + 3, y, x + 3, y + 6), fill=255)
                draw.line((x, y + 2, x + 6, y + 2), fill=255)
            else:
                draw.line((x, y, x + 5, y, x + 5, y + 4), fill=255)
            y += 9
    draw.line((width - 1, 0, width - 1, height), fill=255)
    return image


def melted(sheet, seed, x, y, width, reach):
    """Stone run to glass from a course down: level where it began, then
    sheets of it that overtook each other and set round-ended, `reach` px down
    at most. The stone shows through it."""
    rng = random.Random(seed)
    foot = np.full(width, 4.0)
    along = np.arange(width)
    at = 0
    while at < width:
        # One run after another, each as long as it liked, most of them short.
        half = rng.uniform(4, 10)
        long = reach * rng.choice((0.22, 0.3, 0.4, 0.55, 0.75, 1))
        t = np.clip(1 - ((along - at - half) / half) ** 2, 0, 1)
        foot = np.maximum(foot, (long - half + half * np.sqrt(t)) * (t > 0))
        at += half * rng.uniform(1.1, 2)
    edge = np.minimum(along, width - 1 - along)
    foot = np.where(edge < 4, np.minimum(foot, 2 + edge * 2), foot)
    tall = int(foot.max()) + 2
    ys = np.arange(tall)[:, None]
    mask = np.broadcast_to(ys < foot[None, :], (tall, width))
    lump = grain(width, tall, seed, 10)
    blend(sheet, mask, x, y, GLASS[1], 0.5)
    blend(sheet, mask & (lump > 0.6), x, y, GLASS[0], 0.35)
    end = mask & (ys >= foot[None, :] - 4)
    blend(sheet, end, x, y, GLASS[0], 0.55)
    blend(sheet, mask & (ys >= foot[None, :] - 1), x, y, GLASS[0])
    blend(sheet, mask & (ys == 0), x, y, GLASS[2], 0.85)
    # Light stands in it in upright streaks, on the left of each run.
    rising = np.gradient(foot) > 0.25
    inside = (ys > 3) & (ys < foot[None, :] - 5)
    blend(sheet, mask & rising[None, :] & inside, x, y, GLASS[2], 0.5)
    glint = np.zeros(width, bool)
    glint[[rng.randrange(6, width - 6) for _ in range(width // 22)]] = True
    blend(sheet, mask & glint[None, :] & inside & (ys < 12), x, y, GLASS[3], 0.7)


def settled(sheet, rng, x, y, width, tall):
    """Sand lying on a ledge: long on the windward side, short on the other."""
    peak = rng.uniform(0.55, 0.75)
    for column in range(width):
        t = column / width
        rise = t / peak if t < peak else (1 - t) / (1 - peak)
        up = round(tall * rise**1.3)
        if up:
            sheet.rect(x + column, y - up, 1, up, SAND[1 if t < peak else 0])
            sheet.dot(x + column, y - up, SAND[2 if t < peak else 1])


def band(sheet, rng, x, y, width):
    """A bronze strap let into the wall the length of a hall. Some of it has
    been prised off, and the slot it lay in is left."""
    sheet.rect(x, y - 1, width, 12, STONE_LOW)
    sheet.rect(x, y - 1, width, 2, INK)
    sheet.rect(x, y + 10, width, 1, STONE_LIT)
    for hole in range(x + 6, x + width - 4, 17):
        sheet.rect(hole, y + 4, 2, 2, INK)
    at = x + rng.randrange(0, 12)
    while at < x + width - 24:
        run = min(rng.randrange(52, 128), x + width - at)
        sheet.rect(at, y, run, 10, BRONZE[1])
        sheet.rect(at, y, run, 1, BRONZE[3])
        sheet.rect(at, y + 1, run, 1, BRONZE[2])
        sheet.rect(at, y + 8, run, 2, BRONZE[0])
        # Its pattern: discs and bars, beaten up from behind.
        for number, mark in enumerate(range(at + 5, at + run - 6, 9)):
            if number % 3:
                sheet.rect(mark, y + 3, 5, 4, BRONZE[2])
                sheet.rect(mark, y + 3, 5, 1, BRONZE[3])
                sheet.rect(mark + 2, y + 4, 1, 2, BRONZE[0])
            else:
                sheet.rect(mark + 1, y + 3, 1, 5, BRONZE[2])
                sheet.rect(mark + 3, y + 3, 1, 5, BRONZE[2])
        green = at + rng.randrange(4, run - 14)
        sheet.rect(green, y + 3, 9, 4, VERDIGRIS[0])
        sheet.rect(green + 1, y + 3, 5, 1, VERDIGRIS[1])
        sheet.rect(green + 3, y + 10, 1, rng.randrange(5, 14), VERDIGRIS[0])
        for end in (at, at + run - 1):
            sheet.rect(end, y, 1, 10, INK)
        at += run + rng.choice((0, 0, 12, 22, 34))


def colonnade(sheet, rng, x, y, count, tall):
    """Half columns along a wall, bundled reeds under a swelling head, with
    blind bays between them and sand on the sill."""
    pitch = 46
    width = count * pitch + 18
    sheet.rect(x, y, width, tall, INK)
    sheet.rect(x, y + 2, width, tall - 2, "#5C5760")
    for _ in range(width * tall // 170):
        sheet.rect(x + rng.randrange(width - 4), y + rng.randrange(3, tall - 1),
                   rng.randrange(2, 5), 1, rng.choice((JOINT, STONE_LOW)))  # fmt: skip
    settled(sheet, rng, x + 8, y + tall, width - 16, tall // 4)
    reeds = (SLAB[0], SLAB[1], SLAB[0], STONE_LOW) * 5
    for number in range(count + 1):
        left = x + number * pitch
        stump = number == count // 2
        top = y + tall * 3 // 5 if stump else y
        sheet.rect(left - 1, top, 20, y + tall - top, INK)
        for column in range(18):
            tone = reeds[column] if column < 14 else STONE_LOW
            up = top + (rng.randrange(0, 5) if stump else 0)
            sheet.rect(left + column, up, 1, y + tall - up, tone)
        if not stump:
            for row in range(13):
                half = (13, 13, 13, 12, 12, 11, 11, 10, 10, 9, 9, 9, 9)[row]
                sheet.rect(left + 9 - half - 1, y + row, 2 * half + 2, 1, INK)
                sheet.rect(left + 9 - half, y + row, 2 * half, 1, SLAB[0])
                sheet.rect(left + 9 - half, y + row, half // 2, 1, SLAB[1])
            for leaf in range(left - 1, left + 19, 5):
                sheet.rect(leaf, y + 3, 3, 6, BLUE[1] if leaf % 2 else MADDER[1])
            sheet.rect(left - 1, y + 13, 20, 4, BRONZE[1])
            sheet.rect(left - 1, y + 13, 20, 1, BRONZE[3])
            sheet.rect(left - 1, y + 17, 20, 1, INK)
        sheet.rect(left - 3, y + tall - 6, 24, 6, SLAB[0])
        sheet.rect(left - 3, y + tall - 6, 24, 1, SLAB[2])
    for level, inset in ((y - 8, 0), (y + tall, 2)):
        sheet.rect(x - 8 + inset, level, width + 16 - 2 * inset, 8, SLAB[0])
        sheet.rect(x - 8 + inset, level, width + 16 - 2 * inset, 1, SLAB[2])
        sheet.rect(x - 8 + inset, level + 7, width + 16 - 2 * inset, 1, INK)


def doorway(sheet, rng, x, y, filled=0.6):
    """A door that leans in at the top, sand most of the way up it."""
    wide, tall = 44, 58
    sheet.rect(x - 7, y - 8, wide + 14, 7, SLAB[0])
    sheet.rect(x - 8, y - 9, wide + 16, 1, INK)
    sheet.rect(x - 7, y - 8, wide + 14, 1, SLAB[1])
    sheet.rect(x - 7, y - 2, wide + 14, 1, STONE_LOW)
    for row in range(tall):
        lean = round((1 - row / tall) * 4)
        sheet.rect(x + lean - 6, y - 1 + row, 5, 1, SLAB[0])
        sheet.rect(x + lean - 1, y - 1 + row, 1, 1, INK)
        sheet.rect(x + lean, y - 1 + row, wide - 2 * lean, 1, INK)
        sheet.rect(x + wide - lean, y - 1 + row, 5, 1, SLAB[0])
        sheet.rect(x + wide - lean, y - 1 + row, 1, 1, SLAB[1])
    for column in range(1, wide - 1):
        up = round(tall * filled * (0.72 + 0.28 * math.sin(column / wide * 2.6 + 0.4)))
        sheet.rect(x + column, y - 1 + tall - up, 1, up, SAND[0])
        sheet.rect(x + column, y - 1 + tall - up, 1, 1, SAND[1])


def lattice(sheet, x, y):
    """A window of pierced stone: little keyhole lights in rows."""
    sheet.rect(x - 3, y - 3, 34, 32, INK)
    sheet.rect(x - 2, y - 2, 32, 30, SLAB[0])
    sheet.rect(x - 2, y - 2, 32, 1, SLAB[1])
    for row in range(4):
        for column in range(4):
            left, top = x + column * 7 + 1, y + row * 7
            sheet.rect(left + 1, top, 2, 1, DEEP)
            sheet.rect(left, top + 1, 4, 3, DEEP)
            sheet.rect(left + 1, top + 4, 2, 1, STONE_LIT)


def banner(sheet, rng, x, y, length, dyes, pole=True):
    """Cloth hung from a bronze rod, bleached, its foot torn away."""
    wide = 24
    if pole:
        sheet.rect(x - 4, y - 3, wide + 8, 3, BRONZE[1])
        sheet.rect(x - 4, y - 3, wide + 8, 1, BRONZE[3])
        sheet.rect(x - 4, y, wide + 8, 1, INK)
    torn = 0
    for column in range(wide):
        if column % 3 == 0:
            torn = rng.choice((0, 2, 4, 7, 12))
        reach = length - torn - round(6 * abs(math.sin(column / 5)))
        fold = (column + 2) % 8
        for row in range(reach):
            stripe = row % 23 in (14, 15) or column in (3, wide - 4)
            tone = dyes[0] if fold > 5 else dyes[1]
            tone = SAND[0] if stripe and fold <= 5 else tone
            sheet.dot(x + column, y + 1 + row, tone)
        sheet.dot(x + column, y + 1 + reach, INK)


def frieze(sheet, rng, x, y, width, tall, seed):
    """A carved band: two sills and, between them, the king, the sun and
    writing over and over, less of it left toward either end."""
    for level, tone in ((y - 4, SLAB[0]), (y + tall, SLAB[0])):
        ends = rng.randrange(0, 14), rng.randrange(0, 14)
        sheet.rect(x + ends[0], level, width - sum(ends), 4, tone)
        sheet.rect(x + ends[0], level, width - sum(ends), 1, SLAB[1])
        sheet.rect(x + ends[0], level + 4, width - sum(ends), 1, INK)
    smooth = np.ones((tall, width), bool)
    smooth[:, :3] = smooth[:, -3:] = False
    blend(sheet, smooth, x, y, STONE[2], 0.55)
    at, number = x + 8, 0
    order = ("king", "signs", "sun", "signs", "king", "sun", "signs")
    while True:
        kind = order[number % len(order)]
        wear = 0.16 + 0.4 * abs((at + 24 - x) / width - 0.5) * 2
        glyph = None
        if kind == "sun":
            glyph = sun_glyph(tall // 2 - 2)
        elif kind == "signs":
            glyph = signs(rng, rng.choice((37, 49, 61)), tall - 8)
        wide = glyph.width if glyph else king_figure(tall - 2)[0].shape[1]
        if at + wide > x + width - 6:
            break
        if glyph:
            top = y + (tall - glyph.height) // 2
            carve(sheet, glyph, at, top, seed + number, wear)
        else:
            king(sheet, at, y + 2, tall - 2, seed + number, wear)
        at += wide + rng.randrange(8, 18)
        number += 1
    settled(sheet, rng, x + rng.randrange(20, 60), y - 4, width // 3, 5)


def wall():
    """The mass of a palace. The large things are placed by hand so that each
    shows once in a view; between them most of the stone is bare."""
    rng = random.Random(505)
    sheet = courses(*WALL_SIZE, 505, (24, 58), (36, 92))
    frieze(sheet, rng, 40, 132, 356, 50, 520)
    frieze(sheet, rng, 596, 452, 330, 46, 560)
    for x, y, radius, wear in (
        (470, 4, 42, 0.3), (150, 466, 56, 0.34), (880, 196, 40, 0.36),
    ):  # fmt: skip
        carve(sheet, sun_glyph(radius, 18), x, y, 600 + x, wear)
    for x, y, filled in ((470, 262, 0.62), (956, 560, 0.5), (340, 640, 0.78)):
        carve(sheet, wing_glyph(), x - 25, y - 38, 640 + x, 0.36)
        doorway(sheet, rng, x, y, filled)
    for x, y, length, dyes in (
        (724, 154, 84, BLUE), (262, 566, 66, MADDER), (520, 584, 92, BLUE),
        (20, 560, 58, BLUE), (962, 44, 70, MADDER),
    ):  # fmt: skip
        banner(sheet, rng, x, y, length, dyes)
    for x, y in ((820, 60), (354, 420), (700, 640), (80, 60), (620, 330)):
        lattice(sheet, x, y)
    for x, y, width in (
        (410, 96, 250), (40, 420, 236), (690, 316, 200), (380, 742, 330),
    ):  # fmt: skip
        band(sheet, rng, x, y, width)
    colonnade(sheet, rng, 600, 560, 5, 108)
    colonnade(sheet, rng, 56, 226, 3, 84)
    for number, (x, y, width, reach) in enumerate((
        (566, 178, 132, 40), (150, 628, 112, 34), (876, 684, 104, 32),
    )):  # fmt: skip
        melted(sheet, 700 + number, x, y, width, reach)
    for x, y, length in (
        (300, 24, 46), (690, 384, 40), (560, 442, 52), (420, 560, 34), (990, 300, 44),
        (450, 700, 40), (640, 720, 32),
    ):  # fmt: skip
        crack(sheet, rng, x, y, length, INK)
    return sheet


def floor():
    """Paving at any length with a moulding under it: carved leaves, a bronze
    band, plain worn stone or glass that ran over the edge, sand along it all."""
    rng = random.Random(511)
    length = FLOOR_LENGTH
    sheet = Sheet(length, TILE, STONE[0])
    sheet.rgba[:] = courses(length, 128, 511, (16, 30), (34, 90)).rgba[40:56]
    sheet.rect(0, 0, length, 2, LIP)
    sheet.rect(0, 2, length, 1, SLAB[2])
    kinds = ("leaf", "plain", "bronze", "plain", "leaf", "plain", "plain")
    x = number = 0
    while x < length:
        kind = kinds[number % len(kinds)]
        run = rng.randrange(34, 112) if kind != "bronze" else rng.randrange(44, 76)
        if length - x - run < 34:
            run = length - x
        sheet.rect(x, 3, run, 5, SLAB[0])
        if kind == "leaf":
            # The hollow moulding of their doors, its leaves once painted.
            for leaf in range(x + 2, x + run - 4, 5):
                tone = (BLUE[1], SLAB[1], MADDER[1], SLAB[1])[(leaf - x) // 5 % 4]
                if rng.random() < 0.28:
                    tone = SLAB[0]
                sheet.rect(leaf, 3, 4, 4, tone)
                sheet.rect(leaf + 1, 7, 2, 1, tone)
                sheet.rect(leaf + 4, 3, 1, 5, STONE_LOW)
        elif kind == "bronze":
            sheet.rect(x + 1, 3, run - 1, 5, BRONZE[1])
            sheet.rect(x + 1, 3, run - 1, 1, BRONZE[2])
            sheet.rect(x + 1, 7, run - 1, 1, BRONZE[0])
            for stud in range(x + 6, x + run - 3, 12):
                sheet.rect(stud, 4, 2, 2, BRONZE[3])
            sheet.rect(x + run // 2, 4, 9, 2, VERDIGRIS[0])
        else:
            for _ in range(run // 5):
                left = x + rng.randrange(1, run - 4)
                sheet.rect(left, rng.randrange(3, 8), rng.randrange(2, 6), 1,
                           rng.choice((SLAB[1], STONE[1], STONE[1])))  # fmt: skip
            if rng.random() < 0.7:
                bite, wide = x + rng.randrange(6, run - 16), rng.randrange(6, 12)
                for column in range(wide):
                    deep = min(column, wide - 1 - column, 3)
                    sheet.rect(bite + column, 8 - deep, 1, deep, STONE_LOW)
        sheet.rect(x, 2, 1, 7, INK)
        sheet.rect(x + 1, 3, 1, 4, SLAB[1])
        x += run
        number += 1
    sheet.rect(0, 8, length, 1, INK)
    for start, width in ((92, 40), (374, 58), (648, 34)):
        # Glass: flush with the paving on top, run over the moulding below.
        for column in range(width):
            edge = min(column, width - 1 - column)
            wave = (
                1 + 0.5 * math.sin(column / 4.1 + start) + 0.3 * math.sin(column / 2.3)
            )
            deep = min(15, round(3 + min(edge, 5) * wave))
            blend(
                sheet, np.ones((deep - 1, 1), bool), start + column, 1, GLASS[1], 0.74
            )
            sheet.dot(start + column, deep, GLASS[0])
            sheet.dot(start + column, 0, GLASS[3])
            if edge > 4 and column % 17 < 8:
                sheet.dot(start + column, 3, GLASS[2])
    x = 8
    while x < length - 80:
        # Settled sand: level on top, so it never looks like a step.
        width = rng.randrange(18, 78)
        for column in range(width):
            edge = min(column, width - 1 - column) / 7
            deep = round(min(1, edge) * (3 + 1.6 * math.sin(column / 7 + x)))
            sheet.rect(x + column, 1, 1, max(1, deep), SAND[2])
            sheet.dot(x + column, 1 + max(1, deep), SAND[1])
        for _ in range(width // 26):
            run = x + rng.randrange(6, width - 5)
            sheet.rect(run, 3, 2, rng.randrange(4, 11), SAND[1])
        x += width + rng.randrange(24, 96)
    return sheet


def ceiling():
    """The underside: long lintels, some with the painted stars they roofed
    their halls with, bronze shoes under the joints."""
    rng = random.Random(517)
    length = CEILING_LENGTH
    sheet = Sheet(length, TILE, STONE_LOW)
    sheet.rgba[:] = courses(length, 128, 517, (16, 30), (34, 90)).rgba[60:76]
    x = number = 0
    while x < length:
        run = rng.randrange(38, 104)
        if length - x - run < 38:
            run = length - x
        sheet.rect(x, 7, run, 1, INK)
        sheet.rect(x, 8, run, 7, SLAB[0])
        sheet.rect(x, 8, run, 1, SLAB[1])
        if number % 3 == 1:
            sheet.rect(x + 2, 9, run - 3, 5, BLUE[0])
            for star in range(x + 7, x + run - 5, 11):
                if rng.random() < 0.8:
                    y = 10 + star % 2
                    sheet.rect(star - 1, y + 1, 3, 1, SAND[1])
                    sheet.rect(star, y, 1, 3, SAND[1])
            for _ in range(run // 16):
                flake = x + rng.randrange(3, run - 8)
                sheet.rect(flake, rng.randrange(9, 13), rng.randrange(2, 6), 2, SLAB[0])
        elif number % 3 == 2:
            for dentil in range(x + 3, x + run - 5, 9):
                sheet.rect(dentil, 11, 5, 4, SLAB[1])
                sheet.rect(dentil + 5, 11, 3, 4, STONE_LOW)
        else:
            for _ in range(run // 6):
                sheet.rect(x + rng.randrange(1, run - 5), rng.randrange(9, 14),
                           rng.randrange(2, 5), 1, rng.choice((SLAB[1], STONE_LOW)))  # fmt: skip
        sheet.rect(x, 15, run, 1, INK)
        sheet.rect(x, 8, 1, 7, INK)
        if rng.random() < 0.5:
            sheet.rect(x - 6, 8, 13, 7, INK)
            sheet.rect(x - 5, 9, 11, 5, BRONZE[1])
            sheet.rect(x - 5, 9, 11, 1, BRONZE[3])
            for stud in (x - 3, x + 3):
                sheet.rect(stud, 11, 1, 2, BRONZE[3])
        x += run
        number += 1
    for start, width in ((168, 34), (470, 46)):
        for column in range(width):
            across = (column + 0.5) / width * 2 - 1
            top = 14 - round(7 * math.sqrt(1 - across**2) + math.sin(column / 5))
            top = min(top, 14)
            blend(
                sheet, np.ones((15 - top, 1), bool), start + column, top, GLASS[1], 0.72
            )
            sheet.dot(start + column, top, GLASS[2])
            sheet.dot(start + column, 15, GLASS[0])
    return sheet


def side(mirrored=False):
    """A wall's outer face: a bundled-reed pilaster worn by the wind, bound in
    bronze, broken back to the blocks in places."""
    rng = random.Random(531 + mirrored)
    sheet = Sheet(TILE, SIDE_LENGTH, STONE[0])
    source = courses(128, SIDE_LENGTH, 531 + mirrored, (17, 42), (34, 90))
    sheet.rgba[:] = source.rgba[:, 30:46]
    y = number = 0
    while y < SIDE_LENGTH:
        tall = rng.randrange(26, 70)
        if SIDE_LENGTH - y - tall < 26:
            tall = SIDE_LENGTH - y
        if number % 2:
            for x, tone in enumerate(
                (SLAB[2], SLAB[1], SLAB[0], STONE_LOW, SLAB[1], SLAB[0], STONE_LOW)
            ):
                sheet.rect(x, y, 1, tall, tone)
        else:
            sheet.rect(0, y, 7, tall, SLAB[0])
            sheet.rect(0, y, 1, tall, SLAB[2])
            sheet.rect(6, y, 1, tall, STONE_LOW)
            for _ in range(tall // 4):
                sheet.rect(rng.randrange(1, 4), y + rng.randrange(tall),
                           rng.randrange(2, 4), 1, rng.choice((SLAB[1], STONE[1])))  # fmt: skip
            worn = y + rng.randrange(6, tall - 14)
            for row in range(12):
                deep = min(row, 11 - row, 2)
                sheet.rect(0, worn + row, deep, 1, STONE_LOW)
        sheet.rect(7, y, 1, tall, INK)
        sheet.rect(0, y, 7, 1, INK)
        sheet.rect(0, y + 1, 7, 1, SLAB[2])
        y += tall
        number += 1
    for y in (60 + 30 * mirrored, 232):
        sheet.rect(0, y, 9, 6, INK)
        sheet.rect(0, y + 1, 8, 4, BRONZE[1])
        sheet.rect(0, y + 1, 8, 1, BRONZE[3])
        sheet.rect(3, y + 3, 3, 1, VERDIGRIS[0])
    for top, tall in ((128, 34), (304, 22)):
        for row in range(tall):
            wide = 2 + round(min(row, tall - 1 - row, 5) * 0.8)
            blend(sheet, np.ones((1, wide), bool), 0, top + row, GLASS[1], 0.76)
            sheet.dot(0, top + row, GLASS[3 if 4 < row < tall // 2 else 2])
            sheet.dot(wide, top + row, GLASS[0])
    if mirrored:
        sheet.rgba = sheet.rgba[:, ::-1].copy()
    return sheet


def corner():
    """Where edges meet: a squared stone with the sun on it in bronze."""
    sheet = Sheet(TILE, TILE, INK)
    sheet.rect(1, 1, 14, 14, SLAB[0])
    sheet.rect(1, 1, 14, 1, LIP)
    sheet.rect(1, 2, 1, 13, SLAB[2])
    sheet.rect(14, 2, 1, 13, STONE_LOW)
    sheet.rect(2, 14, 13, 1, STONE_LOW)
    ys, xs = np.mgrid[0:TILE, 0:TILE] - 7.5
    far = np.hypot(xs, ys)
    for radius, tone in (
        (5.3, INK),
        (4.6, BRONZE[2]),
        (3.2, BRONZE[1]),
        (1.6, BRONZE[3]),
    ):
        blend(sheet, far < radius, 0, 0, tone)
    for x, y in ((5, 4), (4, 5), (4, 6), (6, 4)):
        sheet.dot(x, y, BRONZE[3])
    sheet.rect(9, 10, 2, 1, VERDIGRIS[1])
    return sheet


def ledge():
    """The floating ledge: one roof slab, capped in bronze, glass under it."""
    sheet = Sheet(48, TILE)
    sheet.rgba[:] = courses(128, 128, 543, (16, 24), (34, 60)).rgba[20:36, 8:56]
    sheet.rect(0, 0, 48, 2, LIP)
    sheet.rect(0, 2, 48, 1, SLAB[2])
    sheet.rect(0, 3, 48, 5, SLAB[0])
    for number, leaf in enumerate(range(8, 39, 5)):
        sheet.rect(leaf, 3, 4, 4, (BLUE[1], SLAB[1], MADDER[1], SLAB[1])[number % 4])
        sheet.rect(leaf + 4, 3, 1, 5, STONE_LOW)
    sheet.rect(0, 8, 48, 1, INK)
    blend(sheet, np.ones((6, 48), bool), 0, 10, GLASS[1], 0.5)
    sheet.rect(0, 10, 48, 1, GLASS[2])
    for x in (0, 42):
        sheet.rect(x, 2, 6, 14, BRONZE[1])
        sheet.rect(x, 2, 6, 1, BRONZE[3])
        sheet.rect(x + (5 if x == 0 else 0), 2, 1, 14, INK)
        sheet.rect(x + 2, 5, 2, 2, BRONZE[3])
    alpha = np.asarray(Image.open(PACK / "green_slab.png").convert("RGBA"))[..., 3]
    sheet.rgba[..., 3] = alpha
    filled = alpha > 0
    below = np.vstack([filled[1:], np.zeros((1, 48), bool)])
    sheet.rgba[filled & ~below, :3] = ImageColor.getrgb(INK)
    return sheet


GROWN = 32
STANDING = 14


def drift(sheet, middle, half, tall, peak=0.64):
    """A low bank of sand: wide, smooth and still, with nothing thrown up round
    it, so it is never the burrower on its way."""
    for column in range(-half, half):
        t = (column + half) / (2 * half)
        rise = t / peak if t < peak else (1 - t) / (1 - peak)
        up = round(tall * rise**1.4)
        x = middle + column
        sheet.rect(x, GROWN - up, 1, up, SAND[1 if t < peak else 0])
        if up:
            sheet.dot(x, GROWN - up, SAND[2 if t < peak else 1])


def pot(sheet, x, base, scale=1.0, lean=0, tone=0):
    """A clay jar, from its foot up: narrow foot, full shoulder, short neck."""
    body, lit, low = (
        ("#8A6C5C", "#AB8D77", "#664F49"),
        ("#877C6D", "#AA9D87", "#645C5C"),
    )[tone]
    shape = (3, 4, 5, 6, 7, 7, 7, 6, 5, 3, 3, 4)
    rows = round(len(shape) * scale)
    for row in range(rows):
        half = max(2, round(shape[min(11, int(row / scale))] * scale))
        left = x - half + round(lean * row)
        if base - row >= GROWN:
            continue
        sheet.rect(left, base - row, 2 * half, 1, body)
        sheet.rect(left + 1, base - row, max(1, half // 2), 1, lit)
        sheet.rect(left + 2 * half - 2, base - row, 2, 1, low)
        if int(row / scale) == 6:
            sheet.rect(left + 1, base - row, 2 * half - 2, 1, BLUE[0])
    return base - rows


def scrub(sheet, rng, middle, stems, tall, seeds=False):
    """Dry desert brush: thin, forked, grey more than yellow."""
    tones = ("#6E675C", "#8B8269", "#A89E7C")
    for stem in range(stems):
        lean = (stem - (stems - 1) / 2) / stems * 1.7 + rng.uniform(-0.12, 0.12)
        height = round(tall * rng.uniform(0.62, 1))
        x, y = middle, GROWN - 1
        for step in range(height):
            x = middle + (stem - stems / 2) * 0.7 + lean * step
            y = GROWN - 1 - step + abs(lean) * step * 0.2
            sheet.dot(x, y, tones[min(2, step * 3 // height)])
            if step > 3 and step % 4 == stem % 4:
                way = rng.choice((-1, 1))
                sheet.dot(x + way, y - 1, tones[1])
                sheet.dot(x + 2 * way, y - 2, tones[2])
        if seeds and stem % 2:
            sheet.rect(x, y - 1, 2, 2, SAND[2])


def standing():
    """What lies along a floor: banks of sand, jars, brush, pieces of palace."""
    rng = random.Random(547)
    sheet = Sheet(GROWN * STANDING, GROWN)
    middles = [cell * GROWN + 16 for cell in range(STANDING)]
    drift(sheet, middles[0], 15, 5)
    drift(sheet, middles[1], 12, 3, 0.4)
    # A jar sunk to its shoulder, and one only leaning.
    pot(sheet, middles[2] - 2, 35, 1, 0.25)
    drift(sheet, middles[2], 14, 4)
    pot(sheet, middles[3] - 5, 31, 1.1)
    pot(sheet, middles[3] + 7, 31, 0.6, 0, 1)
    pot(sheet, middles[4] + 3, 34, 1.15, -0.3, 1)
    drift(sheet, middles[4], 13, 5, 0.5)
    scrub(sheet, rng, middles[5], 7, 11)
    scrub(sheet, rng, middles[6], 9, 15, seeds=True)
    scrub(sheet, rng, middles[7], 5, 8)
    drift(sheet, middles[7], 12, 3)
    # A drum of a column on its side.
    x = middles[8]
    sheet.rect(x - 11, 20, 20, 12, SLAB[0])
    for row, tone in enumerate((SLAB[2], SLAB[1], SLAB[0], STONE_LOW) * 3):
        sheet.rect(x - 11, 20 + row, 20, 1, tone)
    ys, xs = np.mgrid[0:GROWN, 0 : sheet.width]
    for reach, tone in ((1.0, SLAB[1]), (0.72, SLAB[0]), (0.2, STONE_LOW)):
        cap = np.hypot((xs - x - 8.5) / 4, (ys - 25.5) / 6.2) < reach
        blend(sheet, cap, 0, 0, tone)
    drift(sheet, x - 4, 11, 4)
    # Glass that cooled in a puddle: low, round, the floor seen through it.
    for cell, lobes in ((9, ((0, 11, 5), (-7, 6, 3))), (10, ((2, 8, 3), (9, 4, 2)))):
        for offset, half, tall in lobes:
            far = np.hypot((xs - middles[cell] - offset) / half, (ys - 32) / tall)
            blend(sheet, far < 1, 0, 0, GLASS[1])
            blend(sheet, (far < 0.62), 0, 0, GLASS[0], 0.45)
            blend(
                sheet,
                (far < 1) & (far > 0.72) & (xs < middles[cell] + offset),
                0,
                0,
                GLASS[2],
            )
    # A bronze offering dish on its foot.
    x = middles[11]
    for row, (half, tone) in enumerate(
        ((8, BRONZE[3]), (8, BRONZE[2]), (6, BRONZE[1]), (3, BRONZE[1]),
         (1, BRONZE[2]), (1, BRONZE[1]), (2, BRONZE[2]), (4, BRONZE[1]))
    ):  # fmt: skip
        sheet.rect(x - half, 24 + row, 2 * half, 1, tone)
    sheet.rect(x - 5, 23, 9, 1, SAND[1])
    sheet.rect(x + 2, 26, 3, 1, VERDIGRIS[1])
    # A fallen carved stone, its edges long gone.
    x = middles[12]
    for row, inset in enumerate((2, 1, 0, 0, 0, 0, 0, 0, 0, 0)):
        sheet.rect(x - 10 + inset, 22 + row, 20 - 2 * inset, 1, SLAB[0])
    sheet.rect(x - 8, 22, 16, 1, SLAB[2])
    sheet.rect(x + 8, 24, 2, 8, STONE_LOW)
    carve(sheet, sun_glyph(3, 8), x - 6, 22, 3, 0.2)
    drift(sheet, x + 4, 11, 3)
    # Broken jar: the round of it, and two curved sherds.
    x = middles[13]
    pot(sheet, x - 4, 31, 0.9)
    sheet.rgba[:24, x - 14 : x + 6] = 0
    sheet.rect(x - 9, 24, 4, 1, "#AB8D77")
    sheet.rect(x + 5, 29, 6, 3, "#8A6C5C")
    sheet.rect(x + 6, 28, 4, 1, "#AB8D77")
    return sheet


HANG = (32, 64)
HANGING = 12


def rope(sheet, x, length, top=0):
    """Twisted cord, its last few pixels come apart."""
    for y in range(top, top + length):
        sheet.dot(x, y, "#B3A27C" if y % 4 < 2 else "#81735C")
        sheet.dot(x + 1, y, "#81735C" if y % 4 < 2 else "#5E5549")
    for strand, reach in ((-1, 5), (0, 8), (2, 6)):
        for step in range(reach):
            sheet.dot(x + strand + (strand * step) // 4, top + length + step, "#A09070")


def awning(sheet, rng, middle, half, drop, dyes):
    """A length of shade cloth slung from two points and torn along its foot."""
    torn = 0
    for column in range(-half, half):
        t = (column + half) / (2 * half)
        if (column + half) % 4 == 0:
            torn = rng.choice((0, 1, 3, 5, 8, 12))
        sag = round(5 * math.sin(t * math.pi))
        reach = max(5, drop + sag - torn)
        stripe = (column + half) // 6 % 2
        for row in range(reach):
            tone = (dyes[1], SAND[0])[stripe]
            if row < 3 or row > reach - 2:
                tone = (dyes[0], STONE_LOW)[stripe]
            sheet.dot(middle + column, row, tone)
    for end in (-half, half - 2):
        sheet.rect(middle + end, 0, 3, 2, BRONZE[2])


def trickle(sheet, rng, x, length, width=2):
    """Sand running out of a joint: a thread that thins to single grains."""
    for y in range(length):
        left = 1 - y / length
        for column in range(width):
            if rng.random() < 0.35 + left * 0.9:
                sheet.dot(x + column, y, SAND[1 if column else 2])
        if y > 8 and rng.random() < 0.16:
            sheet.dot(x + rng.choice((-2, -1, width, width + 1)), y, SAND[1])


def hanging():
    """What hangs under a floor: shade cloth, rope, sand, and glass that ran."""
    rng = random.Random(557)
    sheet = Sheet(HANG[0] * HANGING, HANG[1])
    middles = [cell * HANG[0] + 16 for cell in range(HANGING)]
    awning(sheet, rng, middles[0], 15, 20, BLUE)
    awning(sheet, rng, middles[1], 12, 14, MADDER)
    awning(sheet, rng, middles[2], 14, 27, BLUE)
    rope(sheet, middles[3] - 3, 34)
    rope(sheet, middles[3] + 5, 16)
    rope(sheet, middles[4], 24)
    # A knotted end with a bronze ring nobody took down.
    x = middles[5]
    rope(sheet, x, 20)
    sheet.rect(x - 1, 18, 4, 4, "#B3A27C")
    for step in range(24):
        turn = step / 24 * math.tau
        sheet.dot(x + 0.5 + 4.5 * math.cos(turn), 27 + 4.5 * math.sin(turn), BRONZE[2])
    # Cord slung between two pegs, strips of cloth along it.
    x = middles[6]
    for step in range(-14, 15):
        y = round(11 * (1 - (step / 14) ** 2))
        sheet.rect(x + step, y, 1, 2, "#81735C")
        if step in (-9, -3, 3, 8):
            dye = BLUE[1] if step in (-9, 3) else SAND[0]
            for row in range(8 + step % 3):
                sheet.rect(x + step - 1, y + 2 + row, 3 - (row > 6), 1, dye)
    for cell, runs in ((7, ((0, 52),)), (8, ((-4, 34), (3, 46)))):
        for offset, length in runs:
            trickle(sheet, rng, middles[cell] + offset, length)
    # Glass that ran and set: round-ended and short, never a point.
    for cell, lobes in (
        (9, ((-7, 6, 4), (0, 13, 4), (7, 8, 4))),
        (10, ((-3, 9, 4), (5, 5, 5))),
    ):
        for offset, length, half in lobes:
            for column in range(-half, half):
                t = (column + 0.5) / half
                reach = round(length * math.sqrt(1 - t * t))
                at = middles[cell] + offset + column
                sheet.rect(
                    at, 0, 1, reach, GLASS[2 if t < -0.4 else 1 if t < 0.4 else 0]
                )
                sheet.dot(at, reach, GLASS[0])
            sheet.rect(middles[cell] + offset - half // 2, 1, 1, length // 2, GLASS[3])
    # A row of small bronze suns on a thread.
    x = middles[11]
    sheet.rect(x, 0, 1, 34, BRONZE[1])
    ys, xs = np.mgrid[0 : HANG[1], 0 : sheet.width]
    for y, radius in ((10, 3.4), (21, 2.6), (31, 4.2)):
        far = np.hypot(xs - x, ys - y)
        blend(sheet, far < radius, 0, 0, BRONZE[2])
        blend(sheet, (far < radius) & (xs + ys < x + y - 1), 0, 0, BRONZE[3])
        blend(sheet, far < 1, 0, 0, BRONZE[0])
    return sheet


def sun_wheel():
    """In place of the fan in a wall: a bronze sun that turns in its stone, a
    quarter of the way from one ray to the next each frame."""
    sheet = Sheet(128, 32)
    ys, xs = np.mgrid[0:32, 0:32] - 15.5
    far, turn = np.hypot(xs, ys), np.arctan2(ys, xs)
    for frame in range(4):
        cell = Sheet(32, 32, INK)
        cell.rect(1, 1, 30, 30, SLAB[0])
        cell.rect(1, 1, 30, 1, SLAB[2])
        cell.rect(1, 1, 1, 30, SLAB[1])
        cell.rect(30, 2, 1, 29, STONE_LOW)
        cell.rect(2, 30, 29, 1, STONE_LOW)
        for radius, tone in ((13.8, STONE_LOW), (12.9, INK), (12, DEEP)):
            blend(cell, far < radius, 0, 0, tone)
        ray = (turn / math.tau * 8 - frame / 4) % 1
        blade = (np.abs(ray - 0.5) * far < (11.6 - far) * 0.42 + 0.5) & (far < 11)
        blend(cell, blade, 0, 0, BRONZE[2])
        blend(cell, blade & (ray > 0.5), 0, 0, BRONZE[1])
        for radius, tone in ((5.2, INK), (4.4, BRONZE[2]), (3, GLASS[1])):
            blend(cell, far < radius, 0, 0, tone)
        blend(cell, np.hypot(xs + 1, ys + 1) < 1.2, 0, 0, GLASS[2])
        sheet.rgba[:, frame * 32 : frame * 32 + 32] = cell.rgba
    return sheet


def lamp_bar():
    """In place of the tube under a platform: three oil lamps on a bronze bar."""
    sheet = Sheet(48, TILE)
    for x in (5, 41):
        sheet.rect(x, 0, 2, 4, BRONZE[1])
    sheet.rect(1, 4, 46, 2, BRONZE[2])
    sheet.rect(1, 4, 46, 1, BRONZE[3])
    sheet.rect(1, 6, 46, 1, BRONZE[0])
    for x in (10, 24, 38):
        sheet.rect(x, 7, 1, 2, BRONZE[1])
        for row, half in enumerate((2, 3, 3, 2)):
            sheet.rect(x - half, 9 + row, 2 * half + 1, 1, LAMP[0])
        sheet.rect(x - 1, 10, 3, 2, LAMP[1])
        sheet.rect(x - 3, 13, 7, 1, BRONZE[2])
        sheet.rect(x - 1, 14, 3, 1, BRONZE[1])
    return sheet


def hung_lamp():
    """In place of the caged lamp: one blown globe in a bronze collar."""
    sheet = Sheet(32, 64)
    for y in range(34):
        sheet.dot(16, y, BRONZE[2 if y % 5 < 3 else 1])
    for row, half in enumerate((2, 4, 5, 5)):
        sheet.rect(16 - half, 34 + row, 2 * half + 1, 1, BRONZE[1 + (row == 2)])
    ys, xs = np.mgrid[0:64, 0:32]
    far = np.hypot(xs - 16, ys - 45)
    blend(sheet, far < 8, 0, 0, LAMP[0])
    blend(sheet, far < 5, 0, 0, LAMP[1])
    sheet.rect(8, 45, 17, 1, BRONZE[1])
    sheet.rect(16, 38, 1, 15, BRONZE[1])
    sheet.rect(11, 52, 11, 2, BRONZE[2])
    sheet.rect(14, 54, 5, 2, BRONZE[1])
    return sheet


def facade():
    """The palace front a gangway crosses, at 48 px to the H: 16 H of it."""
    rng = random.Random(563)
    sheet = courses(768, 576, 563, (26, 62), (50, 150))
    frieze(sheet, rng, 30, 70, 420, 60, 800)
    carve(sheet, sun_glyph(82, 22), 530, 40, 830, 0.34)
    for x, y, filled in ((120, 276, 0.5), (600, 330, 0.7)):
        carve(sheet, wing_glyph(), x - 25, y - 38, 840 + x, 0.3)
        doorway(sheet, rng, x, y, filled)
    for x, y, length, dyes in (
        (250, 250, 100, BLUE),
        (460, 200, 84, MADDER),
        (50, 440, 90, BLUE),
    ):
        banner(sheet, rng, x, y, length, dyes)
    for x, y in ((350, 300), (710, 240), (270, 380), (690, 500)):
        lattice(sheet, x, y)
    for x, y, width in ((30, 200, 190), (470, 420, 270)):
        band(sheet, rng, x, y, width)
    colonnade(sheet, rng, 330, 462, 5, 106)
    melted(sheet, 850, 400, 300, 120, 60)
    melted(sheet, 851, 140, 500, 96, 44)
    return sheet


def export(output):
    """Write the surfaces, the replaced props and the growth under `output`."""
    surfaces = Path(output) / "surfaces/textures/glass_dunes"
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
    props = Path(output) / "props/glass_dunes"
    for name, sheet in (
        ("corner", corner()),
        ("ledge", ledge()),
        ("sun_wheel", sun_wheel()),
        ("lamp_bar", lamp_bar()),
        ("hung_lamp", hung_lamp()),
        ("facade", facade()),
    ):
        sheet.save(props / f"{name}.png")
