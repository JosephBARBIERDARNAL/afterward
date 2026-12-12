"""A — The Burrower.

The Glass Dunes' common body: a digger nearly two H long and one H high at
the glass on its hump, built like a pangolin crossed with a mole. It swims through the sand and comes up under the player.

- the silhouette is LOW and LONG: an arched back of overlapping plates, a
  wedge of a head carried down at the sand, two spade hands planted in front
  and a tail laid out behind. Nothing else in the chapter lies along the
  floor; the Priest and the Lancer stand, the Scarabs are small;
- the head is a shovel. A keeled, pointed snout, the brow plate swept back
  over a small sunk eye: the face is a tool before it is a face;
- the hands are the second thing read. Short thick forearms ending in three
  long claws laid flat on the floor in front of it, the way a mole's are: a
  thing built to pull sand past itself;
- the glass grows in the seams between the back plates, swept backward as if
  the sand had combed it, brightest over the hump where the weight is. It is
  the one saturated thing on the body, with the eye.

Its idle is an animal waiting at the surface: the plates lift and settle on
the breath, the snout dips to the sand and sniffs, the near claws rake once
and set down, the tail tip turns, and the seams brighten on each breath in.
"""

from __future__ import annotations

import math
import random
from dataclasses import dataclass, replace

import numpy as np

from art.joints import limb, rigid
from art.motion import ease_wave, pulse, smooth, wave
from tinyworld import Canvas, Material, Style

from .palette import (
    BODY,
    BODY_DEEP,
    OUTLINE,
    RIM,
    RIM_STRENGTH,
    VOID,
    eye,
    glass,
)
from .space import space

TITLE = "The Burrower"
HEIGHT_H = 1.0
CELL = 144
FLOOR = CELL - 1

# Every clip: its frames, the pace it is played at, and whether it loops.
CLIPS = {
    "idle": (48, 24.0, True),
    "walk": (32, 24.0, True),
    "attack": (16, 24.0, False),
    "burrow": (18, 24.0, False),
    "emerge": (26, 24.0, False),
    "jump": (8, 24.0, False),
    "fall": (8, 24.0, False),
    "hurt": (6, 24.0, False),
    "dead": (28, 24.0, False),
}
# The frame each blow lands on: the snout and claws ARRIVE there. For
# `emerge` it is the burst out of the floor; everything before it is the
# body under the sand, only the glass crest showing.
STRIKE_FRAMES = {"attack": 8, "emerge": 12}

# The segments' lengths at rest (`art/joints.py`): a limb posed by where its
# ends go bends at the joint between them rather than stretching, and the
# head hangs the neck's length off the last plate.
NEAR_ARM = (math.dist((90, 116), (95, 128)), math.dist((95, 128), (106, 135)))
FAR_ARM = (math.dist((86, 112), (88, 124)), math.dist((88, 124), (98, 136)))
NEAR_LEG = (math.dist((44, 117), (55, 128)), math.dist((55, 128), (50, 138)))
FAR_LEG = (math.dist((48, 118), (56, 127)), math.dist((56, 127), (52, 136)))
NECK = math.dist(
    (34 + 62 * 0.9, 118 - 27 * math.sin(math.pi * 0.84) ** 0.8 + 4.5), (100, 113)
)

# Dark sand thrown up by the digging: a few steps under the room's sand, so
# it reads against it without looking like part of the body.
SAND = Material(
    ["#7A5A34", "#94744A", "#AE8E5E"], line="#5E4528", ambient=0.5, dither=0, rim=False
)

# The plates: the top of the body ramp, so the armour steps up from the hide
# under it. Still darker than the room's sand.
PLATE = Material(
    ["#160D07", "#28170C", "#3E2614", "#5A3A1E", "#7A532B"],
    line="#120A06",
    ambient=0.24,
    dither=0,
)
# Claws and the snout's keel: horn, a little paler and glossier than plate.
HORN = Material(
    ["#2A1A0E", "#54391F", "#8A6A3E", "#B8986A"],
    line="#120A06",
    ambient=0.32,
    dither=0,
    gloss=0.08,
)


@dataclass
class Pose:
    """Where the Burrower is, in the terms the drawing uses."""

    breath: float = 0.0  # the plates, -1 to 1
    belly: float = 0.0  # the same, a beat behind
    sniff: float = 0.0  # the snout down to the sand, 0 to 1
    twitch: float = 0.0  # the snout's quick flicks, -1 to 1
    rake: float = 0.0  # the near claws drawn back through the sand, 0 to 1
    lift: float = 0.0  # the near hand off the floor, in pixels
    shift: float = 0.0  # weight forward (+) or back (-), in pixels
    tail: float = 0.0  # the tail tip's turn, -1 to 1
    glow: float = 0.4  # the seams and the eye, 0 to 1
    drop: float = 0.0  # the trunk down toward the floor, the feet planted, px
    jaw: float = 0.0  # the mouth open, 0 to 1
    arm: float = 0.0  # the near hand forward (+) or back (-), in pixels
    far_arm: float = 0.0  # the same, far side
    far_lift: float = 0.0  # the far hand off the floor, in pixels
    leg: float = 0.0  # the near hind foot forward (+) or back (-), in pixels
    leg_lift: float = 0.0  # the near hind foot off the floor, in pixels
    far_leg: float = 0.0
    far_leg_lift: float = 0.0
    # The whole body moved as one: turned by `rot` (radians, + is nose down)
    # about `pivot`, then carried by `dx`, `dy`. What goes below the bottom
    # row is under the sand.
    dx: float = 0.0
    dy: float = 0.0
    rot: float = 0.0
    pivot: tuple[float, float] = (72.0, 143.0)
    spray: float = -1.0  # sand thrown up, how far through its flight, 0 to 1
    spray_x: float = 110.0
    mound: float = 0.0  # a heap of sand on the floor, 0 to 1
    mound_x: float = 110.0


def _idle(t: float) -> Pose:
    # Idle. Two breaths a loop, the belly a beat behind the plates. The
    # weight rolls forward once, slower, onto the hands; at the front of
    # that roll the snout goes down and sniffs the sand (three flicks), and
    # as it comes back up the near hand lifts, rakes and sets down. The
    # tail tip answers once, late. The seams brighten on each breath in and
    # flare with the rake.
    sniff = smooth(pulse(t, 0.3, 0.2) * 1.6)
    rake_k = pulse(t, 0.7, 0.12)
    return Pose(
        breath=ease_wave(t, 2),
        belly=ease_wave(t, 2, -0.07),
        sniff=sniff,
        twitch=sniff * wave(t, 6),
        rake=smooth(rake_k * 1.3),
        lift=5.0 * smooth(pulse(t, 0.66, 0.09)),
        shift=2.4 * ease_wave(t, 1, 0.05),
        tail=ease_wave(t, 1, -0.2),
        glow=0.38
        + 0.18 * (0.5 + 0.5 * wave(t, 2, 0.0))
        + 0.38 * smooth(pulse(t, 0.7, 0.14)),
    )


def _keys(i: float, keys, **fixed) -> Pose:
    """The pose at frame `i` between keyed poses. Each key is (frame,
    fields, ease): fields left out are the idle's first frame, so every clip
    starts and ends where the idle does unless it says otherwise; `ease` is
    how the move ARRIVES at that key ("in" accelerates into it, for blows
    and landings; "out" decelerates, for throws; else both)."""
    rest = _idle(0.0)
    if i <= keys[0][0]:
        a = b = keys[0]
        k = 0.0
    else:
        a, b = keys[-1], keys[-1]
        k = 0.0
        for p, q in zip(keys, keys[1:]):
            if p[0] <= i <= q[0]:
                a, b = p, q
                u = (i - p[0]) / (q[0] - p[0])
                ease = q[2] if len(q) > 2 else None
                if ease == "in":
                    k = u * u
                elif ease == "out":
                    k = 1 - (1 - u) * (1 - u)
                elif ease == "linear":
                    k = u
                else:
                    k = smooth(u)
                break
    vals = {}
    for name in set(a[1]) | set(b[1]):
        va, vb = (
            a[1].get(name, getattr(rest, name)),
            b[1].get(name, getattr(rest, name)),
        )
        vals[name] = va + (vb - va) * k
    return replace(rest, **vals, **fixed)


def _gait(p: float, stride: float, height: float) -> tuple[float, float]:
    """One foot's (forward offset, lift) at stride phase `p`: planted and
    sliding back under the body for most of it, then lifted and swung."""
    p %= 1.0
    if p < 0.62:
        return stride * (0.5 - p / 0.62), 0.0
    u = (p - 0.62) / 0.38
    return stride * (smooth(u) - 0.5), height * math.sin(math.pi * u)


def pose_at(clip: str, i: int) -> Pose:
    n, _, loops = CLIPS[clip]
    t = i / n if loops else i / max(1, n - 1)
    if clip == "idle":
        return _idle(t)
    if clip == "walk":
        # A heavy diagonal gait: the near hand goes with the far foot. The
        # trunk sinks as each hand takes the weight and the plates shift
        # after it, the snout carried low and nodding on the footfalls, the
        # tail swinging once a stride.
        arm, lift = _gait(t, 14.0, 6.0)
        far_leg, far_leg_lift = _gait(t + 0.04, 14.0, 6.0)
        far_arm, far_lift = _gait(t + 0.5, 14.0, 6.0)
        leg, leg_lift = _gait(t + 0.54, 14.0, 6.0)
        return Pose(
            arm=arm,
            lift=lift,
            rake=0.35 * lift / 6.0,
            far_arm=far_arm,
            far_lift=far_lift,
            leg=leg,
            leg_lift=leg_lift,
            far_leg=far_leg,
            far_leg_lift=far_leg_lift,
            drop=1.6 * (0.5 + 0.5 * wave(t, 2, 0.15)),
            breath=0.8 * ease_wave(t, 2, -0.05),
            belly=0.8 * ease_wave(t, 2, -0.15),
            shift=1.2 + 1.4 * wave(t, 2, 0.2),
            sniff=0.3 + 0.18 * (0.5 + 0.5 * wave(t, 2, 0.05)),
            tail=0.8 * wave(t, 1, 0.1),
            glow=0.45 + 0.1 * (0.5 + 0.5 * wave(t, 2)),
        )
    if clip == "attack":
        # It rocks back onto its haunches, the near claws drawn up by its
        # face and the jaw opening; then drives the snout and claws forward
        # and down into the sand in front of it, arriving ON the strike
        # frame, and rakes them back through the sand as it settles.
        return _keys(
            i,
            [
                (0, {}),
                (
                    5,
                    dict(
                        shift=-4,
                        sniff=-0.6,
                        lift=13,
                        rake=1,
                        arm=-3,
                        jaw=0.5,
                        drop=-2,
                        breath=1,
                        belly=1,
                        tail=-1,
                        glow=0.8,
                        rot=-0.07,
                    ),
                ),
                (
                    8,
                    dict(
                        shift=6,
                        sniff=0.4,
                        lift=2,
                        rake=0,
                        arm=7,
                        jaw=1,
                        drop=1.5,
                        breath=-0.6,
                        belly=-0.4,
                        tail=0.6,
                        glow=1,
                        dx=1.5,
                    ),
                    "in",
                ),
                (
                    10,
                    dict(
                        shift=5,
                        sniff=0.5,
                        lift=0,
                        rake=1,
                        arm=3,
                        jaw=0.2,
                        drop=1.5,
                        breath=-0.3,
                        tail=1,
                        glow=0.9,
                        dx=1.5,
                    ),
                ),
                (15, {}),
            ],
            pivot=(8.0, 128.0),
        )
    if clip == "burrow":
        # Snout to the sand, the claws dig twice, then it tips up over its
        # hands and pours into the floor nose first, the tail last; sand
        # sprays up and a heap rises over the hole and slumps away.
        dig = 0.5 * max(0.0, math.sin(math.pi * (i - 3) / 3)) if 3 <= i <= 9 else 0
        q = _keys(
            i,
            [
                (0, {}),
                (
                    4,
                    dict(
                        sniff=1.2,
                        shift=3,
                        drop=2,
                        rake=0.5,
                        arm=-2,
                        glow=0.6,
                        breath=1,
                        belly=0.6,
                    ),
                ),
                (
                    7,
                    dict(
                        rot=0.3,
                        sniff=1.4,
                        shift=4,
                        drop=3,
                        rake=0.6,
                        lift=5,
                        arm=2,
                        jaw=0.3,
                        dy=4,
                        tail=1,
                        glow=0.8,
                        breath=-1,
                    ),
                ),
                (
                    10,
                    dict(
                        rot=0.8,
                        sniff=1.0,
                        shift=4,
                        rake=0.3,
                        lift=2,
                        arm=6,
                        dy=24,
                        dx=2,
                        tail=-1,
                        glow=0.8,
                        leg_lift=4,
                        far_leg_lift=3,
                    ),
                    "in",
                ),
                (
                    13,
                    dict(
                        rot=0.95,
                        sniff=1.0,
                        shift=4,
                        arm=6,
                        dy=58,
                        dx=4,
                        tail=1,
                        glow=0.6,
                        leg_lift=6,
                        far_leg_lift=5,
                    ),
                    "linear",
                ),
                (
                    16,
                    dict(
                        rot=1.0,
                        sniff=1.0,
                        shift=4,
                        arm=6,
                        dy=98,
                        dx=6,
                        tail=-1,
                        glow=0.5,
                        leg_lift=6,
                        far_leg_lift=5,
                    ),
                    "linear",
                ),
                (
                    17,
                    dict(rot=1.0, sniff=1.0, shift=4, arm=6, dy=130, dx=7, glow=0.5),
                    "linear",
                ),
            ],
            pivot=(96.0, 138.0),
            spray_x=108.0,
            mound_x=104.0,
        )
        q.rake = min(1.0, q.rake + dig)
        if 6 <= i <= 17:
            q.spray = (i - 6) / 11.0
        q.mound = smooth((i - 6) / 4) * (1 - smooth((i - 12) / 5))
        return q
    if clip == "emerge":
        # Under the floor only the glass crest shows, trembling and
        # brightening in a heap of heaved sand: the telegraph. Then it
        # bursts straight up through the floor snout and claws first, the
        # strike frame, rises high with the jaw open, levels out and drops
        # back onto its hands into the idle.
        s = STRIKE_FRAMES["emerge"]
        under = dict(dy=62, glow=0.7, breath=1, belly=1, sniff=-0.4)
        burst = dict(
            arm=9,
            lift=18,
            rake=0,
            breath=1,
            belly=1,
            tail=-1,
            glow=1,
            far_arm=6,
            far_lift=12,
            leg=-4,
            leg_lift=4,
            far_leg=-4,
            far_leg_lift=4,
        )
        q = _keys(
            i,
            [
                (0, dict(under, dy=64)),
                (9, dict(under, dy=54, glow=1)),
                (10, dict(burst, dy=44, dx=-6, rot=-0.9, sniff=-0.6, jaw=0.6)),
                (
                    11,
                    dict(burst, dy=16, dx=-6, rot=-0.9, sniff=-0.7, jaw=0.8),
                    "linear",
                ),
                (s, dict(burst, dy=-18, dx=-6, rot=-0.88, sniff=-0.8, jaw=1), "linear"),
                (
                    14,
                    dict(
                        burst,
                        dy=-38,
                        dx=-4,
                        rot=-0.62,
                        sniff=-0.6,
                        jaw=0.8,
                        tail=1,
                        glow=0.9,
                    ),
                    "out",
                ),
                (
                    16,
                    dict(
                        dy=-28,
                        dx=0,
                        rot=-0.2,
                        sniff=-0.2,
                        jaw=0.4,
                        arm=6,
                        lift=10,
                        rake=0.4,
                        breath=0.4,
                        tail=1,
                        glow=0.8,
                        far_arm=4,
                        far_lift=8,
                        leg_lift=6,
                        far_leg_lift=6,
                    ),
                ),
                (
                    19,
                    dict(
                        dy=0,
                        dx=0,
                        rot=0.04,
                        sniff=0.3,
                        lift=2,
                        arm=3,
                        rake=0.3,
                        breath=-1,
                        belly=-1,
                        glow=0.7,
                        drop=3,
                    ),
                    "in",
                ),
                (
                    21,
                    dict(
                        drop=4.5,
                        sniff=0.5,
                        breath=-1,
                        belly=-1,
                        tail=-1,
                        glow=0.6,
                        shift=1,
                    ),
                ),
                (25, {}),
            ],
            pivot=(92.0, 125.0),
            spray_x=72.0,
            mound_x=66.0,
        )
        if 3 <= i < 10:
            q.dx = 0.8 if i % 2 else -0.8  # the crest trembling under the sand
        q.mound = 0.35 + 0.65 * smooth(i / 10) if i <= 10 else 0.0
        if 10 <= i <= 21:
            q.spray = (i - 10) / 11.0
        return q
    if clip == "jump":
        # It sinks on its hands and throws itself up nose first, the limbs
        # drawn in under it.
        return _keys(
            i,
            [
                (0, {}),
                (3, dict(drop=4.5, shift=-2, sniff=0.3, breath=-1, belly=-1)),
                (
                    5,
                    dict(
                        dy=-7,
                        rot=-0.15,
                        lift=8,
                        arm=3,
                        leg_lift=3,
                        sniff=-0.2,
                        breath=1,
                        tail=-1,
                        glow=0.6,
                    ),
                    "out",
                ),
                (
                    7,
                    dict(
                        dy=-12,
                        rot=-0.2,
                        lift=10,
                        far_lift=8,
                        arm=4,
                        far_arm=4,
                        leg=-4,
                        leg_lift=8,
                        far_leg=-4,
                        far_leg_lift=8,
                        sniff=-0.3,
                        breath=1,
                        belly=1,
                        tail=-1,
                        glow=0.6,
                    ),
                    "out",
                ),
            ],
            pivot=(80.0, 130.0),
        )
    if clip == "fall":
        # Tipping over the top of the arc: the nose comes down and the
        # hands reach for the floor, claws spread.
        return _keys(
            i,
            [
                (
                    0,
                    dict(
                        dy=-12,
                        rot=-0.2,
                        lift=10,
                        far_lift=8,
                        arm=4,
                        far_arm=4,
                        leg=-4,
                        leg_lift=8,
                        far_leg=-4,
                        far_leg_lift=8,
                        sniff=-0.3,
                        breath=1,
                        belly=1,
                        tail=-1,
                        glow=0.6,
                    ),
                ),
                (
                    7,
                    dict(
                        dy=-10,
                        rot=0.12,
                        lift=3,
                        far_lift=2,
                        arm=7,
                        far_arm=6,
                        leg=2,
                        leg_lift=4,
                        far_leg=2,
                        far_leg_lift=4,
                        sniff=0.2,
                        breath=0.4,
                        tail=1,
                        glow=0.55,
                    ),
                ),
            ],
            pivot=(80.0, 130.0),
        )
    if clip == "hurt":
        # Knocked back onto its haunches, the hands off the floor and the
        # snout thrown up, the plates flaring and the glass flashing; it
        # drops back onto its hands.
        return _keys(
            i,
            [
                (
                    0,
                    dict(
                        shift=-6,
                        sniff=-0.8,
                        rot=-0.09,
                        breath=1,
                        belly=1,
                        jaw=0.6,
                        lift=5,
                        rake=0.6,
                        tail=1,
                        glow=1,
                    ),
                ),
                (
                    2,
                    dict(
                        shift=-4,
                        sniff=-0.4,
                        rot=-0.05,
                        breath=0.6,
                        jaw=0.3,
                        lift=3,
                        rake=0.4,
                        glow=0.8,
                    ),
                    "out",
                ),
                (5, {}),
            ],
            pivot=(8.0, 128.0),
        )
    # Dead: thrown back by the blow, then the hands give and it goes down on
    # its belly, snout on the sand and the jaw slack, rocks once and lies
    # still with the glass gone dim.
    return _keys(
        i,
        [
            (
                0,
                dict(
                    shift=-6,
                    sniff=-0.8,
                    rot=-0.1,
                    breath=1,
                    belly=1,
                    jaw=0.7,
                    lift=6,
                    rake=0.6,
                    tail=1,
                    glow=1,
                ),
            ),
            (
                5,
                dict(
                    shift=-3, sniff=-0.2, rot=-0.03, drop=2, jaw=0.4, lift=3, glow=0.7
                ),
                "out",
            ),
            (
                11,
                dict(
                    drop=9,
                    shift=2,
                    sniff=0.9,
                    arm=-2,
                    rake=0.7,
                    jaw=0.8,
                    breath=-0.5,
                    tail=-1,
                    glow=0.35,
                    far_arm=3,
                ),
                "in",
            ),
            (
                14,
                dict(
                    drop=12,
                    shift=3,
                    sniff=1.25,
                    arm=-5,
                    far_arm=5,
                    rake=0.8,
                    jaw=0.6,
                    rot=0.03,
                    tail=1,
                    breath=-1,
                    belly=-0.5,
                    glow=0.2,
                    leg=3,
                ),
                "in",
            ),
            (
                18,
                dict(
                    drop=10.5,
                    shift=3,
                    sniff=1.15,
                    arm=-5,
                    far_arm=5,
                    rake=0.8,
                    jaw=0.5,
                    rot=-0.02,
                    tail=0,
                    breath=-1,
                    belly=-1,
                    glow=0.08,
                    leg=4,
                    far_leg=-3,
                ),
                "out",
            ),
            (
                27,
                dict(
                    drop=11.5,
                    shift=3,
                    sniff=1.25,
                    arm=-5,
                    far_arm=5,
                    rake=0.8,
                    jaw=0.5,
                    tail=-1,
                    breath=-1,
                    belly=-1,
                    glow=0.0,
                    leg=4,
                    far_leg=-3,
                ),
            ),
        ],
        pivot=(8.0, 128.0),
    )


# --- parts -------------------------------------------------------------------


def _rock(f, c, rx, ry, rot=0.0, seed=0, rough=0.14, sides=13, bulge=0.8):
    """A lump whose edge wanders on a fixed seed, so it keeps its breaks."""
    rng = random.Random(seed)
    cs, sn = math.cos(rot), math.sin(rot)
    pts = []
    for i in range(sides):
        a = math.tau * i / sides
        k = 1.0 - rough * rng.random()
        x, y = rx * k * math.cos(a), ry * k * math.sin(a)
        pts.append((c[0] + x * cs - y * sn, c[1] + x * sn + y * cs))
    return f.geometry.poly(pts, bulge=bulge)


def _facet(f, shape, mat, seed, group, n=2, lift=0.0):
    """Cut a mass into a few flat planes so it reads as plate, not balloon."""
    ys, xs = np.nonzero(shape.mask)
    if not len(xs):
        return
    cx, cy = (xs.min() + xs.max()) / 2.0, (ys.min() + ys.max()) / 2.0
    reach = float(max(xs.max() - xs.min(), ys.max() - ys.min())) + 2.0
    light = math.atan2(space.light[1], space.light[0])
    rng = random.Random(seed)
    for _ in range(n):
        a = rng.uniform(0, math.tau)
        dx, dy = math.cos(a), math.sin(a)
        px, py = -dy, dx
        off = rng.uniform(-0.45, 0.45) * reach
        half = rng.uniform(0.16, 0.34) * reach
        bx, by = cx + dx * off, cy + dy * off
        quad = [
            (bx + px * reach - dx * half, by + py * reach - dy * half),
            (bx - px * reach - dx * half, by - py * reach - dy * half),
            (bx - px * reach + dx * half, by - py * reach + dy * half),
            (bx + px * reach + dx * half, by + py * reach + dy * half),
        ]
        nz = rng.uniform(0.78, 0.94)
        tilt = math.sqrt(max(0.0, 1.0 - nz * nz))
        lean = light + rng.uniform(-1.3, 1.3)
        f.polygon(
            quad,
            mat,
            normal=(math.cos(lean) * tilt, math.sin(lean) * tilt, nz),
            group=group,
            clip=shape.mask,
            light_bias=lift,
        )


def _mass(f, c, rx, ry, mat, rot=0.0, seed=0, group="mass", cuts=2, lift=0.0):
    shape = _rock(f, c, rx, ry, rot=rot, seed=seed)
    f.draw(shape, mat, group=group)
    _facet(f, shape, mat, seed * 7 + 1, group, n=cuts, lift=lift)
    return shape


def _shard(f, base, angle, length, half, mat, group="glass"):
    """A glass spike as two facets off one ridge: one to the viewer, one
    away, so the emissive ramp shows its steps. Never outlined."""
    cx, cy = math.cos(angle), math.sin(angle)
    nx, ny = -cy, cx
    bx, by = base
    tip = (bx + cx * length, by + cy * length)
    sx, sy = bx + cx * length * 0.34, by + cy * length * 0.34
    root = half * 0.55
    f.polygon(
        [(bx + nx * root, by + ny * root), (sx + nx * half, sy + ny * half), tip, base],
        mat,
        normal=(-0.25, -0.3, 0.92),
        group=group,
        lines=False,
        outline=False,
    )
    f.polygon(
        [base, tip, (sx - nx * half, sy - ny * half), (bx - nx * root, by - ny * root)],
        mat,
        normal=(0.78, 0.26, 0.4),
        group=group,
        lines=False,
        outline=False,
    )


def _claws(f, wrist, rake, mat, group, spread=1.0):
    """Three long hooked claws fanned forward off a spade hand, their points
    down in the sand. `rake` curls them back and up."""
    wx, wy = wrist
    for k, (dy, length) in reversed(
        list(enumerate(((-3.0, 14.0), (0.0, 17.0), (3.0, 13.0))))
    ):
        root = (wx + 3, wy + dy * spread)
        a = -0.32 + 0.24 * k * spread - 0.55 * rake
        cx, cy = math.cos(a), math.sin(a)
        mid = (root[0] + cx * length * 0.55, root[1] + cy * length * 0.55)
        hook = 0.32 * length * (1.0 - 0.6 * rake)
        tip = (root[0] + cx * length * 0.95, root[1] + cy * length * 0.95 + hook)
        tip = (tip[0], min(tip[1], FLOOR - 0.5))
        f.ribbon([root, mid, tip], [4.0, 2.8, 1.0], mat, group=f"{group}{k}")


# --- the drawing ---------------------------------------------------------------


def _body(q: Pose) -> Canvas:
    f = Canvas(
        size=space.size,
        style=Style(rim=RIM, rim_strength=RIM_STRENGTH, outline=OUTLINE),
    )
    sh = q.shift
    br = q.breath
    seam = glass(q.glow)

    # The spine: an arch from the haunch to the neck, highest a little ahead
    # of the middle, which is where the shoulders and the digging are.
    x0, x1 = 34.0 + sh * 0.4, 96.0 + sh
    base_y = 118.0 + q.drop
    arch = 27.0 + 1.3 * br - 0.4 * q.drop

    def spine(u):
        x = x0 + (x1 - x0) * u
        y = base_y - arch * math.sin(math.pi * (0.12 + 0.8 * u)) ** 0.8 + 5.0 * u
        return x, y

    def normal(u):
        (ax, ay), (bx, by) = spine(u - 0.01), spine(u + 0.01)
        d = math.hypot(bx - ax, by - ay)
        return (by - ay) / d, -(bx - ax) / d  # up and out of the back

    # --- the far limbs ---------------------------------------------------------
    far_shoulder = (86 + sh, 112 + q.drop)
    far_elbow, far_wrist = limb(
        far_shoulder,
        (88 + sh * 1.1 + 0.5 * q.far_arm, 124 - q.far_lift * 0.4 + 0.3 * q.drop),
        (98 + sh * 1.2 + q.far_arm, 136 - q.far_lift),
        *FAR_ARM,
    )
    f.capsule(far_shoulder, far_elbow, 6.0, BODY_DEEP, end_radius=5.2, group="far_arm")
    f.capsule(far_elbow, far_wrist, 5.2, BODY_DEEP, end_radius=4.4, group="far_arm")
    _mass(f, far_wrist, 6.0, 4.0, BODY_DEEP, seed=51, group="far_arm", cuts=1)
    _claws(f, (far_wrist[0] - 2, far_wrist[1] + 2), 0.0, BODY_DEEP, "far_arm", 0.8)
    fx, fy = q.far_leg, -q.far_leg_lift
    far_hip = (48 + sh * 0.4, 118 + q.drop)
    posed = (52 + sh * 0.3 + fx, 136 + fy)
    far_knee, far_foot = limb(
        far_hip,
        (56 + sh * 0.3 + 0.5 * fx, 127 + 0.5 * q.drop + 0.6 * fy),
        posed,
        *FAR_LEG,
    )
    f.capsule(far_hip, far_knee, 6.5, BODY_DEEP, end_radius=5.2, group="far_leg")
    f.capsule(far_knee, far_foot, 5.2, BODY_DEEP, end_radius=4.0, group="far_leg")
    # the foot goes where the leg put it, which is where it was posed unless
    # the leg could not reach
    fx += far_foot[0] - posed[0]
    fy += far_foot[1] - posed[1]
    f.polygon(
        [
            (47 + fx, 135 + fy),
            (60 + fx, 136 + fy),
            (61 + fx, 141 + fy),
            (46 + fx, 141 + fy),
        ],
        BODY_DEEP,
        normal=(-0.1, -0.6, 0.8),
        group="far_leg",
    )

    # --- the tail --------------------------------------------------------------
    # Laid out behind along the sand, lifting a little at the end; the tip
    # turns once a loop.
    tw = q.tail
    tail_pts = [
        (40 + sh * 0.4, 120 + q.drop),
        (28 + sh * 0.3, 127 + 0.6 * q.drop),
        (17 + sh * 0.2, 131 + 0.3 * q.drop),
        (8, 130 - 1.0 * tw),
        (2.5, 125 - 3.0 * tw),
    ]
    f.ribbon(tail_pts, [17, 12, 8, 5, 2.5], BODY, group="tail")
    # Rings across it: plates, smaller as it goes.
    for (x, y), r, seed in zip(tail_pts[1:4], (6.0, 4.4, 3.0), (61, 62, 63)):
        _mass(f, (x, y - r * 0.35), r, r * 0.8, PLATE, seed=seed, group=f"tail{seed}")

    # --- the body --------------------------------------------------------------
    # The hide under the plates, and the belly slung under it.
    mid = spine(0.5)
    f.ellipse(
        (mid[0] + 1, mid[1] + 15 + 0.5 * q.belly),
        (33, 15 + 0.6 * q.belly),
        BODY,
        rotation=0.06,
        group="trunk",
    )
    _mass(
        f,
        (mid[0] + 4, 126 + 0.5 * q.belly + q.drop),
        26,
        8 + 0.5 * q.belly,
        BODY_DEEP,
        rot=0.05,
        seed=3,
        group="belly",
        cuts=1,
    )

    # --- the near hind leg -----------------------------------------------------
    hip = (44 + sh * 0.4, 117 + q.drop)
    knee, foot = limb(
        hip,
        (55 + sh * 0.3 + 0.5 * q.leg, 128 + 0.5 * q.drop - 0.6 * q.leg_lift),
        (50 + sh * 0.2 + q.leg, 138 - q.leg_lift),
        *NEAR_LEG,
    )
    f.capsule(hip, knee, 8.0, BODY, end_radius=6.0, group="leg")
    f.capsule(knee, foot, 5.5, BODY, end_radius=4.0, group="leg")
    f.polygon(
        [
            (foot[0] - 4, foot[1] - 2),
            (foot[0] + 11, foot[1]),
            (foot[0] + 12, foot[1] + 4),
            (foot[0] - 4, foot[1] + 4),
        ],
        BODY,
        normal=(-0.1, -0.6, 0.8),
        bulge=0.4,
        group="leg",
    )
    for k in range(3):
        f.polygon(
            [
                (foot[0] + 9 + k * 0.5, foot[1] + k * 1.3),
                (foot[0] + 15, foot[1] + 2.5 + k * 0.6),
                (foot[0] + 9, foot[1] + 3 + k * 0.4),
            ],
            HORN,
            group="toes",
        )

    # A lower row down the flank, smaller and a step darker, so the armour
    # carries down the side instead of stopping at a ridge.
    for k, (u, r) in enumerate(zip((0.14, 0.3, 0.46, 0.62, 0.78), (7, 8.5, 9, 8.5, 7))):
        (x, y), (nx, ny) = spine(u), normal(u)
        (ax, ay), (bx, by) = spine(u - 0.05), spine(u + 0.05)
        _mass(
            f,
            (x - nx * 9.0 - 3, y - ny * 9.0 + 0.4 * q.belly),
            r,
            r * 0.55,
            PLATE,
            rot=math.atan2(by - ay, bx - ax) * 0.6,
            seed=70 + k,
            group=f"flank{k}",
            cuts=1,
            lift=-0.06,
        )

    # --- the plates ------------------------------------------------------------
    # Overlapping like a pangolin's, drawn from the tail forward so each one
    # lies over the one behind it; each is its own group, so the seams are
    # lined and the back reads as armour even at play size. The plates rise
    # and part on the breath.
    us = [0.02, 0.16, 0.3, 0.44, 0.58, 0.72, 0.86]
    sizes = [8.0, 10.5, 12.0, 12.5, 12.0, 11.0, 9.0]
    seams = []
    for k, (u, r) in enumerate(zip(us, sizes)):
        (x, y), (nx, ny) = spine(u), normal(u)
        lift = 2.2 + 0.7 * br * (0.5 + 0.5 * math.sin(math.pi * u))
        c = (x + nx * lift, y + ny * lift)
        (ax, ay), (bx, by) = spine(u - 0.05), spine(u + 0.05)
        rot = math.atan2(by - ay, bx - ax)
        _mass(
            f,
            c,
            r,
            r * 0.6,
            PLATE,
            rot=rot,
            seed=10 + k,
            group=f"plate{k}",
            cuts=2,
            lift=0.06,
        )
        seams.append((c, rot, r))

    # --- the glass ---------------------------------------------------------------
    # Grown in the seams between plates and swept back, as if combed by the
    # sand: tallest over the hump, fewer toward the ends. Knocked off its
    # line on a fixed seed so it reads as grown, not fixed on.
    rng = random.Random(7)
    for k, (length, half) in zip(
        (1, 2, 3, 4, 5), ((5.0, 2.2), (8.0, 3.0), (11.0, 3.6), (9.0, 3.2), (5.5, 2.4))
    ):
        (cx, cy), rot, r = seams[k]
        back = (cx - math.cos(rot) * r * 0.55, cy - math.sin(rot) * r * 0.55 - r * 0.5)
        a = rot - math.pi * 0.5 - 0.75 + rng.uniform(-0.2, 0.2) + 0.04 * br
        _shard(f, back, a, length * rng.uniform(0.85, 1.15), half, seam)
    # Two chips low on the flank, between the plate rows.
    for x, y, a, length, half in (
        (spine(0.4)[0] - 2, spine(0.4)[1] + 13, -2.3, 3.5, 1.6),
        (spine(0.62)[0] + 1, spine(0.62)[1] + 12, -2.1, 3.0, 1.4),
    ):
        _shard(f, (x, y), a, length, half, glass(q.glow * 0.6))

    # --- the head -----------------------------------------------------------------
    # A shovel carried low: the neck comes forward and down off the last
    # plate, the skull is a wedge with a keel of horn along the top, and the
    # snout ends in a hard point a little above the sand. Sniffing, the
    # whole head dips and the point flicks.
    dip = 8.0 * q.sniff
    hx, hy = 106 + sh * 1.1 + 1.5 * q.sniff, 113 + dip * 0.7 - 0.6 * br + q.drop
    tip = (
        129 + sh * 1.1 + 2.0 * q.sniff,
        min(FLOOR - 2.0, 121 + dip + 0.9 * q.twitch + q.drop),
    )
    # The head keeps the neck's length, moved by whole pixels with its snout.
    nx, ny = rigid(spine(0.9), (hx - 6, hy), NECK)
    cx, cy = round(nx - hx + 6), round(ny - hy)
    hx, hy = hx + cx, hy + cy
    tip = (tip[0] + cx, min(FLOOR - 2.0, tip[1] + cy))
    jaw = 6.0 * q.jaw
    f.capsule(spine(0.9), (hx - 6, hy), 10.0, BODY, end_radius=8.0, group="neck")
    # the skull
    skull = [
        (hx - 9, hy - 7),
        (hx + 2, hy - 8.5),
        (tip[0] - 4, tip[1] - 4.5),
        tip,
        (tip[0] - 5, tip[1] + 2.5),
        (hx + 2, hy + 8),
        (hx - 9, hy + 6),
    ]
    f.polygon(skull, BODY, normal=(-0.1, -0.35, 0.93), bulge=0.7, group="head")
    # the lower jaw, a step darker, with the mouth cut between
    f.polygon(
        [
            (hx - 4, hy + 3),
            (tip[0] - 7, tip[1] + 0.5 + jaw),
            (tip[0] - 8, tip[1] + 3 + jaw),
            (hx + 1, hy + 8.5 + jaw * 0.4),
            (hx - 6, hy + 7),
        ],
        BODY_DEEP,
        normal=(0.1, 0.5, 0.86),
        group="jaw",
    )
    f.polygon(
        [
            (hx - 2, hy + 2.6),
            (tip[0] - 6, tip[1] - 0.2),
            (tip[0] - 7, tip[1] + 1.0 + jaw),
            (hx - 2, hy + 4 + jaw * 0.3),
        ],
        VOID,
        group="mouth",
    )
    # the keel: a blade of horn from brow to snout, the digging edge
    f.polygon(
        [
            (hx - 3, hy - 8.5),
            (tip[0] - 2, tip[1] - 2.2),
            tip,
            (tip[0] - 4, tip[1] - 4),
            (hx - 1, hy - 5),
        ],
        HORN,
        normal=(-0.3, -0.6, 0.75),
        group="keel",
    )
    # the brow plate, swept back over the eye like the first plate of the back
    a = math.atan2(tip[1] - hy, tip[0] - hx)
    _mass(
        f,
        (hx - 3, hy - 4.5),
        8.5,
        5.0,
        PLATE,
        rot=a - 0.1,
        seed=31,
        group="brow",
        cuts=2,
        lift=0.08,
    )
    # the eye: small, sunk under the brow's back edge
    ex, ey = hx + 2.5, hy - 0.5
    f.ellipse((ex, ey), (2.6, 1.8), VOID, rotation=a, group="socket")
    if q.glow > 0.05:  # gone out on the corpse
        f.ellipse((ex + 0.6, ey), (1.4, 0.9), eye(q.glow), rotation=a, group="eye")

    # --- the near arm --------------------------------------------------------------
    # Short and thick, out of the front of the chest, ending in a spade hand
    # with three long claws flat on the sand. Lifting, it comes up and back;
    # raking, the claws curl and drag.
    shoulder = (90 + sh, 116 + q.drop)
    elbow, wrist = limb(
        shoulder,
        (95 + sh * 1.1 - 1.5 * q.rake + 0.5 * q.arm, 128 - q.lift * 0.4 + 0.3 * q.drop),
        (106 + sh * 1.3 - 3.0 * q.rake + q.arm, 135 - q.lift),
        *NEAR_ARM,
    )
    _mass(f, shoulder, 9.5, 8.0, PLATE, rot=0.9, seed=41, group="arm", cuts=2)
    f.capsule(shoulder, elbow, 7.5, BODY, end_radius=6.0, group="arm")
    f.capsule(elbow, wrist, 6.0, BODY, end_radius=5.0, group="arm")
    _mass(
        f,
        (wrist[0] + 1, wrist[1] + 1),
        7.0,
        4.6,
        BODY,
        rot=0.1,
        seed=42,
        group="arm",
        cuts=1,
    )
    _claws(f, (wrist[0], wrist[1] + 2), q.rake, HORN, "claws")
    return f


# --- the whole body moved, and the sand --------------------------------------

_LAYERS = (
    ("color", 0.0),
    ("alpha", False),
    ("part", -1),
    ("group", -1),
    ("line", 0.0),
    ("emissive", False),
    ("lines_on", False),
    ("rim_on", False),
    ("outline_on", False),
    ("shaded", False),
)


def _moved(src: Canvas, q: Pose) -> Canvas:
    """The drawn body turned about its pivot and carried, before the outline
    and rim are worked out, so they stay one pixel wide wherever it goes.
    What is carried past the bottom row is gone into the sand."""
    out = Canvas(size=space.size, style=src.style)
    h, w = src.height, src.width
    ys, xs = np.mgrid[0:h, 0:w].astype(np.float64) + 0.5
    px, py = q.pivot
    c, s = math.cos(q.rot), math.sin(q.rot)
    ux, uy = xs - q.dx - px, ys - q.dy - py
    sx = np.floor(px + c * ux + s * uy).astype(int)
    sy = np.floor(py - s * ux + c * uy).astype(int)
    inside = (sx >= 0) & (sx < w) & (sy >= 0) & (sy < h)
    sx, sy = np.clip(sx, 0, w - 1), np.clip(sy, 0, h - 1)
    for name, empty in _LAYERS:
        a = getattr(src, name)
        m = inside if a.ndim == 2 else inside[..., None]
        setattr(out, name, np.where(m, a[sy, sx], empty).astype(a.dtype))
    out._next, out._groups = src._next, dict(src._groups)
    return out


def _sand(f: Canvas, q: Pose):
    """A heap of sand heaved up behind the body, and grains thrown up in
    arcs that are back under the floor by the end of their flight."""
    if q.mound > 0.02:
        m = q.mound
        f.ellipse(
            (q.mound_x, FLOOR + 3.0 - 2.0 * m),
            (6.0 + 18.0 * m, 1.5 + 7.0 * m),
            SAND,
            group="mound",
            outline=False,
            clip=~f.alpha,
        )
    if 0.0 <= q.spray <= 1.0:
        rng = random.Random(11)
        s = q.spray
        for k in range(22):
            x0 = q.spray_x + rng.uniform(-10.0, 10.0)
            vx = (x0 - q.spray_x) * rng.uniform(1.5, 3.5) + rng.uniform(-8.0, 8.0)
            top = rng.uniform(14.0, 46.0)
            r = rng.choice((1.0, 1.4, 1.8, 2.2)) * (1.0 - 0.4 * s)
            x = x0 + vx * s
            y = FLOOR - 1.0 - 4.0 * top * s * (1.0 - s)
            if y < FLOOR - 1.5 and 3.0 < x < CELL - 4.0:
                f.ellipse(
                    (x, y),
                    (r, r),
                    SAND,
                    group=f"grain{k}",
                    outline=False,
                    clip=~f.alpha,
                )


def draw(q: Pose) -> Canvas:
    f = _body(q)
    if q.dx or q.dy or q.rot:
        f = _moved(f, q)
    _sand(f, q)
    return f
