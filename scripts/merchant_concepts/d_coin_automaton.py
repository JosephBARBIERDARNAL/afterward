"""D — The Coin Automaton.

An old fairground machine that kept running after the fair closed: a
wooden cabinet trimmed in brass, balanced on one big spoked wheel, two thin
brass arms, and for a head a glass dome with a small mint flame floating in
it. A row of bulbs along the top of the cabinet chases round as it waits; a
coin slot sits in its chest.

It is a machine like the Foreman, but nothing about it is industrial: wood,
brass, bulbs and glass, and the mint of its flame is a colour no enemy uses.

Idle: it tosses a coin from one hand to the other in a high arc over its
dome, twice a loop, rocking on its wheel to catch it. The bulbs chase; the
flame in the dome bobs and lets a bubble go.
"""

from __future__ import annotations

import math

from palette import (
    BONE,
    BRASS,
    EMBER,
    GLASS,
    GOLD_GLINT,
    IRON,
    MINT,
    MINT_DOT,
    OUTLINE,
    RIM,
    RIM_STRENGTH,
    SAFFRON_DEEP,
    TEAL,
    TEAL_DEEP,
    VOID,
    WOOD,
)
from rig import Frame, Mat, capsule, dots, ellipse, poly, pulse, wave

TITLE = "The Coin Automaton"
HEIGHT_H = 1.8
FRAMES = 48
FPS = 16

BULB_OFF = Mat(["#4a3418"], rim=False, ambient=1.0, dither=0)


def frame(t: float) -> Frame:
    f = Frame(rim_color=RIM, rim_strength=RIM_STRENGTH, outline=OUTLINE)
    half = (t * 2) % 1.0  # one toss
    leftward = t >= 0.5  # the first toss goes right, the second back left
    rock = round(1.6 * wave(t, 1, 0.25))  # leans toward the hand that catches
    sx = rock

    # --- the wheel --------------------------------------------------------------
    wc = (80 + sx, 145)
    f.draw(ellipse(wc, 13.5, 13.5), IRON, group="wheel")
    f.draw(ellipse(wc, 10.5, 10.5), VOID, group="wheel", lines=False)
    spin = -rock * 0.35 + math.tau * t
    for k in range(4):
        a = spin + k * math.pi / 4
        d = (math.cos(a) * 10, math.sin(a) * 10)
        f.draw(capsule((wc[0] - d[0], wc[1] - d[1]), (wc[0] + d[0], wc[1] + d[1]), 0.9), BRASS, group="wheel", lines=False)
    f.draw(ellipse(wc, 3.0, 3.0), BRASS, group="hub")

    # --- the cabinet --------------------------------------------------------------
    cab = poly([(62 + sx, 80), (98 + sx, 80), (101 + sx, 134), (59 + sx, 134)], normal=(-0.1, -0.15, 1), bulge=0.4)
    f.draw(cab, WOOD, group="cabinet")
    panel = poly([(66 + sx, 96), (94 + sx, 96), (95 + sx, 128), (65 + sx, 128)], normal=(0, 0, 1), bulge=0.3)
    f.draw(panel, TEAL, group="panel")
    f.draw(capsule((70 + sx, 104), (90 + sx, 104), 0.6), TEAL_DEEP, group="panel", lines=False)
    f.draw(capsule((70 + sx, 121), (90 + sx, 121), 0.6), TEAL_DEEP, group="panel", lines=False)
    # the coin slot, and a star painted round it
    f.draw(poly([(78 + sx, 109), (82 + sx, 109), (82 + sx, 117), (78 + sx, 117)]), BRASS, group="slot")
    f.draw(capsule((80 + sx, 110), (80 + sx, 116), 0.6), VOID, group="slot", lines=False)
    f.draw(capsule((58 + sx, 134), (102 + sx, 134), 2.2), BRASS, group="base_trim")
    # the marquee and its chasing bulbs
    f.draw(poly([(58 + sx, 82), (102 + sx, 82), (102 + sx, 92), (58 + sx, 92)], bulge=0.3), SAFFRON_DEEP, group="marquee")
    lit = int(t * 10) % 5
    for k in range(5):
        on = k == lit or k == (lit + 2) % 5
        f.draw(ellipse((63 + sx + k * 8.5, 87), 2.2, 2.2), EMBER if on else BULB_OFF, group=f"bulb{k}")
    f.draw(capsule((58 + sx, 80), (102 + sx, 80), 1.6), BRASS, group="marquee_top")

    # --- the dome and the flame in it ----------------------------------------------
    f.draw(ellipse((80 + sx, 77), 10.0, 3.2), BRASS, group="collar")
    dc = (80 + sx, 60)
    dome = ellipse(dc, 15.0, 16.0)
    f.draw(dome, GLASS, group="dome")
    fy = dc[1] + 3 + round(1.6 * wave(t, 2))
    k = 1 + 0.1 * wave(t, 5)
    f.draw(ellipse((dc[0], fy), 4.2 * k, 5.6 * k), MINT, group="soul", clip=dome.mask)
    f.draw(dots([(dc[0] - 2, fy - 1), (dc[0] + 1, fy - 1)]), Mat(["#1d6a56"], emissive=True), group="soul_eyes")
    for j in range(2):
        u = (t * 2 + j * 0.5) % 1.0
        by = fy - 7 - u * 14
        bx = dc[0] + 2 + 2 * wave(u, 1, j * 0.3)
        f.draw(dots([(bx, by), (bx + 1, by), (bx, by + 1), (bx + 1, by + 1)] if u < 0.5 else [(bx, by)]), MINT_DOT, group=f"bubble{j}", clip=dome.mask)
    f.draw(dots([(dc[0] - 8, dc[1] - 9), (dc[0] - 9, dc[1] - 8), (dc[0] - 9, dc[1] - 7), (dc[0] - 7, dc[1] - 10)]), Mat(["#d8fff0"]), group="dome_shine", lines=False, outline=False)
    f.draw(ellipse((dc[0], dc[1] - 16), 3.0, 2.0), BRASS, group="knob")

    # --- the arms, and the coin in the air ------------------------------------------
    lh_rest, rh_rest = (48, 106), (112, 106)
    throw = pulse(half, 0.0, 0.1)
    catch = pulse(half, 1.0, 0.1)
    if not leftward:
        lh = (lh_rest[0] + 2 * throw, lh_rest[1] - 5 * throw)
        rh = (rh_rest[0], rh_rest[1] + 3 * catch)
    else:
        rh = (rh_rest[0] - 2 * throw, rh_rest[1] - 5 * throw)
        lh = (lh_rest[0], lh_rest[1] + 3 * catch)
    for sh, el, hand, name in (
        ((62 + sx, 98), (52 + sx, 96), lh, "far_arm"),
        ((98 + sx, 98), (108 + sx, 96), rh, "near_arm"),
    ):
        f.draw(capsule(sh, el, 1.8), BRASS, group=name)
        f.draw(ellipse(el, 2.2, 2.2), IRON, group=name)
        f.draw(capsule(el, hand, 1.6), BRASS, group=name)
        f.draw(ellipse(hand, 3.4, 3.0), BONE, group=f"{name}_hand")
    a, z = (lh, rh) if not leftward else (rh, lh)
    u = half
    cx = a[0] + (z[0] - a[0]) * u
    cy = a[1] - 4 - 4 * 74 * u * (1 - u)
    w = abs(math.cos(math.tau * 5 * u))
    f.draw(ellipse((cx, cy), max(0.7, 3.2 * w), 3.2), BRASS, group="coin")
    if w > 0.85:
        f.draw(dots([(cx - 1, cy - 1)]), GOLD_GLINT, group="coin_glint")
    return f
