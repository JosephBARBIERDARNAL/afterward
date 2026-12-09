"""K — The Oracle, the Hub's merchant (after G).

A small projector drone hovers over the dais and throws down a face of mint
light: a calm, ageless face with a long neck and the line of its shoulders,
which dissolve into falling motes. A thin ring of light turns round its
crown. Over the Hologram Clerk it trades the body for a face, so it can
look at you.

It is meant to feel alive rather than played back: it breathes, its eyes
move on their own (glancing about, then settling on whoever stands before
it), its lids close in a real blink, its brows lift as it speaks, and it
smiles when it has finished. The hologram itself flickers once, as a
reminder of what it is.

Idle (5.3 s): breath and drift throughout; a glance away and back; a
blink; a few words; a smile; a flicker; a slower blink.
"""

from __future__ import annotations

import math

import numpy as np

from art.motion import pulse, smooth, wave
from tinyworld import Canvas, Material, Style

from .palette import (
    CERAMIC,
    CERAMIC_DEEP,
    HOLO,
    HOLO_DIM,
    MINT_DOT,
    OUTLINE,
    POLY,
    RIM,
    RIM_STRENGTH,
)
from .space import space

TITLE = "The Oracle"
HEIGHT_H = 2.3
FRAMES = 64
FPS = 12

# Edge-lit: bright at a shape's rim, dim in its middle, so it reads as a skin
# of light. The face's ramp is long, so its planes read as it turns.
FACE = Material(
    ["#a8fbe0", "#52d2a6", "#34a986", "#25876b", "#1c705a", "#17604d"], emissive=True
)
BODY = Material(["#7cf0c8", "#36a885", "#227a62", "#1a6552"], emissive=True)
EDGE = Material(["#9ef8d8"], emissive=True)
SOFT = Material(["#4fd1a5"], emissive=True)
INK = Material(["#03211b"], emissive=True)
IRIS = Material(["#dcfff3"], emissive=True)
BEAM = Material(["#1f7a5f"], emissive=True)
RING = Material(["#7cf0c8"], emissive=True)
RING_DIM = Material(["#1f7a5f"], emissive=True)
LASH = Material(["#2a9a76"], emissive=True)


def eased(t, a, b):
    """0 before `a`, 1 after `b`, eased between."""
    return smooth((t - a) / (b - a)) if b > a else float(t >= b)


def lid(t):
    """How open the eyes are: two blinks a loop, the second slower."""
    quick = pulse(t, 0.31, 0.03)
    slow = pulse(t, 0.86, 0.05)
    return 1.0 - max(quick, slow)


def gaze(t):
    """Where the eyes look, in pixels: settled on the player (to the left
    and a little down), a glance up and away, then back."""
    away = eased(t, 0.12, 0.16) - eased(t, 0.24, 0.29)
    side = eased(t, 0.62, 0.66) - eased(t, 0.72, 0.76)
    x = -1.0 + 2.2 * away - 0.6 * side
    y = 0.5 - 1.5 * away + 0.4 * side
    return x, y


def frame(t: float) -> Canvas:
    f = Canvas(
        size=space.size,
        style=Style(rim=RIM, rim_strength=RIM_STRENGTH, outline=OUTLINE),
    )
    scroll = int(t * FRAMES) % 4
    yy = space.geometry.yy.astype(int)
    lines = ((yy - scroll) % 4) != 0
    breath = 1.2 * wave(t, 2, 0.25)
    b = round(breath)
    drift = 1.6 * wave(t, 1)  # the head turning a little, side to side
    flicker = pulse(t, 0.79, 0.012) > 0
    fx_shift = 2 if flicker else 0

    # --- the drone ------------------------------------------------------------
    dy = 14 + round(1.2 * wave(t, 1, 0.5))
    f.capsule((70, dy - 1), (64, dy - 5), 1.0, CERAMIC_DEEP, group="fin_l")
    f.capsule((90, dy - 1), (96, dy - 5), 1.0, CERAMIC_DEEP, group="fin_r")
    f.ellipse((80, dy), (11.0, 5.0), CERAMIC, group="drone")
    f.capsule((70, dy + 1), (90, dy + 1), 0.6, CERAMIC_DEEP, group="drone", lines=False)
    f.ellipse((80, dy + 5), (5.0, 2.2), POLY, group="lens_rim")
    f.ellipse((80, dy + 5), (3.0, 1.2), HOLO, group="lens")
    lit = int(t * 16) % 5
    for k in range(5):
        f.pixels(
            [(73 + k * 3.5, dy - 2)],
            MINT_DOT if k == lit else HOLO_DIM,
            group=f"led{k}",
        )

    # --- the beam down from the lens, sparse -----------------------------------
    sparse = ((yy + scroll) % 3 == 0) & ((space.geometry.xx.astype(int) + yy) % 2 == 0)
    f.polygon(
        [(77, dy + 7), (83, dy + 7), (100, 52), (60, 52)],
        BEAM,
        group="beam",
        clip=sparse,
    )

    cx, cy = 80 + round(drift * 0.4) + fx_shift, 80 + b

    def holo(shape, mat=FACE, group="face", clip=None):
        c = lines if clip is None else (lines & clip)
        f.draw(shape, mat, group=group, clip=c)

    # --- the ring round its crown, the far half behind ----------------------------
    ring_c = (cx + 1, cy - 25)
    outer = space.geometry.ellipse(ring_c, 27.0, 6.0)
    inner = space.geometry.ellipse(ring_c, 25.0, 4.6)
    ang = np.arctan2(
        (space.geometry.yy - ring_c[1]) / 6.0, (space.geometry.xx - ring_c[0]) / 27.0
    )
    dashes = np.cos(4 * ang - math.tau * t * 2) > -0.2
    band = outer.mask & ~inner.mask
    back = space.geometry.yy < ring_c[1]
    f.draw(outer, RING_DIM, group="ring_back", clip=band & back & ~dashes)
    f.draw(outer, RING, group="ring_back", clip=band & back & dashes)

    # --- shoulders and neck, dissolving downward ---------------------------------
    sh_y = cy + 33
    fade = lines & ((yy - scroll) % 2 == 0)  # every other line again: thinner
    holo(
        space.geometry.ellipse((cx, sh_y + 8), 32.0, 13.0),
        BODY,
        "shoulders",
        clip=fade & (space.geometry.yy < sh_y + 12),
    )
    holo(
        space.geometry.capsule((cx - 30, sh_y + 6), (cx - 10, sh_y), 0.6),
        SOFT,
        "collar",
        clip=space.geometry.yy < sh_y + 12,
    )
    holo(
        space.geometry.capsule((cx + 30, sh_y + 6), (cx + 10, sh_y), 0.6),
        SOFT,
        "collar",
        clip=space.geometry.yy < sh_y + 12,
    )
    holo(space.geometry.capsule((cx, cy + 16), (cx, sh_y + 2), 6.0, 7.5), BODY, "neck")
    holo(
        space.geometry.capsule((cx - 5, cy + 22), (cx - 3, sh_y), 0.5),
        SOFT,
        "neck_line",
    )

    # --- the head -----------------------------------------------------------------------
    holo(space.geometry.ellipse((cx, cy - 6), 20.0, 21.0))
    holo(
        space.geometry.poly(
            [
                (cx - 19, cy - 4),
                (cx + 19, cy - 4),
                (cx + 15, cy + 14),
                (cx + 3, cy + 25),
                (cx - 4, cy + 25),
                (cx - 15, cy + 15),
            ],
            bulge=0.9,
        )
    )
    # the ears, small, at the sides
    holo(space.geometry.ellipse((cx - 20, cy - 1), 3.0, 6.0), FACE, "ear")
    holo(space.geometry.ellipse((cx + 20, cy - 1), 3.0, 6.0), FACE, "ear")
    # a line where the brow turns, and the temples
    holo(
        space.geometry.capsule((cx - 16, cy - 20), (cx + 16, cy - 20), 0.5),
        SOFT,
        "brow_plane",
    )

    def solid(shape, mat, group):
        """A feature: drawn whole, not cut by the scanlines, so it reads."""
        f.draw(shape, mat, group=group)

    # --- the face's features, turned with the head ------------------------------------------
    fx = cx + round(drift) - 1
    speaking = 0.4 < t < 0.6
    talk = 0.0
    if speaking:
        u = (t - 0.4) / 0.2
        talk = max(0.0, math.sin(math.pi * u)) * (
            0.5 + 0.5 * abs(math.sin(math.tau * 3.5 * u))
        )
    smile = eased(t, 0.6, 0.66) * (1 - eased(t, 0.9, 0.98))
    brow = 1.2 * (talk > 0.1) + 0.6 * smile
    open_ = lid(t)
    gx, gy = gaze(t)
    for side, ex in ((-1, fx - 9), (1, fx + 8)):
        ey = cy - 3
        # the brow, lifted as it speaks
        solid(
            space.geometry.capsule(
                (ex - 5, ey - 7 - brow + (1 if side < 0 else 0)),
                (ex + 4, ey - 8 - brow),
                0.7,
            ),
            EDGE,
            "brows",
        )
        if open_ < 0.25:
            solid(
                space.geometry.capsule((ex - 5, ey + 1), (ex + 5, ey + 1), 0.6),
                EDGE,
                "lids",
            )
            continue
        solid(space.geometry.ellipse((ex, ey), 5.6, 3.4 * open_), LASH, "eye_rims")
        eye = space.geometry.ellipse((ex, ey), 4.4, 2.4 * open_)
        solid(eye, INK, "eyes")
        ix, iy = round(ex + gx - 0.5), round(ey + gy * open_ - 0.5)
        f.pixels(
            [(ix, iy), (ix + 1, iy), (ix, iy + 1), (ix + 1, iy + 1)],
            IRIS,
            group="irises",
            clip=eye.mask,
        )
        # the cheek's line under each eye, lifted by a smile
        solid(
            space.geometry.capsule(
                (ex - 3, ey + 6 - smile), (ex + 2, ey + 6 - smile), 0.5
            ),
            SOFT,
            "cheeks",
        )
    # the nose: a line down its bridge and a soft base
    solid(space.geometry.capsule((fx, cy - 4), (fx - 1, cy + 7), 0.5), SOFT, "nose")
    solid(space.geometry.capsule((fx - 3, cy + 8), (fx + 2, cy + 8), 0.6), EDGE, "nose")
    # the mouth: its corners lift with the smile, it opens as it speaks
    my = cy + 15
    corner = 1.6 * smile
    solid(
        space.geometry.poly(
            [
                (fx - 6, my - corner),
                (fx, my + 0.6),
                (fx + 6, my - corner),
                (fx, my + 1.2 + 3.0 * talk),
            ]
        ),
        INK,
        "mouth",
    )
    solid(
        space.geometry.capsule((fx - 6, my - corner), (fx + 6, my - corner), 0.5),
        EDGE,
        "lip",
    )
    solid(
        space.geometry.capsule(
            (fx - 2, my + 3 + 3 * talk), (fx + 2, my + 3 + 3 * talk), 0.5
        ),
        SOFT,
        "lip",
    )

    # --- the near half of the ring, over the brow -----------------------------------------------
    f.draw(outer, RING_DIM, group="ring_front", clip=band & ~back & ~dashes)
    f.draw(outer, RING, group="ring_front", clip=band & ~back & dashes)

    # --- motes falling from where the shoulders dissolve -------------------------------------------
    for k in range(9):
        u = (t * 2 + k / 9) % 1.0
        x = cx - 26 + k * 6.5 + round(wave(u, 1, k * 0.2))
        y = sh_y + 10 + u * 30
        if u < 0.8:
            f.pixels([(x, y)], EDGE if u < 0.3 else BODY, group=f"mote{k}")
    # the flicker's tear: a line of static across the face
    if flicker:
        f.pixels(
            [(x, cy + 2) for x in range(cx - 24, cx + 26, 2)], IRIS, group="static"
        )
    return f
