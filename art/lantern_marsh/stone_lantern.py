"""The stone lantern Chapter 3's skyline is built from (`backdrop.shrine`).

It was once Chapter 8's, standing in for the fans; Chapter 3 keeps its own
drawing of it, pixel for pixel as it was, so its skyline never changes with
Chapter 8's art.
"""

from tinyworld import Canvas, Material, Style

STYLE = Style(rim_strength=0)


def pigment(color):
    return Material([color], rim=False)


def polygon(canvas, points, color):
    canvas.polygon(points, pigment(color), lines=False, outline=False)


def box(canvas, x, y, w, h, color):
    polygon(canvas, [(x, y), (x + w, y), (x + w, y + h), (x, y + h)], color)


def stone_lantern():
    """40 by 48: a lit stone lantern, moss on its stones."""
    canvas = Canvas((40, 48), STYLE)
    dark, side, stone, edge, window, glow = (
        "#423943",
        "#6B6568",
        "#929187",
        "#BEB5A1",
        "#C17C48",
        "#FFCA79",
    )
    polygon(canvas, [(17, 0), (23, 0), (24, 5), (27, 9), (13, 9), (16, 4)], side)
    for x, y, w, h in [
        (13, 14, 14, 16),
        (11, 29, 18, 4),
        (16, 33, 8, 10),
        (11, 42, 19, 5),
    ]:
        box(canvas, x - 1, y, w + 2, h, dark)
        box(canvas, x, y, w, h - 1, side)
        box(canvas, x, y, w - 4, h - 1, stone)
        box(canvas, x, y, w - 4, 1, edge)
    polygon(
        canvas,
        [(5, 15), (8, 12), (16, 6), (24, 6), (32, 12), (35, 15), (31, 17), (8, 17)],
        dark,
    )
    polygon(canvas, [(6, 14), (15, 8), (25, 8), (32, 14), (26, 13), (11, 13)], stone)
    box(canvas, 16, 8, 7, 1, edge)
    box(canvas, 15, 19, 9, 9, dark)
    box(canvas, 16, 20, 7, 7, window)
    box(canvas, 17, 21, 4, 5, glow)
    box(canvas, 19, 20, 1, 7, dark)
    box(canvas, 16, 24, 7, 1, dark)
    for x, y, w in [(8, 14, 5), (25, 30, 5), (12, 43, 6), (18, 39, 2)]:
        box(canvas, x, y, w, 2, "#7D9459")
        box(canvas, x, y, w - 1, 1, "#A9AB68")
    return canvas
