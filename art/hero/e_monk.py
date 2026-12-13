"""E — The Iron Monk.

An old war automaton turned pilgrim: broad, hunched, heavy. Great pauldrons,
a small head sunk under a ragged cowl with one round optic of cold plasma,
gauntlet fists hanging near the knees. A grille in the chest shows the core
pulsing behind it; a string of big prayer beads swings across it; torn
sackcloth hangs at the waist. Idle: the chassis heaves with a slow breath,
the back vents puff steam on each exhale, the near fist opens and clenches
once, and the optic refocuses.
"""

import math

import numpy as np

from art.motion import pulse, smooth, wave
from tinyworld import Canvas, Material, Style

from .space import space

TITLE = "The Iron Monk"
FRAMES = 64
FPS = 20

GUN = Material(
    ["#16181d", "#262a32", "#3a414b", "#56606b"],
    line="#08090c",
    gloss=0.10,
    spec="#aebccb",
)
GUN_DARK = Material(
    ["#101216", "#1c2027", "#2b3139", "#3e4650"],
    line="#060709",
    gloss=0.08,
    spec="#8e9cab",
)
BRASS = Material(
    ["#2e2418", "#4a3a24", "#6c5634", "#8c744a"],
    line="#120d07",
    gloss=0.12,
    spec="#d8c08a",
)
CLOTH = Material(["#1e1a18", "#2e2824", "#423930", "#574b3e"], line="#0c0a08")
BEAD = Material(
    ["#2a0f0c", "#4a1a14", "#6e2a1e", "#8e4030"],
    line="#120605",
    gloss=0.18,
    spec="#e0a08a",
)
RECESS = Material(["#07080b"], rim=False, ambient=1.0, dither=0)
CORE = Material(["#2f86c8", "#7cc8ff", "#e6f6ff"], emissive=True)
CORE_LOW = Material(["#1d4f80", "#3e8ed0", "#a8dcff"], emissive=True)
OPTIC = Material(["#9fdcff", "#eaf8ff"], emissive=True)
OPTIC_DIM = Material(["#3a7fb0"], emissive=True)
STEAM = [
    Material(["#7d8594", "#a3abb8", "#c5ccd6"], rim=False, ambient=0.5, dither=0),
    Material(["#5c6372", "#788090", "#939bab"], rim=False, ambient=0.5, dither=0),
    Material(["#3d4352", "#4f5666", "#626a7a"], rim=False, ambient=0.5, dither=0),
]
RUST = Material(["#4a2a1c"], rim=False, ambient=1.0, dither=0)


def puff(f: Canvas, c, r, age, seed):
    """A round of steam that cools from pale to the room's dark as it ages,
    and is eaten from its edge inward: a pixel goes once its own noise falls
    under the puff's age, so it thins in clumps rather than a checker, and
    the same pixel stays gone while the puff drifts."""
    s = space.geometry.ellipse(c, r, r * 0.85)
    lx = np.floor(space.geometry.xx - c[0])
    ly = np.floor(space.geometry.yy - c[1])
    h = np.sin(lx * 12.9898 + ly * 78.233 + seed * 37.719) * 43758.5453
    noise = h - np.floor(h)
    edge = np.sqrt(
        ((space.geometry.xx - c[0]) / r) ** 2
        + ((space.geometry.yy - c[1]) / (r * 0.85)) ** 2
    )
    keep = noise * 0.6 + (1 - edge) * 0.6 > age * 1.1
    mat = STEAM[min(2, int(age * 3))]
    f.draw(s, mat, lines=False, outline=False, clip=keep)


def frame(t: float) -> Canvas:
    f = Canvas(
        size=space.size,
        style=Style(rim="#8fd0ff", rim_strength=0.38, outline="#050608"),
    )
    # two slow breaths a loop; the chassis sinks on the exhale
    breath = (1 - math.cos(math.tau * t * 2)) / 2
    heave = round(breath)  # torso, head and arms rise a pixel
    sway = wave(t, 1)

    # --- steam from the back vents, each puff born on an exhale -----------
    vents = ((49, 67 - heave), (53, 64 - heave))
    for k in range(2):  # two exhales a loop
        for v, (vx, vy) in enumerate(vents):
            for j in range(4):  # a short plume of puffs per exhale
                age = (t - (0.5 * k + 0.02 + v * 0.05 + j * 0.025)) % 1.0
                life = 0.55
                if age < life:
                    u = age / life
                    r = 1.6 + u * 5.0 - j * 0.2
                    x = vx - u * 11 + 1.2 * math.sin(math.tau * u * 1.3 + v + j)
                    y = vy - 1 - u * 13 * (1 - 0.3 * u) + j * 0.6
                    puff(f, (x, y), r, u, k * 8 + v * 4 + j)

    # --- legs: short, thick, planted wide ---------------------------------
    f.capsule((71, 100), (75, 110), 4.6, GUN_DARK, end_radius=3.8, group="farleg")
    f.capsule((75, 110), (76, 120), 3.8, GUN_DARK, end_radius=3.4, group="farleg")
    f.ellipse((75, 110), (3.2, 3.0), BRASS, group="farknee")
    f.polygon(
        [(71, 119), (82, 119), (85, 126), (70, 126)],
        GUN_DARK,
        normal=(0.1, -0.6, 1),
        bulge=0.5,
        group="farboot",
    )

    # --- the far arm, hanging forward, its fist by the far knee ------------
    fsh = (79, 78 - heave)
    felb = (84, 89 - heave)
    ffist = (85, 102 - heave)
    f.capsule(fsh, felb, 3.6, GUN_DARK, end_radius=3.0, group="farm")
    f.capsule(
        felb, (ffist[0], ffist[1] - 4), 3.0, GUN_DARK, end_radius=4.2, group="farm"
    )
    f.ellipse(ffist, (5.0, 5.4), GUN_DARK, group="farfist")
    f.polygon(
        [
            (ffist[0] + 1, ffist[1] - 3),
            (ffist[0] + 5, ffist[1] - 2),
            (ffist[0] + 5, ffist[1] + 3),
            (ffist[0] + 1, ffist[1] + 4),
        ],
        GUN_DARK,
        normal=(0.5, -0.2, 1),
        group="farfist",
    )

    # --- the far pauldron, behind the head ---------------------------------
    f.ellipse((78, 75 - heave), (6.0, 5.0), GUN, rotation=0.3, group="farpaul")

    # --- pelvis and the near leg -------------------------------------------
    f.polygon(
        [(56, 95 - heave), (76, 95 - heave), (75, 103), (58, 103)],
        GUN_DARK,
        normal=(0, -0.3, 1),
        bulge=0.7,
        group="pelvis",
    )
    f.capsule((60, 101), (57, 111), 5.0, GUN, end_radius=4.0, group="nearleg")
    f.capsule((57, 111), (57, 120), 4.0, GUN, end_radius=3.6, group="nearleg")
    f.ellipse((57, 111), (3.4, 3.2), BRASS, group="nearknee")
    f.polygon(
        [(51, 119), (63, 119), (66, 126), (50, 126)],
        GUN,
        normal=(0.1, -0.6, 1),
        bulge=0.5,
        group="nearboot",
    )

    # --- rags at the waist, swinging ---------------------------------------
    for i, (x0, ln, w, ph) in enumerate(
        ((65, 19, 4.4, 0.0), (72, 13, 3.2, 0.3), (59, 12, 3.0, 0.6))
    ):
        pts = []
        for j in range(6):
            u = j / 5
            pts.append(
                (
                    x0
                    + sway * 1.4 * u * u
                    + 0.8 * u * math.sin(math.tau * (t * 2 + ph - u * 0.7)),
                    97 - heave + u * ln,
                )
            )
        widths = [w * (1 - 0.3 * j / 5) for j in range(6)]
        twist = [0.5 * math.sin(math.tau * (t * 2 + ph - j / 5)) for j in range(6)]
        f.ribbon(pts, widths, CLOTH, twist=twist, group=f"rag{i}")
    # a belt of brass over the rags
    f.polygon(
        [(56, 94 - heave), (77, 94 - heave), (77, 98 - heave), (56, 98 - heave)],
        BRASS,
        normal=(0, -0.2, 1),
        bulge=0.6,
        group="belt",
    )

    # --- the chassis: a barrel chest leaning forward -----------------------
    h = heave
    chest = [
        (52, 80 - h),
        (55, 72 - h),
        (62, 68 - h),
        (72, 68 - h),
        (80, 72 - h),
        (84, 80 - h),
        (82, 90 - h),
        (76, 95 - h),
        (58, 95 - h),
        (53, 89 - h),
    ]
    f.polygon(chest, GUN, normal=(-0.1, -0.3, 1), bulge=1.0, group="chest")
    # back vents, two short stacks
    f.capsule((51, 74 - h), (49, 68 - h), 1.8, GUN_DARK, end_radius=1.6, group="vent0")
    f.capsule((55, 71 - h), (53, 65 - h), 1.8, GUN_DARK, end_radius=1.6, group="vent1")
    f.pixels([(49, 67 - h), (53, 64 - h)], RECESS, group="ventmouth", lines=False)
    # the grille: a recess, the core behind it, bars across it
    beat = 0.5 + 0.5 * math.cos(math.tau * t * 2)  # brightest on the inhale's top
    gx0, gy0, gx1, gy1 = 70, 82 - h, 79, 91 - h
    f.polygon(
        [(gx0, gy0), (gx1, gy0 - 1), (gx1 + 1, gy1 - 1), (gx0 + 1, gy1)],
        RECESS,
        group="grille",
        lines=False,
    )
    f.ellipse(
        ((gx0 + gx1) / 2 + 0.5, (gy0 + gy1) / 2),
        (3.0 + beat * 1.3, 3.2 + beat * 1.1),
        CORE if beat > 0.35 else CORE_LOW,
        group="core",
    )
    for yy in range(gy0 + 1, gy1, 2):
        f.polygon(
            [(gx0, yy), (gx1 + 1, yy - 0.6), (gx1 + 1, yy + 0.4), (gx0, yy + 1)],
            GUN_DARK,
            group="bars",
            lines=False,
        )
    # rivets and rust on the plating
    f.pixels(
        [(58, 76 - h), (62, 73 - h), (57, 86 - h), (64, 91 - h)],
        Material(["#7c8794"], rim=False, ambient=1.0, dither=0),
        group="rivets",
    )
    f.pixels(
        [(60, 88 - h), (61, 88 - h), (60, 89 - h), (66, 72 - h)], RUST, group="rust"
    )

    # --- the head under its cowl, sunk low and forward -------------------
    hx, hy = 80, 71 - h
    cowl = [
        (hx - 8, hy + 6),
        (hx - 8, hy - 2),
        (hx - 5 + sway * 0.4, hy - 7),
        (hx + 1, hy - 8),
        (hx + 6, hy - 5),
        (hx + 8, hy + 1),
        (hx + 7, hy + 7),
        (hx - 3, hy + 9),
    ]
    f.polygon(cowl, CLOTH, normal=(-0.3, -0.5, 1), bulge=1.0, group="cowl")
    # the opening, deep in shadow, and the faceplate inside it
    f.ellipse(
        (hx + 3.5, hy + 1.5),
        (3.6, 4.4),
        RECESS,
        rotation=0.2,
        group="face",
        lines=False,
    )
    f.polygon(
        [(hx + 2, hy - 1), (hx + 6, hy), (hx + 6, hy + 5), (hx + 3, hy + 5)],
        GUN_DARK,
        normal=(0.3, -0.2, 1),
        group="plate",
        lines=False,
    )
    # the optic: refocuses (narrows, flares) once, sputters once
    focus = pulse(t, 0.25, 0.06)
    flicker = pulse(t, 0.68, 0.008) > 0 or pulse(t, 0.705, 0.006) > 0
    ox, oy = hx + 4.5, hy + 1.5
    if flicker:
        f.pixels([(ox, oy)], OPTIC_DIM, group="optic")
    elif focus > 0.4:
        f.pixels([(ox, oy)], Material(["#ffffff"], emissive=True), group="optic")
    else:
        f.pixels(
            [(ox, oy), (ox + 1, oy), (ox, oy + 1), (ox + 1, oy + 1)],
            OPTIC,
            group="optic",
        )
        f.pixels([(ox, oy)], Material(["#ffffff"], emissive=True), group="optic")
    # ragged cowl hem over the shoulders
    hem: list[tuple[float, float]] = [(hx - 10, hy + 6)]
    for i, (dx, dy) in enumerate(
        ((-9, 10), (-6, 8), (-3, 11), (0, 8), (3, 10), (6, 7))
    ):
        hem.append(
            (
                hx + dx + sway * 0.8,
                hy + dy + 0.8 * math.sin(math.tau * (t * 2 + i * 0.17)),
            )
        )
    hem.append((hx + 8, hy + 4))
    f.polygon(
        [(hx - 9, hy + 4), (hx + 2, hy + 4)] + hem[::-1],
        CLOTH,
        normal=(-0.2, -0.4, 1),
        bulge=0.8,
        group="cowlhem",
    )

    # --- prayer beads across the chest, swinging --------------------------
    swing = 0.9 * wave(t, 2, -0.12)
    beads = []
    n = 7
    for i in range(n):
        u = i / (n - 1)
        x = 65 + u * 13
        y = 77 - h + 7 * math.sin(math.pi * u) ** 1.2 + (swing * math.sin(math.pi * u))
        x += swing * 1.5 * math.sin(math.pi * u)
        beads.append((x, y))
    for i, (x, y) in enumerate(beads):
        r = 2.3 if i == n // 2 else 1.4
        f.ellipse((x, y), (r, r), BEAD, group=f"bead{i}")

    # --- the near pauldron, great and stepped -----------------------------
    px, py = 56, 74 - h
    f.ellipse((px, py + 0.5), (10.0, 7.4), BRASS, rotation=-0.22, group="paul")
    f.ellipse((px + 0.4, py), (9.0, 6.4), GUN, rotation=-0.22, group="paul")
    f.polygon(
        [(px - 9, py + 3), (px + 8, py + 2), (px + 7.5, py + 6.5), (px - 8, py + 7)],
        GUN_DARK,
        normal=(-0.2, 0.3, 1),
        bulge=0.6,
        group="paul2",
    )
    f.pixels(
        [(px - 4, py - 2), (px + 3, py - 3)],
        Material(["#8b97a4"], rim=False, ambient=1.0, dither=0),
        group="paulriv",
    )

    # --- the near arm and its great gauntlet ------------------------------
    nelb = (52, 90 - h)
    wrist = (56, 100 - h)
    f.capsule((55, 80 - h), nelb, 4.0, GUN, end_radius=3.4, group="narm")
    f.capsule(nelb, wrist, 3.4, GUN, end_radius=4.6, group="narm")
    f.ellipse(nelb, (2.6, 2.4), BRASS, group="nelbow")
    # the fist opens and clenches once a loop
    opened = smooth(pulse(t, 0.58, 0.14) * 1.6)
    fx, fy = 58, 107 - h
    f.polygon(
        [(fx - 6, fy - 8), (fx + 5, fy - 8), (fx + 6, fy - 2), (fx - 6, fy - 2)],
        GUN,
        normal=(-0.2, -0.3, 1),
        bulge=0.8,
        group="gauntlet",
    )
    f.polygon(
        [
            (fx - 6.5, fy - 9),
            (fx + 5.5, fy - 9),
            (fx + 5.5, fy - 7.5),
            (fx - 6.5, fy - 7.5),
        ],
        BRASS,
        group="cuff",
    )
    if opened < 0.5:
        # clenched: a great rounded fist, knuckle plates forward
        f.ellipse((fx, fy + 1), (6.6, 5.4), GUN, group="fist")
        f.polygon(
            [(fx + 2, fy - 3), (fx + 7, fy - 2), (fx + 7, fy + 4), (fx + 2, fy + 5)],
            GUN_DARK,
            normal=(0.6, -0.1, 1),
            bulge=0.5,
            group="knuckles",
        )
        f.pixels(
            [(fx + 6, fy - 1 + i * 2) for i in range(3)],
            Material(["#9aa6b3"], rim=False, ambient=1.0, dither=0),
            group="knuckle",
        )
    else:
        # open: a broad palm, four heavy fingers splayed down
        spread = (opened - 0.5) * 2
        f.ellipse((fx, fy), (6.0, 4.0), GUN, group="palm")
        for k in range(4):
            bx = fx - 4.5 + k * 3
            tip = (
                bx + (k - 1.5) * 1.0 * spread,
                fy + 6 + 2 * spread - abs(k - 1.5) * 0.7,
            )
            f.capsule((bx, fy + 2), tip, 1.6, GUN, end_radius=1.3, group=f"finger{k}")
        f.capsule(
            (fx + 5, fy - 2),
            (fx + 7.5 + spread, fy + 2),
            1.6,
            GUN,
            end_radius=1.3,
            group="thumb",
        )
    _ = np
    return f
