"""The Cutter: chapter 1's blade unit, drawn from concept B.

A scrapper: a hunched shell of plate on two short piston legs, its round head
sunk under the shell's lip, one eye, and a cut-off saw held out in front at
the height of the hero's waist. The rig is a `Pose` of a handful of numbers;
`draw` puts the body together from it, and `pose_at` keys every clip the
game plays.

Its telegraph is the saw and the eye: winding up, the saw is drawn back and
up, spins until its teeth blur into a ring of charge crackling with arcs,
and the eye swells red. The blow lands on the frame the saw is driven
forward, in a spray of sparks and arcs. At rest an arc now and then jumps
from the guard to the disc. Killed, it shorts out: it jerks, white-eyed, in
a cage of arcs, the overload goes off in its shell, and it folds onto its
saw, the last of its charge crackling.
"""

from __future__ import annotations

import math
from dataclasses import dataclass, replace

from palette import (
    ARC,
    ARC_HALO,
    EYE_DIM,
    HAZARD,
    OUTLINE,
    PISTON,
    PLATE,
    RIM,
    SPARK,
    STEEL,
    STEEL_DEEP,
    VOID,
    eye,
)
from parts import DEATH_FRAMES, Body, arm, burst, crackle, death_beats, ease, fold, fry, keyed, leg, residue, step, zap
from rig import Frame, capsule, dots, ease_wave, ellipse, poly, wave

TITLE = "the Cutter"
HEIGHT_H = 0.85
CELL = 160
FLOOR = 159.5
MID = 80.0
# The square of the idle's first frame the off-screen marker shows.
HEAD_PX = (86, 100, 22)

# clip -> (frames, fps, loops)
CLIPS = {
    "idle": (24, 12.0, True),
    "walk": (12, 20.0, True),
    "attack": (10, 24.0, False),
    "lunge": (12, 24.0, False),
    "jump": (4, 16.0, False),
    "fall": (4, 16.0, True),
    "hurt": (5, 24.0, False),
    "dead": (DEATH_FRAMES, 24.0, False),
}
# The frame each attack's blow lands on: the frames before it are spread over
# the attack's wind-up.
STRIKE_FRAMES = {"attack": 4, "lunge": 5}

HIPS = (76.0, 128.0)
FAR_HIP, NEAR_HIP = (70.0, 128.0), (78.0, 128.0)
FAR_KNEE, NEAR_KNEE = (75.0, 141.0), (85.0, 141.0)
FAR_ANKLE, NEAR_ANKLE = (71.0, 152.0), (80.0, 152.0)
WRIST = (108.0, 120.0)
TEETH = 10


@dataclass
class Pose:
    crouch: float = 0.0  # the body lowered, px
    shift: float = 0.0  # the body moved forward, px
    tip: float = 0.0  # the body pitched forward about its hips, radians
    head: tuple = (0.0, 0.0)  # the head moved within the body
    wrist: tuple = (0.0, 0.0)  # the saw hand moved from where it rests
    elbow: float = 0.0  # the elbow raised, px
    spin: float = 0.0  # the disc's turn, radians
    blur: float = 0.0  # the disc spun past seeing its teeth
    hot: float = 0.0  # the wind-up: 0 at rest, 1 as it strikes
    sparks: float = -1.0  # the age of a spray of sparks off the disc; < 0 none
    far: tuple = FAR_ANKLE
    near: tuple = NEAR_ANKLE
    out: float = 0.0  # 1 once the eye has gone out
    zap: float = 0.0  # 1 on a frame an arc jumps from the guard to the disc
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
        kn = fold(rest_hip, rest_knee, ankle, hip, rest_ankle)
        leg(f, hip, kn, ankle, ankle[0] + 11, group, near=near, pad=(6, 6))

    limb(FAR_HIP, FAR_KNEE, FAR_ANKLE, p.far, "far_leg", False)

    f.draw(ellipse(b(76, 126), 9.0, 5.0, rot=p.tip), STEEL_DEEP, group="hips")
    shell = ellipse(b(80, 113), 15.0, 12.0, rot=-0.25 + p.tip)
    f.draw(shell, PLATE, group="shell")
    # one painted band where the shell meets the arm, worn to two bars
    for x in (84, 89):
        f.draw(poly([b(x, 103), b(x + 3, 103), b(x + 1, 112), b(x - 2, 112)]), HAZARD, group="shell", clip=shell.mask, lines=False)
    f.draw(capsule(b(67, 106), b(84, 100), 0.6), STEEL_DEEP, group="shell", clip=shell.mask, lines=False)
    for k in range(3):
        f.draw(poly([b(67 + k * 3, 111), b(68 + k * 3, 111), b(68 + k * 3, 117), b(67 + k * 3, 117)]), STEEL_DEEP, group="shell", clip=shell.mask, lines=False)

    # the head, sunk under the lip, one round eye that swells as it charges
    hx, hy = b(96 + p.head[0], 110 + p.head[1])
    f.draw(ellipse((hx, hy), 7.5, 6.5), PLATE, group="head")
    f.draw(ellipse((hx + 2.5, hy), 3.6 + 0.6 * p.hot, 3.6 + 0.6 * p.hot), VOID, group="head", lines=False)
    lens = eye(p.hot) if p.out < 0.3 else EYE_DIM if p.out < 0.7 else None
    if lens is not None:
        f.draw(ellipse((hx + 3, hy), 2.2 + 0.8 * p.hot, 2.2 + 0.8 * p.hot), lens, group="head")
    if p.out < 0.5:
        f.draw(dots([(hx - 4, hy + 4)]), EYE_DIM, group="head")
    f.draw(capsule(b(84, 101), b(98, 104), 2.6, 1.8), STEEL, group="lip")

    limb(NEAR_HIP, NEAR_KNEE, NEAR_ANKLE, p.near, "near_leg", True)

    # the saw arm and its disc
    wr = b(WRIST[0] + p.wrist[0], WRIST[1] + p.wrist[1])
    arm(f, b(88, 114), b(97, 126 - p.elbow), wr, "near_arm")
    c = (wr[0] + 7, wr[1] - 1)
    f.draw(capsule(wr, c, 2.4), STEEL_DEEP, group="axle")
    f.draw(ellipse(c, 10.0, 10.0), PISTON, group="disc")
    # the teeth: notches cut into the rim that turn; at speed they blur into
    # a bright ring
    if p.blur < 0.5:
        for i in range(TEETH):
            a = p.spin + i * math.tau / TEETH
            notch = ellipse((c[0] + 10.2 * math.cos(a), c[1] + 10.2 * math.sin(a)), 1.6, 1.6)
            f.draw(notch, VOID, group="disc", lines=False, outline=False, clip=f.alpha.copy())
    else:
        # a ring of charge, crackling once it is wound up
        f.draw(ellipse(c, 11.0, 11.0), ARC_HALO, group="blur", clip=~ellipse(c, 9.5, 9.5).mask)
        f.draw(ellipse(c, 10.4, 10.4), ARC, group="blur", clip=~ellipse(c, 9.7, 9.7).mask)
    f.draw(ellipse(c, 6.0, 6.0), PISTON, group="disc", lines=False, light_bias=-0.15)
    f.draw(ellipse(c, 2.4, 2.4), STEEL_DEEP, group="disc")
    # a guard over the disc's back, so the sparks fly forward
    f.draw(poly([(c[0] - 10, c[1] + 2), (c[0] - 9, c[1] - 7), (c[0] - 2, c[1] - 12), (c[0] - 1, c[1] - 9), (c[0] - 6, c[1] - 4)], bulge=0.6), STEEL, group="guard")
    f.draw(poly([(c[0] - 9, c[1] - 6), (c[0] - 5, c[1] - 10), (c[0] - 4, c[1] - 8), (c[0] - 7, c[1] - 4)]), HAZARD, group="guard", lines=False)
    if p.blur >= 0.5 and p.hot > 0.6 and p.sparks < 0:
        crackle(f, c, 15, p.seed, n=2)
    if p.zap > 0:
        g = (c[0] - 4, c[1] - 9)
        zap(f, g, (c[0] + 6, c[1] - 6), p.seed, jag=1.5, segs=3, faint=True)
    if 0 <= p.sparks < 0.6:
        # the blow's discharge, thrown forward off the teeth
        crackle(f, (c[0] + 8, c[1] + 2), 13 * (1 - p.sparks) + 4, p.seed + 7, n=3, faint=p.sparks > 0.3)
    if 0 <= p.sparks <= 1:
        for k in range(5):
            a = -0.5 + k * 0.25 + 0.15 * math.sin(k * 2.3)
            r = 11 + 9 * p.sparks + 2 * (k % 2)
            s0 = (c[0] + r * math.cos(a), c[1] + r * math.sin(a) + 6 * p.sparks**2)
            s1 = (s0[0] + 2 * math.cos(a), s0[1] + 2 * math.sin(a))
            f.draw(capsule(s0, s1, 0.5), SPARK, group="sparks")
    if p.fry > 0:
        body = [b(80, 104), b(70, 112), b(92, 116), (hx + 3, hy), b(76, 126), wr, c, b(97, 126 - p.elbow), p.far, p.near]
        fry(f, body, 0.45 * p.fry, p.seed)
    if 0 <= p.burst <= 1:
        burst(f, b(80, 112), p.burst, 22, p.seed)
    if 0 <= p.residue <= 1:
        residue(f, b(80, 112), p.residue, p.seed)
    return f


# --- the clips ---------------------------------------------------------------


def _idle(t: float) -> Pose:
    # the springs breathe twice a loop and hang at the bottom; the head rides
    # a beat behind; the disc idles half a turn
    crouch = 1 + ease_wave(t, 2)
    return replace(
        G,
        crouch=crouch,
        head=(0.0, round(1 + ease_wave(t, 2, -0.12)) - round(crouch)),
        wrist=(0.0, 0.6 * wave(t, 2, 0.25)),
        spin=math.tau * 0.5 * t,
    )


def _walk(t: float) -> Pose:
    # a scuttle: down on each footfall, pitched into the way it goes, the saw
    # carried out front and bobbing a beat behind the body
    return replace(
        G,
        crouch=1.5 - 1.5 * math.cos(math.tau * 2 * t),
        shift=2.0,
        tip=0.05,
        head=(0.0, 0.8 * wave(t, 2, -0.15)),
        wrist=(1.0, 1.2 * wave(t, 2, -0.2)),
        spin=math.tau * 1.0 * t,
        far=step(t + 0.5, FAR_ANKLE[0], FAR_ANKLE[1], 8.0, 6.0),
        near=step(t, NEAR_ANKLE[0], NEAR_ANKLE[1], 8.0, 6.0),
    )


# The slash: the saw drawn back and up, spun up, then driven down in front.
ATTACK = [
    (0, G, "linear"),
    (3, replace(G, crouch=3, tip=-0.05, head=(-2, 0), wrist=(-2, -10), elbow=5, hot=1, blur=1), "inout"),
    (4, replace(G, crouch=1, tip=0.12, shift=4, wrist=(9, 6), elbow=-2, hot=1, blur=1, sparks=0), "snap"),
    (6, replace(G, crouch=1.5, tip=0.1, shift=3, wrist=(8, 6), hot=0.4, blur=1, sparks=0.6), "out"),
    (9, G, "inout"),
]

# The lunge: a deeper gather, then the whole body thrown in behind the saw.
LUNGE = [
    (0, G, "linear"),
    (4, replace(G, crouch=5, tip=-0.08, head=(-3, 1), wrist=(-3, -11), elbow=6, hot=1, blur=1, far=(68, 152)), "inout"),
    (5, replace(G, crouch=0, tip=0.18, shift=7, wrist=(12, 5), elbow=-3, hot=1, blur=1, sparks=0, far=(66, 152), near=(84, 152)), "snap"),
    (7, replace(G, crouch=1, tip=0.14, shift=6, wrist=(11, 6), hot=0.5, blur=1, sparks=0.6, far=(66, 152), near=(84, 152)), "out"),
    (11, G, "inout"),
]

# A blow rocks it back on its heels and the eye blinks out.
HURT = [
    (0, G, "linear"),
    (1, replace(G, tip=-0.12, shift=-3, head=(-2, -1), wrist=(-3, -3), out=0.5), "snap"),
    (4, G, "out"),
]

# It shorts out: thrown back, it jerks to and fro in its arcs, the overload
# blows it back once more, and it pitches forward onto its saw.
DEAD = [
    (0, G, "linear"),
    (1, replace(G, tip=-0.16, shift=-3, head=(-2, -1), wrist=(-3, -6), elbow=3), "snap"),
    (3, replace(G, tip=0.07, shift=-1, crouch=2, head=(1, -2), wrist=(2, -9), elbow=5), "snap"),
    (5, replace(G, tip=-0.11, shift=-2, crouch=1, head=(-2, 0), wrist=(-4, -2)), "snap"),
    (7, replace(G, tip=0.08, crouch=4, head=(1, -1), wrist=(4, -6), elbow=4), "snap"),
    (9, replace(G, tip=-0.08, shift=-2, crouch=5, head=(-1, 0), wrist=(-1, -3)), "snap"),
    # the disc comes to rest on the floor in front of it
    (14, replace(G, crouch=13, tip=0.34, shift=2, wrist=(4, 6), far=(64, 152), near=(86, 152)), "in"),
    (17, replace(G, crouch=15, tip=0.4, shift=3, wrist=(0, 2), far=(64, 152), near=(86, 152)), "out"),
    (19, replace(G, crouch=15, tip=0.4, shift=3, wrist=(0, 2), far=(64, 152), near=(86, 152)), "linear"),
]

# In the air: legs tucked, the saw carried high and spinning.
JUMP = replace(G, crouch=-2, far=(73, 146), near=(82, 145), wrist=(-3, -8), elbow=4)
FALL = replace(G, crouch=-1, far=(70, 153), near=(80, 153), wrist=(1, -10), elbow=5)


def pose_at(clip: str, i: int) -> Pose:
    frames = CLIPS[clip][0]
    t = i / frames
    if clip == "idle":
        return replace(_idle(t), zap=float(i in (5, 6, 17)), seed=i)
    if clip == "walk":
        return replace(_walk(t), zap=float(i == 7), seed=i)
    if clip in ("jump", "fall"):
        base = JUMP if clip == "jump" else FALL
        if clip == "jump":
            # the legs tuck up as it leaves the floor
            k = ease("out", (i + 1) / frames)
            base = replace(base, crouch=base.crouch * k, far=(73, 152 - 6 * k), near=(82, 152 - 7 * k))
        return replace(base, head=(0.0, 0.6 * wave(t, 1)), spin=math.tau * 0.4 * i)
    keys = {"attack": ATTACK, "lunge": LUNGE, "hurt": HURT, "dead": DEAD}[clip]
    p = replace(keyed(keys, i), seed=i)
    if clip == "dead":
        fried, blast, left, hot, out = death_beats(i)
        p = replace(p, fry=fried, burst=blast, residue=left, hot=hot, out=out, blur=float(fried > 0.5))
    # the disc spins up with the charge and never runs backwards
    return replace(p, spin=math.tau * sum(0.06 + 0.12 * keyed(keys, k).hot for k in range(i)))


FRAMES, FPS = CLIPS["idle"][0], CLIPS["idle"][1]


def frame(t: float) -> Frame:
    """The idle, for the concepts' preview."""
    return draw(_idle(t))
