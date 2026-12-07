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

# Where the three shards turn: a ring round the CHEST, seen almost
# edge-on. Centred on the hands it swung 14 px clear of the body at its
# widest, which reads as a shot already in flight rather than as an idle,
# and nothing ever passed behind anything — the depth cue needs a trunk to
# hide behind to work at all.
ORBIT = (77.0, 95.0, 18.0, 5.0)
# The mouth of the broken skull, as angles from straight right. Past about
# -1.5 the opening turns upward and the head reads as a beak.
MOUTH = (-1.45, 0.75)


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
    # Brightness follows depth continuously. Stepping the material on the
    # pass switch snapped a shard a whole ramp tier at the moment it was
    # largest and most visible, six times a loop: flicker, not rotation.
    depth = (near + 1.0) / 2.0
    # each shard keeps its point to the turn, so the ring reads as turning
    # rather than as three spikes sliding sideways
    angle = a + math.pi / 2
    shard(
        f,
        (x, y),
        angle,
        9.0 * size,
        2.4 * size,
        mat=lit(glow * (0.55 + 0.45 * depth)),
        group=f"orbit{i}",
        seat=False,
    )


def _skull(f, hx, hy, skull_glow):
    """The broken skull: two pieces of stone with the break between them,
    and the light living in the break. Drawn as one closed ellipse with a
    lit socket in it, the head was a round bright blob centred in a round
    dark mass — which at 13 px across is one eye on a face, the thing the
    other two golems have and this one must not. Cleaved, the silhouette
    itself is notched, and the notch opens toward the player."""
    # The lower half, still seated on the neck.
    f.draw(ellipse((hx + 1, hy + 5.0), 7.0, 4.2, rot=0.1), STONE, group="jaw")
    # The crown, tipped back off the break, so the gap between the two
    # pieces opens forward into a wedge.
    f.draw(ellipse((hx - 1, hy - 5.0), 7.6, 4.6, rot=-0.26), STONE, group="crown")
    # The break: flat black at the back of it where the two pieces still
    # meet, the crystal burning out of the front.
    f.draw(ellipse((hx - 2, hy), 6.4, 2.6, rot=-0.1), VOID, group="break")
    f.draw(
        ellipse((hx + 1, hy + 0.5), 5.4 + 0.8 * skull_glow, 2.2 + 0.8 * skull_glow, rot=-0.12),
        lit(skull_glow),
        group="cup",
    )
    f.draw(ellipse((hx + 3, hy + 0.5), 1.6, 1.3), spark(skull_glow), group="cup")
    # What is left of the lid: one stub on each lip of the break, so the
    # crack reads as broken rather than as a hinge.
    for at, ang, length in (((hx + 6, hy - 4), -0.5, 6.5), ((hx + 6, hy + 5), 0.4, 5.5)):
        shard(f, at, ang, length, 2.4, mat=CRYSTAL_DIM, group="rim")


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
        (66 + sway * 0.3, 104 + sink * 0.5),
        (63, 124 + sink * 0.3),
        (66, 138),
        (6.4, 5.0, 4.0),
        mat=STONE_DEEP,
        group="far_leg",
    )
    f.draw(
        poly([(58, 137), (74, 135), (75, 143), (57, 143)], normal=(-0.1, -0.6, 0.8)),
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
    # Off the back of the skull and down the top of the spine, each blade
    # from its own root. Fanned from one point at 8:1 they merged into a
    # feathered mass and the body read as a man with a wing; the chapter's
    # crystal is a blunt plate, nearer 4:1, and discrete lumps in the
    # silhouette are what say "rock" rather than "feather".
    mane = lit(skull_glow * 0.6)
    for root, angle, length, half in (
        ((68, 68), 2.75, 17.0, 4.6),
        ((70, 74), 2.40, 26.0, 6.2),
        ((72, 80), 2.05, 21.0, 5.2),
        ((73, 87), 1.75, 14.0, 3.8),
    ):
        shard(
            f,
            (root[0] + sway * 1.2, root[1] + sink),
            angle + 0.06 * breath,
            length,
            half,
            mat=mane,
            group="mane",
        )

    # --- the body ----------------------------------------------------------------
    # Narrow the whole way: a trunk the width of a thigh, and shoulders that
    # are two knobs on it rather than a yoke.
    hip = (70 + sway * 0.4, 106 + sink * 0.5)
    shoulder = (73 + sway, 84 + sink)
    f.draw(capsule(hip, shoulder, 8.0, 9.0), STONE, group="trunk")
    # Kept small: rounded out behind the leg line it was a rump, and a rump
    # over a braced stance is the most human thing a silhouette can do.
    f.draw(ellipse((hip[0], hip[1] + 2), 6.0, 5.2), STONE, group="trunk")
    # One dim seam low on the hip. Every other golem in the chapter puts
    # some crystal below the waist; without it the bottom 45% of this one is
    # a featureless dark mass that downscales to trousers.
    cluster(
        f,
        (68 + sway * 0.4, 108 + sink * 0.5),
        [(1.35, 9.0, 2.6), (1.0, 6.0, 2.0)],
        mat=CRYSTAL_DIM,
        group="hip_seam",
    )
    f.draw(ellipse((shoulder[0] + 4, shoulder[1] + 1), 5.0, 4.4), STONE, group="shoulder")

    # --- the skull ------------------------------------------------------------------
    hx, hy = 76 + sway * 1.3, 70 + sink
    f.draw(capsule((shoulder[0], shoulder[1] - 2), (hx - 3, hy + 6), 5.6, 5.0), STONE, group="neck")
    # A seam at the throat, clear of the arm: the road the light takes from
    # the hands to the cup. On the sternum the near arm covered three
    # quarters of it and the rest was noise beside the core.
    cluster(
        f,
        (74 + sway, 86 + sink),
        [(-1.5, 7.0, 1.8), (-1.2, 5.0, 1.4)],
        mat=lit(glow * 0.7),
        group="throat",
    )
    _skull(f, hx, hy, skull_glow)

    # --- the near limbs ----------------------------------------------------------------
    limb(
        f,
        (74 + sway * 0.4, 106 + sink * 0.5),
        (79, 124 + sink * 0.3),
        (76, 138),
        (7.4, 5.6, 4.4),
        group="leg",
    )
    f.draw(
        poly([(68, 137), (85, 135), (86, 143), (67, 143)], normal=(-0.1, -0.6, 0.8), bulge=0.4),
        STONE,
        group="leg",
    )
    # The near arm, up and cupped under the core.
    hand = (86 + sway, 100 - 1.5 * breath)
    limb(f, (78 + sway, 86 + sink), (90 + sway, 98 + sink * 0.5), hand, (6.0, 4.6, 3.6), group="arm")
    f.draw(
        poly(
            [
                (hand[0] - 5, hand[1] - 3),
                (hand[0] + 4, hand[1] - 4),
                (hand[0] + 5, hand[1] + 2),
                (hand[0] - 4, hand[1] + 3),
            ],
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


# The broken skull is what the edge marker shows: the cup, and the first
# blade of the mane behind it.
HEAD_PX = (round(MID - 10), 58, 26)
