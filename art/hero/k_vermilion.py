"""K — Vermilion.

The refined heir of the Oni. A lean, elegant figure of matte black, one
colour from head to foot, its form told by cool highlights alone. Its face is
a smooth white porcelain mask, noh-like: a gentle oval, two narrow slits and
one thin vermilion line falling down it. From the back of the skull pours a
mane of fine light, white at the root, vermilion along its length, a deep red
at the tips, flowing in the air; the same light trails from the elbows and the
heels as if the air were always moving past. Pale dust drifts by. A poised
stance: weight back, the lead fist forward at the chest, the rear one low.
"""

import math

from art.motion import wave
from tinyworld import Canvas, Material, Style

from .space import space

TITLE = "Vermilion"
FRAMES = 64
FPS = 24

# one black, from shadow to its coolest highlight
BODY = Material(
    ["#060609", "#0d0d12", "#171820", "#242630", "#3a3e4c", "#5c6276"],
    line="#030305",
    dither=0.0,
    ambient=-0.12,
    gloss=0.06,
    spec="#7d8496",
)
# the far limbs, a step further into the dark
BODY_FAR = Material(
    ["#040406", "#08080c", "#0e0f14", "#15161d", "#1f212a", "#2d313d"],
    line="#020203",
    dither=0.0,
    ambient=0.1,
)
PORCELAIN = Material(
    ["#9a96a0", "#c8c4c8", "#e6e2e0", "#f8f5f1", "#ffffff"],
    line="#3a3440",
    dither=0.0,
    ambient=0.2,
)

# the light, root to tip
LIGHT = [
    Material(["#ffffff"], emissive=True),
    Material(["#fff0e8"], emissive=True),
    Material(["#ffc9b4"], emissive=True),
    Material(["#ff9472"], emissive=True),
    Material(["#ff5a3a"], emissive=True),
    Material(["#e8361f"], emissive=True),
    Material(["#b8201c"], emissive=True),
    Material(["#7e1219"], emissive=True),
]
SPARK = [
    Material(["#ffe4d8"], emissive=True),
    Material(["#ff5a3a"], emissive=True),
    Material(["#8a1a1c"], emissive=True),
]
DUST = [
    Material(["#b8bccb"], rim=False, ambient=1.0, dither=0.0),
    Material(["#6e7383"], rim=False, ambient=1.0, dither=0.0),
]

# hand-drawn pixels share one palette: the body's tones, the sole, the mask
PAL = {
    "0": "#030305",
    "1": "#0c0c11",
    "2": "#13141a",
    "3": "#1c1e26",
    "4": "#2a2d38",
    "5": "#3f4453",
    "6": "#6c7389",
    "s": "#3a3e4c",
    "S": "#262934",
}

# The near foot, pointing right in three-quarter view: a narrow ankle, the
# instep sloping down to a toe cap parted by a seam, a heel rounding off
# behind, a dark sole.
NEAR_FOOT = """
...456.....
...4566....
..3456666..
..33455666.
.2333452665
.2233342556
..sssssssss
"""
# The lead foot, a step further away and turned a touch more side-on.
FAR_FOOT = """
..345....
..34566..
.2334566.
.22334256
.22233245
..SSSSSSS
"""


def chain(root, t, length, base_deg, droop, phase, n=12, amp=0.32, lift=0.0):
    """A strand streaming back (left) from `root` in the moving air: a
    travelling wave down it, drooping as it goes."""
    pts = [root]
    x, y = root
    step = length / n
    for i in range(1, n + 1):
        u = i / n
        ang = math.radians(base_deg) + amp * u * math.sin(
            math.tau * (t * 2 + phase - u * 1.2)
        )
        ang += 0.05 * math.sin(math.tau * (t * 3 + phase * 2 - u * 2.2))
        x += step * math.cos(ang)
        y -= step * math.sin(ang)
        y += step * droop * u * u - lift * step * (1 - u)
        pts.append((x, y))
    return pts


def draw_light(f, pts, width, start=0, group="light"):
    """White where it leaves the body, vermilion along it, deep red at the
    tip; it thins as it goes."""
    n = len(pts) - 1
    for i in range(n):
        u = i / n
        mat = space.light[
            min(len(space.light) - 1, start + int(u * (len(space.light) - start)))
        ]
        r = width * (1 - 0.55 * u)
        f.capsule(pts[i], pts[i + 1], r, mat, end_radius=r * 0.9, group=group)


def limb(f, a, b, ra, rb, mat, group):
    f.capsule(a, b, ra, mat, end_radius=rb, group=group)


def frame(t: float) -> Canvas:
    f = Canvas(
        size=space.size,
        style=Style(rim="#9aa6c8", rim_strength=0.42, outline="#050408"),
    )
    breath = (1 - math.cos(math.tau * t * 2)) / 2  # two breaths a loop
    lift = round(breath)  # chest, arms and head rise a pixel
    sy = 74 - lift  # shoulder line
    hx, hy = 71, 65 - lift  # middle of the head
    drift = round(0.5 + 0.5 * wave(t, 1, 0.3))  # the lead fist's slow drift

    # --- the mane, behind everything ------------------------------------
    mane = []
    for k in range(9):
        u0 = k / 8
        a = math.radians(-60 - 110 * u0)  # crown round to the nape
        root = (hx - 2 + 4.6 * math.cos(a), hy - 1 + 5.2 * math.sin(a))
        length = 24 + 9 * math.sin(math.pi * (0.25 + 0.6 * u0)) + (k % 3) * 2.5
        pts = chain(root, t, length, 168 + 34 * u0, 0.55, (k * 0.141) % 1.0, amp=0.34)
        mane.append(pts)
    for k in reversed(range(9)):
        draw_light(f, mane[k], 0.85 if k % 3 else 1.05)
    tips = [p[-1] for p in mane]

    # sparks shed off the tips, cooling as they drift back
    for k in range(8):
        trips = 1 + (k % 2)
        u = (t * trips + (k * 0.287) % 1.0) % 1.0
        if u < 0.5:
            v = u / 0.5
            sx, sy0 = tips[(k * 4 + 1) % 9]
            x = sx - 2 - v * (8 + (k % 3) * 3)
            y = (
                sy0
                - v * (3 + (k % 4) * 1.5)
                + 1.5 * math.sin(math.tau * (v + k * 0.21))
            )
            f.pixels(
                [(x, y)], SPARK[0] if v < 0.25 else SPARK[1] if v < 0.65 else SPARK[2]
            )

    # --- the far (lead) leg, forward and light ----------------------------
    limb(f, (70, 96), (75, 108), 2.9, 2.2, BODY_FAR, "farleg")
    limb(f, (75, 108), (78, 119.5), 2.2, 1.5, BODY_FAR, "farleg")
    # a light trail off the heel
    draw_light(
        f,
        chain((74.5, 123), t, 13, 172, -0.25, 0.35, n=8, amp=0.5),
        0.6,
        start=1,
        group="farleg_trail",
    )
    m, c = space.geometry.stamp(FAR_FOOT, (75, 121), PAL)
    f.paint(m, c, group="farleg")

    # --- the far (lead) arm, the fist forward at the chest ---------------
    fsh = (75, sy + 2)
    felb = (80, sy + 11)
    ffist = (86, sy + 6 + drift)
    limb(f, fsh, felb, 2.4, 1.9, BODY_FAR, "farm")
    draw_light(
        f,
        chain((felb[0] - 1, felb[1] + 1.5), t, 13, 192, -0.15, 0.6, n=8, amp=0.5),
        0.6,
        start=1,
        group="farm_trail",
    )
    limb(f, felb, (ffist[0] - 1.5, ffist[1] + 0.5), 1.9, 1.7, BODY_FAR, "farm")
    f.ellipse((ffist[0], ffist[1]), (2.5, 2.4), BODY_FAR, group="farm")
    f.pixels(
        [(ffist[0] + 1.5, ffist[1] - 1.5 + i) for i in range(3)],
        Material(["#2d313d"], rim=False, ambient=1.0),
        group="farm",
    )

    # --- the near (rear) leg, straight, the weight on it ------------------
    limb(f, (62.5, 96), (59.5, 109), 3.2, 2.4, BODY, "nearleg")
    f.ellipse((59.6, 109), (2.2, 1.9), BODY, group="nearleg")  # knee cap
    limb(f, (59.5, 109), (58, 120), 2.4, 1.6, BODY, "nearleg")
    draw_light(
        f,
        chain((53.5, 123.5), t, 14, 172, -0.25, 0.1, n=8, amp=0.5),
        0.65,
        start=1,
        group="nearleg_trail",
    )
    m, c = space.geometry.stamp(NEAR_FOOT, (54, 120), PAL)
    f.paint(m, c, group="nearleg")

    # --- torso: two pecs over a tapering belly, the pelvis below -------
    g = "torso"
    f.polygon(
        [(59, sy), (76.5, sy - 0.5), (75.5, sy + 6), (61, sy + 7)],
        BODY,
        normal=(-0.1, -0.5, 1),
        bulge=0.6,
        group=g,
    )
    # the trapezius, sloping from the neck to the shoulders
    f.polygon(
        [(65, sy - 4), (70, sy - 4.5), (76, sy), (59, sy + 0.5)],
        BODY,
        normal=(-0.2, -0.8, 0.6),
        bulge=0.3,
        group=g,
    )
    f.polygon(
        [(61.5, sy + 6), (72.5, sy + 6), (71, 90.5), (62.5, 90.5)],
        BODY,
        normal=(-0.15, -0.1, 1),
        bulge=0.35,
        group=g,
        light_bias=-0.13,
    )
    f.polygon(
        [(62.5, 89), (71, 89), (71.5, 94), (68, 99), (65.5, 99), (62, 94)],
        BODY,
        normal=(-0.1, 0.0, 1),
        bulge=0.3,
        group=g,
        light_bias=-0.12,
    )
    f.ellipse(
        (63.8, sy + 4.4), (4.0, 3.2), BODY, rotation=0.1, group=g, light_bias=0.07
    )
    f.ellipse((71.2, sy + 4.0), (3.6, 3.0), BODY, rotation=-0.1, group=g)
    # a few cuts: the sternum, the line under each pec, the belly's rows,
    # each with a highlight on its lit side
    cuts = """
...............
...............
...............
..hhh.....hh...
...111...11....
....1.1.1......
.......1.......
.......h.......
.......1.......
...............
.......h.......
.......1.......
...............
"""
    m, cc = space.geometry.stamp(cuts, (60, sy + 1), {"1": "#07070a", "h": "#2f3340"})
    f.paint(m & f.alpha, cc, group=g)

    # --- neck and head --------------------------------------------------
    f.capsule((69, sy - 5), (67.5, sy + 1), 2.1, BODY, end_radius=2.7, group="neck")
    f.ellipse((hx - 0.8, hy), (5.2, 6.0), BODY, rotation=0.1, group="head")
    # the socket at the back of the skull where the light pours out
    f.ellipse(
        (hx - 4.4, hy - 1.5), (1.4, 2.4), space.light[4], rotation=0.4, group="head"
    )
    f.pixels([(hx - 4, hy - 2), (hx - 4, hy - 1)], space.light[1], group="head")

    # the mask, drawn by hand: a narrow porcelain oval turned three-quarters
    # right, lit from the upper left, its far cheek turning into shade; two
    # thin slits; one vermilion line falling through the near eye
    mask = """
..aavb...
.waavbb..
waaavbbc.
waaavbbc.
aeeavaec.
aaeavabcc
aaaavbbbc
aaaavbbc.
.aaavbbc.
.aaavbc..
..abvcc..
...ccd...
"""
    m, cc = space.geometry.stamp(
        mask,
        (hx, hy - 6),
        {
            "w": "#ffffff",
            "a": "#f2eee9",
            "b": "#d8d3d2",
            "c": "#aea8b0",
            "d": "#86808e",
            "e": "#140f16",
            "v": "#d42c1c",
        },
    )
    f.paint(m, cc, group="mask")
    # a glint running along the near slit now and then
    run = (t - 0.6) % 1.0 / 0.06
    if run < 1:
        f.pixels(
            [(hx + 1 + int(run * 3), hy - 2)],
            Material(["#ff8e7a"], emissive=True),
            group="mask",
        )

    # --- the near (rear) arm, the fist low by the hip ---------------------
    nsh = (60, sy + 2)
    nelb = (56.5, sy + 12)
    nfist = (58, sy + 21)
    f.ellipse((60, sy + 2.5), (3.0, 2.9), BODY, rotation=-0.3, group="narm")  # deltoid
    limb(f, nsh, nelb, 2.5, 2.0, BODY, "narm")
    draw_light(
        f,
        chain((nelb[0] - 1.5, nelb[1] + 0.5), t, 14, 188, -0.15, 0.85, n=8, amp=0.5),
        0.65,
        start=1,
        group="narm_trail",
    )
    limb(f, nelb, (nfist[0], nfist[1] - 1.5), 2.0, 1.8, BODY, "narm")
    f.ellipse(nfist, (2.5, 2.7), BODY, group="narm")
    f.pixels(
        [(nfist[0] + 1.5, nfist[1] - 1 + i) for i in range(3)],
        Material(["#3f4453"], rim=False, ambient=1.0),
        group="narm",
    )

    # --- dust drifting by on the air -----------------------------------
    for k in range(7):
        trips = 1 + (k % 2)
        u = (t * trips + (k * 0.377) % 1.0) % 1.0
        x = 100 - u * 70 + (k * 7) % 11
        y = 70 + (k * 13) % 50 + 2.0 * math.sin(math.tau * (u * 2 + k * 0.3))
        if 0.05 < u < 0.95:
            f.pixels([(x, y)], DUST[k % 2], outline=False)
    _ = space.geometry.poly
    return f
