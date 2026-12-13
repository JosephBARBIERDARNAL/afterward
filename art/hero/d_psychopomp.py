"""D — The Psychopomp.

A guide of the dead walking Afterward: a lean, jackal-headed god. Tall ears,
a long narrow snout, black fur shaded blue-grey, thin eye slits burning the
pale green of the souls it carries. Gold at the collar, the arms, the ears
and the belt; at the hip a lantern swings, a soul flame flickering in it. A
long dark loincloth and a long tail. Leaning forward on the back leg like a
hound about to run; the ears flick, the tail and the lantern sway.
"""

import math

from art.motion import pulse, wave
from tinyworld import Canvas, Material, Style

from .space import space

TITLE = "The Psychopomp"
FRAMES = 64
FPS = 20

FUR = Material(["#07080d", "#10131c", "#1b2131", "#2a3348"], line="#030406")
FUR_FAR = Material(["#050609", "#0c0e15", "#141826", "#1e2536"], line="#020203")
GOLD = Material(
    ["#5a3a10", "#9a6a1c", "#d4a23a", "#f6d77a"],
    line="#2a1806",
    gloss=0.08,
    spec="#fff4c8",
)
CLOTH = Material(["#0e1a24", "#16283a", "#1f3a50", "#2a4c66"], line="#04080c")
WRAP = Material(["#1e2028", "#2e313c", "#424654", "#585d6c"], line="#0b0c10")
INNER_EAR = Material(["#1a1018", "#2a1824"], line="#030406")
FLAME = Material(["#3fbf8c", "#9cf5cf", "#effff7"], emissive=True)
EYE = Material(["#c4ffe6"], emissive=True)
EMBER = Material(["#8af0c4"], emissive=True)


def frame(t: float) -> Canvas:
    f = Canvas(
        size=space.size,
        style=Style(rim="#8ff0c8", rim_strength=0.28, outline="#030407"),
    )
    breath = (1 - math.cos(math.tau * t * 2)) / 2
    lift = round(breath)  # chest, arms and head rise a pixel
    sway = wave(t, 1)
    flut = lambda ph: math.sin(math.tau * (t * 2 + ph))  # noqa: E731

    sy = 75 - lift  # shoulder line, the chest leaned forward
    hx, hy = 74, 65 - lift  # back of the skull

    # --- the tail, behind everything: an S that sways from the base
    pts, widths, twist = [], [], []
    for i in range(10):
        u = i / 9
        wag = math.sin(math.tau * (t + 0.1 - u * 0.5)) * u
        x = 61 - u * 9 - 3.0 * wag - 4 * u * u * u
        y = 95 + u * 22 - 4 * u**3 + 1.0 * math.sin(math.tau * (t * 2 - u * 0.8)) * u
        pts.append((x, y))
        widths.append(3.2 + 4.2 * math.sin(math.pi * min(1.0, u * 1.15)) ** 0.8)
        twist.append(0.5 * math.sin(math.tau * (t - u * 0.5)))
    f.ribbon(pts, widths, FUR_FAR, twist=twist, group="tail")
    tip = pts[-1]
    f.capsule(
        pts[6],
        pts[7],
        widths[6] / 2 + 0.3,
        GOLD,
        end_radius=widths[7] / 2 + 0.3,
        group="tailring",
    )
    f.ribbon(pts[7:], widths[7:], FUR_FAR, twist=twist[7:], group="tailtip")
    f.ellipse((tip[0] - 0.5, tip[1] - 0.5), (2.2, 2.0), FUR_FAR, group="tailtip")

    # --- the far ear (behind the head)
    f.polygon(
        [(hx + 1, hy - 1), (hx + 5, hy - 2), (hx + 4 + 0.4 * sway, hy - 15)],
        FUR_FAR,
        normal=(0.3, -0.4, 1),
        group="farear",
    )

    # --- far leg, forward and bent, the weight off it
    f.capsule((70, 95), (75, 107), 3.6, FUR_FAR, end_radius=2.8, group="farleg")
    f.capsule((75, 107), (75, 121), 2.6, WRAP, end_radius=2.0, group="farshin")
    f.polygon(
        [(73, 121.5), (82, 122.5), (82, 126), (73, 126)],
        FUR_FAR,
        bulge=0.4,
        group="farshin",
    )
    f.capsule((73, 119), (77, 119), 1.3, GOLD, group="farank")

    # --- far arm, held a little forward, fist ready
    fsh = (76, sy + 2)
    felb = (80, sy + 12)
    fhand = (82 + 0.3 * sway, sy + 21)
    f.capsule(fsh, felb, 2.9, FUR_FAR, end_radius=2.4, group="farm")
    f.capsule(
        (fsh[0] + 1.2, fsh[1] + 3.5),
        (fsh[0] + 2.2, fsh[1] + 5.5),
        3.0,
        GOLD,
        group="farband",
    )
    f.capsule(felb, fhand, 2.4, FUR_FAR, end_radius=2.1, group="farm")
    lerp = lambda a, b, u: (a[0] + (b[0] - a[0]) * u, a[1] + (b[1] - a[1]) * u)  # noqa: E731
    f.capsule(
        lerp(felb, fhand, 0.45), lerp(felb, fhand, 0.7), 2.2, GOLD, group="farbracer"
    )
    f.ellipse((fhand[0] + 0.8, fhand[1] + 0.6), (2.5, 2.5), WRAP, group="farm")

    # --- near leg, straight back, the weight on it
    f.capsule((63, 95), (60, 109), 3.9, FUR, end_radius=3.0, group="nearleg")
    f.capsule((60, 109), (58, 122), 2.9, WRAP, end_radius=2.2, group="nearshin")
    f.polygon(
        [(55, 121.5), (64, 122.5), (64, 126), (55, 126)],
        FUR,
        bulge=0.4,
        group="nearshin",
    )
    f.capsule((56, 119), (60.5, 119), 1.4, GOLD, group="nearank")

    # --- torso: a deep chest leaned forward over a narrow waist
    f.polygon(
        [
            (62, sy + 1),
            (77, sy),
            (78, sy + 6),
            (73, sy + 13),
            (71, 91),
            (72, 97),
            (61, 97),
            (62, 91),
            (61, sy + 10),
        ],
        FUR,
        normal=(-0.15, -0.2, 1),
        bulge=0.8,
        group="torso",
    )
    # ribs of shadow across the belly
    for i, y in enumerate((sy + 12, sy + 14)):
        f.capsule(
            (65, y), (70, y - 0.5), 0.5, Material(["#0a0c12"], rim=False), group="torso"
        )

    # --- the loincloth, long and dark, its hem edged in gold
    pts, widths, twist = [], [], []
    for i in range(8):
        u = i / 7
        pts.append((68 + 2.2 * sway * u * u + 1.0 * u * flut(0.12 - u), 93 + u * 25))
        widths.append(6.2 - u * 1.8)
        twist.append(0.5 * flut(0.12 - u))
    f.ribbon(pts, widths, CLOTH, twist=twist, group="cloth")

    # --- the belt
    f.polygon(
        [(61, 90), (72, 89.5), (72.5, 94), (60.5, 94.5)], GOLD, bulge=0.6, group="belt"
    )
    f.pixels([(66, 91), (66, 92)], Material(["#5a3a10"], rim=False), group="belt")

    # --- the lantern, hanging from the near hip on a short chain, swinging
    swing = 0.22 * math.sin(math.tau * (t + 0.05)) + 0.06 * math.sin(
        math.tau * (t * 3 + 0.3)
    )
    ax, ay = 60, 94
    ln = 9.0
    lx, ly = ax + ln * math.sin(swing), ay + ln * math.cos(swing)
    for k in range(4):
        u = (k + 0.5) / 4
        f.pixels(
            [(ax + (lx - ax) * u, ay + (ly - ay) * u)],
            GOLD,
            group="chain",
            outline=False,
        )
    # the cage: a cap, two bars, a base
    cs, ss = math.cos(swing), math.sin(swing)

    def at(dx, dy):
        return (lx + dx * cs + dy * ss, ly - dx * ss + dy * cs)

    f.polygon([at(-2.5, 0), at(2.5, 0), at(3.2, 2), at(-3.2, 2)], GOLD, group="lantern")
    fl = 0.5 + 0.5 * math.sin(math.tau * t * 5) * math.sin(math.tau * (t * 3 + 0.2))
    f.ellipse(at(0, 5.5 - 0.5 * fl), (2.1, 3.0 + 0.8 * fl), FLAME, group="lantern")
    f.capsule(at(-3, 2), at(-3, 8.5), 0.6, GOLD, group="lantern")
    f.capsule(at(3, 2), at(3, 8.5), 0.6, GOLD, group="lantern")
    f.polygon(
        [at(-3.4, 8.5), at(3.4, 8.5), at(2.5, 10.5), at(-2.5, 10.5)],
        GOLD,
        group="lantern",
    )

    # soul embers rising off the lantern, whole trips a loop
    for k, (ph, trips, dx) in enumerate(
        ((0.0, 2, -1), (0.37, 2, 1.5), (0.7, 1, 0), (0.15, 3, 2))
    ):
        u = (t * trips + ph) % 1.0
        ex = lx + dx + 1.8 * math.sin(math.tau * (u * 1.3 + k * 0.4))
        ey = ly + 3 - u * 18
        if u < 0.85:
            f.pixels([(ex, ey)], EMBER)

    # --- near arm, hanging forward of the hip, fist loose
    nsh = (63, sy + 2)
    nelb = (60, sy + 13)
    nhand = (64 + 0.3 * sway, sy + 23)
    f.capsule(nsh, nelb, 3.2, FUR, end_radius=2.7, group="narm")
    f.capsule(
        (nsh[0] - 1.2, nsh[1] + 4), (nsh[0] - 2, nsh[1] + 6.5), 3.3, GOLD, group="nband"
    )
    f.capsule(nelb, nhand, 2.6, FUR, end_radius=2.3, group="narm")
    f.capsule(
        lerp(nelb, nhand, 0.45), lerp(nelb, nhand, 0.7), 2.4, GOLD, group="nbracer"
    )
    f.ellipse((nhand[0] + 0.7, nhand[1] + 0.9), (2.7, 2.7), WRAP, group="narm")
    f.pixels(
        [(nhand[0] + 2.4, nhand[1] + y) for y in (0, 1, 2)],
        Material(["#24242c"], rim=False),
        group="narm",
    )

    # --- the broad collar over the shoulders
    f.polygon(
        [
            (62, sy - 1),
            (66, sy - 3),
            (72, sy - 3),
            (77, sy - 2),
            (79, sy + 2),
            (75, sy + 5),
            (69, sy + 6),
            (64, sy + 5),
            (61, sy + 3),
        ],
        GOLD,
        normal=(-0.1, -0.6, 1),
        bulge=0.7,
        group="collar",
    )
    f.capsule(
        (64, sy + 3),
        (76, sy + 2),
        0.5,
        Material(["#5a3a10"], rim=False),
        group="collar",
    )

    # --- the neck and head: a skull, a long snout, the near ear
    f.capsule((70, sy - 1), (hx, hy + 2), 3.8, FUR, end_radius=3.6, group="head")
    f.ellipse((hx + 1, hy), (5.2, 4.8), FUR, rotation=-0.1, group="head")
    snout = [
        (hx + 2, hy - 3),
        (hx + 7, hy - 1.5),
        (hx + 12, hy + 1.5),
        (hx + 12.5, hy + 3),
        (hx + 7, hy + 4.5),
        (hx + 2, hy + 4),
    ]
    f.polygon(snout, FUR, normal=(0.1, -0.5, 1), bulge=0.6, group="head")
    # nose and jaw line
    f.pixels(
        [(hx + 12, hy + 2), (hx + 11.5, hy + 1.6)],
        Material(["#000000"], rim=False),
        group="head",
    )
    f.capsule(
        (hx + 5, hy + 3.4),
        (hx + 10, hy + 3.2),
        0.4,
        Material(["#05060a"], rim=False),
        group="head",
    )
    # the near ear, flicking twice now and then
    flick = max(pulse(t, 0.3, 0.025), pulse(t, 0.36, 0.025), pulse(t, 0.78, 0.03))
    back = 2.5 * flick
    ear = [(hx - 3, hy - 1), (hx + 2, hy - 3), (hx - 3 - back, hy - 17 + 1.2 * flick)]
    f.polygon(ear, FUR, normal=(-0.4, -0.3, 1), bulge=0.3, group="ear")
    f.polygon(
        [
            (hx - 1.6, hy - 3),
            (hx + 0.4, hy - 3.6),
            (hx - 2.8 - back * 0.9, hy - 13 + flick),
        ],
        INNER_EAR,
        group="ear",
    )
    # gold ear cuff
    f.capsule(
        (hx - 2.6 - back * 0.25, hy - 6),
        (hx + 0.2 - back * 0.25, hy - 7),
        0.9,
        GOLD,
        group="cuff",
    )
    # the eye: a thin slit that narrows to nothing in a blink
    blink = pulse(t, 0.6, 0.02) > 0.4
    if not blink:
        f.pixels(
            [(hx + 3, hy - 0.6), (hx + 4, hy - 0.8), (hx + 5, hy - 1.2)],
            EYE,
            group="eye",
        )
    return f
