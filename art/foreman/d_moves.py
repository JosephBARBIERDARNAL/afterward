"""The Stoker's moves, posed on `d_rig`: what each clip does, frame by frame.

Every clip is authored at 24 fps. `clip_frame(name, s)` gives the pose, the
effects' clock and the extra effects at the (possibly fractional) source
frame `s`, so `d_export.py` can resample a clip to the game's own timing.

The clips are the ones `combat::set_enemy_animation` asks a type for —
`idle`, `walk`, `jump`, `fall`, `land`, `hurt`, `dead` and `buff` — and the
three its attacks name in `enemies/enemy_types.yaml`: `ram`, `pull` and
`volley`. Anything missing falls back to the idle, so there is no silent
hole: a clip left out simply stands still.

Its fire is the telegraph. `charge` rises through every wind-up and peaks on
the frame the blow lands, so a player reads what is coming off the chest
before the arm has moved.
"""

from __future__ import annotations

import math
from dataclasses import replace

from .d_rig import IDLE, Fx, Pose

FPS = 24
G = IDLE


def pose(**kw) -> Pose:
    return replace(G, **kw)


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


def keyed(keys, i: float) -> Pose:
    """The pose at frame `i` between keyframes [(frame, pose, ease to it)]."""
    if i <= keys[0][0]:
        return keys[0][1]
    for (f0, p0, _), (f1, p1, e) in zip(keys, keys[1:]):
        if f0 <= i <= f1:
            return p0.mix(p1, ease(e, (i - f0) / (f1 - f0)))
    return keys[-1][1]


# --- idle: the hydraulics settle twice a loop and the charge draws breath -----

IDLE_FRAMES = 24


def idle_pose(i: float) -> Pose:
    t = (i % IDLE_FRAMES) / IDLE_FRAMES
    sink = round((1 - math.cos(math.tau * t * 2)) / 2)
    breath = (1 - math.cos(math.tau * t * 2)) / 2
    p = pose(
        hips=(G.hips[0], G.hips[1] + sink),
        core=(G.core[0], G.core[1] + sink),
        head=(G.head[0], G.head[1] + sink),
        charge=0.6 + 0.25 * breath,
        f_wrist=(G.f_wrist[0], G.f_wrist[1] + round(1.5 * math.sin(math.tau * t))),
        n_wrist=(
            G.n_wrist[0],
            G.n_wrist[1] + round(1.5 * math.sin(math.tau * (t + 0.3))),
        ),
    )
    return p


# --- walk: a heavy two-step, the weight coming down on frames 2 and 10 ------

WALK_FRAMES = 16
STRIDE = 15.0


def _step(phase: float, hip_x: float, ground_y: float):
    """One foot's ankle and knee through a stride: it bears weight for the
    first half, sliding back under the body, and swings through the second."""
    if phase < 0.5:
        u = phase / 0.5
        ankle = (hip_x + STRIDE - 2 * STRIDE * u, ground_y)
        lift = 0.0
    else:
        u = (phase - 0.5) / 0.5
        ankle = (hip_x - STRIDE + 2 * STRIDE * u, ground_y - 11 * math.sin(math.pi * u))
        lift = math.sin(math.pi * u)
    knee = ((hip_x + ankle[0]) / 2 + 5 + 4 * lift, ground_y - 26 - 3 * lift)
    return ankle, knee


def walk_pose(i: float) -> Pose:
    t = (i % WALK_FRAMES) / WALK_FRAMES
    bob = -2.0 * math.cos(math.tau * 2 * t)
    rock = 1.6 * math.sin(math.tau * t)
    n_ankle, n_knee = _step(t, 110.0, 210.0)
    f_ankle, f_knee = _step((t + 0.5) % 1.0, 88.0, 210.0)
    swing = math.sin(math.tau * t)
    return pose(
        hips=(G.hips[0] + rock * 0.5, G.hips[1] + bob),
        core=(G.core[0] + rock, G.core[1] + bob),
        head=(G.head[0] + rock * 1.4, G.head[1] + bob),
        n_ankle=n_ankle,
        n_knee=n_knee,
        f_ankle=f_ankle,
        f_knee=f_knee,
        n_elbow=(G.n_elbow[0] - 4 * swing, G.n_elbow[1] + bob),
        n_wrist=(G.n_wrist[0] - 9 * swing, G.n_wrist[1] + bob),
        f_elbow=(G.f_elbow[0] + 4 * swing, G.f_elbow[1] + bob),
        f_wrist=(G.f_wrist[0] + 9 * swing, G.f_wrist[1] + bob),
        charge=0.5,
    )


# --- ram: the arm cocked over the shoulder, then driven down in front -------
# The blow lands on frame 9, which is the frame `enemy_types.yaml` names.

RAM = [
    (0, G, "linear"),
    # it settles back on its far leg and winds the ram up over the shoulder,
    # the chamber brightening as the pressure builds
    (
        5,
        pose(
            hips=(92, 154),
            core=(94, 116),
            head=(98, 74),
            n_elbow=(132, 118),
            n_wrist=(124, 94),
            f_elbow=(58, 132),
            f_wrist=(52, 162),
            n_ankle=(118, 210),
            f_ankle=(80, 210),
            charge=0.9,
            cowl=-0.06,
        ),
        "inout",
    ),
    (
        7,
        pose(
            hips=(93, 155),
            core=(97, 118),
            head=(102, 78),
            n_elbow=(136, 120),
            n_wrist=(132, 96),
            f_elbow=(58, 132),
            f_wrist=(52, 162),
            n_ankle=(118, 210),
            f_ankle=(80, 210),
            charge=1.0,
            cowl=-0.04,
        ),
        "in",
    ),
    # the whole body thrown after it: the ram comes down in front of its feet
    (
        9,
        pose(
            hips=(100, 157),
            core=(110, 124),
            head=(118, 86),
            n_elbow=(140, 128),
            n_wrist=(158, 152),
            f_elbow=(64, 138),
            f_wrist=(58, 168),
            n_ankle=(122, 210),
            f_ankle=(84, 210),
            n_toe=20,
            charge=1.0,
            cowl=0.16,
        ),
        "snap",
    ),
    (
        12,
        pose(
            hips=(100, 157),
            core=(109, 125),
            head=(117, 87),
            n_elbow=(139, 129),
            n_wrist=(156, 153),
            f_elbow=(64, 138),
            f_wrist=(58, 168),
            n_ankle=(122, 210),
            f_ankle=(84, 210),
            n_toe=20,
            charge=0.8,
            cowl=0.15,
        ),
        "linear",
    ),
    # the follow-through it is open in
    (17, G, "inout"),
]

# --- pull: the claw thrown across the body, wide open ----------------------
# The grab lands on frame 10.

PULL = [
    (0, G, "linear"),
    # it reaches back and up, the jaws parting: the arm is clear of the body
    # on both ends of the sweep, so the whole arc is silhouette
    (
        5,
        pose(
            hips=(92, 154),
            core=(94, 116),
            head=(96, 74),
            f_elbow=(58, 108),
            f_wrist=(54, 76),
            claw=0.4,
            charge=0.75,
            cowl=-0.1,
        ),
        "inout",
    ),
    (
        7,
        pose(
            hips=(93, 154),
            core=(96, 116),
            head=(100, 76),
            f_elbow=(64, 102),
            f_wrist=(70, 70),
            claw=0.7,
            charge=0.9,
            cowl=-0.06,
        ),
        "in",
    ),
    # thrown across the front, over the shoulder line, jaws wide
    (
        10,
        pose(
            hips=(100, 156),
            core=(108, 122),
            head=(114, 84),
            f_elbow=(112, 90),
            f_wrist=(154, 90),
            f_over=1.0,
            claw=1.0,
            charge=1.0,
            cowl=0.14,
        ),
        "snap",
    ),
    (
        14,
        pose(
            hips=(99, 156),
            core=(105, 122),
            head=(111, 84),
            f_elbow=(104, 100),
            f_wrist=(138, 102),
            f_over=1.0,
            claw=0.2,
            charge=0.8,
            cowl=0.1,
        ),
        "out",
    ),
    (19, G, "inout"),
]

# --- volley: the ram levelled and fired, the muzzle at its drum -------------
# The shot leaves on frame 6.

VOLLEY = [
    (0, G, "linear"),
    # It braces and fires from the hip, not the shoulder: the drum ends up
    # half an H off the floor, which is the height a standing player is hit
    # at (a shot leaves the body's origin and flies level).
    (
        3,
        pose(
            hips=(96, 156),
            core=(100, 120),
            head=(104, 78),
            n_elbow=(130, 146),
            n_wrist=(150, 160),
            charge=0.85,
        ),
        "inout",
    ),
    (
        6,
        pose(
            hips=(96, 156),
            core=(100, 120),
            head=(104, 78),
            n_elbow=(130, 146),
            n_wrist=(152, 159),
            charge=1.0,
        ),
        "snap",
    ),
    (
        8,
        pose(
            hips=(93, 156),
            core=(95, 122),
            head=(99, 80),
            n_elbow=(124, 148),
            n_wrist=(142, 163),
            charge=0.7,
        ),
        "out",
    ),
    (13, G, "inout"),
]

# --- jump: it gathers, then leaves the floor with the ram over its head -----

JUMP = [
    (0, G, "linear"),
    # the gather: knees out, body down, the furnace roaring
    (
        5,
        pose(
            hips=(96, 170),
            core=(100, 136),
            head=(104, 94),
            f_knee=(70, 192),
            f_ankle=(80, 210),
            n_knee=(126, 192),
            n_ankle=(116, 210),
            f_elbow=(58, 148),
            f_wrist=(54, 176),
            n_elbow=(134, 146),
            n_wrist=(140, 170),
            charge=1.0,
        ),
        "inout",
    ),
    # off the floor: legs tucked, the ram carried up ready to come down
    (
        9,
        pose(
            hips=(96, 150),
            core=(100, 114),
            head=(104, 72),
            f_knee=(76, 174),
            f_ankle=(84, 194),
            n_knee=(120, 174),
            n_ankle=(112, 194),
            f_elbow=(58, 124),
            f_wrist=(54, 150),
            n_elbow=(134, 110),
            n_wrist=(140, 84),
            charge=1.0,
        ),
        "snap",
    ),
    (
        11,
        pose(
            hips=(96, 150),
            core=(100, 114),
            head=(104, 72),
            f_knee=(76, 174),
            f_ankle=(84, 194),
            n_knee=(120, 174),
            n_ankle=(112, 194),
            f_elbow=(58, 124),
            f_wrist=(54, 150),
            n_elbow=(134, 110),
            n_wrist=(140, 84),
            charge=1.0,
        ),
        "linear",
    ),
]

FALL_TOP = JUMP[-1][1]
FALL = [
    (0, FALL_TOP, "linear"),
    (
        3,
        replace(FALL_TOP, head=(104, 74), n_wrist=(141, 86), f_wrist=(55, 152)),
        "inout",
    ),
    (5, FALL_TOP, "inout"),
]

# --- land: the ram driven into the floor it came down on --------------------

LAND = [
    (0, FALL_TOP, "linear"),
    # the smash: knees deep, the ram's drum on the floor in front
    (
        2,
        pose(
            hips=(96, 168),
            core=(100, 134),
            head=(106, 94),
            f_knee=(70, 190),
            f_ankle=(80, 210),
            n_knee=(126, 190),
            n_ankle=(116, 210),
            f_elbow=(60, 146),
            f_wrist=(56, 174),
            n_elbow=(136, 150),
            n_wrist=(150, 178),
            charge=1.0,
            cowl=0.14,
        ),
        "snap",
    ),
    (
        4,
        pose(
            hips=(96, 166),
            core=(100, 132),
            head=(105, 92),
            f_knee=(71, 189),
            f_ankle=(80, 210),
            n_knee=(125, 189),
            n_ankle=(116, 210),
            f_elbow=(60, 144),
            f_wrist=(56, 172),
            n_elbow=(136, 148),
            n_wrist=(149, 176),
            charge=0.85,
            cowl=0.12,
        ),
        "linear",
    ),
    (9, G, "inout"),
]

# --- hurt: a blow rocks it back and the charge gutters ------------------------
# Not exported, as `pull` and `land` are not: a boss is never interrupted,
# so nothing plays this. It waits here against the day one is.

HURT = [
    (0, G, "linear"),
    (
        2,
        pose(
            hips=(90, 154),
            core=(91, 120),
            head=(94, 80),
            n_elbow=(132, 132),
            n_wrist=(138, 154),
            charge=0.2,
            cowl=-0.1,
        ),
        "snap",
    ),
    (5, G, "out"),
]

# --- discharge: it folds over and empties its chamber into the floor -------
# Its second phase's move. The grate is pointed at the ground ahead of it
# and the charge goes into the floor, which stays live for a while: the
# answer is the one it has not asked for yet — keep moving.

DISCHARGE = [
    (0, G, "linear"),
    # it draws breath: the charge swells while the body coils over it
    (
        4,
        pose(
            hips=(94, 154),
            core=(98, 120),
            head=(106, 82),
            n_elbow=(132, 134),
            n_wrist=(140, 158),
            f_elbow=(58, 138),
            f_wrist=(54, 166),
            charge=0.9,
            cowl=0.14,
        ),
        "inout",
    ),
    # folded right over, the grate facing the floor in front of its feet
    (
        8,
        pose(
            hips=(96, 158),
            core=(106, 128),
            head=(118, 96),
            n_elbow=(140, 142),
            n_wrist=(152, 166),
            f_elbow=(64, 146),
            f_wrist=(60, 174),
            n_ankle=(120, 210),
            f_ankle=(84, 210),
            charge=1.0,
            cowl=0.32,
        ),
        "snap",
    ),
    (
        11,
        pose(
            hips=(96, 158),
            core=(105, 128),
            head=(117, 96),
            n_elbow=(139, 142),
            n_wrist=(150, 166),
            f_elbow=(64, 146),
            f_wrist=(60, 174),
            n_ankle=(120, 210),
            f_ankle=(84, 210),
            charge=0.95,
            cowl=0.3,
        ),
        "linear",
    ),
    (16, G, "inout"),
]

# --- buff: it rears, the chamber roars, and it comes back down harder -------

BUFF = [
    (0, G, "linear"),
    (
        6,
        pose(
            hips=(94, 152),
            core=(92, 110),
            head=(92, 66),
            f_elbow=(52, 116),
            f_wrist=(44, 92),
            n_elbow=(140, 112),
            n_wrist=(150, 88),
            claw=0.8,
            charge=1.0,
            cowl=-0.18,
        ),
        "inout",
    ),
    (
        8,
        pose(
            hips=(97, 155),
            core=(102, 118),
            head=(106, 78),
            f_elbow=(56, 128),
            f_wrist=(50, 158),
            n_elbow=(138, 126),
            n_wrist=(146, 148),
            claw=0.3,
            charge=1.0,
            cowl=0.08,
        ),
        "snap",
    ),
    (13, replace(G, charge=0.9), "out"),
]

# --- dead: the charge goes out, the knees fold, it pitches onto its claw ------

DEAD = [
    (0, G, "linear"),
    (
        6,
        pose(
            hips=(90, 158),
            core=(90, 124),
            head=(92, 84),
            charge=0.3,
            fade=0.1,
            cowl=-0.12,
        ),
        "out",
    ),
    (
        12,
        pose(
            hips=(94, 176),
            core=(96, 144),
            head=(100, 106),
            f_knee=(70, 198),
            f_ankle=(78, 212),
            n_knee=(124, 198),
            n_ankle=(114, 212),
            f_elbow=(58, 158),
            f_wrist=(54, 186),
            n_elbow=(132, 158),
            n_wrist=(140, 182),
            charge=0.06,
            fade=0.5,
            cowl=0.1,
        ),
        "in",
    ),
    (
        18,
        pose(
            hips=(92, 190),
            core=(84, 162),
            head=(72, 130),
            f_knee=(70, 206),
            f_ankle=(76, 216),
            n_knee=(118, 204),
            n_ankle=(110, 216),
            f_elbow=(54, 182),
            f_wrist=(50, 206),
            n_elbow=(118, 180),
            n_wrist=(130, 200),
            charge=0.0,
            fade=0.85,
            cowl=0.42,
        ),
        "in",
    ),
    (
        23,
        pose(
            hips=(90, 198),
            core=(78, 176),
            head=(62, 150),
            f_knee=(68, 210),
            f_ankle=(74, 218),
            n_knee=(114, 208),
            n_ankle=(106, 218),
            f_elbow=(50, 192),
            f_wrist=(46, 212),
            n_elbow=(112, 192),
            n_wrist=(126, 208),
            charge=0.0,
            fade=1.0,
            cowl=0.55,
        ),
        "out",
    ),
]

CLIPS = {
    "ram": RAM,
    "pull": PULL,
    "volley": VOLLEY,
    "discharge": DISCHARGE,
    "jump": JUMP,
    "fall": FALL,
    "land": LAND,
    "hurt": HURT,
    "buff": BUFF,
    "dead": DEAD,
}
# How long each clip's source is, in its own frames.
LENGTHS = {name: keys[-1][0] for name, keys in CLIPS.items()} | {
    "idle": IDLE_FRAMES,
    "walk": WALK_FRAMES,
}


def clip_frame(name: str, s: float) -> tuple[Pose, float, Fx]:
    """The pose, the effects' clock and the extra effects at source frame `s`."""
    if name == "idle":
        return idle_pose(s), (s % IDLE_FRAMES) / IDLE_FRAMES, Fx()
    if name == "walk":
        return walk_pose(s), (s % IDLE_FRAMES) / IDLE_FRAMES, Fx()
    p = keyed(CLIPS[name], s)
    t = (s % IDLE_FRAMES) / IDLE_FRAMES
    fx = Fx()
    if name == "volley" and 6 <= s <= 8.5:
        # the flash sits on the ram's drum, 22 px past the wrist
        ex, ey = p.n_elbow
        wx, wy = p.n_wrist
        d = math.hypot(wx - ex, wy - ey) or 1.0
        muzzle = (wx + (wx - ex) / d * 24, wy + (wy - ey) / d * 24)
        fx = replace(fx, flash=(muzzle[0], muzzle[1], 13 - 3.5 * (s - 6)))
    if name == "land" and 2 <= s <= 9:
        age = min(1.0, (s - 2) / 7)
        fx = replace(
            fx, dust=[(70 + k * 26, 216, min(1.0, age + k * 0.08)) for k in range(4)]
        )
    if name == "ram" and 9 <= s <= 13:
        age = (s - 9) / 4
        fx = replace(
            fx, sparks=[(162 + k * 5, 170 + k * 3 - age * 14) for k in range(3)]
        )
    if name == "discharge" and 8 <= s <= 14:
        # what it empties out: sparks pouring, and the floor smoking where
        # they land, a little ahead of its feet
        age = min(1.0, (s - 8) / 6)
        fx = replace(
            fx,
            embers=2.0,
            dust=[(126 + k * 18, 214, min(1.0, age + k * 0.12)) for k in range(3)],
        )
    if name == "dead":
        fx = replace(fx, smoke=s < 14, embers=max(0.0, 1 - s / 10))
    return p, t, fx
