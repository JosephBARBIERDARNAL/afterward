"""E — The Moth Broker.

A great soft moth that floats a hand's breadth off the floor: a cream ruff
of fur, feathered antennae, two big dark eyes with a warm glint, and four
dusky wings marked with saffron eye-spots. Its two upper hands hold a little
brass balance; a coin sits on one pan and a mint mote of light on the other.

It is the only design with no feet on the ground, and the only one that is
wide rather than tall, which sets it apart from the hero and every enemy
standing on a floor.

Idle: it hovers, rising and sinking, while its wings open and fold twice a
loop; dust falls glittering from them. The balance tips back and forth as
it weighs, and the antennae twitch.
"""

from __future__ import annotations

import math

from palette import (
    BONE,
    BRASS,
    EYE_WARM,
    FUR,
    FUR_DEEP,
    GOLD_GLINT,
    MINT_DOT,
    OUTLINE,
    PLUM,
    RIM,
    RIM_STRENGTH,
    SAFFRON,
    SHADOW,
    SHELL,
    TEAL,
    VOID,
)
from rig import Frame, capsule, dots, ellipse, poly, pulse, wave

TITLE = "The Moth Broker"
HEIGHT_H = 1.75
FRAMES = 48
FPS = 12


def wing(f, root, side, open_, upper, name, mat):
    """One wing from `root`, `side` -1 to the left, +1 to the right; `open_`
    from about 0.6 (folded back) to 1 (spread)."""
    rx, ry = root
    sx = side * open_
    if upper:
        pts = [(0, 0), (12 * sx, -22), (30 * sx, -30), (42 * sx, -20), (38 * sx, -2), (16 * sx, 8)]
    else:
        pts = [(0, 4), (16 * sx, 8), (30 * sx, 18), (26 * sx, 32), (12 * sx, 32), (2 * sx, 18)]
    shape = poly([(rx + x, ry + y) for x, y in pts], normal=(-0.2 * side, -0.2, 1), bulge=0.6)
    f.draw(shape, mat, group=name)
    if upper:
        c = (rx + 27 * sx, ry - 14)
        f.draw(ellipse(c, 6.0 * open_, 5.0), SAFFRON, group=name, clip=shape.mask, lines=False)
        f.draw(ellipse(c, 3.6 * open_, 3.0), TEAL, group=name, clip=shape.mask, lines=False)
        f.draw(ellipse((c[0] - side, c[1] - 1), 1.4, 1.2), BONE, group=name, clip=shape.mask, lines=False)
        f.draw(capsule((rx + 6 * sx, ry - 4), (rx + 38 * sx, ry - 18), 0.6), FUR_DEEP, group=name, clip=shape.mask, lines=False)
    else:
        f.draw(capsule((rx + 6 * sx, ry + 10), (rx + 22 * sx, ry + 26), 0.6), FUR_DEEP, group=name, clip=shape.mask, lines=False)
        f.draw(ellipse((rx + 20 * sx, ry + 24), 3.0 * open_, 2.6), SAFFRON, group=name, clip=shape.mask, lines=False)
    return shape


def frame(t: float) -> Frame:
    f = Frame(rim_color=RIM, rim_strength=RIM_STRENGTH, outline=OUTLINE)
    b = round(3.2 * wave(t, 1))  # the hover
    flap = 0.5 - 0.5 * math.cos(math.tau * 2 * t)  # 0 folded, 1 spread
    open_ = 0.62 + 0.38 * flap
    tip = 0.16 * wave(t, 1, 0.3)  # the balance weighing

    # --- the shadow on the floor, smaller as it rises --------------------------
    f.draw(ellipse((80, 157), 15 - b * 0.8, 2.2), SHADOW, group="shadow", lines=False, outline=False)

    # --- wings, far then near --------------------------------------------------
    cx, cy = 80, 104 + b
    wing(f, (cx + 4, cy - 2), 1, open_ * 0.92, False, "wing_rl", FUR_DEEP)
    wing(f, (cx + 4, cy - 4), 1, open_ * 0.92, True, "wing_ru", SHELL)
    wing(f, (cx - 4, cy - 2), -1, open_, False, "wing_ll", FUR_DEEP)
    wing(f, (cx - 4, cy - 4), -1, open_, True, "wing_lu", SHELL)

    # --- the dust they shed --------------------------------------------------------
    for k in range(6):
        u = (t * 2 + k / 6) % 1.0
        side = -1 if k % 2 else 1
        x = cx + side * (18 + 7 * (k % 3)) + 2 * wave(u, 1, k * 0.2)
        y = cy - 6 + u * 54
        if pulse(u, 0.5, 0.5) > 0.15:
            f.draw(dots([(x, y)]), GOLD_GLINT, group=f"dust{k}")

    # --- the body: abdomen, thorax, ruff ---------------------------------------
    abd = ellipse((cx + 1, cy + 24), 8.5, 14.0)
    f.draw(abd, FUR, group="abdomen")
    for y in (20, 26, 32):
        f.draw(capsule((cx - 9, cy + y), (cx + 10, cy + y), 0.8), FUR_DEEP, group="abdomen", clip=abd.mask, lines=False)
    f.draw(ellipse((cx, cy + 4), 11.0, 10.0), FUR, group="thorax")
    for k in range(7):
        a = math.pi * (0.15 + 0.7 * k / 6)
        f.draw(ellipse((cx + 11 * math.cos(a + math.pi), cy - 4 + 4 * math.sin(a)), 5.0, 4.4), BONE, group="ruff")
    f.draw(ellipse((cx, cy - 2), 9.0, 5.5), BONE, group="ruff")

    # --- the head -------------------------------------------------------------------
    hx, hy = cx - 1, cy - 13
    # antennae: a stalk and its comb, each twitching on its own beat
    for side, beat in ((-1, 0.2), (1, 0.62)):
        tw = 2.5 * pulse(t, beat, 0.06)
        base = (hx + side * 4, hy - 7)
        mid = (hx + side * 10, hy - 20 - tw)
        end = (hx + side * 18, hy - 27 - tw * 0.5)
        f.draw(capsule(base, mid, 0.8), FUR_DEEP, group=f"ant{side}")
        f.draw(capsule(mid, end, 0.8), FUR_DEEP, group=f"ant{side}")
        for j in range(1, 6):
            u = j / 6
            px = mid[0] + (end[0] - mid[0]) * u if j > 2 else base[0] + (mid[0] - base[0]) * (0.5 + u)
            py = mid[1] + (end[1] - mid[1]) * u if j > 2 else base[1] + (mid[1] - base[1]) * (0.5 + u)
            f.draw(capsule((px, py), (px - side * 3, py + 3.5), 0.6), BONE, group=f"ant{side}", lines=False)
    f.draw(ellipse((hx, hy), 10.5, 9.0), FUR, group="head")
    blink = pulse(t, 0.45, 0.025) > 0
    for ex in (hx - 5, hx + 5):
        f.draw(ellipse((ex, hy + 1), 4.2, 5.0), PLUM if not blink else FUR_DEEP, group="eyes")
        if not blink:
            f.draw(dots([(ex - 2, hy - 1), (ex - 1, hy - 1), (ex - 2, hy)]), EYE_WARM, group="eye_glints")
    f.draw(capsule((hx - 1, hy + 6), (hx + 1, hy + 6), 0.5), VOID, group="mouth", lines=False)

    # --- the lower hands, folded --------------------------------------------------
    for side in (-1, 1):
        f.draw(capsule((cx + side * 7, cy + 12), (cx + side * 4, cy + 20), 1.2), FUR_DEEP, group=f"low{side}")

    # --- the balance and the hands that hold it ------------------------------------
    post_top = (cx, cy - 1 + 14)
    for side in (-1, 1):
        f.draw(capsule((cx + side * 8, cy + 6), (cx + side * 3, cy + 16), 1.4), FUR_DEEP, group=f"hand{side}")
        f.draw(ellipse((cx + side * 2, cy + 17), 1.8, 1.6), BONE, group=f"hand{side}")
    f.draw(capsule((cx, cy + 22), (cx, post_top[1] - 4), 0.8), BRASS, group="balance")
    beam = 16.0
    bl = (cx - beam * math.cos(tip), post_top[1] - 4 - beam * math.sin(tip))
    br = (cx + beam * math.cos(tip), post_top[1] - 4 + beam * math.sin(tip))
    f.draw(capsule(bl, br, 0.8), BRASS, group="balance")
    f.draw(ellipse((cx, post_top[1] - 4), 1.6, 1.6), BRASS, group="balance")
    for end, cargo in ((bl, "coin"), (br, "mote")):
        pan = (end[0], end[1] + 11)
        f.draw(capsule((end[0] - 3, pan[1] - 1), end, 0.4), BRASS, group="strings", lines=False)
        f.draw(capsule((end[0] + 3, pan[1] - 1), end, 0.4), BRASS, group="strings", lines=False)
        if cargo == "coin":
            f.draw(ellipse((pan[0], pan[1] - 2), 2.4, 1.6), BRASS, group="cargo")
            f.draw(dots([(pan[0] - 1, pan[1] - 3)]), GOLD_GLINT, group="cargo")
        else:
            f.draw(ellipse((pan[0], pan[1] - 3), 1.8, 1.8), MINT_DOT, group="cargo")
        f.draw(poly([(pan[0] - 5, pan[1] - 1), (pan[0] + 5, pan[1] - 1), (pan[0] + 3, pan[1] + 2), (pan[0] - 3, pan[1] + 2)], bulge=0.5), BRASS, group="pans")
    return f
