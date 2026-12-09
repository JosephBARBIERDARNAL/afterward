"""G — The Hologram Clerk.

Nobody is there: a squat projector pedestal on the floor, and over it, made
of mint light, the clerk it was built to show. A half figure from the waist
up, in a high-collared uniform and a peaked cap, one hand out, palm up,
turning an amber wireframe of whatever is for sale. The light is cut into
scanlines that roll upward, and once a loop its head jumps sideways and
snaps back.

It is the only design made of light rather than matter, so at any size it
reads as something else entirely from the solid, dark bodies that fight.

Idle: the scanlines roll; the clerk breathes and nods; the wireframe spins
over its palm; the projector's ring lights chase; once a loop it glitches.
"""

from __future__ import annotations

import math

from art.motion import pulse, wave
from tinyworld import Canvas, Material, Style

from .palette import (
    AMBER,
    AMBER_DIM,
    CERAMIC,
    CERAMIC_DEEP,
    GOLD_GLINT,
    HOLO,
    HOLO_DIM,
    MINT_DOT,
    OUTLINE,
    POLY,
    RIM,
    RIM_STRENGTH,
)
from .space import space

TITLE = "The Hologram Clerk"
HEIGHT_H = 1.9
FRAMES = 48
FPS = 12

CUBE_EDGES = [
    (0, 1),
    (1, 3),
    (3, 2),
    (2, 0),
    (4, 5),
    (5, 7),
    (7, 6),
    (6, 4),
    (0, 4),
    (1, 5),
    (2, 6),
    (3, 7),
]
WIRE = Material(["#ffc062"], emissive=True)
SHELL = Material(["#86f5cf", "#2fa47f", "#17654f", "#114d3d"], emissive=True)
EDGE = Material(["#86f5cf"], emissive=True)
PIP = Material(["#e0fff4"], emissive=True)
FEATURE = Material(["#06302a"], emissive=True)


def frame(t: float) -> Canvas:
    f = Canvas(
        size=space.size,
        style=Style(rim=RIM, rim_strength=RIM_STRENGTH, outline=OUTLINE),
    )
    scroll = int(t * FRAMES) % 4
    lines = ((space.geometry.yy.astype(int) + scroll) % 4) != 0
    glitch = pulse(t, 0.62, 0.035) > 0
    b = round(0.9 * wave(t, 2, 0.2))
    nod = round(wave(t, 1, 0.1))

    # --- the projector pedestal ----------------------------------------------
    f.polygon(
        [(62, 158), (98, 158), (94, 146), (66, 146)],
        POLY,
        normal=(0, -0.3, 1),
        bulge=0.4,
        group="pedestal",
    )
    f.ellipse((80, 146), (15.0, 3.6), CERAMIC, group="pedestal_top")
    f.ellipse((80, 145), (8.0, 1.8), HOLO, group="lens")
    lit = int(t * 12) % 6
    for k in range(6):
        x = 66 + k * 5.6
        f.pixels(
            [(x, 153), (x + 1, 153)], AMBER if k == lit else AMBER_DIM, group=f"ring{k}"
        )
    f.capsule((62, 157), (98, 157), 1.0, CERAMIC_DEEP, group="pedestal_foot")

    # --- the beam up from the lens: a few sparse rows of dim light ------------
    beam = space.geometry.poly([(72, 144), (88, 144), (104, 128), (56, 128)])
    sparse = ((space.geometry.yy.astype(int) + scroll) % 3 == 0) & (
        (space.geometry.xx.astype(int) + space.geometry.yy.astype(int)) % 2 == 0
    )
    f.draw(beam, HOLO_DIM, group="beam", clip=sparse)

    # --- the clerk, made of light ---------------------------------------------------
    # Edge-lit: the ramp runs from bright at a shape's rim to dim at its
    # middle, so the figure reads as a shell of light.
    gx = 4 if glitch else 0

    def holo(shape, mat=SHELL, group="clerk"):
        f.draw(shape, mat, group=group, clip=lines)

    # torso, fading out at the waist into the beam
    holo(
        space.geometry.poly(
            [
                (66, 130),
                (94, 130),
                (98, 104 + b),
                (95, 88 + b),
                (65, 88 + b),
                (62, 104 + b),
            ],
            bulge=0.9,
        )
    )
    holo(space.geometry.capsule((80, 90 + b), (80, 128), 0.6), EDGE)
    holo(space.geometry.capsule((66, 112), (94, 112), 0.6), EDGE)
    for y in (96, 103):
        holo(space.geometry.dots([(86, y + b), (87, y + b)]), PIP)
    # the far arm behind, the near arm out with its palm up
    holo(space.geometry.capsule((93, 92 + b), (98, 112 + b), 3.6, 3.0), HOLO_DIM)
    sh, el, hand = (68, 93 + b), (59, 108 + b), (47, 104 + b)
    holo(space.geometry.capsule(sh, el, 4.2, 3.4))
    holo(space.geometry.capsule(el, hand, 3.4, 2.6))
    holo(space.geometry.ellipse(hand, 4.0, 2.2))
    # the collar, head and peaked cap: what tears sideways when it glitches
    hx, hy = 79 + nod + gx, 72 + b
    holo(
        space.geometry.poly(
            [(70 + gx, 89 + b), (89 + gx, 89 + b), (86 + gx, 81 + b), (73 + gx, 81 + b)]
        )
    )
    holo(space.geometry.ellipse((hx, hy), 7.5, 8.5))
    holo(
        space.geometry.dots([(hx - 4, hy), (hx - 3, hy), (hx + 1, hy), (hx + 2, hy)]),
        FEATURE,
    )
    holo(space.geometry.capsule((hx - 3, hy + 5), (hx, hy + 5), 0.5), FEATURE)
    holo(space.geometry.ellipse((hx + 1, hy - 8), 8.0, 3.8))
    holo(space.geometry.capsule((hx - 11, hy - 5), (hx - 3, hy - 5), 1.2), EDGE)
    if glitch:
        f.pixels([(x, 81 + b) for x in range(58, 104, 3)], MINT_DOT, group="static")

    # --- the wireframe it is selling, turning over its palm ---------------------------
    cx, cy = hand[0], hand[1] - 13 + round(wave(t, 2))
    a = math.tau * t
    s = 6.0
    pts = []
    for i in range(8):
        x = (1 if i & 1 else -1) * s
        y = (1 if i & 2 else -1) * s
        z = (1 if i & 4 else -1) * s
        x, z = x * math.cos(a) - z * math.sin(a), x * math.sin(a) + z * math.cos(a)
        y, z = (
            y * math.cos(0.5) - z * math.sin(0.5),
            y * math.sin(0.5) + z * math.cos(0.5),
        )
        pts.append((cx + x, cy + y))
    for i, j in CUBE_EDGES:
        f.capsule(pts[i], pts[j], 0.55, WIRE, group="wire")
    f.ellipse((cx, cy), (1.6, 1.6), AMBER, group="wire_core")
    if pulse(t, 0.25, 0.05) > 0 or pulse(t, 0.75, 0.05) > 0:
        f.pixels([(cx + 8, cy - 7), (cx - 8, cy + 6)], GOLD_GLINT, group="glints")
    return f
