"""The Glint: a shard of broken window that runs on four silver pins and
snaps with two glass blades. It hops at its mark and leaps onto it."""

from math import cos, sin

from .rig import (
    EYE,
    EYE_CORE,
    GLASS,
    GLASS_DARK,
    GLASS_LIGHT,
    INK,
    SEAM,
    SHEEN,
    SILVER_BODY,
    SILVER_DARK,
    Rig,
    flat,
    glow,
)


def turned(points, angle, pivot=(0.0, 14.0)):
    px, py = pivot
    c, s = cos(angle), sin(angle)
    return [
        (px + (x - px) * c - (y - py) * s, py + (x - px) * s + (y - py) * c)
        for x, y in points
    ]


def draw(canvas, pose):
    rig = Rig(canvas)
    bob = pose.breath(0.8) - 3 * pose.coil + 2 * pose.thrust + 2 * pose.recoil
    shift = 6 * pose.thrust - 3 * pose.coil - 3 * pose.recoil
    tilt = 0.12 * pose.coil - 0.08 * pose.thrust + 0.25 * pose.recoil - 0.35 * pose.fall
    drop = 7 * pose.fall
    body = rig.moved(shift, bob - drop)

    # Four pins, the far pair first: each from under the shard to its point.
    for offset, x, far in (
        (0.5, -11, True),
        (0.0, 6, True),
        (0.25, -6, False),
        (0.75, 12, False),
    ):
        foot_x, lift = pose.foot(offset, 3.5, 3)
        splay = 4 * pose.fall * (1 if x > 0 else -1)
        hip = (x * 0.8 + shift, 10 + bob - drop)
        knee = (
            x + (2 if x > 0 else -2) + shift * 0.5 + splay,
            7 + lift + bob * 0.5 - drop * 0.6,
        )
        tip = (x * 1.1 + foot_x + splay * 1.6, lift + pose.tuck * 4)
        rig.ribbon(
            [hip, knee, tip],
            [2.2, 1.6, 0.8],
            flat(SILVER_DARK) if far else SILVER_BODY,
        )

    # The blades: two long splinters, the far one under the shard, the
    # near one over it, opening as it winds up and driven out as it snaps.
    open_ = 0.2 + 0.7 * pose.coil - 0.25 * pose.thrust
    reach = 6 * pose.thrust
    for side, face, edge in ((-1, GLASS_DARK, GLASS), (1, GLASS_LIGHT, SHEEN)):
        tip = (29 + reach, 14 + side * (1 + 6 * open_))
        body.poly(
            turned(
                [(13, 13), (18 + reach * 0.5, 16 + side * 2 * open_), tip, (17, 11)],
                tilt,
            ),
            flat(face),
        )
        body.ribbon(
            turned([(16, 14 + side * open_), tip], tilt),
            [1.0, 0.4],
            flat(edge),
            outline=False,
        )

    # The shard: a long wedge of glass cut in facets, the top ones catching
    # the light, the underside in its own shadow.
    outline = [
        (-17, 10),
        (-13, 21),
        (-3, 28),
        (9, 26),
        (17, 17),
        (15, 9),
        (3, 6),
        (-10, 7),
    ]
    body.poly(turned(outline, tilt), flat(GLASS))
    for facet, color in (
        ([(-13, 21), (-3, 28), (-1, 20), (-10, 16)], GLASS_LIGHT),
        ([(-3, 28), (9, 26), (17, 17), (6, 18), (-1, 20)], GLASS_LIGHT),
        ([(-1, 20), (6, 18), (17, 17), (9, 23)], SHEEN),
        ([(-17, 10), (-8, 12), (4, 11), (15, 9), (3, 6), (-10, 7)], GLASS_DARK),
    ):
        body.poly(turned(facet, tilt), flat(color), outline=False)
    body.ribbon(
        turned([(-12, 21), (-3, 27), (8, 25)], tilt),
        [0.6, 1.0, 0.6],
        flat(SHEEN),
        outline=False,
    )
    # Two splinters standing off its back, and the seam where it broke.
    for base, tip in (((-9, 22), (-15, 33)), ((-1, 26), (-3, 37))):
        bx, by = base
        body.poly(turned([(bx - 3, by), tip, (bx + 3, by - 1)], tilt), flat(GLASS))
        body.poly(
            turned([(bx, by), tip, (bx + 3, by - 1)], tilt),
            flat(GLASS_LIGHT),
            outline=False,
        )
    body.ribbon(
        turned([(-14, 14), (-6, 17), (2, 15), (12, 19)], tilt),
        [0.7, 0.9, 0.9, 0.6],
        flat(SEAM),
        outline=False,
    )
    # Its eye, brighter as it winds up.
    eye = turned([(12, 18)], tilt)[0]
    body.ellipse(eye, (2.4, 2.1), flat(INK), outline=False)
    body.ellipse(eye, (1.5, 1.3), glow(EYE), outline=False)
    if pose.glow > 0.5 and pose.fall < 0.5:
        body.pixels([eye], EYE_CORE, emissive=True)
