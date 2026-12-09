"""M — Crimson.

A body all of one deep red lacquer, glossy as enamel, with sharp white
glints where the light catches its planes: angular shoulder plates, a
chest cut in two pectoral planes over a ridged abdomen, long reaching arms,
sculpted pointed feet. A white porcelain mask with two black crescent eyes.
From the back of the head streams a mane of light lines, white at the root
cooling through ice and silver to steel blue at the tips, moving with the
air and shedding silver dust. A low, wide, coiled stance: the lead arm
reaching out, the rear fist cocked at the hip.
"""

import math

from art.motion import pulse, wave
from tinyworld import Canvas, Material, Style

from .space import space

TITLE = "Crimson"
FRAMES = 64
FPS = 24

LACQ = Material(
    ["#1c0307", "#33060d", "#510b15", "#74121d", "#9a1c26"],
    line="#0e0104",
    dither=0.0,
    ambient=0.1,
    gloss=0.07,
    spec="#ffe2dc",
)
LACQ_FAR = Material(
    ["#140205", "#26040a", "#3c0810", "#560d17", "#71141e"],
    line="#090102",
    dither=0.0,
    ambient=0.08,
    gloss=0.05,
    spec="#e8b4ac",
)
SOLE = Material(["#0e0103"], rim=False, ambient=1.0, dither=0.0)
PORCELAIN = Material(
    ["#8a8590", "#c2bdc3", "#e7e3e2", "#faf8f5"], line="#2a2430", dither=0.0
)
INK = Material(["#07040a"], rim=False, ambient=1.0, dither=0.0)
GLINT = Material(["#ffffff"], emissive=True)
LINE = [
    Material(["#ffffff"], emissive=True),
    Material(["#eef4ff"], emissive=True),
    Material(["#cbdcf4"], emissive=True),
    Material(["#9fb8de"], emissive=True),
    Material(["#7290c4"], emissive=True),
    Material(["#4f6aa2"], emissive=True),
]
DUST = [
    Material(["#e8f0ff"], emissive=True),
    Material(["#a9bede"], emissive=True),
    Material(["#6b84b4"], emissive=True),
]


# Hand-drawn pieces: the head (skull, crest and mask) and the feet, where
# shapes alone came out crude. One character per pixel.
HEAD_PAL = {
    "1": "#33060d",
    "2": "#510b15",
    "3": "#74121d",
    "4": "#9a1c26",
    "s": "#ffe2dc",
    "a": "#faf8f5",
    "b": "#e2deDD",
    "c": "#bdb8bf",
    "d": "#868190",
    "k": "#07040a",
}
HEAD = """
....11222......
..112233abbb...
.1122cbbaaaab..
1122cbaaaaaaab.
1223cbaaaaaaaab
1223cbaaaaaaaab
122dcbbaaaabaab
.12dcbbbaaabab.
.11dcbbbbaabb..
..1ddcbbccbb...
...1ddcbbbb....
....11dcbb.....
......1dc......
"""
# the eyes, painted apart so no cleanup takes their single pixels: two
# black crescents, the far one wrapping round the mask's edge
EYES = """
.......kk...kk.
......k..k.k..k
"""
NEAR_PAL = {
    "1": "#33060d",
    "2": "#510b15",
    "3": "#74121d",
    "4": "#9a1c26",
    "s": "#ffe2dc",
    "k": "#0e0103",
}
FAR_PAL = {
    "1": "#26040a",
    "2": "#3c0810",
    "3": "#560d17",
    "4": "#71141e",
    "s": "#e8b4ac",
    "k": "#090102",
}
FOOT = """
...2332......
...23443.....
.11234443s...
1112334444433
.112222333344
.kkk..kkkkkk.
"""


def strand(f: Canvas, root, t, length, ang0, phase, width, droop):
    """One light line: a chain swept back from the head, a travelling wave
    down it, white at the root cooling to steel at the tip. Returns its
    points so dust can leave its tip."""
    n = 16
    pts = [root]
    step = length / n
    for i in range(1, n + 1):
        u = i / n
        ang = math.radians(ang0) + 0.42 * u * math.sin(
            math.tau * (t * 2 + phase - u * 1.25)
        )
        ang += 0.18 * u * math.sin(math.tau * (t + phase * 0.5 - u * 0.6))
        x, y = pts[-1]
        pts.append(
            (x + step * math.cos(ang), y - step * math.sin(ang) + step * droop * u)
        )
    for i in range(n):
        u = i / n
        r = width * (1 - 0.45 * u)
        mat = LINE[min(len(LINE) - 1, int(u * len(LINE)))]
        f.capsule(
            pts[i],
            pts[i + 1],
            max(0.55, r),
            mat,
            end_radius=max(0.55, r * 0.92),
            group="lines",
        )
    return pts


def fist(f: Canvas, c, mat, knuckle_x):
    """A clenched fist: the hand's mass, a knuckle ridge facing forward and
    a thumb wrapped over the front."""
    x, y = c
    f.ellipse((x, y), (2.7, 2.6), mat, group="fist")
    f.capsule(
        (x + knuckle_x, y - 1.6), (x + knuckle_x, y + 1.2), 1.1, mat, group="knuckle"
    )
    f.capsule((x - 0.5, y + 1.6), (x + 1.8, y + 1.0), 0.8, mat, group="thumb")


def frame(t: float) -> Canvas:
    f = Canvas(
        size=space.size,
        style=Style(rim="#d6e4ff", rim_strength=0.38, outline="#0a0105"),
    )
    breath = (1 - math.cos(math.tau * t * 2)) / 2
    sink = round(breath)  # the upper body sinks a pixel on each exhale
    reach = round(0.5 + 0.5 * wave(t, 1, 0.1))  # the lead arm drifts out and back

    sy = 81 + sink  # shoulder line
    hx, hy = 79, 71 + sink  # middle of the head
    hip = 99

    # --- the mane of light lines, behind everything ----------------------
    root = (hx - 4, hy - 3)
    tips = []
    for ang0, ph, length, w, droop in (
        (172, 0.00, 36, 1.0, 0.22),
        (160, 0.17, 32, 0.9, 0.18),
        (184, 0.34, 30, 0.9, 0.30),
        (150, 0.51, 24, 0.75, 0.12),
        (194, 0.68, 22, 0.75, 0.40),
        (166, 0.85, 40, 0.65, 0.26),
    ):
        tips.append(strand(f, root, t, length, ang0, ph, w, droop)[-1])

    # silver dust shed off the line tips, drifting back and up, cooling
    for k, (tx, ty) in enumerate(tips):
        for j in range(2):
            u = (t * 2 + k * 0.17 + j * 0.5) % 1.0
            if u > 0.85:
                continue
            x = tx - 2 - u * 10 + 1.2 * math.sin(math.tau * (u + k * 0.3))
            y = ty - 1 - u * 6 + 0.8 * math.cos(math.tau * (u * 1.5 + k * 0.2))
            f.pixels([(x, y)], DUST[min(2, int(u * 3.5))])

    # --- far (lead) leg: forward, knee bent over the toe ------------------
    fknee = (78, 109)
    fankle = (80, 120)
    f.capsule((69, hip), fknee, 3.7, LACQ_FAR, end_radius=3.0, group="farleg")
    f.capsule(fknee, fankle, 3.0, LACQ_FAR, end_radius=1.7, group="farleg")
    f.polygon(
        [
            (fknee[0] - 1.5, fknee[1] - 2.5),
            (fknee[0] + 3.4, fknee[1] - 1),
            (fknee[0] + 1.8, fknee[1] + 3),
        ],
        LACQ_FAR,
        normal=(0.4, -0.5, 0.8),
        group="farleg",
    )
    f.paint(*space.geometry.stamp(FOOT, (fankle[0] - 3, 120), FAR_PAL), group="farfoot")

    # --- far (lead) arm: long, reaching out ahead -------------------------
    fsh = (75, sy + 1)
    felb = (83 + reach * 0.5, sy + 7)
    ffist = (92 + reach, sy + 5)
    f.capsule(fsh, felb, 2.8, LACQ_FAR, end_radius=2.2, group="farm")
    f.capsule(
        felb, (ffist[0] - 2, ffist[1]), 2.2, LACQ_FAR, end_radius=2.0, group="farm"
    )
    # a vambrace ridge along the forearm
    f.polygon(
        [
            (felb[0], felb[1] - 2.2),
            (ffist[0] - 3, ffist[1] - 2.4),
            (ffist[0] - 3, ffist[1] - 0.6),
            (felb[0] + 1, felb[1] - 0.4),
        ],
        LACQ_FAR,
        normal=(0.1, -0.9, 0.5),
        group="farm",
    )
    fist(f, ffist, LACQ_FAR, 2.0)
    # angular plate over the far shoulder
    f.polygon(
        [
            (fsh[0] - 2, fsh[1] - 4),
            (fsh[0] + 3, fsh[1] - 4.5),
            (fsh[0] + 6, fsh[1] - 0.5),
            (fsh[0] + 2.5, fsh[1] + 2.5),
        ],
        LACQ_FAR,
        normal=(0.3, -0.7, 0.7),
        group="farplate",
    )

    # --- torso: a sharp V, leaning out over the lead leg ------------------
    # one sculpted piece: its planes are told apart by the light alone, the
    # one seam drawn the line down the sternum
    body = [
        (58, sy - 2),
        (66, sy - 3.5),
        (74, sy - 4),
        (79.5, sy - 2.5),
        (77.5, sy + 3),
        (73, sy + 11),
        (70.5, hip - 4),
        (71.5, hip + 2),
        (63, hip + 2),
        (63.5, hip - 4),
        (60.5, sy + 10),
        (57.5, sy + 3),
    ]
    f.polygon(body, LACQ, normal=(-0.15, -0.25, 1), bulge=0.8, group="torso")
    # two pectoral planes, the near one turned to the light
    f.polygon(
        [(60, sy - 2), (69, sy - 3), (69.5, sy + 5), (64, sy + 7.5), (59, sy + 3)],
        LACQ,
        normal=(-0.5, -0.6, 0.7),
        group="torso",
    )
    f.polygon(
        [
            (69.5, sy - 3),
            (77, sy - 3),
            (76.5, sy + 3),
            (72.5, sy + 6.5),
            (69.5, sy + 5),
        ],
        LACQ,
        normal=(0.5, -0.3, 0.8),
        group="torso",
    )
    # the abdomen, a narrow plane falling to the waist, turned a little down
    f.polygon(
        [(63.5, sy + 8.5), (71.5, sy + 7.5), (70, hip - 3), (64.5, hip - 3)],
        LACQ,
        normal=(-0.15, 0.2, 1),
        group="torso",
    )
    f.pixels(
        [(69.5, sy - 2 + i) for i in range(7)] + [(69, sy + 5), (68.5, sy + 6)],
        LACQ.__class__(["#0e0104"], rim=False, ambient=1.0, dither=0),
        group="torso",
        lines=False,
    )

    # --- near (rear) leg: braced back, long -------------------------------
    nknee = (56, 109.5)
    nankle = (53, 120)
    f.capsule((63, hip + 1), nknee, 3.9, LACQ, end_radius=3.1, group="nearleg")
    f.capsule(nknee, nankle, 3.1, LACQ, end_radius=1.8, group="nearleg")
    f.polygon(
        [
            (nknee[0] - 2.5, nknee[1] - 2),
            (nknee[0] + 2.5, nknee[1] - 2.8),
            (nknee[0] + 1.5, nknee[1] + 2.5),
        ],
        LACQ,
        normal=(-0.2, -0.6, 0.8),
        group="nearleg",
    )
    f.paint(
        *space.geometry.stamp(FOOT, (nankle[0] - 3, 120), NEAR_PAL), group="nearfoot"
    )

    # --- the head: a red skull under a porcelain mask ---------------------
    f.capsule((hx - 2, hy + 5), (hx - 4, sy), 2.3, LACQ_FAR, group="neck")
    f.paint(*space.geometry.stamp(HEAD, (hx - 7, hy - 6), HEAD_PAL), group="head")
    f.paint(*space.geometry.stamp(EYES, (hx - 7, hy - 2), HEAD_PAL), group="head")
    # a glint slides along the brow of the mask twice a loop
    for at in (0.22, 0.72):
        g = pulse(t, at, 0.05)
        if g > 0:
            k = ((t - at + 0.5) % 1.0 - 0.5) / 0.05  # -1..1
            gx = hx + 1 + (k + 1) / 2 * 5
            f.pixels([(gx, hy - 4.5)], GLINT, group="head")

    # --- near (rear) arm: fist cocked back at the hip ---------------------
    nsh = (61, sy + 1)
    nelb = (51, sy + 6)
    nfist = (53, sy + 13 + round(0.5 + 0.5 * wave(t, 2, 0.6)))
    f.capsule(nsh, nelb, 3.0, LACQ, end_radius=2.4, group="narm")
    f.capsule(nelb, (nfist[0] - 1, nfist[1]), 2.4, LACQ, end_radius=2.1, group="narm")
    f.polygon(
        [
            (nelb[0] + 0.5, nelb[1] - 1.5),
            (nfist[0] - 2.5, nfist[1] - 3),
            (nfist[0] - 1.8, nfist[1] - 1.2),
            (nelb[0] + 1.8, nelb[1] + 0.5),
        ],
        LACQ,
        normal=(-0.5, -0.6, 0.6),
        group="narm",
    )
    fist(f, nfist, LACQ, 2.0)
    # angular plate over the near shoulder, pointed up and back
    f.polygon(
        [
            (nsh[0] - 7, nsh[1] - 5),
            (nsh[0] + 2, nsh[1] - 3.5),
            (nsh[0] + 4, nsh[1] + 0.5),
            (nsh[0] + 0.5, nsh[1] + 3.5),
            (nsh[0] - 3, nsh[1] + 1.5),
        ],
        LACQ,
        normal=(-0.45, -0.7, 0.6),
        group="nplate",
    )
    return f
