"""F — The Hauler, mule (heavy unit).

A pack walker: a long, low cargo body on four short legs, built to carry
plate along the docks, with a sensor head hung low at the front like a
bull's. Someone bolted a coil mortar to its back. Winding up, it rears:
the forelegs straighten and the body tips back to lift the barrel, the coils
light one by one, and a lamp at the mortar's mouth goes red with the head's.
"""

from __future__ import annotations

import math

from art.motion import ease_wave
from tinyworld import Canvas, Style

from .palette import (
    BRASS,
    COIL,
    COIL_DIM,
    EYE_DIM,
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
    aim,
    charge,
    eye,
    recoil,
)
from .parts import fold, leg
from .space import space

TITLE = "The Hauler (mule)"
HEIGHT_H = 1.1
FRAMES = 48
FPS = 24


def frame(t: float) -> Canvas:
    f = Canvas(
        size=space.size, style=Style(rim=RIM, rim_strength=0.42, outline=OUTLINE)
    )
    # the game's wind-up is 0.7 s: about a third of the 2 s loop
    hot = charge(t, start=0.51)
    pose = aim(t, start=0.51)
    kick = recoil(t, kick=2.0)
    breath = round(1 + ease_wave(t, 1))

    def p(x, y):
        # the body tips back about its rear hips as it rears to aim, and the
        # shot shoves it back
        return (x + kick, y + breath - round((x - 66) * 0.12 * pose))

    def walk_leg(hip_rest, knee_rest, ankle, toe_x, group, near):
        hip = p(*hip_rest)
        w = (5.4, 4.4, 4.0) if near else (4.6, 3.6, 3.2)
        leg(
            f,
            hip,
            fold(hip_rest, knee_rest, ankle, hip),
            ankle,
            toe_x,
            group,
            near=near,
            w=w,
            pad=(5, 6),
            knob=0.2,
        )

    # the far pair stand a step behind the near pair, so all four read
    walk_leg((60, 123), (55, 138), (58, 152), 66, "far_hind", near=False)
    walk_leg((92, 123), (96, 138), (92, 152), 100, "far_fore", near=False)

    # the mortar's cradle, the tube laid back along the body, the coils on it
    a = p(70, 106)
    angle = math.radians(10 + 10 * pose) + 0.12 * pose
    b = (a[0] + 31 * math.cos(angle), a[1] - 31 * math.sin(angle))
    f.polygon(
        [p(66, 110), p(80, 108), p(80, 112), p(66, 114)],
        STEEL_DEEP,
        bulge=0.4,
        group="cradle",
    )
    f.capsule(a, b, 5.0, STEEL_DEEP, end_radius=4.2, group="mortar")
    lip = (a[0] + (b[0] - a[0]) * 0.84, a[1] + (b[1] - a[1]) * 0.84)
    f.capsule(lip, b, 5.0, PISTON, end_radius=4.6, group="muzzle")
    # a lamp band at the mouth: red where the shot will leave
    band = (a[0] + (b[0] - a[0]) * 0.78, a[1] + (b[1] - a[1]) * 0.78)
    f.ellipse(
        band,
        (1.0, 5.2),
        eye(hot) if hot > 0.05 else STEEL,
        rotation=-angle,
        group="mortar_lamp",
    )
    f.ellipse(b, (1.6, 3.6), VOID, rotation=-angle, group="muzzle", lines=False)
    for i in range(3):
        k = 0.22 + i * 0.17
        c = (a[0] + (b[0] - a[0]) * k, a[1] + (b[1] - a[1]) * k)
        lit = hot > (i + 1) / 3.2
        f.ellipse(c, (2.4, 6.2), BRASS, rotation=-angle, group=f"coil{i}")
        f.ellipse(
            c, (1.2, 5.0), COIL if lit else COIL_DIM, rotation=-angle, group=f"coil{i}"
        )
    if 0.86 <= t < 0.92:
        r = 3.0 + 2.0 * (t - 0.86) / 0.06
        f.ellipse(
            (b[0] + 3 * math.cos(angle), b[1] - 3 * math.sin(angle)),
            (r, r),
            FLAME_CORE,
            group="flash",
        )

    # the cargo body
    body = space.geometry.poly(
        [p(54, 114), p(60, 107), p(104, 107), p(110, 113), p(108, 128), p(56, 128)],
        normal=(0, -0.3, 1),
        bulge=0.9,
    )
    f.draw(body, STEEL, group="body")
    f.polygon(
        [p(56, 121), p(108, 121), p(108, 124), p(56, 124)],
        HAZARD,
        group="body",
        clip=body.mask,
        lines=False,
    )
    for k in range(6):
        f.polygon(
            [
                p(58 + k * 9, 121),
                p(61 + k * 9, 121),
                p(59 + k * 9, 124),
                p(56 + k * 9, 124),
            ],
            STEEL_DEEP,
            group="body",
            clip=body.mask,
            lines=False,
        )
    for k in range(4):
        f.polygon(
            [
                p(86 + k * 4, 110),
                p(87 + k * 4, 110),
                p(87 + k * 4, 117),
                p(86 + k * 4, 117),
            ],
            GRILLE,
            group="body",
            clip=body.mask,
            lines=False,
        )
    f.capsule(
        p(58, 111), p(104, 111), 0.5, PLATE, group="body", clip=body.mask, lines=False
    )
    f.pixels([p(60, 116), p(62, 116)], EYE_DIM, group="body")

    # the head, hung low at the front on a thick neck
    f.capsule(p(104, 114), p(112, 118), 4.6, PISTON, end_radius=4.0, group="neck")
    hx, hy = p(116, 118)
    head = space.geometry.poly(
        [
            (hx - 6, hy - 6),
            (hx + 6, hy - 5),
            (hx + 8, hy + 1),
            (hx + 5, hy + 6),
            (hx - 6, hy + 5),
        ],
        normal=(0.2, -0.3, 1),
        bulge=0.8,
    )
    f.draw(head, PLATE, group="head")
    f.ellipse((hx + 3, hy - 1), (3.0, 3.0), VOID, group="head", lines=False)
    f.ellipse(
        (hx + 3.5, hy - 1),
        (1.9, 1.9),
        eye(hot) if hot > 0.05 else EYE_DIM,
        group="head",
    )
    f.polygon(
        [(hx - 5, hy + 3), (hx + 5, hy + 3), (hx + 4, hy + 5), (hx - 5, hy + 5)],
        GRILLE,
        group="head",
        clip=head.mask,
        lines=False,
    )

    walk_leg((70, 124), (65, 139), (68, 152), 76, "near_hind", near=True)
    walk_leg((102, 124), (107, 139), (103, 152), 111, "near_fore", near=True)
    return f
