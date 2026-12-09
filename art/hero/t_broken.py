"""T — The Broken Mask.

J's wraith of living smoke, wounded: a piece of its obsidian mask is gone
at the temple, and out of the break the light that lives inside it pours
back on the air in many fine strands, white-hot at the wound and cooling to
deep red, rippling and shedding sparks. Shards of the mask float off the
break, turning slowly. The smoke has more form now (a deltoid, a chest, a
forearm suggested in it), and two cracks in the chest leak thinner strands
of the same light. Low and coiled, mysterious, wounded, divine.
"""

import math

from art.motion import pulse, wave
from tinyworld import Canvas, Material, Style

from .space import space

TITLE = "The Broken Mask"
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


# The light along a strand, from the wound outward: a white-hot core for a
# couple of pixels, then pink, red, crimson and a dying wine at the tips.
GRADE = [
    (0.04, Material(["#ffffff"], emissive=True)),
    (0.12, Material(["#ffd9df"], emissive=True)),
    (0.28, Material(["#ff97a7"], emissive=True)),
    (0.48, Material(["#f2566d"], emissive=True)),
    (0.68, Material(["#c8233f"], emissive=True)),
    (0.86, Material(["#8c1430"], emissive=True)),
    (1.01, Material(["#5a0d22"], emissive=True)),
]
WOUND = Material(["#2a0610", "#4a0b1a", "#6e1226"], emissive=True)


def grade(u, start=0.0):
    u = start + u * (1 - start)
    for edge, mat in GRADE:
        if u < edge:
            return mat
    return GRADE[-1][1]


def strand_path(root, t, base, length, amp, cyc, ph, rise=0.0):
    """A strand's points from its root: swept back along `base` (degrees),
    a travelling wave running down it so it ripples like a thread in a
    current, the far end lifted by `rise` per unit."""
    pts = [root]
    n = max(6, int(length))
    step = length / n
    for i in range(1, n + 1):
        u = i / n
        ang = math.radians(base) + amp * u * math.sin(
            math.tau * (t * cyc - u * 1.5 + ph)
        )
        ang += 0.12 * u * math.sin(math.tau * (t * 1 - u * 0.6 + ph * 1.7))
        x, y = pts[-1]
        pts.append((x + step * math.cos(ang), y - step * math.sin(ang) - rise * step))
    return pts


def strand_pixels(pts):
    """The pixels of a polyline, one per step of its longer axis, with the
    corner of every L-shaped step taken out so the line stays one pixel
    thin on its diagonals."""
    out = []
    for i in range(len(pts) - 1):
        (x0, y0), (x1, y1) = pts[i], pts[i + 1]
        n = max(1, int(math.ceil(max(abs(x1 - x0), abs(y1 - y0)))))
        for s in range(n):
            k = s / n
            p = (
                int(math.floor(x0 + (x1 - x0) * k)),
                int(math.floor(y0 + (y1 - y0) * k)),
            )
            if not out or out[-1] != p:
                out.append(p)
    clean = []
    for i, p in enumerate(out):
        if 0 < i < len(out) - 1:
            a, b = out[i - 1], out[i + 1]
            if abs(a[0] - b[0]) == 1 and abs(a[1] - b[1]) == 1:
                continue  # the corner of an L
        clean.append(p)
    return clean


def draw_strand(f, pts, t, start=0.0, thick=0.0, ph=0.0, group="light"):
    """A strand a pixel wide (two near its root where `thick` says), graded
    from the wound; its last stretch breaks into long dashes sliding
    outward, so the light reads as rushing past."""
    px = strand_pixels(pts)
    n = max(1, len(px) - 1)
    for i, (x, y) in enumerate(px):
        u = i / n
        if u > 0.74:
            d = (i / 6.0 - t * 8 + ph) % 1.0
            if d < 0.3:
                continue
        f.pixels([(x + 0.5, y + 0.5)], grade(u, start), group=group)
        if thick and u < thick:
            f.pixels(
                [(x + 0.5, y + 1.5)], grade(min(1.0, u + 0.15), start), group=group
            )


def sparks(f, t, paths, count, seed):
    """Sparks shed off the strands: each leaves a point of its strand and
    drifts back and up, cooling, on whole trips a loop."""
    for k in range(count):
        h = math.sin((k + 1) * 12.9898 + seed * 78.233) * 43758.5453
        r = h - math.floor(h)
        pts = paths[k % len(paths)]
        trips = 1 + (k % 2)
        u = (t * trips + r) % 1.0
        i0 = int((0.35 + 0.5 * ((r * 7.3) % 1.0)) * (len(pts) - 1))
        x0, y0 = pts[i0]
        x = x0 - u * 10
        y = y0 - u * 5 + 1.5 * math.sin(math.tau * (u + r))
        if u < 0.85:
            f.pixels([(x, y)], grade(0.35 + u * 0.65), group="light")


SHARD = Material(
    ["#07080f", "#13182e", "#283460", "#3c4c86"],
    line="#020206",
    dither=0.0,
    ambient=0.0,
)


def shards(f, t, cx, cy):
    """Three chips of the mask floating just off the break, each an uneven
    sliver turning a whole turn a loop on its own axis and bobbing."""
    specs = (
        ((-4.0, -6.0), (2.4, 1.2), 1, 0.0),
        ((-8.0, -3.5), (1.8, 1.0), -1, 0.33),
        ((-1.0, -8.5), (1.5, 0.9), 1, 0.66),
    )
    for (ox, oy), (ln, wd), spin, ph in specs:
        bob = 0.7 * math.sin(math.tau * (t + ph))
        drift = 0.7 * math.sin(math.tau * (t + ph + 0.25))
        x, y = cx + ox + drift, cy + oy + bob
        a = spin * math.tau * t + ph * math.tau
        # a sliver seen turning: its width shrinks as it turns edge-on
        w = wd * (0.35 + 0.65 * abs(math.cos(a)))
        ca, sa = math.cos(0.5 + 0.3 * math.sin(a)), math.sin(0.5 + 0.3 * math.sin(a))
        quad = [(-ln, -w * 0.4), (ln * 0.2, -w), (ln, w * 0.3), (-ln * 0.3, w)]
        pts = [(x + px * ca - py * sa, y + px * sa + py * ca) for px, py in quad]
        lit = 0.5 + 0.5 * math.cos(a)
        f.polygon(pts, SHARD, normal=(-0.6 * lit, -0.7, 0.5), group=f"shard{ph}")
        top = min(pts, key=lambda p: p[1] - p[0] * 0.3)
        f.pixels(
            [top],
            EDGE if lit > 0.4 else Material(["#4a5490"], rim=False),
            group=f"shard{ph}",
        )


NEAR_FOOT = """
....dmm.....
...dmml.....
...dmmll....
..ddmmmlh...
.dddmmmmllh.
ddddmmmmmllh
sss...sssss.
"""
FAR_FOOT = """
...dm....
..ddml...
..dmmll..
.ddmmmlh.
dddmmmmlh
sss..ssss
"""


def frame(t: float) -> Canvas:
    f = Canvas(
        size=space.size, style=Style(rim="#9c86ff", rim_strength=0.5, outline="#030207")
    )
    breath = (1 - math.cos(math.tau * t * 2)) / 2
    sink = round(breath)  # the whole upper body sinks a pixel on the exhale
    sway = wave(t, 1)

    # the coiled stance: hips low, the chest leaning out over the lead leg
    sy = 80 + sink
    nsh = (63, sy + 1)
    fsh = (75, sy)
    hx, hy = 77, 69 + sink  # middle of the head

    wisps(
        f,
        t,
        [
            (62, sy - 1, 2, 0.0, 14),
            (67, sy - 3, 2, 0.31, 15),
            (58, sy + 7, 2, 0.62, 12),
            (59, 95, 2, 0.15, 12),
            (54, 106, 2, 0.47, 10),
        ],
    )

    # the strands out of the wound, computed here and drawn after the mask
    wound = (hx - 1, hy - 5)
    specs = (
        # root offset, base angle, length, amplitude, cycles, phase, rise, white
        ((-2, -3), 160, 36, 0.26, 2, 0.00, 0.08, 0.0),
        ((-3, -2), 166, 46, 0.28, 2, 0.21, 0.05, 0.0),
        ((-3, 0), 171, 33, 0.24, 2, 0.47, 0.03, 0.10),
        ((-4, 1), 176, 42, 0.30, 2, 0.68, 0.01, 0.0),
        ((-3, 2), 182, 28, 0.22, 2, 0.12, -0.01, 0.12),
        ((-1, -3), 156, 26, 0.32, 3, 0.83, 0.10, 0.10),
        ((-4, -1), 169, 52, 0.22, 1, 0.36, 0.04, 0.0),
        ((-2, 2), 186, 22, 0.34, 3, 0.58, -0.02, 0.14),
        ((0, -3), 152, 19, 0.36, 3, 0.05, 0.12, 0.12),
    )
    paths = [
        strand_path((wound[0] + ox, wound[1] + oy), t, base, length, amp, cyc, ph, rise)
        for (ox, oy), base, length, amp, cyc, ph, rise, _ in specs
    ]

    # the chest's strands, drawn behind the body so they leave it at the
    # back of the shoulder, as if the light ran through the smoke
    chest_paths = [
        strand_path((70, sy + 1), t, 160, 30, 0.36, 2, 0.4, 0.10),
        strand_path((67, sy + 2), t, 168, 24, 0.40, 3, 0.75, 0.06),
        strand_path((68, sy + 1), t, 154, 20, 0.42, 3, 0.15, 0.13),
    ]
    for k, pts in enumerate(chest_paths):
        draw_strand(f, pts, t, start=0.18 + 0.08 * k, ph=k * 0.37, group="chestlight")

    # far (lead) leg, forward and bent
    f.capsule((68, 99), (76, 109), 3.6, SMOKE_DEEP, end_radius=2.9, group="farleg")
    f.capsule((76, 109), (77, 122), 2.9, SMOKE_DEEP, end_radius=2.0, group="farleg")
    m, c = space.geometry.stamp(
        FAR_FOOT,
        (74, 121),
        {
            "d": "#0a0712",
            "m": "#151022",
            "l": "#2a2142",
            "h": "#5a4a8e",
            "s": "#040308",
        },
    )
    f.paint(m, c, group="farleg")

    # far arm: the lead fist out front, a little below the chin
    felb = (81, sy + 9)
    ffist = (86, sy + 2 + round(0.5 + 0.5 * wave(t, 2, 0.3)))
    f.capsule(fsh, felb, 2.7, SMOKE_DEEP, end_radius=2.2, group="farm")
    f.capsule(felb, ffist, 2.2, SMOKE_DEEP, end_radius=2.0, group="farm")
    f.ellipse((ffist[0] + 0.5, ffist[1]), (2.6, 2.5), SMOKE_DEEP, group="farm")
    f.pixels(
        [(ffist[0] + 2.5, ffist[1] - 1 + i) for i in range(3)], KNUCKLE, group="farm"
    )
    licks(f, t, [(felb[0] - 1, felb[1] + 2, 5, 0.4), (73, 111, 4, 0.7)], SMOKE_DEEP)

    # torso: shoulders out over the hips, a narrow waist fraying at the back
    body = [
        (nsh[0] - 1, sy - 1),
        (fsh[0] + 2, sy - 3),
        (fsh[0] + 4, sy + 3),
        (76, sy + 10),
        (70, 95),
        (71, 102),
        (60, 102),
        (62, 95),
        (60, sy + 10),
        (nsh[0] - 3, sy + 4),
    ]
    f.polygon(body, SMOKE, normal=(-0.15, -0.25, 1), bulge=0.9, group="torso")
    # smoke licks rising off the back, part of the body
    for k, (x0, y0, h, ph) in enumerate(
        (
            (nsh[0] - 3, sy, 7, 0.0),
            (nsh[0] + 2, sy - 2, 5, 0.3),
            (58, sy + 8, 5, 0.6),
            (60, 98, 4, 0.15),
        )
    ):
        lean = -2 - 1.2 * math.sin(math.tau * (t * 2 + ph))
        tip = (x0 - 2 + lean, y0 - h + 0.8 * math.sin(math.tau * (t * 4 + ph)))
        f.polygon(
            [(x0 - 1, y0 + 2.5), (x0 + 3, y0 + 1.5), tip],
            SMOKE,
            normal=(-0.3, -0.5, 1),
            group="torso",
        )
    # faint veins of lighter smoke drifting up inside the body
    for k in range(5):
        u = (t * 2 + k / 5) % 1.0
        x = 63 + k * 2.2 + 1.5 * math.sin(math.tau * (u + k * 0.3))
        y = 100 - u * 20
        f.capsule(
            (x, y + 1.5), (x - 0.5, y - 1), 0.6, WISP[0], group="torso", outline=False
        )

    # form suggested in the smoke: the far shoulder's cap, the chest's
    # plane catching the light, a groove under it, the line of the belly
    f.ellipse(
        (fsh[0] + 1, sy + 1), (3.6, 3.0), SMOKE_NEAR, group="torso", outline=False
    )
    f.polygon(
        [
            (nsh[0] + 1, sy + 1),
            (fsh[0] + 1, sy - 1),
            (fsh[0] + 3, sy + 4),
            (73, sy + 8),
            (66, sy + 9),
            (nsh[0] + 1, sy + 6),
        ],
        SMOKE_NEAR,
        normal=(-0.35, -0.55, 1),
        bulge=0.6,
        group="torso",
        outline=False,
    )
    f.pixels(
        [(66 + i, sy + 9 + (1 if i > 4 else 0)) for i in range(7)],
        Material(["#06040b"], rim=False),
        group="torso",
        outline=False,
    )
    f.pixels(
        [(67, sy + 12 + i) for i in range(5)],
        Material(["#0a0713"], rim=False),
        group="torso",
        outline=False,
    )
    # two cracks in the chest, leaking thinner strands of the light
    fl = flare(t)
    # one crack running down from the collarbone across the chest, a short
    # branch off it, where the light is leaking out
    chest_cracks = (
        [
            (69, sy + 1),
            (70, sy + 2),
            (70, sy + 3),
            (71, sy + 4),
            (71, sy + 5),
            (72, sy + 6),
        ],
        [(71, sy + 3)],
    )
    for crack in chest_cracks:
        f.pixels(crack, CRACK[1] if fl > 0.3 else CRACK[0], group="torso")

    # near (rear) leg, braced back
    f.capsule((62, 99), (56, 110), 3.8, SMOKE_NEAR, end_radius=3.1, group="nearleg")
    f.capsule((56, 110), (55, 122), 3.1, SMOKE_NEAR, end_radius=2.1, group="nearleg")
    m, c = space.geometry.stamp(
        NEAR_FOOT,
        (51, 120),
        {
            "d": "#120e1e",
            "m": "#211933",
            "l": "#3a2e5a",
            "h": "#7a68c0",
            "s": "#07050c",
        },
    )
    f.paint(m, c, group="nearleg")

    # near arm: the rear fist cocked back by the hip
    nelb = (54 + 0.3 * sway, sy + 7)
    nfist = (55, sy + 15 + round(0.5 + 0.5 * wave(t, 2, 0.8)))
    f.capsule(nsh, nelb, 3.0, SMOKE_NEAR, end_radius=2.4, group="narm")
    f.capsule(nelb, nfist, 2.4, SMOKE_NEAR, end_radius=2.2, group="narm")
    f.ellipse((nfist[0] + 0.3, nfist[1] + 0.5), (2.8, 2.7), SMOKE_NEAR, group="narm")
    hot = flare(t) > 0.5
    f.pixels(
        [(nfist[0] + 2, nfist[1] + i) for i in range(3)],
        KNUCKLE_HOT if hot else KNUCKLE,
        group="narm",
    )

    licks(
        f,
        t,
        [(nelb[0] - 1, nelb[1] + 1, 5, 0.2), (55, 112, 5, 0.55), (52, 119, 4, 0.85)],
        SMOKE_NEAR,
    )

    # the head: a cowl of smoke, flames of it streaming back off the crown
    f.capsule((hx - 3, hy + 4), (hx - 2, hy + 10), 3.0, SMOKE, group="torso")
    f.ellipse((hx - 1.5, hy), (6.0, 6.5), SMOKE, group="head")
    for k, (ox, oy, h, ph) in enumerate(
        ((-5, -3, 9, 0.1), (-3, -5, 8, 0.45), (-6, 1, 7, 0.75))
    ):
        x0, y0 = hx + ox, hy + oy
        lift = 1.2 * math.sin(math.tau * (t * 2 + ph))
        tip = (x0 - h, y0 - 1.5 + lift + 0.6 * math.sin(math.tau * (t * 4 + ph)))
        f.polygon(
            [(x0 + 1, y0 - 2), (x0 + 2, y0 + 2.5), tip],
            SMOKE,
            normal=(-0.3, -0.6, 1),
            group="head",
        )

    # the mask over the face: angular, pointed at the chin, cut in facets
    brow = [
        (hx - 2, hy - 7),
        (hx + 4, hy - 6),
        (hx + 7, hy - 2),
        (hx + 1, hy - 1),
        (hx - 2, hy - 3),
    ]
    front = [
        (hx + 7, hy - 2),
        (hx + 8, hy + 2),
        (hx + 6, hy + 7),
        (hx + 2, hy + 10),
        (hx + 1, hy + 4),
        (hx + 1, hy - 1),
    ]
    cheek = [
        (hx - 2, hy - 3),
        (hx + 1, hy - 1),
        (hx + 1, hy + 4),
        (hx + 2, hy + 10),
        (hx - 1, hy + 7),
        (hx - 3, hy + 1),
    ]
    f.polygon(brow, GLASS_HI, normal=(-0.4, -0.9, 0.6), group="mask")
    f.polygon(cheek, GLASS_HI, normal=(-0.8, -0.1, 0.7), group="mask")
    f.polygon(front, GLASS, normal=(0.7, 0.3, 0.6), group="mask")
    # the mask's top and back edges catch the light, so it reads as a face
    rim = (
        line_px((hx - 2, hy - 7), (hx + 4, hy - 6))
        + line_px((hx + 4, hy - 6), (hx + 6, hy - 3))
        + line_px((hx - 2, hy - 6), (hx - 3, hy + 1))
    )
    f.pixels(rim, EDGE, group="mask")
    # lit ridges between the facets, a glint sliding down the main one
    ridge = [(hx + 1, hy - 1 + i) for i in range(6)] + [
        (hx + 2, hy - 2),
        (hx + 3, hy - 3),
        (hx + 4, hy - 4),
    ]
    f.pixels(ridge, EDGE, group="mask")
    g = int(((t * 2) % 1.0) * 14)
    if g < len(ridge):
        f.pixels([ridge[g]], Material(["#f4f2ff"], emissive=True), group="mask")
    # the eye-crack: one jagged line through the eye, a branch off it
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

    # the break at the temple: a jagged hole in the mask, deep red inside,
    # its broken edges catching the light
    hole = [
        (hx - 3, hy - 8),
        (hx + 1.5, hy - 7.5),
        (hx + 0.5, hy - 5.5),
        (hx + 2, hy - 4.5),
        (hx - 0.5, hy - 2.5),
        (hx - 3.5, hy - 3),
    ]
    f.polygon(hole, WOUND, normal=(0, 0, 1), group="wound")
    f.pixels(
        [(hx + 1, hy - 7), (hx + 1, hy - 5), (hx + 2, hy - 4)], EDGE, group="wound"
    )

    for k, pts in enumerate(paths):
        draw_strand(
            f, pts, t, start=specs[k][7], thick=0.2 if k in (1, 6) else 0.0, ph=k * 0.29
        )
    sparks(f, t, paths, 9, 3)
    shards(f, t, wound[0], wound[1])
    return f
