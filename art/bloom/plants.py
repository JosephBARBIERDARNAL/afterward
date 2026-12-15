"""What stands on the Bloom's floors and hangs under them, as it wakes.

Each sheet has a row per plant and a column per stage: the first column is the
dead plant, the last the living one, and the columns between are what the game
plays as the ground under it wakes (`bloom.growth_s` of the chapter): the sap
greens the dead stalk, it straightens and rises, leaves unfurl, the bud swells
and opens. A dry root becomes a spray of wisteria the same way.

Flowers keep to the shrine garden's soft whites, lilacs and pale pinks, with
no strong red or orange and nothing that glows, so none reads as a shot or a
pickup; they stay small and stand behind every body.
"""

from __future__ import annotations

import math
import random
from pathlib import Path

import numpy as np
from PIL import Image, ImageColor

STAGES = 6
STAND = (24, 32)
HANG = (16, 48)
PETAL = (5, 5)

INK = "#231F24"
DRY = ("#4E4849", "#7A716C", "#A1978F")  # dead stalks, dark to light
DRY_COOL = ("#4A4B52", "#71727A", "#9A9BA2")
STEM = ("#2F5A34", "#4C8040", "#79A955")
LEAF = ("#2E5A33", "#4E8743", "#7DB35A", "#A8CF6E")
SAP = ("#3F4D36", "#5A6E47", "#7A8C5E")
STONE = ("#4F5057", "#77787F", "#9A9BA2", "#BDBEC2")
MOSS = ("#4A6B30", "#6B9440", "#97BD5A")
WHITE = ("#9C93A8", "#D9D2DE", "#F6F1EE")
LILAC = ("#5E4C86", "#8C76B8", "#B9A6DD", "#DCCFEF")
PINK = ("#9A5C78", "#CC8CA4", "#ECB9C8", "#F8DDE3")
CREAM = ("#8F7C4A", "#CDB76A", "#EADB97")
WISTERIA = ("#4C3E78", "#6F5CA6", "#9A86CD", "#C4B5E6", "#E6DDF4")
WISTERIA_WHITE = ("#9A6F88", "#C99AB2", "#E8C2D2", "#F7E3EA")
PAPER = ("#8D8A8E", "#C4C1C2", "#F1EEE8")
ROPE = ("#4F463A", "#7E6E52", "#A89770")
ROPE_DRY = ("#4A4545", "#6E6866", "#8F8986")


class Cell:
    """One frame, `size` pixels, drawn from its foot (standing) or its top
    (hanging)."""

    def __init__(self, size):
        self.width, self.height = size
        self.rgba = np.zeros((self.height, self.width, 4), dtype=np.uint8)

    def dot(self, x, y, colour):
        x, y = int(round(x)), int(round(y))
        if 0 <= x < self.width and 0 <= y < self.height:
            self.rgba[y, x] = (*ImageColor.getrgb(colour)[:3], 255)

    def line(self, points, colour):
        for (x0, y0), (x1, y1) in zip(points, points[1:]):
            steps = max(abs(round(x1) - round(x0)), abs(round(y1) - round(y0)), 1)
            for step in range(steps + 1):
                t = step / steps
                self.dot(x0 + (x1 - x0) * t, y0 + (y1 - y0) * t, colour)

    def outline(self, colour=INK):
        """A dark pixel round what is drawn, so it reads on any ground."""
        solid = self.rgba[..., 3] > 0
        ring = np.zeros_like(solid)
        ring[1:] |= solid[:-1]
        ring[:-1] |= solid[1:]
        ring[:, 1:] |= solid[:, :-1]
        ring[:, :-1] |= solid[:, 1:]
        ring &= ~solid
        self.rgba[ring] = (*ImageColor.getrgb(colour)[:3], 200)


def curve(x, y, length, lean, bend, steps=None):
    """Points up a stalk from (x, y): `lean` its slope, `bend` how much it
    curls over at the top."""
    steps = steps or max(2, int(length))
    points = []
    for step in range(steps + 1):
        t = step / steps
        points.append((x + lean * t * length + bend * t * t * length, y - t * length))
    return points


def blossom(cell, x, y, radius, tones, opened):
    """A flower seen from the side and above: petals round a heart, as open
    as `opened` (0 a closed bud, 1 open)."""
    if opened <= 0.05:
        cell.dot(x, y, tones[1])
        cell.dot(x, y - 1, tones[2])
        return
    r = max(1, round(radius * opened))
    for angle in range(0, 360, 30):
        a = math.radians(angle)
        for step in range(1, r + 1):
            px, py = x + math.cos(a) * step, y + math.sin(a) * step * 0.75
            cell.dot(px, py, tones[2] if step < r else tones[1])
    cell.dot(x, y - r * 0.75, tones[3] if len(tones) > 3 else tones[2])
    cell.dot(x, y, CREAM[2] if tones is not CREAM else CREAM[0])


def leaf(cell, x, y, length, way, tones=LEAF):
    """A leaf from (x, y) out to one side, `way` -1 or 1, rising."""
    for step in range(length):
        cell.dot(x + way * step, y - step // 2, tones[1 + (step == length - 1)])
        if 0 < step < length - 1:
            cell.dot(x + way * step, y - step // 2 + 1, tones[0])


def dry_leaf(cell, x, y, length, way, tones=DRY):
    for step in range(length):
        cell.dot(x + way * step, y + step // 2, tones[1 if step < length - 1 else 0])


def standing(kind, stage, seed):
    """One plant at one stage; stage 0 is dead, `STAGES - 1` alive."""
    rng = random.Random(seed)
    cell = Cell(STAND)
    foot_x, foot_y = STAND[0] // 2, STAND[1] - 1
    grow = (stage - 1) / (STAGES - 2) if stage else 0.0  # 0 .. 1 over stages 1..5
    rise = min(1.0, 0.45 + grow * 0.8)
    open_ = max(0.0, (grow - 0.5) * 2)
    dead = stage == 0
    sap = stage == 1
    stalk = DRY if dead else SAP if sap else STEM
    if kind in ("lily", "cosmos", "patrinia", "bellflower"):
        tall = {"lily": 22, "cosmos": 19, "patrinia": 24, "bellflower": 16}[kind]
        tall += rng.randrange(-2, 3)
        if dead or sap:
            # Bowed over, snapped near the top, a dry head hanging.
            points = curve(foot_x, foot_y, tall * 0.85, rng.uniform(-0.15, 0.15), 0.45)
            cell.line(points, stalk[1])
            hx, hy = points[-1]
            cell.dot(hx, hy + 1, stalk[0])
            cell.dot(hx + 1, hy + 1, stalk[0])
            cell.dot(hx, hy + 2, stalk[2] if dead else stalk[1])
            dry_leaf(cell, foot_x, foot_y - 5, 4, -1, stalk)
            dry_leaf(cell, foot_x, foot_y - 9, 3, 1, stalk)
        else:
            points = curve(foot_x, foot_y, tall * rise, rng.uniform(-0.12, 0.12), 0.05)
            cell.line(points, STEM[1])
            for index, (px, py) in enumerate(points[2:-3:4]):
                leaf(cell, px, py, 3 + (grow > 0.5), (-1) ** index)
            hx, hy = points[-1]
            tones = {
                "lily": WHITE,
                "cosmos": PINK,
                "patrinia": CREAM,
                "bellflower": LILAC,
            }[kind]
            if kind == "patrinia":
                for dx in range(-3, 4):
                    if open_ > 0 or abs(dx) < 2:
                        cell.dot(hx + dx, hy - (abs(dx) < 2), tones[1 + (dx % 2 == 0)])
                cell.dot(hx, hy + 1, STEM[0])
            elif kind == "cosmos":
                blossom(cell, hx, hy, 3, tones, open_)
                if grow > 0.6:
                    sx, sy = points[len(points) // 2]
                    cell.line([(sx, sy), (sx + 4, sy - 5)], STEM[1])
                    blossom(cell, sx + 4, sy - 6, 2, tones, open_ * 0.8)
            elif kind == "lily":
                # A trumpet leaning out.
                if open_ <= 0.05:
                    cell.dot(hx, hy, STEM[2])
                    cell.dot(hx + 1, hy - 1, tones[1])
                else:
                    length = max(2, round(5 * open_))
                    for step in range(length):
                        spread = step // 2
                        for dy in range(-spread, spread + 1):
                            cell.dot(hx + step, hy + dy, tones[2 if dy <= 0 else 1])
                    cell.dot(hx + length, hy - length // 2, tones[2])
                    cell.dot(hx + length, hy + length // 2, tones[1])
            else:
                blossom(cell, hx, hy + 1, 2, tones, open_)
                if open_ > 0:
                    cell.dot(hx, hy + 3, tones[0])
    elif kind == "iris":
        blades = 5
        for blade in range(blades):
            lean = (blade - 2) * 0.18 + rng.uniform(-0.05, 0.05)
            tall = (12 + rng.randrange(5)) * (rise if not dead else 0.6)
            bend = 0.5 if dead else 0.04
            points = curve(
                foot_x + blade - 2, foot_y, tall, lean, bend * (1 if blade > 2 else -1)
            )
            cell.line(points, (DRY if dead else SAP if sap else LEAF)[1 + (blade % 2)])
        if not dead and not sap:
            hx, hy = foot_x + 1, foot_y - round(18 * rise)
            cell.line([(foot_x, foot_y), (hx, hy)], STEM[1])
            if open_ > 0:
                for dx, dy in (
                    (-2, 0),
                    (-1, -1),
                    (0, -2),
                    (1, -1),
                    (2, 0),
                    (-1, 1),
                    (1, 1),
                ):
                    cell.dot(hx + dx * open_, hy + dy * open_, LILAC[1 + (dy < 0)])
                cell.dot(hx, hy, CREAM[2])
            else:
                cell.dot(hx, hy, LILAC[0])
                cell.dot(hx, hy - 1, LILAC[1])
    elif kind == "grass":
        for blade in range(9):
            lean = rng.uniform(-0.5, 0.5)
            tall = rng.randrange(6, 12) * (rise if not dead else 0.55)
            bend = rng.uniform(0.1, 0.5) * (1 if lean > 0 else -1) * (2 if dead else 1)
            points = curve(foot_x + rng.randrange(-3, 4), foot_y, tall, lean, bend)
            tone = (DRY_COOL if dead else SAP if sap else LEAF)[1 + (blade % 3 == 0)]
            cell.line(points, tone)
    elif kind == "fern":
        if dead or sap:
            # A frond curled in on itself.
            tones = DRY if dead else SAP
            for step in range(10):
                a = step * 0.7
                r = 6 - step * 0.5
                cell.dot(
                    foot_x + math.cos(a) * r, foot_y - 5 + math.sin(a) * r, tones[1]
                )
            cell.line([(foot_x, foot_y), (foot_x, foot_y - 3)], tones[0])
        else:
            for frond, way in ((0, -1), (1, 1), (2, -1)):
                length = (10 + frond * 2) * rise
                points = [
                    (
                        foot_x + way * (t * length * 0.6),
                        foot_y - t * length + t * t * length * 0.5,
                    )
                    for t in np.linspace(0, 1, 12)
                ]
                cell.line(points, STEM[1])
                for index, (px, py) in enumerate(points[2:-1:2]):
                    cell.dot(px, py - 1, LEAF[2])
                    cell.dot(px + way, py - 1, LEAF[1 + (index % 2)])
                    cell.dot(px - way, py + 1, LEAF[1])
    elif kind == "moss":
        for x in range(-6, 7):
            height = round(3 * math.cos(x / 6 * math.pi / 2)) + rng.randrange(2)
            for y in range(height):
                tone = (STONE if dead else MOSS)[0 + (y == height - 1)]
                if dead and y == height - 1:
                    tone = DRY_COOL[2]
                cell.dot(foot_x + x, foot_y - y, tone)
        if dead:
            cell.dot(foot_x + 1, foot_y - 1, "#6A4A40")
        elif not sap:
            for x in (-4, -1, 2, 5):
                if open_ > 0 or x == -1:
                    cell.dot(
                        foot_x + x, foot_y - 3 - (x % 2), (WHITE if x % 3 else LILAC)[2]
                    )
    elif kind == "jizo":
        # A small stone guardian, rounded head, hands together; moss and a
        # sprig of white flowers before it once the garden is back.
        for y in range(12):
            half = 3 if y < 9 else 4
            if y < 4:
                half = [1, 2, 3, 3][y]
            for x in range(-half, half + 1):
                tone = STONE[2] if x < 0 else STONE[1]
                if y in (4, 5) and abs(x) < 2:
                    tone = STONE[0]
                cell.dot(foot_x + x, foot_y - 11 + y, tone)
        cell.dot(foot_x - 1, foot_y - 9, STONE[0])
        cell.dot(foot_x + 1, foot_y - 9, STONE[0])
        for x in range(-4, 5):
            cell.dot(foot_x + x, foot_y, STONE[0])
        if dead:
            for x in range(-2, 3):
                cell.dot(foot_x + x, foot_y - 11, DRY_COOL[2])
        if not dead:
            for x in range(-1, 2):
                cell.dot(foot_x + x, foot_y - 11, MOSS[1])
            # A bib: faded, never a warning red.
            if not sap:
                for x in range(-2, 3):
                    cell.dot(foot_x + x, foot_y - 7, "#B88B86")
                    cell.dot(
                        foot_x + x, foot_y - 6, "#9C6E6C" if abs(x) < 2 else "#B88B86"
                    )
            if grow > 0.5:
                cell.dot(foot_x + 5, foot_y - 1, WHITE[2])
                cell.dot(foot_x + 6, foot_y - 2, WHITE[2])
                cell.dot(foot_x + 5, foot_y - 2, LEAF[1])
    cell.outline()
    return cell


STANDING = (
    "grass",
    "lily",
    "cosmos",
    "iris",
    "patrinia",
    "fern",
    "grass",
    "bellflower",
    "moss",
    "jizo",
)


def hanging(kind, stage, seed):
    """One hanging plant at one stage, its root at the top of the cell."""
    rng = random.Random(seed)
    cell = Cell(HANG)
    top_x = HANG[0] // 2
    grow = (stage - 1) / (STAGES - 2) if stage else 0.0
    dead, sap = stage == 0, stage == 1
    if kind in ("wisteria", "wisteria_white", "ivy"):
        # The roots: two or three strands twisting down.
        strands = []
        for strand in range(3):
            x = top_x + rng.randrange(-3, 4)
            points: list[tuple[float, int]] = [(x, 0)]
            length = rng.randrange(10, 26) if dead or sap else rng.randrange(8, 14)
            for y in range(1, length):
                x += rng.choice((-1, 0, 0, 1)) * 0.6
                points.append((x, y))
            strands.append(points)
            tone = (DRY if dead else SAP if sap else ("#5C3A2C", "#7A4E38", "#9A6A4C"))[
                1 + (strand == 0)
            ]
            cell.line(points, tone)
            if dead:
                cell.dot(points[-1][0], points[-1][1] + 1, DRY[0])
        if not dead and not sap:
            if kind == "ivy":
                for points in strands:
                    reach = round(len(points) + 22 * grow)
                    x = points[-1][0]
                    for y in range(len(points), min(HANG[1] - 1, reach)):
                        x += rng.choice((-1, 0, 1)) * 0.4
                        cell.dot(x, y, STEM[1])
                        if y % 3 == 0:
                            way = 1 if y % 6 == 0 else -1
                            cell.dot(x + way, y, LEAF[2])
                            cell.dot(x + way, y + 1, LEAF[1])
                            cell.dot(x + 2 * way, y, LEAF[1])
            else:
                tones = WISTERIA if kind == "wisteria" else WISTERIA_WHITE
                for index, points in enumerate(strands[:2]):
                    ax, ay = points[-1]
                    length = round(
                        (18 + 8 * index + rng.randrange(6)) * (0.35 + 0.65 * grow)
                    )
                    # Florets in loose whorls down the stem, wide at the top,
                    # lightest where the light falls, the last few still buds.
                    cell.line([(ax, ay), (ax, ay + length)], STEM[0])
                    for y in range(0, length, 2):
                        t = y / max(1, length - 1)
                        spread = max(0.6, 3.2 * (1 - t) + rng.uniform(-0.5, 0.5))
                        shade = min(len(tones) - 1, int(t * (len(tones) - 1) + 0.3))
                        for floret in range(3 if t < 0.7 else 2):
                            fx = ax + rng.uniform(-spread, spread)
                            fy = ay + 1 + y + rng.randrange(2)
                            if grow < 0.4:
                                tone = LEAF[1 + (floret % 2)]
                            else:
                                tone = (
                                    tones[len(tones) - 1 - shade]
                                    if fx <= ax
                                    else tones[max(0, len(tones) - 2 - shade)]
                                )
                            cell.dot(fx, fy, tone)
                            if t < 0.6:
                                cell.dot(fx + (1 if fx > ax else -1), fy, tone)
                    # Leaves where the spray hangs from the root.
                    leaf(cell, ax, ay + 1, 3, -1)
                    leaf(cell, ax, ay + 2, 3, 1)
    elif kind == "shide":
        # A short straw rope and its zigzag paper streamers.
        rope = ROPE_DRY if dead else ROPE
        for x in range(HANG[0]):
            cell.dot(x, 1 + (x % 4 == 0), rope[1 + (x % 2)])
            cell.dot(x, 2, rope[0])
        for index, sx in enumerate((3, 10)):
            torn = dead and index == 1
            paper = PAPER if not dead else ("#6E6B6E", "#8E8A8C", "#A6A2A2")
            y = 3
            x = sx
            for step in range(4 if not torn else 2):
                for dy in range(4):
                    cell.dot(x, y + dy, paper[2 - (dy == 3)])
                    cell.dot(x + 1, y + dy, paper[1])
                y += 4
                x += 1 if step % 2 == 0 else -1
        if not dead and not sap:
            leaf(cell, 7, 3, 3, 1)
            leaf(cell, 8, 4, 3, -1)
    elif kind == "moss":
        for strand in range(5):
            x = top_x - 5 + strand * 2.5 + rng.uniform(-0.5, 0.5)
            length = (
                rng.randrange(6, 16)
                if dead
                else round(rng.randrange(10, 24) * (0.4 + 0.6 * grow))
            )
            for y in range(length):
                tone = (DRY_COOL if dead else SAP if sap else MOSS)[0 if y % 3 else 1]
                cell.dot(x + math.sin(y * 0.4 + strand) * 0.6, y, tone)
    cell.outline()
    return cell


HANGING = ("wisteria", "ivy", "wisteria_white", "moss", "wisteria", "shide")


def petals():
    """A falling petal turning, four frames; the game tints it."""
    frames = []
    shapes = [
        [(1, 1), (2, 1), (3, 1), (1, 2), (2, 2), (2, 3)],
        [(2, 0), (2, 1), (1, 2), (2, 2), (3, 2), (2, 3)],
        [(1, 2), (2, 2), (3, 2), (2, 1)],
        [(1, 1), (2, 1), (2, 2), (3, 2), (3, 3)],
    ]
    for shape in shapes:
        cell = Cell(PETAL)
        for index, (x, y) in enumerate(shape):
            cell.dot(x, y, "#FFFFFF" if index % 3 else "#EBDDE6")
        frames.append(cell)
    return frames


def sheet(cells, columns):
    width, height = cells[0].width, cells[0].height
    rows = math.ceil(len(cells) / columns)
    out = np.zeros((rows * height, columns * width, 4), dtype=np.uint8)
    for index, cell in enumerate(cells):
        row, column = divmod(index, columns)
        out[
            row * height : (row + 1) * height, column * width : (column + 1) * width
        ] = cell.rgba
    return Image.fromarray(out)


def export(output):
    folder = Path(output) / "props/bloom"
    folder.mkdir(parents=True, exist_ok=True)
    stand = [
        standing(kind, stage, 900 + row)
        for row, kind in enumerate(STANDING)
        for stage in range(STAGES)
    ]
    sheet(stand, STAGES).save(folder / "standing.png", optimize=True)
    hang = [
        hanging(kind, stage, 950 + row)
        for row, kind in enumerate(HANGING)
        for stage in range(STAGES)
    ]
    sheet(hang, STAGES).save(folder / "hanging.png", optimize=True)
    sheet(petals(), 4).save(folder / "petal.png", optimize=True)
