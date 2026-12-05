"""K — The Ceiling Oracle (after G).

The Hologram Clerk's idea turned upside down: the projector hangs from the
ceiling on its cable, and what it throws down is not a clerk but a face, one
big calm amber face floating at head height, its chin dissolving into
falling motes. A ring on the floor below marks where to stand.

It is all head, in amber light where G is mint and whole-bodied, and it
hangs from above where every other design stands or hovers.

Idle: the face breathes and slowly turns, speaks a few words (the mouth
opening and closing), and blinks; the scanlines roll down from the lens;
the lens's ring lights circle; the motes under its chin fall.
"""

from __future__ import annotations

import rig
from palette import (
    AMBER,
    AMBER_DIM,
    AMBER_EDGE,
    AMBER_INK,
    AMBER_SHELL,
    CERAMIC,
    CERAMIC_DEEP,
    GOLD_GLINT,
    OUTLINE,
    POLY,
    RIM,
    RIM_STRENGTH,
)
from rig import Frame, Mat, capsule, dots, ellipse, poly, pulse, wave

TITLE = "The Ceiling Oracle"
HEIGHT_H = 2.35
FRAMES = 48
FPS = 12

BEAM = Mat(["#6a3a0c"], emissive=True)
# The face's own shell: bright only at its very rim, so the features read.
FACE = Mat(["#ffd890", "#a8600f", "#5a3108", "#3a1f05", "#2c1804"], emissive=True)


def frame(t: float) -> Frame:
    f = Frame(rim_color=RIM, rim_strength=RIM_STRENGTH, outline=OUTLINE)
    scroll = int(t * FRAMES) % 4
    lines = ((rig._YY.astype(int) - scroll) % 4) != 0
    b = round(1.2 * wave(t, 1, 0.25))
    turn = 2.6 * wave(t, 1)  # the features slide across the face as it turns
    blink = pulse(t, 0.4, 0.025) > 0 or pulse(t, 0.46, 0.025) > 0
    speaking = 0.55 < t < 0.9
    mouth = (0.5 + 0.5 * wave(t, 12)) * speaking

    # --- the floor ring ---------------------------------------------------------
    f.draw(ellipse((80, 156), 20.0, 3.4), POLY, group="ring")
    f.draw(ellipse((80, 155), 15.0, 2.0), BEAM, group="ring_light")
    for k in range(5):
        on = int(t * 10) % 5 == k
        f.draw(dots([(66 + k * 7, 157)]), AMBER if on else AMBER_DIM, group=f"ring_dot{k}")

    # --- the projector on its cable ---------------------------------------------
    f.draw(capsule((80, 0), (80, 16), 1.2), POLY, group="cable")
    f.draw(ellipse((80, 22), 13.0, 7.0), CERAMIC, group="projector")
    f.draw(capsule((66, 22), (94, 22), 0.6), CERAMIC_DEEP, group="projector", lines=False)
    f.draw(ellipse((80, 29), 6.0, 2.4), POLY, group="projector_lens")
    f.draw(ellipse((80, 29), 3.6, 1.4), AMBER, group="lens")
    lit = int(t * 16) % 6
    for k in range(6):
        f.draw(dots([(69 + k * 4.4, 24)]), AMBER if k == lit else AMBER_DIM, group=f"proj_dot{k}")

    # --- the beam, sparse ------------------------------------------------------------
    sparse = ((rig._YY.astype(int) + scroll) % 3 == 0) & ((rig._XX.astype(int) + rig._YY.astype(int)) % 2 == 0)
    f.draw(poly([(76, 32), (84, 32), (106, 58), (54, 58)]), BEAM, group="beam", clip=sparse)

    # --- the face ---------------------------------------------------------------------
    cx, cy = 80, 90 + b

    def holo(shape, mat=FACE, group="face"):
        f.draw(shape, mat, group=group, clip=lines)

    # a skull and a narrower jaw, so it reads as a face and not a moon
    holo(ellipse((cx, cy - 6), 21.0, 22.0))
    holo(poly([(cx - 20, cy - 4), (cx + 20, cy - 4), (cx + 14, cy + 18), (cx + 2, cy + 27), (cx - 6, cy + 25), (cx - 16, cy + 16)], bulge=0.9))
    # hair swept back
    holo(ellipse((cx + 5 + turn * 0.4, cy - 22), 19.0, 8.0), AMBER_SHELL, "hair")
    holo(capsule((cx - 14, cy - 18), (cx + 22, cy - 22), 0.6), AMBER_EDGE, "hair_line")
    # features
    fx = cx + round(turn) - 2
    for ex in (fx - 9, fx + 6):
        if blink:
            holo(capsule((ex - 4, cy - 2), (ex + 4, cy - 2), 0.6), AMBER_INK, "eyes")
        else:
            holo(ellipse((ex, cy - 2), 5.0, 2.6), AMBER_INK, "eyes")
            holo(dots([(ex - 1, cy - 2), (ex, cy - 2), (ex - 1, cy - 3), (ex, cy - 3)]), AMBER_EDGE, "pupils")
        holo(capsule((ex - 5, cy - 8), (ex + 4, cy - 9), 1.0), AMBER_EDGE, "brows")
    holo(capsule((fx - 1, cy - 2), (fx - 3, cy + 8), 0.6), AMBER_EDGE, "nose")
    holo(capsule((fx - 4, cy + 8), (fx - 1, cy + 8), 0.6), AMBER_INK, "nose")
    mh = 0.6 + 2.4 * mouth
    holo(ellipse((fx - 1, cy + 15), 6.0, mh), AMBER_INK, "mouth")
    holo(capsule((fx - 6, cy + 13 - mh), (fx + 4, cy + 13 - mh), 0.5), AMBER_EDGE, "lip")
    for side in (-1, 1):
        holo(capsule((fx + side * 13, cy + 2), (fx + side * 10, cy + 9), 0.5), AMBER_EDGE, "cheek")
    # the chin dissolving into motes
    for k in range(7):
        u = (t * 2 + k / 7) % 1.0
        x = cx - 15 + k * 5 + round(wave(u, 1, k * 0.2))
        y = cy + 26 + u * 34
        if u < 0.85:
            f.draw(dots([(x, y)]), GOLD_GLINT if u < 0.4 else AMBER_DIM, group=f"mote{k}")
    return f
