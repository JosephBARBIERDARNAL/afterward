"""E — The Crimson Duelist.

The pack builds this one out of the jade swordsman's block with three
changes: a little taller and heavier, no crest, and a red blade half again
as big. Those three stay, because they are how a player tells at a glance
which of the two will parry. What is added is the half of the character the
pack had no pixels for.

Where the swordsman is armour, this is cloth. It kept no harness and no
rank — a long coat, a high collar, a mask, and a weapon too big for the
build carrying it. Read them side by side: a soldier that stayed a soldier,
and one that went duelling instead.

The chapter's two greys do the same job here, inverted: **cloth is the dark
one, and the few hard things on it — collar, mask, sash, bracer, boots —
stand a step above it.**

- a collar that rises past the ears and frames a flat-topped helm. Where the
  swordsman's silhouette breaks upward into a crest, this one is cut off
  square, and that flat top is its whole signature;
- a pale half-mask across the face with two crimson eye-points let into it.
  The swordsman wears one white line on a dark face; this wears the mask
  itself, so the two heads never read as the same head;
- a long coat that splits below the waist into two tails that trail behind
  the roll of the weight, and nothing tattered about it — a tattered hem is
  the warden's, and three of the chapter's bodies must not wear one skirt;
- a sash, bracers and boot tops, so the dark fall of cloth has three hard
  marks across it and does not read as a bell;
- two legs splayed into a fencer's V. It is the second-strongest mark on the
  pack sprite after the blade;
- the slab, flat `#FF175C`, ragged along the bottom with two chunks riding
  past the tip, held dead level with daylight between it and the coat.

Crimson is in two places and both are this body's alone: the blade and the
eyes. The chapter's jade never touches it.
"""

from __future__ import annotations

from palette import (
    HARDWARE,
    CRIMSON,
    CRIMSON_FLAT,
    OUTLINE,
    RIM,
    RIM_STRENGTH,
    SHADE,
    SHADE_DEEP,
    SHADE_DEEP_THIN,
    SHADE_THIN,
    VOID,
)
from rig import Frame, capsule, ease_wave, ellipse, poly, pulse, ribbon, smooth

TITLE = "The Crimson Duelist"
HEIGHT_H = 1.12
FRAMES = 56
FPS = 24

CELL = 176
GROUND = 175.0
MID = 32.0
FEET = 173.0
HEM = 160.0
WAIST = 136.0
SHOULDER = 111.0
HEAD_Y = 103.0
BLADE_LEN = 90.0
BLADE_HALF = 11.0
# Hardware is its own material: a bias on the body's ramp moved a surface
# one step, which vanished at play size.


def frame(t: float) -> Frame:
    f = Frame(rim_color=RIM, rim_strength=RIM_STRENGTH, outline=OUTLINE)

    roll = ease_wave(t, 1)
    lag = ease_wave(t, 1, -0.2)
    ready = smooth(pulse(t, 0.68, 0.14))
    shift = 2.0 * roll
    sink = round(1.7 * abs(roll))
    swing = 2.2 * lag

    def p(x, y):
        return (x + shift * 0.3, y + sink)

    # --- behind the body ----------------------------------------------------
    # The coat's two tails, trailing the roll.
    for i, (dx, length) in enumerate(((-3.0, 20.0), (2.0, 15.0))):
        root = p(MID + dx, HEM - 8)
        f.draw(
            ribbon(
                [root, (root[0] - 9 - swing, root[1] + length * 0.6), (root[0] - 15 - swing * 1.8, root[1] + length)],
                [7.0, 5.0, 1.6],
            ),
            SHADE_DEEP_THIN,
            group=f"tail{i}",
        )
    f.draw(
        capsule(p(MID + 1, SHOULDER + 5), p(MID + 8, WAIST - 4), 3.2, 2.4),
        SHADE_DEEP_THIN,
        group="far_arm",
    )

    # --- the coat -----------------------------------------------------------
    coat = poly(
        [
            p(MID - 9, SHOULDER + 2),
            p(MID - 6, SHOULDER - 4),
            p(MID + 7, SHOULDER - 4),
            p(MID + 11, SHOULDER + 2),
            p(MID + 11, WAIST),
            p(MID + 20, HEM),
            p(MID - 18, HEM),
            p(MID - 10, WAIST),
        ],
        normal=(0.2, 0.1, 1),
        bulge=0.2,
    )
    f.draw(coat, SHADE, group="coat")
    f.draw(
        poly([p(MID + 2, SHOULDER - 3), p(MID + 5, SHOULDER - 3), p(MID + 5, WAIST), p(MID + 2, WAIST)]),
        SHADE,
        group="coat",
        clip=coat.mask,
        lines=False,
        light_bias=-0.25,
    )
    # The sash.
    f.draw(
        poly([p(MID - 10, WAIST), p(MID + 11, WAIST - 1), p(MID + 11, WAIST + 6), p(MID - 10, WAIST + 7)]),
        HARDWARE,
        group="sash",
        clip=coat.mask,
    )

    f.draw(
        poly([p(MID + 1, HEM - 11), p(MID + 3, HEM - 11), p(MID + 4, HEM), p(MID + 2, HEM)]),
        SHADE,
        group="coat",
        clip=coat.mask,
        lines=False,
        light_bias=-0.25,
    )

    # --- the legs -----------------------------------------------------------
    for sign, drift in ((-1, -lag), (1, lag)):
        hip = p(MID + sign * 4, HEM - 16)
        foot = p(MID + sign * 10 + drift, FEET)
        f.draw(capsule(hip, foot, 3.4, 1.8), SHADE_THIN, group="near_leg")

    # --- the collar ---------------------------------------------------------
    # Rising past the ears, framing the helm.
    hx, hy = MID + 1 + 1.2 * roll, HEAD_Y + sink
    for sign in (-1, 1):
        f.draw(
            poly(
                [
                    p(MID + sign * 3, SHOULDER - 2),
                    (hx + sign * 5, hy + 4),
                    (hx + sign * 8, hy - 11),
                    (hx + sign * 11, hy - 9),
                    p(MID + sign * 10, SHOULDER - 2),
                ]
            ),
            HARDWARE,
            group=f"collar{sign}",
            light_bias=0.0 if sign > 0 else -0.3,
        )

    # --- the head -----------------------------------------------------------
    # Cut off square at the top: the mark the crest would otherwise be.
    f.draw(
        poly(
            [
                (hx - 6, hy - 7),
                (hx + 6, hy - 7),
                (hx + 6.6, hy + 2),
                (hx + 4, hy + 7),
                (hx - 5, hy + 7),
                (hx - 6.6, hy + 1),
            ],
            normal=(0.2, 0.1, 1),
            bulge=0.25,
        ),
        SHADE,
        group="head",
    )
    # A hard faceplate across the head with a slit cut through it, and the
    # two crimson points let into the slit. Up close it is a visor; at play
    # size it is the pack's two red dots, which is what it has to stay.
    f.draw(
        poly([(hx - 6, hy - 2.0), (hx + 6.4, hy - 2.0), (hx + 5.4, hy + 4.5), (hx - 5.4, hy + 4.5)]),
        HARDWARE,
        group="visor",
    )
    f.draw(
        poly([(hx - 5, hy - 1.5), (hx + 5.6, hy - 1.5), (hx + 5.2, hy + 2.5), (hx - 4.8, hy + 2.5)]),
        VOID,
        group="visor",
        lines=False,
    )
    for x0 in (hx - 4, hx + 3):
        f.draw(
            poly([(x0, hy - 1), (x0 + 3, hy - 1), (x0 + 3, hy + 2), (x0, hy + 2)]),
            CRIMSON_FLAT,
            group="eye",
            lines=False,
            outline=False,
        )
    # --- the arm and the slab -----------------------------------------------
    shoulder = p(MID + 8, SHOULDER + 4)
    elbow = p(MID + 16, WAIST - 8)
    # The slab holds its row while the shoulder settles into it: a duelist
    # keeps the weapon still and lets the body move under it.
    fist = (MID + 15 + shift * 0.3, WAIST + 4 - 1.5 * ready)
    f.draw(capsule(shoulder, elbow, 3.0, 2.2), SHADE, group="near_arm")
    f.draw(capsule(elbow, fist, 2.2, 1.8), SHADE_THIN, group="near_arm")
    f.draw(ellipse(fist, 2.1, 1.9), SHADE_DEEP_THIN, group="fist")

    gx, gy = fist[0] + 8.0, fist[1] - 1.0
    f.draw(capsule((gx, gy - 5.5), (gx, gy + 5.5), 2.2), HARDWARE, group="guard")
    tip = gx + BLADE_LEN
    f.draw(
        poly(
            [
                (gx + 1, gy - BLADE_HALF),
                (tip, gy - BLADE_HALF + 0.5),
                (tip + 3, gy),
                (tip, gy + BLADE_HALF + 2.0),
                (gx + BLADE_LEN * 0.55, gy + BLADE_HALF + 2.5),
                (gx + 1, gy + BLADE_HALF),
            ]
        ),
        CRIMSON_FLAT,
        group="blade",
        lines=False,
        outline=False,
    )
    f.draw(
        poly(
            [
                (tip + 5, gy - BLADE_HALF),
                (tip + 9, gy - BLADE_HALF),
                (tip + 9, gy - BLADE_HALF + 4),
                (tip + 5, gy - BLADE_HALF + 4),
            ]
        ),
        CRIMSON_FLAT,
        group="shard",
        lines=False,
        outline=False,
    )
    f.draw(
        poly([(tip + 7, gy - 1), (tip + 11, gy - 1), (tip + 11, gy + 2), (tip + 7, gy + 2)]),
        CRIMSON_FLAT,
        group="shard",
        lines=False,
        outline=False,
    )
    return f
