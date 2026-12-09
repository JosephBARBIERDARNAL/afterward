"""O — The Chemist (after I).

A short, round robot on a pair of treads: a white barrel of a body, a
glass dome for a head with a little screen face inside, and a rack of
glowing vials on its back. In front of it a tray hovers with a round flask
on it, and it pours.

I makes things with a beam; this one mixes them. Where I is tall and thin
on two legs, this is low and round on treads, and its glow is liquid in
glass rather than light in the air.

Idle: it tips a vial and pours a thin stream into the flask; the flask
fills, bubbles, flashes from mint to amber as the mix takes, and empties as
the bot sets it aside to start again. Its face goes from focused to
pleased; the treads shuffle; the vials on its back slosh.
"""

from __future__ import annotations

import math

from art.motion import pulse, smooth, wave
from tinyworld import Canvas, Material, Style

from .palette import (
    AMBER,
    AMBER_DIM,
    AMBER_RAMP,
    CERAMIC,
    CERAMIC_DEEP,
    GLASS,
    GOLD_GLINT,
    HOLO,
    HOLO_DIM,
    MINT_DOT,
    OUTLINE,
    POLY,
    RIM,
    RIM_STRENGTH,
    SAFFRON,
    VOID,
)
from .space import space

TITLE = "The Chemist"
HEIGHT_H = 1.55
FRAMES = 48
FPS = 12

MIX_MINT = Material(["#1a6e55", "#2fb88c", "#7cf0c8"], emissive=True)
GLASS_THIN = Material(
    ["#1b3d45", "#2a5a60", "#4b8a88", "#7fb8b0"],
    line="#071316",
    gloss=0.3,
    spec="#e8fff6",
)


def frame(t: float) -> Canvas:
    f = Canvas(
        size=space.size,
        style=Style(rim=RIM, rim_strength=RIM_STRENGTH, outline=OUTLINE),
    )
    pour = smooth(pulse(t, 0.25, 0.22) * 1.6)  # the vial tipped
    fill = smooth(min(1.0, t / 0.45)) if t < 0.8 else 1 - smooth((t - 0.8) / 0.15)
    took = 0.5 < t < 0.8  # the mix has taken: amber
    flash = pulse(t, 0.5, 0.03) > 0
    shuffle = round(wave(t, 2))
    b = round(0.7 * wave(t, 2, 0.25))

    # --- the vial rack on its back ---------------------------------------------
    for k, (x, mat) in enumerate(((98, HOLO), (104, AMBER_RAMP), (110, MIX_MINT))):
        top = 86 + b + k
        tube = space.geometry.capsule((x, top), (x, top + 16), 2.4)
        f.draw(tube, GLASS_THIN, group=f"vial{k}")
        level = top + 6 + round(1.2 * wave(t, 2, k * 0.3))
        f.capsule(
            (x, level), (x, top + 16), 1.6, mat, group=f"vial{k}_liquid", clip=tube.mask
        )
        f.capsule(
            (x - 2.6, top - 1), (x + 2.6, top - 1), 1.0, POLY, group=f"vial{k}_cap"
        )
    f.capsule((94, 104 + b), (114, 106 + b), 1.8, CERAMIC_DEEP, group="rack")

    # --- the treads ------------------------------------------------------------------
    tread = space.geometry.poly(
        [
            (60 + shuffle, 146),
            (106 + shuffle, 146),
            (110 + shuffle, 152),
            (106 + shuffle, 159),
            (60 + shuffle, 159),
            (56 + shuffle, 152),
        ],
        bulge=0.5,
    )
    f.draw(tread, POLY, group="tread")
    off = int(t * 24) % 5
    for x in range(56 - 5 + off, 112, 5):
        f.capsule(
            (x + shuffle, 147),
            (x + shuffle, 158),
            0.5,
            CERAMIC_DEEP,
            group="tread",
            clip=tread.mask,
            lines=False,
        )
    for x in (66, 83, 100):
        f.ellipse((x + shuffle, 152.5), (4.0, 4.0), CERAMIC_DEEP, group="wheels")

    # --- the barrel body ------------------------------------------------------------------
    body = space.geometry.ellipse((83, 124 + b), 21.0, 22.0)
    f.draw(body, CERAMIC, group="body")
    f.capsule(
        (60, 118 + b),
        (106, 118 + b),
        1.6,
        SAFFRON,
        group="body",
        clip=body.mask,
        lines=False,
    )
    f.capsule(
        (60, 134 + b),
        (106, 134 + b),
        0.6,
        CERAMIC_DEEP,
        group="body",
        clip=body.mask,
        lines=False,
    )
    for k in range(3):
        f.pixels(
            [(74 + k * 4, 128 + b), (75 + k * 4, 128 + b)],
            AMBER if k == int(t * 6) % 3 else AMBER_DIM,
            group=f"lamp{k}",
        )

    # --- the dome head and its face ----------------------------------------------------------
    hx, hy = 80, 94 + b
    f.ellipse((hx + 2, hy + 9), (13.0, 3.4), CERAMIC_DEEP, group="collar")
    dome = space.geometry.ellipse((hx, hy), 12.0, 11.0)
    f.draw(dome, GLASS, group="dome")
    screen = space.geometry.poly(
        [(hx - 8, hy - 4), (hx + 5, hy - 4), (hx + 5, hy + 5), (hx - 8, hy + 5)]
    )
    f.draw(screen, VOID, group="screen", clip=dome.mask)
    pleased = 0.55 < t < 0.85
    if pleased:
        for ex in (hx - 5, hx + 1):  # ^ ^
            f.pixels([(ex, hy + 1), (ex + 1, hy), (ex + 2, hy + 1)], HOLO, group="face")
    else:
        blink = pulse(t, 0.95, 0.02) > 0
        for ex in (hx - 5, hx + 1):  # focused, looking down at the flask
            f.pixels(
                [(ex, hy + 2), (ex + 1, hy + 2)]
                if blink
                else [(ex, hy + 1), (ex + 1, hy + 1), (ex, hy + 2), (ex + 1, hy + 2)],
                HOLO,
                group="face",
            )
    f.pixels(
        [(hx - 7, hy - 7), (hx - 6, hy - 8), (hx - 8, hy - 6)],
        Material(["#e8fff6"]),
        group="dome_glint",
        lines=False,
        outline=False,
    )
    f.capsule((hx + 6, hy - 9), (hx + 9, hy - 15), 0.6, POLY, group="antenna")
    f.pixels(
        [(hx + 9, hy - 16)], AMBER if int(t * 4) % 2 else AMBER_DIM, group="antenna_tip"
    )

    # --- the hovering tray and the flask ----------------------------------------------------------
    tx, ty = 48, 128 + round(1.2 * wave(t, 1, 0.4))
    f.ellipse((tx, ty + 6), (3.0, 1.4 + (int(t * 24) % 2)), HOLO_DIM, group="tray_glow")
    f.ellipse((tx, ty + 2), (13.0, 3.0), CERAMIC_DEEP, group="tray")
    flask = space.geometry.ellipse((tx, ty - 7), 7.0, 7.0)
    neck = space.geometry.capsule((tx, ty - 13), (tx, ty - 19), 2.2)
    f.draw(neck, GLASS_THIN, group="flask")
    f.draw(flask, GLASS_THIN, group="flask")
    level = (ty - 1) - 12 * fill
    liquid = space.geometry.yy >= level
    mix = (
        AMBER_RAMP
        if (took and not flash)
        else (Material(["#fff6dc"], emissive=True) if flash else MIX_MINT)
    )
    if fill > 0.05:
        f.ellipse((tx, ty - 7), (5.6, 5.6), mix, group="flask_liquid", clip=liquid)
    if fill > 0.3:
        for j in range(3):
            u = (t * 4 + j / 3) % 1.0
            by = ty - 2 - u * 10
            if by > level:
                f.pixels(
                    [(tx - 2 + j * 2, by)],
                    MINT_DOT if not took else GOLD_GLINT,
                    group=f"bubble{j}",
                )
    if took and pulse(t, 0.6, 0.06) > 0:
        f.pixels(
            [(tx - 6, ty - 22), (tx + 5, ty - 24), (tx, ty - 27)],
            GOLD_GLINT,
            group="sparkle",
        )

    # --- the arms: one pouring, one steadying the tray ------------------------------------------------
    # the pouring arm, the vial tipping over the flask's neck
    sh = (66, 112 + b)
    hand = (52 + 2 * pour, 98 + b - 2 * pour)
    el = (58, 108 + b)
    f.capsule(sh, el, 3.0, CERAMIC_DEEP, end_radius=2.6, group="pour_arm")
    f.ellipse(el, (2.4, 2.4), POLY, group="pour_arm")
    f.capsule(el, hand, 2.6, CERAMIC_DEEP, end_radius=2.2, group="pour_arm")
    a = -0.2 - 1.9 * pour  # the vial's angle: upright, then tipped toward the flask
    vx, vy = math.sin(a) * 9, -math.cos(a) * 9
    vial = space.geometry.capsule(hand, (hand[0] + vx, hand[1] + vy), 2.2)
    f.draw(vial, GLASS_THIN, group="held_vial")
    f.capsule(
        hand,
        (hand[0] + vx * 0.5, hand[1] + vy * 0.5),
        1.4,
        MIX_MINT,
        group="held_liquid",
        clip=vial.mask,
    )
    f.ellipse(hand, (2.6, 2.4), POLY, group="pour_hand")
    if pour > 0.75 and t < 0.45:
        mouth = (hand[0] + vx, hand[1] + vy)
        f.capsule(mouth, (tx, ty - 13), 0.5, MIX_MINT, group="stream")
    # the near arm steadying the tray
    f.capsule(
        (70, 128 + b), (62, 134 + b), 2.8, CERAMIC, end_radius=2.4, group="tray_arm"
    )
    f.ellipse((60, ty + 2), (2.6, 2.4), POLY, group="tray_hand")
    return f
