"""H — The Starglass.

A being of faceted obsidian whose body is a window onto a night sky: the
edges, shoulders, joints, fists, feet and head are dark glass cut into crisp
planes, and inside the torso and limbs there is deep space — an indigo field,
a faint nebula, stars twinkling each at its own pace. The sky stays where it
is in the world while the body breathes over it, so it is seen *through* the
figure. A constellation on the chest lights star by star like a heartbeat.
No face: one star for an eye, and a ring of small lights turning above the
head. Poised and still.
"""

import math
import random

import numpy as np

from art.motion import pulse, wave
from art.pixels import shift
from tinyworld import Canvas, Material, Style

from .space import space

TITLE = "The Starglass"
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
EYE = Material(["#ffffff"], emissive=True)
EYE_RAY = Material(["#c9b8ff"], emissive=True)
EYE_RAY_DIM = Material(["#7a5fd6"], emissive=True)
HEM = Material(["#6a4fd8"], emissive=True)
MANTLE = Material(["#0b0820", "#120c2c", "#1a1238"], line="#05030c", dither=0.0)
CORONA = Material(["#e8ddff"], emissive=True)
CORONA_DIM = Material(["#8a6fe0"], emissive=True)

SPACE = np.array([20, 11, 54], dtype=np.float64)
SPACE_DEEP = np.array([6, 4, 20], dtype=np.float64)
NEBULA = [
    np.array(c, dtype=np.float64) for c in ((24, 12, 58), (44, 18, 92), (84, 34, 140))
]
STAR_COLOURS = [
    np.array(c, dtype=np.float64)
    for c in ((255, 255, 255), (200, 220, 255), (225, 200, 255), (255, 236, 214))
]
DIM_STAR = [
    np.array(c, dtype=np.float64)
    for c in ((70, 72, 120), (110, 112, 170), (160, 162, 215))
]
LINE_OFF = np.array([30, 24, 66], dtype=np.float64)
LINE_ON = np.array([170, 140, 255], dtype=np.float64)
NODE_OFF = np.array([110, 100, 180], dtype=np.float64)
NODE_ON = np.array([255, 250, 255], dtype=np.float64)

# The sky, fixed in the world: stars and a nebula, seen through the body.
_rng = random.Random(11)
STARS = []
for _ in range(900):
    STARS.append(
        (
            _rng.uniform(0, space.width),
            _rng.uniform(0, space.height),
            _rng.random(),  # brightness class
            _rng.choice((1, 1, 2, 2, 3)),  # twinkles a loop
            _rng.random(),  # phase
            _rng.randrange(len(STAR_COLOURS)),
        )
    )
# a denser cluster where the head stands, so the face is a scatter of stars
for _ in range(40):
    STARS.append(
        (
            _rng.uniform(58, 76),
            _rng.uniform(52, 72),
            0.4 + 0.6 * _rng.random(),
            _rng.choice((1, 2, 3)),
            _rng.random(),
            _rng.randrange(len(STAR_COLOURS)),
        )
    )
_yy, _xx = np.mgrid[0 : space.height, 0 : space.width].astype(np.float64)
_neb = np.zeros((space.height, space.width))
for cx, cy, sx, sy, a, w in (
    (60, 80, 9, 4, 0.7, 1.0),
    (72, 88, 6, 3, -0.5, 0.8),
    (64, 104, 4, 8, 0.2, 0.7),
    (56, 76, 5, 3, 0.3, 0.6),
    (80, 84, 3, 5, 0.0, 0.5),
    (66, 62, 4, 6, 0.4, 0.75),
):
    ca, sa = math.cos(a), math.sin(a)
    u = ((_xx - cx) * ca + (_yy - cy) * sa) / sx
    v = (-(_xx - cx) * sa + (_yy - cy) * ca) / sy
    _neb += w * np.exp(-(u * u + v * v) / 2)
NEB_FIELD = _neb


def beat(t):
    """A heartbeat, lub-dub, once a loop."""
    return max(pulse(t, 0.12, 0.05), 0.7 * pulse(t, 0.21, 0.045))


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


def prism(f, a, b, wa, wb, group, mat=GLASS):
    """A limb: two planes either side of its axis, the light's side lit."""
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


def gem(f, c, r, group, mat=GLASS_HI, lit=True):
    """A joint or a fist: a diamond of four facets."""
    x, y = c
    top, rt, bot, lf = (x, y - r), (x + r, y), (x, y + r * 1.1), (x - r, y)
    facet(f, [lf, top, (x, y)], (-0.6, -0.6, 0.55), mat, group)
    facet(f, [top, rt, (x, y)], (0.4, -0.6, 0.7), mat, group)
    facet(f, [(x, y), rt, bot], (0.6, 0.4, 0.7), mat, group)
    facet(f, [lf, (x, y), bot], (-0.5, 0.3, 0.8), mat, group)
    if lit:
        edge(f, lf, top, EDGE, group)


def fist(f, c, r, group):
    """A clenched glass fist: a blunt block of facets, knuckles forward."""
    x, y = c
    facet(
        f,
        [
            (x - r, y - r * 0.6),
            (x - r * 0.2, y - r),
            (x + r * 0.4, y - r * 0.2),
            (x - r * 0.4, y + r * 0.1),
        ],
        (-0.6, -0.6, 0.55),
        GLASS_HI,
        group,
    )
    facet(
        f,
        [
            (x - r * 0.2, y - r),
            (x + r, y - r * 0.7),
            (x + r * 1.05, y + r * 0.3),
            (x + r * 0.4, y - r * 0.2),
        ],
        (0.35, -0.55, 0.75),
        GLASS_HI,
        group,
    )
    facet(
        f,
        [
            (x - r * 0.4, y + r * 0.1),
            (x + r * 0.4, y - r * 0.2),
            (x + r * 1.05, y + r * 0.3),
            (x + r * 0.5, y + r),
            (x - r * 0.6, y + r * 0.8),
        ],
        (0.4, 0.45, 0.8),
        GLASS,
        group,
    )
    facet(
        f,
        [
            (x - r, y - r * 0.6),
            (x - r * 0.4, y + r * 0.1),
            (x - r * 0.6, y + r * 0.8),
            (x - r * 1.05, y + r * 0.2),
        ],
        (-0.7, 0.1, 0.7),
        GLASS,
        group,
    )
    edge(f, (x - r, y - r * 0.6), (x - r * 0.2, y - r), EDGE, group)
    edge(f, (x - r * 0.2, y - r), (x + r * 0.9, y - r * 0.7), EDGE_DIM, group)


def foot(f, heel, toe, group, mat):
    """A pointed foot: a heel block and a long blade of a toe."""
    hx, hy = heel
    tx, ty = toe
    facet(
        f,
        [(hx - 2, hy - 4), (hx + 3, hy - 5), (tx, ty - 1), (tx + 1, ty), (hx - 2, hy)],
        (0.1, -0.85, 0.5),
        mat,
        group,
    )
    facet(
        f,
        [(hx - 2, hy), (tx + 1, ty), (tx - 3, ty + 1.2), (hx - 2, hy + 1.2)],
        (0.1, 0.3, 0.95),
        GLASS,
        group,
    )
    edge(f, (hx + 3, hy - 5), (tx, ty - 1), EDGE_DIM, group)


def windows(f, groups, lift):
    """The inside of each of `groups`, where the glass is broken open onto the
    sky: a pixel is sky once it lies deeper inside its group than the glass is
    thick there. The thickness (`groups[name]`: thinnest, thickest) varies in
    2 px cells by a noise fixed to the body, so the glass rims each opening
    in jagged shards that ride with the body as it breathes."""
    yy, xx = np.mgrid[0 : space.height, 0 : space.width]
    cx, cy = xx // 2, (yy + lift) // 2
    h = np.sin(cx * 12.9898 + cy * 78.233) * 43758.5453
    noise = h - np.floor(h)
    out = np.zeros((space.height, space.width), dtype=bool)
    for name, (lo, hi) in groups.items():
        gid = f._groups.get(name)
        if gid is None:
            continue
        inner = f.group == gid
        depth = np.zeros((space.height, space.width), dtype=np.int32)
        for _ in range(hi + 1):
            nxt = inner.copy()
            for dx, dy in ((1, 0), (-1, 0), (0, 1), (0, -1)):
                nxt &= shift(inner, dx, dy, False)
            inner = nxt
            depth += inner
        thick = lo + np.floor(noise * (hi - lo + 1)).astype(np.int32)
        out |= (depth >= thick) & (f.group == gid)
    return out


def paint_space(f, window, t, lift):
    """Deep space inside `window`: fixed in the world, so the body breathes
    over it; drifting a pixel or two on a slow swell."""
    dx = round(1.5 * wave(t, 1, 0.1))
    dy = round(0.8 * wave(t, 1, 0.35))
    # the field: a little lighter toward the middle of the body
    neb = shift(NEB_FIELD, dx, dy, 0.0)
    base = SPACE_DEEP + (SPACE - SPACE_DEEP) * np.clip(0.35 + neb, 0, 1)[..., None]
    col = np.where(window[..., None], base, f.color)
    # the nebula, cut into three tones with an ordered dither at its edges
    v = neb + space.geometry.bayer * 0.12
    for k, (lo, c) in enumerate(
        ((0.6, NEBULA[0]), (0.85, NEBULA[1]), (1.08, NEBULA[2]))
    ):
        col = np.where((window & (v > lo))[..., None], c, col)
    f.color = col
    f.emissive = f.emissive & ~window
    lit = []
    for x, y, b, k, ph, ci in STARS:
        sx, sy = (
            int(math.floor(x + dx)) % space.width,
            int(math.floor(y + dy)) % space.height,
        )
        if not window[sy, sx]:
            continue
        tw = 0.5 + 0.5 * math.sin(math.tau * (t * k + ph))
        if b > 0.93:  # a bright star, flaring into a cross at its peak
            f.color[sy, sx] = STAR_COLOURS[ci]
            f.emissive[sy, sx] = True
            if tw > 0.72:
                lit.append((sx, sy, ci))
        elif b > 0.7:
            if tw > 0.25:
                f.color[sy, sx] = STAR_COLOURS[ci] if tw > 0.7 else DIM_STAR[2]
                f.emissive[sy, sx] = tw > 0.7
        elif b > 0.35:
            if tw > 0.35:
                f.color[sy, sx] = DIM_STAR[1] if tw > 0.75 else DIM_STAR[0]
    for sx, sy, ci in lit:
        for ox, oy in ((1, 0), (-1, 0), (0, 1), (0, -1)):
            px, py = sx + ox, sy + oy
            if 0 <= px < space.width and 0 <= py < space.height and window[py, px]:
                f.color[py, px] = DIM_STAR[2]


def constellation(f, window, t, sy):
    """Five stars on the chest, joined by faint lines, lighting one after the
    other from the heart outward on the beat, then fading together."""
    nodes = [
        (66, sy + 6),
        (63, sy + 4),
        (70, sy + 9),
        (67, sy + 13),
        (64, sy + 18),
        (72, sy + 4),
    ]
    links = [(0, 1), (0, 2), (2, 3), (3, 4), (0, 5)]
    order = [0, 1, 5, 2, 3, 4]
    glow = {}
    for rank, i in enumerate(order):
        b = beat((t - rank * 0.022) % 1.0)
        glow[i] = b
    for a, b in links:
        (x0, y0), (x1, y1) = nodes[a], nodes[b]
        n = int(max(abs(x1 - x0), abs(y1 - y0)))
        k = min(glow[a], glow[b])
        c = LINE_OFF + (LINE_ON - LINE_OFF) * min(1, k * 1.4)
        for s in range(1, n):
            x = round(x0 + (x1 - x0) * s / n)
            y = round(y0 + (y1 - y0) * s / n)
            if window[y, x]:
                f.color[y, x] = c
                f.emissive[y, x] = k > 0.3
    for i, (x, y) in enumerate(nodes):
        if window[y, x]:
            k = glow[i]
            f.color[y, x] = NODE_OFF + (NODE_ON - NODE_OFF) * min(1, k * 1.3)
            f.emissive[y, x] = True


def frame(t: float) -> Canvas:
    f = Canvas(
        size=space.size,
        style=Style(rim="#9b7bff", rim_strength=0.32, outline="#04030a"),
    )
    lift = round((1 - math.cos(math.tau * t)) / 2)  # one slow breath, one pixel
    sy = 73 - lift  # shoulder line
    hx, hy = 67, 62 - lift  # middle of the head

    # the corona: seven small lights on a tilted ring above the head, turning
    # a seventh of a turn a loop, those behind the head drawn first
    ring = []
    for k in range(7):
        a = math.tau * (t / 7 + k / 7)
        x = hx - 1 + 8.5 * math.cos(a)
        y = hy - 10 + 2.2 * math.sin(a) + round(0.5 * wave(t, 2))
        ring.append((math.sin(a), x, y, k))
    for z, x, y, k in ring:
        if z < 0:
            f.pixels([(x, y)], CORONA_DIM)

    # the mantle: a fall of night sky from the shoulders, behind the body,
    # its hem rippling and shedding stars
    sway = wave(t, 1)
    hem = []
    for i in range(11):
        u = i / 10  # from the far side (right) to the near side (left)
        x = (
            80
            - u * 38
            + sway * (1.0 + 3.0 * u)
            + 0.8 * math.sin(math.tau * (t * 2 + u * 1.3))
        )
        y = (
            117
            + 3 * u
            + 1.7 * math.sin(math.tau * (t * 2 + u * 1.7))
            + (1.5 if i % 2 else 0)
        )
        hem.append((x, y))
    mantle = (
        [(58, sy - 2), (75, sy - 2), (79, sy + 6), (81, 100)]
        + hem
        + [(44 + sway * 2.5, 100), (50 + sway, sy + 10), (54, sy + 2)]
    )
    f.polygon(mantle, MANTLE, normal=(-0.3, -0.2, 1), group="mantle")
    for a, c in zip(hem, hem[1:]):
        edge(f, a, c, HEM, "mantle")
    for k, (ph, trips, x0) in enumerate(
        ((0.0, 1, 50), (0.33, 1, 55), (0.66, 1, 46), (0.15, 2, 52), (0.5, 2, 58))
    ):
        u = (t * trips + ph) % 1.0
        x = x0 - 4 + sway * 3 - u * 4 + math.sin(math.tau * (u + k * 0.2)) * 1.2
        y = 118 - u * 16
        if u < 0.85:
            f.pixels([(x, y)], CORONA if u < 0.4 else CORONA_DIM)

    # far leg and arm, behind the body
    prism(f, (70, 95), (73, 108), 3.5, 2.9, "farthigh")
    gem(f, (73, 109), 2.5, "farknee", GLASS, lit=False)
    prism(f, (73, 110), (74, 120), 2.7, 2.0, "farshin")
    foot(f, (73, 125), (81, 125), "farfoot", GLASS)

    prism(f, (76, sy + 2), (79, sy + 12), 3.0, 2.5, "farupper")
    gem(f, (79, sy + 12), 2.1, "farelbow", GLASS, lit=False)
    prism(f, (79, sy + 13), (81, sy + 20), 2.5, 2.2, "farfore")
    fist(f, (82, sy + 22), 3.6, "farfist")

    # near leg, straight, bearing the weight
    prism(f, (63, 95), (61, 108), 3.8, 3.1, "nearthigh", GLASS_HI)
    gem(f, (61, 109), 2.7, "nearknee")
    prism(f, (61, 110), (60, 120), 2.9, 2.1, "nearshin", GLASS_HI)
    foot(f, (59, 125), (68, 125), "nearfoot", GLASS_HI)

    # torso: two chest planes on a ridge, the waist drawn in, a wedge of a
    # pelvis; the window onto the sky is cut into all of it
    g = "torso"
    facet(
        f,
        [(57, sy), (67, sy + 1), (66, sy + 14), (61, sy + 9)],
        (-0.55, -0.45, 0.7),
        GLASS_HI,
        g,
    )
    facet(
        f,
        [(67, sy + 1), (77, sy), (74, sy + 9), (66, sy + 14)],
        (0.45, -0.3, 0.84),
        GLASS_HI,
        g,
    )
    facet(
        f, [(61, sy + 9), (66, sy + 14), (64, 93), (62, 93)], (-0.6, 0.1, 0.8), GLASS, g
    )
    facet(
        f,
        [(66, sy + 14), (74, sy + 9), (71, 93), (64, 93)],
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

    # neck and head: an angular skull of two planes, swept back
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
    edge(f, top, brow, EDGE_DIM, hg)

    # near arm, held a little out from the body; a plain pauldron plane
    prism(f, (59, sy + 2), (55, sy + 12), 3.5, 2.7, "nearupper", GLASS_HI)
    facet(
        f,
        [(53, sy + 5), (56, sy - 1), (63, sy - 1), (63, sy + 3), (57, sy + 6)],
        (-0.55, -0.6, 0.6),
        GLASS_HI,
        "pauldron",
    )
    edge(f, (56, sy - 1), (63, sy - 1), EDGE, "pauldron")
    edge(f, (53, sy + 5), (56, sy - 1), EDGE_DIM, "pauldron")
    gem(f, (55, sy + 12), 2.3, "nearelbow")
    prism(f, (55, sy + 13), (55, sy + 20), 2.7, 2.3, "nearfore", GLASS_HI)
    fist(f, (55, sy + 23), 3.9, "nearfist")

    # the sky inside the body, and the chest's constellation
    win = windows(
        f,
        {
            "mantle": (1, 2),
            "torso": (1, 3),
            "head": (1, 2),
            "farthigh": (1, 1),
            "farshin": (1, 1),
            "farupper": (1, 1),
            "farfore": (1, 1),
            "nearthigh": (1, 2),
            "nearshin": (1, 1),
            "nearupper": (1, 1),
            "nearfore": (1, 1),
        },
        lift,
    )
    paint_space(f, win, t, lift)
    # the sky through the mantle lies further off: dimmer, so the body
    # stands in front of it
    far = win & (f.group == f._groups["mantle"]) & ~f.emissive
    f.color[far] = f.color[far] * 0.55
    constellation(f, win, t, sy)

    # the eye: one star, a cross of light flaring on the beat
    ex, ey = hx + 3, hy
    b = beat((t + 0.01) % 1.0)
    f.pixels([(ex, ey)], EYE, group=hg)
    rays = [(ex + 1, ey), (ex - 1, ey), (ex, ey - 1), (ex, ey + 1)]
    f.pixels(rays, EYE_RAY if b > 0.2 else EYE_RAY_DIM, group=hg)
    if b > 0.55:
        f.pixels(
            [(ex + 2, ey), (ex - 2, ey), (ex, ey - 2), (ex, ey + 2)],
            EYE_RAY_DIM,
            group=hg,
        )

    # a cold glint sliding along a lit edge now and then
    for (a, c), at in (
        (((57, sy), (67, sy + 1)), 0.45),
        (((hx - 4, hy - 3), (hx - 1, hy - 7)), 0.62),
        (((53, sy + 5), (56, sy - 1)), 0.8),
    ):
        u = (t - at) % 1.0 / 0.12
        if u < 1:
            f.pixels([(a[0] + (c[0] - a[0]) * u, a[1] + (c[1] - a[1]) * u)], GLINT)

    for z, x, y, k in ring:
        if z >= 0:
            f.pixels([(x, y)], CORONA if z > 0.45 else CORONA_DIM)
            if z > 0.85:
                f.pixels([(x, y - 1), (x, y + 1)], CORONA_DIM)
    return f
