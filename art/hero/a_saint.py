"""A — The Neon Saint.

A slender hooded figure with no face: darkness under a pointed cowl and two
pinpoint eyes. Behind the head hangs a broken neon halo, its tubes slowly
turning; one of them sputters. A ragged capelet over the shoulders, a fitted
dark body, a magenta tabard and sash, forearms and fists bound in bone-white
wraps. Serene: the breath lifts the shoulders, the cloth moves on its own.
"""

import math

from art.motion import pulse, wave
from tinyworld import Canvas, Material, Style

from .space import space

TITLE = "The Neon Saint"
FRAMES = 64
FPS = 20

CLOAK = Material(["#140f1d", "#221a30", "#342844", "#4a3a5e"], line="#08060c")
CAPE = Material(["#0e0b14", "#17121f", "#221b2d", "#30263e"], line="#050307")
BODY = Material(["#0f0c15", "#1a1622", "#28222f", "#3a3242"], line="#060408")
LINING = Material(["#2a0a1d", "#4a1230", "#6b1c42"], line="#14040c")
WRAP = Material(["#5d5862", "#948e96", "#c9c1bf", "#efe7df"], line="#2a2630")
SHIN = Material(["#1f1a26", "#2f2838", "#433a4e", "#585066"], line="#08060c")
VOID = Material(["#040308"], rim=False, ambient=1.0, dither=0)
SASH = Material(["#3b0c2a", "#64164a", "#8e2468", "#b23a86"], line="#1a0512")
NEON = Material(["#ff2a8a", "#ff6cbc", "#ffd6ee"], emissive=True)
NEON_DIM = Material(["#6a1844", "#8e2a5e"], emissive=True)
EYE = Material(["#ffe6f4"], emissive=True)
MOTE = Material(["#ff8acb"], emissive=True)
GLYPH = Material(["#ff6cbc"], emissive=True)


def halo(f: Canvas, cx, cy, t):
    """Six neon tubes in a ring with gaps, turning a sixth of a turn a loop
    so the loop closes; the third sputters now and then."""
    r = 12.5
    n = 6
    turn = t * (math.tau / n)
    for k in range(n):
        a0 = turn + k * math.tau / n + 0.18
        a1 = a0 + math.tau / n - 0.46
        out = any(
            pulse(t, at, w) > 0
            for at, w in ((0.31, 0.012), (0.355, 0.01), (0.72, 0.016))
        )
        mat = NEON_DIM if (k == 2 and out) else NEON
        for s in range(5):
            b0 = a0 + (a1 - a0) * s / 5
            b1 = a0 + (a1 - a0) * (s + 1) / 5
            p0 = (cx + r * math.cos(b0), cy + r * math.sin(b0))
            p1 = (cx + r * math.cos(b1), cy + r * math.sin(b1))
            f.capsule(p0, p1, 0.95, mat)


def frame(t: float) -> Canvas:
    f = Canvas(
        size=space.size, style=Style(rim="#ff8fd0", rim_strength=0.4, outline="#07050b")
    )
    breath = (1 - math.cos(math.tau * t * 2)) / 2  # two breaths a loop
    lift = round(breath)  # chest, arms and head rise a pixel
    sway = wave(t, 1)  # the cloth's slow drift
    flut = lambda ph: math.sin(math.tau * (t * 2 + ph))  # noqa: E731

    hx, hy = 68, 63 - lift  # middle of the hood
    sy = 73 - lift  # shoulder line

    halo(f, hx - 1, hy - 2 + round(0.5 * wave(t, 1, 0.25)), t)

    # the sash's long back tail, behind the legs
    pts, widths = [], []
    for i in range(8):
        u = i / 7
        pts.append((60 - u * 5 + sway * 3 * u * u + 1.2 * u * flut(-u), 92 + u * 30))
        widths.append(4.2 - u * 1.2)
    f.ribbon(
        pts, widths, LINING, twist=[0.5 * flut(-i / 7) for i in range(8)], group="tail"
    )

    # far leg, a little forward and bent; near leg straight, bearing weight
    f.capsule((70, 95), (73, 109), 3.4, BODY, end_radius=2.7, group="farleg")
    f.capsule((73, 109), (74, 122), 2.7, SHIN, end_radius=2.0, group="farshin")
    f.polygon(
        [(71, 121.5), (80, 122.5), (80, 126), (71, 126)],
        BODY,
        bulge=0.4,
        group="farshin",
    )
    f.capsule((64, 95), (62, 109), 3.6, BODY, end_radius=2.9, group="nearleg")
    f.capsule((62, 109), (61, 122), 2.9, SHIN, end_radius=2.2, group="nearshin")
    f.polygon(
        [(57, 121.5), (66, 122.5), (66, 126), (57, 126)],
        BODY,
        bulge=0.4,
        group="nearshin",
    )

    # the far arm, hanging just forward of the body
    fsh = (75, sy + 2)
    felb = (78, sy + 12)
    fhand = (80 + 0.4 * sway, sy + 21)
    f.capsule(fsh, felb, 3.0, CLOAK, end_radius=2.5, group="farm")
    f.capsule(felb, fhand, 2.4, BODY, end_radius=2.1, group="farm")
    f.capsule(
        (felb[0] + 0.8, felb[1] + 4), fhand, 2.5, WRAP, end_radius=2.3, group="farm"
    )
    f.ellipse((fhand[0] + 0.6, fhand[1] + 1.6), (2.4, 2.6), WRAP, group="farm")

    # torso: broad at the chest, drawn in at the waist
    f.polygon(
        [
            (60, sy),
            (75, sy),
            (73, sy + 12),
            (71, 93),
            (72, 98),
            (61, 98),
            (62, 93),
            (61, sy + 12),
        ],
        BODY,
        normal=(-0.15, -0.2, 1),
        bulge=0.8,
        group="torso",
    )
    # sash wound at the waist, its knot on the near hip
    f.polygon(
        [(61, 90), (72, 90), (72.5, 95), (60.5, 95)], SASH, bulge=0.6, group="sash"
    )
    f.ellipse((61, 93), (2.2, 2.0), SASH, group="sash")
    # the tabard down the front, swinging from the sash
    pts, widths = [], []
    for i in range(7):
        u = i / 6
        pts.append((67.5 + sway * 1.6 * u * u + 0.9 * u * flut(0.15 - u), 93 + u * 21))
        widths.append(4.6 - u * 1.0)
    f.ribbon(
        pts,
        widths,
        SASH,
        twist=[0.45 * flut(0.15 - i / 6) for i in range(7)],
        group="tabard",
    )
    gx, gy = pts[4]
    f.pixels(
        [(gx, gy - 1), (gx, gy + 1), (gx - 1, gy), (gx + 1, gy), (gx, gy + 3)],
        GLYPH,
        group="tabard",
    )

    # the near arm, hanging at ease
    nsh = (60, sy + 2)
    nelb = (57, sy + 12)
    nhand = (59.5 + 0.4 * sway, sy + 22)
    f.capsule(nsh, nelb, 3.2, CLOAK, end_radius=2.7, group="narm")
    f.capsule(nelb, nhand, 2.6, BODY, end_radius=2.3, group="narm")
    f.capsule(
        (nelb[0] + 0.9, nelb[1] + 4), nhand, 2.7, WRAP, end_radius=2.4, group="narm"
    )
    f.ellipse((nhand[0] + 0.4, nhand[1] + 1.6), (2.6, 2.8), WRAP, group="narm")
    knuckles = [(nhand[0] + 1.6, nhand[1] + 0.5 + i) for i in range(3)]
    f.pixels(knuckles, Material(["#8a8290"], rim=False), group="narm")
    tail = [
        (nhand[0] - 1.5, nhand[1] - 2),
        (nhand[0] - 3 + sway, nhand[1] + 3),
        (nhand[0] - 3.5 + sway * 1.6, nhand[1] + 8),
    ]
    f.ribbon(tail, [1.3, 1.1, 0.8], WRAP, group="narm")

    # the capelet, ragged at its hem, lifting on the drift
    hem = []
    for i, (x, y) in enumerate(
        (
            (56, 80),
            (58, 84),
            (61, 81),
            (64, 85),
            (68, 82),
            (71, 86),
            (75, 82),
            (78, 84),
            (79, 79),
        )
    ):
        u = i / 8
        hem.append((x + sway * (1.2 + u), y + 1.4 * flut(0.1 + u * 0.9) - lift))
    cape = (
        [(63, sy - 4), (73, sy - 4), (78, sy - 1), (80, sy + 3)]
        + hem[::-1]
        + [(55, sy + 3), (58, sy - 1)]
    )
    f.polygon(cape, CAPE, normal=(-0.25, -0.45, 1), bulge=0.9, group="cape")

    # the cowl, peaked high at the back, a void for a face
    hood = [
        (hx - 6, hy + 9),
        (hx - 7, hy + 1),
        (hx - 9 + sway * 0.5, hy - 4),
        (hx - 13 + sway, hy - 6),
        (hx - 4, hy - 8),
        (hx + 3, hy - 8),
        (hx + 7, hy - 4),
        (hx + 7.5, hy + 3),
        (hx + 6, hy + 10),
    ]
    f.polygon(hood, CLOAK, normal=(-0.3, -0.5, 1), bulge=1.0, group="hood")
    f.ellipse(
        (hx + 3, hy + 1.5), (3.8, 5.2), VOID, rotation=0.12, group="face", lines=False
    )
    if pulse(t, 0.82, 0.03) <= 0.5:  # a slow blink once a loop
        f.pixels([(hx + 2, hy + 1), (hx + 5, hy + 1)], EYE, group="face")

    # motes falling off the halo, on whole trips a loop
    for k, (x0, ph, trips) in enumerate(
        ((hx - 15, 0.1, 1), (hx + 8, 0.55, 1), (hx - 7, 0.8, 2), (hx + 11, 0.3, 2))
    ):
        u = (t * trips + ph) % 1.0
        y = hy - 10 + u * 34
        x = x0 + 1.5 * math.sin(math.tau * (u * 1.5 + k * 0.3))
        if 0.08 < u < 0.92:
            f.pixels([(x, y)], MOTE)
    return f
