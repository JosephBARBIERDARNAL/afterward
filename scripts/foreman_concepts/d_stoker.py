"""D — The Stoker.

A furnace that learned to walk. Its chest is an open firebox behind a steel
grate, still burning after the water came in, and three ribbed stacks over
its back carry the heat away. The head is a hooded cowl pulled down over a
single slot; the light on its face is its own fire, from below.

It reads lit. Everything else in chapter 1 is cold navy and green, so the
one warm body in the room is the thing trying to kill you — and when it
winds up, the firebox is what brightens.
"""

from __future__ import annotations

import math

from palette import (
    EMBER,
    GREEN_LIT,
    GRILLE,
    HAZARD,
    LAMP,
    LAMP_DIM,
    LAMP_RED,
    VISOR_RED,
    OUTLINE,
    PISTON,
    PLATE,
    RIM,
    SMOKE,
    STEEL,
    STEEL_DEEP,
    VOID,
)
from rig import Frame, capsule, dots, ellipse, poly, pulse, wave

TITLE = "The Stoker"
HEIGHT_H = 2.45
FRAMES = 48
FPS = 18



def leg(f: Frame, hip, knee, ankle, toe_x, name, near):
    mat = STEEL if near else STEEL_DEEP
    f.draw(capsule(hip, knee, 10.5, 7.5), mat, group=name)
    f.draw(ellipse(knee, 8.0, 7.5), PISTON if near else STEEL, group=name)
    f.draw(capsule(knee, ankle, 7.0, 5.6), PISTON if near else STEEL, group=name)
    x, y = ankle
    f.draw(
        poly([(x - 15, y - 4), (toe_x, y - 7), (toe_x + 3, y + 12), (x - 17, y + 12)], normal=(-0.1, -0.5, 1), bulge=0.5),
        mat,
        group=name,
    )


def frame(t: float) -> Frame:
    f = Frame(rim_color=RIM, rim_strength=0.42, outline=OUTLINE)
    sink = round((1 - math.cos(math.tau * t * 2)) / 2)
    drift = wave(t, 1)
    # the fire draws breath twice a loop: the grate brightens, then settles
    burn = (1 - math.cos(math.tau * t * 2)) / 2

    # --- three ribbed stacks over its back ----------------------------------
    for k, (sx, sy, h) in enumerate(((64, 80, 24), (75, 70, 28))):
        tip = (sx - 5, sy - h)
        f.draw(capsule((sx, sy + sink), (tip[0], tip[1] + sink), 7.4, 6.2), STEEL_DEEP, group=f"stack{k}")
        for r in range(2):
            u = (r + 1) / 3
            f.draw(
                capsule(
                    (sx + (tip[0] - sx) * u - 7, sy + (tip[1] - sy) * u + sink),
                    (sx + (tip[0] - sx) * u + 7, sy + (tip[1] - sy) * u + sink),
                    1.4,
                ),
                STEEL,
                group=f"stack{k}",
                lines=False,
            )
        f.draw(ellipse((tip[0], tip[1] + sink), 6.0, 2.4, rot=0.35), GRILLE, group=f"stack{k}", lines=False)
        u = (t * 2 + k * 0.5) % 1.0
        if u < 0.85:
            f.draw(
                ellipse((tip[0] - 2 - u * 9, tip[1] - 4 - u * 22 + sink), 2 + u * 5, 1.6 + u * 4),
                SMOKE[k % 2],
                group=f"puff{k}",
                lines=False,
                outline=False,
            )

    # --- far leg and the claw arm -------------------------------------------
    leg(f, (86, 122 + sink), (77, 152), (82, 178), 98, "far_leg", near=False)
    f_wri = (56 + round(drift), 132)
    f.draw(capsule((80, 66 + sink), (60, 102 + sink), 9.5, 6.8), STEEL_DEEP, group="far_arm")
    f.draw(ellipse((60, 102 + sink), 7.2, 6.8), STEEL, group="far_arm")
    f.draw(capsule((60, 102 + sink), f_wri, 6.6, 5.4), STEEL_DEEP, group="far_arm")
    for k, spread in enumerate((-9, -1, 8)):
        f.draw(
            capsule((f_wri[0] + spread * 0.4, f_wri[1] + 6), (f_wri[0] + spread, f_wri[1] + 24), 2.6, 1.6),
            STEEL_DEEP,
            group="claw",
        )
    f.draw(ellipse((f_wri[0], f_wri[1] + 5), 7.0, 6.0), STEEL, group="claw")
    f.draw(ellipse((f_wri[0], f_wri[1] + 4), 2.8, 2.4), GREEN_LIT, group="claw", lines=False)

    # --- hips and the barrel of a furnace -----------------------------------
    f.draw(poly([(76, 112 + sink), (116, 112 + sink), (120, 132), (72, 132)], normal=(-0.1, -0.3, 1), bulge=0.6), STEEL_DEEP, group="hips")
    torso = ellipse((100, 86 + sink), 30.0, 32.0, rot=0.12)
    f.draw(torso, STEEL, group="torso")
    f.draw(poly([(72, 110 + sink), (128, 106 + sink), (128, 113 + sink), (72, 117 + sink)]), HAZARD, group="torso", clip=torso.mask, lines=False)
    # the firebox: a socket, its fire, and the grate over it
    box = poly([(84, 68 + sink), (122, 64 + sink), (124, 100 + sink), (86, 104 + sink)])
    f.draw(box, VOID, group="torso", clip=torso.mask, lines=False)
    f.draw(
        ellipse((104, 84 + sink), 17.0 + 2 * burn, 16.0 + 2 * burn),
        LAMP if burn > 0.45 else LAMP_DIM,
        group="torso",
        clip=box.mask,
        lines=False,
    )
    f.draw(ellipse((104, 86 + sink), 9.0 + 2 * burn, 8.0 + 2 * burn), LAMP_RED, group="torso", clip=box.mask, lines=False)
    for k in range(5):
        x = 88 + k * 9
        f.draw(capsule((x, 62 + sink), (x - 1, 106 + sink), 1.3), STEEL_DEEP, group="torso", clip=box.mask, lines=False)
    f.draw(capsule((82, 86 + sink), (126, 82 + sink), 1.3), STEEL_DEEP, group="torso", clip=box.mask, lines=False)
    # embers rising out of the grate
    for k, (x0, ph) in enumerate(((96, 0.1), (110, 0.55), (103, 0.8))):
        u = (t * 2 + ph) % 1.0
        if 0.1 < u < 0.9:
            f.draw(dots([(x0 + 3 * math.sin(math.tau * u), 62 + sink - u * 26)]), EMBER, group=f"ember{k}")

    # pauldrons and the cowl of a head, pulled down over the fire
    f.draw(ellipse((78, 62 + sink), 14.0, 11.5, rot=-0.3), STEEL_DEEP, group="far_pauldron")
    f.draw(ellipse((120, 60 + sink), 15.5, 13.0, rot=0.25), PLATE, group="near_pauldron")
    hx, hy = 104, 44 + sink
    f.draw(poly([(hx - 16, hy + 10), (hx - 12, hy - 7), (hx + 2, hy - 12), (hx + 14, hy - 6), (hx + 16, hy + 9)], normal=(-0.25, -0.5, 1), bulge=0.8), STEEL, group="head")
    f.draw(poly([(hx - 10, hy + 1), (hx + 14, hy - 2), (hx + 14, hy + 6), (hx - 10, hy + 8)]), VOID, group="head", lines=False)
    f.draw(poly([(hx + 1, hy + 1), (hx + 13, hy - 1), (hx + 13, hy + 5), (hx + 1, hy + 6)]), VISOR_RED, group="head", lines=False)
    f.draw(poly([(hx - 15, hy - 3), (hx + 1, hy - 9), (hx + 2, hy - 4), (hx - 14, hy + 2)]), HAZARD, group="head", lines=False)

    # --- near leg, then the ram arm -----------------------------------------
    leg(f, (108, 122 + sink), (119, 152), (115, 178), 133, "near_leg", near=True)
    n_wri = (142, 120 + round(drift))
    f.draw(capsule((120, 66 + sink), (136, 98 + sink), 10.0, 7.5), STEEL, group="near_arm")
    f.draw(ellipse((136, 98 + sink), 8.0, 7.5), PISTON, group="near_arm")
    f.draw(capsule((136, 98 + sink), n_wri, 7.5, 8.5), PISTON, group="near_arm")
    f.draw(poly([(n_wri[0] - 11, n_wri[1] + 4), (n_wri[0] + 11, n_wri[1] + 4), (n_wri[0] + 13, n_wri[1] + 26), (n_wri[0] - 13, n_wri[1] + 26)], normal=(0.1, -0.2, 1), bulge=0.8), STEEL, group="ram")
    f.draw(poly([(n_wri[0] - 12, n_wri[1] + 9), (n_wri[0] + 12, n_wri[1] + 9), (n_wri[0] + 12, n_wri[1] + 15), (n_wri[0] - 12, n_wri[1] + 15)]), HAZARD, group="ram", lines=False)
    f.draw(ellipse((n_wri[0], n_wri[1] + 26), 13.0, 4.0), PISTON, group="ram")
    return f
