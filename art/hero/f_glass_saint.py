"""F — The Glass Saint.

C's body of faceted black volcanic glass, its cracks of ultraviolet light
beating like a slow heart, under A's deep cowl: no face, only darkness and
two pinpoint eyes. Behind the head turns a broken halo of ultraviolet neon,
one tube sputtering. A short ragged mantle over the shoulders, bare crystal
fists, pointed glass feet planted wide. Still and watchful: one breath a
loop, the halo turning, the mantle's hem lifting, small shards circling the
fists.
"""

import math

from art.motion import pulse, wave
from tinyworld import Canvas, Material, Style

from .space import space

TITLE = "The Glass Saint"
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


CLOTH = Material(
    ["#06060d", "#0c0c18", "#141526", "#1d2038", "#272c4c"],
    line="#020206",
    dither=0.0,
    ambient=0.05,
)
VOID = Material(["#010104"], rim=False, ambient=1.0, dither=0)
EYE = Material(["#f3ecff"], emissive=True)
NEON = Material(["#8a4dff", "#b98cff", "#efe4ff"], emissive=True)
NEON_DIM = Material(["#3a2470", "#4f3296"], emissive=True)
MOTE = Material(["#b48cff"], emissive=True)


def halo(f, cx, cy, t):
    """Six neon tubes in a ring with gaps, turning a sixth of a turn a loop
    so the loop closes; the third sputters now and then."""
    r = 12.5
    n = 6
    turn = t * (math.tau / n)
    out = any(
        pulse(t, at, w) > 0 for at, w in ((0.31, 0.012), (0.355, 0.01), (0.72, 0.016))
    )
    for k in range(n):
        a0 = turn + k * math.tau / n + 0.18
        a1 = a0 + math.tau / n - 0.46
        mat = NEON_DIM if (k == 2 and out) else NEON
        for s in range(5):
            b0 = a0 + (a1 - a0) * s / 5
            b1 = a0 + (a1 - a0) * (s + 1) / 5
            p0 = (cx + r * math.cos(b0), cy + r * math.sin(b0))
            p1 = (cx + r * math.cos(b1), cy + r * math.sin(b1))
            f.capsule(p0, p1, 0.95, mat)


def frame(t: float) -> Canvas:
    f = Canvas(
        size=space.size, style=Style(rim="#9b7bff", rim_strength=0.3, outline="#04030a")
    )
    lift = round((1 - math.cos(math.tau * t)) / 2)  # one slow breath, one pixel
    sway = wave(t, 1)
    flut = lambda ph: math.sin(math.tau * (t * 2 + ph))  # noqa: E731
    sy = 73 - lift  # shoulder line
    hx, hy = 68, 63 - lift  # middle of the cowl

    halo(f, hx - 1, hy - 2 + round(0.5 * wave(t, 1, 0.25)), t)

    def fragments(cx, cy, behind, phase):
        for k in range(2):
            a = math.tau * (t + phase + k / 2)
            z = math.sin(a)
            if (z < 0) == behind:
                x = cx + 5.0 * math.cos(a)
                y = cy - 1 + 2.0 * z + 0.7 * wave(t, 2, k * 0.3)
                shard(f, x, y, 2.4 + 0.5 * z, 0.9 + 0.3 * z, math.cos(a), None)

    nfist = (55, sy + 23)
    ffist = (81, sy + 22)
    fragments(*ffist, True, 0.4)
    fragments(*nfist, True, 0.0)

    # far leg, a little forward
    prism(f, (70, 95), (74, 109), 3.4, 2.8, "farleg", GLASS)
    gem(f, (74, 109), 2.6, "farleg", GLASS)
    prism(f, (74, 110), (75, 120), 2.6, 1.9, "farleg", GLASS)
    facet(
        f,
        [(72, 119), (76, 118), (83, 124), (83, 126), (71, 126)],
        (0.3, -0.7, 0.6),
        GLASS,
        "farleg",
    )
    facet(f, [(76, 118), (78, 121), (83, 124)], (0.6, -0.6, 0.5), GLASS_HI, "farleg")

    # far arm, behind the body
    prism(f, (76, sy + 2), (79, sy + 12), 3.0, 2.4, "farm", GLASS)
    gem(f, (79, sy + 12), 2.2, "farm", GLASS)
    prism(f, (79, sy + 13), ffist, 2.3, 2.0, "farm", GLASS)
    gem(f, (ffist[0], ffist[1] + 1), 4.0, "farm", GLASS_HI)

    # near leg, straight and bearing the weight
    prism(f, (63, 95), (61, 109), 3.7, 3.0, "nearleg", GLASS_HI)
    gem(f, (61, 109), 2.8, "nearleg")
    prism(f, (61, 110), (60, 120), 2.8, 2.1, "nearleg", GLASS_HI)
    facet(
        f,
        [(57, 119), (62, 118), (69, 124), (69, 126), (56, 126)],
        (-0.2, -0.8, 0.6),
        GLASS_HI,
        "nearleg",
    )
    facet(f, [(62, 118), (64, 121), (69, 124)], (0.4, -0.7, 0.55), GLASS_HI, "nearleg")
    f.pixels(
        [(62, 99), (62, 100), (61, 101), (61, 102)],
        crack_mat(t, 0.07),
        group="crack_leg",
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
    heart = (68, sy + 8)
    f.pixels([heart, (heart[0] + 1, heart[1])], crack_mat(t), group=g)
    for pts, d in (
        ([(67, sy + 7), (66, sy + 6), (65, sy + 6), (64, sy + 5), (63, sy + 5)], 0.02),
        (
            [
                (69, sy + 9),
                (70, sy + 10),
                (70, sy + 11),
                (71, sy + 12),
                (70, sy + 13),
                (69, sy + 14),
                (69, sy + 15),
                (68, sy + 16),
                (67, sy + 17),
                (67, sy + 18),
                (66, sy + 19),
            ],
            0.03,
        ),
        ([(69, sy + 7), (70, sy + 6), (71, sy + 6), (72, sy + 5)], 0.025),
        ([(67, sy + 9), (66, sy + 10), (65, sy + 11), (65, sy + 12)], 0.035),
        ([(66, sy + 20), (65, sy + 21), (64, 94), (63, 95)], 0.05),
    ):
        f.pixels(pts, crack_mat(t, d), group=g)

    # near arm, held a little out from the body, the fist bare crystal
    prism(f, (59, sy + 3), (55, sy + 12), 3.3, 2.6, "narm", GLASS_HI)
    gem(f, (55, sy + 12), 2.4, "narm")
    spike(f, (55, sy + 11), 2.4, 6, 1.5, -0.4, "narm", GLASS_HI)
    prism(f, (55, sy + 13), nfist, 2.5, 2.2, "narm", GLASS_HI)
    f.pixels(
        [(56, sy + 15), (56, sy + 17), (57, sy + 18)], crack_mat(t, 0.06), group="narm"
    )
    gem(f, (nfist[0], nfist[1] + 1), 4.3, "narm", GLASS_HI)
    f.pixels([(nfist[0], nfist[1] + 1)], crack_mat(t, 0.08), group="narm")

    # a collar of shards lying over the shoulders, points down, the hem of a
    # mantle cut in glass; each shard shivers a little on its own
    collar = (
        (56, sy + 1, 1.95, 7, 1.9),
        (59, sy + 0, 1.75, 9, 2.1),
        (62, sy - 1, 1.6, 7, 1.8),
        (74, sy - 1, 1.5, 7, 1.8),
        (77, sy + 0, 1.3, 8, 2.0),
        (80, sy + 2, 1.1, 6, 1.6),
    )
    for k, (x, y, ang, ln, w) in enumerate(collar):
        jitter = 0.05 * flut(k * 0.17)
        spike(
            f,
            (x, y),
            ang + jitter,
            ln,
            w,
            0.3 * math.cos(math.tau * (t + k * 0.2)),
            "collar",
            GLASS_HI if x < 68 else GLASS,
            lit=x < 68,
        )
    facet(
        f,
        [
            (57, sy - 1),
            (63, sy - 4),
            (73, sy - 4),
            (79, sy - 1),
            (75, sy + 3),
            (61, sy + 3),
        ],
        (0.0, -0.8, 0.6),
        GLASS_HI,
        "collar",
    )

    # the cowl, cut from dark glass: a lit back plane, a shadowed side plane
    # round the face, peaked high at the back
    hg = "hood"
    peak = (hx - 10 + round(sway * 0.4), hy - 12)
    crown = (hx - 1, hy - 8)
    brow = (hx + 6, hy - 3)
    jaw = (hx + 6.5, hy + 5)
    nape = (hx - 5, hy + 8)
    chin = (hx + 3, hy + 9)
    ridge_t, ridge_b = (hx + 1, hy - 7), (hx - 1, hy + 8)
    facet(
        f,
        [peak, crown, ridge_t, ridge_b, nape, (hx - 7, hy + 2), (hx - 8, hy - 4)],
        (-0.6, -0.5, 0.62),
        GLASS_HI,
        hg,
    )
    facet(f, [ridge_t, brow, jaw, chin, ridge_b], (0.5, -0.1, 0.86), GLASS, hg)
    facet(f, [crown, (hx + 3, hy - 8), brow, ridge_t], (0.1, -0.9, 0.45), GLASS_HI, hg)
    edge(f, peak, crown, EDGE, hg)
    edge(f, crown, ridge_t, EDGE_DIM, hg)
    edge(f, ridge_t, (hx, hy + 2), EDGE_DIM, hg)
    f.ellipse(
        (hx + 3, hy + 1.5), (3.4, 4.7), VOID, rotation=0.12, group="face", lines=False
    )
    # the face crack's light shows faintly in the dark under the cowl on the beat
    if beat(t) > 0.55:
        f.pixels([(hx + 3, hy + 5), (hx + 3, hy + 6)], CRACK[1], group="face")
    if pulse(t, 0.82, 0.03) <= 0.5:  # a slow blink once a loop
        f.pixels([(hx + 2, hy + 1), (hx + 5, hy + 1)], EYE, group="face")

    # cold glints sliding along lit edges, once a loop each
    for (a, b), at in (
        (((58, sy + 12), (61, sy + 9)), 0.45),
        (((60, 99), (62, 96)), 0.6),
        (((nfist[0] - 4, nfist[1] + 1), (nfist[0], nfist[1] - 3)), 0.75),
    ):
        u = (t - at) % 1.0 / 0.12
        if u < 1:
            f.pixels([(a[0] + (b[0] - a[0]) * u, a[1] + (b[1] - a[1]) * u)], GLINT)

    # motes falling off the halo
    for k, (x0, ph, trips) in enumerate(
        ((hx - 15, 0.1, 1), (hx + 9, 0.55, 1), (hx - 7, 0.8, 2), (hx + 12, 0.3, 2))
    ):
        u = (t * trips + ph) % 1.0
        y = hy - 10 + u * 34
        x = x0 + 1.5 * math.sin(math.tau * (u * 1.5 + k * 0.3))
        if 0.08 < u < 0.92:
            f.pixels([(x, y)], MOTE)

    fragments(*nfist, False, 0.0)
    fragments(*ffist, False, 0.4)
    return f
