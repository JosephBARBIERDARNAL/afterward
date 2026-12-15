"""The shrine's own pieces set in Chapter 8's rooms, ash and alive.

- `niche`: a small shrine cut into the earth where other chapters hang a fan,
  1 H square: a stone frame under a little roof, an offering stone within.
- `rope_lantern`: what hangs under a floor in place of a tube light, 1.5 H by
  0.5 H: a straw rope with paper streamers and a white paper lantern, the
  only light the valley has, cool as the moon (`prop_light_color` of the
  `bloom` colorway).
- `hung_lantern`: the cage lamp's place, a lantern on a chain.
- `tree`: the weeping cherry rooms stand along their lowest floors.

Each is drawn once as a `Pair`, so it wakes pixel by pixel with the ground.
"""

from __future__ import annotations

import math
import random
from pathlib import Path

from .paint import Pair

INK = ("#1C1A1F", "#1D1513")
STONE = ("#5E5F66", "#6B6F66")
STONE_MID = ("#76777E", "#868A7E")
STONE_LIT = ("#9496A0", "#A6AA98")
STONE_DARK = ("#3F4047", "#454A42")
HOLLOW = ("#26242A", "#221A1A")
MOSS = ("#4A6B30", "#6B9440", "#97BD5A")
ROPE = ("#5A5452", "#8C774E")
ROPE_LIT = ("#857D78", "#C2A86A")
ROPE_DARK = ("#3A3537", "#5A4630")
PAPER = ("#A7A3A4", "#F4F1EA")
PAPER_SHADE = ("#7E7A7D", "#CFCBC8")
LANTERN = ("#8F8A8C", "#F2F0EA")
LANTERN_SHADE = ("#6A6568", "#C9CFDD")
LANTERN_RIB = ("#4A4548", "#8D8C98")


def put(sheet, x, y, colour):
    sheet.dot(x, y, *colour)


def niche():
    sheet = Pair(32, 32, wrap=False)
    # The stone frame, its hollow, the step before it.
    sheet.rect(6, 10, 20, 20, *INK)
    sheet.rect(7, 11, 18, 18, *STONE)
    sheet.rect(7, 11, 18, 1, *STONE_LIT)
    sheet.rect(7, 12, 1, 17, *STONE_MID)
    sheet.rect(24, 12, 1, 17, *STONE_DARK)
    sheet.rect(10, 14, 12, 13, *INK)
    sheet.rect(11, 15, 10, 12, *HOLLOW)
    # The little roof over it, upturned at its ends.
    for x in range(2, 30):
        rise = 0 if 6 < x < 25 else (1 if 3 < x < 28 else 2)
        put(sheet, x, 8 - rise, STONE_LIT if x < 16 else STONE_MID)
        put(sheet, x, 9 - rise, STONE_MID if x < 16 else STONE)
        put(sheet, x, 10 - rise, INK)
    for row, (left, right) in enumerate(((10, 21), (8, 23), (6, 25))):
        for x in range(left, right + 1):
            put(sheet, x, 4 + row, STONE_LIT if row == 0 else STONE_MID)
        put(sheet, left - 1, 4 + row, INK)
        put(sheet, right + 1, 4 + row, INK)
    sheet.rect(10, 3, 12, 1, *INK)
    sheet.rect(15, 1, 2, 2, *STONE_MID)
    sheet.rect(15, 0, 2, 1, *INK)
    # An offering stone in the hollow, a bowl before it.
    sheet.rect(14, 19, 4, 7, *STONE_MID)
    sheet.rect(14, 19, 4, 1, *STONE_LIT)
    sheet.rect(15, 17, 2, 2, *STONE_MID)
    sheet.rect(12, 25, 8, 1, *STONE_DARK)
    sheet.rect(4, 29, 24, 2, *STONE_MID)
    sheet.rect(4, 29, 24, 1, *STONE_LIT)
    sheet.rect(3, 31, 26, 1, *INK)
    # A crack down the frame; alive, moss on the roof and a flower offered.
    for step in range(6):
        put(sheet, 22 - step // 3, 12 + step, STONE_DARK)
    for x in range(4, 28):
        if (x * 7) % 5 < 3:
            sheet.alive_dot(x, 6 if 6 < x < 25 else 5, MOSS[2])
            sheet.alive_dot(x, 7 if 6 < x < 25 else 6, MOSS[1])
    for x, y in ((19, 24), (20, 23), (12, 24)):
        sheet.alive_dot(x, y, "#F6F1EE")
    sheet.alive_dot(19, 25, "#4E8743")
    for y in range(12, 28, 3):
        sheet.alive_dot(7, y, MOSS[1])
    return sheet


def rope(sheet, x0, x1, y):
    """A twisted straw rope from x0 to x1, its top at y, sagging a little."""
    for x in range(x0, x1):
        sag = round(math.sin((x - x0) / (x1 - x0) * math.pi) * 2)
        twist = (x - x0) % 4
        put(sheet, x, y + sag, ROPE_LIT if twist < 2 else ROPE)
        put(sheet, x, y + sag + 1, ROPE if twist != 1 else ROPE_DARK)
        put(sheet, x, y + sag + 2, ROPE_DARK)


def streamer(sheet, x, y, length, torn=False):
    """A zigzag paper streamer."""
    for step in range(length):
        for dy in range(3):
            put(
                sheet, x + step % 2, y + step * 3 + dy, PAPER if dy < 2 else PAPER_SHADE
            )
        if torn and step == length - 1:
            sheet.dot(x + step % 2, y + step * 3 + 2, None, PAPER[1])


def paper_lantern(sheet, x, y, w, h):
    """A round white paper lantern, its top middle at (x, y)."""
    for row in range(h):
        t = (row + 0.5) / h
        half = round(w / 2 * math.sqrt(max(0.0, 1 - (2 * t - 1) ** 2)))
        for column in range(-half, half):
            rib = row % 3 == 0 and 0 < row < h - 1
            put(
                sheet,
                x + column,
                y + row,
                LANTERN_RIB
                if rib
                else LANTERN
                if column < half // 2
                else LANTERN_SHADE,
            )
        put(sheet, x - half - 1, y + row, INK)
        put(sheet, x + half, y + row, INK)
    sheet.rect(x - 2, y - 1, 4, 1, *INK)
    sheet.rect(x - 2, y + h, 4, 1, *INK)


def rope_lantern():
    sheet = Pair(48, 16, wrap=False)
    rope(sheet, 0, 48, 0)
    for x in (5, 13, 33, 42):
        streamer(sheet, x, 3, 3 if x != 33 else 2, torn=x == 33)
    sheet.rect(23, 3, 1, 2, *ROPE_DARK)
    paper_lantern(sheet, 24, 5, 10, 10)
    return sheet


def hung_lantern():
    sheet = Pair(32, 64, wrap=False)
    for y in range(0, 28):
        put(sheet, 16, y, ROPE if y % 3 else ROPE_LIT)
    rope(sheet, 6, 26, 26)
    streamer(sheet, 8, 29, 3)
    streamer(sheet, 22, 29, 3)
    paper_lantern(sheet, 16, 32, 14, 20)
    return sheet


def tree():
    """A weeping cherry 160 by 144: a dead one's limbs and hanging twigs, or
    its cascades of blossom."""
    rng = random.Random(8061)
    width, height = 160, 144
    sheet = Pair(width, height, wrap=False)
    bark = ("#4A4549", "#4E3940")
    bark_lit = ("#6B6569", "#6F525A")
    bark_dark = ("#353236", "#3A2A30")
    x0 = width // 2
    for y in range(height - 1, height - 56, -1):
        t = (height - 1 - y) / 56
        half = round(7 - t * 3 + (4 if y > height - 6 else 0))
        lean = round(math.sin(t * 2.2) * 4)
        for x in range(-half, half + 1):
            tone = bark_lit if x < -half + 2 else bark_dark if x > half - 2 else bark
            put(sheet, x0 + lean + x, y, tone)
    limbs = []

    def limb(x, y, angle, length, width_, depth):
        steps = max(2, round(length))
        px, py = x, y
        for step in range(steps):
            a = angle + math.sin(step * 0.2 + depth) * 0.15
            px += math.cos(a)
            py -= math.sin(a)
            w = max(1, round(width_ * (1 - step / steps * 0.4)))
            for dx in range(w):
                put(
                    sheet, px + dx - w // 2, py, bark_lit if dx == 0 and w > 2 else bark
                )
        limbs.append((px, py, depth))
        if depth < 4:
            for turn in (-0.5, 0.45):
                limb(
                    px,
                    py,
                    angle + turn + rng.uniform(-0.2, 0.2),
                    length * 0.66,
                    width_ * 0.6,
                    depth + 1,
                )

    top_x = x0 + round(math.sin(2.2) * 4)
    for angle, length, w in ((2.5, 30, 5), (1.95, 26, 5), (1.3, 24, 5), (0.7, 30, 5)):
        limb(top_x, height - 56, angle, length, w, 1)
    # The crown: clouds of florets round the limbs, alive, shaded beneath.
    blossom = ("#F7DFE6", "#EDBFCD", "#D99CB2", "#B97892")
    for lx, ly, depth in limbs:
        if depth < 2:
            continue
        for _ in range(26 if depth < 4 else 14):
            fx = lx + rng.gauss(0, 7)
            fy = ly + rng.gauss(0, 4.5)
            r = rng.random()
            tone = (
                blossom[0]
                if fy < ly - 2 and r < 0.6
                else blossom[1]
                if r < 0.7
                else blossom[2]
            )
            for dx, dy in ((0, 0), (1, 0), (0, 1), (-1, 0), (0, -1)):
                if dx == dy == 0 or rng.random() < 0.6:
                    sheet.alive_dot(
                        round(fx) + dx,
                        round(fy) + dy,
                        tone if (dx, dy) != (0, 1) else blossom[3],
                    )
    # Hanging twigs from the outer limbs; alive, sprays of blossom down them.
    for lx, ly, depth in limbs:
        if depth < 3:
            continue
        for strand in range(2):
            sx = round(lx) + rng.randrange(-4, 5)
            length = rng.randrange(14, 40)
            for step in range(length):
                x = sx + round(math.sin(step * 0.12 + strand * 2) * 1.5)
                y = round(ly) + step
                if y >= height - 4:
                    break
                put(sheet, x, y, ("#6A6468", "#6F525A"))
                if step % 3 != 2:
                    r = rng.random()
                    for dx in (-1, 0, 1):
                        if dx == 0 or rng.random() < 0.55:
                            sheet.alive_dot(
                                x + dx,
                                y,
                                blossom[0]
                                if r < 0.3
                                else blossom[1]
                                if r < 0.75
                                else blossom[2],
                            )
    # Ash: a few dry husks still clinging.
    for lx, ly, depth in limbs:
        if depth == 4 and rng.random() < 0.5:
            sheet.dot(round(lx), round(ly) + 1, "#8F8A8C", blossom[1])
    return sheet


def export(output):
    folder = Path(output) / "props/bloom"
    for name, sheet in (
        ("niche", niche()),
        ("rope_lantern", rope_lantern()),
        ("hung_lantern", hung_lantern()),
        ("tree", tree()),
    ):
        sheet.save(folder / f"{name}.png")
