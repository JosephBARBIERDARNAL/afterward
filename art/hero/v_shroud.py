"""V — The Shroud.

Bare, the hero is a heavy heap of dark-purple smoke: round puffs rolled on
each other, violet on their tops and near black beneath, slumped and pooling
round its base like a low fog, a cloud of violet dust turning slowly round
it. A hunched lump stands for a head, two drapes of smoke for arms, and they
sink and rise again, sleepily, as the whole mass breathes. Puffs roll up its
back and fold back in, and a few lift off.

Masked, the smoke draws itself up into a hooded, cloaked figure: a hood
round the carved obsidian mask, broad shoulders of billowing smoke, a cloak
that rolls on its edges, trails back at its hem and parts into two legs near
the ground. Long tattered crimson strips ripple back off the hood, the
shoulders and the back, and white embers drift up through the air round it.
"""

import math

from art.motion import wave
from tinyworld import Canvas, Material, Style

from .q_rig import draw_mask
from .q_shedding import flare
from .space import space

TITLE = "The Shroud"
FRAMES = 48
FPS = 24

# The smoke: violet tops, near-black undersides; the back layer darker. The
# creases between puffs are a dark violet, softer than the outline.
SMOKE = Material(
    ["#0b0714", "#130c21", "#1d1230", "#2a1a43", "#3a2559", "#4f3577"],
    line="#170e27",
    dither=0.0,
    ambient=0.05,
)
SMOKE_BACK = Material(
    ["#07040d", "#0d0818", "#150e25", "#1f1535", "#2a1d47"],
    line="#0d0818",
    dither=0.0,
    ambient=0.05,
)
FOG = Material(
    ["#0a0713", "#120c20", "#1b122e", "#271a40"],
    line="#0a0713",
    dither=0.0,
    ambient=0.2,
)
WISP = [
    Material(["#3a2858", "#4f3876"], rim=False, ambient=0.6, dither=0),
    Material(["#2a1d42", "#382856"], rim=False, ambient=0.6, dither=0),
    Material(["#1a1229", "#221835"], rim=False, ambient=0.6, dither=0),
]
MOTE = [
    Material(["#6a50a0"], rim=False, ambient=1.0, dither=0),
    Material(["#47336e"], rim=False, ambient=1.0, dither=0),
    Material(["#2c2046"], rim=False, ambient=1.0, dither=0),
]
HOLLOW = Material(["#050309"], rim=False, ambient=1.0, dither=0)
# The strips: crimson cloth lit by its folds, its upper edge burning red
# to white near the root; the torn rags glow as they go.
STRIP = Material(
    ["#3e0818", "#5e0e24", "#86142f", "#b0203e", "#de3e5a"],
    line="#24040e",
    rim=False,
    dither=0.0,
    ambient=0.25,
)
STRIP_FAR = Material(
    ["#2c0614", "#440a1c", "#5e0e24", "#7a1430"],
    line="#1a030a",
    rim=False,
    dither=0.0,
    ambient=0.2,
)
BURN = [
    Material(["#ffffff"], emissive=True),
    Material(["#ffb0bc"], emissive=True),
    Material(["#f04a62"], emissive=True),
    Material(["#b81c3a"], emissive=True),
    Material(["#7a1230"], emissive=True),
]
EMBER = [
    Material(["#ffffff"], emissive=True),
    Material(["#ffe0e4"], emissive=True),
    Material(["#ff8a9c"], emissive=True),
    Material(["#c42444"], emissive=True),
]


def new_frame() -> Canvas:
    return Canvas(
        size=space.size, style=Style(rim="#a88cff", rim_strength=0.4, outline="#04030a")
    )


def puffs(f, t, spec, mat, tag, sink=0.0):
    """Round puffs, each its own group so a nearer one is creased against a
    farther: (x, y, r, phase); each swells and drifts a little on its own."""
    for k, (x, y, r, ph) in enumerate(spec):
        rr = r * (1 + 0.07 * wave(t, 1, ph))
        dx = 0.7 * wave(t, 1, ph + 0.25)
        dy = 0.5 * wave(t, 2, ph + 0.1) + sink
        f.ellipse((x + dx, y + dy), (rr, rr * 0.88), mat, group=f"{tag}{k}")


def roll(f, t, path, n, r, mat, tag, trips=1, sink=0.0):
    """Puffs that roll along `path` (a polyline over the body's surface),
    swelling out of the body and folding back into it: whole trips a loop."""
    seg = [math.dist(path[i], path[i + 1]) for i in range(len(path) - 1)]
    total = sum(seg)
    for k in range(n):
        u = (t * trips + k / n) % 1.0
        d = u * total
        i = 0
        while i < len(seg) - 1 and d > seg[i]:
            d -= seg[i]
            i += 1
        a, b = path[i], path[i + 1]
        s = d / seg[i]
        x = a[0] + (b[0] - a[0]) * s
        y = a[1] + (b[1] - a[1]) * s + sink
        rr = r * math.sin(math.pi * u) ** 0.7
        if rr > 1.2:
            f.ellipse((x, y), (rr, rr * 0.9), mat, group=f"{tag}{k}")


def licks(f, t, spots, mat, group):
    """Soft tongues of smoke curling up and back off the edges: a tapering
    stroke bent in two, swaying."""
    for x0, y0, h, ph in spots:
        lean = -1.5 - 1.2 * math.sin(math.tau * (t + ph))
        mid = (x0 + lean * 0.4, y0 - h * 0.55)
        tip = (x0 + lean + 0.8 * math.sin(math.tau * (t * 2 + ph)), y0 - h)
        f.capsule((x0, y0), mid, 2.4, mat, end_radius=1.6, group=group)
        f.capsule(mid, tip, 1.6, mat, end_radius=0.7, group=group)


def drift(f, t, emitters):
    """Wisps that lift off the top, curl, shrink and cool."""
    for k, (ex, ey, trips, ph, reach) in enumerate(emitters):
        u = (t * trips + ph) % 1.0
        curl = math.sin(math.tau * (u + k * 0.37)) * 2.0 * u
        x = ex - u * reach * 0.5 + curl
        y = ey - u * reach
        r = 2.6 * (1 - u) + 0.6
        if u < 0.9:
            f.ellipse(
                (x, y),
                (r, r * 0.85),
                WISP[min(2, int(u * 3))],
                lines=False,
                outline=False,
            )


def motes(f, t, cx, cy, rx, ry, n, front):
    """Dust turning round the body: each mote on a tilted orbit, drawn
    behind on the far half of it and in front on the near half."""
    for k in range(n):
        u = (t * (1 + k % 2) + k * 0.381) % 1.0
        a = math.tau * u
        depth = math.sin(a)
        if (depth > 0) != front:
            continue
        x = cx + rx * (0.6 + 0.4 * ((k * 7) % 5) / 4) * math.cos(a)
        y = (
            cy
            - (k % 5 - 2) * ry * 0.45
            + 0.35 * ry * depth
            + 2 * math.sin(math.tau * (u * 2 + k * 0.2))
        )
        mat = MOTE[0] if depth > 0.3 else MOTE[1] if depth > -0.3 else MOTE[2]
        f.pixels([(x, y)], mat, group="motes", lines=False, outline=False)


def fog(f, t, cx, half, sink=0.0):
    """The smoke pooling on the ground: flat puffs spread round the base,
    their ends crawling out and back."""
    f.ellipse((cx, 124.5), (half, 3.2), FOG, group="fog")
    for k in range(6):
        u = (k + 0.5) / 6
        x = cx - half + 2 * half * u + 1.5 * wave(t, 1, k * 0.21)
        r = 3.5 + 1.2 * wave(t, 1, k * 0.33 + 0.1) + 1.5 * math.sin(math.pi * u)
        f.ellipse(
            (x, 126.5 - r * 0.55 + sink * 0.3), (r, r * 0.55), FOG, group=f"fog{k}"
        )


# -- bare ---------------------------------------------------------------------


def frame_bare(t: float) -> Canvas:
    f = new_frame()
    breath = (1 - math.cos(math.tau * t)) / 2  # one slow breath a loop
    sink = 2.0 * breath
    drape = 3.0 * wave(t, 1, 0.15)  # the arms sink and rise again

    motes(f, t, 64, 104, 30, 14, 22, front=False)
    drift(
        f,
        t,
        [
            (60, 86 + sink, 1, 0.0, 22),
            (68, 84 + sink, 1, 0.5, 20),
            (52, 94, 1, 0.3, 16),
        ],
    )
    fog(f, t, 64, 32, sink)

    # the far drape, behind: hanging off the back shoulder into the fog
    for k, (x, y, r) in enumerate(
        ((50, 99, 5.0), (46, 106, 4.4), (44, 113, 4.0), (43, 119, 3.6))
    ):
        sag = -drape * (k / 3) + sink * 0.6
        f.ellipse((x, y + sag), (r, r * 0.9), SMOKE_BACK, group=f"fd{k}")
    # the back of the heap
    puffs(
        f,
        t,
        [(52, 112, 9, 0.1), (66, 100, 11, 0.6), (78, 112, 8, 0.35), (58, 94, 8, 0.8)],
        SMOKE_BACK,
        "bb",
        sink * 0.7,
    )
    roll(
        f,
        t,
        [(44, 120), (47, 105), (54, 94), (64, 89), (73, 92)],
        4,
        5.5,
        SMOKE_BACK,
        "br",
        1,
        sink,
    )
    licks(f, t, [(47, 101 + sink, 5, 0.7)], SMOKE_BACK, "blicks")

    # the heap: big round puffs, slumped and spreading at the base
    puffs(
        f,
        t,
        [
            (50, 118, 8.5, 0.0),
            (78, 118, 8.0, 0.45),
            (64, 115, 11, 0.2),
            (57, 104, 9.5, 0.7),
            (70, 103, 9.0, 0.95),
            (62, 95, 8.0, 0.55),
        ],
        SMOKE,
        "b",
        sink,
    )
    # the hunched head-lump, low and forward, sagging on the breath
    hx, hy = 75, 92 + sink * 1.2
    f.ellipse((hx, hy), (6.2, 5.6), SMOKE, group="head")
    f.ellipse((hx + 1.5, hy + 4), (4.5, 3.5), SMOKE, group="head")
    # the near drape: off the front shoulder, pooling into the fog
    for k, (x, y, r) in enumerate(
        ((79, 100, 5.2), (82, 107, 4.6), (84, 114, 4.2), (85, 120, 3.8))
    ):
        sag = drape * (k / 3) + sink * 0.6
        f.ellipse((x, y + sag), (r, r * 0.9), SMOKE, group=f"nd{k}")
    roll(
        f, t, [(88, 124), (86, 114), (80, 104), (74, 96)], 3, 4.0, SMOKE, "nr", 1, sink
    )
    motes(f, t, 64, 104, 30, 14, 22, front=True)
    return f


# -- masked -------------------------------------------------------------------


def strip(f, t, root, length, ang0, ph, width=3.6, n=16, droop=0.25, mat=STRIP):
    """A long tattered crimson strip off the body, rippling back on the air:
    a travelling wave down it, a droop toward its tail, its upper edge
    burning, the tail torn into loose rags that tumble off it."""
    pts = [root]
    step = length / n
    for i in range(1, n + 1):
        u = i / n
        ang = (
            ang0
            - droop * u
            + 0.55 * u * math.sin(math.tau * (t * 2 - u * 1.4 + ph))
            + 0.12 * u * wave(t, 1, ph)
        )
        x, y = pts[-1]
        pts.append((x + step * math.cos(ang), y - step * math.sin(ang)))
    ws = []
    for i in range(n + 1):
        u = i / n
        ws.append(
            width
            * (1 - 0.45 * u)
            * (0.75 + 0.25 * math.sin(math.tau * (t * 2 - u * 2 + ph)))
        )
    cut = int(n * 0.72)
    twist = [math.sin(math.tau * (t * 2 - i / n * 1.4 + ph)) for i in range(cut + 1)]
    f.ribbon(pts[: cut + 1], ws[: cut + 1], twist, mat, group=f"strip{ph}")
    # the tail torn into rags, the gaps travelling down it
    for i in range(cut, n):
        if (i + int(t * 24)) % 3 != 0:
            f.ribbon(
                [pts[i], pts[i + 1]], [ws[i], ws[i + 1] * 0.7], mat, group=f"strip{ph}"
            )
    # the burning upper edge: hot at the root, cooling down the strip
    for i in range(cut):
        u = i / n
        x, y = pts[i]
        d = (pts[i + 1][0] - x, pts[i + 1][1] - y)
        dl = math.hypot(*d) or 1.0
        nx, ny = d[1] / dl, -d[0] / dl
        if ny > 0:
            nx, ny = -nx, -ny  # the edge on top
        e = ws[i] * 0.5
        heat = u * 1.3 + (0.25 if (i + int(t * 48)) % 4 == 0 else 0.0)
        if heat < 1.0:
            f.pixels(
                [(x + nx * e, y + ny * e)], BURN[min(4, int(heat * 5))], group="burn"
            )
    # a rag torn off the end, tumbling away and cooling
    x, y = pts[-1]
    u = (t * 2 + ph) % 1.0
    rag = [
        (x - 3 - 7 * u, y - 1 - 4 * u + math.sin(math.tau * u * 2)),
        (x - 2 - 7 * u, y - 1 - 4 * u),
    ]
    f.pixels(rag, BURN[2 + min(2, int(u * 3))], group="burn")


def embers(f, t, n=14):
    """White embers drifting up round the body, cooling as they rise."""
    for k in range(n):
        trips = 1 + k % 2
        u = (t * trips + k * 0.618) % 1.0
        x0 = 46 + (k * 37) % 42
        x = x0 + 3.0 * math.sin(math.tau * (u * 1.5 + k * 0.29)) - 8 * u
        y = 120 - u * 72
        if u < 0.85:
            f.pixels([(x, y)], EMBER[min(3, int(u * 4.2))], group="embers")
            if u < 0.35:  # a short spark tail while hot
                f.pixels([(x + 0.6, y + 1.2)], EMBER[2], group="embers")
            if k % 4 == 0 and u < 0.5:  # the bigger ones, a cross of light
                f.pixels(
                    [(x - 1, y), (x + 1, y), (x, y - 1), (x, y + 1)],
                    EMBER[2 if u < 0.25 else 3],
                    group="embers",
                )


def frame(t: float) -> Canvas:
    f = new_frame()
    breath = (1 - math.cos(math.tau * t)) / 2
    sink = round(breath)  # the upper body sinks a pixel on the exhale
    hx, hy = 72, 68 + sink  # the head, as the mask is drawn about it

    drift(
        f,
        t,
        [
            (62, 62 + sink, 1, 0.0, 16),
            (58, 74 + sink, 1, 0.5, 16),
            (52, 98, 1, 0.25, 14),
        ],
    )
    fog(f, t, 67, 16)

    # strips behind the body, off the back
    strip(f, t, (58, 84 + sink), 38, math.radians(172), 0.0, width=4.0, mat=STRIP_FAR)
    strip(
        f,
        t,
        (56, 95),
        30,
        math.radians(190),
        0.45,
        width=3.4,
        droop=0.15,
        mat=STRIP_FAR,
    )

    # the far leg and the cloak's back, trailing back at the hem
    f.capsule((72, 105), (76, 123), 3.4, SMOKE_BACK, end_radius=2.2, group="farleg")
    f.ellipse((77, 125), (3.6, 2.2), SMOKE_BACK, group="farleg")
    puffs(
        f,
        t,
        [(57, 92, 5.5, 0.3), (55, 104, 5, 0.75), (48, 112, 4, 0.5), (80, 93, 5, 0.1)],
        SMOKE_BACK,
        "cb",
        sink * 0.5,
    )
    roll(
        f,
        t,
        [(42, 118), (50, 108), (54, 94), (58, 82), (64, 76)],
        4,
        4.6,
        SMOKE_BACK,
        "cr",
        1,
        sink,
    )
    licks(f, t, [(52, 100, 6, 0.1), (47, 110, 5, 0.6)], SMOKE_BACK, "clicks")

    # the cloak: broad at the shoulders, drawn in at the waist, its hem
    # flaring and trailing back
    cloak = [
        (58, 77 + sink),
        (79, 76 + sink),
        (83, 85 + sink),
        (79, 97),
        (80, 108),
        (68, 109),
        (52, 112),
        (57, 98),
        (55, 87 + sink),
    ]
    f.polygon(cloak, SMOKE, normal=(-0.1, -0.2, 1), bulge=0.9, group="cloak")
    # the hem: puffs rolling along the cloak's lower edge
    # folds falling down the cloak
    for x0, x1, ph in ((63, 61, 0.0), (71, 72, 0.4)):
        s_ = 0.6 * wave(t, 1, ph)
        f.capsule(
            (x0, 92 + sink),
            (x1 + s_, 110),
            0.6,
            SMOKE_BACK,
            end_radius=1.0,
            group="cloak",
            outline=False,
        )
    puffs(
        f,
        t,
        [
            (52, 111, 3.6, 0.0),
            (58, 110, 3.4, 0.35),
            (78, 108, 3.4, 0.15),
            (82, 105, 3.0, 0.55),
        ],
        SMOKE,
        "hem",
    )

    # the near leg out of the hem, its foot lost in the fog
    f.capsule((62, 106), (59, 123), 3.4, SMOKE, end_radius=2.2, group="nearleg")
    f.ellipse((61, 125), (3.8, 2.2), SMOKE, group="nearleg")

    # the near arm: a sleeve of smoke hanging forward, the hand a puff
    sway = 0.8 * wave(t, 1, 0.3)
    f.capsule(
        (76, 82 + sink), (80 + sway, 96 + sink), 3.8, SMOKE, end_radius=3.0, group="arm"
    )
    f.ellipse((81 + sway, 98 + sink), (3.4, 3.1), SMOKE, group="arm")

    # shoulders: big puffs that roll forward over the cloak
    puffs(
        f,
        t,
        [(59, 80, 5.0, 0.2), (67, 78, 5.2, 0.6), (77, 80, 5.2, 0.9)],
        SMOKE,
        "sh",
        sink,
    )
    roll(
        f,
        t,
        [(55, 100), (56, 90), (60, 79), (70, 75), (80, 80)],
        3,
        3.6,
        SMOKE,
        "sr",
        1,
        sink,
    )
    licks(f, t, [(56, 80 + sink, 6, 0.3), (54, 92 + sink, 5, 0.8)], SMOKE, "slicks")
    # smoke rolling up the cloak's front edge into the shoulder
    roll(f, t, [(82, 108), (83, 96), (84, 86), (79, 78)], 3, 3.4, SMOKE, "fr", 1, sink)

    # the hood: a cowl of smoke round the mask, its peak swept back
    f.ellipse((hx - 1, hy), (8.4, 9.4), SMOKE, group="hood")
    peak = [
        (hx - 7, hy - 5),
        (hx - 1, hy - 9),
        (hx - 10 + wave(t, 2), hy - 12 + 0.6 * wave(t, 2, 0.2)),
        (hx - 10, hy - 3),
    ]
    f.polygon(peak, SMOKE, normal=(-0.3, -0.7, 1), bulge=0.5, group="hood")
    licks(f, t, [(hx - 8, hy - 1, 6, 0.55)], SMOKE, "hood")
    # the hollow inside the hood, the mask set in it
    f.ellipse((hx + 3, hy + 0.5), (5.4, 7.8), HOLLOW, group="hollow")
    draw_mask(f, (hx, hy), t, flare(t))

    # strips in front: off the back of the hood and the near shoulder
    strip(f, t, (hx - 7, hy - 2), 42, math.radians(165), 0.75, width=5.2, droop=0.35)
    strip(f, t, (63, 80 + sink), 34, math.radians(178), 0.25, width=4.6)
    embers(f, t)
    return f
