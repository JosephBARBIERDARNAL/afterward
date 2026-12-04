"""A — The Cutter, torch arm (blade unit).

A hull-cutter from the dry dock: a light, hunched frame on spring-loaded
reverse knees, built to scuttle along a keel. Its head is a welding mask
with one slit; its near arm ends in a cutting torch, held low and tipped
down like a blade. The torch idles as a pale pilot tongue; winding up, the
frame sinks onto its springs, the arm draws back, the slit and the aerial
turn red, and the flame draws out to a tapered blade that it thrusts.
"""

from __future__ import annotations

import math

from palette import (
    EYE_DIM,
    EYE_HOT,
    FLAME,
    FLAME_CORE,
    GRILLE,
    HAZARD,
    OUTLINE,
    PISTON,
    PLATE,
    RIM,
    STEEL,
    STEEL_DEEP,
    VOID,
    charge,
    aim,
    eye,
    recoil,
)
from parts import arm, bird_leg, fold
from rig import Frame, capsule, ease_wave, ellipse, poly, pulse, wave

TITLE = "The Cutter (torch)"
HEIGHT_H = 0.95
FRAMES = 48
FPS = 24


def frame(t: float) -> Frame:
    f = Frame(rim_color=RIM, rim_strength=0.42, outline=OUTLINE)
    # the game's lunge winds up for 0.5 s: a quarter of the 2 s loop
    hot = charge(t, start=0.61)
    pose = aim(t, start=0.61)
    # the springs breathe, the crouch sinks with the wind-up and bottoms out
    # a pixel past where it holds; the head rides a beat behind the body
    crouch = round(3 * pose + 1.5 * pulse(t, 0.84, 0.04))
    bob = round(1 + ease_wave(t, 2)) + crouch
    head_bob = round(1 + ease_wave(t, 2, -0.12)) + crouch
    lean = round(2 * pose)  # the head pulls back as it gathers
    # the torch is drawn back as it charges and thrust out on the strike
    pull = round(6 * hot)
    thrust = -recoil(t, kick=7.0)

    def p(x, y):
        return (x, y + bob)

    far_hip, near_hip = p(73, 124), p(80, 124)
    far_hock, near_hock = (66, 148), (80, 148)
    bird_leg(f, far_hip, fold((73, 124), (77, 135), far_hock, far_hip), far_hock, (72, 157), "far_leg", near=False, spur=False)

    # the pelvis and the hunched hull
    f.draw(ellipse(p(77, 122), 8.0, 5.0), STEEL_DEEP, group="hips")
    hull = poly(
        [p(69, 124), p(86, 122), p(97, 106), p(92, 96), p(76, 97), p(66, 109)],
        normal=(-0.2, -0.35, 1),
        bulge=0.9,
    )
    f.draw(hull, STEEL, group="hull")
    # a fuel bottle strapped across the back, a striped band on the hull
    f.draw(capsule(p(67, 105), p(72, 116), 3.4), STEEL_DEEP, group="bottle")
    f.draw(capsule(p(66, 103), p(67, 101), 1.6), PISTON, group="bottle")
    f.draw(poly([p(80, 112), p(92, 109), p(90, 113), p(78, 116)]), HAZARD, group="hull", clip=hull.mask, lines=False)
    f.draw(poly([p(76, 100), p(86, 99), p(85, 104), p(76, 105)]), GRILLE, group="hull", clip=hull.mask, lines=False)

    # the welding mask, slung forward on a short neck
    hx, hy = 100 - lean, 96 + head_bob
    f.draw(capsule(p(88, 100), (hx - 6, hy + 2), 3.0), STEEL_DEEP, group="neck")
    mask = poly(
        [(hx - 7, hy - 6), (hx + 5, hy - 7), (hx + 9, hy - 2), (hx + 8, hy + 6), (hx - 5, hy + 7), (hx - 8, hy + 1)],
        normal=(0.15, -0.3, 1),
        bulge=0.8,
    )
    f.draw(mask, PLATE, group="head")
    f.draw(poly([(hx - 1, hy - 3), (hx + 9, hy - 3), (hx + 9, hy + 1), (hx - 1, hy + 1)]), VOID, group="head", clip=mask.mask, lines=False)
    f.draw(poly([(hx + 2, hy - 2), (hx + 8, hy - 2), (hx + 8, hy), (hx + 2, hy)]), eye(hot), group="head")
    f.draw(capsule((hx - 5, hy - 6), (hx - 8, hy - 11), 0.8), STEEL_DEEP, group="aerial")
    f.draw(ellipse((hx - 8, hy - 11), 1.0, 1.0), EYE_HOT if hot > 0.3 else EYE_DIM, group="aerial")

    bird_leg(f, near_hip, fold((80, 124), (88, 135), near_hock, near_hip), near_hock, (88, 157), "near_leg", near=True)

    # the torch arm, held low and tipped down: a blade, not a gun
    sh = p(89, 106)
    el = p(97 - pull // 2, 118 - round(2 * hot))
    wr = p(107 - lean - pull + thrust, 121 + round(wave(t, 2) * 0.6))
    arm(f, sh, el, wr, "near_arm")
    d = (12 / math.hypot(12, 3), 3 / math.hypot(12, 3))
    tip = (wr[0] + 12 * d[0], wr[1] + 12 * d[1])
    f.draw(capsule(wr, (wr[0] + 5 * d[0], wr[1] + 5 * d[1]), 3.4, 3.0), STEEL, group="torch")
    f.draw(capsule((wr[0] + 4 * d[0], wr[1] + 4 * d[1]), tip, 2.2, 1.5), PISTON, group="torch")
    f.draw(poly([(wr[0] + 1, wr[1] - 3), (wr[0] + 4, wr[1] - 2), (wr[0] + 3, wr[1] + 4), (wr[0], wr[1] + 3)]), HAZARD, group="torch", lines=False)
    # the flame: a pilot tongue that flickers, drawn out to a tapered blade
    flick = 0.8 * wave(t, 6) + 0.5 * wave(t, 11, 0.3)
    length = 4.0 + flick + 13.0 * max(hot, pose if t > 0.86 else 0.0)
    half = 1.4 + 0.8 * hot
    n = (-d[1], d[0])
    end = (tip[0] + d[0] * length, tip[1] + d[1] * length)
    f.draw(
        poly([(tip[0] + n[0] * half, tip[1] + n[1] * half), end, (tip[0] - n[0] * half, tip[1] - n[1] * half)]),
        FLAME,
        group="flame",
    )
    f.draw(capsule(tip, (tip[0] + d[0] * length * 0.5, tip[1] + d[1] * length * 0.5), 0.6), FLAME_CORE, group="flame")
    return f
