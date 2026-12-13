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

import math
from dataclasses import dataclass

from art.motion import ease_wave, pulse, smooth
from tinyworld import Canvas, Style

from .forms import slab, swing, thrown
from .palette import (
    CRIMSON_FLAT,
    HARDWARE,
    OUTLINE,
    RIM,
    RIM_STRENGTH,
    SHADE,
    SHADE_DEEP_THIN,
    SHADE_THIN,
    VOID,
)
from .space import space

TITLE = "The Crimson Duelist"
HEIGHT_H = 1.12
# A frame is anchored on its middle, so the body's origin sits at the cell's
# centre and the cell is wide enough for the longest reach of the longest
# clip — the lunge throws a blade half again the body's height.
CELL = 320
MID = 160.0
FLOOR = 230.0
FEET = 230.0
HEM = 217.0
WAIST = 193.0
SHOULDER = 168.0
HEAD_Y = 160.0
BLADE_LEN = 90.0
BLADE_HALF = 11.0

# Every clip: its frames, the pace it is played at, and whether it loops. It
# stands with the blade sheathed until it notices anyone, draws on seeing
# them, and fights out of `idle` from then on. The parry is two clips: the
# guard going up, and the answer it gives a blow that lands on it.
CLIPS = {
    "unarmed_idle": (48, 24.0, True),
    "draw": (18, 24.0, False),
    # Forty frames, not sixty: the blade is held level, so an idle cell is
    # as wide as the whole weapon and a longer loop makes a texture wider
    # than anything else the game ships.
    "idle": (40, 24.0, True),
    "walk": (32, 24.0, True),
    "attack": (18, 24.0, False),
    "guard": (10, 24.0, False),
    "counter": (8, 24.0, False),
    "hurt": (6, 24.0, False),
    "dead": (24, 24.0, False),
}
# The frame each goes out on. `enemy_types.yaml` must give these same
# numbers: `strike_frame` for the lunge and the guard, and
# `guard.counter_strike_frame` for the answer.
STRIKE_FRAMES = {"attack": 10, "guard": 4, "counter": 1}
# Where the blade rests, and where the guard holds it: up across the body.
GUARD_ANGLE = -1.35

FRAMES = CLIPS["idle"][0]
FPS = CLIPS["idle"][1]


@dataclass
class Pose:
    """Where the duelist is in a clip."""

    sink: float = 0.0
    shift: float = 0.0  # the weight rolling between the feet, in pixels
    lag: float = 0.0  # how far the coat's tails trail
    angle: float = 0.0  # where the blade points, radians, 0 is level
    reach: float = 0.0  # how far the fist is thrown forward, in pixels
    drawn: float = 1.0  # 0 sheathed, 1 out
    ready: float = 0.0  # the beat it would counter on
    recoil: float = 0.0
    fall: float = 0.0


def pose_at(clip: str, i: int) -> Pose:
    n, _, loops = CLIPS[clip]
    t = i / n if loops else i / max(1, n - 1)
    if clip in ("idle", "unarmed_idle"):
        return Pose(
            sink=1.7 * abs(ease_wave(t, 1)),
            shift=2.0 * ease_wave(t, 1),
            lag=2.2 * ease_wave(t, 1, -0.2),
            ready=smooth(pulse(t, 0.68, 0.14)),
            drawn=0.0 if clip == "unarmed_idle" else 1.0,
        )
    if clip == "walk":
        return Pose(
            sink=1.2 * abs(ease_wave(t, 2)),
            shift=2.6 * ease_wave(t, 2),
            lag=3.0 * ease_wave(t, 2, -0.25),
        )
    if clip == "draw":
        out = smooth(min(1.0, t / 0.55))
        level = smooth(max(0.0, (t - 0.45) / 0.55))
        return Pose(
            drawn=out, angle=-2.4 * (1 - level), reach=-7.0 * (1 - out), shift=2.0 * out
        )
    if clip == "attack":
        # The telegraphed lunge: drawn in, then the whole body behind it.
        strike = STRIKE_FRAMES["attack"] / (n - 1)
        return Pose(
            angle=swing(t, strike, -0.45, 0.0, 0.05),
            reach=thrown(t, strike, -11.0, 26.0),
            shift=-3.0 + 9.0 * smooth(min(1.0, t / strike)),
            sink=2.0 * smooth(min(1.0, t / strike)),
        )
    if clip == "guard":
        # Not a blow: the blade comes up across the body and is held there.
        strike = STRIKE_FRAMES["guard"] / (n - 1)
        up = smooth(min(1.0, t / strike))
        return Pose(
            angle=GUARD_ANGLE * up, reach=-5.0 * up, shift=-2.5 * up, sink=1.5 * up
        )
    if clip == "counter":
        # The answer, thrown from the guard: it lands on the second frame,
        # so frame zero is the held guard and frame one is already through.
        strike = STRIKE_FRAMES["counter"] / (n - 1)
        through = smooth(min(1.0, t / strike))
        after = smooth(max(0.0, (t - strike) / (1 - strike)))
        return Pose(
            angle=GUARD_ANGLE + (0.35 - GUARD_ANGLE) * through - 0.35 * after,
            reach=-5.0 + 21.0 * through - 16.0 * after,
            shift=6.0 * through - 6.0 * after,
        )
    if clip == "hurt":
        return Pose(
            recoil=1.0 - t, sink=2.0 * (1 - t), lag=-3.0 * (1 - t), angle=-0.3 * (1 - t)
        )
    return Pose(fall=smooth(t), lag=4.0 * smooth(t), angle=0.5 * smooth(t))


# Hardware is its own material: a bias on the body's ramp moved a surface
# one step, which vanished at play size.


def draw(q: Pose) -> Canvas:
    f = Canvas(
        size=space.size,
        style=Style(rim=RIM, rim_strength=RIM_STRENGTH, outline=OUTLINE),
    )

    ready = q.ready
    shift = q.shift - 5.0 * q.recoil + 9.0 * q.fall
    sink = round(q.sink + 22.0 * q.fall)
    swing = q.lag
    roll = q.shift / 2.0

    def p(x, y):
        return (x + shift * 0.3, y + sink)

    # --- behind the body ----------------------------------------------------
    # The coat's two tails, trailing the roll.
    for i, (dx, length) in enumerate(((-3.0, 20.0), (2.0, 15.0))):
        root = p(MID + dx, HEM - 8)
        f.ribbon(
            [
                root,
                (root[0] - 9 - swing, root[1] + length * 0.6),
                (root[0] - 15 - swing * 1.8, root[1] + length),
            ],
            [7.0, 5.0, 1.6],
            SHADE_DEEP_THIN,
            group=f"tail{i}",
        )
    f.capsule(
        p(MID + 1, SHOULDER + 5),
        p(MID + 8, WAIST - 4),
        3.2,
        SHADE_DEEP_THIN,
        end_radius=2.4,
        group="far_arm",
    )

    # --- the coat -----------------------------------------------------------
    coat = space.geometry.poly(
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
    f.polygon(
        [
            p(MID + 2, SHOULDER - 3),
            p(MID + 5, SHOULDER - 3),
            p(MID + 5, WAIST),
            p(MID + 2, WAIST),
        ],
        SHADE,
        group="coat",
        clip=coat.mask,
        lines=False,
        light_bias=-0.25,
    )
    # The sash.
    f.polygon(
        [
            p(MID - 10, WAIST),
            p(MID + 11, WAIST - 1),
            p(MID + 11, WAIST + 6),
            p(MID - 10, WAIST + 7),
        ],
        HARDWARE,
        group="sash",
        clip=coat.mask,
    )

    f.polygon(
        [p(MID + 1, HEM - 11), p(MID + 3, HEM - 11), p(MID + 4, HEM), p(MID + 2, HEM)],
        SHADE,
        group="coat",
        clip=coat.mask,
        lines=False,
        light_bias=-0.25,
    )

    # --- the legs -----------------------------------------------------------
    for sign, drift in ((-1, -swing), (1, swing)):
        hip = p(MID + sign * 4, HEM - 16)
        foot = p(MID + sign * 10 + drift, FEET)
        f.capsule(hip, foot, 3.4, SHADE_THIN, end_radius=1.8, group="near_leg")

    # --- the collar ---------------------------------------------------------
    # Rising past the ears, framing the helm.
    hx, hy = MID + 1 + 1.2 * roll, HEAD_Y + sink
    for sign in (-1, 1):
        f.polygon(
            [
                p(MID + sign * 3, SHOULDER - 2),
                (hx + sign * 5, hy + 4),
                (hx + sign * 8, hy - 11),
                (hx + sign * 11, hy - 9),
                p(MID + sign * 10, SHOULDER - 2),
            ],
            HARDWARE,
            group=f"collar{sign}",
            light_bias=0.0 if sign > 0 else -0.3,
        )

    # --- the head -----------------------------------------------------------
    # Cut off square at the top: the mark the crest would otherwise be.
    f.polygon(
        [
            (hx - 6, hy - 7),
            (hx + 6, hy - 7),
            (hx + 6.6, hy + 2),
            (hx + 4, hy + 7),
            (hx - 5, hy + 7),
            (hx - 6.6, hy + 1),
        ],
        SHADE,
        normal=(0.2, 0.1, 1),
        bulge=0.25,
        group="head",
    )
    # A hard faceplate across the head with a slit cut through it, and the
    # two crimson points let into the slit. Up close it is a visor; at play
    # size it is the pack's two red dots, which is what it has to stay.
    f.polygon(
        [
            (hx - 6, hy - 2.0),
            (hx + 6.4, hy - 2.0),
            (hx + 5.4, hy + 4.5),
            (hx - 5.4, hy + 4.5),
        ],
        HARDWARE,
        group="visor",
    )
    f.polygon(
        [
            (hx - 5, hy - 1.5),
            (hx + 5.6, hy - 1.5),
            (hx + 5.2, hy + 2.5),
            (hx - 4.8, hy + 2.5),
        ],
        VOID,
        group="visor",
        lines=False,
    )
    for x0 in (hx - 4, hx + 3):
        f.polygon(
            [(x0, hy - 1), (x0 + 3, hy - 1), (x0 + 3, hy + 2), (x0, hy + 2)],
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
    fist = (MID + 15 + shift * 0.3 + q.reach, WAIST + 4 - 1.5 * ready + sink * 0.3)
    f.capsule(shoulder, elbow, 3.0, SHADE, end_radius=2.2, group="near_arm")
    f.capsule(elbow, fist, 2.2, SHADE_THIN, end_radius=1.8, group="near_arm")
    f.ellipse(fist, (2.1, 1.9), SHADE_DEEP_THIN, group="fist")

    gx, gy = fist[0] + 8.0, fist[1] - 1.0

    def at(points):
        """Blade-space points — along the blade, then across it — put where
        the pose points it."""
        ca, sa = math.cos(q.angle), math.sin(q.angle)
        return [(gx + u * ca - v * sa, gy + u * sa + v * ca) for u, v in points]

    if q.drawn > 0.02:
        guard_top, guard_end = at([(0.0, -5.5), (0.0, 5.5)])
        f.capsule(guard_top, guard_end, 2.2, HARDWARE, group="guard")
        length = BLADE_LEN * q.drawn
        f.polygon(
            at(
                [
                    (1, -BLADE_HALF),
                    (length, -BLADE_HALF + 0.5),
                    (length + 3, 0),
                    (length, BLADE_HALF + 2.0),
                    (length * 0.55, BLADE_HALF + 2.5),
                    (1, BLADE_HALF),
                ]
            ),
            CRIMSON_FLAT,
            group="blade",
            lines=False,
            outline=False,
        )
        if q.drawn > 0.9:
            # The two chunks that ride on past the tip, off the mass.
            for chunk in (
                [
                    (length + 5, -BLADE_HALF),
                    (length + 9, -BLADE_HALF),
                    (length + 9, -BLADE_HALF + 4),
                    (length + 5, -BLADE_HALF + 4),
                ],
                [
                    (length + 7, -1),
                    (length + 11, -1),
                    (length + 11, 2),
                    (length + 7, 2),
                ],
            ):
                f.polygon(
                    at(chunk), CRIMSON_FLAT, group="shard", lines=False, outline=False
                )
    else:
        # Still in the scabbard at its back: a sliver of crimson at the mouth.
        f.polygon(
            slab(p(MID - 12, WAIST + 6), 2.3, 13.0 * (1 - q.drawn), 2.6),
            CRIMSON_FLAT,
            group="sheathed",
            lines=False,
            outline=False,
        )

    return f


def frame(t: float) -> Canvas:
    """What the preview plays: the idle, by phase."""
    return draw(pose_at("idle", int(t * FRAMES) % FRAMES))


HEAD_PX = (round(MID + 1), round(HEAD_Y - 7), 16)
