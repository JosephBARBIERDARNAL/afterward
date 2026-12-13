"""W3 — Lean (from W2, Mantle).

The same smoke in a wind that always blows from the right, with no hood:
the mask sits straight on the smoke of the head.

The body is long and a little gaunt: a small head, narrow shoulders that
slope away, a long torso tapering to a narrow waist, long limbs thinning to
wrists and ankles and coming apart into smoke at the hands and feet. It is
one mass: every part is a soft capsule in a single distance field joined by
smooth unions, so the limbs grow out of the torso with no seam, and the form
is lit from a height field of the same parts, the far limbs only a little
darker. The smoke is a deep, near-black violet with a faint cool rim.

Bare, the figure slouches with its head bowed and is mostly dust: the grain
breaks its outline, long trails and a crowd of motes stream off its back,
and a haze drags round its feet. Masked, it stands upright and at ease,
smoother, but the dust still drifts off it and wisps peel away downwind;
small crimson threads, many of them, stream off its back edges, each
shedding embers that drift on and cool, with white sparks among them.
"""

from __future__ import annotations

import math

import numpy as np
from tinyworld.material import rgb

from tinyworld import Canvas, Material, Style

from .q_rig import cool, draw_mask
from .q_shedding import flare
from .space import space
from .w2_mantle import grain
from .w_driftash import smear, wind_noise

TITLE = "Lean"
FRAMES = 48
FPS = 20

_YY, _XX = np.mgrid[0 : space.height, 0 : space.width].astype(np.float64) + 0.5
TAU = math.tau

# The smoke: two steps of thin dust, then the body from near black to a
# dim violet light.
DUST = np.array([rgb(c) for c in ("#251c3e", "#1c1530")])
BODY = np.array(
    [
        rgb(c)
        for c in (
            "#050309",
            "#09060f",
            "#0e0918",
            "#140d22",
            "#1b122e",
            "#25183e",
            "#342356",
        )
    ]
)
RIM = "#6f5cae"
OUTLINE = "#040209"
MOTE = [rgb(c) for c in ("#4a3a78", "#382b5e", "#2a2048", "#1f1836")]

SPARK = [
    Material(["#ffffff"], emissive=True),
    Material(["#ffe2e8"], emissive=True),
    Material(["#f8b4c0"], emissive=True),
]

# Light from the upper left, toward the viewer.
LX, LY, LZ = -0.55, -0.6, 0.58


# -- the body as one field --------------------------------------------------------


def _segment(a, b, ra, rb):
    """Distance to a tapered segment's surface, and its height above the
    picture plane (a round section)."""
    ax, ay = a
    bx, by = b
    dx, dy = bx - ax, by - ay
    ll = dx * dx + dy * dy + 1e-9
    u = np.clip(
        ((space.geometry.xx - ax) * dx + (space.geometry.yy - ay) * dy) / ll, 0, 1
    )
    ox, oy = space.geometry.xx - (ax + u * dx), space.geometry.yy - (ay + u * dy)
    d = np.sqrt(ox * ox + oy * oy)
    r = ra + (rb - ra) * u
    return d - r, r


def _blob(c, rx, ry):
    q = np.sqrt(
        ((space.geometry.xx - c[0]) / rx) ** 2 + ((space.geometry.yy - c[1]) / ry) ** 2
    )
    r = min(rx, ry)
    return (q - 1) * r, np.full((space.height, space.width), r)


def smin(a, b, k):
    h = np.clip(0.5 + 0.5 * (b - a) / k, 0, 1)
    return b * (1 - h) + a * h - k * h * (1 - h)


def body_field(parts):
    """Parts (kind, args, z, far, blend) into one smooth distance field, and
    a light from a height field of the same parts. `z` lifts a part toward
    the viewer, `far` darkens it, `blend` is how softly it joins the rest."""
    sdf = None
    hs = []
    for kind, args, z, far, k in parts:
        d, r = _segment(*args) if kind == "seg" else _blob(*args)
        sdf = d if sdf is None else smin(sdf, d, k)
        inside = np.clip(-d / r, 0, 1)
        hgt = z + r * np.sqrt(1 - (1 - inside) ** 2) - np.clip(d, 0, None) * 1.2
        hs.append((hgt, far))
    if sdf is None:
        raise ValueError("A body needs at least one part")
    # a soft maximum of the heights, so the parts swell into each other
    stack = np.array([h for h, _ in hs])
    top = stack.max(axis=0)
    wts = np.exp((stack - top) / 0.9)
    wts /= wts.sum(axis=0)
    hf = top + 0.9 * np.log(np.exp((stack - top) / 0.9).sum(axis=0))
    farness = (wts * np.array([fa for _, fa in hs])[:, None, None]).sum(axis=0)
    gx = np.zeros_like(hf)
    gy = np.zeros_like(hf)
    gx[:, 1:-1] = (hf[:, 2:] - hf[:, :-2]) / 2
    gy[1:-1, :] = (hf[2:, :] - hf[:-2, :]) / 2
    nz = 1.0 / np.sqrt(gx * gx + gy * gy + 1)
    lam = (-gx * LX - gy * LY + LZ) * nz
    light = 0.02 + 1.05 * np.clip(lam, 0, 1) - 0.13 * farness
    dens = np.clip(0.5 - sdf / 2.4, 0, 1)
    return dens, light, sdf


def paint(f: Canvas, dens, light, sdf, thr=0.18, core=0.42, dither=0.05):
    """Thin dust and the lit body; dust caught in the narrow gaps close to
    the body (under an arm, between the legs) takes the body's dark."""
    vis = dens > thr
    dusty = vis & (dens <= core)
    body = dens > core
    col = np.zeros((space.height, space.width, 3))
    thin = np.where(dens > (thr + core) / 2, 1, 0)
    col[dusty] = DUST[thin[dusty]]
    near = dusty & (sdf < 1.6)
    col[near] = BODY[1]
    lv = np.clip(light + space.geometry.bayer * dither, 0, 0.999)
    idx = (lv * len(BODY)).astype(int)
    col[body] = BODY[idx[body]]
    f.paint(dusty, col, group="smoke", outline=False)
    f.paint(body, col, group="smoke", outline=True)
    f.rim_on[body] = True


def lean_parts(p):
    """The body's parts from a pose's joints."""
    seg = "seg"
    return [
        # far leg and arm, behind
        (seg, (p["fhip"], p["fknee"], 3.0, 2.2), -2.0, 1, 1.5),
        (seg, (p["fknee"], p["fankle"], 2.2, 1.0), -2.0, 1, 1.2),
        (seg, (p["fankle"], p["ftoe"], 1.1, 0.6), -2.0, 1, 1.0),
        (seg, (p["fsho"], p["felb"], 1.9, 1.5), -1.5, 1, 2.2),
        (seg, (p["felb"], p["fwri"], 1.5, 0.8), -1.5, 1, 1.0),
        (seg, (p["fwri"], p["fhand"], 0.9, 0.4), -1.5, 1, 0.8),
        # the trunk: a long chest tapering to the waist, the pelvis, a thin
        # neck, shoulders sloping away from it
        (seg, (p["chest"], p["waist"], 4.4, 2.6), 0.0, 0, 2.0),
        (seg, (p["waist"], p["pelvis"], 2.6, 3.5), 0.0, 0, 2.0),
        (seg, (p["neck"], p["chest"], 1.7, 2.6), 0.0, 0, 1.6),
        (seg, (p["neck"], p["nsho"], 1.5, 2.0), 0.0, 0, 1.8),
        (seg, (p["neck"], p["fsho"], 1.4, 1.8), -0.5, 0.3, 1.8),
        ("blob", (p["skull"], 4.6, 5.8), 0.5, 0, 1.4),
        # near leg and arm, in front
        (seg, (p["nhip"], p["nknee"], 3.1, 2.3), 1.0, 0, 1.8),
        (seg, (p["nknee"], p["nankle"], 2.3, 1.0), 1.0, 0, 1.2),
        (seg, (p["nankle"], p["ntoe"], 1.1, 0.6), 1.0, 0, 1.0),
        (seg, (p["nsho"], p["nelb"], 2.0, 1.6), 4.0, -0.5, 2.2),
        (seg, (p["nelb"], p["nwri"], 1.6, 0.8), 4.0, -0.5, 1.0),
        (seg, (p["nwri"], p["nhand"], 0.9, 0.4), 4.0, -0.5, 0.8),
    ]


def dissolve(dens, g, nb, points, radius):
    """The hands and feet come apart: near them the grain eats the smoke."""
    eat = np.zeros((space.height, space.width))
    for x, y in points:
        eat = np.maximum(
            eat,
            np.exp(
                -(
                    ((space.geometry.xx - x) ** 2 + (space.geometry.yy - y) ** 2)
                    / radius**2
                )
            ),
        )
    return dens * (1 - eat * np.clip(1.1 - g * (0.8 + 0.6 * nb), 0, 1))


def motes(f, t, spots):
    for x0, y0, rc, trips, ph, wob in spots:
        u = (t * trips + ph) % 1.0
        x = x0 - u * rc
        y = y0 - u * rc * 0.22 + 1.5 * math.sin(math.tau * (u * 2 + wob))
        k = min(3, int(u * 4))
        for j in range(3 if u < 0.6 else 2):
            xi, yi = int(math.floor(x + j)), int(math.floor(y + j * 0.22))
            if 0 <= xi < space.width and 0 <= yi < space.height and not f.alpha[yi, xi]:
                m = np.zeros((space.height, space.width), dtype=bool)
                m[yi, xi] = True
                col = np.zeros((space.height, space.width, 3))
                col[yi, xi] = MOTE[min(3, k + j)]
                f.paint(m, col, group="mote", outline=False, lines=False)


def mote_spots(seed, n, y0, y1, back, reach):
    rng = np.random.default_rng(seed)
    out = []
    for _ in range(n):
        y = y0 + rng.random() * (y1 - y0)
        x = back(y) + rng.random() * 6 - 2
        out.append(
            (
                x,
                y,
                reach[0] + rng.random() * (reach[1] - reach[0]),
                int(rng.integers(1, 3)),
                rng.random(),
                rng.random(),
            )
        )
    return out


# -- the bare form ----------------------------------------------------------------


def bare_pose(t):
    """Slouched: the head bowed forward below the shoulders' line, the back
    rounded, the arms hanging a little ahead."""
    s = math.sin(math.tau * t)
    br = 0.5 - 0.5 * math.cos(math.tau * 2 * t)
    return {
        "skull": (70 + 0.4 * s, 73 + br),
        "neck": (66.5, 78.5 + br),
        "nsho": (62, 82 + br),
        "fsho": (69, 81.5 + br),
        "chest": (64, 84 + br),
        "waist": (64, 95 + 0.5 * br),
        "pelvis": (64.5, 100),
        "nelb": (59.5 + 0.3 * s, 93 + br),
        "nwri": (60.5 + 0.5 * s, 103.5 + br),
        "nhand": (61.5 + 0.6 * s, 107 + br),
        "felb": (70.5 + 0.3 * s, 92.5 + br),
        "fwri": (72 + 0.5 * s, 102.5 + br),
        "fhand": (73 + 0.6 * s, 106 + br),
        "nhip": (62.5, 101),
        "nknee": (61.5, 113.5),
        "nankle": (61, 124.5),
        "ntoe": (65.5, 126.2),
        "fhip": (66.5, 101),
        "fknee": (68, 113),
        "fankle": (69, 124.5),
        "ftoe": (73.5, 126.2),
    }


BARE_MOTES = mote_spots(
    5,
    240,
    62,
    127,
    lambda y: 64 - 5 * (1 - abs(y - 92) / 40) + (4 if y < 80 else 0),
    (18, 70),
)


def frame_bare(t: float) -> Canvas:
    f = Canvas(
        size=space.size, style=Style(rim=RIM, rim_strength=0.35, outline=OUTLINE)
    )
    na, nb = wind_noise(t, slope=0.25)
    g = grain(t)
    p = bare_pose(t)
    dens, light, sdf = body_field(lean_parts(p))
    core = dens.copy()

    # packed dust: the grain breaks the outline, coarser on the trailing side
    behind = np.clip((64 - space.geometry.xx) / 10.0, 0, 1)
    dens = dens * (0.6 + 0.72 * g - 0.32 * behind * (1 - nb))
    dens = dissolve(dens, g, nb, [p["nhand"], p["fhand"], p["ntoe"], p["ftoe"]], 3.5)
    # inside, looser dust shows as darker pits
    hole = (core > 0.97) & (g * (0.6 + 0.8 * nb) < 0.4)
    light = np.where(hole, light - 0.3, light)
    edge = (sdf > -2) & (sdf < 0.5)
    light = np.where(edge, light + 0.08, light)
    # long thin trails dragged downwind
    tail = smear(core * (0.5 + 0.7 * g), 48, 0.25, 13.0)
    streak = np.clip((g - 0.42) * 3.0, 0, 1) * np.clip((na - 0.2) * 2.0, 0, 1)
    dens = np.maximum(dens, tail * streak * 0.95)
    # the bowed crown's dust blown back and up
    crown = np.clip(-_segment(p["skull"], p["skull"], 5, 5)[0] / 3, 0, 1)
    dens = np.maximum(
        dens, smear(crown, 28, 0.45, 9.0) * np.clip((g - 0.35) * 2.5, 0, 1) * 0.8
    )
    # the hands trail smoke
    for hx, hy in (p["nhand"], p["fhand"]):
        hand = np.exp(
            -(((space.geometry.xx - hx) ** 2 + (space.geometry.yy - hy) ** 2) / 4.0)
        )
        dens = np.maximum(
            dens, smear(hand, 20, 0.15, 6.0) * np.clip((g - 0.3) * 2.2, 0, 1) * 0.7
        )
    # a haze of dust round the feet, thicker behind
    hgt = 127.5 - space.geometry.yy
    haze = np.clip(1 - hgt / 7.0, 0, 1) * np.clip(
        1 - np.abs(space.geometry.xx - 64) / (22 + 14 * (space.geometry.xx < 64)), 0, 1
    )
    haze *= 0.35 + 0.75 * nb * g
    dens = np.maximum(dens, haze * 0.62)

    light = light + 0.12 * (na - 0.5) + 0.1 * (g - 0.5)
    paint(f, dens, light, sdf)
    motes(f, t, BARE_MOTES)
    return f


# -- the masked form --------------------------------------------------------------


def masked_pose(t):
    """Upright and at ease, facing right, the weight on the back leg."""
    s = math.sin(math.tau * t)
    br = 0.5 - 0.5 * math.cos(math.tau * 2 * t)
    return {
        "skull": (65.5, 65.5 + br),
        "neck": (65.5, 74 + br),
        "nsho": (61, 78 + br),
        "fsho": (69.5, 77.5 + br),
        "chest": (66, 80 + br),
        "waist": (65.5, 93 + 0.5 * br),
        "pelvis": (65.5, 98.5),
        "nelb": (59.5, 89.5 + br),
        "nwri": (58.5 + 0.3 * s, 100.5 + br),
        "nhand": (59 + 0.4 * s, 104 + br),
        "felb": (71, 89 + br),
        "fwri": (72.5 + 0.3 * s, 100 + br),
        "fhand": (73 + 0.4 * s, 103.5 + br),
        "nhip": (63.5, 99.5),
        "nknee": (62.5, 112.5),
        "nankle": (61, 124.5),
        "ntoe": (65.5, 126.2),
        "fhip": (67.5, 99.5),
        "fknee": (69.5, 112),
        "fankle": (71, 124.5),
        "ftoe": (75.5, 126.2),
    }


MASK_MOTES = mote_spots(
    9, 160, 64, 126, lambda y: 63 - 3 * (1 - abs(y - 90) / 40), (14, 50)
)


def back_edge(sdf, x, y):
    """The first pixel of the body's back edge left of (x, y), on its row."""
    yi, xi = int(y), int(x)
    while xi > 0 and sdf[yi, xi - 1] < -0.6:
        xi -= 1
    return (xi + 0.5, yi + 0.5)


def thread(f, root, t, length, ph, ang0, bend=0.0, amp=1.0, trips=1, embers=3):
    """A short crimson thread pulled off the smoke downwind, one pixel wide,
    bending with the wind: crimson where it leaves, a glow running down it
    now and then, cooling to violet and breaking into dots at its tip. It
    sheds embers as it goes, which drift on, rising, and cool."""
    grow = 0.82 + 0.18 * math.sin(math.tau * (t * 2 + ph))
    n = max(4, int(length * grow))
    pts = [root]
    for i in range(1, n):
        u = i / length
        ang = ang0 + bend * u + amp * u * math.sin(math.tau * (t * 2 - u * 1.4 + ph))
        ang += 0.12 * math.sin(math.tau * (t + ph * 0.7 - u * 0.5))
        x, y = pts[-1]
        pts.append((x + math.cos(ang), y - math.sin(ang)))
    # a pulse of heat running from the root to the tip once a loop
    hot = (t * trips + ph * 0.61) % 1.0
    seen = set()
    for i, (x, y) in enumerate(pts):
        u = i / n
        if u > 0.65 and (i + int(t * FRAMES)) % 2:
            continue
        age = 0.6 + u * 0.4
        d = abs(u - hot * 1.4)
        if d < 0.16:
            age -= 0.6 * (1 - d / 0.16)
        px = (math.floor(x), math.floor(y))
        if px in seen:
            continue
        seen.add(px)
        f.pixels([px], cool(age), group="thread", outline=False)
    # the embers it sheds
    for j in range(embers):
        u = (t * trips + ph + j / embers) % 1.0
        if u > 0.88:
            continue
        x0, y0 = pts[min(n - 1, int(n * (0.3 + 0.6 * ((j * 0.37 + ph) % 1.0))))]
        reach = 14 + 12 * ((j * 0.61 + ph * 1.3) % 1.0)
        x = x0 - u * reach
        y = y0 - u * reach * 0.25 + 1.2 * math.sin(math.tau * (u * 1.5 + j * 0.3 + ph))
        f.pixels([(x, y)], cool(0.35 + u * 0.7), group="ember", outline=False)


def sparks(f, t, roots):
    for k in range(10):
        rx, ry = roots[k % len(roots)]
        trips = 1 + k % 2
        u = (t * trips + k * 0.37) % 1.0
        x = rx - 3 - u * 46
        y = ry - u * 10 + 2.0 * math.sin(math.tau * (u * 2 + k * 0.3))
        m = SPARK[min(2, int(u * 3.2))]
        f.pixels([(x, y)], m, group="spark", outline=False)


def frame(t: float) -> Canvas:
    f = Canvas(
        size=space.size, style=Style(rim=RIM, rim_strength=0.35, outline=OUTLINE)
    )
    na, nb = wind_noise(t, slope=0.2)
    g = grain(t, slope=0.15)
    p = masked_pose(t)
    sk = p["skull"]
    head = (round(sk[0] - 1.5), round(sk[1] + 0.5))

    # threads off the far arm and leg, behind the body
    for root, ln, ph, ang in (
        ((p["felb"][0] - 1, p["felb"][1] + 1), 20, 0.55, 3.0),
        ((p["fwri"][0] - 1, p["fwri"][1] + 1), 22, 0.3, 3.2),
        ((p["fknee"][0] - 2, p["fknee"][1]), 18, 0.8, 3.0),
    ):
        thread(f, root, t, ln, ph, ang)
    sparks(
        f,
        t,
        [p["nsho"], p["nelb"], (p["waist"][0] - 3, p["waist"][1]), (sk[0] - 4, sk[1])],
    )

    dens, light, sdf = body_field(lean_parts(p))
    core = dens.copy()
    # smoother than bare, but its edges are still dust and it still comes
    # apart at the hands and feet
    behind = np.clip((64 - space.geometry.xx) / 8.0, 0, 1)
    dens = dens * (0.78 + 0.45 * g - 0.22 * behind * (1 - nb))
    dens = dissolve(dens, g, nb, [p["nhand"], p["fhand"], p["ntoe"], p["ftoe"]], 3.0)
    # wisps peeling off the back edges downwind
    tail = smear(core * (0.45 + 0.6 * g), 34, 0.22, 9.0)
    streak = np.clip((g - 0.44) * 3.0, 0, 1) * np.clip((na - 0.26) * 2.0, 0, 1)
    dens = np.maximum(dens, tail * streak * 0.9)
    for hx, hy in (p["nhand"], p["fhand"]):
        hand = np.exp(
            -(((space.geometry.xx - hx) ** 2 + (space.geometry.yy - hy) ** 2) / 3.0)
        )
        dens = np.maximum(
            dens, smear(hand, 16, 0.15, 5.0) * np.clip((g - 0.3) * 2.2, 0, 1) * 0.65
        )
    # dust off the crown, behind the mask
    crown = np.clip(
        -_segment((sk[0] - 1, sk[1] - 1), (sk[0] - 1, sk[1] - 1), 4.5, 4.5)[0] / 3, 0, 1
    )
    dens = np.maximum(
        dens, smear(crown, 20, 0.35, 7.0) * np.clip((g - 0.4) * 2.5, 0, 1) * 0.7
    )
    hgt = 127.5 - space.geometry.yy
    haze = np.clip(1 - hgt / 5.0, 0, 1) * np.clip(
        1 - np.abs(space.geometry.xx - 66) / (16 + 12 * (space.geometry.xx < 66)), 0, 1
    )
    haze *= 0.3 + 0.7 * nb * g
    dens = np.maximum(dens, haze * 0.55)
    light = light + 0.08 * (na - 0.5) + 0.06 * (g - 0.5)
    paint(f, dens, light, sdf, thr=0.2)
    motes(f, t, MASK_MOTES)

    # threads off the back edges, in front: (height, length, phase,
    # angle, bend), uneven so they never stack into a comb
    for (x, y), ln, ph, ang, bend in (
        ((sk[0], sk[1] - 3), 17, 0.2, 2.8, 0.5),
        ((sk[0], sk[1] + 2), 10, 0.7, 3.2, -0.3),
        ((p["neck"][0], p["neck"][1] + 3), 13, 0.45, 2.7, 0.6),
        ((p["nsho"][0] + 1, p["nsho"][1] + 1), 19, 0.4, 3.0, -0.6),
        ((p["chest"][0], p["chest"][1] + 6), 9, 0.95, 3.4, 0.4),
        ((p["nelb"][0] + 0.5, p["nelb"][1] - 1), 15, 0.9, 2.75, 0.3),
        ((p["waist"][0], p["waist"][1] - 1), 12, 0.35, 3.3, -0.5),
        ((p["nwri"][0] + 0.5, p["nwri"][1] - 1), 18, 0.05, 3.25, 0.7),
        ((p["nhand"][0] + 0.5, p["nhand"][1]), 11, 0.65, 3.55, -0.4),
        ((p["nhip"][0], p["nhip"][1] + 4), 14, 0.15, 2.9, 0.5),
        ((p["nknee"][0], p["nknee"][1] + 2), 10, 0.5, 3.2, -0.6),
        ((p["nankle"][0] + 0.5, p["nankle"][1] - 3), 8, 0.75, 2.8, 0.2),
    ):
        rx, ry = back_edge(sdf, x, y)
        # some leave right at the edge, some a little out in the dust
        rx -= int(ph * 11) % 3
        thread(f, (rx, ry), t, ln, ph, ang, bend, trips=1 + int(ph * 7) % 2)

    draw_mask(f, head, t, flare(t))
    return f
