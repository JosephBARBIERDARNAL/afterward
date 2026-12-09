"""W2 — Peak.

Driftash revised, in the same wind from the right. Bare, the hero is a soft,
faceless figure of dark purple smoke standing loosely, the weight on one
hip and the arms at its sides, inside a slow cloud of dust grains that circle
it (the far half behind it) and blow off downwind, thickest round the legs.
Masked, the smoke draws into a lean, plain body that sways a little, under a
deep dark grey hood whose long pointed tip streams downwind like a flag; the
mask sits back in the hood's shadow. Thin crimson trails peel off the hood's
tip, the shoulders and the body's back edge and run far off on the wind,
wavering and breaking into beads; a few white ash flakes ride with them.
"""

from __future__ import annotations

import math

import numpy as np
from tinyworld.material import rgb

from tinyworld import Canvas, Material, Style

from .q_rig import draw_mask
from .q_shedding import flare
from .space import space
from .w_driftash import RIM, paint_smoke, smear, soft_capsule, wind_noise

TITLE = "Peak"
FRAMES = 48
FPS = 20

_YY, _XX = np.mgrid[0 : space.height, 0 : space.width].astype(np.float64) + 0.5
TAU = math.tau

# Trails of light, from where they tear (hot pink) to a deep crimson.
GLOW = [
    Material(["#ffd8de"], emissive=True),
    Material(["#ff7d92"], emissive=True),
    Material(["#f0405c"], emissive=True),
    Material(["#d42646"], emissive=True),
    Material(["#a8183a"], emissive=True),
    Material(["#7c1232"], emissive=True),
]
ASH = [
    Material(["#ffffff"], emissive=True),
    Material(["#f6e4ea"], emissive=True),
    Material(["#d8b8c6"], emissive=True),
]

# The hood: deep dark grey, its lit edge a lighter grey so it reads on the
# room's navy.
HOOD = np.array(
    [rgb(c) for c in ("#141419", "#1c1c23", "#25252d", "#30303a", "#3c3c47")]
)
HOOD_EDGE = rgb("#6a6a7a")
HOOD_SHADOW = rgb("#08080c")

# Dust grains of the bare form: far ones dim, near ones catching the light.
GRAIN_FAR = [rgb(c) for c in ("#2c1f4c", "#38285e", "#45306e")]
GRAIN_NEAR = [rgb(c) for c in ("#5a3d8c", "#7452a8", "#9474c4")]


def _px(points, cols, f, group, emissive=False, outline=False):
    """Paint loose pixels (x, y) with their colours in one go."""
    m = np.zeros((space.height, space.width), dtype=bool)
    col = np.zeros((space.height, space.width, 3))
    for (x, y), c in zip(points, cols):
        xi, yi = int(math.floor(x)), int(math.floor(y))
        if 0 <= xi < space.width and 0 <= yi < space.height:
            m[yi, xi] = True
            col[yi, xi] = c
    if m.any():
        f.paint(m, col, group=group, emissive=emissive, lines=False, outline=outline)


def _glow(points_by_heat, f, group="trail"):
    for k, pts in enumerate(points_by_heat):
        if pts:
            f.pixels(pts, GLOW[k], group=group, outline=False, lines=False)


# -- the bare form ----------------------------------------------------------------


def _bare_parts(t):
    """The loose stance, facing right: the weight on the near (left) leg,
    its hip pushed out, the far knee eased forward, arms hanging."""
    sw = math.sin(math.tau * t)
    br = 0.6 * (1 - math.cos(math.tau * t * 2)) / 2
    lean = 0.8 * sw
    sh = 81 + br
    return lean, [
        # far leg, far arm
        ((66, 97), (69, 110), 4.4, 3.6, 0),
        ((69, 110), (68, 124), 3.6, 2.8, 0),
        ((68, 124), (72, 126), 2.4, 1.8, 0),
        ((68.5 + lean, sh), (71 + lean, sh + 11), 3.4, 2.8, 0),
        ((71 + lean, sh + 11), (70.5 + 0.6 * lean, sh + 21), 2.8, 2.4, 0),
        # pelvis, torso, neck
        ((59, 97), (66, 95), 5.2, 4.6, 1),
        ((62, 96), (64 + lean, sh + 2), 5.8, 7.0, 1),
        ((57.5 + lean, sh), (69.5 + lean, sh - 0.5), 4.2, 4.0, 1),
        ((64 + lean, sh - 2), (65 + lean, sh - 7), 3.4, 3.2, 1),
        # near leg (straight, carrying it), near arm
        ((59, 98), (58, 111), 4.6, 3.8, 2),
        ((58, 111), (59, 124), 3.8, 2.9, 2),
        ((58, 124), (63, 126), 2.5, 1.9, 2),
        ((57.5 + lean, sh + 0.5), (55.5 + lean, sh + 11), 3.4, 2.9, 2),
        ((55.5 + lean, sh + 11), (56.5 + 0.6 * lean, sh + 21), 2.9, 2.4, 2),
    ]


def frame_bare(t: float) -> Canvas:
    f = Canvas(
        size=space.size, style=Style(rim=RIM, rim_strength=0.45, outline="#07040e")
    )
    na, nb = wind_noise(t)
    lean, parts = _bare_parts(t)
    cx = 63.0
    rng = np.random.default_rng(23)

    # the grains: (height 0..1, extra reach, depth of the ellipse, turns a
    # loop, phase, blown off or circling, size)
    n = 330
    hgt = rng.random(n) ** 2.1
    reach = rng.random(n)
    ry = 1.0 + 2.5 * rng.random(n)
    turns = rng.choice([1, 1, 1, 2], n)
    phase = rng.random(n)
    blown = rng.random(n) < 0.38
    big = rng.random(n) < 0.18
    jit = rng.random(n)

    def grains(front):
        pts, cols = [], []
        for k in range(n):
            y0 = 126.0 - hgt[k] * 66.0
            if blown[k]:
                # let go of: carried off to the left, rising, dimming
                if front:
                    continue
                u = (t * turns[k] + phase[k]) % 1.0
                half = 8 + 6 * (y0 > 100)
                x = cx - half - u * (44 + 14 * reach[k])
                y = (
                    y0
                    - u * (6 + 10 * jit[k])
                    + 1.5 * math.sin(math.tau * (u * 2 + jit[k]))
                )
                if u > 0.9 and (k + int(t * FRAMES)) % 2:
                    continue
                c = GRAIN_FAR[2 if u < 0.35 else 1 if u < 0.7 else 0]
            else:
                a = math.tau * (t * turns[k] + phase[k])
                z = math.sin(a)
                if (z > 0) != front:
                    continue
                # wider at the hips and knees, the downwind side drawn out
                rx = 7.0 + 5.0 * (y0 > 104) + 12.0 * reach[k] ** 1.5
                ca = math.cos(a)
                x = cx + rx * ca * (1.5 if ca < 0 else 1.0)
                y = (
                    y0
                    + ry[k] * z
                    - 0.25 * rx * ca * 0.3
                    + 0.8 * math.sin(math.tau * (t * 2 + jit[k]))
                )
                ramp = GRAIN_NEAR if front else GRAIN_FAR
                c = ramp[min(2, int((0.5 + 0.5 * abs(z)) * 3 * (0.6 + 0.4 * jit[k])))]
            pts.append((x, y))
            cols.append(c)
            if big[k] and hgt[k] < 0.45:
                pts.append((x + 1, y))
                cols.append(c * 0.85)
        return pts, cols

    pts, cols = grains(front=False)
    _px(pts, cols, f, "dust_far")

    # the figure as a field of soft limbs
    dens = np.zeros((space.height, space.width))
    for a, b, ra, rb, _depth in parts:
        d, _, _, _ = soft_capsule(a, b, ra, rb)
        dens = np.maximum(dens, np.clip(d * 2.0, 0, 1))
    hx, hy = 65.5 + lean, 69.5 + 0.3 * math.sin(math.tau * t * 2)
    hd = np.sqrt(
        ((space.geometry.xx - hx) / 6.2) ** 2 + ((space.geometry.yy - hy) / 7.0) ** 2
    )
    dens = np.maximum(dens, np.clip((1 - hd) * 2.4, 0, 1))
    # the smoke never quite holds: it breaks up a little everywhere, more
    # toward its back edge, and a short haze drags off downwind
    back = np.clip((cx + 2 - space.geometry.xx) / 10.0, 0, 1)
    dens = dens * (0.82 + 0.3 * nb - 0.25 * back * (1 - na))
    tail = smear(dens, 16, 0.25, 5.0)
    streak = np.clip((na - 0.4) * 2.4, 0, 1) * (0.4 + 0.7 * nb)
    dens = np.maximum(dens, tail * streak * 0.9)
    # a haze of dust about the shins
    shin = np.clip(1 - np.abs(space.geometry.yy - 120) / 8.0, 0, 1) * np.clip(
        1 - np.abs(space.geometry.xx - cx + 3) / 15.0, 0, 1
    )
    dens = np.maximum(dens, shin * (0.15 + 0.3 * nb) * (na > 0.45))

    gx = np.zeros_like(dens)
    gy = np.zeros_like(dens)
    gx[:, 1:-1] = dens[:, 2:] - dens[:, :-2]
    gy[1:-1, :] = dens[2:, :] - dens[:-2, :]
    light = 0.4 + 1.3 * np.clip(0.5 * (gx + gy), -1, 1) + 0.2 * (na - 0.5)
    light += 0.18 * np.clip((space.geometry.xx - cx) / 7.0, -1, 1) - 0.12 * np.clip(
        (space.geometry.yy - 80) / 45.0, 0, 1
    )
    paint_smoke(f, dens, light, thr=0.18, core=0.44, dither=0.08)

    pts, cols = grains(front=True)
    _px(pts, cols, f, "dust_near")
    return f


# -- the masked form --------------------------------------------------------------


def _body_parts(t):
    """The lean body at ease, facing right: (a, b, radius at a, at b, depth)."""
    sw = math.sin(math.tau * t)
    br = round((1 - math.cos(math.tau * t * 2)) / 2)
    lean = 0.6 * sw
    sh = 81 + br
    return (
        lean,
        br,
        [
            ((66, 98), (68, 110), 3.2, 2.6, 0),
            ((68, 110), (68, 124), 2.6, 1.9, 0),
            ((68, 124), (72, 126), 1.7, 1.2, 0),
            ((70 + lean, sh), (73 + lean, sh + 11), 2.4, 2.0, 0),
            ((73 + lean, sh + 11), (73 + 0.5 * lean, sh + 20), 2.0, 1.4, 0),
            ((60, 98), (66, 97), 3.6, 3.3, 1),
            ((63, 97), (64 + lean, sh + 3), 3.4, 5.2, 1),
            ((58 + lean, sh), (70 + lean, sh - 0.5), 2.9, 2.8, 1),
            ((64.5 + lean, sh - 2), (65 + lean, sh - 7), 2.0, 2.0, 1),
            ((60, 99), (59, 111), 3.4, 2.7, 2),
            ((59, 111), (60, 124), 2.7, 1.9, 2),
            ((59, 124), (64, 126), 1.7, 1.2, 2),
            ((57.5 + lean, sh + 0.5), (54.5 + lean, sh + 11), 2.5, 2.0, 2),
            ((54.5 + lean, sh + 11), (55 + 0.5 * lean, sh + 20), 2.0, 1.4, 2),
        ],
    )


def _tip(t, head):
    """The hood's pointed tip: a chain from the crown back and away
    downwind, a wave running down it like a flag's."""
    hx, hy = head
    pts = [(hx - 1.5, hy - 8.5)]
    n = 16
    length = 30.0
    for i in range(1, n + 1):
        u = i / n
        # up and back off the crown, bending over into the wind
        ang = (
            math.radians(140)
            + 0.85 * u**0.7
            + 0.55 * u * math.sin(math.tau * (t * 2 - u * 1.3))
        )
        ang += 0.18 * u * math.sin(math.tau * (t - u * 0.6 + 0.2))
        x, y = pts[-1]
        step = length / n
        pts.append(
            (x + step * math.cos(ang), y - step * math.sin(ang) + 0.18 * step * u)
        )
    return pts


def _hood(f, t, head, lean, in_front):
    """The hood behind the mask (`in_front` False: its inside and its tip)
    or the cowl's rim over it."""
    hx, hy = head
    cowl = ((space.geometry.xx - hx - 0.6) / 8.0) ** 2 + (
        (space.geometry.yy - hy + 1.0) / 9.0
    ) ** 2 <= 1
    # it falls onto the shoulders in a short cape
    drape = space.geometry.capsule(
        (hx - 5 + 0.3 * lean, hy + 8), (hx + 2, hy + 9), 4.6, 4.2
    ).mask
    drape &= space.geometry.yy < hy + 12.5 + 1.0 * np.sin(
        space.geometry.xx * 0.9 + math.tau * t
    )
    opening = ((space.geometry.xx - hx - 5.0) / 5.6) ** 2 + (
        (space.geometry.yy - hy - 0.5) / 7.6
    ) ** 2 <= 1
    if not in_front:
        tip = np.zeros((space.height, space.width), dtype=bool)
        shade = np.zeros((space.height, space.width))
        pts = _tip(t, head)
        n = len(pts) - 1
        for i in range(n):
            u = i / n
            r0 = 3.8 * (1 - u) ** 1.2 + 0.5
            r1 = 3.8 * (1 - (i + 1) / n) ** 1.2 + 0.5
            m = space.geometry.capsule(pts[i], pts[i + 1], r0, r1).mask & ~tip
            # a fold catching the light where the wave lifts it
            fold = math.cos(math.tau * (t * 2 - u * 1.2))
            shade[m] = 0.45 + 0.35 * fold
            tip |= m
        back = (cowl | drape | tip) & ~opening
        across = (space.geometry.yy - (hy - 4)) / 14.0
        sh = np.where(
            tip & ~cowl,
            shade,
            0.55 - 0.45 * across - 0.15 * (space.geometry.xx < hx - 4),
        )
        sh = sh - 0.25 * (drape & ~cowl) * ((space.geometry.xx - hx) < -2)
        sh = sh + space.geometry.bayer * 0.12
        idx = np.clip((sh * len(HOOD)).astype(int), 0, len(HOOD) - 1)
        col = HOOD[idx]
        # the lit rim along its top and its leading edge
        out = ~(cowl | drape | tip)
        edge = back & (np.roll(out, 1, 0) | np.roll(out, -1, 1))
        col[edge] = HOOD_EDGE * 0.8 + col[edge] * 0.2
        f.paint(back, col, group="hood")
        # the dark inside, which the mask sits in
        inside = opening & (cowl | drape)
        f.paint(
            inside,
            np.broadcast_to(HOOD_SHADOW, (space.height, space.width, 3)).copy(),
            group="hood",
            outline=False,
        )
        return
    # the cowl's front rim, a little narrower than the opening, drawn over
    # the mask's edges so it sits deep
    lip = opening & ~(
        ((space.geometry.xx - hx - 5.0) / 5.4) ** 2
        + ((space.geometry.yy - hy - 0.2) / 7.4) ** 2
        <= 1
    )
    lip &= cowl & (space.geometry.xx < hx + 9)
    lip &= (space.geometry.yy < hy - 3) | (space.geometry.xx < hx + 2)
    col = np.broadcast_to(HOOD[2], (space.height, space.width, 3)).copy()
    top = lip & (space.geometry.yy < hy - 4)
    col[top] = HOOD[3]
    col[lip & np.roll(~(cowl | drape), 1, 0)] = HOOD_EDGE
    f.paint(lip, col, group="hood", outline=False)


def _trail(root, t, length, phase, amp, rise, start, bead_at, hot=0):
    """A thin trail of light off `root`, blown left, a wave running down
    it; past `bead_at` it breaks into beads that drift on with the wind.
    Returns its pixels sorted by heat."""
    out = [[] for _ in GLOW]
    prev = None

    def at(i):
        s = i / length
        y = (
            root[1]
            - rise * i
            + amp * s * math.sin(math.tau * (t * 2 - s * 1.6 + phase))
        )
        y += 0.35 * amp * s * s * math.sin(math.tau * (t - s * 0.8 + phase * 1.7))
        return root[0] - i, y

    solid = int(length * bead_at)
    for i in range(solid):
        x, y = at(i)
        s = i / length
        k = min(5, hot + int(start + s * 4.2)) - (i < 2)
        yi = math.floor(y)
        if prev is not None:
            for yy in range(min(prev, yi) + 1, max(prev, yi)):
                out[k].append((x + 0.5, yy + 0.5))
        out[k].append((x, y))
        prev = yi
    # the beads: a row of them riding down the rest of the trail, one
    # spacing of travel a loop... times three, so they keep moving
    gap = 4
    span = length - solid
    for j in range(span // gap + 1):
        p = (j * gap + t * gap * 3 + phase * 7) % span
        i = solid + p
        x, y = at(i)
        s = i / length
        k = min(5, hot + int(start + s * 4.2) + 1)
        out[k].append((math.floor(x) + 0.5, y))
    return out


def _trails(t, specs, bead_at):
    """Several trails' pixels, merged by heat."""
    merged = [[] for _ in GLOW]
    for root, ln, ph, amp, rise, start in specs:
        for k, pts in enumerate(_trail(root, t, ln, ph, amp, rise, start, bead_at)):
            merged[k] += pts
    return merged


def frame(t: float) -> Canvas:
    f = Canvas(
        size=space.size, style=Style(rim=RIM, rim_strength=0.5, outline="#07040e")
    )
    na, nb = wind_noise(t)
    lean, br, parts = _body_parts(t)
    head = (int(round(65 + lean)), 69 + br)
    hx, hy = head

    # the hood's inside and its tip, behind everything
    _hood(f, t, head, lean, in_front=False)

    sh = 81 + br
    # the trails peeling off the body's back edge, rooted just inside it
    _glow(
        _trails(
            t,
            [
                ((57 + lean, sh + 9), 50, 0.27, 4.5, 0.10, 1.2),
                ((57.5 + lean, sh + 17), 34, 0.63, 3.5, 0.22, 1.5),
                ((60, 103), 46, 0.11, 4.5, 0.16, 1.4),
                ((60, 112), 30, 0.45, 3.0, 0.26, 1.7),
                ((60, 120), 22, 0.79, 2.5, 0.20, 1.9),
            ],
            0.58,
        ),
        f,
    )

    # the body: soft limbs, the nearest owning a pixel, lit plainly
    dens = np.zeros((space.height, space.width))
    shade = np.zeros((space.height, space.width))
    owner = np.full((space.height, space.width), -1)
    rank = np.full((space.height, space.width), -1)
    for limb, (a, b, ra, rb, depth) in sorted(enumerate(parts), key=lambda p: p[1][4]):
        d, u, v, ang = soft_capsule(a, b, ra, rb)
        d = np.clip(d * 2.0, 0, 1)
        on = d > 0.35
        lit = 0.42 * np.sqrt(1 - v * v) - 0.35 * v * math.sin(ang) * np.sign(
            math.cos(ang) + 1e-9
        )
        lit = lit + (depth - 1) * 0.14 - 0.08 * (depth == 0)
        shade = np.where(on, lit, shade)
        owner = np.where(on, limb // 3, owner)
        rank = np.where(on, depth, rank)
        dens = np.maximum(dens, d)
    seam = np.zeros((space.height, space.width), dtype=bool)
    for dx, dy in ((1, 0), (-1, 0), (0, 1), (0, -1)):
        no = np.roll(owner, (-dy, -dx), (0, 1))
        nr = np.roll(rank, (-dy, -dx), (0, 1))
        seam |= (owner >= 0) & (no >= 0) & (no != owner) & (nr > rank)
    shade = np.where(seam, -0.6, shade)
    # still smoke: the back edge thins a touch where the wind takes it
    back = np.clip((61 - space.geometry.xx) / 6.0, 0, 1)
    dens = dens * (1 - 0.3 * back * np.clip((0.55 - nb) * 3, 0, 1))
    light = 0.2 + shade + 0.1 * np.clip((space.geometry.xx - 64) / 6.0, -1, 1)
    paint_smoke(f, dens * (space.geometry.yy > hy + 4), light, core=0.4, dither=0.05)

    # off the shoulders, out from under the hood's cape
    _glow(
        _trails(
            t,
            [
                ((hx - 6, hy + 9), 56, 0.52, 5.0, 0.16, 1.0),
                ((hx - 5, hy + 12), 44, 0.86, 4.0, 0.04, 1.2),
            ],
            0.58,
        ),
        f,
    )
    _hood_over(f, t, head, lean)
    draw_mask(f, head, t, flare(t))
    _hood(f, t, head, lean, in_front=True)

    # off the hood's tip, carrying on its wave
    tip = _tip(t, head)
    _glow(
        _trails(
            t,
            [
                ((tip[i][0], tip[i][1] + (k % 2)), ln, ph, amp, rise, start)
                for k, (i, ln, ph, amp, rise, start) in enumerate(
                    [
                        (16, 46, 0.00, 4.0, 0.10, 1.0),
                        (14, 38, 0.37, 3.5, 0.02, 1.2),
                        (12, 50, 0.71, 5.0, -0.06, 1.3),
                        (9, 32, 0.18, 3.0, 0.14, 1.5),
                    ]
                )
            ],
            0.62,
        ),
        f,
    )

    # a few white ash flakes on the wind
    for k in range(6):
        u = (t * (1 + k % 2) + k / 6) % 1.0
        x = 70 - u * 62 + 2 * math.sin(math.tau * (u * 2 + k * 0.3))
        y = 64 + k * 10 - u * 14 + 1.5 * math.sin(math.tau * (u * 3 + k * 0.17))
        m = ASH[0 if u < 0.3 else 1 if u < 0.65 else 2]
        pts = [(x, y)]
        if math.sin(math.tau * (t * 4 + k * 0.37)) > 0.3:
            pts.append((x + 1, y - 1))
        f.pixels(pts, m, group="ash", outline=False, lines=False)
    return f


def _hood_over(f, t, head, lean):
    """The hood's cape over the shoulders, drawn after the body."""
    hx, hy = head
    drape = space.geometry.capsule(
        (hx - 5 + 0.3 * lean, hy + 8), (hx + 2, hy + 9), 4.6, 4.2
    ).mask
    drape &= space.geometry.yy < hy + 12.5 + 1.0 * np.sin(
        space.geometry.xx * 0.9 + math.tau * t
    )
    drape &= space.geometry.yy > hy + 4
    across = (space.geometry.xx - hx) / 10.0
    sh = (
        0.5
        + 0.25 * across
        - 0.25 * ((space.geometry.yy - hy - 8) / 7.0)
        + space.geometry.bayer * 0.12
    )
    idx = np.clip((sh * len(HOOD)).astype(int), 0, len(HOOD) - 1)
    col = HOOD[idx]
    out = ~drape
    edge = drape & np.roll(out, -1, 1)
    col[edge] = HOOD_EDGE * 0.8 + col[edge] * 0.2
    f.paint(drape, col, group="hood")
