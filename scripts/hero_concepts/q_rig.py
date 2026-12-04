"""Q, the Shedding Light, on a skeleton, so it can be posed and animated.

A `Pose` places the pelvis, the chest, the head, both ankles and both fists;
knees and elbows are solved (two-bone IK, the joint bending toward a hint),
and everything that rides the body — the torso's outline, the smoke licks,
the threads of light, the wisps — is placed in the torso's own frame (from
the pelvis to the chest) or hung off a limb joint, so it follows the pose.
The threads blow with the pose's wind: `wind_rot` turns them (radians,
counter-clockwise: + toward down-left, as when rising), `wind_len` stretches
them (running).

`draw(pose, t, fx)` draws one frame; `t` is the effects' clock in idle loops
(2.67 s), so threads keep flowing at the same pace in every move. `fx` lists
the extra effects of a move: fist streaks, impact bursts, dust.
"""

from __future__ import annotations

import math
from dataclasses import dataclass, field, fields, replace

from q_shedding import (
    CRACK,
    EDGE,
    FAR_FOOT,
    FOOT,
    GLASS,
    GLASS_HI,
    KNUCKLE,
    KNUCKLE_HOT,
    NEAR_FOOT,
    SMOKE,
    SMOKE_DEEP,
    SMOKE_NEAR,
    TRAIL,
    WISP,
    ShedFrame,
    cool,
    flare,
    line_px,
    tipped,
)
from rig import Mat, capsule, dots, ellipse, poly, stamp

# The idle's torso frame: the pelvis and the middle of the chest.
P0 = (65.5, 100.0)
C0 = (69.0, 80.0)
_AX0 = (C0[0] - P0[0], C0[1] - P0[1])
_L0 = _AX0[0] ** 2 + _AX0[1] ** 2
_PERP0 = (-_AX0[1], _AX0[0])

THIGH, SHIN = 12.6, 12.6
UPPER, FORE = 10.8, 8.6

# The foot on its toes (pushing off, or pointed in the air): the ankle at
# the top left, the toe down and to the right.
TOE = """
.mll....
.mlll...
dmmllh..
ddmmlhh.
.ddmmlhh
..ddmmlh
...dsmlh
....sssh
"""
# The foot driven out flat in a side kick: the heel leading at the right,
# the sole facing the way it strikes.
KICK = """
..mml....
.dmmlll..
ddmmllhhs
ddmmlllhs
.ddmmmlhs
..ddmmms.
"""
# The foot at the top of a high kick, the leg raised steeply: the instep
# leading, the toes pointed up and away.
HIGH = """
......hl
.....hlls
....mlhls
..mmllhs.
.dmmlll..
ddmmll...
.ddms....
"""
# Where each stamp's ankle sits in it.
FOOT_AT = {"flat": (4, 3), "toe": (2, 1), "kick": (2, 2), "high": (2, 5)}
FOOT_ART = {"flat": FOOT, "toe": TOE, "kick": KICK, "high": HIGH}

# Knuckles with no light in them.
KNUCKLE_COLD = Mat(["#1d162e"], rim=False, ambient=1.0, dither=0)

WHITE = Mat(["#ffffff"], emissive=True)
DUST = [
    Mat(["#4a3d6e", "#5d4f88"], rim=False, ambient=0.6, dither=0),
    Mat(["#30274a", "#3d3260"], rim=False, ambient=0.6, dither=0),
    Mat(["#1c1630", "#241c3c"], rim=False, ambient=0.6, dither=0),
]


def rot(v, r):
    """A screen vector (y down) turned `r` radians counter-clockwise."""
    x, y = v
    c, s = math.cos(r), math.sin(r)
    mx, my = x, -y
    return (mx * c - my * s, -(mx * s + my * c))


def add(a, b, k=1.0):
    return (a[0] + b[0] * k, a[1] + b[1] * k)


@dataclass
class Pose:
    pelvis: tuple
    chest: tuple
    head: tuple
    n_ankle: tuple
    f_ankle: tuple
    n_fist: tuple
    f_fist: tuple
    n_knee: tuple = (1.0, -0.3)  # which way each joint bends
    f_knee: tuple = (1.0, -0.3)
    n_elbow: tuple = (-1.0, 0.3)
    f_elbow: tuple = (0.3, 1.0)
    n_foot: str = "flat"
    f_foot: str = "flat"
    wind_rot: float = 0.0
    wind_len: float = 1.0
    n_hot: float = 0.0  # knuckles burning hotter, 0..1
    f_hot: float = 0.0
    n_shoulder: tuple = (0.0, 0.0)  # the near shoulder turned forward (a cross)
    n_reach: float = 1.0  # the near arm stretched on a strike's fastest frames
    n_leg_reach: float = 1.0  # the near leg stretched on a kick's fastest frames
    n_over: float = 0.0  # the near arm passing in front of the mask (above 0.5)
    eye: float = 1.0  # the mask's eye-crack lit (1) or out (0), guttering between
    # The light the mask gives the body: 1 all of it, 0 none (the face bare);
    # between, it has run down from the head that far (`lit_to`).
    power: float = 1.0

    def mix(self, other: Pose, k: float) -> Pose:
        """Between this pose (k=0) and `other` (k=1)."""
        out = {}
        for fd in fields(self):
            a, b = getattr(self, fd.name), getattr(other, fd.name)
            if isinstance(a, str):
                out[fd.name] = a if k < 0.5 else b
            elif isinstance(a, tuple):
                out[fd.name] = tuple(x + (y - x) * k for x, y in zip(a, b))
            else:
                out[fd.name] = a + (b - a) * k
        return Pose(**out)

    def moved(self, dx=0.0, dy=0.0, upper_dy=0.0) -> Pose:
        """Shifted whole by (dx, dy), and the upper body by `upper_dy` more."""
        up = lambda p: (p[0] + dx, p[1] + dy + upper_dy)  # noqa: E731
        low = lambda p: (p[0] + dx, p[1] + dy)  # noqa: E731
        return replace(
            self,
            pelvis=low(self.pelvis),
            chest=up(self.chest),
            head=up(self.head),
            n_ankle=low(self.n_ankle),
            f_ankle=low(self.f_ankle),
            n_fist=up(self.n_fist),
            f_fist=up(self.f_fist),
        )


IDLE = Pose(
    pelvis=P0,
    chest=C0,
    head=(77, 69),
    n_ankle=(55, 122),
    f_ankle=(77, 122),
    n_fist=(55, 95),
    f_fist=(86, 82),
)


class Torso:
    """Maps a point drawn in the idle's torso frame into the pose's."""

    def __init__(self, pelvis, chest):
        self.p = pelvis
        self.ax = (chest[0] - pelvis[0], chest[1] - pelvis[1])
        self.perp = (-self.ax[1], self.ax[0])
        self.turn = math.atan2(-self.ax[1], self.ax[0]) - math.atan2(-_AX0[1], _AX0[0])

    def at(self, v):
        d = (v[0] - P0[0], v[1] - P0[1])
        a = (d[0] * _AX0[0] + d[1] * _AX0[1]) / _L0
        b = (d[0] * _PERP0[0] + d[1] * _PERP0[1]) / _L0
        return (
            self.p[0] + a * self.ax[0] + b * self.perp[0],
            self.p[1] + a * self.ax[1] + b * self.perp[1],
        )


def ik(root, target, l1, l2, hint):
    """The middle joint and the end of a two-bone limb reaching for
    `target`; out of reach, the limb straightens toward it."""
    dx, dy = target[0] - root[0], target[1] - root[1]
    d = math.hypot(dx, dy) or 1e-6
    ux, uy = dx / d, dy / d
    d = min(max(d, abs(l1 - l2) + 0.5), l1 + l2 - 0.15)
    a = (l1 * l1 - l2 * l2 + d * d) / (2 * d)
    h = math.sqrt(max(0.0, l1 * l1 - a * a))
    m = (root[0] + ux * a, root[1] + uy * a)
    px, py = -uy, ux
    s = 1 if px * hint[0] + py * hint[1] >= 0 else -1
    joint = (m[0] + s * h * px, m[1] + s * h * py)
    end = (root[0] + ux * d, root[1] + uy * d)
    return joint, end


def fists(pose: Pose):
    """Where each fist actually ends up (a target out of reach is not):
    (near, far)."""
    tor = Torso(rint(pose.pelvis), rint(pose.chest))
    _, n = ik(
        add(tor.at((63, 81)), pose.n_shoulder),
        rint(pose.n_fist),
        UPPER * pose.n_reach,
        FORE * pose.n_reach,
        pose.n_elbow,
    )
    _, f = ik(tor.at((75, 80)), rint(pose.f_fist), UPPER, FORE, pose.f_elbow)
    return n, f


def ankles(pose: Pose):
    """Where each ankle actually ends up: (near, far)."""
    tor = Torso(rint(pose.pelvis), rint(pose.chest))
    _, n = ik(
        tor.at((62, 99)),
        rint(pose.n_ankle),
        THIGH * pose.n_leg_reach,
        SHIN * pose.n_leg_reach,
        pose.n_knee,
    )
    _, f = ik(tor.at((68, 99)), rint(pose.f_ankle), THIGH, SHIN, pose.f_knee)
    return n, f


def rint(p):
    return (float(round(p[0])), float(round(p[1])))


@dataclass
class Fx:
    """A move's extra effects for one frame."""

    streaks: list = field(default_factory=list)  # [(points, heat)] fist paths
    bursts: list = field(default_factory=list)  # [(at, age, size, seed)]
    dust: list = field(default_factory=list)  # [(at, age, spread, seed)]
    motes: list = field(default_factory=list)  # [(at, heat)] specks of light
    rings: list = field(default_factory=list)  # [(middle, rx, ry, heat)] about the body
    glows: list = field(
        default_factory=list
    )  # [(at, age, size, seed)] bursts of the body's own light
    puffs: list = field(
        default_factory=list
    )  # [(at, age, seed)] the body's smoke scattering


def wisps(f, t, emitters, wr):
    for k, (ex, ey, trips, ph, reach) in enumerate(emitters):
        d = rot((-0.8, -1.0), wr)
        for j in range(2):
            u = (t * trips + ph + j * 0.5) % 1.0
            curl = math.sin(math.tau * (u * 1.2 + k * 0.37)) * 2.5 * u
            x = ex + d[0] * u * reach + curl
            y = ey + d[1] * u * reach
            r = 2.3 * (1 - u) + 0.5
            mat = WISP[min(2, int(u * 3))]
            back = rot((1.2, 2.2), wr)
            if u < 0.9:
                f.draw(
                    capsule((x + back[0], y + back[1]), (x, y), r * 0.7, r),
                    mat,
                    lines=False,
                    outline=False,
                )


def lick(f, t, base, h, ph, mat, wr, group, spread=1.5, glow=True):
    """A tongue of smoke streaming off the body with the wind, its tip
    burning with `glow`."""
    lift = 1.0 * math.sin(math.tau * (t * 2 + ph))
    d = rot((-h, -2 + lift + 0.6 * math.sin(math.tau * (t * 4 + ph))), wr)
    tip = (base[0] + d[0], base[1] + d[1])
    a = rot((0.5, -spread), wr)
    b = rot((1.0, spread), wr)
    f.draw(
        poly([add(base, a), add(base, b), tip], normal=(-0.3, -0.6, 1)),
        mat,
        group=group,
    )
    if glow:
        tipped(f, t, [(base[0] + 0.5, base[1], tip[0], tip[1], ph)])


def trail(f, root, t, wr, wl):
    """The ribbon of light off the back of the mask (as the idle's), blowing
    with the wind."""
    for strand, (n, length, a0, droop, r0, start, ph, off) in enumerate(
        (
            (18, 40.0, math.radians(168), 0.35, 1.3, 0.12, 0.0, (0, 0)),
            (12, 26.0, math.radians(178), 0.5, 0.75, 0.2, 0.35, (0, 2)),
            (10, 20.0, math.radians(150), 0.6, 0.5, 0.35, 0.7, (1, -2)),
        )
    ):
        pts = [(root[0] + off[0], root[1] + off[1])]
        length *= wl
        for i in range(1, n + 1):
            u = i / n
            ang = (
                a0
                + wr
                - 0.35 * u * (strand == 0)
                + 0.42 * u * math.sin(math.tau * (t * 2 - u * 1.4 + ph))
            )
            ang += 0.15 * u * math.sin(math.tau * (t - u * 0.7 + 0.3 + ph))
            x, y = pts[-1]
            step = length / n
            pts.append(
                (
                    x + step * math.cos(ang),
                    y - step * math.sin(ang) + step * droop * u * (1 - abs(wr) * 0.6),
                )
            )
        for i in range(n):
            u = i / n
            mat = TRAIL[min(len(TRAIL) - 1, int((u * 0.85 + start) * len(TRAIL)))]
            if strand == 0:
                r = 1.3 * (1 - 0.5 * u) + 0.35 * math.sin(math.tau * (t * 2 - u * 2))
                if u < 0.72:
                    f.draw(
                        capsule(pts[i], pts[i + 1], max(0.6, r), max(0.6, r * 0.92)),
                        mat,
                        group="trail",
                    )
                elif (i + int(t * 64)) % 2 == 0:
                    x, y = pts[i]
                    f.draw(
                        dots([(x, y + 0.6 * math.sin(math.tau * (t * 3 + i * 0.4)))]),
                        mat,
                        group="trail",
                    )
            elif u < 0.7 or (i + int(t * 64)) % 2 == 0:
                f.draw(capsule(pts[i], pts[i + 1], r0, r0), mat, group="trail")


def shed(f, t, emitters, wr, wl):
    """Threads of light torn off the body's edges (as the idle's), blowing
    with the wind."""
    for k, (e, trips, ph, reach, rise, n) in enumerate(emitters):
        d = rot((-1.0, -rise), wr)
        reach *= wl
        for j in range(n):
            u = (t * trips + ph + j / n) % 1.0
            if u > 0.94:
                continue
            seed = k * 1.7 + j * 0.61

            def at(v):
                curl = 2.2 * v * math.sin(math.tau * (v * 1.1 + seed))
                c = rot((0.3 * curl, curl), wr)
                return (e[0] + d[0] * v * reach + c[0], e[1] + d[1] * v * reach + c[1])

            length = 11 * math.sin(math.pi * min(1.0, u * 1.15)) + 2
            steps = max(2, int(length))
            pts = [at(max(0.0, u - i / reach)) for i in range(steps)]
            broken = u > 0.62
            for i in range(steps - 1):
                age = u * 0.9 + i / steps * 0.45
                if broken and (i + j) % 2:
                    continue
                if broken:
                    f.draw(dots([pts[i]]), cool(age + 0.2), group="shed")
                else:
                    f.draw(capsule(pts[i], pts[i + 1], 0.5), cool(age), group="shed")


def streamer(f, t, root, length, ang0, ph, droop=0.0, amp=0.8, hot=0.0):
    """A thread of light rooted in the smoke, pulled back by the wind (as the
    idle's)."""
    n = max(4, int(length))
    pts = [root]
    for i in range(1, n + 1):
        u = i / n
        ang = ang0 + amp * u * math.sin(math.tau * (t * 2 - u * 1.2 + ph))
        ang += 0.2 * u * math.sin(math.tau * (t * 3 - u * 1.6 + ph * 1.9))
        ang += 0.15 * math.sin(math.tau * (t + ph * 0.7 - u * 0.5))
        x, y = pts[-1]
        pts.append((x + math.cos(ang), y - math.sin(ang) + droop * u))
    for i in range(n):
        u = i / n
        hottest = 0.38
        age = (
            0.82 - (u / hottest) * 0.8
            if u < hottest
            else 0.02 + (u - hottest) / (0.8 - hottest) * 0.75
        )
        age -= hot
        if u > 0.82:
            if (i + int(t * 64) // 2) % 3:
                continue
            x, y = pts[i]
            f.draw(
                dots([(x - (u - 0.8) * 6 * ((t * 2 + ph) % 1.0), y)]),
                cool(age + 0.1),
                group="shed",
            )
        else:
            f.draw(capsule(pts[i], pts[i + 1], 0.5), cool(max(0.0, age)), group="shed")


def fist(f, elbow, end, mat, hot, group, lit=True):
    """A bare fist at the end of a forearm, its knuckle crack facing the way
    the forearm points, burning with `hot` (cold without `lit`)."""
    dx, dy = end[0] - elbow[0], end[1] - elbow[1]
    d = math.hypot(dx, dy) or 1.0
    ux, uy = dx / d, dy / d
    c = (end[0] + ux * 0.6, end[1] + uy * 0.6)
    f.draw(ellipse(c, 2.8, 2.6, rot=math.atan2(uy, ux)), mat, group=group)
    k = (c[0] + ux * 2.2, c[1] + uy * 2.2)
    knuckles = [(k[0] - uy * s, k[1] + ux * s) for s in (-1, 0, 1)]
    km = (
        KNUCKLE_COLD
        if not lit
        else KNUCKLE
        if hot < 0.3
        else KNUCKLE_HOT
        if hot < 0.75
        else WHITE
    )
    f.draw(dots(knuckles), km, group=group)


def foot(f, ankle, style, palette, group):
    ox, oy = FOOT_AT[style]
    f.paint(
        *stamp(FOOT_ART[style], (ankle[0] - ox, ankle[1] - oy), palette), group=group
    )


def streak(f, pts, heat, reach=12.0):
    """A fist's path through the air, burning: white at the fist, cooling to
    red behind it and thinning out, cut off `reach` px behind the fist so it
    reads as a smear of speed and never as a blade."""
    kept = [pts[0]]
    run = 0.0
    for a, b in zip(pts, pts[1:]):
        d = math.hypot(b[0] - a[0], b[1] - a[1])
        if run + d > reach:
            k = (reach - run) / d if d else 0
            kept.append((a[0] + (b[0] - a[0]) * k, a[1] + (b[1] - a[1]) * k))
            break
        run += d
        kept.append(b)
    if len(kept) < 2 or run < 1.5 and len(kept) < 3:
        return
    # resample one point a pixel so the taper is even
    line = []
    for a, b in zip(kept, kept[1:]):
        line += line_px(a, b)[:-1]
    n = len(line)
    for i, p in enumerate(line):
        u = i / max(1, n - 1)  # 0 at the fist
        mat = cool(min(0.95, 0.05 + u * 0.85 + (1 - heat) * 0.4))
        r = (1.5 - u * 1.2) * heat
        if r >= 0.5:
            f.draw(ellipse((p[0] - 0.5, p[1] - 0.5), r, r * 0.8), mat, group="streak")
        elif i % 2 == 0:
            f.draw(dots([p]), mat, group="streak")


def burst(f, at, age, size, seed):
    """A blow landing on the air: a white flash, a ring of short rays
    thrown out and cooling, sparks flying on."""
    if age < 0.12:
        f.draw(ellipse(at, 1.6 * size, 1.6 * size), WHITE, group="burst")
    for k in range(7):
        a = seed + k * math.tau / 7 + 0.3 * math.sin(k * 2.1)
        ln = size * (2.5 + 1.5 * ((k * 5) % 3))
        r0 = size * (1.5 + age * 6)
        r1 = r0 + ln * (1 - age)
        if age > 0.85:
            continue
        p0 = (at[0] + math.cos(a) * r0, at[1] + math.sin(a) * r0)
        p1 = (at[0] + math.cos(a) * r1, at[1] + math.sin(a) * r1)
        for p in line_px(p0, p1)[:: 1 if age < 0.5 else 2]:
            f.draw(dots([p]), cool(age * 1.1), group="burst")


def ring(f, middle, rx, ry, heat, back):
    """A flat ring of light about the body, seen a little from above: its
    far half (above the middle) drawn behind the body, its near half in
    front of it."""
    cx, cy = middle
    n = max(12, int(rx * 5))
    pts = []
    for k in range(n):
        a = math.tau * k / n
        x, y = cx + rx * math.cos(a), cy + ry * math.sin(a)
        if (y < cy) == back:
            pts.append((x, y))
    mat = WHITE if heat > 0.8 else cool(1 - heat)
    f.draw(dots(pts), mat, group="ring_back" if back else "ring")


PUFF = [
    Mat(["#4a3d6e", "#6a5a94"], rim=False, ambient=0.7, dither=0),
    Mat(["#3b2f5c", "#54437e"], rim=False, ambient=0.6, dither=0),
    Mat(["#2b2244", "#3a2e58"], rim=False, ambient=0.6, dither=0),
]


def puff(f, at, age, seed):
    """A fist's smoke coming apart with nothing to hold it: specks thrown
    out a little and rising as they thin away, and a last spark at the
    knuckles going out."""
    if age >= 1:
        return
    for k in range(8):
        a = seed + k * math.tau / 8 + 0.4 * math.sin(k * 1.7)
        r = 1.5 + age * (6 + 2 * (k % 3))
        x, y = at[0] + math.cos(a) * r, at[1] + math.sin(a) * r * 0.7 - age * 6
        size = 2.2 * (1 - age) ** 0.7
        mat = PUFF[min(2, int(age * 3))]
        if size >= 0.6:
            f.draw(ellipse((x, y), size, size * 0.8), mat, lines=False, outline=False)
        elif (k + int(age * 10)) % 2:
            f.draw(dots([(x, y)]), mat, group="puff")
    if age < 0.35:
        f.draw(dots([at]), cool(0.7 + age), group="puff")


def dust(f, at, age, spread, seed):
    """Smoke kicked up off the floor, rolling out low to both sides and
    sinking away, with a red ember or two in it."""
    if age >= 1:
        return
    for k in range(5):
        side = -1 if k % 2 else 1
        far = (0.5 + 0.5 * ((k * 7 + int(seed)) % 3) / 2) * spread
        x = at[0] + side * far * (0.3 + age * 0.9) - (k == 4) * 2
        y = at[1] - 1.2 - age * (2 + k % 3)
        r = (1.2 + 1.6 * math.sin(math.pi * min(1.0, age * 1.4))) * (1 - age * 0.35)
        f.draw(
            ellipse((x, y), r, r * 0.8),
            DUST[min(2, int(age * 3))],
            lines=False,
            outline=False,
        )
    for k in range(2):
        a = seed + k * 2.4
        x = at[0] + math.cos(a) * spread * age
        y = at[1] - 2 - age * 7 - k * 2
        if age < 0.8 and (int(age * 20) + k) % 3:
            f.draw(dots([(x, y)]), cool(0.4 + age * 0.6), group="dust")


# The scars a mask takes, one run's death after another, in the order they
# come: hairline cracks across its facets, in the mask's own frame (its
# head at the origin, before it is turned).
SCARS = [
    [(-1, -6), (0, -5), (0, -4), (1, -3)],
    [(6, 2), (5, 3), (5, 4), (4, 5), (4, 6)],
    [(-2, 2), (-1, 3), (-1, 4), (0, 5)],
    [(3, -5), (4, -4), (3, -3)],
    [(4, 7), (3, 8), (3, 9)],
]
SCAR = Mat(["#7a6aa8"], rim=False, ambient=1.0, dither=0)


def mask_facets(hx, hy):
    """The mask's three facets about the head at (hx, hy): brow, front and
    cheek."""
    brow = [
        (hx - 2, hy - 7),
        (hx + 4, hy - 6),
        (hx + 7, hy - 2),
        (hx + 1, hy - 1),
        (hx - 2, hy - 3),
    ]
    front = [
        (hx + 7, hy - 2),
        (hx + 8, hy + 2),
        (hx + 6, hy + 7),
        (hx + 2, hy + 10),
        (hx + 1, hy + 4),
        (hx + 1, hy - 1),
    ]
    cheek = [
        (hx - 2, hy - 3),
        (hx + 1, hy - 1),
        (hx + 1, hy + 4),
        (hx + 2, hy + 10),
        (hx - 1, hy + 7),
        (hx - 3, hy + 1),
    ]
    return brow, front, cheek


def draw_bare_face(f, head):
    """The face with the mask gone: the smoke of the head filling the mask's
    very shape, with nothing on it."""
    hx, hy = head
    for facet in mask_facets(hx, hy):
        f.draw(poly(facet, normal=(0.3, -0.2, 1)), SMOKE, group="head")


def draw_mask(f, head, t, fl, rot=0.0, eye=1.0, scars=0):
    """The cracked obsidian mask over the face at `head`, turned `rot`
    radians (clockwise on screen) about it: its facets, the lit edges and
    ridge with a glint sliding down it, and the eye-crack burning with the
    flare `fl`, its light dimmed by `eye` (0 is out); with the first
    `scars` of `SCARS` cut into it."""
    hx, hy = head
    c, s_ = math.cos(rot), math.sin(rot)

    def tr(x, y):
        dx, dy = x - hx, y - hy
        return (hx + dx * c - dy * s_, hy + dx * s_ + dy * c)

    def pts(points):
        return [tr(*p) for p in points]

    def px(points):
        return [(round(x) + 0.0, round(y) + 0.0) for x, y in pts(points)]

    brow, front, cheek = mask_facets(hx, hy)
    f.draw(poly(pts(brow), normal=(-0.4, -0.9, 0.6)), GLASS_HI, group="mask")
    f.draw(poly(pts(cheek), normal=(-0.8, -0.1, 0.7)), GLASS_HI, group="mask")
    f.draw(poly(pts(front), normal=(0.7, 0.3, 0.6)), GLASS, group="mask")
    a, b, d, e = (
        tr(hx - 2, hy - 7),
        tr(hx + 4, hy - 6),
        tr(hx + 6, hy - 3),
        tr(hx - 2, hy - 6),
    )
    rim = line_px(a, b) + line_px(b, d) + line_px(e, tr(hx - 3, hy + 1))
    f.draw(dots(rim), EDGE, group="mask")
    ridge = px(
        [(hx + 1, hy - 1 + i) for i in range(6)]
        + [(hx + 2, hy - 2), (hx + 3, hy - 3), (hx + 4, hy - 4)]
    )
    f.draw(dots(ridge), EDGE, group="mask")
    for scar in SCARS[:scars]:
        f.draw(dots(px([(hx + x, hy + y) for x, y in scar])), SCAR, group="mask")
    g = int(((t * 2) % 1.0) * 14)
    if g < len(ridge) and eye > 0.5:
        f.draw(dots([ridge[g]]), Mat(["#f4f2ff"], emissive=True), group="mask")
    eye_px = px(
        [(hx + 3, hy - 1), (hx + 4, hy - 1), (hx + 5, hy - 1), (hx + 6, hy - 2)]
    )
    crack = px(
        [
            (hx + 5, hy - 3),
            (hx + 5, hy - 4),
            (hx + 6, hy - 5),
            (hx + 3, hy),
            (hx + 3, hy + 1),
            (hx + 2, hy + 2),
            (hx + 3, hy + 3),
            (hx + 2, hy + 4),
            (hx + 2, hy + 5),
        ]
    )
    if eye <= 0.05:
        dark = Mat(["#2a0a14"], rim=False, ambient=1.0, dither=0)
        f.draw(dots(crack + eye_px), dark, group="mask")
        return
    fl = fl * eye
    cm = CRACK[2] if fl > 0.55 else CRACK[1] if fl > 0.12 else CRACK[0]
    f.draw(dots(crack), cm, group="mask")
    f.draw(
        dots(eye_px),
        CRACK[2]
        if fl > 0.12
        else Mat(["#ff9aa8"] if eye > 0.5 else ["#8e1a2c"], emissive=True),
        group="mask",
    )


def lit_line(pose: Pose) -> float:
    """How far down the body (a row of the cell) the mask's light has run:
    above the crown with no power, below the feet with all of it."""
    top = pose.head[1] - 12
    return top + pose.power * (130 - top)


def draw(
    pose: Pose,
    t: float,
    fx: Fx | None = None,
    bare: bool = False,
    masked: bool = True,
    detached_mask: bool = False,
) -> ShedFrame:
    """One frame of Q in `pose`; `bare` leaves out everything that is not
    the body (wisps, threads, the trail, a move's effects), for afterimages;
    without `masked` the bare face shows and the mask's ribbon is gone;
    `detached_mask` leaves the mask to be drawn on a separate layer. The
    body's own light (its threads, burning tips and knuckles, the red of its
    unravelling edges) shows as far as `pose.power` has run down it."""
    fx = fx or Fx()
    wr, wl = pose.wind_rot, pose.wind_len
    pelvis, chest, head = rint(pose.pelvis), rint(pose.chest), rint(pose.head)
    tor = Torso(pelvis, chest)
    at = tor.at
    hx, hy = head
    lit_to = lit_line(pose)

    def lit(p):
        return p[1] <= lit_to

    f = ShedFrame(
        rim_color="#9c86ff", rim_strength=0.3 + 0.2 * pose.power, outline="#030207"
    )
    f.unravel = min(1.0, pose.power * 2)
    nsh, fsh = add(at((63, 81)), pose.n_shoulder), at((75, 80))

    for r in fx.rings:
        ring(f, *r, back=True)
    if not bare:
        emitters = [
            (*at((66, 77)), 2, 0.31, 13),
            (*at((58, 87)), 2, 0.62, 11),
            (*at((56, 104)), 2, 0.47, 9),
        ]
        wisps(f, t, [e for e in emitters if lit(e[:2])], wr)
        for d in fx.dust:
            dust(f, *d)
        if masked and lit(head):
            trail(f, (hx - 4, hy - 3), t, wr, wl)

    # far (lead) leg
    fhip = at((68, 99))
    fknee, fank = ik(fhip, rint(pose.f_ankle), THIGH, SHIN, pose.f_knee)
    f.draw(capsule(fhip, fknee, 3.6, 2.9), SMOKE_DEEP, group="farleg")
    f.draw(capsule(fknee, fank, 2.9, 2.0), SMOKE_DEEP, group="farleg")
    foot(f, rint(fank), pose.f_foot, FAR_FOOT, "farleg")

    # far arm
    felb, ffist = ik(fsh, rint(pose.f_fist), UPPER, FORE, pose.f_elbow)
    f.draw(capsule(fsh, felb, 2.7, 2.2), SMOKE_DEEP, group="farm")
    f.draw(capsule(felb, ffist, 2.2, 2.0), SMOKE_DEEP, group="farm")
    fist(f, felb, ffist, SMOKE_DEEP, pose.f_hot, "farm", lit(ffist))
    lick(
        f, t, (felb[0] - 1, felb[1] + 2), 5, 0.4, SMOKE_DEEP, wr, "farm", glow=lit(felb)
    )
    lick(
        f,
        t,
        (fknee[0] - 3, fknee[1] + 2),
        4,
        0.7,
        SMOKE_DEEP,
        wr,
        "farleg",
        glow=lit(fknee),
    )

    # torso
    body = [
        (62, 79),
        (77, 77),
        (79, 83),
        (76, 90),
        (70, 95),
        (71, 102),
        (60, 102),
        (62, 95),
        (60, 90),
        (60, 84),
    ]
    f.draw(
        poly([at(v) for v in body], normal=(-0.15, -0.25, 1), bulge=0.9),
        SMOKE,
        group="torso",
    )
    for x0, y0, h, ph in (
        (60, 80, 7, 0.0),
        (65, 78, 5, 0.3),
        (58, 88, 5, 0.6),
        (60, 98, 4, 0.15),
    ):
        base = at((x0 + 1, y0 + 2))
        lick(f, t, base, h, ph, SMOKE, wr - 0.25, "torso", spread=2.0, glow=lit(base))
    for k in range(5):
        u = (t * 2 + k / 5) % 1.0
        x = 63 + k * 2.2 + 1.5 * math.sin(math.tau * (u + k * 0.3))
        y = 100 - u * 20
        f.draw(
            capsule(at((x, y + 1.5)), at((x - 0.5, y - 1)), 0.6),
            WISP[0],
            group="torso",
            outline=False,
        )

    # near (rear) leg
    nhip = at((62, 99))
    nknee, nank = ik(
        nhip,
        rint(pose.n_ankle),
        THIGH * pose.n_leg_reach,
        SHIN * pose.n_leg_reach,
        pose.n_knee,
    )
    f.draw(capsule(nhip, nknee, 3.8, 3.1), SMOKE_NEAR, group="nearleg")
    f.draw(capsule(nknee, nank, 3.1, 2.1), SMOKE_NEAR, group="nearleg")
    foot(f, rint(nank), pose.n_foot, NEAR_FOOT, "nearleg")

    # near arm
    nelb, nfist = ik(
        nsh, rint(pose.n_fist), UPPER * pose.n_reach, FORE * pose.n_reach, pose.n_elbow
    )
    f.draw(capsule(nsh, nelb, 3.0, 2.4), SMOKE_NEAR, group="narm")
    f.draw(capsule(nelb, nfist, 2.4, 2.2), SMOKE_NEAR, group="narm")
    fist(
        f,
        nelb,
        nfist,
        SMOKE_NEAR,
        max(pose.n_hot, 0.5 if flare(t) > 0.5 else 0.0),
        "narm",
        lit(nfist),
    )
    lick(
        f, t, (nelb[0] - 1, nelb[1] + 1), 5, 0.2, SMOKE_NEAR, wr, "narm", glow=lit(nelb)
    )
    lick(
        f,
        t,
        (nknee[0] - 1, nknee[1] + 2),
        5,
        0.55,
        SMOKE_NEAR,
        wr,
        "nearleg",
        glow=lit(nknee),
    )
    lick(
        f,
        t,
        (nank[0] - 3, nank[1] - 3),
        4,
        0.85,
        SMOKE_NEAR,
        wr,
        "nearleg",
        glow=lit(nank),
    )

    # head: a cowl of smoke, flames streaming off the crown
    f.draw(capsule((hx - 3, hy + 4), (hx - 2, hy + 10), 3.0), SMOKE, group="torso")
    f.draw(ellipse((hx - 1.5, hy), 6.0, 6.5), SMOKE, group="head")
    for ox, oy, h, ph in ((-5, -3, 9, 0.1), (-3, -5, 8, 0.45), (-6, 1, 7, 0.75)):
        lick(
            f,
            t,
            (hx + ox + 1.5, hy + oy),
            h,
            ph,
            SMOKE,
            wr,
            "head",
            spread=2.2,
            glow=lit(head),
        )

    if not bare:
        # threads of light tearing off the edges
        threads = [
            (at((57, 77)), 1, 0.2, 22, 0.5, 2),
            (at((54, 88)), 1, 0.55, 20, 0.45, 2),
            ((nelb[0] - 5, nelb[1] + 1), 1, 0.85, 18, 0.35, 1),
            ((nknee[0] - 8, nknee[1] + 3), 1, 0.33, 16, 0.4, 1),
        ]
        shed(f, t, [e for e in threads if lit(e[0])], wr, wl)
        for root, length, ang, ph, droop, hot in (
            (at((60, 79)), 26, 2.55, 0.0, -0.1, 0.05),
            (at((65, 78)), 19, 2.15, 0.35, -0.05, -0.15),
            (at((59, 86)), 22, 2.75, 0.6, -0.05, 0.0),
            ((nelb[0] - 1, nelb[1] + 1), 18, 2.65, 0.8, 0.0, 0.05),
            ((nknee[0] - 2, nknee[1] + 1), 15, 2.80, 0.45, 0.0, 0.0),
        ):
            if lit(root):
                streamer(
                    f,
                    t,
                    root,
                    length * wl,
                    ang + wr,
                    ph,
                    droop=droop * (1 - min(1, abs(wr))),
                    hot=hot,
                )

        for s in fx.streaks:
            streak(f, *s)

    if masked and not detached_mask:
        draw_mask(f, (hx, hy), t, max(flare(t), pose.n_hot, pose.f_hot), eye=pose.eye)
    elif not masked:
        draw_bare_face(f, head)
    if pose.n_over > 0.5:  # the arm crossing in front of the face
        f.draw(capsule(nsh, nelb, 3.0, 2.4), SMOKE_NEAR, group="narm_over")
        f.draw(capsule(nelb, nfist, 2.4, 2.2), SMOKE_NEAR, group="narm_over")
        fist(f, nelb, nfist, SMOKE_NEAR, pose.n_hot, "narm_over")

    for p in fx.puffs:
        puff(f, *p)
    for b in fx.bursts + fx.glows:
        burst(f, *b)
    for r in fx.rings:
        ring(f, *r, back=False)
    for at_, heat in fx.motes:
        f.draw(dots([at_]), cool(1 - heat), group="motes")
    return f
