"""The Riveter: chapter 1's rifle unit, drawn from concept C.

An upright, narrow frame that walked the hull lines marking where the plates
went: one big camera lens for a head, a hopper of rivets on its back, and the
rivet gun carried at the hip. `draw` puts it together from a `Pose`;
`pose_at` keys every clip the game plays.

Its telegraph is the lens and the muzzle: winding up, it brings the gun up to
eye height, an iris of steel closes round the lens as it turns red, a rivet
drops into the gun, the coils on the barrel light and the muzzle crackles
and goes red where the shot will leave. The shot, a charged rivet, leaves in
a discharge that throws the gun back, and it overshoots a pixel coming home.
At rest an arc now and then runs down the barrel. Killed, it shorts out,
jerking in its arcs, and the overload throws its rivets out of the hopper.
"""

from __future__ import annotations

import math
from dataclasses import dataclass, replace

from palette import (
    ARC_HALO,
    BRASS,
    COIL,
    COIL_DIM,
    EYE_DIM,
    FLASH,
    GRILLE,
    HAZARD,
    OUTLINE,
    PISTON,
    PLATE,
    RIM,
    STEEL,
    STEEL_DEEP,
    VOID,
    eye,
)
from parts import DEATH_FRAMES, Body, arm, burst, crackle, death_beats, fold, fry, keyed, leg, residue, step, zap
from rig import Frame, capsule, dots, ease_wave, ellipse, poly, pulse, wave

TITLE = "the Riveter"
HEIGHT_H = 1.1
CELL = 160
FLOOR = 159.5
MID = 80.0
HEAD_PX = (75, 82, 22)

CLIPS = {
    "idle": (24, 12.0, True),
    "walk": (16, 20.0, True),
    "attack": (12, 24.0, False),
    "hurt": (5, 24.0, False),
    "dead": (DEATH_FRAMES, 24.0, False),
}
STRIKE_FRAMES = {"attack": 6}

HIPS = (77.0, 127.0)
FAR_HIP, NEAR_HIP = (74.0, 129.0), (80.0, 129.0)
FAR_KNEE, NEAR_KNEE = (72.0, 142.0), (81.0, 142.0)
FAR_ANKLE, NEAR_ANKLE = (74.0, 153.0), (80.0, 153.0)
LEGS = (4.6, 3.4, 3.0)


@dataclass
class Pose:
    crouch: float = 0.0
    shift: float = 0.0
    tip: float = 0.0  # pitched forward about the hips, radians
    head: tuple = (0.0, 0.0)
    lift: float = 0.0  # the gun raised toward eye height, px
    kick: float = 0.0  # the gun thrown back (negative) by a shot, px
    gun_y: float = 0.0  # the gun's own bob or droop, px
    hot: float = 0.0  # the wind-up: 0 at rest, 1 as it fires
    iris: float = 0.0  # the iris closed round the lens, 0 to 1
    feed: float = 0.0  # a rivet dropped into the gun, px
    lag: float = 0.0  # the hopper riding behind the body, px
    flash: float = -1.0  # the age of the muzzle flash, 0 to 1; < 0 none
    far: tuple = FAR_ANKLE
    near: tuple = NEAR_ANKLE
    out: float = 0.0
    zap: float = 0.0  # 1 on a frame an arc runs down the barrel
    fry: float = 0.0  # the arcs over a body shorting out, 0 to 1
    burst: float = -1.0  # the age of the overload going off; < 0 none
    residue: float = -1.0  # the age of the charge left in the heap; < 0 none
    seed: int = 0  # which arcs a frame strikes


G = Pose()


def draw(p: Pose) -> Frame:
    f = Frame(rim_color=RIM, rim_strength=0.42, outline=OUTLINE)
    b = Body(HIPS, p.shift, p.crouch, p.tip)

    def limb(rest_hip, rest_knee, rest_ankle, ankle, group, near):
        hip = b(*rest_hip)
        leg(f, hip, fold(rest_hip, rest_knee, ankle, hip, rest_ankle), ankle, ankle[0] + 9, group, near=near, w=LEGS, pad=(5, 5))

    lift, k = p.lift, p.kick
    gy = 117 - lift + p.gun_y

    limb(FAR_HIP, FAR_KNEE, FAR_ANKLE, p.far, "far_leg", False)
    arm(f, b(76, 105), b(80, 118 - lift), b(92 + k, gy + 2), "far_arm", near=False, w=(3.4, 2.8, 2.6))

    # the hopper on its back, riding a beat behind the body
    def q(x, y):
        return b(x, y + round(p.lag))

    hop = poly([q(59, 100), q(70, 99), q(71, 122), q(61, 123), q(57, 112)], normal=(-0.3, -0.2, 1), bulge=0.8)
    f.draw(hop, PLATE, group="hopper")
    window = poly([q(61, 104), q(67, 104), q(67, 116), q(61, 116)])
    f.draw(window, VOID, group="hopper", clip=hop.mask, lines=False)
    feed = round(p.feed)
    heads = [q(62 + (i % 2) * 3, 105 + (i // 2) * 3 + feed) for i in range(8)]
    f.draw(dots(heads), BRASS, group="hopper", clip=window.mask)
    f.draw(capsule(q(66, 122), b(78, 124), 1.2), STEEL_DEEP, group="feed")

    # pelvis and a narrow, upright hull
    f.draw(ellipse(b(77, 127), 7.0, 4.0, rot=p.tip), STEEL_DEEP, group="hips")
    hull = poly([b(70, 127), b(85, 127), b(89, 110), b(86, 100), b(71, 100), b(68, 110)], normal=(-0.15, -0.3, 1), bulge=0.9)
    f.draw(hull, STEEL, group="hull")
    f.draw(poly([b(71, 117), b(86, 116), b(86, 119), b(71, 120)]), HAZARD, group="hull", clip=hull.mask, lines=False)
    f.draw(poly([b(73, 104), b(82, 104), b(82, 107), b(73, 107)]), GRILLE, group="hull", clip=hull.mask, lines=False)
    if p.out < 0.5:
        f.draw(dots([b(84, 108)]), EYE_DIM, group="hull")

    # the camera head on a short neck
    hx, hy = b(85 + p.head[0], 92 + p.head[1])
    f.draw(capsule(b(79, 101), (hx - 6, hy + 4), 2.6), STEEL_DEEP, group="neck")
    f.draw(ellipse((hx, hy), 8.0, 7.5), PLATE, group="head")
    f.draw(capsule((hx + 6, hy - 6), (hx + 9, hy - 6), 1.4), STEEL_DEEP, group="hood")
    f.draw(ellipse((hx + 3.5, hy), 5.2, 5.2), STEEL_DEEP, group="lens")
    f.draw(ellipse((hx + 4, hy), 4.0, 4.0), VOID, group="lens", lines=False)
    # the lens stays a full disc; an iris of steel closes in round it
    lc = (hx + 4.4, hy)
    lens = eye(p.hot) if p.out < 0.3 else EYE_DIM if p.out < 0.7 else None
    if lens is not None:
        f.draw(ellipse(lc, 3.0, 3.0), lens, group="lens")
    aperture = 3.0 - 1.0 * p.iris
    f.draw(ellipse(lc, 4.0, 4.0), STEEL_DEEP, group="iris", lines=False, clip=~ellipse(lc, aperture, aperture).mask)
    if p.out < 0.5:
        f.draw(dots([(hx - 3, hy + 3), (hx - 1, hy + 3)]), EYE_DIM, group="head")

    limb(NEAR_HIP, NEAR_KNEE, NEAR_ANKLE, p.near, "near_leg", True)

    # the rivet gun: a long body, a magazine under it, a short heavy barrel
    # tipped up a pixel at the muzzle
    gun = poly([b(78 + k, gy - 3), b(106 + k, gy - 4), b(107 + k, gy + 2), b(92 + k, gy + 3), b(80 + k, gy + 3)], normal=(0, -0.4, 1), bulge=0.5)
    f.draw(gun, STEEL_DEEP, group="gun")
    f.draw(poly([b(90 + k, gy + 2), b(96 + k, gy + 2), b(95 + k, gy + 8), b(90 + k, gy + 8)], bulge=0.4), BRASS, group="mag")
    tip = b(115 + k, gy - 2)
    f.draw(capsule(b(106 + k, gy - 1), tip, 2.2, 2.0), PISTON, group="barrel")
    f.draw(ellipse(tip, 1.0, 1.6), VOID, group="barrel", lines=False)
    # two coils round the barrel, lit by the charge
    coils = [b(109 + k, gy - 1.5), b(112 + k, gy - 1.7)]
    for n, cc in enumerate(coils):
        lit = p.hot > 0.3 + 0.3 * n and p.out < 0.3
        f.draw(ellipse(cc, 1.0, 2.8), COIL if lit else COIL_DIM, group=f"coil{n}")
    if p.zap > 0:
        zap(f, coils[0], tip, p.seed, jag=1.2, segs=2, faint=True)
    if p.hot > 0.5 and p.flash < 0:
        crackle(f, tip, 3 + 4 * p.hot, p.seed, n=2, faint=p.hot < 0.8)
    if p.hot > 0.3:
        # the muzzle lights with the lens: where the shot will come from
        f.draw(ellipse(tip, 1.6, 1.6), eye(p.hot), group="muzzle_light")
    f.draw(poly([b(100 + k, gy - 4), b(103 + k, gy - 4), b(103 + k, gy + 2), b(100 + k, gy + 2)]), HAZARD, group="gun", lines=False)
    if 0 <= p.flash < 1:
        # the discharge: a flash at the muzzle and arcs thrown after the shot
        r = 4.0 * (1 - p.flash) + 1.0
        fc = (tip[0] + 3 + 3 * p.flash, tip[1])
        f.draw(ellipse(fc, r + 1.2, r * 0.7 + 1.2), ARC_HALO, group="flash")
        f.draw(ellipse(fc, r, r * 0.7), FLASH, group="flash")
        crackle(f, fc, 9 - 4 * p.flash, p.seed + 5, n=3, faint=p.flash > 0.4)
    # the near hand grips the magazine
    sh, el, wr = b(83, 105), b(86, 119 - lift), b(96 + k, gy + 2)
    f.draw(capsule(sh, el, 3.6, 3.0), STEEL, group="near_arm")
    f.draw(ellipse(el, 3.6, 3.6), PISTON, group="near_arm")
    f.draw(capsule(el, wr, 3.0, 2.8), STEEL, group="near_arm")
    if p.fry > 0:
        body = [(hx + 4, hy), b(70, 102), b(87, 102), b(71, 124), b(86, 124), q(60, 108), tip, b(80, 140), p.far, p.near]
        fry(f, body, 0.45 * p.fry, p.seed)
    if 0 <= p.burst <= 1:
        burst(f, b(78, 112), p.burst, 20, p.seed)
        # the rivets blown out of the hopper, tumbling down
        for n in range(6):
            a = -2.6 + n * 0.32
            v = 14 + 3 * (n % 3)
            rx = q(64, 106)[0] + v * p.burst * math.cos(a)
            ry = q(64, 106)[1] + v * p.burst * math.sin(a) + 26 * p.burst**2
            f.draw(dots([(rx, ry), (rx + 1, ry)]), BRASS, group="rivets", lines=False)
    if 0 <= p.residue <= 1:
        residue(f, b(78, 116), p.residue, p.seed)
    return f


# --- the clips ---------------------------------------------------------------


def _idle(t: float) -> Pose:
    # a slow breath, the hopper a beat behind it, the gun swaying in its
    # hands, and once a loop the lens racks focus
    return replace(
        G,
        crouch=0.5 + 0.5 * ease_wave(t, 1),
        lag=ease_wave(t, 1, -0.15),
        gun_y=0.8 * wave(t, 2),
        head=(0.0, 0.0),
        iris=0.6 * pulse(t, 0.5, 0.06),
    )


def _walk(t: float) -> Pose:
    # an upright march: down on each footfall, the gun and the hopper a beat
    # behind the body
    return replace(
        G,
        crouch=1.0 - 1.0 * math.cos(math.tau * 2 * t),
        tip=0.02,
        lag=1.2 * wave(t, 2, -0.2),
        gun_y=1.0 * wave(t, 2, -0.15),
        head=(0.0, 0.6 * wave(t, 2, -0.1)),
        far=step(t + 0.5, FAR_ANKLE[0], FAR_ANKLE[1], 9.0, 5.0),
        near=step(t, NEAR_ANKLE[0], NEAR_ANKLE[1], 9.0, 5.0),
    )


ATTACK = [
    (0, G, "linear"),
    # the gun comes up to eye height, the iris closes, a rivet drops
    (4, replace(G, lift=13, hot=0.8, iris=0.8, feed=2, tip=-0.02, head=(1, 0)), "inout"),
    (5, replace(G, lift=14, hot=1, iris=1, feed=2, tip=-0.03, head=(1, 0)), "linear"),
    # the shot: the gun thrown back, the whole frame rocked on its heels
    (6, replace(G, lift=14, kick=-3, hot=1, iris=1, tip=-0.06, head=(0, 0), flash=0), "snap"),
    (7, replace(G, lift=14, kick=-2, hot=0.6, iris=0.6, tip=-0.05, flash=0.5), "linear"),
    # home with a pixel of overshoot, then the gun lowered
    (9, replace(G, lift=13, kick=1, hot=0.1, tip=0.01), "out"),
    (11, G, "inout"),
]

HURT = [
    (0, G, "linear"),
    (1, replace(G, tip=-0.1, shift=-2, head=(-1, -1), lift=-3, kick=-2, lag=-2, out=0.5), "snap"),
    (4, G, "out"),
]

# It shorts out: thrown back, it jerks to and fro in its arcs, the overload
# rocks it once more, then the knees go and it folds forward over its gun,
# the muzzle coming to rest on the floor.
DEAD = [
    (0, G, "linear"),
    (1, replace(G, tip=-0.13, shift=-2, head=(-1, -2), lift=4, kick=-3, lag=-3), "snap"),
    (3, replace(G, tip=0.05, crouch=1, head=(1, 0), lift=-3, kick=1, lag=2), "snap"),
    (5, replace(G, tip=-0.09, shift=-1, head=(-1, -1), lift=3, kick=-2, lag=-2), "snap"),
    (7, replace(G, tip=0.06, crouch=2, head=(1, 1), lift=-4, kick=1, lag=2), "snap"),
    (9, replace(G, tip=-0.08, shift=-2, crouch=3, head=(-1, -1), lift=-2, kick=-2, lag=-2), "snap"),
    (14, replace(G, crouch=14, tip=0.28, shift=2, lift=-8, kick=1, head=(1, 2), lag=2, far=(68, 153), near=(86, 153)), "in"),
    (17, replace(G, crouch=16, tip=0.33, shift=2, lift=-9, kick=1, head=(1, 2), lag=0, far=(68, 153), near=(86, 153)), "out"),
    (19, replace(G, crouch=16, tip=0.33, shift=2, lift=-9, kick=1, head=(1, 2), lag=0, far=(68, 153), near=(86, 153)), "linear"),
]


def pose_at(clip: str, i: int) -> Pose:
    t = i / CLIPS[clip][0]
    if clip == "idle":
        return replace(_idle(t), zap=float(i in (9, 10, 21)), seed=i)
    if clip == "walk":
        return replace(_walk(t), zap=float(i == 11), seed=i)
    p = replace(keyed({"attack": ATTACK, "hurt": HURT, "dead": DEAD}[clip], i), seed=i)
    if clip == "dead":
        fried, blast, left, hot, out = death_beats(i)
        p = replace(p, fry=fried, burst=blast, residue=left, hot=hot, out=out)
    return p


FRAMES, FPS = CLIPS["idle"][0], CLIPS["idle"][1]


def frame(t: float) -> Frame:
    """The idle, for the concepts' preview."""
    return draw(_idle(t))
