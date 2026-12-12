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

Its moves are slow and they commit. It walks a step at a time with the
whole body passing over each foot; it attacks by hauling both fists over
its head and bringing them down together, which is a long telegraph and is
meant to be; and it does not fall over when it dies — it goes down on one
knee and the light goes out of the crack in its chest, which is the only
part of it that was ever alive.
"""

from __future__ import annotations

import math
from dataclasses import dataclass

from art.joints import limb, rigid
from art.motion import ease_wave, pulse, smooth
from tinyworld import Canvas, Style

from .palette import (
    OUTLINE,
    RIM,
    RIM_STRENGTH,
    STONE,
    STONE_DEEP,
    VOID,
    dull,
    lit,
    spark,
)
from .parts import bone, mass, scatter
from .space import space

TITLE = "The Anvil"
HEIGHT_H = 1.4
CELL = 176
MID = 88.0
FLOOR = 175.0

CLIPS = {
    "idle": (60, 24.0, True),
    "walk": (40, 24.0, True),
    "attack": (26, 24.0, False),
    "hurt": (6, 24.0, False),
    "dead": (32, 24.0, False),
}
# The fists land here. The wind-up is long on purpose: this is the blow the
# player is meant to have time to leave.
STRIKE_FRAMES = {"attack": 16}

# The segments' lengths at rest (`art/joints.py`): a limb posed by where its
# ends go bends at the joint between them rather than stretching.
FAR_LEG = (math.dist((78, 138), (73, 158)), math.dist((73, 158), (75, 170)))
NEAR_LEG = (math.dist((96, 140), (101, 158)), math.dist((101, 158), (99, 170)))
FAR_ARM = (math.dist((68, 106), (60, 134)), math.dist((60, 134), (66, 154)))
NEAR_ARM = (math.dist((112, 108), (122, 138)), math.dist((122, 138), (118, 158)))
TRUNK = math.dist((88, 140), (90, 106))

FRAMES = CLIPS["idle"][0]
FPS = CLIPS["idle"][1]


@dataclass
class Pose:
    """Where the Anvil is, in the terms the drawing uses."""

    breath: float = 0.0  # the mass settling and lifting, -1 to 1
    drag: float = 0.0  # what the arms are doing a beat later, -1 to 1
    turn: float = 0.0  # the head round, 0 to 1
    glow: float = 0.4  # the crack in its chest, 0 to 1
    step: float = 0.0  # which leg is forward, -1 to 1
    lift: float = 0.0  # the near foot off the floor, in pixels
    far_lift: float = 0.0
    haul: float = 0.0  # both fists up over the head, 0 to 1
    slam: float = 0.0  # and down through the floor, 0 to 1
    recoil: float = 0.0  # knocked back, 0 to 1
    down: float = 0.0  # gone down on one knee, 0 to 1


def pose_at(clip: str, i: int) -> Pose:
    n, _, loops = CLIPS[clip]
    t = i / n if loops else i / max(1, n - 1)
    if clip == "idle":
        return Pose(
            breath=ease_wave(t, 1),
            drag=ease_wave(t, 1, -0.17),
            turn=smooth(pulse(t, 0.78, 0.18)),
            glow=0.34 + 0.58 * smooth(pulse(t, 0.3, 0.45)),
        )
    if clip == "walk":
        # One step a loop, not two: a body this heavy picks a foot up, puts
        # it down, and carries everything over it before it tries the other.
        # The mass drops hardest as each foot takes it, which is the beat
        # the floor would shake on.
        return Pose(
            step=ease_wave(t, 1),
            breath=0.8 * ease_wave(t, 2, 0.25),
            drag=0.9 * ease_wave(t, 1, -0.12),
            lift=13.0 * max(0.0, ease_wave(t, 1, 0.25)),
            far_lift=13.0 * max(0.0, ease_wave(t, 1, -0.25)),
            glow=0.4 + 0.2 * abs(ease_wave(t, 2)),
        )
    if clip == "attack":
        # Both fists hauled over the head and brought down together. The
        # haul takes two thirds of the wind-up and the drop is four frames,
        # so the shape the player has to read is held still for a while
        # before anything moves fast.
        strike = STRIKE_FRAMES["attack"] / (n - 1)
        wind = strike * 0.78
        if t <= wind:
            k = smooth(t / wind)
            return Pose(haul=k, breath=-0.6 * k, glow=0.4 + 0.52 * k)
        if t <= strike:
            k = smooth((t - wind) / (strike - wind))
            return Pose(haul=1.0 - k, slam=k, breath=-0.6 + 1.4 * k, glow=0.92)
        k = smooth((t - strike) / (1 - strike))
        return Pose(slam=1.0 - 0.45 * k, breath=0.8 * (1 - k), glow=0.92 - 0.5 * k)
    if clip == "hurt":
        return Pose(recoil=1.0 - t, breath=-0.8 * (1 - t), glow=0.92 - 0.4 * t)
    # Dead: it does not topple. It goes down on one knee, the shoulders come
    # forward over it, and the crack in its chest goes out — the only part
    # of it that was ever lit.
    k = smooth(t)
    return Pose(
        down=k,
        breath=-1.2 * k,
        drag=0.6 * k,
        glow=max(0.0, 0.9 - 1.3 * smooth(min(1.0, t * 1.5))),
    )


def _arm(f, shoulder, elbow, wrist, seed, near):
    """One arm, built the same on both sides: two chipped lengths, a boulder
    of an elbow and a fist of rock. The two used to be different sizes and
    one of them ended in a hammer, and between them they were most of why
    nobody could tell what this thing was."""
    elbow, wrist = limb(shoulder, elbow, wrist, *(NEAR_ARM if near else FAR_ARM))
    rock_mat = STONE if near else STONE_DEEP
    group = f"arm{seed}"
    mass(
        f,
        shoulder,
        12.0 if near else 10.5,
        10.0 if near else 9.0,
        rot=-0.2,
        seed=seed,
        group=group,
        cuts=2,
    )
    bone(
        f,
        shoulder,
        elbow,
        9.5 if near else 8.0,
        7.5 if near else 6.4,
        mat=rock_mat,
        seed=seed + 1,
        group=group,
    )
    mass(
        f,
        elbow,
        8.4 if near else 7.2,
        7.6 if near else 6.6,
        seed=seed + 2,
        group=group,
        mat=rock_mat,
        cuts=1,
    )
    bone(
        f,
        elbow,
        wrist,
        7.5 if near else 6.4,
        6.6 if near else 5.6,
        mat=rock_mat,
        seed=seed + 3,
        group=group,
    )
    mass(
        f,
        wrist,
        9.0 if near else 7.8,
        7.6 if near else 6.6,
        rot=0.15,
        seed=seed + 4,
        group=group,
        cuts=2,
    )


def draw(q: Pose) -> Canvas:
    f = Canvas(
        size=space.size,
        style=Style(rim=RIM, rim_strength=RIM_STRENGTH, outline=OUTLINE),
    )

    # Whole pixels. At 48 px to the H a 1.8 px settle never crosses a pixel
    # boundary: it only crawls the shading bands, which is shimmer.
    sink = round(1.8 * q.breath) + 26.0 * q.down + 6.0 * q.slam
    sway = round(1.4 * q.breath) - 5.0 * q.recoil + 4.0 * q.slam - 3.0 * q.haul
    glow = q.glow
    mat = lit(glow)

    # The legs hang from the belt, which goes half as far as the shoulders;
    # the shoulders keep the trunk's length over it, and everything above
    # the belt rides them.
    seat = sink * 0.5
    hip = (88 + sway * 0.4, 140 + seat)
    posed = (90 + sway, 106 + sink)
    shoulder = rigid(hip, posed, TRUNK)
    leg_sway = sway * 0.4
    sway += round(shoulder[0] - posed[0])
    sink += round(shoulder[1] - posed[1])

    # --- the far leg -----------------------------------------------------------
    # Going down, this is the knee that folds: the shin lies on the floor
    # and the body sits back over it.
    far_hip = (78 + 5.0 * q.step, 138 + seat)
    far_knee, far_foot = limb(
        far_hip,
        (73 + 10.0 * q.step - 8.0 * q.down, 158 - q.far_lift * 0.4 + 14.0 * q.down),
        (75 + 17.0 * q.step - 30.0 * q.down, 170 - q.far_lift - 4.0 * q.down),
        *FAR_LEG,
    )
    bone(
        f,
        far_hip,
        far_knee,
        11.0,
        9.0,
        mat=STONE_DEEP,
        seed=40,
        group="far_leg",
    )
    bone(f, far_knee, far_foot, 9.0, 7.5, mat=STONE_DEEP, seed=41, group="far_leg")
    f.polygon(
        [
            (far_foot[0] - 13, far_foot[1] - 4),
            (far_foot[0] + 9, far_foot[1] - 6),
            (far_foot[0] + 10, far_foot[1] + 5),
            (far_foot[0] - 14, far_foot[1] + 5),
        ],
        STONE_DEEP,
        normal=(-0.1, -0.6, 0.8),
        group="far_leg",
    )

    # --- the far arm ------------------------------------------------------------
    far_shoulder = (68 + sway * 0.8, 106 + sink)
    _arm(
        f,
        far_shoulder,
        (
            60 + sway * 0.5 + 1.2 * q.drag + 16.0 * q.haul + 10.0 * q.slam,
            134 + sink * 0.6 - 40.0 * q.haul + 6.0 * q.slam,
        ),
        (
            66 + 1.8 * q.drag + 24.0 * q.haul + 22.0 * q.slam,
            154 + sink * 0.4 - 74.0 * q.haul + 10.0 * q.slam,
        ),
        20,
        False,
    )
    scatter(
        f,
        (66 + sway * 0.8, 98 + sink),
        3.4,
        [(-2.5, 11.0, 3.4), (-2.1, 8.0, 2.8)],
        mat=dull(),
        group="far_crystal",
        seed=61,
    )

    # --- the body ----------------------------------------------------------------
    # A wedge of broken rock: the shoulders carry the width, the waist is
    # barely wider than a thigh, and everything above the belt overhangs
    # everything below it. No cut faces anywhere on it — the dressed slabs
    # it used to wear read as sheet metal bolted to a boulder.
    f.capsule(hip, shoulder, 13.0, STONE, end_radius=18.0, group="trunk")
    mass(f, (hip[0], hip[1] + 3), 14.0, 11.0, seed=1, group="trunk", cuts=2)
    mass(
        f,
        (92 + sway, 122 + sink),
        17.0,
        13.0,
        rot=-0.12 + 0.2 * q.down,
        seed=2,
        group="trunk",
        cuts=3,
    )
    mass(
        f,
        (90 + sway, 106 + sink),
        19.0,
        11.5,
        rot=-0.06 + 0.2 * q.down,
        seed=3,
        group="trunk",
        cuts=3,
    )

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
    f.polygon(crack, VOID, group="fissure")
    # The light takes the crack's own shape, inset a little so a rim of
    # black is left all round it. Drawn as a round blob it was a lamp set
    # into the chest; drawn as the break it is the chapter's one idea —
    # crystal splitting stone — happening at the player's target.
    if glow > 0.02:
        k = 0.66 + 0.1 * glow
        f.polygon(
            [(cx - 2 + (x - cx + 2) * k, cy + (y - cy) * k) for x, y in crack],
            mat,
            bulge=1.0,
            group="core",
            lines=False,
            outline=False,
        )
        f.ellipse((cx - 2, cy), (1.8, 2.2), spark(glow), group="core")

    # --- the head ---------------------------------------------------------------------
    # Set square on the shoulders and a little forward of them, where a head
    # goes. Sunk off to one side it read as a lump somebody had left on the
    # body. It is the Knapper's face at half the size: a brow worn flat, the
    # sockets cut black under it, and a jaw.
    hx, hy = (
        96 + sway + 3.0 * q.turn + 6.0 * q.down,
        90 + sink + 10.0 * q.down - 4.0 * q.haul,
    )
    f.capsule(
        (hx - 4, hy + 14), (hx - 2, hy + 4), 9.0, STONE, end_radius=7.0, group="neck"
    )
    scatter(
        f,
        (hx - 6, hy - 4),
        2.4,
        [(-2.45, 10.0, 2.8), (-2.1, 7.5, 2.4)],
        mat=dull(),
        group="horn",
        seed=62,
    )
    tip = 0.16 + 0.5 * q.down
    mass(f, (hx, hy), 10.0, 8.4, rot=tip, seed=4, group="head", cuts=2)
    mass(
        f,
        (hx, hy - 3.6),
        9.2,
        3.4,
        rot=tip - 0.08,
        seed=5,
        group="brow",
        cuts=1,
        lift=0.2,
    )
    f.ellipse((hx + 2, hy + 1.4), (7.2, 2.6), VOID, rotation=tip - 0.09, group="socket")
    for dx in (0.0, 4.4):
        f.ellipse((hx + 0.6 + dx, hy + 1.3), (1.5, 1.3), spark(glow), group="eye")
    mass(
        f,
        (hx + 2, hy + 6.0),
        7.4,
        3.8,
        rot=tip - 0.06,
        seed=6,
        group="jaw",
        cuts=1,
        lift=-0.05,
    )

    # --- the near leg --------------------------------------------------------------------
    # The one that stays under it: going down, this is the knee it kneels on.
    near_hip = (96 + leg_sway - 5.0 * q.step, 140 + seat)
    knee, foot = limb(
        near_hip,
        (101 - 10.0 * q.step + 4.0 * q.down, 158 - q.lift * 0.4 + 8.0 * q.down),
        (99 - 17.0 * q.step + 8.0 * q.down, 170 - q.lift),
        *NEAR_LEG,
    )
    bone(
        f,
        near_hip,
        knee,
        12.5,
        10.0,
        seed=42,
        group="leg",
    )
    bone(f, knee, foot, 10.0, 8.4, seed=43, group="leg")
    f.polygon(
        [
            (foot[0] - 11, foot[1] - 5),
            (foot[0] + 15, foot[1] - 7),
            (foot[0] + 16, foot[1] + 5),
            (foot[0] - 12, foot[1] + 5),
        ],
        STONE,
        normal=(-0.1, -0.6, 0.8),
        bulge=0.4,
        group="leg",
    )

    # --- the near arm, and the crystal on its shoulder --------------------------------------
    near_shoulder = (112 + sway * 1.2, 108 + sink)
    _arm(
        f,
        near_shoulder,
        (
            122 + sway + 1.5 * q.drag + 10.0 * q.haul + 14.0 * q.slam,
            138 + sink * 0.7 - 42.0 * q.haul + 8.0 * q.slam,
        ),
        (
            118 + 2.5 * q.drag + 16.0 * q.haul + 30.0 * q.slam,
            158 + sink * 0.4 - 80.0 * q.haul + 12.0 * q.slam,
        ),
        30,
        True,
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
    return f


def frame(t: float) -> Canvas:
    """What the preview plays: the idle, by phase."""
    return draw(pose_at("idle", int(t * FRAMES) % FRAMES))


# The chest fissure is what the edge marker shows: it is the thing the
# player is told to hit, and it is lit whatever the body is doing.
HEAD_PX = (round(MID - 2), 107, 26)
