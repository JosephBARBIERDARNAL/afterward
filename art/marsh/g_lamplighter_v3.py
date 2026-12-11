"""G, variant 3 — The Lamplighter as a drowned bell.

No robe and no face: a diving bell that walked up out of the marsh, its
whole body one riveted iron dome on two short legs in weighted boots. Its
eye is a single porthole on the front, lit from inside. The yoke is not on
any shoulder but balanced across the crown, steadied by two long thin arms
that come out of the bell's sides and reach up to it, so the lanterns hang
round the dome like a chandelier's. The silhouette is a round mass under a
long bar, top-heavy where every other body in the chapter is thin.
"""

from __future__ import annotations

import math

from art.motion import ease_wave, pulse, smooth, wave
from tinyworld import Canvas, Style

from .palette import (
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

TITLE = "The Lamplighter — Drowned Bell"
HEIGHT_H = 2.9
CELL = 256
CLIPS = {"idle": (44, 12.0, True)}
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


def _sway(t, ph):
    return 0.13 * wave(t, 1, ph) + 0.04 * wave(t, 2, ph)


def draw(t: float) -> Canvas:
    f = Canvas(
        size=space.size,
        style=Style(rim=RIM, rim_strength=RIM_STRENGTH, outline=OUTLINE),
    )
    # The bell settles on its knees and rises again: the whole dome moves,
    # the boots never do.
    breath = ease_wave(t, 1)
    sink = 3.0 * breath
    tilt = 0.04 * wave(t, 1, 0.12)
    cx = 128
    top = 74 + sink

    def yoke(k):
        """A point along the pole, k = -1 (back end) to 1 (front end)."""
        return (cx + 102 * k, top - 4 - 102 * k * tilt + 3 * k * k)

    # --- lanterns behind the bell --------------------------------------------------
    for k, length, ph, g in ((-1.0, 46, 0.0, 0.6), (-0.74, 100, 0.38, 0.4)):
        _lantern(
            f,
            yoke(k),
            length,
            _sway(t, ph),
            g + 0.3 * pulse(t, ph + 0.5, 0.15),
            f"lb{k}",
        )

    # --- the far arm, out of the bell's back and up to the pole -------------------------
    far_grip = yoke(-0.5)
    f.ribbon(
        [(cx - 44, top + 40), (cx - 84, top + 28), (far_grip[0] - 2, far_grip[1] + 3)],
        [8.0, 6.0, 5.0],
        SHADE_DEEP,
        group="farArm",
    )
    f.ellipse(
        (far_grip[0] - 2, far_grip[1] + 1), (4.0, 4.0), SHADE_DEEP, group="farArm"
    )

    # --- legs and weighted boots ------------------------------------------------------
    knee = 2.0 * breath
    f.ribbon(
        [(106, 210 + sink), (100 - knee, 230), (104, 244)],
        [16.0, 15.0, 13.0],
        SHADE_DEEP,
        group="farLeg",
    )
    f.polygon(
        [(88, 255), (122, 255), (118, 240), (92, 240)], SHADE_DEEP, group="farBoot"
    )
    f.ribbon(
        [(146, 210 + sink), (154 + knee, 230), (150, 244)],
        [18.0, 16.0, 14.0],
        SHADE,
        group="leg",
    )
    f.polygon(
        [(134, 255), (174, 255), (168, 238), (138, 238)],
        HARDWARE,
        normal=(0.2, -0.4, 0.9),
        group="boot",
    )
    f.capsule((136, 247), (172, 247), 1.5, SHADE_DEEP, group="boot", outline=False)

    # --- the bell ---------------------------------------------------------------------
    lip = 214 + sink
    right = [
        (cx + 22, top + 2),
        (cx + 38, top + 14),
        (cx + 48, top + 32),
        (cx + 52, top + 52),
        (cx + 54, top + 90),
        (cx + 58, top + 118),
        (cx + 66, lip - 8),
        (cx + 70, lip),
    ]
    left = [(2 * cx - x, y) for x, y in right]
    f.ellipse((cx, lip - 2), (62.0, 8.0), VOID, group="mouth")
    f.polygon(
        [(cx, top)] + right + left[::-1],
        SHADE,
        normal=(0.3, -0.35, 0.9),
        bulge=0.75,
        group="bell",
    )

    def half(y):
        """The bell's half-width at row y."""
        pts = [(0, top)] + [(x - cx, yy) for x, yy in right]
        for (w0, y0), (w1, y1) in zip(pts, pts[1:], strict=False):
            if y0 <= y <= y1:
                return w0 + (w1 - w0) * (y - y0) / max(1e-6, y1 - y0)
        return pts[-1][0]

    # riveted bands and the lip
    for y in (top + 42, top + 96):
        w = half(y) - 1
        f.ribbon(
            [(cx - w, y + 2), (cx, y - 1), (cx + w, y + 2)],
            [5.0, 5.0, 5.0],
            HARDWARE,
            group="band",
            lines=False,
        )
        for i in range(-3, 4):
            x = cx + i * w / 3.6
            f.pixels([(round(x), round(y))], SHADE_DEEP, group="band", outline=False)
    f.ribbon(
        [(cx - 70, lip - 2), (cx, lip - 4), (cx + 70, lip - 2)],
        [7.0, 7.0, 7.0],
        HARDWARE,
        group="lip",
    )
    # weed caught on the lip, dripping
    for x, n, ph in ((74, 12, 0.0), (92, 8, 0.3), (170, 14, 0.6), (188, 9, 0.8)):
        d = n + 2 * wave(t, 1, ph)
        f.ribbon(
            [(x, lip), (x + 1, lip + d * 0.5), (x - 1, lip + d)],
            [4.0, 3.0, 1.5],
            SHADE_DEEP,
            group="weed",
            outline=False,
        )
    # a seam down the front, riveted
    for i in range(9):
        y = top + 24 + i * 20
        x = cx + 8 + 0.18 * (y - top)
        f.pixels([(round(x), round(y))], SHADE_DEEP, group="bell", outline=False)
    f.ribbon(
        [(cx + 10, top + 16), (cx + 14, top + 60), (cx + 22, lip - 6)],
        [1.0, 1.0, 1.0],
        SHADE_DEEP,
        group="bell",
        outline=False,
    )
    # the crown: a lifting eye the pole rests in
    f.capsule((cx - 8, top + 2), (cx + 8, top + 2), 3.0, HARDWARE, group="crown")

    # --- the porthole -----------------------------------------------------------------------
    px, py = cx + 30, top + 66
    f.ellipse((px, py), (14.0, 15.0), HARDWARE, group="port")
    f.ellipse((px + 1, py), (10.0, 11.0), VOID, group="portGlass", outline=False)
    look = smooth(pulse(t, 0.5, 0.22))
    f.ellipse(
        (px + 2 + 2 * look, py + 1), (5.0, 5.5), lit(0.35 + 0.5 * look), group="eye"
    )
    for a in range(4):  # the porthole's bolts
        ang = a * math.pi / 2 + math.pi / 4
        f.pixels(
            [(round(px + 12 * math.cos(ang)), round(py + 13 * math.sin(ang)))],
            SHADE_DEEP,
            group="port",
            outline=False,
        )

    # --- the yoke across the crown, and the near arm steadying it ----------------------
    f.capsule(yoke(-1.0), yoke(1.0), 3.0, HARDWARE, group="yoke")
    for k in (-1.0, 1.0):
        x, y = yoke(k)
        f.capsule((x, y), (x + 2 * k, y - 7), 2.0, HARDWARE, group="yoke")
    grip = yoke(0.52)
    f.ellipse((cx + 47, top + 40), (6.0, 7.0), HARDWARE, group="socket")
    f.ribbon(
        [(cx + 44, top + 40), (cx + 86, top + 30), (grip[0] + 2, grip[1] + 3)],
        [9.0, 7.0, 5.0],
        SHADE,
        group="arm",
    )
    f.ellipse((grip[0] + 2, grip[1] + 1), (4.5, 4.5), SHADE_THIN, group="hand")

    # --- lanterns in front ------------------------------------------------------------------
    for k, length, ph, g in (
        (0.74, 92, 0.55, 0.5),
        (1.0, 52, 0.85, 0.6),
        (0.28, 30, 0.2, 0.55),
    ):
        level = g + 0.35 * smooth(pulse(t, (ph + 0.5) % 1, 0.15))
        _lantern(f, yoke(k), length, _sway(t, ph), level, f"lf{k}")
    return f


def frame(t: float) -> Canvas:
    return draw(t % 1.0)
