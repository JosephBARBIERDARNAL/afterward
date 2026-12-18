"""Chapter 6's backdrop: the stage of a pop-up book, seen from the front.

The light falls on the front of the box, so every sheet behind the platforms
stands in mid grey and throws a deep shadow on the next: the sky is a tunnel of
torn sheets, a pop-up castle and a paper moon on its string stand in it, and
the approved layers of trees, hills and hanging shapes (`sources/`) pass in
front.

A stagehand we never see reels the moon across the sky, hand over hand: a
quick tug, a short slide, then the moon swinging on its string and settling
while the next hand takes hold. Its frames carry it one pull on and the game
moves its layer on a pull each time (`stride_px`), four pulls to a loop of
frames (`cycles`), the last of which snags: the moon jerks, spins a half turn
on its string to show its blank card back, and turns back. It crosses the
tiles one way, so its layer is never reflected. The castle's pennants flick
on their paper hinges at every pull, as if the box were nudged. The ground stays the lighter part, since the near-black bodies stand
against it; the canopy overhead is the darkest, so it is never taken for a
ceiling.
"""

from __future__ import annotations

import math
from pathlib import Path

import numpy as np
from PIL import Image

from art.paper.cut import SOURCES, Board, blur, torn, wander
from art.pixels import save_preview

SIZE = (1672, 941)
# The middle of the sky's opening, which the castle stands in.
HEART = (980, 470)
# The moon: where it hangs at first, where the hand reeling its string is
# (above the box), and how big it is.
MOON = (HEART[0] - 330, 232)
REEL = -60
RADIUS = 84
# Its pulls: how far one carries it, how long one takes, how many to a loop of
# frames, the last snagging, and the frames a second and to a row.
PULL = 30
PULL_S = 2.5
PULLS = 4
FPS = 8
COLUMNS = 10
# The towers flying pennants: their left, width and top, from the castle's
# middle.
FLAGGED = ((-52, 104, 238), (-292, 98, 452))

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
            # Its pennant is on a layer of its own (`waving`).
            pole = [(tip[0], tip[1] + 6), (tip[0], tip[1] - 46)]
            board.ink(board.pen().line(pole, 3).mask(), 92, inked=0)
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
    """The landmark: a castle standing up out of an open book."""
    width, height = SIZE
    board = Board(width, height, stock, seed=910)
    x, foot = HEART[0], 780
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


def oval(centre, across, down, turn, steps=96):
    """An ellipse's outline about `centre`, its axes turned `turn` radians."""
    cos, sin = math.cos(turn), math.sin(turn)
    return [
        (centre[0] + across * math.cos(a) * cos + down * math.sin(a) * sin,
         centre[1] - across * math.cos(a) * sin + down * math.sin(a) * cos)
        for a in np.linspace(0, math.tau, steps, endpoint=False)
    ]  # fmt: skip


def eased(part):
    """0 to 1, fast at first and slowing to a stop."""
    part = min(max(part, 0.0), 1.0)
    return 1 - (1 - part) ** 2


def smooth(part):
    part = min(max(part, 0.0), 1.0)
    return part * part * (3 - 2 * part)


def reeled_by(time, snag):
    """How far into its pull the hand has reeled the string `time` s in, and
    how far the moon has turned on it, in radians: a quick tug and a short
    slide; or a jerk, a catch while the moon spins round, and the rest."""
    if not snag:
        return PULL * (0.65 * eased(time / 0.2) + 0.35 * eased((time - 0.2) / 0.6)), 0
    reeled = PULL * (0.4 * eased(time / 0.12) + 0.6 * smooth((time - 0.9) / 0.7))
    spun = math.pi * (smooth((time - 0.15) / 0.55) - smooth((time - 1.1) / 0.65))
    return reeled, spun


def pulls():
    """Every frame's reel, the moon's swing on its string and its spin, the
    string's swing simulated as a damped pendulum hung from the moving reel,
    three loops on so the last starts as it ends."""
    step = 1 / 480
    per_pull = round(PULL_S / step)
    reel = []
    for _ in range(3):
        for pull in range(PULLS):
            reel += [
                pull * PULL + reeled_by(index * step, pull == PULLS - 1)[0]
                for index in range(per_pull)
            ]
    reel = np.array(reel) + np.repeat(np.arange(3) * PULLS * PULL, PULLS * per_pull)
    pushed = np.gradient(np.gradient(reel, step), step)
    length, pace, damping = MOON[1] - REEL, math.tau / 1.3, 0.28
    swing, speed, swings = 0.0, 0.0, []
    for push in pushed:
        speed += step * (
            -pace * pace * math.sin(swing)
            - push / length * math.cos(swing)
            - 2 * damping * pace * speed
        )
        swing += step * speed
        swings.append(swing)
    last = 2 * PULLS * per_pull
    out = []
    for frame in range(PULLS * round(PULL_S * FPS)):
        time = frame / FPS
        pull, into = divmod(time, PULL_S)
        reeled, spun = reeled_by(into, pull == PULLS - 1)
        out.append((reeled, swings[last + round(time / step)], spun))
    return out


def hung(board, reel, swing, spun, at):
    """The moon on its string from the reel at `reel` across, swung `swing`
    off plumb and turned `spun` about the string. `at` is where its grain is
    taken from as it hangs at rest."""
    length = MOON[1] - REEL
    down = (math.sin(swing), math.cos(swing))
    centre = (reel + length * down[0], REEL + length * down[1])
    tie = (centre[0] - (RADIUS - 14) * down[0], centre[1] - (RADIUS - 14) * down[1])
    board.ink(board.pen().line([(reel, REEL), tie], 2.4).mask(), 84, inked=0)
    facing = math.cos(spun)
    # Edge on it is still a card's thickness.
    wide = max(abs(facing), 0.03)
    disc = board.pen().polygon(oval(centre, RADIUS * wide, RADIUS, swing)).mask()
    # Turned from the light it darkens; its back is plain card.
    tone = (174 if facing > 0 else 160) - 34 * (1 - abs(facing))
    grain = (at[0] - round(centre[1]), at[1] - round(centre[0]))
    cast = {"drop": (14, 20), "soft": 14, "strength": 0.6}
    board.lay(disc, tone, **{**LAID, **cast}, at=grain)
    if facing < 0.05:
        return
    for dx, dy, reach in ((-28, -22, 19), (26, 14, 25), (-18, 38, 12), (34, -40, 10)):
        spot = (
            centre[0] + dx * facing * down[1] + dy * down[0],
            centre[1] - dx * facing * down[0] + dy * down[1],
        )
        hole = board.pen().polygon(oval(spot, reach * facing, reach, swing)).mask()
        board.ink(hole, 148 - 34 * (1 - facing), inked=0)
        lit = board.pen().polygon(
            oval((spot[0] + 4, spot[1] + 6), reach * facing, reach, swing)
        )
        board.ink(
            hole * np.clip(blur(1 - lit.mask(), 4), 0, 1), 84, strength=0.55, inked=0
        )


def gridded(frames, origin):
    """`frames` (RGBA arrays drawn at `origin` of the tile) cut to the box all
    of them cover, with two pixels of air, and laid `COLUMNS` to a row.
    Returns the grid, that box on the tile and how many frames there are."""
    drawn = np.any([frame[..., 3] > 0 for frame in frames], axis=0)
    rows, columns = np.nonzero(drawn.any(axis=1))[0], np.nonzero(drawn.any(axis=0))[0]
    left, top = max(0, int(columns.min()) - 2), max(0, int(rows.min()) - 2)
    right = min(drawn.shape[1], int(columns.max()) + 3)
    bottom = min(drawn.shape[0], int(rows.max()) + 3)
    width, height = right - left, bottom - top
    grid = np.zeros((height * -(-len(frames) // COLUMNS), width * COLUMNS, 4), np.uint8)
    for index, frame in enumerate(frames):
        row, column = divmod(index, COLUMNS)
        grid[
            row * height : (row + 1) * height, column * width : (column + 1) * width
        ] = frame[top:bottom, left:right]
    return grid, (origin[0] + left, origin[1] + top, width, height), len(frames)


def reeled(stock):
    """The moon's frames, each drawn on a board of its own just round it, the
    same sheets laid in the same order so their grain stays where it is."""
    left = MOON[0] - RADIUS - 90
    frames = []
    for reel, swing, spun in pulls():
        board = Board(2 * (RADIUS + 90) + PULL, MOON[1] + RADIUS + 90, stock, seed=920)
        hung(board, MOON[0] - left + reel, swing, spun, (600, 400))
        frames.append(np.asarray(board.image()))
    return gridded(frames, (left, 0))


def flick(time):
    """How far a pennant has swung on its hinge `time` s into a pull."""
    return 1.6 * math.exp(-time / 0.4) * math.sin(math.tau * time / 0.55)


def waving(stock):
    """The pennants on the castle's flagged towers, swung on their hinges by
    each pull: drawn narrower as they swing, darker turned from the light."""
    frames = []
    for frame in range(round(PULL_S * FPS)):
        board = Board(*SIZE, stock, seed=930)
        swung = flick(frame / FPS)
        for number, (dx, width, top) in enumerate(FLAGGED):
            tip = (HEART[0] + dx + width / 2, top - 22 - width * 1.35)
            reach = 44 * max(math.cos(swung), 0.05)
            banner = [
                (tip[0], tip[1] - 46),
                (tip[0] + reach, tip[1] - 34),
                (tip[0], tip[1] - 20),
            ]
            tone = 150 - 40 * max(math.sin(swung), 0) + 12 * max(-math.sin(swung), 0)
            mask = board.pen().polygon(banner).mask()
            board.lay(mask, tone, inked=1.0, **LAID, at=(40 * number, 90))
        frames.append(np.asarray(board.image()))
    return gridded(frames, (0, 0))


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
    """Every plane from the back, the order they are stacked in: an image, or
    a grid of frames and the box on the tile they play over."""
    yield sky(stock).image()
    yield castle(stock).image()
    yield waving(stock)
    yield reeled(stock)
    for name in PLANES:
        yield plane(stock, name).image()


def export(output, stock):
    output = Path(output)
    output.mkdir(parents=True, exist_ok=True)
    preview = Image.new("RGBA", SIZE)
    for number, layer in enumerate(layers(stock), start=1):
        if isinstance(layer, tuple):
            grid, (left, top, width, height), frames = layer
            layer = Image.fromarray(grid)
            print(
                f"layer-{number}: frames {frames}, fps {FPS}, columns {COLUMNS}, "
                f"region_px {{ x: {left}, y: {top}, width: {width}, height: {height} }}"
            )
            first = Image.new("RGBA", SIZE)
            first.alpha_composite(layer.crop((0, 0, width, height)), (left, top))
            layer.save(output / f"layer-{number}.png", optimize=True)
            preview.alpha_composite(first)
            continue
        layer.save(output / f"layer-{number}.png", optimize=True)
        preview.alpha_composite(layer)
    save_preview(preview, f"backdrop-{Path(output).name}")
