"""A — The Lantern Keeper.

Tall and narrow: a hooded figure in a long teal robe, leaning on a
shepherd's crook with a lantern hung from its hook. The lantern is the only
warm light in the Hub, so it is what a player walking in sees first, and the
keeper's two ember eyes inside the hood are the same colour. A saffron scarf
trails behind; a ring of brass keys hangs at its belt.

Idle: the lantern swings slowly on its hook and its flame breathes; two
moths circle it. The keeper breathes, follows the lantern with a tilt of the
hood, and blinks once a loop.
"""

from __future__ import annotations

import math

from palette import (
    BONE,
    BRASS,
    EYE_WARM,
    FLAME,
    LANTERN_GLASS,
    OUTLINE,
    RIM,
    RIM_STRENGTH,
    SAFFRON,
    SAFFRON_DEEP,
    TEAL,
    TEAL_DEEP,
    VOID,
    WOOD,
)
from rig import Frame, capsule, dots, ellipse, poly, pulse, ribbon, wave

TITLE = "The Lantern Keeper"
HEIGHT_H = 1.95
FRAMES = 48
FPS = 12


def frame(t: float) -> Frame:
    f = Frame(rim_color=RIM, rim_strength=RIM_STRENGTH, outline=OUTLINE)
    b = round(0.9 * wave(t, 2, 0.25))  # breathing: shoulders and hood rise
    swing = 0.17 * wave(t, 1)  # the lantern's angle on its hook
    tilt = round(1.4 * wave(t, 1, -0.08))  # the hood follows it, a beat late
    blink = pulse(t, 0.72, 0.025) > 0

    # --- the scarf's tail, behind everything --------------------------------
    sw = wave(t, 1, 0.3)
    f.draw(
        ribbon(
            [(86, 62 + b), (96, 68 + b), (101 + sw, 78), (103 + 2 * sw, 89), (102 + 3 * sw, 100)],
            [9, 8.5, 8, 7, 5],
            twist=[0.3, 0, -0.4 * sw, 0.3, -0.2],
        ),
        SAFFRON_DEEP,
        group="scarf_tail",
    )

    # --- the robe -----------------------------------------------------------
    hem = [round(1.2 * wave(t, 1, k * 0.23)) for k in range(4)]
    robe = poly(
        [
            (70, 60 + b),
            (90, 58 + b),
            (98, 82),
            (103, 120),
            (110, 158),
            (98, 156 + hem[0]),
            (84, 158),
            (70, 156 + hem[1]),
            (52, 158),
            (57, 120),
            (61, 84),
        ],
        normal=(-0.1, -0.2, 1),
        bulge=0.8,
    )
    f.draw(robe, TEAL, group="robe")
    for a, z in (((80, 84), (75, 156)), ((92, 92), (99, 156)), ((66, 104), (61, 154))):
        f.draw(capsule(a, z, 0.9, 1.6), TEAL_DEEP, group="robe", clip=robe.mask, lines=False)
    # the belt and its ring of keys
    f.draw(capsule((40, 152), (120, 152), 2.0), SAFFRON_DEEP, group="robe", clip=robe.mask, lines=False)
    f.draw(capsule((60, 97), (100, 96), 2.3), SAFFRON_DEEP, group="belt", clip=robe.mask)
    kx = 93 + round(wave(t, 1, -0.15))
    f.draw(ellipse((kx, 103), 3.4, 3.4), BRASS, group="keys")
    f.draw(ellipse((kx, 103), 1.6, 1.6), VOID, group="keys", lines=False, outline=False)
    for dx in (-2, 1, 3):
        f.draw(capsule((kx + dx, 106), (kx + dx + 0.5 * dx, 111), 0.8), BRASS, group="keys")

    # --- the mantle over the shoulders ----------------------------------------
    mantle = ellipse((79 + tilt // 2, 72 + b), 18.0, 14.0)
    f.draw(mantle, TEAL, group="mantle")
    f.draw(capsule((60, 84 + b), (98, 84 + b), 1.0), TEAL_DEEP, group="mantle", clip=mantle.mask, lines=False)

    # --- the hood -------------------------------------------------------------
    hx, hy = 73 + tilt, 47 + b
    f.draw(poly([(hx + 4, hy - 12), (hx + 22, hy - 6), (hx + 25, hy + 2), (hx + 10, hy + 6)], bulge=0.6), TEAL_DEEP, group="hood_tip")
    f.draw(ellipse((hx, hy), 13.5, 14.0, rot=-0.15), TEAL, group="hood")
    face = ellipse((hx - 4, hy + 2), 7.4, 8.6, rot=-0.15)
    f.draw(face, VOID, group="hood", lines=False)
    if not blink:
        f.draw(dots([(hx - 7, hy + 2), (hx - 6, hy + 2), (hx - 2, hy + 2), (hx - 1, hy + 2)]), EYE_WARM, group="eyes")
    else:
        f.draw(dots([(hx - 7, hy + 3), (hx - 1, hy + 3)]), SAFFRON_DEEP, group="eyes")

    # --- the scarf round the neck --------------------------------------------
    f.draw(ellipse((77 + tilt, 61 + b), 13.0, 4.6), SAFFRON, group="scarf")
    f.draw(
        ribbon([(67 + tilt, 62 + b), (64 + tilt, 70 + b), (65 + tilt + round(sw), 79 + b)], [6, 5.5, 4.5], twist=[0.3, -0.2, 0.2]),
        SAFFRON,
        group="scarf_end",
    )

    # --- the crook, then the lantern on its hook ------------------------------
    f.draw(capsule((55, 158), (55, 31), 1.7, 1.9), WOOD, group="crook")
    f.draw(capsule((55, 31), (50, 23), 1.9), WOOD, group="crook")
    f.draw(capsule((50, 23), (42, 22), 1.8), WOOD, group="crook")
    f.draw(capsule((42, 22), (38, 27), 1.6), WOOD, group="crook")
    px, py = 38.0, 28.0
    length = 15.0
    cx = px + length * math.sin(swing)
    cy = py + length * math.cos(swing)
    for k in range(1, 7):
        u = k / 7
        f.draw(dots([(px + (cx - px) * u, py + (cy - 9 - py) * u)]), BRASS, group="chain", lines=False)
    cx, cy = round(cx), round(cy)
    f.draw(poly([(cx - 3, cy - 11), (cx + 3, cy - 11), (cx + 6, cy - 7), (cx - 6, cy - 7)], bulge=0.4), BRASS, group="lantern")
    glass = poly([(cx - 5, cy - 7), (cx + 5, cy - 7), (cx + 5, cy + 6), (cx - 5, cy + 6)])
    f.draw(glass, LANTERN_GLASS, group="lantern")
    k = 1 + 0.14 * wave(t, 3) + 0.08 * wave(t, 7, 0.3)
    f.draw(ellipse((cx, cy), 2.4 * k, 4.2 * k), FLAME, group="lantern")
    f.draw(dots([(cx, cy - 4 - round(k)), (cx, cy - 3)]), FLAME, group="lantern")
    for bx in (cx - 2, cx + 2):
        f.draw(capsule((bx, cy - 7), (bx, cy + 6), 0.5), BRASS, group="lantern", clip=glass.mask, lines=False)
    f.draw(poly([(cx - 6, cy + 6), (cx + 6, cy + 6), (cx + 4, cy + 9), (cx - 4, cy + 9)], bulge=0.4), BRASS, group="lantern")

    # --- the arm that holds the crook -----------------------------------------
    sh = (72 + tilt // 2, 66 + b)
    el = (64, 82 + b)
    hand = (57, 91)
    f.draw(capsule(sh, el, 5.4, 4.8), TEAL, group="arm")
    f.draw(capsule(el, (hand[0] + 2, hand[1] - 1), 4.8, 5.4), TEAL, group="arm")
    f.draw(ellipse(hand, 3.6, 3.2), BONE, group="hand")

    # --- two moths round the flame --------------------------------------------
    for k, (ph, rx, ry) in enumerate(((0.0, 10.0, 6.0), (0.45, 7.0, 9.0))):
        mx = cx + rx * math.cos(math.tau * (2 * t + ph))
        my = cy - 2 + ry * math.sin(math.tau * (3 * t + ph))
        flap = (int(t * FRAMES) + k) % 2
        pts = [(mx, my), (mx + 1, my)]
        pts += [(mx, my - 1), (mx + 1, my - 1)] if flap else [(mx - 1, my), (mx + 2, my)]
        f.draw(dots(pts), BONE, group=f"moth{k}", lines=False, outline=False)
    return f
