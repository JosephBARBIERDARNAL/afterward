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

from palette import (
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
from rig import Frame, capsule, dots, ellipse, poly, pulse, wave

TITLE = "The Gantry"
HEIGHT_H = 2.55
FRAMES = 48
FPS = 18


def leg(f: Frame, hip, knee, ankle, toe_x, name, near):
    mat = STEEL if near else STEEL_DEEP
    f.draw(capsule(hip, knee, 7.5, 5.5), mat, group=name)
    f.draw(ellipse(knee, 6.0, 5.6), PISTON if near else STEEL, group=name)
    f.draw(capsule(knee, ankle, 5.0, 4.2), PISTON if near else STEEL, group=name)
    x, y = ankle
    f.draw(
        poly([(x - 12, y - 3), (toe_x, y - 6), (toe_x + 2, y + 11), (x - 14, y + 11)], normal=(-0.1, -0.5, 1), bulge=0.5),
        mat,
        group=name,
    )


def arm(f: Frame, shoulder, elbow, wrist, name, near, swing):
    mat = STEEL if near else STEEL_DEEP
    f.draw(capsule(shoulder, elbow, 7.0, 5.0), mat, group=name)
    f.draw(ellipse(elbow, 5.6, 5.2), PISTON if near else STEEL, group=name)
    f.draw(capsule(elbow, wrist, 5.0, 4.4), PISTON if near else STEEL, group=name)


def frame(t: float) -> Frame:
    f = Frame(rim_color=RIM, rim_strength=0.42, outline=OUTLINE)
    sink = round((1 - math.cos(math.tau * t * 2)) / 2)
    swing = wave(t, 1)
    scan = round(2.5 * wave(t, 1))  # the mast's head turning on its post
    lamp_hot = pulse(t, 0.12, 0.3) + pulse(t, 0.62, 0.3)

    # --- the counterweight slung behind the shoulders -----------------------
    f.draw(poly([(60, 56 + sink), (82, 48 + sink), (86, 80 + sink), (64, 86 + sink)], normal=(-0.4, -0.2, 1), bulge=0.5), STEEL_DEEP, group="weight")
    f.draw(poly([(62, 66 + sink), (84, 60 + sink), (84, 68 + sink), (62, 74 + sink)]), HAZARD, group="weight", lines=False)
    f.draw(capsule((80, 54 + sink), (92, 58 + sink), 2.2), STEEL_DEEP, group="weight")

    # --- far leg and the clamp arm behind -----------------------------------
    leg(f, (92, 106 + sink), (83, 148), (89, 178), 105, "far_leg", near=False)
    f_wri = (70 + round(swing), 150)
    arm(f, (84, 60 + sink), (69, 104 + sink), f_wri, "far_arm", False, swing)
    jaw = 2.4 + 1.0 * swing
    f.draw(ellipse((f_wri[0], f_wri[1] + 7), 7.5, 6.4), STEEL, group="clamp")
    f.draw(poly([(f_wri[0] - 7, f_wri[1] + 11), (f_wri[0] - 2, f_wri[1] + 11), (f_wri[0] - 4 - jaw, f_wri[1] + 24), (f_wri[0] - 9 - jaw, f_wri[1] + 22)], bulge=0.5), STEEL_DEEP, group="clamp")
    f.draw(poly([(f_wri[0] + 2, f_wri[1] + 11), (f_wri[0] + 7, f_wri[1] + 11), (f_wri[0] + 10 + jaw, f_wri[1] + 22), (f_wri[0] + 5 + jaw, f_wri[1] + 24)], bulge=0.5), STEEL_DEEP, group="clamp")
    f.draw(ellipse((f_wri[0], f_wri[1] + 6), 2.8, 2.4), GREEN_LIT, group="clamp", lines=False)

    # --- hips and the box of a body -----------------------------------------
    f.draw(poly([(84, 98 + sink), (116, 98 + sink), (118, 114), (82, 114)], normal=(-0.1, -0.3, 1), bulge=0.6), STEEL_DEEP, group="hips")
    torso = poly([(84, 102 + sink), (114, 102 + sink), (120, 70 + sink), (118, 50 + sink), (106, 42 + sink), (86, 42 + sink), (78, 52 + sink), (80, 74 + sink)], normal=(-0.2, -0.3, 1), bulge=0.7)
    f.draw(torso, STEEL, group="torso")
    for k in range(3):
        x = 86 + k * 11
        f.draw(poly([(x, 48 + sink), (x + 5, 48 + sink), (x - 3, 92 + sink), (x - 8, 92 + sink)]), HAZARD, group="torso", clip=torso.mask, lines=False)
    f.draw(poly([(88, 86 + sink), (112, 86 + sink), (110, 96 + sink), (86, 96 + sink)]), GRILLE, group="torso", clip=torso.mask, lines=False)
    f.draw(dots([(104, 80 + sink), (105, 80 + sink), (104, 81 + sink), (105, 81 + sink)]), GREEN_LIT, group="torso")

    # --- the sensor mast over everything ------------------------------------
    f.draw(capsule((90, 48 + sink), (96, 30 + sink), 4.0, 3.0), STEEL_DEEP, group="mast")
    f.draw(capsule((96, 32 + sink), (96, 24 + sink), 3.2), PISTON, group="mast")
    hx, hy = 100 + scan, 22 + sink
    f.draw(poly([(hx - 11, hy - 6), (hx + 9, hy - 8), (hx + 12, hy + 5), (hx - 10, hy + 6)], normal=(-0.2, -0.5, 1), bulge=0.6), STEEL, group="head")
    lens = ellipse((hx + 7, hy - 1), 4.6, 4.2)
    f.draw(lens, VOID, group="head", lines=False)
    f.draw(ellipse((hx + 7, hy - 1), 3.2, 2.9), LAMP if lamp_hot > 0.3 else LAMP_DIM, group="head")
    f.draw(capsule((hx + 3, hy - 1), (hx + 12, hy - 1), 0.8), STEEL_DEEP, group="head", clip=lens.mask, lines=False)
    f.draw(poly([(hx - 11, hy - 6), (hx - 2, hy - 7), (hx - 2, hy - 3), (hx - 11, hy - 2)]), HAZARD, group="head", lines=False)

    # pauldrons, flat caps on a thin frame
    f.draw(ellipse((82, 54 + sink), 10.0, 8.0, rot=-0.3), STEEL_DEEP, group="far_pauldron")
    f.draw(ellipse((116, 54 + sink), 11.0, 9.0, rot=0.3), PLATE, group="near_pauldron")

    # --- near leg, then the ram arm -----------------------------------------
    leg(f, (106, 106 + sink), (116, 148), (110, 178), 126, "near_leg", near=True)
    n_wri = (132 - round(swing), 146)
    arm(f, (116, 60 + sink), (131, 104 + sink), n_wri, "near_arm", True, swing)
    f.draw(poly([(n_wri[0] - 9, n_wri[1] + 2), (n_wri[0] + 9, n_wri[1] + 2), (n_wri[0] + 11, n_wri[1] + 22), (n_wri[0] - 11, n_wri[1] + 22)], normal=(0.1, -0.2, 1), bulge=0.8), STEEL, group="ram")
    f.draw(poly([(n_wri[0] - 10, n_wri[1] + 6), (n_wri[0] + 10, n_wri[1] + 6), (n_wri[0] + 10, n_wri[1] + 11), (n_wri[0] - 10, n_wri[1] + 11)]), HAZARD, group="ram", lines=False)
    f.draw(ellipse((n_wri[0], n_wri[1] + 22), 11.0, 3.4), PISTON, group="ram")
    return f
