"""H — The Heron, a Lantern Marsh boss concept.

The reed stilt grown into what it was imitating. A wading bird the height
of three heroes, standing on one leg in the shallows with the other folded
up under a cloak of tatters, its neck an S that is always moving. The beak
is the chapter's jade blade, a body's length of it, and that is the whole
threat: it strikes down the line the beak points.

Thin where every other boss is heavy. Most of its silhouette is air.
"""

from __future__ import annotations

from art.motion import ease_wave, pulse, smooth, wave
from tinyworld import Canvas, Style

from .palette import (
    CHALK,
    JADE_FLAT,
    OUTLINE,
    RIM,
    RIM_STRENGTH,
    SHADE,
    SHADE_DEEP,
    SHADE_THIN,
    VOID,
)
from .space import space

TITLE = "The Heron"
HEIGHT_H = 3.2
CELL = 256
CLIPS = {"idle": (48, 12.0, True)}
FRAMES, FPS = CLIPS["idle"][:2]
FLOOR = 255


def draw(t: float) -> Canvas:
    f = Canvas(
        size=space.size,
        style=Style(rim=RIM, rim_strength=RIM_STRENGTH, outline=OUTLINE),
    )
    breath = ease_wave(t, 1)
    rise = 2.0 * breath
    body = (100, 112 - rise)

    # --- the tucked leg, under the cloak -------------------------------------------
    twitch = smooth(pulse(t, 0.7, 0.08))
    f.ribbon(
        [
            (104, 128 - rise),
            (126 + 3 * twitch, 146 - rise - 4 * twitch),
            (102, 150 - rise - 2 * twitch),
        ],
        [3.0, 2.6, 2.0],
        SHADE_DEEP,
        group="tuck",
    )

    # --- the standing leg: knee bending backward, as a bird's does -------------------
    hip = (108, 132 - rise)
    knee = (118, 192 - rise * 0.3)
    foot = (110, FLOOR - 3)
    f.ribbon([hip, knee], [4.0, 3.0], SHADE_THIN, group="leg")
    f.ellipse(knee, (3.6, 3.6), SHADE, group="leg")
    f.ribbon([knee, foot], [3.0, 2.4], SHADE_THIN, group="leg")
    for dx, dy in ((22, 0), (14, 1), (-14, 0)):
        f.ribbon(
            [foot, (foot[0] + dx, foot[1] + 2 + dy)],
            [2.2, 1.0],
            SHADE_THIN,
            group="toes",
        )

    # --- the cloak: folded wings, tattered to a hem of points --------------------------
    hem = []
    for i in range(7):
        x = 58 + i * 9
        hem.append(
            (x + 2 * wave(t, 1, i * 0.1), 172 + 10 * (i % 2) - i * 2 - rise * 0.5)
        )
    cloak = [
        (body[0] - 30, body[1] - 18),
        (body[0] + 6, body[1] - 30),
        (body[0] + 34, body[1] - 10),
        (body[0] + 26, body[1] + 26),
    ] + hem[::-1]
    f.polygon(cloak, SHADE, normal=(0.2, -0.3, 0.93), bulge=0.6, group="cloak")
    f.ellipse(
        (body[0] + 10, body[1] + 2), (28.0, 20.0), SHADE, rotation=-0.35, group="cloak"
    )
    # The chapter's mark, cut into the folded wing as the reaper wears it.
    for i, (x, y) in enumerate(((72, 122), (80, 134), (88, 146))):
        f.polygon(
            [
                (x, y - rise),
                (x + 16, y - 10 - rise),
                (x + 18, y - 8 - rise),
                (x + 2, y + 2 - rise),
            ],
            JADE_FLAT,
            group=f"mark{i}",
            lines=False,
            outline=False,
        )

    # --- the neck: an S that never settles -------------------------------------------------
    s1 = wave(t, 1, 0.1)
    s2 = wave(t, 1, 0.3)
    base = (body[0] + 30, body[1] - 14)
    neck = [
        base,
        (base[0] + 14 + 4 * s1, base[1] - 16),
        (base[0] + 6 + 6 * s1, base[1] - 36 - 2 * s2),
        (base[0] + 22 + 6 * s2, base[1] - 54 - 3 * s2),
        (base[0] + 34 + 5 * s2, base[1] - 60 - 4 * s2),
    ]
    # Sampled smooth through the five keys, so the S curves instead of kinking.
    smooth_neck, widths = [], []
    for j in range(len(neck) - 1):
        p0, p1 = neck[max(0, j - 1)], neck[j]
        p2, p3 = neck[j + 1], neck[min(len(neck) - 1, j + 2)]
        for k in range(4):
            u = k / 4
            smooth_neck.append(
                tuple(
                    0.5
                    * (
                        2 * p1[d]
                        + (-p0[d] + p2[d]) * u
                        + (2 * p0[d] - 5 * p1[d] + 4 * p2[d] - p3[d]) * u * u
                        + (-p0[d] + 3 * p1[d] - 3 * p2[d] + p3[d]) * u**3
                    )
                    for d in (0, 1)
                )
            )
            widths.append(9.0 - 4.0 * (j + u) / (len(neck) - 1))
    smooth_neck.append(neck[-1])
    widths.append(5.0)
    f.ribbon(smooth_neck, widths, SHADE, group="neck")

    # --- the head: a chalk face, and the beak that is the blade --------------------------
    hx, hy = neck[-1]
    tilt = 0.08 * wave(t, 1, 0.45)
    f.ellipse((hx, hy), (10.0, 8.0), SHADE, rotation=tilt, group="head")
    f.polygon(
        [(hx - 2, hy - 7), (hx + 6, hy - 6), (hx + 8, hy + 3), (hx, hy + 5)],
        CHALK,
        group="face",
        lines=False,
        outline=False,
    )
    f.ellipse((hx + 3, hy - 1), (1.6, 1.4), VOID, group="eye")
    # crest: three tatters off the back of the head
    for i, (dx, dy) in enumerate(((-18, -4), (-16, 3), (-14, -10))):
        f.ribbon(
            [(hx - 6, hy - 2), (hx + dx + 2 * wave(t, 2, i * 0.2), hy + dy)],
            [2.4, 0.8],
            SHADE_DEEP,
            group="crest",
        )
    # the beak: a long jade slab, glinting at its point once a loop
    import math

    ang = 0.32 + tilt + 0.05 * s2
    c, s = math.cos(ang), math.sin(ang)
    L = 48.0
    root = (hx + 7, hy + 1)
    tip = (root[0] + c * L, root[1] + s * L)
    f.polygon(
        [
            (root[0] - s * 3.6, root[1] + c * 3.6 - 1),
            (root[0] + s * 3.6, root[1] - c * 3.6),
            tip,
        ],
        JADE_FLAT,
        group="beak",
        lines=False,
        outline=False,
    )
    glint = pulse(t, 0.25, 0.06)
    if glint > 0.3:
        gx, gy = root[0] + c * L * 0.8, root[1] + s * L * 0.8
        f.ellipse(
            (gx, gy - 1), (2.0, 1.2), CHALK, group="glint", lines=False, outline=False
        )
    return f


def frame(t: float) -> Canvas:
    return draw(t % 1.0)
