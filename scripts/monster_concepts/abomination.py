"""The abomination: a mass of a body under a crown of tendrils, all eyes.

The pack draws it as a black sun — a lumpy core, a corona of short spikes,
and a scatter of red pinpricks across its face — and then throws three of
those spikes out to three H to hit with. Nothing about that is worth losing:
the crown is what says the reach is the danger before it has reached, the
scatter of eyes is the only cluster of red in the game, and the lash is the
one attack in the chapter that comes from further away than it looks like it
can. So the shape stands, and what changes is that the core is a body with
weight on four legs, and the spikes are tendrils with a root, a bend and a
tip, each turning at its own pace.

It is drawn on a cell wide enough for that lash with the body still on the
middle of it, so it turns around on the spot: that is why the cell is three
times as wide as the animal.
"""

from __future__ import annotations

import math
from dataclasses import dataclass, field

from palette import (
    EYE,
    EYE_DIM,
    EYE_HOT,
    HIDE,
    OUTLINE,
    RIM,
    RIM_STRENGTH,
    SHADE,
    SHADE_DEEP,
    SHADE_DEEP_THIN,
    SHADE_THIN,
)
from rig import Frame, capsule, dots, poly, ribbon, smooth, wave

TITLE = "the abomination"
HEIGHT_H = 1.4
# Wide enough for the lash, with the body still standing on the middle: the
# strike reaches 2.3 H ahead of the core, which is 157 px at the hero's grid.
CELL = 352

CLIPS = {
    "idle": (24, 8.0, True),
    "walk": (16, 9.0, True),
    "attack": (20, 20.0, False),
    "hurt": (3, 24.0, False),
    "dead": (18, 18.0, False),
}
# The frame the lash lands on: everything before it is the gather, which the
# game spreads over `windup_s`.
STRIKE = 7

MID = 176.0
CORE_Y = 108.0
FLOOR = 158.5
LASH_REACH = 157.0  # 2.3 H ahead of the core, where the hitbox ends

# The mass is an ellipse with a few swellings worked into its edge: each is
# an angle it sits at, how far out it pushes and how wide a stretch of the
# edge it carries. Lumps belong in the outline and nowhere else — an ellipse
# laid over another draws its own rim straight across the body, and the eye
# reads that as a circle rather than as a swelling.
MASS_RX, MASS_RY = 26.0, 24.0
MASS_LUMPS = ((0.55, 2.6, 0.8), (2.05, -2.2, 0.7), (3.40, 2.2, 0.9), (4.85, -1.8, 0.7))
MASS_POINTS = 30
# Each tendril of the crown: the angle it leaves the mass at (0 is to the
# right, counter-clockwise), how long it is, how thick at the root, how far
# it curls, and whether it is one of the back ones.
TENDRILS = (
    (0.10, 20, 3.4, -0.5, False),
    (0.42, 17, 3.0, -0.4, False),
    (0.72, 21, 3.4, -0.3, False),
    (1.02, 16, 2.8, 0.2, False),
    (1.32, 19, 3.2, 0.3, False),
    (1.64, 15, 2.6, 0.4, True),
    (1.96, 20, 3.2, 0.4, True),
    (2.28, 16, 2.8, 0.5, True),
    (2.58, 19, 3.0, 0.5, True),
    (2.90, 14, 2.4, 0.4, True),
    (3.46, 13, 2.4, 0.3, True),
    (5.62, 15, 2.6, -0.5, False),
    (5.95, 18, 3.0, -0.6, False),
)
# An eye is never a square of red: it is one pixel of core with a few dimmer
# ones falling off it, and no two fall the same way. These are the shapes
# the scatter draws from, as offsets from the core pixel — the first entry
# of each is what burns, the rest are what it bleeds into.
EYE_SHAPES = (
    (((0, 0),), ((1, 0), (0, 1), (-1, 0), (0, -1))),
    (((0, 0), (1, 0)), ((0, -1), (2, 0), (1, 1), (-1, 0))),
    (((0, 0),), ((1, 0), (0, 1), (1, 1))),
    (((0, 0), (0, 1)), ((-1, 0), (1, 1), (1, -1), (0, 2))),
    (((0, 0),), ((-1, 1), (1, 0))),
    (((0, 0), (1, 1)), ((1, 0), (0, 1), (2, 1), (-1, 0))),
)
# The eyes, as offsets from the core: a scatter, never a pattern, and denser
# toward the face it turns on the player. The third number picks the shape,
# the fourth whether it is one of the ones that burns.
EYES = (
    (-14, -12, 0, 1), (-7, -16, 2, 0), (0, -13, 1, 1), (7, -15, 4, 0), (14, -10, 3, 1),
    (-16, -4, 2, 0), (-9, -6, 5, 1), (-1, -4, 4, 0), (6, -6, 0, 1), (13, -3, 2, 0),
    (19, -6, 3, 1), (-13, 4, 1, 1), (-5, 2, 4, 0), (2, 5, 5, 1), (9, 3, 2, 0),
    (16, 5, 0, 1), (-8, 11, 4, 0), (1, 13, 3, 1), (10, 10, 2, 0),
)
# The four legs, as (where they leave the mass, the rest foot x, near).
LEGS = (
    (-9.0, -22.0, False),
    (13.0, 20.0, False),
    (-5.0, -16.0, True),
    (9.0, 26.0, True),
)


# The square of the idle's first frame the off-screen marker shows: the
# mass is the head, so it is the mass.
HEAD_PX = (148, 76, 56)


@dataclass
class Pose:
    mid: float = MID
    core: float = CORE_Y
    sink: float = 0.0  # the mass settling onto its legs, in px
    tilt: float = 0.0  # the whole body reared back (-) or thrown on (+)
    writhe: float = 0.0  # the clock the crown turns on
    coil: float = 0.0  # the forward tendrils drawn back over the body
    lash: float = 0.0  # and thrown out, 0..1
    sag: float = 0.0  # the crown going limp as it dies
    squash: float = 1.0  # the mass losing its height
    eyes: float = 1.0  # 0 all out, 1 open; past 1 they burn
    paws: tuple = field(default_factory=lambda: ((0.0, 0.0),) * 4)


def _mass_outline(cx, cy, squash):
    """The closed outline of the body, smooth enough that no segment of it
    reads as a straight edge at the size it is played."""
    pts = []
    for i in range(MASS_POINTS):
        ang = math.tau * i / MASS_POINTS
        swell = 0.0
        for at, far, width in MASS_LUMPS:
            d = (ang - at + math.pi) % math.tau - math.pi
            swell += far * math.exp(-((d / width) ** 2))
        pts.append(
            (
                cx + math.cos(ang) * (MASS_RX + swell) / squash**0.5,
                cy - math.sin(ang) * (MASS_RY + swell) * squash,
            )
        )
    return pts


def draw(p: Pose) -> Frame:
    f = Frame(rim_color=RIM, rim_strength=RIM_STRENGTH, outline=OUTLINE)
    cx, cy = p.mid + p.tilt, p.core + p.sink

    def tendril(angle, length, width, curl, mat, group):
        """One limb of the crown. A forward one is also what the thing hits
        with: `coil` gathers it up and back over the mass and `lash` throws
        it out along the floor, and how much of either it takes is how far
        forward it points to begin with. The lash converges — a fan of
        spokes reads as a sun, and this has to read as whips."""
        a = (angle + math.pi) % math.tau - math.pi  # -pi..pi, 0 dead ahead
        forward = max(0.0, math.cos(a)) ** 1.5
        a = a * (1 - p.coil * forward) + (2.1 + a * 0.3) * (p.coil * forward)
        a = a * (1 - p.lash * forward * 0.74)
        a -= p.sag * 0.9
        reach = length + (LASH_REACH - length) * p.lash * forward
        ax, ay = math.cos(a), -math.sin(a)
        px, py = -ay, ax
        swim = math.sin(math.tau * p.writhe + angle * 2.1)
        bend = curl + swim * 0.42 + p.coil * forward * 0.8 + p.sag * 1.4
        # A thrown tendril bows, and the ones beside it bow the other way.
        bow = p.lash * forward * 13.0 * (1 if swim >= 0 else -1)
        pts = [(cx + ax * 13, cy + ay * 13)]
        for r in (0.5, 0.78, 1.0):
            d = reach * r
            off = bend * min(length, reach * 0.4) * 0.5 * (r**2)
            off += bow * math.sin(math.pi * r)
            # Nothing of it goes under the floor it is standing on: a thrown
            # tendril skims the ground instead, which is also where the wave
            # it sends off runs.
            y = min(FLOOR - 2, cy + ay * (17 + d) + py * off)
            pts.append((cx + ax * (17 + d) + px * off, y))
        root = width * (1.0 + p.lash * forward * 0.6)
        f.draw(ribbon(pts, [root, root * 0.72, root * 0.44, 0.9]), mat, group=group)

    for angle, length, width, curl, back in TENDRILS:
        if back:
            tendril(angle, length, width, curl, SHADE_DEEP_THIN, "back_crown")

    def leg(at, foot_x, near, off):
        mat = SHADE if near else SHADE_DEEP
        hip = (cx + at, cy + 16 * p.squash)
        foot = (p.mid + foot_x + off[0], FLOOR - 2 + off[1])
        knee = ((hip[0] + foot[0]) / 2 + (-6 if foot_x < 0 else 6), (hip[1] + foot[1]) / 2 - 1)
        f.draw(capsule(hip, knee, 7.4, 5.8), mat, group=f"leg{foot_x}")
        f.draw(capsule(knee, foot, 5.6, 4.2), mat, group=f"leg{foot_x}")
        f.draw(capsule(foot, (foot[0] + 5.4, foot[1] + 1.0), 3.8, 2.8), mat, group=f"leg{foot_x}")

    for (at, foot_x, near), off in zip(LEGS, p.paws):
        if not near:
            leg(at, foot_x, near, off)

    f.draw(
        poly(_mass_outline(cx, cy, p.squash), normal=(-0.15, -0.3, 1), bulge=0.92),
        HIDE,
        group="mass",
        light_bias=-0.10,
    )

    for (at, foot_x, near), off in zip(LEGS, p.paws):
        if near:
            leg(at, foot_x, near, off)

    for angle, length, width, curl, back in TENDRILS:
        if not back:
            tendril(angle, length, width, curl, SHADE_THIN, "crown")

    # --- the eyes: a field of them, a few always shut ------------------------
    if p.eyes > 0.02:
        for k, (dx, dy, shape, bright) in enumerate(EYES):
            if math.sin(math.tau * (p.writhe * 2 + k * 0.137)) < -0.88:
                continue
            if p.eyes < 1.0 and (k % 7) / 7.0 > p.eyes:
                continue
            core, falloff = EYE_SHAPES[shape]
            x, y = cx + dx, cy + dy * p.squash
            f.draw(
                dots([(x + ox, y + oy) for ox, oy in falloff]),
                EYE_DIM,
                group="eyes",
                lines=False,
            )
            f.draw(
                dots([(x + ox, y + oy) for ox, oy in core]),
                EYE_HOT if (bright or p.eyes > 1.2) else EYE,
                group="eyes",
                lines=False,
            )
    return f


def pose_at(clip: str, i: int) -> Pose:
    frames = CLIPS[clip][0]
    t = i / frames
    if clip == "idle":
        return Pose(sink=(wave(t, 1) + 1) * 0.9, writhe=t, eyes=1.0)
    if clip == "walk":
        # It is the slowest thing in the chapter: the mass rolls over its
        # legs rather than steps, and the crown never catches up.
        paws = tuple(
            (
                -4.0 + 8.0 * smooth(((t + off) % 1.0) / 0.4)
                if ((t + off) % 1.0) < 0.4
                else 4.0 - 8.0 * (((t + off) % 1.0) - 0.4) / 0.6,
                -3.5 * math.sin(math.pi * ((t + off) % 1.0) / 0.4)
                if ((t + off) % 1.0) < 0.4
                else 0.0,
            )
            for off in (0.0, 0.5, 0.25, 0.75)
        )
        return Pose(
            mid=MID + wave(t, 2) * 1.2,
            sink=(wave(t, 2) + 1) * 1.1,
            tilt=wave(t, 1) * 1.4,
            writhe=t,
            paws=paws,
            eyes=1.0,
        )
    if clip == "attack":
        if i < STRIKE:
            # The crown gathers back over the mass and the body rears with
            # it. The game holds this over `windup_s`, and it is the longest
            # telegraph in the chapter because the reach is absurd.
            k = smooth(i / (STRIKE - 1))
            return Pose(
                sink=1.8 - 3.0 * k,
                tilt=-10.0 * k,
                writhe=t * 0.4,
                coil=k,
                eyes=1.0 + 0.5 * k,
            )
        if i == STRIKE:
            # Out, straight, and all the way: the blow lands here.
            return Pose(sink=3.6, tilt=9.0, writhe=t * 0.4, lash=1.0, eyes=1.6)
        # The tendrils fall and drag back in. This is a long opening, which
        # is the price of the reach.
        k = (i - STRIKE) / (frames - 1 - STRIKE)
        return Pose(
            sink=3.6 - 1.8 * k,
            tilt=9.0 - 11.0 * k,
            writhe=t * 0.4,
            coil=-0.25 * math.sin(math.pi * k),
            lash=max(0.0, 1.0 - k * 1.5),
            sag=0.5 * math.sin(math.pi * min(1.0, k * 1.3)),
            eyes=1.6 - 0.6 * k,
        )
    if clip == "hurt":
        k = i / (frames - 1)
        return Pose(
            mid=MID - 4.0 * (1 - k),
            sink=4.0 * (1 - k),
            tilt=-3.0 * (1 - k),
            writhe=t,
            sag=0.4 * (1 - k),
            eyes=1.6 - 0.4 * k,
        )
    # Dead: the crown goes limp and drops, the eyes go out a few at a time,
    # and the mass sags onto the legs it folds under itself.
    k = i / (frames - 1)
    fall = smooth(min(1.0, k * 1.2))
    return Pose(
        mid=MID - 3.0 * fall,
        core=CORE_Y + 16.0 * fall,
        sink=6.0 * fall,
        tilt=-2.0 + 5.0 * fall,
        writhe=t * 0.3,
        sag=fall,
        squash=1.0 - 0.32 * fall,
        eyes=max(0.0, 1.3 - k * 1.9),
        paws=tuple((-5.0 * fall, 2.0 * fall) for _ in range(4)),
    )


FRAMES, FPS = CLIPS["idle"][0], CLIPS["idle"][1]


def frame(t: float) -> Frame:
    return draw(pose_at("idle", round(t * FRAMES) % FRAMES))
