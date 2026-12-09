"""G — The Comet.

A lean figure of dark obsidian, every limb cut in two planes like the
Glassborn's, with a sleek faceless skull swept back into a long crown. From
it streams a mane of light, a comet's tail: fine strands flowing back in
travelling waves, white-hot at the root, cooling through violet to a deep
crimson at the tips, shedding sparks that drift off and die. Faint seams of
the same light run down the chest and forearms; where a face would be, one
thin line burns. A poised, ready stance: weight back, the lead fist loosely
forward, the lead foot light on its toe.
"""

import math

from art.motion import pulse, wave
from tinyworld import Canvas, Material, Style

from .space import space

TITLE = "The Comet"
FRAMES = 64
FPS = 24

GLASS = Material(
    ["#030308", "#06070e", "#0a0c18", "#0f1326", "#161d3a", "#202a52"],
    line="#020206",
    dither=0.0,
    ambient=0.0,
)
GLASS_HI = Material(
    ["#05050b", "#090b16", "#0e1224", "#151b36", "#1f284e", "#2e3b6c"],
    line="#020206",
    dither=0.0,
    ambient=0.0,
)
SKULL = Material(
    ["#05050b", "#090b16", "#0e1224", "#151b36", "#1f284e", "#2e3b6c"],
    line="#020206",
    dither=0.0,
    ambient=0.0,
)
EDGE = Material(["#8a8fe6"], rim=False, ambient=1.0, dither=0.0)
EDGE_DIM = Material(["#3c4692"], rim=False, ambient=1.0, dither=0.0)
GLINT = Material(["#ffffff"], emissive=True)
FACE = [
    Material(["#b99cff"], emissive=True),
    Material(["#ffffff"], emissive=True),
    Material(["#efe6ff"], emissive=True),
]
SEAM = [Material(["#4b2c8f"], emissive=True), Material(["#7b54d6"], emissive=True)]

# the mane, root to tip: white-hot, lavender, violet, then a cooling crimson
MANE = [
    Material(["#ffffff"], emissive=True),
    Material(["#f1e8ff"], emissive=True),
    Material(["#d2bcff"], emissive=True),
    Material(["#a982ff"], emissive=True),
    Material(["#8352ea"], emissive=True),
    Material(["#9a2f9e"], emissive=True),
    Material(["#b8204e"], emissive=True),
    Material(["#8a1236"], emissive=True),
]
STRAND_ROOT = Material(
    ["#0b0d1c", "#1a1f3e", "#2c3466"], line="#020206", dither=0.0, ambient=0.2
)
SPARK = [
    Material(["#ffe9f0"], emissive=True),
    Material(["#e0405e"], emissive=True),
    Material(["#8a1236"], emissive=True),
]


def facet(f, pts, normal, mat=GLASS, group=None):
    f.polygon(pts, mat, normal=normal, group=group)


def edge(f, a, b, mat=EDGE, group=None):
    """A lit edge, one pixel wide, from a to b."""
    n = int(max(abs(b[0] - a[0]), abs(b[1] - a[1])) * 2) + 1
    pts = [
        (a[0] + (b[0] - a[0]) * i / n, a[1] + (b[1] - a[1]) * i / n)
        for i in range(n + 1)
    ]
    f.pixels(pts, mat, group=group, lines=False, outline=True)


def prism(f, a, b, wa, wb, group, mat=GLASS, ridge=True):
    """A limb: two planes either side of its axis, the one on the light's
    side lit, the other in shadow."""
    dx, dy = b[0] - a[0], b[1] - a[1]
    ll = math.hypot(dx, dy) or 1.0
    px, py = -dy / ll, dx / ll
    la = (a[0] + px * wa, a[1] + py * wa)
    lb = (b[0] + px * wb, b[1] + py * wb)
    ra = (a[0] - px * wa, a[1] - py * wa)
    rb = (b[0] - px * wb, b[1] - py * wb)
    ma = (a[0] + px * wa * 0.25, a[1] + py * wa * 0.25)
    mb = (b[0] + px * wb * 0.25, b[1] + py * wb * 0.25)
    facet(f, [la, ma, mb, lb], (-0.62, -0.38, 0.7), mat, group)
    facet(f, [ma, ra, rb, mb], (0.55, 0.15, 0.82), mat, group)
    if ridge:
        edge(f, ma, mb, EDGE_DIM, group)


def gem(f, c, r, group, mat=GLASS_HI, lit=True):
    """A joint or fist: a diamond of four facets."""
    x, y = c
    top, rt, bot, lf = (x, y - r), (x + r, y), (x, y + r * 1.1), (x - r, y)
    facet(f, [lf, top, (x, y)], (-0.6, -0.6, 0.55), mat, group)
    facet(f, [top, rt, (x, y)], (0.4, -0.6, 0.7), mat, group)
    facet(f, [(x, y), rt, bot], (0.6, 0.4, 0.7), mat, group)
    facet(f, [lf, (x, y), bot], (-0.5, 0.3, 0.8), mat, group)
    if lit:
        edge(f, lf, top, EDGE, group)


def fist(f, c, r, group, mat=GLASS_HI):
    """A stone fist: a blunt block of knuckles, cut in three planes."""
    x, y = c
    facet(
        f,
        [
            (x - r, y - r * 0.6),
            (x + r * 0.4, y - r),
            (x + r, y - r * 0.3),
            (x + r * 0.2, y),
        ],
        (-0.3, -0.85, 0.45),
        mat,
        group,
    )
    facet(
        f,
        [
            (x - r, y - r * 0.6),
            (x + r * 0.2, y),
            (x + r * 0.1, y + r),
            (x - r * 0.9, y + r * 0.7),
        ],
        (-0.7, 0.0, 0.7),
        mat,
        group,
    )
    facet(
        f,
        [
            (x + r * 0.2, y),
            (x + r, y - r * 0.3),
            (x + r * 1.05, y + r * 0.6),
            (x + r * 0.1, y + r),
        ],
        (0.6, 0.2, 0.78),
        mat,
        group,
    )
    edge(f, (x - r, y - r * 0.6), (x + r * 0.4, y - r), EDGE, group)


def mane_points(root, t, k, n_strands):
    """One strand of the mane: swept back and a little up off the crown,
    drooping toward its tip, a travelling wave running down it. Every
    strand rides its own phase, so the mane ripples rather than swings."""
    u0 = k / max(1, n_strands - 1)  # 0 = top strand, 1 = lowest
    length = 26 + 10 * math.sin(math.pi * (0.3 + 0.7 * u0)) + (k % 3) * 3
    base_ang = math.radians(162 + 46 * u0)  # pointing back (left), fanned
    ph = (k * 0.137) % 1.0
    n = 14
    pts = [root]
    x, y = root
    for i in range(1, n + 1):
        u = i / n
        ang = (
            base_ang + 0.18 * u + 0.38 * u * math.sin(math.tau * (t * 2 - u * 1.1 + ph))
        )
        ang += 0.06 * math.sin(math.tau * (t * 3 + ph * 2 - u * 2.0))
        step = length / n
        x += step * math.cos(ang)
        y -= step * math.sin(ang)
        y += step * 0.62 * u * u  # the tail droops as it goes
        pts.append((x, y))
    return pts, length


def draw_strand(f, pts, width):
    """Dark stone at the root, catching fire a little way off the skull,
    then cooling to its tip."""
    n = len(pts) - 1
    for i in range(n):
        u = i / n
        if u < 0.18:
            mat = STRAND_ROOT
        else:
            v = (u - 0.18) / 0.82
            mat = MANE[min(len(MANE) - 1, int(v * len(MANE)))]
        r = width * (1 - 0.6 * u)
        f.capsule(pts[i], pts[i + 1], r, mat, end_radius=r * 0.92, group="mane")


def frame(t: float) -> Canvas:
    f = Canvas(
        size=space.size,
        style=Style(rim="#b49aff", rim_strength=0.34, outline="#04030a"),
    )
    breath = (1 - math.cos(math.tau * t * 2)) / 2  # two breaths a loop
    lift = round(breath)  # chest, arms and head rise a pixel
    sy = 73 - lift  # shoulder line
    hx, hy = 70, 63 - lift  # middle of the head
    drift = round(0.5 + 0.5 * wave(t, 1, 0.3))  # the lead fist's slow drift

    # --- the mane, behind everything ------------------------------------
    n_strands = 8
    tips = []
    strands = []
    for k in range(n_strands):
        a = math.radians(-70 - 100 * k / (n_strands - 1))  # crown round to the nape
        r0 = (hx - 3 + 5.0 * math.cos(a), hy - 2 + 5.5 * math.sin(a))
        pts, length = mane_points(r0, t, k, n_strands)
        strands.append(pts)
        tips.append(pts[-1])
    # the lowest strands first, so the top ones lie over them
    for k in reversed(range(n_strands)):
        draw_strand(f, strands[k], 0.8 if k % 3 else 1.0)

    # sparks shed off the tips: each born at a tip, drifting back and up,
    # cooling from white to crimson to dark; whole trips a loop
    for k in range(9):
        trips = 1 + (k % 2)
        ph = (k * 0.311) % 1.0
        u = (t * trips + ph) % 1.0
        life = 0.55
        if u < life:
            v = u / life
            src = tips[(k * 3) % n_strands]
            x = src[0] - 2 - v * (9 + (k % 3) * 3)
            y = (
                src[1]
                - v * (5 + (k % 4) * 2)
                + 2.0 * math.sin(math.tau * (v + k * 0.2))
            )
            mat = SPARK[0] if v < 0.25 else SPARK[1] if v < 0.65 else SPARK[2]
            f.pixels([(x, y)], mat)

    # --- far leg: the lead, forward and light on its toe ------------------
    prism(f, (70, 95), (75, 108), 3.4, 2.7, "farleg", GLASS)
    gem(f, (75, 108), 2.4, "farleg", GLASS, lit=False)
    prism(f, (75, 109), (79, 120), 2.6, 1.7, "farleg", GLASS)
    # a pointed foot, heel lifted a little
    facet(
        f,
        [(77, 118.5), (81, 119), (88, 125), (88, 126), (78, 126), (77, 123)],
        (0.3, -0.75, 0.6),
        GLASS,
        "farleg",
    )

    # --- far arm: the lead fist held loosely forward ----------------------
    fsh = (75, sy + 2)
    felb = (80, sy + 11)
    ffist = (85, sy + 13 + drift)
    prism(f, fsh, felb, 2.9, 2.3, "farm", GLASS)
    gem(f, felb, 2.1, "farm", GLASS, lit=False)
    prism(f, felb, (ffist[0] - 1.5, ffist[1]), 2.2, 2.0, "farm", GLASS)
    fist(f, ffist, 3.1, "farm", GLASS_HI)

    # --- near leg: straight, the weight on it -----------------------------
    prism(f, (63, 95), (60, 109), 3.8, 3.0, "nearleg", GLASS_HI)
    gem(f, (60, 109), 2.7, "nearleg", lit=False)
    prism(f, (60, 110), (58, 121), 2.8, 2.0, "nearleg", GLASS_HI)
    facet(
        f,
        [(55, 119.5), (60, 119), (66, 124), (67, 126), (54, 126)],
        (-0.2, -0.8, 0.6),
        GLASS_HI,
        "nearleg",
    )

    # --- torso: chest planes meeting in a ridge, the waist drawn in ------
    g = "torso"
    facet(
        f,
        [(58, sy), (67, sy + 1), (66, sy + 13), (61, sy + 9)],
        (-0.55, -0.45, 0.7),
        GLASS_HI,
        g,
    )
    facet(
        f,
        [(67, sy + 1), (77, sy), (74, sy + 9), (66, sy + 13)],
        (0.45, -0.3, 0.84),
        GLASS_HI,
        g,
    )
    facet(
        f, [(61, sy + 9), (66, sy + 13), (64, 93), (62, 93)], (-0.6, 0.1, 0.8), GLASS, g
    )
    facet(
        f,
        [(66, sy + 13), (74, sy + 9), (71, 93), (64, 93)],
        (0.25, 0.15, 0.95),
        GLASS,
        g,
    )
    facet(
        f,
        [(61, 92), (72, 92), (71, 98), (66, 101), (62, 98)],
        (0.0, 0.5, 0.85),
        GLASS,
        g,
    )
    edge(f, (58, sy), (67, sy + 1), EDGE, g)
    # the seams: faint lines of the mane's light, brightening with each breath
    seam = SEAM[1] if breath > 0.6 else SEAM[0]
    f.pixels(
        [(66, sy + 2 + i) for i in range(11)]
        + [(65, sy + 13), (65, sy + 14), (64, sy + 15)],
        seam,
        group=g,
    )
    f.pixels([(62, 99), (61, 101), (61, 102), (61, 103)], SEAM[0], group="nearleg")

    # --- neck and skull: sleek, faceless, swept back into a long crown ----
    facet(
        f,
        [(hx - 5, sy - 6), (hx + 1, sy - 6), (71, sy + 1), (63, sy + 1)],
        (0.2, 0.3, 0.9),
        GLASS,
        "neck",
    )
    hg = "head"
    # the long back of the skull, sweeping up and back to where the mane
    # pours out
    f.ellipse((hx - 4, hy - 4.5), (6.2, 3.6), SKULL, rotation=-0.55, group=hg)
    f.ellipse((hx + 0.5, hy), (4.4, 6.0), SKULL, rotation=0.18, group=hg)
    # the jaw narrowing to a chin
    facet(
        f,
        [
            (hx - 2, hy + 3),
            (hx + 5, hy + 2),
            (hx + 4, hy + 6),
            (hx + 1, hy + 8),
            (hx - 2, hy + 6),
        ],
        (0.45, 0.2, 0.85),
        SKULL,
        hg,
    )
    # a lit ridge over the crown
    edge(f, (hx - 7, hy - 6), (hx + 1, hy - 6), EDGE_DIM, hg)
    # the face: one thin line, a glint running along it now and then
    line_y = hy - 0.5
    face_pts = [(hx + 0.5 + i, line_y + i * 0.25) for i in range(5)]
    f.pixels(face_pts[:3], FACE[0], group=hg)
    f.pixels(face_pts[3:], FACE[2], group=hg)
    run = (t - 0.62) % 1.0 / 0.08
    if run < 1:
        gi = int(run * 5)
        f.pixels([face_pts[min(4, gi)]], FACE[1], group=hg)

    # --- near arm: relaxed at the side, the fist by the hip ---------------
    nsh = (60, sy + 2)
    nelb = (56, sy + 12)
    nfist = (56.5, sy + 22)
    prism(f, nsh, nelb, 3.3, 2.6, "narm", GLASS_HI)
    facet(
        f,
        [(55, sy + 4), (58, sy - 2), (64, sy - 1), (59, sy + 6)],
        (-0.55, -0.6, 0.6),
        GLASS_HI,
        "narm",
    )
    facet(
        f,
        [(64, sy - 1), (63, sy + 4), (59, sy + 6)],
        (0.3, -0.2, 0.9),
        GLASS_HI,
        "narm",
    )
    edge(f, (55, sy + 4), (58, sy - 2), EDGE, "narm")
    gem(f, nelb, 2.3, "narm", lit=False)
    prism(f, nelb, (nfist[0], nfist[1] - 2), 2.5, 2.2, "narm", GLASS_HI)
    f.pixels([(57, sy + 15), (57.5, sy + 17), (58, sy + 19)], seam, group="narm")
    fist(f, nfist, 3.3, "narm", GLASS_HI)

    # cold glints sliding along lit edges, once a loop each
    for (a, b), at in (
        (((55, sy + 4), (58, sy - 2)), 0.2),
        (((hx - 7, hy - 6), (hx + 1, hy - 6)), 0.45),
        (((58, sy), (67, sy + 1)), 0.8),
    ):
        u = (t - at) % 1.0 / 0.1
        if u < 1:
            f.pixels([(a[0] + (b[0] - a[0]) * u, a[1] + (b[1] - a[1]) * u)], GLINT)

    # two strands spill forward over the crown, in front of the skull
    for k, ph in ((0, 0.0), (1, 0.4)):
        pts = []
        x, y = hx - 2 + k * 1.5, hy - 6
        for i in range(6):
            u = i / 5
            pts.append(
                (
                    x - u * 9 - k * 2,
                    y
                    - 1.5 * u
                    + 1.2 * u * math.sin(math.tau * (t * 2 - u + ph))
                    + u * u * 3,
                )
            )
        for i in range(5):
            u = i / 5
            mat = STRAND_ROOT if i < 2 else MANE[min(len(MANE) - 1, 1 + int(u * 4))]
            f.capsule(pts[i], pts[i + 1], 0.7, mat, end_radius=0.6, group="mane_front")
    _ = pulse
    return f
