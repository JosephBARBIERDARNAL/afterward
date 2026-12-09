"""U — The Swarm.

Bare, the hero is hardly a body at all: a churning column of dark-purple
dust, grains drifting up through it in eddies, its edges boiling and
shedding motes that climb off the crown and fade; a head and shoulders
keep trying to form in it and slump back. Masked, the mask pulls the dust
into a slender fighter, head, shoulders, arms and legs, still grainy at
every edge and coming apart at the hands and feet, and the air round it
fills with crimson, red and white: flecks, little shards and threads that
rise slowly and circle the body, the brightest of them burning.
"""

import math

import numpy as np
from tinyworld.material import rgb

from art.motion import wave
from tinyworld import Canvas, Material, Style

from .q_rig import draw_mask, flare
from .space import space

TITLE = "The Swarm"
FRAMES = 48
FPS = 24

_YY, _XX = np.mgrid[0 : space.height, 0 : space.width].astype(np.float64) + 0.5

# the dust's ramp, from the core's near-black to the motes' lavender
DUST = [
    rgb(c)
    for c in (
        "#0a0613",
        "#140b22",
        "#211336",
        "#321e50",
        "#462b6c",
        "#634096",
        "#8d6cc4",
    )
]
FAR_DUST = [
    rgb(c)
    for c in (
        "#07040d",
        "#0e0818",
        "#170d27",
        "#22153a",
        "#301e50",
        "#45306e",
        "#614a92",
    )
]
RIM = rgb("#a48cff")
LIGHT2 = np.array([-0.66, -0.75])

# -- noise that loops ------------------------------------------------------------

_rng = np.random.default_rng(7)
_GRID = [_rng.uniform(-1, 1, (16, 16)) for _ in range(3)]
_GRAIN = _rng.uniform(0, 1, (48, 128))


def _vnoise(grid, x, y, scale):
    """Smooth value noise on a grid that wraps, `scale` px to a cell."""
    gh, gw = grid.shape
    u, v = x / scale, y / scale
    x0, y0 = np.floor(u).astype(int), np.floor(v).astype(int)
    fx, fy = u - x0, v - y0
    fx, fy = fx * fx * (3 - 2 * fx), fy * fy * (3 - 2 * fy)
    a = grid[y0 % gh, x0 % gw]
    b = grid[y0 % gh, (x0 + 1) % gw]
    c = grid[(y0 + 1) % gh, x0 % gw]
    d = grid[(y0 + 1) % gh, (x0 + 1) % gw]
    return (a * (1 - fx) + b * fx) * (1 - fy) + (c * (1 - fx) + d * fx) * fy


def churn(t, boil=1.0):
    """The dust's movement, -1..1 per pixel: two layers rising at different
    speeds (each scrolls whole periods a loop), swirled side to side."""
    swirl = 2.5 * np.sin(math.tau * (space.geometry.yy / 22 + t)) * boil
    a = _vnoise(
        _GRID[0], space.geometry.xx + swirl, space.geometry.yy + 48 * t, 3.0
    )  # 48 px period, once a loop
    b = _vnoise(
        _GRID[1], space.geometry.xx - swirl * 0.7 + 7, space.geometry.yy + 48 * t, 1.5
    )  # 24 px period, twice
    c = _vnoise(
        _GRID[2],
        space.geometry.xx + 3 * np.sin(math.tau * (space.geometry.yy / 31 - t)),
        space.geometry.yy - 48 * t,
        3.0,
    )
    return 0.5 * a + 0.3 * b + 0.35 * c * boil


def grain(t, speed=1):
    """A pixel's speck of dust, 0..1, drifting up a pixel a frame."""
    rows = (space.geometry.yy.astype(int) + int(round(t * 48 * speed))) % 48
    cols = (space.geometry.xx.astype(int) + (rows // 6)) % 128
    return _GRAIN[rows, cols]


# -- shapes as distance fields ----------------------------------------------------


def seg(a, b, ra, rb):
    ax, ay = a
    bx, by = b
    dx, dy = bx - ax, by - ay
    ll = dx * dx + dy * dy + 1e-9
    k = np.clip(
        ((space.geometry.xx - ax) * dx + (space.geometry.yy - ay) * dy) / ll, 0, 1
    )
    d = np.hypot(space.geometry.xx - ax - k * dx, space.geometry.yy - ay - k * dy)
    return d - (ra + (rb - ra) * k)


def blob(c, rx, ry):
    return (
        np.hypot((space.geometry.xx - c[0]) / rx, (space.geometry.yy - c[1]) / ry) - 1
    ) * min(rx, ry)


def smin(*ds, k=3.0):
    acc = np.zeros_like(ds[0])
    for d in ds:
        acc += np.exp(-d / k)
    return -k * np.log(acc + 1e-12)


def near(p, r):
    """1 at `p`, falling to 0 `r` px away."""
    return np.clip(
        1 - np.hypot(space.geometry.xx - p[0], space.geometry.yy - p[1]) / r, 0, 1
    )


# -- painting the dust ----------------------------------------------------------


def dust_body(
    f: Canvas,
    d,
    t,
    amp,
    ramp,
    group,
    halo=0.12,
    bright=0.0,
    swirl=0.16,
    eddies=(),
    holes=0.18,
    lines=True,
):
    """Paint the dust inside the field `d` (negative inside), its edge
    broken by the churn (`amp` px of it per pixel), lit from the upper left,
    grains glinting through it, loose grains scattered past its edge."""
    n = churn(t, boil=1.0)
    g = grain(t)
    fld = d + amp * n
    inside = fld < 0
    # specks past the edge: loose dust, thinning with distance
    loose = (
        (fld >= 0) & (fld < 1.5 + amp) & (g > 1 - halo * (1 - fld / (1.5 + amp + 1e-9)))
    )
    # holes torn in the edge
    inside &= ~((fld > -1.2) & (g < holes))
    gy, gx = np.gradient(fld)
    norm = np.hypot(gx, gy) + 1e-9
    facing = -(gx * LIGHT2[0] + gy * LIGHT2[1]) / norm
    depth = np.clip(-fld, 0, 12)
    edge = np.exp(-depth / 3.0)
    v = 0.42 + 0.38 * facing * edge - 0.022 * depth + bright
    v += swirl * n  # the churn shows through as light and dark swirls
    for cx, cy, r, spin in eddies:
        # an eddy: arms of lighter grain winding round a point, turning
        rho = np.hypot(space.geometry.xx - cx, space.geometry.yy - cy)
        th = np.arctan2(space.geometry.yy - cy, space.geometry.xx - cx)
        arm = np.sin(2 * th + rho / 2.2 - math.tau * t * spin) + 0.5 * (g - 0.5)
        v += np.where((arm > 0.72) & (rho < r), 0.17 * (1 - rho / r) + 0.08, 0)
    v += np.where(g > 0.88, 0.2, 0) - np.where(g < 0.1, 0.12, 0)
    idx = np.clip((v * 6).astype(int), 0, 5)
    col = np.array(ramp)[idx]
    # rim: the right and upper-right edge catch the city's light
    out = fld >= 0
    rim = inside & (np.roll(out, -1, axis=1) | np.roll(np.roll(out, -1, 1), 1, 0))
    col[rim] = col[rim] * 0.45 + RIM * 0.55
    # the top edges a lighter grain
    top = inside & np.roll(out, 1, axis=0) & ~rim
    col[top] = ramp[5]
    loose_col = np.where((g > 0.97)[..., None], ramp[6], ramp[4])
    col = np.where(loose[..., None], loose_col, col)
    m = inside | loose
    f.paint(m, col, group=group, outline=False, lines=lines)
    return inside


def rising_motes(f, t, sources, mats, count=10, rise=26.0, spread=6.0, trips=1):
    """Grains escaping off the dust, climbing and fading. Whole trips a loop."""
    for k in range(count):
        sx, sy = sources[k % len(sources)]
        u = (t * trips + k / count + 0.13 * k) % 1.0
        x = (
            sx
            + spread * math.sin(math.tau * (k * 0.37))
            + 2.5 * math.sin(math.tau * (u * 1.5 + k * 0.21)) * u
        )
        y = sy - u * rise
        mat = mats[min(len(mats) - 1, int(u * len(mats)))]
        if u < 0.92 and not (u > 0.6 and k % 2):
            f.pixels([(x, y)], mat, outline=False, lines=False)


MOTE = [
    Material(["#8d6cc4"], rim=False, ambient=1.0, dither=0),
    Material(["#634096"], rim=False, ambient=1.0, dither=0),
    Material(["#3e2860"], rim=False, ambient=1.0, dither=0),
    Material(["#2a1a42"], rim=False, ambient=1.0, dither=0),
]


# -- the bare idle ----------------------------------------------------------------


def frame_bare(t: float) -> Canvas:
    f = Canvas(
        size=space.size, style=Style(rim="#a48cff", rim_strength=0.5, outline="#05030a")
    )
    br = math.sin(math.tau * t)  # one slow breath a loop
    # the head keeps reforming: it drifts, swells and slumps
    hx = 68 + 1.5 * wave(t, 1, 0.1) + 0.8 * wave(t, 2, 0.4)
    hy = 66 + 1.5 * wave(t, 1, 0.35)
    hr = 5.8 + 1.2 * wave(t, 2, 0.2)
    # shoulders bulge out and sink back, one then the other
    sl = 4.0 + 2.2 * max(0.0, wave(t, 1, 0.0))
    sr = 4.0 + 2.2 * max(0.0, wave(t, 1, 0.5))
    lean = 1.5 * wave(t, 1, 0.25)
    body = smin(
        seg((66 + lean, 84), (66, 110), 7.0 + 0.6 * br, 6.0),
        blob((66, 121), 13 + 1.5 * wave(t, 2, 0.6), 6.5),
        blob((58 + lean, 80 - sl * 0.2), sl + 1, sl * 0.8),
        blob((74 + lean, 79 - sr * 0.2), sr + 1, sr * 0.8),
        # lobes of dust slumping off the sides, coming and going
        blob((57 + 3 * wave(t, 1, 0.7), 98 + 4 * wave(t, 1, 0.9)), 4.5, 6.5),
        blob((76 + 2 * wave(t, 1, 0.2), 102 + 3 * wave(t, 1, 0.45)), 4, 5.5),
        k=3.0,
    )
    head = smin(
        blob((hx, hy), hr, hr * 1.15),
        seg((hx - 1, hy + 3), (66 + lean, 78), 2.5, 3.5),
        k=1.5,
    )
    d = smin(body, head, k=1.6)
    # loose all over, looser up top, where it climbs off
    amp = 2.2 + 1.4 * np.clip((90 - space.geometry.yy) / 26, 0, 1)
    # a faint, wider haze behind, a slower churn
    back = smin(seg((66, 84), (66, 118), 7, 10), blob((66, 70), 4, 6), k=4.0)
    dust_body(
        f,
        back,
        (t + 0.5) % 1.0,
        4.0,
        FAR_DUST,
        "haze",
        halo=0.2,
        bright=-0.1,
        holes=0.45,
        lines=False,
    )
    rising_motes(
        f,
        t,
        [(62, 70), (70, 64), (58, 82), (75, 78)],
        MOTE,
        count=6,
        rise=20,
        spread=8,
        trips=1,
    )
    dust_body(
        f,
        d,
        t,
        amp,
        DUST,
        "body",
        halo=0.16,
        eddies=[(64, 97, 11, 1), (69, 112, 8, -1), (66, 80, 7, 1)],
        lines=False,
    )
    # motes escaping the crown and the shoulders, climbing and fading
    rising_motes(
        f,
        t,
        [(hx, hy - hr), (58, 76), (75, 75), (66, 70)],
        MOTE,
        count=14,
        rise=30,
        spread=5,
        trips=1,
    )
    # dust sliding out over the ground and back
    rising_motes(
        f,
        (t * 2) % 1.0,
        [(52, 124), (80, 124), (58, 126), (75, 126)],
        MOTE[1:],
        count=6,
        rise=6,
        spread=4,
        trips=1,
    )
    return f


# -- the masked idle --------------------------------------------------------------

EMBER = {
    "white": Material(["#ffffff"], emissive=True),
    "pale": Material(["#ffd6dc"], emissive=True),
    "red": Material(["#ff3a52"], emissive=True),
    "crimson": Material(["#b0182e"], emissive=True),
    "dim": Material(["#5e0c1e"], rim=False, ambient=1.0, dither=0),
}

_frng = np.random.default_rng(11)
# each fleck: kind, the height it starts at, radius of its circle, trips a
# loop round the body, rise a loop, phase, colour heat
FLECKS = []
for i in range(24):
    kind = ["dot", "shard", "dot", "thread", "dot", "shard"][i % 6]
    FLECKS.append(
        dict(
            kind=kind,
            y0=_frng.uniform(90, 128),
            r=_frng.uniform(11, 22),
            orbit=(1 if i % 3 else 2) * (1 if i % 2 else -1),
            rise=_frng.uniform(26, 44),
            ph=(i * 0.618) % 1.0,
            heat=_frng.uniform(0.15, 1),
            tilt=_frng.uniform(-0.3, 0.3),
        )
    )


def fleck_at(fl, u):
    a = math.tau * (u * fl["orbit"] + fl["ph"] * 3)
    x = 67 + fl["r"] * math.sin(a)
    y = (
        fl["y0"]
        - u * fl["rise"]
        + fl["r"] * fl["tilt"] * math.cos(a)
        + 1.0 * math.sin(math.tau * (u * 2 + fl["ph"]))
    )
    return a, x, y


def fleck_mat(fl, life):
    heat = fl["heat"] * life
    if life < 0.25:
        return EMBER["dim"]
    if heat > 0.75:
        return EMBER["white"]
    if heat > 0.55:
        return EMBER["pale"]
    if heat > 0.3:
        return EMBER["red"]
    return EMBER["crimson"]


def draw_flecks(f, t, front_pass):
    """Flecks, shards and threads rising slowly on the air and circling the
    body: drawn behind it while they pass round the back."""
    for fl in FLECKS:
        u = (t + fl["ph"]) % 1.0
        a, x, y = fleck_at(fl, u)
        if (math.cos(a) > 0) != front_pass:
            continue
        life = math.sin(math.pi * u)
        if life < 0.1:
            continue
        mat = fleck_mat(fl, life)
        if not front_pass and mat is EMBER["white"]:
            mat = EMBER["pale"]
        if fl["kind"] == "dot":
            f.pixels([(x, y)], mat, group="fleck")
        elif fl["kind"] == "shard":
            # a sliver turning as it climbs: flat, then on its edge
            turn = int((u * 6 + fl["ph"] * 4) % 3)
            off = [(1, -1), (1, 0), (0, -1)][turn]
            f.pixels([(x, y), (x + off[0], y + off[1])], mat, group="fleck")
            if turn == 0 and life > 0.5:
                f.pixels([(x - 1, y + 1)], EMBER["crimson"], group="fleck")
        else:
            # a thread: a short curl trailing below it, cooling down its length
            pts = []
            for j in range(7):
                _, xj, yj = fleck_at(fl, u - j * 0.012)
                pts.append(
                    (xj, yj + 0.35 * j + 0.8 * math.sin(j * 1.3 + math.tau * u * 3))
                )
            for j in range(6):
                m = mat if j < 2 else EMBER["crimson"] if j < 4 else EMBER["dim"]
                a0, b0 = pts[j], pts[j + 1]
                n = int(max(abs(b0[0] - a0[0]), abs(b0[1] - a0[1]))) + 1
                f.pixels(
                    [
                        (
                            a0[0] + (b0[0] - a0[0]) * k / n,
                            a0[1] + (b0[1] - a0[1]) * k / n,
                        )
                        for k in range(n)
                    ],
                    m,
                    group="fleck",
                )


def frame(t: float) -> Canvas:
    f = Canvas(
        size=space.size, style=Style(rim="#a48cff", rim_strength=0.5, outline="#05030a")
    )
    breath = (1 - math.cos(math.tau * t)) / 2
    s = round(breath)  # the upper body sinks a pixel on the exhale
    head = (71, 67 + s)
    chest = (67, 80 + s)
    pelvis = (65, 97)
    nsh, fsh = (62, 78 + s), (72, 77 + s)
    # far side: the lead arm up in guard, the lead leg forward
    felb = (78, 88 + s)
    fhand = (83, 81 + s + round(0.5 + 0.5 * wave(t, 2, 0.3)))
    fknee, fank = (72, 110), (75, 123)
    # near side: the rear arm low by the hip, the rear leg braced back
    nelb = (55, 88 + s)
    nhand = (56, 98 + s + round(0.5 + 0.5 * wave(t, 2, 0.7)))
    nknee, nank = (60, 111), (57, 123)

    far = smin(
        seg(fsh, felb, 2.6, 2.1),
        seg(felb, fhand, 2.1, 1.5),
        seg((68, 98), fknee, 3.4, 2.6),
        seg(fknee, fank, 2.6, 1.7),
        blob((78, 125), 4.0, 2.2),
        k=1.2,
    )
    trunk = smin(
        seg(chest, pelvis, 6.4, 4.4),
        seg((nsh[0] + 1, nsh[1]), (fsh[0] - 1, fsh[1]), 3.4, 3.4),
        seg((chest[0] + 1, chest[1] - 5), (head[0] - 2, head[1] + 4), 2.6, 2.4),
        blob((head[0] - 2, head[1] - 0.5), 5.6, 6.4),
        seg((63, 98), nknee, 3.6, 2.8),
        seg(nknee, nank, 2.8, 1.8),
        blob((56, 125), 4.2, 2.2),
        k=1.6,
    )
    narm = smin(seg(nsh, nelb, 2.8, 2.2), seg(nelb, nhand, 2.2, 1.6), k=1.0)
    # grainy all over, coming apart at the hands, the feet and the crown
    loose = np.maximum.reduce(
        [
            near(fhand, 6),
            near(nhand, 6),
            near((77, 127), 9) * 1.2,
            near((56, 127), 9) * 1.2,
            near((head[0] - 6, head[1] - 6), 7) * 0.9,
        ]
    )
    amp = 0.9 + 2.8 * loose

    draw_flecks(f, t, front_pass=False)
    # dust being drawn in to the body: faint motes spiralling inward
    for k in range(8):
        u = (t * 2 + k / 8) % 1.0
        a = math.tau * (k * 0.31 + u * 0.5)
        r = 20 * (1 - u) + 5
        x, y = (
            67 + r * math.sin(a),
            96 + 0.6 * r * math.cos(a) - 6 * math.sin(math.tau * k / 8),
        )
        if u < 0.85:
            f.pixels([(x, y)], MOTE[2 - min(2, int(u * 3))], outline=False, lines=False)
    common = dict(halo=0.1, swirl=0.1, holes=0.1)
    dust_body(f, far, t, amp, FAR_DUST, "far", bright=0.02, **common)
    dust_body(
        f,
        trunk,
        (t + 0.37) % 1.0,
        amp,
        DUST,
        "trunk",
        bright=0.1,
        eddies=[(66, 90, 7, 1)],
        **common,
    )
    dust_body(f, narm, (t + 0.71) % 1.0, amp, DUST, "narm", bright=0.14, **common)
    # a few grains still slipping off the crown and the hands
    rising_motes(
        f,
        t,
        [(head[0] - 6, head[1] - 6), fhand, nhand, (head[0] - 7, head[1])],
        MOTE,
        count=8,
        rise=14,
        spread=2,
        trips=1,
    )
    draw_mask(f, head, t, flare(t))
    draw_flecks(f, t, front_pass=True)
    return f
