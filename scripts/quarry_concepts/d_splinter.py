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
    STONE_DEEP_THIN,
    STONE_THIN,
    VOID,
    lit,
    spark,
)
from parts import cluster, shard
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
    (52.0, 48.0, 92.0, 0.55, False),
    (78.0, 80.0, 90.0, 0.05, False),
    (40.0, 44.0, 88.0, 0.30, True),
    (90.0, 86.0, 86.0, 0.80, True),
]


def _leg(f, foot_x, knee_x, knee_y, lift, near, glow, i):
    """One leg: a short stone thigh up to a knee that rides above the back,
    and a crystal shin down to a point on the floor."""
    hip = (MID + (knee_x - MID) * 0.3, 104.0)
    knee = (knee_x, knee_y)
    foot = (foot_x, 126.0 - lift)
    f.draw(
        capsule(hip, knee, 4.2, 2.8),
        STONE_THIN if near else STONE_DEEP_THIN,
        group=f"thigh{i}",
    )
    ang = math.atan2(foot[1] - knee[1], foot[0] - knee[0])
    shard(
        f,
        knee,
        ang,
        math.dist(knee, foot),
        1.5 if near else 1.2,
        mat=lit(glow * 0.7) if near else CRYSTAL_DIM,
        group=f"shin{i}",
        seat=False,
    )


def frame(t: float) -> Frame:
    f = Frame(rim_color=RIM, rim_strength=RIM_STRENGTH, outline=OUTLINE)

    # Twice the pace of everything else in the chapter: two bobs a loop, and
    # a core that flickers four times over the same stretch.
    bob = ease_wave(t, 2)
    glow = 0.4 + 0.4 * abs(ease_wave(t, 4))
    rise = 1.6 * bob

    # --- the far legs ---------------------------------------------------------
    for i, (fx, kx, ky, phase, near) in enumerate(LEGS):
        if near:
            continue
        _leg(f, fx, kx, ky - rise * 0.5, 4.0 * smooth(pulse(t, phase, 0.1)), False, glow, i)

    # --- the knot --------------------------------------------------------------
    # Low, wide and rounded: a boulder, not a thorax. Everything that makes
    # it an animal is in the legs.
    body = (MID + 2, 104 - rise)
    f.draw(ellipse(body, 16.0, 9.5, rot=-0.12), STONE, group="knot")
    f.draw(ellipse((body[0] - 10, body[1] + 1), 9.0, 7.0, rot=0.2), STONE, group="knot")
    # The seam it broke along, running up the back of the knot: short, blunt
    # shards, nothing like the Geode's mane.
    cluster(
        f,
        (body[0] - 4, body[1] - 5),
        [(-2.45, 9.0, 2.4), (-2.1, 11.0, 2.8), (-1.75, 8.0, 2.2)],
        mat=lit(glow * 0.75),
        group="seam",
        spread=0.06 * bob,
    )
    # A couple of stubs down the flank, so the near side is not bare stone.
    for dx, ang in ((4.0, -1.1), (10.0, -0.7)):
        shard(f, (body[0] + dx, body[1] - 6), ang, 5.0, 1.6, mat=CRYSTAL_DIM, group="stub")

    # --- the face that is not a face ----------------------------------------------
    # One socket at the front of the knot, at the hero's knee, with the core
    # at the bottom of it.
    eye = (body[0] + 12, body[1] + 2)
    f.draw(ellipse(eye, 5.0, 4.2, rot=0.1), VOID, group="socket")
    f.draw(ellipse(eye, 2.6 + 0.9 * glow, 2.4 + 0.9 * glow), lit(glow), group="core")
    f.draw(ellipse(eye, 1.1, 1.0), spark(glow), group="core")

    # --- the near legs --------------------------------------------------------------
    for i, (fx, kx, ky, phase, near) in enumerate(LEGS):
        if not near:
            continue
        _leg(f, fx, kx, ky - rise, 5.0 * smooth(pulse(t, phase, 0.1)), True, glow, i)
    return f


# The lit socket is what the edge marker shows: there is no head to use.
HEAD_PX = (round(MID + 4), 92, 20)
