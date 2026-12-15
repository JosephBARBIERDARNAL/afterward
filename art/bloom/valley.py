"""Chapter 8's backdrop: a shrine valley under the moon, dead and in flower.

Five layers 960 px wide at 20 px to the H, as the `bloom` profile lays them:
the sky and its moon; far ranges with a pagoda on a ridge; the valley's great
tree, the shrine's sacred tree with its rope round the trunk and a gate before
it, standing over everything; the shrine's halls, stairs and gates on the
foothills; and the terraced garden nearest, with its walls, lanterns, pond and
cherry trees. Every layer is drawn twice with the same strokes, ash and alive,
so the game can wake it pixel by pixel as the clear spreads; the layers wrap,
so whatever crosses an edge comes back on the other side.

The ash is warm and cool greys under a pale moon, never one grey; alive, the
sky turns a moonlit blue over a rose horizon, the hills jade, and the tree a
cloud of pale blossom. Everything stays light enough for the near-black hero
and the dark enemies to stand out, and the nearest layers stay out of the
middle greys the pale ones are painted in.
"""

from __future__ import annotations

import math
import random
from pathlib import Path

import numpy as np
from PIL import Image, ImageColor, ImageDraw

from .paint import dither, noise

SIZE = (960, 270)
WIDTH, HEIGHT = SIZE


def rgb(colour):
    return ImageColor.getrgb(colour)[:3]


class Scene:
    """Two layers drawn together, wrapping across the left and right edges."""

    def __init__(self, fill=None):
        self.ash = Image.new(
            "RGBA", SIZE, (0, 0, 0, 0) if fill is None else (*rgb(fill[0]), 255)
        )
        self.alive = Image.new(
            "RGBA", SIZE, (0, 0, 0, 0) if fill is None else (*rgb(fill[1]), 255)
        )
        self.draws = (ImageDraw.Draw(self.ash), ImageDraw.Draw(self.alive))

    def _each(self, colours, call):
        ash, alive = colours if isinstance(colours, tuple) else (colours, colours)
        for draw, colour in zip(self.draws, (ash, alive)):
            if colour is None:
                continue
            for shift in (-WIDTH, 0, WIDTH):
                call(draw, shift, (*rgb(colour), 255))

    def polygon(self, points, colours):
        self._each(
            colours, lambda d, s, c: d.polygon([(x + s, y) for x, y in points], fill=c)
        )

    def ellipse(self, box, colours):
        x0, y0, x1, y1 = box
        self._each(colours, lambda d, s, c: d.ellipse((x0 + s, y0, x1 + s, y1), fill=c))

    def rect(self, x, y, w, h, colours):
        x, y, w, h = round(x), round(y), max(1, round(w)), max(1, round(h))
        self._each(
            colours,
            lambda d, s, c: d.rectangle((x + s, y, x + s + w - 1, y + h - 1), fill=c),
        )

    def line(self, points, colours, width=1):
        self._each(
            colours,
            lambda d, s, c: d.line(
                [(x + s, y) for x, y in points], fill=c, width=width
            ),
        )

    def dot(self, x, y, colours):
        self.rect(x, y, 1, 1, colours)

    def save(self, folder, name):
        folder.mkdir(parents=True, exist_ok=True)
        self.alive.save(folder / f"{name}.png", optimize=True)
        self.ash.save(folder / f"{name}_ash.png", optimize=True)


def ridge_points(base, rise, seed, cells=12, floor=HEIGHT):
    """A wrapped ridge line: heights from `base` up by as much as `rise`."""
    line = noise(WIDTH, 1, cells, seed, octaves=4)[0]
    points = [(x, base - line[x % WIDTH] * rise) for x in range(0, WIDTH + 1, 2)]
    return [*points, (WIDTH, floor), (0, floor)]


def gradient(stops, height=HEIGHT):
    """Rows blended between colour stops [(y, colour)], dithered on whole
    pixels so the bands never show as steps."""
    ys, xs = np.mgrid[0:height, 0:WIDTH]
    out = np.zeros((height, WIDTH, 3))
    positions = [y for y, _ in stops]
    colours = [np.array(rgb(c), dtype=float) for _, c in stops]
    for row in range(height):
        index = np.searchsorted(positions, row, side="right") - 1
        index = min(max(index, 0), len(stops) - 2)
        t = (row - positions[index]) / max(1, positions[index + 1] - positions[index])
        t = min(max(t, 0.0), 1.0)
        out[row] = colours[index] * (1 - t) + colours[index + 1] * t
    # Quantise to steps of 4 with an ordered dither between them.
    step = 4.0
    low = np.floor(out / step) * step
    frac = (out - low) / step
    out = low + step * dither(
        frac, xs[..., None].repeat(3, 2), ys[..., None].repeat(3, 2)
    )
    return np.clip(out, 0, 255).astype(np.uint8)


def sky():
    """The sky over the valley and its moon, with long thin clouds."""
    scene = Scene()
    for image, stops, moon, halo in (
        (
            "ash",
            [
                (0, "#6E6E7A"),
                (70, "#8F8C97"),
                (150, "#B9B1B2"),
                (205, "#D3C8C0"),
                (270, "#D9D0C9"),
            ],
            ("#E9E4DD", "#D9D3CD", "#C4BFBC"),
            "#B7B2B4",
        ),
        (
            "alive",
            [
                (0, "#6474AC"),
                (70, "#8C94C4"),
                (150, "#CBB2C8"),
                (205, "#F0D2CE"),
                (270, "#F4DDD3"),
            ],
            ("#FFF6E2", "#F6E8D2", "#E4D2CE"),
            "#C9B7CE",
        ),
    ):
        pixels = gradient(stops)
        layer = Image.fromarray(
            np.dstack([pixels, np.full(pixels.shape[:2], 255, np.uint8)])
        )
        draw = ImageDraw.Draw(layer)
        # The moon high and to the left, a soft dithered halo round it.
        cx, cy, r = 250, 62, 24
        ys, xs = np.mgrid[0:HEIGHT, 0:WIDTH]
        distance = np.hypot(xs - cx, ys - cy)
        glow = np.clip(1 - (distance - r) / 70, 0, 1) ** 2 * 0.55
        tone = np.array(rgb(halo), dtype=float)
        base = np.asarray(layer)[..., :3].astype(float)
        mixed = base * (1 - glow[..., None]) + tone * glow[..., None]
        lit = dither(glow * 3 % 1, xs, ys)
        mixed = np.where(
            lit[..., None], np.ceil(mixed / 3) * 3, np.floor(mixed / 3) * 3
        )
        layer = Image.fromarray(
            np.dstack(
                [
                    np.clip(mixed, 0, 255).astype(np.uint8),
                    np.full((HEIGHT, WIDTH), 255, np.uint8),
                ]
            )
        )
        draw = ImageDraw.Draw(layer)
        draw.ellipse((cx - r, cy - r, cx + r, cy + r), fill=rgb(moon[0]))
        # Its seas, faint.
        for sx, sy, sr in ((-8, -6, 7), (6, 4, 9), (-4, 10, 4), (10, -10, 4)):
            draw.ellipse(
                (cx + sx - sr, cy + sy - sr, cx + sx + sr, cy + sy + sr),
                fill=rgb(moon[1]),
            )
        draw.ellipse(
            (cx + 2 - 4, cy - 14 - 3, cx + 2 + 4, cy - 14 + 3), fill=rgb(moon[2])
        )
        setattr(scene, image, layer)
    scene.draws = (ImageDraw.Draw(scene.ash), ImageDraw.Draw(scene.alive))
    # Long thin clouds across the moon and the horizon.
    rng = random.Random(8001)
    for _ in range(14):
        x, y = (
            rng.randrange(WIDTH),
            rng.choice((rng.randrange(40, 110), rng.randrange(120, 200))),
        )
        length = rng.randrange(60, 200)
        tone = ("#B9B3B4", "#D6BCCB") if y > 110 else ("#A8A4AB", "#A9A7CF")
        scene.rect(x, y, length, 2, tone)
        scene.rect(
            x + length // 5,
            y - 1,
            length * 3 // 5,
            1,
            ("#C3BDBC", "#E7CDD5") if y > 110 else ("#B4B0B6", "#BCB9DC"),
        )
        scene.rect(
            x + length // 3,
            y + 2,
            length // 2,
            1,
            ("#ADA8AC", "#C3A9C0") if y > 110 else ("#9E9AA3", "#9A99C3"),
        )
    # Stars, alive only, sparse and dim, away from the moon.
    for _ in range(70):
        x, y = rng.randrange(WIDTH), rng.randrange(0, 90)
        if math.hypot(x - 250, y - 62) > 80:
            scene.dot(x, y, (None, "#D6DBF2" if rng.random() < 0.7 else "#F6F1FF"))
    return scene


def far():
    """The far ranges: two of them, their snow, the mist in their valleys,
    and a pagoda on a ridge."""
    scene = Scene()
    scene.polygon(ridge_points(150, 70, 8011, cells=7), ("#B3AEB3", "#A6A9CD"))
    scene.polygon(ridge_points(170, 58, 8012, cells=10), ("#A7A2A8", "#93A2C0"))
    # Lit slopes: pale facets on the near range.
    line = noise(WIDTH, 1, 10, 8012, octaves=4)[0]
    for x in range(0, WIDTH, 1):
        top = 170 - line[x] * 58
        slope = line[(x + 3) % WIDTH] - line[x - 3]
        if slope > 0.02:
            scene.rect(
                x, round(top) + 1, 1, 6 + round(slope * 120), ("#B9B4B7", "#ADB8D2")
            )
    # Snow on the far peaks.
    far_line = noise(WIDTH, 1, 7, 8011, octaves=4)[0]
    for x in range(WIDTH):
        top = 150 - far_line[x] * 70
        if top < 102:
            scene.rect(
                x, round(top), 1, 2 + round((102 - top) / 6), ("#D6D1CF", "#E3E4F2")
            )
    # A pagoda on a far ridge.
    pagoda(
        scene,
        690,
        round(170 - line[690] * 58) + 3,
        0.6,
        ("#96919A", "#7E8AB0"),
        ("#ABA6AD", "#9EA9C8"),
    )
    # Mist lying in the valleys.
    for y, tone in ((176, ("#C6C0BF", "#D7C6D3")), (190, ("#CBC5C3", "#E0CAD2"))):
        for x in range(0, WIDTH, 40):
            if (x // 40) % 3 != 1:
                scene.rect(x, y + (x // 40) % 2 * 3, 58, 3, tone)
    scene.polygon(ridge_points(200, 14, 8013, cells=18), ("#C2BCBB", "#C9C2D6"))
    return scene


def pagoda(scene, x, y, scale, body, light):
    """A pagoda's silhouette, `y` its foot, with a lit edge on each roof."""
    storeys = 5
    height = 0
    for storey in range(storeys):
        span = round((18 - storey * 2.2) * scale)
        tall = round(9 * scale)
        top = y - height - tall
        scene.rect(x - span // 2 + 2, top + 2, span - 4, tall - 2, body)
        scene.polygon(
            [
                (x - span, top + 3),
                (x - span // 2, top),
                (x + span // 2, top),
                (x + span, top + 3),
                (x + span - 2, top + 4),
                (x - span + 2, top + 4),
            ],
            body,
        )
        scene.rect(x - span // 2, top, span, 1, light)
        height += tall
    scene.rect(x, y - height - round(10 * scale), 1, round(10 * scale), body)


def blossom_cloud(scene, rng, cx, cy, radius, count, tones):
    """A cloud of cherry blossom round (cx, cy): a shaded mass, then florets
    over it, lit from above, alive only."""
    deep, mid, light, pale = tones
    for _ in range(count // 3):
        dx, dy = rng.gauss(0, radius * 0.5), rng.gauss(0, radius * 0.35)
        r = rng.choice((2, 3, 3))
        scene.ellipse(
            (cx + dx - r, cy + dy - r + 2, cx + dx + r, cy + dy + r + 2), (None, deep)
        )
    for _ in range(count):
        dx, dy = rng.gauss(0, radius * 0.5), rng.gauss(0, radius * 0.35)
        r = rng.choice((1, 1, 2))
        tone = (
            pale
            if dy < -radius * 0.2 and rng.random() < 0.6
            else light
            if dy < radius * 0.15
            else mid
        )
        scene.ellipse(
            (cx + dx - r, cy + dy - r, cx + dx + r, cy + dy + r), (None, tone)
        )


def sacred_tree(scene, x, y, scale=0.62):
    """The valley's sacred tree, `x` its trunk, `y` the ground at its foot:
    a great weeping cherry. Dead, its limbs are bare and its twigs hang like
    ash; alive, they hang heavy with blossom. A straw rope with paper
    streamers binds its trunk, and a gate stands before it."""
    rng = random.Random(8031)
    bark = ("#8A858E", "#7A6874")
    bark_lit = ("#A39EA5", "#97818C")
    bark_dark = ("#76727C", "#655563")
    blossom = ("#C98DA5", "#E3AFC2", "#F2CCD8", "#FCEBF0")

    def at(dx, dy):
        return (x + dx * scale, y + dy * scale)

    scene.polygon(
        [at(-46, 2), at(-20, -8), at(-12, -40), at(-16, -70), at(-8, -96),
         at(10, -96), at(14, -70), at(12, -38), at(22, -8), at(50, 2)],
        bark,
    )  # fmt: skip
    scene.polygon(
        [
            at(-12, -40),
            at(-16, -70),
            at(-8, -96),
            at(-3, -96),
            at(-8, -70),
            at(-6, -40),
        ],
        bark_lit,
    )
    scene.polygon(
        [at(6, -40), at(8, -70), at(10, -96), at(14, -70), at(12, -38)], bark_dark
    )
    limbs = []

    def limb(x0, y0, angle, length, width, depth):
        x1 = x0 + math.cos(angle) * length
        y1 = y0 - math.sin(angle) * length
        scene.line([(x0, y0), (x1, y1)], bark, width=max(1, round(width)))
        if width > 3:
            scene.line([(x0 - 1, y0), (x1 - 1, y1)], bark_lit, width=1)
        limbs.append((x1, y1, depth))
        if depth < 4:
            for turn in (-0.45, 0.4) if depth % 2 else (-0.35, 0.5):
                limb(
                    x1,
                    y1,
                    angle + turn + rng.uniform(-0.15, 0.15),
                    length * 0.68,
                    width * 0.62,
                    depth + 1,
                )

    for angle, length, width in (
        (2.45, 62, 9),
        (2.0, 58, 8),
        (1.5, 52, 8),
        (1.0, 58, 8),
        (0.6, 60, 8),
    ):
        limb(*at((angle - 1.5) * 6, -92), angle, length * scale, width * scale, 1)
    # Weeping twigs from every outer limb: bare grey strands, or blossom.
    strands = []
    for lx, ly, depth in limbs:
        if depth < 3:
            continue
        for strand in range(2 if depth == 4 else 1):
            sx = lx + rng.randrange(-5, 6)
            length = rng.randrange(18, 52)
            points = [(sx, ly)]
            for step in range(1, length, 3):
                points.append((sx + math.sin(step * 0.08 + strand) * 1.5, ly + step))
            scene.line(points, ("#9C97A0", None))
            strands.append(points)
    # The crown alive: clouds of blossom over the limbs.
    for lx, ly, depth in limbs:
        if depth >= 2:
            blossom_cloud(scene, rng, lx, ly, 12 if depth < 4 else 8, 26, blossom)
    for points in strands:
        for index, (px, py) in enumerate(points[1:]):
            tone = (
                blossom[3]
                if index % 4 == 0
                else blossom[2]
                if index % 3
                else blossom[1]
            )
            scene.dot(px, py, (None, tone))
            if index % 2 == 0:
                scene.dot(px - 1, py + 1, (None, blossom[1]))
                scene.dot(px + 1, py, (None, blossom[2]))
    # The rope round the trunk, and its paper streamers.
    rope_y = y - 62 * scale
    half = 15 * scale + 1
    scene.polygon(
        [
            (x - half, rope_y),
            (x + half, rope_y - 2),
            (x + half, rope_y + 3),
            (x - half, rope_y + 5),
        ],
        ("#BAB3A6", "#D4C08A"),
    )
    scene.line([(x - half, rope_y + 2), (x + half, rope_y)], ("#948E85", "#A68E5B"))
    for sx in (x - half * 0.6, x, x + half * 0.6):
        for step in range(3):
            scene.rect(
                round(sx) + (step % 2),
                round(rope_y) + 5 + step * 3,
                2,
                3,
                ("#D6D2CE", "#FBF8F0"),
            )
    # The gate before it: two posts, two lintels.
    gx = round(x - 60 * scale)
    post, lintel = ("#A9A3A5", "#B36A62"), ("#97919A", "#8C4C4A")
    for px in (gx - 9, gx + 9):
        scene.rect(px - 1, y - 22, 3, 24, post)
    scene.polygon(
        [(gx - 16, y - 27), (gx + 16, y - 27), (gx + 14, y - 24), (gx - 14, y - 24)],
        lintel,
    )
    scene.rect(gx - 12, y - 20, 24, 2, post)
    scene.rect(gx - 16, y - 28, 32, 1, ("#C4BEBE", "#D08C80"))
    # Stone lanterns either side of the path.
    for lx in (gx - 24, gx + 24, x + 34):
        scene.rect(lx - 1, y - 8, 3, 8, ("#ABA6AA", "#9C9E95"))
        scene.rect(lx - 3, y - 12, 7, 4, ("#BAB5B7", "#B1B3A7"))
        scene.rect(lx - 1, y - 11, 3, 2, ("#9C979C", "#F2E6C2"))
        scene.polygon(
            [(lx - 4, y - 12), (lx + 1, y - 16), (lx + 5, y - 12)],
            ("#A5A0A5", "#8E9488"),
        )


def landmark():
    """The valley's sacred tree on its hill, over a low mist."""
    scene = Scene()
    x, y = 120, 206
    scene.polygon(
        [
            (x - 150, 260),
            (x - 100, 224),
            (x - 50, y + 2),
            (x + 50, y + 2),
            (x + 100, 222),
            (x + 160, 260),
        ],
        ("#B7B1B2", "#A3B9B1"),
    )
    scene.polygon(
        [(x - 50, y + 2), (x + 50, y + 2), (x + 60, y + 6), (x - 60, y + 6)],
        ("#C4BEBD", "#B9CBBF"),
    )
    sacred_tree(scene, x, y)
    for my, tone in ((236, ("#CDC7C4", "#E6D2D6")), (248, ("#D3CDCA", "#EBD8D8"))):
        scene.rect(x - 160, my, 320, 3, tone)
    return scene


def shrine_hall(scene, x, y, width, colours):
    """A shrine's hall on the foothills: a deep roof with upturned eaves."""
    body, roof, lit, dark = colours
    scene.rect(x - width // 2 + 4, y - 14, width - 8, 14, body)
    for px in range(x - width // 2 + 6, x + width // 2 - 6, 6):
        scene.rect(px, y - 13, 1, 13, dark)
    eave = width // 2 + 8
    scene.polygon(
        [(x - eave, y - 14), (x - eave + 4, y - 17), (x - width // 3, y - 24), (x + width // 3, y - 24),
         (x + eave - 4, y - 17), (x + eave, y - 14), (x + eave - 6, y - 15), (x - eave + 6, y - 15)],
        roof,
    )  # fmt: skip
    scene.rect(x - width // 3, y - 25, width * 2 // 3, 1, lit)
    scene.rect(x - eave + 4, y - 17, 3, 1, lit)


def torii(scene, x, y, tall, colours):
    post, lintel, lit = colours
    span = tall * 3 // 4
    for px in (x - span // 3, x + span // 3):
        scene.rect(px - 1, y - tall, 2, tall, post)
    scene.rect(x - span // 2, y - tall, span, 2, lintel)
    scene.rect(x - span // 2 - 2, y - tall - 1, span + 4, 1, lit)
    scene.rect(x - span // 3, y - tall + 4, span * 2 // 3, 1, post)


def cherry(scene, rng, x, y, size, ash, alive):
    """A small tree on the hills: a dead one's bare twigs, or its blossom."""
    trunk, twig = ash
    scene.line(
        [(x, y), (x + rng.choice((-1, 1)), y - size)], (trunk, alive[0]), width=2
    )
    for _ in range(5):
        a = rng.uniform(0.5, 2.6)
        length = size * rng.uniform(0.4, 0.8)
        scene.line(
            [
                (x, y - size * 0.7),
                (x + math.cos(a) * length, y - size * 0.7 - math.sin(a) * length),
            ],
            (twig, alive[0]),
        )
    for _ in range(6):
        cx = x + rng.randrange(-size // 2 - 1, size // 2 + 2)
        cy = y - size + rng.randrange(-size // 3, size // 3 + 1)
        r = max(2, size // 3)
        scene.ellipse((cx - r, cy - r + 1, cx + r, cy + r + 1), (None, alive[1]))
        scene.ellipse((cx - r + 1, cy - r, cx + r - 1, cy + r - 1), (None, alive[2]))


def middle():
    """The foothills: the shrine's halls and stairs, gates on the slopes,
    and trees, dead or in blossom."""
    scene = Scene()
    hill = ("#B4AEB1", "#8EAAA9")
    shade = ("#ABA5A9", "#819F9F")
    points = ridge_points(196, 34, 8041, cells=9)
    scene.polygon(points, hill)
    line = noise(WIDTH, 1, 9, 8041, octaves=4)[0]
    for x in range(WIDTH):
        top = 196 - line[x] * 34
        if line[(x + 4) % WIDTH] < line[x - 4]:
            scene.rect(x, round(top) + 2, 1, 10, shade)
    rng = random.Random(8042)
    hall = (
        ("#A49EA3", "#8B97A6"),
        ("#98929A", "#6E7690"),
        ("#C0BABA", "#A8AFC8"),
        ("#8F8A92", "#626A84"),
    )
    for x, width in ((210, 46), (520, 60), (820, 40)):
        foot = round(196 - line[x] * 34) + 6
        # Stairs climbing to it.
        for step in range(8):
            scene.rect(
                x - 4 - step, foot + step * 2, 8 + step * 2, 1, ("#BEB8B8", "#B7C2C0")
            )
        shrine_hall(scene, x, foot, width, hall)
        torii(
            scene,
            x - width // 2 - 22,
            foot + 14,
            16,
            (("#A19B9F", "#A96B66"), ("#968F95", "#8E5452"), ("#B9B3B5", "#C98A82")),
        )
    for x in (60, 370, 660):
        pagoda(
            scene,
            x,
            round(196 - line[x] * 34) + 8,
            0.85,
            ("#9F99A0", "#7D8AA6"),
            ("#B5AFB4", "#A0AECB"),
        )
    for _ in range(40):
        x = rng.randrange(WIDTH)
        y = round(196 - line[x] * 34) + rng.randrange(4, 22)
        cherry(
            scene,
            rng,
            x,
            y,
            rng.randrange(6, 11),
            ("#9E989E", "#A8A2A7"),
            ("#8A7A86", "#D9A9BC", "#EDC6D2"),
        )
    scene.polygon(ridge_points(232, 10, 8043, cells=20), ("#C3BDBB", "#B4C6BE"))
    return scene


def near():
    """The terraced garden: dry-stone terrace walls, a row of lanterns on
    each, a pond and its bridge, and cherry trees, all well lit."""
    scene = Scene()
    rng = random.Random(8051)
    terraces = (("#C4BEBC", "#A9C2B4"), ("#BDB7B6", "#9DB8AA"), ("#C9C3C0", "#B1C9BB"))
    wall = ("#B3ADAD", "#A5A99E")
    wall_lit = ("#D2CCC9", "#C6C9BC")
    for index, (base, cells) in enumerate(((228, 12), (244, 16), (258, 20))):
        points = ridge_points(base, 8, 8052 + index, cells=cells)
        scene.polygon(points, terraces[index])
        line = noise(WIDTH, 1, cells, 8052 + index, octaves=4)[0]
        for x in range(0, WIDTH):
            top = round(base - line[x] * 8)
            scene.rect(x, top, 1, 3, wall)
            scene.dot(x, top, wall_lit)
            if (x + index * 3) % 7 == 0:
                scene.dot(x, top + 2, ("#9E9898", "#8B9287"))
        # Lanterns standing along the terrace.
        x = rng.randrange(30)
        while x < WIDTH:
            top = round(base - line[x] * 8)
            scene.rect(x - 1, top - 6, 2, 6, ("#ABA6A8", "#9A9D92"))
            scene.rect(x - 2, top - 9, 4, 3, ("#B9B4B5", "#F2E4BE"))
            scene.rect(x - 3, top - 10, 6, 1, ("#A29DA1", "#8E948A"))
            x += rng.randrange(60, 140)
    # The pond and its bridge.
    px, py = 600, 250
    scene.ellipse((px - 80, py - 6, px + 80, py + 10), ("#D3CFD0", "#C7CDE6"))
    scene.rect(px - 60, py, 40, 1, ("#E2DEDD", "#E9E6F6"))
    scene.rect(px + 20, py + 3, 30, 1, ("#E2DEDD", "#E9E6F6"))
    for step in range(-30, 31):
        arch = round(math.sqrt(max(0, 900 - step * step)) / 3)
        scene.rect(px + step, py - arch, 1, 2, ("#A7A1A4", "#B0706A"))
    for post in range(-28, 29, 8):
        arch = round(math.sqrt(max(0, 900 - post * post)) / 3)
        scene.rect(px + post, py - arch - 4, 1, 4, ("#A7A1A4", "#B0706A"))
    for _ in range(18):
        x = rng.randrange(WIDTH)
        if abs(x - px) < 90:
            continue
        cherry(
            scene,
            rng,
            x,
            236 + rng.randrange(-4, 20),
            rng.randrange(10, 16),
            ("#A49EA3", "#AFA9AD"),
            ("#8A7682", "#E1AFC1", "#F4D3DD"),
        )
    return scene


def export(output):
    folder = Path(output) / "background/bloom"
    for name, scene in (
        ("sky", sky()),
        ("far", far()),
        ("landmark", landmark()),
        ("middle", middle()),
        ("near", near()),
    ):
        scene.save(folder, name)
