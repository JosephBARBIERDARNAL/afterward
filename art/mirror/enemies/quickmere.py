"""The Quickmere: a slick of quicksilver that crawls over every face of the
city, floors, walls and ceilings, and rears up to bite with teeth of glass."""

from math import exp, pi, sin, tau

from .rig import (
    EYE,
    EYE_CORE,
    GLASS_LIGHT,
    INK,
    MERCURY,
    SEAM,
    SHEEN,
    SILVER_DARK,
    SILVER_LIGHT,
    WHITE,
    Rig,
    flat,
    glow,
)


def draw(canvas, pose):
    rig = Rig(canvas)
    t = pose.phase
    rear = pose.coil * 9 - pose.thrust * 3 + pose.recoil * 4
    push = 7 * pose.thrust - 3 * pose.coil - 3 * pose.recoil
    flatten = pose.fall
    breathe = pose.breath(0.6)

    def top(x):
        # A low hump behind, the head swelling at the front; a wave runs
        # back along it as it crawls.
        hump = 11 * exp(-(((x + 6) / 13) ** 2))
        head = (16 + rear) * exp(-(((x - 12 - push * 0.6) / 7.5) ** 2))
        crawl = 1.8 * pose.stride * sin(tau * (t * 2) - x / 5)
        height = max(hump, head) + crawl + breathe * 0.6
        return max(1.5, height * (1 - 0.8 * flatten))

    left, right = -26 - 4 * flatten, 21 + push + 6 * flatten
    xs = [left + (right - left) * i / 24 for i in range(25)]
    outline = [(left, 0)] + [(x, top(x)) for x in xs] + [(right, 0)]
    rig.poly(outline, MERCURY, bulge=0.8)
    # The light running along its back, and its own dark underside.
    rig.ribbon(
        [(x, top(x) - 2.2) for x in xs[3:20]],
        [0.8] * 17,
        flat(SILVER_LIGHT),
        outline=False,
    )
    rig.poly(
        [(left + 2, 0.6), (right - 3, 0.6), (right - 5, 2.4), (left + 5, 2.2)],
        flat(SILVER_DARK),
        outline=False,
    )
    rig.ribbon(
        [(x, top(x) * 0.45) for x in xs[4:18]], [0.6] * 14, flat(SEAM), outline=False
    )
    for x in (xs[8], xs[15]):
        rig.pixels([(x, top(x) - 1.3)], WHITE)

    head_x = 12 + push * 0.6
    head_y = top(head_x)
    if flatten < 0.6:
        # Its eye: a bead of glass in the swell of its head.
        eye = (head_x + 1, head_y - 4)
        rig.ellipse(eye, (2.6, 2.4), flat(INK), outline=False)
        rig.ellipse(eye, (1.7, 1.6), glow(EYE), outline=False)
        if pose.glow > 0.5:
            rig.pixels([eye], EYE_CORE, emissive=True)
        # The mouth, opening forward as it bites, ringed with glass teeth.
        gape = max(pose.coil * 0.6, pose.thrust)
        if gape > 0.1:
            front = right - 1
            depth = 9 * gape
            mouth = [
                (front + 1, head_y * 0.45 + 5 * gape),
                (front - depth, head_y * 0.45),
                (front + 1, head_y * 0.45 - 4 * gape),
            ]
            rig.poly(mouth, flat(INK), outline=False)
            for i in range(3):
                k = (i + 0.5) / 3
                rig.pixels(
                    [
                        (
                            front - depth * (1 - k),
                            head_y * 0.45 + 3.6 * gape * (1 - k) - 0.6,
                        ),
                        (
                            front - depth * (1 - k),
                            head_y * 0.45 - 2.6 * gape * (1 - k) + 0.6,
                        ),
                    ],
                    SHEEN,
                )
    # Droplets shaken off as it is struck or dies.
    shed = max(pose.recoil, sin(pi * min(1.0, flatten * 1.5)))
    if shed > 0.2:
        for i, (dx, dy) in enumerate(((-8, 15), (3, 18), (14, 13))):
            rig.ellipse(
                (dx, dy * shed + 2),
                (1.2, 1.2),
                flat(GLASS_LIGHT if i % 2 else SILVER_LIGHT),
            )
