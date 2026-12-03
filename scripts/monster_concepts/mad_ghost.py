"""The mad ghost: a tall rag of a thing with one standing eye.

The pack draws it as a cone, widest at the floor, tapering to a point, its
hem cut into a fringe. That reads from across a room, so it is kept whole.
What is new is that the cone is cloth: a hood pulled to a point over a head
that is not there, a slot cut where the face would be, folds falling from
the shoulders, and a hem of strips of their own lengths.

The strips are rooted well up inside the body and drawn as part of it, so
there is no line across the thing where the cloth stops being a cone and
starts being a fringe — the cone simply comes apart as it falls. And it does
not stand: it hangs a few pixels clear of the floor, which in the game is
`bottom_padding_px`.

Its moves are `CLIPS`. It has no legs, so the walk is the idle leaning into
a drift with the hem streaming behind. The attack is the three beats the
pack gives it, and they are what the fight is about: the claws come out, the
arm comes down, and putting them away again is the opening.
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
    SHADE_DEEP_THIN,
    SHADE_THIN,
    VOID,
)
from rig import Frame, capsule, poly, ribbon, smooth, wave

TITLE = "the mad ghost"
HEIGHT_H = 1.05
CELL = 128

# clip -> (frames, fps, loops). A looping clip's last authored frame is the
# first one again and the export drops it; a one-shot holds its last.
CLIPS = {
    "idle": (24, 12.0, True),
    "walk": (16, 14.0, True),
    "attack": (20, 24.0, False),
    "hurt": (3, 24.0, False),
    "dead": (18, 20.0, False),
}
# The frame of `attack` the slash lands on: everything before it is spread
# over the attack's `windup_s`, so the claws are always fully out as it hits.
STRIKE = 7

MID = 64.0  # the body's axis, on the middle of the cell
TOP = 52.0  # the point of the hood, at rest
HEM = 105.0  # where the cloth starts coming apart
FLOOR = 127.0
HOVER = 6.0  # how far clear of the floor the lowest thread hangs
ROOT = 18.0  # how far up inside the body the middle strips are rooted
HALF = 19.0  # the cloth's half-width at the hem
# Each strip of the hem: how far off the middle it hangs, how far below the
# hem it reaches, how wide it is where it leaves the body, and whether it
# hangs behind. They are cut wide enough at the root to overlap into solid
# cloth and only come apart as they taper, so the cone splits rather than
# stops.
HEM_STRIPS = (
    (-13.0, 9, 5.0, True),
    (-9.5, 18, 5.4, False),
    (-6.5, 11, 4.8, True),
    (-3.5, 20, 5.4, False),
    (-0.5, 13, 5.0, False),
    (2.5, 8, 4.6, True),
    (5.5, 17, 5.2, False),
    (8.5, 11, 4.8, False),
    (12.0, 19, 5.2, True),
)
# The hem hangs away from the light, so it is biased a touch down its ramp —
# but only a touch: any more and the row the strips root on reads as a line
# drawn across the cloth, which is the one thing the fringe must not do.
HEM_BIAS = -0.07


# The square of the idle's first frame the off-screen marker shows: the
# hood, which is all the face it has.
HEAD_PX = (51, 76, 30)


@dataclass
class Pose:
    mid: float = MID  # the body's axis
    lift: float = 0.0  # how far above its rest height it hangs
    lean: float = 0.0  # the hood carried ahead of the hem, in px
    swing: float = 0.0  # the hem trailing, in px
    squash: float = 1.0  # the cloth losing its height as it dies
    spread: float = 0.0  # the hem spilling outward, in px at the tips
    eye: float = 1.0  # 0 out, 1 open; past 1 it flares
    claw: float = 0.0  # 0 the arm inside the cloth, 1 fully out
    claw_angle: float = -1.1  # where the hand is, radians from the shoulder
    reach: float = 0.0  # how far past the cloth the arm swings, in px


def _outline(p: Pose, top: float, hem: float):
    """The cone, point by point. Every x leans with the height above the hem,
    so tipping the hood forward carries the whole cloth with it instead of
    shearing the hem off its own fringe."""
    pts = []
    for dx, dy in (
        (1, 0.0),
        (7, 0.26),
        (13, 0.53),
        (18, 0.93),
        (19, 1.0),
        (-19, 1.0),
        (-18, 0.93),
        (-14, 0.53),
        (-8, 0.26),
    ):
        y = top + (hem - top) * dy
        pts.append((p.mid + dx + p.lean * (1.0 - dy), y))
    return pts


def draw(p: Pose) -> Frame:
    f = Frame(rim_color=RIM, rim_strength=RIM_STRENGTH, outline=OUTLINE)
    hem = HEM - p.lift
    top = hem - (HEM - TOP) * p.squash
    lowest = FLOOR - HOVER - p.lift

    def strip(dx, length, width, mat, group):
        """One strip of the hem. How far up it roots follows the cone's own
        taper — an outer strip rooted as deep as a middle one would stand out
        past the cloth and the thing would read as a mushroom."""
        depth = ROOT * (1.0 - (abs(dx) / HALF) ** 2) * p.squash
        a = (p.mid + dx, hem - depth)
        tip_x = p.mid + dx * (1.45 + p.spread * 0.06) + p.swing
        b = (tip_x, min(lowest, hem + length * p.squash))
        f.draw(capsule(a, b, width, 0.9), mat, group=group, light_bias=HEM_BIAS)

    for dx, length, width, behind in HEM_STRIPS:
        if behind:
            strip(dx, length, width, SHADE_DEEP_THIN, "far_hem")

    # --- the cloth ----------------------------------------------------------
    body = poly(_outline(p, top, hem), normal=(-0.18, -0.3, 1), bulge=0.62)
    f.draw(body, SHADE, group="body")
    for dx, slant in ((-10, -3), (-4, -1), (9, 3)):
        f.draw(
            capsule(
                (p.mid + dx + p.lean * 0.4, top + (hem - top) * 0.55),
                (p.mid + dx + slant, hem + 1),
                1.4,
                2.6,
            ),
            SHADE_DEEP,
            group="body",
            clip=body.mask,
        )

    # --- the hem in front, drawn as part of the body ------------------------
    # Its own group would have the renderer line every strip against the
    # cone, which is exactly the seam across the middle this is meant to be
    # rid of: the cloth is one piece, so it is drawn as one.
    for dx, length, width, behind in HEM_STRIPS:
        if not behind:
            strip(dx, length, width, SHADE_THIN, "body")

    # --- the arm: out of the cloth, so it is drawn over it ------------------
    if p.claw > 0.02:
        shoulder = (p.mid + 13, top + (hem - top) * 0.40)
        span = (20.0 + p.reach) * p.claw
        wrist = (
            shoulder[0] + math.cos(p.claw_angle) * span,
            shoulder[1] + math.sin(p.claw_angle) * span,
        )
        elbow = (
            (shoulder[0] + wrist[0]) / 2 + math.sin(p.claw_angle) * 4,
            (shoulder[1] + wrist[1]) / 2 - math.cos(p.claw_angle) * 4,
        )
        f.draw(ribbon([shoulder, elbow, wrist], [10.0, 6.6, 4.0]), SHADE, group="arm")
        # three claws off the wrist, the only pale thing it owns
        for k in range(3):
            ang = p.claw_angle + (k - 1) * 0.30
            reach = 10.0 + (k % 2) * 2.0
            f.draw(
                capsule(
                    wrist,
                    (wrist[0] + math.cos(ang) * reach, wrist[1] + math.sin(ang) * reach),
                    2.0,
                    0.6,
                ),
                BONE,
                group="claws",
                light_bias=-0.2,
            )

    # --- the slot where a face would be, and the one eye standing in it ----
    eye_y = top + (hem - top) * 0.42
    eye_x = p.mid + 2 + p.lean * 0.6
    slot = capsule((eye_x, eye_y - 9 * p.squash), (eye_x, eye_y + 8 * p.squash), 2.6)
    f.draw(slot, VOID, group="body", clip=body.mask, lines=False)
    if p.eye > 0.02:
        half = 6.0 * min(p.eye, 1.0) * p.squash
        f.draw(
            capsule((eye_x, eye_y - half), (eye_x, eye_y + half), 0.9 + 0.5 * p.eye),
            EYE,
            group="eye",
            clip=slot.mask if p.eye <= 1.0 else None,
            lines=False,
        )
    return f


def pose_at(clip: str, i: int) -> Pose:
    """The pose of frame `i` of `clip`."""
    frames = CLIPS[clip][0]
    t = i / frames
    if clip == "idle":
        drag = wave(t, 1, phase=0.2)
        return Pose(
            mid=MID + wave(t, 1) * 2.4,
            lift=(1 + drag) * 1.4,
            lean=wave(t, 1) * 1.6,
            swing=drag * 3.6,
            eye=0.78 + 0.22 * math.cos(math.tau * t * 2),
        )
    if clip == "walk":
        # No legs: it leans into the drift and the cloth streams behind it,
        # which is the only thing that says it is moving at all.
        drag = wave(t, 1, phase=0.3)
        return Pose(
            mid=MID + wave(t, 2) * 1.0,
            lift=3.0 + (1 + drag) * 2.6,
            lean=6.5 + drag * 2.4,
            swing=-9.5 + drag * 3.4,
            spread=-1.2 + drag * 0.8,
            eye=0.95,
        )
    if clip == "attack":
        if i <= STRIKE:
            # Everything up to the strike is the telegraph, and the game
            # spreads it evenly over `windup_s` — so the beats are made by
            # how far the pose moves between frames, not by their count. The
            # claws come out and the arm goes up and back over five of them,
            # hold on the sixth, and the last two are the sweep: the blow
            # lands on STRIKE, with the hand at the bottom of it.
            if i <= STRIKE - 2:
                k = smooth(i / (STRIKE - 2))
                return Pose(
                    lift=1.6 + k * 3.4,
                    lean=-4.0 * k,
                    swing=2.6 * k,
                    eye=0.9 + 0.6 * k,
                    claw=min(1.0, k * 1.8),
                    claw_angle=-0.9 - k * 1.0,
                    reach=4.0 * k,
                )
            k = (i - (STRIKE - 2)) / 2
            return Pose(
                lift=5.0 - k * 3.0,
                lean=-4.0 + k * 9.0,
                swing=2.6 - k * 8.0,
                eye=1.5,
                claw=1.0,
                claw_angle=-1.9 + k * 2.8,
                reach=4.0 + k * 7.0,
            )
        # The arm carries past the blow, then the claws go away: that last
        # beat is the opening, and it plays at the sheet's own pace.
        k = (i - STRIKE) / (frames - 1 - STRIKE)
        carry = smooth(min(1.0, k * 3.0))
        putting_away = max(0.0, (k - 0.4) / 0.6)
        return Pose(
            lift=2.0 + putting_away * 2.0,
            lean=5.0 - putting_away * 7.0,
            swing=-5.4 + putting_away * 7.0,
            eye=1.5 - putting_away * 0.7,
            claw=max(0.0, 1.0 - putting_away * 1.15),
            claw_angle=0.9 + carry * 0.5 - putting_away * 0.9,
            reach=11.0 - putting_away * 9.0,
        )
    if clip == "hurt":
        k = i / (frames - 1)
        return Pose(
            mid=MID - 2.5 * (1 - k),
            lift=3.0,
            lean=-4.0 * (1 - k),
            swing=5.0 * (1 - k),
            eye=1.6 - 0.5 * k,
        )
    # Dead: the eye goes out first, then the cloth loses its height and
    # settles on the floor it never stood on, the hem spilling as it lands.
    k = i / (frames - 1)
    fall = smooth(min(1.0, k * 1.35))
    return Pose(
        mid=MID - 2.0 * fall,
        lift=6.0 * (1 - fall) - 6.0 * fall,
        lean=-2.0 + 5.0 * fall,
        swing=6.0 * fall,
        squash=1.0 - 0.72 * fall,
        spread=9.0 * fall,
        eye=max(0.0, 1.3 - k * 4.0),
    )


# What the lineup preview shows.
FRAMES, FPS = CLIPS["idle"][0], CLIPS["idle"][1]


def frame(t: float) -> Frame:
    return draw(pose_at("idle", round(t * FRAMES) % FRAMES))
