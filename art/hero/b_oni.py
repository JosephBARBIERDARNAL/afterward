"""B — The Oni Construct.

A lean matte-black android in a loose fighter's guard: a porcelain mask with
red lacquer marks and a dark eye slit, two short horns, red lacquer plates on
the shoulders and forearms over cabled limbs. From the crown streams a tail
of fibre optics, glowing ice-white to red at the tips. The idle bounces on
the balls of the feet, shifts its weight, and the fibres flow; now and then a
glint runs along the eye slit.
"""

import math

from art.motion import pulse, wave
from tinyworld import Canvas, Material, Style

from .space import space

TITLE = "The Oni Construct"
FRAMES = 64
FPS = 24

BLACK = Material(
    ["#08080c", "#111118", "#1b1b24", "#282833"],
    line="#040406",
    gloss=0.1,
    spec="#5c5c70",
)
CABLE = Material(["#11131b", "#1b1e29", "#272b39", "#363c4f"], line="#06060a")
LACQUER = Material(
    ["#3e080d", "#6a0e16", "#981822", "#c42a2e"],
    line="#1e0306",
    gloss=0.12,
    spec="#ffb4a4",
)
PORCELAIN = Material(["#8d8890", "#c6c1c4", "#ebe7e4", "#fbf9f6"], line="#2a2530")
SLIT = Material(["#050407"], rim=False, ambient=1.0, dither=0)
RED_MARK = Material(["#c4202a"], rim=False, ambient=1.0, dither=0)
GLINT = Material(["#ffffff"], emissive=True)
EYE = Material(["#ff4a4a"], emissive=True)
FIBRE = [
    Material(["#9ab8e0"], emissive=True),
    Material(["#dfe8ff"], emissive=True),
    Material(["#ffd2cc"], emissive=True),
    Material(["#ff7a6a"], emissive=True),
    Material(["#ff3030"], emissive=True),
]
FIBRE_ROOT = Material(["#1a1a24", "#2a2a36"], line="#040406")


def strand(f: Canvas, root, t, length, spread, phase, width):
    """One fibre: a chain swept back from the crown, a travelling wave down
    it, its colour running from ice-white to red at the tip."""
    n = 12
    pts = []
    for i in range(n + 1):
        u = i / n
        ang = (
            math.radians(190 + spread)
            + 0.5 * u
            + 0.28 * u * math.sin(math.tau * (t * 2 + phase - u * 1.3))
        )
        if i == 0:
            pts.append(root)
            continue
        x, y = pts[-1]
        step = length / n
        # the tail droops as it goes
        pts.append(
            (x + step * math.cos(ang), y - step * math.sin(ang) + step * 0.55 * u)
        )
    for i in range(n):
        u = i / n
        r = width * (1 - 0.55 * u)
        if u < 0.3:
            mat = FIBRE_ROOT
        else:
            mat = FIBRE[min(len(FIBRE) - 1, int((u - 0.3) / 0.7 * len(FIBRE)))]
        f.capsule(pts[i], pts[i + 1], r, mat, end_radius=r * 0.9, group="hair")
    return pts


def frame(t: float) -> Canvas:
    f = Canvas(
        size=space.size,
        style=Style(rim="#d2e2ff", rim_strength=0.42, outline="#050409"),
    )
    # a boxer's bounce, four a loop, in whole pixels
    bounce = round((1 - math.cos(math.tau * t * 4)) / 2)
    shift = round(wave(t, 1))  # weight rolling between the feet, once a loop
    bx = shift
    by = bounce
    sway = wave(t, 2, 0.15)

    hx, hy = 71 + bx, 64 + by  # middle of the head
    sy = 73 + by  # shoulder line

    # the fibre-optic tail, behind everything, streaming back from the crown
    root = (hx - 4, hy - 5)
    for k, (spread, ph, length, w) in enumerate(
        (
            (-24, 0.0, 30, 0.85),
            (-9, 0.15, 36, 0.95),
            (6, 0.3, 33, 0.85),
            (21, 0.45, 26, 0.75),
            (-16, 0.6, 22, 0.7),
        )
    ):
        strand(f, root, t, length, spread, ph, w)

    # the waist cloth's two tails behind the far hip
    for k, (x0, ph) in enumerate(((63 + bx, 0.0), (66 + bx, 0.2))):
        pts = []
        for i in range(6):
            u = i / 5
            pts.append(
                (
                    x0 - u * 6 + 1.6 * u * math.sin(math.tau * (t * 2 + ph - u)),
                    93 + by + u * 18,
                )
            )
        f.ribbon(
            pts,
            [3.2 - i * 0.3 for i in range(6)],
            LACQUER,
            twist=[0.5 * math.sin(math.tau * (t * 2 + ph - i / 5)) for i in range(6)],
            group=f"cloth{k}",
        )

    # far (lead) leg forward, knee bent; near (rear) leg back
    hip_y = 96 + by
    f.capsule(
        (70 + bx, hip_y),
        (78 + bx * 0.5, 108 + by * 0.5),
        3.4,
        BLACK,
        end_radius=2.7,
        group="farleg",
    )
    f.capsule(
        (78 + bx * 0.5, 108 + by * 0.5),
        (79, 121),
        2.7,
        CABLE,
        end_radius=2.0,
        group="farleg",
    )
    f.polygon(
        [(76, 120.5), (85, 121.5), (86, 126), (76, 126)],
        BLACK,
        bulge=0.4,
        group="farfoot",
    )

    # far (lead) arm: guard out front, fist forward and up
    fsh = (74 + bx, sy + 1)
    felb = (80 + bx, sy + 10)
    ffist = (86 + bx, sy + 2 - round(0.5 + 0.5 * wave(t, 4, 0.1)))
    f.capsule(fsh, felb, 2.8, CABLE, end_radius=2.3, group="farm")
    f.capsule(felb, ffist, 2.4, BLACK, end_radius=2.2, group="farm")
    f.capsule(
        (felb[0] + 1.2, felb[1] - 1.2),
        (ffist[0] - 1.5, ffist[1] + 1.5),
        2.5,
        LACQUER,
        end_radius=2.3,
        group="farm",
    )
    f.ellipse((ffist[0] + 0.5, ffist[1] - 0.5), (2.6, 2.6), BLACK, group="farfist")
    f.capsule(
        (ffist[0] + 2.2, ffist[1] - 2),
        (ffist[0] + 2.2, ffist[1] + 1),
        0.9,
        LACQUER,
        group="fknuck",
    )

    f.ellipse((fsh[0] + 0.5, fsh[1] - 0.5), (3.2, 2.7), LACQUER, group="pauldron_f")

    # torso: a narrow V, the chest turned toward the foe
    f.polygon(
        [
            (60 + bx, sy - 1),
            (76 + bx, sy - 2),
            (77 + bx, sy + 5),
            (73 + bx, sy + 12),
            (70 + bx, hip_y - 4),
            (71 + bx, hip_y + 2),
            (62 + bx, hip_y + 2),
            (63 + bx, hip_y - 4),
            (60 + bx, sy + 8),
        ],
        BLACK,
        normal=(-0.1, -0.2, 1),
        bulge=0.9,
        group="torso",
    )
    # a white seam down the sternum and the core under it
    f.capsule(
        (70 + bx, sy + 2), (68 + bx, sy + 12), 0.6, PORCELAIN, group="seam", lines=False
    )
    core = 0.5 + 0.5 * wave(t, 2)
    f.pixels([(68.5 + bx, sy + 14)], EYE if core > 0.35 else RED_MARK, group="seam")
    # red obi at the waist
    f.polygon(
        [
            (61.5 + bx, hip_y - 3),
            (71.5 + bx, hip_y - 3),
            (72 + bx, hip_y + 1),
            (61 + bx, hip_y + 1),
        ],
        LACQUER,
        bulge=0.6,
        group="obi",
    )

    # near (rear) leg, back and bent
    f.capsule(
        (63 + bx, hip_y + 1),
        (56 + bx * 0.5, 109 + by * 0.5),
        3.6,
        BLACK,
        end_radius=2.9,
        group="nearleg",
    )
    f.capsule(
        (56 + bx * 0.5, 109 + by * 0.5),
        (54, 121),
        2.9,
        CABLE,
        end_radius=2.1,
        group="nearleg",
    )
    f.polygon(
        [(50, 120.5), (59, 121.5), (60, 126), (50, 126)],
        BLACK,
        bulge=0.4,
        group="nearfoot",
    )

    # the head: black skull, horns, a porcelain mask turned to the right
    f.capsule((hx - 0.5, hy + 4), (hx - 1, sy), 2.2, CABLE, group="neck")
    f.capsule(
        (hx - 1, hy - 4),
        (hx - 3.5, hy - 8),
        1.6,
        LACQUER,
        end_radius=1.0,
        group="horn0",
    )
    f.capsule(
        (hx - 3.5, hy - 8),
        (hx - 7, hy - 10),
        1.0,
        LACQUER,
        end_radius=0.4,
        group="horn0",
    )
    f.ellipse((hx - 1, hy), (5.6, 6.4), BLACK, group="skull")
    mask = [
        (hx - 0.5, hy - 5),
        (hx + 4, hy - 5.5),
        (hx + 6.5, hy - 3),
        (hx + 7, hy + 1),
        (hx + 6, hy + 4.5),
        (hx + 3.5, hy + 7.5),
        (hx + 0.5, hy + 5),
        (hx - 1, hy),
    ]
    f.polygon(mask, PORCELAIN, normal=(0.25, -0.35, 1), bulge=0.9, group="mask")
    f.capsule(
        (hx + 3.5, hy - 4.5),
        (hx + 5.5, hy - 8.5),
        1.6,
        LACQUER,
        end_radius=1.0,
        group="horn1",
    )
    f.capsule(
        (hx + 5.5, hy - 8.5),
        (hx + 8.5, hy - 10.5),
        1.0,
        LACQUER,
        end_radius=0.4,
        group="horn1",
    )
    # the eye slit, slanting down toward the nose, and a glint along it
    f.polygon(
        [(hx + 1, hy - 2.5), (hx + 7, hy - 1), (hx + 7, hy + 0.4), (hx + 1.5, hy - 1)],
        SLIT,
        group="slit",
        lines=False,
    )
    f.pixels([(hx + 5, hy - 1)], EYE, group="slit")
    for at in (0.2, 0.7):
        g = pulse(t, at, 0.05)
        if g > 0:
            k = (t - at + 0.5) % 1.0 - 0.5  # -0.05..0.05 across the pulse
            gx = hx + 1.5 + (k / 0.05 + 1) / 2 * 5
            f.pixels([(gx, hy - 2 + (gx - hx - 1) * 0.25 + 0.5)], GLINT, group="slit")
    # lacquer: a stripe falling from the eye, a mouth with one fang
    f.pixels(
        [(hx + 3, hy + 0), (hx + 3, hy + 1), (hx + 3, hy + 2), (hx + 2, hy + 3)],
        RED_MARK,
        group="mask",
        lines=False,
    )
    f.pixels(
        [(hx + 4, hy + 4), (hx + 5, hy + 4), (hx + 6, hy + 3.5)],
        SLIT,
        group="mask",
        lines=False,
    )
    f.pixels([(hx + 5, hy + 5)], PORCELAIN, group="mask", lines=False)
    # topknot binding where the fibres leave the crown
    f.ellipse((root[0] + 0.5, root[1] + 0.5), (1.8, 1.6), LACQUER, group="knot")

    # near (rear) arm: elbow tucked, fist by the chin
    nsh = (61 + bx, sy + 1)
    nelb = (61 + bx, sy + 11)
    nfist = (72 + bx, sy + 1 + round(0.5 + 0.5 * wave(t, 4, 0.3)))
    f.capsule(nsh, nelb, 2.9, CABLE, end_radius=2.5, group="narm")
    f.ellipse(
        (nsh[0] + 0.5, nsh[1] - 0.5),
        (3.8, 3.0),
        LACQUER,
        rotation=-0.3,
        group="pauldron_n",
    )
    f.capsule(nelb, nfist, 2.5, BLACK, end_radius=2.2, group="narm")
    f.capsule(
        (nelb[0] + 1.5, nelb[1] - 1.5),
        (nfist[0] - 2.2, nfist[1] + 2),
        2.6,
        LACQUER,
        end_radius=2.4,
        group="narm",
    )
    f.ellipse((nfist[0] + 0.5, nfist[1]), (2.8, 2.7), BLACK, group="nfist")
    f.capsule(
        (nfist[0] + 1.8, nfist[1] - 1.5),
        (nfist[0] + 1.8, nfist[1] + 1.5),
        1.0,
        LACQUER,
        group="nknuck",
    )
    _ = sway
    return f
