"""B — The Scarab.

The Dunes' swarm: a slot comes in as several of these at once, so one body
is small, cheap to read and hard. A dung beetle burnt to bronze, carrying a
bead of desert glass set into the crown of its wing-cases like the sun it
used to roll.

- the shell is the silhouette: a high dome with a straight lower margin,
  half an egg on its side, low over short stout legs. A thin gap of light
  under the belly, crossed by legs, says "insect"; a long gap says spider.
  The far legs sink into shadow so the near three read;
- the front is heavier than the rear: a broad shield, a shovel head, the
  horn and the eye all point the way it comes;
- the glass is one bead on the back and the tip of the horn, and the eye.
  Several scarabs together read as a scatter of light blue points over a
  row of dark domes, which is the swarm's look;
- nothing round about it is soft: the shell is glossy chitin with grooves
  run along it, the front legs are toothed for digging and the head is raked.

Its idle is an insect's: still for most of the loop, then a leg resets, an
antenna flicks, the head's rake works once and the wing-cases shiver.
"""

from __future__ import annotations

import math
from dataclasses import dataclass

import numpy as np

from art.joints import limb
from art.motion import ease_wave, pulse, smooth, wave
from tinyworld import Canvas, Material, Style

from .palette import (
    BODY,
    BODY_DEEP,
    BODY_THIN,
    GLASS,
    OUTLINE,
    RIM,
    RIM_STRENGTH,
    eye,
    glass,
)
from .space import space

TITLE = "The Scarab"
HEIGHT_H = 0.5
CELL = 96
FLOOR = CELL - 1

CLIPS = {
    "idle": (36, 22.0, True),
    "walk": (12, 24.0, True),
    "attack": (14, 24.0, False),
    "jump": (6, 24.0, False),
    "fall": (6, 24.0, False),
    "hurt": (6, 24.0, False),
    "dead": (22, 24.0, False),
    "turn_in": (8, 24.0, False),
    "turn_out": (8, 24.0, False),
    "curl": (8, 24.0, False),
    "roll": (8, 24.0, True),
    "uncurl": (6, 24.0, False),
}
# The frame the bite lands on: the hop comes down and the jaw snaps shut on
# it, so everything before it is the crouch and the flight.
STRIKE_FRAMES = {"attack": 8}
# The frame of `curl` it sets off rolling on: shut into a ball.
CURL_FRAMES = 7

# The wing-cases: the body's ramp with a hard, warm sheen, so the dome reads
# as lacquered chitin and not as a lump of the same stuff as the legs.
CARAPACE = Material(
    ["#120A06", "#24140C", "#3A2414", "#56361C", "#74502A"],
    line="#120A06",
    ambient=0.0,
    dither=0.0,
    gloss=0.12,
    spec="#B8854A",
)
# The grooves cut along the wing-cases.
GROOVE = Material(["#120A06"], rim=False, ambient=1.0, dither=0)
# The hind wing, folded under the cases: smoked membrane.
WING = Material(["#1A1210", "#2E2420", "#4A3A30"], ambient=0.2, dither=0, rim=False)
STRIA_LIT = Material(["#74502A"], rim=False, ambient=1.0, dither=0)
# The lip of the wing-cases: a lit ridge along their lower edge.
RIDGE = Material(["#3A2414", "#56361C", "#74502A"], rim=False, ambient=0.5, dither=0)
# Spent glass: the dead scarab's bead, horn and eye, with no light left in.
SPENT = Material(
    [GLASS["sky"][0], GLASS["sky"][0], GLASS["sky"][1]], ambient=0.4, dither=0
)
SPENT_EYE = Material([GLASS["sky"][0]], rim=False, ambient=1.0, dither=0)
# The far legs sink into the shadow under the body, so the near three read.
LEG_FAR = Material(["#0C0704", "#180E08", "#24140C"], ambient=0.2, dither=0, rim=False)


@dataclass
class Pose:
    """Where the Scarab is, in the terms the drawing uses."""

    bob: float = 0.0  # the body up off its legs, in pixels
    tilt: float = 0.0  # the body's nose down (+) or up (-), in radians
    shiver: float = 0.0  # the wing-cases lifted off the back, 0 to 1
    glow: float = 0.45  # the bead, the horn and the eye, 0 to 1
    antenna: float = 0.0  # the feelers flicked up, 0 to 1
    jaw: float = 0.0  # the head's rake opened, 0 to 1
    # each leg's foot off the floor, in pixels: front, middle, hind
    lift: tuple[float, float, float] = (0.0, 0.0, 0.0)
    far_lift: tuple[float, float, float] = (0.0, 0.0, 0.0)
    # each leg's foot moved forward along the floor, in pixels
    reach: tuple[float, float, float] = (0.0, 0.0, 0.0)
    far_reach: tuple[float, float, float] = (0.0, 0.0, 0.0)
    tuck: float = 0.0  # every foot drawn up under its hip, 0 to 1
    air: float = 0.0  # the whole beetle off the floor, in pixels
    dx: float = 0.0  # the whole beetle moved forward, in pixels
    roll: float = 0.0  # the whole beetle turned over backward, in radians
    # shut into a ball, the legs and the head tucked under the cases: the
    # roll. `spin` is how far the ball has turned, forward, in radians.
    ball: bool = False
    spin: float = 0.0


def _gait(t: float, phase: float, stride: float, lift: float):
    """One leg of the tripod gait at `t` through its step: it swings
    forward off the floor for the first half and pushes back along it for
    the second. Returns (lift, reach)."""
    u = (t + phase) % 1.0
    if u < 0.5:
        k = u / 0.5
        return lift * math.sin(math.pi * k), stride * (2 * smooth(k) - 1)
    return 0.0, stride * (1 - 2 * (u - 0.5) / 0.5)


def _feet(legs):
    """The lifts and the reaches of three legs, each a (lift, reach)."""
    (l0, r0), (l1, r1), (l2, r2) = legs
    return (l0, l1, l2), (r0, r1, r2)


def pose_at(clip: str, i: int) -> Pose:
    n, _, loops = CLIPS[clip]
    t = i / n if loops else i / max(1, n - 1)
    if clip != "idle":
        return _moves(clip, i, n, t)
    # Idle. One slow breath under everything; the rest are short events at
    # their own places in the loop, so it is still most of the time and
    # busy in bursts, the way an insect is.
    flick = smooth(pulse(t, 0.12, 0.07)) + 0.8 * smooth(pulse(t, 0.24, 0.06))
    # The wing-cases shiver: a fast flutter under an envelope. The flutter
    # turns a whole number of times per loop, so the loop closes.
    env = smooth(pulse(t, 0.62, 0.12))
    shiver = env * (0.55 + 0.45 * wave(t, 9))
    # The middle near leg lifts and sets back down a pixel forward of where
    # it was, then slides back over the rest of the loop: a reset, not a step.
    mid = smooth(pulse(t, 0.4, 0.07))
    hind = smooth(pulse(t, 0.86, 0.06))
    return Pose(
        bob=0.6 * ease_wave(t, 1) - 0.5 * env,
        tilt=0.025 * ease_wave(t, 1, 0.2) + 0.03 * smooth(pulse(t, 0.4, 0.1)),
        shiver=shiver,
        glow=0.4
        + 0.25 * smooth(pulse(t, 0.3, 0.3))
        + 0.4 * smooth(pulse(t, 0.66, 0.14)),
        antenna=flick,
        jaw=smooth(pulse(t, 0.8, 0.08)),
        lift=(0.8 * smooth(pulse(t, 0.08, 0.05)), 3.0 * mid, 0.0),
        far_lift=(0.0, 0.0, 2.0 * hind),
        reach=(0.0, 1.5 * mid, -1.0 * hind),
    )


def _moves(clip: str, i: int, n: int, t: float) -> Pose:
    if clip == "walk":
        # A scuttle on two tripods: the near front and hind legs step with
        # the far middle one, then the other three. Two strides a loop, each
        # leg sampled half a frame into its step so a swinging foot is
        # always seen off the floor. The shell rides level over it all; only
        # its nose dips a hair as each tripod takes the weight.
        u = t * 2 + 1 / n
        a = [_gait(u, 0.0, 3.0, 4.0), _gait(u, 0.5, 3.0, 4.0)]
        lift, reach = _feet((a[0], a[1], a[0]))
        far_lift, far_reach = _feet((a[1], a[0], a[1]))
        return Pose(
            tilt=0.015 * wave(t, 4),
            glow=0.5 + 0.1 * wave(t, 2),
            antenna=0.35 + 0.25 * wave(t, 4, 0.25),
            lift=lift,
            reach=reach,
            far_lift=far_lift,
            far_reach=far_reach,
        )
    strike = STRIKE_FRAMES["attack"]
    if clip == "attack":
        # Three beats: it sinks onto its legs with the nose down and the
        # bead filling; it springs, nose up, legs tucked, the head's rake
        # opening wide; it comes down nose first and the jaw snaps shut ON
        # the strike frame. Then it scuttles back to where it stood.
        if i <= 3:
            k = smooth(i / 3)
            return Pose(
                bob=-1.6 * k,
                tilt=0.07 * k,
                glow=0.45 + 0.35 * k,
                antenna=0.7 * k,
                jaw=0.4 * k,
                reach=(-1.0 * k, 0.0, 1.0 * k),
            )
        if i < strike:
            h = (i - 3) / (strike - 3)
            arc = math.sin(math.pi * h)
            return Pose(
                air=10.0 * arc,
                dx=9.0 * smooth(h),
                tilt=0.07 + 0.09 * h - 0.24 * arc,
                tuck=0.75 * arc,
                shiver=0.45 * arc,
                glow=0.85,
                antenna=1.0,
                jaw=2.4 * smooth(min(1.0, h * 1.8)),
                reach=(3.0 * arc, 0.0, -2.0 * arc),
            )
        if i == strike:
            return Pose(
                bob=-1.0,
                dx=9.0,
                tilt=0.17,
                glow=1.0,
                antenna=0.6,
                reach=(2.0, 0.0, -1.0),
            )
        r = smooth((i - strike) / (n - 1 - strike))
        u = (i - strike) / (n - 1 - strike)
        a = [_gait(u, 0.0, -1.5 * (1 - r), 2.0), _gait(u, 0.5, -1.5 * (1 - r), 2.0)]
        lift, _ = _feet((a[0], a[1], a[0]))
        far_lift, _ = _feet((a[1], a[0], a[1]))
        return Pose(
            bob=-1.0 * (1 - r),
            dx=9.0 * (1 - r),
            tilt=0.17 * (1 - r),
            glow=1.0 - 0.55 * r,
            antenna=0.6 * (1 - r),
            lift=lift,
            far_lift=far_lift,
        )
    if clip == "jump":
        # Off the floor nose first, the legs folding up under the shell and
        # the wing-cases cracked open along their hinge.
        k = smooth(t)
        return Pose(
            tilt=-0.2 * k,
            tuck=0.8 * k,
            shiver=0.45 * k,
            glow=0.45 + 0.15 * k,
            antenna=0.8 * k,
            jaw=0.5 * k,
        )
    if clip == "fall":
        # Coming down: the legs unfold and splay wide to catch the floor,
        # the nose dropping toward where it will land.
        k = smooth(t)
        return Pose(
            tilt=-0.2 + 0.28 * k,
            tuck=0.8 * (1 - k),
            shiver=0.45 - 0.2 * k,
            glow=0.6 - 0.1 * k,
            antenna=0.8 - 0.4 * k,
            jaw=0.5 * (1 - k),
            lift=(3.0 * k, 2.0 * k, 3.0 * k),
            reach=(4.0 * k, 1.0 * k, -4.0 * k),
            far_lift=(3.0 * k, 2.0 * k, 3.0 * k),
            far_reach=(3.0 * k, 0.0, -3.0 * k),
        )
    if clip in ("turn_in", "turn_out"):
        # Onto a new face, the game pivoting the whole body on its feet: it
        # keeps scuttling through it. Into a corner the front pair reach up
        # and hook onto the face rising ahead, the nose lifting after them;
        # round an edge they reach on out over it, feeling for the face
        # beyond, while the hind pair push and the nose dips.
        k = math.sin(math.pi * t)
        u = t * 2 + 1 / n
        a = [_gait(u, 0.0, 2.0, 3.0), _gait(u, 0.5, 2.0, 3.0)]
        lift, reach = map(list, _feet((a[0], a[1], a[0])))
        far_lift, far_reach = map(list, _feet((a[1], a[0], a[1])))
        if clip == "turn_in":
            lift[0] += 6.0 * k
            reach[0] += 4.0 * k
            far_lift[0] += 4.5 * k
            far_reach[0] += 3.0 * k
            tilt, bob = -0.14 * k, 0.4 * k
        else:
            lift[0] = lift[0] * (1 - k)
            reach[0] += 5.0 * k
            far_reach[0] += 4.0 * k
            reach[2] -= 2.5 * k
            far_reach[2] -= 2.0 * k
            tilt, bob = 0.12 * k, -0.7 * k
        return Pose(
            bob=bob,
            tilt=tilt,
            glow=0.5 + 0.12 * k,
            antenna=0.35 + 0.5 * k,
            lift=(lift[0], lift[1], lift[2]),
            reach=(reach[0], reach[1], reach[2]),
            far_lift=(far_lift[0], far_lift[1], far_lift[2]),
            far_reach=(far_reach[0], far_reach[1], far_reach[2]),
        )
    if clip in ("curl", "uncurl"):
        # It sinks, ducks its head under the shield and draws every leg in,
        # the bead filling, then shuts into a ball: the warning, then the
        # roll. Uncurling is the same played back, from the ball.
        k = i if clip == "curl" else CURL_FRAMES - 1 - i
        if k >= CURL_FRAMES - 1:
            return Pose(ball=True, glow=1.0)
        c = smooth(k / (CURL_FRAMES - 2))
        return Pose(
            bob=-1.5 * c,
            tilt=0.3 * c,
            tuck=c,
            glow=0.45 + 0.5 * c,
            antenna=0.8 * (1 - c),
            shiver=0.3 * pulse(k / (CURL_FRAMES - 2), 0.5, 0.3),
        )
    if clip == "roll":
        return Pose(ball=True, glow=0.9 + 0.1 * wave(t, 2), spin=2 * math.pi * t)
    if clip == "hurt":
        # Knocked back and up on its tail, the legs thrashing, the bead
        # flaring; it settles back into the idle over the clip.
        e = (1 - t) ** 1.4

        def kick(ph):
            return 3.0 * e * (0.5 + 0.5 * wave(t, 2.5, ph))

        return Pose(
            dx=-6.0 * e,
            air=2.5 * e,
            tilt=-0.32 * e,
            shiver=0.6 * e,
            glow=0.45 + 0.5 * e,
            antenna=e,
            jaw=1.2 * e,
            lift=(kick(0.0), kick(0.33), kick(0.66)),
            far_lift=(kick(0.5), kick(0.83), kick(0.16)),
            reach=(2.0 * e * wave(t, 2.5), 0.0, -2.0 * e * wave(t, 2.5, 0.5)),
        )
    # Dead: thrown up and back, it turns over its tail in the air and comes
    # down on its dome with a rock; the legs thrash, slow and curl in over
    # the belly, and the light goes out of the glass.
    roll_k = smooth(min(1.0, max(0.0, (t - 0.05) / 0.4)))
    arc = math.sin(math.pi * min(1.0, t / 0.45))
    land = max(0.0, (t - 0.45) / 0.55)
    rock = 0.12 * math.sin(math.pi * 3 * min(1.0, land * 1.5)) * (1 - land)
    still = smooth(land)
    flail = (1 - still) * (0.4 + 0.6 * (1 - roll_k * 0.3))

    def kick(ph):
        return 3.0 * flail * (0.5 + 0.5 * wave(t, 4, ph))

    return Pose(
        roll=-ROLL * roll_k + rock,
        dx=-5.0 * smooth(min(1.0, t / 0.45)),
        air=12.0 * arc + REST_AIR * roll_k - 8.0 * abs(rock),
        tilt=-0.2 * (1 - roll_k),
        shiver=0.4 * (1 - still),
        glow=max(0.0, 0.9 - 0.95 * smooth(min(1.0, t / 0.85))),
        antenna=1.0 - still,
        jaw=1.5 * (1 - still),
        tuck=0.9 * still,
        lift=(kick(0.0), kick(0.33), kick(0.66)),
        far_lift=(kick(0.5), kick(0.83), kick(0.16)),
    )


# How far the dead scarab turns over, and how high that leaves its middle
# so the dome rests on the floor.
ROLL = math.pi - 0.12
REST_AIR = 5.0


def _turn(x, y, ox, oy, a):
    """(x, y) turned by `a` about (ox, oy)."""
    cs, sn = math.cos(a), math.sin(a)
    dx, dy = x - ox, y - oy
    return (ox + dx * cs - dy * sn, oy + dx * sn + dy * cs)


def _leg(f, hip, knee, foot, r, mat, group, teeth=0):
    """A beetle leg: a short thigh out to the knee, a flat shin down to the
    foot that widens toward its end, a hooked claw on the floor. `teeth`
    rake the shin's front edge, as a digging leg's are."""
    f.capsule(hip, knee, r, mat, end_radius=r * 0.9, group=group)
    f.capsule(knee, foot, r * 0.8, mat, end_radius=r * 1.1, group=group)
    fx, fy = foot
    side = 1 if foot[0] >= knee[0] else -1
    f.polygon(
        [(fx - side, fy - 1.0), (fx + 2.4 * side, fy + 0.5), (fx - side, fy + 0.5)],
        mat,
        group=group,
    )
    dx, dy = foot[0] - knee[0], foot[1] - knee[1]
    length = math.hypot(dx, dy)
    ux, uy = dx / length, dy / length
    nx, ny = abs(uy), -ux * side  # the shin's forward edge
    for k in range(teeth):
        s = 0.45 + 0.3 * k
        bx, by = knee[0] + dx * s, knee[1] + dy * s
        f.polygon(
            [
                (bx - ux * 1.0, by - uy * 1.0),
                (bx + nx * 2.6 + ux * 0.6, by + ny * 2.6 + uy * 0.6),
                (bx + ux * 1.2, by + uy * 1.2),
            ],
            mat,
            group=group,
        )


def _ball(f: Canvas, q: Pose) -> Canvas:
    """The beetle shut into a ball and rolling: the wing-cases closed round
    it, grooved, with the bead and the horn's glass carried round as it
    turns. The light stays where it is; only what is on the ball moves."""
    r = 11.0
    cx, cy = 44.0, FLOOR + 0.5 - r
    ball = f.ellipse((cx, cy), (r, r), CARAPACE, group="shell")
    # Grooves round the ball, as the striae run the cases, turning with it.
    for k in range(3):
        a0 = q.spin + k * 2 * math.pi / 3
        pts = [
            (
                cx + (r - 2.5) * math.cos(a0 + 0.9 * j / 7),
                cy + (r - 2.5) * math.sin(a0 + 0.9 * j / 7),
            )
            for j in range(8)
        ]
        f.ribbon(
            pts,
            [1.0] * len(pts),
            GROOVE,
            group=f"groove_{k}",
            clip=ball.mask,
            lines=False,
            outline=False,
        )
    # The margin of the cases, a lit lip across the ball.
    a = q.spin + math.pi * 0.35
    lip = [
        (cx + r * 0.95 * math.cos(a + d), cy + r * 0.95 * math.sin(a + d))
        for d in (-0.5, -0.2, 0.2, 0.5)
    ]
    f.ribbon(lip, [1.4, 1.8, 1.8, 1.4], RIDGE, group="lip", clip=ball.mask)
    # The bead and the horn's glass, on opposite sides of the ball: one of
    # them is always in sight, so a rolling scarab still carries its light.
    for k, (off, size) in enumerate(((-math.pi / 2, 3.0), (math.pi / 2, 1.8))):
        a = q.spin + off
        px, py = cx + (r - 3.2) * math.cos(a), cy + (r - 3.2) * math.sin(a)
        f.ellipse((px, py), (size + 1.2, size + 1.0), BODY, group=f"bezel_{k}")
        f.ellipse((px, py), (size, size), glass(q.glow), group=f"bead_{k}")
    return f


def draw(q: Pose) -> Canvas:
    f = Canvas(
        size=space.size,
        style=Style(rim=RIM, rim_strength=RIM_STRENGTH, outline=OUTLINE),
    )
    if q.ball:
        return _ball(f, q)
    # The body pivots about its middle on the legs: everything on the body
    # goes through `at`; the feet stay where they stand.
    ox, oy = 44.0, 86.0

    # The body rises and settles by whole pixels, so its edges hold still
    # between steps instead of shimmering.
    bob = round(q.bob)

    # The whole beetle (feet too) turns over about its middle and moves as
    # one: the hop, the knock-back and the death roll.
    def world(x, y):
        x, y = _turn(x, y, 44.0, 82.0, q.roll)
        return (x + q.dx, y - q.air)

    def at(x, y):
        return world(*_turn(x, y - bob, ox, oy - bob, q.tilt))

    def foot_at(hip, x, y):
        """A foot on the floor, or drawn up under its hip as it tucks."""
        fx, fy = world(x, y)
        tx, ty = at(hip[0] + 0.3 * (x - hip[0]), hip[1] + 3.0)
        k = q.tuck
        return (fx + (tx - fx) * k, fy + (ty - fy) * k)

    def knee_at(hip, x, y):
        """A knee, folding up beside its hip as the leg tucks."""
        k = q.tuck
        return at(x + (hip[0] - x) * 0.3 * k, y - 2.5 * k)

    turn = q.tilt + q.roll
    floor = FLOOR - 0.5

    # --- the far legs: short, in shadow, half hidden by the belly ------------
    for (hip, knee, foot), lift, reach, k in zip(
        (
            ((60, 89), (66, 88.5), (70, floor)),
            ((47, 89), (44, 89), (43, floor)),
            ((38, 89), (33, 89), (31, floor)),
        ),
        q.far_lift,
        q.far_reach,
        range(3),
    ):
        # Each segment keeps its length at rest (`art/joints.py`): a leg
        # lifted or reaching bends at the knee instead of stretching.
        _leg(
            f,
            at(*hip),
            *limb(
                at(*hip),
                knee_at(hip, knee[0] + reach * 0.5, knee[1] - lift * 0.6),
                foot_at(hip, foot[0] + reach, foot[1] - lift),
                math.dist(hip, knee),
                math.dist(knee, foot),
            ),
            1.3,
            LEG_FAR,
            f"far_leg_{k}",
        )

    # --- the belly, a dark keel under the wing-cases --------------------------
    f.ellipse(at(44, 89.5), (15.0, 3.0), BODY_DEEP, rotation=turn, group="belly")

    # --- the wing-cases --------------------------------------------------------
    # One high dome, its lower edge a straight margin: half an egg laid on
    # its side. Shivering, it hinges up at the rear about the thorax and the
    # smoky hind wing shows under its edge.
    hinge = -0.16 * q.shiver
    rot = -0.04 + hinge + turn
    pivot = at(56, 86)
    sx, sy = _turn(*at(41.0, 81.5), *pivot, hinge)
    rx, ry = 18.0, 14.0
    if q.shiver > 0.05:
        k = q.shiver
        f.polygon(
            [at(36, 86), at(24 - 4 * k, 83 - 2 * k), at(20 - 4 * k, 87), at(32, 89)],
            WING,
            normal=(-0.2, -0.5, 0.84),
            group="wing",
        )
    # Everything above the margin line (turned with the cases) is shell.
    ys, xs = np.mgrid[0 : space.height, 0 : space.width]
    cs, sn = math.cos(rot), math.sin(rot)
    above = (-(xs - sx) * sn + (ys - sy) * cs) < 6.8
    shell = f.ellipse(
        (sx, sy), (rx, ry), CARAPACE, rotation=rot, group="shell", clip=above
    )
    # The margin: a lit lip along the cases' lower edge, what makes the
    # dome a shell sitting over the body and not a lump of it.
    lip = [_turn(sx + dx, sy + 5.8, sx, sy, rot) for dx in (-15.5, -8.0, 4.0, 15.0)]
    f.ribbon(lip, [1.6, 2.0, 2.0, 1.4], RIDGE, group="lip", clip=shell.mask)
    # Striae run the dome's length, each one a dark groove with the sun on
    # its upper bank, concentric with the crown.
    for k, inset in enumerate((4.5,)):
        dark, lit = [], []
        for j in range(12):
            a = math.pi * (1.1 + 0.62 * j / 11)
            ca, sa = math.cos(a), math.sin(a)
            dark.append(
                _turn(sx + (rx - inset) * ca, sy + (ry - inset) * sa, sx, sy, rot)
            )
            lit.append(
                _turn(
                    sx + (rx - inset + 1) * ca,
                    sy + (ry - inset + 1) * sa,
                    sx,
                    sy,
                    rot,
                )
            )
        for pts, mat, name in ((lit, STRIA_LIT, "lit"), (dark, GROOVE, "groove")):
            f.ribbon(
                pts,
                [1.0] * len(pts),
                mat,
                group=f"stria_{name}_{k}",
                clip=shell.mask,
                lines=False,
                outline=False,
            )

    # --- the thorax and the head -----------------------------------------------
    # The pronotum: a rounded shield in front of the cases, lower than them.
    f.ellipse(at(60.0, 83.8), (8.2, 6.8), CARAPACE, rotation=0.2 + turn, group="thorax")
    # The feeler: a short stalk ending in a fanned club, under the head.
    root = at(71.0, 87.5)
    a = 0.2 - 1.2 * q.antenna + turn
    end = (root[0] + 3.8 * math.cos(a), root[1] + 3.2 * math.sin(a))
    f.capsule(root, end, 0.55, BODY_THIN, group="feeler")
    f.ellipse(end, (1.5, 0.9), BODY_THIN, rotation=a + 1.2, group="feeler")
    # The head: a broad shovel, its front edge raked into teeth. It opens
    # a little when the jaws work under it.
    jaw = 1.2 * q.jaw
    f.polygon(
        [
            at(65.0, 80.0),
            at(70.0, 81.0),
            at(75.5, 85.5),
            at(76.5, 88.2 + jaw),
            at(74.5, 87.6 + jaw),
            at(73.8, 89.4 + jaw),
            at(66.0, 90.0),
        ],
        BODY,
        normal=(0.2, -0.35, 0.92),
        bulge=0.5,
        group="head",
        light_bias=0.1,
    )
    # The horn: a short curved blade off the brow, its last length glass.
    horn = [at(68.0, 82.0), at(70.4, 78.6), at(72.6, 76.4)]
    f.ribbon(horn, [4.4, 3.4, 2.6], BODY, group="head")
    a = -1.0 + turn
    tip = (horn[-1][0] + 3.6 * math.cos(a), horn[-1][1] + 3.6 * math.sin(a))
    f.ribbon(
        [horn[-2], horn[-1], tip],
        [2.6, 2.4, 1.0],
        glass(min(q.glow, 0.29)) if q.glow > 0.1 else SPENT,
        group="horn_glass",
    )
    # The eye, low and forward on the head.
    f.ellipse(
        at(70.0, 84.2),
        (1.2, 1.0),
        eye(q.glow) if q.glow > 0.1 else SPENT_EYE,
        group="eye",
    )

    # --- the near legs: front rakes forward, middle and hind push back ----------
    for (hip, knee, foot, teeth), lift, reach, k in zip(
        (
            ((61, 89.5), (67.5, 90.5), (76, floor), 2),
            ((48, 89), (43, 85.5), (40, floor), 0),
            ((37, 89), (27, 85.0), (22, floor), 0),
        ),
        q.lift,
        q.reach,
        range(3),
    ):
        _leg(
            f,
            at(*hip),
            *limb(
                at(*hip),
                knee_at(hip, knee[0] + reach * 0.5, knee[1] - lift * 0.7),
                foot_at(hip, foot[0] + reach, foot[1] - lift),
                math.dist(hip, knee),
                math.dist(knee, foot),
            ),
            1.7,
            BODY_THIN,
            f"leg_{k}",
            teeth=teeth,
        )

    # --- the bead ----------------------------------------------------------------
    # A disc of glass sunk into the crown of the wing-cases in a raised
    # bezel: the sun the beetle carries.
    bx, by = _turn(sx + 1.0, sy - ry + 1.2, sx, sy, rot)
    f.ellipse((bx, by + 0.6), (5.0, 3.6), BODY, group="bezel")
    r = 3.0 + 0.35 * q.glow
    f.ellipse(
        (bx, by - 0.2),
        (r, r * 0.85),
        glass(q.glow) if q.glow > 0.1 else SPENT,
        group="bead",
    )
    return f
