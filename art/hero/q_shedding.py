"""Q — Shedding light (from J, the Shade).

A wraith of living smoke held in a fighter's shape, burning away in a cold
wind: where the Shade's edges shed dark smoke, these shed light. The smoke
tongues along its back, shoulders, elbows and calves are tipped with
glowing threads that tear off and drift back, curling, cooling from white
to red and breaking into dark embers; the body's back edges glow faintly
where it unravels. Its face is a
cracked obsidian mask with one glowing eye-crack, and from the back of the
mask streams a ribbon of light, white at the root and crimson at its tail,
flowing like smoke. Bare dark fists with faint burning knuckle cracks. A low
coiled stance, ready to spring: the breath sinks and lifts it, the trail and
the smoke move on their own, the eye-crack flares now and then.
"""

import math

from tinyworld.material import rgb

from art.motion import pulse, wave
from art.pixels import shift
from tinyworld import Canvas, Material, Style

from .space import space

TITLE = "Shedding Light"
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
        mat = TRAIL[min(len(TRAIL) - 1, int((u * 0.85 + 0.12) * len(TRAIL)))]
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
        mat = TRAIL[min(len(TRAIL) - 1, 1 + int(u * (len(TRAIL) - 1)))]
        f.capsule(pts2[i], pts2[i + 1], 0.75, mat, end_radius=0.7, group="trail")
    # a third, short and high, curling the other way
    pts3 = [(root[0] + 1, root[1] - 2)]
    for i in range(1, 11):
        u = i / 10
        ang = (
            math.radians(150)
            - 0.1 * u
            + 0.45 * u * math.sin(math.tau * (t * 2 - u * 1.3 + 0.7))
        )
        x, y = pts3[-1]
        step = 20.0 / 10
        pts3.append(
            (x + step * math.cos(ang), y - step * math.sin(ang) + step * 0.6 * u)
        )
    for i in range(10):
        u = i / 10
        mat = TRAIL[min(len(TRAIL) - 1, 2 + int(u * (len(TRAIL) - 2)))]
        if u < 0.7 or (i + int(t * 64)) % 2 == 0:
            f.capsule(pts3[i], pts3[i + 1], 0.5, mat, end_radius=0.5, group="trail")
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
        tipped(f, t, [(x0 + 0.5, y0, tip[0], tip[1], ph)])


# Feet drawn by hand: a narrow ankle, a heel jutting back, the instep
# sloping lit down to the toe, a dark sole. Pointing right, in 3/4.
FOOT = """
...mlll.....
...mlll.....
..dmllh.....
.ddmlhhl....
dddmmlhhhl..
dddmmmllhhl.
ddddmmmmlllh
.ssssssssss.
"""
NEAR_FOOT = {
    "d": "#0a0712",
    "m": "#1d162e",
    "l": "#2a2042",
    "h": "#5a4a8c",
    "s": "#16112a",
}
FAR_FOOT = {
    "d": "#040308",
    "m": "#0f0b19",
    "l": "#171126",
    "h": "#3a3066",
    "s": "#0c0916",
}

EMBER = Material(["#4a0c1a"], emissive=True)
UNRAVEL = rgb("#4c1424")


class ShedFrame(Canvas):
    """A frame whose back edges (facing left, away from the light) glow a
    faint dark red, where the smoke comes undone; `unravel` scales that red
    (0 leaves the edges as they are)."""

    unravel = 1.0

    def render(self):
        outside = ~self.alpha
        back = (
            self.alpha
            & self.shaded
            & (shift(outside, 1, 0, True) | shift(outside, 1, 1, True))
        )
        k = self.unravel
        self.color[back] = self.color[back] * (0.45 + 0.55 * (1 - k)) + UNRAVEL * (
            0.55 * k
        )
        return super().render()


def cool(age):
    """A thread's colour by how far it has cooled, 0 white-hot, 1 ember."""
    if age >= 1:
        return EMBER
    return TRAIL[min(len(TRAIL) - 1, int(age * len(TRAIL)))]


def shed(f, t, emitters):
    """Threads of light torn off the body's edges. Each is a short streak
    following its own head back and up the wind, curling, lengthening as it
    tears free and shortening as it burns out, white at its head and cooler
    toward its tail; past two thirds of its life it breaks into embers.
    Every thread makes whole trips a loop."""
    for k, (ex, ey, trips, ph, reach, rise, n) in enumerate(emitters):
        for j in range(n):
            u = (t * trips + ph + j / n) % 1.0
            if u > 0.94:
                continue
            seed = k * 1.7 + j * 0.61

            def at(v):
                curl = 2.2 * v * math.sin(math.tau * (v * 1.1 + seed))
                return (ex - v * reach + 0.3 * curl, ey - v * reach * rise + curl)

            length = 11 * math.sin(math.pi * min(1.0, u * 1.15)) + 2
            steps = max(2, int(length))
            pts = [at(max(0.0, u - i / reach)) for i in range(steps)]
            broken = u > 0.62
            for i in range(steps - 1):
                age = u * 0.9 + i / steps * 0.45
                if broken and (i + j) % 2:
                    continue
                if broken:
                    f.pixels([pts[i]], cool(age + 0.2), group="shed")
                else:
                    f.capsule(pts[i], pts[i + 1], 0.5, cool(age), group="shed")


def streamer(f, t, root, length, ang0, ph, droop=0.25, amp=0.8, hot=0.0):
    """A thread of light rooted in the smoke and pulled back by the wind: a
    1 px chain with a travelling wave down it, dark red where it leaves the
    body, burning white a little way out and cooling to red at its tip,
    whose last pixels come apart into beads drifting off it."""
    n = max(4, int(length))
    pts = [root]
    for i in range(1, n + 1):
        u = i / n
        ang = ang0 + amp * u * math.sin(math.tau * (t * 2 - u * 1.2 + ph))
        ang += 0.2 * u * math.sin(math.tau * (t * 3 - u * 1.6 + ph * 1.9))
        ang += 0.15 * math.sin(math.tau * (t * 1 + ph * 0.7 - u * 0.5))
        x, y = pts[-1]
        pts.append((x + math.cos(ang), y - math.sin(ang) + droop * u))
    for i in range(n):
        u = i / n
        # out of the smoke dark red, warming to white-hot a third of the
        # way out, then cooling to red toward the tip
        hottest = 0.38
        if u < hottest:
            age = 0.82 - (u / hottest) * 0.8
        else:
            age = 0.02 + (u - hottest) / (0.8 - hottest) * 0.75
        age -= hot
        if u > 0.82:
            if (i + int(t * 64) // 2) % 3:
                continue
            x, y = pts[i]
            f.pixels(
                [(x - (u - 0.8) * 6 * ((t * 2 + ph) % 1.0), y)],
                cool(age + 0.1),
                group="shed",
            )
        else:
            f.capsule(pts[i], pts[i + 1], 0.5, cool(max(0.0, age)), group="shed")


def tipped(f, t, spots):
    """Glowing threads along the tips of the smoke tongues: a lick's last
    pixels burn, flickering at their own pace."""
    for x0, y0, tx, ty, ph in spots:
        heat = 0.5 + 0.5 * math.sin(math.tau * (t * 4 + ph))
        pts = [(tx + (x0 - tx) * v, ty + (y0 - ty) * v) for v in (0.0, 0.22)]
        for i, p in enumerate(pts):
            f.pixels([p], cool(0.35 + i * 0.3 + (1 - heat) * 0.3), group="licks")


def frame(t: float) -> Canvas:
    f = ShedFrame(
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
            (66, sy - 3, 2, 0.31, 13),
            (58, sy + 7, 2, 0.62, 11),
            (54, 106, 2, 0.47, 9),
        ],
    )

    trail(f, (hx - 4, hy - 3), t, sink)

    # far (lead) leg, forward and bent
    f.capsule((68, 99), (76, 109), 3.6, SMOKE_DEEP, end_radius=2.9, group="farleg")
    f.capsule((76, 109), (77, 122), 2.9, SMOKE_DEEP, end_radius=2.0, group="farleg")
    f.paint(*space.geometry.stamp(FOOT, (73, 119), FAR_FOOT), group="farleg")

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
        tipped(f, t, [(x0 + 1, y0 + 1.5, tip[0] + 0.5, tip[1] + 0.5, ph)])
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
    f.paint(*space.geometry.stamp(FOOT, (51, 119), NEAR_FOOT), group="nearleg")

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
        tipped(f, t, [(x0 + 1.5, y0, tip[0] + 0.5, tip[1] + 0.3, ph)])

    # threads of light tearing off the edges: (x, y, trips, phase, reach,
    # rise, threads)
    shed(
        f,
        t,
        [
            (nsh[0] - 6, sy - 3, 1, 0.2, 22, 0.5, 2),
            (54, sy + 8, 1, 0.55, 20, 0.45, 2),
            (nelb[0] - 5, nelb[1] + 1, 1, 0.85, 18, 0.35, 1),
            (48, 113, 1, 0.33, 16, 0.4, 1),
        ],
    )
    # threads rooted along the back edge, streaming in the wind:
    # (root, length, angle, phase, droop, hot)
    for root, length, ang, ph, droop, hot in (
        ((nsh[0] - 3, sy - 1), 26, 2.55, 0.0, -0.1, 0.05),
        ((nsh[0] + 2, sy - 2), 19, 2.15, 0.35, -0.05, -0.15),
        ((59, sy + 6), 22, 2.75, 0.6, -0.05, 0.0),
        ((nelb[0] - 1, nelb[1] + 1), 18, 2.65, 0.8, 0.0, 0.05),
        ((54, 111), 15, 2.80, 0.45, 0.0, 0.0),
    ):
        streamer(f, t, root, length, ang, ph, droop=droop, hot=hot)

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
