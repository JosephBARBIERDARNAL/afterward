"""Chapter 6's backdrop: the stage of a pop-up book, seen from the front.

The light falls on the front of the box, so every sheet behind the platforms
stands in mid grey and throws a deep shadow on the next: the sky is a tunnel of
torn sheets, a pop-up castle and a paper moon on its string stand in it, and
the approved layers of trees, hills and hanging shapes (`sources/`) pass in
front. The ground stays the lighter part, since the near-black bodies stand
against it; the canopy overhead is the darkest, so it is never taken for a
ceiling.
"""

from __future__ import annotations

import math
from pathlib import Path

import numpy as np
from PIL import Image

from art.paper.cut import SOURCES, Board, Pen, blur, torn, wander

SIZE = (1672, 941)
# The middle of the sky's opening, which the castle stands in.
HEART = (980, 470)

# The approved planes: how bright their white paper is, how far their own
# greys are spread, how far it is lowered, and the shadow it throws behind it.
PLANES = {
    "depth": (172, 0.85, 96, {"drop": (0, -8), "soft": 16, "strength": 0.36}),
    "distant-woodland": (150, 1.25, 0, {"drop": (12, 16), "soft": 12, "strength": 0.5}),
    "hills": (158, 0.95, 0, {"drop": (0, -8), "soft": 13, "strength": 0.42}),
    "hanging-shapes": (158, 1.3, 0, {"drop": (9, 14), "soft": 9, "strength": 0.5}),
    "overhead": (112, 1.2, 0, {"drop": (4, 18), "soft": 18, "strength": 0.6}),
}


def sky(stock):
    """Sheet behind sheet, each torn open wider than the one behind it."""
    width, height = SIZE
    board = Board(width, height, stock, seed=900)
    board.lay(np.ones((height, width)), 182.0, strength=0)
    for number, (across, down, tone) in enumerate(
        ((400, 330, 170), (560, 440, 157), (735, 560, 145), (960, 720, 134))
    ):
        lumps = wander(240, board.rng, 12, 34)
        opening = [
            (HEART[0] + (across + lumps[step]) * math.cos(a),
             HEART[1] + (down + lumps[step]) * math.sin(a))
            for step, a in enumerate(np.linspace(0, math.tau, 240, endpoint=False))
        ]  # fmt: skip
        hole = board.pen().polygon(torn(opening, board.rng, 3)).mask()
        sheet = 1 - hole
        fiber = np.clip(sheet - blur(sheet, 4) ** 3, 0, 1)
        board.lay(sheet, tone + fiber * 22, drop=(8, 16), soft=20, strength=0.5)
    return board


LAID = {"drop": (6, 9), "soft": 8, "strength": 0.5, "lit": 12, "low": 34}


def folded(board, points, tone, crease, turn=30):
    """A sheet folded down `crease`: one face to the light, one away."""
    columns = np.mgrid[: board.height, : board.width][1]
    face = np.where(columns < crease, tone, tone - turn).astype(float)
    face += 10 * np.exp(-np.abs(columns - crease) / 2)
    board.lay(board.pen().polygon(points).mask(), face, **LAID)


def battlements(x, width, top, foot, teeth, tall=20):
    """A wall's outline, cut with `teeth` merlons."""
    step = width / (2 * teeth - 1)
    line = [(x, foot)]
    for tooth in range(2 * teeth - 1):
        level = top if tooth % 2 == 0 else top + tall
        line += [(x + tooth * step, level), (x + (tooth + 1) * step, level)]
    return [*line, (x + width, foot)]


def tower(board, x, width, top, foot, tone, *, roof=True, flag=False, lights=()):
    """A tower folded at its middle, under a pleated cone."""
    middle = x + width / 2
    folded(board, box(x, top, width, foot - top), tone, middle)
    folded(
        board, battlements(x - 9, width + 18, top - 26, top + 22, 4, 13),
        tone + 5, middle,
    )  # fmt: skip
    for y in lights:
        hole = board.pen().polygon(slit(middle - width * 0.2, y, 15, 34)).mask()
        hole = np.maximum(
            hole, board.pen().polygon(slit(middle + width * 0.2, y + 34, 15, 34)).mask()
        )
        board.ink(hole, 96, inked=0)
        board.ink(hole * np.clip(blur(1 - hole, 4), 0, 1), 60, strength=0.8, inked=0)
    if roof:
        tall = width * 1.35
        tip = (middle, top - 22 - tall)
        half = width / 2 + 17
        if flag:
            pole = [(tip[0], tip[1] + 6), (tip[0], tip[1] - 46)]
            board.ink(board.pen().line(pole, 3).mask(), 92, inked=0)
            banner = [
                (tip[0], tip[1] - 46),
                (tip[0] + 44, tip[1] - 34),
                (tip[0], tip[1] - 20),
            ]
            board.lay(board.pen().polygon(banner).mask(), 150, inked=1.0, **LAID)
        folded(
            board, [(middle - half, top - 18), tip, (middle + half, top - 18)],
            tone - 12, middle, 36,
        )  # fmt: skip


def box(x, y, width, height):
    return [(x, y), (x + width, y), (x + width, y + height), (x, y + height)]


def slit(x, y, width, height):
    """A window round at its head, its middle on `x`, its sill on `y`."""
    half = width / 2
    head = [
        (x - half * math.cos(a), y - height + half - half * math.sin(a))
        for a in np.linspace(0, math.pi, 12)
    ]
    return [(x - half, y), *head, (x + half, y)]


def castle(stock):
    """The landmark: a castle standing up out of an open book, and its moon."""
    width, height = SIZE
    board = Board(width, height, stock, seed=910)
    x, foot = HEART[0], 780
    # The moon, hung left of it.
    moon = (x - 330, 232)
    board.ink(
        board.pen().line([(moon[0], 0), (moon[0], moon[1] - 70)], 2.4).mask(),
        84,
        inked=0,
    )
    disc = board.pen().ellipse(*moon, 84).mask()
    board.lay(disc, 174, **{**LAID, "drop": (14, 20), "soft": 14, "strength": 0.6})
    for dx, dy, reach in ((-28, -22, 19), (26, 14, 25), (-18, 38, 12), (34, -40, 10)):
        hole = board.pen().ellipse(moon[0] + dx, moon[1] + dy, reach).mask()
        board.ink(hole, 148, inked=0)
        shade = hole * np.clip(blur(1 - Pen(width, height).ellipse(
            moon[0] + dx + 4, moon[1] + dy + 6, reach).mask(), 4), 0, 1)  # fmt: skip
        board.ink(shade, 84, strength=0.55, inked=0)
    # From the back of the fold to the front: each nearer row lighter.
    tower(board, x - 52, 104, 238, foot, 154, flag=True, lights=(330, 440))
    tower(board, x - 178, 84, 356, foot, 162, lights=(440,))
    tower(board, x + 94, 84, 336, foot, 162, lights=(420,))
    folded(board, battlements(x - 226, 452, 500, foot, 11), 170, x, 24)
    for side in (-1, 1):
        for step in range(2):
            at = x + side * (92 + step * 62)
            hole = board.pen().polygon(slit(at, 610, 20, 48)).mask()
            board.ink(hole, 92, inked=0)
            board.ink(hole * blur(1 - hole, 4), 56, strength=0.8, inked=0)
    tower(board, x - 292, 98, 452, foot, 180, flag=True, lights=(540, 650))
    tower(board, x + 194, 98, 452, foot, 180, lights=(540, 650))
    folded(board, battlements(x - 78, 156, 540, foot, 5), 184, x, 26)
    gate = board.pen().polygon(slit(x, foot, 84, 168)).mask()
    board.ink(gate, 88, inked=0)
    board.ink(gate * np.clip(blur(1 - gate, 8) * 1.2, 0, 1), 50, strength=0.8, inked=0)
    bars = board.pen()
    for bar in range(-2, 3):
        bars.line([(x + bar * 16, 600), (x + bar * 16, 724)], 4)
    for rail in (650, 684, 714):
        bars.line([(x - 42, rail), (x + 42, rail)], 4)
    board.lay(bars.mask() * gate, 140, drop=(2, 4), soft=3, strength=0.5)
    # The open book it unfolds from, its pages falling away from the gutter.
    for leaf, tone in ((24, 132), (12, 158), (0, 178)):
        for side in (-1, 1):
            top = [
                (
                    x + side * 470 * t,
                    772 + leaf - 30 * math.sin(t * math.pi) ** 0.8 + 26 * t,
                )
                for t in np.linspace(0.04, 1, 24)
            ]
            page = [
                (x, 772 + leaf),
                *top,
                (x + side * 530, 880 + leaf),
                (x, 870 + leaf),
            ]
            shade = tone - (14 if side > 0 else 0)
            columns = np.mgrid[:height, :width][1]
            gutter = 46 * np.exp(-np.abs(columns - x) / 26)
            board.lay(board.pen().polygon(page).mask(), shade - gutter, **LAID)
    # Lines of writing on the pages, as far as the hills leave them to be seen.
    words = board.pen()
    for side in (-1, 1):
        for line in range(8):
            for word in range(17):
                at = 92 + word * 21
                long = 9 + (word * 7 + line * 5) % 9
                points = [
                    (x + side * t, 771 + line * 9 - 30 * math.sin(t / 470 * math.pi) ** 0.8
                     + 26 * t / 470)
                    for t in (at, at + long)
                ]  # fmt: skip
                words.line(points, 2)
    board.ink(words.mask(), 112, strength=0.6)
    return board


def plane(stock, name):
    """One approved plane, brought down to its place in the box."""
    bright, spread, down, cast = PLANES[name]
    source = Image.open(SOURCES / f"{name}.png").convert("RGBA")
    # One plane is a pixel narrower than the rest; its art stays as it is.
    fitted = Image.new("RGBA", SIZE)
    fitted.alpha_composite(source, (0, down))
    pixels = np.asarray(fitted, float)
    grey = pixels[..., :3].mean(axis=2)
    # What was a faint shadow on white would be a pale halo on grey.
    mask = np.clip((pixels[..., 3] / 255 - 0.5) / 0.4, 0, 1)
    board = Board(*SIZE, stock)
    if name == "hanging-shapes":
        # Their threads are too thin to be kept by that.
        mask = np.maximum(
            mask, np.clip(pixels[..., 3] / 255 - 0.15, 0, 1) * (grey < 200)
        )
    board.shadow(mask, **cast)
    tone = bright + (grey - 232) * spread
    board.blend(mask, stock.dye(np.clip(tone, 46, bright + 12)))
    return board


def layers(stock):
    """Every plane from the back, the order they are stacked in."""
    yield sky(stock)
    yield castle(stock)
    for name in PLANES:
        yield plane(stock, name)


def export(output, stock):
    output = Path(output)
    output.mkdir(parents=True, exist_ok=True)
    preview = Image.new("RGBA", SIZE)
    for number, board in enumerate(layers(stock), start=1):
        image = board.image()
        image.save(output / f"layer-{number}.png", optimize=True)
        preview.alpha_composite(image)
    preview.save(output / "preview.png", optimize=True)
