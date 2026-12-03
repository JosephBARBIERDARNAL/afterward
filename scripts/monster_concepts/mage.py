"""The mage: a robe with nothing in it, and one eye near the top.

The pack draws it as a chess pawn — a knob of a head, a pinch of a collar, a
skirt flaring to the floor — and that profile is the whole of why it reads
at a distance as the thing to kill first. It is kept exactly. What is new is
that the robe is cloth: a cowl over the head, folds running to the hem, and
two sleeves that come out from under the collar and meet in front at the
waist, so the arms belong to the body rather than hang off it. Both hands
are there, one over the other, and only their claw tips leave the cloth.

It has no feet, so the walk is a glide and the only thing that says it is
moving is the robe. Both its attacks — the pillar it calls up under the
player and the wisp it lets go from further off — are the same cast: the
hands come out of the sleeves and are thrown forward, and the game lays its
own `vfx_dark_pillar` or `vfx_dark_wisp` over what they point at.
"""

from __future__ import annotations

import math
from dataclasses import dataclass

from palette import (
    BONE,
    EYE,
    OUTLINE,
    RIM,
    RIM_STRENGTH,
    SHADE,
    SHADE_DEEP,
    SHADE_THIN,
    VOID,
)
from rig import Frame, capsule, ellipse, poly, ribbon, smooth, wave

TITLE = "the mage"
HEIGHT_H = 0.9
CELL = 112

CLIPS = {
    "idle": (24, 10.0, True),
    "walk": (16, 12.0, True),
    "attack": (14, 24.0, False),
    "hurt": (3, 24.0, False),
    "dead": (18, 20.0, False),
}
# The frame the cast goes out on: both attacks name it, so the hands are
# always thrown as the pillar arms or the wisp leaves.
STRIKE = 5

MID = 56.0
TOP = 50.0  # the crown of the hood, at rest
HEM = 110.5
FLOOR = HEM  # it has no feet, but the hem is where the floor is


# The square of the idle's first frame the off-screen marker shows.
HEAD_PX = (42, 42, 30)


@dataclass
class Pose:
    mid: float = MID
    lift: float = 0.0  # how far above its rest height it hangs
    lean: float = 0.0  # the hood carried ahead of the hem, in px
    sway: float = 0.0  # the hem trailing, in px
    fold: float = 0.0  # 0 standing, 1 the robe emptied onto the floor
    cast: float = 0.0  # 0 the hands folded away, 1 thrown out
    aim: float = 0.0  # where the hands point, radians from the shoulders
    eye: float = 1.0
    spread: float = 0.0  # the hem flaring, in px


def draw(p: Pose) -> Frame:
    f = Frame(rim_color=RIM, rim_strength=RIM_STRENGTH, outline=OUTLINE)
    hem = HEM
    fall = p.fold
    head_y = TOP + 9 - p.lift + fall * 33
    half = 21.0 + p.spread + fall * 9
    waist = head_y + 28 * (1 - fall * 0.55)

    # --- the robe: a cone off the collar, the hem never leaving the floor ---
    robe = poly(
        [
            (p.mid - 11 + p.lean, head_y + 12),
            (p.mid + 11 + p.lean, head_y + 12),
            (p.mid + 15 + p.lean * 0.6, waist),
            (p.mid + half + p.sway, hem - 2),
            (p.mid + half + 1 + p.sway, hem),
            (p.mid - half - 1 + p.sway, hem),
            (p.mid - half + p.sway, hem - 2),
            (p.mid - 14 + p.lean * 0.6, waist),
        ],
        normal=(-0.2, -0.3, 1),
        bulge=0.66,
    )
    f.draw(robe, SHADE, group="robe")
    # The folds are the same cloth a shade down its own ramp, never a darker
    # one: three of them read as a robe, four of SHADE_DEEP read as corduroy.
    for dx, slant in ((-10, -5), (-1, -1), (10, 5)):
        f.draw(
            capsule(
                (p.mid + dx + p.lean * 0.5, head_y + 21),
                (p.mid + dx + slant + p.sway, hem + 1),
                1.0,
                2.0,
            ),
            SHADE,
            group="robe",
            clip=robe.mask,
            light_bias=-0.34,
        )

    # --- the sleeves, out from under the collar -----------------------------
    shoulder_y = head_y + 14
    rest = (p.mid + 6 + p.lean, head_y + 33)
    for near, side, mat in ((False, -8.0, SHADE_DEEP), (True, 9.0, SHADE)):
        base = (p.mid + side + p.lean, shoulder_y)
        if p.cast < 0.02:
            hand = (rest[0] + (2 if near else -5), rest[1] + (0 if near else 1))
        else:
            ang = p.aim + (0.26 if near else -0.26)
            span = 18.0 + 11.0 * p.cast
            hand = (
                base[0] + math.cos(ang) * span * p.cast + (1 - p.cast) * (rest[0] - base[0]),
                base[1] + math.sin(ang) * span * p.cast + (1 - p.cast) * (rest[1] - base[1]),
            )
        elbow = ((base[0] + hand[0]) / 2 + (2 if near else -3), (base[1] + hand[1]) / 2 + 3)
        f.draw(
            ribbon([base, elbow, hand], [8.4 if near else 8.0, 6.8, 4.6]),
            mat,
            group="arm" if near else "far_arm",
        )
        f.draw(ellipse(hand, 3.4, 2.8), mat, group="hand" if near else "far_hand")
        # the claws: folded away they are two tips, thrown out they are five
        claws = 5 if p.cast > 0.4 else 2
        for k in range(claws):
            ang = (p.aim if p.cast > 0.02 else 0.4) + (k - (claws - 1) / 2) * 0.42
            reach = 4.0 + 3.0 * p.cast
            f.draw(
                capsule(
                    hand,
                    (hand[0] + math.cos(ang) * reach, hand[1] + math.sin(ang) * reach),
                    0.9,
                    0.6,
                ),
                BONE,
                group="hand" if near else "far_hand",
                light_bias=-0.5 + 0.3 * p.cast,
            )

    # --- the collar the sleeves come out from under, and the cowl -----------
    f.draw(
        capsule(
            (p.mid - 10 + p.lean, head_y + 11),
            (p.mid + 10 + p.lean, head_y + 11),
            6.4,
            6.0,
        ),
        SHADE,
        group="collar",
    )
    f.draw(
        poly(
            [
                (p.mid - 12 + p.lean, head_y + 11),
                (p.mid + 12 + p.lean, head_y + 11),
                (p.mid + 11 + p.lean, head_y + 17),
                (p.mid - 11 + p.lean, head_y + 17),
            ],
            normal=(-0.2, -0.5, 1),
            bulge=0.8,
        ),
        SHADE,
        group="collar",
    )
    hood = ellipse((p.mid + 1 + p.lean, head_y), 8.2, 8.6 * (1 - fall * 0.35))
    f.draw(hood, SHADE, group="hood")
    f.draw(
        poly(
            [
                (p.mid - 1 + p.lean * 1.4, head_y - 11 + fall * 5),
                (p.mid + 5 + p.lean, head_y - 2),
                (p.mid - 6 + p.lean, head_y + 1),
            ],
            normal=(-0.4, -0.3, 1),
        ),
        SHADE_THIN,
        group="hood",
    )
    # the dark the face is cut out of, and the eye standing in it
    f.draw(
        ellipse((p.mid + 4 + p.lean, head_y + 1), 4.0, 4.6),
        VOID,
        group="hood",
        clip=hood.mask,
        lines=False,
    )
    if p.eye > 0.02:
        tall = 1.4 * min(p.eye, 1.6)
        f.draw(
            capsule(
                (p.mid + 5 + p.lean, head_y - tall),
                (p.mid + 5 + p.lean, head_y + tall),
                0.9 + 0.4 * min(p.eye, 1.6),
            ),
            EYE,
            group="eye",
            lines=False,
        )
    return f


def pose_at(clip: str, i: int) -> Pose:
    frames = CLIPS[clip][0]
    t = i / frames
    if clip == "idle":
        drift = wave(t, 1, phase=0.25)
        return Pose(
            mid=MID + drift * 1.2,
            lift=(1 + wave(t, 1)) * 1.1,
            lean=drift * 1.0,
            sway=drift * 1.6,
            eye=0.7 + 0.3 * math.cos(math.tau * t * 2),
        )
    if clip == "walk":
        # It never walks: it glides, and only the robe says so.
        drift = wave(t, 1, phase=0.3)
        return Pose(
            mid=MID + wave(t, 2) * 0.8,
            lift=1.6 + (1 + drift) * 1.6,
            lean=3.2 + drift * 1.2,
            sway=-4.4 + drift * 2.4,
            spread=-1.0 + drift * 1.2,
            eye=0.95,
        )
    if clip == "attack":
        if i < STRIKE:
            # The hands come out of the sleeves and go up: the game holds
            # this over `windup_s`, and it is the warning to stop standing
            # still, which is the only thing this one punishes.
            k = smooth(i / (STRIKE - 1))
            return Pose(
                lift=1.4 + k * 3.4,
                lean=-2.4 * k,
                sway=2.0 * k,
                cast=min(1.0, k * 1.25),
                aim=-1.5 + k * 0.5,
                eye=0.9 + 0.8 * k,
                spread=1.4 * k,
            )
        if i == STRIKE:
            # Thrown forward. The pillar arms or the wisp leaves here.
            return Pose(
                lift=3.0,
                lean=4.0,
                sway=-4.0,
                cast=1.0,
                aim=0.26,
                eye=1.9,
                spread=2.6,
            )
        # The arms come back and the robe settles: the opening.
        k = (i - STRIKE) / (frames - 1 - STRIKE)
        return Pose(
            lift=3.0 - 1.6 * k,
            lean=4.0 - 5.0 * k,
            sway=-4.0 + 5.0 * k,
            cast=max(0.0, 1.0 - k * 1.3),
            aim=0.26 + k * 0.3,
            eye=1.9 - 1.0 * k,
            spread=2.6 * (1 - k),
        )
    if clip == "hurt":
        k = i / (frames - 1)
        return Pose(
            mid=MID - 2.6 * (1 - k),
            lift=2.6,
            lean=-4.4 * (1 - k),
            sway=4.6 * (1 - k),
            eye=1.8 - 0.6 * k,
        )
    # Dead: there was never anything in it. The eye goes out, the hood drops
    # into the collar and the robe comes down on itself in a heap.
    k = i / (frames - 1)
    fall = smooth(min(1.0, k * 1.25))
    return Pose(
        mid=MID - 1.6 * fall,
        lift=-2.0 * fall,
        lean=-2.0 + 4.0 * fall,
        sway=3.0 * fall,
        fold=fall,
        spread=4.0 * fall,
        eye=max(0.0, 1.2 - k * 4.0),
    )


FRAMES, FPS = CLIPS["idle"][0], CLIPS["idle"][1]


def frame(t: float) -> Frame:
    return draw(pose_at("idle", round(t * FRAMES) % FRAMES))
