"""The Hauler: chapter 1's heavy unit, drawn from concept F.

A pack walker: a long, low cargo body on four short legs, built to carry
plate along the docks, with a sensor head hung low at the front like a
bull's and a coil mortar bolted to its back. `draw` puts it together from a
`Pose`; `pose_at` keys every clip the game plays.

Its telegraph is the whole body: winding up, it rears back on its hind legs
to lift the barrel, the three coils light one after another, and a lamp at
the mortar's mouth goes red with the head's. The shot shoves it back, and it
comes down onto its forelegs again.
"""

from __future__ import annotations

import math
from dataclasses import dataclass, replace

from palette import (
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
    eye,
)
from parts import Body, fold, keyed, leg, step
from rig import Frame, capsule, dots, ease_wave, ellipse, poly, wave

TITLE = "the Hauler"
HEIGHT_H = 1.1
CELL = 160
FLOOR = 159.5
MID = 84.0
HEAD_PX = (106, 106, 24)

CLIPS = {
    "idle": (24, 12.0, True),
    "walk": (16, 12.0, True),
    "attack": (16, 24.0, False),
    "hurt": (5, 24.0, False),
    "dead": (18, 18.0, False),
}
STRIKE_FRAMES = {"attack": 9}

PIVOT = (66.0, 124.0)  # the rear hips, which it rears about
# (rest hip, rest knee, rest ankle, near) of each leg, far pair first
LEGS = {
    "far_hind": ((60.0, 123.0), (55.0, 138.0), (58.0, 152.0), False),
    "far_fore": ((92.0, 123.0), (96.0, 138.0), (92.0, 152.0), False),
    "near_hind": ((70.0, 124.0), (65.0, 139.0), (68.0, 152.0), True),
    "near_fore": ((102.0, 124.0), (107.0, 139.0), (103.0, 152.0), True),
}
REST_ANKLES = tuple(v[2] for v in LEGS.values())
MORTAR = 31.0  # the tube's length
MORTAR_ANGLE = math.radians(10)


@dataclass
class Pose:
    crouch: float = 0.0
    shift: float = 0.0
    rear: float = 0.0  # pitched back about the hind hips, radians (nose up)
    head: tuple = (0.0, 0.0)
    aim: float = 0.0  # the mortar raised past its rest, radians
    hot: float = 0.0  # the charge: the coils light at a third, two, three
    flash: float = -1.0  # the age of the muzzle flash, 0 to 1; < 0 none
    ankles: tuple = REST_ANKLES  # far hind, far fore, near hind, near fore
    out: float = 0.0


G = Pose()


def draw(p: Pose) -> Frame:
    f = Frame(rim_color=RIM, rim_strength=0.42, outline=OUTLINE)
    b = Body(PIVOT, p.shift, p.crouch, -p.rear)

    def limb(name, ankle):
        rest_hip, rest_knee, rest_ankle, near = LEGS[name]
        hip = b(*rest_hip)
        w = (5.4, 4.4, 4.0) if near else (4.6, 3.6, 3.2)
        kn = fold(rest_hip, rest_knee, ankle, hip, rest_ankle)
        leg(f, hip, kn, ankle, ankle[0] + 8, name, near=near, w=w, pad=(5, 6), knob=0.2)

    far_hind, far_fore, near_hind, near_fore = p.ankles
    limb("far_hind", far_hind)
    limb("far_fore", far_fore)

    # the mortar's cradle, the tube laid back along the body, the coils on it
    a = b(70, 106)
    angle = MORTAR_ANGLE + p.aim + p.rear
    end = (a[0] + MORTAR * math.cos(angle), a[1] - MORTAR * math.sin(angle))

    def along(k):
        return (a[0] + (end[0] - a[0]) * k, a[1] + (end[1] - a[1]) * k)

    f.draw(poly([b(66, 110), b(80, 108), b(80, 112), b(66, 114)], bulge=0.4), STEEL_DEEP, group="cradle")
    f.draw(capsule(a, end, 5.0, 4.2), STEEL_DEEP, group="mortar")
    f.draw(capsule(along(0.84), end, 5.0, 4.6), PISTON, group="muzzle")
    # a lamp band at the mouth: red where the shot will leave
    lamp = eye(p.hot) if p.hot > 0.05 and p.out < 0.3 else STEEL
    f.draw(ellipse(along(0.78), 1.0, 5.2, rot=-angle), lamp, group="mortar_lamp")
    f.draw(ellipse(end, 1.6, 3.6, rot=-angle), VOID, group="muzzle", lines=False)
    for i in range(3):
        c = along(0.22 + i * 0.17)
        lit = p.hot > (i + 1) / 3.2 and p.out < 0.3
        f.draw(ellipse(c, 2.4, 6.2, rot=-angle), BRASS, group=f"coil{i}")
        f.draw(ellipse(c, 1.2, 5.0, rot=-angle), COIL if lit else COIL_DIM, group=f"coil{i}")
    if 0 <= p.flash < 1:
        r = 5.0 * (1 - p.flash) + 1.5
        d = 3 + 4 * p.flash
        f.draw(ellipse((end[0] + d * math.cos(angle), end[1] - d * math.sin(angle)), r, r), FLAME_CORE, group="flash")

    # the cargo body
    body = poly([b(54, 114), b(60, 107), b(104, 107), b(110, 113), b(108, 128), b(56, 128)], normal=(0, -0.3, 1), bulge=0.9)
    f.draw(body, STEEL, group="body")
    f.draw(poly([b(56, 121), b(108, 121), b(108, 124), b(56, 124)]), HAZARD, group="body", clip=body.mask, lines=False)
    for k in range(6):
        f.draw(poly([b(58 + k * 9, 121), b(61 + k * 9, 121), b(59 + k * 9, 124), b(56 + k * 9, 124)]), STEEL_DEEP, group="body", clip=body.mask, lines=False)
    for k in range(4):
        f.draw(poly([b(86 + k * 4, 110), b(87 + k * 4, 110), b(87 + k * 4, 117), b(86 + k * 4, 117)]), GRILLE, group="body", clip=body.mask, lines=False)
    f.draw(capsule(b(58, 111), b(104, 111), 0.5), PLATE, group="body", clip=body.mask, lines=False)
    if p.out < 0.5:
        f.draw(dots([b(60, 116), b(62, 116)]), EYE_DIM, group="body")

    # the head, hung low at the front on a thick neck
    hx, hy = b(116 + p.head[0], 118 + p.head[1])
    f.draw(capsule(b(104, 114), (hx - 4, hy), 4.6, 4.0), PISTON, group="neck")
    head = poly([(hx - 6, hy - 6), (hx + 6, hy - 5), (hx + 8, hy + 1), (hx + 5, hy + 6), (hx - 6, hy + 5)], normal=(0.2, -0.3, 1), bulge=0.8)
    f.draw(head, PLATE, group="head")
    f.draw(ellipse((hx + 3, hy - 1), 3.0, 3.0), VOID, group="head", lines=False)
    lens = (eye(p.hot) if p.hot > 0.05 else EYE_DIM) if p.out < 0.5 else None
    if lens is not None:
        f.draw(ellipse((hx + 3.5, hy - 1), 1.9, 1.9), lens, group="head")
    f.draw(poly([(hx - 5, hy + 3), (hx + 5, hy + 3), (hx + 4, hy + 5), (hx - 5, hy + 5)]), GRILLE, group="head", clip=head.mask, lines=False)

    limb("near_hind", near_hind)
    limb("near_fore", near_fore)
    return f


# --- the clips ---------------------------------------------------------------


def _idle(t: float) -> Pose:
    # a slow, heavy breath that hangs at the bottom; the head nods a beat
    # behind it
    return replace(
        G,
        crouch=1 + ease_wave(t, 1),
        head=(0.0, 0.8 * ease_wave(t, 1, -0.15)),
    )


def _walk(t: float) -> Pose:
    # a lateral walk, each leg a quarter of the cycle after the one before:
    # near hind, near fore, far hind, far fore; the body dips on each step
    # and the head swings a beat behind
    phases = (0.5, 0.75, 0.0, 0.25)
    ankles = tuple(step(t + ph, x, y, 7.0, 4.0) for ph, (x, y) in zip(phases, REST_ANKLES))
    return replace(
        G,
        crouch=0.8 - 0.8 * math.cos(math.tau * 4 * t),
        rear=0.015 * wave(t, 2),
        head=(0.6 * wave(t, 2, -0.1), 1.0 * wave(t, 4, -0.1)),
        ankles=ankles,
    )


ATTACK = [
    (0, G, "linear"),
    # it rears to lift the barrel, and the coils light one by one
    (8, replace(G, rear=0.2, aim=0.0, hot=1, head=(-1, -1), crouch=-1), "linear"),
    # the shot shoves it back
    (9, replace(G, rear=0.22, aim=0.0, hot=1, shift=-3, head=(-2, -1), flash=0), "snap"),
    (10, replace(G, rear=0.2, aim=0.0, hot=0.6, shift=-2, head=(-1, 0), flash=0.5), "linear"),
    # down onto its forelegs again, a pixel past where it rests
    (12, replace(G, rear=-0.02, aim=0.0, hot=0.1, shift=1, crouch=1.5, head=(1, 1)), "in"),
    (15, G, "inout"),
]

HURT = [
    (0, G, "linear"),
    (1, replace(G, rear=0.06, shift=-2, head=(-2, -2), out=0.5), "snap"),
    (4, G, "out"),
]

# The lights go out, the forelegs go first and it noses into the floor, then
# the hind legs fold under it and the mortar sags.
DEAD = [
    (0, G, "linear"),
    (3, replace(G, rear=0.08, shift=-2, head=(-2, -2), out=0.6), "snap"),
    (9, replace(G, rear=-0.14, crouch=6, shift=1, head=(1, 4), aim=-0.1, out=1), "in"),
    (14, replace(G, rear=-0.04, crouch=13, shift=1, head=(1, 4), aim=-0.18, out=1), "in"),
    (17, replace(G, rear=-0.05, crouch=14, shift=1, head=(1, 4), aim=-0.2, out=1), "out"),
]


def pose_at(clip: str, i: int) -> Pose:
    t = i / CLIPS[clip][0]
    if clip == "idle":
        return _idle(t)
    if clip == "walk":
        return _walk(t)
    return keyed({"attack": ATTACK, "hurt": HURT, "dead": DEAD}[clip], i)


FRAMES, FPS = CLIPS["idle"][0], CLIPS["idle"][1]


def frame(t: float) -> Frame:
    """The idle, for the concepts' preview."""
    return draw(_idle(t))
