"""The three kinds of dust at work (`src/game/combat/kind_effects.rs`), each
with its own colour, motion and way of landing, so it is known by how it
moves as much as by its colour:

- Fast: pale streaks that snap from spot to spot and are gone.
- Heavy: dense, dark clods, hot only along their top, that fall as soon as
  they are let go.
- Eating: grains that crawl about, a dark bite left behind each.

A move holding a kind throws it along with the weapon, in the shape the blow
has: a `sweep` (an arc coming down; upside down, one rising), a `thrust`, or
along the `floor` to both sides. The game stretches each over the blow's
hitbox, facing right. A blow landing plays the kind's `hit` on the body;
`fast_snap` is the jump from one body to the next, stretched between them,
and `crumble` an eroding body falling apart under Heavy.
"""

from __future__ import annotations

import math
import random
from pathlib import Path

import numpy as np
from PIL import Image
from tinyworld.material import rgb

from art.pixels import as_pixels, shift
from tinyworld import Canvas, Material, Style

# Hottest first.
SHADES = {
    "fast": ("#ffffff", "#d6f6ff", "#7fe3ff", "#3f9fd0", "#235f94"),
    "heavy": ("#ffe3ad", "#ffb347", "#6b4322", "#3f2715", "#21140c"),
    "eating": ("#efffc4", "#a6e05a", "#62a033", "#2f5f20", "#14290f"),
}
INK = {
    kind: [Material([shade], emissive=k < 3) for k, shade in enumerate(shades)]
    for kind, shades in SHADES.items()
}
STYLE = Style(rim_strength=0)
RING = rgb("#07050d")

# Each form: the cell, and how many frames.
SWEEP = (96, 80, 11)
THRUST = (96, 40, 11)
FLOOR = (128, 48, 11)


def ringed(img):
    """`img` with a dark ring round everything in it, what glows as well, so
    it reads on a light chapter's backdrop as on a dark one's."""
    body = img[..., 3] > 0
    ring = np.zeros_like(body)
    for dx, dy in ((1, 0), (-1, 0), (0, 1), (0, -1)):
        ring |= shift(body, dx, dy, False)
    ring &= ~body
    img = img.copy()
    img[ring, :3] = RING
    img[ring, 3] = 200
    return img


class Sheet:
    """Frames of `size` filled with specks [(x, y, shade)], the darkest laid
    down first."""

    def __init__(self, kind, size):
        self.kind = kind
        self.w, self.h, self.n = size
        self.frames = [[] for _ in range(self.n)]

    def dot(self, i, x, y, shade, w=1, h=1):
        if not 0 <= i < self.n:
            return
        for dx in range(w):
            for dy in range(h):
                # clear of the edge, where the outline runs
                px, py = math.floor(x) + dx, math.floor(y) + dy
                if 1 <= px < self.w - 1 and 1 <= py < self.h - 1:
                    self.frames[i].append((px, py, min(4, max(0, int(shade)))))

    def line(self, i, a, b, shades, thick=1):
        """A line from its head `a` to its tail `b`, its shade going from the
        first of `shades` to the last."""
        n = int(max(abs(b[0] - a[0]), abs(b[1] - a[1]))) + 1
        for k in range(n):
            u = k / max(1, n - 1)
            shade = shades[0] + (shades[1] - shades[0]) * u
            x, y = a[0] + (b[0] - a[0]) * u, a[1] + (b[1] - a[1]) * u
            self.dot(i, x, y, shade, 1, thick if u < 0.6 else 1)

    def render(self):
        out = []
        for specks in self.frames:
            f = Canvas((self.w, self.h), style=STYLE)
            for shade in range(4, -1, -1):
                points = [(x + 0.5, y + 0.5) for x, y, s in specks if s == shade]
                if points:
                    f.pixels(points, INK[self.kind][shade], outline=False)
            out.append(ringed(as_pixels(f.render())[0]))
        return np.concatenate(out, axis=1)


# -- the shapes a blow has: a spot `u` of the way along it, `side` (-1 to 1)
# across it --------------------------------------------------------------------


def on_sweep(u, side):
    a = math.radians(115 - 190 * u)
    r = 0.86 + 0.13 * side
    return 18 + 74 * r * math.cos(a), 42 - 39 * r * math.sin(a)


def on_thrust(u, side):
    return 3 + 90 * u, 14 + 9 * side * (1 - u * 0.75)


def on_floor(u, side):
    """Out from the middle to both sides, low over the floor."""
    way = 1 if side > 0 else -1
    return 64 + way * 60 * u, 45 - abs(side) * 14 * (1 - u * 0.6)


FORMS = {
    "sweep": (SWEEP, on_sweep),
    "thrust": (THRUST, on_thrust),
    "floor": (FLOOR, on_floor),
}


# -- how each kind moves ----------------------------------------------------------


def clod(sheet, i, x, y, size, age):
    """A clod of Heavy Dust: dark through and through, the top of a big one
    still hot for a moment."""
    w = size
    h = max(1, size - 1)
    sheet.dot(i, x, y, 4 if size > 2 else 3, w, h)
    if size > 2:
        sheet.dot(i, x, y + 1, 3, w - 1, 1)
    if age < (5 if size > 3 else 2):
        sheet.dot(i, x, y, 0 if age < 1 else 1, max(1, w - 1), 1)
    else:
        sheet.dot(i, x, y, 2, max(1, w - 1), 1)


def fall(sheet, rng, at, born, velocity, size, floor):
    """A clod let go at `at` on frame `born`: thrown a little, then pulled
    down hard until it lies on `floor`."""
    x, y = at
    vx, vy = velocity
    for i in range(born, sheet.n):
        left = sheet.n - i
        now = size if left > 3 else max(1, size - (4 - left))
        clod(sheet, i, x, min(y, floor - now), now, i - born)
        x += vx
        vx *= 0.86
        vy += 2.1
        if y >= floor - now:
            vx *= 0.3
        y = min(y + vy, floor)


def crawl(sheet, rng, at, born, life, big):
    """A grain of Eating Dust: it goes a step at a time, a quarter turn now
    and then, and leaves the bite it took behind it, dark."""
    x, y = at
    dx, dy = rng.choice([(1, 0), (-1, 0), (0, 1), (0, -1)])
    trail = []
    for age in range(life):
        i = born + age
        for k, (tx, ty) in enumerate(trail[-3:]):
            sheet.dot(i, tx, ty, 4 if k == 0 else 3)
        s = 2 if big and age < life * 0.6 else 1
        sheet.dot(i, x, y, 2, s, s)
        sheet.dot(i, x, y, 0 if (age + int(at[0])) % 4 == 0 else 1)
        trail.append((x, y))
        if rng.random() < 0.4:
            dx, dy = rng.choice([(dy, dx), (-dy, -dx)])
        x += dx * rng.choice([1, 1, 2])
        y += dy * rng.choice([1, 1, 2])


def snap(sheet, i, a, b, rng, thick=2):
    """A streak of Fast Dust from its tail `b` to its head `a`, bent once or
    twice on the way."""
    dx, dy = a[0] - b[0], a[1] - b[1]
    length = math.hypot(dx, dy) or 1.0
    nx, ny = -dy / length, dx / length
    points = [b]
    for u in (0.35, 0.7):
        off = rng.uniform(-0.09, 0.09) * length
        points.append((b[0] + dx * u + nx * off, b[1] + dy * u + ny * off))
    points.append(a)
    shades = [3.4, 2.4, 1.2, 0]
    for k in range(3):
        sheet.line(
            i,
            points[k + 1],
            points[k],
            (shades[k + 1], shades[k]),
            thick if k else 1,
        )


def swing(kind, form):
    """The dust of `kind` thrown along a blow of shape `form`."""
    size, at = FORMS[form]
    sheet = Sheet(kind, size)
    rng = random.Random(f"{kind}-{form}")
    both = form == "floor"
    if kind == "fast":
        # a few streaks at a time, each frame somewhere else further on
        for i in range(6):
            head = min(1.0, 0.35 + i * 0.2)
            for k in range((9, 10, 9, 7, 5, 3)[i]):
                side = rng.uniform(-1, 1)
                if both:
                    side = rng.uniform(0.1, 1) * (1 if k % 2 else -1)
                u = head - rng.random() * 0.35
                back = u - rng.uniform(0.12, 0.3) * (1 - i * 0.08)
                mid = at((u + back) / 2, side)
                a, b = at(u, side), at(back, side)
                sheet.line(i, a, mid, (0, 1.4), 2 if k % 3 == 0 else 1)
                sheet.line(i, mid, b, (1.4, 3.4))
    elif kind == "heavy":
        for k in range(74 if form == "sweep" else 54):
            u = rng.random()
            side = rng.uniform(-1, 1)
            born = int(u * 3)
            spot = at(u, side)
            away = (at(min(1, u + 0.05), side)[0] - spot[0]) * 0.35
            up = -rng.uniform(1, 5.5) if both else rng.uniform(-1.2, 0.6)
            fall(
                sheet,
                rng,
                spot,
                born,
                (away, up),
                rng.choice([2, 3, 3, 4, 5]),
                sheet.h - 1 if both else sheet.h + 20,
            )
    else:
        for k in range(58 if form == "sweep" else 44):
            u = rng.random()
            born = int(u * 3)
            crawl(
                sheet,
                rng,
                at(u, rng.uniform(-1, 1)),
                born,
                rng.randint(4, sheet.n - born),
                k % 2 == 0,
            )
    return sheet


def fast_hit():
    """Streaks struck off the body every way, thin and gone at once."""
    sheet = Sheet("fast", (64, 64, 7))
    rng = random.Random("fast-hit")
    for i in range(6):
        for k in range((8, 9, 8, 6, 4, 2)[i]):
            a = math.tau * (k + rng.random() * 0.8) / 8
            near = 3 + i * 4
            far = near + (14, 14, 11, 8, 5, 3)[i] * rng.uniform(0.6, 1.1)
            snap(
                sheet,
                i,
                (32 + math.cos(a) * far, 32 + math.sin(a) * far),
                (32 + math.cos(a) * near, 32 + math.sin(a) * near),
                rng,
                1,
            )
    for x, y in ((31, 30), (30, 31), (31, 32), (32, 31)):
        sheet.dot(0, x, y, 0, 2, 2)
    return sheet


def heavy_hit():
    """A slab of clods bursting off the body and coming down at once, a hot
    line slammed across where it struck."""
    sheet = Sheet("heavy", (96, 80, 13))
    rng = random.Random("heavy-hit")
    for i, (reach, thick) in enumerate(((14, 7), (28, 5), (36, 2))):
        for dx in range(-reach, reach + 1):
            t = max(1, round(thick * (1 - (abs(dx) / reach) ** 2)))
            sheet.dot(i, 48 + dx, 38 - t / 2, 0 if i < 1 else 1, 1, t)
    for _ in range(80):
        a = rng.uniform(math.pi * 0.02, math.pi * 0.98)
        pace = rng.uniform(1.5, 9)
        fall(
            sheet,
            rng,
            (48 + rng.uniform(-9, 9), 38 + rng.uniform(-12, 12)),
            0,
            (math.cos(a) * pace, -math.sin(a) * pace * 0.75),
            rng.choice([2, 3, 4, 5, 6]),
            79,
        )
    return sheet


def eating_hit():
    """Grains let loose over the body, spreading as they crawl."""
    sheet = Sheet("eating", (64, 64, 12))
    rng = random.Random("eating-hit")
    for k in range(64):
        a, r = rng.uniform(0, math.tau), 13 * rng.random() ** 0.5
        crawl(
            sheet,
            rng,
            (32 + math.cos(a) * r, 32 + math.sin(a) * r * 1.3),
            int(r / 6),
            rng.randint(5, 10),
            k % 3 == 0,
        )
    return sheet


def fast_snap():
    """The jump from one body (left) to the next (right): there in a frame,
    struck again elsewhere the next, then broken up."""
    sheet = Sheet("fast", (96, 24, 7))
    rng = random.Random("fast-snap")
    for k in (-3, 0, 3):
        snap(sheet, 0, (62, 12 + k), (3, 12 + k / 2), rng)
    for i in (1, 2, 3):
        for k in (-4, 0, 4)[: 4 - i]:
            snap(sheet, i, (93, 12 + k / 3), (3 + (i - 1) * 12, 12 + k), rng)
    for i in (4, 5):
        for _ in range(9 - i):
            x = rng.uniform(40, 88)
            y = 12 + rng.uniform(-6, 6)
            sheet.line(i, (x, y), (x - rng.uniform(5, 14), y), (1, 3.4))
    return sheet


def crumble():
    """An eroding body falling apart: what ate it lets go of it all at once,
    and it comes down in a heap."""
    sheet = Sheet("eating", (80, 88, 15))
    rng = random.Random("crumble")
    for _ in range(130):
        x, y = 40 + rng.uniform(-15, 15), rng.uniform(14, 80)
        born = int((1 - y / 88) * 5)  # from the feet up
        size = rng.choice([2, 3, 3, 4])
        vx, vy = (x - 40) * rng.uniform(0.02, 0.14), rng.uniform(-2, 0)
        for i in range(sheet.n):
            if i >= born:
                x += vx
                vy += 1.1
                floor = 87 - size - rng.random() * 3
                y = min(y + vy, floor)
            now = size if sheet.n - i > 4 else max(1, size - (5 - sheet.n + i))
            sheet.dot(i, x, y, 4 if size > 2 else 3, now, now)
            if i < born + 6:
                sheet.dot(i, x, y, 1 if i > born else 0, max(1, now - 1), 1)
    for k in range(30):
        crawl(
            sheet,
            rng,
            (40 + rng.uniform(-18, 18), rng.uniform(20, 74)),
            rng.randint(0, 4),
            rng.randint(5, 9),
            True,
        )
    return sheet


def sheets():
    """Every sheet by its name."""
    drawn = {f"{kind}_{form}": swing(kind, form) for kind in SHADES for form in FORMS}
    return drawn | {
        "fast_hit": fast_hit(),
        "heavy_hit": heavy_hit(),
        "eating_hit": eating_hit(),
        "fast_snap": fast_snap(),
        "crumble": crumble(),
    }


def export(output: Path):
    output.mkdir(parents=True, exist_ok=True)
    for name, sheet in sheets().items():
        Image.fromarray(sheet.render()).save(output / f"{name}.png", optimize=True)
        print(f"{name}: {sheet.w}x{sheet.h}, frames {sheet.n}")
