"""The Ash Hare’s bark plates, twig toes, and swiveling ears."""

from functools import cache
from math import exp, pi, sin

from tinyworld import Material

from .motion import move_limb

SHADOW = "#40343a"
MID = "#6a5653"
LIGHT = "#978177"
PALE = "#bfaa98"
SOCKET = "#41252f"
PINK = "#d77b84"
PETAL = "#f2ada6"
CORE = "#ffd1b6"
DARK_PETAL = "#9d5362"


@cache
def material(color):
    return Material([color], rim=False)


def poly(canvas, points, color, outline=False, dx=0, dy=0):
    canvas.polygon(
        [(x + dx, y + dy) for x, y in points],
        material(color),
        outline=outline,
        lines=False,
    )


def ribbon(canvas, points, widths, color, outline=False, dx=0, dy=0):
    canvas.ribbon(
        [(x + dx, y + dy) for x, y in points],
        widths,
        material(color),
        outline=outline,
        lines=False,
    )


def dot(canvas, center, radius, color, outline=False):
    canvas.ellipse(center, radius, material(color), outline=outline, lines=False)


def pixels(canvas, points, color):
    canvas.pixels(points, material(color), outline=False, lines=False)


def bud(canvas, x, y, facing):
    poly(
        canvas,
        [
            (x - 2, y),
            (x - 2 + facing, y - 2),
            (x + facing, y - 3),
            (x + 2, y - 2),
            (x + 2, y),
            (x, y + 2),
        ],
        DARK_PETAL,
        True,
    )
    poly(
        canvas,
        [
            (x - 2, y - 1),
            (x + facing, y - 3),
            (x + 2, y - 2),
            (x + 1, y),
            (x - 1, y + 1),
        ],
        PINK,
    )
    pixels(canvas, [(round(x + facing), round(y - 2))], PETAL)


def draw(canvas, pose):
    phase = pose.phase
    breath = sin(2 * pi * phase)
    sniff = exp(-(((phase - 0.60) / 0.080) ** 2)) + 0.64 * exp(
        -(((phase - 0.74) / 0.047) ** 2)
    )
    bob = -0.65 * breath + 1.65 * sniff
    reach = 0.65 * sniff
    flick = 3.8 * exp(-(((phase - 0.49) / 0.05) ** 2)) - 1.4 * exp(
        -(((phase - 0.56) / 0.043) ** 2)
    )
    back = -0.8 * breath
    bob += 5 * pose.coil - 3 * pose.thrust + 3 * pose.recoil + 7 * pose.fall
    reach += 9 * pose.thrust - 5 * pose.coil - 4 * pose.recoil
    flick -= 5 * pose.coil + 6 * pose.thrust + 12 * pose.fall
    back += 4 * pose.coil + 4 * pose.fall
    twig = 0.55 * sin(2 * pi * phase - 0.85)

    def draw_leg(points, color, outline=False):
        poly(canvas, move_limb(points, foot, 39, 51), color, outline)

    def leg_line(points, widths, color):
        ribbon(canvas, move_limb(points, foot, 39, 51), widths, color)

    def leg_pixels(points, color):
        pixels(canvas, move_limb(points, foot, 39, 51), color)

    # The far legs follow the opposite gallop beats from the near legs.
    foot = pose.foot(0.5, 6, 5, tuck_x=6)
    draw_leg(
        [
            (24, 39),
            (30, 40),
            (30, 44),
            (23, 49),
            (28, 50),
            (28, 52),
            (20, 52),
            (18, 50),
            (21, 45),
        ],
        SHADOW,
        True,
    )
    foot = pose.foot(0.25, 7, 5, tuck_x=-5)
    draw_leg(
        [
            (42, 39),
            (47, 40),
            (50, 49),
            (55, 50),
            (55, 52),
            (48, 52),
            (46, 50),
            (44, 45),
        ],
        SHADOW,
        True,
    )
    # A forked twig tail and a lean, hunched runner silhouette.
    poly(
        canvas,
        [
            (22, 40 + back),
            (15, 40 + back),
            (11, 36 + back),
            (12, 31 + back),
            (16, 34 + back),
            (16, 30 + back),
            (20, 35 + back),
            (24, 35 + back),
        ],
        MID,
        True,
    )
    poly(
        canvas,
        [
            (13, 33 + back),
            (17, 36 + back),
            (17, 33 + back),
            (21, 36 + back),
            (22, 38 + back),
            (17, 38 + back),
        ],
        LIGHT,
    )
    poly(
        canvas,
        [
            (19, 37 + back),
            (22, 33 + back),
            (25, 33 + back),
            (27, 31 + back),
            (33, 33 + back),
            (38, 34 + bob / 2),
            (44, 33 + bob / 2),
            (49, 31 + bob),
            (53, 36 + bob),
            (51, 42 + bob),
            (46, 45),
            (36, 46),
            (29, 47),
            (21, 44),
            (18, 40),
        ],
        MID,
        True,
    )
    poly(
        canvas,
        [
            (19, 37 + back),
            (22, 35 + back),
            (27, 32 + back),
            (30, 33 + back),
            (31, 35 + back),
            (36, 36),
            (32, 39),
            (24, 41),
            (19, 40),
        ],
        LIGHT,
    )
    poly(
        canvas,
        [
            (22, 35 + back),
            (27, 33 + back),
            (29, 33 + back),
            (24, 37 + back),
            (21, 38 + back),
        ],
        PALE,
    )
    poly(
        canvas,
        [
            (39, 36 + bob / 2),
            (45, 33 + bob / 2),
            (49, 32 + bob),
            (49, 37 + bob),
            (47, 40),
            (40, 43),
            (34, 42),
        ],
        LIGHT,
    )
    poly(
        canvas,
        [
            (30, 39),
            (36, 40),
            (40, 39),
            (46, 36 + bob / 2),
            (43, 40),
            (38, 42),
            (32, 42),
        ],
        MID,
    )
    ribbon(canvas, [(24, 41), (27, 43), (33, 44), (41, 43), (46, 41)], [1] * 5, SHADOW)
    ribbon(canvas, [(27, 34 + back), (25, 37 + back), (23, 38 + back)], [1] * 3, MID)
    ribbon(
        canvas, [(34, 36 + back), (36, 37), (40, 36), (44, 35 + bob / 2)], [1] * 4, PALE
    )
    ribbon(canvas, [(37, 39), (41, 38), (46, 36 + bob / 2)], [1] * 3, SHADOW)

    # Layered bark plates break into twig toes and small heel spurs.
    foot = pose.foot(0, 7, 6, tuck_x=7)
    draw_leg(
        [
            (24, 36 + back),
            (31, 36 + back),
            (34, 41),
            (31, 44),
            (27, 47),
            (26, 48),
            (28, 49),
            (30, 49),
            (31, 48),
            (34, 50),
            (34, 52),
            (25, 52),
            (22, 51),
            (22, 48),
            (23, 47),
            (25, 43),
            (23, 41),
        ],
        MID,
        True,
    )
    draw_leg(
        [
            (24, 38 + back),
            (28, 37 + back),
            (32, 40),
            (30, 42),
            (27, 43),
            (24, 47),
            (25, 43),
            (24, 41),
        ],
        LIGHT,
    )
    leg_line([(28, 39), (28, 41), (26, 43)], [1] * 3, MID)
    draw_leg([(24, 48), (24, 50), (27, 51), (32, 51), (31, 50), (27, 50)], LIGHT)
    leg_pixels([(28, 50), (31, 50), (33, 51)], PALE)
    foot = pose.foot(0.75, 8, 6, tuck_x=-7)
    draw_leg(
        [
            (44, 38 + bob),
            (49, 38 + bob),
            (51, 42),
            (49, 47),
            (50, 49),
            (52, 50),
            (55, 49),
            (56, 50),
            (58, 50),
            (59, 52),
            (49, 52),
            (46, 50),
            (45, 46),
            (46, 44),
            (43, 41),
        ],
        MID,
        True,
    )
    draw_leg(
        [(46, 40 + bob), (49, 41 + bob), (48, 46), (48, 49), (46, 48), (46, 44)], LIGHT
    )
    leg_line([(47, 42 + bob), (48, 45), (47, 47)], [1] * 3, MID)
    draw_leg([(48, 49), (51, 51), (57, 51), (55, 50), (52, 50)], LIGHT)
    leg_pixels([(52, 50), (55, 51), (58, 51)], PALE)

    # A single branching shoot marks the Bloom family.
    ribbon(
        canvas,
        [
            (29, 34 + back),
            (28, 29 + back),
            (25 + twig, 24 + back),
            (24 + twig, 21 + back),
        ],
        [3, 2, 2, 1],
        MID,
        True,
    )
    ribbon(
        canvas,
        [(28, 28 + back), (31 + twig, 24 + back), (33 + twig, 23 + back)],
        [2, 2, 1],
        MID,
        True,
    )
    ribbon(
        canvas,
        [(26, 26 + back), (23 + twig, 25 + back), (21 + twig, 25 + back)],
        [2, 2, 1],
        MID,
        True,
    )
    ribbon(
        canvas,
        [
            (29, 33 + back),
            (28, 29 + back),
            (26 + twig, 25 + back),
            (24 + twig, 22 + back),
        ],
        [1, 1, 1, 1],
        LIGHT,
    )
    bud(canvas, 24 + twig, 21 + back, -1)
    bud(canvas, 33 + twig, 23 + back, 1)
    bud(canvas, 21 + twig, 25 + back, -1)

    # Two dry leaf-shaped ears flex independently.
    poly(
        canvas,
        [
            (47, 29),
            (43, 22),
            (42, 17),
            (43, 16),
            (44, 11),
            (47, 16),
            (48, 22),
            (51, 26),
            (51, 30),
        ],
        MID,
        True,
        dx=reach,
        dy=bob,
    )
    poly(
        canvas,
        [(44, 15), (46, 18), (47, 23), (49, 26), (47, 25), (45, 22)],
        LIGHT,
        dx=reach,
        dy=bob,
    )
    poly(
        canvas,
        [
            (51, 29 + bob),
            (47, 23 + bob),
            (44 + flick, 16 + bob),
            (43 + flick, 12 + bob),
            (46 + flick, 12 + bob),
            (49 + flick * 0.7, 15 + bob),
            (51 + flick * 0.7, 15 + bob),
            (54 + flick * 0.7, 19 + bob),
            (55, 24 + bob),
            (55, 29 + bob),
        ],
        LIGHT,
        True,
        dx=reach,
    )
    poly(
        canvas,
        [
            (45 + flick, 13 + bob),
            (49 + flick * 0.8, 15 + bob),
            (53 + flick * 0.6, 20 + bob),
            (54, 25 + bob),
            (52, 25 + bob),
            (50, 21 + bob),
            (47 + flick * 0.7, 17 + bob),
        ],
        MID,
        dx=reach,
    )
    ribbon(
        canvas,
        [
            (46 + flick, 14 + bob),
            (50 + flick * 0.7, 17 + bob),
            (52 + flick * 0.6, 21 + bob),
        ],
        [1, 1, 1],
        SHADOW,
        dx=reach,
    )
    pixels(
        canvas,
        [
            (round(47 + flick + reach), round(14 + bob)),
            (round(54 + reach), round(21 + bob)),
        ],
        PALE,
    )

    # A carved face plate with a dark eye recess and a pinpoint coral glint.
    poly(
        canvas,
        [
            (46, 29),
            (50, 26),
            (56, 26),
            (58, 28),
            (61, 28),
            (63, 33),
            (67, 34),
            (68, 36),
            (66, 39),
            (62, 39),
            (60, 42),
            (54, 43),
            (52, 41),
            (48, 40),
            (45, 37),
            (43, 36),
        ],
        MID,
        True,
        dx=reach,
        dy=bob,
    )
    poly(
        canvas,
        [
            (48, 29),
            (53, 27),
            (57, 28),
            (61, 30),
            (61, 33),
            (57, 33),
            (54, 35),
            (53, 39),
            (50, 40),
            (47, 38),
            (46, 35),
        ],
        LIGHT,
        dx=reach,
        dy=bob,
    )
    poly(
        canvas,
        [(52, 28), (55, 28), (59, 29), (61, 31), (56, 30), (52, 31), (48, 33)],
        PALE,
        dx=reach,
        dy=bob,
    )
    poly(
        canvas,
        [
            (60, 34),
            (63, 34),
            (67, 35),
            (67, 36),
            (64, 37),
            (61, 37),
            (59, 40),
            (56, 41),
            (55, 39),
        ],
        LIGHT,
        dx=reach,
        dy=bob,
    )
    poly(
        canvas,
        [(62, 34), (65, 35), (65, 36), (62, 36), (61, 37), (59, 38), (59, 37)],
        PALE,
        dx=reach,
        dy=bob,
    )
    poly(
        canvas,
        [(65, 34), (67, 34), (68, 35), (67, 36), (65, 36), (64, 35)],
        SHADOW,
        dx=reach,
        dy=bob,
    )
    poly(
        canvas,
        [(61, 38), (65, 37), (65, 38), (62, 39), (60, 39)],
        SHADOW,
        dx=reach,
        dy=bob,
    )
    if 0.33 < phase < 0.395:
        poly(
            canvas,
            [(54, 33), (60, 31), (61, 32), (60, 33), (56, 34)],
            SOCKET,
            dx=reach,
            dy=bob,
        )
    else:
        poly(
            canvas,
            [(54, 33), (56, 31), (60, 31), (61, 32), (60, 34), (57, 35), (55, 34)],
            SOCKET,
            dx=reach,
            dy=bob,
        )
        pixels(
            canvas,
            [
                (round(57 + reach), round(33 + bob)),
                (round(58 + reach), round(33 + bob)),
            ],
            PINK,
        )
        pixels(canvas, [(round(59 + reach), round(32 + bob))], CORE)
    ribbon(
        canvas,
        [(49, 32), (50, 34), (49, 36), (51, 38), (50, 39)],
        [1] * 5,
        MID,
        dx=reach,
        dy=bob,
    )
    pixels(
        canvas,
        [(round(47 + reach), round(34 + bob)), (round(53 + reach), round(38 + bob))],
        PALE,
    )
