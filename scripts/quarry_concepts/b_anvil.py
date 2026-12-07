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
    # The head turns once, out and back, off the breath.
    turn = smooth(pulse(t, 0.55, 0.22))
    glow = 0.35 + 0.45 * smooth(pulse(t, 0.3, 0.3))

    sink = 1.8 * breath
    sway = 1.4 * breath

    hip = (88 + sway * 0.4, 142 + sink * 0.5)
    shoulder = (90 + sway, 108 + sink)

    # --- the far leg and the far arm ----------------------------------------
    limb(f, (78, 140 + sink * 0.5), (72, 158), (74, 170), (10.0, 8.0, 7.0), mat=STONE_DEEP, group="far_leg")
    f.draw(
        poly([(64, 166), (86, 164), (87, 175), (63, 175)], normal=(-0.1, -0.6, 0.8)),
        STONE_DEEP,
        group="far_leg",
    )
    limb(
        f,
        (72 + sway * 0.6, 114 + sink),
        (62 + sway * 0.4, 136 + sink * 0.6),
        (68 + sway * 0.3, 156),
        (8.0, 6.4, 5.6),
        mat=STONE_DEEP,
        group="far_arm",
        knuckle=2.0,
    )

    # --- the far pauldron ------------------------------------------------------
    # Behind the body and a step deeper, so the two slabs never read as a
    # symmetrical pair of wings: this one is smaller, duller and carries two
    # shards to the near one's three.
    px, py = 68 + sway * 0.8, 106 + sink
    f.draw(
        poly(
            [(px - 12, py - 6), (px + 10, py - 9), (px + 12, py + 7), (px - 11, py + 9)],
            normal=(0.2, -0.45, 0.87),
            bulge=0.45,
        ),
        STONE_DEEP,
        group="far_pauldron",
    )
    cluster(
        f,
        (px - 2, py - 6),
        [(-2.5, 13.0, 3.6), (-2.05, 10.0, 3.0)],
        mat=lit(glow * 0.7),
        group="far_pauldron",
    )

    # --- the body ------------------------------------------------------------
    # A wedge: the shoulder slabs carry the width, the waist is barely wider
    # than a thigh. Everything above the belt overhangs everything below it.
    f.draw(capsule(hip, shoulder, 12.0, 17.0), STONE, group="trunk")
    f.draw(ellipse((hip[0], hip[1] + 4), 13.0, 10.0), STONE, group="trunk")
    # The chest, a dressed slab set into the trunk: flat, square-cornered,
    # and the only plane on the body the light sits on evenly.
    cx, cy = 98 + sway, 124 + sink
    f.draw(
        poly(
            [(cx - 15, cy - 13), (cx + 7, cy - 10), (cx + 8, cy + 10), (cx - 14, cy + 12)],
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
    hx, hy = 102 + sway + 3.0 * turn, 94 + sink
    f.draw(capsule((hx - 7, hy + 12), (hx - 2, hy + 2), 8.0, 6.5), STONE, group="neck")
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
    f.draw(ellipse((hx + 2, hy + 3.5), 4.6, 1.2), EYE if glow > 0.45 else CRYSTAL, group="eye")

    # --- the near leg ----------------------------------------------------------
    limb(f, (94 + sway * 0.4, 142 + sink * 0.5), (100, 158), (98, 170), (11.5, 9.0, 7.6), group="leg")
    f.draw(
        poly([(88, 165), (114, 163), (115, 175), (87, 175)], normal=(-0.1, -0.6, 0.8), bulge=0.4),
        STONE,
        group="leg",
    )

    # --- the near pauldron and the maul arm --------------------------------------
    # Set outboard of the shoulder, not on top of it: the width of this body
    # is the first thing about it, and a slab tucked against the neck throws
    # that away.
    qx, qy = 118 + sway * 1.2, 114 + sink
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
        # Thrown up and OUT, never back over the neck: the far slab's shards
        # sweep inward and the near one's outward, so the two read as a
        # crown opening off the shoulders and the head stays visible
        # between them.
        [(-1.75, 18.0, 4.4), (-1.35, 15.0, 3.8), (-0.95, 10.0, 3.0)],
        mat=lit(glow),
        group="pauldron",
    )
    # The whole arm is the weapon: shoulder to elbow is stone, elbow to the
    # head of it is stone fused round a crystal wedge. It hangs behind the
    # knee, which is where a swing starts.
    elbow = (130 + sway * 1.2 + 1.5 * drag, 142 + sink * 0.7)
    wrist = (126 + 2.5 * drag, 160 + sink * 0.4)
    limb(f, (120 + sway * 1.2, 120 + sink), elbow, wrist, (10.0, 8.0, 7.0), group="arm")
    mx, my = wrist[0] + 1, wrist[1] + 8
    f.draw(ellipse((mx, my), 11.0, 9.0, rot=0.15), STONE, group="maul")
    f.draw(
        poly(
            [(mx - 10, my - 7), (mx + 9, my - 5), (mx + 10, my + 4), (mx - 9, my + 6)],
            normal=(0.35, -0.3, 0.89),
            bulge=0.4,
        ),
        DRESSED,
        group="maul",
    )
    # The wedge through it: one shard out of the striking face, one out of
    # the back, so the maul reads as split by the crystal rather than
    # decorated with it.
    shard(f, (mx + 4, my - 1), 0.1, 13.0, 4.6, mat=lit(glow), group="maul_edge")
    shard(f, (mx - 5, my + 1), 3.0, 7.0, 2.6, mat=CRYSTAL_DIM, group="maul_edge")
    return f


# The chest core is what the edge marker shows: it is the thing the player
# is told to hit, and it is lit whatever the body is doing.
HEAD_PX = (round(MID + 4), 110, 26)
