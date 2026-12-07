"""B — The Anvil.

The chapter's weight: getting on for half again the hero's height, twice as wide
across the shoulders, and nothing about it that is not quarry stone. It is
the body the chapter is read FROM — if a player cannot tell at a glance
that this thing is a golem, none of the other three will land either.

It earned that rule by failing it. It used to wear dressed slabs across the
shoulders and a square plate on the chest with the core set into it, and it
carried a maul fused to one arm while the other hung half the size. Nobody
could say what it was: the plates read as sheet metal bolted to a boulder,
and two arms built to two different plans read as damage rather than as
design. So:

- both arms are the same arm. Two chipped lengths, a boulder of an elbow, a
  fist of rock on the end. A golem's hands ARE its weapon and it does not
  need to be holding one;
- the head sits square on the shoulders and a little forward of them, where
  a head goes, and it carries the Knapper's face at half the size — a brow
  worn flat, the sockets cut black under it, a jaw. Sunk off to one side it
  read as a lump somebody had left on the body;
- the chest is split, not plated. The crystal has broken the stone open and
  burns in the crack, which is the same thing happening to this body that
  happens to every other one in the chapter, at exactly the place the
  player is told to hit;
- the silhouette is the Knapper's turned upside down: wide at the top,
  narrow at the hips, planted on two short columns. Two bodies that lean
  opposite ways tell each other apart at any size, which four upright
  golems never would;
- the crystal is knocked off any line it might have been set on. Evenly
  spaced, evenly angled spikes are jewellery; a seam broke out where the
  stone gave, and it should look like it.

The idle is one breath over two and a half seconds and almost nothing else.
The mass settles and lifts a whole pixel at a time, the arms swing a beat
late behind it, the core swells, and the head turns a few degrees as if it
had heard something and decided it was nothing.
"""

from __future__ import annotations

from palette import (
    CRYSTAL_DIM,
    OUTLINE,
    RIM,
    RIM_STRENGTH,
    STONE,
    STONE_DEEP,
    VOID,
    lit,
    spark,
)
from parts import bone, mass, scatter
from rig import Frame, capsule, ease_wave, ellipse, poly, pulse, smooth

TITLE = "The Anvil"
HEIGHT_H = 1.4
CELL = 176
MID = 88.0
FLOOR = 175.0
FRAMES = 60
FPS = 24


def _arm(f, shoulder, elbow, wrist, seed, near, sway, drag):
    """One arm, built the same on both sides: two chipped lengths, a boulder
    of an elbow and a fist of rock. The two used to be different sizes and
    one of them ended in a hammer, and between them they were most of why
    nobody could tell what this thing was."""
    rock_mat = STONE if near else STONE_DEEP
    mass(f, shoulder, 12.0 if near else 10.5, 10.0 if near else 9.0, rot=-0.2, seed=seed, group=f"arm{seed}", cuts=2)
    bone(f, shoulder, elbow, 9.5 if near else 8.0, 7.5 if near else 6.4, mat=rock_mat, seed=seed + 1, group=f"arm{seed}")
    mass(f, elbow, 8.4 if near else 7.2, 7.6 if near else 6.6, seed=seed + 2, group=f"arm{seed}", mat=rock_mat, cuts=1)
    bone(f, elbow, wrist, 7.5 if near else 6.4, 6.6 if near else 5.6, mat=rock_mat, seed=seed + 3, group=f"arm{seed}")
    # the fist: a boulder on the end of it, knuckles squared off underneath
    fist = (wrist[0] + 0.6 * drag, wrist[1] + 8)
    mass(f, fist, 9.0 if near else 7.8, 7.6 if near else 6.6, rot=0.15, seed=seed + 4, group=f"arm{seed}", cuts=2)
    return fist


def frame(t: float) -> Frame:
    f = Frame(rim_color=RIM, rim_strength=RIM_STRENGTH, outline=OUTLINE)

    # One breath a loop, and a weight shift that takes the whole of it: this
    # thing does not fidget.
    breath = ease_wave(t, 1)
    # The arms follow the body a sixth of a loop late — they are the
    # heaviest things on the heaviest body, so they arrive last.
    drag = ease_wave(t, 1, -0.17)
    # The head turns in the half of the loop the core's swell has left
    # empty, so there is never a stretch where nothing at all is happening.
    turn = smooth(pulse(t, 0.78, 0.18))
    # The core alone. Nothing else on the body steps a material tier: five
    # crystals flipping together is a blink, and the one thing the player is
    # told to watch has to be the one thing that moves.
    glow = 0.34 + 0.58 * smooth(pulse(t, 0.3, 0.45))

    # Whole pixels. At 48 px to the H a 1.8 px settle never crosses a pixel
    # boundary: it only crawls the shading bands, which is shimmer.
    sink = round(1.8 * breath)
    sway = round(1.4 * breath)

    hip = (88 + sway * 0.4, 140 + sink * 0.5)
    shoulder = (90 + sway, 106 + sink)

    # --- the far leg -----------------------------------------------------------
    bone(f, (78, 138 + sink * 0.5), (73, 158), 11.0, 9.0, mat=STONE_DEEP, seed=40, group="far_leg")
    bone(f, (73, 158), (75, 170), 9.0, 7.5, mat=STONE_DEEP, seed=41, group="far_leg")
    f.draw(
        poly([(62, 166), (84, 164), (85, 175), (61, 175)], normal=(-0.1, -0.6, 0.8)),
        STONE_DEEP,
        group="far_leg",
    )

    # --- the far arm ------------------------------------------------------------
    _arm(
        f,
        (68 + sway * 0.8, 106 + sink),
        (60 + sway * 0.5 + 1.2 * drag, 134 + sink * 0.6),
        (66 + 1.8 * drag, 154 + sink * 0.4),
        20,
        False,
        sway,
        drag,
    )
    scatter(
        f,
        (66 + sway * 0.8, 98 + sink),
        3.4,
        [(-2.5, 11.0, 3.4), (-2.1, 8.0, 2.8)],
        mat=CRYSTAL_DIM,
        group="far_crystal",
        seed=61,
    )

    # --- the body ----------------------------------------------------------------
    # A wedge of broken rock: the shoulders carry the width, the waist is
    # barely wider than a thigh, and everything above the belt overhangs
    # everything below it. No cut faces anywhere on it — the dressed slabs
    # it used to wear read as sheet metal bolted to a boulder.
    f.draw(capsule(hip, shoulder, 13.0, 18.0), STONE, group="trunk")
    mass(f, (hip[0], hip[1] + 3), 14.0, 11.0, seed=1, group="trunk", cuts=2)
    mass(f, (92 + sway, 122 + sink), 17.0, 13.0, rot=-0.12, seed=2, group="trunk", cuts=3)
    mass(f, (90 + sway, 106 + sink), 19.0, 11.5, rot=-0.06, seed=3, group="trunk", cuts=3)

    # --- the core ------------------------------------------------------------------
    # A fissure, not a plate. The crystal has split the chest open and is
    # burning in the crack: that is the same thing happening to this body
    # that happens to every other one in the chapter, at the one place the
    # player is meant to hit.
    cx, cy = 98 + sway, 120 + sink
    crack = [
        (cx - 10, cy - 11),
        (cx - 3, cy - 8),
        (cx + 1, cy - 12),
        (cx + 5, cy - 2),
        (cx + 3, cy + 6),
        (cx + 6, cy + 12),
        (cx - 2, cy + 8),
        (cx - 6, cy + 13),
        (cx - 5, cy + 2),
        (cx - 11, cy - 2),
    ]
    f.draw(poly(crack), VOID, group="fissure")
    # The light takes the crack's own shape, inset a little so a rim of
    # black is left all round it. Drawn as a round blob it was a lamp set
    # into the chest; drawn as the break it is the chapter's one idea —
    # crystal splitting stone — happening at the player's target.
    k = 0.66 + 0.1 * glow
    f.draw(
        poly([(cx - 2 + (x - cx + 2) * k, cy + (y - cy) * k) for x, y in crack], bulge=1.0),
        lit(glow),
        group="core",
        lines=False,
        outline=False,
    )
    f.draw(ellipse((cx - 2, cy), 1.8, 2.2), spark(glow), group="core")

    # --- the head ---------------------------------------------------------------------
    # Set square on the shoulders and a little forward of them, where a head
    # goes. Sunk off to one side it read as a lump somebody had left on the
    # body. It is the Knapper's face at half the size: a brow worn flat, the
    # sockets cut black under it, and a jaw.
    hx, hy = 96 + sway + 3.0 * turn, 90 + sink
    f.draw(capsule((hx - 4, hy + 14), (hx - 2, hy + 4), 9.0, 7.0), STONE, group="neck")
    scatter(
        f,
        (hx - 6, hy - 4),
        2.4,
        [(-2.45, 10.0, 2.8), (-2.1, 7.5, 2.4)],
        mat=CRYSTAL_DIM,
        group="horn",
        seed=62,
    )
    mass(f, (hx, hy), 10.0, 8.4, rot=0.16, seed=4, group="head", cuts=2)
    mass(f, (hx, hy - 3.6), 9.2, 3.4, rot=0.08, seed=5, group="brow", cuts=1, lift=0.2)
    f.draw(ellipse((hx + 2, hy + 1.4), 7.2, 2.6, rot=0.07), VOID, group="socket")
    for dx in (0.0, 4.4):
        f.draw(ellipse((hx + 0.6 + dx, hy + 1.3), 1.5, 1.3), spark(glow), group="eye")
    mass(f, (hx + 2, hy + 6.0), 7.4, 3.8, rot=0.1, seed=6, group="jaw", cuts=1, lift=-0.05)

    # --- the near leg --------------------------------------------------------------------
    bone(f, (96 + sway * 0.4, 140 + sink * 0.5), (101, 158), 12.5, 10.0, seed=42, group="leg")
    bone(f, (101, 158), (99, 170), 10.0, 8.4, seed=43, group="leg")
    f.draw(
        poly([(88, 165), (114, 163), (115, 175), (87, 175)], normal=(-0.1, -0.6, 0.8), bulge=0.4),
        STONE,
        group="leg",
    )

    # --- the near arm, and the crystal on its shoulder --------------------------------------
    _arm(
        f,
        (112 + sway * 1.2, 108 + sink),
        (122 + sway + 1.5 * drag, 138 + sink * 0.7),
        (118 + 2.5 * drag, 158 + sink * 0.4),
        30,
        True,
        sway,
        drag,
    )
    # The seam that broke out over the near shoulder: the biggest growth on
    # the body, knocked off any line it might have been set on.
    scatter(
        f,
        (112 + sway * 1.2, 100 + sink),
        4.2,
        [(-1.9, 16.0, 4.2), (-1.45, 13.0, 3.6), (-1.0, 9.0, 2.8), (-2.2, 7.0, 2.4)],
        mat=lit(glow * 0.75),
        group="crystal",
        seed=63,
    )
    # And a few chips down the forearm, where the fist is.
    scatter(
        f,
        (124 + 2.0 * drag, 148 + sink * 0.4),
        4.0,
        [(-0.9, 5.0, 2.0), (-0.4, 4.0, 1.7)],
        mat=CRYSTAL_DIM,
        group="chips",
        seed=64,
    )
    return f


# The chest fissure is what the edge marker shows: it is the thing the
# player is told to hit, and it is lit whatever the body is doing.
HEAD_PX = (round(MID - 2), 107, 26)
