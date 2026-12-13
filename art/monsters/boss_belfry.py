"""The Belfry, the Dead City's boss.

The dead city did not raise this; it is what grew in one of its bell towers
after the bell stopped. Shadow filled the tower the way damp fills a wall,
took the stone for a skeleton and the belfry for a chest, and hung its own
heart where the bell used to hang. It does not walk. It stands on the
square it took root in, and when it wants to be somewhere else it pours
itself down into the paving and comes up out of it there.

- it is a tower before it is a body: a tall, slightly bowed shaft of
  near-black masonry that loses its joints toward the floor, where the
  shadow has swallowed the stone, and spreads into a skirt of roots across
  the paving. The silhouette is a steeple with too many arms: that is the
  read from across the room, and nothing else in the chapter is that shape;
- the spire is broken off, a crooked crown of jagged stone with shadow
  smoking up out of the break. Under it is the tower's clock, and its hours
  are eyes: nine of them (the dial has cracked through two more), shut,
  round a face whose hands are two long finger bones;
- the weak point is the heart, and it is the one thing it cannot hide: it
  hangs in the open belfry by its own vessels, swinging like the bell it
  replaced, the only big shape that is red. Bone ribs curl in from both
  sides of the arch like a chest opened, and stop short of meeting, so the
  cage is there but the heart is always in reach between them;
- four long arms reach out of the tower's sides, each with a lantern of the
  city's own hooked on its bony fingers, the red burning inside an iron
  cage. The lanterns are its voice: it calls the city's other lamps down
  out of the dark with them. The far side's arms are a step darker, so it
  faces right like every enemy sheet;
- the old door at the foot of the tower is a mouth: an arch of dark with a
  row of bone teeth along its top.

Its idle: the heart swings once each way on its vessels and beats twice as
it passes the bottom, lub-dub, its light washing the ribs and the arch; the
tower breathes, its bow deepening and the roots creeping out and back; the
arms sway each on their own phase, the forearms a beat behind the shoulders
and the lanterns a beat behind the hands, so every light swings a little
after the arm that carries it; the long hand ticks round the dial once a
loop and each hour's eye opens as it passes, until the dial is a ring of
red looking about; at eleven they all shut, and the heart tolls; embers lift
off the lanterns, and smoke rolls up out of the break.

Its moves (`CLIPS`; each one-shot starts and ends on the idle's first
frame, and `STRIKE_FRAMES` is the frame each acts on):

- blink: it folds its arms in, a pool of shadow opens round its foot and
  the tower pours down into it, smoke billowing from the break, the spire
  last; on the strike frame nothing is left and the game moves it. Then the
  pool opens again and it rises out of it, overshoots a little and settles;
- call: all four lanterns are lifted high over the spire, the clock's eyes
  snap open, the heart swings hard and beats faster; on the strike frame it
  tolls, a ring of light going out of the belfry with the lanterns
  blazing, which is what brings the lamps down. It holds still through all
  of it: this is the opening;
- sweep: the near low arm is drawn up and back, then lengthens and whips
  down and forward along the floor, its lantern flung out ahead, the tower
  leaning into it: on the strike frame the lantern is 2.5 H out, a hand's
  height off the floor;
- buff: it rears up with its arms thrown wide while the eyes open round the
  dial, then bows forward: every eye burns, the heart and the lanterns
  blaze and embers burst out of them;
- dead: the heart convulses once and gutters out, the eyes shut, the arms
  go slack one after another and let their lanterns fall, and the tower
  breaks up from the top and settles into the paving as a heap of rubble
  with the lanterns lying dark beside it.
"""

from __future__ import annotations

import math
from dataclasses import dataclass, replace
from pathlib import Path

import numpy as np

from art.motion import TAU, pulse, smooth
from art.pixels import as_pixels
from tinyworld import Canvas, Frame, Material, Style

from .palette import (
    BLOOD,
    BONE,
    EYE,
    EYE_DIM,
    EYE_HOT,
    OUTLINE,
    RIM,
    SHADE,
    SHADE_DEEP,
    SHADE_DEEP_THIN,
    SHADE_THIN,
    VOID,
)
from .space import space

TITLE = "The Belfry"
TYPE_ID = "belfry"
HEIGHT_H = 4.75
PX_PER_H = 68.0
# The drawing's own coordinates: its floor is row 351, where the approved
# concept stood. The canvas adds a margin round that (a multiple of four, so
# the dither lines up the same) for what rears over the spire and what is
# swung out ahead along the floor.
CELL = 352
FLOOR = CELL - 1
OX, OY = 32, 32
WIDTH, HEIGHT = CELL + OX + 64, FLOOR + 1 + OY

CLIPS = {
    "idle": (48, 20.0, True),
    "blink": (36, 24.0, False),
    "call": (29, 24.0, False),
    "sweep": (24, 24.0, False),
    "buff": (26, 24.0, False),
    "dead": (36, 24.0, False),
}
# The frame each one-shot acts on: blink is gone (the game moves it), call
# tolls (the lamps start falling), sweep's lantern is at the far end of its
# arc, buff's embers burst.
STRIKE_FRAMES = {"blink": 14, "call": 17, "sweep": 13, "buff": 14}

MID = 172.0
# The anchor: the tower's middle on the floor.
ANCHOR = MID
# The shaft: the floor it rises from, and its half-width there and at the
# top of the masonry, where the spire breaks off.
BASE_Y, BASE_RX = 334.0, 56.0
TOP_Y, TOP_RX = 86.0, 38.0
# The belfry: its sill, the line its arch springs from, its apex, and its
# half-width.
SILL_Y, SPRING_Y, APEX_Y, ARCH_RX = 264.0, 186.0, 152.0, 28.0
# The clock face over the belfry, whose hours are eyes.
CLOCK_Y, CLOCK_R = 112.0, 21.0
# The heart: how far under the apex it hangs, and its size.
HANG = 54.0
HEART_RX, HEART_RY = 13.0, 15.0
# The door at its foot.
DOOR_Y, DOOR_RX = 302.0, 15.0
# How deep it has to go into the floor to be gone, spire and smoke and all.
UNDER = 330.0

# The stone of the shaft, a step lighter than the monsters' hide so the
# masonry holds its shape against the chapter's dark tiles, and the shadow
# flesh it turns into lower down.
STONE = Material(
    ["#05040c", "#0a0816", "#120f22", "#1a1530", "#241e3c"],
    line="#040308",
    ambient=0.10,
)
FLESH = Material(
    ["#020107", "#05040c", "#090714", "#0e0c1b", "#151226"],
    line="#040308",
    ambient=0.10,
)
DIAL = Material(["#050410", "#0a0818", "#100d20"], line="#040308", ambient=0.3)
SEAM = Material(["#04030a"], rim=False, ambient=1.0, dither=0)
# A heart gone out, and a lantern's glass gone dark.
CLOT = Material(["#16030b", "#26050f", "#380817", "#4a0c1e"], line="#100108")
SOOT = Material(["#0c0812", "#140d1a", "#1d1222"], ambient=0.3, rim=False)
# The light the heart and lanterns throw on what is near them.
GLOW = np.array([132.0, 18.0, 60.0])
EMBER = Material(["#d8304a"], emissive=True)

# The hours of the clock that still have an eye in them; the rest of the
# dial has cracked away.
HOURS = (1, 2, 3, 5, 6, 7, 8, 9, 10)
# Each arm: which side (1 right, -1 left), its shoulder height, the angle its
# upper arm leaves at (0 straight out, + down), its two lengths, how far its
# forearm hangs out from straight down, its phase, and whether it is near.
ARMS = (
    (1, 186.0, -0.55, 44.0, 40.0, 0.30, 0.00, True),
    (1, 246.0, 0.05, 40.0, 34.0, 0.10, 0.31, True),
    (-1, 194.0, -0.45, 40.0, 38.0, 0.25, 0.55, False),
    (-1, 252.0, 0.10, 36.0, 32.0, 0.12, 0.80, False),
)
# The arm that sweeps: the near low one.
SWEEPER = 1
# Smoke out of the break: where it leaves from, its length and its phase.
WISPS = (
    (-28.0, 30.0, 0.0),
    (-14.0, 44.0, 0.27),
    (0.0, 38.0, 0.62),
    (14.0, 52.0, 0.45),
    (26.0, 34.0, 0.8),
)
# Roots across the paving: the side, how far out the tip lies, phase.
ROOTS = ((-1, 104.0, 0.1), (-1, 78.0, 0.6), (1, 112.0, 0.35), (1, 84.0, 0.85))
# Blocks that break off the spire as it dies: where they start (off the
# shaft's middle, a height), how far out they fall, when, and their size.
CHUNKS = (
    (-20.0, 70.0, -58.0, 0.36, 9.0),
    (14.0, 50.0, 46.0, 0.40, 11.0),
    (-34.0, 110.0, -78.0, 0.46, 8.0),
    (30.0, 96.0, 70.0, 0.50, 9.0),
    (2.0, 60.0, 16.0, 0.55, 10.0),
)


class Body(Canvas):
    """A frame whose red lights tint the stone round them in a few dithered
    steps, as the abomination's eyes light its flesh.

    It is drawn in the drawing's own coordinates, offset into the canvas by
    (OX, OY). As it renders it may be sunk into the floor, stretched or
    squashed toward it and leaned, and it carries a layer drawn over it on
    the floor (`ground`): the pool it pours into, the rubble it falls to,
    the lanterns it lets go of.
    """

    def __init__(self, *, size, style=None):
        super().__init__(size=size, style=style)
        self.geometry.xx -= OX
        self.geometry.yy -= OY
        self.glows = []
        self.sink = 0.0
        self.squash = 1.0
        self.lean = 0.0
        self.ground = None

    def render(self):
        img, em = as_pixels(super().render())
        g = self.geometry
        light = np.zeros(self.alpha.shape)
        for x, y, strength, reach in self.glows:
            light += strength * np.exp(-((g.xx - x) ** 2 + (g.yy - y) ** 2) / reach**2)
        light = np.clip(light + g.bayer * 0.12, 0, 0.6)
        light = np.floor(light / 0.14) * 0.14
        lit = self.alpha & ~em & (light > 0)
        rgb = img[..., :3].astype(np.float64)
        rgb[lit] = rgb[lit] * (1 - light[lit, None]) + GLOW * light[lit, None]
        img[..., :3] = np.clip(rgb, 0, 255).astype(np.uint8)
        if self.sink or self.squash != 1.0 or self.lean:
            img, em = self._moved(img, em)
        if self.ground is not None:
            gimg, gem = as_pixels(self.ground.render())
            on = gimg[..., 3] > 0
            img[on] = gimg[on]
            em = np.where(on, gem, em)
        return Frame(img, em)

    def _moved(self, img, em):
        """Sunk `sink` px into the floor (what goes under it is gone),
        stretched by `squash` toward it and leaned `lean` px at the spire."""
        bottom = FLOOR + 1.0
        rows = np.arange(self.height) + 0.5 - OY
        cols = np.arange(self.width) + 0.5 - OX
        ys = bottom - (bottom - rows + self.sink) / self.squash
        xs = cols[None, :] - self.lean * ((bottom - ys) / 300.0)[:, None]
        sy = np.floor(ys + OY).astype(int)
        sx = np.floor(xs + OX).astype(int)
        ok = (sy[:, None] >= 0) & (sy[:, None] < self.height)
        ok = ok & (sx >= 0) & (sx < self.width)
        sy2 = np.broadcast_to(np.clip(sy, 0, self.height - 1)[:, None], sx.shape)
        sx2 = np.clip(sx, 0, self.width - 1)
        out = np.where(ok[..., None], img[sy2, sx2], 0).astype(np.uint8)
        return out, ok & em[sy2, sx2]


def _canvas() -> Body:
    space.resize(WIDTH, HEIGHT)
    return Body(
        size=(WIDTH, HEIGHT),
        style=Style(rim=RIM, rim_strength=0.36, outline=OUTLINE),
    )


def _dots(f: Canvas, points, material, **paint):
    """Single pixels at drawing coordinates."""
    mask = np.zeros((f.height, f.width), dtype=bool)
    for x, y in points:
        xi, yi = math.floor(x) + OX, math.floor(y) + OY
        if 0 <= xi < f.width and 0 <= yi < f.height:
            mask[yi, xi] = True
    if mask.any():
        f.draw(f.geometry._flat(mask), material, **paint)


@dataclass
class Pose:
    t: float = 0.0  # where in the loop, for the things that only wave
    swing: float = 0.0  # the heart's angle on its vessels, radians
    beat: float = 0.0  # the heart's contraction, 0 to 1; past 1 it tolls
    breath: float = 0.0  # the shaft's breath, -1 to 1
    eyes: tuple = (0.0,) * len(HOURS)  # each eye: 0 shut, 1 open, past 1 burning
    look: float = 0.0  # where the open eyes look, -1 to 1
    hand: float = 0.0  # the clock's long hand, in turns from twelve
    # Each arm as (upper arm angle, forearm angle, how far it is drawn out,
    # its lantern's swing); `None` for the idle's own sway.
    arms: tuple = ()
    # Each lantern let go of: None while held, else (x, y, turn, light).
    dropped: tuple = (None,) * len(ARMS)
    light: float = 1.0  # the heart's and the held lanterns' light, 0 out
    blaze: float = 0.0  # the lanterns and the heart flaring, 0 to 1
    smoke: float = 1.0  # how far the smoke rolls up out of the break
    toll: float = -1.0  # the ring of light going out of the belfry, 0 to 1
    burst: float = -1.0  # embers bursting out of every light, 0 to 1
    sink: float = 0.0  # px it has gone down into the floor
    squash: float = 1.0  # stretched up (>1) or squashed down (<1) to the floor
    lean: float = 0.0  # px its spire leans forward (+) or back (-)
    pool: float = 0.0  # the pool of shadow at its foot, 0 to 1
    heap: float = 0.0  # the rubble it has fallen to, 0 to 1
    chunks: float = -1.0  # the clip's time, for the blocks that break off
    shake: float = 0.0  # a tremble, px
    trail: tuple = ()  # where the swept lantern just was, newest first


def _idle_arm(arm, t: float):
    _, _, a0, _, _, hang, ph, _ = arm
    return (
        a0 + 0.09 * math.sin(TAU * (t + ph)),
        hang + 0.13 * math.sin(TAU * (t + ph) - 0.9),
        1.0,
        0.22 * math.sin(TAU * (t + ph) - 1.9),
    )


def _idle(t: float) -> Pose:
    # The beat lands as the heart passes the bottom of its swing.
    beat = max(smooth(pulse(t, 0.04, 0.07)), 0.7 * smooth(pulse(t, 0.15, 0.06)))
    # The long hand ticks round once a loop, and each hour's eye opens as
    # it passes; at the last hour every eye shuts and the heart tolls.
    k = math.floor(t * 12)
    hand = (k + smooth((t * 12 - k) / 0.3)) / 12
    eyes = []
    for h in HOURS:
        opened = smooth((hand - h / 12 + 0.02) / 0.05)
        shut = smooth((t - 0.88) / 0.08)
        eyes.append(opened * (1 - shut))
    return Pose(
        t=t,
        swing=0.13 * math.sin(TAU * (t - 0.04)),
        beat=beat,
        breath=math.sin(TAU * (t + 0.15)),
        eyes=tuple(eyes),
        look=math.sin(TAU * (t - 0.5)),
        hand=hand,
        arms=tuple(_idle_arm(arm, t) for arm in ARMS),
    )


def _env(u: float, a: float, b: float, c: float, d: float) -> float:
    """0 before `a`, easing up to 1 by `b`, holding, and back to 0 by `d`."""
    up = 1.0 if b <= a else smooth((u - a) / (b - a))
    down = 1.0 if d <= c else 1.0 - smooth((u - c) / (d - c))
    return min(up, down)


def _mix(a, b, k):
    return a + (b - a) * k


def _arms_to(q: Pose, targets, k):
    """Each arm eased `k` (one number, or one per arm) toward its target
    (None leaves it be)."""
    ks = k if isinstance(k, tuple) else (k,) * len(ARMS)
    out = []
    for now, to, kk in zip(q.arms, targets, ks):
        if to is None:
            out.append(now)
        else:
            out.append(tuple(_mix(x, y, kk) for x, y in zip(now, to)))
    return tuple(out)


def _base(u: float) -> Pose:
    """What a one-shot is laid over: the idle's sway run once through the
    clip, with the clock still at twelve and its eyes shut, so the first and
    last frames are the idle's first."""
    return replace(_idle(u), hand=0.0, eyes=(0.0,) * len(HOURS))


def _eyes(u: float, start: float, step: float, end: float, heat=1.0) -> tuple:
    """Every eye open, one after another from `start` `step` apart, shut
    together by `end`."""
    out = []
    for k in range(len(HOURS)):
        opened = smooth((u - start - step * k) / 0.04)
        shut = 1.0 - smooth((u - end + 0.06) / 0.06)
        out.append(heat * opened * shut)
    return tuple(out)


def _blink(i: int, n: int) -> Pose:
    u = i / (n - 1)
    gone = STRIKE_FRAMES["blink"] / (n - 1)
    q = _base(u)
    # Down: the arms fold in, the pool opens, and it pours in, slowly then
    # all at once; the pool closes over the spire as the strike comes.
    down = smooth((u - 0.06) / (gone - 0.06)) ** 1.6
    # Up: the pool opens again at the new spot and it rises out of it,
    # fast then slowing, a little too far, then settles.
    up = 1.0 - smooth((u - gone - 0.08) / 0.4) ** 0.7
    sink = UNDER * (down if u <= gone else up)
    tuck = _env(u, 0.0, 0.12, 0.78, 0.96)
    over = math.sin(math.pi * min(1.0, max(0.0, (u - 0.84) / 0.16)))
    folded = tuple((1.15, -0.5, 0.8, 0.0) for _ in ARMS)
    return replace(
        q,
        arms=_arms_to(q, folded, tuck),
        sink=0.0 if u >= 1.0 else sink,
        squash=1.0 - 0.04 * _env(u, 0.0, 0.08, 0.1, 0.3) + 0.035 * over,
        pool=_env(u, 0.02, 0.14, gone - 0.08, gone)
        + _env(u, gone + 0.03, gone + 0.12, 0.84, 0.96),
        smoke=1.0 + 1.6 * _env(u, 0.0, 0.2, 0.3, gone),
        swing=q.swing + 0.25 * math.sin(TAU * u * 2) * tuck,
        beat=max(q.beat, 0.8 * pulse(u, 0.1, 0.05)),
    )


def _call(i: int, n: int) -> Pose:
    u = i / (n - 1)
    s = STRIKE_FRAMES["call"] / (n - 1)
    q = _base(u)
    up = _env(u, 0.0, 0.32, 0.8, 1.0)
    # All four lanterns lifted high over the spire, the near ones highest;
    # on the toll they jolt up a little higher.
    jolt = 0.2 * smooth(pulse(u, s + 0.02, 0.08))
    raised = (
        (-1.15 - jolt, 2.8, 1.18, 0.0),
        (-1.3 - jolt, 2.95, 1.15, 0.0),
        (-1.1 - jolt, 2.75, 1.18, 0.0),
        (-1.25 - jolt, 2.9, 1.15, 0.0),
    )
    arms = _arms_to(q, raised, up)
    # The lanterns swing on their hooks as they go up and when it tolls.
    arms = tuple(
        (a, b, st, sw + up * 0.3 * math.sin(TAU * (u * 1.5 + 0.2 * k)))
        for k, (a, b, st, sw) in enumerate(arms)
    )
    hard = _env(u, 0.05, 0.3, 0.75, 1.0)
    # The heart is rung: it swings out further each time, beating harder,
    # and on the toll it beats as hard as it can.
    swing = q.swing * (1 - hard) + hard * 0.32 * math.sin(TAU * (u * 3.0 - 0.1)) * (
        0.4 + 0.6 * smooth(u / s)
    )
    beat = max(
        q.beat * (1 - hard),
        hard * 0.8 * pulse((u * 4.0) % 1.0, 0.1, 0.15),
        1.5 * smooth(pulse(u, s, 0.06)),
    )
    toll = (u - s) / 0.22 if s <= u <= s + 0.22 else -1.0
    return replace(
        q,
        arms=arms,
        swing=swing,
        beat=beat,
        eyes=_eyes(u, 0.14, 0.006, 0.92, 1.0 + 0.4 * smooth(pulse(u, s, 0.1))),
        look=0.0,
        hand=0.0,
        blaze=0.4 * up + 0.6 * smooth(pulse(u, s + 0.02, 0.12)),
        toll=toll,
        squash=1.0 + 0.015 * up,
    )


def _sweep_arm(u: float, s: float):
    """The sweeping arm's (angle, forearm, draw-out, lantern swing): drawn
    up and back, then thrown down and out along the floor, the lantern
    flung ahead of the hand."""
    keys = (
        (0.0, None),
        (0.38, (-1.25, 3.35, 1.0, 0.9)),
        (s - 0.06, (0.2, 2.2, 1.45, 0.4)),
        (s, (0.86, 1.5, 1.78, -1.05)),
        (s + 0.12, (0.95, 1.2, 1.6, 0.6)),
        (0.88, None),
    )
    return keys


def _sweep(i: int, n: int, trail: bool = True) -> Pose:
    u = i / (n - 1)
    s = STRIKE_FRAMES["sweep"] / (n - 1)
    q = _base(u)
    keys = _sweep_arm(u, s)
    rest = q.arms[SWEEPER]
    seq = [rest if k is None else k for _, k in keys]
    at = [x for x, _ in keys]
    arm = rest
    if u < at[-1]:
        for j in range(len(at) - 1):
            if at[j] <= u <= at[j + 1]:
                k = (u - at[j]) / (at[j + 1] - at[j])
                # The throw itself is a snap, the rest eases.
                k = k**1.6 if j == 1 else smooth(k)
                arm = tuple(_mix(x, y, k) for x, y in zip(seq[j], seq[j + 1]))
                break
    arms = list(q.arms)
    arms[SWEEPER] = arm
    # The other near arm lifts out of the way, the far ones pull back.
    clear = _env(u, 0.1, 0.35, 0.7, 0.95)
    arms = list(
        _arms_to(
            replace(q, arms=tuple(arms)),
            (
                (-0.95, 0.75, 0.95, 0.3),
                None,
                (-0.7, 0.6, 1.0, 0.5),
                (-0.1, 0.5, 1.0, 0.4),
            ),
            clear,
        )
    )
    back = _env(u, 0.1, 0.38, 0.38, s)
    into = _env(u, 0.38, s, s + 0.08, 0.95)
    smear = ()
    if trail and s - 0.15 <= u <= s + 0.06:
        smear = tuple(
            _lamp_centre(_sweep(j, n, False), SWEEPER)
            for j in range(i - 1, max(-1, i - 4), -1)
        )
    return replace(
        q,
        arms=tuple(arms),
        trail=smear,
        lean=-5.0 * back + 9.0 * into,
        squash=1.0 + 0.02 * back - 0.025 * into,
        swing=q.swing + 0.3 * back - 0.35 * into,
        beat=max(q.beat, 0.6 * smooth(pulse(u, s, 0.08))),
        eyes=_eyes(u, 0.3, 0.0, 0.85, 0.8),
    )


def _buff(i: int, n: int) -> Pose:
    u = i / (n - 1)
    s = STRIKE_FRAMES["buff"] / (n - 1)
    q = _base(u)
    rear = _env(u, 0.02, 0.42, 0.42, s)
    bow = _env(u, 0.42, s, s + 0.1, 0.95)
    wide = _env(u, 0.02, 0.4, 0.7, 0.98)
    thrown = (
        (-0.9, 2.2, 1.12, 0.6),
        (-0.55, 1.9, 1.1, 0.5),
        (-0.85, 2.1, 1.12, -0.4),
        (-0.5, 1.8, 1.1, -0.5),
    )
    arms = _arms_to(q, thrown, wide)
    # On the burst the arms jerk out and the lanterns kick.
    kick = smooth(pulse(u, s, 0.08))
    arms = tuple(
        (a + 0.25 * kick, b - 0.3 * kick, st + 0.08 * kick, sw * (1 + 2 * kick))
        for a, b, st, sw in arms
    )
    flare = smooth(pulse(u, s, 0.12))
    return replace(
        q,
        arms=arms,
        squash=1.0 + 0.08 * rear - 0.06 * bow,
        lean=-10.0 * rear + 14.0 * bow,
        eyes=_eyes(
            u, 0.1, 0.035, 0.94, 1.0 + 0.5 * _env(u, s - 0.05, s, s + 0.15, 0.85)
        ),
        swing=q.swing + 0.2 * rear - 0.3 * bow,
        beat=max(
            q.beat * (1 - wide),
            0.5 * wide * (0.5 + 0.5 * math.sin(TAU * u * 3)),
            1.4 * flare,
        ),
        blaze=max(0.5 * rear, _env(u, s - 0.04, s, s + 0.06, 0.9)),
        burst=(u - s) / 0.32 if s <= u <= s + 0.32 else -1.0,
        shake=1.2 * _env(u, 0.3, 0.42, 0.45, s),
    )


def _lamp_centre(q: Pose, k: int):
    """The middle of arm `k`'s lantern in pose `q`."""
    _, _, hand, swing = _arm_points(ARMS[k], q.arms[k], q)
    return (hand[0] - 18.0 * math.sin(swing), hand[1] + 3.0 + 18.0 * math.cos(swing))


def _limp(k: int):
    """An arm gone slack: hanging straight down off its shoulder."""
    return (1.35, 0.05 * (1 if k % 2 else -1), 1.05, 0.0)


# When each arm lets go of its lantern, and how far it tips as it lands.
DROPS = ((0.16, 1.45), (0.21, -1.5), (0.25, -1.4), (0.29, 1.5))


def _hold(q: Pose, k: int):
    """Where arm `k`'s hand is in pose `q`, in drawing coordinates."""
    return _arm_points(ARMS[k], q.arms[k], q)[2]


def _dead(i: int, n: int) -> Pose:
    u = i / (n - 1)
    q = _base(u)
    # The heart is struck once more, convulses, and gutters out.
    spasm = smooth(pulse(u, 0.05, 0.045))
    light = 1.0 - smooth((u - 0.08) / 0.3)
    light *= 0.75 + 0.25 * math.cos(TAU * u * 9)
    # The eyes start open and shut one by one.
    eyes = tuple(
        (1.0 - smooth((u - 0.06 - 0.02 * k) / 0.05)) * smooth(u / 0.02)
        for k in range(len(HOURS))
    )
    slack = tuple(smooth((u - d + 0.06) / 0.1) for d, _ in DROPS)
    arms = list(_arms_to(q, tuple(_limp(k) for k in range(len(ARMS))), slack))
    # A bounce as each goes slack.
    for k in range(len(ARMS)):
        b = 0.25 * math.sin(math.pi * min(1.0, max(0.0, (u - DROPS[k][0]) / 0.12)))
        a, fb, st, sw = arms[k]
        arms[k] = (a - b * 0.5, fb, st, sw + b)
    q = replace(q, arms=tuple(arms))
    dropped = []
    for k, (at, tip) in enumerate(DROPS):
        if u < at:
            dropped.append(None)
            continue
        hx, hy = _hold(_dead_at(at, n), k)
        fall = (u - at) * 1.5  # seconds-ish of fall
        rest_y = FLOOR - 15.0
        y = min(rest_y, hy + 700.0 * fall * fall)
        landed = smooth((u - at) / 0.03) if y >= rest_y else 0.0
        turn = tip * (0.25 + 0.75 * min(1.0, (y - hy) / max(1.0, rest_y - hy)))
        x = hx + (14.0 if tip > 0 else -14.0) * min(1.0, (u - at) / 0.2)
        glow = 0.9 * (1.0 - smooth((u - at - 0.06) / 0.25)) * (1 - 0.5 * landed)
        dropped.append((x, y, turn, glow))
    # Then the tower comes down: it sinks into its rubble from the top.
    fall = smooth((u - 0.32) / 0.6)
    return replace(
        q,
        swing=q.swing + 0.3 * spasm + 0.12 * math.sin(TAU * u * 3) * (1 - fall),
        beat=max(q.beat * (1.0 - 0.7 * smooth(u / 0.1)), 1.3 * spasm),
        light=max(0.0, light),
        eyes=eyes,
        dropped=tuple(dropped),
        smoke=1.0 + 1.5 * _env(u, 0.3, 0.5, 0.75, 1.0),
        sink=UNDER * 0.84 * fall**1.3,
        squash=1.0 - 0.12 * fall,
        lean=6.0 * math.sin(math.pi * fall) * (1 - fall) + 4.0 * fall,
        heap=smooth((u - 0.36) / 0.5),
        chunks=u,
        shake=1.5 * _env(u, 0.3, 0.4, 0.8, 0.95),
    )


def _dead_at(u: float, n: int) -> Pose:
    """The dead clip's pose at time `u`, without its dropped lanterns (to
    know where a hand was when it let go)."""
    q = _base(u)
    slack = tuple(smooth((u - d + 0.06) / 0.1) for d, _ in DROPS)
    return replace(
        q, arms=_arms_to(q, tuple(_limp(k) for k in range(len(ARMS))), slack)
    )


def pose_at(clip: str, i: int) -> Pose:
    n = CLIPS[clip][0]
    if clip == "idle":
        return _idle(i / n)
    return {
        "blink": _blink,
        "call": _call,
        "sweep": _sweep,
        "buff": _buff,
        "dead": _dead,
    }[clip](i, n)


def _shaft_x(y: float, q: Pose) -> tuple[float, float]:
    """The shaft's middle and half-width at row `y`: it bows to the right,
    more as it breathes in, and swells a little where the belfry is."""
    u = (BASE_Y - y) / (BASE_Y - TOP_Y)
    bow = (5.0 + 1.5 * q.breath) * math.sin(math.pi * min(max(u, 0.0), 1.0))
    rx = BASE_RX + (TOP_RX - BASE_RX) * u**0.8
    rx += (1.5 + 1.0 * q.breath) * math.exp(-(((y - 215.0) / 40.0) ** 2))
    return MID + bow + q.shake * math.sin(y * 0.7 + q.t * 40.0), rx


def _arm_points(arm, pose, q: Pose):
    side, sy, _, l1, l2, _, _, _ = arm
    a, b, stretch, swing = pose
    cx, rx = _shaft_x(sy, q)
    shoulder = (cx + side * (rx - 6.0), sy)
    elbow = (
        shoulder[0] + side * l1 * stretch * math.cos(a),
        shoulder[1] + l1 * stretch * math.sin(a),
    )
    hand = (
        elbow[0] + side * l2 * stretch * math.sin(b),
        elbow[1] + l2 * stretch * math.cos(b),
    )
    return shoulder, elbow, hand, swing


def _lantern(f: Body, hand, swing, k, flicker, near, light=1.0, blaze=0.0):
    """A lantern of the city's, hooked on a hand and swinging under it: an
    iron cage round red glass, a flame in it."""
    ca, sa = math.cos(swing), math.sin(swing)

    def at(dx, dy):
        return (hand[0] + dx * ca - dy * sa, hand[1] + 3.0 + dx * sa + dy * ca)

    frame = SHADE_THIN if near else SHADE_DEEP_THIN
    f.capsule(at(0, -1), at(0, 5), 0.8, frame, group=f"hook{k}")
    # Cap, cage and foot: a little hexagonal street lamp.
    f.polygon([at(-3, 5), at(3, 5), at(7, 9), at(-7, 9)], frame, group=f"lamp{k}")
    glass = [at(-6, 9), at(6, 9), at(5, 21), at(-5, 21)]
    f.polygon(glass, frame, group=f"lamp{k}")
    inner = [at(-4.4, 10.5), at(4.4, 10.5), at(3.6, 19.5), at(-3.6, 19.5)]
    if light > 0.12:
        f.polygon(inner, EYE if blaze > 0.55 else EYE_DIM, group=f"glass{k}")
        hot = EYE_HOT if flicker > 0.5 or blaze > 0.3 else EYE
        if light > 0.4:
            grow = 1.6 * blaze
            f.ellipse(
                at(0, 16 - flicker - grow),
                (1.6 + 0.8 * blaze, 2.6 + flicker + grow),
                hot,
                group=f"flame{k}",
            )
    else:
        f.polygon(inner, SOOT, group=f"glass{k}")
    f.capsule(at(0, 10), at(0, 20), 0.5, frame, group=f"bar{k}", lines=False)
    f.polygon([at(-6, 21), at(6, 21), at(3, 24), at(-3, 24)], frame, group=f"lamp{k}")
    strength = (0.5 if near else 0.38) * min(1.0, light) + 0.35 * blaze
    if strength > 0.02:
        f.glows.append((*at(0, 15), strength, 11.0 + 6.0 * blaze))
    return at(0, 15)


def _arm(f: Body, arm, pose, q: Pose, k: int):
    side, *_, near = arm
    shoulder, elbow, hand, swing = _arm_points(arm, pose, q)
    mat = SHADE if near else SHADE_DEEP
    # It comes out of a crack in the stone, a swelling of the shadow inside.
    f.ellipse(
        (shoulder[0] - side * 2.0, shoulder[1]),
        (6.5, 8.0),
        FLESH,
        group=f"arm{k}",
        rotation=0.3 * side,
    )
    thin = 1.0 / max(1.0, pose[2]) ** 0.5
    f.capsule(shoulder, elbow, 5.0 * thin, mat, end_radius=3.4 * thin, group=f"arm{k}")
    f.ellipse(elbow, (3.8 * thin, 3.8 * thin), mat, group=f"arm{k}")
    f.capsule(elbow, hand, 3.2 * thin, mat, end_radius=2.0 * thin, group=f"arm{k}")
    if q.dropped[k] is None:
        _lantern(
            f,
            hand,
            swing,
            k,
            pulse(q.t, (0.2 + 0.37 * k) % 1.0, 0.08),
            near,
            q.light,
            q.blaze,
        )
    # Long bony fingers curled over the lantern's hook, or open, let go.
    dx = hand[0] - elbow[0]
    spread = 0.0 if q.dropped[k] is None else 2.0
    for j, (ox, oy) in enumerate(((-2.0, 1.0), (1.0, 2.0), (3.5, 0.5))):
        tip = (
            hand[0] + side * ox * (1 + spread * 0.4) + 0.2 * dx * 0.1,
            hand[1] + oy + 2.5 + spread,
        )
        f.capsule(
            (hand[0] + side * ox * 0.4, hand[1] - 1.0),
            tip,
            0.8,
            BONE,
            end_radius=0.5,
            group=f"claw{k}_{j}",
        )


def _ground(q: Pose) -> Body | None:
    """What lies on the floor in front of it: the pool, the rubble, the
    blocks falling into it and the lanterns it let go of."""
    if q.pool <= 0.0 and q.heap <= 0.0 and q.chunks < 0 and not any(q.dropped):
        return None
    g = _canvas()
    t = q.t
    if q.pool > 0.0:
        w = 100.0 * q.pool**0.7
        h = 15.0 * q.pool
        pts: list[tuple[float, float]] = [(MID - w, FLOOR + 1)]
        for j in range(1, 24):
            u = j / 24
            x = MID - w + 2 * w * u
            bump = 2.5 * math.sin(17.0 * u + TAU * t * 2) * q.pool
            pts.append(
                (x, FLOOR + 1 - h * math.sqrt(max(0.0, 1 - (2 * u - 1) ** 2)) - bump)
            )
        pts.append((MID + w, FLOOR + 1))
        g.polygon(pts, FLESH, normal=(-0.1, -0.8, 0.6), group="pool")
        # Its fingers reach up out of it and pull.
        for k, (x0, height, ph) in enumerate(
            (
                (-48.0, 34.0, 0.0),
                (-20.0, 46.0, 0.4),
                (26.0, 40.0, 0.7),
                (52.0, 30.0, 0.2),
            )
        ):
            pts = []
            for j in range(7):
                u = j / 6
                pts.append(
                    (
                        MID
                        + x0 * q.pool
                        + (3.0 + 4.0 * u) * math.sin(TAU * (t * 2 + ph) + 2 * u),
                        FLOOR - 2 - height * q.pool * u,
                    )
                )
            g.ribbon(
                pts,
                [max(0.8, 4.0 * (1 - u)) for u in (j / 6 for j in range(7))],
                FLESH,
                group=f"finger{k}",
            )
    if q.heap > 0.0:
        w = 92.0 * q.heap**0.5
        h = 52.0 * q.heap
        pts = [(MID - w - 6, FLOOR + 1)]
        for j in range(1, 20):
            u = j / 20
            x = MID - w + 2 * w * u + 4.0
            jag = 5.0 * math.sin(23.0 * u) * q.heap + 3.0 * math.sin(51.0 * u)
            top = FLOOR + 1 - h * math.sin(math.pi * u) ** 0.8 - jag
            pts.append((x, top))
        pts.append((MID + w + 10, FLOOR + 1))
        mound = g.geometry.poly(pts, normal=(-0.15, -0.6, 0.8), bulge=0.5)
        g.draw(mound, STONE, group="heap")
        # Broken blocks in it, and the shadow seeping out between them.
        for j in range(9):
            r = (math.sin(j * 91.7) * 43758.5453) % 1.0
            x = MID - w * 0.8 + 1.6 * w * (j + 0.5) / 9
            top = FLOOR + 1 - h * math.sin(math.pi * (x - MID + w) / (2 * w)) ** 0.8
            y = top + 6 + 18 * r * q.heap
            g.capsule(
                (x - 6, y),
                (x + 6, y + 2 * (r - 0.5)),
                0.5,
                SEAM,
                group="heap_seam",
                lines=False,
                outline=False,
                clip=mound.mask,
            )
            g.capsule(
                (x + 6, y),
                (x + 5, y + 9),
                0.5,
                SEAM,
                group="heap_seam",
                lines=False,
                outline=False,
                clip=mound.mask,
            )
        g.polygon(
            [
                (MID - w - 10, FLOOR + 1),
                (MID - w * 0.6, FLOOR - 7 * q.heap),
                (MID, FLOOR - 4 * q.heap),
                (MID + w * 0.7, FLOOR - 8 * q.heap),
                (MID + w + 14, FLOOR + 1),
            ],
            FLESH,
            group="heap_ooze",
        )
    if q.chunks >= 0:
        for k, (dx, up, out, at, size) in enumerate(CHUNKS):
            if q.chunks < at:
                continue
            s = q.chunks - at
            down = UNDER * 0.84 * smooth((at - 0.32) / 0.6) ** 1.3
            x0, y0 = MID + dx, TOP_Y - 10 + up * 0.3 + down
            land = FLOOR - size * 0.5 - 2
            y = min(land, y0 + 5200.0 * s * s)
            x = x0 + out * min(1.0, s / 0.2)
            spin = 6.0 * min(s, 0.25) * (1 if out > 0 else -1)
            c, sn = math.cos(spin), math.sin(spin)
            hw, hh = size * 0.6, size * 0.45
            g.polygon(
                [
                    (x + c * px - sn * py, y + sn * px + c * py)
                    for px, py in ((-hw, -hh), (hw, -hh), (hw, hh), (-hw, hh))
                ],
                STONE,
                normal=(-0.3, -0.5, 0.8),
                group=f"chunk{k}",
            )
    for k, drop in enumerate(q.dropped):
        if drop is None:
            continue
        x, y, turn, light = drop
        centre = _lantern(g, (x, y), turn, f"d{k}", 0.0, ARMS[k][-1], light)
        if light > 0.05:
            g.glows.append((*centre, 0.3 * light, 9.0))
    return g


def draw(q: Pose) -> Canvas:
    f = _canvas()
    f.sink, f.squash, f.lean = q.sink, q.squash, q.lean
    f.ground = _ground(q)
    t = q.t

    # --- the far arms, behind the shaft ----------------------------------------
    for k, arm in enumerate(ARMS):
        if not arm[-1]:
            _arm(f, arm, q.arms[k], q, k)

    # --- smoke out of the break --------------------------------------------------
    top_cx, top_rx = _shaft_x(TOP_Y, q)
    for k, (dx, length, ph) in enumerate(WISPS):
        pts = []
        length *= q.smoke
        x, y = top_cx + dx, TOP_Y - 4.0
        for j in range(9):
            u = j / 8
            pts.append((x, y))
            y -= length / 8
            x += 4.0 * u * math.sin(TAU * (t + ph) + 2.6 * u) * q.smoke + 0.4 * dx / 10
        width = 6.0 * min(q.smoke, 1.6)
        f.ribbon(
            pts,
            [max(0.8, width * (1 - u) ** 0.9) for u in (j / 8 for j in range(9))],
            SHADE_DEEP,
            group=f"wisp{k}",
        )

    # --- the shaft -----------------------------------------------------------------
    def bite(y, side):
        """Where a block has fallen out of the edge, the edge steps in."""
        for at, depth, s in ((110.0, 6.0, -1), (172.0, 5.0, 1), (226.0, 7.0, -1)):
            if s == side and abs(y - at) < 7.0:
                return depth
        return 0.0

    rows = list(np.arange(TOP_Y, BASE_Y + 1, 4.0))
    right = [(_shaft_x(y, q)[0] + _shaft_x(y, q)[1] - bite(y, 1), y) for y in rows]
    left = [
        (_shaft_x(y, q)[0] - _shaft_x(y, q)[1] + bite(y, -1), y) for y in reversed(rows)
    ]
    # The broken spire, jagged and leaning right; its jags rock a little.
    rock = 1.0 * math.sin(TAU * t)
    crown = [
        (top_cx - top_rx, TOP_Y),
        (top_cx - top_rx + 5, TOP_Y - 10),
        (top_cx - 22, TOP_Y - 7),
        (top_cx - 15 + rock, TOP_Y - 24),
        (top_cx - 6, TOP_Y - 15),
        (top_cx + 2 + rock, TOP_Y - 36),
        (top_cx + 9, TOP_Y - 25),
        (top_cx + 17 + rock, TOP_Y - 44),
        (top_cx + 22, TOP_Y - 20),
        (top_cx + 30, TOP_Y - 14),
        (top_cx + top_rx - 2, TOP_Y - 5),
        (top_cx + top_rx, TOP_Y),
    ]
    # The skirt flares out into the floor where the stone has gone to shadow.
    skirt_r = [(MID + 72 + 2 * q.breath, FLOOR + 1)]
    skirt_l = [(MID - 70 - 2 * q.breath, FLOOR + 1)]
    outline = crown + right + skirt_r + skirt_l + left
    shaft = f.geometry.poly(outline, normal=(-0.15, -0.2, 1), bulge=0.7)
    f.draw(shaft, STONE, group="shaft", light_bias=-0.06)
    body = shaft.mask

    # Masonry: broken courses of blocks, the joints thinning out toward the
    # floor as the shadow takes the stone.
    for c, y in enumerate(np.arange(TOP_Y - 20, 290.0, 12.0)):
        fade = max(0.0, (y - 150.0) / 150.0)
        cx, rx = _shaft_x(y, q)
        off = 10.0 if c % 2 else 0.0
        for j, x in enumerate(np.arange(cx - rx - off - 6, cx + rx, 20.0)):
            g = (math.sin((c * 7 + j) * 78.233) * 43758.5453) % 1.0
            if g < 0.42 + fade:
                continue
            f.capsule(
                (x, y),
                (x + 20.0, y),
                0.5,
                SEAM,
                group="seam",
                lines=False,
                outline=False,
                clip=body,
            )
            f.capsule(
                (x, y),
                (x, y + 12.0),
                0.5,
                SEAM,
                group="seam",
                lines=False,
                outline=False,
                clip=body,
            )

    # The shadow the tower is full of, welling up over its foot: a mass of
    # flesh with tongues of it licking up the stone, so the tower is not
    # standing on the square but growing out of it.
    lo = []
    for j in range(25):
        u = j / 24
        y = (
            286.0
            - 8.0 * math.sin(7.0 * u + 0.6)
            - 14.0 * max(0.0, math.sin(TAU * (2.6 * u + 0.1))) ** 3
        )
        y -= 2.0 * q.breath * math.sin(math.pi * u)
        cx, rx = _shaft_x(y, q)
        lo.append((cx - rx - 2 + (2 * rx + 4) * u, y))
    well = lo + skirt_r + skirt_l
    f.polygon(well, FLESH, normal=(-0.1, -0.5, 0.9), bulge=0.4, group="well", clip=body)
    # Roots of it across the paving.
    for k, (side, reach, ph) in enumerate(ROOTS):
        creep = 4.0 * math.sin(TAU * (t + ph))
        pts = []
        for s in range(9):
            u = s / 8
            x = MID + side * (30.0 + (reach + creep - 30.0) * u)
            y = FLOOR - 10.0 * (1 - u) ** 1.5 - 1.5
            if s == 8:
                y -= 3.0 + 1.5 * math.sin(TAU * (t + ph) + 1.0)
            pts.append((x, y))
        widths = [max(0.8, 5.5 * (1 - u) ** 0.9) for u in (s / 8 for s in range(9))]
        f.ribbon(pts, widths, FLESH, group=f"root{k}")

    # Veins of it climbing higher, up the pillars either side of the belfry.
    for k, (x0, height, ph) in enumerate(
        (
            (-44.0, 120.0, 0.0),
            (-30.0, 70.0, 0.4),
            (36.0, 100.0, 0.2),
            (46.0, 150.0, 0.7),
            (22.0, 50.0, 0.55),
        )
    ):
        pts = []
        for j in range(9):
            u = j / 8
            y = 290.0 - height * u
            cx, rx = _shaft_x(y, q)
            x = (
                cx
                + x0 * rx / 50.0
                + 3.0 * math.sin(5.0 * u + k)
                + 1.2 * u * math.sin(TAU * (t + ph))
            )
            pts.append((x, y))
        f.ribbon(
            pts,
            [max(0.8, 3.2 * (1 - u) ** 0.7) for u in (j / 8 for j in range(9))],
            FLESH,
            group=f"vein{k}",
            clip=body,
        )

    # --- the belfry ---------------------------------------------------------------
    bx, _ = _shaft_x(SPRING_Y, q)
    arch = [(bx - ARCH_RX, SILL_Y), (bx - ARCH_RX, SPRING_Y)]
    for j in range(1, 8):
        u = j / 8
        arch.append(
            (bx - ARCH_RX * (1 - u) ** 0.9, SPRING_Y - (SPRING_Y - APEX_Y) * u**0.6)
        )
    arch.append((bx, APEX_Y))
    arch += [(2 * bx - x, y) for x, y in reversed(arch[:-1])]
    # A deep reveal of stone round the opening, then the dark inside it.
    rim_pts = [
        (bx + (x - bx) * 1.18, APEX_Y + (y - APEX_Y) * 1.05 - 4) for x, y in arch
    ]
    f.polygon(rim_pts, SHADE_DEEP, normal=(0.3, -0.2, 0.9), group="reveal", clip=body)
    hole = f.geometry.poly(arch)
    f.draw(hole, VOID, group="belfry")
    # The sill, a heavy lintel of stone across the bottom of the opening.
    f.capsule(
        (bx - ARCH_RX - 6, SILL_Y + 2),
        (bx + ARCH_RX + 6, SILL_Y + 2),
        3.2,
        STONE,
        group="sill",
        flat=0.6,
    )

    # --- the heart, hung where the bell was ---------------------------------------
    top = (bx, APEX_Y + 4)
    ca, sa = math.cos(q.swing), math.sin(q.swing)
    hc = (top[0] - sa * HANG, top[1] + ca * HANG)
    neck = (top[0] - sa * (HANG - 14), top[1] + ca * (HANG - 14))
    lit = q.light > 0.2
    # Its vessels: three twisted cords from the apex, the outer ones looser.
    for k, spread in enumerate((-5.0, 0.0, 5.0)):
        pts = []
        for s in range(7):
            u = s / 6
            px = top[0] + (neck[0] + spread * 0.8 - top[0]) * u
            py = top[1] + (neck[1] - top[1]) * u
            px += (
                (1.5 + abs(spread) * 0.25)
                * math.sin(math.pi * u)
                * (1 if k != 1 else -0.5)
            )
            pts.append((px, py))
        f.ribbon(
            pts,
            [2.4 - 0.6 * (k == 1)] * 7,
            BLOOD if lit else CLOT,
            group=f"vessel{k}",
        )
    beat = min(q.beat, 1.5)
    grow = 1.0 + 0.14 * beat
    rx, ry = HEART_RX * grow, HEART_RY * (1.0 + 0.09 * beat)

    def on_heart(dx, dy):
        return (hc[0] + dx * ca - dy * sa, hc[1] + dx * sa + dy * ca)

    lobes = []
    for j in range(28):
        a = TAU * j / 28
        # A bluntly pointed organ: full at the shoulders, narrowing to a
        # tip low and to the left, the way a heart hangs.
        r = 1.0 + 0.18 * math.sin(a) ** 3
        x = math.cos(a) * rx * r
        y = math.sin(a) * ry
        if y > 0:
            x *= 1.0 - 0.5 * (y / ry) ** 1.6
            x -= 2.0 * (y / ry) ** 2
        lobes.append(on_heart(x, y))
    heart = f.geometry.poly(lobes, normal=(-0.2, -0.3, 1), bulge=0.9)
    f.draw(heart, BLOOD if lit else CLOT, group="heart")
    # Its veins burn: dim always, hot on the beat.
    if q.light > 0.1:
        vein = EYE if beat > 0.35 and q.light > 0.5 else EYE_DIM
        for path in (
            ((-3, -12), (-4, -4), (-7, 3), (-6, 9)),
            ((3, -12), (4, -3), (2, 4), (-1, 11)),
            ((4, -3), (8, 1), (9, 6)),
        ):
            f.ribbon(
                [on_heart(x, y) for x, y in path],
                [0.6] * len(path),
                vein,
                group="vein",
                clip=heart.mask,
            )
    if q.light > 0.3:
        core = EYE_HOT if beat > 0.5 or q.blaze > 0.6 else EYE
        f.ellipse(
            on_heart(1, -1),
            (
                (3.5 + 2.5 * beat) * min(1.0, q.light + 0.2),
                (4.0 + 2.5 * beat) * min(1.0, q.light + 0.2),
            ),
            core,
            group="core",
            clip=heart.mask,
        )
    f.glows.append(
        (*hc, (0.55 + 0.6 * beat + 0.3 * q.blaze) * q.light, 22.0 + 6.0 * beat)
    )

    # --- the ribs, curling in from both sides and stopping short ------------------
    for side in (-1, 1):
        for j in range(4):
            y0 = SPRING_Y - 6 + j * 19.0
            reach = 17.0 - 1.5 * j
            pts = []
            for s in range(6):
                u = s / 5
                x = bx + side * (ARCH_RX + 3 - reach * math.sin(u * math.pi / 2))
                y = y0 + 10.0 * u**1.6 + 0.6 * q.breath * u
                pts.append((x, y))
            f.ribbon(
                pts,
                [max(1.0, 3.2 * (1 - 0.65 * u)) for u in (s / 5 for s in range(6))],
                BONE,
                group=f"rib{side}_{j}",
            )

    # --- the toll: a ring of light going out of the belfry -----------------------
    if 0.0 <= q.toll <= 1.0:
        p = q.toll
        r = 18.0 + 130.0 * (1 - (1 - p) ** 2)
        thick = 4.0 - 2.5 * p
        ring = f.geometry.ellipse(hc, r + thick, (r + thick) * 0.92).mask
        ring &= ~f.geometry.ellipse(hc, r - thick, (r - thick) * 0.92).mask
        # It thins out as it goes, in a dither.
        ring &= f.geometry.bayer > p * 0.8 - 0.1
        mat = EYE_HOT if p < 0.25 else EYE if p < 0.6 else EYE_DIM
        f.draw(f.geometry._flat(ring), mat, group="toll")
        inner = f.geometry.ellipse(hc, r * 0.6, r * 0.55).mask
        inner &= ~f.geometry.ellipse(hc, r * 0.6 - 1.0, r * 0.55 - 1.0).mask
        inner &= f.geometry.bayer > 0.3 + p * 0.7
        f.draw(f.geometry._flat(inner), EYE_DIM, group="toll")

    # --- the door, which is a mouth ---------------------------------------------------
    dx0, _ = _shaft_x(DOOR_Y, q)
    door = [(dx0 - DOOR_RX, FLOOR + 1), (dx0 - DOOR_RX, DOOR_Y + 8)]
    for j in range(1, 8):
        a = math.pi * j / 8
        door.append((dx0 - DOOR_RX * math.cos(a), DOOR_Y + 8 - 12 * math.sin(a)))
    door += [(dx0 + DOOR_RX, DOOR_Y + 8), (dx0 + DOOR_RX, FLOOR + 1)]
    f.polygon(door, VOID, group="door")
    gape = 1.0 + 0.6 * q.breath
    for j in range(7):
        x = dx0 - DOOR_RX + 3 + j * (2 * DOOR_RX - 6) / 6
        arc = 12 * math.sin(math.pi * (x - dx0 + DOOR_RX) / (2 * DOOR_RX))
        y = DOOR_Y + 8 - arc + 1
        long = 7.0 if j in (1, 5) else 4.5
        f.polygon(
            [(x - 1.8, y - 1), (x + 1.8, y - 1), (x, y + long + gape)],
            BONE,
            group=f"tooth{j}",
        )
    f.glows.append((dx0, FLOOR - 12, 0.12 * q.light, 10.0))

    # --- the clock, whose hours are eyes ------------------------------------------
    cx, _ = _shaft_x(CLOCK_Y, q)
    centre = (cx, CLOCK_Y)
    f.ellipse(centre, (CLOCK_R + 3, CLOCK_R + 3), SHADE_DEEP, group="bezel", clip=body)
    f.ellipse(centre, (CLOCK_R + 1, CLOCK_R + 1), DIAL, group="dial", clip=body)
    # A crack across the dial where two of its hours fell out.
    f.ribbon(
        [
            (cx + 6, CLOCK_Y + 5),
            (cx + 12, CLOCK_Y + 9),
            (cx + 15, CLOCK_Y + 17),
            (cx + 20, CLOCK_Y + 20),
        ],
        [1.0, 1.4, 1.2, 0.8],
        VOID,
        group="dial_crack",
        lines=False,
    )
    f.ribbon(
        [(cx - 4, CLOCK_Y - 6), (cx - 11, CLOCK_Y - 14), (cx - 13, CLOCK_Y - 22)],
        [0.8, 1.2, 0.8],
        VOID,
        group="dial_crack",
        lines=False,
    )
    for k, h in enumerate(HOURS):
        a = TAU * h / 12
        x, y = cx + 15.5 * math.sin(a), CLOCK_Y - 15.5 * math.cos(a)
        open_ = q.eyes[k]
        if open_ < 0.2:
            f.capsule(
                (x - 2.6, y),
                (x + 2.6, y),
                0.6,
                VOID,
                group=f"lid{k}",
                lines=False,
                outline=False,
            )
            continue
        lid = 0.6 + 1.6 * min(open_, 1.0)
        socket = f.geometry.ellipse((x, y), 3.4, lid)
        f.draw(socket, VOID, group=f"eye{k}", outline=False)
        f.ellipse((x, y), (3.0, lid * 0.85), EYE_DIM, group=f"eye{k}", clip=socket.mask)
        px = x + q.look * 0.9 + 0.5
        f.ellipse(
            (px, y),
            (1.3, lid * 0.85),
            EYE_HOT if open_ > 1.15 else EYE,
            group=f"eye{k}",
            clip=socket.mask,
        )
        f.glows.append((x, y, 0.22 * open_, 5.0))
    # Its hands are two long finger bones, jointed at a knuckle in the middle.
    for turn, length, width in ((q.hand, 17.0, 1.3), (0.33, 11.0, 1.7)):
        a = TAU * turn
        tip = (cx + length * math.sin(a), CLOCK_Y - length * math.cos(a))
        f.capsule(centre, tip, width, BONE, end_radius=0.6, group=f"hand{length}")
    f.ellipse(centre, (2.6, 2.6), BONE, group="knuckle")

    # --- the swept lantern's smear, under the arm that throws it --------------------
    if q.trail:
        pts = [_lamp_centre(q, SWEEPER), *q.trail]
        widths = [max(1.0, 7.0 * (1 - j / len(pts))) for j in range(len(pts))]
        f.ribbon(pts, widths, SHADE_DEEP_THIN, group="smear", lines=False)
        _dots(
            f,
            [((a[0] + b[0]) / 2, (a[1] + b[1]) / 2) for a, b in zip(pts, pts[1:])]
            + list(pts[1:]),
            EMBER,
            group="smear_ember",
            lines=False,
        )

    # --- the near arms ---------------------------------------------------------------
    for k, arm in enumerate(ARMS):
        if arm[-1]:
            _arm(f, arm, q.arms[k], q, k)

    # --- embers lifting off the lanterns -------------------------------------------
    for k, arm in enumerate(ARMS):
        if q.dropped[k] is not None or q.light < 0.4:
            continue
        _, _, hand, _ = _arm_points(arm, q.arms[k], q)
        for e in range(2):
            u = (t * 2 + 0.5 * e + 0.31 * k) % 1.0
            if u > 0.85:
                continue
            ex = hand[0] + 3 * math.sin(TAU * u + k) + (e - 0.5) * 4
            ey = hand[1] + 6 - 46 * u
            _dots(f, [(round(ex), round(ey))], EMBER, group="ember", lines=False)

    # --- embers bursting out of every light ------------------------------------------
    if 0.0 <= q.burst <= 1.0:
        p = q.burst
        sources = [hc] + [
            _arm_points(arm, q.arms[k], q)[2] for k, arm in enumerate(ARMS)
        ]
        for k, (sx, sy) in enumerate(sources):
            count = 18 if k == 0 else 9
            reach = (70.0 if k == 0 else 34.0) * (1 - (1 - p) ** 2.2)
            for j in range(count):
                r = (math.sin((k * 31 + j) * 12.9898) * 43758.5453) % 1.0
                a = TAU * (j + 0.5 * r) / count
                d = reach * (0.6 + 0.5 * r)
                x = sx + d * math.cos(a)
                y = sy + 10.0 + d * math.sin(a) * 0.8 - 26.0 * p * p
                if r > 1.0 - p:
                    continue
                mat = EYE_HOT if p < 0.3 else EYE if p < 0.6 else EMBER
                pts = [(x, y), (x + 1, y)]
                if p < 0.5:
                    pts += [(x, y + 1), (x + 1, y + 1)]
                _dots(f, pts, mat, group="burst", lines=False)
    return f


def clip_frames(clip: str):
    n = CLIPS[clip][0]
    return [as_pixels(draw(pose_at(clip, i)).render()) for i in range(n)]


ASSETS = Path(__file__).resolve().parents[2] / "src/assets"


def export(output=ASSETS / "enemies" / TYPE_ID):
    """One sheet per clip, every clip the same height (the floor on the
    bottom row) and the anchor on the middle column of every frame, a clip's
    frames as wide as its farthest reach from the anchor either way."""
    from PIL import Image

    output = Path(output)
    output.mkdir(parents=True, exist_ok=True)
    shots = {clip: [img for img, _ in clip_frames(clip)] for clip in CLIPS}
    ink = np.zeros((HEIGHT, WIDTH), dtype=bool)
    for frames in shots.values():
        for img in frames:
            ink |= img[..., 3] > 0
    top = int(np.nonzero(ink.any(axis=1))[0].min())
    height = HEIGHT - top
    mid = round(ANCHOR) + OX
    lines = []
    widths = {}
    for clip, frames in shots.items():
        cols = np.zeros(WIDTH, dtype=bool)
        for img in frames:
            cols |= (img[..., 3] > 0).any(axis=0)
        used = np.nonzero(cols)[0]
        half = max(mid - int(used.min()), int(used.max()) + 1 - mid) + 2
        pad = max(0, half - min(mid, WIDTH - mid))
        cut = (slice(top, HEIGHT), slice(pad + mid - half, pad + mid + half))
        width = 2 * half
        if width * len(frames) > 16384:
            raise ValueError(
                f"{clip}: {len(frames)} frames of {width} px overflow a row"
            )
        sheet = np.zeros((height, width * len(frames), 4), dtype=np.uint8)
        for k, img in enumerate(frames):
            sheet[:, k * width : (k + 1) * width] = np.pad(
                img, ((0, 0), (pad, pad), (0, 0))
            )[cut]
        Image.fromarray(sheet).save(output / f"{clip}.png")
        n, fps, loops = CLIPS[clip]
        widths[clip] = width
        strike = STRIKE_FRAMES.get(clip)
        lines.append(
            f"  {clip}: frame {width}x{height}, {n} frames, {fps:.0f} fps"
            + (", loops" if loops else "")
            + (f", strike frame {strike}" if strike is not None else "")
        )
    q = pose_at("idle", 0)
    left = mid - widths["idle"] // 2
    cx, _ = _shaft_x(CLOCK_Y, q)
    size = round(2 * (CLOCK_R + 3))
    head_x = round(cx - size / 2) + OX - left
    head_y = round(CLOCK_Y - size / 2) + OY - top
    bx, _ = _shaft_x(SPRING_Y, q)
    heart_y = APEX_Y + 4 + math.cos(q.swing) * HANG
    # The sweep's reach, read off its strike frame: the far edge of the
    # lantern, and how high off the floor the lowest of that edge is.
    tip = shots["sweep"][STRIKE_FRAMES["sweep"]][..., 3] > 0
    far = int(np.nonzero(tip.any(axis=0))[0].max()) + 1
    low = int(np.nonzero(tip[:, far - 12 : far].any(axis=1))[0].max()) + 1
    print(f"--- {TYPE_ID} ({TITLE}, {HEIGHT_H} H) -> {output} ---")
    print(
        f"sheets ({height} px tall, feet on the bottom row, {PX_PER_H:.0f} px to the H):"
    )
    print("\n".join(lines))
    print("anchor: column frame_width / 2 of every frame (the tower's middle)")
    print(
        f"head_px: {{ x: {head_x}, y: {head_y}, size: {size} }}  (the clock face, idle frames)"
    )
    print(
        f"heart (weak point) centre: {FLOOR + 1 - heart_y:.0f} px "
        f"({(FLOOR + 1 - heart_y) / PX_PER_H:.2f} H) above the feet, "
        f"{bx - ANCHOR:+.0f} px from the anchor; about 26 x 30 px"
    )
    print(
        f"tower body: {2 * BASE_RX:.0f} px ({2 * BASE_RX / PX_PER_H:.2f} H) wide at "
        f"its foot, {2 * TOP_RX:.0f} px ({2 * TOP_RX / PX_PER_H:.2f} H) at the clock"
    )
    print(
        f"sweep: the lantern reaches {(far - mid) / PX_PER_H:.2f} H ahead of the "
        f"anchor on its strike frame, its bottom {(HEIGHT - low) / PX_PER_H:.2f} H "
        "off the floor"
    )
    print(f"sprite scale (48 world px to the H): {48.0 / PX_PER_H:.7f}")
