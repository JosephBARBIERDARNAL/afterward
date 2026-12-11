"""I — The Bellow, variant 2: the Lantern Frog.

A true frog rather than a toad: smooth-skinned, sitting tall on straight
arms, its long hind leg folded in a Z with the webbed foot laid out in front.
Its jade is painted on like a poison frog's warning: a stripe that runs from
the snout through the eye and along the ridge of the back to the hip, and
bands across the thigh and shin. The sac is the frog's own pair, ballooning
out of the corner of the mouth; before each croak a light runs up the stripe
from the hip to fill it.
"""

from __future__ import annotations

from art.motion import ease_wave, pulse, smooth
from tinyworld import Canvas, Style

from .palette import (
    CHALK,
    JADE,
    JADE_DIM,
    JADE_FLAT,
    OUTLINE,
    RIM,
    RIM_STRENGTH,
    SHADE,
    SHADE_DEEP,
    VOID,
    lit,
)
from .space import space

TITLE = "The Bellow — Lantern Frog"
HEIGHT_H = 2.65
CELL = 256
CLIPS = {"idle": (48, 12.0, True)}
FRAMES, FPS = CLIPS["idle"][:2]
FLOOR = 255
# Where the two croaks peak, and how long the light takes to climb the back.
CROAKS = ((0.25, 0.6), (0.7, 1.0))
CLIMB = 0.14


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
    rise = 2.0 * ease_wave(t, 1) + 2.5 * sac
    blink = pulse(t, 0.48, 0.025) > 0.2

    def up(p, k=1.0):
        """Lift a point with the breath, more the higher it sits."""
        x, y = p
        y = FLOOR - (FLOOR - y) * 1.08
        return (x, y - rise * k * min(1.0, max(0.0, (FLOOR - y) / 140)))

    # --- the far limbs ------------------------------------------------------------
    f.ribbon(
        [up((188, 176)), (200, 220), (210, 252)],
        [11.0, 9.0, 7.0],
        SHADE_DEEP,
        group="farfore",
    )
    f.polygon(
        [(120, 248), (180, 247), (204, FLOOR), (116, FLOOR)],
        SHADE_DEEP,
        group="farfoot",
    )

    # --- the body: sat up, one sweep from snout to rump -------------------------
    outline = [
        (238, 132),  # snout, pointed
        (230, 120),
        (210, 110),  # the flat of the head
        (176, 108),
        (140, 118),  # down the back: no neck
        (104, 136),
        (76, 158),  # the hip
        (52, 188),
        (42, 222),  # the rump, sat on the mud
        (54, 248),
        (110, 250),
        (168, 228),  # belly
        (200, 196),
        (218, 164),  # chest
        (232, 146),  # chin
    ]
    body = f.polygon(spline([up(p) for p in outline]), SHADE, bulge=0.7, group="body")
    # the pale belly, a lighter field under the jaw and down the chest
    f.polygon(
        spline(
            [
                up(p)
                for p in ((232, 146), (216, 154), (196, 190), (172, 226), (210, 196))
            ]
        ),
        SHADE,
        light_bias=0.25,
        group="body",
        clip=body.mask,
    )

    # --- the stripe: snout, through the eye, along the back to the hip ----------
    stripe = [
        up(p)
        for p in (
            (232, 124),
            (206, 116),
            (170, 116),
            (132, 128),
            (98, 148),
            (74, 172),
            (60, 196),
        )
    ]
    path = spline(stripe, n=8, closed=False)
    widths = [
        3.0 + 3.0 * (1 - abs(i / (len(path) - 1) - 0.55) * 1.6)
        for i in range(len(path))
    ]
    f.ribbon(
        path,
        widths,
        JADE_FLAT,
        group="stripe",
        lines=False,
        outline=False,
        clip=body.mask,
    )
    # the light climbing it before each croak: hip first, then up to the mouth
    for at, k in CROAKS:
        s = 1.0 - ((at - t) % 1.0) / CLIMB
        if 0.0 < s < 1.0:
            j = int((1 - s) * (len(path) - 4))
            f.ribbon(
                path[j : j + 4],
                [w + 0.5 for w in widths[j : j + 4]],
                lit(0.5 * k + 0.1),
                group="climb",
                clip=body.mask,
            )

    # --- the hind leg: thigh forward, shin back, the long webbed foot out --------
    thigh = [
        (50, 176),
        (92, 170),
        (140, 196),
        (156, 222),
        (138, 236),
        (84, 238),
        (44, 218),
    ]
    leg = f.polygon(
        spline([up(p, 0.4) for p in thigh]), SHADE, bulge=0.7, group="thigh"
    )
    for i, band in enumerate(
        (((78, 172), (70, 200), (66, 234)), ((116, 184), (108, 210), (106, 238)))
    ):
        f.ribbon(
            [up(p, 0.4) for p in band],
            [7.0, 8.0, 7.0],
            JADE_FLAT,
            group="thigh",
            lines=False,
            outline=False,
            clip=leg.mask,
        )
    shin = f.ribbon(
        [up((150, 228), 0.2), (110, 242), (62, 246)],
        [14.0, 12.0, 9.0],
        SHADE,
        group="shin",
    )
    for x in (120,):
        f.ribbon(
            [(x + 3, 234), (x - 3, 252)],
            [7.0, 7.0],
            JADE_FLAT,
            group="shin",
            lines=False,
            outline=False,
            clip=shin.mask,
        )
    foot = [
        (56, 250),
        (70, 242),
        (130, 246),
        (168, 246),
        (190, 248),
        (192, FLOOR),
        (52, FLOOR),
    ]
    f.polygon(foot, SHADE, group="foot")
    for x, y in ((166, 247), (180, 249), (194, 252)):
        f.ellipse((x, y), (4.5, 2.6), SHADE, group="foot")
    # webbing between the long toes, a darker skin
    f.polygon(
        [(150, 248), (172, 246), (190, 251), (186, FLOOR), (150, FLOOR)],
        SHADE_DEEP,
        group="foot",
    )

    # --- the near arm: straight, the frog sat up on it ------------------------
    f.ribbon(
        [up((200, 178), 0.8), (210, 216), (214, 250)],
        [20.0, 12.0, 9.0],
        SHADE,
        group="fore",
    )
    for dx in (-10, 2, 14):
        f.ribbon([(214, 249), (214 + dx, FLOOR)], [3.6, 2.4], SHADE, group="fingers")
    f.ribbon(
        [up((204, 196), 0.6), up((212, 202), 0.6)],
        [4.0, 4.0],
        JADE_FLAT,
        group="fore",
        lines=False,
        outline=False,
    )

    # --- the eardrum and the mouth -------------------------------------------
    ear = up((176, 132))
    f.ellipse(ear, (9.0, 9.0), SHADE, light_bias=-0.2, group="ear")
    f.ribbon(
        [up((238, 136)), up((218, 142)), up((196, 142)), up((180, 148))],
        [1.6, 2.0, 2.0, 1.6],
        VOID,
        group="mouth",
        outline=False,
    )
    f.ellipse(up((230, 122)), (1.6, 1.3), VOID, group="nose", outline=False)

    # --- the sac: out of the mouth's corner, under the eardrum -------------
    if sac > 0.02:
        r = 5.0 + 17.0 * sac
        c = up((184 + 2 * sac, 150 + r * 0.55))
        f.ellipse(c, (r * 1.1, r), SHADE, group="sac")
        f.ellipse(
            (c[0] + 1, c[1] + 1),
            (r * 0.9, r * 0.8),
            JADE_DIM,
            group="sacj",
            outline=False,
        )
        # lit through its thinnest skin: a crescent on the near side
        f.ellipse(
            (c[0] + r * 0.35, c[1] + r * 0.3),
            (r * 0.32, r * 0.26),
            lit(0.2 + 0.3 * sac),
            group="sacj",
            outline=False,
        )

    # --- the eye: high on the head, the stripe running into it ----------------
    eye = up((198, 104))
    f.ellipse((eye[0], eye[1] + 5), (19.0, 13.0), SHADE, group="body")
    f.ellipse(eye, (14.5, 12.5), SHADE_DEEP, group="eye")
    if blink:
        f.ribbon(
            [(eye[0] - 9, eye[1]), (eye[0] + 9, eye[1] + 1)],
            [1.8, 1.8],
            VOID,
            group="lid",
            outline=False,
        )
    else:
        f.ellipse(
            (eye[0] + 1, eye[1]),
            (10.5, 9.5),
            CHALK,
            group="eyew",
            lines=False,
            outline=False,
        )
        f.ribbon(
            [(eye[0] - 5, eye[1] + 1), (eye[0] + 10, eye[1] + 1)],
            [3.6, 3.6],
            VOID,
            group="pupil",
            lines=False,
            outline=False,
        )
    # the jade lid-line, the stripe's crossing
    f.ribbon(
        [(eye[0] - 15, eye[1] - 1), (eye[0], eye[1] - 12), (eye[0] + 14, eye[1] - 7)],
        [2.5, 3.0, 2.0],
        JADE if sac > 0.5 else JADE_FLAT,
        group="lidline",
        lines=False,
        outline=False,
    )
    return f


def frame(t: float) -> Canvas:
    return draw(t % 1.0)
