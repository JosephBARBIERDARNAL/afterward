"""The Lensbearer: a tall veiled figure whose head is a lens. It gathers the
light into it and lets it go as a shard, keeping its distance; the
stronger one sinks into its reflection and rises from it elsewhere."""

from math import sin, tau

from .rig import (
    EYE,
    EYE_CORE,
    GLASS,
    GLASS_DARK,
    GLASS_LIGHT,
    INK,
    SEAM,
    SHEEN,
    SILVER,
    SILVER_DARK,
    SILVER_LIGHT,
    WATER,
    Rig,
    flat,
    glow,
)


def draw(canvas, pose):
    floor = Rig(canvas)
    rig = floor.above_the_floor() if pose.sink > 0 else floor
    # Sunk into the floor as into still water: a ring spreads where it went.
    if pose.sink > 0:
        width = 6 + 12 * pose.sink
        floor.ellipse((0, 0), (width, 1.6), flat(WATER), outline=False)
        floor.ellipse((0, 0.3), (width - 3, 0.8), flat(SHEEN), outline=False)
    lean = 2 * pose.thrust - 3 * pose.coil - 3 * pose.recoil
    sway = sin(tau * pose.phase) * (1.0 + 1.5 * pose.stride)
    drop = 62 * pose.sink + 30 * pose.fall
    tilt = -18 * pose.fall
    body = rig.moved(0, -drop)

    def at(x, y):
        # The higher, the further it leans; a fall tips it back.
        return (x + lean * y / 50 + tilt * y / 50, y)

    # The veil: a long fall of pale glass cloth, its hem rippling on the
    # floor, folds running down it.
    hem = [
        (-11 + sway, 0),
        (-6 + sway * 0.6, 1.5 + sin(tau * pose.phase + 1) * 0.8),
        (0, 0.5),
        (6 - sway * 0.4, 1.8),
        (12 - sway * 0.6, 0),
    ]
    veil = [at(-7, 45), at(-9, 30), *(at(x, y) for x, y in hem), at(8, 26), at(7, 45)]
    body.poly(veil, flat(GLASS))
    body.poly(
        [
            at(-7, 45),
            at(-9, 30),
            at(-11 + sway, 0),
            at(-5 + sway * 0.6, 1),
            at(-3, 30),
            at(-2, 45),
        ],
        flat(GLASS_DARK),
        outline=False,
    )
    body.poly(
        [
            at(2, 45),
            at(4, 28),
            at(6 - sway * 0.4, 1.8),
            at(9 - sway * 0.5, 1),
            at(8, 26),
            at(7, 45),
        ],
        flat(GLASS_LIGHT),
        outline=False,
    )
    for x0, x1 in ((-3, -5), (2, 3)):
        body.ribbon(
            [at(x0, 42), at(x1, 12), at(x1 + sway * 0.4, 2)],
            [0.8, 0.8, 0.5],
            flat(SEAM),
            outline=False,
        )
    # A silver collar and the thin neck holding the lens up.
    body.poly([at(-8, 44), at(0, 48), at(8, 44), at(6, 41), at(-6, 41)], flat(SILVER))
    body.poly([at(-6, 45), at(0, 47), at(6, 45)], flat(SILVER_LIGHT), outline=False)
    body.ribbon([at(0, 46), at(0, 51)], [2.2, 1.6], flat(SILVER_DARK))

    # The near arm: down at its side, lifted to the lens to aim, thrown out
    # as the shard leaves.
    raise_ = max(pose.coil, pose.thrust)
    shoulder = at(4, 41)
    hand = (
        shoulder[0] + 4 + 9 * pose.thrust + 3 * pose.coil,
        shoulder[1] - 12 + 22 * raise_,
    )
    elbow = (
        (shoulder[0] + hand[0]) / 2 + 2 - 2 * raise_,
        (shoulder[1] + hand[1]) / 2 - 2,
    )
    body.ribbon([shoulder, elbow, hand], [2.4, 2.0, 1.6], flat(SILVER))
    body.ellipse(hand, (1.6, 1.6), flat(SILVER_LIGHT))

    # The lens: a silver ring round glass that gathers the light.
    center = at(1, 58)
    body.ellipse(center, (9, 9.5), flat(SILVER_DARK))
    body.ellipse(center, (8, 8.5), flat(SILVER))
    body.ellipse(center, (6.2, 6.7), flat(INK), outline=False)
    body.ellipse(center, (5.6, 6.1), flat(GLASS_DARK), outline=False)
    body.ellipse((center[0] - 1, center[1] + 1), (4.2, 4.6), flat(GLASS), outline=False)
    body.ribbon(
        [
            (center[0] - 4, center[1] + 2),
            (center[0] - 2, center[1] + 4.5),
            (center[0] + 1, center[1] + 5),
        ],
        [0.8, 1.1, 0.6],
        flat(SHEEN),
        outline=False,
    )
    light = 1.2 + 3.6 * pose.glow
    if pose.fall < 0.6:
        body.ellipse(
            (center[0] + 1, center[1]), (light, light), glow(EYE), outline=False
        )
        if pose.glow > 0.45:
            body.ellipse(
                (center[0] + 1, center[1]),
                (light * 0.45, light * 0.45),
                glow(EYE_CORE),
                outline=False,
            )
    else:
        # Cracked as it falls.
        body.ribbon(
            [
                (center[0] - 4, center[1] - 3),
                (center[0], center[1] + 1),
                (center[0] + 4, center[1] - 1),
            ],
            [0.7, 0.7, 0.7],
            flat(SHEEN),
            outline=False,
        )
