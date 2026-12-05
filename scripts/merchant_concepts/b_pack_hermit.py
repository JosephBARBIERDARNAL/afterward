"""B — The Pack Hermit.

Small and round, under a load twice its height: a furry little peddler in a
canvas poncho and a wide straw hat, behind brass goggles, carrying its whole
shop on its back. A crate, a rolled carpet, a clay pot, a kettle, a closed
parasol with a bell hung from it. Everything it sells is in its silhouette,
which no enemy's could be confused with: it is all bundle and no weapon.

Idle: it bounces on its toes and the pack settles a beat after it; the
kettle puffs; the bell swings and glints at the end of each swing; the
goggles look left, then right, then blink.
"""

from __future__ import annotations

import math

from palette import (
    BRASS,
    CANVAS,
    FUR,
    GLASS,
    GOLD_GLINT,
    IRON,
    MINT_DOT,
    OUTLINE,
    PLUM,
    RIM,
    RIM_STRENGTH,
    SAFFRON,
    SAFFRON_DEEP,
    STEAM,
    TEAL,
    TEAL_DEEP,
    VOID,
    WOOD,
)
from rig import Frame, capsule, dots, ellipse, poly, pulse, smooth, wave

TITLE = "The Pack Hermit"
HEIGHT_H = 1.85
FRAMES = 48
FPS = 14


def bounce(t):
    """Two hops a loop: a quick lift, a soft landing, a beat of rest."""
    u = (t * 2) % 1.0
    return -round(2.4 * math.sin(math.pi * min(1.0, u / 0.55))) if u < 0.55 else 0


def frame(t: float) -> Frame:
    f = Frame(rim_color=RIM, rim_strength=RIM_STRENGTH, outline=OUTLINE)
    s = bounce(t)
    p = bounce((t - 0.06) % 1.0)  # the pack lags the body
    squash = 1 if s == 0 and pulse((t * 2) % 1.0, 0.6, 0.08) > 0 else 0

    # --- the parasol, the bell hung from it ----------------------------------
    f.draw(capsule((118, 96 + p), (126, 38 + p), 1.4), WOOD, group="parasol")
    f.draw(poly([(122, 46 + p), (131, 44 + p), (128, 78 + p), (124, 80 + p)], bulge=0.5), TEAL, group="parasol")
    f.draw(capsule((121, 60 + p), (130, 58 + p), 0.8), SAFFRON, group="parasol", lines=False)
    swing = 0.45 * wave(t, 1, 0.1)
    px, py = 126.0, 52.0 + p
    bx, by = px - 9 * math.sin(swing) - 4, py + 9 * math.cos(swing)
    f.draw(capsule((px - 4, py), (bx, by - 3), 0.5), BRASS, group="bell_cord", lines=False)
    f.draw(poly([(bx - 2, by - 4), (bx + 2, by - 4), (bx + 4, by + 3), (bx - 4, by + 3)], bulge=0.6), BRASS, group="bell")
    if abs(wave(t, 1, 0.1)) > 0.93:
        side = 1 if wave(t, 1, 0.1) < 0 else -1
        f.draw(dots([(bx + side * 7, by - 2), (bx + side * 8, by - 4), (bx + side * 7, by + 2), (bx + side * 9, by)]), GOLD_GLINT, group="ring")

    # --- the pack -------------------------------------------------------------
    crate = poly([(84, 92 + p), (122, 90 + p), (124, 138 + p), (86, 140 + p)], normal=(-0.1, -0.1, 1), bulge=0.3)
    f.draw(crate, WOOD, group="crate")
    for y in (104, 117, 129):
        f.draw(capsule((84, y + p), (124, y - 1 + p), 0.6), SAFFRON_DEEP, group="crate", clip=crate.mask, lines=False)
    f.draw(capsule((96, 92 + p), (97, 139 + p), 0.6), SAFFRON_DEEP, group="crate", clip=crate.mask, lines=False)
    f.draw(poly([(100, 108 + p), (112, 107 + p), (112, 116 + p), (100, 117 + p)]), CANVAS, group="label")
    f.draw(dots([(103, 111 + p), (104, 111 + p), (106, 111 + p), (108, 111 + p), (109, 111 + p), (103, 113 + p), (105, 113 + p), (106, 113 + p)]), SAFFRON_DEEP, group="label", lines=False)
    # the clay pot and the kettle on top
    f.draw(ellipse((95, 80 + p), 10.0, 9.0), SAFFRON_DEEP, group="pot")
    f.draw(capsule((89, 71 + p), (101, 71 + p), 1.8), SAFFRON, group="pot")
    f.draw(capsule((88, 82 + p), (102, 82 + p), 0.8), SAFFRON, group="pot", lines=False)
    f.draw(ellipse((112, 82 + p), 7.5, 6.5), IRON, group="kettle")
    f.draw(capsule((107, 80 + p), (101, 74 + p), 1.6, 1.1), IRON, group="kettle")
    f.draw(capsule((108, 76 + p), (116, 76 + p), 0.8), BRASS, group="kettle")
    f.draw(ellipse((112, 75 + p), 2.2, 1.6), BRASS, group="kettle")
    # the rolled carpet across it all
    f.draw(capsule((80, 92 + p), (128, 89 + p), 6.0), SAFFRON, group="carpet")
    for x in (88, 104, 120):
        f.draw(capsule((x, 85 + p), (x, 96 + p), 1.1), TEAL_DEEP, group="carpet", lines=False)
    f.draw(ellipse((80, 92 + p), 3.0, 6.0), SAFFRON_DEEP, group="carpet_end")
    # the charms strung under the crate
    for k, x in enumerate((92, 100, 108, 116)):
        dx = round(1.5 * wave(t, 1, 0.1 + k * 0.08))
        f.draw(capsule((x, 140 + p), (x + dx, 145 + p), 0.5), CANVAS, group=f"charm{k}", lines=False)
        f.draw(ellipse((x + dx, 147 + p), 1.8, 1.8), BRASS if k % 2 else TEAL, group=f"charm{k}")

    # --- the kettle's steam ----------------------------------------------------
    for k in range(3):
        u = (t * 3 + k / 3) % 1.0
        f.draw(
            ellipse((99 - u * 6 + 2 * wave(u, 1), 70 + p - u * 26), 1.5 + u * 3.5, 1.2 + u * 3),
            STEAM[k % 2],
            group=f"steam{k}",
            lines=False,
            outline=False,
        )

    # --- the hermit -----------------------------------------------------------
    f.draw(ellipse((62, 156), 6.0, 3.6), PLUM, group="far_foot")
    f.draw(ellipse((80, 156), 6.0, 3.6), PLUM, group="near_foot")
    body = ellipse((72, 136 + s + squash), 22.0 + squash, 19.0 - squash)
    f.draw(body, CANVAS, group="body")
    for k, y in enumerate((126, 142)):
        f.draw(capsule((40, y + s), (104, y + s - 2), 1.6), TEAL if k else SAFFRON, group="body", clip=body.mask, lines=False)
    # the pack's strap over the shoulder, and the paw that grips it
    f.draw(capsule((80, 118 + s), (66, 146 + s), 1.8), SAFFRON_DEEP, group="strap")
    f.draw(capsule((60, 128 + s), (66, 136 + s), 4.0, 3.6), FUR, group="arm")
    f.draw(ellipse((67, 137 + s), 3.6, 3.2), FUR, group="paw")

    # --- the head: fur, nose, goggles, hat -------------------------------------
    hx, hy = 58, 113 + s + squash
    f.draw(ellipse((hx, hy), 13.0, 11.0), FUR, group="head")
    f.draw(ellipse((hx - 12, hy + 5), 4.6, 3.6), PLUM, group="nose")
    look = [0, -1, -1, 0, 1, 1][int(t * 6) % 6]
    blink = pulse(t, 0.88, 0.03) > 0
    for gx in (hx - 7, hx + 4):
        f.draw(ellipse((gx, hy + 1), 4.6, 4.6), BRASS, group="goggles")
        lens = ellipse((gx, hy + 1), 3.2, 3.2)
        f.draw(lens, GLASS if not blink else FUR, group="goggles", lines=False)
        if not blink:
            f.draw(dots([(gx + look, hy + 1), (gx + look - 1, hy + 1), (gx + look, hy + 2), (gx + look - 1, hy + 2)]), VOID, group="goggles", lines=False)
            f.draw(dots([(gx - 2, hy - 1)]), MINT_DOT, group="goggles")
    f.draw(capsule((hx - 3, hy + 1), (hx, hy + 1), 0.6), BRASS, group="goggles", lines=False)
    # the straw hat, tipped back
    brim = ellipse((hx + 2, hy - 10), 21.0, 4.4, rot=0.08)
    f.draw(brim, CANVAS, group="hat")
    f.draw(ellipse((hx + 4, hy - 16), 11.0, 7.5), CANVAS, group="hat")
    f.draw(capsule((hx - 6, hy - 12), (hx + 14, hy - 12), 1.5), SAFFRON, group="hat", lines=False)
    f.draw(capsule((hx + 13, hy - 13), (hx + 20, hy - 20 + round(smooth(pulse(t, 0.1, 0.2)))), 0.7, 0.4), TEAL, group="feather")
    return f
