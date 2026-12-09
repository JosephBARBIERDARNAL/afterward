"""W — Driftash.

The hero as smoke in a slow wind that always blows from the right. Bare, it
is a lean upright smear of dark purple ash: a vertical current, dense along
its leading (right) edge and shredding at the trailing one into long bands
of dust that stream away to the left; a knot near the top stands for a head
and keeps unravelling into the wind, and the base drags along the ground.
Masked, the same currents coil into a poised fighter: head, torso and limbs
of smoke bands spiralling along each limb, hands and feet fraying into the
wind. Crimson threads orbit the body (their far halves behind it) or peel
off it and trail away, and white ash flakes ride the current round it.

The smoke is a density field rather than shapes: a soft body, smeared
downwind and cut by two tiling noises that the wind carries one whole
period a loop, thresholded and lit into crisp bands.
"""

from __future__ import annotations

import math

import numpy as np
from tinyworld.material import rgb

from tinyworld import Canvas, Material, Style

from .q_rig import draw_mask
from .q_shedding import flare
from .space import space

TITLE = "Driftash"
FRAMES = 48
FPS = 20

_YY, _XX = np.mgrid[0 : space.height, 0 : space.width].astype(np.float64) + 0.5

# The smoke's ramp, deep violet to a lilac light; the first two steps are
# the thin dust, the rest the body.
RAMP = np.array(
    [
        rgb(c)
        for c in (
            "#2a1e4a",
            "#3a2a60",
            "#1a1030",
            "#24163f",
            "#301d52",
            "#3e2668",
            "#4f3080",
            "#643d9a",
            "#7d52b6",
        )
    ]
)
RIM = "#b08cf0"

# Threads of light, white-hot to deep crimson.
HEAT = [
    Material(["#ffffff"], emissive=True),
    Material(["#ffe0e6"], emissive=True),
    Material(["#ff9aac"], emissive=True),
    Material(["#f0506a"], emissive=True),
    Material(["#c42444"], emissive=True),
    Material(["#8e1636"], emissive=True),
]
ASH = [
    Material(["#ffffff"], emissive=True),
    Material(["#fff0f2"], emissive=True),
    Material(["#f4c8d0"], emissive=True),
    Material(["#c8a0b8"], emissive=True),
]
MOTE = [
    Material(["#5a4884"], rim=False, ambient=1.0, dither=0),
    Material(["#3a2c5a"], rim=False, ambient=1.0, dither=0),
]


# -- noise that loops -------------------------------------------------------------


def _lattice(seed, gx, gy):
    return np.random.default_rng(seed).random((gy, gx))


def _sample(lat, u, v):
    """Smooth value noise on a wrapping lattice, at lattice coordinates."""
    gy, gx = lat.shape
    x0 = np.floor(u).astype(int)
    y0 = np.floor(v).astype(int)
    fx = u - x0
    fy = v - y0
    fx = fx * fx * (3 - 2 * fx)
    fy = fy * fy * (3 - 2 * fy)
    x0 %= gx
    y0 %= gy
    x1 = (x0 + 1) % gx
    y1 = (y0 + 1) % gy
    a = lat[y0, x0] * (1 - fx) + lat[y0, x1] * fx
    b = lat[y1, x0] * (1 - fx) + lat[y1, x1] * fx
    return a * (1 - fy) + b * fy


# Broad bands (8 cells of 7 px across, rows of 3 px) and a fine shred (12 of
# 3 px, rows of 2): each blown one whole period a loop, so the loop closes.
BANDS = _lattice(7, 8, 20)
SHRED = _lattice(11, 12, 30)


def wind_noise(t, slope=0.3, x0=64.0):
    """Streaks blown leftward, their rows sloping up toward the left."""
    v_off = space.geometry.yy + slope * (x0 - space.geometry.xx)
    a = _sample(BANDS, (space.geometry.xx + 72 * t) / 9.0, v_off / 2.5)
    b = _sample(SHRED, (space.geometry.xx + 36 * t * 2) / 3.0, v_off / 2.0 + 0.5)
    return a, b


def smear(body, length, slope, decay):
    """The body dragged downwind: each pixel takes the densest body a few
    pixels upwind (right, and a little down), fading with the distance."""
    out = np.zeros_like(body)
    for s in range(1, length + 1):
        dy = int(round(slope * s))
        sh = np.zeros_like(body)
        # sh[y, x] = body[y + dy, x + s]
        ys_src = slice(max(0, dy), space.height + min(0, dy))
        ys_dst = slice(max(0, -dy), space.height + min(0, -dy))
        sh[ys_dst, : space.width - s] = body[ys_src, s:]
        out = np.maximum(out, sh * math.exp(-s / decay))
    return out


def soft_capsule(a, b, ra, rb):
    """Density 1 inside a tapered capsule falling to 0 at its edge, with the
    position along it (u, 0..1) and across it (v, -1..1, + to its right)."""
    ax, ay = a
    bx, by = b
    dx, dy = bx - ax, by - ay
    ll = dx * dx + dy * dy + 1e-9
    u = np.clip(
        ((space.geometry.xx - ax) * dx + (space.geometry.yy - ay) * dy) / ll, 0, 1
    )
    px, py = ax + u * dx, ay + u * dy
    r = ra + (rb - ra) * u
    ox, oy = space.geometry.xx - px, space.geometry.yy - py
    d = np.sqrt(ox * ox + oy * oy)
    ln = math.sqrt(ll)
    side = np.sign(ox * (-dy / ln) + oy * (dx / ln))
    v = np.clip(d / r, 0, 1) * side
    dens = np.clip(1 - d / r, 0, 1)
    return dens, u, v, math.atan2(dy, dx)


# -- painting the field -----------------------------------------------------------


def paint_smoke(f: Canvas, dens, light, thr=0.16, core=0.42, dither=0.06):
    """Threshold the density into thin dust and a lit body and paint it."""
    vis = dens > thr
    dusty = vis & (dens <= core)
    body = dens > core
    col = np.zeros((space.height, space.width, 3))
    thin = np.where(dens > (thr + core) / 2, 1, 0)
    col[dusty] = RAMP[thin[dusty]]
    lv = np.clip(light + space.geometry.bayer * dither, 0, 0.999)
    idx = 2 + (lv * (len(RAMP) - 2)).astype(int)
    col[body] = RAMP[idx[body]]
    f.paint(dusty, col, group="smoke", outline=False)
    f.paint(body, col, group="smoke", outline=True)
    f.rim_on[body] = True
    return body


def gradient_light(dens):
    """Light from the upper left, by which way the density falls off."""
    gx = np.zeros_like(dens)
    gy = np.zeros_like(dens)
    gx[:, 1:-1] = dens[:, 2:] - dens[:, :-2]
    gy[1:-1, :] = dens[2:, :] - dens[:-2, :]
    # the light comes from where the smoke thins toward the upper left
    return np.clip(0.5 * (gx + gy), -1, 1)


# -- the bare form ----------------------------------------------------------------


def frame_bare(t: float) -> Canvas:
    f = Canvas(
        size=space.size, style=Style(rim=RIM, rim_strength=0.45, outline="#07040e")
    )
    na, nb = wind_noise(t)
    sway = math.sin(math.tau * t)
    sway2 = math.sin(math.tau * (2 * t + 0.3))

    # the column: a centre leaning a little into the wind toward the top,
    # a leading edge (right) kept tight, the trailing side soft and long
    h = np.clip((127.5 - space.geometry.yy) / 68.0, 0, 1.2)
    centre = 61 + 5 * h + 1.0 * sway * h + 0.6 * sway2 * h * h
    # widths: a dragging base, a narrow waist, shoulders, a thin neck
    width = (
        7.5
        + 4.0 * np.exp(-(((h - 0.04) / 0.1) ** 2))
        - 1.5 * np.exp(-(((h - 0.42) / 0.12) ** 2))
        + 3.0 * np.exp(-(((h - 0.68) / 0.1) ** 2))
        - 3.5 * np.exp(-(((h - 0.84) / 0.04) ** 2))
    )
    dx = space.geometry.xx - centre
    # the leading edge bulges and dents as the current runs up it
    edge = (
        width
        + 3.0 * (nb - 0.5)
        + 1.5 * np.sin(math.tau * (space.geometry.yy / 17.0 + 2 * t))
    )
    lead = np.clip((edge - dx) / 2.0, 0, 1)
    trail = np.clip((width + dx) / (width * 1.4), 0, 1)
    body = lead * trail * (h < 0.88) * (h > -0.01)
    # the knot of a head, pulled apart toward the back
    hx = 69 + 1.2 * sway + 0.5 * sway2
    hy = 66.5 + 0.8 * math.sin(math.tau * (2 * t))
    hd = np.sqrt(
        ((space.geometry.xx - hx) / 6.5) ** 2 + ((space.geometry.yy - hy) / 6.5) ** 2
    )
    knot = np.clip((1 - hd) * 2.2, 0, 1) * (0.8 + 0.5 * nb)
    body = np.maximum(body, knot)
    # the core breaks up a little everywhere
    body = body * (0.75 + 0.5 * na)
    # most of it streams away to the left: long, sloping up
    tail = smear(body, 44, 0.3, 15.0)
    streak = np.clip((na - 0.28) * 2.4, 0, 1) * (0.5 + 0.8 * nb)
    dens = np.maximum(body * (0.7 + 0.45 * nb), tail * streak * 1.25)
    # the knot unravels up and back, faster than the rest
    dens = np.maximum(
        dens, smear(knot, 30, 0.55, 10.0) * np.clip((nb - 0.3) * 2.5, 0, 1)
    )
    # dust dragged along the ground behind it
    ground = np.clip(1 - (127.5 - space.geometry.yy) / 4.0, 0, 1) * np.clip(
        1 - (centre - space.geometry.xx) / 30.0, 0, 1
    )
    ground *= (space.geometry.xx < centre + 4) * (0.3 + 0.8 * nb)
    dens = np.maximum(dens, ground * 0.6)
    light = (
        0.45
        + 1.6 * gradient_light(dens)
        + 0.25 * (na - 0.5)
        + 0.25 * np.clip(dx / 8, -1, 1)
    )
    paint_smoke(f, dens, light)
    # a few motes of ash riding off on the wind, unlit
    for k in range(7):
        u = (t * (1 + k % 2) + k / 7) % 1.0
        x = 66 - u * 50 + 2 * math.sin(math.tau * (u * 2 + k * 0.3))
        y = 70 + k * 7 - u * 14 + 1.5 * math.sin(math.tau * (u + k * 0.17))
        f.pixels([(x, y)], MOTE[0 if u < 0.5 else 1], outline=False, lines=False)
    return f


# -- the masked form --------------------------------------------------------------


def limbs(t):
    """The poised stance, facing right: (a, b, radius at a, at b, depth,
    band twist, fray at the end)."""
    br = round((1 - math.cos(math.tau * t * 2)) / 2)
    sw = math.sin(math.tau * t)
    sy = 81 + br
    return (
        br,
        sy,
        [
            # far leg (forward), far arm (guard up front): behind the torso
            ((67, 99), (72, 110), 3.5, 2.8, 0, 1.0, 0.0),
            ((72, 110), (74, 123), 2.7, 2.0, 0, 1.0, 0.0),
            ((73, 124), (79, 125), 1.7, 1.2, 0, 0.0, 0.8),
            ((72, sy), (79, sy + 7), 2.6, 2.1, 0, 1.4, 0.0),
            ((79, sy + 7), (85 + 0.4 * sw, sy + 3), 2.1, 1.8, 0, 1.4, 0.0),
            ((85 + 0.4 * sw, sy + 3), (89 + 0.4 * sw, sy + 2), 1.9, 1.1, 0, 0.0, 1.0),
            # torso and neck
            ((65, 101), (66, sy + 5), 3.8, 5.4, 1, 1.6, 0.0),
            ((61, sy), (73, sy - 1), 3.1, 3.0, 1, 0.6, 0.0),
            ((67, sy - 1), (68, sy - 7), 2.1, 2.2, 1, 0.5, 0.0),
            # near leg (back, braced), near arm (low, back): in front
            ((62, 100), (58, 111), 3.7, 3.0, 2, -1.0, 0.0),
            ((58, 111), (56, 123), 2.9, 2.0, 2, -1.0, 0.0),
            ((55, 124), (61, 125), 1.7, 1.2, 2, 0.0, 0.8),
            ((60, sy + 1), (54 + 0.3 * sw, sy + 9), 2.7, 2.2, 2, -1.4, 0.0),
            ((54 + 0.3 * sw, sy + 9), (49, sy + 14), 2.2, 1.8, 2, -1.4, 0.0),
            ((49, sy + 14), (45, sy + 16), 1.9, 1.1, 2, 0.0, 1.0),
        ],
    )


def orbit(f, centre, rx, ry, tilt, t, turns, phase, front, length=0.45, start=1):
    """An arc of thread sliding round the body on a tilted ellipse: only the
    half nearer the viewer (`front`) or the far one."""
    n = 40
    spin = (t * turns + phase) % 1.0
    for i in range(int(n * length)):
        a = (spin + i / n) * math.tau
        z = math.sin(a)
        if (z > 0) != front:
            continue
        x = rx * math.cos(a)
        y = ry * math.sin(a)
        cx = centre[0] + x * math.cos(tilt) - y * math.sin(tilt)
        cy = centre[1] + x * math.sin(tilt) + y * math.cos(tilt)
        s = i / (n * length)
        heat = HEAT[min(5, start + int((1 - s) * 4.5))]
        f.pixels(
            [(math.floor(cx) + 0.5, math.floor(cy) + 0.5)],
            heat,
            group="thread",
            outline=False,
        )


def thread(f, root, t, length, phase, amp, rise, start=0):
    """A thread peeled off the body and streaming away downwind, a wave
    running down it, cooling and breaking into beads."""
    for i in range(int(length)):
        s = i / length
        x = root[0] - i
        y = (
            root[1]
            - rise * i
            + amp * s * math.sin(math.tau * (t * 2 - s * 1.5 + phase))
        )
        y += 0.4 * amp * s * s * math.sin(math.tau * (t - s * 0.7 + phase * 1.7))
        if s > 0.75 and (i + int(t * FRAMES)) % 3:
            continue
        heat = HEAT[min(5, start + int(s * 5.5))]
        f.pixels([(x, y)], heat, group="thread", outline=False)
        # a ribbon: two pixels wide where it faces us, one where it turns
        if s < 0.6 and math.sin(math.tau * (t * 2 - s * 2.5 + phase)) > -0.2:
            f.pixels(
                [(x, y + 1)],
                HEAT[min(5, start + 1 + int(s * 6))],
                group="thread",
                outline=False,
            )


def flakes(f, t, centre, front):
    """White ash flakes on the current: some circling the body, some let go
    and carried off to the left. Petals of two pixels where they turn."""
    for k in range(9):
        if k < 5:
            a = math.tau * (t * (1 if k % 2 else 2) + k / 5)
            z = math.sin(a)
            if (z > 0) != front:
                continue
            rx, ry = 15 + 2 * (k % 3), 4 + k % 2
            cy = centre[1] - 18 + k * 9
            x = centre[0] + rx * math.cos(a)
            y = cy + ry * math.sin(a) - 0.4 * rx * math.cos(a) * 0.3
            m = ASH[0 if z > 0.3 else 1 if z > -0.2 else 2]
        else:
            if front:
                continue
            u = (t * (1 + k % 2) + k * 0.27) % 1.0
            x = centre[0] - 2 - u * 46 + 2 * math.sin(math.tau * (u * 2 + k * 0.3))
            y = (
                centre[1]
                - 14
                + (k - 5) * 11
                - u * 12
                + 1.2 * math.sin(math.tau * (u * 3 + k))
            )
            m = ASH[min(3, int(u * 4))]
        pts = [(x, y)]
        if math.sin(math.tau * (t * 4 + k * 0.37)) > 0.2:
            pts.append((x + 1, y - 1))
        f.pixels(pts, m, group="ash", outline=False)


def frame(t: float) -> Canvas:
    f = Canvas(
        size=space.size, style=Style(rim=RIM, rim_strength=0.5, outline="#07040e")
    )
    na, nb = wind_noise(t)
    br, sy, parts = limbs(t)
    head = (68, 70 + br)
    centre = (66, 92 + br)

    # the threads and flakes behind the body
    for c, rx, ry, tilt, turns, ph in ORBITS:
        orbit(f, (c[0], c[1] + br), rx, ry, tilt, t, turns, ph, front=False)
    flakes(f, t, centre, front=False)
    thread(f, (60, sy - 2), t, 40, 0.1, 4.0, 0.22)
    thread(f, (63, head[1] - 4), t, 44, 0.55, 4.5, 0.12)

    # the body as a field: each limb a soft capsule, the nearest one owning
    # the pixel, bands spiralling along it
    dens = np.zeros((space.height, space.width))
    shade = np.zeros((space.height, space.width))
    tint = np.zeros((space.height, space.width))
    owner = np.full((space.height, space.width), -1)
    rank = np.full((space.height, space.width), -1)
    for limb, (a, b, ra, rb, depth, twist, fray) in sorted(
        enumerate(parts), key=lambda p: p[1][4]
    ):
        d, u, v, ang = soft_capsule(a, b, ra, rb)
        d = np.clip(d * 2.0, 0, 1)
        if fray:
            # hands and feet come apart toward their ends
            d = d * (1 - fray * u * (1.0 - 0.9 * nb))
        L = math.dist(a, b)
        band = np.sin(math.tau * (u * L / 6.0 - t * 2) + v * twist * 2.4)
        # the grooves between bands cut into the silhouette
        d = d * (1 - 0.7 * np.clip(-band - 0.1, 0, 1) * np.abs(v) ** 1.2)
        on = d > 0.35
        lit = -0.45 * v * math.sin(ang) * np.sign(math.cos(ang) + 1e-9) + 0.4 * np.sqrt(
            1 - v * v
        )
        shade = np.where(
            on, lit + 0.22 * np.round(band * 1.5) / 1.5 - 0.14 * (band < -0.6), shade
        )
        tint = np.where(on, (depth - 1) * 0.14 - 0.06 * (depth == 0), tint)
        owner = np.where(on, limb // 3, owner)
        rank = np.where(on, depth, rank)
        dens = np.maximum(dens, d)
    # the head: a round knot under the mask
    hd = np.sqrt(
        ((space.geometry.xx - head[0] - 0.5) / 6.5) ** 2
        + ((space.geometry.yy - head[1] + 0.5) / 7.0) ** 2
    )
    hdens = np.clip((1 - hd) * 2.5, 0, 1)
    hdens *= 1 - 0.7 * np.clip((head[0] - 1 - space.geometry.xx) / 5.0, 0, 1) * (1 - nb)
    on = hdens > 0.35
    shade = np.where(
        on,
        0.5
        - 0.3 * (space.geometry.xx - head[0]) / 6
        + 0.2 * (head[1] - space.geometry.yy) / 6,
        shade,
    )
    tint = np.where(on, 0.0, tint)
    owner = np.where(on, 5, owner)
    rank = np.where(on, 1, rank)
    dens = np.maximum(dens, hdens)
    # a dark seam where a nearer limb passes over a farther one
    seam = np.zeros((space.height, space.width), dtype=bool)
    for dx, dy in ((1, 0), (-1, 0), (0, 1), (0, -1)):
        no = np.roll(owner, (-dy, -dx), (0, 1))
        nr = np.roll(rank, (-dy, -dx), (0, 1))
        seam |= (owner >= 0) & (no >= 0) & (no != owner) & (nr > rank)
    tint = np.where(seam, -1.0, tint)
    # a light wind still drags the body's back edges into wisps
    tail = smear(dens * (0.6 + 0.5 * na), 20, 0.3, 5.5)
    streak = np.clip((na - 0.35) * 2.6, 0, 1) * (0.5 + 0.8 * nb)
    dens = np.maximum(dens, tail * streak)
    light = 0.14 + shade + tint
    paint_smoke(f, dens, light, core=0.4, dither=0.0)

    draw_mask(f, head, t, flare(t))

    # the threads and flakes in front
    for c, rx, ry, tilt, turns, ph in ORBITS:
        orbit(f, (c[0], c[1] + br), rx, ry, tilt, t, turns, ph, front=True)
    thread(f, (46, sy + 15), t, 30, 0.8, 3.5, 0.15, start=1)
    flakes(f, t, centre, front=True)
    return f


# Loops of thread round the body: centre, radii, tilt, turns a loop, phase.
ORBITS = [
    ((66, 86), 14, 3.5, -0.25, 1, 0.0),
    ((66, 104), 12, 3.0, 0.2, 1, 0.5),
    ((51, 93), 4, 2.0, -0.8, 2, 0.25),
]
