"""The Silvered Sovereign, Chapter 9's boss: the cracked mirror over the
city come down into it, three H tall, an arched glass in a silver frame on
armoured legs, silver arms at its sides. In its glass a crimson figure
stands, the reflection that woke it, and the crack runs through them both.

It throws shards of light out of its glass, brings the whole frame down on
the floor, and sinks into its reflection to stand up mirrored across the
room. Its clips are written to `enemies/sovereign/` by
`art.assets.export_sovereign()`.
"""

from __future__ import annotations

from math import cos, sin, tau
from pathlib import Path

from tinyworld import Animation, Style

from .enemies.motion import sample
from .enemies.rig import (
    EYE,
    EYE_CORE,
    GLASS,
    GLASS_DARK,
    GLASS_LIGHT,
    INK,
    SHEEN,
    SILVER,
    SILVER_BODY,
    SILVER_DARK,
    SILVER_LIGHT,
    WATER,
    WHITE,
    Rig,
    flat,
    glow,
)

CELL = (224, 200)
FEET = (112, 186)
CRIMSON = ("#7A1426", "#B0122E", "#FF3355")
# Frames and rate of each clip, and the frame its blow lands on.
CLIPS = {
    "idle": (24, 12, None),
    "walk": (16, 12, None),
    "volley": (20, 24, 11),
    "slam": (24, 24, 14),
    "swap": (20, 24, 10),
    "dead": (30, 14, None),
}
STYLE = Style(outline=INK, rim_strength=0)


def arch(cx, base, half, top, steps=14):
    """An arched outline: straight sides from `base` up, a round head
    reaching `top`."""
    spring = top - half
    points = [(cx - half, base), (cx - half, spring)]
    for k in range(1, steps):
        angle = tau / 2 * k / steps
        points.append((cx - half * cos(angle), spring + half * sin(angle)))
    points += [(cx + half, spring), (cx + half, base)]
    return points


def draw(canvas, pose, *, dying=0.0, slam=False, throwing=False):
    floor = Rig(canvas, feet=FEET)
    rig = floor.above_the_floor() if pose.sink > 0 else floor
    if pose.sink > 0:
        width = 20 + 30 * pose.sink
        floor.ellipse((0, 0), (width, 2.4), flat(CRIMSON[0]), outline=False)
        floor.ellipse((0, 0.4), (width - 5, 1.2), flat(WATER), outline=False)
        floor.ellipse((0, 0.6), (width - 14, 0.7), flat(CRIMSON[2]), outline=False)
    t = pose.phase
    bob = pose.breath(1.2) - 5 * pose.coil + 3 * pose.thrust
    if slam:
        # The whole frame hauled up and back over it, then thrown down flat
        # ahead of it.
        lift = 24 * pose.coil - 14 * pose.thrust
        tilt = 0.55 * pose.coil - 0.75 * pose.thrust
    else:
        # Upright as it throws, rocked back by the shards leaving.
        lift = -3 * pose.coil
        tilt = 0.12 * pose.thrust * (1 - pose.thrust) * 4
    lift -= 24 * pose.fall
    tilt += 1.2 * pose.fall
    sunk = 150 * pose.sink
    body = rig.moved(0, -sunk)

    # The legs: armoured, wide set, the knees bending under a slam.
    for offset, x, far in ((0.5, -13, True), (0.0, 12, False)):
        stride, step = pose.foot(offset, 8, 5)
        bend = 8 * pose.thrust + 10 * pose.fall
        hip = (x * 0.7, 38 + bob + lift - bend)
        knee = (
            x + stride * 0.4 + 3,
            19 + step * 0.6 + max(0.0, lift) * 0.5 - bend * 0.6,
        )
        foot = (x + stride, step * 0.7)
        color = flat(SILVER_DARK) if far else SILVER_BODY
        body.ribbon([hip, knee, foot], [11, 9, 8], color)
        body.poly(
            [
                (foot[0] - 7, foot[1]),
                (foot[0] + 10, foot[1]),
                (foot[0] + 7, foot[1] + 5),
                (foot[0] - 6, foot[1] + 5),
            ],
            color,
        )
        if not far:
            body.ellipse(knee, (4.5, 4), flat(SILVER_LIGHT))

    # Everything above the hips turns about the hips.
    pivot = (0.0, 38 + bob + lift)
    c, s = cos(tilt), sin(tilt)

    def at(x, y):
        return (pivot[0] + x * c - y * s, pivot[1] + x * s + y * c)

    def shape(points):
        return [at(x, y) for x, y in points]

    # The far arm, behind the frame.
    swing = 6 * pose.coil - 10 * pose.thrust
    body.ribbon(
        [at(-28, 56), at(-38, 34 + swing), at(-36, 16 + swing)],
        [7, 6, 5],
        flat(SILVER_DARK),
    )
    # The frame: an arch of silver, its glass, the figure in it and the crack.
    body.poly(shape(arch(0, 0, 32, 118)), flat(SILVER_DARK))
    body.poly(shape(arch(0, 2, 30, 116)), SILVER_BODY)
    body.poly(shape(arch(0, 6, 25, 110)), flat(INK), outline=False)
    body.poly(shape(arch(0, 7, 24, 109)), flat(GLASS_DARK), outline=False)
    body.poly(shape(arch(0, 30, 23, 108)), flat(GLASS), outline=False)
    body.poly(shape(arch(0, 60, 22, 107)), flat(GLASS_LIGHT), outline=False)
    # The crimson figure that woke in it: head, shoulders, standing still.
    if dying < 0.6:
        figure = [
            (-3, 18), (-4, 46), (-9, 50), (-10, 66), (-6, 74), (-4, 76),
            (-4, 80), (-6, 86), (-3, 92), (3, 92), (6, 86), (4, 80),
            (4, 76), (6, 74), (10, 66), (9, 50), (4, 46), (3, 18),
        ]  # fmt: skip
        body.poly(shape(figure), flat(CRIMSON[0]), outline=False)
        body.poly(
            shape([(-2, 22), (-2, 48), (-7, 52), (-7, 64), (0, 70), (2, 50)]),
            flat(CRIMSON[1]),
            outline=False,
        )
    # Sheen across the glass, moving as it breathes.
    for offset in (-14, 2):
        slide = 6 * sin(tau * t)
        body.ribbon(
            shape([(offset + slide - 6, 20), (offset + slide + 10, 96)]),
            [1.6, 1.4],
            flat(SHEEN),
            outline=False,
        )
    # The light it gathers to throw: its tell, so nothing else lights it.
    if throwing and pose.glow > 0.05:
        radius = 3 + 11 * pose.glow
        body.ellipse(at(0, 66), (radius, radius * 1.2), glow(EYE), outline=False)
        body.ellipse(
            at(0, 66), (radius * 0.5, radius * 0.6), glow(EYE_CORE), outline=False
        )
        if pose.thrust > 0.5:
            for k in range(3):
                angle = 0.5 + k * 0.9
                reach = 20 + 24 * pose.thrust
                tip = at(cos(angle) * reach, 66 + sin(angle) * reach * 0.5 - 10)
                body.ribbon([at(0, 66), tip], [2.4, 0.6], glow(EYE_CORE), outline=False)
    # The crack, from the head down across to the foot, and the crimson
    # in it; it spreads as it dies.
    crack = [
        (14, 104),
        (9, 92),
        (11, 80),
        (3, 68),
        (5, 56),
        (-4, 44),
        (-2, 30),
        (-10, 12),
    ]
    body.ribbon(shape(crack), [1.2] * len(crack), flat(INK), outline=False)
    body.ribbon(
        shape([(x + 1, y) for x, y in crack[1:6]]),
        [0.7] * 5,
        flat(CRIMSON[2]),
        outline=False,
    )
    forks = [
        [(11, 80), (19, 84), (22, 90)],
        [(3, 68), (-8, 72), (-14, 80)],
        [(-4, 44), (8, 38), (14, 28)],
    ]
    for fork in forks[: 1 + round(2 * min(1.0, dying * 2 + 0.5 * pose.recoil))]:
        body.ribbon(shape(fork), [0.9] * len(fork), flat(INK), outline=False)
    if dying > 0.3:
        for fork in (
            [(-2, 30), (-18, 36), (-20, 50)],
            [(9, 92), (-6, 100), (-12, 104)],
        ):
            body.ribbon(shape(fork), [0.9] * 3, flat(SHEEN), outline=False)
    # Studs round the frame, and the spire over it.
    for k in range(18):
        angle = tau / 2 * k / 17
        body.pixels([at(-31 * cos(angle), 86 + 31 * sin(angle))], SILVER_LIGHT)
    for y in range(4, 86, 10):
        body.pixels([at(-31, y), at(31, y)], SILVER_LIGHT)
    body.poly(shape([(-6, 116), (0, 132), (6, 116)]), SILVER_BODY)
    body.ellipse(at(0, 124), (2.4, 2.4), flat(SILVER_LIGHT))

    # The near arm, gripping the frame's edge or thrown forward.
    hand = at(36 + 6 * pose.thrust, 18 + swing)
    body.ribbon([at(28, 56), at(40, 36 + swing * 0.5), hand], [8, 7, 6], SILVER_BODY)
    body.ellipse(hand, (5, 4.5), flat(SILVER))
    for k in range(3):
        body.ribbon(
            [hand, (hand[0] + 3 + k * 2, hand[1] - 5 + k)],
            [2, 1],
            flat(SILVER_LIGHT),
        )

    # Splashes of the slam, and the glass flying as it dies.
    if slam and pose.thrust > 0.6:
        for dx in (-30, -18, 22, 34, 46):
            floor.pixels([(dx, 2 + abs(dx) * 0.06)], SHEEN)
    if dying > 0.55:
        spread = (dying - 0.55) / 0.45
        for k in range(9):
            angle = 0.4 + k * 0.7
            x = cos(angle) * (20 + 50 * spread)
            y = max(1.0, 60 + sin(angle) * 30 - 70 * spread * spread)
            floor.poly(
                [(x - 2, y), (x + 1, y + 3), (x + 3, y - 1)],
                flat(GLASS_LIGHT if k % 2 else WHITE),
            )


def pose_at(clip, phase):
    frames, _, strike = CLIPS[clip]
    if clip == "dead":
        return sample("dead", phase), phase
    name = {"volley": "attack", "slam": "attack", "swap": "blink"}.get(clip, clip)
    return sample(name, phase, strike=strike / (frames - 1) if strike else None), 0.0


def animation(clip):
    frames, fps, _ = CLIPS[clip]

    def frame(canvas, phase):
        pose, dying = pose_at(clip, phase)
        draw(canvas, pose, dying=dying, slam=clip == "slam", throwing=clip == "volley")

    return Animation(
        frame,
        size=CELL,
        frames=frames,
        fps=fps,
        style=STYLE,
        loop=clip in {"idle", "walk"},
    )


def export(output):
    directory = Path(output) / "enemies" / "sovereign"
    directory.mkdir(parents=True, exist_ok=True)
    for clip in CLIPS:
        animation(clip).save_sheet(directory / f"{clip}.png")
