"""E — The Lode, the Cobalt Quarry's boss.

The chapter's one idea is crystal splitting stone. Its three regular golems
are that idea at three sizes: a seam along a back, a crack in a chest, four
shins. This is what the seam grew into once it had a whole district to eat
— the body the Knapper would be if it never stopped.

- it is the Knapper's shape at three times the size, and that is deliberate.
  A boss that looks like nothing else in its chapter is a guest; a boss that
  is plainly the common enemy grown past saving is the chapter's argument.
  Same knuckle stance, same hung head, same ridge — only the ridge is now
  most of the animal;
- the stone is what is LEFT. On the other three the crystal is a seam in a
  body; here the body is the lode, and the quarry stone hangs off it in
  slabs that no longer meet. At half health those slabs come off, which is
  the one turn the fight takes;
- the head is the Geode's cup at four times the size, slung low at the
  front where the Knapper carries its face. There is no jaw to read and no
  eyes to meet: a hole with the light at the bottom of it;
- it is wider than it is tall. Everything else that fills a boss room in
  this game stands up; this one spreads, which is what makes a room feel
  small around it.

It fights the way its weight says. It sweeps a forelimb along the floor for
anyone who stands in front of it, drives both into the ground for anyone
who thinks the answer is distance, and throws the lode's own shards when
neither is true.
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

TITLE = "The Lode"
HEIGHT_H = 2.35
CELL = 256
MID = 128.0
FLOOR = 255.0

# A boss is never flinched, so it has no `hurt`: every path that sets one
# skips a boss. It does not leave the floor either, so no jump or fall —
# `set_enemy_animation` holds its walk if the game ever asks.
CLIPS = {
    "idle": (36, 16.0, True),
    "walk": (20, 14.0, True),
    "sweep": (20, 24.0, False),
    "quake": (22, 24.0, False),
    "shards": (18, 24.0, False),
    "buff": (16, 20.0, False),
    "dead": (30, 14.0, False),
}
STRIKE_FRAMES = {"sweep": 11, "quake": 12, "shards": 10}
# The frame the phase turn bursts on, which `enemy_types.yaml` repeats in
# its transition's `pose`.
BURST_FRAME = 9

# The segments' lengths at rest (`art/joints.py`): a limb posed by where its
# ends go bends at the joint between them rather than stretching, and the
# trunk and the neck keep their length however the body pitches.
FAR_FORE = (math.dist((152, 146), (170, 198)), math.dist((170, 198), (164, 242)))
NEAR_FORE = (math.dist((168, 150), (192, 202)), math.dist((192, 202), (184, 246)))
FAR_HIND = (math.dist((76, 194), (88, 224)), math.dist((88, 224), (70, 248)))
NEAR_HIND = (math.dist((90, 198), (102, 226)), math.dist((102, 226), (84, 250)))
TRUNK = math.dist((82, 198), (168, 150))
NECK = math.dist((162, 162), (194, 182))

FRAMES = CLIPS["idle"][0]
FPS = CLIPS["idle"][1]


@dataclass
class Pose:
    """Where the Lode is, in the terms the drawing uses."""

    breath: float = 0.0
    glow: float = 0.45  # the lode on its back, 0 to 1
    cup: float = 0.4  # the light in the head, 0 to 1
    lean: float = 0.0  # weight forward onto the forelimbs, in pixels
    rise: float = 0.0  # the shoulders up, in pixels
    step: float = 0.0  # which side leads, -1 to 1
    fore: float = 0.0  # the near forelimb off the floor, in pixels
    far_fore: float = 0.0
    hind: float = 0.0  # the near hind foot off the floor, in pixels
    far_hind: float = 0.0
    rear: float = 0.0  # the front of it up off the floor, 0 to 1
    sweep: float = 0.0  # the near forelimb across the floor, -1 to 1
    slam: float = 0.0  # both forelimbs driven down, 0 to 1
    shed: float = 0.0  # the stone slabs coming off it, 0 to 1
    down: float = 0.0  # gone, 0 to 1


def pose_at(clip: str, i: int) -> Pose:
    n, _, loops = CLIPS[clip]
    t = i / n if loops else i / max(1, n - 1)
    if clip == "idle":
        # It does not fidget: one long breath, the lode coming up on it, and
        # the head swinging once over the whole loop. A body this size that
        # moves quickly stops reading as heavy.
        return Pose(
            breath=ease_wave(t, 1),
            lean=4.0 * ease_wave(t, 1, 0.1),
            rise=4.0 * ease_wave(t, 1),
            glow=0.4 + 0.45 * smooth(pulse(t, 0.45, 0.35)),
            cup=0.35 + 0.4 * smooth(pulse(t, 0.68, 0.3)),
        )
    if clip == "walk":
        # Four beats: each forelimb reaches and takes the weight, each hind
        # foot follows it. The body drops hardest as a forelimb lands, which
        # is the beat the floor would shake on.
        return Pose(
            step=ease_wave(t, 1),
            breath=0.7 * ease_wave(t, 2),
            lean=5.0 + 3.0 * ease_wave(t, 2, 0.12),
            rise=4.0 * abs(ease_wave(t, 2)),
            fore=16.0 * max(0.0, ease_wave(t, 1, 0.25)),
            far_fore=16.0 * max(0.0, ease_wave(t, 1, -0.25)),
            hind=10.0 * max(0.0, ease_wave(t, 1, -0.1)),
            far_hind=10.0 * max(0.0, ease_wave(t, 1, 0.4)),
            glow=0.45 + 0.2 * abs(ease_wave(t, 2)),
        )
    if clip == "sweep":
        # The near forelimb drawn back behind the shoulder, then swung the
        # length of the floor in front of it. Jumped, or not stood in front
        # of; the limb is on the ground the whole way, so there is nothing
        # to duck.
        strike = STRIKE_FRAMES["sweep"] / (n - 1)
        wind = strike * 0.55
        if t <= wind:
            k = smooth(t / wind)
            return Pose(
                sweep=-k,
                lean=-6.0 * k,
                rise=4.0 * k,
                glow=0.45 + 0.4 * k,
                cup=0.4 + 0.3 * k,
            )
        if t <= strike:
            k = smooth((t - wind) / (strike - wind))
            return Pose(
                sweep=-1.0 + 2.0 * k,
                lean=-6.0 + 14.0 * k,
                rise=4.0 * (1 - k),
                glow=0.88,
                cup=0.8,
            )
        k = smooth((t - strike) / (1 - strike))
        return Pose(
            sweep=1.0 - k, lean=8.0 * (1 - k), glow=0.88 - 0.4 * k, cup=0.8 - 0.35 * k
        )
    if clip == "quake":
        # Reared back on the hind legs and brought down on both forelimbs at
        # once. The longest telegraph it has, and the one that reaches the
        # whole room: the floor is what carries it.
        strike = STRIKE_FRAMES["quake"] / (n - 1)
        wind = strike * 0.72
        if t <= wind:
            k = smooth(t / wind)
            return Pose(
                rear=k, lean=-10.0 * k, glow=0.45 + 0.45 * k, cup=0.4 + 0.45 * k
            )
        if t <= strike:
            k = smooth((t - wind) / (strike - wind))
            return Pose(rear=1.0 - k, slam=k, lean=-10.0 + 16.0 * k, glow=0.92, cup=0.9)
        k = smooth((t - strike) / (1 - strike))
        return Pose(
            slam=1.0 - 0.6 * k,
            lean=6.0 * (1 - k),
            glow=0.92 - 0.45 * k,
            cup=0.9 - 0.45 * k,
        )
    if clip == "shards":
        # It rears, the lode floods, and it throws what the back is made of.
        # The one move that answers a player who will not come near.
        strike = STRIKE_FRAMES["shards"] / (n - 1)
        wind = strike * 0.68
        if t <= wind:
            k = smooth(t / wind)
            return Pose(
                rear=0.65 * k, lean=-8.0 * k, glow=0.45 + 0.5 * k, cup=0.4 + 0.2 * k
            )
        if t <= strike:
            k = smooth((t - wind) / (strike - wind))
            return Pose(
                rear=0.65 * (1 - 0.5 * k), lean=-8.0 + 18.0 * k, glow=0.95, cup=0.6
            )
        k = smooth((t - strike) / (1 - strike))
        return Pose(
            rear=0.32 * (1 - k),
            lean=10.0 * (1 - k),
            glow=0.95 - 0.5 * k,
            cup=0.6 - 0.2 * k,
        )
    if clip == "buff":
        # The turn, at half: it rears, the stone it still wore breaks off
        # it, and what is underneath is all lode. Nothing about the body is
        # redrawn afterwards — the sheets are the same — so this clip has to
        # be the whole of the telling.
        burst = BURST_FRAME / (n - 1)
        if t <= burst:
            k = smooth(t / burst)
            return Pose(
                rear=k,
                lean=-12.0 * k,
                glow=0.45 + 0.5 * k,
                cup=0.4 + 0.5 * k,
                shed=0.25 * k,
            )
        k = smooth((t - burst) / (1 - burst))
        return Pose(
            rear=1.0 - k,
            lean=-12.0 + 18.0 * k,
            glow=1.0,
            cup=0.95,
            shed=0.25 + 0.75 * k,
        )
    # Dead: the legs give under the weight of the back and it comes down on
    # its chest, and the lode goes out from the bottom up.
    k = smooth(t)
    return Pose(
        down=k,
        lean=7.0 * smooth(min(1.0, t * 1.8)),
        breath=-1.0 * k,
        shed=0.5 * k,
        glow=max(0.0, 0.9 - 1.3 * k),
        cup=max(0.0, 0.85 - 1.5 * k),
    )


def _foreleg(f, shoulder, elbow, knuckle, near, seed):
    """One forelimb: the limb it walks on and strikes with, built like the
    Knapper's arm and four times its weight. Returns where the knuckle
    lands."""
    elbow, knuckle = limb(shoulder, elbow, knuckle, *(NEAR_FORE if near else FAR_FORE))
    mat = STONE if near else STONE_DEEP
    group = f"fore{seed}"
    bone(
        f,
        shoulder,
        elbow,
        20.0 if near else 17.0,
        15.0 if near else 13.0,
        mat=mat,
        seed=seed,
        group=group,
    )
    mass(
        f,
        elbow,
        17.0 if near else 14.5,
        15.0 if near else 13.0,
        mat=mat,
        seed=seed + 1,
        group=group,
        cuts=2,
    )
    bone(
        f,
        elbow,
        knuckle,
        15.0 if near else 13.0,
        13.0 if near else 11.0,
        mat=mat,
        seed=seed + 2,
        group=group,
    )
    mass(
        f,
        (knuckle[0], knuckle[1] + 2),
        17.0 if near else 14.0,
        11.0,
        mat=mat,
        seed=seed + 3,
        group=group,
        cuts=2,
    )
    return knuckle


def _hindleg(f, hip, knee, foot, near, seed):
    """One hind leg: short, folded, and carrying none of the weight. It is
    the Knapper's leg, and it props the same way."""
    knee, foot = limb(hip, knee, foot, *(NEAR_HIND if near else FAR_HIND))
    mat = STONE if near else STONE_DEEP
    group = f"hind{seed}"
    bone(
        f,
        hip,
        knee,
        16.0 if near else 13.5,
        12.0 if near else 10.5,
        mat=mat,
        seed=seed,
        group=group,
    )
    mass(
        f,
        knee,
        13.0 if near else 11.0,
        12.0 if near else 10.0,
        mat=mat,
        seed=seed + 1,
        group=group,
        cuts=1,
    )
    bone(
        f,
        knee,
        foot,
        12.0 if near else 10.5,
        10.0 if near else 9.0,
        mat=mat,
        seed=seed + 2,
        group=group,
    )
    f.polygon(
        [
            (foot[0] - 10, foot[1] - 3),
            (foot[0] + 22, foot[1] - 6),
            (foot[0] + 23, foot[1] + 6),
            (foot[0] - 11, foot[1] + 6),
        ],
        mat,
        normal=(-0.1, -0.6, 0.8),
        bulge=0.3,
        group=group,
    )


def draw(q: Pose) -> Canvas:
    f = Canvas(
        size=space.size,
        style=Style(rim=RIM, rim_strength=RIM_STRENGTH, outline=OUTLINE),
    )

    lean, glow = q.lean, q.glow
    drop = 30.0 * q.down
    # Rearing lifts the front of it and leaves the hips where they are, so
    # the whole body pivots about the hind feet.
    front = -46.0 * q.rear + 10.0 * q.slam + drop
    rise = q.rise

    hip = (82 + lean * 0.2, 198 - rise * 0.3 + drop + 12.0 * q.down)
    # The shoulders keep the trunk's length from the haunches, and what
    # rides the front of it moves as they do.
    posed = (168 + lean, 150 - rise + front)
    shoulder = rigid(hip, posed, TRUNK)
    dx, dy = round(shoulder[0] - posed[0]), round(shoulder[1] - posed[1])
    far_shoulder = (152 + lean * 0.8 + dx, 146 - rise * 0.9 + front + dy)
    # The lode's own masses are held a tier under the small bodies' seams.
    # A shard this size drawn at `lit(glow)` is a flat field of the ramp's
    # top colour the size of the hero, and under the game's bloom it goes
    # white: the chapter's crystal is blue, and only its hottest point is
    # not. The crest gets the heat instead, where it is a few pixels wide.
    mat = lit(0.1 + 0.55 * glow)
    hot = lit(glow)

    # --- the far limbs ---------------------------------------------------------
    far_knuckle = (
        164
        + lean * 1.2
        + 14.0 * q.step
        - 30.0 * q.rear
        + 16.0 * q.slam
        + 24.0 * q.down,
        242 - q.far_fore + 10.0 * q.rear,
    )
    _foreleg(
        f,
        far_shoulder,
        (
            170 + lean + 7.0 * q.step - 24.0 * q.rear,
            198 - q.far_fore * 0.4 + front * 0.5,
        ),
        far_knuckle,
        False,
        40,
    )
    _hindleg(
        f,
        (76 + lean * 0.2, 194 + drop),
        (88 - 8.0 * q.step, 224 - q.far_hind * 0.4 + 8.0 * q.down),
        (70 - 12.0 * q.step - 8.0 * q.down, 248 - q.far_hind),
        False,
        44,
    )

    # --- the trunk ---------------------------------------------------------------
    # One long mass from the haunches up to the shoulders, widest where the
    # lode sits on it. Wider than it is tall, which is the whole silhouette.
    f.capsule(hip, shoulder, 30.0, STONE, end_radius=34.0, group="trunk")
    mass(
        f,
        (hip[0] + 6, hip[1] - 10),
        32.0,
        28.0,
        rot=-0.3,
        seed=2,
        group="trunk",
        cuts=3,
    )
    mass(
        f,
        ((hip[0] + shoulder[0]) / 2, (hip[1] + shoulder[1]) / 2 - 4),
        38.0,
        30.0,
        rot=-0.45,
        seed=3,
        group="trunk",
        cuts=3,
    )
    mass(
        f,
        (shoulder[0] - 14, shoulder[1] + 10),
        26.0,
        22.0,
        rot=-0.4,
        seed=4,
        group="trunk",
        cuts=2,
    )

    # --- the lode ------------------------------------------------------------------
    # The back, which is not stone. Masses of crystal out of the spine,
    # tallest over the shoulders where the Knapper's ridge is tallest, and
    # none of them the size or the angle of the one beside it. Each big one
    # carries two smaller ones off its own root, because a single slab of
    # crystal the size of the hero is a pane of glass: what makes it read as
    # mineral is the number of edges in it.
    for (x, y, angle, length, half), seed in zip(
        (
            (96, 182, -2.0, 22.0, 9.0),
            (112, 166, -2.1, 34.0, 11.5),
            (128, 152, -2.2, 46.0, 14.0),
            (144, 142, -2.35, 38.0, 12.0),
            (158, 136, -2.5, 28.0, 10.0),
            (104, 196, -1.7, 19.0, 7.5),
        ),
        (51, 52, 53, 54, 55, 56),
    ):
        at = (
            x + lean * 0.5 + dx * 0.45,
            y - rise * 0.6 + (front + dy) * 0.45 + drop * 0.6,
        )
        scatter(
            f,
            at,
            7.0,
            [
                (angle + 0.05 * q.breath, length, half),
                (angle + 0.45, length * 0.55, half * 0.6),
                (angle - 0.4, length * 0.42, half * 0.55),
            ],
            mat=mat,
            group="lode",
            seed=seed,
        )
    # The crest: the few pixels of the lode that are allowed to burn, which
    # is where the eye goes when it winds up.
    scatter(
        f,
        (
            130 + lean * 0.5 + dx * 0.45,
            112 - rise * 0.6 + (front + dy) * 0.45 + drop * 0.6,
        ),
        9.0,
        [(-2.2, 16.0, 5.0), (-2.45, 12.0, 4.0), (-1.95, 13.0, 4.2)],
        mat=hot,
        group="crest",
        seed=59,
    )

    # --- the stone it still wears -----------------------------------------------
    # Slabs of the city, hanging off the shoulders and the flank and no
    # longer meeting anywhere. `shed` throws them clear: at half health they
    # come off and the lode is all that is left.
    for (x, y, rx, ry, rot, away), seed in zip(
        (
            (150, 140, 24.0, 13.0, -0.4, (-14, -26)),
            (176, 146, 20.0, 12.0, -0.2, (16, -22)),
            (118, 194, 22.0, 12.0, 0.25, (-22, 10)),
        ),
        (6, 7, 8),
    ):
        if q.shed > 0.92:
            continue
        mass(
            f,
            (
                x + lean * 0.7 + dx * 0.6 + away[0] * q.shed * 2.0,
                y
                - rise * 0.6
                + (front + dy) * 0.6
                + drop * 0.6
                + away[1] * q.shed * 2.0,
            ),
            rx * (1.0 - 0.5 * q.shed),
            ry * (1.0 - 0.5 * q.shed),
            rot=rot + 1.2 * q.shed,
            seed=seed,
            group=f"slab{seed}",
            cuts=2,
        )

    # --- the head --------------------------------------------------------------------
    # The Geode's broken cup at four times the size, slung low at the front
    # on a neck that is all shoulder. Two pieces of stone with the light
    # living in the break: no jaw to read, no eyes to meet.
    # The neck keeps its length from the shoulders, and the head rides it.
    root = (shoulder[0] - 6, shoulder[1] + 12)
    posed = (
        194 + lean * 1.3 - 18.0 * q.rear + 10.0 * q.down + dx * 0.8,
        182 - rise * 0.6 + (front + dy) * 0.8 + drop * 1.4,
    )
    nape = rigid(root, posed, NECK)
    hx = posed[0] + 14 + round(nape[0] - posed[0])
    hy = posed[1] + 6 + round(nape[1] - posed[1])
    f.capsule(
        root,
        (hx - 14, hy - 6),
        26.0,
        STONE,
        end_radius=20.0,
        group="neck",
    )
    mass(
        f,
        (hx - 4, hy - 16),
        22.0,
        13.0,
        rot=-0.3 + 0.3 * q.down,
        seed=9,
        group="crown",
        cuts=2,
    )
    mass(
        f,
        (hx, hy + 14),
        21.0,
        12.0,
        rot=0.14 + 0.3 * q.down,
        seed=10,
        group="jaw",
        cuts=2,
    )
    f.ellipse((hx - 8, hy), (20.0, 8.0), VOID, rotation=-0.12, group="break")
    if q.cup > 0.02:
        f.ellipse(
            (hx + 1, hy + 1),
            (16.0 + 3.0 * q.cup, 6.0 + 3.0 * q.cup),
            lit(q.cup),
            rotation=-0.14,
            group="cup",
        )
        f.ellipse((hx + 7, hy + 1), (4.4, 3.4), spark(q.cup), group="cup")
    # Two stubs on the lips of the break, so the head reads as broken open
    # rather than as a mouth.
    scatter(
        f,
        (hx + 9, hy - 12),
        3.0,
        [(-0.6, 15.0, 5.4), (-0.3, 11.0, 4.4)],
        mat=dull(),
        group="rim",
        seed=57,
    )

    # --- the near limbs ----------------------------------------------------------------
    _hindleg(
        f,
        (90 + lean * 0.2, 198 + drop),
        (102 + 8.0 * q.step, 226 - q.hind * 0.4 + 10.0 * q.down),
        (84 + 12.0 * q.step + 6.0 * q.down, 250 - q.hind),
        True,
        46,
    )
    # The near forelimb: the one the sweep is thrown with. `sweep` runs it
    # from behind the shoulder to the far side of the floor in front.
    knuckle = (
        184
        + lean * 1.4
        - 16.0 * q.step
        - 38.0 * q.rear
        + 22.0 * q.slam
        + 30.0 * q.sweep
        + 16.0 * q.down,
        246 - q.fore + 14.0 * q.rear - 8.0 * abs(q.sweep),
    )
    knuckle = _foreleg(
        f,
        shoulder,
        (
            192 + lean * 1.2 - 8.0 * q.step - 28.0 * q.rear + 20.0 * q.sweep,
            202 - q.fore * 0.4 + front * 0.5,
        ),
        knuckle,
        True,
        60,
    )
    # A seam up the forelimb, as the Knapper carries one: this is the part
    # of it that is about to be swung.
    scatter(
        f,
        (knuckle[0] - 8, (knuckle[1] + 200) / 2),
        6.0,
        [(-1.2, 18.0, 6.0), (-1.6, 13.0, 4.6)],
        mat=mat,
        group="fore_seam",
        seed=58,
    )
    return f


def frame(t: float) -> Canvas:
    """What the preview plays: the idle, by phase."""
    return draw(pose_at("idle", int(t * FRAMES) % FRAMES))


# The broken head is what the edge marker shows: the cup and the stubs on
# the lips of the break.
HEAD_PX = (round(MID + 62), 160, 64)
