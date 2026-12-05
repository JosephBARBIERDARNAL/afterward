"""I — The Fabricator.

A slender ceramic android standing behind a hovering workbench, making what
it sells while you watch. Two arms work at the bench; a third, longer one
arches up from its back like a desk lamp and carries the print head; a
fourth stays folded. Its head is a smooth egg with a dark visor and two
amber eyes that follow the work.

The tallest arc in the lineup is that third arm, and the bench floating in
front makes a counter: a shop's shape, not a fighter's.

Idle: the print head sweeps back and forth, its beam laying the object down
layer by layer; when it is done the object flashes, sparkles and is gone
(sent to the shelf), and it starts again. The bench hovers and its emitters
flicker; the android sways and blinks.
"""

from __future__ import annotations

import math

import rig
from palette import (
    AMBER,
    AMBER_RAMP,
    CERAMIC,
    CERAMIC_DEEP,
    GOLD_GLINT,
    HOLO,
    HOLO_DIM,
    MINT_DOT,
    OUTLINE,
    POLY,
    RIM,
    RIM_STRENGTH,
    VOID,
)
from rig import Frame, capsule, dots, ellipse, poly, pulse, smooth, wave

TITLE = "The Fabricator"
HEIGHT_H = 1.95
FRAMES = 48
FPS = 12

PRINT_END = 0.72
FLASH_END = 0.84


def frame(t: float) -> Frame:
    f = Frame(rim_color=RIM, rim_strength=RIM_STRENGTH, outline=OUTLINE)
    b = round(0.8 * wave(t, 2))
    hover = round(1.2 * wave(t, 1, 0.4))
    sway = round(wave(t, 1))
    blink = pulse(t, 0.93, 0.025) > 0
    top = 112 + hover  # the bench's top

    printing = t < PRINT_END
    flashing = PRINT_END <= t < FLASH_END
    u = smooth(t / PRINT_END) if printing else 1.0
    h = round(16 * u)  # how much of the object is laid down
    ox = 64

    # --- the folded fourth arm, behind ------------------------------------------
    f.draw(capsule((100 + sway, 84 + b), (110 + sway, 98 + b), 1.8), POLY, group="folded")
    f.draw(capsule((110 + sway, 98 + b), (104 + sway, 108 + b), 1.6), POLY, group="folded")

    # --- legs ---------------------------------------------------------------------
    for x, mat, name in ((96, POLY, "far_leg"), (88, CERAMIC_DEEP, "near_leg")):
        f.draw(capsule((x, 118 + b), (x - 2, 138), 3.2, 2.6), mat, group=name)
        f.draw(ellipse((x - 2, 138), 2.6, 2.6), POLY, group=name)
        f.draw(capsule((x - 2, 138), (x, 156), 2.6, 2.0), mat, group=name)
        f.draw(poly([(x - 6, 155), (x + 4, 155), (x + 5, 159), (x - 7, 159)], bulge=0.4), CERAMIC_DEEP, group=f"{name}_foot")

    # --- the long third arm: up from its back, a boom over its head, a drop
    # rod down to the print head --------------------------------------------------
    nx = ox + 6 * math.sin(math.tau * 6 * t) if printing else ox
    ny = top - h - 9
    sh = (100 + sway, 82 + b)
    el = (110 + sway * 0.5, 34)
    wr = (nx + 1, 30)
    f.draw(capsule(sh, el, 2.4, 2.0), CERAMIC_DEEP, group="long_arm")
    f.draw(ellipse(el, 3.0, 3.0), POLY, group="long_arm")
    f.draw(capsule(el, wr, 2.0, 1.8), CERAMIC_DEEP, group="long_arm")
    f.draw(ellipse(wr, 2.4, 2.4), POLY, group="long_arm")
    f.draw(capsule(wr, (nx + 1, ny - 6), 0.9), POLY, group="drop_rod")
    f.draw(poly([(nx - 3, ny - 7), (nx + 5, ny - 7), (nx + 2, ny), (nx, ny)], bulge=0.4), CERAMIC, group="nozzle")
    if printing:
        f.draw(capsule((nx + 1, ny + 1), (nx + 1, top - h), 0.5), AMBER, group="beam")
        f.draw(dots([(nx + 1, top - h - 1), (nx, top - h - 1), (nx + 2, top - h - 1)]), GOLD_GLINT, group="spark")

    # --- torso and head --------------------------------------------------------------
    torso = poly([(84 + sway, 78 + b), (102 + sway, 78 + b), (100 + sway, 104 + b), (96, 120 + b), (86, 120 + b), (84 + sway, 104 + b)], normal=(-0.15, -0.2, 1), bulge=0.8)
    f.draw(torso, CERAMIC, group="torso")
    f.draw(capsule((86 + sway, 98 + b), (100 + sway, 98 + b), 0.6), CERAMIC_DEEP, group="torso", clip=torso.mask, lines=False)
    f.draw(ellipse((92 + sway, 88 + b), 2.6, 2.6), HOLO, group="core")
    f.draw(capsule((92 + sway, 76 + b), (91 + sway, 70 + b), 1.6), POLY, group="neck")
    hx, hy = 89 + sway, 60 + b
    f.draw(ellipse((hx, hy), 10.0, 12.0, rot=-0.15), CERAMIC, group="head")
    visor = poly([(hx - 10, hy - 3), (hx + 2, hy - 4), (hx + 3, hy + 3), (hx - 9, hy + 4)])
    f.draw(visor, VOID, group="head", clip=ellipse((hx, hy), 10.0, 12.0, rot=-0.15).mask, lines=False)
    look = -1 if printing else 0
    if blink:
        f.draw(dots([(hx - 7 + look, hy + 1), (hx - 6 + look, hy + 1), (hx - 2 + look, hy + 1), (hx - 1 + look, hy + 1)]), AMBER, group="eyes")
    else:
        f.draw(dots([(hx - 7 + look, hy), (hx - 6 + look, hy), (hx - 7 + look, hy + 1), (hx - 6 + look, hy + 1), (hx - 2 + look, hy), (hx - 1 + look, hy), (hx - 2 + look, hy + 1), (hx - 1 + look, hy + 1)]), AMBER, group="eyes")
    f.draw(capsule((hx + 5, hy - 9), (hx + 7, hy - 14), 0.7), POLY, group="head_fin")

    # --- the hovering bench -----------------------------------------------------------------
    f.draw(ellipse((52, top + 13), 3.2, 1.6 + (int(t * 24) % 2)), HOLO, group="emit_l")
    f.draw(ellipse((86, top + 13), 3.2, 1.6 + ((int(t * 24) + 1) % 2)), HOLO, group="emit_r")
    for k in range(3):
        v = (t * 3 + k / 3) % 1.0
        for x in (52, 86):
            f.draw(dots([(x + (k - 1) * 2, top + 16 + v * 20)]), HOLO_DIM, group=f"fall{k}{x}")
    bench = poly([(40, top), (96, top), (94, top + 11), (42, top + 11)], normal=(0, -0.2, 1), bulge=0.4)
    f.draw(bench, POLY, group="bench")
    f.draw(capsule((40, top), (96, top), 1.6), CERAMIC, group="bench_top")
    f.draw(capsule((46, top + 6), (90, top + 6), 0.6), HOLO_DIM, group="bench_strip")

    # --- the object being printed: a little vase, laid down from the bottom -----------------
    vase = poly([(ox - 4, top - 1), (ox + 6, top - 1), (ox + 7, top - 8), (ox + 3, top - 13), (ox + 4, top - 16), (ox - 2, top - 16), (ox - 1, top - 13), (ox - 5, top - 8)], normal=(-0.2, -0.1, 1), bulge=0.9)
    if printing or flashing:
        laid = rig._YY >= top - h - 0.5
        f.draw(vase, AMBER_RAMP if flashing else CERAMIC, group="vase", clip=laid)
        if not flashing:
            f.draw(capsule((ox - 5, top - 7), (ox + 7, top - 7), 0.6), HOLO, group="vase", clip=vase.mask & laid, lines=False)
    if flashing:
        k = (t - PRINT_END) / (FLASH_END - PRINT_END)
        f.draw(dots([(ox + 1 + round(9 * k * math.cos(a)), top - 8 + round(9 * k * math.sin(a))) for a in [i * math.tau / 6 for i in range(6)]]), MINT_DOT, group="sparkle")

    # --- the two working hands at the bench ---------------------------------------------------
    for (shx, shy), hand, name in (
        ((94, 86), (ox + 10, top - 4 + round(wave(t, 4))), "near_arm"),
        ((88, 84), (ox - 9, top - 3), "far_arm"),
    ):
        el = ((shx + sway + hand[0]) / 2 + 3, (shy + b + hand[1]) / 2 + 6)
        f.draw(capsule((shx + sway, shy + b), el, 2.2, 2.0), CERAMIC_DEEP if name == "far_arm" else CERAMIC, group=name)
        f.draw(capsule(el, hand, 2.0, 1.8), CERAMIC_DEEP if name == "far_arm" else CERAMIC, group=name)
        f.draw(ellipse(hand, 2.4, 2.2), POLY, group=f"{name}_hand")
    return f
