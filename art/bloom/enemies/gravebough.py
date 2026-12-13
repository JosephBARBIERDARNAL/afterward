"""Gravebough’s forked trunk, articulated roots, and sweeping arms."""

from functools import lru_cache
from math import cos, sin, tau

from tinyworld import Material

from .motion import move_limb

OUTLINE = "#211d27"
SHADOW = "#40343a"
BARK = "#594748"
MID = "#6a5653"
TOP = "#978177"
WOOD = "#bfaa98"
MOSS = "#675756"
LEAF = "#816c62"
CAVITY = "#41252f"
ROSE = "#995363"
CORAL = "#d77b84"
PETAL = "#f2ada6"


@lru_cache
def pigment(color):
    return Material([color], rim=False)


def poly(canvas, color, *points):
    canvas.polygon(points, pigment(color), lines=False, outline=False)


def stroke(canvas, color, points, widths):
    canvas.ribbon(points, widths, pigment(color), lines=False, outline=False)


def ellipse(canvas, color, x, y, rx, ry):
    canvas.ellipse((x, y), (rx, ry), pigment(color), lines=False, outline=False)


def flower(canvas, x, y, size, bright=True):
    poly(
        canvas,
        CAVITY,
        (x - size - 1, y),
        (x - size, y - 2),
        (x - 1, y - 2),
        (x, y - size - 1),
        (x + 2, y - size),
        (x + 2, y - 2),
        (x + size, y - 1),
        (x + size + 1, y + 1),
        (x + 2, y + 2),
        (x + 1, y + size),
        (x - 2, y + size),
        (x - 2, y + 2),
        (x - size, y + 2),
    )
    ellipse(canvas, ROSE, x - 1, y + 1, size, 2)
    ellipse(canvas, CORAL, x + 1, y, max(2, size - 1), 2)
    ellipse(canvas, PETAL if bright else CORAL, x, y - 2, 1, 2)
    ellipse(canvas, "#f7d8c6", x + 1, y, 1, 1)


def draw(canvas, pose):
    phase = pose.phase
    breath = (1 - cos(tau * phase)) / 2
    lift = round(2.4 * breath + 3 * pose.coil - 9 * pose.thrust - 13 * pose.fall)
    lean = round(1.3 * breath - 4 * pose.coil + 8 * pose.thrust - 6 * pose.recoil)

    def trunk(points):
        return [(x + lean, y - lift) for x, y in points]

    def crown(points):
        return [
            (
                x
                + lean
                + round((27 - min(27, y)) * pose.fall / 3)
                + round(max(0, 27 - y) / 15 * sin(tau * phase - 0.6)),
                y - lift,
            )
            for x, y in points
        ]

    def limb(color, *points):
        moved = move_limb(points, wrist, upper, lower)
        if angle:
            sx, sy = shoulder
            c, s = cos(angle), sin(angle)
            moved = [
                (sx + (x - sx) * c + (y - sy) * s, sy - (x - sx) * s + (y - sy) * c)
                for x, y in moved
            ]
        poly(canvas, color, *moved)

    step_x, step_y = pose.foot(0, 6, 2)
    wrist = (
        step_x + 21 * pose.thrust,
        step_y + 5 * pose.thrust + 5 * pose.fall,
    )
    upper, lower = 33, 54
    shoulder = trunk([(63, 34)])[0]
    angle = 1.65 * pose.coil + (1.75 + 0.44 * sin(tau * phase)) * pose.reach
    # The far arm is its own crooked branch, with air under the elbow.
    limb(
        OUTLINE,
        *trunk([(54, 32), (63, 29), (72, 33), (78, 39), (79, 45)]),
        (83, 52),
        (86, 54),
        (87, 58),
        (85, 62),
        (79, 64),
        (73, 63),
        (68, 60),
        (69, 57),
        (74, 55),
        (69, 46),
        (65, 43),
        *trunk([(57, 44), (53, 40)]),
    )
    limb(
        BARK,
        *trunk([(58, 34), (64, 32), (70, 35), (76, 40), (76, 45)]),
        (80, 52),
        (84, 55),
        (84, 58),
        (82, 60),
        (77, 60),
        (73, 58),
        (76, 56),
        (72, 47),
        (67, 42),
        *trunk([(57, 41), (56, 38)]),
    )
    limb(
        MID,
        *trunk([(64, 33), (70, 35), (75, 40), (76, 45)]),
        (79, 52),
        (78, 54),
        (75, 51),
        (72, 44),
        (70, 41),
    )
    limb(SHADOW, (76, 57), (79, 57), (81, 60), (78, 61), (77, 59))

    wrist = pose.foot(0.5, 8, 6, tuck_x=-5)
    upper, lower = 55, 71
    angle = 0
    # Forked feet are grounded, with a clear opening between the root legs.
    limb(
        OUTLINE,
        *trunk([(47, 54), (55, 50), (64, 52), (67, 58)]),
        (69, 64),
        (75, 66),
        (79, 66),
        (83, 71),
        (81, 74),
        (73, 74),
        (69, 73),
        (65, 75),
        (59, 73),
        (54, 74),
        (51, 72),
        (52, 68),
        (57, 66),
        (54, 62),
        *trunk([(50, 60)]),
    )
    limb(
        BARK,
        *trunk([(53, 55), (60, 54), (64, 57)]),
        (66, 65),
        (71, 68),
        (76, 68),
        (81, 71),
        (79, 72),
        (73, 72),
        (69, 71),
        (65, 73),
        (61, 71),
        (55, 72),
        (55, 70),
        (60, 68),
        (59, 64),
    )
    limb(
        MID,
        *trunk([(56, 56), (60, 55), (62, 58)]),
        (63, 65),
        (68, 69),
        (67, 71),
        (62, 70),
        (62, 66),
        (58, 62),
    )
    wrist = pose.foot(0, 9, 6, tuck_x=6)
    upper, lower = 55, 71
    limb(
        OUTLINE,
        *trunk([(35, 50), (44, 54), (49, 58), (44, 64)]),
        (39, 67),
        (40, 70),
        (39, 74),
        (32, 75),
        (28, 73),
        (24, 75),
        (19, 74),
        (17, 72),
        (19, 69),
        (24, 67),
        (26, 63),
        (29, 58),
        *trunk([(29, 54)]),
    )
    limb(
        BARK,
        *trunk([(34, 54), (43, 57), (44, 61)]),
        (38, 65),
        (36, 68),
        (37, 71),
        (32, 72),
        (29, 70),
        (24, 73),
        (20, 72),
        (21, 70),
        (26, 68),
        (28, 63),
        (31, 59),
    )
    limb(
        MID,
        *trunk([(34, 55), (39, 56), (41, 59)]),
        (38, 62),
        (35, 65),
        (33, 68),
        (30, 69),
        (31, 65),
        (32, 61),
    )

    # The crown is one continuous tree outline, split into three clear boughs.
    poly(
        canvas,
        OUTLINE,
        *crown(
            [
                (34, 48),
                (31, 41),
                (33, 33),
                (34, 29),
                (28, 27),
                (22, 22),
                (19, 17),
                (14, 15),
                (11, 10),
                (14, 9),
                (18, 12),
                (21, 12),
                (22, 8),
                (21, 5),
                (24, 4),
                (27, 9),
                (26, 15),
                (29, 20),
                (35, 22),
                (38, 24),
                (41, 21),
                (43, 16),
                (40, 11),
                (39, 5),
                (42, 3),
                (44, 10),
                (48, 13),
                (49, 18),
                (47, 24),
                (53, 22),
                (57, 18),
                (58, 14),
                (57, 9),
                (59, 5),
                (62, 6),
                (62, 11),
                (65, 14),
                (70, 12),
                (73, 7),
                (76, 6),
                (76, 10),
                (72, 16),
                (66, 19),
                (63, 22),
                (61, 27),
                (63, 30),
                (64, 38),
                (66, 44),
                (67, 51),
                (64, 57),
                (60, 61),
                (55, 60),
                (50, 64),
                (44, 62),
                (41, 60),
                (36, 61),
                (32, 57),
                (31, 53),
            ]
        ),
    )
    poly(
        canvas,
        BARK,
        *crown(
            [
                (36, 48),
                (34, 41),
                (36, 32),
                (36, 29),
                (28, 25),
                (24, 21),
                (21, 16),
                (16, 14),
                (14, 11),
                (18, 14),
                (22, 14),
                (24, 9),
                (24, 7),
                (25, 10),
                (24, 15),
                (27, 21),
                (33, 24),
                (38, 27),
                (42, 23),
                (45, 17),
                (42, 11),
                (41, 6),
                (43, 11),
                (46, 14),
                (47, 18),
                (45, 26),
                (52, 25),
                (58, 20),
                (60, 14),
                (59, 9),
                (60, 7),
                (60, 11),
                (64, 16),
                (69, 15),
                (73, 12),
                (75, 8),
                (74, 12),
                (71, 15),
                (65, 18),
                (62, 22),
                (59, 28),
                (61, 32),
                (61, 39),
                (64, 45),
                (64, 51),
                (62, 55),
                (58, 58),
                (54, 57),
                (50, 61),
                (45, 59),
                (42, 57),
                (37, 59),
                (34, 56),
                (34, 51),
            ]
        ),
    )
    poly(
        canvas,
        MID,
        *crown(
            [
                (31, 25),
                (27, 22),
                (24, 18),
                (25, 16),
                (28, 21),
                (36, 24),
                (39, 27),
                (42, 25),
                (44, 19),
                (45, 17),
                (45, 22),
                (43, 28),
                (40, 33),
                (39, 41),
                (36, 48),
                (37, 51),
                (39, 55),
                (37, 57),
                (35, 54),
                (35, 47),
                (37, 40),
                (37, 32),
                (36, 29),
            ]
        ),
    )
    poly(
        canvas,
        TOP,
        *crown(
            [
                (27, 21),
                (29, 21),
                (34, 24),
                (38, 26),
                (41, 25),
                (40, 28),
                (37, 29),
                (33, 26),
                (29, 24),
            ]
        ),
    )
    poly(
        canvas,
        MID,
        *crown(
            [
                (59, 22),
                (62, 18),
                (67, 16),
                (70, 15),
                (69, 17),
                (65, 19),
                (62, 23),
                (59, 29),
                (59, 33),
                (58, 37),
                (59, 43),
                (57, 49),
                (55, 51),
                (55, 47),
                (56, 43),
                (55, 38),
                (57, 33),
                (56, 30),
                (54, 28),
            ]
        ),
    )
    poly(
        canvas,
        TOP,
        *crown([(58, 22), (60, 18), (64, 16), (67, 16), (65, 18), (62, 19), (60, 23)]),
    )
    poly(
        canvas,
        SHADOW,
        *trunk(
            [
                (45, 30),
                (49, 29),
                (48, 34),
                (45, 39),
                (45, 44),
                (49, 51),
                (48, 57),
                (46, 59),
                (46, 54),
                (42, 49),
                (42, 42),
                (43, 37),
            ]
        ),
    )
    poly(
        canvas,
        MID,
        *trunk(
            [
                (44, 31),
                (47, 29),
                (48, 30),
                (45, 33),
                (43, 38),
                (42, 42),
                (40, 43),
                (41, 37),
            ]
        ),
    )
    poly(
        canvas,
        TOP,
        *trunk([(43, 33), (46, 30), (47, 30), (45, 33), (43, 36), (42, 36)]),
    )
    poly(
        canvas,
        SHADOW,
        *trunk(
            [
                (58, 40),
                (60, 41),
                (61, 46),
                (60, 51),
                (58, 54),
                (54, 55),
                (54, 53),
                (57, 50),
                (58, 45),
            ]
        ),
    )
    poly(
        canvas,
        MID,
        *trunk([(47, 52), (50, 54), (50, 59), (49, 61), (48, 59), (48, 55)]),
    )
    poly(
        canvas,
        MID,
        *trunk([(61, 46), (63, 46), (62, 51), (59, 56), (57, 56), (60, 52)]),
    )

    # An old cut branch shows pale end-grain on the forward rim of the trunk.
    poly(
        canvas,
        SHADOW,
        *trunk(
            [
                (56, 24),
                (62, 23),
                (67, 25),
                (69, 28),
                (68, 32),
                (64, 35),
                (60, 34),
                (56, 30),
            ]
        ),
    )
    poly(
        canvas,
        TOP,
        *trunk(
            [
                (62, 24),
                (66, 25),
                (68, 28),
                (67, 31),
                (64, 33),
                (61, 32),
                (59, 29),
                (60, 26),
            ]
        ),
    )
    poly(
        canvas,
        WOOD,
        *trunk(
            [
                (63, 25),
                (66, 26),
                (67, 28),
                (66, 31),
                (64, 32),
                (62, 31),
                (60, 28),
                (61, 26),
            ]
        ),
    )
    poly(
        canvas,
        MID,
        *trunk([(63, 26), (65, 26), (66, 28), (65, 30), (63, 31), (62, 29), (62, 27)]),
    )
    poly(canvas, WOOD, *trunk([(64, 27), (65, 28), (64, 30), (63, 29), (63, 28)]))

    # Two eyes and a mouth are cavities in the same continuous bark surface.
    poly(
        canvas,
        SHADOW,
        *trunk([(49, 35), (51, 33), (56, 32), (58, 34), (57, 38), (53, 40), (49, 38)]),
    )
    poly(
        canvas,
        OUTLINE,
        *trunk([(50, 35), (54, 34), (57, 34), (56, 37), (52, 38), (50, 37)]),
    )
    poly(
        canvas,
        TOP,
        *trunk([(49, 34), (53, 32), (57, 32), (58, 33), (54, 34), (51, 35), (49, 35)]),
    )
    poly(
        canvas,
        OUTLINE,
        *trunk([(60, 35), (62, 34), (64, 34), (64, 36), (62, 38), (60, 37)]),
    )
    blink = 0.67 < phase < 0.77
    if not blink:
        poly(canvas, CORAL, *trunk([(53, 36), (56, 35), (56, 36), (54, 37), (53, 37)]))
        poly(canvas, PETAL, *trunk([(55, 35), (56, 35), (56, 36), (55, 36)]))
        poly(canvas, CORAL, *trunk([(62, 35), (63, 35), (63, 36), (62, 37)]))
    poly(
        canvas,
        OUTLINE,
        *trunk([(55, 43), (57, 41), (60, 41), (62, 43), (61, 46), (59, 44), (56, 45)]),
    )
    poly(canvas, TOP, *trunk([(57, 39), (59, 38), (60, 40), (59, 41), (57, 41)]))
    poly(canvas, MID, *trunk([(55, 45), (58, 46), (61, 45), (60, 47), (57, 47)]))

    step_x, step_y = pose.foot(0.5, 7, 2)
    wrist = (
        step_x + 12 * pose.thrust,
        step_y + 6 * pose.thrust + 8 * pose.fall,
    )
    upper, lower = 34, 57
    shoulder = trunk([(33, 34)])[0]
    angle = 0.9 * pose.coil + (1.8 - 0.46 * sin(tau * phase)) * pose.reach
    # The close branch-arm starts broad and splits into blunt, dangling twigs.
    limb(
        OUTLINE,
        *trunk([(36, 29), (40, 32), (40, 38), (36, 45)]),
        (31, 49),
        (30, 55),
        (32, 59),
        (31, 62),
        (28, 62),
        (26, 59),
        (24, 64),
        (21, 64),
        (19, 61),
        (17, 62),
        (14, 60),
        (14, 56),
        (17, 50),
        (18, 43),
        *trunk([(23, 36), (26, 31), (32, 28)]),
    )
    limb(
        BARK,
        *trunk([(35, 31), (38, 34), (37, 39), (34, 43)]),
        (29, 48),
        (27, 55),
        (29, 59),
        (26, 58),
        (23, 62),
        (21, 61),
        (21, 58),
        (18, 60),
        (16, 59),
        (16, 56),
        (19, 51),
        (21, 43),
        *trunk([(24, 38), (28, 33), (32, 30)]),
    )
    limb(
        MID,
        *trunk([(32, 31), (35, 32), (35, 34), (31, 36), (28, 40)]),
        (25, 46),
        (23, 53),
        (21, 57),
        (19, 57),
        (20, 53),
        (21, 48),
        (23, 42),
        *trunk([(25, 37), (28, 33)]),
    )
    limb(
        TOP,
        *trunk([(28, 34), (32, 32), (34, 32), (33, 34), (30, 35), (27, 38), (25, 38)]),
    )
    limb(
        SHADOW,
        *trunk([(33, 38), (35, 37), (34, 42)]),
        (28, 48),
        (27, 52),
        (25, 54),
        (25, 50),
        (27, 46),
    )
    limb(MID, (26, 54), (27, 56), (28, 59), (26, 58), (24, 59), (24, 57))

    # A few petals mark the living boughs without replacing their silhouettes.
    sx, sy = crown([(30, 22)])[0]
    swing = round(sin(tau * phase - 1.0))
    stroke(
        canvas,
        MOSS,
        [(sx + 2, sy + 3), (sx, sy), (sx + swing, sy - 4)],
        [1.3, 1.1, 0.65],
    )
    poly(
        canvas, LEAF, (sx + 1, sy + 1), (sx + 1, sy - 2), (sx + 5, sy - 2), (sx + 4, sy)
    )
    flower(canvas, sx + swing, sy - 5, 3)
    stroke(
        canvas,
        MOSS,
        [(sx + 2, sy + 1), (sx + 4, sy - 1), (sx + 5, sy - 4)],
        [1.0, 0.8, 0.4],
    )
    ellipse(canvas, ROSE, sx + 5, sy - 4, 1, 1)
    poly(
        canvas,
        CORAL,
        (sx + 4, sy - 5),
        (sx + 5, sy - 5),
        (sx + 5, sy - 4),
        (sx + 4, sy - 4),
    )
    sx, sy = crown([(66, 16)])[0]
    stroke(
        canvas,
        MOSS,
        [(sx - 1, sy + 1), (sx + 2, sy - 2), (sx + 2 + swing, sy - 6)],
        [1.2, 1.1, 0.65],
    )
    poly(
        canvas, LEAF, (sx + 1, sy - 3), (sx - 2, sy - 3), (sx - 3, sy - 5), (sx, sy - 5)
    )
    flower(canvas, sx + 2 + swing, sy - 6, 2, False)
    sx, sy = trunk([(35, 51)])[0]
    poly(
        canvas,
        MOSS,
        (sx, sy + 1),
        (sx + 3, sy + 2),
        (sx + 2, sy - 1),
        (sx + 4, sy - 3),
        (sx + 1, sy - 2),
    )
    flower(canvas, sx + 4, sy - 2, 2, False)
