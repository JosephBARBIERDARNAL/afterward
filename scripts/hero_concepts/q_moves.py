"""Q's moves, posed on `q_rig`: what each clip does, frame by frame.

Every clip runs at 24 fps. `clip_frames(name)` gives, for each frame of a
clip, the pose, the effects' clock, the extra effects and how the preview
should show it (lifted off the floor, moved along it, tinted by a hit, with
afterimages). `q_preview.py` renders them.

The clips: `idle`, `punch_1` (a jab), `punch_2` (a cross), `punch_3` (a side
kick, the combo's third hit), `dash`, `hit` (taking a blow), `jump` and
`run`.
"""

from __future__ import annotations

import math
from dataclasses import dataclass, field

from q_rig import FORE, IDLE, SHIN, THIGH, UPPER, Fx, Pose, Torso, ankles, fists, rint
from rig import wave

FPS = 24
TICK = 1 / 64  # the effects' clock: the idle loop is 64 frames


@dataclass
class Shown:
    """How the preview shows one frame beside the sprite itself."""

    lift: float = 0.0  # px off the floor
    advance: float = 0.0  # px moved along the floor since the last frame
    flash: float = 0.0  # 0..1, the body blanched by a blow
    shake: int = 0  # px the sprite is jolted sideways
    ghosts: list = field(default_factory=list)  # [(frames back, px behind, strength)]
    slide_x: float = 0.0  # px the body has moved sideways within its stage
    wall: bool = False  # a wall stands before the body (the wall jump)
    mirror: bool = False  # the body turned round (facing away from the wall)
    dissolve: float = 0.0  # 0..1, the body burnt away (death)
    mask: tuple | None = None  # ((x, y), turn, eye): the mask on its own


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
    """The idle's own pose on its frame `i` (it breathes)."""
    t = (i % 64) / 64
    sink = round((1 - math.cos(math.tau * t * 2)) / 2)
    p = IDLE.moved(upper_dy=sink)
    return Pose(
        **{
            **p.__dict__,
            "f_fist": (p.f_fist[0], p.f_fist[1] + round(0.5 + 0.5 * wave(t, 2, 0.3))),
            "n_fist": (p.n_fist[0], p.n_fist[1] + round(0.5 + 0.5 * wave(t, 2, 0.8))),
        }
    )


G = IDLE


def pose(**kw):
    return Pose(**{**G.__dict__, **kw})


# --- punch 1: a jab with the lead fist --------------------------------------

JAB = [
    (0, G, "linear"),
    (3, pose(pelvis=(65, 100.5), chest=(67, 81), head=(75, 70), f_fist=(82, 84), n_fist=(56, 93)), "inout"),
    (5, pose(pelvis=(67.5, 100), chest=(73, 80), head=(81, 69), f_fist=(103, 78), f_elbow=(0.1, 1), n_fist=(63, 88), f_ankle=(80, 122), f_hot=1.0, wind_len=1.2), "snap"),
    (7, pose(pelvis=(68, 100), chest=(74, 80), head=(82, 69), f_fist=(104, 78), f_elbow=(0.1, 1), n_fist=(63, 88), f_ankle=(80, 122), f_hot=0.8, wind_len=1.15), "linear"),
    (11, pose(pelvis=(66.5, 100), chest=(71, 80), head=(79, 69), f_fist=(93, 80), n_fist=(59, 91), f_ankle=(78, 122), f_hot=0.2), "inout"),
    (15, G, "inout"),
]

# --- punch 2: a cross with the rear fist, stepping into it ------------------

CROSS = [
    (0, G, "linear"),
    (4, pose(pelvis=(64.5, 101), chest=(65, 82), head=(73, 71), n_fist=(50, 92), n_elbow=(-1, 0.2), f_fist=(84, 83)), "inout"),
    (7, pose(pelvis=(71, 100), chest=(79, 82), head=(85, 72), n_fist=(108, 87), n_elbow=(0, 1), f_fist=(83, 85), n_ankle=(58, 122), n_foot="toe", f_ankle=(86, 122), n_hot=1.0, wind_len=1.35, n_shoulder=(7, 0), n_reach=1.18), "snap"),
    (10, pose(pelvis=(71.5, 100), chest=(80, 82), head=(86, 72), n_fist=(109, 87), n_elbow=(0, 1), f_fist=(83, 85), n_ankle=(58, 122), n_foot="toe", f_ankle=(86, 122), n_hot=0.8, wind_len=1.3, n_shoulder=(7, 0), n_reach=1.08), "linear"),
    (14, pose(pelvis=(68, 100), chest=(73, 81), head=(81, 70), n_fist=(80, 90), f_fist=(85, 83), n_ankle=(56, 122), f_ankle=(81, 122), n_hot=0.2, n_shoulder=(3, 0)), "inout"),
    (19, G, "inout"),
]

# --- punch 3: a high kick with the rear leg ----------------------------------
# After a muay thai kick: the body thrown back as a counterweight, the
# standing leg straight, the kicking leg straight and raised steeply to head
# height, the instep leading, both fists held tight in guard by the face.

KICK = [
    (0, G, "linear"),
    # the knee driven up, the body starting to lean back, fists tucked in
    (4, pose(pelvis=(66, 99), chest=(62, 80), head=(69, 70), n_ankle=(73, 100), n_knee=(1, -1), n_foot="toe", f_ankle=(74, 122), n_fist=(70, 82), n_elbow=(-0.4, 1), f_fist=(77, 78), f_elbow=(0, 1), wind_len=1.1), "inout"),
    # the leg whipped straight up and out, the body thrown far back
    (7, pose(pelvis=(68, 97), chest=(56, 84), head=(59, 76), n_ankle=(104, 74), n_knee=(0, -1), n_foot="high", n_leg_reach=1.14, f_ankle=(72, 122), n_fist=(64, 96), n_elbow=(-1, 0.2), f_fist=(68, 78), f_elbow=(0, 1), wind_rot=0.2, wind_len=1.4, n_hot=0.6), "snap"),
    (10, pose(pelvis=(68, 97), chest=(56, 84), head=(59, 76), n_ankle=(105, 74), n_knee=(0, -1), n_foot="high", n_leg_reach=1.1, f_ankle=(72, 122), n_fist=(64, 96), n_elbow=(-1, 0.2), f_fist=(68, 78), f_elbow=(0, 1), wind_rot=0.2, wind_len=1.35, n_hot=0.4), "linear"),
    # folded back down through the chamber, then set down
    (14, pose(pelvis=(66, 99), chest=(61, 81), head=(68, 71), n_ankle=(74, 102), n_knee=(1, -1), n_foot="toe", f_ankle=(74, 122), n_fist=(68, 84), f_fist=(78, 80)), "inout"),
    (18, pose(pelvis=(65.5, 100.5), chest=(68, 81), head=(76, 70), n_ankle=(56, 122), f_ankle=(77, 122)), "inout"),
    (23, G, "inout"),
]

# --- the dash: a coil, a low burst forward, a brake -------------------------

DASH = [
    (0, G, "linear"),
    (2, pose(pelvis=(65, 103), chest=(71, 85), head=(79, 75), n_fist=(56, 96), f_fist=(82, 88)), "inout"),
    # thrown forward low, the body near flat, arms and legs streaming back
    (4, pose(pelvis=(66, 104), chest=(83, 95), head=(92, 89), n_ankle=(45, 118), n_foot="toe", f_ankle=(76, 119), f_foot="toe", n_fist=(52, 97), n_elbow=(0, -1), f_fist=(62, 95), f_elbow=(0, -1), wind_rot=0.5, wind_len=1.75), "snap"),
    (11, pose(pelvis=(66, 104), chest=(84, 96), head=(93, 90), n_ankle=(44, 117), n_foot="toe", f_ankle=(75, 118), f_foot="toe", n_fist=(51, 98), n_elbow=(0, -1), f_fist=(61, 96), f_elbow=(0, -1), wind_rot=0.5, wind_len=1.7), "linear"),
    # the front foot thrown out to brake, the body rearing up over it
    (14, pose(pelvis=(64, 102), chest=(67, 84), head=(75, 74), n_ankle=(52, 122), f_ankle=(83, 122), n_fist=(58, 92), f_fist=(84, 85), wind_rot=-0.15, wind_len=1.25), "out"),
    (19, G, "inout"),
]
DASH_SPEED = {i: v for i, v in zip(range(3, 16), (3, 9, 9, 8.5, 8.5, 8, 8, 7.5, 7, 6, 3.5, 1.5, 0.5))}

# --- taking a blow ------------------------------------------------------------

HIT = [
    (0, G, "linear"),
    # snapped back from the front: the head thrown back, the arms flung out
    (1, pose(pelvis=(63, 100), chest=(61, 81), head=(66, 71), n_fist=(52, 84), n_elbow=(-1, 0), f_fist=(73, 76), f_elbow=(0, 1), wind_rot=-0.9, wind_len=1.5, n_hot=1.0), "snap"),
    (3, pose(pelvis=(62, 101), chest=(58, 83), head=(62, 74), n_ankle=(54, 122), f_ankle=(75, 122), n_fist=(50, 88), n_elbow=(-1, 0), f_fist=(70, 80), f_elbow=(0, 1), wind_rot=-0.7, wind_len=1.4, n_hot=0.7), "out"),
    (8, pose(pelvis=(64, 101), chest=(64, 82), head=(71, 72), n_fist=(53, 93), f_fist=(80, 85), wind_rot=-0.2, n_hot=0.2), "inout"),
    (15, G, "inout"),
]

# --- the jump: crouch, launch, rise, tuck, fall, land -----------------------

JUMP = [
    (0, G, "linear"),
    # the crouch, both arms swung back
    (3, pose(pelvis=(65.5, 106), chest=(71, 87), head=(79, 76), n_fist=(52, 100), n_elbow=(-1, 0.3), f_fist=(70, 99), f_elbow=(-1, 0.3)), "inout"),
    # the launch: legs driven straight, arms thrown forward, not overhead
    (6, pose(pelvis=(66, 98), chest=(69, 78), head=(76, 67), n_ankle=(59, 124), f_ankle=(70, 124), n_foot="toe", f_foot="toe", n_fist=(74, 80), n_elbow=(-0.3, 1), f_fist=(90, 78), f_elbow=(-0.3, 1), wind_rot=0.7, wind_len=1.25), "snap"),
    (11, pose(pelvis=(66, 98), chest=(69, 78), head=(76, 67), n_ankle=(57, 121), f_ankle=(74, 116), n_foot="toe", f_foot="toe", n_fist=(68, 85), n_elbow=(-0.3, 1), f_fist=(88, 81), f_elbow=(-0.3, 1), wind_rot=0.9, wind_len=1.25), "out"),
    # the apex: knees tucked, fists in guard
    (18, pose(pelvis=(66, 97), chest=(70, 78), head=(78, 67), n_ankle=(60, 114), f_ankle=(77, 111), n_foot="toe", f_foot="toe", n_fist=(64, 88), f_fist=(86, 82), wind_rot=0.1, wind_len=0.9), "inout"),
    (26, pose(pelvis=(66, 98), chest=(70, 79), head=(78, 68), n_ankle=(57, 122), f_ankle=(76, 120), n_foot="toe", f_foot="toe", n_fist=(58, 85), f_fist=(87, 79), wind_rot=-0.7, wind_len=1.25), "inout"),
    (30, pose(pelvis=(66, 99), chest=(70, 80), head=(78, 69), n_ankle=(56, 123), f_ankle=(77, 123), n_fist=(56, 87), f_fist=(87, 80), wind_rot=-0.8, wind_len=1.3), "in"),
    # the landing squash
    (31, pose(pelvis=(65.5, 107), chest=(71, 88), head=(79, 77), n_fist=(52, 100), n_elbow=(-1, 0.3), f_fist=(80, 96), f_elbow=(-1, 0.3), wind_rot=-0.4, wind_len=1.1), "linear"),
    (34, pose(pelvis=(65.5, 104), chest=(70, 85), head=(78, 74), n_fist=(53, 98), f_fist=(83, 90), wind_rot=-0.15), "out"),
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


# --- the run: a stride of 16 frames, played twice ---------------------------

RUN_CYCLE = 16
RUN_FRAMES = 32
STANCE = 0.3  # the share of a stride a foot is planted; the rest of each
# half-stride both feet are off the floor

# A leg over a stride, by joint angle: (phase, thigh, knee), in degrees; the
# thigh measured from straight down, + forward; the knee's bend.
RUN_LEG = [
    (0.00, 30, 14),  # the footfall, reaching ahead
    (0.10, 16, 32),  # taking the weight
    (0.20, -8, 24),  # driving under the body
    (0.30, -36, 10),  # pushing off, the leg straight behind
    (0.46, -26, 84),  # in the air: the heel kicking up behind
    (0.66, 22, 116),  # the knee driven through, high
    (0.84, 52, 66),  # reaching out for the next footfall
]
# The body's height over a half-stride, from one footfall to the next:
# (share of the half-stride, px below the idle's pelvis, unused). The planted foot is
# held down for the first `STANCE` of a stride, the rest is flight.
RUN_BOB = [
    (0.00, 1.0, 0),  # the footfall
    (0.22, 2.5, 0),  # the leg folding under the weight
    (0.60, -1.0, 0),  # the push-off
    (0.80, -4.0, 0),  # the top of the flight
]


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
                out.append(0.5 * ((2 * v1) + (-v0 + v2) * u + (2 * v0 - 5 * v1 + 4 * v2 - v3) * u * u + (-v0 + 3 * v1 - 3 * v2 + v3) * u**3))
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


def run_pose(i):
    pn = (i / RUN_CYCLE) % 1.0
    pf = (pn + 0.5) % 1.0
    pelvis0 = (66.0, 99.0)
    lean = (10, -18)
    tor = Torso(pelvis0, (pelvis0[0] + lean[0], pelvis0[1] + lean[1]))
    legs = {}
    for side, p, hip in (("n", pn, tor.at((62, 99))), ("f", pf, tor.at((68, 99)))):
        a, b = cyclic(RUN_LEG, p)
        legs[side] = (p, hip, *limb(hip, a, -b, THIGH, SHIN))
    # the body's height over a half-stride: lowest just after the footfall,
    # as the planted leg takes the weight, rising through the push-off and
    # highest in the flight, both feet off the floor
    h = pn % 0.5
    dy = cyclic(RUN_BOB, h * 2)[0]
    pelvis = (pelvis0[0], pelvis0[1] + dy)
    chest = (pelvis[0] + lean[0], pelvis[1] + lean[1])
    head = (chest[0] + 10, chest[1] - 9)
    tor = Torso(pelvis, chest)

    def foot_style(p):
        if p < STANCE:
            return "toe" if p > STANCE * 0.72 else "flat"
        return "toe" if p < 0.8 else "flat"

    kw = {}
    for side in ("n", "f"):
        p, hip, knee, ank = legs[side]
        hip, knee, ank = (hip[0], hip[1] + dy), (knee[0], knee[1] + dy), (ank[0], ank[1] + dy)
        style = foot_style(p)
        sole = 4 if style == "flat" else 6  # rows from the ankle to the sole
        if p < STANCE:
            # the planted foot is pinned to the floor; the knee takes up
            # the difference
            ank = (ank[0], 126 - sole)
        else:
            # a foot in the air never dips through the floor
            ank = (ank[0], min(ank[1], 126 - sole - 1))
        kw[f"{side}_ankle"] = ank
        kw[f"{side}_knee"] = hint(hip, knee, ank)
        kw[f"{side}_foot"] = style
    # arms swing opposite the legs from the shoulder, the elbow held bent
    swing = math.cos(math.tau * pn)  # 1: near leg ahead, so near arm behind
    for side, sh, s in (("n", tor.at((63, 81)), -swing), ("f", tor.at((75, 80)), swing)):
        a = 8 + 42 * s
        elbow, fist = limb(sh, a, 88, UPPER, FORE)
        kw[f"{side}_fist"] = fist
        kw[f"{side}_elbow"] = hint(sh, elbow, fist)
    return pose(pelvis=pelvis, chest=chest, head=head, wind_rot=0.35, wind_len=1.4, **kw)


# --- empowered: taking a bonus in ---------------------------------------------
# Light gathers into the chest while the body is lifted off the floor, chest
# to the sky, arms opening; it bursts out of it and a ring of light sweeps the
# body from the feet to the crown; then it sinks back to its guard.

EMPOWER = [
    (0, G, "linear"),
    (6, pose(pelvis=(65.5, 102), chest=(70, 84), head=(78, 73), n_fist=(60, 92), f_fist=(80, 88), n_hot=0.3, f_hot=0.3), "inout"),
    # lifted, arching back, arms opening low and wide, toes pointed
    (16, pose(pelvis=(66, 93), chest=(63, 75), head=(68, 64), n_ankle=(61, 117), f_ankle=(71, 118), n_foot="toe", f_foot="toe", n_fist=(49, 88), n_elbow=(-1, 0.4), f_fist=(83, 86), f_elbow=(1, 0.4), wind_rot=-1.1, wind_len=1.15, n_hot=0.6, f_hot=0.6), "inout"),
    (30, pose(pelvis=(66, 91), chest=(62, 73), head=(67, 62), n_ankle=(61, 115), f_ankle=(71, 116), n_foot="toe", f_foot="toe", n_fist=(47, 86), n_elbow=(-1, 0.4), f_fist=(85, 84), f_elbow=(1, 0.4), wind_rot=-1.2, wind_len=1.25, n_hot=0.8, f_hot=0.8), "inout"),
    # the burst: thrown open, the light leaving the chest
    (32, pose(pelvis=(66, 90), chest=(61, 72), head=(66, 61), n_ankle=(60, 115), f_ankle=(72, 116), n_foot="toe", f_foot="toe", n_fist=(45, 82), n_elbow=(-1, 0.2), f_fist=(88, 80), f_elbow=(1, 0.2), wind_rot=-1.3, wind_len=1.5, n_hot=1.0, f_hot=1.0), "snap"),
    (40, pose(pelvis=(66, 92), chest=(64, 74), head=(70, 63), n_ankle=(60, 116), f_ankle=(72, 117), n_foot="toe", f_foot="toe", n_fist=(50, 86), f_fist=(84, 84), wind_rot=-0.9, wind_len=1.2, n_hot=0.5, f_hot=0.5), "inout"),
    # set down, a small dip on landing, and back to guard
    (46, pose(pelvis=(65.5, 103), chest=(70, 84), head=(78, 73), n_fist=(56, 95), f_fist=(83, 88), wind_rot=-0.2), "in"),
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
                fx.motes.append(((heart[0] + r * math.cos(a + spin), heart[1] + r * 0.8 * math.sin(a + spin)), 0.3 + 0.7 * u))
                if u > 0.15:  # a short tail behind each
                    r2 = 30 * (1 - u + 0.07) ** 1.6 + 1
                    fx.motes.append(((heart[0] + r2 * math.cos(a + spin - 0.06), heart[1] + r2 * 0.8 * math.sin(a + spin - 0.06)), 0.15 + 0.5 * u))
    if BURST_AT <= i < BURST_AT + 8:
        fx.bursts.append((heart, (i - BURST_AT) / 8, 1.8, 0.5))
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
# slide has it: both hands up on it, a foot pressed to it, the body sliding
# down it with sparks scraping off. It coils into it and kicks off; from the
# kick the body faces the way it flies, away from the wall, so those frames
# are drawn facing their flight and the preview turns them round (the game
# turns the hero when it pushes off).

WALL_X = 86
WALL_SLIDE = pose(pelvis=(70, 100), chest=(73, 82), head=(77, 71), n_fist=(83, 80), n_elbow=(0, 1), f_fist=(84, 67), f_elbow=(0.3, 1), f_ankle=(81, 112), f_knee=(1, -0.6), f_foot="toe", n_ankle=(69, 121), n_foot="toe", wind_rot=-1.0)

WALL = [
    (0, WALL_SLIDE, "linear"),
    (6, WALL_SLIDE.moved(upper_dy=1), "inout"),
    (11, WALL_SLIDE, "inout"),
    # coiled into the wall, both feet on it
    (14, pose(pelvis=(72, 103), chest=(75, 86), head=(78, 75), n_fist=(83, 84), n_elbow=(0, 1), f_fist=(84, 76), f_elbow=(0.3, 1), n_ankle=(80, 113), n_knee=(1, -0.6), n_foot="toe", f_ankle=(82, 108), f_knee=(1, -0.6), f_foot="toe", wind_rot=-0.6), "inout"),
    # turned round: kicked off, stretched up and away, legs back to the wall
    (15, pose(pelvis=(64, 99), chest=(72, 82), head=(80, 72), n_ankle=(50, 120), n_foot="toe", f_ankle=(54, 116), f_foot="toe", n_fist=(76, 78), n_elbow=(-0.3, 1), f_fist=(90, 76), f_elbow=(-0.3, 1), wind_rot=0.9, wind_len=1.35), "linear"),
    (22, pose(pelvis=(66, 98), chest=(69, 78), head=(76, 67), n_ankle=(57, 121), f_ankle=(74, 116), n_foot="toe", f_foot="toe", n_fist=(68, 85), n_elbow=(-0.3, 1), f_fist=(88, 81), f_elbow=(-0.3, 1), wind_rot=0.7, wind_len=1.25), "out"),
    (28, pose(pelvis=(66, 97), chest=(70, 78), head=(78, 67), n_ankle=(60, 114), f_ankle=(77, 111), n_foot="toe", f_foot="toe", n_fist=(64, 88), f_fist=(86, 82), wind_rot=0.0, wind_len=0.9), "inout"),
    (36, pose(pelvis=(66, 99), chest=(70, 80), head=(78, 69), n_ankle=(56, 123), f_ankle=(77, 123), n_fist=(56, 87), f_fist=(87, 80), wind_rot=-0.8, wind_len=1.3), "in"),
    (37, pose(pelvis=(65.5, 107), chest=(71, 88), head=(79, 77), n_fist=(52, 100), n_elbow=(-1, 0.3), f_fist=(80, 96), f_elbow=(-1, 0.3), wind_rot=-0.4, wind_len=1.1), "linear"),
    (40, pose(pelvis=(65.5, 104), chest=(70, 85), head=(78, 74), n_fist=(53, 98), f_fist=(83, 90), wind_rot=-0.15), "out"),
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
            lift = KICK_FROM + (52 - KICK_FROM) * ease("out", (i - TURN_AT) / (PEAK_AT - TURN_AT))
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


# --- the uppercut: a rising blow with the rear fist -------------------------

UPPERCUT = [
    (0, G, "linear"),
    # dropped low, the rear fist sunk by the hip, the body coiled
    (4, pose(pelvis=(65, 105), chest=(68, 88), head=(76, 78), n_fist=(60, 101), n_elbow=(-1, 0), f_fist=(80, 89), wind_len=1.0), "inout"),
    # driving up in an arc in front of the body
    (6, pose(n_over=1.0, pelvis=(66, 100), chest=(71, 80), head=(78, 70), n_fist=(82, 82), n_elbow=(0, 1), n_shoulder=(4, 0), f_fist=(78, 88), n_ankle=(57, 122), n_foot="toe", wind_rot=0.4, wind_len=1.2, n_hot=0.8), "out"),
    # the top: up on the toes, the fist above the head
    (8, pose(n_over=1.0, pelvis=(67, 97), chest=(72, 77), head=(78, 67), n_fist=(86, 54), n_elbow=(0.6, 1), n_shoulder=(6, -2), n_reach=1.1, f_fist=(76, 88), f_elbow=(-0.5, 1), n_ankle=(58, 123), n_foot="toe", f_ankle=(77, 123), f_foot="toe", wind_rot=0.7, wind_len=1.35, n_hot=1.0), "snap"),
    (11, pose(n_over=1.0, pelvis=(67, 97), chest=(72, 77), head=(78, 67), n_fist=(86, 55), n_elbow=(0.6, 1), n_shoulder=(6, -2), n_reach=1.05, f_fist=(76, 88), f_elbow=(-0.5, 1), n_ankle=(58, 123), n_foot="toe", f_ankle=(77, 123), f_foot="toe", wind_rot=0.6, wind_len=1.3, n_hot=0.7), "linear"),
    (15, pose(pelvis=(66, 100), chest=(70, 80), head=(78, 69), n_fist=(70, 84), f_fist=(84, 84), n_shoulder=(2, 0), n_hot=0.2), "inout"),
    (19, G, "inout"),
]


# --- death ------------------------------------------------------------------
# A heavy blow staggers it; it falls to its knees while its light surges out
# of it, wild and long; the light bursts, and the body burns away into
# embers rising off it, from its edges in, until only the mask is left in
# the air. The mask drops to the floor, rings once, and its eye goes out.

KNEEL = pose(pelvis=(64, 110), chest=(70, 93), head=(78, 83), n_ankle=(50, 122), n_knee=(0, 1), n_foot="toe", f_ankle=(80, 122), f_knee=(1, -0.4), n_fist=(62, 108), n_elbow=(-0.3, 1), f_fist=(76, 106), f_elbow=(-0.3, 1))

DEATH = [
    (0, G, "linear"),
    (2, pose(pelvis=(62, 101), chest=(58, 83), head=(62, 74), n_ankle=(54, 122), f_ankle=(75, 122), n_fist=(50, 86), n_elbow=(-1, 0), f_fist=(70, 78), f_elbow=(0, 1), wind_rot=-0.9, wind_len=1.6, n_hot=1.0), "snap"),
    (7, pose(pelvis=(61, 103), chest=(57, 86), head=(61, 77), n_ankle=(53, 122), f_ankle=(74, 122), n_fist=(50, 92), n_elbow=(-1, 0), f_fist=(68, 86), f_elbow=(0, 1), wind_rot=-0.7, wind_len=1.5, n_hot=0.6), "out"),
    # the legs give, down onto the near knee
    (15, KNEEL.moved(upper_dy=-2), "in"),
    (17, KNEEL.moved(upper_dy=1), "out"),
    # kneeling, swaying, the light pouring out of it ever longer
    (24, Pose(**{**KNEEL.__dict__, "head": (77, 84), "wind_rot": -1.0, "wind_len": 1.7, "n_hot": 0.6, "f_hot": 0.6}), "inout"),
    (30, Pose(**{**KNEEL.__dict__, "chest": (69, 92), "head": (76, 82), "n_fist": (56, 104), "f_fist": (82, 102), "wind_rot": -1.2, "wind_len": 2.1, "n_hot": 1.0, "f_hot": 1.0}), "inout"),
    (60, Pose(**{**KNEEL.__dict__, "chest": (69, 92), "head": (76, 82), "n_fist": (55, 103), "f_fist": (83, 101), "wind_rot": -1.3, "wind_len": 2.3, "n_hot": 1.0, "f_hot": 1.0}), "linear"),
]
DEATH_FRAMES = 84
BURST, BURNT, DROP, LANDS, EYE_OUT = 30, 56, 58, 64, 78


def death_shown(i, p):
    """The flash of the blow and of the burst; the body burning away from
    under the mask, which is drawn on its own from the burst on, so it is
    left hanging in the air, then drops, turning onto its side."""
    flash = {1: 0.7, 2: 0.35, BURST: 0.6, BURST + 1: 0.3}.get(i, 0.0)
    shake = {1: 2, 2: -2, 3: 1, BURST: 2, BURST + 1: -1}.get(i, 0)
    dissolve = 0.0 if i < BURST else min(1.0, (i - BURST) / (BURNT - BURST))
    head = rint(p.head)
    if i < BURST:
        mask = None
    elif i < DROP:
        mask = (head, 0.0, 1.0)
    else:
        u = min(1.0, (i - DROP) / (LANDS - DROP))
        y = head[1] + (124 - 6 - head[1]) * u * u
        rot = 1.35 * u
        bounce = 2 * math.sin(math.pi * min(1.0, (i - LANDS) / 4)) if LANDS <= i < LANDS + 4 else 0
        eye = 1.0 if i < LANDS else max(0.0, 1 - (i - LANDS) / (EYE_OUT - LANDS))
        if eye > 0 and (i * 7) % 5 == 0 and i > LANDS + 4:
            eye *= 0.3  # sputtering as it goes out
        mask = ((head[0] + 3 * u, y - bounce), rot, eye)
    return Shown(flash=flash, shake=shake, dissolve=dissolve, mask=mask)


def death_fx(i, p):
    fx = Fx()
    if 1 <= i < 8:
        fx.bursts.append(((80, 80), (i - 1) / 7, 1.4, 2.2))
    tor = Torso(rint(p.pelvis), rint(p.chest))
    if BURST <= i < BURST + 10:
        fx.bursts.append((tor.at((68, 86)), (i - BURST) / 10, 2.4, 0.9))
    # embers rising off the burning body, each from a point of it
    if i >= BURST - 2:
        n, f = fists(p)
        na, fa = ankles(p)
        bones = [(tor.at((65.5, 100)), tor.at((69, 80))), (tor.at((69, 80)), rint(p.head)), (tor.at((62, 99)), na), (tor.at((68, 99)), fa), (tor.at((63, 81)), n), (tor.at((75, 80)), f)]
        for k in range(110):
            born = BURST - 2 + (k * 7) % (BURNT - BURST + 6)
            age = i - born
            if 0 <= age < 26:
                a, b = bones[k % len(bones)]
                v = (k * 0.618) % 1.0
                x0, y0 = a[0] + (b[0] - a[0]) * v, a[1] + (b[1] - a[1]) * v
                rise = age * (0.9 + 0.5 * ((k * 3) % 4) / 3)
                x = x0 - age * 0.35 + 1.5 * math.sin(age * 0.35 + k)
                heat = max(0.0, 1 - age / 26)
                fx.motes.append(((x, y0 - rise), heat))
                if k % 5 == 0 and heat > 0.4:  # a bigger spark now and then
                    fx.motes.append(((x + 1, y0 - rise), heat))
                if heat > 0.5:
                    fx.motes.append(((x + 0.3, y0 - rise + 1.2), heat - 0.35))
    if LANDS <= i < LANDS + 8:  # the mask rings on the floor
        fx.bursts.append(((82, 121), (i - LANDS) / 8, 0.8, 0.2))
        fx.dust.append(((82, 126), (i - LANDS) / 8, 8, 57))
    return fx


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


def clip_frames(name):
    """[(pose, t, fx, shown)] for every frame of a clip."""
    out = []
    if name == "idle":
        for i in range(64):
            out.append((idle_pose(i), i * TICK, Fx(), Shown()))
    elif name in ("punch_1", "punch_2"):
        keys, which, hit, n, size, seed = (JAB, "f", 5, 16, 1.0, 0.4) if name == "punch_1" else (CROSS, "n", 7, 20, 1.4, 1.1)
        for i in range(n):
            out.append((keyed(keys, i), i * TICK, strike(keys, i, hit, fist_of, which, size, seed, 12.0), Shown()))
    elif name == "punch_3":
        for i in range(24):
            out.append((keyed(KICK, i), i * TICK, strike(KICK, i, 7, kick_tip, "n", 1.6, 0.7, 16.0), Shown()))
    elif name == "dash":
        for i in range(20):
            fx = Fx()
            if 3 <= i < 13:
                fx.dust.append(((60 - (i - 3) * 7, 126), (i - 3) / 10, 9, 3))
            # afterimages only of frames already flying low
            ghosts = [(k * 2, sum(DASH_SPEED.get(i - j, 0) for j in range(k * 2)), 1.0) for k in (1, 2, 3, 4) if i - k * 2 >= 4] if i <= 12 else []
            out.append((keyed(DASH, i), i * TICK, fx, Shown(advance=DASH_SPEED.get(i, 0.0), ghosts=ghosts)))
    elif name == "hit":
        for i in range(16):
            fx = Fx()
            if 1 <= i < 8:
                fx.bursts.append(((80, 82), (i - 1) / 7, 1.3, 2.2))
            flash = {1: 0.7, 2: 0.3}.get(i, 0.0)
            shake = {1: 2, 2: -2, 3: 1}.get(i, 0)
            out.append((keyed(HIT, i), i * TICK, fx, Shown(flash=flash, shake=shake)))
    elif name == "empowered":
        for i in range(EMPOWER_FRAMES):
            p = keyed(EMPOWER, i)
            out.append((p, i * TICK, empower_fx(i, p), Shown(lift=empower_lift(i))))
    elif name == "wall_jump":
        for i in range(WALL_FRAMES):
            out.append((keyed(WALL, i), i * TICK, wall_fx(i), wall_shown(i)))
    elif name == "uppercut":
        for i in range(20):
            fx = strike(UPPERCUT, i, 8, fist_of, "n", 1.4, 1.6, 14.0, tip=(0, -4))
            out.append((keyed(UPPERCUT, i), i * TICK, fx, Shown()))
    elif name == "death":
        for i in range(DEATH_FRAMES):
            p = keyed(DEATH, i)
            out.append((p, i * TICK, death_fx(i, p), death_shown(i, p)))
    elif name == "jump":
        for i in range(JUMP_FRAMES):
            h = jump_height(i)
            fx = Fx()
            for start, spread in ((6, 10), (31, 14)):
                age = (i - start) / 10
                if 0 <= age < 1:
                    fx.dust.append(((66, 126 + round(h)), age, spread, start))
            out.append((keyed(JUMP, i), i * TICK, fx, Shown(lift=h)))
    elif name == "run":
        for i in range(RUN_FRAMES):
            fx = Fx()
            for k in range(4):  # a puff off each footfall, left behind
                start = k * RUN_CYCLE / 2
                age = ((i - start) % RUN_FRAMES) / 9
                if age < 1:
                    fx.dust.append(((78 - age * 10, 126), age, 5, start))
            out.append((run_pose(i), i * (2 / RUN_FRAMES), fx, Shown(advance=4.2)))
    return out


CLIPS = ["idle", "punch_1", "punch_2", "punch_3", "uppercut", "dash", "hit", "jump", "run", "empowered", "wall_jump", "death"]
