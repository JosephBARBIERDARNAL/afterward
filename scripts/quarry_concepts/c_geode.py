"""C — The Geode.

The chapter's range: a tall, thin golem whose head was broken open and never
closed, carrying a core in its cupped hands with three shards turning round
it. Where the Knapper and the Anvil are mass, this is the one body in the
Quarry you could knock over, and it should look it.

- no face at all. The skull is a cup of stone with the crystal burning in
  the bottom of it, and the opening is turned toward the player. The other
  two golems have a brow and a lit slit under it, which is a face; this has
  a hole, and a hole is what the chapter's one caster should be;
- the mane is the pack's own idea, kept whole: long shards off the back of
  the skull, sweeping down past the shoulders. It is the one place in the
  chapter where crystal is allowed to be most of a silhouette, and it is
  what reads from across a room;
- three shards turn round the chest, one turn a loop. Nothing else in the
  chapter moves on its own, so a thing with pieces in orbit is immediately
  the thing that fights from a distance — the player learns that before it
  ever throws one;
- the arms are held up and cupped, not hanging. A caster's hands are busy,
  and they are where the shot will come from;
- it is drawn narrow: one head wide at the shoulders where the Anvil is
  four. A room with both in it has a shape to shoot and a shape to run
  round.

The idle is one slow turn of the orbit and one breath under it. The core
swells and the cup in the skull answers it a beat later, the mane drifts
with the sway, and the knees give a little as the weight settles — the
whole body yields where the other two resist.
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
from parts import cluster, limb, shard
from rig import Frame, capsule, ease_wave, ellipse, poly, pulse, smooth

TITLE = "The Geode"
HEIGHT_H = 1.2
CELL = 144
MID = 72.0
FLOOR = 143.0
FRAMES = 56
FPS = 24

# Where the three shards turn: a ring round the chest, seen almost
# edge-on, so it reads as an orbit and not as a halo.
ORBIT = (88.0, 96.0, 16.0, 6.0)


def _orbit_shard(f, i: int, t: float, glow: float, front: bool):
    """One of the three, at its place on the ring. The near half of the turn
    is drawn over the body and a quarter larger, the far half behind it and
    dimmer: that difference is the whole of the illusion."""
    cx, cy, rx, ry = ORBIT
    a = math.tau * (t + i / 3.0)
    near = math.sin(a)
    if (near > 0) != front:
        return
    x, y = cx + rx * math.cos(a), cy + ry * near
    size = 1.0 + 0.3 * near
    # each shard keeps its point to the turn, so the ring reads as turning
    # rather than as three spikes sliding sideways
    angle = a + math.pi / 2
    shard(
        f,
        (x, y),
        angle,
        9.0 * size,
        2.4 * size,
        mat=lit(glow if front else glow * 0.55),
        group=f"orbit{i}",
        seat=False,
    )


def frame(t: float) -> Frame:
    f = Frame(rim_color=RIM, rim_strength=RIM_STRENGTH, outline=OUTLINE)

    breath = ease_wave(t, 1)
    # The skull's cup answers the core a fifth of a loop later: the light is
    # drawn up out of the hands and into the head, which is the shot being
    # made.
    glow = 0.35 + 0.45 * smooth(pulse(t, 0.4, 0.3))
    skull_glow = 0.3 + 0.5 * smooth(pulse(t, 0.6, 0.3))
    sway = 1.6 * breath
    sink = 1.2 * breath

    # --- the far half of the orbit --------------------------------------------
    for i in range(3):
        _orbit_shard(f, i, t, glow, front=False)

    # --- the far limbs ---------------------------------------------------------
    limb(
        f,
        (64 + sway * 0.3, 108 + sink * 0.5),
        (60, 126 + sink * 0.3),
        (62, 139),
        (6.4, 5.0, 4.0),
        mat=STONE_DEEP,
        group="far_leg",
    )
    f.draw(
        poly([(54, 136), (72, 134), (73, 143), (53, 143)], normal=(-0.1, -0.6, 0.8)),
        STONE_DEEP,
        group="far_leg",
    )
    limb(
        f,
        (66 + sway * 0.8, 84 + sink),
        (72 + sway, 100 + sink * 0.6),
        (82 + sway, 102 - 1.5 * breath),
        (5.4, 4.2, 3.4),
        mat=STONE_DEEP_THIN,
        group="far_arm",
    )

    # --- the mane ---------------------------------------------------------------
    # Off the back of the skull, sweeping down past the shoulder blades. The
    # longest shard is as long as the torso: this is the one place the
    # crystal is allowed to out-mass the stone.
    nape = (70 + sway * 1.2, 76 + sink)
    cluster(
        f,
        nape,
        [
            (2.5, 26.0, 3.4),
            (2.25, 30.0, 3.8),
            (2.0, 25.0, 3.2),
            (1.75, 18.0, 2.6),
        ],
        mat=lit(skull_glow * 0.6),
        group="mane",
        spread=0.1 * breath,
    )

    # --- the body ----------------------------------------------------------------
    # Narrow the whole way: a trunk the width of a thigh, and shoulders that
    # are two knobs on it rather than a yoke.
    hip = (70 + sway * 0.4, 110 + sink * 0.5)
    shoulder = (73 + sway, 84 + sink)
    f.draw(capsule(hip, shoulder, 8.0, 9.0), STONE, group="trunk")
    f.draw(ellipse((hip[0], hip[1] + 3), 7.5, 6.5), STONE, group="trunk")
    f.draw(ellipse((shoulder[0] + 4, shoulder[1] + 1), 5.0, 4.4), STONE, group="shoulder")
    # A seam of crystal up the sternum, running from the hands to the
    # throat: the light has a road from the core to the skull.
    cluster(
        f,
        (78 + sway, 100 + sink * 0.5),
        [(-1.5, 9.0, 1.8), (-1.3, 6.0, 1.4)],
        mat=lit(glow * 0.7),
        group="sternum",
    )

    # --- the skull ------------------------------------------------------------------
    # A cup, broken open toward the player: stone round the back and the
    # sides, flat black inside it, and the crystal burning in the bottom.
    hx, hy = 76 + sway * 1.3, 70 + sink
    f.draw(capsule((shoulder[0], shoulder[1] - 2), (hx - 3, hy + 6), 5.6, 5.0), STONE, group="neck")
    f.draw(ellipse((hx, hy), 9.5, 9.0, rot=0.15), STONE, group="skull")
    f.draw(ellipse((hx + 2.5, hy + 1), 6.5, 6.0, rot=0.15), VOID, group="skull")
    f.draw(ellipse((hx + 3, hy + 2), 3.2 + 1.2 * skull_glow, 3.0 + 1.2 * skull_glow), lit(skull_glow), group="cup")
    f.draw(ellipse((hx + 3, hy + 2), 1.3, 1.2), spark(skull_glow), group="cup")
    # The broken rim: three stubs of crystal round the opening, what is left
    # of whatever closed over it.
    for ang in (-1.9, -0.9, 1.4):
        shard(f, (hx + 5.5 * math.cos(ang), hy + 5.5 * math.sin(ang)), ang, 5.0, 1.8, mat=CRYSTAL_DIM, group="rim")

    # --- the near limbs ----------------------------------------------------------------
    limb(
        f,
        (74 + sway * 0.4, 110 + sink * 0.5),
        (80, 126 + sink * 0.3),
        (76, 139),
        (7.4, 5.6, 4.4),
        group="leg",
    )
    f.draw(
        poly([(68, 136), (88, 134), (89, 143), (67, 143)], normal=(-0.1, -0.6, 0.8), bulge=0.4),
        STONE,
        group="leg",
    )
    # The near arm, up and cupped under the core: the elbow stays out, so
    # there is a gap of room between the arm and the body for the orbit to
    # pass through.
    hand = (86 + sway, 100 - 1.5 * breath)
    limb(f, (78 + sway, 86 + sink), (90 + sway, 98 + sink * 0.5), hand, (6.0, 4.6, 3.6), group="arm")
    f.draw(
        poly(
            [(hand[0] - 5, hand[1] - 3), (hand[0] + 4, hand[1] - 4), (hand[0] + 5, hand[1] + 2), (hand[0] - 4, hand[1] + 3)],
            normal=(0.2, -0.5, 0.84),
            bulge=0.4,
        ),
        STONE_THIN,
        group="hand",
    )

    # --- the core, and the near half of the orbit -----------------------------------------
    # Held a little above the hands, never touching them: a stone that is
    # carried looks like luggage, one that floats looks like a shot waiting
    # to be thrown.
    core = (86 + sway, 93 - 2.0 * breath)
    f.draw(ellipse(core, 3.6 + 1.2 * glow, 3.4 + 1.2 * glow), lit(glow), group="core")
    f.draw(ellipse(core, 1.8, 1.7), spark(glow), group="core")
    for i in range(3):
        _orbit_shard(f, i, t, glow, front=True)
    return f


# The broken skull is what the edge marker shows: the cup and the first of
# the mane behind it.
HEAD_PX = (round(MID - 4), 56, 26)
