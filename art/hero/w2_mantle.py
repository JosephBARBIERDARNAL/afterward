"""W2 — Mantle (from W, Driftash).

The same dark purple smoke in a wind that always blows from the right.

Bare, it is a slouched figure, head bowed a little and arms hanging, whose
outline is packed dust: the body is a density field broken by a fine grain
that the wind carries off, and a crowd of loose dust motes streams away from
its back edges in long thin trails, with a low haze of dust dragging round
its feet.

Masked, the smoke settles into a simple, upright body standing at ease,
smooth and nearly unmarked. A dark grey hood is joined to a short shoulder
mantle that flutters downwind, its hem tearing into grey smoke. Long glowing
crimson streamers pour off the mantle's hem, the elbows and the hands and
trail far away on the wind, cooling from red to dark crimson, with a few
white sparks riding among them.
"""

from __future__ import annotations

import math

import numpy as np
from tinyworld.material import rgb

from tinyworld import Canvas, Material, Style

from .q_rig import draw_mask
from .q_shedding import flare
from .space import space
from .w_driftash import RAMP, _lattice, _sample, smear, soft_capsule, wind_noise

TITLE = "Mantle"
FRAMES = 48
FPS = 20

_YY, _XX = np.mgrid[0 : space.height, 0 : space.width].astype(np.float64) + 0.5
TAU = math.tau

RIM = "#b8a6e8"

# Fine grain, 32 cells of 4 px across (rows of 3 px): blown one whole period
# (128 px) a loop.
GRAIN = _lattice(23, 32, 48)


def grain(t, slope=0.25):
    v = (space.geometry.yy + slope * (64 - space.geometry.xx)) / 3.0
    return _sample(GRAIN, (space.geometry.xx + 128 * t) / 4.0, v)


# The streamers' light, hot crimson cooling to a deep dark crimson.
CRIMSON = [
    Material(["#ff6a80"], emissive=True),
    Material(["#f03c5a"], emissive=True),
    Material(["#d42446"], emissive=True),
    Material(["#b0183a"], emissive=True),
    Material(["#8a1230"], emissive=True),
    Material(["#660c24"], emissive=True),
    Material(["#48081a"], emissive=True),
]
SPARK = [
    Material(["#ffffff"], emissive=True),
    Material(["#ffe2e8"], emissive=True),
    Material(["#f8b4c0"], emissive=True),
]

# Dust motes, unlit: fresh, then fading into the dark.
MOTE = [rgb(c) for c in ("#6a54a0", "#4e3c7e", "#3a2c60", "#2a2048")]

# The hood and mantle: a dark grey cloth with a lighter grey edge.
CLOTH = Material(
    ["#17171c", "#1f1f26", "#292930", "#34343d", "#43434e", "#565663"],
    line="#0a0a0e",
    dither=0.03,
    ambient=0.2,
)
CLOTH_IN = Material(["#0c0c10", "#121217"], line="#060608", dither=0.0, ambient=0.3)
TATTER = [rgb(c) for c in ("#2c2c34", "#3a3a44", "#22222a")]


def paint_field(
    f: Canvas, dens, light, thr=0.16, core=0.42, dither=0.05, group="smoke"
):
    """Threshold a density into thin dust (its first two ramp steps) and a
    lit body, and paint it."""
    vis = dens > thr
    dusty = vis & (dens <= core)
    body = dens > core
    col = np.zeros((space.height, space.width, 3))
    thin = np.where(dens > (thr + core) / 2, 1, 0)
    col[dusty] = RAMP[thin[dusty]]
    lv = np.clip(light + space.geometry.bayer * dither, 0, 0.999)
    idx = 2 + (lv * (len(RAMP) - 2)).astype(int)
    col[body] = RAMP[idx[body]]
    f.paint(dusty, col, group=group, outline=False)
    f.paint(body, col, group=group, outline=True)
    f.rim_on[body] = True
    return body


def field(parts):
    """Soft capsules (a, b, ra, rb, depth) as one density, with a light from
    the upper left by which way each one rounds, and a darker far side."""
    dens = np.zeros((space.height, space.width))
    light = np.zeros((space.height, space.width))
    owner = np.full((space.height, space.width), -1)
    rank = np.full((space.height, space.width), -1)
    for a, b, ra, rb, depth in sorted(parts, key=lambda p: p[4]):
        d, _, v, ang = soft_capsule(a, b, ra, rb)
        d = np.clip(d * 2.2, 0, 1)
        on = d > 0.3
        # across the limb: its side toward the light (left, up) is lit
        facing = -v * (math.sin(ang) if abs(math.sin(ang)) > 0.3 else -math.cos(ang))
        lit = 0.42 + 0.3 * facing + 0.18 * np.sqrt(1 - v * v) + (depth - 1) * 0.16
        light = np.where(on, lit, light)
        owner = np.where(on, depth, owner)
        rank = np.where(on, depth, rank)
        dens = np.maximum(dens, d)
    # a dark seam where a nearer limb passes over a farther one
    seam = np.zeros((space.height, space.width), dtype=bool)
    for dx, dy in ((1, 0), (-1, 0), (0, 1), (0, -1)):
        no = np.roll(owner, (-dy, -dx), (0, 1))
        nr = np.roll(rank, (-dy, -dx), (0, 1))
        seam |= (owner >= 0) & (no >= 0) & (no != owner) & (nr > rank)
    light = np.where(seam, -0.5, light)
    return dens, light


def head_field(c, rx, ry):
    hd = np.sqrt(
        ((space.geometry.xx - c[0]) / rx) ** 2 + ((space.geometry.yy - c[1]) / ry) ** 2
    )
    d = np.clip((1 - hd) * 2.4, 0, 1)
    lit = (
        0.6
        - 0.25 * (space.geometry.xx - c[0]) / rx
        - 0.2 * (space.geometry.yy - c[1]) / ry
    )
    return d, lit


def merge(dens, light, d, lit):
    on = d > 0.3
    return np.maximum(dens, d), np.where(on, lit, light)


# -- the bare form ----------------------------------------------------------------


def bare_parts(t):
    s = math.sin(math.tau * t)
    br = 0.5 - 0.5 * math.cos(math.tau * 2 * t)
    sh = 84 + br
    return (71 + 0.6 * s, 76 + br), [
        # far leg and arm
        ((66, 100), (68, 112), 3.2, 2.6, 0),
        ((68, 112), (69, 124), 2.6, 2.0, 0),
        ((68, 125), (73, 126), 1.6, 1.2, 0),
        ((71, sh), (74 + 0.3 * s, sh + 11), 2.6, 2.2, 0),
        ((74 + 0.3 * s, sh + 11), (73 + 0.5 * s, sh + 20), 2.2, 1.6, 0),
        # torso hunched over, shoulders, neck bent forward
        ((63, 100), (66, sh + 1), 4.4, 5.6, 1),
        ((59, sh), (72, sh - 1), 3.4, 3.0, 1),
        ((65, sh - 1), (70 + 0.4 * s, 79 + br), 2.4, 2.2, 1),
        # near leg and arm
        ((61, 100), (60, 112), 3.4, 2.7, 2),
        ((60, 112), (59, 124), 2.7, 2.0, 2),
        ((58, 125), (63, 126), 1.6, 1.2, 2),
        ((60, sh + 1), (58 + 0.4 * s, sh + 12), 2.7, 2.3, 2),
        ((58 + 0.4 * s, sh + 12), (60 + 0.6 * s, sh + 21), 2.3, 1.6, 2),
    ]


# Where the loose motes leave the body: its back edge, shoulders and head
# (x, y), a reach, how many trips a loop, a phase.
_rng = np.random.default_rng(5)
MOTES = []
for _k in range(220):
    _y = 66 + _rng.random() * 60
    # the back edge at that height, roughly
    _x = (
        66 - 6 * (1 - abs(_y - 92) / 40) + _rng.random() * 9 - 3 + (4 if _y < 80 else 0)
    )
    MOTES.append(
        (
            _x,
            _y,
            18 + _rng.random() * 50,
            int(_rng.integers(1, 3)),
            _rng.random(),
            _rng.random(),
        )
    )


def frame_bare(t: float) -> Canvas:
    f = Canvas(
        size=space.size, style=Style(rim=RIM, rim_strength=0.5, outline="#07040e")
    )
    na, nb = wind_noise(t, slope=0.25)
    g = grain(t)
    head, parts = bare_parts(t)
    dens, light = field(parts)
    hd, hl = head_field(head, 5.6, 6.0)
    dens, light = merge(dens, light, hd, hl)

    # the grain breaks the body's outline into packed dust, the trailing side
    # coarser than the leading one
    core = dens.copy()
    behind = np.clip((66 - space.geometry.xx) / 10.0, 0, 1)
    dens = dens * (0.62 + 0.7 * g - 0.3 * behind * (1 - nb))
    # inside, the dust is looser: grain holes show as thin dust, while the
    # outline stays packed and bright
    inner = core > 0.97
    hole = inner & (g * (0.6 + 0.8 * nb) < 0.42)
    dens = np.where(hole, 0.36, dens)
    edge = (core > 0.3) & (core < 0.9)
    light = np.where(edge, light + 0.18, light - 0.08)
    # long thin trails dragged off it downwind
    tail = smear(core * (0.5 + 0.7 * g), 46, 0.25, 13.0)
    streak = np.clip((g - 0.42) * 3.0, 0, 1) * np.clip((na - 0.2) * 2.0, 0, 1)
    dens = np.maximum(dens, tail * streak * 0.95)
    # the head's dust blown back and up off the bowed crown
    hk = smear(hd, 28, 0.45, 9.0) * np.clip((g - 0.35) * 2.5, 0, 1) * 0.8
    dens = np.maximum(dens, hk)
    # a haze of dust round the feet, thicker behind
    hgt = 127.5 - space.geometry.yy
    haze = np.clip(1 - hgt / 7.0, 0, 1) * np.clip(
        1 - np.abs(space.geometry.xx - 60) / (22 + 14 * (space.geometry.xx < 60)), 0, 1
    )
    haze *= 0.35 + 0.75 * nb * g
    dens = np.maximum(dens, haze * 0.62)

    light = light + 0.2 * (na - 0.5) + 0.12 * (g - 0.5)
    paint_field(f, dens, light)

    # loose motes streaming away in long trails, each a dot with a fading
    # streak behind it
    for x0, y0, reach, trips, ph, wob in MOTES:
        u = (t * trips + ph) % 1.0
        x = x0 - u * reach
        y = y0 - u * reach * 0.22 + 1.5 * math.sin(math.tau * (u * 2 + wob))
        k = min(3, int(u * 4))
        for j in range(3 if u < 0.6 else 2):
            xi, yi = int(math.floor(x + j)), int(math.floor(y + j * 0.22))
            if 0 <= xi < space.width and 0 <= yi < space.height and not f.alpha[yi, xi]:
                m = np.zeros((space.height, space.width), dtype=bool)
                m[yi, xi] = True
                col = np.zeros((space.height, space.width, 3))
                col[yi, xi] = MOTE[min(3, k + j)]
                f.paint(m, col, group="mote", outline=False, lines=False)
    return f


# -- the masked form --------------------------------------------------------------


def masked_parts(t):
    """Standing at ease, facing right: weight on the back leg, arms hanging."""
    s = math.sin(math.tau * t)
    br = 0.5 - 0.5 * math.cos(math.tau * 2 * t)
    sh = 80 + br
    return (
        br,
        sh,
        s,
        [
            # far leg (a little forward) and arm
            ((67, 99), (69, 111), 3.3, 2.7, 0),
            ((69, 111), (70, 123), 2.7, 2.0, 0),
            ((69, 124), (75, 125.5), 1.7, 1.2, 0),
            ((72, sh + 1), (74, sh + 12), 2.5, 2.1, 0),
            ((74, sh + 12), (74 + 0.3 * s, sh + 21), 2.1, 1.7, 0),
            # torso and neck
            ((65, 100), (66, sh + 3), 4.3, 5.6, 1),
            ((61, sh + 1), (71, sh + 1), 3.2, 3.2, 1),
            ((66, sh), (67, sh - 6), 2.2, 2.2, 1),
            # near leg (the weight) and arm
            ((62, 99), (61, 111), 3.5, 2.8, 2),
            ((61, 111), (61, 123), 2.8, 2.1, 2),
            ((60, 124), (66, 125.5), 1.7, 1.2, 2),
            ((59.5, sh + 2), (57, sh + 13), 2.6, 2.2, 2),
            ((57, sh + 13), (58 + 0.3 * s, sh + 22), 2.2, 1.7, 2),
        ],
    )


def streamer(f, root, t, length, ph, amp, rise, hot=0, width=2):
    """A ribbon of crimson light leaving `root` and streaming downwind, a
    wave running down it, cooling, and breaking into beads that flow away."""
    pts = []
    for i in range(int(length)):
        s = i / length
        x = root[0] - i
        y = root[1] - rise * i + amp * s * math.sin(math.tau * (t * 2 - s * 1.6 + ph))
        y += 0.5 * amp * s * s * math.sin(math.tau * (t - s * 0.8 + ph * 1.7))
        pts.append((x, y))
    shift = int(t * FRAMES * 2)
    n = len(CRIMSON)
    for i, (x, y) in enumerate(pts):
        s = i / length
        if s > 0.68 and (i - shift) % 4 in (1, 2):
            continue
        if s > 0.86 and (i - shift) % 4 == 3:
            continue
        mat = CRIMSON[min(n - 1, hot + int(s * (n - hot) * 1.05))]
        px = [(x, y)]
        if i:
            # keep it joined where it climbs or drops steeply
            py = pts[i - 1][1]
            for k in range(1, int(abs(y - py))):
                px.append((x, y - math.copysign(k, y - py) + 0.0))
        if (
            s < 0.45
            and width > 1
            and math.sin(math.tau * (t * 2 - s * 2.5 + ph)) > -0.4
        ):
            px.append((x, y + 1))
        f.pixels(px, mat, group="streamer", outline=False)


def sparks(f, t, roots):
    """White sparks let go among the streamers and carried off."""
    for k in range(8):
        rx, ry = roots[k % len(roots)]
        trips = 1 + k % 2
        u = (t * trips + k * 0.37) % 1.0
        x = rx - 4 - u * 56
        y = ry - u * 9 + 2.0 * math.sin(math.tau * (u * 2 + k * 0.3))
        m = SPARK[min(2, int(u * 3.2))]
        pts = [(x, y)]
        if u < 0.4 and math.sin(math.tau * (t * 4 + k * 0.29)) > 0:
            pts.append((x + 1, y))
        f.pixels(pts, m, group="spark", outline=False)


def mantle_shape(t, sh):
    """The capelet's outline: a collar round the neck, over the shoulders, a
    hem that lifts and flutters toward the back in torn points."""
    w = [math.sin(math.tau * (t * 2 + k * 0.17)) for k in range(6)]
    return [
        (62, sh - 6),
        (70, sh - 6),
        (74, sh - 2),
        (76, sh + 3),
        (75.5, sh + 7),
        (72, sh + 7 + 0.3 * w[0]),
        (69, sh + 9 + 0.4 * w[0]),
        (66, sh + 8 + 0.4 * w[1]),
        (63, sh + 10 + 0.6 * w[1]),
        (60, sh + 8 + 0.8 * w[2]),
        (56, sh + 9 + 1.2 * w[3]),
        (54, sh + 6 + 1.2 * w[3]),
        (49 + 0.6 * w[4], sh + 6 + 1.6 * w[4]),
        (52, sh + 3 + 1.0 * w[4]),
        (47 + 0.8 * w[5], sh + 1 + 1.6 * w[5]),
        (55, sh - 1),
        (58, sh - 4),
    ]


def frame(t: float) -> Canvas:
    f = Canvas(
        size=space.size, style=Style(rim=RIM, rim_strength=0.55, outline="#07040e")
    )
    na, nb = wind_noise(t, slope=0.2)
    g = grain(t, slope=0.15)
    br, sh, s, parts = masked_parts(t)
    head = (67, 69 + round(br))
    mshape = mantle_shape(t, sh)
    hem = [mshape[8], mshape[10], mshape[14]]
    far_elbow, far_hand = (74, sh + 12), (74 + 0.3 * s, sh + 21)
    near_elbow, near_hand = (57, sh + 13), (58 + 0.3 * s, sh + 22)

    # the streamers behind the body: the far elbow and hand, the mantle's
    # back corner
    streamer(f, (far_elbow[0] - 2, far_elbow[1]), t, 58, 0.15, 3.5, 0.1, hot=1)
    streamer(f, (far_hand[0] - 1, far_hand[1]), t, 62, 0.45, 4.0, -0.04, hot=0)
    streamer(f, (hem[2][0] + 1, hem[2][1]), t, 52, 0.7, 4.5, 0.3, hot=1)
    streamer(f, (head[0] - 9, head[1] - 2), t, 40, 0.3, 3.0, 0.24, hot=2, width=1)
    sparks(f, t, [hem[1], far_hand, near_elbow, hem[2]])

    # the mantle's hem tearing into grey smoke downwind, behind everything
    mmask = space.geometry.poly(mshape).mask
    hemband = mmask & (space.geometry.yy > sh + 2)
    tear = smear(hemband.astype(float) * (0.6 + 0.6 * nb), 26, 0.22, 6.5)
    tear *= np.clip((g - 0.3) * 2.6, 0, 1)
    tm = (tear > 0.28) & ~mmask
    col = np.zeros((space.height, space.width, 3))
    col[tm] = np.array(TATTER)[
        np.where(tear[tm] > 0.5, 1, np.where(tear[tm] > 0.38, 0, 2))
    ]
    f.paint(tm, col, group="tatter", outline=False, lines=False)

    # the body: smooth smoke, a soft grain at its edges, no bands
    dens, light = field(parts)
    dens = dens * (0.86 + 0.28 * g)
    light = light + 0.08 * (na - 0.5)
    paint_field(f, dens, light, thr=0.22, core=0.4, dither=0.04)

    # the near arm's streamers come off in front of the body
    streamer(f, (near_elbow[0] - 2, near_elbow[1]), t, 54, 0.85, 3.5, 0.16, hot=1)
    streamer(f, (near_hand[0] - 1, near_hand[1] + 1), t, 60, 0.6, 4.0, -0.08, hot=0)

    # the streamers off the hem, from under it
    streamer(f, (hem[0][0], hem[0][1] - 1), t, 56, 0.05, 4.0, 0.42, hot=0)
    streamer(f, (hem[1][0], hem[1][1] - 1), t, 46, 0.4, 4.5, 0.2, hot=1)

    # the mantle over the shoulders, its hem ragged
    rag = (space.geometry.yy > sh + 5) & (g < 0.35)
    f.polygon(
        mshape, CLOTH, normal=(-0.35, -0.5, 1), bulge=0.6, group="cloth", clip=~rag
    )
    # a fold catching the light down the shoulder, and one in shadow
    f.polygon(
        [(70, sh - 4), (74, sh + 1), (73, sh + 9), (70, sh + 9)],
        CLOTH,
        normal=(-0.6, -0.5, 1),
        group="cloth",
        light_bias=0.12,
        clip=~rag & mmask,
    )
    f.polygon(
        [
            (55, sh - 1),
            (58, sh - 4),
            (62, sh - 6),
            (70, sh - 6),
            (74, sh - 2),
            (68, sh - 3),
            (60, sh - 1),
        ],
        CLOTH,
        normal=(-0.5, -0.8, 1),
        group="cloth",
        light_bias=0.15,
        clip=mmask,
    )
    under = mmask & ~rag & ~np.roll(mmask, -2, 0) & (space.geometry.yy > sh + 4)
    f.polygon(mshape, CLOTH_IN, group="cloth", clip=under)

    # the hood: round over the crown, falling to a point behind, its opening
    # in shadow round the mask
    hx, hy = head
    tip = math.sin(math.tau * (t * 2 + 0.15))
    f.polygon(
        [
            (hx - 2, hy - 9),
            (hx + 4, hy - 9.5),
            (hx + 8.5, hy - 6),
            (hx + 9.5, hy + 1),
            (hx + 7, hy + 7),
            (hx - 3, hy + 8),
            (hx - 7, hy + 3),
            (hx - 11 + tip, hy - 1 + 0.8 * tip),
            (hx - 6, hy - 6),
        ],
        CLOTH,
        normal=(-0.3, -0.5, 1),
        bulge=0.9,
        group="cloth",
    )
    f.ellipse((hx + 3.5, hy + 0.5), (5.4, 7.2), CLOTH_IN, group="hood_in")
    draw_mask(f, head, t, flare(t))
    # the hood's brow over the mask's top
    f.polygon(
        [
            (hx - 2, hy - 9),
            (hx + 4, hy - 10),
            (hx + 9.5, hy - 6),
            (hx + 6, hy - 6.5),
            (hx + 1, hy - 7),
        ],
        CLOTH,
        normal=(-0.2, -0.8, 1),
        group="cloth",
    )
    return f
