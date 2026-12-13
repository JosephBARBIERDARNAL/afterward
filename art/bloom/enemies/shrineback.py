"""The Shrineback’s overlapping bark plates and two root tripods."""

from functools import cache
from math import cos, sin, tau

from tinyworld import Material

INK = "#211d27"
SHADOW = "#40343a"
BARK = "#6a5653"
BARK_LIGHT = "#978177"
ROCK_DARK = "#534047"
ROCK = "#6a5653"
ROCK_LIGHT = "#978177"
CHALK = "#bfaa98"
DEAD_MOSS = "#865861"
CORAL_DARK = "#a85369"
CORAL = "#d77b84"
PETAL = "#f2ada6"
SOCKET = "#41252f"


@cache
def pigment(color):
    return Material([color], rim=False)


def fill(canvas, color, points):
    canvas.polygon(points, pigment(color), lines=False, outline=False)


def draw(canvas, pose):
    phase = pose.phase
    breath = (1 - cos(tau * phase)) / 2
    body = round(
        2 * breath + 3 * pose.thrust - 7 * pose.coil - 9 * pose.fall - 3 * pose.recoil
    )
    opening = round(6 * breath**1.6 + 4 * pose.thrust - 3 * pose.coil - 3 * pose.fall)
    turn = round(2 * sin(tau * (phase - 0.13)))
    blink = 0.28 < phase < 0.34
    thrust = round(14 * pose.thrust - 5 * pose.coil - 7 * pose.recoil)
    front = round(sin(tau * (phase - 0.12)))

    def poly(color, points, dx=0, dy=0):
        fill(canvas, color, [(x + dx, y + dy) for x, y in points])

    def points(color, coords, dx=0, dy=0):
        canvas.pixels(
            [(x + dx, y + dy) for x, y in coords],
            pigment(color),
            lines=False,
            outline=False,
        )

    # Far-side roots.
    for leg, (hip, knee, foot) in enumerate(
        [
            ((34, 49), (30, 58), (29, 69)),
            ((49, 50), (50, 59), (51, 71)),
            ((62, 48), (71, 58), (71, 70)),
        ]
    ):
        hx, hy = hip
        kx, ky = knee
        dx, dy = pose.foot(0.5 + 0.5 * leg, 5, 4, tuck_x=-2)
        fx, fy = foot[0] + dx, foot[1] + dy
        kx, ky = kx + dx // 2, ky + dy // 2
        poly(
            INK,
            [
                (hx - 3, hy - body),
                (hx + 3, hy - body),
                (kx + 3, ky),
                (fx + 1, fy - 3),
                (fx + 5, fy),
                (fx - 2, fy),
                (kx - 3, ky + 1),
            ],
        )
        poly(
            SHADOW,
            [
                (hx - 1, hy + 2 - body),
                (hx + 1, hy + 2 - body),
                (kx + 1, ky),
                (fx, fy - 2),
                (fx - 1, fy - 3),
                (kx - 2, ky),
            ],
        )

    # Segmented bark body and the front neck below the stone brows.
    poly(
        INK,
        [
            (21, 46),
            (29, 38),
            (50, 37),
            (61, 43),
            (70, 43),
            (75, 49),
            (71, 56),
            (60, 61),
            (38, 61),
            (24, 56),
        ],
        dy=-body,
    )
    poly(
        BARK,
        [
            (23, 47),
            (30, 40),
            (49, 39),
            (62, 45),
            (68, 45),
            (73, 49),
            (70, 54),
            (59, 59),
            (38, 59),
            (26, 55),
        ],
        dy=-body,
    )
    poly(
        ROCK_DARK,
        [
            (26, 54),
            (35, 57),
            (51, 56),
            (61, 53),
            (70, 52),
            (69, 55),
            (59, 59),
            (38, 59),
        ],
        dy=-body,
    )
    for x, y in [(33, 47), (42, 48), (50, 48), (58, 46)]:
        poly(SHADOW, [(x, y), (x + 2, y + 3), (x + 1, y + 7), (x - 1, y + 5)], dy=-body)
        points(BARK_LIGHT, [(x + 1, y + 2), (x + 2, y + 4)], dy=-body)

    # The rear and front layers stay clamped and hold the shrine silhouette.
    def tile(x, y, width, drop):
        def shape(color, coords):
            poly(color, coords, x, y)

        shape(
            INK,
            [
                (0, 0),
                (5, 3),
                (12, 2),
                (width - 11, 0),
                (width - 5, -2),
                (width, -5),
                (width - 1, 0),
                (width - 4, 4),
                (width - 11, 7),
                (width - 12, 7 + drop),
                (17, 7 + drop),
                (10, 4),
                (4, 4),
            ],
        )
        shape(
            ROCK_DARK,
            [
                (3, 2),
                (8, 4),
                (width - 3, 1),
                (width - 6, 4),
                (width - 12, 6),
                (width - 13, 6 + drop),
                (18, 6 + drop),
                (12, 5),
                (7, 5),
            ],
        )
        shape(
            ROCK,
            [
                (2, 1),
                (6, 3),
                (12, 3),
                (width - 9, 0),
                (width - 2, -3),
                (width - 4, 1),
                (width - 10, 3),
                (13, 5),
                (6, 4),
            ],
        )
        shape(
            ROCK_LIGHT,
            [
                (3, 2),
                (7, 3),
                (13, 3),
                (width - 9, 0),
                (width - 3, -2),
                (width - 7, 1),
                (13, 4),
                (7, 4),
            ],
        )
        shape(CHALK, [(6, 3), (13, 3), (20, 2), (23, 2), (21, 3), (12, 4)])
        shape(
            SHADOW,
            [
                (14, 5),
                (23, 4),
                (width - 13, 3),
                (width - 9, 2),
                (width - 12, 4),
                (24, 5),
                (19, 7),
                (20, 8),
                (18, 8),
                (17, 6),
            ],
        )
        if width >= 40:
            shape(
                SHADOW,
                [
                    (31, 4),
                    (33, 3),
                    (35, 3),
                    (33, 5),
                    (34, 7),
                    (32, 7),
                    (32, 5),
                    (29, 6),
                    (25, 6),
                ],
            )
            points(BARK_LIGHT, [(23, 7), (24, 7), (28, 6), (29, 6), (34, 6)], x, y)
        points(DEAD_MOSS, [(21, 5), (22, 6), (23, 6), (25, 5)], x, y)

    tile(15, 39 - body, 33, 3)
    tile(42, 42 - body, 31, 2)
    tile(30, 35 - body, 40, 4)

    # Internal tendrils move with the plate and remain attached.
    poly(
        CORAL_DARK,
        [
            (40, 35 - body),
            (43, 30 - body - opening),
            (45, 28 - body - opening),
            (46, 31 - body - opening),
            (45, 36 - body),
            (43, 38 - body),
        ],
    )
    poly(
        BARK_LIGHT,
        [
            (47, 36 - body),
            (50, 29 - body - opening),
            (51, 30 - body - opening),
            (50, 36 - body),
            (49, 38 - body),
        ],
    )
    if opening >= 2:
        tip_y = 32 - body - opening
        poly(
            CORAL_DARK,
            [
                (50, 36 - body),
                (52, tip_y),
                (55 + turn, tip_y - 2),
                (57 + turn, tip_y),
                (55, 34 - body),
                (54, 36 - body),
            ],
        )
        points(
            CORAL,
            [
                (55 + turn, tip_y - 1),
                (56 + turn, tip_y),
                (52, tip_y + 2),
                (44, tip_y + 1),
            ],
        )
        points(PETAL, [(55 + turn, tip_y - 2)])
        poly(
            DEAD_MOSS,
            [
                (42, 36 - body),
                (39, tip_y + 2),
                (36, tip_y),
                (39, tip_y + 1),
                (43, 34 - body),
                (44, 36 - body),
            ],
        )
        points(CORAL, [(38, tip_y + 2), (39, tip_y + 2)])

    lift = -body - opening
    tile(22, 28 + lift, 49, 2)
    poly(
        ROCK,
        [(32, 29), (34, 24), (37, 22), (54, 21), (58, 23), (59, 27), (52, 29)],
        dy=lift,
    )
    poly(
        INK,
        [
            (32, 30),
            (32, 26),
            (35, 22),
            (49, 20),
            (55, 20),
            (58, 22),
            (55, 22),
            (49, 21),
            (36, 24),
            (34, 27),
            (34, 29),
        ],
        dy=lift,
    )
    poly(
        ROCK_LIGHT,
        [
            (35, 25),
            (38, 23),
            (49, 22),
            (56, 22),
            (57, 24),
            (51, 24),
            (43, 25),
            (40, 27),
            (35, 26),
        ],
        dy=lift,
    )
    poly(
        ROCK_DARK,
        [
            (36, 27),
            (40, 26),
            (43, 26),
            (46, 24),
            (53, 24),
            (56, 23),
            (56, 24),
            (53, 25),
            (47, 25),
            (44, 27),
            (45, 29),
            (43, 29),
            (42, 27),
            (39, 28),
            (36, 28),
        ],
        dy=lift,
    )
    points(SHADOW, [(39, 24), (40, 24), (42, 25), (53, 23), (54, 22)], dy=lift)
    points(CHALK, [(32, 28), (35, 27), (44, 28), (47, 26), (49, 26)], dy=lift)
    points(CHALK, [(40, 23), (41, 23), (47, 22), (48, 22), (49, 22)], dy=lift)
    points(
        DEAD_MOSS,
        [
            (58, 26),
            (58, 27),
            (59, 27),
            (60, 28),
            (61, 28),
            (47, 29),
            (48, 29),
            (48, 28),
            (49, 28),
        ],
        dy=lift,
    )
    points(CORAL_DARK, [(57, 26), (58, 27), (60, 27)], dy=lift)
    points(CORAL, [(59, 26)], dy=lift)

    # Coral buds keep growing from the same knot as the bark plate moves.
    sprig_y = lift + 4
    sway = round(sin(tau * (phase - 0.18)))
    poly(
        INK,
        [
            (48, 19),
            (47, 17),
            (44 + sway, 13),
            (45 + sway, 12),
            (49, 16),
            (50, 12),
            (53 + sway, 10),
            (54 + sway, 12),
            (52, 14),
            (52, 17),
            (56 + sway, 15),
            (57 + sway, 16),
            (53, 18),
            (52, 19),
            (54, 19),
        ],
        dy=sprig_y,
    )
    poly(
        BARK_LIGHT,
        [
            (49, 19),
            (48, 17),
            (45 + sway, 14),
            (49, 16),
            (50, 18),
            (51, 13),
            (53 + sway, 11),
            (52, 14),
            (52, 18),
            (55 + sway, 16),
            (52, 18),
            (51, 19),
        ],
        dy=sprig_y,
    )
    for x, y in [(44 + sway, 13), (53 + sway, 10), (57 + sway, 16)]:
        poly(
            CORAL_DARK,
            [(-3, 0), (-2, -2), (1, -2), (2, 0), (1, 2), (-1, 2)],
            x,
            y + sprig_y,
        )
        poly(
            CORAL,
            [(-2, 0), (-1, -2), (1, -2), (2, -1), (0, 1), (-1, 1)],
            x,
            y + sprig_y,
        )
        points(PETAL, [(-1, -1), (0, -2)], x, y + sprig_y)

    # Root limbs brace into the ground while their upper joints breathe.
    for leg, (hip, knee, foot) in enumerate(
        [
            ((31, 50), (21, 57), (16, 71)),
            ((44, 55), (36, 62), (30, 73)),
            ((61, 52), (64, 61), (57, 73)),
        ]
    ):
        hx, hy = hip
        kx, ky = knee
        dx, dy = pose.foot(0.5 * leg, 6, 5, tuck_x=3)
        fx, fy = foot[0] + dx, foot[1] + dy
        kx, ky = kx + dx // 2, ky + dy // 2
        poly(
            INK,
            [
                (hx - 3, hy - 4 - body),
                (hx + 4, hy - 3 - body),
                (hx + 5, hy + 1 - body),
                (kx + 3, ky + 2),
                (fx + 3, fy - 3),
                (fx + 7, fy - 1),
                (fx + 7, fy),
                (fx - 2, fy),
                (fx - 1, fy - 4),
                (kx - 2, ky + 2),
                (kx - 4, ky - 1),
            ],
        )
        poly(
            BARK,
            [
                (hx - 2, hy - 3 - body),
                (hx + 3, hy - 2 - body),
                (hx + 3, hy - body),
                (kx + 2, ky + 1),
                (fx + 1, fy - 2),
                (fx + 3, fy - 1),
                (fx - 1, fy - 1),
                (fx, fy - 4),
                (kx - 1, ky + 1),
                (kx - 3, ky - 1),
            ],
        )
        poly(
            ROCK_LIGHT,
            [
                (hx - 2, hy - 2 - body),
                (hx + 2, hy - 2 - body),
                (kx + 1, ky - 1),
                (kx - 1, ky),
                (kx - 2, ky - 1),
            ],
        )
        points(BARK_LIGHT, [(kx - 1, ky + 2), (fx, fy - 3)])

    # Flat, right-facing mask and folded front feeler.
    head_y = -body + front + round(5 * pose.thrust)
    if thrust > 0:
        # The neck telescopes from under the front plate as the jaws snap.
        poly(
            INK,
            [
                (62, 46 - body),
                (70 + thrust, 46 + head_y),
                (71 + thrust, 54 + head_y),
                (63, 55 - body),
                (60, 51 - body),
            ],
        )
        poly(
            BARK,
            [
                (64, 47 - body),
                (70 + thrust, 48 + head_y),
                (70 + thrust, 52 + head_y),
                (63, 53 - body),
            ],
        )
    poly(
        INK,
        [
            (65, 47),
            (68, 43),
            (78, 43),
            (82, 45),
            (86, 45),
            (89, 49),
            (88, 52),
            (82, 52),
            (80, 57),
            (75, 59),
            (69, 55),
        ],
        dx=thrust,
        dy=head_y,
    )
    poly(
        ROCK,
        [
            (66, 48),
            (69, 44),
            (77, 44),
            (82, 46),
            (86, 46),
            (88, 49),
            (76, 49),
            (72, 53),
            (69, 53),
        ],
        dx=thrust,
        dy=head_y,
    )
    poly(
        ROCK_LIGHT,
        [
            (69, 47),
            (70, 45),
            (77, 45),
            (82, 47),
            (85, 47),
            (86, 48),
            (76, 47),
            (74, 48),
        ],
        dx=thrust,
        dy=head_y,
    )
    poly(BARK, [(71, 52), (74, 50), (80, 50), (78, 55), (75, 57)], dx=thrust, dy=head_y)
    poly(
        SOCKET,
        [(74, 50), (78, 49), (83, 49), (82, 51), (80, 53), (76, 53)],
        dx=thrust,
        dy=head_y,
    )
    points(CORAL_DARK, [(78, 51), (79, 51), (80, 51)], dx=thrust, dy=head_y)
    if not blink:
        points(PETAL, [(79, 50), (80, 50)], dx=thrust, dy=head_y)
        points(CORAL, [(79, 51)], dx=thrust, dy=head_y)
    poly(
        INK,
        [
            (82, 52),
            (86, 52),
            (92, 54 + front),
            (91, 56 + front),
            (86, 57),
            (86, 56),
            (89, 55 + front),
            (83, 54),
        ],
        dx=thrust,
        dy=head_y,
    )
    points(ROCK, [(85, 53), (86, 53), (89, 54 + front)], dx=thrust, dy=head_y)
    poly(
        SHADOW,
        [
            (74, 57),
            (75, 57),
            (79, 58 + front),
            (82, 57 + front),
            (80, 60 + front),
            (76, 60),
            (73, 58),
        ],
        dx=thrust,
        dy=head_y,
    )
