"""Chapter 6's platforms, cut from card: the `paper` colorway's surfaces.

Everything is drawn 128 px to the H. The wall, 24 H by 16 H, is a pasted-up
board: cards, pages of writing and print, pop-up patterns and corrugated board
laid over one another, taped, stapled, stitched and tabbed together, with deep
little stages cut into it. Along the edges the stack shows its layers, and a
floor always ends in the same bright card over a dark cut.

The card is light, the backdrop behind it (`stage.py`) mid grey, and black and
near-white are left to the bodies.
"""

from __future__ import annotations

import math
from pathlib import Path

import numpy as np
from PIL import Image

from art.paper.cut import Board, Pen, blur, grain, shifted, torn, wander

PX = 128
WALL = (24 * PX, 16 * PX)
STRIP = (24 * PX, PX // 2)
CARD = (206, 212, 217, 222)
PENCIL = 148
TREAD = 247
CUT = 54


def box(x, y, width, height):
    return [(x, y), (x + width, y), (x + width, y + height), (x, y + height)]


def arch(x, y, width, height):
    """An opening `height` tall, round at its head, standing on (x, y)."""
    half = width / 2
    head = [
        (x + half - half * math.cos(a), y - height + half - half * math.sin(a))
        for a in np.linspace(0, math.pi, 24)
    ]
    return [(x, y), *head, (x + width, y)]


# --- What is written on a sheet -------------------------------------------


def handwriting(width, height, rng, pitch=30):
    """Ruled lines, and a hand that runs along them."""
    rules, words = Pen(width, height), Pen(width, height)
    margin = 64
    for y in range(64, height - 30, pitch):
        rules.line([(0, y), (width, y)], 1.2)
        x, stop = margin + 14, width - rng.uniform(40, width * 0.4)
        while x < stop and rng.random() > 0.03:
            length = rng.uniform(22, 78)
            steps = int(length / 2.2)
            phase, tall = rng.uniform(0, 6), rng.uniform(3.5, 5.5)
            points = []
            for step in range(steps):
                rise = -tall * (0.6 + 0.5 * math.sin(step * 1.15 + phase))
                if rng.random() < 0.07:
                    rise -= rng.choice((-9, 9))
                points.append((x + step * 2.2 + 1.5 * math.sin(step), y - 2 + rise))
            if len(points) > 1:
                words.line(points, 1.7)
            x += length + 13
    rules.line([(margin, 0), (margin, height)], 1.6)
    return rules.mask(), words.mask()


def print_(width, height, rng):
    """A page of a book: a heading, two columns, a framed plate."""
    body, heavy = Pen(width, height), Pen(width, height)
    heavy.rect(width * 0.2, 44, width * 0.6, 12)
    heavy.rect(width * 0.32, 66, width * 0.36, 5)
    column = (width - 130) / 2
    plate = int(rng.integers(0, 2)), rng.uniform(0.25, 0.5) * height
    for side in range(2):
        left = 48 + side * (column + 34)
        for y in range(96, height - 40, 15):
            if side == plate[0] and plate[1] - 12 < y < plate[1] + column * 0.7 + 8:
                continue
            x, stop = left, left + column * (0.5 if rng.random() < 0.12 else 1)
            while x < stop - 8:
                word = min(rng.uniform(9, 40), stop - x)
                body.rect(x, y, word, 5)
                x += word + 6
        if side == plate[0]:
            top, tall = plate[1], column * 0.7
            heavy.line([*box(left, top, column, tall), (left, top)], 2.4)
            for number in range(5):
                swell = [
                    (left + column * t,
                     top + tall * (0.45 + number * 0.11)
                     - 12 * math.sin(t * 5 + number * 1.4))
                    for t in np.linspace(0, 1, 24)
                ]  # fmt: skip
                body.line(swell, 1.6)
            heavy.ellipse(left + column * 0.7, top + tall * 0.24, tall * 0.1)
    return body.mask(), heavy.mask()


def pattern(width, height, rng):
    """A sheet to cut a pop-up from: solid to cut, dashed to fold."""
    cut, fold = Pen(width, height), Pen(width, height)

    def dashed(a, b):
        length = math.dist(a, b)
        for at in np.arange(0, length, 15):
            to = min(at + 8, length)
            fold.line(
                [tuple(np.add(a, np.subtract(b, a) * p / length)) for p in (at, to)],
                2.2,
            )

    wide = min(width * 0.18, height * 0.26)
    left, top = width * 0.1, height * 0.34
    for side in range(4):
        x = left + side * wide
        cut.line([*box(x, top, wide, wide * 1.25), (x, top)], 2.2)
        cut.line([(x, top), (x + wide / 2, top - wide * 0.55), (x + wide, top)], 2.2)
        cut.line(
            [*arch(x + wide * 0.34, top + wide * 1.25, wide * 0.32, wide * 0.6)], 2
        )
        dashed((x, top), (x + wide, top))
        dashed((x + wide, top), (x + wide, top + wide * 1.25))
    tab = left + 4 * wide
    cut.line(
        [(tab, top), (tab + 24, top + 14), (tab + 24, top + wide * 1.25 - 14),
         (tab, top + wide * 1.25)], 2.2,
    )  # fmt: skip
    dashed((left, height - 46), (width - 60, height - 46))
    for number in range(int(rng.integers(2, 4))):
        x = width * 0.14 + number * 92
        cut.ellipse(x, 52, 17).ellipse(x, 52, 14.8, fill=0)
    return fold.mask(), cut.mask()


def music(width, height, rng):
    lines, notes = Pen(width, height), Pen(width, height)
    for top in range(54, height - 90, 118):
        for rule in range(5):
            lines.line([(40, top + rule * 11), (width - 40, top + rule * 11)], 1.3)
        x = 84.0
        while x < width - 70:
            y = top + float(rng.integers(0, 9)) * 5.5
            notes.ellipse(x, y, 7, 5.2)
            notes.line([(x + 6, y), (x + 6, y - 36)], 2)
            if rng.random() < 0.4 and x < width - 130:
                other = y + rng.uniform(-9, 9)
                notes.ellipse(x + 34, other, 7, 5.2)
                notes.line([(x + 40, other), (x + 40, y - 36)], 2)
                notes.line([(x + 6, y - 35), (x + 40, y - 35)], 5)
                x += 34
            x += rng.uniform(34, 70)
    return lines.mask(), notes.mask()


def squares(width, height, _rng):
    fine, broad = Pen(width, height), Pen(width, height)
    for at in range(0, max(width, height), 20):
        pen = broad if at % 100 == 0 else fine
        pen.line([(at, 0), (at, height)], 1.2).line([(0, at), (width, at)], 1.2)
    return fine.mask(), broad.mask()


# --- What holds the sheets together ----------------------------------------


def tape(board, x, y, length, angle):
    """A strip of translucent tape, its ends cut by a toothed edge."""
    half, size = 17, int(length) + 60
    pen = Pen(size, size)
    middle, along = size / 2, length / 2
    ends = [(along + (3 if n % 2 else -3), -half + n * half / 4) for n in range(9)]
    outline = [(-along, -half), *ends, (-along, half)]
    outline += [(-along + (3 if n % 2 else -3), half - n * half / 4) for n in range(9)]
    c, s = math.cos(angle), math.sin(angle)
    pen.polygon([(middle + a * c - b * s, middle + a * s + b * c) for a, b in outline])
    mask = pen.mask()
    at = round(x - middle), round(y - middle)
    board.shadow(mask, *at, drop=(2, 3), soft=3, strength=0.3)
    board.lay(mask * 0.62, 236, *at, strength=0, lit=16, low=34, rough=0.4)


def staple(board, x, y, angle=0.0, length=30):
    pen = Pen(60, 60)
    c, s = math.cos(angle) * length / 2, math.sin(angle) * length / 2
    pen.line([(30 - c, 30 - s), (30 + c, 30 + s)], 4.2)
    mask = pen.mask()
    at = round(x - 30), round(y - 30)
    board.shadow(mask, *at, drop=(2, 4), soft=2, strength=0.6)
    board.ink(mask, 92, *at, inked=0)
    board.ink(shifted_up(mask), 214, *at, strength=0.85, inked=0)


def shifted_up(mask):
    """The lit upper side of a thin wire."""
    return np.clip(mask - np.roll(mask, 2, axis=0), 0, 1)


def stitches(board, x, y, length, down=False):
    """Thread run along a seam, in and out of punched holes."""
    size = (36, length) if down else (length, 36)
    thread, holes = Pen(*size), Pen(*size)
    for at in range(8, length - 22, 26):
        slant = 2.5 if (at // 26) % 2 else -2.5
        a, b = (at, 18 - slant), (at + 15, 18 + slant)
        if down:
            a, b = a[::-1], b[::-1]
        thread.line([a, b], 4)
        holes.ellipse(*a, 3.4).ellipse(*b, 3.4)
    at = x - (18 if down else 0), y - (0 if down else 18)
    board.ink(holes.mask(), 96, *at, inked=0)
    mask = thread.mask()
    board.shadow(mask, *at, drop=(1, 3), soft=2, strength=0.5)
    board.ink(mask, 112, *at)


def brad(board, x, y):
    """A split pin's round head."""
    mask = Pen(44, 44).ellipse(22, 22, 12).mask()
    at = x - 22, y - 22
    board.lay(mask, 176, *at, drop=(2, 4), soft=3, strength=0.55, lit=52, low=60)
    board.ink(Pen(44, 44).ellipse(18, 17, 3.4).mask(), 242, *at, inked=0)


def tab(board, x, y, width=84, tone=226):
    """A tab folded over and pushed into its slot."""
    slot = Pen(width + 40, 100)
    slot.rect(8, 64, width + 24, 5)
    board.ink(slot.mask(), 70, x - 20, y, inked=0)
    board.ink(blur(slot.mask(), 4), 90, x - 20, y, strength=0.5, inked=0)
    card = Pen(width + 40, 100).polygon(
        [(20, 12), (20 + width, 12), (20 + width, 52), (8 + width, 67), (32, 67), (20, 52)]
    )  # fmt: skip
    yy = np.mgrid[:100, : width + 40][0]
    board.lay(card.mask(), tone - np.clip(yy - 44, 0, 30) * 1.1, x - 20, y, soft=4)


def corrugated(height, width, pitch=17):
    """The tone of bare flutes, running down."""
    xx = np.mgrid[:height, :width][1]
    wave = np.sin(xx * math.tau / pitch)
    return 176 + 24 * wave - 12 * np.cos(xx * 2 * math.tau / pitch)


def stripped(board, x, y, width, height):
    """Where the top liner is torn off a corrugated board."""
    rng = board.rng
    outline = torn(box(16, 16, width - 32, height - 32), rng, 13, 7)
    hole = Pen(width, height).polygon(outline).mask()
    rim = Pen(width, height).polygon(outline).line([*outline, outline[0]], 11).mask()
    board.blend(
        rim, board.stock.dye(238 + board_grain(board, height, width)), x, y
    )  # fmt: skip
    board.blend(hole, board.stock.dye(corrugated(height, width)), x, y)
    inner = hole * np.clip(blur(1 - hole, 9) * 1.1, 0, 1)
    board.ink(inner, 60, x, y, strength=0.6, inked=0)


def board_grain(board, height, width):
    return grain(height, width, tuple(int(v) for v in board.rng.integers(0, 1200, 2)))


def window(board, x, y, width, height, scene):
    """A little stage cut into the board, sheet behind sheet."""
    size = (width, height)
    columns = np.mgrid[:height, :width][1]

    def opening(inset):
        wide, tall = width - 24 - 2 * inset, height - 24 - 2 * inset
        if scene == "round":
            return Pen(*size).ellipse(width / 2, height / 2, wide / 2, tall / 2).mask()
        shape = arch(12 + inset, height - 12 - inset * 0.55, wide, tall)
        return Pen(*size).polygon(shape).mask()

    # A raised frame round it.
    frame = opening(-11)
    board.lay(frame, 232, x, y, drop=(3, 6), soft=6, strength=0.45)
    clip = opening(0)
    for inset, tone in ((0, 196), (17, 180), (34, 164)):
        mask = opening(inset)
        board.blend(
            mask, board.stock.dye(tone + board_grain(board, height, width)), x, y
        )
        shade = mask * np.clip(blur(1 - mask, 9) * 1.35, 0, 1)
        shade = np.maximum(
            shade, mask * np.clip(blur(1 - shifted(mask, 6, 11), 8), 0, 1)
        )
        board.ink(shade, 40, x, y, strength=0.5, inked=0)
    stage = Board(width, height, board.stock, seed=int(board.rng.integers(1 << 30)))
    if scene == "round":
        stage.lay(
            Pen(*size).ellipse(width * 0.56, height * 0.42, width * 0.15).mask(), 220
        )
    for number, tone in enumerate((176, 194, 212)):
        base = height * (0.62 + number * 0.1)
        line = [
            (at, base - 16 * math.sin(at / width * 5 + number * 2.1))
            for at in range(0, width + 8, 8)
        ]
        hill = Pen(*size).polygon([*line, (width, height), (0, height)])
        stage.lay(hill.mask(), tone, drop=(0, -5), soft=6, strength=0.4)
        if scene != "round" and number < 2:
            at = width * (0.34 + 0.34 * number)
            foot = base + 10
            for tier in range(3):
                wide = 34 - tier * 8
                top = foot - 34 - tier * 24
                tree = Pen(*size).polygon(
                    [(at - wide, top + 32), (at, top - 10), (at + wide, top + 32)]
                )
                fold = tone + 10 - 26 * (columns > at)
                stage.lay(tree.mask(), fold, drop=(2, 5), soft=4, strength=0.4)
    board.blend(stage.alpha * clip, stage.rgb, x, y)
    # Its own sill stands in front.
    if scene != "round":
        sill = Pen(*size).rect(4, height - 20, width - 8, 12).mask()
        board.lay(sill, 238, x, y, drop=(2, 6), soft=4)


def wall(stock):
    """The pasted board. Sheets overlap like courses, so no gap shows."""
    board = Board(*WALL, stock, wraps=True, seed=606)
    rng = board.rng
    board.lay(np.ones((WALL[1], WALL[0])), 198, strength=0)
    kinds = ("plain", "hand", "plain", "print", "pattern", "plain", "music",
             "folded", "squares", "plain", "hand", "folded")  # fmt: skip
    seams, number = [], 0
    for row in range(4):
        x = (row % 2) * 310
        for column in range(5):
            width = int(rng.integers(640, 780))
            height = int(rng.integers(540, 640))
            left = round(x + column * WALL[0] / 5 + rng.integers(-40, 40))
            top = round(row * WALL[1] / 4 + rng.integers(-34, 34))
            kind = kinds[(number * 5 + row) % len(kinds)]
            number += 1
            tilt = [(a + rng.uniform(-9, 9), b + rng.uniform(-9, 9))
                    for a, b in box(16, 16, width - 32, height - 32)]  # fmt: skip
            rough = rng.random() < 0.45
            outline = torn(tilt, rng, 7) if rough else tilt
            mask = Pen(width, height).polygon(outline).mask()
            tone = float(CARD[int(rng.integers(len(CARD)))])
            rows, columns = np.mgrid[:height, :width]
            face = np.full((height, width), tone)
            if kind == "folded":
                # Folded in four and opened again.
                across, down = columns // (width // 3), rows // (height // 2)
                face += np.where((across + down) % 2, 7, -7)
                for cut, span in ((columns % (width // 3), width // 3),
                                  (rows % (height // 2), height // 2)):  # fmt: skip
                    face -= 26 * np.exp(-cut / 3.0)
                    face += 14 * np.exp(-(span - cut) / 3.0)
            if rough:
                fiber = np.clip(mask - blur(mask, 5) ** 3, 0, 1)
                face += fiber * 34
            board.lay(mask, face, left, top, drop=(6, 10), soft=10, strength=0.5)
            marks = {"hand": handwriting, "print": print_, "pattern": pattern,
                     "music": music, "squares": squares}.get(kind)  # fmt: skip
            if marks:
                faint, strong = marks(width, height, rng)
                board.ink(
                    faint * mask, PENCIL + 14, left, top, strength=0.62, inked=0.3
                )
                board.ink(strong * mask, PENCIL - 18, left, top, strength=0.78)
            seams.append((left, top, width, height, kind))
    for index, (left, top, width, height, kind) in enumerate(seams):
        corner = left + 34, top + 34
        match index % 5:
            case 0:
                tape(board, *corner, 130, -0.75)
                tape(
                    board,
                    left + width * 0.6,
                    top + 20,
                    120,
                    1.5 + rng.uniform(-0.2, 0.2),
                )
            case 1:
                for step in range(3):
                    staple(
                        board, left + 90 + step * 170, top + 34, rng.uniform(-0.1, 0.1)
                    )
            case 2:
                stitches(board, left + 40, top + 32, width - 120)
            case 3:
                for step in range(2):
                    tab(board, left + 120 + step * 260, top - 10)
            case 4:
                stitches(board, left + 34, top + 50, height - 160, down=True)
                brad(board, left + width // 2, top + 44)
    for x, y, width, height in (
        (420, 300, 330, 210), (1500, 1180, 380, 190), (2560, 780, 300, 240),
        (860, 1700, 420, 170), (2240, 1820, 260, 160), (60, 1060, 260, 190),
    ):  # fmt: skip
        stripped(board, x, y, width, height)
    for x, y, width, height, scene in (
        (1080, 560, 250, 300, "arch"), (2050, 230, 260, 260, "round"),
        (330, 1380, 260, 310, "arch"), (2800, 1330, 250, 250, "round"),
        (2010, 1290, 230, 280, "arch"),
    ):  # fmt: skip
        window(board, x, y, width, height, scene)
    return board.image()


# --- The cut edges ---------------------------------------------------------


def edge_strip(stock, side):
    """One side's cut, its first row the exposed one, `STRIP` px large."""
    width, height = STRIP
    rng = np.random.default_rng({"top": 11, "side": 12, "bottom": 13}[side])
    board = Board(width, height, stock, wraps=True, seed=611)
    rows = np.repeat(np.arange(height)[:, None], width, axis=1).astype(float)
    columns = np.repeat(np.arange(width)[None], height, axis=0)
    noise = board_grain(board, height, width)

    def band(start, stop, tone):
        mask = np.clip(stop - rows, 0, 1) * np.clip(rows - start + 1, 0, 1)
        board.blend(mask, stock.dye(np.broadcast_to(tone, rows.shape)))

    def cast(line, strength, reach):
        """The stack's shadow on the face past `line`."""
        past = np.clip(rows - line, 0, None)
        board.blend(np.where(rows >= line, np.exp(-past / reach), 0) * strength,
                    stock.dye(np.full(rows.shape, 38.0)))  # fmt: skip

    if side == "top":
        # Runs of the stack lose a layer or two, torn off at a slant.
        depth = np.empty(width)
        at = 0
        while at < width:
            run = int(rng.integers(190, 560))
            depth[at : at + run] = rng.choice((46, 46, 46, 24))
            at += run
        depth[-80:] = depth[0]
        ease = np.hanning(27)
        depth = np.convolve(np.pad(depth, 13, mode="wrap"), ease / ease.sum(), "valid")
        depth += rng.uniform(-1.3, 1.3, width) * ((depth > 24.5) & (depth < 45.5))
        cast(depth, 0.5, 8)
        core = 136 + 26 * np.sin(columns * math.tau / 16)
        wave = 33 + 4.4 * np.sin(columns * math.tau / 16)
        core = np.where(np.abs(rows - wave) < 1.7, 226, core * 0.82)
        band(24, np.minimum(depth - 5, 41), core)
        band(
            np.where(depth > 30, depth - 5, 99),
            np.where(depth > 30, depth - 1, 0),
            222 + noise,
        )
        band(
            np.where(depth > 30, depth - 1, 99),
            np.where(depth > 30, depth + 1.5, 0),
            84,
        )
        band(15, 23, 204 + noise)
        band(22, 25, 92)
        board.ink(
            np.where((rows >= 15) & (rows < 18), 1.0, 0), 60, strength=0.35, inked=0
        )
        band(0, 12, TREAD + noise * 0.5)
        band(0, 2, 254)
        band(11.5, 15.5, CUT)
        at = 150
        while at < width - 160:
            kind = rng.integers(0, 4)
            if kind == 0:  # A tab folded down over the edge.
                wide = int(rng.integers(56, 92))
                card = Pen(wide + 8, 60).polygon(
                    [(4, 0), (wide + 4, 0), (wide + 4, 36), (wide - 8, 47), (16, 47), (4, 36)]
                )  # fmt: skip
                board.lay(card.mask(), 234, at, 0, drop=(2, 4), soft=3, strength=0.5)
                board.ink(
                    Pen(wide + 8, 60).rect(4, 11, wide, 2.5).mask(), 120, at, 0, inked=0
                )
            elif kind == 1:
                staple(board, at, 19, 0, 26)
                staple(board, at + 46, 19, 0, 26)
            elif kind == 2:
                stitches(board, at, 19, 150)
            else:
                strip = Pen(64, 60).rect(8, 0, 44, 52).mask()
                board.shadow(strip, at, 0, drop=(1, 2), soft=2, strength=0.3)
                board.lay(strip * 0.6, 238, at, 0, strength=0, lit=10, low=40)
            at += int(rng.integers(230, 520))
    elif side == "side":
        second = 18 + wander(width, rng, 130, 2.6)
        cast(second, 0.38, 8)
        band(8, second, 198 + noise)
        band(second - 2.5, second, 104)
        band(0, 7, 232 + noise)
        band(6.5, 9.5, CUT + 10)
    else:
        # The underside is torn, and in its own shade.
        tear = 17 + wander(width, rng, 60, 5) + rng.uniform(-1.1, 1.1, width)
        cast(tear, 0.3, 7)
        band(0, tear, 168 + noise + np.clip(rows - tear + 5, 0, 5) * 12)
        band(0, 3.5, CUT)
    return board.image()


# --- What stands on the floors and hangs under them ------------------------


def blade(x, y, height, lean, width):
    """A blade of paper grass, cut in one curve to its tip."""
    left, right = [], []
    for t in np.linspace(0, 1, 12):
        middle = x + lean * t * t
        half = width / 2 * (1 - t) ** 0.8
        left.append((middle - half, y - height * t))
        right.append((middle + half, y - height * t))
    return [*left, *right[::-1]]


CELL = 128
SOFT = {"drop": (2, 4), "soft": 3, "strength": 0.42, "lit": 18, "low": 34}


def tuft(board, rng, count, tall, x=64.0, spread=34):
    for index in range(count):
        at = x + (index / max(1, count - 1) - 0.5) * 2 * spread
        mask = board.pen().polygon(
            blade(at, 130, tall * rng.uniform(0.55, 1), rng.uniform(-20, 20), 13)
        )
        board.lay(mask.mask(), rng.choice((164, 178, 190)), **SOFT)


def bloom(board, x, y, reach, petals, tone=200, inked=0.0):
    for petal in range(petals):
        angle = petal * math.tau / petals + 0.3
        c, s = math.cos(angle), math.sin(angle)
        shape = [
            (x + reach * (a * c - b * s), y + reach * (a * s + b * c))
            for a, b in ((0, 0), (0.5, -0.3), (1, 0), (0.5, 0.3))
        ]
        shade = tone if petal % 2 else tone - 20
        board.lay(board.pen().polygon(shape).mask(), shade, inked=inked, **SOFT)
    board.lay(board.pen().ellipse(x, y, reach * 0.24).mask(), 150, **SOFT)


def stem(board, x, y, top, tone=158):
    board.lay(board.pen().line([(x, y), top], 3.6).mask(), tone, **SOFT)


def standing(stock):
    """Small cut-outs, never as tall as a body and never black or white."""
    cells = []
    for number in range(14):
        board = Board(CELL, CELL, stock, seed=700 + number)
        rng = board.rng
        match number:
            case 0 | 1 | 2 | 3:
                tuft(board, rng, 5 + number, 42 + number * 8, spread=28 + number * 5)
            case 4 | 5:
                tuft(board, rng, 4, 34, 60, 26)
                for x, top in ((46, 64), (80, 46 + (number - 4) * 16)):
                    stem(board, x, 128, (x + 4, top))
                    bloom(board, x + 4, top, 19, 6, inked=float(x > 60))
            case 6:
                stem(board, 64, 128, (60, 48))
                for side, y in ((-1, 96), (1, 80), (-1, 66)):
                    leaf = [(62, y), (62 + side * 18, y - 16), (62 + side * 34, y - 12),
                            (62 + side * 18, y - 2)]  # fmt: skip
                    board.lay(board.pen().polygon(leaf).mask(), 178 + side * 10, **SOFT)
                bloom(board, 60, 46, 17, 5, 204)
            case 7 | 8:  # A bush of scalloped rounds, one behind another.
                for x, y, reach, tone in ((40, 112, 26, 152), (86, 114, 24, 160),
                                          (64, 118, 30, 182)):  # fmt: skip
                    scallop = [
                        (x + (reach + 3 * math.cos(a * 9)) * math.cos(a),
                         y + (reach + 3 * math.cos(a * 9)) * math.sin(a))
                        for a in np.linspace(0, math.tau, 90)
                    ]  # fmt: skip
                    board.lay(
                        board.pen().polygon(scallop).mask(), tone + number * 2, **SOFT
                    )
            case 9:  # A strip of picket fence, folded from one card.
                for rail in (92, 112):
                    board.lay(board.pen().rect(6, rail, 116, 7).mask(), 160, **SOFT)
                for x in range(12, 112, 22):
                    top = 76 + rng.uniform(-4, 4)
                    post = [
                        (x, 128),
                        (x, top),
                        (x + 6, top - 9),
                        (x + 12, top),
                        (x + 12, 128),
                    ]
                    board.lay(board.pen().polygon(post).mask(), 190, **SOFT)
            case 10:  # A pinwheel on its stick.
                stem(board, 64, 128, (64, 58), 146)
                for turn in range(4):
                    a = turn * math.tau / 4 + 0.25
                    u, v = (math.cos(a), math.sin(a)), (-math.sin(a), math.cos(a))
                    sail = [(64, 56), (64 + 27 * u[0], 56 + 27 * u[1]),
                            (64 + 20 * (u[0] + v[0]), 56 + 20 * (u[1] + v[1]))]  # fmt: skip
                    board.lay(board.pen().polygon(sail).mask(), 200 - 18 * (turn % 2),
                              inked=float(turn % 2), **SOFT)  # fmt: skip
                board.lay(board.pen().ellipse(64, 56, 4).mask(), 130, **SOFT)
            case 11:  # Cards left in a pile.
                for level in range(5):
                    x = 28 + rng.uniform(-7, 7)
                    card = box(x, 120 - level * 7, 70, 6)
                    board.lay(board.pen().polygon(card).mask(), 160 + level * 9, **SOFT)
            case 12:  # Reels of a torn strip, standing on edge.
                for x, reach in ((48, 20), (82, 14)):
                    for ring, tone in ((1, 190), (0.72, 150), (0.5, 186), (0.24, 128)):
                        mask = board.pen().ellipse(x, 126 - reach, reach * ring).mask()
                        board.lay(mask, tone, **SOFT)
            case _:  # Toadstools, their caps pleated.
                for x, top, reach in ((50, 84, 25), (84, 100, 17)):
                    board.lay(board.pen().rect(x - 4, top, 8, 46).mask(), 190, **SOFT)
                    cap = arch(x - reach, top + 5, 2 * reach, reach * 1.15)
                    xs = np.mgrid[:CELL, :CELL][1]
                    pleat = 176 + 12 * np.sign(np.sin((xs - x) * 0.55))
                    board.lay(board.pen().polygon(cap).mask(), pleat, **SOFT)
        cells.append(board.image())
    return row(cells)


def row(cells):
    """Cells side by side, kept clear of each other at their sides."""
    width, height = cells[0].size
    out = Image.new("RGBA", (width * len(cells), height))
    for number, cell in enumerate(cells):
        pixels = np.array(cell)
        pixels[:, [0, -1]] = 0
        out.paste(Image.fromarray(pixels), (number * width, 0))
    return out


def string(board, x, length, tone=96):
    board.ink(board.pen().line([(x, 0), (x, length)], 1.8).mask(), tone, inked=0)


def hanging(stock):
    """Strings, chains and torn strips, hung from the underside."""
    cells = []
    for number in range(12):
        board = Board(CELL, 2 * CELL, stock, seed=760 + number)
        rng = board.rng
        match number:
            case 0 | 1:  # A chain of paper links, face on and edge on by turns.
                links = 7 - number * 2
                for link in range(links):
                    y = 12 + link * 20
                    across = 12 if link % 2 == 0 else 4.5
                    ring = board.pen().ellipse(64, y, across, 14)
                    if link % 2 == 0:
                        ring.ellipse(64, y, across - 5, 9, fill=0)
                    board.lay(ring.mask(), 196 if link % 2 else 172,
                              inked=float(link % 4 == 2), **SOFT)  # fmt: skip
            case 2 | 3 | 4:  # Torn strips.
                for strip in range(2 + number % 3):
                    x, wide = 24 + strip * 26 + rng.uniform(-5, 5), rng.uniform(12, 21)
                    long = rng.uniform(40, 120)
                    sway = rng.uniform(-8, 8)
                    shape = [(x, -4), (x + wide, -4), (x + wide + sway, long),
                             (x + wide / 2 + sway, long - 14), (x + sway, long + 8)]  # fmt: skip
                    mask = board.pen().polygon(torn(shape, rng, 2.4, 4)).mask()
                    board.lay(mask, rng.choice((160, 176, 192)), **SOFT)
            case 5 | 6:  # Rounds and stars down a string.
                string(board, 64, 150 + 20 * (number - 5))
                for step in range(4):
                    y = 34 + step * 36
                    if (step + number) % 2:
                        mask = board.pen().ellipse(64, y, 12).mask()
                    else:
                        star = [
                            (64 + r * math.sin(a), y - r * math.cos(a))
                            for a, r in zip(
                                np.arange(10) * math.tau / 10, (15, 6.5) * 5
                            )
                        ]
                        mask = board.pen().polygon(star).mask()
                    board.lay(
                        mask, 190 - 10 * (step % 2), inked=float(step == 1), **SOFT
                    )
            case 7:  # A swag of bunting.
                swag = [
                    (x, 8 + 26 * math.sin((x - 4) / 120 * math.pi))
                    for x in range(4, 125, 6)
                ]
                for flag in range(5):
                    x = 12 + flag * 22
                    y = 8 + 26 * math.sin((x + 5) / 120 * math.pi)
                    mask = (
                        board.pen()
                        .polygon([(x, y), (x + 18, y), (x + 9, y + 25)])
                        .mask()
                    )
                    board.lay(
                        mask, 196 - 22 * (flag % 2), inked=float(flag % 2), **SOFT
                    )
                board.ink(board.pen().line(swag, 2).mask(), 96, inked=0)
            case 8:  # A cut snowflake.
                string(board, 64, 70)
                flake = board.pen().ellipse(64, 92, 27)
                for arm in range(6):
                    a = arm * math.tau / 6
                    for reach, size in ((10, 3.2), (19, 4.6)):
                        flake.ellipse(
                            64 + reach * math.cos(a),
                            92 + reach * math.sin(a),
                            size,
                            fill=0,
                        )
                    a += math.tau / 12
                    flake.ellipse(
                        64 + 27 * math.cos(a), 92 + 27 * math.sin(a), 5.4, fill=0
                    )
                board.lay(flake.mask(), 190, **SOFT)
            case 9:  # A curled ribbon.
                for turn in range(5):
                    y = turn * 24
                    for half, tone in ((0, 188), (1, 148)):
                        a, b = (48, 78) if half == 0 else (78, 48)
                        top = y + half * 12 - 4
                        shape = [(a, top), (b, top + 12), (b, top + 22), (a, top + 10)]
                        board.lay(board.pen().polygon(shape).mask(), tone, **SOFT)
            case 10:  # A pleated tassel.
                string(board, 64, 40)
                for strip in range(7):
                    x = 64 + (strip - 3) * 5
                    shape = [(64 + (strip - 3) * 2, 40), (68 + (strip - 3) * 2, 40),
                             (x + 4 + (strip - 3), 92), (x - 2 + (strip - 3), 92)]  # fmt: skip
                    board.lay(
                        board.pen().polygon(shape).mask(),
                        188 - 24 * (strip % 2),
                        **SOFT,
                    )
                board.lay(
                    board.pen().rect(55, 36, 18, 10).mask(), 160, inked=1.0, **SOFT
                )
            case _:  # Sprigs of cut leaves.
                for x, long in ((44, 84), (80, 118)):
                    stem(board, x, -2, (x, long))
                    for leaf in range(long // 17):
                        side = 1 if leaf % 2 else -1
                        y = 14 + leaf * 17
                        shape = [(x, y), (x + side * 11, y - 3), (x + side * 21, y + 9),
                                 (x + side * 8, y + 9)]  # fmt: skip
                        board.lay(
                            board.pen().polygon(shape).mask(), 178 + 10 * side, **SOFT
                        )
        # Nothing outside what hangs: the root is on the first row.
        cells.append(board.image())
    return row(cells)


# --- Fittings ----------------------------------------------------------------


def lamp_bar(stock):
    """The tube light: a long pleated shade slung from two paper straps."""
    width, height = 192, 64
    board = Board(width, height, stock, seed=801)
    xs = np.mgrid[:height, :width][1]
    for x in (34, 150):
        board.lay(board.pen().rect(x, -2, 10, 22).mask(), 190, **SOFT)
    shade = [(10, 18), (182, 18), (174, 44), (18, 44)]
    mask = board.pen().polygon(shade).mask()
    pleats = 216 + 26 * np.sign(np.sin(xs * math.tau / 12)) * 0.7
    board.lay(mask, pleats, drop=(0, 4), soft=4, strength=0.5, lit=10, low=40)
    board.lay(board.pen().rect(6, 14, 180, 7).mask(), 126, **SOFT)
    board.lay(board.pen().rect(14, 41, 164, 6).mask(), 142, **SOFT)
    board.ink(board.pen().rect(24, 46, 144, 5).mask(), 252, inked=0)
    return board.image()


def lantern(stock):
    """The caged lamp: a paper lantern on its string."""
    width, height = 128, 256
    board = Board(width, height, stock, seed=802)
    string(board, 64, 108)
    ys, xs = np.mgrid[:height, :width]
    globe = [
        (64 + (40 + 2.5 * math.cos(a * 22)) * math.cos(a), 158 + 46 * math.sin(a))
        for a in np.linspace(0, math.tau, 180)
    ]
    ribs = 222 + 20 * np.sign(np.sin(ys * math.tau / 13)) * 0.7
    ribs = ribs - np.abs(xs - 60) * 0.7
    board.lay(board.pen().polygon(globe).mask(), ribs, drop=(2, 5), soft=5, low=40)
    for y in (110, 200):
        board.lay(board.pen().rect(46, y, 36, 8).mask(), 120, **SOFT)
    return board.image()


def rosette(stock):
    """The vent's fan: a pinned rosette of folded card, four turns of it."""
    size, cells = 256, []
    ys, xs = np.mgrid[:size, :size]
    angle = np.arctan2(ys - 128, xs - 128)
    distance = np.hypot(xs - 128, ys - 128)
    for frame in range(4):
        board = Board(size, size, stock, seed=810)
        turn = frame * math.tau / 56
        back = board.pen().ellipse(128, 128, 112).mask()
        board.lay(back, 186, drop=(4, 8), soft=8, strength=0.55)
        share = ((angle - turn) / (math.tau / 14)) % 1
        for reach, light, dark in ((104, 226, 164), (62, 238, 184)):
            pleated = (
                np.where(share < 0.5, light, dark) - 8 * np.abs(share % 0.5 - 0.25) * 4
            )
            edge = reach + 5 * np.cos((angle - turn) * 14)
            mask = np.clip(edge - distance, 0, 1)
            board.lay(mask, pleated, drop=(3, 6), soft=6, strength=0.5, low=44)
        board.lay(np.clip(17 - distance, 0, 1), 206, drop=(2, 4), soft=3, inked=1.0)
        cells.append(board.image())
    return row(cells)


def facade(face):
    """A building's outside: the same board, in the shade of the box."""
    small = face.convert("RGB").resize((1152, 768), Image.Resampling.LANCZOS)
    pixels = 172 + (np.asarray(small, float) - 212) * 0.8
    return Image.fromarray(np.clip(pixels, 70, 206).astype(np.uint8)).convert("RGBA")


def indexed(image, stock):
    """The wall in a short palette, a third of the weight: the card's tones in
    even steps from shade to light, and its ink, full and thinned."""
    tones = [(tone, 0.0) for tone in range(38, 254, 5)]
    tones += [(tone, inked) for inked in (0.35, 0.7, 1.0) for tone in range(90, 226, 9)]
    colours = np.array([stock.dye(np.array([tone]), inked)[0] for tone, inked in tones])
    palette = Image.new("P", (1, 1))
    palette.putpalette(colours.round().astype(np.uint8).tobytes())
    return image.convert("RGB").quantize(palette=palette, dither=Image.Dither.NONE)


def export(output, stock):
    """Writes the surfaces and the fittings under an asset root."""
    output = Path(output)
    textures, props = output / "surfaces/textures/paper", output / "props/paper"
    textures.mkdir(parents=True, exist_ok=True)
    (props / "crossings").mkdir(parents=True, exist_ok=True)
    face = wall(stock)
    indexed(face, stock).save(textures / "wall.png", optimize=True)
    for side in ("top", "side", "bottom"):
        edge_strip(stock, side).save(textures / f"edge_{side}.png", optimize=True)
    standing(stock).save(textures / "standing.png", optimize=True)
    hanging(stock).save(textures / "hanging.png", optimize=True)
    lamp_bar(stock).save(props / "lamp_bar.png", optimize=True)
    lantern(stock).save(props / "lantern.png", optimize=True)
    for name in ("fan", "framed_fan"):
        rosette(stock).save(props / f"{name}.png", optimize=True)
    facade(face).save(props / "facade.png", optimize=True)
