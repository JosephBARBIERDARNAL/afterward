"""I — The Bellow, variant 3: the Drowned Mouth.

The monstrous one: a horned frog swollen to a boss, almost all head and gut,
its mouth running back past the eye and its lids pulled up into horns. The
marsh has grown into it: reeds rise off its back, each carrying a marsh-light,
and under the skin a net of jade veins spreads from the throat over the whole
body. Every croak pumps light out of the sac along that net, root to tips,
and the reed-lights answer a beat after; between croaks the veins sink back
to embers and the eyes keep watching.
"""

from __future__ import annotations

import math

from art.motion import ease_wave, pulse, smooth, wave
from tinyworld import Canvas, Style

from .palette import (
    BONE,
    HIDE,
    JADE,
    JADE_DIM,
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

TITLE = "The Bellow — Drowned Mouth"
HEIGHT_H = 2.9
CELL = 256
CLIPS = {"idle": (48, 12.0, True)}
FRAMES, FPS = CLIPS["idle"][:2]
FLOOR = 255
CROAKS = ((0.25, 0.6), (0.7, 1.0))
# The vein net, from the throat outward: each branch is a path and the
# distance along the net (0 at the sac) at which it starts.
VEINS = (
    (0.0, ((214, 222), (190, 220), (164, 214), (138, 214), (110, 220))),
    (0.25, ((164, 214), (150, 180), (132, 162), (108, 150), (82, 148))),
    (0.5, ((132, 162), (128, 142), (120, 128))),
    (0.55, ((108, 150), (90, 134), (74, 128))),
    (0.7, ((82, 148), (62, 158), (48, 176))),
    (0.15, ((190, 220), (178, 196), (166, 178), (162, 160))),
    (0.45, ((166, 178), (150, 164), (142, 144))),
)
REEDS = (
    (120, 132, 52, 0.0),
    (102, 134, 70, 0.3),
    (86, 134, 44, 0.55),
    (72, 138, 60, 0.8),
)


def spline(pts, n=6, closed=True):
    """A Catmull-Rom curve through `pts`, `n` points per span."""
    k = len(pts)
    out = []
    spans = k if closed else k - 1
    for i in range(spans):
        p0 = pts[(i - 1) % k] if closed else pts[max(i - 1, 0)]
        p1, p2 = pts[i % k], pts[(i + 1) % k]
        p3 = pts[(i + 2) % k] if closed else pts[min(i + 2, k - 1)]
        for j in range(n):
            s = j / n
            out.append(
                tuple(
                    0.5
                    * (
                        2 * p1[a]
                        + (-p0[a] + p2[a]) * s
                        + (2 * p0[a] - 5 * p1[a] + 4 * p2[a] - p3[a]) * s * s
                        + (-p0[a] + 3 * p1[a] - 3 * p2[a] + p3[a]) * s**3
                    )
                    for a in (0, 1)
                )
            )
    if not closed:
        out.append(pts[-1])
    return out


def draw(t: float) -> Canvas:
    f = Canvas(
        size=space.size,
        style=Style(rim=RIM, rim_strength=RIM_STRENGTH, outline=OUTLINE),
    )
    sac = sum(k * smooth(pulse(t, at, 0.12)) for at, k in CROAKS)
    rise = 2.0 * ease_wave(t, 1) + 3.0 * sac
    blink = pulse(t, 0.5, 0.025) > 0.2

    def up(p, k=1.0):
        """Lift a point with the breath, more the higher it sits."""
        x, y = p
        return (x, y - rise * k * min(1.0, max(0.0, (FLOOR - y) / 120)))

    def wash(d):
        """How lit the net is `d` along from the sac: a front that leaves the
        throat as each croak peaks and runs out to the tips."""
        level = 0.12
        for at, k in CROAKS:
            age = (t - at + 0.06) % 1.0
            level = max(level, k * 0.6 * max(0.0, 1.0 - abs(age * 4.0 - d) * 2.2))
        return level

    # --- the reeds off the back, behind the body -----------------------------------
    for i, (x, y, h, ph) in enumerate(REEDS):
        root = up((x, y))
        sway = 5.0 * wave(t, 1, ph)
        top = (x - 14 + sway, root[1] - h)
        f.ribbon(
            [root, (x - 6 + sway * 0.4, root[1] - h * 0.5), top],
            [3.0, 2.0, 1.2],
            SHADE_THIN,
            group=f"reed{i}",
        )
        f.ellipse(
            top, (2.8, 3.4), lit(min(0.6, wash(1.2 + 0.1 * i) + 0.25)), group=f"wisp{i}"
        )

    # --- the far limbs ---------------------------------------------------------------
    f.ribbon(
        [up((206, 222)), (214, 240), (220, 252)],
        [14.0, 11.0, 8.0],
        SHADE_DEEP,
        group="farfore",
    )

    # --- the body: a gut with a mouth on it ---------------------------------------
    outline = [
        (246, 194),  # snout, broad
        (242, 172),
        (226, 158),
        (204, 150),  # between the horns: no neck
        (176, 148),
        (150, 136),
        (120, 128),  # the back, where the reeds root
        (80, 130),
        (46, 148),  # rump
        (28, 180),
        (32, 216),
        (56, 244),
        (120, 252),  # gut on the mud
        (176, 246),
        (212, 232),  # chest
        (234, 216),  # under the jaw
    ]
    body = f.polygon(spline([up(p) for p in outline]), HIDE, bulge=0.8, group="body")

    # --- the veins: one net, lit from the throat out ----------------------------
    for i, (d0, pts) in enumerate(VEINS):
        path = spline([up(p) for p in pts], n=4, closed=False)
        n = len(path) - 1
        for j in range(n):
            d = d0 + 0.35 * j / n
            f.ribbon(
                path[j : j + 2],
                [2.4 - 1.2 * j / n] * 2,
                lit(wash(d)),
                group=f"vein{i}",
                clip=body.mask,
            )

    # --- the hind leg, folded and heavy -------------------------------------------
    thigh = [
        (34, 184),
        (72, 182),
        (110, 206),
        (118, 234),
        (96, 248),
        (48, 246),
        (28, 222),
    ]
    f.polygon(spline([up(p, 0.4) for p in thigh]), HIDE, bulge=0.8, group="thigh")
    f.ribbon(
        [up((112, 232), 0.2), (80, 246), (48, 248)],
        [16.0, 13.0, 10.0],
        SHADE,
        group="shin",
    )
    f.polygon(
        [(44, 250), (60, 242), (120, 246), (150, 250), (152, FLOOR), (40, FLOOR)],
        SHADE,
        group="foot",
    )
    for x in (128, 142, 154):
        f.ellipse((x, 252), (4.5, 3.0), SHADE, group="foot")
    # the veins' far end, running down the thigh
    thighvein = spline(
        [up(p, 0.4) for p in ((70, 222), (60, 206), (48, 196))], 4, False
    )
    f.ribbon(
        thighvein,
        [2.0, 1.8, 1.6, 1.4, 1.2, 1.0, 1.0, 1.0, 1.0],
        lit(wash(1.0)),
        group="tv",
    )

    # --- the mouth: from the snout back past the eye, fangs at the front --------
    gape = 2.0 + 3.0 * sac
    f.polygon(
        [
            up((248, 198)),
            up((226, 202)),
            up((196, 200)),
            up((166, 190)),
            up((160, 196)),
            up((196, 204 + gape * 0.6)),
            up((228, 206 + gape)),
            up((246, 204 + gape)),
        ],
        VOID,
        group="mouth",
        outline=False,
    )
    for i, x in enumerate((240, 230, 220, 206)):
        tip = up((x - 1, 207 + gape - (i % 2) * 2))
        root = up((x, 200))
        f.polygon(
            [(root[0] - 2.5, root[1]), (root[0] + 2.5, root[1]), tip],
            BONE,
            group="fangs",
            lines=False,
        )
    f.ellipse(up((238, 176)), (2.0, 1.4), VOID, group="nose", outline=False)

    # --- the near arm: short, thick, splayed -------------------------------------
    f.ribbon(
        [up((190, 220), 0.6), (198, 238), (202, 251)],
        [24.0, 16.0, 11.0],
        HIDE,
        group="fore",
    )
    for dx in (-10, 2, 14):
        f.ribbon([(202, 250), (202 + dx, FLOOR)], [4.0, 2.6], SHADE, group="fingers")

    # --- the sac: out under the jaw, the net's root -------------------------------
    if sac > 0.02:
        r = 6.0 + 18.0 * sac
        c = up((222 + 2 * sac, 216 + r * 0.35), 0.8)
        f.ellipse(c, (r * 1.1, r * 0.82), HIDE, group="body")
        inner = f.ellipse(
            (c[0] + 1, c[1] + 1),
            (r * 0.9, r * 0.66),
            JADE_DIM,
            group="sacj",
            outline=False,
        )
        # the net's own roots, laid over the lit skin
        for k in range(5):
            a = math.pi * (0.15 + 0.7 * k / 4)
            f.ribbon(
                [
                    (c[0] - r * 0.1, c[1] - r * 0.5),
                    (c[0] + r * 0.9 * math.cos(a), c[1] + r * 0.62 * math.sin(a)),
                ],
                [1.6, 2.4],
                JADE if sac > 0.45 else JADE_DIM,
                group="sacv",
                outline=False,
                clip=inner.mask,
            )

    # --- the eye under its horn ---------------------------------------------------
    eye = up((202, 138))
    f.ellipse((eye[0] - 2, eye[1] + 6), (20.0, 13.0), HIDE, group="body")
    f.polygon(
        [
            (eye[0] - 18, eye[1] - 2),
            (eye[0] - 4, eye[1] - 12),
            (eye[0] - 20, eye[1] - 28),
            (eye[0] + 10, eye[1] - 8),
        ],
        SHADE,
        group="horn",
    )
    f.ellipse(eye, (12.0, 10.0), SHADE_DEEP, group="eye")
    if blink:
        f.ribbon(
            [(eye[0] - 8, eye[1]), (eye[0] + 8, eye[1] + 1)],
            [1.8, 1.8],
            VOID,
            group="lid",
            outline=False,
        )
    else:
        f.ellipse(
            (eye[0] + 1, eye[1] + 1),
            (8.5, 7.5),
            lit(0.35 + 0.25 * sac),
            group="iris",
            outline=False,
        )
        f.ribbon(
            [(eye[0] + 1, eye[1] - 4), (eye[0] + 1, eye[1] + 6)],
            [2.4, 2.4],
            VOID,
            group="pupil",
            lines=False,
            outline=False,
        )
    return f


def frame(t: float) -> Canvas:
    return draw(t % 1.0)
