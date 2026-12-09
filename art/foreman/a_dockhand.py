"""A — The Dockhand.

Squat and hunched: a cargo loader built low so it could walk under a gantry,
all shoulder and no neck. A caged work lamp sits where a head would, slung
forward between two hazard-striped pauldrons. One arm ends in a magnetic
clamp hanging at its side, the other in a hydraulic ram held out in front.
Its chest is a painted plate scuffed back to the steel; two stub stacks over
its back breathe.

It reads as a gorilla of steel — wide, front-heavy, knuckles toward the
floor — so a player sees "it hits where I stand" before it has moved.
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
    SMOKE,
    STEEL,
    STEEL_DEEP,
    VOID,
)
from .space import space

TITLE = "The Dockhand"
HEIGHT_H = 2.3
FRAMES = 48
FPS = 18


def leg(f: Canvas, hip, knee, ankle, toe_x, name, near):
    """A piston leg on a flat pad: thigh, knee joint, shin, foot."""
    mat = STEEL if near else STEEL_DEEP
    f.capsule(hip, knee, 11.0, mat, end_radius=8.0, group=name)
    f.ellipse(knee, (8.5, 8.0), PISTON if near else STEEL, group=name)
    f.capsule(knee, ankle, 7.2, PISTON if near else STEEL, end_radius=5.8, group=name)
    x, y = ankle
    f.polygon(
        [(x - 15, y - 4), (toe_x, y - 7), (toe_x + 3, y + 12), (x - 17, y + 12)],
        mat,
        normal=(-0.1, -0.5, 1),
        bulge=0.5,
        group=name,
    )


def frame(t: float) -> Canvas:
    f = Canvas(
        size=space.size, style=Style(rim=RIM, rim_strength=0.42, outline=OUTLINE)
    )
    # Two slow compressions of the hydraulics a loop: the body settles a
    # pixel and the shoulders follow.
    sink = round((1 - math.cos(math.tau * t * 2)) / 2)
    drift = wave(t, 1)
    lamp_hot = pulse(t, 0.0, 0.34) + pulse(t, 0.5, 0.1)

    # --- the stub stacks over its back, and what they breathe ---------------
    for k, (sx, sy, dx, dy) in enumerate(((58, 74, -7, -11), (67, 66, -6, -12))):
        tip = (sx + dx, sy + dy)
        f.capsule(
            (sx, sy + sink),
            (tip[0], tip[1] + sink),
            5.6,
            STEEL_DEEP,
            end_radius=4.6,
            group="stack",
        )
        f.ellipse(
            (tip[0], tip[1] + sink),
            (4.4, 2.0),
            GRILLE,
            rotation=0.4,
            group="stack",
            lines=False,
        )
        u = (t * 2 + k * 0.5) % 1.0
        if u < 0.85:
            f.ellipse(
                (tip[0] - 2 - u * 8, tip[1] - 4 - u * 20 + sink),
                (2 + u * 5, 1.6 + u * 4),
                SMOKE[k % 2],
                group=f"puff{k}",
                lines=False,
                outline=False,
            )

    # --- far leg, then the clamp arm hanging clear of the body --------------
    leg(f, (88, 118 + sink), (81, 150), (85, 176), 101, "far_leg", near=False)

    f_sh = (80, 60 + sink)
    f_elb = (57, 98 + sink)
    f_wri = (52, 134)
    f.capsule(f_sh, f_elb, 9.5, STEEL_DEEP, end_radius=6.8, group="far_arm")
    f.ellipse(f_elb, (7.2, 6.8), STEEL, group="far_arm")
    f.capsule(f_elb, f_wri, 6.6, STEEL_DEEP, end_radius=5.6, group="far_arm")
    # the clamp: a blunt head with two jaws, hanging a little open
    jaw = 2.6 + 1.1 * drift
    f.ellipse((f_wri[0], f_wri[1] + 8), (9.0, 7.5), STEEL, group="clamp")
    f.polygon(
        [
            (f_wri[0] - 8, f_wri[1] + 12),
            (f_wri[0] - 2, f_wri[1] + 12),
            (f_wri[0] - 5 - jaw, f_wri[1] + 27),
            (f_wri[0] - 11 - jaw, f_wri[1] + 25),
        ],
        STEEL_DEEP,
        bulge=0.5,
        group="clamp",
    )
    f.polygon(
        [
            (f_wri[0] + 2, f_wri[1] + 12),
            (f_wri[0] + 8, f_wri[1] + 12),
            (f_wri[0] + 12 + jaw, f_wri[1] + 25),
            (f_wri[0] + 6 + jaw, f_wri[1] + 27),
        ],
        STEEL_DEEP,
        bulge=0.5,
        group="clamp",
    )
    f.ellipse(
        (f_wri[0], f_wri[1] + 7), (3.4, 2.8), GREEN_LIT, group="clamp", lines=False
    )

    # --- hips and torso -----------------------------------------------------
    f.polygon(
        [(74, 104 + sink), (114, 104 + sink), (118, 126), (70, 126)],
        STEEL_DEEP,
        normal=(-0.1, -0.3, 1),
        bulge=0.7,
        group="hips",
    )
    torso = space.geometry.poly(
        [
            (74, 108 + sink),
            (114, 108 + sink),
            (124, 78 + sink),
            (126, 60 + sink),
            (112, 46 + sink),
            (80, 46 + sink),
            (64, 60 + sink),
            (66, 82 + sink),
        ],
        normal=(-0.18, -0.3, 1),
        bulge=0.9,
    )
    f.draw(torso, STEEL, group="torso")
    # the painted plate across its chest, three bars of it left
    for k in range(3):
        x = 84 + k * 13
        f.polygon(
            [
                (x, 52 + sink),
                (x + 7, 52 + sink),
                (x - 3, 96 + sink),
                (x - 10, 96 + sink),
            ],
            HAZARD,
            group="torso",
            clip=torso.mask,
            lines=False,
        )
    # a vent low on the belly, the green tell-tale above it, and a seam
    f.polygon(
        [(88, 92 + sink), (112, 92 + sink), (110, 102 + sink), (86, 102 + sink)],
        GRILLE,
        group="torso",
        clip=torso.mask,
        lines=False,
    )
    f.pixels(
        [(104, 86 + sink), (105, 86 + sink), (104, 87 + sink), (105, 87 + sink)],
        GREEN_LIT,
        group="torso",
    )
    f.capsule(
        (70, 74 + sink),
        (122, 70 + sink),
        0.8,
        STEEL_DEEP,
        group="torso",
        clip=torso.mask,
        lines=False,
    )

    # pauldrons over both shoulders, the near one bigger
    f.ellipse(
        (76, 58 + sink), (15.0, 12.5), STEEL_DEEP, rotation=-0.25, group="far_pauldron"
    )
    f.ellipse(
        (120, 57 + sink), (17.0, 14.0), PLATE, rotation=0.22, group="near_pauldron"
    )
    f.polygon(
        [(109, 46 + sink), (131, 51 + sink), (133, 59 + sink), (111, 54 + sink)],
        HAZARD,
        group="near_pauldron",
        lines=False,
    )

    # --- the head: a caged work lamp slung forward --------------------------
    hx, hy = 103, 48 + sink
    f.ellipse((hx - 7, hy + 3), (9.0, 9.5), STEEL_DEEP, group="neck")
    f.ellipse((hx, hy), (12.0, 11.0), STEEL, group="head")
    glass = space.geometry.ellipse((hx + 3, hy + 1), 8.4, 8.0)
    f.draw(glass, VOID, group="head", lines=False)
    f.ellipse(
        (hx + 4, hy + 1),
        (6.4, 6.0),
        LAMP if lamp_hot > 0.35 else LAMP_DIM,
        group="head",
    )
    # the cage over the glass: three ribs and a band
    for bx in (hx - 2, hx + 3, hx + 8):
        f.capsule(
            (bx, hy - 9),
            (bx, hy + 10),
            0.9,
            STEEL_DEEP,
            group="head",
            clip=glass.mask,
            lines=False,
        )
    f.capsule(
        (hx - 6, hy + 2),
        (hx + 12, hy),
        0.9,
        STEEL_DEEP,
        group="head",
        clip=glass.mask,
        lines=False,
    )

    # --- the near leg, then the ram arm out in front ------------------------
    leg(f, (106, 118 + sink), (117, 150), (113, 176), 131, "near_leg", near=True)

    n_sh = (118, 62 + sink)
    n_elb = (137, 98 + sink)
    n_wri = (143, 124 + round(drift))
    f.capsule(n_sh, n_elb, 10.5, STEEL, end_radius=7.8, group="near_arm")
    f.ellipse(n_elb, (8.4, 7.8), PISTON, group="near_arm")
    f.capsule(n_elb, n_wri, 7.8, PISTON, end_radius=8.8, group="near_arm")
    # the ram: a blunt cylinder with a striped collar
    f.polygon(
        [
            (n_wri[0] - 11, n_wri[1] + 4),
            (n_wri[0] + 11, n_wri[1] + 4),
            (n_wri[0] + 13, n_wri[1] + 26),
            (n_wri[0] - 13, n_wri[1] + 26),
        ],
        STEEL,
        normal=(0.1, -0.2, 1),
        bulge=0.8,
        group="ram",
    )
    f.polygon(
        [
            (n_wri[0] - 12, n_wri[1] + 9),
            (n_wri[0] + 12, n_wri[1] + 9),
            (n_wri[0] + 12, n_wri[1] + 15),
            (n_wri[0] - 12, n_wri[1] + 15),
        ],
        HAZARD,
        group="ram",
        lines=False,
    )
    f.ellipse((n_wri[0], n_wri[1] + 26), (13.0, 4.0), PISTON, group="ram")
    return f
