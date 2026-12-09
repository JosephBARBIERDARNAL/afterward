"""L — Ivory.

A god carved in porcelain: a body of smooth ivory, one colour shaded in cool
grey-violet, glossy where the light strikes it, its chest and abdomen cut in
the planes of a statue. Over the face a black obsidian mask, glossy and
faceted, with one red slit for an eye, bound round the skull by a band of the
same glass; from the back of that band a mane of light streams on the air,
white-hot at the root and cooling to crimson and a deep red, shedding red
embers. Calm and upright, the lead fist loosely forward.
"""

import math

from art.motion import wave
from tinyworld import Canvas, Material, Style

from .space import space

TITLE = "Ivory"
FRAMES = 64
FPS = 24

# the porcelain, near and far: shadow violet up to a warm white, with a
# white highlight where the light glances off it
IVORY = Material(
    ["#4f4a63", "#7b7590", "#a9a3b6", "#cfcad3", "#ebe6e2"],
    line="#3a3549",
    dither=0.0,
    ambient=0.18,
    gloss=0.05,
    spec="#ffffff",
)
IVORY_FAR = Material(
    ["#3f3a52", "#625c78", "#8a849b", "#aea8b8", "#c9c4cc"],
    line="#2c2838",
    dither=0.0,
    ambient=0.18,
)
CARVE = Material(
    ["#8f89a0"], rim=False, ambient=1.0, dither=0.0
)  # lines cut in the stone
CARVE_DEEP = Material(["#6b6580"], rim=False, ambient=1.0, dither=0.0)

# the obsidian of the mask and its band
GLASS = Material(
    ["#06060b", "#0c0c15", "#151524", "#22223a"],
    line="#020205",
    dither=0.0,
    ambient=0.0,
)
GLASS_EDGE = Material(["#5c5c86"], rim=False, ambient=1.0, dither=0.0)
GLINT = Material(["#ffffff"], emissive=True)
EYE = [
    Material(["#ff3048"], emissive=True),
    Material(["#ffd0d6"], emissive=True),
    Material(["#ffffff"], emissive=True),
]

# the mane, root to tip
MANE = [
    Material(["#ffd9d6"], emissive=True),
    Material(["#ffffff"], emissive=True),
    Material(["#ffc9c6"], emissive=True),
    Material(["#ff8a8a"], emissive=True),
    Material(["#f2484f"], emissive=True),
    Material(["#d0213a"], emissive=True),
    Material(["#a3142d"], emissive=True),
    Material(["#6e0b20"], emissive=True),
]
CRACK = [
    Material(["#9e1830"], emissive=True),
    Material(["#e8384a"], emissive=True),
    Material(["#ffb8be"], emissive=True),
]
EMBER = [
    Material(["#ffd6d2"], emissive=True),
    Material(["#f0404c"], emissive=True),
    Material(["#8e1027"], emissive=True),
]

# the feet, drawn by hand: ankle, the bump of its bone, the instep sloping
# to the toes, the heel, and a sole lifted under the arch. `w` lit, `m` mid,
# `d` shade, `s` deep shade, `h` highlight, `o` the sole.
NEAR_FOOT = """
...smww.......
...smwwh......
..smmmwwh.....
.sdmmmmwwhh...
sddmmmsmmwwhh.
sddmmmmsmmmwwh
sdd....msmmmmw
ooo.....oooooo
"""
FAR_FOOT = """
...smw.......
...smwh......
..smmmwh.....
.sdmmmmwhh...
sddmmmsmmwhh.
sddmmmmsmmmwh
sdd....msmmmw
ooo.....ooooo
"""
# the head, drawn by hand: an ivory skull under a mask of black glass that
# covers the face, two planes meeting at a lit ridge, a pointed chin, and a
# crest running back over the skull to where the mane pours out. The eye is
# drawn on it.
HEAD = """
.....kkHE.....
...kkkHHSE....
..vkwwHHHGE...
.uvwwwHHGGEg..
.uvwwwHGGGGEg.
kuvwwHGGGGGEg.
kuvwwGGGGGGEgg
.uvwwGGGGGGEgg
.uvviGGGGGGEg.
..uviGGGGGHEg.
...uvGGGGHEg..
....uvGGGEg...
......vGGg....
.......Gg.....
"""
HEAD_PAL = {
    "w": "#ebe6e2",
    "i": "#cfcad3",
    "v": "#a9a3b6",
    "u": "#7b7590",
    "k": "#07070c",
    "g": "#0e0e18",
    "G": "#1a1a2b",
    "H": "#2a2a44",
    "E": "#7a7aa8",
    "S": "#d8d8ff",
}
FOOT_NEAR = {
    "h": "#ffffff",
    "w": "#e6e1dd",
    "m": "#b3adbe",
    "d": "#837d97",
    "s": "#5a5470",
    "o": "#2e2a3b",
}
FOOT_FAR = {
    "h": "#d8d3d8",
    "w": "#bdb8c2",
    "m": "#918aa2",
    "d": "#6a6480",
    "s": "#4a4560",
    "o": "#24212f",
}


def strand_points(root, t, k, n):
    """One strand of the mane: out of the band's back, lifted a little on
    the air and trailing behind, a travelling wave running down it. Each
    strand rides its own phase, so they ripple apart and back together."""
    u0 = k / max(1, n - 1)
    length = 28 + 8 * math.sin(math.pi * (0.25 + 0.75 * u0)) + (k % 2) * 4
    base = math.radians(160 + 48 * u0)  # pointing back, fanned downward
    ph = (k * 0.173) % 1.0
    steps = 14
    pts = [root]
    x, y = root
    for i in range(1, steps + 1):
        u = i / steps
        ang = base + 0.12 * u + 0.34 * u * math.sin(math.tau * (t * 2 - u * 1.2 + ph))
        ang += 0.05 * math.sin(math.tau * (t * 3 - u * 2.1 + ph * 2))
        step = length / steps
        x += step * math.cos(ang)
        y -= step * math.sin(ang)
        y += step * 0.45 * u * u  # the tip settles as the air lets it go
        pts.append((x, y))
    return pts


def frame(t: float) -> Canvas:
    f = Canvas(
        size=space.size,
        style=Style(rim="#ff9aa6", rim_strength=0.22, outline="#0b0910"),
    )
    breath = (1 - math.cos(math.tau * t * 2)) / 2  # two breaths a loop
    lift = round(breath)  # chest, arms and head rise a pixel
    sy = 73 - lift  # shoulder line
    hx, hy = 69, 65 - lift  # middle of the head
    drift = round(0.5 + 0.5 * wave(t, 1, 0.3))  # the lead fist's slow drift

    # --- the mane, behind everything -----------------------------------
    n = 6
    strands, tips = [], []
    for k in range(n):
        # out of the back of the band, top to bottom
        root = (hx - 6.5 + (1.5 if k == 0 else 0), hy - 3.5 + 4.0 * k / (n - 1))
        pts = strand_points(root, t, k, n)
        strands.append(pts)
        tips.append(pts[-1])
    for k in reversed(range(n)):
        pts = strands[k]
        width = 0.78 if k % 2 == 0 else 0.6
        steps = len(pts) - 1
        for i in range(steps):
            u = i / steps
            mat = MANE[min(len(MANE) - 1, int(u * len(MANE)))]
            r = width * (1 - 0.55 * u)
            f.capsule(pts[i], pts[i + 1], r, mat, end_radius=r * 0.92, group="mane")

    # embers off the tips: born at a tip, drifting back and up, cooling
    for k in range(8):
        trips = 1 + (k % 2)
        u = (t * trips + (k * 0.287) % 1.0) % 1.0
        life = 0.6
        if u < life:
            v = u / life
            src = strands[(k * 2) % n][10 + (k % 4)]
            x = src[0] - v * (8 + (k % 3) * 3)
            y = (
                src[1]
                - v * (6 + (k % 4) * 2)
                + 1.6 * math.sin(math.tau * (v + k * 0.21))
            )
            mat = EMBER[0] if v < 0.2 else EMBER[1] if v < 0.6 else EMBER[2]
            f.pixels([(x, y)], mat)

    # --- far leg: a little forward, the knee soft -----------------------
    f.capsule((70, 95), (73, 108), 3.6, IVORY_FAR, end_radius=2.9, group="farleg")
    f.capsule((73, 108), (74.5, 119.5), 2.8, IVORY_FAR, end_radius=1.8, group="farleg")
    fm, fc = space.geometry.stamp(FAR_FOOT, (71, 119), FOOT_FAR)
    f.paint(fm, fc, group="farleg")

    # --- far arm: the lead, forearm forward, fist loose -----------------
    fsh = (77, sy + 2)
    felb = (80, sy + 12)
    ffist = (85.5, sy + 14 + drift)
    f.capsule(fsh, felb, 3.1, IVORY_FAR, end_radius=2.4, group="farm")
    f.capsule(
        felb, (ffist[0] - 2, ffist[1]), 2.3, IVORY_FAR, end_radius=2.1, group="farm"
    )
    f.ellipse((ffist[0], ffist[1]), (2.8, 2.6), IVORY_FAR, group="farm")
    f.pixels(
        [(ffist[0] + 1, ffist[1] - 1), (ffist[0] + 1, ffist[1] + 1)],
        CARVE_DEEP,
        group="farm",
    )

    # --- near leg: straight, the weight on it ---------------------------
    f.capsule((63, 95), (61, 108), 3.9, IVORY, end_radius=3.1, group="nearleg")
    f.capsule((61, 108), (60, 119.5), 3.0, IVORY, end_radius=1.9, group="nearleg")
    f.pixels([(60, 107), (61, 108)], CARVE, group="nearleg")  # the knee
    nm, nc = space.geometry.stamp(NEAR_FOOT, (56, 119), FOOT_NEAR)
    f.paint(nm, nc, group="nearleg")

    # --- torso: a statue's chest, drawn in at the waist -----------------
    g = "torso"
    # a broad chest tapering hard to the waist
    f.polygon(
        [
            (56, sy + 1),
            (79, sy + 1),
            (77, sy + 8),
            (73, sy + 15),
            (71, 90),
            (63, 90),
            (61, sy + 15),
            (58, sy + 8),
        ],
        IVORY,
        normal=(-0.1, -0.2, 1),
        bulge=0.9,
        group=g,
    )
    # the pelvis, a shade under
    f.polygon(
        [(62.5, 89), (72, 89), (73, 95), (68, 99), (62, 95)],
        IVORY,
        normal=(0, 0.45, 0.9),
        bulge=0.4,
        group=g,
    )
    # pecs, two lit swells meeting at the sternum
    f.ellipse((63, sy + 4.5), (5.0, 3.5), IVORY, flat=0.25, group=g)
    f.ellipse((71.5, sy + 4.5), (4.6, 3.3), IVORY, flat=0.25, group=g)
    # carved lines: the sternum, under the pecs, the abdomen and the hips
    carve = [(67, sy + 3 + i) for i in range(5)]  # the sternum
    carve += [(60 + i, sy + 8) for i in range(6)] + [
        (69 + i, sy + 8) for i in range(5)
    ]  # under the pecs
    carve += [(67, sy + 11 + i) for i in range(6)]  # the line of the abdomen
    carve += [(64, sy + 12), (65, sy + 12), (69, sy + 12), (70, sy + 12)]
    carve += [(63, 91), (64, 92), (71, 91), (70, 92)]  # the hips
    f.pixels(carve, CARVE, group=g)
    # a crack of red light from the collarbone down across the chest, as in
    # mended porcelain, warming with each breath
    crack = [
        (66, sy - 1),
        (66, sy),
        (65, sy + 1),
        (65, sy + 2),
        (64, sy + 3),
        (64, sy + 4),
        (63, sy + 5),
        (64, sy + 6),
        (63, sy + 7),
    ]
    f.pixels(crack, CRACK[1] if breath > 0.55 else CRACK[0], group="crack")
    f.pixels([(64, sy + 4)], CRACK[2] if breath > 0.8 else CRACK[1], group="crack")

    # --- neck and head ---------------------------------------------------
    f.capsule(
        (66, sy - 4), (66.5, sy + 1), 2.2, IVORY_FAR, end_radius=2.8, group="neck"
    )
    x0, y0 = hx - 7, hy - 7
    hm, hc = space.geometry.stamp(HEAD, (x0, y0), HEAD_PAL)
    f.paint(hm, hc, group="head")
    # the eye: one slit across the mask, slanting down to the front, a
    # glint running along it now and then
    slit = [
        (x0 + 7, y0 + 6),
        (x0 + 8, y0 + 6),
        (x0 + 9, y0 + 6),
        (x0 + 10, y0 + 7),
        (x0 + 11, y0 + 7),
        (x0 + 12, y0 + 7),
    ]
    f.pixels(slit, EYE[0], group="eye")
    f.pixels([slit[3]], EYE[1], group="eye")
    run = (t - 0.6) % 1.0 / 0.06
    if run < 1:
        f.pixels([slit[min(5, int(run * 6))]], EYE[2], group="eye")

    # --- near arm: relaxed at the side ----------------------------------
    nsh = (57.5, sy + 2)
    nelb = (55, sy + 12)
    nfist = (56, sy + 22)
    f.capsule(nsh, nelb, 3.4, IVORY, end_radius=2.5, group="narm")
    f.ellipse((57.5, sy + 2.5), (3.8, 3.3), IVORY, group="narm")  # the deltoid
    f.capsule(nelb, (nfist[0], nfist[1] - 2), 2.6, IVORY, end_radius=2.0, group="narm")
    f.ellipse(nfist, (2.7, 3.0), IVORY, group="narm")
    f.pixels(
        [(nfist[0] + 1, nfist[1] - 1), (nfist[0] + 1, nfist[1] + 1)],
        CARVE_DEEP,
        group="narm",
    )

    # a glint over the mask's brow and one down the near shoulder, once a loop
    for (a, b), at in (
        (((hx - 1, hy - 5), (hx + 2, hy - 3)), 0.3),
        (((54, sy + 1), (58, sy - 1)), 0.75),
    ):
        u = (t - at) % 1.0 / 0.08
        if u < 1:
            f.pixels([(a[0] + (b[0] - a[0]) * u, a[1] + (b[1] - a[1]) * u)], GLINT)
    return f
