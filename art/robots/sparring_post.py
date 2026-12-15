"""The Sparring Post: a target to try blows on, never a foe.

A salvaged chapter-1 robot torso, arms sheared off at the shoulder, bolted
onto a coil spring on a weighted ballast block. Its faceplate is a dented
mask with one lamp eye; the hero's tally is scratched into its chest. It
never attacks or leaves its base: a blow rocks the torso on the spring and
it wobbles back, each kind of blow with its own clip (`hurt` for a hit of
the combo, `hurt_heavy` for a heavy one, `hurt_up` for the uppercut and
`hurt_crit` for a critical hit).

Drawn on the robots' 160 px cell at the hero's 68 px to the H, feet on the
bottom row, facing right (struck from the front, it leans away).
"""

from __future__ import annotations

import math
from dataclasses import dataclass, replace

from art.motion import ease_wave, pulse, wave
from tinyworld import Canvas, Material, Style

from . import palette
from .palette import (
    ARC_HALO,
    BRASS,
    EYE,
    EYE_DIM,
    EYE_HOT,
    EYE_WHITE,
    GRILLE,
    HAZARD,
    OUTLINE,
    PISTON,
    PLATE,
    RIM,
    SPARK,
    STEEL,
    STEEL_DEEP,
    VOID,
)
from .parts import Body, crackle, keyed, zap
from .space import space

CELL = 160
palette.use_cell(CELL)

# Scratches cut through the paint down to bright steel: flat, never shaded.
SCRATCH = Material(["#8a94b6"], rim=False, ambient=1.0, dither=0)
SCRATCH_DEEP = Material(["#0e0b20"], rim=False, ambient=1.0, dither=0)

CLIPS = {
    "idle": (24, 12.0, True),
    "hurt": (6, 24.0, False),
    "hurt_heavy": (10, 24.0, False),
    "hurt_up": (8, 24.0, False),
    "hurt_crit": (10, 24.0, False),
}

BASE_TOP = 145.0
PIVOT = (80.0, 123.0)  # the spring's top, the torso's socket: it rocks here
COILS = 5
SPRING_R = 6.5


@dataclass
class Pose:
    rock: float = 0.0  # radians, positive leans back, away from the hero (-x)
    dx: float = 0.0
    dy: float = 0.0  # positive compresses the spring, negative stretches it
    head: tuple = (0.0, 0.0)  # the faceplate lagging on its neck
    glow: float = 0.0  # 0 dim, 1 lit green
    crit: float = 0.0  # 0..1 the eye flared red (1 white-hot)
    flicker: float = 0.0  # 1 on a frame the eye cuts out
    impact: float = -1.0  # the age of the blow's spark, 0..1; < 0 none
    big: bool = False  # a heavy or critical blow: more sparks
    zap: float = 0.0
    seed: int = 0


G = Pose()


def _spring(f: Canvas, top, rock):
    """A helix from the base's flange to the torso's socket, bent along a
    curve so it leans with the torso: back strands first, then front."""
    p0 = (80.0, BASE_TOP)
    # the curve leaves the base upright and meets the socket along the torso
    length = p0[1] - top[1]
    c1 = (p0[0], p0[1] - length * 0.5)
    c2 = (
        top[0] + math.sin(rock) * length * 0.35,
        top[1] + math.cos(rock) * length * 0.35,
    )

    def at(u):
        a = (1 - u) ** 3
        b = 3 * (1 - u) ** 2 * u
        c = 3 * (1 - u) * u * u
        d = u**3
        x = a * p0[0] + b * c1[0] + c * c2[0] + d * top[0]
        y = a * p0[1] + b * c1[1] + c * c2[1] + d * top[1]
        # tangent
        tx = (
            3 * (1 - u) ** 2 * (c1[0] - p0[0])
            + 6 * (1 - u) * u * (c2[0] - c1[0])
            + 3 * u * u * (top[0] - c2[0])
        )
        ty = (
            3 * (1 - u) ** 2 * (c1[1] - p0[1])
            + 6 * (1 - u) * u * (c2[1] - c1[1])
            + 3 * u * u * (top[1] - c2[1])
        )
        n = math.hypot(tx, ty) or 1.0
        return (x, y), (-ty / n, tx / n)

    def side(u, s):
        (x, y), (nx, ny) = at(u)
        return (x + nx * SPRING_R * s, y + ny * SPRING_R * s)

    # the post inside the coil, a dark rod
    f.capsule(at(0.0)[0], at(1.0)[0], 2.2, STEEL_DEEP, group="rod")
    n = COILS
    for k in range(n):
        u0, u1 = (k + 0.0) / n, (k + 0.5) / n
        f.capsule(side(u0, -1), side(u1, 1), 1.3, STEEL_DEEP, group="coil_back")
    for k in range(n):
        u1, u2 = (k + 0.5) / n, (k + 1.0) / n
        f.capsule(side(u1, 1), side(u2, -1), 1.6, PISTON, group="coil_front")


def draw(p: Pose) -> Canvas:
    f = Canvas(
        size=space.size, style=Style(rim=RIM, rim_strength=0.42, outline=OUTLINE)
    )

    # --- the ballast: a scrap block, two weight plates chained to its side
    f.ellipse((61, 151), (2.6, 7.5), BRASS, group="weights")
    f.ellipse((65, 151), (2.6, 7.5), BRASS, group="weights")
    f.ellipse((65, 151), (1.0, 2.0), VOID, group="weights", lines=False)
    block = space.geometry.poly(
        [(64, 149), (68, 146), (94, 146), (99, 149), (101, 159.5), (62, 159.5)],
        normal=(0, -0.3, 1),
        bulge=0.8,
    )
    f.draw(block, STEEL, group="base")
    f.polygon(
        [(62, 153), (101, 153), (101, 156), (62, 156)],
        HAZARD,
        group="base",
        clip=block.mask,
        lines=False,
    )
    for k in range(6):
        f.polygon(
            [
                (64 + k * 7, 153),
                (67 + k * 7, 153),
                (65 + k * 7, 156),
                (62 + k * 7, 156),
            ],
            STEEL_DEEP,
            group="base",
            clip=block.mask,
            lines=False,
        )
    f.capsule(
        (66, 149.5), (97, 149.5), 0.5, PLATE, group="base", clip=block.mask, lines=False
    )
    # the flange the spring is bolted to
    f.polygon(
        [(71, 142), (89, 142), (91, 146), (69, 146)],
        PISTON,
        bulge=0.4,
        group="flange",
    )
    for x in (72.5, 87.5):
        f.ellipse((x, 144), (1.2, 1.0), STEEL_DEEP, group="flange", lines=False)
    f.ellipse((66, 157.5), (1.0, 1.0), PISTON, group="base", lines=False)
    f.ellipse((97, 157.5), (1.0, 1.0), PISTON, group="base", lines=False)

    # facing right, toward the hero: a blow lands on its face side and
    # rocks it back (-x)
    b = Body(PIVOT, -p.dx, p.dy, -p.rock)
    _spring(f, b(*PIVOT), -p.rock)

    # --- the torso
    # the far arm's stump, behind the shell
    f.ellipse(b(64, 99), (4.2, 4.2), STEEL_DEEP, group="far_stump")
    f.capsule(b(64, 99), b(59, 107), 3.2, STEEL_DEEP, end_radius=2.6, group="far_stump")

    # the socket it sits in on the spring
    f.polygon(
        [b(71, 117), b(89, 117), b(87, 124), b(73, 124)],
        STEEL_DEEP,
        bulge=0.4,
        group="socket",
    )
    shell = space.geometry.poly(
        [b(65, 95), b(95, 95), b(100, 103), b(96, 118), b(64, 118), b(60, 103)],
        normal=(0.1, -0.3, 1),
        bulge=0.9,
    )
    f.draw(shell, PLATE, group="shell")
    # the worn hazard band across the shoulders
    for x in (88, 93):
        f.polygon(
            [b(x, 96), b(x + 3, 96), b(x + 1, 101), b(x - 2, 101)],
            HAZARD,
            group="shell",
            clip=shell.mask,
            lines=False,
        )
    # a seam and the belly vents
    f.capsule(
        b(63, 108),
        b(97, 108),
        0.5,
        STEEL_DEEP,
        group="shell",
        clip=shell.mask,
        lines=False,
    )
    for k in range(4):
        f.polygon(
            [
                b(70 + k * 5, 111),
                b(72 + k * 5, 111),
                b(72 + k * 5, 116),
                b(70 + k * 5, 116),
            ],
            GRILLE,
            group="shell",
            clip=shell.mask,
            lines=False,
        )
    # the tally, scratched into the chest: a gate of five and two more
    tally = []
    for k in range(4):
        x = 67 + k * 2
        tally += [b(x, 99 + j) for j in range(6)]
    tally += [b(66 + j * 1.6, 104.5 - j * 1.1) for j in range(6)]
    tally += [b(78, 99 + j) for j in range(6)] + [b(80, 99 + j) for j in range(6)]
    f.pixels(tally, SCRATCH, group="tally")
    # a dent punched into the belly, with its shadowed lip
    f.ellipse(b(87, 112), (3.2, 2.2), STEEL_DEEP, group="dent", lines=False)
    f.pixels([b(85, 110), b(86, 110), b(87, 110)], SCRATCH, group="dent")

    # the near arm, sheared at the elbow: a stump, and its cables hanging
    f.ellipse(b(96, 99), (4.6, 4.6), PISTON, group="near_stump")
    stump_end = b(101, 107)
    f.capsule(b(96, 99), stump_end, 3.6, STEEL, end_radius=3.2, group="near_stump")
    f.ellipse(
        stump_end,
        (3.0, 1.6),
        VOID,
        rotation=-0.6 - p.rock,
        group="near_stump",
        lines=False,
    )
    # cables swing a beat behind the rock
    sway = p.rock * 6
    c0 = (stump_end[0] + 0.5, stump_end[1] + 1)
    c1 = (c0[0] + 1 + sway * 0.5, c0[1] + 5)
    c2 = (c0[0] + 2 + sway, c0[1] + 9)
    f.capsule(c0, c1, 0.8, STEEL_DEEP, group="cable")
    f.capsule(c1, c2, 0.8, STEEL_DEEP, group="cable")
    f.capsule(
        (c0[0] - 2, c0[1]),
        (c0[0] - 2 + sway * 0.6, c0[1] + 5),
        0.7,
        BRASS,
        group="cable",
    )
    tip = (c2[0], c2[1] + 1)
    if p.zap > 0:
        crackle(f, tip, 4, p.seed, n=2, faint=True)

    # --- the neck and the mask
    hb = Body(PIVOT, -p.dx - p.head[0], p.dy + p.head[1], -p.rock * 1.15)
    f.capsule(b(80, 96), hb(80.5, 90), 3.4, PISTON, group="neck")
    mask = space.geometry.poly(
        [
            hb(72, 70),
            hb(86, 68),
            hb(93, 73),
            hb(95, 81),
            hb(91, 89),
            hb(83, 93),
            hb(74, 91),
            hb(69, 83),
            hb(68, 76),
        ],
        normal=(0.25, -0.2, 1),
        bulge=1.0,
    )
    f.draw(mask, PLATE, group="mask")
    # the dent: a shadowed crater on the brow, and the crack it left
    f.ellipse(
        hb(76, 75),
        (3.6, 2.6),
        STEEL_DEEP,
        rotation=0.3,
        group="mask",
        clip=mask.mask,
        lines=False,
    )
    f.pixels([hb(74, 73), hb(75, 72), hb(76, 72)], SCRATCH, group="mask")
    f.pixels(
        [hb(79, 77), hb(80, 78), hb(80, 79), hb(81, 80)], SCRATCH_DEEP, group="mask"
    )
    # a brow ridge over the eye
    f.capsule(
        hb(82, 75), hb(92, 75), 0.9, PISTON, group="mask", clip=mask.mask, lines=False
    )
    # the mouth: a grille of slots, like a fencing mask
    for k in range(3):
        f.polygon(
            [
                hb(80 + k * 3, 86),
                hb(81 + k * 3, 86),
                hb(81 + k * 3, 90),
                hb(80 + k * 3, 90),
            ],
            GRILLE,
            group="mask",
            clip=mask.mask,
            lines=False,
        )
    # the lamp eye
    ec = hb(87.5, 80)
    r = 2.0 + 0.4 * p.glow + 1.2 * p.crit
    f.ellipse(
        ec, (3.8 + 0.8 * p.crit, 3.8 + 0.8 * p.crit), VOID, group="eye", lines=False
    )
    if p.flicker < 0.5:
        if p.crit > 0.85:
            lens = EYE_WHITE
        elif p.crit > 0.05:
            lens = EYE_HOT
        else:
            lens = EYE if p.glow > 0.5 else EYE_DIM
        f.ellipse(ec, (r, r), lens, group="eye")
        if p.crit > 0.05:
            # the flare: a hot cross-glint off the lens
            k = 3 + round(4 * p.crit)
            f.capsule(
                (ec[0] - k, ec[1]), (ec[0] + k, ec[1]), 0.5, EYE_HOT, group="glint"
            )
            f.capsule(
                (ec[0], ec[1] - k * 0.6),
                (ec[0], ec[1] + k * 0.6),
                0.5,
                EYE_HOT,
                group="glint",
            )
    # a bent antenna stub
    f.capsule(hb(75, 70), hb(72, 63), 0.8, STEEL, group="antenna")
    f.ellipse(hb(72, 63), (1.2, 1.2), PISTON, group="antenna")

    # --- the blow's spark, where the hero's strike landed (its left side)
    if 0 <= p.impact < 1:
        hit = b(99, 96)
        n = 4 if p.big else 2
        crackle(
            f,
            hit,
            (9 if p.big else 6) * (1 - 0.5 * p.impact),
            p.seed + 11,
            n=n,
            faint=p.impact > 0.5,
        )
        if p.impact < 0.4:
            f.ellipse(
                hit, (2.4 + 1.5 * p.big, 2.4 + 1.5 * p.big), ARC_HALO, group="flash"
            )
            f.ellipse(hit, (1.2 + p.big, 1.2 + p.big), SPARK, group="flash")
        # sparks flung back toward the hero
        d = 3 + 9 * p.impact
        for k, (ax, ay) in enumerate(
            ((-1, -0.6), (-1, 0.2), (-0.7, -1.1), (-0.4, 0.7))[:n]
        ):
            f.pixels(
                [(hit[0] - ax * d, hit[1] + ay * d + 3 * p.impact**2)],
                SPARK,
                group="spark",
            )
        if p.big and p.impact < 0.7:
            zap(f, hit, b(90, 112), p.seed + 3, jag=2.0, segs=3, faint=True)
    return f


# --- the clips ---------------------------------------------------------------


def _idle(t):
    return replace(
        G,
        rock=0.03 * wave(t, 1),
        dy=0.6 * ease_wave(t, 2),
        head=(0.0, round(0.6 * ease_wave(t, 2, -0.12))),
        glow=float(pulse(t, 0.25, 0.22) > 0 or pulse(t, 0.75, 0.0) > 0),
    )


LIGHT = [
    (0, replace(G, rock=0.06, impact=0.0, flicker=0, glow=1), "linear"),
    (1, replace(G, rock=0.17, dx=1, impact=0.35, head=(1, 0), flicker=1), "snap"),
    (3, replace(G, rock=-0.07, impact=0.9, head=(-1, 0), glow=1), "inout"),
    (4, replace(G, rock=0.03, glow=1), "inout"),
    (5, replace(G, glow=1), "inout"),
]

HEAVY = [
    (0, replace(G, rock=0.12, dy=1, impact=0.0, big=True, glow=1), "linear"),
    (
        1,
        replace(
            G, rock=0.36, dx=2, dy=4, impact=0.25, big=True, head=(1, 1), flicker=1
        ),
        "snap",
    ),
    (2, replace(G, rock=0.48, dx=3, dy=5, impact=0.55, big=True, head=(2, 1)), "out"),
    (
        3,
        replace(G, rock=0.42, dx=2, dy=3, impact=0.85, big=True, head=(1, 0), glow=1),
        "inout",
    ),
    (5, replace(G, rock=-0.22, dx=-1, dy=-2, head=(-2, -1), glow=1), "inout"),
    (7, replace(G, rock=0.10, dy=0, head=(1, 0), glow=1), "inout"),
    (8, replace(G, rock=-0.04, head=(0, 0), glow=1), "inout"),
    (9, replace(G, glow=1), "inout"),
]

UP = [
    (0, replace(G, dy=-2, impact=0.0, glow=1), "linear"),
    (1, replace(G, dy=-9, rock=0.04, impact=0.4, head=(0, 1), flicker=1), "snap"),
    (2, replace(G, dy=-10, rock=0.05, impact=0.8, head=(0, 1), glow=1), "out"),
    (4, replace(G, dy=4, rock=-0.02, head=(0, -1), glow=1), "in"),
    (5, replace(G, dy=-2, rock=0.01, glow=1), "inout"),
    (6, replace(G, dy=1, glow=1), "inout"),
    (7, replace(G, glow=1), "inout"),
]

CRIT_EYE = [1.0, 1.0, 0.8, 0.7, 0.6, 0.5, 0.4, 0.25, 0.1, 0.0]


def pose_at(clip, i):
    t = i / CLIPS[clip][0]
    if clip == "idle":
        return replace(_idle(t), zap=float(i in (15, 16)), seed=i)
    if clip == "hurt_crit":
        p = keyed(HEAVY, i)
        return replace(p, crit=CRIT_EYE[i], flicker=0.0, seed=i + 40)
    keys = {"hurt": LIGHT, "hurt_heavy": HEAVY, "hurt_up": UP}[clip]
    p = keyed(keys, i)
    # keyed blends flags: keep the flicker and impact only where keyed
    return replace(p, flicker=round(p.flicker), seed=i)
