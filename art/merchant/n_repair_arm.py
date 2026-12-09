"""N — The Repair Arm (after I).

No body at all: a shop counter with a big jointed robot arm bolted to it,
and on the end of the arm, instead of a tool, a head like a desk lamp with
one round amber lens. A gauntlet sits clamped in a vise on the counter. A
welding tip rides under the lens.

I is an android at a bench; this is the bench grown its own arm. Its
silhouette is the counter's low block and the arm's tall crooked line over
it, and the lens is what looks at you.

Idle: it bends down to the gauntlet and welds, sparks spitting off the tip;
then it straightens, swings its lens round to the player, tilts it,
curious, blinks, and goes back to work. Cables sag and swing between its
joints; the counter's price strip scrolls.
"""

from __future__ import annotations

import math

from art.motion import pulse, smooth
from tinyworld import Canvas, Style

from .palette import (
    AMBER,
    AMBER_DIM,
    AMBER_RAMP,
    CERAMIC,
    CERAMIC_DEEP,
    GOLD_GLINT,
    HOLO,
    OUTLINE,
    POLY,
    RIM,
    RIM_STRENGTH,
    SAFFRON,
    VOID,
    WHITE_HOT,
)
from .space import space

TITLE = "The Repair Arm"
HEIGHT_H = 1.95
FRAMES = 48
FPS = 12

UPPER, FORE = 34.0, 30.0
WELD = (67.0, 76.0)
LOOK = (62.0, 60.0)


def ik(shoulder, target):
    """Two-bone IK, the elbow bending up."""
    sx, sy = shoulder
    dx, dy = target[0] - sx, target[1] - sy
    d = min(UPPER + FORE - 0.5, math.hypot(dx, dy))
    a = math.atan2(dy, dx)
    cos_b = (UPPER**2 + d**2 - FORE**2) / (2 * UPPER * d)
    b = math.acos(max(-1.0, min(1.0, cos_b)))
    ang = a + b  # elbow up and back (to the right, since it reaches left)
    elbow = (sx + UPPER * math.cos(ang), sy + UPPER * math.sin(ang))
    wrist = (sx + d * math.cos(a), sy + d * math.sin(a))
    return elbow, wrist


def frame(t: float) -> Canvas:
    f = Canvas(
        size=space.size,
        style=Style(rim=RIM, rim_strength=RIM_STRENGTH, outline=OUTLINE),
    )
    # 0 at the work, 1 looking at you
    if t < 0.45:
        k = 0.0
    elif t < 0.55:
        k = smooth((t - 0.45) / 0.1)
    elif t < 0.88:
        k = 1.0
    else:
        k = 1 - smooth((t - 0.88) / 0.12)
    welding = t < 0.42 and int(t * FRAMES) % 3 != 2
    tilt = 0.35 * smooth(pulse(t, 0.72, 0.1) * 1.5) * k
    blink = pulse(t, 0.62, 0.02) > 0

    shoulder = (110.0, 100.0)
    target = (WELD[0] + (LOOK[0] - WELD[0]) * k, WELD[1] + (LOOK[1] - WELD[1]) * k)
    elbow, wrist = ik(shoulder, target)

    # --- the arm behind the counter's top ------------------------------------------
    f.ellipse((112, 112), (10.0, 6.0), POLY, group="turret")
    f.capsule((110, 112), shoulder, 6.0, CERAMIC_DEEP, end_radius=5.0, group="turret")
    sag = 4 + 2 * k
    mid = ((shoulder[0] + elbow[0]) / 2 + 5, (shoulder[1] + elbow[1]) / 2 + sag)
    f.ribbon([shoulder, mid, elbow], [2.2, 2.2, 2.2], POLY, group="cable")
    f.capsule(shoulder, elbow, 5.0, CERAMIC, end_radius=4.2, group="upper")
    f.capsule(shoulder, elbow, 1.0, SAFFRON, group="upper", lines=False)
    f.ellipse(shoulder, (5.6, 5.6), POLY, group="shoulder")
    f.ellipse(elbow, (4.6, 4.6), POLY, group="elbow")
    f.capsule(elbow, wrist, 4.0, CERAMIC, end_radius=3.4, group="fore")
    f.ellipse(wrist, (3.4, 3.4), POLY, group="wrist")

    # --- the lamp head --------------------------------------------------------------------
    # pointing at the work (down-left) or at the player (left), tilted when curious
    aim = (1 - k) * (math.pi / 2 + 0.15) + k * math.pi + tilt
    ux, uy = math.cos(aim), math.sin(aim)
    hc = (wrist[0] + 6 * ux, wrist[1] + 6 * uy)
    shade = space.geometry.poly(
        [
            (wrist[0] - 3 * uy, wrist[1] + 3 * ux),
            (wrist[0] + 3 * uy, wrist[1] - 3 * ux),
            (hc[0] + 7 * uy + 5 * ux, hc[1] - 7 * ux + 5 * uy),
            (hc[0] - 7 * uy + 5 * ux, hc[1] + 7 * ux + 5 * uy),
        ],
        bulge=0.5,
    )
    f.draw(shade, CERAMIC, group="head")
    lens_c = (hc[0] + 5 * ux, hc[1] + 5 * uy)
    f.ellipse(lens_c, (3.0 + 1.6 * abs(uy), 5.6), VOID, rotation=aim, group="lens_rim")
    if blink:
        f.capsule(
            (lens_c[0] - 3 * uy, lens_c[1] + 3 * ux),
            (lens_c[0] + 3 * uy, lens_c[1] - 3 * ux),
            0.6,
            AMBER_DIM,
            group="lens",
        )
    else:
        f.ellipse(
            lens_c, (2.0 + 1.0 * abs(uy), 4.0), AMBER_RAMP, rotation=aim, group="lens"
        )
    # the welding tip under the lens
    tip = (lens_c[0] + 5 * ux + 3 * uy, lens_c[1] + 5 * uy - 3 * ux)
    f.capsule((hc[0] + 3 * uy, hc[1] - 3 * ux), tip, 0.9, POLY, group="tip")

    # --- the counter -----------------------------------------------------------------------
    counter = space.geometry.poly(
        [(40, 114), (124, 114), (122, 159), (42, 159)], normal=(0, -0.1, 1), bulge=0.3
    )
    f.draw(counter, POLY, group="counter")
    f.capsule((38, 114), (126, 114), 2.4, CERAMIC, group="counter_top")
    strip = space.geometry.poly([(48, 124), (116, 124), (116, 132), (48, 132)])
    f.draw(strip, VOID, group="strip")
    off = int(t * 24) % 8
    for x in range(48 - 8 + off, 116, 8):
        f.capsule(
            (x, 128), (x + 4, 128), 0.5, HOLO, group="strip_rows", clip=strip.mask
        )
    f.capsule((44, 142), (120, 142), 0.6, CERAMIC_DEEP, group="counter", lines=False)
    for k2 in range(3):
        f.pixels(
            [(52 + k2 * 6, 150), (53 + k2 * 6, 150)],
            AMBER if k2 == int(t * 6) % 3 else AMBER_DIM,
            group=f"lamp{k2}",
        )

    # --- the vise and the gauntlet in it ------------------------------------------------------
    f.polygon([(54, 112), (78, 112), (78, 106), (54, 106)], CERAMIC_DEEP, group="vise")
    f.capsule((54, 104), (54, 96), 2.0, POLY, group="vise")
    f.capsule((78, 104), (78, 96), 2.0, POLY, group="vise")
    glove = space.geometry.poly(
        [(57, 105), (75, 105), (76, 98), (72, 92), (60, 92), (56, 98)], bulge=0.8
    )
    f.draw(glove, CERAMIC, group="gauntlet")
    f.capsule((58, 100), (74, 100), 0.7, SAFFRON, group="gauntlet", lines=False)
    if t < 0.45:
        hot = min(1.0, t / 0.4)
        f.capsule((64, 95), (64 + 6 * hot, 95), 0.8, AMBER_RAMP, group="seam")

    # --- the weld --------------------------------------------------------------------------------
    if welding:
        f.ellipse(tip, (1.6, 1.6), WHITE_HOT, group="arc")
        n = int(t * FRAMES)
        for j in range(5):
            a = (n * 2.3 + j * 1.7) % math.tau
            r = 3 + (n * 7 + j * 5) % 7
            f.pixels(
                [(tip[0] + r * math.cos(a), tip[1] - abs(r * math.sin(a)) * 0.8)],
                GOLD_GLINT if j % 2 else AMBER,
                group=f"spark{j}",
            )
    return f
