"""What the robots share: limbs made of rigid segments between joints, the
body frame their parts ride in, and keyframed poses.

A robot's pose is a dataclass of numbers and tuples of numbers. `keyed`
eases between keyframes of one, so a clip is written as the handful of poses
that carry it and the frames between are worked out.
"""

from __future__ import annotations

import math
import random
from dataclasses import fields, replace

from tinyworld import Canvas, Style

from .palette import ARC, ARC_HALO, OUTLINE, PISTON, RIM, STEEL, STEEL_DEEP
from .space import space


def knee(hip, ankle, thigh, shin, forward=True):
    """Where the knee goes for a hip and an ankle with segments of fixed
    length, bent toward the facing (`forward`) or away from it. A crouch then
    folds the leg instead of stretching it."""
    dx, dy = ankle[0] - hip[0], ankle[1] - hip[1]
    d = max(1e-6, min(math.hypot(dx, dy), thigh + shin - 1e-3))
    a = (thigh * thigh - shin * shin + d * d) / (2 * d)
    h = math.sqrt(max(0.0, thigh * thigh - a * a))
    mx, my = hip[0] + dx * a / d, hip[1] + dy * a / d
    side = 1 if forward else -1
    # the perpendicular that points forward (+x) for a leg hanging down
    px, py = dy / d * side, -dx / d * side
    return (mx + px * h, my + py * h)


def fold(rest_hip, rest_knee, ankle, hip, rest_ankle=None):
    """The knee for `hip` and `ankle`, keeping the thigh and shin of the rest
    pose (`rest_hip`, `rest_knee`, `rest_ankle`, which is `ankle` unless the
    foot has moved) and their bend."""
    rest_ankle = ankle if rest_ankle is None else rest_ankle
    thigh = math.dist(rest_hip, rest_knee)
    shin = math.dist(rest_knee, rest_ankle)
    dx, dy = rest_ankle[0] - rest_hip[0], rest_ankle[1] - rest_hip[1]
    forward = (rest_knee[0] - rest_hip[0]) * dy - (rest_knee[1] - rest_hip[1]) * dx > 0
    return knee(hip, ankle, thigh, shin, forward)


class Body:
    """The frame the body's parts ride in: moved by (dx, dy), whole pixels so
    the parts never shimmer against each other, and turned by `rot` radians
    about `pivot` (positive pitches it forward, nose down)."""

    def __init__(self, pivot, dx=0.0, dy=0.0, rot=0.0):
        self.pivot, self.rot = pivot, rot
        self.dx, self.dy = round(dx), round(dy)
        self.c, self.s = math.cos(rot), math.sin(rot)

    def __call__(self, x, y):
        px, py = self.pivot
        x, y = x - px, y - py
        return (
            px + self.c * x - self.s * y + self.dx,
            py + self.s * x + self.c * y + self.dy,
        )


def _blend(a, b, k):
    if isinstance(a, tuple):
        return tuple(_blend(x, y, k) for x, y in zip(a, b))
    return a + (b - a) * k


def mix(a, b, k):
    """A pose `k` of the way from `a` to `b`."""
    return replace(
        a,
        **{
            f.name: _blend(getattr(a, f.name), getattr(b, f.name), k) for f in fields(a)
        },
    )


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


def keyed(keys, i: float):
    """The pose at frame `i` between keyframes [(frame, pose, ease to it)]."""
    if i <= keys[0][0]:
        return keys[0][1]
    for (f0, p0, _), (f1, p1, kind) in zip(keys, keys[1:]):
        if f0 <= i <= f1:
            return mix(p0, p1, ease(kind, (i - f0) / (f1 - f0)))
    return keys[-1][1]


def step(phase: float, home_x: float, ground_y: float, stride: float, lift: float):
    """One foot through a stride: planted for the first half and sliding back
    under the body, swung through the air for the second."""
    phase %= 1.0
    if phase < 0.5:
        u = phase / 0.5
        return (home_x + stride - 2 * stride * u, ground_y)
    u = (phase - 0.5) / 0.5
    return (
        home_x - stride + 2 * stride * ease("inout", u),
        ground_y - lift * math.sin(math.pi * u),
    )


def leg(
    f: Canvas,
    hip,
    knee,
    ankle,
    toe_x,
    group,
    near=True,
    w=(5.5, 4.0, 3.4),
    pad=(9, 5),
    knob=0.6,
):
    """A straight piston leg on a flat foot: thigh, knee, shin, foot."""
    mat = STEEL if near else STEEL_DEEP
    f.capsule(hip, knee, w[0], mat, end_radius=w[1], group=group)
    f.ellipse(
        knee, (w[1] + knob, w[1] + knob / 2), PISTON if near else STEEL, group=group
    )
    f.capsule(
        knee, ankle, w[1], PISTON if near else STEEL, end_radius=w[2], group=group
    )
    x, y = ankle
    back, h = pad
    f.polygon(
        [
            (x - back, y - 2),
            (toe_x - 2, y - 3),
            (toe_x + 1, y + h),
            (x - back - 1, y + h),
        ],
        mat,
        normal=(-0.1, -0.5, 1),
        bulge=0.5,
        group=group,
    )


def bird_leg(
    f: Canvas, hip, knee, hock, toe, group, near=True, w=(4.6, 3.4, 2.6), spur=True
):
    """A reverse-knee leg: thigh forward, shin back to a raised hock, a long
    foot down to the toe on the floor. Spring-loaded, so it crouches."""
    mat = STEEL if near else STEEL_DEEP
    f.capsule(hip, knee, w[0], mat, end_radius=w[1], group=group)
    f.ellipse(knee, (w[1] + 0.8, w[1] + 0.6), PISTON if near else STEEL, group=group)
    f.capsule(knee, hock, w[1], PISTON if near else STEEL, end_radius=w[2], group=group)
    f.ellipse(hock, (w[2] + 0.6, w[2] + 0.6), mat, group=group)
    f.capsule(hock, toe, w[2], mat, end_radius=2.0, group=group)
    tx, ty = toe
    f.polygon(
        [(tx - 3, ty - 3), (tx + 6, ty - 1), (tx + 7, ty + 2), (tx - 4, ty + 2)],
        mat,
        bulge=0.4,
        group=group,
    )
    if not spur:
        return
    hx, hy = hock
    # a heel spur behind the hock, so the foot reads as a claw
    f.polygon(
        [(hx - 1, hy), (hx - 6, ty + 2), (hx - 2, ty + 2)],
        STEEL_DEEP,
        bulge=0.3,
        group=group,
    )


def arm(f: Canvas, shoulder, elbow, wrist, group, near=True, w=(4.2, 3.4, 3.0)):
    mat = STEEL if near else STEEL_DEEP
    f.capsule(shoulder, elbow, w[0], mat, end_radius=w[1], group=group)
    f.ellipse(elbow, (w[1] + 0.6, w[1] + 0.6), PISTON if near else STEEL, group=group)
    f.capsule(
        elbow, wrist, w[1], PISTON if near else STEEL, end_radius=w[2], group=group
    )


# --- the charge ----------------------------------------------------------------


def _jagged(a, b, rng, jag, segs):
    """The points of an arc from `a` to `b`, kinked `jag` px either side."""
    dx, dy = b[0] - a[0], b[1] - a[1]
    length = max(1e-6, math.hypot(dx, dy))
    nx, ny = -dy / length, dx / length
    pts = [a]
    for i in range(1, segs):
        k, o = i / segs, rng.uniform(-jag, jag)
        pts.append((a[0] + dx * k + nx * o, a[1] + dy * k + ny * o))
    return pts + [b]


def zap(f: Canvas, a, b, seed, jag=2.0, segs=4, halo=True, faint=False, group="arc"):
    """An arc struck from `a` to `b`: a blue halo round a yellow-hot core, or
    (`faint`) a thin blue thread, kinked the way `seed` says."""
    pts = _jagged(a, b, random.Random(seed), jag, segs)
    for p, q in zip(pts, pts[1:]):
        if faint:
            f.capsule(p, q, 0.5, ARC_HALO, group=group)
            continue
        if halo:
            f.capsule(p, q, 1.1, ARC_HALO, group=group)
        f.capsule(p, q, 0.55, ARC, group=group)


def crackle(f: Canvas, c, r, seed, n=3, faint=False, group="arc"):
    """`n` short arcs thrown out of `c`, up to `r` long."""
    rng = random.Random(seed)
    for k in range(n):
        a = rng.uniform(0, math.tau)
        d = r * rng.uniform(0.6, 1.0)
        zap(
            f,
            c,
            (c[0] + d * math.cos(a), c[1] + d * math.sin(a)),
            seed * 31 + k,
            jag=max(1.0, d * 0.25),
            segs=3,
            faint=faint,
            group=group,
        )


def fry(f: Canvas, points, k, seed, group="arc"):
    """A body shorting out: `k` (0 to 1) of the arcs between neighbouring
    `points` struck at once, and new ones every frame (`seed`)."""
    rng = random.Random(seed)
    n = round(k * len(points))
    for j in range(n):
        # each arc jumps to one of the nearest points, so they crawl over
        # the body rather than string across it
        a = rng.choice(points)
        b = rng.choice(
            sorted((q for q in points if q != a), key=lambda q: math.dist(a, q))[:3]
        )
        zap(f, a, b, seed * 17 + j, jag=2.5, segs=4, faint=k < 0.4, group=group)


# A death is instant: the blow that kills a robot breaks it apart, the game
# throwing the pieces `export.py` cuts out of its standing body, and the
# dead clip keeps only a faint crackle where it stood.
DEATH_FRAMES = 8


def remains(core, i: int) -> Canvas:
    """What the sheet shows once the body has come apart: a faint crackle
    at its `core` for a frame or two, then nothing."""
    f = Canvas(
        size=space.size, style=Style(rim=RIM, rim_strength=0.42, outline=OUTLINE)
    )
    left = 2 - i
    if left > 0:
        crackle(f, core, 3 + 3 * left, i, n=left, faint=True)
    return f
