"""The hero's moves, posed on `q_rig`'s skeleton: what each clip does, frame
by frame. The body drawn on them is Lean's (`l_rig.py`), and every move sets
off from Lean's stance (`l_rig.IDLE`).

Every clip runs at 24 fps. `clip_frames(name)` gives, for each frame of a
clip, the pose, the effects' clock, the extra effects and how the preview
should show it (lifted off the floor, moved along it, tinted by a hit, with
afterimages). `q_preview.py` renders them.

The clips: `idle`, `punch_1` (a jab), `punch_2` (a cross), `punch_3` (a side
kick, the combo's third hit), the Sword's `sword_sweep` (an arc coming down),
`sword_rise` (one rising) and `sword_thrust`, `dash`, `hit` (taking a blow),
`jump` and `run`, the blows of a weapon in both hands (`axe_chop`,
`axe_cleave`, `axe_air`, `axe_slam`, `sword_slam`), and each weapon shown as
the hero turns to it in the Hub (`draw_hands`, `draw_sword`, `draw_axe`).
Every weapon is dust: it leaves the arm and shapes itself for the blow, and
falls back into the body after it.
"""

from __future__ import annotations

import math
from dataclasses import dataclass, field, replace
from typing import Any

from .l_rig import IDLE, lean_idle
from .q_rig import (
    FORE,
    HAFT,
    SHIN,
    THIGH,
    UPPER,
    Fx,
    Pose,
    Torso,
    ankles,
    fists,
    rint,
)

FPS = 24
TICK = 1 / 64  # the effects' clock: the idle loop is 64 frames


@dataclass
class Shown:
    """How the preview shows one frame beside the sprite itself."""

    lift: float = 0.0  # px off the floor
    advance: float = 0.0  # px moved along the floor since the last frame
    flash: float = 0.0  # 0..1, the body blanched by a blow
    shake: int = 0  # px the sprite is jolted sideways
    ghosts: list = field(default_factory=list)  # [(pose, t, px behind)], nearest first
    slide_x: float = 0.0  # px the body has moved sideways within its stage
    wall: bool = False  # a wall stands before the body (the wall jump)
    mirror: bool = False  # the body turned round (facing away from the wall)
    dissolve: float = 0.0  # 0..1, the body burnt away (death)


def ease(kind, x):
    x = min(1.0, max(0.0, x))
    if kind == "in":
        return x * x
    if kind == "out":
        return 1 - (1 - x) ** 2
    if kind == "snap":  # most of the way at once, then settling
        return 1 - (1 - x) ** 3.5
    if kind == "inout":
        return x * x * (3 - 2 * x)
    return x


def keyed(keys, i):
    """The pose at frame `i` between keyframes [(frame, pose, ease to it)]."""
    if i <= keys[0][0]:
        return keys[0][1]
    for (f0, p0, _), (f1, p1, e) in zip(keys, keys[1:]):
        if f0 <= i <= f1:
            return p0.mix(p1, ease(e, (i - f0) / (f1 - f0)))
    return keys[-1][1]


def idle_pose(i):
    """The idle's own pose on its frame `i`: Lean's stance, breathing."""
    return lean_idle(i)


G = IDLE


def pose(**kw):
    return replace(G, **kw)


# --- punch 1: a jab with the lead fist --------------------------------------

JAB = [
    (0, G, "linear"),
    (
        3,
        pose(
            pelvis=(65, 100.5),
            chest=(67, 81),
            head=(75, 70),
            f_fist=(82, 84),
            n_fist=(56, 93),
        ),
        "inout",
    ),
    (
        5,
        pose(
            pelvis=(67.5, 100),
            chest=(73, 80),
            head=(81, 69),
            f_fist=(103, 78),
            f_elbow=(0.1, 1),
            n_fist=(63, 88),
            f_ankle=(80, 122),
            f_hot=1.0,
            wind_len=1.2,
        ),
        "snap",
    ),
    (
        7,
        pose(
            pelvis=(68, 100),
            chest=(74, 80),
            head=(82, 69),
            f_fist=(104, 78),
            f_elbow=(0.1, 1),
            n_fist=(63, 88),
            f_ankle=(80, 122),
            f_hot=0.8,
            wind_len=1.15,
        ),
        "linear",
    ),
    (
        11,
        pose(
            pelvis=(66.5, 100),
            chest=(71, 80),
            head=(79, 69),
            f_fist=(93, 80),
            n_fist=(59, 91),
            f_ankle=(78, 122),
            f_hot=0.2,
        ),
        "inout",
    ),
    (15, G, "inout"),
]

# --- punch 2: a cross with the rear fist, stepping into it ------------------

CROSS = [
    (0, G, "linear"),
    (
        4,
        pose(
            pelvis=(64.5, 101),
            chest=(65, 82),
            head=(73, 71),
            n_fist=(50, 92),
            n_elbow=(-1, 0.2),
            f_fist=(84, 83),
        ),
        "inout",
    ),
    (
        7,
        pose(
            pelvis=(71, 100),
            chest=(79, 82),
            head=(85, 72),
            n_fist=(108, 87),
            n_elbow=(0, 1),
            f_fist=(83, 85),
            n_ankle=(58, 122),
            n_foot="toe",
            f_ankle=(86, 122),
            n_hot=1.0,
            wind_len=1.35,
            n_shoulder=(7, 0),
            n_reach=1.18,
        ),
        "snap",
    ),
    (
        10,
        pose(
            pelvis=(71.5, 100),
            chest=(80, 82),
            head=(86, 72),
            n_fist=(109, 87),
            n_elbow=(0, 1),
            f_fist=(83, 85),
            n_ankle=(58, 122),
            n_foot="toe",
            f_ankle=(86, 122),
            n_hot=0.8,
            wind_len=1.3,
            n_shoulder=(7, 0),
            n_reach=1.08,
        ),
        "linear",
    ),
    (
        14,
        pose(
            pelvis=(68, 100),
            chest=(73, 81),
            head=(81, 70),
            n_fist=(80, 90),
            f_fist=(85, 83),
            n_ankle=(56, 122),
            f_ankle=(81, 122),
            n_hot=0.2,
            n_shoulder=(3, 0),
        ),
        "inout",
    ),
    (19, G, "inout"),
]

# --- the Sword: a blade of dust out of the near fist ---------------------------
# The blade forms out of the forearm as the arm winds up, is swung through
# the blow and falls back into the body as it settles. Only a short blade is
# drawn on the body: the game draws the blade over the blow as long as it
# reaches (`art/hero/blade.py`), which grows with the dust held.

# An arc coming down: raised high behind the head, swept down across the
# front to the floor ahead.
SWORD_SWEEP = [
    (0, G, "linear"),
    (
        3,
        pose(
            pelvis=(64, 100.5),
            chest=(64, 81),
            head=(70, 70),
            n_fist=(56, 60),
            n_elbow=(-1, -0.3),
            f_fist=(78, 90),
            f_elbow=(1, 0.3),
            n_hot=0.3,
        ),
        "inout",
    ),
    (
        6,
        pose(
            pelvis=(69, 100.5),
            chest=(76, 83),
            head=(83, 73),
            n_fist=(96, 98),
            n_elbow=(0, 1),
            f_fist=(66, 96),
            n_ankle=(56, 124),
            f_ankle=(82, 124),
            n_hot=1.0,
            n_reach=1.15,
            n_shoulder=(5, 0),
            wind_len=1.25,
        ),
        "snap",
    ),
    (
        8,
        pose(
            pelvis=(69.5, 100.5),
            chest=(77, 84),
            head=(84, 74),
            n_fist=(88, 108),
            n_elbow=(0, 1),
            f_fist=(66, 96),
            n_ankle=(56, 124),
            f_ankle=(82, 124),
            n_hot=0.7,
            n_shoulder=(5, 0),
            wind_len=1.2,
        ),
        "linear",
    ),
    (
        12,
        pose(
            pelvis=(67, 100),
            chest=(70, 81),
            head=(76, 70),
            n_fist=(68, 100),
            f_fist=(72, 98),
            n_ankle=(57, 124),
            f_ankle=(78, 124),
            n_hot=0.1,
        ),
        "inout",
    ),
    (16, G, "inout"),
]

# One rising: from low behind the hip, swung up across the front over the
# head.
SWORD_RISE = [
    (0, G, "linear"),
    (
        4,
        pose(
            pelvis=(64.5, 101.5),
            chest=(63, 83),
            head=(69, 72),
            n_fist=(50, 104),
            n_elbow=(-1, 0.3),
            f_fist=(78, 88),
            f_elbow=(1, 0.3),
            n_hot=0.3,
        ),
        "inout",
    ),
    (
        7,
        pose(
            pelvis=(69, 99.5),
            chest=(75, 79),
            head=(81, 68),
            n_fist=(92, 62),
            n_elbow=(0, 1),
            f_fist=(64, 92),
            n_ankle=(56, 124),
            n_foot="toe",
            f_ankle=(82, 124),
            n_hot=1.0,
            n_reach=1.15,
            n_shoulder=(5, -2),
            wind_len=1.25,
        ),
        "snap",
    ),
    (
        9,
        pose(
            pelvis=(69, 99.5),
            chest=(75, 78),
            head=(81, 67),
            n_fist=(84, 54),
            n_elbow=(0, 1),
            f_fist=(64, 92),
            n_ankle=(56, 124),
            n_foot="toe",
            f_ankle=(82, 124),
            n_hot=0.7,
            n_shoulder=(5, -2),
            wind_len=1.2,
        ),
        "linear",
    ),
    (
        13,
        pose(
            pelvis=(67, 100),
            chest=(70, 80),
            head=(76, 69),
            n_fist=(70, 92),
            f_fist=(72, 98),
            n_ankle=(57, 124),
            f_ankle=(78, 124),
            n_hot=0.1,
        ),
        "inout",
    ),
    (17, G, "inout"),
]

# The Heavy's thrust: drawn back on the rear foot, then driven straight
# ahead in a long lunge, the far hand guiding the blow.
SWORD_THRUST = [
    (0, G, "linear"),
    (
        5,
        pose(
            pelvis=(62, 101.5),
            chest=(60, 82),
            head=(66, 71),
            n_fist=(50, 86),
            n_elbow=(-1, 0.3),
            f_fist=(76, 84),
            f_elbow=(1, 0.3),
            n_ankle=(54, 124),
            f_ankle=(74, 124),
            n_hot=0.4,
        ),
        "inout",
    ),
    (
        9,
        pose(
            pelvis=(73, 101),
            chest=(84, 84),
            head=(91, 75),
            n_fist=(112, 86),
            n_elbow=(0, 1),
            f_fist=(66, 98),
            n_ankle=(54, 124),
            n_foot="toe",
            f_ankle=(92, 124),
            n_hot=1.0,
            n_reach=1.2,
            n_shoulder=(7, 0),
            wind_len=1.4,
        ),
        "snap",
    ),
    (
        12,
        pose(
            pelvis=(73, 101),
            chest=(83, 84),
            head=(90, 75),
            n_fist=(110, 87),
            n_elbow=(0, 1),
            f_fist=(66, 98),
            n_ankle=(54, 124),
            n_foot="toe",
            f_ankle=(92, 124),
            n_hot=0.8,
            n_reach=1.1,
            n_shoulder=(7, 0),
            wind_len=1.3,
        ),
        "linear",
    ),
    (
        17,
        pose(
            pelvis=(69, 100),
            chest=(74, 81),
            head=(80, 70),
            n_fist=(84, 94),
            f_fist=(76, 96),
            n_ankle=(57, 124),
            f_ankle=(84, 124),
            n_hot=0.2,
        ),
        "inout",
    ),
    (22, G, "inout"),
]

# Each Sword clip: its keys, the frame its blow lands on, how far the sword
# is made [(frame, form, ease)], its length on the body, and the side its
# edge is on (1 clockwise of it, -1 the other).
SWORDS = {
    "sword_sweep": (
        SWORD_SWEEP,
        6,
        [(0, 0, "linear"), (4, 1, "out"), (9, 1, "linear"), (14, 0, "in")],
        28.0,
        1,
    ),
    "sword_rise": (
        SWORD_RISE,
        7,
        [(0, 0, "linear"), (4, 1, "out"), (10, 1, "linear"), (15, 0, "in")],
        28.0,
        -1,
    ),
    "sword_thrust": (
        SWORD_THRUST,
        9,
        [(0, 0, "linear"), (5, 1, "out"), (13, 1, "linear"), (18, 0, "in")],
        24.0,
        1,
    ),
}


def sword_at(p: Pose):
    """Where the sword is held in pose `p`: the near fist, and the angle of
    the line from the shoulder through it."""
    hx, hy = fist_of(p, "n")
    sx, sy = p.chest[0] - 4, p.chest[1] + 1
    return (hx, hy), math.atan2(-(hy - sy), hx - sx)


def tip_of(hilt, angle, length):
    return (hilt[0] + math.cos(angle) * length, hilt[1] - math.sin(angle) * length)


def pour(p: Pose, hand, tip, form, falling, i):
    """The dust on its way while a weapon is half made: off the chest and
    down the arm into the hand as it forms; off the weapon in a sagging arc
    back into the chest as it falls."""
    if not 0 < form < 1:
        return []
    chest = (p.chest[0] - 1, p.chest[1] + 7)
    specks = []
    for k in range(11):
        u = (k * 0.618 + i * 0.13) % 1.0
        side = math.sin(k * 7.3) * 4
        if falling:
            v = (k * 0.382) % 1.0  # which stretch of the weapon it left
            a = (hand[0] + (tip[0] - hand[0]) * v, hand[1] + (tip[1] - hand[1]) * v)
            b, sag = chest, 6 * math.sin(math.pi * u)
        else:
            a, b, sag = chest, hand, 0.0
        at = (
            a[0] + (b[0] - a[0]) * u + math.cos(k * 4.1) * 3,
            a[1] + (b[1] - a[1]) * u + side + sag,
        )
        specks.append((at, 0.15 + 0.45 * (k * 0.382 % 1.0)))
    return specks


def heat_of(i, hit):
    """How hot a weapon burns on frame `i`: white as its blow lands."""
    return max(0.0, 1.0 - abs(i - hit) / 4) if i >= hit - 3 else 0.0


def sword_fx(name, i):
    """The Sword's effects on frame `i`: the sword forming, swung and falling
    back into the body, its point's arc around the blow."""
    keys, hit, forms, length, turn = SWORDS[name]
    fx = Fx()
    p = keyed(keys, i)
    form = value_at(forms, i)
    hilt, angle = sword_at(p)
    fx.swords.append((hilt, angle, form, length, heat_of(i, hit), turn))
    fx.specks += pour(p, hilt, tip_of(hilt, angle, length), form, i > hit, i)
    if hit - 2 <= i <= hit + 3:
        path = [tip_of(*sword_at(keyed(keys, i - k * 0.3)), length) for k in range(9)]
        heat = 1.0 if i <= hit + 1 else 1.0 - (i - hit - 1) * 0.3
        fx.streaks.append((path, heat, 30.0))
    if hit <= i < hit + 5:
        at = tip_of(*sword_at(keyed(keys, hit)), length)
        fx.bursts.append((at, (i - hit) / 5, 1.2, 0.9))
    return fx


# The Hands' dust: which limb each blow wraps, and how far it is wound
# [(frame, form, ease)].
WRAPS = {
    "punch_1": (
        ("f",),
        [(0, 0, "linear"), (3, 1, "out"), (8, 1, "linear"), (14, 0, "in")],
    ),
    "punch_2": (
        ("n",),
        [(0, 0, "linear"), (5, 1, "out"), (11, 1, "linear"), (17, 0, "in")],
    ),
    "punch_3": (
        ("leg",),
        [(0, 0, "linear"), (5, 1, "out"), (11, 1, "linear"), (19, 0, "in")],
    ),
    "ground_slam": (
        ("n", "f"),
        [(0, 0.3, "linear"), (4, 1, "out"), (17, 1, "linear"), (22, 0, "in")],
    ),
}


def wraps_fx(fx: Fx, name, p: Pose, i, hit):
    """Adds the dust wrapped round what the blow lands with on frame `i`."""
    limbs, forms = WRAPS[name]
    form = value_at(forms, i)
    for limb in limbs:
        fx.wraps.append((limb, form, heat_of(i, hit)))
        end = ankles(p)[0] if limb == "leg" else fist_of(p, limb)
        fx.specks += pour(p, end, end, form, i > hit, i)


# --- punch 3: a high kick with the rear leg ----------------------------------
# After a muay thai kick: the body thrown back as a counterweight, the
# standing leg straight, the kicking leg straight and raised steeply to head
# height, the instep leading, both fists held tight in guard by the face.

KICK = [
    (0, G, "linear"),
    # the knee driven up, the body starting to lean back, fists tucked in
    (
        4,
        pose(
            pelvis=(66, 99),
            chest=(62, 80),
            head=(69, 70),
            n_ankle=(73, 100),
            n_knee=(1, -1),
            n_foot="toe",
            f_ankle=(74, 122),
            n_fist=(70, 82),
            n_elbow=(-0.4, 1),
            f_fist=(77, 78),
            f_elbow=(0, 1),
            wind_len=1.1,
        ),
        "inout",
    ),
    # the leg whipped straight up and out, the body thrown far back
    (
        7,
        pose(
            pelvis=(68, 97),
            chest=(56, 84),
            head=(59, 76),
            n_ankle=(104, 74),
            n_knee=(0, -1),
            n_foot="high",
            n_leg_reach=1.14,
            f_ankle=(72, 122),
            n_fist=(64, 96),
            n_elbow=(-1, 0.2),
            f_fist=(68, 78),
            f_elbow=(0, 1),
            wind_rot=0.2,
            wind_len=1.4,
            n_hot=0.6,
        ),
        "snap",
    ),
    (
        10,
        pose(
            pelvis=(68, 97),
            chest=(56, 84),
            head=(59, 76),
            n_ankle=(105, 74),
            n_knee=(0, -1),
            n_foot="high",
            n_leg_reach=1.1,
            f_ankle=(72, 122),
            n_fist=(64, 96),
            n_elbow=(-1, 0.2),
            f_fist=(68, 78),
            f_elbow=(0, 1),
            wind_rot=0.2,
            wind_len=1.35,
            n_hot=0.4,
        ),
        "linear",
    ),
    # folded back down through the chamber, then set down
    (
        14,
        pose(
            pelvis=(66, 99),
            chest=(61, 81),
            head=(68, 71),
            n_ankle=(74, 102),
            n_knee=(1, -1),
            n_foot="toe",
            f_ankle=(74, 122),
            n_fist=(68, 84),
            f_fist=(78, 80),
        ),
        "inout",
    ),
    (
        18,
        pose(
            pelvis=(65.5, 100.5),
            chest=(68, 81),
            head=(76, 70),
            n_ankle=(56, 122),
            f_ankle=(77, 122),
        ),
        "inout",
    ),
    (23, G, "inout"),
]

# --- the dash: a coil, a low burst forward, a brake -------------------------

DASH = [
    (0, G, "linear"),
    (
        2,
        pose(
            pelvis=(65, 103),
            chest=(71, 85),
            head=(79, 75),
            n_fist=(56, 96),
            f_fist=(82, 88),
        ),
        "inout",
    ),
    # thrown forward low, the body near flat, arms and legs streaming back
    (
        4,
        pose(
            pelvis=(66, 104),
            chest=(83, 95),
            head=(92, 89),
            n_ankle=(45, 118),
            n_foot="toe",
            f_ankle=(76, 119),
            f_foot="toe",
            n_fist=(52, 97),
            n_elbow=(0, -1),
            f_fist=(62, 95),
            f_elbow=(0, -1),
            wind_rot=0.5,
            wind_len=1.75,
        ),
        "snap",
    ),
    (
        11,
        pose(
            pelvis=(66, 104),
            chest=(84, 96),
            head=(93, 90),
            n_ankle=(44, 117),
            n_foot="toe",
            f_ankle=(75, 118),
            f_foot="toe",
            n_fist=(51, 98),
            n_elbow=(0, -1),
            f_fist=(61, 96),
            f_elbow=(0, -1),
            wind_rot=0.5,
            wind_len=1.7,
        ),
        "linear",
    ),
    # the front foot thrown out to brake, the body rearing up over it
    (
        14,
        pose(
            pelvis=(64, 102),
            chest=(67, 84),
            head=(75, 74),
            n_ankle=(52, 122),
            f_ankle=(83, 122),
            n_fist=(58, 92),
            f_fist=(84, 85),
            wind_rot=-0.15,
            wind_len=1.25,
        ),
        "out",
    ),
    (19, G, "inout"),
]
DASH_SPEED = {
    i: v
    for i, v in zip(range(3, 16), (3, 9, 9, 8.5, 8.5, 8, 8, 7.5, 7, 6, 3.5, 1.5, 0.5))
}

# --- taking a blow ------------------------------------------------------------

HIT = [
    (0, G, "linear"),
    # snapped back from the front: the head thrown back, the arms flung out
    (
        1,
        pose(
            pelvis=(63, 100),
            chest=(61, 81),
            head=(66, 71),
            n_fist=(52, 84),
            n_elbow=(-1, 0),
            f_fist=(73, 76),
            f_elbow=(0, 1),
            wind_rot=-0.9,
            wind_len=1.5,
            n_hot=1.0,
        ),
        "snap",
    ),
    (
        3,
        pose(
            pelvis=(62, 101),
            chest=(58, 83),
            head=(62, 74),
            n_ankle=(54, 122),
            f_ankle=(75, 122),
            n_fist=(50, 88),
            n_elbow=(-1, 0),
            f_fist=(70, 80),
            f_elbow=(0, 1),
            wind_rot=-0.7,
            wind_len=1.4,
            n_hot=0.7,
        ),
        "out",
    ),
    (
        8,
        pose(
            pelvis=(64, 101),
            chest=(64, 82),
            head=(71, 72),
            n_fist=(53, 93),
            f_fist=(80, 85),
            wind_rot=-0.2,
            n_hot=0.2,
        ),
        "inout",
    ),
    (15, G, "inout"),
]

# --- the jump: crouch, launch, rise, tuck, fall, land -----------------------

JUMP = [
    (0, G, "linear"),
    # the crouch, both arms swung back
    (
        3,
        pose(
            pelvis=(65.5, 106),
            chest=(71, 87),
            head=(79, 76),
            n_fist=(52, 100),
            n_elbow=(-1, 0.3),
            f_fist=(70, 99),
            f_elbow=(-1, 0.3),
        ),
        "inout",
    ),
    # the launch: legs driven straight, arms thrown forward, not overhead
    (
        6,
        pose(
            pelvis=(66, 98),
            chest=(69, 78),
            head=(76, 67),
            n_ankle=(59, 124),
            f_ankle=(70, 124),
            n_foot="toe",
            f_foot="toe",
            n_fist=(74, 80),
            n_elbow=(-0.3, 1),
            f_fist=(90, 78),
            f_elbow=(-0.3, 1),
            wind_rot=0.7,
            wind_len=1.25,
        ),
        "snap",
    ),
    (
        11,
        pose(
            pelvis=(66, 98),
            chest=(69, 78),
            head=(76, 67),
            n_ankle=(57, 121),
            f_ankle=(74, 116),
            n_foot="toe",
            f_foot="toe",
            n_fist=(68, 85),
            n_elbow=(-0.3, 1),
            f_fist=(88, 81),
            f_elbow=(-0.3, 1),
            wind_rot=0.9,
            wind_len=1.25,
        ),
        "out",
    ),
    # the apex: knees tucked, fists in guard
    (
        18,
        pose(
            pelvis=(66, 97),
            chest=(70, 78),
            head=(78, 67),
            n_ankle=(60, 114),
            f_ankle=(77, 111),
            n_foot="toe",
            f_foot="toe",
            n_fist=(64, 88),
            f_fist=(86, 82),
            wind_rot=0.1,
            wind_len=0.9,
        ),
        "inout",
    ),
    (
        26,
        pose(
            pelvis=(66, 98),
            chest=(70, 79),
            head=(78, 68),
            n_ankle=(57, 122),
            f_ankle=(76, 120),
            n_foot="toe",
            f_foot="toe",
            n_fist=(58, 85),
            f_fist=(87, 79),
            wind_rot=-0.7,
            wind_len=1.25,
        ),
        "inout",
    ),
    (
        30,
        pose(
            pelvis=(66, 99),
            chest=(70, 80),
            head=(78, 69),
            n_ankle=(56, 123),
            f_ankle=(77, 123),
            n_fist=(56, 87),
            f_fist=(87, 80),
            wind_rot=-0.8,
            wind_len=1.3,
        ),
        "in",
    ),
    # the landing squash
    (
        31,
        pose(
            pelvis=(65.5, 107),
            chest=(71, 88),
            head=(79, 77),
            n_fist=(52, 100),
            n_elbow=(-1, 0.3),
            f_fist=(80, 96),
            f_elbow=(-1, 0.3),
            wind_rot=-0.4,
            wind_len=1.1,
        ),
        "linear",
    ),
    (
        34,
        pose(
            pelvis=(65.5, 104),
            chest=(70, 85),
            head=(78, 74),
            n_fist=(53, 98),
            f_fist=(83, 90),
            wind_rot=-0.15,
        ),
        "out",
    ),
    (40, G, "inout"),
]
JUMP_FRAMES = 41
LIFT = (6, 31, 46)  # off the floor on frame 6, back on 31, peak height in px


def jump_height(i):
    a, b, h = LIFT
    if not a < i < b:
        return 0.0
    u = (i - a) / (b - a)
    return 4 * h * u * (1 - u)


# --- gaits: the run and the walk ----------------------------------------------
# A gait is a leg's joint angles over a stride, the body's height over each
# half-stride and how the arms swing. The planted foot is pinned to the floor
# (the knee takes up the difference) for the first `stance` of a stride; a
# foot in the air never dips through it.


@dataclass
class Gait:
    cycle: int  # frames a stride takes (both legs)
    stance: float  # the share of a stride a foot is planted
    leg: (
        list  # [(phase, thigh, knee)], degrees: the thigh from straight down, + forward
    )
    bob: list  # [(share of a half-stride, px below the idle's pelvis, unused)]
    lean: tuple  # the chest from the pelvis, px
    head: tuple  # the head from the chest, px
    arm_swing: float  # degrees each way the upper arm swings
    arm_bend: float  # degrees the elbow stays bent
    arm_forward: float  # degrees the swing is centred ahead of straight down
    wind_rot: float
    wind_len: float


RUN = Gait(
    cycle=16,
    stance=0.3,  # the rest of each half-stride both feet are off the floor
    leg=[
        (0.00, 30, 14),  # the footfall, reaching ahead
        (0.10, 16, 32),  # taking the weight
        (0.20, -8, 24),  # driving under the body
        (0.30, -36, 10),  # pushing off, the leg straight behind
        (0.46, -26, 84),  # in the air: the heel kicking up behind
        (0.66, 22, 116),  # the knee driven through, high
        (0.84, 52, 66),  # reaching out for the next footfall
    ],
    bob=[
        (0.00, 1.0, 0),  # the footfall
        (0.22, 2.5, 0),  # the leg folding under the weight
        (0.60, -1.0, 0),  # the push-off
        (0.80, -4.0, 0),  # the top of the flight
    ],
    lean=(10, -18),
    head=(10, -9),
    arm_swing=42,
    arm_bend=88,
    arm_forward=8,
    wind_rot=0.35,
    wind_len=1.4,
)
# A prowling walk, upright, guard loose: one foot always on the floor,
# both on it as the weight passes from one to the other.
WALK = Gait(
    cycle=24,
    stance=0.62,
    leg=[
        (0.00, 22, 6),  # the heel set down ahead
        (0.14, 12, 18),  # taking the weight, the knee giving
        (0.34, -4, 8),  # passing over it
        (0.56, -20, 12),  # rolling onto the toes behind
        (0.70, -12, 44),  # lifted, the knee folding
        (0.86, 12, 40),  # swung through
    ],
    bob=[
        (0.00, 0.5, 0),  # both feet down
        (0.18, 1.5, 0),  # the knee giving under the weight
        (0.60, -1.0, 0),  # up over the straight leg
    ],
    lean=(6, -19),
    head=(9, -10),
    arm_swing=16,
    arm_bend=62,
    arm_forward=10,
    wind_rot=0.15,
    wind_len=1.05,
)
# kept for the preview's footfalls
RUN_CYCLE = RUN.cycle
RUN_FRAMES = 2 * RUN.cycle
WALK_FRAMES = 2 * WALK.cycle


def cyclic(keys, p):
    """A smooth curve (Catmull-Rom) through cyclic keys [(phase, a, b)]."""
    n = len(keys)
    for i in range(n):
        p0, p1 = keys[i][0], keys[(i + 1) % n][0] + (1 if i == n - 1 else 0)
        q = p if p >= keys[0][0] else p + 1
        if p0 <= q < p1:
            u = (q - p0) / (p1 - p0)
            out = []
            for c in (1, 2):
                v0, v1, v2, v3 = (keys[(i + k) % n][c] for k in (-1, 0, 1, 2))
                out.append(
                    0.5
                    * (
                        (2 * v1)
                        + (-v0 + v2) * u
                        + (2 * v0 - 5 * v1 + 4 * v2 - v3) * u * u
                        + (-v0 + 3 * v1 - 3 * v2 + v3) * u**3
                    )
                )
            return out
    return [keys[0][1], keys[0][2]]


def limb(root, a, bend, l1, l2):
    """A two-bone limb by its angles: the first bone `a` degrees from
    straight down (+ forward), the second bent `bend` further (+ forward)."""
    r1, r2 = math.radians(a), math.radians(a + bend)
    mid = (root[0] + l1 * math.sin(r1), root[1] + l1 * math.cos(r1))
    end = (mid[0] + l2 * math.sin(r2), mid[1] + l2 * math.cos(r2))
    return mid, end


def hint(root, mid, end):
    """Which way a solved joint should bend to land on `mid`."""
    return (mid[0] - (root[0] + end[0]) / 2, mid[1] - (root[1] + end[1]) / 2)


def gait_pose(g: Gait, i):
    pn = (i / g.cycle) % 1.0
    pf = (pn + 0.5) % 1.0
    pelvis0 = (66.0, 99.0)
    tor = Torso(pelvis0, (pelvis0[0] + g.lean[0], pelvis0[1] + g.lean[1]))
    legs = {}
    for side, p, hip in (("n", pn, tor.at((62, 99))), ("f", pf, tor.at((68, 99)))):
        a, b = cyclic(g.leg, p)
        legs[side] = (p, hip, *limb(hip, a, -b, THIGH, SHIN))
    dy = cyclic(g.bob, (pn % 0.5) * 2)[0]
    pelvis = (pelvis0[0], pelvis0[1] + dy)
    chest = (pelvis[0] + g.lean[0], pelvis[1] + g.lean[1])
    head = (chest[0] + g.head[0], chest[1] + g.head[1])
    tor = Torso(pelvis, chest)

    def foot_style(p):
        if p < g.stance:
            return "toe" if p > g.stance * 0.72 else "flat"
        return "toe" if p < 0.8 else "flat"

    kw: dict[str, Any] = {}
    for side in ("n", "f"):
        p, hip, knee, ank = legs[side]
        hip, knee, ank = (
            (hip[0], hip[1] + dy),
            (knee[0], knee[1] + dy),
            (ank[0], ank[1] + dy),
        )
        style = foot_style(p)
        sole = 4 if style == "flat" else 6  # rows from the ankle to the sole
        ank = (
            (ank[0], 126 - sole)
            if p < g.stance
            else (ank[0], min(ank[1], 126 - sole - 1))
        )
        kw[f"{side}_ankle"] = ank
        kw[f"{side}_knee"] = hint(hip, knee, ank)
        kw[f"{side}_foot"] = style
    # arms swing opposite the legs from the shoulder, the elbow held bent
    swing = math.cos(math.tau * pn)  # 1: near leg ahead, so near arm behind
    for side, sh, s in (
        ("n", tor.at((63, 81)), -swing),
        ("f", tor.at((75, 80)), swing),
    ):
        elbow, fist = limb(sh, g.arm_forward + g.arm_swing * s, g.arm_bend, UPPER, FORE)
        kw[f"{side}_fist"] = fist
        kw[f"{side}_elbow"] = hint(sh, elbow, fist)
    return pose(
        pelvis=pelvis,
        chest=chest,
        head=head,
        wind_rot=g.wind_rot,
        wind_len=g.wind_len,
        **kw,
    )


def run_pose(i):
    return gait_pose(RUN, i)


def walk_pose(i):
    return gait_pose(WALK, i)


# --- empowered: taking a bonus in ---------------------------------------------
# Light gathers into the chest while the body is lifted off the floor, chest
# to the sky, arms opening; it bursts out of it and a ring of light sweeps the
# body from the feet to the crown; then it sinks back to its guard.

EMPOWER = [
    (0, G, "linear"),
    (
        6,
        pose(
            pelvis=(65.5, 102),
            chest=(70, 84),
            head=(78, 73),
            n_fist=(60, 92),
            f_fist=(80, 88),
            n_hot=0.3,
            f_hot=0.3,
        ),
        "inout",
    ),
    # lifted, arching back, arms opening low and wide, toes pointed
    (
        16,
        pose(
            pelvis=(66, 93),
            chest=(63, 75),
            head=(68, 64),
            n_ankle=(61, 117),
            f_ankle=(71, 118),
            n_foot="toe",
            f_foot="toe",
            n_fist=(49, 88),
            n_elbow=(-1, 0.4),
            f_fist=(83, 86),
            f_elbow=(1, 0.4),
            wind_rot=-1.1,
            wind_len=1.15,
            n_hot=0.6,
            f_hot=0.6,
        ),
        "inout",
    ),
    (
        30,
        pose(
            pelvis=(66, 91),
            chest=(62, 73),
            head=(67, 62),
            n_ankle=(61, 115),
            f_ankle=(71, 116),
            n_foot="toe",
            f_foot="toe",
            n_fist=(47, 86),
            n_elbow=(-1, 0.4),
            f_fist=(85, 84),
            f_elbow=(1, 0.4),
            wind_rot=-1.2,
            wind_len=1.25,
            n_hot=0.8,
            f_hot=0.8,
        ),
        "inout",
    ),
    # the burst: thrown open, the light leaving the chest
    (
        32,
        pose(
            pelvis=(66, 90),
            chest=(61, 72),
            head=(66, 61),
            n_ankle=(60, 115),
            f_ankle=(72, 116),
            n_foot="toe",
            f_foot="toe",
            n_fist=(45, 82),
            n_elbow=(-1, 0.2),
            f_fist=(88, 80),
            f_elbow=(1, 0.2),
            wind_rot=-1.3,
            wind_len=1.5,
            n_hot=1.0,
            f_hot=1.0,
        ),
        "snap",
    ),
    (
        40,
        pose(
            pelvis=(66, 92),
            chest=(64, 74),
            head=(70, 63),
            n_ankle=(60, 116),
            f_ankle=(72, 117),
            n_foot="toe",
            f_foot="toe",
            n_fist=(50, 86),
            f_fist=(84, 84),
            wind_rot=-0.9,
            wind_len=1.2,
            n_hot=0.5,
            f_hot=0.5,
        ),
        "inout",
    ),
    # set down, a small dip on landing, and back to guard
    (
        46,
        pose(
            pelvis=(65.5, 103),
            chest=(70, 84),
            head=(78, 73),
            n_fist=(56, 95),
            f_fist=(83, 88),
            wind_rot=-0.2,
        ),
        "in",
    ),
    (53, G, "inout"),
]
EMPOWER_FRAMES = 54
BURST_AT = 32


def empower_fx(i, p):
    fx = Fx()
    tor = Torso(rint(p.pelvis), rint(p.chest))
    heart = tor.at((68, 85))
    # motes drawn in to the heart from all round, quicker as they come
    if 4 <= i < BURST_AT:
        for k in range(14):
            a = k * math.tau / 14 + 0.4 * math.sin(k * 1.7)
            start = 4 + (k * 5) % 12
            u = (i - start) / 14
            if 0 <= u < 1:
                r = 30 * (1 - u) ** 1.6 + 1
                spin = 0.9 * u
                fx.motes.append(
                    (
                        (
                            heart[0] + r * math.cos(a + spin),
                            heart[1] + r * 0.8 * math.sin(a + spin),
                        ),
                        0.3 + 0.7 * u,
                    )
                )
                if u > 0.15:  # a short tail behind each
                    r2 = 30 * (1 - u + 0.07) ** 1.6 + 1
                    fx.motes.append(
                        (
                            (
                                heart[0] + r2 * math.cos(a + spin - 0.06),
                                heart[1] + r2 * 0.8 * math.sin(a + spin - 0.06),
                            ),
                            0.15 + 0.5 * u,
                        )
                    )
    if BURST_AT <= i < BURST_AT + 8:
        fx.glows.append((heart, (i - BURST_AT) / 8, 1.8, 0.5))
    # the ring sweeping the body from the feet up past the crown
    if BURST_AT <= i < BURST_AT + 12:
        u = (i - BURST_AT) / 12
        y = 124 - u * 66
        fx.rings.append(((66, y), 13 - 3 * u, 3.2 - u, 1 - u * 0.8))
    return fx


def empower_lift(i):
    """How far the preview lifts the body off the floor."""
    if i <= 6 or i >= 46:
        return 0.0
    if i < 16:
        return 6 * ease("inout", (i - 6) / 10)
    if i < 40:
        return 6 + 1.0 * math.sin(math.tau * (i - 16) / 24)
    return 6 * (1 - ease("in", (i - 40) / 6))


# --- the wall jump: a slide down a wall, a kick off it ----------------------
# The wall stands in front of the body (x 86 of the cell), as the game's own
# slide has it: the far arm stretched straight up, its hand dragging down
# the wall, the body hanging off it with its head back to watch the fall,
# the near leg loose and the far knee to the wall. It coils into the wall and
# kicks off; from the kick the body faces the way it flies, away from the
# wall, so those frames are drawn facing their flight and the preview turns
# them round (the game turns the hero when it pushes off).

WALL_X = 86
WALL_SLIDE = pose(
    pelvis=(70, 105),
    chest=(74.5, 86),
    head=(70, 76),
    f_fist=(84, 58),
    f_elbow=(0.8, 1),
    n_fist=(62, 97),
    n_elbow=(-1, 0.6),
    n_ankle=(67, 127),
    n_knee=(1, 0.1),
    n_foot="toe",
    f_ankle=(84, 118),
    f_knee=(1, -1),
    f_foot="toe",
    wind_rot=-1.0,
    wind_len=1.35,
)

WALL = [
    (0, WALL_SLIDE, "linear"),
    # swaying out off the hand as it drags
    (6, replace(WALL_SLIDE.moved(dx=-0.7, upper_dy=0.5), f_fist=(84, 59)), "inout"),
    (12, WALL_SLIDE, "inout"),
    # coiled into the wall, both feet on it
    (
        14,
        pose(
            pelvis=(72, 103),
            chest=(75, 86),
            head=(78, 75),
            n_fist=(83, 84),
            n_elbow=(0, 1),
            f_fist=(84, 76),
            f_elbow=(0.3, 1),
            n_ankle=(80, 113),
            n_knee=(1, -0.6),
            n_foot="toe",
            f_ankle=(82, 108),
            f_knee=(1, -0.6),
            f_foot="toe",
            wind_rot=-0.6,
        ),
        "inout",
    ),
    # turned round: kicked off, stretched up and away, legs back to the wall
    (
        15,
        pose(
            pelvis=(64, 99),
            chest=(72, 82),
            head=(80, 72),
            n_ankle=(50, 120),
            n_foot="toe",
            f_ankle=(54, 116),
            f_foot="toe",
            n_fist=(76, 78),
            n_elbow=(-0.3, 1),
            f_fist=(90, 76),
            f_elbow=(-0.3, 1),
            wind_rot=0.9,
            wind_len=1.35,
        ),
        "linear",
    ),
    (
        22,
        pose(
            pelvis=(66, 98),
            chest=(69, 78),
            head=(76, 67),
            n_ankle=(57, 121),
            f_ankle=(74, 116),
            n_foot="toe",
            f_foot="toe",
            n_fist=(68, 85),
            n_elbow=(-0.3, 1),
            f_fist=(88, 81),
            f_elbow=(-0.3, 1),
            wind_rot=0.7,
            wind_len=1.25,
        ),
        "out",
    ),
    (
        28,
        pose(
            pelvis=(66, 97),
            chest=(70, 78),
            head=(78, 67),
            n_ankle=(60, 114),
            f_ankle=(77, 111),
            n_foot="toe",
            f_foot="toe",
            n_fist=(64, 88),
            f_fist=(86, 82),
            wind_rot=0.0,
            wind_len=0.9,
        ),
        "inout",
    ),
    (
        36,
        pose(
            pelvis=(66, 99),
            chest=(70, 80),
            head=(78, 69),
            n_ankle=(56, 123),
            f_ankle=(77, 123),
            n_fist=(56, 87),
            f_fist=(87, 80),
            wind_rot=-0.8,
            wind_len=1.3,
        ),
        "in",
    ),
    (
        37,
        pose(
            pelvis=(65.5, 107),
            chest=(71, 88),
            head=(79, 77),
            n_fist=(52, 100),
            n_elbow=(-1, 0.3),
            f_fist=(80, 96),
            f_elbow=(-1, 0.3),
            wind_rot=-0.4,
            wind_len=1.1,
        ),
        "linear",
    ),
    (
        40,
        pose(
            pelvis=(65.5, 104),
            chest=(70, 85),
            head=(78, 74),
            n_fist=(53, 98),
            f_fist=(83, 90),
            wind_rot=-0.15,
        ),
        "out",
    ),
    (46, G, "inout"),
]
WALL_FRAMES = 47
TURN_AT = 15  # the first frame facing away from the wall
SLIDE_TOP, KICK_FROM, PEAK_AT, LAND_AT = 40.0, 30.0, 26, 37
LEAP = 26  # px the body lands away from the wall
KICK_OFF_X = 6.0  # px the turned body is set toward the wall on the kick


def wall_shown(i):
    """Where the preview puts the body: sliding down the wall facing it,
    then turned round and flying off it in an arc to the floor."""
    if i < TURN_AT:
        lift = SLIDE_TOP - (SLIDE_TOP - KICK_FROM) * min(1.0, i / 14)
        return Shown(lift=lift, wall=True)
    u = ease("out", (i - TURN_AT) / (LAND_AT - TURN_AT)) if i < LAND_AT else 1.0
    x = KICK_OFF_X - (KICK_OFF_X + LEAP) * u
    if i < LAND_AT:
        if i <= PEAK_AT:
            lift = KICK_FROM + (52 - KICK_FROM) * ease(
                "out", (i - TURN_AT) / (PEAK_AT - TURN_AT)
            )
        else:
            lift = 52 * (1 - ease("in", (i - PEAK_AT) / (LAND_AT - PEAK_AT)))
        return Shown(lift=lift, slide_x=x, wall=True, mirror=True)
    return Shown(slide_x=x, wall=True, mirror=True)


def wall_fx(i):
    fx = Fx()
    if i < 14:  # sparks scraping off where the foot drags down the wall
        for k in range(3):
            age = ((i + k * 3) % 9) / 9
            fx.dust.append(((WALL_X - 3, 112 - age * 6), age, 3, k))
            if (i + k) % 2 == 0:
                fx.motes.append(((WALL_X - 3 - age * 4, 112 - age * 10 - k), 1 - age))
    if TURN_AT <= i < TURN_AT + 8:  # a puff off the wall where it kicked
        fx.dust.append(((49, 116), (i - TURN_AT) / 8, 6, 9))
    if LAND_AT <= i < LAND_AT + 10:
        fx.dust.append(((66, 126), (i - LAND_AT) / 10, 14, 31))
    return fx


# --- grab: the hook thrown and an enemy hauled in --------------------------
# The hook and its chain are the game's (`combat/grab_hook.rs`); the body
# swings its lead arm back, throws it out (the hook leaves the hand on frame
# 4 of 50 a second, `techniques.grab.throw_s`), holds it out while the hook
# flies, then yanks it back from a crouch. Without anyone to bite
# (`grab_whiff`) the arm is drawn back empty, reeling the chain in.

GRAB = [
    (0, G, "linear"),
    (
        2,
        pose(
            pelvis=(65, 100),
            chest=(66, 81),
            head=(74, 70),
            f_fist=(70, 73),
            f_elbow=(0, 1),
            n_fist=(60, 90),
            wind_len=1.0,
        ),
        "inout",
    ),
    (
        4,
        pose(
            pelvis=(67, 100),
            chest=(73, 80),
            head=(81, 70),
            f_fist=(103, 80),
            f_elbow=(0.1, 1),
            n_fist=(62, 90),
            f_ankle=(80, 122),
            f_hot=1.0,
            wind_len=1.25,
        ),
        "snap",
    ),
    (
        10,
        pose(
            pelvis=(67.5, 100),
            chest=(74, 80),
            head=(82, 70),
            f_fist=(104, 80),
            f_elbow=(0.1, 1),
            n_fist=(62, 90),
            f_ankle=(80, 122),
            f_hot=0.7,
            wind_len=1.2,
        ),
        "linear",
    ),
    # the yank: dropped into a crouch, the lead fist hauled back to the hip
    (
        14,
        pose(
            pelvis=(63, 105),
            chest=(62, 86),
            head=(70, 76),
            f_fist=(66, 95),
            f_elbow=(-1, 0.3),
            n_fist=(58, 92),
            n_ankle=(53, 122),
            f_ankle=(80, 122),
            f_hot=0.9,
            wind_rot=0.2,
            wind_len=1.3,
        ),
        "snap",
    ),
    (
        18,
        pose(
            pelvis=(64, 104),
            chest=(64, 85),
            head=(72, 75),
            f_fist=(68, 94),
            f_elbow=(-1, 0.3),
            n_fist=(58, 92),
            n_ankle=(53, 122),
            f_ankle=(79, 122),
            f_hot=0.4,
        ),
        "linear",
    ),
    (21, G, "inout"),
]
GRAB_FRAMES = 22
GRAB_WHIFF = GRAB[:4] + [
    # drawn back empty, hand over hand
    (
        14,
        pose(
            pelvis=(65, 100.5),
            chest=(67, 81),
            head=(75, 70),
            f_fist=(82, 86),
            f_elbow=(0, 1),
            n_fist=(70, 88),
            f_hot=0.2,
        ),
        "inout",
    ),
    (17, G, "inout"),
]
GRAB_WHIFF_FRAMES = 18


# --- the ground slam: a dive from the air, fists first into the floor -------

SLAM = [
    # gathered in the air, both fists raised over the head
    (
        0,
        pose(
            pelvis=(66, 98),
            chest=(70, 79),
            head=(78, 68),
            n_ankle=(60, 114),
            f_ankle=(76, 112),
            n_foot="toe",
            f_foot="toe",
            n_fist=(74, 63),
            n_elbow=(-1, 0),
            f_fist=(86, 62),
            f_elbow=(0, 1),
            wind_rot=-0.6,
            wind_len=1.2,
        ),
        "linear",
    ),
    (
        3,
        pose(
            pelvis=(66, 97),
            chest=(69, 78),
            head=(77, 67),
            n_ankle=(60, 112),
            f_ankle=(76, 110),
            n_foot="toe",
            f_foot="toe",
            n_fist=(72, 60),
            n_elbow=(-1, 0),
            f_fist=(84, 59),
            f_elbow=(0, 1),
            wind_rot=-0.8,
            wind_len=1.3,
            n_hot=0.6,
            f_hot=0.6,
        ),
        "out",
    ),
    # driving down, knees tucked, fists hammering ahead and below
    (
        7,
        pose(
            pelvis=(66, 97),
            chest=(72, 82),
            head=(80, 72),
            n_ankle=(60, 113),
            f_ankle=(75, 111),
            n_foot="toe",
            f_foot="toe",
            n_fist=(80, 104),
            n_elbow=(-1, -0.2),
            f_fist=(90, 102),
            f_elbow=(1, -0.2),
            wind_rot=-1.25,
            wind_len=1.9,
            n_hot=1.0,
            f_hot=1.0,
        ),
        "snap",
    ),
    (
        11,
        pose(
            pelvis=(66, 98),
            chest=(72, 83),
            head=(80, 73),
            n_ankle=(59, 116),
            f_ankle=(75, 115),
            n_foot="toe",
            f_foot="toe",
            n_fist=(81, 106),
            n_elbow=(-1, -0.2),
            f_fist=(91, 104),
            f_elbow=(1, -0.2),
            wind_rot=-1.3,
            wind_len=2.0,
            n_hot=1.0,
            f_hot=1.0,
        ),
        "linear",
    ),
    # the impact: crouched low over the fists driven into the floor
    (
        12,
        pose(
            pelvis=(63, 112),
            chest=(74, 99),
            head=(83, 91),
            n_ankle=(52, 122),
            n_knee=(0, 1),
            n_foot="toe",
            f_ankle=(78, 122),
            n_fist=(80, 121),
            n_elbow=(-1, -0.4),
            f_fist=(91, 121),
            f_elbow=(1, -0.4),
            wind_rot=0.3,
            wind_len=1.6,
            n_hot=1.0,
            f_hot=1.0,
        ),
        "linear",
    ),
    (
        18,
        pose(
            pelvis=(63, 111),
            chest=(73, 98),
            head=(82, 90),
            n_ankle=(52, 122),
            n_knee=(0, 1),
            n_foot="toe",
            f_ankle=(78, 122),
            n_fist=(79, 120),
            n_elbow=(-1, -0.4),
            f_fist=(90, 120),
            f_elbow=(1, -0.4),
            wind_rot=0.0,
            wind_len=1.2,
            n_hot=0.5,
            f_hot=0.5,
        ),
        "out",
    ),
    (23, G, "inout"),
]
SLAM_FRAMES = 24
SLAM_HIT = 12


# --- weapons held in both hands: made of dust for the blow, let go after it ---
# The Axe of `config/weapons.yaml`: both hands on the haft, the near one low
# by the pommel and the far one a hand above it. Each key gives the body,
# where the lower hand grips and which way the haft points from it (0
# forward, a quarter turn up); the dust pours out of the arm into the axe
# (`form` 0 to 1) as the wind-up starts and falls back into the body once
# the blow is spent, the head first. The Sword's slam, and what the Hub shows
# as the hero turns to a weapon, are keyed the same way.


@dataclass
class HeldClip:
    """A weapon held through a clip: its keys [(frame, body, ease, grip,
    angle)], how far it is made [(frame, form, ease)], the frame its blow
    lands on (none, only shown), the axe's size, the burst where it lands,
    the floor it breaks (a spread of dust there, none in mid-air), and the
    sword's length if it is one."""

    keys: list
    form: list
    hit: int | None
    frames: int
    size: float = 1.0
    burst: float = 1.6
    floor: float = 0.0
    sword: float | None = None


def held(frame, ease, grip, angle, apart=5, **body):
    """A key of a weapon held at `grip`, pointing `angle`: the near hand on
    the grip, the far one `apart` px up the haft from it."""
    up = tip_of(grip, angle, apart)
    return (frame, pose(n_fist=grip, f_fist=up, **body), ease, grip, angle)


def value_at(keys, i):
    """A number keyed [(frame, value, ease to it)] at frame `i`."""
    if i <= keys[0][0]:
        return keys[0][1]
    for (f0, v0, _), (f1, v1, e) in zip(keys, keys[1:]):
        if f0 <= i <= f1:
            return v0 + (v1 - v0) * ease(e, (i - f0) / (f1 - f0))
    return keys[-1][1]


# In mid-air, feet tucked under, the hands drawn in.
AIR = dict(
    pelvis=(66, 98),
    chest=(70, 79),
    head=(78, 68),
    n_ankle=(60, 114),
    f_ankle=(76, 112),
    n_foot="toe",
    f_foot="toe",
)

# The chop: the axe hauled up over the head and back, held there a beat, and
# brought down in front, a step into it, the head biting low.
AXE_CHOP = HeldClip(
    keys=[
        held(0, "linear", (68, 100), 2.0),
        held(
            6,
            "inout",
            (62, 66),
            2.35,
            pelvis=(64, 101),
            chest=(64, 81),
            head=(68, 70),
            n_elbow=(-1, -0.4),
            f_elbow=(0.2, -1),
            wind_rot=0.3,
        ),
        held(
            10,
            "inout",
            (60, 65),
            2.6,
            pelvis=(63.5, 101),
            chest=(63, 81),
            head=(66, 70),
            n_elbow=(-1, -0.4),
            f_elbow=(0.2, -1),
            wind_rot=0.4,
        ),
        held(
            12,
            "in",
            (78, 70),
            1.0,
            pelvis=(66, 102),
            chest=(71, 82),
            head=(77, 72),
            n_ankle=(57, 124),
            f_ankle=(78, 124),
            n_elbow=(-0.4, -1),
            f_elbow=(0.4, -1),
            wind_rot=-0.4,
            wind_len=1.4,
        ),
        held(
            14,
            "snap",
            (88, 100),
            -0.5,
            pelvis=(68, 104),
            chest=(76, 87),
            head=(83, 78),
            n_ankle=(55, 124),
            f_ankle=(83, 124),
            n_elbow=(-1, 0.2),
            f_elbow=(0.2, 1),
            n_hot=1.0,
            f_hot=1.0,
            wind_rot=-0.9,
            wind_len=1.6,
        ),
        held(
            19,
            "out",
            (87, 102),
            -0.6,
            pelvis=(67.5, 104),
            chest=(75, 87),
            head=(82, 78),
            n_ankle=(55, 124),
            f_ankle=(83, 124),
            n_elbow=(-1, 0.2),
            f_elbow=(0.2, 1),
            n_hot=0.4,
            f_hot=0.4,
            wind_len=1.2,
        ),
        held(26, "inout", (70, 100), -0.9),
    ],
    form=[(0, 0.0, "linear"), (6, 1.0, "out"), (20, 1.0, "linear"), (26, 0.0, "in")],
    hit=14,
    frames=27,
    floor=12.0,
)

# The cleave, the Heavy: every bit of dust held poured into a bigger axe,
# raised up on the toes and driven into the floor in a deep lunge.
AXE_CLEAVE = HeldClip(
    keys=[
        held(0, "linear", (68, 98), 2.0),
        held(
            4,
            "out",
            (61, 61),
            2.3,
            pelvis=(64, 97),
            chest=(63, 77),
            head=(66, 66),
            n_ankle=(58, 123),
            f_ankle=(73, 122),
            n_foot="toe",
            f_foot="toe",
            n_elbow=(-1, -0.4),
            f_elbow=(0.2, -1),
            wind_rot=0.5,
            wind_len=1.3,
        ),
        held(
            6,
            "in",
            (80, 68),
            0.9,
            pelvis=(65, 102),
            chest=(72, 84),
            head=(79, 74),
            n_ankle=(54, 124),
            f_ankle=(82, 124),
            n_elbow=(-0.4, -1),
            f_elbow=(0.4, -1),
            wind_rot=-0.6,
            wind_len=1.7,
        ),
        held(
            8,
            "snap",
            (90, 104),
            -0.12,
            pelvis=(65, 109),
            chest=(78, 96),
            head=(86, 88),
            n_ankle=(48, 124),
            f_ankle=(86, 124),
            n_knee=(0, 1),
            n_foot="toe",
            n_elbow=(-1, 0.2),
            f_elbow=(0.2, 1),
            n_hot=1.0,
            f_hot=1.0,
            wind_rot=-1.0,
            wind_len=2.0,
        ),
        held(
            15,
            "out",
            (89, 105),
            -0.18,
            pelvis=(65, 108),
            chest=(77, 95),
            head=(85, 87),
            n_ankle=(48, 124),
            f_ankle=(86, 124),
            n_knee=(0, 1),
            n_foot="toe",
            n_elbow=(-1, 0.2),
            f_elbow=(0.2, 1),
            n_hot=0.5,
            f_hot=0.5,
            wind_len=1.3,
        ),
        held(23, "inout", (70, 100), -0.9),
    ],
    form=[(0, 0.0, "linear"), (4, 1.0, "out"), (16, 1.0, "linear"), (23, 0.0, "in")],
    hit=8,
    frames=24,
    size=1.3,
    burst=2.4,
    floor=22.0,
)

# The chop in mid-air: over the head and down in front of the tucked legs;
# it bites below the hero, never above.
AXE_AIR = HeldClip(
    keys=[
        held(0, "linear", (70, 96), 2.0, **AIR),
        held(
            5,
            "inout",
            (63, 62),
            2.4,
            **{**AIR, "chest": (67, 79), "head": (72, 68)},
            n_elbow=(-1, -0.4),
            f_elbow=(0.2, -1),
            wind_rot=0.3,
        ),
        held(
            9,
            "snap",
            (86, 98),
            -0.75,
            **{**AIR, "chest": (75, 83), "head": (83, 74)},
            n_elbow=(-1, 0.2),
            f_elbow=(0.2, 1),
            n_hot=1.0,
            f_hot=1.0,
            wind_rot=-1.0,
            wind_len=1.6,
        ),
        held(
            13,
            "out",
            (85, 100),
            -0.85,
            **{**AIR, "chest": (74, 83), "head": (82, 74)},
            n_elbow=(-1, 0.2),
            f_elbow=(0.2, 1),
            n_hot=0.4,
            f_hot=0.4,
        ),
        held(19, "inout", (72, 98), -1.0, **AIR),
    ],
    form=[(0, 0.0, "linear"), (5, 1.0, "out"), (14, 1.0, "linear"), (19, 0.0, "in")],
    hit=9,
    frames=20,
)

# The slam: the axe held high over the head through the drop, and driven
# head first into the floor as the hero lands on it.
AXE_SLAM = HeldClip(
    keys=[
        held(
            0,
            "linear",
            (66, 62),
            1.9,
            **AIR,
            n_elbow=(-1, -0.4),
            f_elbow=(0.2, -1),
            wind_rot=-0.6,
            wind_len=1.2,
        ),
        held(
            4,
            "out",
            (64, 60),
            2.1,
            **AIR,
            n_elbow=(-1, -0.4),
            f_elbow=(0.2, -1),
            wind_rot=-0.9,
            wind_len=1.4,
        ),
        held(
            9,
            "in",
            (84, 92),
            -1.0,
            **{**AIR, "chest": (73, 82), "head": (81, 73)},
            n_elbow=(-1, 0.2),
            f_elbow=(0.2, 1),
            n_hot=1.0,
            f_hot=1.0,
            wind_rot=-1.25,
            wind_len=1.9,
        ),
        held(
            12,
            "linear",
            (85, 110),
            -0.45,
            pelvis=(63, 112),
            chest=(74, 99),
            head=(83, 91),
            n_ankle=(52, 122),
            n_knee=(0, 1),
            n_foot="toe",
            f_ankle=(78, 122),
            n_elbow=(-1, 0.2),
            f_elbow=(0.2, 1),
            n_hot=1.0,
            f_hot=1.0,
            wind_rot=0.3,
            wind_len=1.6,
        ),
        held(
            18,
            "out",
            (84, 110),
            -0.5,
            pelvis=(63, 111),
            chest=(73, 98),
            head=(82, 90),
            n_ankle=(52, 122),
            n_knee=(0, 1),
            n_foot="toe",
            f_ankle=(78, 122),
            n_elbow=(-1, 0.2),
            f_elbow=(0.2, 1),
            n_hot=0.5,
            f_hot=0.5,
        ),
        held(23, "inout", (70, 100), -0.9),
    ],
    form=[(0, 0.4, "linear"), (3, 1.0, "out"), (18, 1.0, "linear"), (23, 0.0, "in")],
    hit=12,
    frames=24,
    size=1.1,
    burst=1.8,
    floor=18.0,
)

# The Sword's slam: raised point down in both hands, and driven into the
# floor to the guard as the hero lands on it.
DOWN = -math.pi / 2
SWORD_SLAM = HeldClip(
    keys=[
        held(
            0,
            "linear",
            (76, 66),
            DOWN,
            -2,
            **AIR,
            n_elbow=(-1, -0.4),
            f_elbow=(1, -0.4),
            wind_rot=-0.6,
            wind_len=1.2,
        ),
        held(
            4,
            "out",
            (77, 62),
            DOWN,
            -2,
            **AIR,
            n_elbow=(-1, -0.4),
            f_elbow=(1, -0.4),
            wind_rot=-0.9,
            wind_len=1.4,
        ),
        held(
            9,
            "in",
            (83, 88),
            DOWN,
            -2,
            **{**AIR, "chest": (72, 81), "head": (80, 71)},
            n_elbow=(-1, -0.2),
            f_elbow=(1, -0.2),
            n_hot=1.0,
            f_hot=1.0,
            wind_rot=-1.3,
            wind_len=2.0,
        ),
        held(
            12,
            "linear",
            (86, 107),
            DOWN,
            -2,
            pelvis=(64, 110),
            chest=(73, 95),
            head=(81, 86),
            n_ankle=(52, 122),
            n_knee=(0, 1),
            n_foot="toe",
            f_ankle=(78, 122),
            n_elbow=(-1, -0.4),
            f_elbow=(1, -0.4),
            n_hot=1.0,
            f_hot=1.0,
            wind_rot=0.3,
            wind_len=1.6,
        ),
        held(
            18,
            "out",
            (85, 107),
            DOWN,
            -2,
            pelvis=(64, 109),
            chest=(72, 94),
            head=(80, 85),
            n_ankle=(52, 122),
            n_knee=(0, 1),
            n_foot="toe",
            f_ankle=(78, 122),
            n_elbow=(-1, -0.4),
            f_elbow=(1, -0.4),
            n_hot=0.4,
            f_hot=0.4,
        ),
        held(23, "inout", (70, 100), -1.2, -2),
    ],
    form=[(0, 0.4, "linear"), (3, 1.0, "out"), (17, 1.0, "linear"), (22, 0.0, "in")],
    hit=12,
    frames=24,
    burst=1.4,
    floor=14.0,
    sword=26.0,
)

# What the Hub shows as the hero turns to a weapon: the dust leaves the body
# and shapes it, it is held up a beat, and it falls back.
DRAW_FRAMES = 26
DRAW_SWORD = HeldClip(
    keys=[
        held(0, "linear", (60, 102), -1.2, -2),
        held(
            7,
            "inout",
            (84, 80),
            1.25,
            -2,
            chest=(67.5, 79),
            head=(72, 67),
            n_elbow=(-0.2, 1),
            f_elbow=(0.2, 1),
            n_hot=0.6,
        ),
        held(
            16,
            "linear",
            (85, 78),
            1.4,
            -2,
            chest=(67.5, 79),
            head=(72, 67),
            n_elbow=(-0.2, 1),
            f_elbow=(0.2, 1),
            n_hot=0.3,
        ),
        held(25, "inout", (62, 102), -0.4, -2),
    ],
    form=[(0, 0.0, "linear"), (10, 1.0, "out"), (17, 1.0, "linear"), (24, 0.0, "in")],
    hit=None,
    frames=DRAW_FRAMES,
    sword=28.0,
)
DRAW_AXE = HeldClip(
    keys=[
        held(0, "linear", (62, 102), 0.2),
        held(
            7,
            "inout",
            (74, 94),
            1.0,
            7,
            chest=(67.5, 79),
            head=(72, 67),
            n_elbow=(-1, 0.4),
            f_elbow=(0.6, 1),
            n_hot=0.6,
            f_hot=0.6,
        ),
        held(
            16,
            "linear",
            (74, 93),
            1.15,
            7,
            chest=(67.5, 79),
            head=(72, 67),
            n_elbow=(-1, 0.4),
            f_elbow=(0.6, 1),
            n_hot=0.3,
            f_hot=0.3,
        ),
        held(25, "inout", (62, 102), 0.2),
    ],
    form=[(0, 0.0, "linear"), (10, 1.0, "out"), (17, 1.0, "linear"), (24, 0.0, "in")],
    hit=None,
    frames=DRAW_FRAMES,
)
# Hands: both fists brought up in guard as the dust winds round them.
GUARD: dict[str, Any] = dict(
    pelvis=(65.5, 101),
    chest=(68, 80.5),
    head=(73, 69),
    n_fist=(82, 82),
    n_elbow=(-0.3, 1),
    f_fist=(90, 77),
    f_elbow=(0.2, 1),
)
DRAW_HANDS = [
    (0, G, "linear"),
    (7, pose(**GUARD, n_hot=0.6, f_hot=0.6), "inout"),
    (10, pose(**{**GUARD, "n_fist": (84, 81), "f_fist": (92, 76)}, n_hot=1), "snap"),
    (16, pose(**GUARD, n_hot=0.3, f_hot=0.3), "inout"),
    (25, G, "inout"),
]
WRAPS["draw_hands"] = (
    ("f", "n"),
    [(0, 0, "linear"), (9, 1, "out"), (17, 1, "linear"), (24, 0, "in")],
)

HELD_CLIPS = {
    "axe_chop": AXE_CHOP,
    "axe_cleave": AXE_CLEAVE,
    "axe_air": AXE_AIR,
    "axe_slam": AXE_SLAM,
    "sword_slam": SWORD_SLAM,
    "draw_sword": DRAW_SWORD,
    "draw_axe": DRAW_AXE,
}


def held_at(clip: HeldClip, i):
    """Where the weapon is on frame `i`: (grip, angle), the grip being where
    the near hand actually reaches."""
    p = keyed([(f, b, e) for f, b, e, _, _ in clip.keys], i)
    angle = value_at([(f, a, e) for f, _, e, _, a in clip.keys], i)
    return fists(p)[0], angle


def biting_end(clip: HeldClip, i):
    """The sword's point, or the middle of the axe's cutting edge, on frame
    `i`."""
    grip, angle = held_at(clip, i)
    if clip.sword is not None:
        return tip_of(grip, angle, clip.sword)
    u, v = (HAFT - 3) * clip.size, 8 * clip.size
    return (
        grip[0] + u * math.cos(angle) + v * math.sin(angle),
        grip[1] - u * math.sin(angle) + v * math.cos(angle),
    )


def held_frame(clip: HeldClip, i):
    """(pose, fx) of a weapon held in both hands on frame `i`."""
    p = keyed([(f, b, e) for f, b, e, _, _ in clip.keys], i)
    grip, angle = held_at(clip, i)
    form = value_at(clip.form, i)
    fx = Fx()
    spent = clip.form[-2][0]  # the frame it starts to fall back on
    if clip.hit is None:
        # a gleam as it stands whole
        made = clip.form[1][0]
        heat = max(0.0, 1.0 - abs(i - made - 1) / 3)
    else:
        heat = heat_of(i, clip.hit)
    if clip.sword is None:
        fx.axes.append((grip, angle, form, clip.size, heat))
    else:
        fx.swords.append((grip, angle, form, clip.sword, heat, 1))
    fx.specks += pour(p, grip, biting_end(clip, i), form, i > spent, i)
    hit = clip.hit
    if hit is None:
        return p, fx
    if hit - 2 <= i <= hit + 3:
        path = [biting_end(clip, i - k * 0.25) for k in range(7)]
        fx.streaks.append(
            (path, 1.0 if i <= hit + 1 else 1.0 - (i - hit - 1) * 0.3, 16.0)
        )
    if hit <= i < hit + 6:
        fx.bursts.append((biting_end(clip, hit), (i - hit) / 6, clip.burst, 0.9))
    if clip.floor and hit <= i < hit + 8:
        x = biting_end(clip, hit)[0]
        fx.dust.append(((x, 126), (i - hit) / 8, clip.floor, 5))
    return p, fx


# --- healing: the light drawn back into the body ----------------------------
# The body draws itself up, fists opening low; light motes rise off the floor
# and into it, the threads calm and shorten, the cracks burn; it settles.

HEAL = [
    (0, G, "linear"),
    (
        8,
        pose(
            pelvis=(66, 99),
            chest=(68, 78),
            head=(75, 67),
            n_fist=(56, 98),
            n_elbow=(-1, 0.3),
            f_fist=(82, 96),
            f_elbow=(1, 0.3),
            wind_rot=-0.4,
            wind_len=0.75,
            n_hot=0.7,
            f_hot=0.7,
        ),
        "inout",
    ),
    (
        18,
        pose(
            pelvis=(66, 99),
            chest=(68, 78),
            head=(75, 67),
            n_fist=(56, 98),
            n_elbow=(-1, 0.3),
            f_fist=(82, 96),
            f_elbow=(1, 0.3),
            wind_rot=-0.5,
            wind_len=0.7,
            n_hot=1.0,
            f_hot=1.0,
        ),
        "linear",
    ),
    (27, G, "inout"),
]
HEAL_FRAMES = 28


def heal_fx(i, p):
    """Motes rising off the floor about the feet and into the chest."""
    fx = Fx()
    tor = Torso(rint(p.pelvis), rint(p.chest))
    heart = tor.at((68, 86))
    for k in range(16):
        born = (k * 5) % 16
        u = (i - born) / 12
        if 0 <= u < 1:
            x0 = 52 + (k * 9) % 30
            x = x0 + (heart[0] - x0) * u * u + math.sin(u * 5 + k)
            y = 126 + (heart[1] - 126) * u
            fx.motes.append(((x, y), 0.35 + 0.6 * u))
    return fx


# --- dissolve and materialize: through a door -------------------------------
# Going into a door, the body burns away from the feet up, into
# embers carried up and back; coming out of the next one plays it backwards.

DISSOLVE_FRAMES = 20


def dissolve_shown(i):
    return Shown(dissolve=min(1.0, i / (DISSOLVE_FRAMES - 3)))


def dissolve_fx(i, p):
    fx = Fx()
    tor = Torso(rint(p.pelvis), rint(p.chest))
    n, f = fists(p)
    na, fa = ankles(p)
    bones = [
        (tor.at((65.5, 100)), tor.at((69, 80))),
        (tor.at((69, 80)), rint(p.head)),
        (tor.at((62, 99)), na),
        (tor.at((68, 99)), fa),
        (tor.at((63, 81)), n),
        (tor.at((75, 80)), f),
    ]
    for k in range(70):
        born = (k * 3) % DISSOLVE_FRAMES - 2
        age = i - born
        if 0 <= age < 12:
            a, b = bones[k % len(bones)]
            v = (k * 0.618) % 1.0
            # the burn climbs the body: an ember is born where it has got to
            x0, y0 = a[0] + (b[0] - a[0]) * v, a[1] + (b[1] - a[1]) * v
            if y0 < 126 - 64 * (born / DISSOLVE_FRAMES) - 4:
                continue
            x = x0 - age * 0.8 + math.sin(age * 0.5 + k)
            fx.motes.append(((x, y0 - age * 1.4), max(0.0, 1 - age / 12)))
    return fx


# --- empowered, as the game plays it: from the shatter on --------------------
# The capsule's charge and its motes are the game's; the body is lifted at
# once, the light bursting out of its chest, floats, and sinks back.

EMPOWER_GAME = [
    (0, G, "linear"),
    (4, EMPOWER[4][1], "out"),
    (8, EMPOWER[5][1], "inout"),
    (26, EMPOWER[3][1], "inout"),
    (34, EMPOWER[6][1], "in"),
    (40, G, "inout"),
]
EMPOWER_GAME_FRAMES = 41


def empower_game_fx(i, p):
    fx = Fx()
    if 4 <= i < 12:
        tor = Torso(rint(p.pelvis), rint(p.chest))
        fx.glows.append((tor.at((68, 85)), (i - 4) / 8, 1.8, 0.5))
    return fx


# --- release: the smoke held let go all at once ------------------------------
# Attack held: the body sinks and draws its fists in to the chest, the smoke
# gathering into it, then throws itself open, chest to the sky and arms flung
# wide and low, the smoke bursting out of it; it settles back to guard. The
# game throws the wave itself (`combat/smoke.rs`); the sheet keeps the body's
# own light and the puffs leaving it.

RELEASE_GATHER = pose(
    pelvis=(65, 106),
    chest=(68, 88),
    head=(75, 78),
    n_fist=(63, 90),
    n_elbow=(-1, 0.6),
    f_fist=(73, 88),
    f_elbow=(1, 0.6),
    n_ankle=(58, 125),
    f_ankle=(76, 125),
    wind_rot=-0.3,
    wind_len=0.8,
    n_hot=0.6,
    f_hot=0.6,
)
RELEASE_OPEN = pose(
    pelvis=(66, 99),
    chest=(64, 79),
    head=(68, 68),
    n_fist=(44, 95),
    n_elbow=(-1, 0.2),
    f_fist=(91, 93),
    f_elbow=(1, 0.2),
    n_ankle=(55, 125),
    f_ankle=(79, 125),
    wind_rot=-1.3,
    wind_len=1.5,
    n_hot=1.0,
    f_hot=1.0,
)
RELEASE = [
    (0, G, "linear"),
    (6, RELEASE_GATHER, "inout"),
    (8, RELEASE_OPEN, "snap"),
    (
        13,
        RELEASE_OPEN.moved(upper_dy=1),
        "linear",
    ),
    (20, G, "inout"),
]
RELEASE_FRAMES = 21
RELEASE_AT = 8


def release_fx(i, p):
    """Motes drawn in to the chest, then the light and smoke thrown out."""
    fx = Fx()
    tor = Torso(rint(p.pelvis), rint(p.chest))
    heart = tor.at((68, 86))
    if 1 <= i < RELEASE_AT:
        for k in range(12):
            a = k * math.tau / 12 + 0.5 * math.sin(k * 2.3)
            u = (i - 1 - (k % 3) * 0.6) / (RELEASE_AT - 1)
            if 0 <= u < 1:
                r = 26 * (1 - u) ** 1.4 + 1
                fx.motes.append(
                    (
                        (heart[0] + r * math.cos(a), heart[1] + r * 0.8 * math.sin(a)),
                        0.3 + 0.7 * u,
                    )
                )
    if RELEASE_AT <= i < RELEASE_AT + 7:
        age = (i - RELEASE_AT) / 7
        fx.glows.append((heart, age, 2.0, 0.7))
        for k in range(10):
            a = k * math.tau / 10 + 0.3
            r = 8 + 30 * age
            fx.puffs.append(
                (
                    (heart[0] + r * math.cos(a), heart[1] + r * 0.7 * math.sin(a)),
                    age,
                    k * 0.37,
                )
            )
    return fx


# --- the ledge climbs: over the edge of a platform caught in mid-air ---------
# Three, by how far the top stands above the feet: a step up onto one nearly
# reached, a haul over one level with the head, and a pull up from a hang off
# one out of reach of the feet. The game carries the feet up onto the top over
# the first 60% of a climb and across a body's width from 40%; the hands are
# held on the edge as it moves, for a ledge `rise` px above the feet.

LEDGE_ACROSS = 41.0  # px the feet move onto the top: a body's width
LEDGE_EDGE = 86.0  # the platform's side on the first frame


@dataclass(frozen=True)
class Climb:
    frames: int
    rise: float  # px from the feet to the top, as drawn
    keys: list  # [(t, pose)], t 0..1
    let_go: tuple | None  # (t, t): the hands leave the edge between them; none
    # for a climb that never takes hold of it
    lift: Any  # t -> px the body is drawn above where the game carries it


def ledge_shift(climb: Climb, t):
    """(px the game has carried the feet up, across) at time `t`, 0..1."""
    return (
        climb.rise * ease("inout", t / 0.6),
        LEDGE_ACROSS * ease("inout", (t - 0.4) / 0.6),
    )


# The step: the top at the hips, nearly reached. No hands: the near foot is
# planted on it with a knee up, the arms swing against the legs, and the body
# drives up over the foot, the far knee brought through to stand.
LEDGE_STEP = Climb(
    frames=16,
    rise=27.0,  # 0.4 H
    keys=[
        (
            0.0,
            pose(
                pelvis=(72, 103),
                chest=(78, 85),
                head=(84, 77),
                n_ankle=(94, 95),
                f_ankle=(62, 124),
                n_knee=(1, -0.8),
                f_knee=(1, 0.2),
                f_foot="toe",
                n_elbow=(-1, 0.3),
                f_elbow=(-0.3, 1),
                n_fist=(56, 100),
                f_fist=(88, 84),
                wind_rot=0.5,
                wind_len=1.2,
            ),
        ),
        # driven up over the planted foot, the far leg trailing
        (
            0.35,
            pose(
                pelvis=(78, 99),
                chest=(82, 80),
                head=(87, 71),
                n_ankle=(94, 112),
                f_ankle=(64, 120),
                n_knee=(1, -0.6),
                f_knee=(1, 0.3),
                f_foot="toe",
                n_elbow=(-0.3, 1),
                f_elbow=(-1, 0.3),
                n_fist=(90, 88),
                f_fist=(62, 96),
                wind_rot=0.8,
                wind_len=1.35,
            ),
        ),
        # up on the planted foot, the far knee driven through
        (
            0.62,
            pose(
                pelvis=(72, 99),
                chest=(75, 79),
                head=(80, 69),
                n_ankle=(81, 124),
                f_ankle=(72, 112),
                n_knee=(1, -0.3),
                f_knee=(1, -0.8),
                f_foot="toe",
                n_fist=(62, 96),
                f_fist=(80, 92),
                wind_rot=0.6,
                wind_len=1.2,
            ),
        ),
        (1.0, G),
    ],
    let_go=None,
    lift=lambda t: 0.0,
)

# The haul: the top at the head. Both hands on its edge, they haul the chest
# over it, the legs swing up under the body and land together in a deep squat
# on the top, which springs it up off it for an instant, arms flung back,
# before it settles.
LEDGE_CLIMB = Climb(
    frames=25,
    rise=68.0,  # 1 H
    keys=[
        (
            0.0,
            pose(
                pelvis=(68, 103),
                chest=(73, 85),
                head=(76, 76),
                n_ankle=(62, 124),
                f_ankle=(68, 124),
                n_foot="toe",
                f_foot="toe",
                n_elbow=(-0.2, 1),
                f_elbow=(-0.2, 1),
                n_fist=(88, 58),
                f_fist=(90, 58),
                wind_rot=0.6,
                wind_len=1.2,
            ),
        ),
        # hauled up: the chest over the edge, the legs swinging up behind
        (
            0.3,
            pose(
                pelvis=(68, 98),
                chest=(80, 86),
                head=(89, 80),
                n_ankle=(58, 112),
                f_ankle=(62, 110),
                n_knee=(1, -0.2),
                f_knee=(1, -0.2),
                n_foot="toe",
                f_foot="toe",
                n_elbow=(-1, -0.3),
                f_elbow=(-1, -0.3),
                n_fist=(88, 90),
                f_fist=(90, 90),
                wind_rot=0.9,
                wind_len=1.35,
            ),
        ),
        # the squat on the top, both feet down together, hands still on it
        (
            0.55,
            pose(
                pelvis=(66, 112),
                chest=(74, 98),
                head=(82, 90),
                n_ankle=(64, 122),
                f_ankle=(76, 122),
                n_knee=(1, -0.6),
                f_knee=(1, -0.6),
                n_foot="toe",
                f_foot="toe",
                n_elbow=(-1, 0.2),
                f_elbow=(-1, 0.2),
                n_fist=(80, 120),
                f_fist=(84, 120),
                wind_rot=-0.3,
            ),
        ),
        # sprung up off it, arms flung back
        (
            0.75,
            pose(
                pelvis=(66, 97),
                chest=(69, 77),
                head=(76, 66),
                n_ankle=(62, 120),
                f_ankle=(72, 121),
                n_foot="toe",
                f_foot="toe",
                n_fist=(50, 92),
                n_elbow=(-1, 0.3),
                f_fist=(62, 90),
                f_elbow=(-1, 0.3),
                wind_rot=0.8,
                wind_len=1.4,
            ),
        ),
        (1.0, G),
    ],
    let_go=(0.55, 0.67),
    # drawn higher on the first frames, for the hands to reach the edge, and
    # off the top for an instant on the spring
    lift=lambda t: (
        5 * (1 - ease("inout", t / 0.4)) + 7 * max(0.0, 1 - abs(t - 0.78) / 0.12)
    ),
)

# The pull: the top out of reach of the feet. Hung off its edge at arm's
# length, legs dangling, it pulls the chest up to the hands, presses up over
# them with a knee swung onto the top, and rises off it.
LEDGE_PULL = Climb(
    frames=30,
    rise=88.0,  # 1.3 H
    keys=[
        (
            0.0,
            pose(
                pelvis=(72, 86),
                chest=(77, 66),
                head=(80, 57),
                n_ankle=(68, 110),
                f_ankle=(73, 112),
                n_knee=(1, -0.15),
                f_knee=(1, -0.15),
                n_foot="toe",
                f_foot="toe",
                n_elbow=(-1, 0.1),
                f_elbow=(-1, 0.1),
                n_fist=(88, 38),
                f_fist=(90, 38),
                wind_rot=-0.4,
                wind_len=0.9,
            ),
        ),
        # pulled up: the chest to the hands, knees tucked
        (
            0.28,
            pose(
                pelvis=(72, 96),
                chest=(79, 78),
                head=(85, 70),
                n_ankle=(64, 114),
                f_ankle=(68, 116),
                n_knee=(1, -0.5),
                f_knee=(1, -0.5),
                n_foot="toe",
                f_foot="toe",
                n_elbow=(-1, 0.6),
                f_elbow=(-1, 0.6),
                n_fist=(88, 78),
                f_fist=(90, 78),
                wind_rot=0.3,
                wind_len=1.1,
            ),
        ),
        # pressed up over the hands, the near knee swung onto the top
        (
            0.5,
            pose(
                pelvis=(72, 106),
                chest=(81, 90),
                head=(89, 84),
                n_ankle=(64, 112),
                f_ankle=(62, 118),
                n_knee=(1, -1),
                f_knee=(1, 0.2),
                n_foot="toe",
                f_foot="toe",
                n_elbow=(-1, -0.4),
                f_elbow=(-1, -0.4),
                n_fist=(80, 116),
                f_fist=(84, 116),
                wind_rot=0.9,
                wind_len=1.35,
            ),
        ),
        # crouched on the top, a foot under the body
        (
            0.7,
            pose(
                pelvis=(66, 112),
                chest=(74, 97),
                head=(81, 89),
                n_ankle=(72, 122),
                f_ankle=(60, 124),
                n_knee=(1, -0.6),
                f_knee=(1, -0.4),
                f_foot="toe",
                n_elbow=(-1, 0.3),
                f_elbow=(-1, 0.3),
                n_fist=(64, 108),
                f_fist=(80, 110),
                wind_rot=0.2,
            ),
        ),
        (1.0, G),
    ],
    let_go=(0.58, 0.7),
    lift=lambda t: 0.0,
)

LEDGE_CLIMBS = {
    "ledge_step": LEDGE_STEP,
    "ledge_climb": LEDGE_CLIMB,
    "ledge_pull": LEDGE_PULL,
}


def ledge_pose(climb: Climb, i):
    t = i / (climb.frames - 1)
    p = climb.keys[-1][1]
    for (t0, p0), (t1, p1) in zip(climb.keys, climb.keys[1:]):
        if t0 <= t <= t1:
            p = p0.mix(p1, ease("inout", (t - t0) / (t1 - t0)))
            break
    p = p.moved(dy=-climb.lift(t))
    # the hands held on the edge, let go once the feet are on the top
    if climb.let_go is None:
        return p
    a, b = climb.let_go
    hold = 1.0 - min(1.0, max(0.0, (t - a) / (b - a)))
    if hold <= 0:
        return p
    rise, across = ledge_shift(climb, t)
    y = 124 - climb.rise + rise
    held: dict[str, Any] = {}
    for which, dx in (("n", 1), ("f", 4)):
        x0, y0 = getattr(p, f"{which}_fist")
        x = LEDGE_EDGE - across + dx
        held[f"{which}_fist"] = (x0 + (x - x0) * hold, y0 + (y - y0) * hold)
    return replace(p, **held)


# --- the frames ---------------------------------------------------------------


def fist_of(p: Pose, which):
    n, f = fists(p)
    return n if which == "n" else f


def strike(keys, i, hit, end, which, size, seed, reach, tip=(3, 0)):
    """The effects of a blow: the limb's smear on the frames around the
    hit, the burst where it lands."""
    fx = Fx()
    if hit - 2 <= i <= hit + 3:
        path = [end(keyed(keys, i - k * 0.25), which) for k in range(7)]
        heat = 1.0 if i <= hit + 1 else 1.0 - (i - hit - 1) * 0.3
        fx.streaks.append((path, heat, reach))
    if hit <= i < hit + 6:
        at = end(keyed(keys, hit), which)
        fx.bursts.append(((at[0] + tip[0], at[1] + tip[1]), (i - hit) / 6, size, seed))
    return fx


def kick_tip(p: Pose, which):
    n, f = ankles(p)
    a = n if which == "n" else f
    return (a[0] + 5, a[1] - 4) if p.n_foot == "high" else (a[0] + 6, a[1])


# How many frames each clip has as drawn (at 24 a second, but the grab's at
# 50 and the slam's at 48); `clip_frame` samples any of them in between.

# --- sit: on the edge of a rooftop, legs hanging over the drop ---------------
# The title screen's pose: the seat on the roof's top at row 108 of the game's
# cell, the thighs laid flat along it to the knees just past its edge (x 77
# here, 74 once the sheet is centred) and the shins hanging straight down over
# the drop. He leans back a little on the near hand, planted on the roof
# behind him, the far one resting on his thigh. He breathes twice a loop and
# his feet swing, one after the other.

SIT = Pose(
    pelvis=(68.0, 104.0),
    chest=(67.0, 84.5),
    head=(72.0, 73.5),
    n_ankle=(80.0, 117.0),
    f_ankle=(84.0, 116.0),
    n_fist=(57.0, 107.0),
    f_fist=(79.0, 101.0),
    n_knee=(1.0, -1.0),
    f_knee=(1.0, -1.0),
    n_elbow=(-1.0, 0.0),
    f_elbow=(-0.2, 1.0),
    n_foot="toe",
    f_foot="toe",
)
SIT_FRAMES = 64


def sit_pose(i):
    """The seated pose on frame `i` of its 64-frame loop."""
    t = (i % SIT_FRAMES) / SIT_FRAMES
    sink = round((1 - math.cos(math.tau * t * 2)) / 2)
    p = SIT.moved(upper_dy=sink)
    swing = lambda q, ph: (  # noqa: E731
        q[0] + round(2.0 * math.sin(math.tau * (t + ph))),
        q[1] - round(1.0 * max(0.0, math.sin(math.tau * (t + ph)))),
    )
    # The hand on the roof stays where it is planted.
    return replace(
        p,
        n_fist=SIT.n_fist,
        n_ankle=swing(p.n_ankle, 0.0),
        f_ankle=swing(p.f_ankle, 0.5),
    )


# --- stand_up: off the seat, onto the roof, ready to hop -----------------------
# From `SIT`'s first frame: the legs swing up out of the drop and are drawn in
# under him, he rocks forward onto his feet in a squat, rises, stands a beat
# on the roof, and sinks into the jump's crouch (`JUMP`'s frame 3), so the
# game's jump plays on from where he is. Standing, he is `ON_ROOF` from the
# cell he stands in on the floor: his feet on the roof's top, just behind its
# edge.

ON_ROOF = (-2.0, -20.0)


def on_roof(p: Pose) -> Pose:
    return p.moved(*ON_ROOF)


STAND_UP = [
    (0, SIT, "linear"),
    # the legs swung up level with the roof, leaning back on the near hand
    (
        5,
        replace(
            SIT,
            chest=(66.0, 85.0),
            head=(70.5, 74.0),
            n_ankle=(79.0, 104.0),
            f_ankle=(82.0, 103.0),
            f_fist=(70.0, 104.0),
        ),
        "inout",
    ),
    # drawn in under him: a squat on the roof, the arms thrown forward
    (
        10,
        Pose(
            pelvis=(63.0, 101.0),
            chest=(70.0, 84.0),
            head=(77.0, 74.0),
            n_ankle=(60.0, 104.0),
            f_ankle=(68.0, 104.0),
            n_fist=(74.0, 96.0),
            f_fist=(79.0, 95.0),
            n_knee=(1.0, -1.0),
            f_knee=(1.0, -1.0),
            n_elbow=(-1.0, 0.3),
            f_elbow=(-1.0, 0.3),
        ),
        "inout",
    ),
    (17, on_roof(JUMP[1][1]), "inout"),
    (24, on_roof(G), "out"),
    (32, on_roof(G), "linear"),
    (36, on_roof(JUMP[1][1]), "inout"),
]
STAND_UP_FRAMES = 37


LENGTH = {
    "idle": 64,
    "walk": WALK_FRAMES,
    "run": RUN_FRAMES,
    "punch_1": 16,
    "punch_2": 20,
    "punch_3": 24,
    "sword_sweep": 17,
    "sword_rise": 18,
    "sword_thrust": 23,
    "draw_hands": DRAW_FRAMES,
    "dash": 20,
    "hit": 16,
    "jump": JUMP_FRAMES,
    "wall_jump": WALL_FRAMES,
    "empowered": EMPOWER_FRAMES,
    "empowered_game": EMPOWER_GAME_FRAMES,
    "grab": GRAB_FRAMES,
    "grab_whiff": GRAB_WHIFF_FRAMES,
    "ground_slam": SLAM_FRAMES,
    "healing": HEAL_FRAMES,
    "dissolve": DISSOLVE_FRAMES,
    "release": RELEASE_FRAMES,
    **{name: climb.frames for name, climb in LEDGE_CLIMBS.items()},
    "sit": SIT_FRAMES,
    "stand_up": STAND_UP_FRAMES,
    **{name: clip.frames for name, clip in HELD_CLIPS.items()},
}


def clip_frame(name, i):
    """(pose, t, fx, shown) of a clip at frame `i`, which may fall between
    two frames."""
    t = i * TICK
    if name == "idle":
        return idle_pose(round(i)), (round(i) % 64) * TICK, Fx(), Shown()
    if name == "walk":
        return walk_pose(i), i / WALK_FRAMES, Fx(), Shown(advance=1.6)
    if name == "run":
        fx = Fx()
        for k in range(4):  # a puff off each footfall, left behind
            age = ((i - k * RUN_CYCLE / 2) % RUN_FRAMES) / 9
            if age < 1:
                fx.dust.append(((78 - age * 10, 126), age, 5, k))
        return run_pose(i), i / RUN_FRAMES, fx, Shown(advance=4.2)
    if name in ("punch_1", "punch_2"):
        keys, which, hit, size, seed = (
            (JAB, "f", 5, 1.0, 0.4) if name == "punch_1" else (CROSS, "n", 7, 1.4, 1.1)
        )
        p = keyed(keys, i)
        fx = strike(keys, i, hit, fist_of, which, size, seed, 12.0)
        wraps_fx(fx, name, p, i, hit)
        return p, t, fx, Shown()
    if name in SWORDS:
        return keyed(SWORDS[name][0], i), t, sword_fx(name, i), Shown()
    if name == "punch_3":
        p = keyed(KICK, i)
        fx = strike(KICK, i, 7, kick_tip, "n", 1.6, 0.7, 16.0)
        wraps_fx(fx, name, p, i, 7)
        return p, t, fx, Shown()
    if name == "draw_hands":
        p = keyed(DRAW_HANDS, i)
        fx = Fx()
        wraps_fx(fx, name, p, i, 10)
        return p, t, fx, Shown()
    if name == "dash":
        fx = Fx()
        if 3 <= i < 13:
            fx.dust.append(((60 - (i - 3) * 7, 126), (i - 3) / 10, 9, 3))
        k0 = round(i)
        # afterimages of where it was 2, 4, 6 and 8 frames ago, only once it
        # flies low, each left behind by the ground it has covered since
        ghosts = (
            [
                (
                    keyed(DASH, i - k * 2),
                    (i - k * 2) * TICK,
                    sum(DASH_SPEED.get(k0 - j, 0) for j in range(k * 2)),
                )
                for k in (1, 2, 3, 4)
                if i - k * 2 >= 4
            ]
            if i <= 12
            else []
        )
        return (
            keyed(DASH, i),
            t,
            fx,
            Shown(advance=DASH_SPEED.get(k0, 0.0), ghosts=ghosts),
        )
    if name == "hit":
        fx = Fx()
        if 1 <= i < 8:
            fx.bursts.append(((80, 82), (i - 1) / 7, 1.3, 2.2))
        k0 = round(i)
        p = keyed(HIT, i)
        return (
            p,
            t,
            fx,
            Shown(
                flash={1: 0.7, 2: 0.3}.get(k0, 0.0),
                shake={1: 2, 2: -2, 3: 1}.get(k0, 0),
            ),
        )
    if name == "jump":
        h = jump_height(i)
        fx = Fx()
        for start, spread in ((6, 10), (31, 14)):
            age = (i - start) / 10
            if 0 <= age < 1:
                fx.dust.append(((66, 126 + round(h)), age, spread, start))
        return keyed(JUMP, i), t, fx, Shown(lift=h)
    if name == "wall_jump":
        return keyed(WALL, i), t, wall_fx(i), wall_shown(i)
    if name == "empowered":
        p = keyed(EMPOWER, i)
        return p, t, empower_fx(i, p), Shown(lift=empower_lift(i))
    if name == "empowered_game":
        p = keyed(EMPOWER_GAME, i)
        return p, t, empower_game_fx(i, p), Shown()
    if name == "grab":
        return (
            keyed(GRAB, i),
            i / 50 * 24 * TICK,
            strike(GRAB, i, 4, fist_of, "f", 1.0, 0.3, 14.0),
            Shown(),
        )
    if name == "grab_whiff":
        return (
            keyed(GRAB_WHIFF, i),
            i / 50 * 24 * TICK,
            strike(GRAB_WHIFF, i, 4, fist_of, "f", 1.0, 0.3, 14.0),
            Shown(),
        )
    if name == "ground_slam":
        p = keyed(SLAM, i)
        fx = Fx()
        wraps_fx(fx, name, p, i, SLAM_HIT)
        if 5 <= i <= SLAM_HIT:  # the fists' smear down
            for which in ("n", "f"):
                path = [fist_of(keyed(SLAM, i - k * 0.25), which) for k in range(7)]
                fx.streaks.append((path, 1.0, 12.0))
        if SLAM_HIT <= i < SLAM_HIT + 7:
            fx.bursts.append(((86, 122), (i - SLAM_HIT) / 7, 1.8, 0.2))
            fx.dust.append(((86, 126), (i - SLAM_HIT) / 7, 16, 12))
        return p, i / 48 * 24 * TICK, fx, Shown()
    if name == "healing":
        p = keyed(HEAL, i)
        return p, i / 48 * 24 * TICK, heal_fx(i, p), Shown()
    if name == "release":
        p = keyed(RELEASE, i)
        return p, t, release_fx(i, p), Shown()
    if name in HELD_CLIPS:
        p, fx = held_frame(HELD_CLIPS[name], i)
        return p, t, fx, Shown()
    if name in LEDGE_CLIMBS:
        return ledge_pose(LEDGE_CLIMBS[name], i), t, Fx(), Shown()
    if name == "sit":
        return sit_pose(round(i)), (round(i) % SIT_FRAMES) * TICK, Fx(), Shown()
    if name == "stand_up":
        return keyed(STAND_UP, i), t, Fx(), Shown()
    if name == "dissolve":
        p = idle_pose(0)
        return p, i * TICK, dissolve_fx(i, p), dissolve_shown(i)
    raise KeyError(name)


def clip_frames(name):
    """[(pose, t, fx, shown)] for every frame of a clip as drawn."""
    return [clip_frame(name, i) for i in range(LENGTH[name])]


CLIPS = [
    "idle",
    "walk",
    "run",
    "punch_1",
    "punch_2",
    "punch_3",
    "sword_sweep",
    "sword_rise",
    "sword_thrust",
    "dash",
    "hit",
    "jump",
    "wall_jump",
    "grab",
    "ground_slam",
    "healing",
    "dissolve",
    "empowered",
    "release",
    "ledge_step",
    "ledge_climb",
    "ledge_pull",
    "sit",
    "stand_up",
    "draw_hands",
    *HELD_CLIPS,
]
