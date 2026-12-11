"""G, variant 1 — The Lamplighter as a yoked beast.

Not a robed figure at all: a draught animal that learned to stand halfway.
It goes on its knuckles like an ape, its back rising into a hump the yoke
is lashed across, so the silhouette is a long sloping mass rather than an
upright cone. The head hangs low and forward under the hump, an ox skull
worn as a mask with two black horns sweeping up, and jade burning in the
sockets. The lanterns hang off both ends of the yoke, over the rump and
past the skull, so it carries its light like a load, not like a priest.
"""

from __future__ import annotations

import math

from art.motion import ease_wave, pulse, smooth, wave
from tinyworld import Canvas, Style

from .palette import (
    BONE,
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

TITLE = "The Lamplighter — Yoked Beast"
HEIGHT_H = 2.6
CELL = 256
CLIPS = {"idle": (40, 12.0, True)}
FRAMES, FPS = CLIPS["idle"][:2]
FLOOR = 255


def _lantern(f, anchor, length, swing, level, group):
    """A cord off the yoke and a lantern at its end. Swings about the anchor."""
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


def draw(t: float) -> Canvas:
    f = Canvas(
        size=space.size,
        style=Style(rim=RIM, rim_strength=RIM_STRENGTH, outline=OUTLINE),
    )
    breath = ease_wave(t, 1)
    rise = 3.0 * breath  # the hump heaves; the rump and the fists stay put
    nod = 2.0 * ease_wave(t, 1, -0.12)  # the head follows a beat behind
    tilt = 0.04 * wave(t, 1, 0.15)

    hump = (132, 80 - rise)

    def yoke(k):
        """A point along the pole, k = -1 (rump end) to 1 (head end)."""
        x = hump[0] + (88 if k > 0 else 78) * k
        return (x, hump[1] + 5 - 84 * k * tilt + 5 * k * k)

    # --- lanterns on the far side of the beam -----------------------------------
    for k, length, ph, g in ((-0.95, 70, 0.0, 0.6), (-0.55, 44, 0.35, 0.4)):
        sw = 0.15 * wave(t, 1, ph) + 0.05 * wave(t, 2, ph)
        _lantern(f, yoke(k), length, sw, g + 0.3 * pulse(t, ph + 0.5, 0.15), f"lb{k}")

    # --- far limbs ---------------------------------------------------------------
    f.ribbon(
        [(172, 120 - rise), (194, 170 - rise * 0.4), (188, 218), (198, 240)],
        [22.0, 18.0, 14.0, 12.0],
        SHADE_DEEP,
        group="farArm",
    )
    f.ellipse((200, 245), (11.0, 9.0), SHADE_DEEP, group="farArm")
    f.ribbon(
        [(84, 150), (104, 196), (86, 228), (96, 250)],
        [22.0, 15.0, 10.0, 10.0],
        SHADE_DEEP,
        group="farLeg",
    )
    f.ellipse((100, 251), (11.0, 5.0), SHADE_DEEP, group="farLeg")

    # --- the body: a sloping back from a low rump up into the hump ----------------
    body = [
        (50, 170),
        (56, 140),
        (80, 116 - rise * 0.4),
        (106, 94 - rise * 0.8),
        (hump[0], hump[1] + 2),
        (160, 84 - rise),
        (184, 100 - rise),
        (194, 124 - rise * 0.8),
        (190, 152 - rise * 0.6),
        (170, 172 - rise * 0.3),
        (140, 182),
        (108, 184),
        (78, 190),
        (56, 186),
    ]
    f.polygon(body, HIDE, normal=(0.2, -0.45, 0.85), bulge=0.7, group="body")
    # the spine's ridge, plates of the hide standing up along the back
    for i, x in enumerate((76, 92, 108)):
        y = 120 - 10 * i - rise * (0.4 + 0.2 * i)
        f.polygon(
            [(x - 6, y + 4), (x - 1, y - 6), (x + 6, y + 3)],
            SHADE,
            group="body",
            lines=False,
        )
    # a mane of rags hanging from under the yoke, down over the chest
    rags = []
    for i in range(7):
        x = 156 + i * 6
        drop = 22 + 10 * (i % 2) + 3 * wave(t, 1, 0.2 + i * 0.07)
        rags.append((x, 120 - rise + drop))
    f.polygon(
        [(140, 88 - rise), (180, 98 - rise), (192, 118 - rise)] + rags[::-1],
        SHADE,
        normal=(0.4, -0.2, 0.9),
        group="mane",
    )

    # --- the near hind leg: a thick thigh, a back-bent hock ------------------------
    f.ellipse((74, 162), (24.0, 26.0), SHADE, rotation=0.3, group="leg")
    f.ribbon(
        [(74, 168), (94, 200), (72, 228), (80, 250)],
        [22.0, 16.0, 12.0, 11.0],
        SHADE,
        group="leg",
    )
    f.ellipse((86, 251), (12.0, 5.0), SHADE, group="leg")

    # --- the yoke, lashed across the hump --------------------------------------------
    f.capsule(yoke(-1.0), yoke(1.0), 3.2, HARDWARE, group="yoke")
    for k in (-1.0, 1.0):
        x, y = yoke(k)
        f.capsule((x, y), (x + 3 * k, y - 8), 2.2, HARDWARE, group="yoke")
    for dx in (-8, 0, 8):
        x = hump[0] + dx
        f.ribbon(
            [(x - 2, yoke(dx / 84)[1] - 2), (x + 3, hump[1] + 16)],
            [2.0, 2.0],
            SHADE_THIN,
            group="lash",
            outline=False,
        )

    # --- the head: low under the hump, an ox skull for a face ------------------------
    hx, hy = 212, 146 - rise * 0.6 + nod
    f.ribbon(
        [(180, 110 - rise), (196, 128 - rise * 0.7), (hx - 4, hy - 4)],
        [24.0, 18.0, 13.0],
        HIDE,
        group="neck",
    )
    # horns: black, sweeping back and up past the brow
    f.ribbon(
        [(hx - 6, hy - 10), (hx - 16, hy - 22), (hx - 12, hy - 38), (hx - 2, hy - 46)],
        [7.0, 6.0, 4.0, 1.5],
        HARDWARE,
        group="horn",
    )
    f.polygon(
        [
            (hx - 10, hy - 12),
            (hx + 4, hy - 14),
            (hx + 16, hy + 4),
            (hx + 14, hy + 20),
            (hx + 6, hy + 24),
            (hx - 4, hy + 8),
        ],
        BONE,
        normal=(0.35, -0.3, 0.9),
        bulge=0.5,
        group="skull",
    )
    f.ellipse((hx + 3, hy - 4), (3.5, 4.0), VOID, group="skullEye", outline=False)
    eye = 0.5 + 0.5 * smooth(pulse(t, 0.55, 0.2))
    f.ellipse((hx + 4, hy - 4), (1.6, 2.0), lit(eye), group="eye")
    f.polygon(
        [(hx + 8, hy + 14), (hx + 13, hy + 14), (hx + 11, hy + 18)],
        VOID,
        group="skullEye",
        outline=False,
    )

    # --- the near arm: long, planted on its knuckles ---------------------------------
    f.ellipse((160, 126 - rise), (19.0, 22.0), SHADE, rotation=-0.3, group="arm")
    f.ribbon(
        [(158, 120 - rise), (178, 170 - rise * 0.4), (170, 218), (180, 240)],
        [26.0, 21.0, 16.0, 14.0],
        SHADE,
        group="arm",
    )
    f.ellipse((183, 244), (13.0, 10.0), SHADE, group="arm")

    # --- lanterns on the near side ---------------------------------------------------
    for k, length, ph, g in (
        (-0.2, 30, 0.55, 0.7),
        (0.62, 58, 0.8, 0.5),
        (1.0, 100, 0.15, 0.6),
    ):
        sw = 0.17 * wave(t, 1, ph) + 0.05 * wave(t, 2, ph)
        level = g + 0.35 * smooth(pulse(t, (ph + 0.5) % 1, 0.15))
        _lantern(f, yoke(k), length, sw, level, f"lf{k}")
    return f


def frame(t: float) -> Canvas:
    return draw(t % 1.0)
