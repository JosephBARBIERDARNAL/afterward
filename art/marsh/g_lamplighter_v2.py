"""G, variant 2 — The Lamplighter as a scarecrow of the paddies.

A field-hand rather than a priest: a broad conical hat in place of a hood,
a cape of layered straw in place of a robe, and two long bound legs planted
wide underneath, so the silhouette is a triangle over a cross over an
inverted V. The yoke runs behind its neck and both arms are draped over it,
wrists hanging limp from the pole like a scarecrow's, so the lanterns hang
from its hands as well as from the pole's ends. There is no face: under the
brim, two jade points and nothing else.
"""

from __future__ import annotations

import math

from art.motion import ease_wave, pulse, smooth, wave
from tinyworld import Canvas, Style

from .palette import (
    GLOW,
    HARDWARE,
    HIDE,
    OUTLINE,
    RIM,
    RIM_STRENGTH,
    SHADE,
    SHADE_DEEP,
    SHADE_THIN,
    VOID,
    lit,
)
from .space import space

TITLE = "The Lamplighter — Scarecrow"
HEIGHT_H = 3.2
CELL = 256
CLIPS = {"idle": (48, 12.0, True)}
FRAMES, FPS = CLIPS["idle"][:2]
FLOOR = 255


def _lantern(f, anchor, length, swing, level, group):
    """A cord and a lantern at its end. Swings about the anchor."""
    x = anchor[0] + length * math.sin(swing)
    y = anchor[1] + length * math.cos(swing)
    f.ribbon(
        [anchor, (x, y - 6)], [1.0, 1.0], SHADE_THIN, group=group + "c", outline=False
    )
    f.polygon(
        [(x - 5, y - 6), (x + 5, y - 6), (x + 3, y - 9), (x - 3, y - 9)],
        HARDWARE,
        group=group,
    )
    f.ellipse((x, y), (5.0, 6.5), VOID, group=group)
    f.ellipse(
        (x, y), (3.6, 5.2), GLOW if level > 0.5 else lit(level), group=group + "g"
    )
    f.polygon(
        [(x - 4, y + 6), (x + 4, y + 6), (x + 3, y + 9), (x - 3, y + 9)],
        HARDWARE,
        group=group,
    )


def _sway(t, ph):
    return 0.16 * wave(t, 1, ph) + 0.05 * wave(t, 2, ph)


def draw(t: float) -> Canvas:
    f = Canvas(
        size=space.size,
        style=Style(rim=RIM, rim_strength=RIM_STRENGTH, outline=OUTLINE),
    )
    breath = ease_wave(t, 1)
    rise = 2.5 * breath
    tilt = 0.035 * wave(t, 1, 0.1)
    neck = (128, 92 - rise)

    def yoke(k):
        """A point along the pole, k = -1 (back end) to 1 (front end)."""
        return (neck[0] + 4 + 92 * k, neck[1] - 92 * k * tilt + 3 * k * k)

    # the wrists hang off the pole and swing a little behind it
    hand_sw = 0.12 * wave(t, 1, 0.3)
    far_el, near_el = yoke(-0.5), yoke(0.5)
    far_hand = (far_el[0] - 2 + 30 * math.sin(hand_sw), far_el[1] + 30)
    near_hand = (near_el[0] + 2 + 32 * math.sin(hand_sw), near_el[1] + 32)

    # --- lanterns behind: the back end of the pole and the far hand -------------
    for k, length, ph, g in ((-1.0, 44, 0.0, 0.6), (-0.78, 76, 0.4, 0.4)):
        _lantern(
            f,
            yoke(k),
            length,
            _sway(t, ph),
            g + 0.3 * pulse(t, ph + 0.5, 0.15),
            f"lb{k}",
        )
    _lantern(f, far_hand, 22, _sway(t, 0.2), 0.45, "lfar")

    # --- far arm, draped over the pole ----------------------------------------------
    f.ribbon(
        [(neck[0] - 12, neck[1] + 6), far_el, far_hand],
        [10.0, 8.0, 6.0],
        SHADE_DEEP,
        group="farArm",
    )

    # --- legs: long, bound, planted wide -------------------------------------------
    f.ribbon(
        [(116, 170), (100, 212), (94, 248)],
        [16.0, 12.0, 10.0],
        SHADE_DEEP,
        group="farLeg",
    )
    f.polygon(
        [(82, 255), (106, 255), (104, 246), (88, 246)], SHADE_DEEP, group="farLeg"
    )
    f.ribbon(
        [(138, 170), (152, 212), (160, 248)],
        [18.0, 13.0, 11.0],
        SHADE,
        group="leg",
    )
    f.polygon([(152, 255), (178, 255), (172, 245), (154, 245)], SHADE, group="leg")
    for i in range(4):  # bindings round the shin
        y = 208 + 9 * i
        x = 150 + (y - 212) * 0.22
        f.ribbon(
            [(x - 6, y + 2), (x + 6, y - 2)],
            [2.0, 2.0],
            SHADE_DEEP,
            group="bind",
            outline=False,
        )

    # --- the straw cape: three tiers, each wider and ragged at its foot -------------
    for tier in (2, 1, 0):  # the lowest first, so each tier overlaps the next
        top = neck[1] - 2 + tier * 24 - rise * (1 - 0.3 * tier)
        bottom = top + 42 + tier * 8
        half_top = 24 + tier * 10
        half_bot = 36 + tier * 10
        cx = neck[0] - 2 - tier * 2
        fringe = []
        n = 11 + tier * 3
        for i in range(n + 1):
            u = i / n
            x = cx - half_bot + 2 * half_bot * u
            ragged = (0, 9, 3, 11, 1, 7)[(i + tier) % 6]
            y = bottom - ragged + 2.0 * wave(t, 1, 0.1 * tier + u * 0.5)
            fringe.append((x, y))
        f.polygon(
            [(cx - half_top, top), (cx + half_top, top)] + fringe[::-1],
            SHADE if tier % 2 == 0 else HIDE,
            normal=(0.25, -0.3, 0.9),
            bulge=0.5,
            group=f"cape{tier}",
        )
        for i in range(1, n, 2):  # straw strands
            u = i / n
            xt = cx - half_top + 2 * half_top * u
            xb = cx - half_bot + 2 * half_bot * u
            f.ribbon(
                [(xt, top + 6), (xb, bottom - 8)],
                [1.0, 1.0],
                SHADE_DEEP,
                group=f"cape{tier}",
                outline=False,
            )

    # --- the pole behind the neck, the near arm over it ------------------------------
    f.capsule(yoke(-1.0), yoke(1.0), 2.8, HARDWARE, group="yoke")
    for k in (-1.0, 1.0):
        x, y = yoke(k)
        f.capsule((x, y), (x + 2 * k, y - 7), 2.0, HARDWARE, group="yoke")
    f.ribbon(
        [(neck[0] + 12, neck[1] + 8), near_el, near_hand],
        [12.0, 9.0, 7.0],
        SHADE,
        group="arm",
    )
    f.ellipse(near_hand, (4.0, 5.0), SHADE_THIN, group="hand")

    # --- the hat, and the dark under its brim ------------------------------------------
    hx, hy = neck[0] + 6 + 1.5 * wave(t, 1, 0.25), neck[1] - 26 - rise * 0.3
    f.ellipse((hx + 4, hy + 12), (10.0, 13.0), VOID, group="face")
    for dx in (6, 12):
        on = 0.5 + 0.5 * smooth(pulse(t, 0.6, 0.18))
        f.ellipse((hx + dx, hy + 12), (1.4, 1.4), lit(on), group="eye")
    brim = []
    for i in range(9):
        u = i / 8
        x = hx - 54 + 108 * u
        brim.append((x, hy + 6 + 7 * abs(u - 0.5) ** 1.5 * 2))
    f.polygon(
        [(hx - 2, hy - 26), (hx + 4, hy - 26)] + brim[::-1],
        SHADE,
        normal=(0.15, -0.6, 0.8),
        bulge=0.4,
        group="hat",
    )
    for i in range(1, 6):  # weave rings round the cone
        u = i / 6
        y = hy - 26 + 32 * u
        w = 50 * u - 4
        f.ribbon(
            [(hx + 1 - w, y), (hx + 1 + w, y)],
            [1.0, 1.0],
            SHADE_DEEP,
            group="hat",
            outline=False,
        )

    # --- lanterns in front: the near hand and the front of the pole ------------------
    _lantern(f, near_hand, 26, _sway(t, 0.7), 0.55 + 0.3 * pulse(t, 0.2, 0.15), "lhand")
    for k, length, ph, g in ((0.78, 70, 0.55, 0.5), (1.0, 40, 0.85, 0.6)):
        level = g + 0.35 * smooth(pulse(t, (ph + 0.5) % 1, 0.15))
        _lantern(f, yoke(k), length, _sway(t, ph), level, f"lf{k}")
    return f


def frame(t: float) -> Canvas:
    return draw(t % 1.0)
