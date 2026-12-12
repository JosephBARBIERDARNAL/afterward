"""A — The Knapper.

The Quarry's common body, and the one every other design in the chapter is
read against: a knuckle-walker of black stone, long in the arm and short in
the leg, with a crystal ridge grown along its back and a pair of shard tusks
off the jaw.

- the shoulders are the highest point and the head hangs forward and BELOW
  them. The pack's golems stand upright with the head on top, which is a
  person wearing rock; a mass that carries itself on its hands is not a
  person, and that is the first thing the chapter should say;
- the arms reach the floor and the legs are folded under. At play size the
  silhouette is a wedge rising from front to back — nothing else in the
  chapter leans that way, and nothing in Lantern Marsh did either;
- the back ridge is the accent. It is the only saturated thing above the
  waist, so the player tracks the back of the animal, which is where the
  weight is: the thing winds up by gathering over its hands, and the ridge
  is what shows that;
- the tusks are short and point forward along the jaw, so the head reads as
  a head and not a boulder even where the face is two lit slits;
- its crystal is the least of the four, and the most scattered. It is the
  common body: the one the player sees most and should think least about.

Its moves are an animal's, not a swordsman's. It walks on its knuckles, the
near hand and the far foot going forward together; it attacks by rearing
back over its hands and driving the near fist down through where the player
is standing; and it dies forward onto its face, which is the one direction a
body carried on its arms can fall.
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
    STONE_THIN,
    VOID,
    dull,
    lit,
    spark,
)
from .parts import bone, mass, scatter
from .space import space

TITLE = "The Knapper"
HEIGHT_H = 1.05
CELL = 144
MID = 72.0
FLOOR = 143.0

# Every clip: its frames, the pace it is played at, and whether it loops.
CLIPS = {
    "idle": (48, 24.0, True),
    "walk": (32, 24.0, True),
    "attack": (18, 24.0, False),
    "jump": (8, 24.0, False),
    "fall": (8, 24.0, False),
    "hurt": (6, 24.0, False),
    "dead": (26, 24.0, False),
}
# The frame the blow lands on. Everything before it is spread over the
# attack's wind-up, so the fist has to ARRIVE here rather than still be on
# its way up.
STRIKE_FRAMES = {"attack": 10}

# The segments' lengths at rest (`art/joints.py`): a limb posed by where its
# ends go bends at the joint between them rather than stretching, and the
# neck holds the head its own length off the shoulder.
FAR_ARM = (math.dist((70, 86), (82, 112)), math.dist((82, 112), (80, 137)))
FAR_LEG = (math.dist((45, 112), (53, 128)), math.dist((53, 128), (43, 139)))
NEAR_LEG = (math.dist((53, 113), (63, 128)), math.dist((63, 128), (53, 138)))
NEAR_ARM = (math.dist((80, 88), (88, 114)), math.dist((88, 114), (89, 138)))
NECK = math.dist((78, 92), (90, 98))

FRAMES = CLIPS["idle"][0]
FPS = CLIPS["idle"][1]


@dataclass
class Pose:
    """Where the Knapper is, in the terms the drawing uses."""

    breath: float = 0.0  # the ribs, -1 to 1
    chest: float = 0.0  # the same, a beat behind
    lean: float = 0.0  # weight forward onto the hands, in pixels
    rise: float = 0.0  # the shoulders up off the floor, in pixels
    glow: float = 0.4  # the ridge and the eyes, 0 to 1
    hand: float = 0.0  # the near hand off the floor, in pixels
    far_hand: float = 0.0
    foot: float = 0.0  # the near foot off the floor, in pixels
    far_foot: float = 0.0
    step: float = 0.0  # which side is forward, -1 to 1
    rear: float = 0.0  # reared up over its hands, 0 to 1
    reach: float = 0.0  # the near fist thrown out, in pixels
    air: float = 0.0  # the whole body off the floor, in pixels
    tuck: float = 0.0  # limbs gathered under it, 0 to 1
    recoil: float = 0.0  # knocked back, 0 to 1
    down: float = 0.0  # gone down on its face, 0 to 1


def pose_at(clip: str, i: int) -> Pose:
    n, _, loops = CLIPS[clip]
    t = i / n if loops else i / max(1, n - 1)
    if clip == "idle":
        # Two breaths. The chest fills a beat before the shoulders rise, so
        # the mass looks pushed up by the breath rather than lifted, and the
        # weight rolls forward onto the hands once over the whole loop —
        # slower than the breathing, so the two never line up. The near hand
        # comes off the floor on the second breath and sets down.
        return Pose(
            breath=ease_wave(t, 2),
            chest=ease_wave(t, 2, -0.06),
            lean=3.6 * ease_wave(t, 1, 0.12),
            rise=3.4 * ease_wave(t, 2),
            hand=7.0 * smooth(pulse(t, 0.68, 0.14)),
            glow=0.4
            + 0.22 * smooth(pulse(t, 0.24, 0.26))
            + 0.42 * smooth(pulse(t, 0.74, 0.3)),
        )
    if clip == "walk":
        # A knuckle-walk: the near hand and the FAR foot swing forward
        # together, which is what keeps it from reading as a man on all
        # fours. The body rides highest as it passes over a planted hand, so
        # the bounce turns twice a stride.
        return Pose(
            step=ease_wave(t, 1),
            breath=0.4 * ease_wave(t, 2),
            lean=2.0 + 1.6 * ease_wave(t, 2, 0.1),
            rise=2.2 * abs(ease_wave(t, 2)),
            hand=9.0 * max(0.0, ease_wave(t, 1, 0.25)),
            far_hand=9.0 * max(0.0, ease_wave(t, 1, -0.25)),
            foot=7.0 * max(0.0, ease_wave(t, 1, -0.25)),
            far_foot=7.0 * max(0.0, ease_wave(t, 1, 0.25)),
            glow=0.45 + 0.2 * abs(ease_wave(t, 2)),
        )
    if clip == "attack":
        # Three beats. It rears back over its hands, taking the near one off
        # the floor and drawing it up behind the shoulder; it drives that
        # fist down and forward, arriving ON the strike frame; then it lets
        # its weight down onto it.
        strike = STRIKE_FRAMES["attack"] / (n - 1)
        wind = strike * 0.62
        if t <= wind:
            k = smooth(t / wind)
            return Pose(
                rear=k, hand=26.0 * k, lean=-5.0 * k, rise=5.0 * k, glow=0.4 + 0.5 * k
            )
        if t <= strike:
            k = smooth((t - wind) / (strike - wind))
            return Pose(
                rear=1.0 - k,
                hand=26.0 * (1 - k),
                lean=-5.0 + 13.0 * k,
                rise=5.0 * (1 - k) - 2.0 * k,
                reach=14.0 * k,
                glow=0.9,
            )
        k = smooth((t - strike) / (1 - strike))
        return Pose(
            lean=8.0 * (1 - k),
            reach=14.0 * (1 - k),
            rise=-2.0 * (1 - k),
            glow=0.9 - 0.45 * k,
        )
    if clip == "jump":
        # Gathered and thrown: it drops onto its arms, folds the legs under
        # it and leaves the floor front-first.
        k = smooth(t)
        return Pose(
            tuck=k,
            air=18.0 * k,
            hand=16.0 * k,
            far_hand=14.0 * k,
            foot=10.0 * k,
            far_foot=10.0 * k,
            lean=4.0 * k,
            glow=0.5 + 0.3 * k,
        )
    if clip == "fall":
        # Coming down: the arms reach for the floor ahead of the legs.
        k = smooth(t)
        return Pose(
            tuck=0.5 * (1 - k),
            air=14.0 * (1 - k),
            hand=12.0 * (1 - k),
            far_hand=10.0 * (1 - k),
            foot=8.0 * (1 - k),
            far_foot=8.0 * (1 - k),
            lean=6.0 * k,
            glow=0.5,
        )
    if clip == "hurt":
        return Pose(
            recoil=1.0 - t, lean=-6.0 * (1 - t), rise=-3.0 * (1 - t), glow=0.9 - 0.4 * t
        )
    # Dead: it goes forward onto its face, which is the one way a body
    # carried on its arms can fall. The arms give first, then the hips, and
    # the light goes out of the ridge on the way down.
    k = smooth(t)
    return Pose(
        down=k,
        lean=10.0 * smooth(min(1.0, t * 2.2)),
        rise=-6.0 * k,
        step=0.4 * k,
        glow=max(0.0, 0.85 - 1.1 * k),
    )


def draw(q: Pose) -> Canvas:
    f = Canvas(
        size=space.size,
        style=Style(rim=RIM, rim_strength=RIM_STRENGTH, outline=OUTLINE),
    )

    lean, rise, glow = q.lean, q.rise, q.glow
    # Going down, the whole body drops and flattens: the shoulders come to
    # the floor and the back loses its rise.
    drop = 26.0 * q.down
    flat = 1.0 - 0.45 * q.down
    mat = lit(glow)

    def at(x, y):
        """A point on the body, after the jump's lift and the death's drop."""
        return (x, y - q.air + drop)

    hip = at(49 + lean * 0.4 - 6.0 * q.down, 112 - rise * 0.5 + 2.0 * q.down)
    shoulder = at(80 + lean, 88 - rise + 22.0 * q.down)
    far_shoulder = at(70 + lean * 0.8, 86 - rise * 0.9 + 22.0 * q.down)

    # --- the far limbs, a step deeper ---------------------------------------
    far_knuckle = at(80 + lean * 1.4 + 9.0 * q.step + 16.0 * q.down, 137 - q.far_hand)
    far_elbow = at(
        82 + lean * 1.2 + 4.0 * q.step,
        112 - rise * 0.4 - q.far_hand * 0.4 + 10.0 * q.down,
    )
    far_elbow, far_knuckle = limb(far_shoulder, far_elbow, far_knuckle, *FAR_ARM)
    far_hip = at(45 + lean * 0.3, 112 + 4.0 * q.down)
    far_knee, far_foot = limb(
        far_hip,
        at(53 - 3.0 * q.step, 128 - q.far_foot * 0.5 - 14.0 * q.tuck),
        at(43 - 7.0 * q.step - 4.0 * q.down, 139 - q.far_foot),
        *FAR_LEG,
    )
    bone(f, far_shoulder, far_elbow, 6.0, 4.6, mat=STONE_DEEP, seed=11, group="far_arm")
    bone(f, far_elbow, far_knuckle, 4.6, 4.2, mat=STONE_DEEP, seed=12, group="far_arm")
    mass(
        f,
        (far_knuckle[0], far_knuckle[1] + 1),
        5.4,
        4.6,
        mat=STONE_DEEP,
        seed=13,
        group="far_arm",
        cuts=2,
    )
    bone(
        f,
        far_hip,
        far_knee,
        7.0,
        5.0,
        mat=STONE_DEEP,
        seed=14,
        group="far_leg",
    )
    bone(f, far_knee, far_foot, 5.0, 4.0, mat=STONE_DEEP, seed=15, group="far_leg")
    f.polygon(
        [
            (far_foot[0] - 1, far_foot[1] - 2),
            (far_foot[0] + 17, far_foot[1] - 4),
            (far_foot[0] + 18, far_foot[1] + 4),
            (far_foot[0] - 2, far_foot[1] + 4),
        ],
        STONE_DEEP,
        normal=(-0.1, -0.6, 0.8),
        group="far_leg",
    )

    # --- the back ------------------------------------------------------------
    # One mass from haunch to shoulder, widest over the shoulder blades: the
    # arms hang off the top of it, which is what makes it an ape and not a
    # man leaning over. Hip to shoulder is half an H of ground, so the body
    # is longer front-to-back than it is tall — the one proportion that
    # keeps it from reading as the Anvil's boulder at play size.
    f.capsule(hip, shoulder, 13.0, STONE, end_radius=15.0, group="trunk")
    mass(
        f,
        (hip[0] + 2, hip[1] - 2),
        14.0,
        12.0 * flat,
        rot=-0.35,
        seed=2,
        group="trunk",
        cuts=3,
    )
    mass(
        f,
        ((hip[0] + shoulder[0]) / 2, (hip[1] + shoulder[1]) / 2 - 1),
        14.0,
        11.0 * flat,
        rot=-0.5 + 0.4 * q.down,
        seed=3,
        group="trunk",
        cuts=3,
    )
    # The shoulder blade, standing proud of the back: without it the trunk
    # is one unbroken dome and the arm looks stuck to a boulder.
    mass(
        f,
        (shoulder[0] - 9, shoulder[1] + 3),
        9.0,
        7.4,
        rot=-0.5,
        seed=4,
        group="blade",
        cuts=2,
    )
    # The chest, filling a beat behind: a lower, rounder mass slung under the
    # shoulders and in front of the hips.
    mass(
        f,
        at(68 + lean * 0.8, 108 - rise * 0.4 + 16.0 * q.down),
        11.5 + 0.7 * q.chest,
        10.0 * flat,
        rot=0.25,
        seed=5,
        group="chest",
        cuts=3,
    )

    # --- the ridge ------------------------------------------------------------
    # Shards along the spine, standing up and back off the shoulder blades,
    # tallest over the shoulders where the weight gathers — but knocked off
    # the line they were set on. Evenly spaced, evenly angled, evenly sized,
    # they read as something somebody screwed to its back; a seam is uneven
    # or it is not a seam.
    for (x, y, angle, length, half), seed in zip(
        (
            (55 + lean * 0.5, 105 - rise * 0.6, -2.0, 6.0, 3.0),
            (61 + lean * 0.6, 97 - rise * 0.7, -2.15, 8.5, 3.8),
            (68 + lean * 0.8, 90 - rise * 0.85, -2.3, 11.0, 4.4),
            (76 + lean, 83 - rise, -2.5, 8.5, 3.4),
        ),
        (21, 22, 23, 24),
    ):
        scatter(
            f,
            at(x, y + 22.0 * q.down),
            2.2,
            [(angle + 0.05 * q.breath + 0.5 * q.down, length, half)],
            mat=mat,
            group="ridge",
            seed=seed,
        )
    # Chips broken off the seam, scattered down the flank: the crystal did
    # not grow in one tidy line, so it should not stop in one either.
    scatter(
        f,
        at(62 + lean * 0.6, 108 - rise * 0.5 + 18.0 * q.down),
        5.0,
        [(-2.2, 3.5, 1.6), (-1.8, 2.8, 1.3), (-2.6, 3.0, 1.4)],
        mat=dull(),
        group="chips",
        seed=31,
    )

    # --- the near leg ---------------------------------------------------------
    # Folded under the mass, the knee forward, the foot flat and wide: it
    # props, it does not stride.
    near_hip = at(53 + lean * 0.3, 113 - rise * 0.3 + 4.0 * q.down)
    knee, foot = limb(
        near_hip,
        at(63 + 3.0 * q.step, 128 - q.foot * 0.5 - 16.0 * q.tuck + 6.0 * q.down),
        at(53 + lean * 0.3 + 7.0 * q.step - 2.0 * q.down, 138 - q.foot),
        *NEAR_LEG,
    )
    bone(
        f,
        near_hip,
        knee,
        8.0,
        5.6,
        seed=16,
        group="leg",
    )
    mass(f, knee, 6.4, 5.8, seed=17, group="leg", cuts=1)
    bone(f, knee, foot, 5.6, 4.4, seed=18, group="leg")
    f.polygon(
        [
            (foot[0] - 3, foot[1] - 2),
            (foot[0] + 17, foot[1] - 4),
            (foot[0] + 18, foot[1] + 5),
            (foot[0] - 1, foot[1] + 5),
        ],
        STONE,
        normal=(-0.1, -0.6, 0.8),
        bulge=0.4,
        group="leg",
    )

    # --- the near arm ---------------------------------------------------------
    # Long, straight, and bearing: the elbow stays under the shoulder and the
    # knuckles take the floor. Drawn as two chipped lengths with a knuckle of
    # a joint between them — one tapered capsule shoulder to floor is a
    # sausage, and that is exactly what it looked like.
    knuckle = at(
        89
        + lean * 1.6
        + 2.0 * (q.hand / 7.0)
        - 10.0 * q.step
        + q.reach
        - 22.0 * q.rear
        + 14.0 * q.down,
        138 - q.hand,
    )
    elbow = at(
        88 + lean * 1.4 - 4.0 * q.step + q.reach * 0.4 - 14.0 * q.rear + 10.0 * q.down,
        114 - rise * 0.3 - q.hand * 0.35 + 8.0 * q.down,
    )
    elbow, knuckle = limb(shoulder, elbow, knuckle, *NEAR_ARM)
    bone(f, shoulder, elbow, 9.0, 6.4, seed=19, group="arm")
    mass(f, elbow, 7.4, 6.6, seed=20, group="arm", cuts=1)
    bone(f, elbow, knuckle, 6.4, 5.4, seed=25, group="arm")
    kx, ky = knuckle
    # The hand: knuckles down, the fingers curled under and the thumb out of
    # the silhouette — a fist of rock, not a hand.
    mass(f, (kx, ky + 1), 7.6, 5.0, seed=26, group="arm", cuts=2)
    f.polygon(
        [(kx - 6, ky + 2), (kx + 7, ky + 3), (kx + 7, ky + 5), (kx - 6, ky + 5)],
        STONE_THIN,
        normal=(0.2, 0.45, 0.87),
        group="arm",
    )
    # A seam of crystal up the back of the forearm: it is the part of the
    # animal that is about to be swung, and it says so.
    scatter(
        f,
        ((elbow[0] + kx) / 2 + 4, (elbow[1] + ky) / 2 - 3),
        2.6,
        [(-1.2 + 0.08 * q.breath, 6.5, 2.2), (-1.65, 4.5, 1.7)],
        mat=mat,
        group="forearm_seam",
        seed=42,
    )

    # --- the head, last of all --------------------------------------------------
    # Drawn over the near arm, not under it. The skull is hung forward of
    # the shoulder, so in a side view it IS in front of the arm that hangs
    # off that shoulder — drawn first, the arm wiped the face off.
    #
    # The face is built as three planes at three values, because at 48 px a
    # head is read by its steps and not by its features: a brow worn flat
    # and catching the light, the sockets cut black under it, and a muzzle
    # pushed forward a step darker than the brow with the mouth across it.
    hx, hy = at(
        97 + lean * 1.3 - 14.0 * q.rear + 0.4 * q.reach + 12.0 * q.down,
        99 - rise * 0.7 + 1.2 * q.chest - 6.0 * q.rear + 30.0 * q.down + 4.0 * q.recoil,
    )
    # The head hangs the neck's length off the shoulder, the way it is posed.
    nape = (shoulder[0] - 2, shoulder[1] + 4)
    posed = (hx - 7, hy - 1)
    throat = rigid(nape, posed, NECK)
    hx += round(throat[0] - posed[0])
    hy += round(throat[1] - posed[1])
    f.capsule(
        nape,
        (hx - 7, hy - 1),
        10.0,
        STONE,
        end_radius=8.0,
        group="neck",
    )
    mass(
        f,
        (hx - 1, hy + 1),
        10.0,
        8.2,
        rot=0.18 + 0.3 * q.down,
        seed=6,
        group="head",
        cuts=2,
    )
    # The brow, worn flat: the one plane on the animal that takes the light
    # square on, and the reason the face reads before anything else.
    mass(
        f,
        (hx, hy - 3.5),
        9.4,
        3.6,
        rot=0.1 + 0.3 * q.down,
        seed=7,
        group="brow",
        cuts=1,
        lift=0.22,
    )
    # The sockets, cut deep under it.
    f.ellipse(
        (hx + 2, hy + 1.5),
        (7.6, 2.8),
        VOID,
        rotation=0.08 + 0.3 * q.down,
        group="socket",
    )
    for dx in (0.0, 4.6):
        f.ellipse((hx + 0.5 + dx, hy + 1.4), (1.5, 1.3), spark(glow), group="eye")
    # The muzzle, pushed out in front of the sockets and held a step under
    # the brow, with the mouth cut across it as a black seam.
    mass(
        f,
        (hx + 3, hy + 6.0),
        8.0,
        4.4,
        rot=0.12 + 0.3 * q.down,
        seed=8,
        group="jaw",
        cuts=2,
        lift=-0.05,
    )
    f.polygon(
        [
            (hx - 2, hy + 5.6),
            (hx + 10, hy + 4.8),
            (hx + 10, hy + 6.2),
            (hx - 2, hy + 7.0),
        ],
        VOID,
        group="mouth",
    )
    # The tusks, up out of the lower jaw at its corners.
    scatter(
        f,
        (hx + 7.5, hy + 8.5),
        1.8,
        [(-0.45, 5.5, 1.7), (-0.18, 4.0, 1.5)],
        mat=mat,
        group="tusk",
        seed=41,
    )
    return f


def frame(t: float) -> Canvas:
    """What the preview plays: the idle, by phase."""
    return draw(pose_at("idle", int(t * FRAMES) % FRAMES))


# The head is what the edge marker shows: the tusks and the two lit slits
# are the whole of the animal's face.
HEAD_PX = (round(MID + 18), 90, 22)
