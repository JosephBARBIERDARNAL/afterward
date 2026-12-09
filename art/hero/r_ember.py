"""R — Ember, high contrast.

J, the Shade, turned to near-black charcoal smoke with only a cold grey
rim, so its light reads harder. The smoked-obsidian mask's eye-crack burns
white-red, and from the back of the mask a mane of fine burning strands is
carried back and down along the body by the wind, each strand on its own
travelling wave, shedding sparks. Loose strands trail off the knuckle
cracks behind each fist, and fine red dust turns slowly round the body.
"""

import math

from art.motion import pulse, wave
from tinyworld import Canvas, Material, Style

from .space import space

TITLE = "Ember"
FRAMES = 64
FPS = 24

SMOKE = Material(
    ["#040405", "#09090c", "#101115", "#191a20", "#24262e"],
    line="#020203",
    dither=0.02,
    ambient=0.15,
)
SMOKE_NEAR = Material(
    ["#070709", "#0d0e11", "#16171c", "#212329", "#2f323a"],
    line="#020203",
    dither=0.02,
    ambient=0.18,
)
SMOKE_DEEP = Material(
    ["#030304", "#060608", "#0c0d10", "#14151a"],
    line="#010102",
    dither=0.02,
    ambient=0.1,
)
WISP = [
    Material(["#2c2e36", "#3d4049"], rim=False, ambient=0.6, dither=0),
    Material(["#1e2026", "#2a2c33"], rim=False, ambient=0.6, dither=0),
    Material(["#111216", "#17181d"], rim=False, ambient=0.6, dither=0),
]
GLASS = Material(
    ["#020203", "#050507", "#09090d", "#0f1015", "#17181f", "#22242d"],
    line="#010102",
    dither=0.0,
    ambient=0.0,
)
GLASS_HI = Material(
    ["#040405", "#08080b", "#0e0f13", "#16171d", "#20222a", "#2e313b"],
    line="#010102",
    dither=0.0,
    ambient=0.0,
)
EDGE = Material(["#7d8494"], rim=False, ambient=1.0, dither=0.0)
CRACK = [
    Material(["#b0182e"], emissive=True),
    Material(["#ff4a5e"], emissive=True),
    Material(["#ffffff"], emissive=True),
]
KNUCKLE = Material(["#d0243a"], emissive=True)
KNUCKLE_HOT = Material(["#ff8a98"], emissive=True)
# a strand's light along its length: white-hot near the root, cooling to red
HEAT = [
    Material(["#ffffff"], emissive=True),
    Material(["#ffe6ea"], emissive=True),
    Material(["#ffb4be"], emissive=True),
    Material(["#ff7484"], emissive=True),
    Material(["#f2394f"], emissive=True),
    Material(["#d01f38"], emissive=True),
]
DUST = [
    Material(["#ff8a98"], emissive=True),
    Material(["#e8304a"], emissive=True),
    Material(["#a8182e"], emissive=True),
]


def line_px(a, b):
    """The pixels along a straight line, one per step of its longer axis."""
    n = math.ceil(max(abs(b[0] - a[0]), abs(b[1] - a[1]))) + 1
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


# A foot seen from its near side, pointing right: the ankle rising out of it,
# the instep sloping to the toe with its lit ridge, the heel behind, and a
# dark sole under it all.
FOOT = """
....mlh......
....mlhh.....
...dmmlhr....
..ddmmmlhhr..
.dddmmmmdlhhr
ddddmmmmdmllh
ssssmmssssss.
"""
NEAR_FOOT = {
    "d": "#0b0c0f",
    "m": "#14151a",
    "l": "#1f2127",
    "h": "#2c2f37",
    "r": "#5d6474",
    "s": "#030304",
}
FAR_FOOT = {
    "d": "#050507",
    "m": "#0a0b0e",
    "l": "#111216",
    "h": "#191b21",
    "r": "#3a3f4b",
    "s": "#020203",
}


def heat(u, start=0.0):
    """The colour a strand burns `u` of the way down it."""
    k = start + u * (len(HEAT) - start)
    return HEAT[min(len(HEAT) - 1, int(k))]


def strand(
    f,
    root,
    t,
    length,
    ang0,
    bend,
    amp,
    cycles,
    phase,
    start=0.0,
    beads=0.12,
    group="mane",
):
    """A fine strand of light: a chain leaving `root` at `ang0` (radians,
    0 = right, counter-clockwise, y up), its heading bending by `bend` over
    its length, a wave of `amp` travelling down it `cycles` times a loop.
    Drawn a pixel wide, cooling from its root; its last `beads` breaks into
    sparks that drift."""
    n = max(6, int(length / 2))
    step = length / n
    x, y = root
    pts = [(x, y)]
    for i in range(1, n + 1):
        u = i / n
        a = (
            ang0
            + bend * u
            + amp * u * math.sin(math.tau * (t * cycles - u * 1.3 + phase))
        )
        x += step * math.cos(a)
        y -= step * math.sin(a)
        pts.append((x, y))
    px = []
    for i in range(n):
        for p in line_px(pts[i], pts[i + 1])[:-1]:
            px.append((p, i / n))
    total = len(px)
    seen = set()
    for j, (p, _u) in enumerate(px):
        u = j / max(1, total - 1)
        key = (int(p[0]), int(p[1]))
        if key in seen:
            continue
        seen.add(key)
        if u > 1 - beads:
            # the end comes apart: every other pixel, drifting, flickering
            if (j + int(t * FRAMES * 0.5)) % 2:
                continue
            p = (
                p[0] - (u - 1 + beads) * 3,
                p[1] + 0.7 * math.sin(math.tau * (t * 2 + j * 0.31)),
            )
        f.pixels([p], heat(u, start), group=group)
    return pts


def mane(f, t, hx, hy):
    """Seven strands off the back of the mask, their roots staggered round
    the back of the head so they never meet in one blob, carried back and
    down along the back by the wind."""
    roots = [
        # root offset, length, heading, bend, wave, cycles, phase, start heat
        ((-4, -7), 40, 2.80, 0.95, 0.30, 3, 0.12, 0.8),
        ((-6, -5), 52, 2.98, 0.85, 0.36, 2, 0.00, 0.0),
        ((-7, -2), 58, 3.12, 0.70, 0.40, 2, 0.21, 0.5),
        ((-7, 1), 50, 3.26, 0.75, 0.30, 3, 0.47, 0.8),
        ((-6, 4), 44, 3.42, 0.55, 0.36, 2, 0.66, 1.0),
        ((-4, 7), 36, 3.60, 0.50, 0.26, 3, 0.34, 1.2),
    ]
    tips = []
    for k, ((ox, oy), length, a0, bend, amp, cyc, ph, st) in enumerate(roots):
        # the wind gusts: each strand stretches and slackens on its own phase
        ln = length * (1 + 0.06 * math.sin(math.tau * (t + ph)))
        pts = strand(f, (hx + ox, hy + oy), t, ln, a0, bend, amp, cyc, ph, start=st)
        tips.append(pts[-1])
    return tips


def sparks(f, t, sources):
    """Sparks shed off the strands' ends, drifting back on the wind and
    cooling out; each makes whole trips a loop."""
    for k, (x0, y0) in enumerate(sources):
        for j in range(2):
            u = (t * 2 + k * 0.23 + j * 0.5) % 1.0
            x = x0 - u * 12 - j * 2
            y = (
                y0
                - 3 * math.sin(math.tau * u * 0.5)
                + u * 4
                + 1.5 * math.sin(math.tau * (u * 2 + k * 0.3))
            )
            if u < 0.85:
                f.pixels([(x, y)], DUST[min(2, int(u * 3))])


def vortex(f, t, cx, cy, front):
    """Fine red dust turning slowly round the body: ten motes evenly spaced
    on one tilted ring, a turn a loop, drawn behind the body on its far half
    and in front on its near half, brightest nearest the eye."""
    n = 10
    for k in range(n):
        a = math.tau * (t + k / n)
        x = cx + 21 * math.cos(a)
        y = (
            cy
            + 5 * math.sin(a)
            - 4 * math.cos(a)
            + 0.8 * math.sin(math.tau * (t * 3 + k * 0.4))
        )
        near = math.sin(a) > 0
        if near != front:
            continue
        depth = math.sin(a)
        mat = DUST[0] if depth > 0.6 else DUST[1] if depth > -0.2 else DUST[2]
        f.pixels([(x, y)], mat)


def knuckle_strands(f, t, fist, n, length, phase):
    """Loose strands trailing back off a fist's burning knuckles."""
    for k in range(n):
        strand(
            f,
            (fist[0] + 1, fist[1] - 1 + k * 1.5),
            t,
            length - k * 3,
            math.pi - 0.15 + k * 0.25,
            0.35 + k * 0.1,
            0.45,
            2,
            phase + k * 0.29,
            start=1.6 + k * 0.6,
            beads=0.2,
            group="kstrand",
        )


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


def frame(t: float) -> Canvas:
    f = Canvas(
        size=space.size,
        style=Style(rim="#b4bccc", rim_strength=0.42, outline="#010102"),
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

    vortex(f, t, 67, 96, front=False)
    tips = mane(f, t, hx, hy)
    sparks(f, t, tips[1:4])

    # far (lead) leg, forward and bent
    f.capsule((68, 99), (76, 109), 3.6, SMOKE_DEEP, end_radius=2.9, group="farleg")
    f.capsule((76, 109), (77, 122), 2.9, SMOKE_DEEP, end_radius=2.0, group="farleg")
    f.paint(*space.geometry.stamp(FOOT, (72, 120), FAR_FOOT), group="farleg")

    # far arm: the lead fist out front, a little below the chin
    felb = (81, sy + 9)
    ffist = (86, sy + 2 + round(0.5 + 0.5 * wave(t, 2, 0.3)))
    knuckle_strands(f, t, ffist, 2, 16, 0.4)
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

    # near (rear) leg, braced back
    f.capsule((62, 99), (56, 110), 3.8, SMOKE_NEAR, end_radius=3.1, group="nearleg")
    f.capsule((56, 110), (55, 122), 3.1, SMOKE_NEAR, end_radius=2.1, group="nearleg")
    f.paint(*space.geometry.stamp(FOOT, (50, 120), NEAR_FOOT), group="nearleg")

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

    knuckle_strands(f, t, nfist, 2, 16, 0.0)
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
        CRACK[2] if fl > 0.12 else Material(["#ffb0ba"], emissive=True),
        group="mask",
    )
    vortex(f, t, 67, 96, front=True)
    return f
