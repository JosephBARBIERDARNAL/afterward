"""C — The Glassborn.

A body of faceted black volcanic glass: every limb a prism of two planes,
the chest and head cut into facets that each catch the light their own way,
a cold glint sliding along the edges. No face: a vertical crack of
ultraviolet light, and more cracks across the chest and limbs, beating like a
slow heart. Above the head a crown of three shards orbits, passing behind and
in front of it; small fragments circle the crystal fists. Uncanny stillness:
the arms held a little out from the body, only the floating pieces moving.
"""

import math

from art.motion import pulse, wave
from tinyworld import Canvas, Material, Style

from .space import space

TITLE = "The Glassborn"
FRAMES = 64
FPS = 20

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
EDGE = Material(["#8597e0"], rim=False, ambient=1.0, dither=0.0)
EDGE_DIM = Material(["#3f4f94"], rim=False, ambient=1.0, dither=0.0)
GLINT = Material(["#f2f4ff"], emissive=True)
CRACK = [
    Material(["#6b3fd0"], emissive=True),  # resting
    Material(["#a77cff"], emissive=True),  # rising
    Material(["#f4ecff"], emissive=True),  # the beat
]
SHARD = Material(
    ["#0a0b18", "#1c2244", "#3a4a86", "#7e90da"],
    line="#020206",
    dither=0.0,
    ambient=0.2,
)
SHARD_CORE = Material(["#b48cff"], emissive=True)


def beat(t):
    """A heartbeat, lub-dub, once a loop."""
    return max(pulse(t, 0.12, 0.05), 0.7 * pulse(t, 0.21, 0.045))


def crack_mat(t, delay=0.0):
    b = beat((t - delay) % 1.0)
    return CRACK[2] if b > 0.55 else CRACK[1] if b > 0.15 else CRACK[0]


def facet(f, pts, normal, mat=GLASS, group=None):
    f.polygon(pts, mat, normal=normal, group=group)


def prism(f, a, b, wa, wb, group, mat=GLASS):
    """A limb: two planes either side of its axis, the one on the light's
    side lit, the other in shadow."""
    dx, dy = b[0] - a[0], b[1] - a[1]
    ll = math.hypot(dx, dy) or 1.0
    px, py = -dy / ll, dx / ll  # toward the screen's left for a limb going down
    la = (a[0] + px * wa, a[1] + py * wa)
    lb = (b[0] + px * wb, b[1] + py * wb)
    ra = (a[0] - px * wa, a[1] - py * wa)
    rb = (b[0] - px * wb, b[1] - py * wb)
    # the ridge sits a little toward the light
    ma = (a[0] + px * wa * 0.25, a[1] + py * wa * 0.25)
    mb = (b[0] + px * wb * 0.25, b[1] + py * wb * 0.25)
    facet(f, [la, ma, mb, lb], (-0.62, -0.38, 0.7), mat, group)
    facet(f, [ma, ra, rb, mb], (0.55, 0.15, 0.82), mat, group)
    edge(f, ma, mb, EDGE_DIM, group)


def gem(f, c, r, group, mat=GLASS_HI):
    """A joint or fist: a diamond of four facets."""
    x, y = c
    top, rt, bot, lf = (x, y - r), (x + r, y), (x, y + r * 1.1), (x - r, y)
    facet(f, [lf, top, (x, y)], (-0.6, -0.6, 0.55), mat, group)
    facet(f, [top, rt, (x, y)], (0.4, -0.6, 0.7), mat, group)
    facet(f, [(x, y), rt, bot], (0.6, 0.4, 0.7), mat, group)
    facet(f, [lf, (x, y), bot], (-0.5, 0.3, 0.8), mat, group)
    edge(f, lf, top, EDGE, group)


def edge(f, a, b, mat=EDGE, group=None):
    """A lit edge, one pixel wide, from a to b."""
    n = int(max(abs(b[0] - a[0]), abs(b[1] - a[1])) * 2) + 1
    pts = [
        (a[0] + (b[0] - a[0]) * i / n, a[1] + (b[1] - a[1]) * i / n)
        for i in range(n + 1)
    ]
    f.pixels(pts, mat, group=group, lines=False, outline=True)


def spike(f, base, angle, length, width, spin=0.0, group=None, mat=None, lit=True):
    """A crystal growing from `base` toward `angle` (radians, 0 = right,
    -pi/2 = up): two faces either side of a ridge, the ridge lit."""
    mat = mat or SHARD
    dx, dy = math.cos(angle), math.sin(angle)
    px, py = -dy, dx
    tip = (base[0] + dx * length, base[1] + dy * length)
    tail = (base[0] - dx * length * 0.25, base[1] - dy * length * 0.25)
    sl = (
        base[0] + dx * length * 0.3 + px * width,
        base[1] + dy * length * 0.3 + py * width,
    )
    sr = (
        base[0] + dx * length * 0.3 - px * width,
        base[1] + dy * length * 0.3 - py * width,
    )
    k = spin * 0.8
    ridge = (
        base[0] + dx * length * 0.3 + px * width * k,
        base[1] + dy * length * 0.3 + py * width * k,
    )
    facet(f, [tail, sl, tip, ridge], (-0.6 + 0.5 * spin, -0.45, 0.66), mat, group)
    facet(f, [tail, ridge, tip, sr], (0.55 + 0.3 * spin, 0.0, 0.83), mat, group)
    if lit:
        edge(f, ridge, tip, EDGE, group)


def shard(f, x, y, h, w, spin, group):
    """A floating shard, long and pointed, its two faces trading the light
    as it turns (`spin` -1..1)."""
    w = max(0.8, w)
    top, bot = (x, y - h), (x, y + h * 0.55)
    mid_l, mid_r = (x - w, y), (x + w, y)
    ridge = (x + spin * w * 0.8, y)
    facet(f, [top, ridge, bot, mid_l], (-0.6 + 0.5 * spin, -0.4, 0.7), SHARD, group)
    facet(f, [top, mid_r, bot, ridge], (0.5 + 0.4 * spin, -0.2, 0.8), SHARD, group)


def frame(t: float) -> Canvas:
    f = Canvas(
        size=space.size,
        style=Style(rim="#9b7bff", rim_strength=0.28, outline="#04030a"),
    )
    lift = round((1 - math.cos(math.tau * t)) / 2)  # one slow breath, one pixel
    sy = 73 - lift  # shoulder line
    hx, hy = 67, 62 - lift  # middle of the head

    # the crown: three shards orbiting above the head, a third of a turn a
    # loop so the loop closes on itself
    crown = []
    for k in range(3):
        a = math.tau * (t / 3 + k / 3)
        z = math.sin(a)
        c = math.cos(a)
        bx = hx - 1 + 9.5 * c
        by = hy - 12 + 2.5 * z + round(0.6 * wave(t, 2, k / 3))
        tilt = -math.pi / 2 + 1.05 * c  # leaning out from the middle
        s_ = 1 + 0.22 * z
        crown.append((z, (bx, by), tilt, s_, c))
    for z, base, tilt, s_, c in crown:
        if z < 0:
            spike(f, base, tilt, 7 * s_, 1.7 * s_, c, lit=False)

    # fragments round the fists, each a whole turn a loop
    def fragments(cx, cy, behind, phase):
        for k in range(2):
            a = math.tau * (t + phase + k / 2)
            z = math.sin(a)
            if (z < 0) == behind:
                x = cx + 5.0 * math.cos(a)
                y = cy - 1 + 2.0 * z + 0.7 * wave(t, 2, k * 0.3)
                shard(f, x, y, 2.4 + 0.5 * z, 0.9 + 0.3 * z, math.cos(a), None)

    nfist = (54, sy + 23)
    ffist = (82, sy + 22)
    fragments(*ffist, True, 0.4)
    fragments(*nfist, True, 0.0)

    # far leg and far arm, behind the body
    prism(f, (70, 95), (74, 109), 3.4, 2.8, "farleg", GLASS)
    gem(f, (74, 109), 2.6, "farleg", GLASS)
    prism(f, (74, 110), (75, 121), 2.6, 1.8, "farleg", GLASS)
    facet(
        f,
        [(72, 120), (77, 119), (81, 124), (81, 126), (71, 126)],
        (0.3, -0.7, 0.6),
        GLASS,
        "farleg",
    )

    prism(f, (76, sy + 2), (80, sy + 12), 3.0, 2.4, "farm", GLASS)
    gem(f, (80, sy + 12), 2.2, "farm", GLASS)
    prism(f, (80, sy + 13), ffist, 2.3, 2.0, "farm", GLASS)
    gem(f, (ffist[0], ffist[1] + 1), 4.0, "farm", GLASS_HI)

    # near leg, straight and bearing the weight
    prism(f, (63, 95), (61, 109), 3.7, 3.0, "nearleg", GLASS_HI)
    gem(f, (61, 109), 2.8, "nearleg")
    prism(f, (61, 110), (60, 121), 2.8, 2.0, "nearleg", GLASS_HI)
    facet(
        f,
        [(57, 120), (62, 119), (67, 124), (67, 126), (56, 126)],
        (-0.2, -0.8, 0.6),
        GLASS_HI,
        "nearleg",
    )

    # torso: two chest plates meeting in a ridge, the waist drawn in, the
    # pelvis a wedge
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
        f, [(61, sy + 9), (66, sy + 13), (63, 93), (62, 93)], (-0.6, 0.1, 0.8), GLASS, g
    )
    facet(
        f,
        [(66, sy + 13), (74, sy + 9), (71, 93), (63, 93)],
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
    # the cracks of light across the chest, beating outward from the heart
    heart = (68, sy + 6)
    f.pixels([heart, (heart[0] + 1, heart[1])], crack_mat(t), group=g)
    for pts, d in (
        (
            [
                (67, sy + 5),
                (66, sy + 4),
                (65, sy + 3),
                (64, sy + 3),
                (63, sy + 2),
                (62, sy + 1),
                (61, sy + 1),
            ],
            0.02,
        ),
        (
            [
                (69, sy + 7),
                (70, sy + 8),
                (70, sy + 9),
                (71, sy + 10),
                (70, sy + 11),
                (69, sy + 12),
                (69, sy + 13),
                (68, sy + 14),
                (67, sy + 15),
                (67, sy + 16),
                (66, sy + 17),
            ],
            0.03,
        ),
        ([(69, sy + 5), (70, sy + 4), (71, sy + 4), (72, sy + 3)], 0.025),
        ([(67, sy + 7), (66, sy + 8), (65, sy + 9), (65, sy + 10)], 0.035),
        ([(66, sy + 18), (65, sy + 19), (66, sy + 20), (64, 94), (63, 95)], 0.05),
    ):
        f.pixels(pts, crack_mat(t, d), group=g)
    # a cracked line down the near thigh
    f.pixels(
        [(62, 99), (62, 100), (61, 101), (61, 102)],
        crack_mat(t, 0.07),
        group="crack_leg",
    )

    # neck and head: an angular skull of two planes, a crack for a face
    facet(
        f,
        [(65, sy - 4), (69, sy - 4), (69, sy + 1), (65, sy + 1)],
        (0.2, 0.3, 0.9),
        GLASS,
        "neck",
    )
    hg = "head"
    top, brow, jaw, chin = (
        (hx - 1, hy - 7),
        (hx + 5, hy - 2),
        (hx + 5, hy + 4),
        (hx + 2, hy + 8),
    )
    back, nape = (hx - 4, hy - 3), (hx - 3, hy + 5)
    ridge_t, ridge_b = (hx + 1, hy - 6), (hx + 1, hy + 8)
    facet(f, [back, top, ridge_t, ridge_b, nape], (-0.6, -0.45, 0.65), GLASS_HI, hg)
    facet(f, [ridge_t, brow, jaw, chin], (0.5, -0.2, 0.84), GLASS_HI, hg)
    facet(f, [top, brow, ridge_t], (0.1, -0.9, 0.45), GLASS_HI, hg)
    # a crest of glass swept back off the skull
    facet(
        f, [back, (hx - 11, hy - 10), (hx - 2, hy - 6)], (-0.3, -0.9, 0.4), GLASS_HI, hg
    )
    edge(f, (hx - 2, hy - 6), (hx - 10, hy - 9.5), EDGE_DIM, hg)
    # the face: a crack, brightest on the beat
    face = [(hx + 3, hy - 4 + i) for i in range(10)]
    f.pixels(face, crack_mat(t, -0.01), group=hg)
    f.pixels(
        [(hx + 2, hy - 1), (hx + 4, hy - 2), (hx + 2, hy + 3)],
        CRACK[1] if beat(t) > 0.15 else CRACK[0],
        group=hg,
    )

    # near arm, held a little out from the body
    prism(f, (59, sy + 2), (54, sy + 12), 3.4, 2.6, "narm", GLASS_HI)
    # a pauldron: a cluster of points on the near shoulder
    facet(
        f,
        [(54, sy + 4), (57, sy - 2), (63, sy - 1), (58, sy + 6)],
        (-0.55, -0.6, 0.6),
        GLASS_HI,
        "narm",
    )
    facet(
        f,
        [(63, sy - 1), (63, sy + 4), (58, sy + 6)],
        (0.3, -0.2, 0.9),
        GLASS_HI,
        "narm",
    )
    spike(f, (58, sy - 1), -2.0, 12, 2.4, -0.3, "narm", GLASS_HI)
    spike(f, (61, sy - 1), -1.75, 8, 1.8, 0.2, "narm", GLASS_HI)
    spike(f, (56, sy + 2), -2.45, 7, 1.6, -0.5, "narm", GLASS_HI)
    spike(f, (54, sy + 11), 2.35, 6, 1.5, -0.4, "narm", GLASS_HI)
    gem(f, (54, sy + 12), 2.4, "narm")
    prism(f, (54, sy + 13), nfist, 2.5, 2.2, "narm", GLASS_HI)
    f.pixels(
        [(55, sy + 15), (55, sy + 17), (56, sy + 18)], crack_mat(t, 0.06), group="narm"
    )
    gem(f, (nfist[0], nfist[1] + 1), 4.3, "narm", GLASS_HI)
    f.pixels([(nfist[0], nfist[1] + 1)], crack_mat(t, 0.08), group="narm")

    # cold glints sliding along the lit edges, once a loop each
    for (a, b), at in (
        (((58, sy), (67, sy + 1)), 0.45),
        (((hx - 5, hy - 4), (hx + 1, hy - 7)), 0.6),
        (((54, sy + 4), (57, sy - 2)), 0.75),
    ):
        u = (t - at) % 1.0 / 0.12
        if u < 1:
            gx = a[0] + (b[0] - a[0]) * u
            gy = a[1] + (b[1] - a[1]) * u
            f.pixels([(gx, gy)], GLINT)

    for z, base, tilt, s_, c in crown:
        if z >= 0:
            spike(f, base, tilt, 7 * s_, 1.7 * s_, c)
            f.pixels([(base[0], base[1] - 1)], SHARD_CORE)
    fragments(*nfist, False, 0.0)
    fragments(*ffist, False, 0.4)
    _ = EDGE
    return f
