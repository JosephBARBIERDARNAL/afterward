"""B — The Cutter, saw arm (blade unit).

A scrapper: a hunched shell of plate on two short piston legs, its round
head sunk under the shell's lip like a crab's, one eye. The near arm holds a
cut-off saw out in front at the height of the hero's waist. At rest the
disc idles round; winding up, the saw is drawn back and up, it spins until
the teeth blur into a bright ring and spit sparks forward, the eye swells
red, and the shell drops onto its knees before it drives the saw in.
"""

from __future__ import annotations

import math

from art.motion import ease_wave, pulse
from tinyworld import Canvas, Style

from .palette import (
    EYE_DIM,
    HAZARD,
    OUTLINE,
    PISTON,
    PLATE,
    RIM,
    SPARK,
    STEEL,
    STEEL_DEEP,
    VOID,
    aim,
    charge,
    eye,
    recoil,
)
from .parts import arm, fold, leg
from .space import space

TITLE = "The Cutter (saw)"
HEIGHT_H = 0.85
FRAMES = 48
FPS = 24


# How far the disc has turned by each moment of the loop: twice round at
# rest, and twelve times the wind-up's charge on top, summed frame by frame
# so it never runs backwards as the charge falls. The extra turns are rounded
# to a whole tooth so the loop closes.
_TEETH = 10
_STEPS = 960
_CUM = [0.0]
for _k in range(_STEPS):
    _CUM.append(_CUM[-1] + charge(_k / _STEPS, start=0.61) / _STEPS)
_EXTRA = round(12 * _CUM[-1] * _TEETH) / _TEETH / _CUM[-1]


def spin(t: float) -> float:
    return math.tau * (2 * t + _EXTRA * _CUM[int(t * _STEPS) % (_STEPS + 1)])


def frame(t: float) -> Canvas:
    f = Canvas(
        size=space.size, style=Style(rim=RIM, rim_strength=0.42, outline=OUTLINE)
    )
    # the game's lunge winds up for 0.5 s: a quarter of the 2 s loop
    hot = charge(t, start=0.61)
    pose = aim(t, start=0.61)
    crouch = round(3 * pose + 1.5 * pulse(t, 0.84, 0.04))
    bob = round(1 + ease_wave(t, 2)) + crouch
    head_bob = round(1 + ease_wave(t, 2, -0.12)) + crouch
    # the saw is drawn back and up as it charges, and driven in on the strike
    thrust = -recoil(t, kick=7.0)

    def p(x, y):
        return (x, y + bob)

    far_hip, near_hip = p(70, 128), p(78, 128)
    leg(
        f,
        far_hip,
        fold((70, 128), (75, 141), (71, 152), far_hip),
        (71, 152),
        82,
        "far_leg",
        near=False,
        pad=(6, 6),
    )

    f.ellipse(p(76, 126), (9.0, 5.0), STEEL_DEEP, group="hips")
    shell = space.geometry.ellipse(p(80, 113), 15.0, 12.0, rot=-0.25)
    f.draw(shell, PLATE, group="shell")
    # one painted band where the shell meets the arm, worn to two bars
    for x in (84, 89):
        f.polygon(
            [p(x, 103), p(x + 3, 103), p(x + 1, 112), p(x - 2, 112)],
            HAZARD,
            group="shell",
            clip=shell.mask,
            lines=False,
        )
    f.capsule(
        p(67, 106),
        p(84, 100),
        0.6,
        STEEL_DEEP,
        group="shell",
        clip=shell.mask,
        lines=False,
    )
    for k in range(3):
        f.polygon(
            [
                p(67 + k * 3, 111),
                p(68 + k * 3, 111),
                p(68 + k * 3, 117),
                p(67 + k * 3, 117),
            ],
            STEEL_DEEP,
            group="shell",
            clip=shell.mask,
            lines=False,
        )

    # the head, sunk under the lip, one round eye that swells as it charges
    hx, hy = 96, 110 + head_bob
    f.ellipse((hx, hy), (7.5, 6.5), PLATE, group="head")
    f.ellipse(
        (hx + 2.5, hy),
        (3.6 + 0.6 * hot, 3.6 + 0.6 * hot),
        VOID,
        group="head",
        lines=False,
    )
    f.ellipse((hx + 3, hy), (2.2 + 0.8 * hot, 2.2 + 0.8 * hot), eye(hot), group="head")
    f.pixels([(hx - 4, hy + 4)], EYE_DIM, group="head")
    f.capsule(p(84, 101), p(98, 104), 2.6, STEEL, end_radius=1.8, group="lip")

    leg(
        f,
        near_hip,
        fold((78, 128), (85, 141), (80, 152), near_hip),
        (80, 152),
        91,
        "near_leg",
        near=True,
        pad=(6, 6),
    )

    # the saw arm and its disc
    wr = p(108 - round(5 * hot) + thrust, 120 - round(3 * hot))
    arm(f, p(88, 114), p(97, 126 - round(2 * hot)), wr, "near_arm")
    c = (wr[0] + 7, wr[1] - 1)
    f.capsule(wr, c, 2.4, STEEL_DEEP, group="axle")
    f.ellipse(c, (10.0, 10.0), PISTON, group="disc")
    # the teeth: notches cut into the rim that turn, slowly at rest; at speed
    # they blur into a bright ring
    if hot < 0.6:
        for i in range(_TEETH):
            a = spin(t) + i * math.tau / _TEETH
            notch = space.geometry.ellipse(
                (c[0] + 10.2 * math.cos(a), c[1] + 10.2 * math.sin(a)), 1.6, 1.6
            )
            f.draw(
                notch,
                VOID,
                group="disc",
                lines=False,
                outline=False,
                clip=f.alpha.copy(),
            )
    else:
        f.ellipse(
            c,
            (10.5, 10.5),
            SPARK,
            group="blur",
            clip=~space.geometry.ellipse(c, 9.5, 9.5).mask,
        )
    f.ellipse(c, (6.0, 6.0), PISTON, group="disc", lines=False, light_bias=-0.15)
    f.ellipse(c, (2.4, 2.4), STEEL_DEEP, group="disc")
    # a guard over the disc's back, so the sparks fly forward
    f.polygon(
        [
            (c[0] - 10, c[1] + 2),
            (c[0] - 9, c[1] - 7),
            (c[0] - 2, c[1] - 12),
            (c[0] - 1, c[1] - 9),
            (c[0] - 6, c[1] - 4),
        ],
        STEEL,
        bulge=0.6,
        group="guard",
    )
    f.polygon(
        [
            (c[0] - 9, c[1] - 6),
            (c[0] - 5, c[1] - 10),
            (c[0] - 4, c[1] - 8),
            (c[0] - 7, c[1] - 4),
        ],
        HAZARD,
        group="guard",
        lines=False,
    )
    if hot > 0.4:
        for k in range(5):
            a = -0.5 + k * 0.25 + 0.15 * math.sin(t * 77 + k)
            r = 11 + 6 * ((t * 13 + k * 0.37) % 1.0)
            s0 = (c[0] + r * math.cos(a), c[1] + r * math.sin(a))
            s1 = (s0[0] + 2 * math.cos(a), s0[1] + 2 * math.sin(a))
            f.capsule(s0, s1, 0.5, SPARK, group="sparks")
    return f
