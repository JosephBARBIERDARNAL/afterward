"""W3 — One-piece (from W2, Mantle).

The same smoke in a wind that always blows from the right, but the figure is
one silhouette: head, torso, arms and legs are a single signed distance
field, the parts melted into each other with smooth unions, so there is no
seam anywhere inside it. Its shapes are soft and a little abstract: a
rounded, slightly hunched upper body, arms that are tapering sleeves of
smoke held a little off the body, legs that melt into a smoky base where the
feet would be. The limbs read by the outline and by a gentle shading only:
the light rounds the whole field at once, and the far arm and leg sink into
a deeper dark where they leave the body.

The body is a near-black purple with a restrained lilac rim; around it a
lighter purple dust is always shed.

Bare, it slouches, head bowed, its outline broken into packed dust that the
wind tears off in long trails, a crowd of loose motes streaming away and a
haze dragging round the feet.

Masked, it stands upright and at ease, the mask set straight on the smoke
of the head with no hood. It still sheds dust and wisps downwind, more
lightly. Many short crimson threads leave its back edges like the game
hero's, white-hot a little way out and cooling, and shed sparks of light as
they go; a few white flakes ride the wind with them.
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

TITLE = "One-piece"
FRAMES = 48
FPS = 20

_YY, _XX = np.mgrid[0 : space.height, 0 : space.width].astype(np.float64) + 0.5
TAU = math.tau

# The body: near black, cool in its shadows, a deep violet where it turns to
# the light. The dust round it is lighter than the room so it reads.
BODY = np.array(
    [
        rgb(c)
        for c in (
            "#030206",
            "#050309",
            "#08050f",
            "#0c0816",
            "#120c20",
            "#1e1534",
            "#2c1f4a",
            "#3c2a62",
        )
    ]
)
DUST = np.array([rgb(c) for c in ("#241a40", "#30234f")])
RIM = "#8f7ac8"
MOTE = [rgb(c) for c in ("#5a4690", "#433470", "#322656", "#241a40")]
FLAKE = [
    Material(["#ffffff"], emissive=True),
    Material(["#ffe2e8"], emissive=True),
    Material(["#f8b4c0"], emissive=True),
]


# -- the field ----------------------------------------------------------------------


def seg(a, b, ra, rb):
    """Signed distance to a tapered capsule from a (radius ra) to b (rb)."""
    ax, ay = a
    dx, dy = b[0] - ax, b[1] - ay
    ll = dx * dx + dy * dy + 1e-9
    u = np.clip(
        ((space.geometry.xx - ax) * dx + (space.geometry.yy - ay) * dy) / ll, 0, 1
    )
    return np.hypot(
        space.geometry.xx - ax - u * dx, space.geometry.yy - ay - u * dy
    ) - (ra + (rb - ra) * u)


def blob(c, rx, ry):
    """Signed distance (near enough) to an ellipse."""
    return (
        np.hypot((space.geometry.xx - c[0]) / rx, (space.geometry.yy - c[1]) / ry) - 1
    ) * min(rx, ry)


def smin(a, b, k):
    """A smooth union: the two shapes melt into each other within `k`."""
    h = np.clip(0.5 + 0.5 * (b - a) / k, 0, 1)
    return b * (1 - h) + a * h - k * h * (1 - h)


def limb(pts, radii):
    """A limb of a few tapering segments, joints melted."""
    d = seg(pts[0], pts[1], radii[0], radii[1])
    for i in range(1, len(pts) - 1):
        d = smin(d, seg(pts[i], pts[i + 1], radii[i], radii[i + 1]), 1.5)
    return d


def shade(sd, depth):
    """The light on the whole field at once: a rounded height under it, lit
    from the upper left, the far limbs sunk a little where they leave the
    body and the near arm lifted a little where it swells in front of it
    (`depth`, + farther)."""
    h = np.sqrt(np.clip(-sd, 0, 9) * 5.0)
    gx = np.zeros_like(h)
    gy = np.zeros_like(h)
    gx[:, 1:-1] = (h[:, 2:] - h[:, :-2]) / 2
    gy[1:-1, :] = (h[2:, :] - h[:-2, :]) / 2
    n = np.stack([-gx, -gy, np.ones_like(h)])
    n /= np.linalg.norm(n, axis=0)
    lam = -0.55 * n[0] - 0.62 * n[1] + 0.56 * n[2]
    return 0.05 + 0.92 * np.clip(lam, 0, 1) ** 1.8 - 0.3 * depth


def body_field(head, rhead, parts, far_parts, base, near):
    """The figure's signed distance and how far back each pixel of it sits:
    the far limbs where they leave the body, the near arm (`near`) rising
    softly out of it. `parts` are (distance, blend) melted in turn into the
    torso."""
    sd = blob(*head) if rhead is None else smin(blob(*head), rhead, 2.5)
    for d, k in parts:
        sd = smin(sd, d, k)
    rest = sd
    for d, k in far_parts:
        sd = smin(sd, d, k)
    sd = smin(sd, base, 4.0)
    far_sd = np.minimum.reduce([d for d, _ in far_parts])
    far = np.clip((rest + 0.5) / 2.5, 0, 1) * (far_sd < 0.5)
    return sd, far - 0.45 * np.clip(-near / 2.5, 0, 1)


def paint(f, dens, light, thr=0.16, core=0.42, dither=0.04):
    """Threshold a density into thin dust and the dark body, and paint it."""
    dusty = (dens > thr) & (dens <= core)
    body = dens > core
    col = np.zeros((space.height, space.width, 3))
    thin = np.where(dens > (thr + core) / 2, 1, 0)
    col[dusty] = DUST[thin[dusty]]
    lv = np.clip(light + space.geometry.bayer * dither, 0, 0.999)
    col[body] = BODY[(lv * len(BODY)).astype(int)[body]]
    f.paint(dusty, col, group="dust", outline=False)
    f.paint(body, col, group="smoke", outline=True)
    f.rim_on[body] = True
    return body


def motes(f, t, spots, colours=MOTE):
    """Loose dust riding off downwind, each a dot with a fading streak."""
    for x0, y0, reach, trips, ph, wob in spots:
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
                col[yi, xi] = colours[min(3, k + j)]
                f.paint(m, col, group="mote", outline=False, lines=False)


def mote_spots(seed, n, top, span, back, reach):
    """Where motes leave the body: its back edge at each height, a reach,
    trips a loop and phases."""
    rng = np.random.default_rng(seed)
    out = []
    for _ in range(n):
        y = top + rng.random() * span
        x = back(y) + rng.random() * 7 - 3
        out.append(
            (
                x,
                y,
                reach[0] + rng.random() * reach[1],
                int(rng.integers(1, 3)),
                rng.random(),
                rng.random(),
            )
        )
    return out


# -- the bare form ----------------------------------------------------------------


def bare_body(t):
    s = math.sin(math.tau * t)
    br = 0.5 - 0.5 * math.cos(math.tau * 2 * t)
    sh = 85 + br
    head = ((71 + 0.6 * s, 77 + br), 5.4, 5.8)
    # the hunched back and chest, a narrower waist, the hips
    back = blob((63.5, sh + 3), 7.0, 6.0)
    chest = blob((66, sh + 5), 5.5, 6.5)
    waist = seg((64, sh + 9), (63.5, 99), 5.0, 4.4)
    torso = smin(smin(back, chest, 3.0), waist, 3.0)
    neck = seg((66, sh), (70 + 0.4 * s, 80 + br), 2.6, 2.4)
    near_arm = limb(
        [(59.5, sh + 1.5), (55 + 0.4 * s, sh + 12), (55.5 + 0.6 * s, sh + 21)],
        [2.9, 2.3, 1.0],
    )
    near_leg = limb([(61, 100), (60, 112), (59, 123)], [3.6, 2.9, 2.4])
    far_arm = limb(
        [(71, sh), (75.5 + 0.3 * s, sh + 11), (75.5 + 0.5 * s, sh + 20)],
        [2.6, 2.1, 0.9],
    )
    far_leg = limb([(66.5, 100), (68, 112), (69, 123)], [3.3, 2.7, 2.2])
    base = blob((64, 126.5), 9.0, 2.2)
    feet = np.minimum(
        seg((59, 125.5), (63, 126), 1.6, 1.0), seg((69, 125.5), (73, 126), 1.4, 0.9)
    )
    sd, far = body_field(
        head,
        neck,
        [(torso, 3.0), (near_arm, 1.8), (near_leg, 3.0)],
        [(far_arm, 1.6), (far_leg, 3.0)],
        np.minimum(base, feet),
        near_arm,
    )
    return sd, far, head


BARE_MOTES = mote_spots(
    5,
    200,
    68,
    58,
    lambda y: 66 - 6 * (1 - abs(y - 92) / 40) + (4 if y < 80 else 0),
    (18, 46),
)


def frame_bare(t: float) -> Canvas:
    f = Canvas(
        size=space.size, style=Style(rim=RIM, rim_strength=0.3, outline="#05030a")
    )
    na, nb = wind_noise(t, slope=0.25)
    g = grain(t)
    sd, far, head = bare_body(t)
    core = np.clip((1.2 - sd) / 3.0, 0, 1)
    light = shade(sd, far)

    # the grain breaks the outline into packed dust, coarser behind
    behind = np.clip((66 - space.geometry.xx) / 10.0, 0, 1)
    dens = core * (
        0.85 + (0.7 * g - 0.23) * (0.35 + 0.65 * behind) - 0.3 * behind * (1 - nb)
    )
    # inside, loose dust shows through as holes toward the back
    hole = (sd < -1.5) & (g * (0.6 + 0.8 * nb) < 0.3) & (behind > 0.2)
    dens = np.where(hole, 0.36, dens)
    # long thin trails dragged off it downwind
    tail = smear(core * (0.5 + 0.7 * g), 44, 0.25, 12.0)
    streak = np.clip((g - 0.42) * 3.0, 0, 1) * np.clip((na - 0.2) * 2.0, 0, 1)
    dens = np.maximum(dens, tail * streak * 0.95)
    # the bowed crown's dust blown back and up
    (hx, hy), rx, ry = head
    hd = np.clip(
        (1 - np.hypot((space.geometry.xx - hx) / rx, (space.geometry.yy - hy) / ry))
        * 2.4,
        0,
        1,
    )
    dens = np.maximum(
        dens, smear(hd, 28, 0.45, 9.0) * np.clip((g - 0.35) * 2.5, 0, 1) * 0.8
    )
    # the dust pooled round the feet, thicker behind
    hgt = 127.5 - space.geometry.yy
    haze = np.clip(1 - hgt / 7.0, 0, 1) * np.clip(
        1 - np.abs(space.geometry.xx - 62) / (20 + 14 * (space.geometry.xx < 62)), 0, 1
    )
    dens = np.maximum(dens, haze * (0.35 + 0.75 * nb * g) * 0.62)

    paint(f, dens, light + 0.1 * (na - 0.5))
    motes(f, t, BARE_MOTES)
    return f


# -- the masked form --------------------------------------------------------------


def masked_body(t):
    s = math.sin(math.tau * t)
    br = 0.5 - 0.5 * math.cos(math.tau * 2 * t)
    sh = 80 + br
    hx, hy = 66, 69 + round(br)
    # the head behind and round the mask, a little more of it at the back
    head = ((hx + 2.5, hy), 5.0, 6.2)
    neck = seg((hx + 1, hy + 5), (hx, sh + 1), 2.6, 2.8)
    # a rounded upper body, shoulders a touch forward, a soft waist, hips
    back = blob((63.5, sh + 3), 5.4, 5.6)
    chest = blob((66.5, sh + 6), 5.2, 6.5)
    waist = seg((65, sh + 10), (64.5, 99), 5.0, 4.4)
    torso = smin(smin(back, chest, 3.0), waist, 3.5)
    # sleeves held a little off the body, tapering to wisps for hands
    near_arm = limb(
        [(59.5, sh + 3), (55.5 + 0.3 * s, sh + 11.5), (54.5 + 0.5 * s, sh + 20.5)],
        [2.9, 2.2, 0.9],
    )
    near_leg = limb([(61.5, 100), (60.5, 112), (60, 123)], [3.7, 3.0, 2.4])
    far_arm = limb(
        [(71, sh + 2.5), (76.5 + 0.2 * s, sh + 11), (77.5 + 0.4 * s, sh + 20)],
        [2.6, 2.0, 0.8],
    )
    far_leg = limb([(67, 100), (69, 112), (70, 123)], [3.4, 2.8, 2.2])
    base = blob((65, 126.5), 8.5, 2.0)
    feet = np.minimum(
        seg((60, 125.5), (64.5, 126), 1.7, 1.0), seg((70, 125.5), (74.5, 126), 1.5, 0.9)
    )
    sd, far = body_field(
        head,
        neck,
        [(torso, 3.0), (near_arm, 1.6), (near_leg, 3.0)],
        [(far_arm, 1.6), (far_leg, 3.0)],
        np.minimum(base, feet),
        near_arm,
    )
    joints = {
        "br": round(br),
        "head": (hx, hy),
        "nape": (hx - 4, hy + 1),
        "crown": (hx - 2, hy - 5),
        "back": (57, sh + 2),
        "blade": (57, sh + 8),
        "near_elbow": (53.5 + 0.3 * s, sh + 11.5),
        "near_hand": (54.5 + 0.5 * s, sh + 20.5),
        "far_elbow": (75 + 0.2 * s, sh + 11),
        "far_hand": (77.5 + 0.4 * s, sh + 20),
        "hip": (59.5, 98),
        "calf": (57, 112),
        "far_calf": (66, 113),
    }
    return sd, far, joints


def thread(f, t, root, length, ang0, ph, droop=0.0, amp=0.7, hot=0.0):
    """A short thread of light rooted in the smoke and pulled back by the
    wind, as the game hero's are: crimson where it leaves the body, white-hot
    a third of the way out, cooling and thinning toward its tip. Returns its
    points, for the sparks it sheds."""
    n = max(4, int(length))
    pts = [root]
    for i in range(1, n + 1):
        u = i / n
        ang = ang0 + amp * u * math.sin(math.tau * (t * 2 - u * 1.2 + ph))
        ang += 0.15 * math.sin(math.tau * (t + ph * 0.7 - u * 0.5))
        x, y = pts[-1]
        pts.append((x + math.cos(ang), y - math.sin(ang) + droop * u))
    for i in range(n):
        u = i / n
        hottest = 0.3
        age = (
            0.72 - (u / hottest) * 0.5
            if u < hottest
            else 0.22 + (u - hottest) / (1 - hottest) * 0.7
        )
        age -= hot
        if u > 0.75 and (i + int(t * FRAMES)) % 2:
            continue
        f.pixels([pts[i]], cool(max(0.0, age)), group="thread", outline=False)
    return pts


def sheds(f, t, pts, k, count=3, reach=16.0):
    """Sparks let go along a thread: each leaves a point of it and drifts on
    downwind and up, cooling from pink to an ember. Whole trips a loop."""
    n = len(pts)
    for j in range(count):
        u = (t * (1 + (k + j) % 2) + k * 0.31 + j / count) % 1.0
        x0, y0 = pts[min(n - 1, int(n * (0.3 + 0.6 * ((j * 0.37 + k * 0.23) % 1.0))))]
        x = x0 - u * reach
        y = (
            y0
            - u * reach * 0.3
            + 1.2 * math.sin(math.tau * (u * 2 + k * 0.4 + j * 0.3))
        )
        if u > 0.9:
            continue
        f.pixels([(x, y)], cool(0.25 + u * 0.85), group="spark", outline=False)


# Threads off the back edge, rooted where the body's edge is on their row:
# (row, length, angle, phase, droop, hot). The angle is the way the wind
# takes it, pi straight back; most rise a little.
EDGE_THREADS = [
    (64, 8, 2.95, 0.0, -0.05, 0.05),
    (68, 10, 3.05, 0.4, -0.03, 0.0),
    (73, 7, 3.15, 0.75, 0.0, -0.05),
    (80, 9, 2.9, 0.2, -0.05, 0.05),
    (85, 7, 3.1, 0.6, 0.0, 0.0),
    (91, 8, 3.0, 0.9, -0.02, 0.0),
    (97, 9, 3.12, 0.3, 0.0, 0.05),
    (103, 7, 2.95, 0.65, 0.0, -0.05),
    (108, 8, 3.08, 0.1, 0.0, 0.0),
    (114, 6, 3.0, 0.5, 0.0, -0.1),
    (120, 7, 3.14, 0.85, 0.0, -0.1),
]
# And off the limbs' ends: (joint, offset, length, angle, phase, droop, hot,
# in front of the body).
LIMB_THREADS = [
    ("near_elbow", (0, 0), 9, 2.95, 0.6, -0.03, 0.05, True),
    ("near_hand", (0, 0), 8, 3.1, 0.1, 0.03, 0.0, True),
    ("far_elbow", (-1, 1), 7, 3.0, 0.25, 0.0, -0.05, False),
    ("far_hand", (-1, 0), 8, 3.1, 0.8, 0.02, -0.05, False),
    ("crown", (1, -1), 8, 2.75, 0.35, -0.05, 0.0, False),
]


MASKED_MOTES = mote_spots(
    9,
    90,
    62,
    64,
    lambda y: 62 - 4 * (1 - abs(y - 94) / 34) + (5 if y < 76 else 0),
    (14, 34),
)


def frame(t: float) -> Canvas:
    f = Canvas(
        size=space.size, style=Style(rim=RIM, rim_strength=0.35, outline="#05030a")
    )
    na, nb = wind_noise(t, slope=0.2)
    g = grain(t, slope=0.15)
    sd, far, j = masked_body(t)
    core = np.clip((1.2 - sd) / 3.0, 0, 1)

    dy = j["br"]

    def limb_threads(front):
        for k, (name, off, ln, ang, ph, droop, hot, fr) in enumerate(LIMB_THREADS):
            if fr == front:
                x, y = j[name]
                sheds(
                    f,
                    t,
                    thread(f, t, (x + off[0], y + off[1]), ln, ang, ph, droop, hot=hot),
                    k + 20,
                )

    # the threads behind the body, off its back edge and the far arm
    for k, (row, ln, ang, ph, droop, hot) in enumerate(EDGE_THREADS):
        y = row + (dy if row < 100 else 0)
        x = int(np.argmax(sd[y] < -0.8))
        sheds(
            f,
            t,
            thread(f, t, (x + 1.5, y + 0.5), ln, ang, ph, droop, hot=hot),
            k,
            count=2,
        )
    limb_threads(False)

    # the body stays smoke: its edge softly grained, the back edge breaking
    # into dust, wisps peeling off it downwind and from the crown
    behind = np.clip((64 - space.geometry.xx) / 8.0, 0, 1)
    dens = core * (0.95 + (0.4 * g - 0.2) * behind - 0.22 * behind * (1 - nb))
    tail = smear(core * (0.45 + 0.6 * g), 30, 0.25, 7.5)
    streak = np.clip((g - 0.45) * 3.0, 0, 1) * np.clip((na - 0.25) * 2.0, 0, 1)
    dens = np.maximum(dens, tail * streak * 0.9)
    hx, hy = j["head"]
    hd = np.clip(
        (
            1
            - np.hypot(
                (space.geometry.xx - hx - 1.5) / 6, (space.geometry.yy - hy + 0.5) / 6.8
            )
        )
        * 2.4,
        0,
        1,
    )
    dens = np.maximum(
        dens, smear(hd, 20, 0.4, 6.0) * np.clip((g - 0.4) * 2.5, 0, 1) * 0.75
    )
    # a lighter haze of dust pooled round the feet
    hgt = 127.5 - space.geometry.yy
    haze = np.clip(1 - hgt / 5.0, 0, 1) * np.clip(
        1 - np.abs(space.geometry.xx - 63) / (16 + 12 * (space.geometry.xx < 63)), 0, 1
    )
    dens = np.maximum(dens, haze * (0.3 + 0.7 * nb * g) * 0.6)

    paint(f, dens, shade(sd, far) + 0.06 * (na - 0.5), thr=0.2, core=0.42, dither=0.03)
    motes(f, t, MASKED_MOTES)

    draw_mask(f, j["head"], t, flare(t))

    # the near arm's threads, in front
    limb_threads(True)

    # a few white flakes riding the wind with them
    for k in range(6):
        trips = 1 + k % 2
        u = (t * trips + k * 0.37) % 1.0
        x = 60 - u * 44
        y = 70 + k * 8 - u * 10 + 2.0 * math.sin(math.tau * (u * 2 + k * 0.3))
        pts = [(x, y)]
        if u < 0.4 and math.sin(math.tau * (t * 4 + k * 0.29)) > 0:
            pts.append((x + 1, y))
        f.pixels(pts, FLAKE[min(2, int(u * 3.2))], group="flake", outline=False)
    return f
