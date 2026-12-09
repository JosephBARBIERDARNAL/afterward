"""F — The Courier Mule.

A four-legged cargo walker the size of a pony, built to haul crates between
the towers and left behind when the couriers stopped coming. White ceramic
plating over a dark polymer frame, two lockers strapped to its back, a
round screen for a face with two amber eyes on it, and a whip antenna for a
tail with a mint beacon at its tip.

Its silhouette is long and low, legs under a table of a body: nothing else
in the game stands on four.

Idle: it shifts its weight from leg to leg; its head tilts, curious, and its
screen blinks; the tail antenna wags; once a loop a locker lid pops up,
shows the mint glow of what is inside, and shuts.
"""

from __future__ import annotations

import math

from art.motion import pulse, smooth, wave
from tinyworld import Canvas, Style

from .palette import (
    AMBER,
    AMBER_DIM,
    CERAMIC,
    CERAMIC_DEEP,
    HOLO,
    MINT_DOT,
    OUTLINE,
    POLY,
    RIM,
    RIM_STRENGTH,
    SAFFRON,
    VOID,
)
from .space import space

TITLE = "The Courier Mule"
HEIGHT_H = 1.45
FRAMES = 48
FPS = 12


def leg(f, hip, foot, length, bend, mat, name):
    """Two segments of `length` from hip to foot, the knee bent toward
    `bend` (-1 forward, +1 back)."""
    hx, hy = hip
    fx, fy = foot
    dx, dy = fx - hx, fy - hy
    d = max(1e-6, math.hypot(dx, dy))
    h = math.sqrt(max(0.0, length * length - (d / 2) ** 2))
    mx, my = hx + dx / 2, hy + dy / 2
    knee = (mx + bend * h * (-dy / d) * -1, my + bend * h * (dx / d) * -1)
    f.capsule(hip, knee, 3.6, mat, end_radius=3.0, group=name)
    f.ellipse(knee, (3.0, 3.0), CERAMIC_DEEP, group=name)
    f.capsule(knee, foot, 2.6, mat, end_radius=2.2, group=name)
    f.polygon(
        [(fx - 5, fy - 2), (fx + 4, fy - 2), (fx + 5, fy + 2), (fx - 6, fy + 2)],
        POLY,
        bulge=0.5,
        group=name,
    )


def frame(t: float) -> Canvas:
    f = Canvas(
        size=space.size,
        style=Style(rim=RIM, rim_strength=RIM_STRENGTH, outline=OUTLINE),
    )
    shift = wave(t, 1)  # weight from the front pair to the back
    b = round(0.8 * wave(t, 2))
    fy, by = 112 + b + round(shift), 112 + b - round(shift)
    tilt = smooth(pulse(t, 0.3, 0.14) * 1.6)
    lid = smooth(pulse(t, 0.7, 0.12) * 1.8)
    blink = pulse(t, 0.12, 0.025) > 0 or pulse(t, 0.2, 0.025) > 0

    # --- far legs ---------------------------------------------------------------
    leg(f, (64, fy + 18), (60, 157), 23, -1, POLY, "far_front")
    leg(f, (104, by + 18), (106, 157), 23, 1, POLY, "far_back")

    # --- the tail antenna ---------------------------------------------------------
    wag = wave(t, 2, 0.1)
    p0 = (114, by + 6)
    p1 = (122 + 2 * wag, by - 10)
    p2 = (126 + 5 * wag, by - 30)
    f.capsule(p0, p1, 1.5, POLY, end_radius=1.0, group="tail")
    f.capsule(p1, p2, 1.0, POLY, end_radius=0.7, group="tail")
    f.ellipse(p2, (2.4, 2.4), MINT_DOT if int(t * 8) % 2 == 0 else HOLO, group="beacon")

    # --- the body -------------------------------------------------------------------
    body = space.geometry.poly(
        [
            (58, fy + 4),
            (112, by + 2),
            (118, by + 14),
            (112, by + 26),
            (60, fy + 26),
            (54, fy + 14),
        ],
        normal=(-0.1, -0.25, 1),
        bulge=0.7,
    )
    f.draw(body, CERAMIC, group="body")
    f.capsule(
        (56, (fy + by) / 2 + 15),
        (118, (fy + by) / 2 + 13),
        0.7,
        CERAMIC_DEEP,
        group="body",
        clip=body.mask,
        lines=False,
    )
    f.polygon(
        [(64, fy + 18), (78, fy + 18), (78, fy + 23), (64, fy + 23)],
        SAFFRON,
        group="stripe",
        lines=False,
    )
    f.pixels([(96, by + 20), (98, by + 20), (100, by + 20)], AMBER, group="status")

    # --- the lockers on its back -------------------------------------------------------
    for k, (x0, x1) in enumerate(((64, 86), (89, 110))):
        top = round(fy + (by - fy) * ((x0 + x1) / 2 - 58) / 54)
        box = space.geometry.poly(
            [(x0, top + 4), (x1, top + 4), (x1, top - 12), (x0, top - 12)], bulge=0.3
        )
        f.draw(box, POLY, group=f"locker{k}")
        f.capsule(
            (x0 + 2, top - 4),
            (x1 - 2, top - 4),
            0.6,
            CERAMIC_DEEP,
            group=f"locker{k}",
            clip=box.mask,
            lines=False,
        )
        if k == 1 and lid > 0.05:
            # the lid swung up, the mint inside showing
            f.polygon(
                [
                    (x0 + 1, top - 12),
                    (x1 - 1, top - 12),
                    (x1 - 2, top - 14),
                    (x0 + 2, top - 14),
                ],
                HOLO,
                group="inside",
            )
            a = -1.1 * lid
            hinge = (x1, top - 12)
            tip = (hinge[0] - 22 * math.cos(a), hinge[1] + 22 * math.sin(a))
            f.capsule(hinge, tip, 1.8, CERAMIC, group="lid")
            for j in range(3):
                f.pixels(
                    [(x0 + 5 + j * 6, top - 16 - round(lid * (3 + j * 2)))],
                    MINT_DOT,
                    group=f"glow{j}",
                )
        else:
            f.capsule((x0, top - 12), (x1, top - 12), 1.6, CERAMIC, group=f"lid{k}")
        f.pixels(
            [(x0 + 3, top - 1), (x0 + 4, top - 1)],
            AMBER if k == 0 else AMBER_DIM,
            group=f"locker{k}_lamp",
        )

    # --- the neck and the screen head ---------------------------------------------------
    f.capsule((62, fy + 8), (50, fy - 4), 2.8, POLY, end_radius=2.2, group="neck")
    hx, hy = 44.0, fy - 12.0
    rot = -0.18 * tilt
    f.polygon(
        [(hx + 6, hy - 11), (hx + 9, hy - 18), (hx + 11, hy - 10)],
        CERAMIC_DEEP,
        bulge=0.4,
        group="ear",
    )
    head = space.geometry.ellipse((hx, hy), 11.5, 10.0, rot=rot)
    f.draw(head, CERAMIC, group="head")
    screen = space.geometry.ellipse((hx - 2, hy + 1), 8.0, 6.6, rot=rot)
    f.draw(screen, VOID, group="head", lines=False)
    ey = hy + 1 + round(2 * tilt * 0.0)
    if blink:
        f.capsule((hx - 7, ey), (hx - 4, ey), 0.5, AMBER, group="face")
        f.capsule(
            (hx + 0, ey - round(tilt)),
            (hx + 3, ey - round(tilt)),
            0.5,
            AMBER,
            group="face",
        )
    else:
        for ex in (hx - 6, hx + 1):
            yy = ey - round(tilt * (1 if ex > hx else 0))
            f.pixels(
                [
                    (ex, yy - 1),
                    (ex + 1, yy - 1),
                    (ex, yy),
                    (ex + 1, yy),
                    (ex, yy + 1),
                    (ex + 1, yy + 1),
                ],
                AMBER,
                group="face",
            )
    f.capsule(
        (hx - 9, hy - 6),
        (hx - 5, hy - 8),
        0.6,
        CERAMIC_DEEP,
        group="head",
        clip=head.mask,
        lines=False,
    )

    # --- near legs ---------------------------------------------------------------------------
    leg(f, (70, fy + 20), (68, 157), 23, -1, CERAMIC_DEEP, "near_front")
    leg(f, (110, by + 20), (114, 157), 23, 1, CERAMIC_DEEP, "near_back")
    return f
