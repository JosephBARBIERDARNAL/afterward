"""Bloom's authored parallax scenery and room-plane plants."""

import math
from random import Random

from tinyworld import Canvas, Material, Style

SIZE = (480, 270)
STYLE = Style(rim_strength=0)
PETALS = ("#EC665D", "#F8CE59", "#FFF2D4", "#B185DA", "#F48BA8")


def polygon(canvas, points, color):
    canvas.polygon(points, Material([color], rim=False), lines=False, outline=False)


def dot(canvas, center, radius, color):
    canvas.ellipse(
        center, radius, Material([color], rim=False), lines=False, outline=False
    )


def sky(alive):
    canvas = Canvas(SIZE, STYLE)
    top, bottom = (
        ((89, 185, 201), (251, 231, 178)) if alive else ((75, 74, 77), (139, 135, 132))
    )
    width, height = SIZE
    for y in range(0, height, 5):
        tone = tuple(round(a + (b - a) * y / (height - 5)) for a, b in zip(top, bottom))
        color = "#{:02x}{:02x}{:02x}".format(*tone)
        polygon(canvas, [(0, y), (width, y), (width, y + 5), (0, y + 5)], color)
    center = (310, 71)
    dot(canvas, center, (33, 33), "#FFF2CA" if alive else "#C6C1BB")
    for x, y, radius in [(299, 64, 5), (322, 83, 7), (327, 56, 4), (291, 80, 3)]:
        dot(canvas, (x, y), (radius, radius - 1), "#F3DEB0" if alive else "#B8B3AF")
    return canvas


def hills(layer, alive):
    canvas = Canvas(SIZE, STYLE)
    width, height = SIZE
    base = (153, 183, 219)[layer]
    color, shade = (
        (("#7CC98F", "#6BB886"), ("#3FA66B", "#369568"), ("#237A55", "#216D51"))
        if alive
        else (("#797573", "#726F6E"), ("#625E5E", "#5B5859"), ("#4B484A", "#424043"))
    )[layer]
    ridge = [
        (
            x,
            base
            + round(
                20 * math.cos(math.tau * x / width + layer)
                + 10 * math.cos(math.tau * x / width * 2 - layer)
                + 4 * math.cos(math.tau * x / width * 4 + layer)
            ),
        )
        for x in range(0, width + 1, 4)
    ]
    polygon(canvas, [*ridge, (width, height), (0, height)], color)
    for start in range(0, len(ridge) - 16, 23):
        slope = ridge[start : start + 17]
        x, y = slope[-1]
        polygon(canvas, [*slope, (x - 37, y + 24), (x - 53, y + 11)], shade)
    return canvas


def tree(alive):
    canvas = Canvas((75, 82), STYLE)
    bark = "#483832" if alive else "#393638"
    light = "#665046" if alive else "#4C4748"
    polygon(
        canvas,
        [
            (28, 82),
            (34, 74),
            (31, 51),
            (36, 36),
            (39, 19),
            (38, 42),
            (37, 56),
            (43, 74),
            (51, 82),
        ],
        bark,
    )
    branches = [
        [(34, 61), (22, 46), (16, 43), (9, 29), (19, 39), (25, 41), (36, 50)],
        [(33, 50), (25, 30), (25, 18), (29, 29), (37, 40)],
        [(37, 52), (46, 37), (58, 31), (65, 20), (61, 33), (49, 41), (39, 62)],
        [(40, 45), (43, 29), (53, 14), (48, 28), (46, 37)],
        [(22, 44), (12, 45), (5, 40), (13, 42), (21, 40)],
        [(47, 42), (56, 44), (69, 37), (59, 47), (47, 46)],
    ]
    for branch in branches:
        polygon(canvas, branch, bark)
    polygon(canvas, [(31, 80), (36, 71), (34, 53), (36, 55), (39, 76)], light)
    if alive:
        rng = Random(82)
        for cx, cy in [
            (10, 29),
            (25, 18),
            (39, 16),
            (53, 14),
            (65, 20),
            (12, 42),
            (67, 37),
            (52, 33),
            (21, 32),
        ]:
            for _ in range(8):
                x, y = cx + rng.randrange(-6, 7), cy + rng.randrange(-4, 5)
                radius = rng.randrange(2, 5)
                dot(canvas, (x, y), (radius, radius - 1), "#B95370")
                dot(
                    canvas,
                    (x - 1, y - 1),
                    (radius - 1, radius - 1),
                    rng.choice(("#E7889E", "#F5A9B2", "#FFD2C5")),
                )
    return canvas


def plant(petal, variant):
    canvas = Canvas((12, 16), STYLE)
    stem = "#34864E"
    polygon(canvas, [(5, 16), (5, 11), (2, 6), (7, 10), (7, 16)], stem)
    polygon(canvas, [(6, 16), (7, 11), (11, 8), (9, 13), (8, 16)], "#5AAD58")
    if petal is None:
        polygon(canvas, [(4, 16), (3, 10), (0, 9), (3, 13), (3, 16)], "#89C467")
    else:
        polygon(canvas, [(5, 16), (5, 6), (6 + variant, 5), (7, 16)], "#397B49")
        x = 5 + variant
        for dx, dy in [(-2, 0), (0, -2), (2, 0), (0, 2)]:
            dot(canvas, (x + dx, 5 + dy), (2, 2), petal)
        dot(canvas, (x, 5), (1, 1), "#F9E382" if variant else "#9D5B45")
    return canvas


def export(output):
    background = output / "background/bloom"
    plants = output / "props/bloom"
    for folder in (background, plants):
        folder.mkdir(parents=True, exist_ok=True)
    for alive, suffix in [(True, ""), (False, "_ash")]:
        sky(alive).render().save(background / f"sky{suffix}.png")
        for layer, name in enumerate(("far", "middle", "near")):
            hills(layer, alive).render().save(background / f"{name}{suffix}.png")
        tree(alive).render().save(plants / f"tree{suffix}.png")
    plant(None, 0).render().save(plants / "grass.png")
    for index, petal in enumerate(PETALS):
        plant(petal, index % 2).render().save(plants / f"flower_{index}.png")
