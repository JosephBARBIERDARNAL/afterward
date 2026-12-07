"""B — The Anvil.

The chapter's weight: a head and a half taller than the hero, twice as wide
across the shoulders, and the only body in the Quarry that was ever worked.
The Knapper is what the stone grew by itself; this is what somebody cut out
of it and set going, and it carries the chisel marks — dressed slabs across
the shoulders and the chest, square where everything else in the chapter is
worn round.

- the silhouette is the Knapper's turned upside down: wide at the top,
  narrow at the hips, planted on two short columns. Two bodies that lean
  opposite ways tell each other apart at any size, which four upright
  golems never would;
- the pauldrons are crystal grown THROUGH the dressed slabs rather than
  perched on them, so the chapter's rule — stone first, the lit seam
  running out of it — holds on the one body big enough to break it;
- the near arm ends in a maul that is the arm: stone fused round a crystal
  wedge, no grip, no haft. It is carried low and slightly behind, so the
  wind-up has somewhere to come from;
- the chest core is the tell. It is the one thing on the body brighter than
  the pauldrons, it sits at the hero's own head height, and it burns up as
  the thing loads: a tank with a lamp on it is a tank the player knows how
  to read;
- the head is small and sunk between the slabs. A big head on a big body is
  a cartoon; a small one makes the shoulders look like what they weigh.

The idle is one breath over two and a half seconds and almost nothing else.
The mass settles and lifts, the maul swings a pixel or two late behind it,
the core and the pauldrons come up together on the breath, and the head
turns a few degrees as if it had heard something and decided it was nothing.
"""

from __future__ import annotations

from palette import (
    CRYSTAL,
    CRYSTAL_DIM,
    DRESSED,
    EYE,
    OUTLINE,
    RIM,
    RIM_STRENGTH,
    STONE,
    STONE_DEEP,
    VOID,
    lit,
    spark,
)
from parts import cluster, limb, shard
from rig import Frame, capsule, ease_wave, ellipse, poly, pulse, smooth

TITLE = "The Anvil"
HEIGHT_H = 1.35
CELL = 176
MID = 88.0
FLOOR = 175.0
FRAMES = 60
FPS = 24


def frame(t: float) -> Frame:
    f = Frame(rim_color=RIM, rim_strength=RIM_STRENGTH, outline=OUTLINE)

    # One breath a loop, and a weight shift that takes the whole of it: this
    # thing does not fidget.
    breath = ease_wave(t, 1)
    # The maul follows the body a sixth of a loop late — it is the heaviest
    # thing on the heaviest body, so it arrives last.
    drag = ease_wave(t, 1, -0.17)
    # The head turns in the half of the loop the core's swell has left
    # empty, so there is never a stretch where nothing at all is happening.
    turn = smooth(pulse(t, 0.78, 0.18))
    # The core alone. Nothing else on the body steps a material tier: five
    # crystals flipping together is a blink, and the one thing the player is
    # told to watch has to be the one thing that moves. The floor stays over
    # `lit`'s 0.3 so the ring never drops to CRYSTAL_DIM, and the ceiling
    # clears `spark`'s 0.8 so the centre actually reaches EYE_HOT.
    glow = 0.34 + 0.58 * smooth(pulse(t, 0.3, 0.45))

    # Whole pixels. At 48 px to the H a 1.8 px settle never crosses a pixel
    # boundary: it only crawls the shading bands, which is shimmer, not
    # breathing. A 2 px step is a body that moved.
    sink = round(1.8 * breath)
    sway = round(1.4 * breath)

    hip = (88 + sway * 0.4, 142 + sink * 0.5)
    shoulder = (90 + sway, 108 + sink)
    # The head is placed up here because the neck has to be drawn UNDER the
    # chest slab: drawn over it, it bites a round hole out of the one square
    # plane on the body.
    hx, hy = 99 + sway + 4.0 * turn, 94 + sink

    # --- the far leg and the far arm ----------------------------------------
    limb(f, (78, 140 + sink * 0.5), (72, 158), (74, 170), (10.0, 8.0, 7.0), mat=STONE_DEEP, group="far_leg")
    f.draw(
        poly([(60, 166), (82, 164), (83, 175), (59, 175)], normal=(-0.1, -0.6, 0.8)),
        STONE_DEEP,
        group="far_leg",
    )
    # Tucked against the trunk. Hung out at full width it was the widest
    # thing on the body, at thigh height — which drew the wedge upside down.
    limb(
        f,
        (74 + sway * 0.6, 112 + sink),
        (69 + sway * 0.4, 134 + sink * 0.6),
        (74 + sway * 0.3, 152),
        (8.0, 6.4, 5.6),
        mat=STONE_DEEP,
        group="far_arm",
        knuckle=2.0,
    )

    # --- the far pauldron ------------------------------------------------------
    # Behind the body, so the two slabs never read as a symmetrical pair of
    # wings: this one is smaller, its shards sweep inward, and it holds two
    # to the near one's three. Cut from the same dressed stone, though —
    # STONE_DEEP on a slab this size is a black card with a flare floating
    # off it.
    px, py = 72 + sway * 0.8, 102 + sink
    f.draw(
        poly(
            [(px - 12, py - 6), (px + 10, py - 9), (px + 12, py + 7), (px - 11, py + 9)],
            normal=(0.2, -0.45, 0.87),
            bulge=0.45,
        ),
        STONE,
        group="far_pauldron",
    )
    cluster(
        f,
        (px - 2, py - 6),
        [(-2.5, 13.0, 3.6), (-2.05, 10.0, 3.0)],
        mat=CRYSTAL_DIM,
        group="far_pauldron",
    )

    # --- the body ------------------------------------------------------------
    # A wedge: the shoulder slabs carry the width, the waist is barely wider
    # than a thigh. Everything above the belt overhangs everything below it.
    f.draw(capsule(hip, shoulder, 12.0, 17.0), STONE, group="trunk")
    f.draw(ellipse((hip[0], hip[1] + 4), 13.0, 10.0), STONE, group="trunk")
    f.draw(capsule((hx - 7, hy + 11), (hx - 3, hy + 3), 7.0, 6.0), STONE, group="neck")
    # The chest, a dressed slab set into the trunk: flat, square-cornered,
    # and the only plane on the body the light sits on evenly. It is the
    # frame that tells the player the core is a socket in worked stone, so
    # it has to survive as a square.
    cx, cy = 98 + sway, 124 + sink
    f.draw(
        poly(
            [(cx - 16, cy - 15), (cx + 8, cy - 13), (cx + 9, cy + 9), (cx - 15, cy + 11)],
            normal=(0.3, -0.25, 0.92),
            bulge=0.35,
        ),
        DRESSED,
        group="chest",
    )
    # The core, sunk into it: a socket of flat black with the crystal
    # burning in the bottom of it.
    f.draw(ellipse((cx - 3, cy), 6.0, 6.4), VOID, group="chest")
    f.draw(ellipse((cx - 3, cy), 3.6 + 0.8 * glow, 4.0 + 0.8 * glow), lit(glow), group="core")
    f.draw(ellipse((cx - 3, cy), 1.4, 1.6), spark(glow), group="core")

    # --- the head --------------------------------------------------------------
    # Small, sunk between the slabs, and turning: a wedge of raw stone with
    # two horn shards off the back of it and one lit band for a face.
    for ang, length in ((-2.45, 12.0), (-2.1, 9.0)):
        shard(f, (hx - 6, hy - 3), ang, length, 2.4, mat=CRYSTAL_DIM, group="horn")
    f.draw(ellipse((hx, hy), 9.0, 7.5, rot=0.2), STONE, group="head")
    f.draw(
        poly(
            [(hx - 8, hy - 4), (hx + 8, hy - 1), (hx + 8, hy + 2), (hx - 7, hy + 1)],
            normal=(0.2, -0.7, 0.68),
            bulge=0.3,
        ),
        DRESSED,
        group="head",
    )
    f.draw(ellipse((hx + 2, hy + 3.5), 6.5, 2.6), VOID, group="head")
    f.draw(ellipse((hx + 2, hy + 3.5), 4.6, 1.2), EYE, group="eye")

    # --- the near leg ----------------------------------------------------------
    limb(f, (94 + sway * 0.4, 142 + sink * 0.5), (100, 158), (98, 170), (11.0, 8.6, 7.2), group="leg")
    f.draw(
        poly([(88, 165), (114, 163), (115, 175), (87, 175)], normal=(-0.1, -0.6, 0.8), bulge=0.4),
        STONE,
        group="leg",
    )

    # --- the near pauldron and the maul arm --------------------------------------
    # On the shoulder line and outboard of it. Dropped to chest height it
    # sat beside the chest slab — two dressed plates of one value, side by
    # side, which is the whole of why the middle of this body used to be a
    # pile.
    qx, qy = 123 + sway * 1.2, 104 + sink
    f.draw(
        poly(
            [(qx - 14, qy - 7), (qx + 10, qy - 10), (qx + 12, qy + 8), (qx - 13, qy + 10)],
            normal=(0.2, -0.45, 0.87),
            bulge=0.45,
        ),
        DRESSED,
        group="pauldron",
    )
    cluster(
        f,
        (qx - 2, qy - 7),
        # Thrown up and OUT, clear of the face: the far slab's shards sweep
        # inward and this one's outward, so the two read as a crown opening
        # off the shoulders with the head visible between them.
        [(-1.45, 18.0, 4.4), (-1.05, 15.0, 3.8), (-0.7, 10.0, 3.0)],
        mat=CRYSTAL,
        group="pauldron",
    )
    # The whole arm is the weapon: shoulder to elbow is stone, elbow to the
    # head of it is stone fused round a crystal wedge. It is carried clear
    # of the floor, which is both where a swing starts and the only way the
    # sixth-of-a-loop `drag` has anywhere to show.
    elbow = (128 + sway * 1.2 + 1.5 * drag, 138 + sink * 0.7)
    wrist = (124 + 2.5 * drag, 152 + sink * 0.4)
    limb(f, (122 + sway * 1.2, 112 + sink), elbow, wrist, (10.0, 8.0, 7.0), group="arm")
    mx, my = wrist[0] + 2, wrist[1] + 10
    f.draw(ellipse((mx, my), 13.0, 11.5, rot=0.15), STONE, group="maul")
    f.draw(
        poly(
            [(mx - 10, my - 7), (mx + 9, my - 5), (mx + 10, my + 4), (mx - 9, my + 6)],
            normal=(0.35, -0.3, 0.89),
            bulge=0.4,
        ),
        DRESSED,
        group="maul",
    )
    # The wedge through it: stone fused round crystal, so the stone has to
    # out-mass it. Lit to the core's tier it was a second lamp at the height
    # the player's own blows land, and the core had to share its one job.
    # One wedge, not two — a pair of them on a round mass is a face.
    shard(f, (mx + 5, my - 1), 0.1, 9.0, 3.4, mat=CRYSTAL_DIM, group="maul_edge")
    return f


# The chest core is what the edge marker shows: it is the thing the player
# is told to hit, and it is lit whatever the body is doing.
HEAD_PX = (round(MID - 6), 111, 26)
