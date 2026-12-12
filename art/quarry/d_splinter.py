"""D — The Splinter.

The fourth is not in the reference sheet, and it is not meant to be. Three
golems that all stand on two legs are three of the same thing at play size,
however different their shoulders are; Lantern Marsh learned that and
answered it with the reed stilt. This is the Quarry's answer: a knot of
black stone the size of a dog, carried on four legs that are crystal all
the way from the knee down, with one lit core at the front of it.

- it is a piece of the others. Read it as a hand that came off an Anvil and
  kept going, or as the first thing the seam grows before it has enough
  stone to stand a body up. Either way the material is the chapter's own,
  so a new silhouette costs the chapter nothing;
- the knees ride ABOVE the back, the way a spider's do, so the body reads
  as cocked standing still. Nothing else in the Quarry is sprung;
- the shins are crystal: the brightest, thinnest thing in the chapter,
  which is both why it reads across a room and why the player should
  believe it breaks. It carries less ink than anything else here;
- the core is at the front, low, at the hero's knee. The Anvil's is at
  chest height. A room with both tells the player where to look by how
  high the light is;
- no head. A thing with no face and four legs is vermin, and vermin is
  what the chapter needs between its three monuments.

The idle runs at twice everything else's pace: the knot bobs on the
springs, the legs tick over one at a time without the body going anywhere,
and the core flickers up and down. Beside the Anvil's one slow breath it
should look like something that has already decided to move.

Its moves keep that pace. It crawls with the legs going over in pairs on
the diagonal, the way four legs actually carry a body; it attacks by
gathering onto the back pair and throwing itself forward so the two front
shins go in first; and it dies by having its legs go out from under it, the
knot dropping flat on the floor with the socket going dark.
"""

from __future__ import annotations

import math
from dataclasses import dataclass

from art.joints import limb
from art.motion import ease_wave, pulse, smooth
from tinyworld import Canvas, Style

from .palette import (
    OUTLINE,
    RIM,
    RIM_STRENGTH,
    STONE,
    STONE_DEEP,
    STONE_DEEP_THIN,
    STONE_THIN,
    VOID,
    dull,
    lit,
    spark,
)
from .parts import cluster, mass, shard
from .space import space

TITLE = "The Splinter"
HEIGHT_H = 0.6
CELL = 128
MID = 64.0
FLOOR = 127.0

CLIPS = {
    "idle": (32, 24.0, True),
    "walk": (24, 24.0, True),
    "attack": (14, 24.0, False),
    "jump": (6, 24.0, False),
    "fall": (6, 24.0, False),
    "hurt": (5, 24.0, False),
    "dead": (20, 24.0, False),
    "turn_in": (8, 24.0, False),
    "turn_out": (8, 24.0, False),
}
# The two front shins go in here, at the end of the throw.
STRIKE_FRAMES = {"attack": 7}

FRAMES = CLIPS["idle"][0]
FPS = CLIPS["idle"][1]

# The four legs: where the foot stands, where the knee rides, and when in
# the loop that leg ticks. The near pair are listed second so they are drawn
# over the body. The two phases are a half apart within each diagonal pair,
# which is the gait a four-legged body actually uses.
LEGS = [
    # (foot x, knee x, knee y, phase, near)
    (52.0, 53.0, 95.0, 0.55, False),
    (78.0, 76.0, 93.0, 0.05, False),
    (40.0, 50.0, 92.0, 0.30, True),
    (90.0, 80.0, 90.0, 0.80, True),
]
# How high the knot's back rides. The knees stand above it, as a spider's
# do, but only just: drawn lower, the silhouette's top edge became a valley
# between two peaks, which is the most recognisable wing shape in 2D and is
# what the body used to read as.
BACK = 101.0
# Each leg's thigh and shank at rest (`art/joints.py`): posed by where the
# knee and foot go, a leg bends rather than stretches.
LEG_LENGTHS = [
    (
        math.dist((MID + (kx - MID) * 0.72, BACK + 2.0), (kx, ky)),
        math.dist((kx, ky), (fx, 126.0)),
    )
    for fx, kx, ky, _, _ in LEGS
]


@dataclass
class Pose:
    """Where the Splinter is, in the terms the drawing uses."""

    bob: float = 0.0  # the knot on its springs, -1 to 1
    glow: float = 0.4  # the socket, 0 to 1
    gait: float = -1.0  # the walk's phase, or -1 for a body going nowhere
    tick: float = 0.0  # the idle's one-leg-at-a-time twitch, 0 to 1
    gather: float = 0.0  # weight back onto the hind pair, 0 to 1
    lunge: float = 0.0  # and thrown forward, 0 to 1
    air: float = 0.0  # off the floor, in pixels
    tuck: float = 0.0  # legs folded under it, 0 to 1
    recoil: float = 0.0
    down: float = 0.0  # legs gone, knot flat on the floor, 0 to 1


def pose_at(clip: str, i: int) -> Pose:
    n, _, loops = CLIPS[clip]
    t = i / n if loops else i / max(1, n - 1)
    if clip == "idle":
        # Twice the pace of everything else in the chapter: two bobs a loop,
        # and a core that flickers four times over the same stretch. The
        # ceiling clears `spark`'s 0.8 — held under it the core stepped no
        # tier at all and the one focal animation on the body never happened.
        return Pose(
            bob=ease_wave(t, 2), glow=0.34 + 0.58 * abs(ease_wave(t, 4)), tick=t
        )
    if clip == "walk":
        # A crawl: each leg swings through on its own phase, which the gait
        # reads off `LEGS`. The knot stays low and rides on the springs.
        return Pose(
            gait=t, bob=0.7 * ease_wave(t, 2), glow=0.4 + 0.3 * abs(ease_wave(t, 4))
        )
    if clip == "attack":
        # It gathers onto the hind pair, then throws the whole knot forward
        # so the two front shins arrive together. There is no head to bite
        # with: the legs are the weapon, which is also why it dies to two
        # hits.
        strike = STRIKE_FRAMES["attack"] / (n - 1)
        wind = strike * 0.6
        if t <= wind:
            k = smooth(t / wind)
            return Pose(gather=k, bob=-0.6 * k, glow=0.4 + 0.5 * k, tick=0.4)
        if t <= strike:
            k = smooth((t - wind) / (strike - wind))
            return Pose(gather=1.0 - k, lunge=k, bob=0.8 * k, glow=0.92, tick=0.4)
        k = smooth((t - strike) / (1 - strike))
        return Pose(lunge=1.0 - k, bob=0.8 * (1 - k), glow=0.92 - 0.5 * k, tick=0.4)
    if clip == "jump":
        k = smooth(t)
        return Pose(tuck=k, air=20.0 * k, bob=-0.5 + 1.2 * k, glow=0.5 + 0.4 * k)
    if clip == "fall":
        k = smooth(t)
        return Pose(tuck=0.6 * (1 - k), air=16.0 * (1 - k), bob=0.4 * (1 - k), glow=0.5)
    if clip in ("turn_in", "turn_out"):
        # Onto a new face, the game pivoting the whole body on its feet: the
        # legs keep crawling through it. Into a corner the weight sinks back
        # onto the hind pair while the front shins climb the face rising
        # ahead; round an edge they are thrown on out over it and the knot
        # dips after them.
        k = math.sin(math.pi * t)
        glow = 0.42 + 0.25 * k
        if clip == "turn_in":
            return Pose(gait=t, gather=0.45 * k, bob=0.4 * k, glow=glow)
        return Pose(gait=t, lunge=0.4 * k, bob=-0.6 * k, glow=glow)
    if clip == "hurt":
        return Pose(recoil=1.0 - t, bob=-0.8 * (1 - t), glow=0.92 - 0.4 * t)
    # Dead: the legs go out from under it and the knot drops flat. There is
    # nothing of it big enough to topple.
    k = smooth(t)
    return Pose(
        down=k, bob=-1.0 * k, glow=max(0.0, 0.85 - 1.5 * smooth(min(1.0, t * 1.4)))
    )


def _leg(f, foot_x, knee_x, lift, near, glow, i, sink, shove, q):
    """One leg: a stone thigh up to a knee that rides above the back, a
    stone shank down from it, and only the last third — the tarsus — cut
    from crystal.

    All-crystal from the knee down it was a 38 px needle 2 px wide: not a
    shard but a streak of rain, tapering to a point that never touched the
    floor, and a quarter of the body's ink was saturated blue. The pack's
    own crystal is a short broad wedge seated in stone, and so is this.
    """
    # The hip sits out at the knot's edge, not buried in the middle of its
    # back: rooted inboard the near thighs slashed across the mass and cut
    # it into fragments.
    front = foot_x > MID
    # Going down, every leg splays outward and folds flat; lunging, the
    # front pair reach and the back pair drive.
    reach = 9.0 * q.lunge * (1.0 if front else -0.4) - 7.0 * q.gather * (
        1.0 if front else 0.0
    )
    splay = 16.0 * q.down * (1.0 if front else -1.0)
    # The hip rides the knot wherever it goes. The knee is worked out, and
    # it bends out the way the leg points: the thigh stands up off the hip
    # and the shank comes back down past it, so the knee it was posed at lay
    # on the line from hip to foot and the leg could not tell its sides.
    hip = (MID + (knee_x - MID) * 0.72 + shove, BACK + 2.0 - sink - q.air)
    thigh, shank = LEG_LENGTHS[i]
    foot = (foot_x + reach + splay, 126.0 - lift - q.air * 0.2)
    knee, foot = limb(
        hip,
        (hip[0] + (20.0 if front else -20.0), hip[1]),
        foot,
        thigh,
        shank,
    )
    ankle = (knee[0] + (foot[0] - knee[0]) * 0.64, knee[1] + (foot[1] - knee[1]) * 0.64)
    f.capsule(
        hip, knee, 5.4, STONE if near else STONE_DEEP, end_radius=3.2, group=f"thigh{i}"
    )
    f.capsule(
        knee,
        ankle,
        3.0,
        STONE_THIN if near else STONE_DEEP_THIN,
        end_radius=2.0,
        group=f"thigh{i}",
    )
    ang = math.atan2(foot[1] - ankle[1], foot[0] - ankle[0])
    shard(
        f,
        ankle,
        ang,
        math.dist(ankle, foot),
        2.3 if near else 1.9,
        mat=lit(glow * 0.7) if near else dull(),
        group=f"shin{i}",
    )


def _lift(q: Pose, phase: float, near: bool) -> float:
    """How far this leg is off the floor. In a walk every leg swings through
    on its own phase; standing, one ticks at a time; dead, none of them
    lifts at all."""
    if q.down:
        return 0.0
    if q.gait >= 0.0:
        return 9.0 * max(0.0, ease_wave((q.gait - phase) % 1.0, 1, 0.25))
    base = (6.0 if near else 4.5) * smooth(pulse(q.tick, phase, 0.1))
    return base + 9.0 * q.tuck + 5.0 * q.lunge * (1.0 if phase in (0.05, 0.80) else 0.0)


def draw(q: Pose) -> Canvas:
    f = Canvas(
        size=space.size,
        style=Style(rim=RIM, rim_strength=RIM_STRENGTH, outline=OUTLINE),
    )

    glow = q.glow
    rise = 1.6 * q.bob - 3.0 * q.gather - 14.0 * q.down
    shove = 8.0 * q.lunge - 5.0 * q.gather - 4.0 * q.recoil

    # --- the far legs ---------------------------------------------------------
    for i, (fx, kx, _, phase, near) in enumerate(LEGS):
        if near:
            continue
        _leg(
            f,
            fx,
            kx,
            _lift(q, phase, False),
            False,
            glow,
            i,
            rise * 0.5,
            shove,
            q,
        )

    # --- the knot --------------------------------------------------------------
    # Low, wide and rounded: a boulder, not a thorax. Everything that makes
    # it an animal is in the legs. Faceted, like every other mass in the
    # chapter: an ellipse lit as a sphere is a balloon, and the knot is the
    # one piece of stone on this body big enough to say what it is made of.
    body = (MID + 2 + shove, BACK - rise - q.air)
    mass(
        f,
        body,
        17.5,
        10.6,
        rot=-0.12 + 0.2 * q.lunge - 0.15 * q.down,
        seed=1,
        group="knot",
        cuts=3,
    )
    mass(
        f, (body[0] - 11, body[1] + 1), 10.5, 8.0, rot=0.2, seed=2, group="knot", cuts=2
    )
    # The seam it broke along, running up the back of the knot: short, blunt
    # shards held at one dim value. Lit with the core they were a second
    # lamp, higher and larger than it, and the body had no focal point.
    cluster(
        f,
        (body[0] - 4, body[1] - 5),
        [(-2.45, 6.0, 2.4), (-2.1, 7.5, 2.8), (-1.75, 5.5, 2.2)],
        mat=dull(),
        group="seam",
        spread=0.06 * q.bob,
    )

    # --- the near legs --------------------------------------------------------------
    for i, (fx, kx, _, phase, near) in enumerate(LEGS):
        if not near:
            continue
        _leg(f, fx, kx, _lift(q, phase, True), True, glow, i, rise, shove, q)

    # --- the face that is not a face ----------------------------------------------
    # One socket at the front of the knot, at the hero's knee, with the core
    # at the bottom of it. On a body 29 px tall in play this has to be the
    # one thing the eye finds, so nothing else on it is allowed to burn —
    # and it is drawn last, because the near legs root exactly where it sits.
    eye = (body[0] + 14, body[1] + 1)
    f.ellipse(eye, (5.8, 5.0), VOID, rotation=0.1, group="socket")
    if glow > 0.02:
        f.ellipse(eye, (3.0 + 1.4 * glow, 2.8 + 1.4 * glow), lit(glow), group="core")
        f.ellipse(eye, (1.4, 1.3), spark(glow), group="core")
    return f


def frame(t: float) -> Canvas:
    """What the preview plays: the idle, by phase."""
    return draw(pose_at("idle", int(t * FRAMES) % FRAMES))


# The lit socket is what the edge marker shows: there is no head to use. It
# is given as the box's top-left corner, so it is the socket's centre less
# half the box.
HEAD_PX = (round(MID + 16) - 10, round(BACK + 1) - 10, 20)
