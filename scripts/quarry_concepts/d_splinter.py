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
"""

from __future__ import annotations

import math

from palette import (
    CRYSTAL_DIM,
    OUTLINE,
    RIM,
    RIM_STRENGTH,
    STONE,
    STONE_DEEP,
    STONE_DEEP_THIN,
    STONE_THIN,
    VOID,
    lit,
    spark,
)
from parts import cluster, mass, shard
from rig import Frame, capsule, ease_wave, ellipse, pulse, smooth

TITLE = "The Splinter"
HEIGHT_H = 0.6
CELL = 128
MID = 64.0
FLOOR = 127.0
FRAMES = 32
FPS = 24

# The four legs: where the foot stands, where the knee rides, and when in
# the loop that leg ticks. The near pair are listed second so they are drawn
# over the body.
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


def _leg(f, foot_x, knee_x, knee_y, lift, near, glow, i, sink):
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
    hip = (MID + (knee_x - MID) * 0.72, BACK + 2.0 - sink)
    knee = (knee_x, knee_y)
    foot = (foot_x, 126.0 - lift)
    ankle = (knee[0] + (foot[0] - knee[0]) * 0.62, knee[1] + (foot[1] - knee[1]) * 0.66)
    f.draw(capsule(hip, knee, 5.4, 3.2), STONE if near else STONE_DEEP, group=f"thigh{i}")
    f.draw(capsule(knee, ankle, 3.0, 2.0), STONE_THIN if near else STONE_DEEP_THIN, group=f"thigh{i}")
    ang = math.atan2(foot[1] - ankle[1], foot[0] - ankle[0])
    shard(
        f,
        ankle,
        ang,
        math.dist(ankle, foot),
        2.3 if near else 1.9,
        mat=lit(glow * 0.7) if near else CRYSTAL_DIM,
        group=f"shin{i}",
    )


def frame(t: float) -> Frame:
    f = Frame(rim_color=RIM, rim_strength=RIM_STRENGTH, outline=OUTLINE)

    # Twice the pace of everything else in the chapter: two bobs a loop, and
    # a core that flickers four times over the same stretch. The ceiling
    # clears `spark`'s 0.8 — held under it the core stepped no tier at all
    # and the one focal animation on the body never happened.
    bob = ease_wave(t, 2)
    glow = 0.34 + 0.58 * abs(ease_wave(t, 4))
    rise = 1.6 * bob

    # --- the far legs ---------------------------------------------------------
    for i, (fx, kx, ky, phase, near) in enumerate(LEGS):
        if near:
            continue
        _leg(f, fx, kx, ky - rise * 0.5, 4.5 * smooth(pulse(t, phase, 0.1)), False, glow, i, rise * 0.5)

    # --- the knot --------------------------------------------------------------
    # Low, wide and rounded: a boulder, not a thorax. Everything that makes
    # it an animal is in the legs.
    body = (MID + 2, BACK - rise)
    # Faceted, like every other mass in the chapter: an ellipse lit as a
    # sphere is a balloon, and the knot is the one piece of stone on this
    # body big enough to say what it is made of.
    mass(f, body, 17.5, 10.6, rot=-0.12, seed=1, group="knot", cuts=3)
    mass(f, (body[0] - 11, body[1] + 1), 10.5, 8.0, rot=0.2, seed=2, group="knot", cuts=2)
    # The seam it broke along, running up the back of the knot: short, blunt
    # shards held at one dim value. Lit with the core they were a second
    # lamp, higher and larger than it, and the body had no focal point.
    cluster(
        f,
        (body[0] - 4, body[1] - 5),
        [(-2.45, 6.0, 2.4), (-2.1, 7.5, 2.8), (-1.75, 5.5, 2.2)],
        mat=CRYSTAL_DIM,
        group="seam",
        spread=0.06 * bob,
    )

    # --- the near legs --------------------------------------------------------------
    for i, (fx, kx, ky, phase, near) in enumerate(LEGS):
        if not near:
            continue
        _leg(f, fx, kx, ky - rise, 6.0 * smooth(pulse(t, phase, 0.1)), True, glow, i, rise)

    # --- the face that is not a face ----------------------------------------------
    # One socket at the front of the knot, at the hero's knee, with the core
    # at the bottom of it. On a body 29 px tall in play this has to be the
    # one thing the eye finds, so nothing else on it is allowed to burn —
    # and it is drawn last, because the near legs root exactly where it sits.
    eye = (body[0] + 14, body[1] + 1)
    f.draw(ellipse(eye, 5.8, 5.0, rot=0.1), VOID, group="socket")
    f.draw(ellipse(eye, 3.0 + 1.4 * glow, 2.8 + 1.4 * glow), lit(glow), group="core")
    f.draw(ellipse(eye, 1.4, 1.3), spark(glow), group="core")
    return f


# The lit socket is what the edge marker shows: there is no head to use. It
# is given as the box's top-left corner, so it is the socket's centre less
# half the box.
HEAD_PX = (round(MID + 16) - 10, round(BACK + 1) - 10, 20)
