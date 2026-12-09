"""S — The Shade, scarf of light.

J's wraith of smoke and its cracked obsidian mask, standing tall now: chin
down, shoulders broad, fists loose, the weight shifting from foot to foot.
Its trail of light has become a scarf: a band of six fine strands, white-hot
at their cores and cooling to crimson, wound once round the neck and
streaming far back in a strong wind, the strands drawing apart along it
until its loose end frays into separate threads and sparks.
"""

import math

from art.motion import pulse, wave
from tinyworld import Canvas, Material, Style

from .space import space

TITLE = "The Shade, scarf of light"
FRAMES = 64
FPS = 24

SMOKE = Material(
    ["#06040b", "#0c0915", "#151022", "#201833", "#2e2347"],
    line="#030206",
    dither=0.02,
    ambient=0.15,
)
SMOKE_NEAR = Material(
    ["#0a0712", "#120e1e", "#1d162e", "#2a2042", "#3b2e5a"],
    line="#030206",
    dither=0.02,
    ambient=0.18,
)
SMOKE_DEEP = Material(
    ["#040308", "#08060f", "#0f0b19", "#171126"],
    line="#020104",
    dither=0.02,
    ambient=0.1,
)
WISP = [
    Material(["#3b2f5c", "#54437e"], rim=False, ambient=0.6, dither=0),
    Material(["#2b2244", "#3a2e58"], rim=False, ambient=0.6, dither=0),
    Material(["#161122", "#1e172e"], rim=False, ambient=0.6, dither=0),
]
GLASS = Material(
    ["#030308", "#07080f", "#0c0e1c", "#13182e", "#1d2546", "#2c3864"],
    line="#020206",
    dither=0.0,
    ambient=0.0,
)
GLASS_HI = Material(
    ["#06060c", "#0b0d1a", "#12162a", "#1b2240", "#283460", "#3c4c86"],
    line="#020206",
    dither=0.0,
    ambient=0.0,
)
EDGE = Material(["#8a8fd8"], rim=False, ambient=1.0, dither=0.0)
CRACK = [
    Material(["#8e1a2c"], emissive=True),
    Material(["#e0405a"], emissive=True),
    Material(["#fff0f2"], emissive=True),
]
KNUCKLE = Material(["#a81e34"], emissive=True)
KNUCKLE_HOT = Material(["#ff6a7c"], emissive=True)
TRAIL = [
    Material(["#ffffff"], emissive=True),
    Material(["#ffe4e8"], emissive=True),
    Material(["#ffa8b4"], emissive=True),
    Material(["#f05a70"], emissive=True),
    Material(["#c42240"], emissive=True),
    Material(["#7e1028"], emissive=True),
]


def line_px(a, b):
    """The pixels along a straight line, one per step of its longer axis."""
    n = int(max(abs(b[0] - a[0]), abs(b[1] - a[1]))) + 1
    return [
        (
            a[0] + (b[0] - a[0]) * i / max(1, n - 1) + 0.5,
            a[1] + (b[1] - a[1]) * i / max(1, n - 1) + 0.5,
        )
        for i in range(n)
    ]


def flare(t):
    """The eye-crack flares twice a loop, once hard."""
    return max(pulse(t, 0.18, 0.05), 0.6 * pulse(t, 0.66, 0.05))


def wisps(f: Canvas, t, emitters):
    """Smoke shed off the body's edges: each wisp born on an emitter, rising
    back and up, curling, shrinking and cooling. Whole trips a loop."""
    for k, (ex, ey, trips, ph, reach) in enumerate(emitters):
        for j in range(2):
            u = (t * trips + ph + j * 0.5) % 1.0
            curl = math.sin(math.tau * (u * 1.2 + k * 0.37)) * 2.5 * u
            x = ex - u * reach * 0.8 + curl
            y = ey - u * reach
            r = 2.3 * (1 - u) + 0.5
            mat = WISP[min(2, int(u * 3))]
            tail = (x + 1.2 + curl * 0.3, y + 2.2)
            if u < 0.9:
                f.capsule(
                    tail, (x, y), r * 0.7, mat, end_radius=r, lines=False, outline=False
                )


def licks(f, t, spots, mat):
    """Tongues of smoke streaming back off a body's edges, flickering."""
    for x0, y0, h, ph in spots:
        lift = 1.0 * math.sin(math.tau * (t * 2 + ph))
        tip = (x0 - h, y0 - 2 + lift + 0.6 * math.sin(math.tau * (t * 4 + ph)))
        f.polygon(
            [(x0 + 0.5, y0 - 1.5), (x0 + 1, y0 + 1.5), tip],
            mat,
            normal=(-0.3, -0.6, 1),
            group="licks",
        )


SCARF = [  # from the hot core out to the cooled tip
    Material(["#ffffff"], emissive=True),
    Material(["#fff1f3"], emissive=True),
    Material(["#ffc4cc"], emissive=True),
    Material(["#ff8c9c"], emissive=True),
    Material(["#f0506a"], emissive=True),
    Material(["#c42240"], emissive=True),
    Material(["#8e1430"], emissive=True),
    Material(["#5a0c22"], emissive=True),
]
STRANDS = 5
SOLE = Material(["#020104"], rim=False, ambient=1.0, dither=0)
INSTEP = Material(["#4a3b70"], rim=False, ambient=1.0, dither=0)


def heat(u, k):
    """The scarf's colour a fraction `u` along it, for strand k: the two
    middle strands burn white longest, the outer ones cool first."""
    core = 1.0 - abs(k - (STRANDS - 1) / 2) / ((STRANDS - 1) / 2)  # 1 in the middle
    v = 0.08 + u * 0.95 - 0.2 * core + 0.16 * (1 - core)
    return SCARF[min(len(SCARF) - 2, max(0, int(v * (len(SCARF) - 1))))]


def stroke(f, pts, mat_of, group, step=0.45):
    """A 1 px line through `pts`, sampled finely so it never breaks; the
    colour of each pixel is `mat_of(u)` along it."""
    seen = {}
    total = len(pts) - 1
    for i in range(total):
        (x0, y0), (x1, y1) = pts[i], pts[i + 1]
        n = max(1, int(math.hypot(x1 - x0, y1 - y0) / step))
        for j in range(n):
            s = j / n
            px, py = (
                int(math.floor(x0 + (x1 - x0) * s)),
                int(math.floor(y0 + (y1 - y0) * s)),
            )
            seen.setdefault((px, py), (i + s) / total)
    by_mat = {}
    for (px, py), u in seen.items():
        m = mat_of(u)
        if m is not None:
            by_mat.setdefault(id(m), (m, []))[1].append((px + 0.5, py + 0.5))
    for m, ps in by_mat.values():
        f.pixels(ps, m, group=group)


def scarf_tail(f, root, t, length, strands, lift, amp, phase, group, spread=2.2):
    """One end of the scarf streaming back from `root`: a centre line rising
    back on the wind, a travelling wave down it growing toward the end, the
    strands set apart across it and drawing further apart with distance,
    each running a little ahead of the last so the end comes apart."""
    n = 26
    centre, normals = [], []
    for i in range(n + 1):
        u = i / n
        x = root[0] - u * length
        y = root[1] - u * lift - u * u * lift * 0.4
        y += amp * u**1.3 * math.sin(math.tau * (t * 2 - u * 1.7 + phase))
        y += 0.8 * amp * u * u * math.sin(math.tau * (t * 3 - u * 2.6 + phase * 1.7))
        centre.append((x, y))
    for i in range(n + 1):
        a = centre[max(0, i - 1)]
        b = centre[min(n, i + 1)]
        dx, dy = b[0] - a[0], b[1] - a[1]
        d = math.hypot(dx, dy) or 1
        normals.append((-dy / d, dx / d))
    ends = []
    for k in range(strands):
        off = k - (strands - 1) / 2
        pts = []
        for i in range(n + 1):
            u = i / n
            gap = 2.0 + spread * u * u
            # each strand flutters on its own phase, more so toward the end
            flut = (
                1.4 * u**2.2 * math.sin(math.tau * (t * 3 - u * 3.1 + k * 0.23 + phase))
            )
            o = off * gap + flut
            cx, cy = centre[i]
            nx, ny = normals[i]
            pts.append((cx + nx * o, cy + ny * o))
        # strands end at different lengths; the outer ones break up first
        stop = 1.0 - 0.07 * abs(off) - 0.05 * ((k * 3) % strands) / strands
        frays = max(0.0, stop - 0.12)

        def mat_of(u, k=k, stop=stop, frays=frays):
            if u > stop:
                return None
            if u > frays:
                # the fraying end: dashes running down the strand with the wave
                if math.sin(math.tau * (u * 14 - t * 6 + k * 0.4)) < -0.35:
                    return None
            return heat(u, k)

        stroke(f, pts, mat_of, group)
        tip = pts[int(stop * n)]
        ends.append((tip, normals[int(stop * n)], k))
    return ends


def sparks(f, ends, t, seed):
    """Sparks shed off the frayed ends, drifting back and up on the wind,
    cooling as they go. Whole trips a loop."""
    for (x0, y0), _, k in ends:
        for j in range(2):
            u = (t * 2 + (k * 0.37 + j * 0.5 + seed) % 1.0) % 1.0
            x = x0 - u * 12 - j * 2
            y = y0 - u * 5 + 2.0 * math.sin(math.tau * (u + k * 0.31 + seed))
            mat = SCARF[min(len(SCARF) - 1, 3 + int(u * 5))]
            if u < 0.85:
                f.pixels([(x, y)], mat)


def foot(f, ax, mat, group, far=False):
    """A foot in three-quarters, pointing right: a narrow ankle, the instep
    sloping down to a toe cap, a heel kicked back, a dark sole."""
    y = 126
    pts = [
        (ax - 1.5, y - 7),  # back of the ankle
        (ax + 1.5, y - 7),  # front of the ankle
        (ax + 2.5, y - 4.5),  # instep
        (ax + 6.5, y - 2.6),  # top of the toe cap
        (ax + 8.6, y - 1.4),  # the toe
        (ax + 8.6, y),
        (ax - 2.6, y),
        (ax - 3.2, y - 1.8),  # heel
        (ax - 2.4, y - 4),
    ]
    f.polygon(pts, mat, normal=(0.0, -0.55, 1), bulge=0.5, group=group)
    # the sole: a dark band under the toe and heel, raised at the arch
    f.polygon(
        [(ax + 3.5, y - 1), (ax + 8.6, y - 1), (ax + 8.6, y), (ax + 3.5, y)],
        SOLE,
        group=group,
        lines=False,
    )
    f.polygon(
        [(ax - 3, y - 1), (ax + 0.5, y - 1), (ax + 0.5, y), (ax - 3, y)],
        SOLE,
        group=group,
        lines=False,
    )
    if not far:
        # the lit ridge of the instep, ankle to toe
        f.pixels(
            [
                (ax + 1.5, y - 6.5),
                (ax + 2.5, y - 4.5),
                (ax + 3.5, y - 3.5),
                (ax + 4.5, y - 3.5),
                (ax + 5.5, y - 2.5),
            ],
            INSTEP,
            group=group,
        )


def frame(t: float) -> Canvas:
    f = Canvas(
        size=space.size, style=Style(rim="#9c86ff", rim_strength=0.5, outline="#030207")
    )
    breath = (1 - math.cos(math.tau * t * 2)) / 2
    sink = round(breath)  # the upper body sinks a pixel on the exhale
    shift = round(
        0.5 + 0.5 * wave(t, 1, 0.1)
    )  # the weight rocks a pixel forward and back
    sway = wave(t, 1)

    # standing tall: hips high, shoulders broad, the head carried low and forward
    sy = 74 + sink
    bx = shift
    nsh = (60 + bx, sy + 1)
    fsh = (75 + bx, sy)
    hx, hy = 72 + bx, 64 + sink  # middle of the head, chin down

    wisps(
        f,
        t,
        [
            (58 + bx, sy, 2, 0.0, 13),
            (62 + bx, sy - 2, 2, 0.31, 14),
            (57 + bx, sy + 9, 2, 0.62, 11),
        ],
    )

    # the scarf's ends stream back behind everything
    knot = (61 + bx, sy - 1)
    ends = scarf_tail(f, knot, t, 58, STRANDS, 12, 4.2, 0.0, "scarf", spread=1.8)
    ends += scarf_tail(
        f, (knot[0] + 1, knot[1] + 5), t, 32, 3, 1, 2.4, 0.37, "scarf2", spread=1.2
    )
    sparks(f, ends, t, 0.13)
    # the back of the wrap, round the neck behind the head
    stroke(
        f,
        [(knot[0], knot[1] - 1), (hx - 2, sy - 4), (hx + 3, sy - 3)],
        lambda u: SCARF[3],
        "wrapback",
    )

    # far (lead) leg, a half step forward, nearly straight
    f.capsule((69 + bx, 94), (72, 108), 3.4, SMOKE_DEEP, end_radius=2.8, group="farleg")
    f.capsule((72, 108), (73, 120), 2.8, SMOKE_DEEP, end_radius=1.8, group="farleg")
    foot(f, 73.5, SMOKE_DEEP, "farfoot", far=True)

    # far arm: the lead fist loose, forward of the hip
    felb = (77 + bx, sy + 10)
    ffist = (80 + bx, sy + 18 + round(0.5 + 0.5 * wave(t, 2, 0.3)))
    f.capsule(fsh, felb, 2.7, SMOKE_DEEP, end_radius=2.2, group="farm")
    f.capsule(felb, ffist, 2.2, SMOKE_DEEP, end_radius=2.0, group="farm")
    f.ellipse((ffist[0] + 0.5, ffist[1] + 0.5), (2.5, 2.6), SMOKE_DEEP, group="farm")
    f.pixels(
        [(ffist[0] + 2.5, ffist[1] - 0.5 + i) for i in range(3)], KNUCKLE, group="farm"
    )
    licks(f, t, [(felb[0] - 1, felb[1] + 1, 4, 0.4)], SMOKE_DEEP)

    # torso: a broad chest tapering to a narrow waist, fraying at the back
    body = [
        (nsh[0] - 1, sy - 1),
        (fsh[0] + 2, sy - 2),
        (fsh[0] + 3, sy + 4),
        (fsh[0] - 1, sy + 11),
        (70 + bx, 90),
        (71 + bx, 97),
        (61 + bx, 97),
        (62 + bx, 90),
        (nsh[0] + 1, sy + 11),
        (nsh[0] - 3, sy + 4),
    ]
    f.polygon(body, SMOKE, normal=(-0.15, -0.25, 1), bulge=0.9, group="torso")
    # the chest's planes, cut faintly in the smoke
    f.pixels(
        [(66 + bx, sy + 4 + i) for i in range(6)],
        Material(["#0a0712"], rim=False, ambient=1.0, dither=0),
        group="torso",
    )
    f.pixels(
        [(60 + bx + i, sy + 8 + (i > 2)) for i in range(5)]
        + [(68 + bx + i, sy + 9 - (i > 2)) for i in range(5)],
        Material(["#0a0712"], rim=False, ambient=1.0, dither=0),
        group="torso",
    )
    for k, (x0, y0, h, ph) in enumerate(
        (
            (nsh[0] - 3, sy + 1, 7, 0.0),
            (nsh[0] - 1, sy + 7, 5, 0.3),
            (60 + bx, 90, 5, 0.6),
        )
    ):
        lean = -2 - 1.2 * math.sin(math.tau * (t * 2 + ph))
        tip = (x0 - 3 + lean, y0 - h + 0.8 * math.sin(math.tau * (t * 4 + ph)))
        f.polygon(
            [(x0 - 1, y0 + 2.5), (x0 + 3, y0 + 1.5), tip],
            SMOKE,
            normal=(-0.3, -0.5, 1),
            group="torso",
        )
    for k in range(4):
        u = (t * 2 + k / 4) % 1.0
        x = 63 + bx + k * 2.2 + 1.5 * math.sin(math.tau * (u + k * 0.3))
        y = 95 - u * 17
        f.capsule(
            (x, y + 1.5), (x - 0.5, y - 1), 0.6, WISP[1], group="torso", outline=False
        )

    # near (rear) leg, the weight on it, straight
    f.capsule(
        (62 + bx, 94), (59, 108), 3.6, SMOKE_NEAR, end_radius=3.0, group="nearleg"
    )
    f.capsule((59, 108), (58, 120), 3.0, SMOKE_NEAR, end_radius=1.9, group="nearleg")
    foot(f, 58.5, SMOKE_DEEP, "nearfoot")

    # near arm: hanging loose, the fist by the thigh
    nelb = (56 + bx + 0.3 * sway, sy + 11)
    nfist = (58 + bx, sy + 20 + round(0.5 + 0.5 * wave(t, 2, 0.8)))
    f.capsule(nsh, nelb, 3.0, SMOKE_NEAR, end_radius=2.4, group="narm")
    f.capsule(nelb, nfist, 2.4, SMOKE_NEAR, end_radius=2.2, group="narm")
    f.ellipse((nfist[0] + 0.3, nfist[1] + 0.8), (2.7, 2.8), SMOKE_NEAR, group="narm")
    hot = flare(t) > 0.5
    f.pixels(
        [(nfist[0] + 2, nfist[1] + i) for i in range(3)],
        KNUCKLE_HOT if hot else KNUCKLE,
        group="narm",
    )
    licks(f, t, [(nelb[0] - 1, nelb[1] + 1, 5, 0.2), (57, 113, 4, 0.55)], SMOKE_NEAR)

    # the head: a cowl of smoke, flames of it streaming back off the crown
    f.capsule((hx - 3, hy + 4), (hx - 3, hy + 10), 3.0, SMOKE, group="torso")
    f.ellipse((hx - 1.5, hy), (6.0, 6.5), SMOKE, group="head")
    # the mask, tilted chin down: angular, pointed at the chin, cut in facets
    brow = [
        (hx - 2, hy - 7),
        (hx + 4, hy - 6),
        (hx + 7, hy - 2),
        (hx + 1, hy - 1),
        (hx - 2, hy - 3),
    ]
    front = [
        (hx + 7, hy - 2),
        (hx + 7.5, hy + 2),
        (hx + 5, hy + 7),
        (hx + 1, hy + 10),
        (hx + 1, hy + 4),
        (hx + 1, hy - 1),
    ]
    cheek = [
        (hx - 2, hy - 3),
        (hx + 1, hy - 1),
        (hx + 1, hy + 4),
        (hx + 1, hy + 10),
        (hx - 2, hy + 7),
        (hx - 3, hy + 1),
    ]
    f.polygon(brow, GLASS_HI, normal=(-0.4, -0.9, 0.6), group="mask")
    f.polygon(cheek, GLASS_HI, normal=(-0.8, -0.1, 0.7), group="mask")
    f.polygon(front, GLASS, normal=(0.7, 0.3, 0.6), group="mask")
    rim = (
        line_px((hx - 2, hy - 7), (hx + 4, hy - 6))
        + line_px((hx + 4, hy - 6), (hx + 6, hy - 3))
        + line_px((hx - 2, hy - 6), (hx - 3, hy + 1))
    )
    f.pixels(rim, EDGE, group="mask")
    ridge = [(hx + 1, hy - 1 + i) for i in range(6)] + [
        (hx + 2, hy - 2),
        (hx + 3, hy - 3),
        (hx + 4, hy - 4),
    ]
    f.pixels(ridge, EDGE, group="mask")
    g = int(((t * 2) % 1.0) * 14)
    if g < len(ridge):
        f.pixels([ridge[g]], Material(["#f4f2ff"], emissive=True), group="mask")
    fl = flare(t)
    cm = CRACK[2] if fl > 0.55 else CRACK[1] if fl > 0.12 else CRACK[0]
    eye = [(hx + 3, hy - 1), (hx + 4, hy - 1), (hx + 5, hy - 1), (hx + 6, hy - 2)]
    crack = [
        (hx + 5, hy - 3),
        (hx + 5, hy - 4),
        (hx + 6, hy - 5),
        (hx + 3, hy),
        (hx + 3, hy + 1),
        (hx + 2, hy + 2),
        (hx + 3, hy + 3),
        (hx + 2, hy + 4),
        (hx + 2, hy + 5),
    ]
    f.pixels(crack, cm, group="mask")
    f.pixels(
        eye,
        CRACK[2] if fl > 0.12 else Material(["#ff9aa8"], emissive=True),
        group="mask",
    )

    # the front of the wrap, three strands sagging round the throat
    for k in range(3):
        y0 = sy - 3 + 2 * k
        pts = [(hx - 6, y0 - 1), (hx - 3, y0 + 1), (hx, y0 + 1.5), (hx + 2.5, y0)]
        stroke(f, pts, lambda u, k=k: SCARF[(2, 3, 4)[k] + (u > 0.65)], "wrapfront")
    return f
