"""L — The Voxel Familiar (after G).

The shop's mascot, and the only thing left of it: a hologram cat sitting on
a puck of an emitter, built of fat square voxels of mint light with gaps
between them, like an old low-resolution screen. Its eyes are two amber
blocks; a voxel coin turns over its head.

Where G is a smooth, edge-lit person, this is small, blocky and animal, the
pixel grid itself showing: the same idea read in a different register.

Idle: the tail sways; an ear flicks; it blinks; the coin spins; once a loop
it breaks up into loose voxels that drift upward and snaps back together.
"""

from __future__ import annotations

import math

import numpy as np

from art.motion import pulse, wave
from tinyworld import Canvas, Material, Shape, Style

from .palette import (
    AMBER,
    AMBER_DIM,
    CERAMIC,
    HOLO_DIM,
    MINT_DOT,
    OUTLINE,
    POLY,
    RIM,
    RIM_STRENGTH,
)
from .space import space

TITLE = "The Voxel Familiar"
HEIGHT_H = 1.35
FRAMES = 48
FPS = 12

V = 3  # a voxel's side, of which the last row and column are a gap
BODY = Material(["#7cf0c8"], emissive=True)
SHADE = Material(["#1f8466"], emissive=True)
DEEP = Material(["#1a6e55"], emissive=True)
EYE = Material(["#ffb347"], emissive=True)
COIN = Material(["#ffd27a"], emissive=True)


def voxels(shape: Shape, lift=None) -> Shape:
    """`shape` cut into voxels: a cell is lit if its centre is inside, drawn
    as a (V-1)-pixel square. `lift(cell_x, cell_y)` may move a cell up."""
    m = shape.mask
    h, w = m.shape
    out = np.zeros_like(m)
    for cy in range(0, h - V + 1, V):
        for cx in range(0, w - V + 1, V):
            if m[cy + V // 2, cx + V // 2]:
                dy = lift(cx, cy) if lift else 0
                y0 = cy - dy
                if 0 <= y0 < h - V:
                    out[y0 : y0 + V - 1, cx : cx + V - 1] = True
    return Shape(out, None)


def frame(t: float) -> Canvas:
    f = Canvas(
        size=space.size,
        style=Style(rim=RIM, rim_strength=RIM_STRENGTH, outline=OUTLINE),
    )
    scatter = pulse(t, 0.7, 0.08)  # 0 whole, 1 at its most broken

    def lift(cx, cy):
        if scatter <= 0:
            return 0
        n = (cx * 73856093 ^ cy * 19349663) % 97 / 97.0
        return round(scatter * (2 + 10 * n)) if n > 0.35 else 0

    def vox(shape, mat, group):
        f.draw(voxels(shape, lift), mat, group=group)

    tail = wave(t, 1)
    flick = pulse(t, 0.25, 0.04) > 0
    blink = pulse(t, 0.5, 0.025) > 0
    b = 0 if (t * 2) % 1.0 < 0.5 else -V  # breathes one voxel

    # --- the emitter puck ----------------------------------------------------------
    f.polygon(
        [(60, 159), (102, 159), (98, 150), (64, 150)], POLY, bulge=0.4, group="puck"
    )
    f.ellipse((81, 150), (17.0, 3.0), CERAMIC, group="puck_top")
    f.ellipse((81, 149), (12.0, 1.6), HOLO_DIM, group="puck_light")
    for k in range(4):
        f.pixels(
            [(68 + k * 9, 155), (69 + k * 9, 155)],
            AMBER if int(t * 8) % 4 == k else AMBER_DIM,
            group=f"puck_dot{k}",
        )

    # --- the cat, in voxels ------------------------------------------------------------
    # the tail, swaying up behind
    tp = [
        (96, 140),
        (104 + tail * 2, 132),
        (106 + tail * 5, 120),
        (102 + tail * 7, 110),
    ]
    for a, z in zip(tp, tp[1:]):
        vox(space.geometry.capsule(a, z, 3.2, 3.0), SHADE, "tail")
    # the haunch and body
    vox(space.geometry.ellipse((90, 132 + b), 15.0, 16.0), SHADE, "body")
    vox(space.geometry.ellipse((78, 128 + b), 10.0, 15.0), BODY, "chest")
    # the front legs
    vox(space.geometry.capsule((74, 134), (73, 147), 3.4), BODY, "leg")
    vox(space.geometry.capsule((82, 136), (82, 147), 3.4), SHADE, "leg2")
    # the head and ears
    hx, hy = 72, 104 + b
    vox(space.geometry.ellipse((hx, hy), 13.0, 11.0), BODY, "head")
    ear_l = space.geometry.poly(
        [(hx - 12, hy - 4), (hx - 9, hy - 19), (hx - 2, hy - 8)]
    )
    ear_r = space.geometry.poly(
        [(hx + 1, hy - 9), (hx + 8, hy - 20 + (3 if flick else 0)), (hx + 12, hy - 5)]
    )
    vox(ear_l, BODY, "ear_l")
    vox(ear_r, SHADE, "ear_r")
    # eyes and nose: whole voxels
    if not blink:
        for ex in (hx - 7, hx + 2):
            vox(
                space.geometry.poly(
                    [(ex, hy - 2), (ex + 3, hy - 2), (ex + 3, hy + 3), (ex, hy + 3)]
                ),
                EYE,
                "eyes",
            )
    else:
        for ex in (hx - 7, hx + 2):
            vox(
                space.geometry.poly(
                    [(ex, hy + 1), (ex + 3, hy + 1), (ex + 3, hy + 3), (ex, hy + 3)]
                ),
                DEEP,
                "eyes",
            )
    vox(
        space.geometry.poly(
            [(hx - 3, hy + 4), (hx, hy + 4), (hx, hy + 6), (hx - 3, hy + 6)]
        ),
        DEEP,
        "nose",
    )

    # --- the coin over its head, turning ----------------------------------------------------
    cy = hy - 32 + round(2 * wave(t, 2))
    w = abs(math.cos(math.tau * 2 * t))
    vox(space.geometry.ellipse((hx + 2, cy), max(1.6, 6 * w), 6.0), COIN, "coin")
    if w > 0.9:
        f.pixels([(hx + 9, cy - 7), (hx - 5, cy + 6)], MINT_DOT, group="coin_glint")
    # a ghost of scanline under it all
    f.pixels(
        [(x, 146) for x in range(66, 98, 2)],
        Material(["#1a6e55"], emissive=True),
        group="scan",
    )
    return f
