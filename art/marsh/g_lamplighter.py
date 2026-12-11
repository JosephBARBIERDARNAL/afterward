"""G — The Lamplighter, a Lantern Marsh boss concept.

The warden's robe at three times the height, bent under a yoke. The pole
across its shoulders hangs the marsh's lanterns on cords of every length,
and they are the only light it has: the face is a chalk mask with nothing
lit behind it. It wades rather than walks; the hem never shows a foot.

The fight is the lanterns: each one it carries is a shot it has not thrown
yet, and a yoke that hangs fewer is a boss closer to the end.
"""

from __future__ import annotations

import math

from art.motion import ease_wave, pulse, smooth, wave
from tinyworld import Canvas, Style

from .palette import (
    CHALK,
    GLOW,
    HARDWARE,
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

TITLE = "The Lamplighter"
HEIGHT_H = 3.0
CELL = 256
CLIPS = {"idle": (40, 12.0, True)}
FRAMES, FPS = CLIPS["idle"][:2]
FLOOR = 255


def _lantern(f, anchor, length, swing, level, group):
    """A cord off the yoke and a lantern at its end: a cap, a lit body, a
    foot. Swings about the anchor."""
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
    rise = 2.5 * breath
    sh = (128, 92 - rise)  # where the yoke sits on the near shoulder
    yoke_tilt = 0.05 * wave(t, 1, 0.1)

    def yoke(k):
        """A point along the pole, k = -1 (back end) to 1 (front end)."""
        return (sh[0] + 76 * k, sh[1] - 4 - 76 * k * yoke_tilt)

    # --- lanterns behind the body ------------------------------------------------
    for k, length, ph, g in ((-0.92, 58, 0.0, 0.6), (-0.6, 34, 0.3, 0.4)):
        sw = 0.16 * wave(t, 1, ph) + 0.05 * wave(t, 2, ph)
        _lantern(f, yoke(k), length, sw, g + 0.3 * pulse(t, ph + 0.5, 0.15), f"lb{k}")

    # --- the far sleeve, reaching up to the back of the pole --------------------------
    f.ribbon(
        [(112, 106 - rise), (92, 96 - rise), (84, 88 - rise)],
        [9.0, 7.0, 5.0],
        SHADE_DEEP,
        group="farsleeve",
    )

    # --- the robe -----------------------------------------------------------------------
    # A cone from a hunched back to a hem that drags in the water. The hem
    # ripples on its own, slower than the breath.
    hem = []
    for i in range(11):
        x = 70 + i * 10
        tear = 6.0 * (i % 2) + 2.5 * wave(t, 1, i * 0.09)
        hem.append((x, FLOOR - tear * 0.6))
    robe = (
        [
            (104, 88 - rise),
            (124, 80 - rise),
            (146, 92 - rise),
            (160, 140 - rise * 0.5),
            (176, FLOOR),
        ]
        + hem[::-1]
        + [(84, 160), (92, 112 - rise)]
    )
    f.polygon(robe, SHADE, normal=(0.25, -0.2, 0.95), bulge=0.6, group="robe")
    # folds: two long darker planes down the front
    for x0, x1 in ((118, 112), (142, 150)):
        f.polygon(
            [(x0, 110 - rise), (x0 + 6, 112 - rise), (x1 + 4, 246), (x1 - 4, 246)],
            SHADE_DEEP,
            group="robe",
            lines=False,
        )

    # --- the hood and the mask --------------------------------------------------------
    head = (150 + 1.5 * wave(t, 1, 0.2), 70 - rise * 1.2)
    f.polygon(
        [
            (head[0] - 26, head[1] + 22),
            (head[0] - 20, head[1] - 14),
            (head[0] - 4, head[1] - 24),
            (head[0] + 14, head[1] - 14),
            (head[0] + 18, head[1] + 10),
            (head[0] + 6, head[1] + 26),
        ],
        SHADE,
        normal=(0.3, -0.3, 0.9),
        bulge=0.7,
        group="hood",
    )
    f.ellipse((head[0] + 4, head[1] + 2), (10.0, 15.0), VOID, group="hood")
    f.polygon(
        [
            (head[0] + 4, head[1] - 10),
            (head[0] + 11, head[1] - 9),
            (head[0] + 10, head[1] + 16),
            (head[0] + 5, head[1] + 18),
        ],
        CHALK,
        group="mask",
        lines=False,
        outline=False,
    )
    f.polygon(
        [
            (head[0] + 6, head[1] - 2),
            (head[0] + 10, head[1] - 2),
            (head[0] + 10, head[1]),
            (head[0] + 6, head[1]),
        ],
        VOID,
        group="mask_eye",
        lines=False,
        outline=False,
    )

    # --- the yoke, and the near sleeve holding it ---------------------------------------
    f.capsule(yoke(-1.0), yoke(1.0), 2.6, HARDWARE, group="yoke")
    f.ribbon(
        [
            (140, 112 - rise),
            (164, 112 - rise),
            (178, 96 - rise),
            (180, yoke(0.68)[1] + 2),
        ],
        [10.0, 9.0, 7.0, 6.0],
        SHADE,
        group="sleeve",
    )
    f.ellipse((180, yoke(0.68)[1] + 1), (4.0, 4.0), SHADE_THIN, group="hand")

    # --- lanterns in front ----------------------------------------------------------------
    for k, length, ph, g in (
        (0.42, 46, 0.55, 0.7),
        (0.74, 72, 0.8, 0.5),
        (0.98, 30, 0.15, 0.6),
    ):
        sw = 0.18 * wave(t, 1, ph) + 0.05 * wave(t, 2, ph)
        level = g + 0.35 * smooth(pulse(t, (ph + 0.5) % 1, 0.15))
        _lantern(f, yoke(k), length, sw, level, f"lf{k}")
    return f


def frame(t: float) -> Canvas:
    return draw(t % 1.0)
