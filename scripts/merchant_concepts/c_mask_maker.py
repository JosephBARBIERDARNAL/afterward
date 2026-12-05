"""C — The Mask Maker.

The game is about a mask, so its one shopkeeper makes them. An old figure in
a long olive coat sits hunched on a three-legged stool, its own face a plain
cream mask with a mint line painted down it, and on its head a tottering
stack of the masks it has finished: saffron, teal, bone, brass. In its hands
is the one it is working on.

It is the only design that sits, which keeps it low and still under a tall,
wobbling crown: a shape nothing in a fight has.

Idle: it polishes the mask in small circles, then lifts it to the light to
look at it, and sets it back down. The stack on its head sways a beat behind
every nod, each mask a little later and a little further than the one under
it.
"""

from __future__ import annotations

import math

from palette import (
    BONE,
    BRASS,
    CANVAS,
    MINT_DOT,
    OLIVE,
    OUTLINE,
    RIM,
    RIM_STRENGTH,
    SAFFRON,
    SAFFRON_DEEP,
    TEAL,
    VOID,
    WOOD,
)
from rig import Frame, capsule, dots, ellipse, poly, smooth, wave

TITLE = "The Mask Maker"
HEIGHT_H = 1.75
FRAMES = 48
FPS = 12

def lift(t):
    """0 while it polishes, 1 while it holds the mask up to look at it."""
    if t < 0.55:
        return 0.0
    if t < 0.65:
        return smooth((t - 0.55) / 0.1)
    if t < 0.85:
        return 1.0
    if t < 0.95:
        return 1 - smooth((t - 0.85) / 0.1)
    return 0.0


def mask_face(f, c, rx, ry, base, paint, group, rot=0.0, slit=True):
    """A mask seen from the front, turned a little: an oval with two eye
    slits and a painted stripe."""
    x, y = c
    f.draw(ellipse((x, y), rx, ry, rot=rot), base, group=group)
    if slit:
        f.draw(capsule((x - rx * 0.55, y - 1), (x - rx * 0.2, y - 1), 0.7), VOID, group=group, lines=False)
        f.draw(capsule((x + rx * 0.15, y - 1), (x + rx * 0.5, y - 1), 0.7), VOID, group=group, lines=False)
    if paint is not None:
        f.draw(capsule((x - 0.5, y - ry + 2), (x - 0.5, y + ry - 2), 0.6), paint, group=group, lines=False)


def frame(t: float) -> Frame:
    f = Frame(rim_color=RIM, rim_strength=RIM_STRENGTH, outline=OUTLINE)
    up = lift(t)
    b = round(0.8 * wave(t, 2))
    nod = 1.6 * wave(t, 2, 0.1) * (1 - up) - 2.5 * up  # it leans back to look

    # --- the stool --------------------------------------------------------------
    for a, z in (((80, 136), (72, 158)), ((96, 136), (104, 158)), ((88, 136), (90, 156))):
        f.draw(capsule(a, z, 1.8, 1.5), WOOD, group="stool_legs")
    f.draw(ellipse((88, 135), 14.0, 3.6), WOOD, group="stool")

    # --- the coat over the stool and the folded legs -----------------------------
    f.draw(capsule((84, 130), (64, 132), 7.5, 6.5), OLIVE, group="thigh")
    f.draw(capsule((64, 132), (62, 152), 6.0, 5.0), OLIVE, group="shin")
    f.draw(poly([(54, 152), (68, 152), (68, 158), (52, 158)], bulge=0.5), WOOD, group="shoe")
    coat = poly(
        [(78, 96 + b), (100, 98 + b), (106, 120), (108, 140), (96, 142), (76, 138), (72, 118)],
        normal=(-0.15, -0.2, 1),
        bulge=0.8,
    )
    f.draw(coat, OLIVE, group="coat")
    f.draw(capsule((88, 104 + b), (90, 138), 0.8), SAFFRON_DEEP, group="coat", clip=coat.mask, lines=False)
    f.draw(capsule((72, 124), (110, 124), 1.8), SAFFRON_DEEP, group="coat", clip=coat.mask, lines=False)

    # --- the head and its stack of masks ------------------------------------------
    hx, hy = 80 + round(nod * 0.6), 86 + b
    f.draw(ellipse((hx + 4, hy + 2), 11.0, 11.0), OLIVE, group="hood")
    mask_face(f, (hx - 1, hy + 2), 7.5, 9.5, BONE, None, "face", rot=-0.12)
    f.draw(capsule((hx - 2, hy - 6), (hx - 3, hy + 10), 0.7), TEAL, group="face", lines=False)
    f.draw(dots([(hx - 5, hy), (hx - 4, hy), (hx + 1, hy), (hx + 2, hy)]), MINT_DOT, group="face_eyes")
    stack = [(SAFFRON, TEAL), (TEAL, BONE), (BONE, SAFFRON_DEEP), (BRASS, None)]
    sx, sy = float(hx + 3), float(hy - 9)
    for k, (base, paint) in enumerate(stack):
        sway = (1.2 + 1.1 * k) * wave(t, 2, -0.07 * (k + 1)) * (1 - 0.5 * up) - 1.4 * k * up
        cx, cy = sx + sway, sy - 7 * k
        mask_face(f, (cx, cy), 7.5 - 0.4 * k, 5.2, base, paint, f"stack{k}", rot=0.08 * sway, slit=k != 3)
        sx += 0.6
    f.draw(ellipse((sx + 1.2 * wave(t, 2, -0.35) - 1.4 * 4 * up, sy - 28), 2.2, 2.0), SAFFRON, group="tassel")

    # --- the far arm, then the mask being worked on, then the near arm -------------
    mx = 60 + round(4 * up)
    my = 114 - round(22 * up) + b
    f.draw(capsule((88, 102 + b), (74, 116 + b - round(10 * up)), 4.6, 4.0), OLIVE, group="far_arm")
    f.draw(capsule((74, 116 + b - round(10 * up)), (mx + 6, my + 3), 4.0, 3.6), OLIVE, group="far_arm")
    f.draw(ellipse((mx + 6, my + 3), 2.8, 2.6), BONE, group="far_hand")
    tilt = 0.25 * up
    mask_face(f, (mx, my), 7.0, 8.6, SAFFRON, TEAL, "work", rot=-0.2 + tilt)
    if up > 0.9:
        f.draw(dots([(mx - 3, my - 6), (mx - 4, my - 5), (mx + 4, my - 8)]), MINT_DOT, group="shine")
    # the polishing hand and its cloth, circling while it works
    a = math.tau * 4 * t
    rub = 1 - up
    hpx = mx + 3 * math.cos(a) * rub - 6 * up
    hpy = my + 2.4 * math.sin(a) * rub + 8 * up
    f.draw(capsule((84, 104 + b), (76, 122 + b), 5.0, 4.4), OLIVE, group="near_arm")
    f.draw(capsule((76, 122 + b), (hpx + 4, hpy + 3), 4.4, 3.8), OLIVE, group="near_arm")
    f.draw(poly([(hpx - 4, hpy - 2), (hpx + 3, hpy - 3), (hpx + 4, hpy + 4), (hpx - 2, hpy + 6)], bulge=0.6), CANVAS, group="cloth")
    f.draw(ellipse((hpx + 1, hpy + 1), 2.8, 2.6), BONE, group="near_hand")
    return f
