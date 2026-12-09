"""B — The Gantry.

Tall and spare: a rail crane that stepped off its rail. A narrow box of a
body carried high on two long piston legs, a counterweight slung behind the
shoulders, and a sensor mast rising over everything — the one amber eye in
the room, looking down. Both arms are longer than its legs and hang almost
to the floor: a clamp on one, a ram on the other.

It reads as reach. The silhouette says "it can touch anywhere on this floor
without moving", which is exactly what its patterns do.
"""

from __future__ import annotations

import math

from art.motion import pulse, wave
from tinyworld import Canvas, Style

from .palette import (
    GREEN_LIT,
    GRILLE,
    HAZARD,
    LAMP,
    LAMP_DIM,
    OUTLINE,
    PISTON,
    PLATE,
    RIM,
    STEEL,
    STEEL_DEEP,
    VOID,
)
from .space import space

TITLE = "The Gantry"
HEIGHT_H = 2.55
FRAMES = 48
FPS = 18


def leg(f: Canvas, hip, knee, ankle, toe_x, name, near):
    mat = STEEL if near else STEEL_DEEP
    f.capsule(hip, knee, 7.5, mat, end_radius=5.5, group=name)
    f.ellipse(knee, (6.0, 5.6), PISTON if near else STEEL, group=name)
    f.capsule(knee, ankle, 5.0, PISTON if near else STEEL, end_radius=4.2, group=name)
    x, y = ankle
    f.polygon(
        [(x - 12, y - 3), (toe_x, y - 6), (toe_x + 2, y + 11), (x - 14, y + 11)],
        mat,
        normal=(-0.1, -0.5, 1),
        bulge=0.5,
        group=name,
    )


def arm(f: Canvas, shoulder, elbow, wrist, name, near, swing):
    mat = STEEL if near else STEEL_DEEP
    f.capsule(shoulder, elbow, 7.0, mat, end_radius=5.0, group=name)
    f.ellipse(elbow, (5.6, 5.2), PISTON if near else STEEL, group=name)
    f.capsule(elbow, wrist, 5.0, PISTON if near else STEEL, end_radius=4.4, group=name)


def frame(t: float) -> Canvas:
    f = Canvas(
        size=space.size, style=Style(rim=RIM, rim_strength=0.42, outline=OUTLINE)
    )
    sink = round((1 - math.cos(math.tau * t * 2)) / 2)
    swing = wave(t, 1)
    scan = round(2.5 * wave(t, 1))  # the mast's head turning on its post
    lamp_hot = pulse(t, 0.12, 0.3) + pulse(t, 0.62, 0.3)

    # --- the counterweight slung behind the shoulders -----------------------
    f.polygon(
        [(60, 56 + sink), (82, 48 + sink), (86, 80 + sink), (64, 86 + sink)],
        STEEL_DEEP,
        normal=(-0.4, -0.2, 1),
        bulge=0.5,
        group="weight",
    )
    f.polygon(
        [(62, 66 + sink), (84, 60 + sink), (84, 68 + sink), (62, 74 + sink)],
        HAZARD,
        group="weight",
        lines=False,
    )
    f.capsule((80, 54 + sink), (92, 58 + sink), 2.2, STEEL_DEEP, group="weight")

    # --- far leg and the clamp arm behind -----------------------------------
    leg(f, (92, 106 + sink), (83, 148), (89, 178), 105, "far_leg", near=False)
    f_wri = (70 + round(swing), 150)
    arm(f, (84, 60 + sink), (69, 104 + sink), f_wri, "far_arm", False, swing)
    jaw = 2.4 + 1.0 * swing
    f.ellipse((f_wri[0], f_wri[1] + 7), (7.5, 6.4), STEEL, group="clamp")
    f.polygon(
        [
            (f_wri[0] - 7, f_wri[1] + 11),
            (f_wri[0] - 2, f_wri[1] + 11),
            (f_wri[0] - 4 - jaw, f_wri[1] + 24),
            (f_wri[0] - 9 - jaw, f_wri[1] + 22),
        ],
        STEEL_DEEP,
        bulge=0.5,
        group="clamp",
    )
    f.polygon(
        [
            (f_wri[0] + 2, f_wri[1] + 11),
            (f_wri[0] + 7, f_wri[1] + 11),
            (f_wri[0] + 10 + jaw, f_wri[1] + 22),
            (f_wri[0] + 5 + jaw, f_wri[1] + 24),
        ],
        STEEL_DEEP,
        bulge=0.5,
        group="clamp",
    )
    f.ellipse(
        (f_wri[0], f_wri[1] + 6), (2.8, 2.4), GREEN_LIT, group="clamp", lines=False
    )

    # --- hips and the box of a body -----------------------------------------
    f.polygon(
        [(84, 98 + sink), (116, 98 + sink), (118, 114), (82, 114)],
        STEEL_DEEP,
        normal=(-0.1, -0.3, 1),
        bulge=0.6,
        group="hips",
    )
    torso = space.geometry.poly(
        [
            (84, 102 + sink),
            (114, 102 + sink),
            (120, 70 + sink),
            (118, 50 + sink),
            (106, 42 + sink),
            (86, 42 + sink),
            (78, 52 + sink),
            (80, 74 + sink),
        ],
        normal=(-0.2, -0.3, 1),
        bulge=0.7,
    )
    f.draw(torso, STEEL, group="torso")
    for k in range(3):
        x = 86 + k * 11
        f.polygon(
            [
                (x, 48 + sink),
                (x + 5, 48 + sink),
                (x - 3, 92 + sink),
                (x - 8, 92 + sink),
            ],
            HAZARD,
            group="torso",
            clip=torso.mask,
            lines=False,
        )
    f.polygon(
        [(88, 86 + sink), (112, 86 + sink), (110, 96 + sink), (86, 96 + sink)],
        GRILLE,
        group="torso",
        clip=torso.mask,
        lines=False,
    )
    f.pixels(
        [(104, 80 + sink), (105, 80 + sink), (104, 81 + sink), (105, 81 + sink)],
        GREEN_LIT,
        group="torso",
    )

    # --- the sensor mast over everything ------------------------------------
    f.capsule(
        (90, 48 + sink), (96, 30 + sink), 4.0, STEEL_DEEP, end_radius=3.0, group="mast"
    )
    f.capsule((96, 32 + sink), (96, 24 + sink), 3.2, PISTON, group="mast")
    hx, hy = 100 + scan, 22 + sink
    f.polygon(
        [(hx - 11, hy - 6), (hx + 9, hy - 8), (hx + 12, hy + 5), (hx - 10, hy + 6)],
        STEEL,
        normal=(-0.2, -0.5, 1),
        bulge=0.6,
        group="head",
    )
    lens = space.geometry.ellipse((hx + 7, hy - 1), 4.6, 4.2)
    f.draw(lens, VOID, group="head", lines=False)
    f.ellipse(
        (hx + 7, hy - 1), (3.2, 2.9), LAMP if lamp_hot > 0.3 else LAMP_DIM, group="head"
    )
    f.capsule(
        (hx + 3, hy - 1),
        (hx + 12, hy - 1),
        0.8,
        STEEL_DEEP,
        group="head",
        clip=lens.mask,
        lines=False,
    )
    f.polygon(
        [(hx - 11, hy - 6), (hx - 2, hy - 7), (hx - 2, hy - 3), (hx - 11, hy - 2)],
        HAZARD,
        group="head",
        lines=False,
    )

    # pauldrons, flat caps on a thin frame
    f.ellipse(
        (82, 54 + sink), (10.0, 8.0), STEEL_DEEP, rotation=-0.3, group="far_pauldron"
    )
    f.ellipse((116, 54 + sink), (11.0, 9.0), PLATE, rotation=0.3, group="near_pauldron")

    # --- near leg, then the ram arm -----------------------------------------
    leg(f, (106, 106 + sink), (116, 148), (110, 178), 126, "near_leg", near=True)
    n_wri = (132 - round(swing), 146)
    arm(f, (116, 60 + sink), (131, 104 + sink), n_wri, "near_arm", True, swing)
    f.polygon(
        [
            (n_wri[0] - 9, n_wri[1] + 2),
            (n_wri[0] + 9, n_wri[1] + 2),
            (n_wri[0] + 11, n_wri[1] + 22),
            (n_wri[0] - 11, n_wri[1] + 22),
        ],
        STEEL,
        normal=(0.1, -0.2, 1),
        bulge=0.8,
        group="ram",
    )
    f.polygon(
        [
            (n_wri[0] - 10, n_wri[1] + 6),
            (n_wri[0] + 10, n_wri[1] + 6),
            (n_wri[0] + 10, n_wri[1] + 11),
            (n_wri[0] - 10, n_wri[1] + 11),
        ],
        HAZARD,
        group="ram",
        lines=False,
    )
    f.ellipse((n_wri[0], n_wri[1] + 22), (11.0, 3.4), PISTON, group="ram")
    return f
