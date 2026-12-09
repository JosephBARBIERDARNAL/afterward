"""C — The Clamp.

Wide and lopsided: a scrap handler that is mostly one arm. The magnetic
clamp on its near side is bigger than its own body, carried high and ready;
the far arm is a stubby ram it barely uses. No neck at all — a slot of a
visor cut straight into the chest block, lit amber.

It reads asymmetric, which is the point: everything dangerous is on one
side, so the fight is about which side of it you stand on.
"""

from __future__ import annotations

import math

from art.motion import pulse, wave
from tinyworld import Canvas, Style

from .palette import (
    GREEN_LIT,
    GRILLE,
    HAZARD,
    OUTLINE,
    PISTON,
    PLATE,
    RIM,
    STEEL,
    STEEL_DEEP,
    VISOR,
    VISOR_DIM,
    VOID,
)
from .space import space

TITLE = "The Clamp"
HEIGHT_H = 2.0
FRAMES = 48
FPS = 18


def leg(f: Canvas, hip, knee, ankle, toe_x, name, near):
    mat = STEEL if near else STEEL_DEEP
    f.capsule(hip, knee, 12.0, mat, end_radius=9.0, group=name)
    f.ellipse(knee, (9.0, 8.4), PISTON if near else STEEL, group=name)
    f.capsule(knee, ankle, 8.0, PISTON if near else STEEL, end_radius=6.4, group=name)
    x, y = ankle
    f.polygon(
        [(x - 17, y - 5), (toe_x, y - 8), (toe_x + 3, y + 12), (x - 19, y + 12)],
        mat,
        normal=(-0.1, -0.5, 1),
        bulge=0.5,
        group=name,
    )


def frame(t: float) -> Canvas:
    f = Canvas(
        size=space.size, style=Style(rim=RIM, rim_strength=0.42, outline=OUTLINE)
    )
    sink = round((1 - math.cos(math.tau * t * 2)) / 2)
    drift = wave(t, 1)
    jaw = 3.5 + 2.0 * drift
    visor = pulse(t, 0.0, 0.4) + pulse(t, 0.5, 0.12)

    # --- far leg, splayed out behind, and the stub ram arm ------------------
    leg(f, (76, 128 + sink), (62, 156), (66, 178), 82, "far_leg", near=False)
    f.capsule(
        (68, 94 + sink),
        (45, 118 + sink),
        10.0,
        STEEL_DEEP,
        end_radius=7.5,
        group="far_arm",
    )
    f.ellipse((45, 118 + sink), (8.0, 7.5), STEEL, group="far_arm")
    f.polygon(
        [(27, 110 + sink), (46, 110 + sink), (46, 132 + sink), (27, 132 + sink)],
        STEEL_DEEP,
        normal=(-0.4, -0.2, 1),
        bulge=0.7,
        group="far_ram",
    )
    f.polygon(
        [(27, 117 + sink), (45, 117 + sink), (45, 123 + sink), (27, 123 + sink)],
        HAZARD,
        group="far_ram",
        lines=False,
    )

    # --- hips, then the chest block it is mostly made of --------------------
    f.polygon(
        [(68, 118 + sink), (120, 118 + sink), (124, 142), (64, 142)],
        STEEL_DEEP,
        normal=(-0.1, -0.3, 1),
        bulge=0.6,
        group="hips",
    )
    torso = space.geometry.poly(
        [
            (66, 124 + sink),
            (124, 124 + sink),
            (134, 96 + sink),
            (132, 72 + sink),
            (116, 62 + sink),
            (76, 62 + sink),
            (58, 76 + sink),
            (56, 102 + sink),
        ],
        normal=(-0.15, -0.35, 1),
        bulge=0.8,
    )
    f.draw(torso, STEEL, group="torso")
    # the visor slot cut straight into the block
    slot = space.geometry.poly(
        [(86, 76 + sink), (130, 72 + sink), (130, 84 + sink), (86, 88 + sink)]
    )
    f.draw(slot, VOID, group="torso", clip=torso.mask, lines=False)
    f.polygon(
        [(90, 78 + sink), (127, 74 + sink), (127, 82 + sink), (90, 86 + sink)],
        VISOR if visor > 0.35 else VISOR_DIM,
        group="torso",
        clip=torso.mask,
        lines=False,
    )
    for k in range(5):
        x = 94 + k * 8
        f.capsule(
            (x, 70 + sink),
            (x - 1, 92 + sink),
            0.9,
            STEEL_DEEP,
            group="torso",
            clip=slot.mask,
            lines=False,
        )
    # hazard paint along its lower edge, and a vent
    f.polygon(
        [(64, 108 + sink), (130, 102 + sink), (130, 109 + sink), (64, 115 + sink)],
        HAZARD,
        group="torso",
        clip=torso.mask,
        lines=False,
    )
    f.polygon(
        [(70, 92 + sink), (86, 92 + sink), (86, 104 + sink), (70, 104 + sink)],
        GRILLE,
        group="torso",
        clip=torso.mask,
        lines=False,
    )
    f.pixels(
        [(62, 92 + sink), (63, 92 + sink), (62, 93 + sink), (63, 93 + sink)],
        GREEN_LIT,
        group="torso",
    )

    # --- near leg ------------------------------------------------------------
    leg(f, (104, 128 + sink), (116, 156), (112, 178), 132, "near_leg", near=True)

    # --- the arm it is named for: shoulder yoke, boom, clamp ----------------
    f.ellipse((122, 76 + sink), (20.0, 17.0), PLATE, rotation=0.25, group="yoke")
    f.polygon(
        [(108, 60 + sink), (140, 68 + sink), (142, 78 + sink), (110, 70 + sink)],
        HAZARD,
        group="yoke",
        lines=False,
    )
    boom_end = (158, 112 + round(drift))
    f.capsule((128, 80 + sink), boom_end, 11.0, PISTON, end_radius=9.0, group="boom")
    f.ellipse(boom_end, (10.0, 9.0), STEEL, group="boom")
    # the clamp head: a drum with two heavy jaws, held open
    f.polygon(
        [
            (boom_end[0] - 16, boom_end[1] + 6),
            (boom_end[0] + 16, boom_end[1] + 6),
            (boom_end[0] + 18, boom_end[1] + 26),
            (boom_end[0] - 18, boom_end[1] + 26),
        ],
        STEEL,
        normal=(0.1, -0.3, 1),
        bulge=0.8,
        group="clamp",
    )
    f.polygon(
        [
            (boom_end[0] - 17, boom_end[1] + 11),
            (boom_end[0] + 17, boom_end[1] + 11),
            (boom_end[0] + 17, boom_end[1] + 18),
            (boom_end[0] - 17, boom_end[1] + 18),
        ],
        HAZARD,
        group="clamp",
        lines=False,
    )
    f.polygon(
        [
            (boom_end[0] - 16, boom_end[1] + 25),
            (boom_end[0] - 5, boom_end[1] + 25),
            (boom_end[0] - 9 - jaw, boom_end[1] + 46),
            (boom_end[0] - 20 - jaw, boom_end[1] + 42),
        ],
        STEEL_DEEP,
        bulge=0.5,
        group="clamp",
    )
    f.polygon(
        [
            (boom_end[0] + 5, boom_end[1] + 25),
            (boom_end[0] + 16, boom_end[1] + 25),
            (boom_end[0] + 21 + jaw, boom_end[1] + 42),
            (boom_end[0] + 10 + jaw, boom_end[1] + 46),
        ],
        STEEL_DEEP,
        bulge=0.5,
        group="clamp",
    )
    f.ellipse(
        (boom_end[0], boom_end[1] + 23),
        (4.4, 3.4),
        GREEN_LIT,
        group="clamp",
        lines=False,
    )
    return f
