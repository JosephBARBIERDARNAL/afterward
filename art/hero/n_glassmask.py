"""N — Obsidian, masked.

A body of one blue-black obsidian, sculpted rather than cracked: every
muscle cut as a plane of glass (deltoids, pectorals, the abdomen's blocks,
the thigh and calf), the planes catching the light one by one. Over the face
a mask of polished pale quartz, cut in clean facets about a central ridge,
two thin crimson eye-lines burning in it. From behind the mask stream fine
strands of light, white-hot at the root, through violet to crimson at the
tips, moving with the air and shedding motes; flecks of obsidian dust drift
off the shoulders. Poised: the torso turned a touch toward the viewer, the
head tilted down, the lead fist held forward, the weight on the back leg.
"""

import itertools
import math

from art.motion import wave
from tinyworld import Canvas, Material, Style

from .space import space

TITLE = "Obsidian, masked"
FRAMES = 64
FPS = 24

# obsidian: one blue-black, its planes told apart only by the light
GLASS = Material(
    ["#04040a", "#080913", "#0d1020", "#141a32", "#1d2647", "#2a3664"],
    line="#020206",
    dither=0.0,
    ambient=0.0,
)
EDGE = Material(["#7f8fdc"], rim=False, ambient=1.0, dither=0.0)
EDGE_DIM = Material(["#38457f"], rim=False, ambient=1.0, dither=0.0)
SOLE = Material(["#010104"], rim=False, ambient=1.0, dither=0.0)
GLINT = Material(["#f2f4ff"], emissive=True)

# the quartz mask: pale, cold, a little violet in its shadows
EYE_HOT = Material(["#ffd9de"], emissive=True)

# the strands, root to tip
STRAND = [
    Material(["#ffffff"], emissive=True),
    Material(["#f6eeff"], emissive=True),
    Material(["#dcc8ff"], emissive=True),
    Material(["#b48cff"], emissive=True),
    Material(["#8d56ee"], emissive=True),
    Material(["#a83596"], emissive=True),
    Material(["#d0284e"], emissive=True),
    Material(["#981838"], emissive=True),
]
MOTE = [
    Material(["#ffe8ee"], emissive=True),
    Material(["#e3405f"], emissive=True),
    Material(["#7a1430"], emissive=True),
]
DUST = Material(["#3a4678"], rim=False, ambient=1.0, dither=0.0)
DUST_DARK = Material(["#1a2140"], rim=False, ambient=1.0, dither=0.0)

L_UP = (-0.62, -0.5, 0.6)  # a plane facing the light
L_SIDE = (-0.7, 0.05, 0.72)  # turned toward the light's side
FRONT = (0.05, -0.1, 0.99)  # facing the viewer
AWAY = (0.42, -0.05, 0.9)  # turned from the light
DOWN = (0.2, 0.6, 0.78)  # facing the floor

# hand-drawn pieces, in the obsidian ramp (a darkest .. f lightest, g a dim
# edge, h a lit edge, s the sole) and the quartz one (D deepest .. W white)
OBS = {
    "a": "#04040a",
    "b": "#080913",
    "c": "#0d1020",
    "d": "#141a32",
    "e": "#1d2647",
    "f": "#2a3664",
    "g": "#38457f",
    "h": "#7f8fdc",
    "s": "#010104",
}
QTZ = {
    "D": "#4a4768",
    "S": "#7a789c",
    "M": "#a6a5c4",
    "L": "#d2d2e6",
    "W": "#f4f4fb",
    "k": "#24223a",
}
GLOW = {"r": "#ff3554", "w": "#ffe2e6", "p": "#b0204a"}

# the near foot, pointing right and seen a little from above: a narrow
# ankle, the instep's lit top sloping to a toe cap parted by a groove, the
# side facing the viewer in shade, a rounded heel, a dark sole
NEAR_FOOT = """
...efd.......
...efd.......
..dffhd......
.dfffhdd.....
.deffffhdd...
.cdeefffhhd..
.cddddddddhgd
.bcccccccccdc
..sssssssssss
"""
# the far foot, a step darker and shorter
FAR_FOOT = """
..ded.......
..ded.......
.deegd......
.deeegdd....
.cdeeeegdd..
.cdddddddgfd
.bccccccccdc
..ssssssssss
"""
# fists: the lead one held knuckles forward, the near one hanging
LEAD_FIST = """
.deff..
dhhhfe.
dffffgd
cdeefsd
cdeeefs
bcdddes
.bcccs.
"""
NEAR_FIST = """
.dhf..
cdffe.
cdeffd
cdeesd
bcdesd
bcddsc
.bccc.
"""
# the mask, its ridge on the fifth column: the near half lit, the far half
# turned from the light; the brow shadows the eyes; the chin a point
MASK = """
..LWWWL..
.LWWWWLM.
LLWWWLLMS
LLLLLLMMS
LkkkkLkMS
LLkkkLMkD
LLLLLMMSD
.LLLLMMSD
.MLLLMSSD
..MLLMSD.
..MMLSD..
...MMSD..
....SD...
"""
EYES = """
.........
.........
.........
.........
..rrw..r.
...rr.p..
"""


def draw_stamp(f, art, x, y, palette, group, emissive=False, lines=True):
    m, c = space.geometry.stamp(art, (x, y), palette)
    f.paint(m, c, group=group, emissive=emissive, lines=lines)


def facet(f, pts, normal, mat=GLASS, group=None):
    f.polygon(pts, mat, normal=normal, group=group)


def edge(f, pts, mat=EDGE, group=None):
    """A lit edge along a polyline, one pixel wide."""
    out = []
    for a, b in itertools.pairwise(pts):
        n = int(max(abs(b[0] - a[0]), abs(b[1] - a[1])) * 2) + 1
        out += [
            (a[0] + (b[0] - a[0]) * i / n, a[1] + (b[1] - a[1]) * i / n)
            for i in range(n + 1)
        ]
    f.pixels(out, mat, group=group, lines=False)


def limb(f, a, b, wa, wb, group, split=0.3, ridge=False):
    """An arm or leg segment: a lit plane and a shaded one either side of a
    ridge set `split` of the way toward its lit side."""
    dx, dy = b[0] - a[0], b[1] - a[1]
    ll = math.hypot(dx, dy) or 1.0
    px, py = -dy / ll, dx / ll
    if px > 0 or (px == 0 and py > 0):  # keep the lit side to the left
        px, py = -px, -py
    la = (a[0] + px * wa, a[1] + py * wa)
    lb = (b[0] + px * wb, b[1] + py * wb)
    ra = (a[0] - px * wa, a[1] - py * wa)
    rb = (b[0] - px * wb, b[1] - py * wb)
    ma = (a[0] + px * wa * split, a[1] + py * wa * split)
    mb = (b[0] + px * wb * split, b[1] + py * wb * split)
    facet(f, [la, ma, mb, lb], L_SIDE, GLASS, group)
    facet(f, [ma, ra, rb, mb], AWAY, GLASS, group)
    if ridge:
        edge(f, [ma, mb], EDGE_DIM, group)


def strand_points(root, t, k, n, length):
    """A strand blown back off the head: leaving it nearly level, sagging
    toward its tip, a travelling wave running down it at its own phase."""
    u0 = k / max(1, n - 1)
    ang0 = math.radians(160 + 48 * u0)
    ph = (k * 0.173) % 1.0
    steps = 14
    pts = [root]
    x, y = root
    for i in range(1, steps + 1):
        u = i / steps
        ang = ang0 + 0.16 * u + 0.32 * u * math.sin(math.tau * (t * 2 - u * 1.15 + ph))
        ang += 0.05 * math.sin(math.tau * (t * 3 + ph * 2 - u * 2.1))
        step = length / steps
        x += step * math.cos(ang)
        y -= step * math.sin(ang)
        y += step * 0.5 * u * u
        pts.append((x, y))
    return pts


STRAND_ROOT = Material(
    ["#0d1020", "#1d2647", "#2a3664"], line="#020206", dither=0.0, ambient=0.2
)


def draw_strand(f, pts, width):
    """Obsidian where it leaves the head, catching fire a little way off,
    white-hot, then cooling through violet to crimson at its tip."""
    n = len(pts) - 1
    for i in range(n):
        u = i / n
        if u < 0.12:
            mat = STRAND_ROOT
        else:
            v = (u - 0.12) / 0.88
            mat = STRAND[min(len(STRAND) - 1, int(v * len(STRAND)))]
        r = width * (1 - 0.5 * u)
        f.capsule(pts[i], pts[i + 1], r, mat, end_radius=r * 0.92, group="strands")


def frame(t: float) -> Canvas:
    f = Canvas(
        size=space.size,
        style=Style(rim="#a99cff", rim_strength=0.32, outline="#03030a"),
    )
    breath = (1 - math.cos(math.tau * t * 2)) / 2  # two breaths a loop
    lift = round(breath)  # chest, arms and head rise a pixel
    sy = 74 - lift  # shoulder line
    hx, hy = 71, 64 - lift  # middle of the head
    guard = round(0.5 + 0.5 * wave(t, 1, 0.35))  # the lead fist's slow bob

    # --- the strands, behind everything -----------------------------------
    n = 7
    strands, tips = [], []
    for k in range(n):
        a = math.radians(-100 - 90 * k / (n - 1))  # from the crown round the back
        root = (hx - 1.5 + 4.0 * math.cos(a), hy - 0.5 + 5.0 * math.sin(a))
        length = 21 + 8 * math.sin(math.pi * (0.25 + 0.6 * k / (n - 1))) + (k % 2) * 3
        pts = strand_points(root, t, k, n, length)
        strands.append(pts)
        tips.append(pts[-1])
    for k in reversed(range(n)):
        draw_strand(f, strands[k], 0.6 if k % 2 else 0.75)
    # motes shed off the tips, cooling as they drift back; whole trips a loop
    for k in range(7):
        trips = 1 + (k % 2)
        u = (t * trips + (k * 0.283) % 1.0) % 1.0
        if u < 0.5:
            v = u / 0.5
            src = tips[(k * 2 + 1) % n]
            x = src[0] - 1.5 - v * (7 + (k % 3) * 3)
            y = (
                src[1]
                - v * (3 + (k % 3) * 2)
                + 1.5 * math.sin(math.tau * (v + k * 0.21))
            )
            f.pixels([(x, y)], MOTE[0] if v < 0.3 else MOTE[1] if v < 0.7 else MOTE[2])

    # --- far leg: the lead, forward, knee soft ----------------------------
    g = "farleg"
    limb(f, (70, 96), (75, 108), 3.6, 2.6, g)
    facet(
        f, [(72.6, 106), (77.4, 107), (76.6, 110.4), (73.2, 110)], L_UP, GLASS, g
    )  # knee cap
    limb(f, (75, 109), (78, 121), 2.8, 1.7, g, split=0.15)
    facet(
        f, [(74.6, 111), (77.2, 111), (76.6, 116), (74.6, 115)], L_SIDE, GLASS, g
    )  # calf
    draw_stamp(f, FAR_FOOT, 76, 119, OBS, g)

    # --- far arm: the lead, its fist held forward at the chest ------------
    g = "farm"
    fsh = (77, sy + 1)
    felb = (80, sy + 11)
    ffist = (86, sy + 7 + guard)
    limb(f, fsh, felb, 3.0, 2.3, g)
    limb(f, felb, (ffist[0] - 2, ffist[1] + 1), 2.3, 2.1, g, split=0.2)
    draw_stamp(f, LEAD_FIST, ffist[0] - 3, ffist[1] - 4, OBS, g)

    # --- near leg: straight, the weight on it -----------------------------
    g = "nearleg"
    limb(f, (63, 96), (60, 109), 4.0, 3.0, g)
    facet(
        f, [(57.6, 107.4), (62.2, 107.8), (61.8, 111.2), (58.2, 110.8)], L_UP, GLASS, g
    )
    limb(f, (60, 110), (58.5, 121), 3.0, 1.9, g, split=0.15)
    facet(f, [(56.4, 112), (59.4, 112), (59, 117), (56.6, 116)], L_SIDE, GLASS, g)
    draw_stamp(f, NEAR_FOOT, 55, 118, OBS, g)

    # --- torso: sculpted in planes ----------------------------------------
    g = "torso"
    ridge_x = 67.5  # the breastbone, set toward the far side: the torso is turned
    # pectorals: the near one wide and lit, the far one narrow and turned away
    facet(
        f,
        [
            (58.5, sy + 0.5),
            (ridge_x, sy + 1.5),
            (ridge_x, sy + 8),
            (63, sy + 9),
            (59.5, sy + 6),
        ],
        L_UP,
        GLASS,
        g,
    )
    facet(
        f,
        [
            (ridge_x, sy + 1.5),
            (77.5, sy + 0.5),
            (76, sy + 6),
            (72.5, sy + 8.5),
            (ridge_x, sy + 8),
        ],
        AWAY,
        GLASS,
        g,
    )
    # the ribs under the near pectoral, in shadow
    facet(
        f,
        [(59.5, sy + 6), (63, sy + 9), (62.5, sy + 15), (60.5, sy + 13)],
        L_SIDE,
        GLASS,
        g,
    )
    facet(
        f,
        [(76, sy + 6), (72.5, sy + 8.5), (72, sy + 14), (74.5, sy + 12)],
        AWAY,
        GLASS,
        g,
    )
    # the abdomen: two columns of blocks parted by a line down the middle
    for i in range(3):
        y0 = sy + 8.5 + i * 4.2
        y1 = y0 + 3.8
        w = 0.4 * i
        facet(
            f,
            [
                (63 + w, y0),
                (ridge_x - 0.4, y0 + 0.2),
                (ridge_x - 0.4, y1),
                (63.2 + w, y1),
            ],
            FRONT if i else L_UP,
            GLASS,
            g,
        )
        facet(
            f,
            [
                (ridge_x + 0.4, y0 + 0.2),
                (72.4 - w * 0.5, y0),
                (72 - w * 0.5, y1),
                (ridge_x + 0.4, y1),
            ],
            AWAY,
            GLASS,
            g,
        )
    # the hips and pelvis, a wedge narrowing down to the legs
    facet(
        f,
        [(62.5, sy + 21), (72, sy + 21), (73, 98), (67.5, 101), (61.5, 98)],
        DOWN,
        GLASS,
        g,
    )
    # the lines that cut the planes apart: breastbone, under the pectorals
    f.pixels([(ridge_x, sy + 2 + i) for i in range(19)], SOLE, group=g, lines=False)
    f.pixels(
        [(63 + i, sy + 8.5 + i * 0.12) for i in range(5)]
        + [(68 + i, sy + 8.5 - i * 0.05) for i in range(5)],
        SOLE,
        group=g,
        lines=False,
    )
    edge(f, [(59, sy + 0.5), (ridge_x - 0.5, sy + 1.3)], EDGE, g)
    edge(f, [(63.5, sy + 12.6), (66.5, sy + 12.8)], EDGE_DIM, g)

    # --- neck and the back of the skull -----------------------------------
    facet(
        f,
        [(hx - 4, sy - 6), (hx + 0.5, sy - 6), (69.5, sy + 1.5), (64, sy + 1.5)],
        FRONT,
        GLASS,
        "neck",
    )
    edge(f, [(hx - 3.6, sy - 5.5), (64.6, sy + 0.5)], EDGE_DIM, "neck")
    hg = "head"
    # the skull behind the mask: a smooth dome of obsidian, a lit crown
    f.ellipse((hx - 0.5, hy - 0.5), (4.9, 6.0), GLASS, rotation=-0.2, group=hg)
    edge(
        f, [(hx - 4.5, hy - 3), (hx - 3, hy - 5.5), (hx - 0.5, hy - 6.4)], EDGE_DIM, hg
    )

    # --- the mask: hand-drawn, a glint running along the eyes -------------
    mx, my = hx - 3, hy - 6
    draw_stamp(f, MASK, mx, my, QTZ, "mask")
    draw_stamp(f, EYES, mx, my, GLOW, "mask", emissive=True)
    run = ((t - 0.58) % 1.0) / 0.07
    if run < 1:
        f.pixels([(mx + 2 + int(run * 3), my + 4)], EYE_HOT, group="mask")

    # --- near arm: relaxed, the fist low by the hip, ready -----------------
    g = "narm"
    nsh = (59.5, sy + 2)
    nelb = (56.5, sy + 12)
    nfist = (59, sy + 20)
    limb(f, nsh, nelb, 3.3, 2.6, g)
    # the deltoid, a capping plane over the shoulder
    facet(
        f,
        [
            (55, sy + 5),
            (57.5, sy - 1.5),
            (63.5, sy - 1),
            (62.5, sy + 3),
            (58.5, sy + 7),
        ],
        L_UP,
        GLASS,
        g,
    )
    facet(
        f,
        [(62.5, sy + 3), (63.5, sy - 1), (64, sy + 3.5), (60, sy + 7.5)],
        AWAY,
        GLASS,
        g,
    )
    edge(f, [(55, sy + 5), (57.5, sy - 1.5), (63, sy - 1)], EDGE, g)
    limb(f, nelb, (nfist[0] - 0.5, nfist[1] - 2), 2.5, 2.2, g, split=0.2)
    draw_stamp(f, NEAR_FIST, nfist[0] - 3, nfist[1] - 3, OBS, g)

    # flecks of obsidian dust falling off the back of the shoulders and the
    # elbow, each on whole trips a loop
    for k, (x0, y0, trips, ph) in enumerate(
        (
            (56, sy + 1, 1, 0.1),
            (60, sy - 2, 1, 0.6),
            (54.5, sy + 12, 2, 0.35),
            (79, sy + 13, 1, 0.8),
        )
    ):
        u = (t * trips + ph) % 1.0
        if u < 0.7:
            v = u / 0.7
            x = x0 - v * 5 - 0.8 * math.sin(math.tau * v)
            y = y0 + v * 9 + v * v * 4
            f.pixels([(x, y)], DUST if v < 0.45 else DUST_DARK)

    # cold glints sliding along the lit edges, once a loop each
    for (a, b), at in (
        (((55, sy + 5), (57.5, sy - 1.5)), 0.22),
        (((hx - 7, hy - 1), (hx - 1, hy - 7.5)), 0.48),
        (((59, sy + 0.5), (ridge_x - 0.5, sy + 1.3)), 0.82),
    ):
        u = ((t - at) % 1.0) / 0.1
        if u < 1:
            f.pixels([(a[0] + (b[0] - a[0]) * u, a[1] + (b[1] - a[1]) * u)], GLINT)
    return f
