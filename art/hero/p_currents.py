"""P — Currents.

The Shade (J) standing in a wind of light. Its smoke body, cracked obsidian
mask and coiled stance are J's; around it the air itself shows: fine strands
of light, white-hot where they leave the body and cooling to crimson, peel
off the mask, the shoulders, the back, the elbows and the knees and stream
away behind it; others are picked up at the chest and the lead knee and
run back across the body, and one loops round the near forearm before it
goes. Short gusts run along the currents and sparks come off their ends. Every strand ripples on its own phase.
"""

import math

from art.motion import pulse, wave
from tinyworld import Canvas, Material, Style

from .space import space

TITLE = "Currents"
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


# A foot seen from the side, toe to the right: a narrow ankle (a), the
# instep sloping down to the toe and catching the light along its top (c),
# the body of the foot (b), a rounded heel kept in shade (e), the toe's tip
# taking the rim light (d) and a dark sole under it all (f).
FOOT = """
...abbb......
..aabbbc.....
..abbbbcc....
.eabbbbbccc..
.eebbbbbbbcd.
..fffffffff..
"""
FOOT_NEAR = {
    "a": "#2a2042",
    "b": "#1d162e",
    "c": "#3b2e5a",
    "e": "#151022",
    "d": "#6a58b0",
    "f": "#0a0712",
}
FOOT_FAR = {
    "a": "#171126",
    "b": "#0f0b19",
    "c": "#201833",
    "e": "#08060f",
    "d": "#3a2e58",
    "f": "#050309",
}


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


def trail(f: Canvas, root, t, sink):
    """The ribbon of light off the back of the mask: a chain swept back and
    a little up, a travelling wave down it, thinning to beads at its end."""
    n = 18
    pts = [root]
    length = 40.0
    for i in range(1, n + 1):
        u = i / n
        ang = (
            math.radians(168)
            - 0.35 * u
            + 0.42 * u * math.sin(math.tau * (t * 2 - u * 1.4))
        )
        ang += 0.15 * u * math.sin(math.tau * (t * 1 - u * 0.7 + 0.3))
        x, y = pts[-1]
        step = length / n
        pts.append(
            (x + step * math.cos(ang), y - step * math.sin(ang) + step * 0.35 * u)
        )
    for i in range(n):
        u = i / n
        r = 1.3 * (1 - 0.5 * u) + 0.35 * math.sin(math.tau * (t * 2 - u * 2))
        mat = heat(u * 0.9)
        if u < 0.72:
            f.capsule(
                pts[i],
                pts[i + 1],
                max(0.6, r),
                mat,
                end_radius=max(0.6, r * 0.92),
                group="trail",
            )
        else:
            # the end breaks into beads that drift apart
            if (i + int(t * 64)) % 2 == 0:
                x, y = pts[i]
                f.pixels(
                    [(x, y + 0.6 * math.sin(math.tau * (t * 3 + i * 0.4)))],
                    mat,
                    group="trail",
                )
    # a second, thinner strand beside it, out of phase
    pts2 = [(root[0], root[1] + 2)]
    for i in range(1, 13):
        u = i / 12
        ang = (
            math.radians(178)
            - 0.2 * u
            + 0.5 * u * math.sin(math.tau * (t * 2 - u * 1.6 + 0.35))
        )
        x, y = pts2[-1]
        step = 26.0 / 12
        pts2.append(
            (x + step * math.cos(ang), y - step * math.sin(ang) + step * 0.5 * u)
        )
    for i in range(12):
        u = i / 12
        mat = heat(0.22 + u * 0.78)
        f.capsule(pts2[i], pts2[i + 1], 0.75, mat, end_radius=0.7, group="trail")
    _ = sink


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


# The current's colours from where it leaves the body to its end: a few
# pixels of white-hot core, then cooling through rose to deep crimson.
HEAT = [
    (0.03, TRAIL[4]),
    (0.06, TRAIL[2]),
    (0.09, TRAIL[1]),
    (0.14, TRAIL[0]),
    (0.21, TRAIL[1]),
    (0.33, TRAIL[2]),
    (0.52, TRAIL[3]),
    (0.76, TRAIL[4]),
    (1.01, TRAIL[5]),
]


def heat(u):
    """A current kindles as it leaves the body (dim, then white-hot a few
    pixels out, so no two cores sit together), then cools to crimson."""
    for edge, mat in HEAT:
        if u < edge:
            return mat
    return HEAT[-1][1]


def path(root, t, length, phase, amp=2.0, rise=0.18, cycles=2, k=0.75, drop=0.0):
    """A current's line from `root`, blown back (left) and a little up: its
    wave travels down it, swelling toward the end. One point per pixel."""
    pts = []
    n = int(length)
    for i in range(n + 1):
        u = i / n
        x = root[0] - i
        y = root[1] - rise * i + drop * u * u * length
        y += amp * u * math.sin(math.tau * (t * cycles - u * k + phase))
        y += 0.5 * amp * u * u * math.sin(math.tau * (t * 1 - u * 0.6 + phase * 1.7))
        pts.append((x, y))
    return pts


def strand(f: Canvas, pts, t, phase, start=0.0, group="currents", width=1.0):
    """Draw a current along `pts` as a ribbon tapering from about two pixels
    where it leaves the body to one, its heat from `start` (a current picked
    up mid-way is already cooling). Its far end breaks into beads, and a
    brighter pulse runs down it."""
    n = len(pts) - 1
    run = (t * 2 + phase) % 1.0
    for i in range(0, n, 2):
        u = start + (1 - start) * i / n
        a = pts[i]
        b = pts[min(n, i + 2)]
        mat = heat(u)
        if abs(i / n - run) < 0.05 and u > 0.25:
            mat = heat(max(0.12, u - 0.3))
        if u > 0.86:
            if (i // 2 + int(t * FRAMES / 2)) % 2 == 0:
                f.pixels([a], mat, group=group)
            continue
        r = width * (0.95 * (1 - u) + 0.42)
        f.capsule(a, b, r, mat, end_radius=r * 0.95, group=group)


def gusts(f: Canvas, t, lanes):
    """Short streaks of light racing back along the air, each on whole trips
    a loop, thinning as they go."""
    for k, (x0, y0, trips, ph, reach, ln) in enumerate(lanes):
        u = (t * trips + ph) % 1.0
        if u > 0.85:
            continue
        head = x0 - u * reach
        y = y0 - u * reach * 0.12 + 1.2 * math.sin(math.tau * (u + k * 0.31))
        length = max(2, int(ln * (1 - u * 0.6)))
        pts = [(head + i, y + 0.06 * i) for i in range(length)]
        for i, (x, yy) in enumerate(pts):
            f.pixels([(x, yy)], heat(0.3 + 0.6 * u + 0.4 * i / length))


def sparks(f: Canvas, t, origins):
    """Embers shed off the currents' ends, drifting back and cooling."""
    for k, (x0, y0, trips, ph) in enumerate(origins):
        u = (t * trips + ph) % 1.0
        if u > 0.8:
            continue
        x = x0 - u * 9 + 0.8 * math.sin(math.tau * (u * 2 + k * 0.4))
        y = y0 - u * 4 + 0.5 * math.sin(math.tau * (u * 3 + k))
        f.pixels([(x, y)], heat(0.55 + 0.45 * u))


def wrap(f: Canvas, centre, rx, ry, tilt, t, phase, front, start=0.1):
    """Half of a loop of current round a limb: the far half (`front=False`)
    is drawn behind it, the near half in front. The loop slides round."""
    pts = []
    spin = (t * 2 + phase) % 1.0
    for i in range(18):
        a = (i / 18 + spin) * math.tau
        x = rx * math.cos(a)
        y = ry * math.sin(a)
        z = math.sin(a)
        if (z > 0) != front:
            continue
        cx = centre[0] + x * math.cos(tilt) - y * math.sin(tilt)
        cy = centre[1] + x * math.sin(tilt) + y * math.cos(tilt)
        pts.append(((math.floor(cx) + 0.5, math.floor(cy) + 0.5), i))
    for p, i in pts:
        f.pixels([p], heat(start + 0.25 * ((i / 18 + spin) % 1.0)), group="currents")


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

    # --- the currents behind the body ------------------------------------
    # strands peeling off the far shoulder, the back and the back of the head
    behind = [
        # root, length, phase, amplitude, rise, start heat
        ((fsh[0] - 6, sy + 2), 42, 0.10, 4.5, 0.18, 0.0),
        ((hx - 4, hy - 9), 48, 0.33, 5.0, 0.34, 0.0),
    ]
    for root, length, ph, amp, rise, start in behind:
        strand(f, path(root, t, length, ph, amp, rise), t, ph, start)
    trail(f, (hx - 4, hy - 3), t, sink)

    # far (lead) leg, forward and bent
    f.capsule((68, 99), (76, 109), 3.6, SMOKE_DEEP, end_radius=2.9, group="farleg")
    f.capsule((76, 109), (77, 121), 2.9, SMOKE_DEEP, end_radius=1.7, group="farleg")
    f.paint(*space.geometry.stamp(FOOT, (74, 121), FOOT_FAR), group="farleg")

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

    # a current picked up at the chest, running back across the body
    strand(
        f,
        path((fsh[0] + 5, sy + 7), t, 52, 0.58, 3.4, 0.2, k=0.6),
        t,
        0.58,
        start=0.17,
        width=0.6,
    )

    # near (rear) leg, braced back
    f.capsule((62, 99), (56, 110), 3.8, SMOKE_NEAR, end_radius=3.1, group="nearleg")
    f.capsule((56, 110), (55, 121), 3.1, SMOKE_NEAR, end_radius=1.8, group="nearleg")
    f.paint(*space.geometry.stamp(FOOT, (52, 121), FOOT_NEAR), group="nearleg")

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

    licks(f, t, [(nelb[0] - 1, nelb[1] + 1, 5, 0.2), (55, 112, 5, 0.55)], SMOKE_NEAR)

    # --- the currents in front of the body --------------------------------
    # a current off the lead knee, running back over the near leg
    strand(
        f, path((79, 110), t, 54, 0.9, 3.4, 0.16, k=0.6), t, 0.9, start=0.17, width=0.6
    )
    # a loop sliding round the near forearm, trailing off behind
    fore = ((nelb[0] + nfist[0]) / 2, (nelb[1] + nfist[1]) / 2 + 1)
    wrap(f, fore, 4.2, 1.3, 0.0, t, 0.5, front=False, start=0.08)
    f.capsule(nelb, nfist, 2.4, SMOKE_NEAR, end_radius=2.2, group="narm")
    wrap(f, fore, 4.2, 1.3, 0.0, t, 0.5, front=True, start=0.08)
    strand(
        f,
        path((fore[0] - 4, fore[1]), t, 30, 0.66, 3.6, 0.10),
        t,
        0.66,
        start=0.25,
        width=0.8,
    )
    # strands peeling off the near elbow, knee and heel
    for root, length, ph, amp, rise, start in (
        ((nelb[0] - 3, nelb[1] - 1), 34, 0.15, 4.0, 0.18, 0.0),
    ):
        strand(f, path(root, t, length, ph, amp, rise), t, ph, start)
    # gusts racing back through the air, and sparks off the ends
    gusts(
        f,
        t,
        [
            (56, 76, 2, 0.0, 44, 6),
            (54, 92, 2, 0.37, 44, 5),
            (50, 114, 2, 0.71, 40, 5),
            (60, 62, 1, 0.55, 46, 6),
        ],
    )
    sparks(
        f,
        t,
        [
            (hx - 48, hy - 16, 2, 0.0),
            (fsh[0] - 40, sy - 9, 2, 0.4),
            (40, sy + 6, 2, 0.75),
            (24, 108, 2, 0.2),
            (34, 98, 1, 0.9),
        ],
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
    return f
