"""The cat: a half-H of shoulder blades, held low, with one red eye.

The pack draws it as a flat cut-out seen from the side, its tail a single
pixel-wide curl, and then opens a mouth taller than the whole animal to bite
with. Both are kept: at the hero's grid the body is still only 34 px, so
nothing here is detail for its own sake — a haunch, a shoulder, the dip of
the back between them, the ears, and a tail thick enough at the root to read
as part of the body — and the mouth is still absurd, because that is the
joke the pack is telling and it is what makes a 34 px animal frightening.

Its two attacks are drawn apart. `pounce` is the leap it opens from a few H
away, and `attack` is the bite it uses once it is on you; the pack gave both
the same six frames, which is why neither ever read.
"""

from __future__ import annotations

import math
from dataclasses import dataclass, field

from palette import (
    BLOOD,
    BONE,
    EYE,
    HIDE,
    OUTLINE,
    RIM,
    RIM_STRENGTH,
    SHADE,
    SHADE_DEEP,
    SHADE_THIN,
)
from rig import Frame, capsule, ellipse, poly, ribbon, smooth, wave

TITLE = "the cat"
HEIGHT_H = 0.5
CELL = 112

CLIPS = {
    "idle": (24, 10.0, True),
    "walk": (16, 16.0, True),
    "attack": (12, 24.0, False),
    "pounce": (6, 24.0, False),
    "jump": (4, 18.0, False),
    "fall": (4, 18.0, True),
    "hurt": (3, 24.0, False),
    "dead": (18, 20.0, False),
}
# The frame each attack lands on. The bite lands as the jaws shut, so the
# gape is the telegraph and the snap is the blow. `pounce` is all telegraph:
# `update_enemy_ai` throws the cat into `jump` the instant the wind-up ends,
# so every frame of it is the coil and the last one is where it leaves.
STRIKE_FRAMES = {"attack": 4, "pounce": 5}
STRIKE = None

MID = 56.0
FLOOR = 110.5
# The four legs, as (hip x, hip y, rest paw x, near the viewer). Drawn far
# pair first so the near pair reads as crossing in front of them.
LEGS = (
    (46.0, 98.0, 47.0, False),
    (63.0, 97.5, 64.0, False),
    (49.0, 98.0, 51.0, True),
    (66.0, 97.5, 68.0, True),
)


# The square of the idle's first frame the off-screen marker shows.
HEAD_PX = (60, 77, 24)


@dataclass
class Pose:
    mid: float = MID
    base: float = 0.0  # the whole animal lifted off the floor
    crouch: float = 0.0  # the body sinking onto its legs, in px
    stretch: float = 0.0  # the body drawn out, in px, as it leaps
    lean: float = 0.0  # the shoulders carried above the haunch, in px
    roll: float = 0.0  # the body laid over onto its side, 0..1
    head: tuple = (0.0, 0.0)  # the head off its rest, in px
    jaw: float = 0.0  # 0 shut, 1 the mouth thrown wide
    eye: float = 1.0
    ears: float = 0.0  # 0 up, 1 flat back
    tail: float = 0.0  # the tail's curl, -1 to 1
    tail_drop: float = 0.0  # the tail falling, in px
    paws: tuple = field(default_factory=lambda: ((0.0, 0.0),) * 4)


def _paw_cycle(phase: float, reach: float, lift: float):
    """One leg of a walk: forward through the air for the first third of the
    cycle, back along the floor for the rest."""
    phase %= 1.0
    if phase < 0.34:
        k = phase / 0.34
        return (-reach + 2 * reach * smooth(k), -lift * math.sin(math.pi * k))
    k = (phase - 0.34) / 0.66
    return (reach - 2 * reach * k, 0.0)


def _jaw(f: Frame, hinge, ang: float, span: float, thick: float):
    """One jaw: a wedge off the hinge, its gum lining the side that faces the
    gap, and teeth standing out of that line into it."""
    d = (math.cos(ang), math.sin(ang))
    inner = (-math.sin(ang), math.cos(ang))  # toward the other jaw
    tip = (hinge[0] + d[0] * span, hinge[1] + d[1] * span)
    f.draw(
        poly(
            [
                (hinge[0] - inner[0] * thick, hinge[1] - inner[1] * thick),
                (tip[0] - inner[0] * 2.0, tip[1] - inner[1] * 2.0),
                tip,
                hinge,
            ],
            normal=(-0.2, -0.3, 1),
            bulge=0.6,
        ),
        SHADE,
        group="jaw",
    )
    f.draw(
        capsule(hinge, tip, 2.4, 1.0),
        BLOOD,
        group="jaw",
        lines=False,
        light_bias=-0.15,
    )
    for k in range(5):
        at = 0.16 + k * 0.18
        root = (hinge[0] + (tip[0] - hinge[0]) * at, hinge[1] + (tip[1] - hinge[1]) * at)
        long = 4.2 - k * 0.55
        wide = 1.9 - k * 0.2
        f.draw(
            poly(
                [
                    (root[0] - d[0] * wide, root[1] - d[1] * wide),
                    (root[0] + d[0] * wide, root[1] + d[1] * wide),
                    (root[0] + inner[0] * long, root[1] + inner[1] * long),
                ],
                normal=(-0.3, -0.4, 1),
            ),
            BONE,
            group="teeth",
            light_bias=-0.12,
        )


def draw(p: Pose) -> Frame:
    f = Frame(rim_color=RIM, rim_strength=RIM_STRENGTH, outline=OUTLINE)
    dy = p.crouch - p.base
    # The body's two ends: the haunch stays put and the shoulder is what
    # moves, so a crouch gathers the animal backwards over its hind legs.
    haunch = (p.mid - 11 - p.stretch * 0.35, 94 + dy + p.roll * 7)
    chest = (p.mid + 7 + p.stretch * 0.65, 93.5 + dy - p.lean + p.roll * 9)

    def leg(hip_x, hip_y, paw_x, near, off):
        mat = HIDE if near else SHADE_DEEP
        hip = (hip_x + (p.stretch * (0.6 if hip_x > p.mid else -0.3)), hip_y + dy)
        paw = (paw_x + off[0] + p.stretch * (0.8 if hip_x > p.mid else -0.4), FLOOR - p.base + off[1])
        knee = ((hip[0] + paw[0]) / 2 - 2.4, (hip[1] + paw[1]) / 2 + 0.6)
        f.draw(capsule(hip, knee, 2.8, 2.0), mat, group=f"leg{hip_x}{near}")
        f.draw(capsule(knee, paw, 1.9, 1.5), mat, group=f"leg{hip_x}{near}")
        f.draw(capsule(paw, (paw[0] + 2.6, paw[1]), 1.5, 1.2), mat, group=f"leg{hip_x}{near}")

    # --- the tail, behind everything ---------------------------------------
    curl = p.tail * 4.0
    drop = p.tail_drop
    f.draw(
        ribbon(
            [
                (haunch[0] - 4, haunch[1] + 2),
                (haunch[0] - 10, haunch[1] - 2 + drop * 0.4),
                (haunch[0] - 15, haunch[1] - 9 + drop),
                (haunch[0] - 15 + curl, haunch[1] - 15 + drop * 1.5),
                (haunch[0] - 11 + curl * 1.7, haunch[1] - 18 + drop * 1.8),
            ],
            [3.6, 3.0, 2.4, 1.8, 1.2],
        ),
        SHADE_THIN,
        group="tail",
    )

    for (hip_x, hip_y, paw_x, near), off in zip(LEGS, p.paws):
        if not near:
            leg(hip_x, hip_y, paw_x, near, off)

    # --- the body: haunch, the dip of the back, shoulder --------------------
    f.draw(ellipse(haunch, 8.6, 7.6, rot=-0.18 + p.roll * 0.5), HIDE, group="body")
    f.draw(
        poly(
            [
                (haunch[0] - 2, haunch[1] - 6.6),
                (chest[0] - 6, chest[1] - 7.0),
                (chest[0] + 2, chest[1] - 6.4),
                (chest[0] + 3, chest[1] + 5.4),
                (haunch[0] - 1, haunch[1] + 5.6),
            ],
            normal=(-0.1, -0.5, 1),
            bulge=0.7,
        ),
        HIDE,
        group="body",
    )
    f.draw(ellipse(chest, 7.0, 6.2, rot=0.12 + p.roll * 0.4), HIDE, group="body")

    for (hip_x, hip_y, paw_x, near), off in zip(LEGS, p.paws):
        if near:
            leg(hip_x, hip_y, paw_x, near, off)

    # --- neck, head, ears, and the mouth ------------------------------------
    head = (chest[0] + 8.5 + p.head[0], chest[1] - 4.5 + p.head[1])
    f.draw(capsule((chest[0] + 1, chest[1] - 1), head, 5.2, 4.2), HIDE, group="head")
    skull = ellipse(head, 4.8, 4.2)
    f.draw(skull, HIDE, group="head")
    for dx, lean in ((-2.6, -1.8), (2.0, 1.4)):
        tip = (head[0] + dx + lean * (1 - p.ears) + p.ears * -5.0, head[1] - 7.6 + p.ears * 5.0)
        f.draw(
            poly(
                [(head[0] + dx - 1.9, head[1] - 2.8), (head[0] + dx + 1.9, head[1] - 2.8), tip],
                normal=(-0.3, -0.4, 1),
            ),
            SHADE,
            group="head",
        )
    if p.jaw > 0.02:
        # The mouth: it hinges behind the skull and opens far past anything
        # a head that size could hold, which is the pack's one flourish and
        # the reason a 34 px animal frightens anybody.
        gape = p.jaw * 1.4
        hinge = (head[0] - 1.0, head[1] + 1.0)
        for ang, span, thick in ((-gape, 21.0, 8.0), (gape * 0.78, 16.0, 7.0)):
            _jaw(f, hinge, ang, span, thick)
        f.draw(skull, HIDE, group="head")
    f.draw(
        capsule((head[0] + 2.0, head[1] + 1.2), (head[0] + 3.8, head[1] + 1.6), 2.6, 1.9),
        SHADE,
        group="head",
    )
    if p.eye > 0.02:
        f.draw(
            capsule((head[0] + 1.2, head[1] - 1.0), (head[0] + 1.2 + p.eye, head[1] - 1.0), 0.8),
            EYE,
            group="eye",
            lines=False,
        )
    return f


def pose_at(clip: str, i: int) -> Pose:
    frames = CLIPS[clip][0]
    t = i / frames
    if clip == "idle":
        breath = wave(t, 1)
        return Pose(
            crouch=breath * 0.9,
            lean=breath * 0.6,
            head=(0.0, breath * 0.4),
            tail=wave(t, 1, phase=0.22),
            eye=0.5 + 0.5 * math.cos(math.tau * t * 2),
        )
    if clip == "walk":
        # A cat's own order: near fore, far hind, far fore, near hind, each a
        # quarter of the cycle apart, so a diagonal pair is never down alone.
        paws = tuple(
            _paw_cycle(t + off, 3.4, 3.0) for off in (0.25, 0.75, 0.5, 0.0)
        )
        return Pose(
            crouch=wave(t, 2) * 0.8,
            lean=0.6 + wave(t, 2, phase=0.25) * 0.8,
            head=(0.6, wave(t, 2, phase=0.5) * 0.5),
            tail=0.4 + wave(t, 1) * 0.5,
            paws=paws,
            eye=1.0,
        )
    if clip == "attack":
        strike = STRIKE_FRAMES["attack"]
        if i < strike:
            # Gathered back over the hind legs with the mouth thrown wide:
            # the game holds this over `windup_s`, and it is what the player
            # rolls through.
            k = smooth(i / (strike - 1))
            return Pose(
                crouch=2.6 * k,
                lean=-1.6 * k,
                head=(-2.8 * k, -0.8 * k),
                jaw=min(1.0, k * 1.5),
                ears=k,
                tail=-0.8 * k,
                eye=1.0 + k,
                paws=((0, 0), (-2.4 * k, 0), (0, 0), (-2.0 * k, 0)),
            )
        if i == strike:
            # The snap: the jaws shut and the head goes through where they
            # were. This is the frame the blow lands on.
            return Pose(
                crouch=-0.8,
                lean=2.4,
                stretch=2.0,
                head=(6.4, 0.4),
                jaw=0.06,
                ears=1.0,
                tail=-0.4,
                eye=2.0,
                paws=((2.4, 0), (2.0, 0), (2.4, 0), (2.0, 0)),
            )
        k = (i - strike) / (frames - 1 - strike)
        return Pose(
            crouch=-0.8 + 0.8 * k,
            lean=2.4 - 2.4 * k,
            stretch=2.0 * (1 - k),
            head=(6.4 - 6.4 * k, 0.4 - 0.4 * k),
            jaw=0.3 * math.sin(math.pi * k),
            ears=max(0.0, 1.0 - k * 1.5),
            tail=-0.4 + 0.4 * k,
            eye=2.0 - k,
            paws=((2.4 * (1 - k), 0),) * 4,
        )
    if clip == "pounce":
        # All of it is the coil, and the last frame is the lowest it ever
        # gets: that drop is the whole tell.
        k = smooth(i / (frames - 1))
        return Pose(
            crouch=5.0 * k,
            lean=-2.6 * k,
            head=(-3.2 * k, 1.6 * k),
            jaw=0.45 * k,
            ears=k,
            tail=-1.0 * k,
            eye=1.0 + k,
            paws=((0, 0), (-3.4 * k, 0), (0, 0), (-2.8 * k, 0)),
        )
    if clip == "jump":
        # Off the floor and drawn out flat, the legs trailing and the mouth
        # open for what it lands on. It holds its last frame in the air.
        k = smooth(i / (frames - 1))
        return Pose(
            base=4.0 + 4.0 * k,
            crouch=-1.6 * k,
            stretch=4.0 + 4.0 * k,
            lean=2.8 * k,
            head=(3.4 * k, -1.2 * k),
            jaw=min(1.0, 0.45 + k * 0.8),
            ears=1.0,
            tail=0.9 * k,
            eye=2.0,
            paws=tuple((-4.0 * k if n % 2 == 0 else 4.0 * k, -2.4 * k) for n in range(4)),
        )
    if clip == "fall":
        # Coming down: the front legs reach for the floor and the tail flags.
        k = i / frames
        return Pose(
            base=6.0,
            stretch=5.0,
            lean=-1.0 + wave(k, 1) * 0.8,
            head=(2.0, 1.6),
            jaw=0.85,
            ears=1.0,
            tail=0.5 + wave(k, 1, phase=0.3) * 0.5,
            eye=2.0,
            paws=((-3.0, 1.0), (4.6, 1.6), (-2.4, 1.4), (5.0, 1.0)),
        )
    if clip == "hurt":
        k = i / (frames - 1)
        return Pose(
            mid=MID - 3.0 * (1 - k),
            crouch=3.0 * (1 - k),
            lean=-2.4 * (1 - k),
            head=(-3.4 * (1 - k), 1.6 * (1 - k)),
            ears=1.0 - 0.4 * k,
            tail=-1.0 + 0.4 * k,
            eye=2.0 - k,
        )
    # Dead: knocked off its feet and laid over onto its side, the legs
    # folding under it and the tail last to fall.
    k = i / (frames - 1)
    fall = smooth(min(1.0, k * 1.3))
    return Pose(
        mid=MID - 4.0 * fall,
        crouch=5.6 * fall,
        lean=-1.0 * fall,
        roll=fall,
        head=(-2.0 * fall, 3.4 * fall),
        ears=1.0,
        tail=-0.6,
        tail_drop=13.0 * smooth(min(1.0, k * 1.05)),
        eye=max(0.0, 1.2 - k * 3.4),
        paws=tuple((-4.0 * fall, 2.0 * fall) for _ in range(4)),
    )


FRAMES, FPS = CLIPS["idle"][0], CLIPS["idle"][1]


def frame(t: float) -> Frame:
    return draw(pose_at("idle", round(t * FRAMES) % FRAMES))
