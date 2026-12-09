"""W3 — Heroic (from W2, Mantle).

The same dark purple smoke in a wind that always blows from the right, but
no hood and no mantle: the mask sits straight on a head of smoke, and the
body is near-black purple, kept readable on the room's navy by a restrained
lilac rim.

The body is one mass rather than capsules bolted together: every part is a
distance field and the parts are joined with a smooth minimum, so the
shoulders round into the arms (a deltoid curve) and the hips into the
thighs. It is lit from that one field. Where a near limb passes over the
body, a soft value change parts them (the body darkens under the limb, the
limb's edge catches a little light), never a drawn line. The build is a
game hero's: broad shoulders, a V of a chest tapering to the hips, forearms
and calves that swell and taper, feet planted apart, arms hanging a little
away so the gap beside the body reads as negative space.

Bare, it is Mantle's slouched figure, head bowed, its outline packed dust
broken by a fine grain the wind carries off in long trails, a crowd of
motes streaming from its back and a haze dragging round its feet.

Masked, it stands upright and at ease, still smoke: its back edges come
apart into dust and wisps that peel off downwind, motes drift off it, a
little haze stays at its feet. Many short glowing threads, crimson where
they leave the smoke, white-hot a little way out and cooling to a violet
ember, stream off its head, shoulders, back, elbows, hands and calves, and
shed beads of light that drift on after them, with a few white sparks.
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

TITLE = "Heroic"
FRAMES = 48
FPS = 20

_YY, _XX = np.mgrid[0 : space.height, 0 : space.width].astype(np.float64) + 0.5
TAU = math.tau

LIGHT = np.array([-0.55, -0.62, 0.56])
LIGHT = space.light / np.linalg.norm(space.light)

# The smoke: two steps of thin dust, then the body from near-black purple to
# a dim violet; only the rim is lighter.
DUST = np.array([rgb(c) for c in ("#1f1838", "#2b2148")])
BODY = np.array(
    [
        rgb(c)
        for c in (
            "#070410",
            "#0a0715",
            "#0d091a",
            "#110c21",
            "#16102a",
            "#1e1535",
            "#281c44",
            "#352656",
        )
    ]
)
RIM = "#8a74d8"
MOTE = [rgb(c) for c in ("#4a3a78", "#3a2d62", "#2c224c", "#221a3c")]
SPARK = [
    Material(["#ffffff"], emissive=True),
    Material(["#ffe2e8"], emissive=True),
    Material(["#f8b4c0"], emissive=True),
]


# -- the body as one distance field ----------------------------------------------


def seg(a, b, ra, rb):
    """Signed distance to a tapered capsule (near enough for small tapers)."""
    ax, ay = a
    dx, dy = b[0] - ax, b[1] - ay
    ll = dx * dx + dy * dy + 1e-9
    u = np.clip(
        ((space.geometry.xx - ax) * dx + (space.geometry.yy - ay) * dy) / ll, 0, 1
    )
    d = np.hypot(space.geometry.xx - ax - u * dx, space.geometry.yy - ay - u * dy)
    return d - (ra + (rb - ra) * u)


def ell(c, rx, ry, rot=0.0):
    cr, sr = math.cos(rot), math.sin(rot)
    ox, oy = space.geometry.xx - c[0], space.geometry.yy - c[1]
    u = (ox * cr + oy * sr) / rx
    v = (-ox * sr + oy * cr) / ry
    return (np.sqrt(u * u + v * v) - 1) * min(rx, ry)


def smin(a, b, k):
    h = np.clip(0.5 + 0.5 * (b - a) / k, 0, 1)
    return b * (1 - h) + a * h - k * h * (1 - h)


def union(fields, k):
    out = fields[0]
    for f in fields[1:]:
        out = smin(out, f, k)
    return out


def normals(d, r0=3.2):
    """A rounded height from the distance (steep at the edge, flat inside
    r0) and the normal of that height."""
    x = np.clip(-d, 0, r0) / r0
    h = np.sqrt(np.clip(1 - (1 - x) ** 2, 0, 1)) * r0
    gy, gx = np.gradient(h)
    n = np.stack([-gx, -gy, np.ones_like(h)])
    return n / np.linalg.norm(n, axis=0, keepdims=True)


def shade(layers, k=1.0):
    """The figure from its depth layers (far limbs, core, near limbs), each a
    list of distances: the union, the light on it and its density."""
    far, core, near = (union(ls, 1.6) for ls in layers)
    d = smin(smin(far, core, k), near, k)
    n = normals(d, 4.5)
    # where a near limb lies over the body, it turns in the light on its own
    over = np.clip(-core / 2.5, 0, 1) * (near < 0)
    nn = normals(near, 2.8)
    n = n * (1 - over) + nn * over
    n = n / np.linalg.norm(n, axis=0, keepdims=True)
    lit = np.clip(np.tensordot(space.light, n, axes=1), 0, 1)
    v = -0.12 + 1.05 * lit
    # the far limbs sit back in the dark, the near ones come forward
    owner = np.where(near < 0, 2, np.where(core < 0.4, 1, np.where(far < 0.4, 0, 1)))
    v += np.where(owner == 0, -0.2, np.where(owner == 2, 0.05, 0.0))
    # the soft parting: the body darkens under a near limb's edge, the limb's
    # edge there catches a little light; nothing where they merge smoothly
    deep = np.clip(-core / 2.5, 0, 1)
    v -= 0.3 * deep * ((near >= 0) & (near < 1.4))
    v += 0.14 * deep * ((near < 0) & (near > -1.2))
    # and likewise where the body passes over a far limb
    back = np.clip(-far / 2.0, 0, 1)
    v -= 0.22 * back * (owner == 0) * ((core >= 0) & (core < 1.6))
    v += 0.1 * back * (owner == 1) * ((core < 0) & (core > -1.2))
    dens = np.clip(0.5 - d / 2.0, 0, 1)
    return d, dens, v


def paint(f: Canvas, dens, v, thr=0.16, core=0.42, dither=0.05):
    """Threshold the density into thin dust and a lit body and paint it."""
    dusty = (dens > thr) & (dens <= core)
    body = dens > core
    col = np.zeros((space.height, space.width, 3))
    col[dusty] = DUST[np.where(dens > (thr + core) / 2, 1, 0)[dusty]]
    lv = np.clip(v + space.geometry.bayer * dither, 0, 0.999)
    col[body] = BODY[(lv * len(BODY)).astype(int)[body]]
    f.paint(dusty, col, group="smoke", outline=False)
    f.paint(body, col, group="smoke", outline=True)
    f.rim_on[body] = True
    return body


def motes(f, t, motes_, palette=MOTE):
    """Loose motes streaming away downwind, each a dot with a fading streak."""
    for x0, y0, reach, trips, ph, wob in motes_:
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
                col[yi, xi] = palette[min(3, k + j)]
                f.paint(m, col, group="mote", outline=False, lines=False)


def make_motes(seed, n, y0, y1, back):
    rng = np.random.default_rng(seed)
    out = []
    for _ in range(n):
        y = y0 + rng.random() * (y1 - y0)
        out.append(
            (
                back(y) + rng.random() * 8 - 3,
                y,
                16 + rng.random() * 48,
                int(rng.integers(1, 3)),
                rng.random(),
                rng.random(),
            )
        )
    return out


# -- the build --------------------------------------------------------------------


def limb_arm(sh, elbow, wrist, s_r=3.5, k=1.0):
    """Deltoid, upper arm, a forearm that swells below the elbow and tapers
    to the wrist, and a hand."""
    belly = (
        elbow[0] + (wrist[0] - elbow[0]) * 0.35,
        elbow[1] + (wrist[1] - elbow[1]) * 0.35,
    )
    hand = (wrist[0] + 0.3, wrist[1] + 2.2)
    return [
        ell(sh, s_r * k, (s_r + 0.6) * k, 0.3),
        seg(sh, elbow, 2.9 * k, 2.0 * k),
        seg(elbow, belly, 2.1 * k, 2.6 * k),
        seg(belly, wrist, 2.6 * k, 1.5 * k),
        ell(hand, 1.8 * k, 2.3 * k, 0.15),
    ]


def limb_leg(hip, knee, ankle, toe_dir=1, k=1.0):
    """Thigh, a calf swelling at the back below the knee, and a foot."""
    belly = (
        knee[0] + (ankle[0] - knee[0]) * 0.35 - 0.7 * toe_dir,
        knee[1] + (ankle[1] - knee[1]) * 0.35,
    )
    heel = (ankle[0] - 1.0 * toe_dir, 125.6)
    toe = (ankle[0] + 5.0 * toe_dir, 126.1)
    return [
        seg(hip, knee, 4.0 * k, 2.6 * k),
        seg(knee, belly, 2.6 * k, 3.0 * k),
        seg(belly, ankle, 3.0 * k, 1.6 * k),
        seg(heel, toe, 1.8 * k, 1.3 * k),
    ]


# -- the bare form ----------------------------------------------------------------


def bare_layers(t):
    s = math.sin(math.tau * t)
    br = 0.5 - 0.5 * math.cos(math.tau * 2 * t)
    sh = 83 + br
    head = (71 + 0.6 * s, 76 + br)
    far = limb_arm(
        (74, sh + 0.8), (77.6 + 0.3 * s, sh + 11), (77.2 + 0.5 * s, sh + 19.5), 3.0, 0.9
    )
    far += limb_leg((68.5, 100), (71, 112), (72, 123.6), k=0.95)
    core = [
        seg(
            (60.5, sh), (73, sh - 0.5), 2.6, 2.4
        ),  # the shoulders' line, rounded forward
        ell((66.8, sh + 5), 6.6, 5.2, 0.25),  # the chest, hunched
        ell((62.4, sh + 4.5), 3.4, 5.2, 0.2),  # the back
        seg((66.2, sh + 8), (64.8, 97), 4.4, 3.4),  # the waist
        ell((65, 100.4), 5.0, 3.6),  # the pelvis
        seg((66.5, sh - 1), (head[0] - 1.2, head[1] + 3), 2.0, 1.8),  # the neck, bent
        ell((head[0], head[1]), 5.0, 5.6),
    ]
    near = limb_arm(
        (59, sh + 1.8), (54.8 + 0.4 * s, sh + 12), (55.4 + 0.6 * s, sh + 20.5), 3.3
    )
    near += limb_leg((62, 100), (59.5, 112), (58.5, 123.6))
    return head, (far, core, near)


BARE_MOTES = make_motes(
    5, 220, 64, 126, lambda y: 64 - 6 * (1 - abs(y - 92) / 40) + (5 if y < 80 else 0)
)


def frame_bare(t: float) -> Canvas:
    f = Canvas(
        size=space.size, style=Style(rim=RIM, rim_strength=0.35, outline="#05030a")
    )
    na, nb = wind_noise(t, slope=0.25)
    g = grain(t)
    head, layers = bare_layers(t)
    d, dens, v = shade(layers)

    # the grain breaks the outline into packed dust, the trailing side
    # coarser than the leading one
    core = dens.copy()
    behind = np.clip((66 - space.geometry.xx) / 10.0, 0, 1)
    dens = dens * (0.62 + 0.7 * g - 0.3 * behind * (1 - nb))
    # inside, the dust is looser: grain holes show as thin dust
    inner = d < -1.2
    hole = inner & (g * (0.6 + 0.8 * nb) < 0.4)
    v = np.where(hole, v - 0.3, v)
    edge = (d > -1.2) & (d < 0.4)
    v = np.where(edge, v + 0.12, v - 0.04)
    # long thin trails dragged off it downwind
    tail = smear(core * (0.5 + 0.7 * g), 46, 0.25, 13.0)
    streak = np.clip((g - 0.42) * 3.0, 0, 1) * np.clip((na - 0.2) * 2.0, 0, 1)
    dens = np.maximum(dens, tail * streak * 0.95)
    # the head's dust blown back and up off the bowed crown
    hd = np.clip(
        (
            1
            - np.hypot(
                (space.geometry.xx - head[0]) / 5.3, (space.geometry.yy - head[1]) / 5.8
            )
        )
        * 2.4,
        0,
        1,
    )
    dens = np.maximum(
        dens, smear(hd, 28, 0.45, 9.0) * np.clip((g - 0.35) * 2.5, 0, 1) * 0.8
    )
    # a haze of dust round the feet, thicker behind
    hgt = 127.5 - space.geometry.yy
    haze = np.clip(1 - hgt / 7.0, 0, 1) * np.clip(
        1 - np.abs(space.geometry.xx - 63) / (22 + 14 * (space.geometry.xx < 63)), 0, 1
    )
    haze *= 0.35 + 0.75 * nb * g
    dens = np.maximum(dens, haze * 0.62)

    v = v + 0.12 * (na - 0.5) + 0.08 * (g - 0.5)
    paint(f, dens, v)
    motes(f, t, BARE_MOTES)
    return f


# -- the masked form --------------------------------------------------------------


def masked_layers(t):
    """Upright and at ease, facing right: feet planted apart, chest up, arms
    hanging a little away from the body."""
    s = math.sin(math.tau * t)
    br = 0.5 - 0.5 * math.cos(math.tau * 2 * t)
    sh = 79 + br
    head = (68, 67 + round(br))
    fe, fw = (79.6, sh + 11.5), (80 + 0.3 * s, sh + 20)
    ne, nw = (54.6, sh + 11.5), (54.2 + 0.3 * s, sh + 20)
    far = limb_arm((76.2, sh + 1.4), fe, fw, 3.1, 0.9)
    far += limb_leg((69.5, 100), (72.5, 112), (74, 123.6), k=0.95)
    core = [
        seg((61, sh - 0.2), (74.5, sh - 0.4), 2.6, 2.4),  # the shoulders' line
        ell((68.8, sh + 5), 6.8, 5.0, -0.15),  # the chest, its front up
        ell((63, sh + 5), 3.4, 5.2, 0.12),  # the back
        seg((67.6, sh + 8.5), (66.6, 97), 4.4, 3.4),  # the waist
        ell((66.6, 100.2), 5.2, 3.6),  # the pelvis
        seg((67, sh - 1), (head[0] - 0.5, head[1] + 4.5), 2.0, 1.8),  # the neck
        ell((head[0] + 0.8, head[1] - 0.4), 5.0, 6.4),  # the head, the mask on it
    ]
    near = limb_arm((58.2, sh + 2), ne, nw, 3.4)
    near += limb_leg((63.4, 100), (60, 112), (58.8, 123.6))
    return br, sh, head, (fe, fw, ne, nw), (far, core, near)


MASKED_MOTES = make_motes(
    9, 160, 60, 126, lambda y: 63 - 5 * (1 - abs(y - 92) / 40) + (4 if y < 76 else 0)
)


def thread(f, t, root, length, ang0, ph, droop=0.0, amp=1.1, hot=0.0):
    """A short thread rooted in the smoke and pulled back by the wind, as the
    game's hero has them: crimson where it leaves the body, white-hot a third
    of the way out, cooling to violet and thinning to a dotted point. Beads
    of light come off its tail and drift on, cooling; it returns the tail."""
    n = max(4, int(length))
    pts = [root]
    for i in range(1, n + 1):
        u = i / n
        ang = ang0 + amp * u * math.sin(math.tau * (t * 2 - u * 1.4 + ph))
        ang += 0.15 * math.sin(math.tau * (t + ph * 0.7 - u * 0.5))
        x, y = pts[-1]
        pts.append((x + math.cos(ang), y - math.sin(ang) + droop * u))
    for i in range(n):
        u = i / n
        hottest = 0.3
        age = (
            0.72 - (u / hottest) * 0.42
            if u < hottest
            else 0.3 + (u - hottest) / (1 - hottest) * 0.7
        )
        age -= hot
        if u > 0.78 and i % 2:
            continue
        f.pixels([pts[i]], cool(max(0.0, age)), group="thread", outline=False)
    # the beads it sheds: born along its outer half, carried off and up
    tail = pts[-1]
    for j in range(3):
        u = (t * 2 + ph + j / 3) % 1.0
        k = int(n * (0.45 + 0.5 * ((j * 0.37 + ph) % 1.0)))
        bx, by = pts[min(n, k)]
        x = bx - u * 16
        y = by - u * 5 + 1.2 * math.sin(math.tau * (u * 1.5 + ph + j * 0.3))
        if u < 0.9:
            f.pixels([(x, y)], cool(0.3 + u * 0.75), group="bead", outline=False)
    return tail


def sparks(f, t, roots):
    """White sparks let go among the threads and carried off."""
    for k in range(7):
        rx, ry = roots[k % len(roots)]
        trips = 1 + k % 2
        u = (t * trips + k * 0.37) % 1.0
        x = rx - 3 - u * 40
        y = ry - u * 8 + 2.0 * math.sin(math.tau * (u * 2 + k * 0.3))
        pts = [(x, y)]
        if u < 0.4 and math.sin(math.tau * (t * 4 + k * 0.29)) > 0:
            pts.append((x + 1, y))
        f.pixels(pts, SPARK[min(2, int(u * 3.2))], group="spark", outline=False)


def frame(t: float) -> Canvas:
    f = Canvas(
        size=space.size, style=Style(rim=RIM, rim_strength=0.4, outline="#05030a")
    )
    na, nb = wind_noise(t, slope=0.2)
    g = grain(t, slope=0.15)
    br, sh, head, (fe, fw, ne, nw), layers = masked_layers(t)
    hx, hy = head
    d, dens, v = shade(layers)

    # still smoke: the back edges come apart into dust, the front stays firm
    core = dens.copy()
    behind = np.clip((68 - space.geometry.xx) / 9.0, 0, 1)
    dens = dens * (0.78 + 0.45 * g - 0.32 * behind * (1 - nb))
    inner = d < -1.5
    hole = inner & (g * (0.6 + 0.8 * nb) < 0.32) & (behind > 0.2)
    v = np.where(hole, v - 0.25, v)
    # wisps peeling off downwind, shorter than the bare form's
    tail = smear(core * (0.5 + 0.6 * g), 38, 0.25, 10.0)
    streak = np.clip((g - 0.4) * 3.0, 0, 1) * np.clip((na - 0.22) * 2.0, 0, 1)
    dens = np.maximum(dens, tail * streak * 0.9)
    # dust off the crown, behind the mask
    hd = np.clip(
        (
            1
            - np.hypot(
                (space.geometry.xx - hx - 0.6) / 5.4,
                (space.geometry.yy - hy + 0.6) / 6.6,
            )
        )
        * 2.4,
        0,
        1,
    )
    dens = np.maximum(
        dens, smear(hd, 20, 0.4, 7.0) * np.clip((g - 0.4) * 2.5, 0, 1) * 0.75
    )
    # a thin haze at the feet
    hgt = 127.5 - space.geometry.yy
    haze = np.clip(1 - hgt / 5.0, 0, 1) * np.clip(
        1 - np.abs(space.geometry.xx - 66) / (18 + 12 * (space.geometry.xx < 66)), 0, 1
    )
    haze *= 0.3 + 0.7 * nb * g
    dens = np.maximum(dens, haze * 0.55)

    # the threads off the far arm and leg go behind the body
    tails = [
        thread(f, t, (fe[0] - 1, fe[1] - 2), 12, 2.75, 0.6),
        thread(f, t, (fw[0] - 1, fw[1] + 1), 10, 3.0, 0.3),
        thread(f, t, (70.5, 115), 10, 2.9, 0.2),
    ]
    v = v + 0.06 * (na - 0.5)
    paint(f, dens, v, dither=0.04)
    motes(f, t, MASKED_MOTES)

    # the rest: many, short, rooted round the back of the body
    for root, length, ang, ph, droop, hot in (
        ((hx - 4, hy - 4), 18, 2.7, 0.0, -0.05, 0.05),
        ((hx - 5, hy), 13, 3.05, 0.35, 0.0, 0.0),
        ((hx - 2, hy - 6), 11, 2.4, 0.7, 0.0, -0.1),
        ((61, sh - 1), 16, 2.6, 0.15, -0.05, 0.05),
        ((57, sh + 3), 12, 2.9, 0.55, 0.05, -0.1),
        ((61, sh + 9), 10, 3.1, 0.85, 0.05, 0.0),
        ((ne[0] - 2, ne[1] + 1), 14, 2.75, 0.4, 0.0, 0.0),
        ((nw[0] - 1.5, nw[1] + 1), 15, 3.1, 0.25, 0.1, 0.05),
        ((62, 99), 11, 2.85, 0.9, 0.0, -0.1),
        ((57.5, 116), 10, 3.0, 0.5, 0.0, 0.0),
    ):
        tails.append(thread(f, t, root, length, ang, ph, droop=droop, hot=hot))
    sparks(f, t, tails[3::2])

    draw_mask(f, head, t, flare(t))
    return f
