"""I — The Bellow, variant 1: the Mire Toad.

A squat, warty toad, one continuous mass from blunt snout to rump, sat low on
its folded hind leg with its arms propping the chest up. Its jade lives where
a toad keeps its poison: the long parotoid gland behind each eye and a ridge
of glands running down the flank to the hip, both lit from inside, with the
round eardrum ringed in jade between them. Every croak fills the throat sac
and the glands answer it, brightening from the head back along the ridge.
"""

from __future__ import annotations

from art.motion import ease_wave, pulse, smooth
from tinyworld import Canvas, Style

from .palette import (
    CHALK,
    HIDE,
    JADE,
    JADE_DIM,
    JADE_FLAT,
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

TITLE = "The Bellow — Mire Toad"
HEIGHT_H = 2.4
CELL = 256
CLIPS = {"idle": (48, 12.0, True)}
FRAMES, FPS = CLIPS["idle"][:2]
FLOOR = 255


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
    # Two croaks a loop, the second fuller: the sac swells, holds, empties.
    sac = 0.6 * smooth(pulse(t, 0.25, 0.13)) + 1.0 * smooth(pulse(t, 0.7, 0.16))
    rise = 2.0 * ease_wave(t, 1) + 3.0 * sac
    blink = pulse(t, 0.45, 0.025) > 0.2

    def up(p, k=1.0):
        """Lift a point with the breath, more the higher it sits."""
        x, y = p
        return (x, y - rise * k * min(1.0, max(0.0, (FLOOR - y) / 120)))

    # --- the far limbs ------------------------------------------------------------
    f.ribbon(
        [up((196, 214)), (204, 238), (212, 252)],
        [12.0, 9.0, 7.0],
        SHADE_DEEP,
        group="farfore",
    )
    f.polygon(
        [(150, 250), (206, 248), (222, FLOOR), (146, FLOOR)],
        SHADE_DEEP,
        group="farfoot",
    )

    # --- the body: one mass, snout to rump --------------------------------------
    outline = [
        (246, 182),  # snout, blunt
        (242, 168),
        (226, 158),  # the flat of the head, under the eye
        (190, 150),
        (158, 136),  # behind the head: no neck
        (124, 116),
        (96, 98),  # the hump over the hip
        (62, 104),
        (38, 126),  # rump
        (28, 160),
        (32, 200),
        (52, 232),
        (100, 246),  # belly on the mud
        (160, 244),
        (196, 232),  # chest
        (224, 212),  # throat
        (244, 196),  # chin
    ]
    body = f.polygon(
        spline([up(p) for p in outline]),
        HIDE,
        bulge=0.75,
        group="body",
    )

    # --- jade: the parotoid gland and the ridge down the flank ------------------
    gland = spline([up(p) for p in ((166, 150), (146, 136), (122, 132), (142, 150))])
    f.polygon(gland, SHADE, bulge=0.6, group="glandring")
    f.polygon(
        spline([up(p) for p in ((160, 148), (144, 139), (128, 136), (142, 146))], n=4),
        lit(0.2 + 0.35 * sac),
        group="gland",
        clip=body.mask,
    )
    # the ridge of glands, each one lighting a beat after the one before it
    for i, (x, y, r) in enumerate(
        (
            (114, 132, 6.0),
            (96, 130, 6.5),
            (78, 134, 6.0),
            (62, 146, 5.0),
            (50, 162, 4.0),
        )
    ):
        c = up((x, y))
        level = 0.15 + 0.4 * smooth(pulse(t, 0.72 + 0.03 * i, 0.12))
        level += 0.3 * smooth(pulse(t, 0.27 + 0.03 * i, 0.1))
        f.ellipse(c, (r + 1.5, r * 0.8 + 1.5), SHADE, group=f"wart{i}")
        f.ellipse(c, (r * 0.6, r * 0.45), lit(level), group=f"wart{i}j", outline=False)
    # plain warts scattered on the back, flank and haunch
    for i, (x, y, r) in enumerate(
        (
            (124, 118, 3),
            (94, 110, 4),
            (66, 116, 3),
            (150, 200, 3),
            (176, 206, 2),
            (122, 172, 3),
        )
    ):
        f.ellipse(up((x, y)), (r, r * 0.8), SHADE, group=f"bump{i}")

    # the eardrum: a jade ring behind the eye
    ear = up((174, 164))
    f.ellipse(ear, (8.0, 8.0), JADE_FLAT, group="ear", lines=False, outline=False)
    f.ellipse(ear, (5.5, 5.5), HIDE, group="ear", lines=False)

    # --- the hind leg, folded: thigh forward, shin back, the long foot out ------
    thigh = [
        (40, 166),
        (84, 164),
        (128, 190),
        (146, 222),
        (130, 240),
        (76, 244),
        (36, 222),
    ]
    f.polygon(spline([up(p, 0.5) for p in thigh]), HIDE, bulge=0.7, group="thigh")
    # the shin, folded back under the thigh from the knee to the heel
    f.ribbon(
        [up((140, 230), 0.3), (100, 242), (58, 246)],
        [16.0, 13.0, 10.0],
        SHADE,
        group="shin",
    )
    # the long foot, laid forward along the mud, webbed toes splayed
    foot = [(48, 250), (62, 240), (110, 242), (150, 244), (172, 248), (176, FLOOR)]
    foot += [(44, FLOOR)]
    f.polygon(foot, SHADE, group="foot")
    for x, y in ((150, 247), (164, 249), (178, 252)):
        f.ellipse((x, y), (4.5, 3.0), SHADE, group="foot")
    # a jade band across the shin, the ridge's last word
    f.ribbon(
        [(96, 236), (100, 249)],
        [4.0, 4.0],
        JADE_FLAT,
        group="band",
        lines=False,
        outline=False,
    )

    # --- the mouth: a long line from snout back under the eye ---------------
    f.ribbon(
        [up((246, 190)), up((222, 196)), up((196, 194)), up((180, 184))],
        [1.6, 2.0, 2.0, 1.4],
        VOID,
        group="mouth",
        outline=False,
    )
    # the nostril
    f.ellipse(up((240, 172)), (1.8, 1.4), VOID, group="nose", outline=False)

    # --- the near arm, propping the chest -------------------------------------
    f.ribbon(
        [up((192, 210), 0.6), (202, 232), (208, 250)],
        [26.0, 17.0, 12.0],
        SHADE,
        group="fore",
    )
    for dx in (-10, 2, 14):
        f.ribbon([(208, 249), (208 + dx, FLOOR)], [4.0, 2.6], SHADE, group="fingers")

    # --- the throat sac, under the chin ----------------------------------------
    if sac > 0.02:
        r = 6.0 + 20.0 * sac
        c = up((214 + 3 * sac, 206 + r * 0.4), 0.8)
        f.ellipse(c, (r * 1.05, r * 0.8), HIDE, group="body")
        sacmask = f.ellipse(
            (c[0] + 1, c[1] + 1),
            (r * 0.88, r * 0.64),
            JADE_DIM,
            group="sacj",
            outline=False,
        )
        # the sac's skin stretched into bands, lit from inside between them
        for k in range(3):
            y = c[1] - r * 0.4 + k * r * 0.32
            f.ribbon(
                [(c[0] - r * 0.7, y), (c[0], y + 2), (c[0] + r * 0.75, y - 1)],
                [2.0, 2.6, 2.0],
                lit(0.3 + 0.4 * sac),
                group="sacj",
                outline=False,
                clip=sacmask.mask,
            )
    # --- the eye: a turret on top of the head ------------------------------
    eye = up((200, 134))
    f.ellipse((eye[0] - 2, eye[1] + 6), (22.0, 15.0), HIDE, group="body")
    f.ellipse(eye, (16.0, 13.5), SHADE, group="eye")
    if blink:
        f.ribbon(
            [(eye[0] - 10, eye[1]), (eye[0] + 11, eye[1] + 1)],
            [1.6, 1.6],
            VOID,
            group="lid",
            outline=False,
        )
    else:
        f.ellipse(
            (eye[0] + 2, eye[1] + 1),
            (11.0, 9.5),
            JADE_FLAT if sac < 0.5 else JADE,
            group="iris",
            lines=False,
            outline=False,
        )
        f.ribbon(
            [(eye[0] - 4, eye[1] + 1), (eye[0] + 10, eye[1] + 1)],
            [3.4, 3.4],
            VOID,
            group="pupil",
            lines=False,
            outline=False,
        )
        f.ellipse(
            (eye[0] - 1, eye[1] - 4),
            (2.0, 1.6),
            CHALK,
            group="glint",
            lines=False,
            outline=False,
        )
    # the brow fold over the eye
    f.ribbon(
        [
            (eye[0] - 16, eye[1] + 2),
            (eye[0] - 4, eye[1] - 13),
            (eye[0] + 12, eye[1] - 11),
        ],
        [3.0, 3.0, 2.0],
        SHADE_THIN,
        group="brow",
    )
    return f


def frame(t: float) -> Canvas:
    return draw(t % 1.0)
