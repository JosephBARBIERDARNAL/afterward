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

The orbit never stops. It keeps turning through the walk, the throw and
the death, because three shards that freeze when the body does would read
as pieces stuck to it rather than as pieces it is holding up. The throw is
the orbit tightening onto the core, the arms pushing it out, and one shard
leaving; the death is the hands opening and all of it coming down.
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
from .parts import bone, mass, scatter, shard
from .space import space

TITLE = "The Geode"
HEIGHT_H = 1.2
CELL = 144
MID = 72.0
FLOOR = 143.0

CLIPS = {
    "idle": (56, 24.0, True),
    "walk": (36, 24.0, True),
    "attack": (22, 24.0, False),
    "hurt": (6, 24.0, False),
    "dead": (30, 24.0, False),
}
# The shot leaves on this frame: the hands are at full stretch and the core
# has left them.
STRIKE_FRAMES = {"attack": 13}

FRAMES = CLIPS["idle"][0]
FPS = CLIPS["idle"][1]

# Where the three shards turn: a ring round the CHEST, seen almost
# edge-on. Centred on the hands it swung 14 px clear of the body at its
# widest, which reads as a shot already in flight rather than as an idle,
# and nothing ever passed behind anything — the depth cue needs a trunk to
# hide behind to work at all.
ORBIT = (77.0, 95.0, 18.0, 5.0)
# The segments' lengths at rest (`art/joints.py`): a limb posed by where its
# ends go bends at the joint between them rather than stretching, and the
# trunk and the neck keep theirs however the body sinks.
FAR_LEG = (math.dist((66, 104), (62, 122)), math.dist((62, 122), (65, 136)))
NEAR_LEG = (math.dist((74, 106), (79, 122)), math.dist((79, 122), (76, 136)))
FAR_ARM = (math.dist((66, 84), (71, 99)), math.dist((71, 99), (81, 102)))
NEAR_ARM = (math.dist((78, 86), (90, 97)), math.dist((90, 97), (86, 100)))
TRUNK = math.dist((70, 106), (73, 84))
NECK = math.dist((73, 82), (73, 76))


@dataclass
class Pose:
    """Where the Geode is, in the terms the drawing uses."""

    breath: float = 0.0
    glow: float = 0.35  # the core in its hands, 0 to 1
    skull_glow: float = 0.3  # the cup in the broken skull, 0 to 1
    spin: float = 0.0  # the orbit's phase, a whole turn per unit
    tight: float = 0.0  # the ring drawn in onto the core, 0 to 1
    step: float = 0.0  # which leg is forward, -1 to 1
    lift: float = 0.0  # the near foot off the floor, in pixels
    far_lift: float = 0.0
    wind: float = 0.0  # the core drawn back into the chest, 0 to 1
    throw: float = 0.0  # and pushed out at arm's length, 0 to 1
    recoil: float = 0.0
    down: float = 0.0  # knees gone, hands open, everything falling


def pose_at(clip: str, i: int) -> Pose:
    n, _, loops = CLIPS[clip]
    t = i / n if loops else i / max(1, n - 1)
    if clip == "idle":
        return Pose(
            breath=ease_wave(t, 1),
            glow=0.35 + 0.45 * smooth(pulse(t, 0.4, 0.3)),
            skull_glow=0.3 + 0.5 * smooth(pulse(t, 0.6, 0.3)),
            spin=t,
        )
    if clip == "walk":
        # It does not stride; it carries. The hands stay where they are and
        # the legs go under them, so the core never bobs — which is what
        # separates a caster crossing a room from a swordsman closing.
        return Pose(
            breath=0.5 * ease_wave(t, 2),
            glow=0.4 + 0.2 * abs(ease_wave(t, 2)),
            skull_glow=0.35 + 0.2 * abs(ease_wave(t, 2, 0.25)),
            spin=t,
            step=ease_wave(t, 1),
            lift=8.0 * max(0.0, ease_wave(t, 1, 0.25)),
            far_lift=8.0 * max(0.0, ease_wave(t, 1, -0.25)),
        )
    if clip == "attack":
        # The ring closes onto the core, the core is drawn back into the
        # chest, and then both arms push it out. The shot leaves on the
        # strike frame, so the hands have to be AT full stretch there.
        strike = STRIKE_FRAMES["attack"] / (n - 1)
        wind = strike * 0.7
        if t <= wind:
            k = smooth(t / wind)
            return Pose(
                breath=-0.4 * k,
                glow=0.4 + 0.5 * k,
                skull_glow=0.35 + 0.55 * k,
                spin=t * 2.0,
                tight=k,
                wind=k,
            )
        if t <= strike:
            k = smooth((t - wind) / (strike - wind))
            return Pose(
                breath=-0.4 + 0.8 * k,
                glow=0.9,
                skull_glow=0.9 - 0.3 * k,
                spin=t * 2.0,
                tight=1.0 - 0.4 * k,
                wind=1.0 - k,
                throw=k,
            )
        k = smooth((t - strike) / (1 - strike))
        return Pose(
            breath=0.4 * (1 - k),
            glow=0.9 - 0.55 * k,
            skull_glow=0.6 - 0.25 * k,
            spin=t * 1.5,
            tight=0.6 * (1 - k),
            throw=1.0 - k,
        )
    if clip == "hurt":
        return Pose(
            recoil=1.0 - t, glow=0.85 - 0.3 * t, skull_glow=0.8 - 0.3 * t, spin=t * 0.4
        )
    # Dead: the knees give, the hands open, and everything it was holding up
    # comes down with it — the core, the ring, the light in the skull.
    k = smooth(t)
    return Pose(
        down=k,
        breath=-1.0 * k,
        glow=max(0.0, 0.8 - 1.4 * k),
        skull_glow=max(0.0, 0.75 - 1.3 * k),
        spin=t * 0.5,
        recoil=0.3 * smooth(min(1.0, t * 3)),
    )


def _orbit_shard(f, i: int, q: Pose, front: bool):
    """One of the three, at its place on the ring. The near half of the turn
    is drawn over the body and a quarter larger, the far half behind it and
    dimmer: that difference is the whole of the illusion."""
    cx, cy, rx, ry = ORBIT
    rx *= 1.0 - 0.45 * q.tight
    ry *= 1.0 - 0.45 * q.tight
    a = math.tau * (q.spin + i / 3.0)
    near = math.sin(a)
    if (near > 0) != front:
        return
    x = cx + rx * math.cos(a) + 10.0 * q.throw
    y = cy + ry * near + 26.0 * q.down * (0.6 + 0.4 * i)
    size = (1.0 + 0.3 * near) * (1.0 - 0.5 * q.down)
    if size <= 0.1:
        return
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
        mat=lit(q.glow * (0.55 + 0.45 * depth)),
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
    f.ellipse((hx + 1, hy + 5.0), (7.0, 4.2), STONE, rotation=0.1, group="jaw")
    # The crown, tipped back off the break, so the gap between the two
    # pieces opens forward into a wedge.
    f.ellipse((hx - 1, hy - 5.0), (7.6, 4.6), STONE, rotation=-0.26, group="crown")
    # The break: flat black at the back of it where the two pieces still
    # meet, the crystal burning out of the front.
    f.ellipse((hx - 2, hy), (6.4, 2.6), VOID, rotation=-0.1, group="break")
    if skull_glow > 0.02:
        f.ellipse(
            (hx + 1, hy + 0.5),
            (5.4 + 0.8 * skull_glow, 2.2 + 0.8 * skull_glow),
            lit(skull_glow),
            rotation=-0.12,
            group="cup",
        )
        f.ellipse((hx + 3, hy + 0.5), (1.6, 1.3), spark(skull_glow), group="cup")
    # What is left of the lid: one stub on each lip of the break, so the
    # crack reads as broken rather than as a hinge.
    for at, ang, length in (
        ((hx + 6, hy - 4), -0.5, 6.5),
        ((hx + 6, hy + 5), 0.4, 5.5),
    ):
        shard(f, at, ang, length, 2.4, mat=dull(), group="rim")


def _leg(f, hip, knee, ankle, toe, seed, near):
    """One leg: two chipped lengths, a knee, and a foot that is a lump of
    rock with toes broken off the front of it, `toe` px ahead of the ankle.
    Both legs used to end in a flat slab on the floor, which read as a
    plinth and not as a foot."""
    knee, ankle = limb(hip, knee, ankle, *(NEAR_LEG if near else FAR_LEG))
    mat = STONE if near else STONE_DEEP
    group = f"leg{seed}"
    bone(
        f,
        hip,
        knee,
        7.4 if near else 6.4,
        5.6 if near else 5.0,
        mat=mat,
        seed=seed,
        group=group,
    )
    mass(
        f,
        knee,
        6.0 if near else 5.2,
        5.4 if near else 4.6,
        mat=mat,
        seed=seed + 1,
        group=group,
        cuts=1,
    )
    bone(
        f,
        knee,
        ankle,
        5.6 if near else 5.0,
        4.4 if near else 3.8,
        mat=mat,
        seed=seed + 2,
        group=group,
    )
    # The heel goes with the ankle: left on the floor as the foot lifted, it
    # came away from the shin.
    heel = (ankle[0] + 1, ankle[1] + 3.6)
    mass(
        f, heel, 6.4 if near else 5.6, 3.4, mat=mat, seed=seed + 3, group=group, cuts=1
    )
    for k, reach in enumerate((0.45, 0.8, 1.0)):
        f.ellipse(
            (heel[0] + toe * reach, heel[1] + 1),
            (2.6 - 0.3 * k, 2.2),
            mat,
            group=group,
        )


def draw(q: Pose) -> Canvas:
    f = Canvas(
        size=space.size,
        style=Style(rim=RIM, rim_strength=RIM_STRENGTH, outline=OUTLINE),
    )

    breath, glow = q.breath, q.glow
    sway = 1.6 * breath - 5.0 * q.recoil + 5.0 * q.throw
    sink = 1.2 * breath + 20.0 * q.down
    # The legs hang from the belt, which goes about half as far as the
    # shoulders; the shoulders keep the trunk's length over it, and
    # everything above the belt rides them.
    low_sway, low_sink = sway, sink
    hip = (70 + sway * 0.4, 106 + sink * 0.5)
    posed = (73 + sway, 84 + sink)
    shoulder = rigid(hip, posed, TRUNK)
    sway += round(shoulder[0] - posed[0])
    sink += round(shoulder[1] - posed[1])

    # --- the far half of the orbit --------------------------------------------
    for i in range(3):
        _orbit_shard(f, i, q, front=False)

    # --- the far limbs ---------------------------------------------------------
    _leg(
        f,
        (66 + low_sway * 0.3, 104 + low_sink * 0.5),
        (62 - 6.0 * q.step - 10.0 * q.down, 122 + low_sink * 0.3 + 8.0 * q.down),
        (65 - 10.0 * q.step - 4.0 * q.down, 136 - q.far_lift),
        8.0,
        50,
        False,
    )
    far_shoulder = (66 + sway * 0.8, 84 + sink)
    far_elbow, far_hand = limb(
        far_shoulder,
        (71 + sway + 6.0 * q.throw, 99 + sink * 0.6 + 6.0 * q.down),
        (81 + sway + 14.0 * q.throw - 5.0 * q.wind, 102 - 1.5 * breath + 10.0 * q.down),
        *FAR_ARM,
    )
    bone(
        f,
        far_shoulder,
        far_elbow,
        5.4,
        4.2,
        mat=STONE_DEEP,
        seed=54,
        group="far_arm",
    )
    bone(
        f,
        far_elbow,
        far_hand,
        4.2,
        3.4,
        mat=STONE_DEEP,
        seed=55,
        group="far_arm",
    )

    # --- the mane ---------------------------------------------------------------
    # Off the back of the skull and down the top of the spine, each blade
    # from its own root and none of them the length or the angle it was
    # drawn at. Fanned evenly from one point they read as a feathered wing;
    # the chapter's crystal is a blunt plate at about 4:1, and discrete
    # uneven lumps in the silhouette are what say "rock".
    mane = lit(q.skull_glow * 0.6)
    for root, angle, length, half, seed in (
        ((67, 66), 2.85, 15.0, 4.0, 71),
        ((69, 73), 2.45, 25.0, 5.6, 72),
        ((71, 81), 2.05, 19.0, 4.6, 73),
        ((73, 89), 1.70, 13.0, 3.4, 74),
    ):
        scatter(
            f,
            (root[0] + sway * 1.2, root[1] + sink + 6.0 * q.down),
            1.0,
            [(angle + 0.06 * breath - 0.25 * q.down, length, half)],
            mat=mane,
            group="mane",
            seed=seed,
        )

    # --- the body ----------------------------------------------------------------
    # Narrow the whole way, and broken into three lumps that each catch the
    # light differently: as one smooth column it was unreadable — you could
    # not tell the ribs from the hips from the arm crossing them.
    f.capsule(hip, shoulder, 8.0, STONE, end_radius=9.0, group="trunk")
    mass(
        f,
        (72 + sway, 90 + sink),
        9.6,
        7.6,
        rot=-0.1 + 0.3 * q.down,
        seed=10,
        group="trunk",
        cuts=2,
    )
    mass(
        f,
        (71 + sway, 101 + sink * 0.7),
        8.6,
        6.4,
        rot=0.1,
        seed=11,
        group="trunk",
        cuts=2,
    )
    # Kept small: rounded out behind the leg line it was a rump, and a rump
    # over a braced stance is the most human thing a silhouette can do.
    mass(f, (hip[0], hip[1] + 2), 6.4, 5.4, seed=12, group="trunk", cuts=1)
    # One dim seam low on the hip. Every other golem in the chapter puts
    # some crystal below the waist; without it the bottom 45% of this one is
    # a featureless dark mass that downscales to trousers.
    scatter(
        f,
        (68 + low_sway * 0.4, 108 + low_sink * 0.5),
        3.0,
        [(1.35, 9.0, 2.6), (1.0, 6.0, 2.0)],
        mat=dull(),
        group="hip_seam",
        seed=75,
    )
    mass(
        f,
        (shoulder[0] + 4, shoulder[1] + 1),
        5.4,
        4.8,
        seed=13,
        group="shoulder",
        cuts=1,
    )

    # --- the skull ------------------------------------------------------------------
    hx, hy = 76 + sway * 1.3, 70 + sink + 6.0 * q.down
    nape = (shoulder[0], shoulder[1] - 2)
    posed = (hx - 3, hy + 6)
    throat = rigid(nape, posed, NECK)
    hx += round(throat[0] - posed[0])
    hy += round(throat[1] - posed[1])
    f.capsule(
        nape,
        (hx - 3, hy + 6),
        5.6,
        STONE,
        end_radius=5.0,
        group="neck",
    )
    # A seam at the throat, clear of the arm: the road the light takes from
    # the hands to the cup.
    scatter(
        f,
        (74 + sway, 86 + sink),
        2.0,
        [(-1.5, 7.0, 1.8), (-1.2, 5.0, 1.4)],
        mat=lit(glow * 0.7),
        group="throat",
        seed=76,
    )
    _skull(f, hx, hy, q.skull_glow)

    # --- the near limbs ----------------------------------------------------------------
    _leg(
        f,
        (74 + low_sway * 0.4, 106 + low_sink * 0.5),
        (79 + 6.0 * q.step + 6.0 * q.down, 122 + low_sink * 0.3 + 6.0 * q.down),
        (76 + 10.0 * q.step + 10.0 * q.down, 136 - q.lift),
        10.0,
        60,
        True,
    )
    # The near arm, up and cupped under the core. Throwing, it straightens
    # and pushes forward; winding up, it draws in toward the chest.
    near_shoulder = (78 + sway, 86 + sink)
    elbow, hand = limb(
        near_shoulder,
        (90 + sway + 8.0 * q.throw - 8.0 * q.wind, 97 + sink * 0.5 + 8.0 * q.down),
        (
            86 + sway + 16.0 * q.throw - 6.0 * q.wind,
            100 - 1.5 * breath + 4.0 * q.wind + 12.0 * q.down,
        ),
        *NEAR_ARM,
    )
    bone(f, near_shoulder, elbow, 6.0, 4.6, seed=64, group="arm")
    mass(f, elbow, 5.0, 4.6, seed=65, group="arm", cuts=1)
    bone(f, elbow, hand, 4.6, 3.6, seed=66, group="arm")
    mass(
        f,
        (hand[0], hand[1] + 1),
        5.4,
        3.6,
        rot=-0.2 + 0.5 * q.down,
        seed=67,
        group="hand",
        cuts=1,
    )

    # --- the core, and the near half of the orbit -----------------------------------------
    # Held a little above the hands, never touching them: a stone that is
    # carried looks like luggage, one that floats looks like a shot waiting
    # to be thrown. Winding up it is drawn back into the chest; thrown, it
    # leaves ahead of the hands.
    core = (
        86 + sway - 8.0 * q.wind + 26.0 * q.throw,
        92 - 2.0 * breath + 2.0 * q.wind + 30.0 * q.down,
    )
    if glow > 0.02:
        f.ellipse(core, (3.6 + 1.2 * glow, 3.4 + 1.2 * glow), lit(glow), group="core")
        f.ellipse(core, (1.8, 1.7), spark(glow), group="core")
    for i in range(3):
        _orbit_shard(f, i, q, front=True)
    return f


def frame(t: float) -> Canvas:
    """What the preview plays: the idle, by phase."""
    return draw(pose_at("idle", int(t * FRAMES) % FRAMES))


# The broken skull is what the edge marker shows: the cup, and the first
# blade of the mane behind it.
HEAD_PX = (round(MID - 10), 58, 26)
