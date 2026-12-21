"""The hero's skeleton and the effects of its moves.

A `Pose` places the pelvis, the chest, the head, both ankles and both fists;
knees and elbows are solved (two-bone IK, the joint bending toward a hint),
and the body is laid over them by `l_rig.py`. The wind (`wind_rot`,
`wind_len`) turns and stretches what trails off it. `Fx` lists the extra
effects of a move (fist streaks, impact bursts, dust, rings, puffs), drawn
here on a `ShedFrame`.
"""

from __future__ import annotations

import math
from dataclasses import dataclass, field, fields, replace
from typing import Any

import numpy as np
from tinyworld.material import rgb

from art.motion import mix
from art.pixels import shift
from tinyworld import Canvas, Frame, Material

from .space import space

# The idle's torso frame: the pelvis and the middle of the chest.
P0 = (65.5, 100.0)
C0 = (69.0, 80.0)
_AX0 = (C0[0] - P0[0], C0[1] - P0[1])
_L0 = _AX0[0] ** 2 + _AX0[1] ** 2
_PERP0 = (-_AX0[1], _AX0[0])

THIGH, SHIN = 12.6, 12.6
UPPER, FORE = 10.8, 8.6


WHITE = Material(["#ffffff"], emissive=True)
DUST = [
    Material(["#4a3d6e", "#5d4f88"], rim=False, ambient=0.6, dither=0),
    Material(["#30274a", "#3d3260"], rim=False, ambient=0.6, dither=0),
    Material(["#1c1630", "#241c3c"], rim=False, ambient=0.6, dither=0),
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
    # The dust leaving the body every way (1) or blown by the wind (0), as
    # `flow.py` draws it.
    still: float = 0.0
    n_hot: float = 0.0  # knuckles burning hotter, 0..1
    f_hot: float = 0.0
    n_shoulder: tuple = (0.0, 0.0)  # the near shoulder turned forward (a cross)
    n_reach: float = 1.0  # the near arm stretched on a strike's fastest frames
    n_leg_reach: float = 1.0  # the near leg stretched on a kick's fastest frames

    def mix(self, other: Pose, k: float) -> Pose:
        """Between this pose (k=0) and `other` (k=1)."""
        out: dict[str, Any] = {}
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
    wraps: list = field(
        default_factory=list
    )  # [(limb, form, heat)] dust wrapped round a fist or a foot
    swords: list = field(
        default_factory=list
    )  # [(hilt, angle, form, length, heat, turn)] the sword of dust in hand
    axes: list = field(
        default_factory=list
    )  # [(grip, angle, form, size, heat)] the axe of dust in hand
    specks: list = field(
        default_factory=list
    )  # [(at, heat)] a weapon's dust leaving the body and falling back


# -- materials ---------------------------------------------------------------


# The threads cool from white through pink and crimson to a violet ember,
# so a dying one fades into the smoke rather than into a red speck.
TRAIL = [
    Material(["#ffffff"], emissive=True),
    Material(["#ffe6ea"], emissive=True),
    Material(["#ffb0bd"], emissive=True),
    Material(["#f06478"], emissive=True),
    Material(["#c8304c"], emissive=True),
    Material(["#8a1e44"], emissive=True),
    Material(["#5c1a4e"], emissive=True),
]
EMBER = Material(["#3e1846"], emissive=True)
UNRAVEL = rgb("#4c1424")


def cool(age):
    """A thread's colour by how far it has cooled, 0 white-hot, 1 ember."""
    if age >= 1:
        return EMBER
    return TRAIL[min(len(TRAIL) - 1, int(max(0.0, age) * len(TRAIL)))]


# The dust the weapons are made of, from white-hot on a blow down to the
# violets of the hero's own (`dust.colors` of the game).
DUST_TRAIL = [
    Material([c], emissive=True)
    for c in (
        "#ffffff",
        "#f4eeff",
        "#d3c6ff",
        "#a894f0",
        "#7060b4",
        "#5e4a9c",
        "#4d3a86",
        "#3d2c6e",
    )
]


def dusty(age):
    """A weapon's dust by how far it has cooled, 0 white-hot, 1 its darkest
    violet."""
    return DUST_TRAIL[min(len(DUST_TRAIL) - 1, int(max(0.0, age) * len(DUST_TRAIL)))]


# -- frame: the light ---------------------------------------------------------

RIM = rgb("#8c9cff")


class ShedFrame(Canvas):
    """A frame lit two ways: the cool rim on the near parts' top edges, and
    the faint red of the smoke unravelling on the back edges. Its outline
    takes a dark shade of what it edges on top and is black below and
    behind."""

    unravel = 1.0

    def render(self):
        col = self.color
        a = self.alpha
        outside = ~a
        # the back edges unravel, a faint dark red
        back = (
            a & self.shaded & (shift(outside, 1, 0, True) | shift(outside, 1, 1, True))
        )
        k = self.unravel
        col[back] = col[back] * (0.45 + 0.55 * (1 - k)) + UNRAVEL * (0.55 * k)
        return self._finish(col)

    def _finish(self, col):
        a = self.alpha
        # a lone pixel of a shading band among its part is noise
        same = np.ones((space.height, space.width), dtype=bool)
        ref = shift(col, 1, 0, 0)
        for dx, dy in ((1, 0), (-1, 0), (0, 1), (0, -1)):
            ncol = shift(col, dx, dy, 0)
            npart = shift(self.part, dx, dy, -1)
            same &= (npart == self.part) & np.all(ncol == ref, axis=-1)
        lone = same & a & self.shaded & np.any(col != ref, axis=-1)
        col[lone] = ref[lone]
        # inner lines where a nearer part overlaps a farther one
        line_mask = np.zeros((space.height, space.width), dtype=bool)
        for dx, dy in ((1, 0), (-1, 0), (0, 1), (0, -1)):
            npart = shift(self.part, dx, dy, -1)
            ngroup = shift(self.group, dx, dy, -1)
            nemis = shift(self.emissive, dx, dy, False)
            line_mask |= (
                a
                & self.lines_on
                & (npart > self.part)
                & (ngroup != self.group)
                & (npart >= 0)
                & ~nemis
            )
        col[line_mask] = self.line[line_mask]
        # the cool rim: top and top-right edges of the parts that take it
        rim = np.zeros((space.height, space.width), dtype=bool)
        rim |= shift(~a, 0, 1, True)
        rim &= a & self.rim_on & ~line_mask
        col[rim] = mix(col[rim], RIM, self.rim_strength)
        # the outline: a dark shade of the fill it sits on top of, black
        # elsewhere
        src = a & self.outline_on
        ring_ = np.zeros((space.height, space.width), dtype=bool)
        for dx, dy in ((1, 0), (-1, 0), (0, 1), (0, -1)):
            ring_ |= shift(src, dx, dy, False)
        ring_ &= ~a
        oc = rgb(self.outline)
        below = shift(src, 0, -1, False)
        below_col = shift(col, 0, -1, 0)
        top = ring_ & below
        col[ring_] = oc
        col[top] = mix(oc, below_col[top], 0.45)
        alpha = a | ring_
        img = np.zeros((space.height, space.width, 4), dtype=np.uint8)
        img[..., :3] = np.clip(col, 0, 255).astype(np.uint8)
        img[..., 3] = np.where(alpha, 255, 0)
        return Frame(img, self.emissive & a)


def streak(f, pts, heat, reach=12.0):
    """A fist's path through the air, burning: white at the fist, cooling to
    violet behind it and thinning out, cut off `reach` px behind the fist so it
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
        mat = dusty(min(0.95, 0.05 + u * 0.85 + (1 - heat) * 0.4))
        r = (1.5 - u * 1.2) * heat
        if r >= 0.5:
            f.ellipse((p[0] - 0.5, p[1] - 0.5), (r, r * 0.8), mat, group="streak")
        elif i % 2 == 0:
            f.pixels([p], mat, group="streak")


def burst(f, at, age, size, seed):
    """A blow landing on the air: a white flash, a ring of short rays
    thrown out and cooling, sparks flying on."""
    if age < 0.12:
        f.ellipse(at, (1.6 * size, 1.6 * size), WHITE, group="burst")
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
            f.pixels([p], cool(age * 1.1), group="burst")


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
    f.pixels(pts, mat, group="ring_back" if back else "ring")


PUFF = [
    Material(["#4a3d6e", "#6a5a94"], rim=False, ambient=0.7, dither=0),
    Material(["#3b2f5c", "#54437e"], rim=False, ambient=0.6, dither=0),
    Material(["#2b2244", "#3a2e58"], rim=False, ambient=0.6, dither=0),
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
            f.ellipse((x, y), (size, size * 0.8), mat, lines=False, outline=False)
        elif (k + int(age * 10)) % 2:
            f.pixels([(x, y)], mat, group="puff")
    if age < 0.35:
        f.pixels([at], cool(0.7 + age), group="puff")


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
        f.ellipse(
            (x, y), (r, r * 0.8), DUST[min(2, int(age * 3))], lines=False, outline=False
        )
    for k in range(2):
        a = seed + k * 2.4
        x = at[0] + math.cos(a) * spread * age
        y = at[1] - 2 - age * 7 - k * 2
        if age < 0.8 and (int(age * 20) + k) % 3:
            f.pixels([(x, y)], cool(0.4 + age * 0.6), group="dust")


# -- the weapons: the dust leaving the arm and shaping itself ------------------

# The dust's violets, darkest first (`dust.colors` of the game), and its
# bright edge (`dust.bright`), white-hot on a blow.
WEAPON_DUST = [rgb(c) for c in ("#3d2c6e", "#4d3a86", "#5e4a9c", "#7060b4")]
WEAPON_EDGE = rgb("#a894f0")
WEAPON_HOT = rgb("#f4eeff")
HAFT = 22.0  # px from the lower hand to the axe's head, at size 1


def _in_hand(at, angle):
    """Every pixel as (how far along `angle` from `at`, how far to the side
    a quarter turn clockwise from it)."""
    ux, uy = math.cos(angle), -math.sin(angle)  # y down
    dx, dy = space.geometry.xx + 0.5 - at[0], space.geometry.yy + 0.5 - at[1]
    return dx * ux + dy * uy, dx * -uy + dy * ux


def shape_dust(f, shape, edge, along, angle, form, heat, name):
    """Paints a weapon of dust, `form` of the way made: it pours out of the
    hand (`along` 0) toward its far end (1) as it forms, and falls back the
    same way, the far end first, loose specks at the front of the dust.
    `edge` is what of it burns."""
    if form <= 0:
        return
    yy, xx = space.geometry.yy, space.geometry.xx
    h = np.sin(xx * 12.9898 + yy * 78.233) * 43758.5453
    noise = h - np.floor(h)
    front = along * 0.75 + noise * 0.25
    made = shape & (front < form * 1.02)
    loose = shape & ~made & (front < form * 1.02 + 0.12) & (noise > 0.55)
    # lit from the upper left: the side facing the light paler
    nx, ny = math.sin(angle), math.cos(angle)
    lit = 0.5 + 0.5 * (-0.55 * nx - 0.6 * ny)
    band = np.clip((noise * 0.6 + lit * 0.9 + along * 0.4).astype(float), 0, 1.6)
    last = len(WEAPON_DUST) - 1
    shade = np.clip((band / 1.6 * len(WEAPON_DUST)).astype(int), 0, last)
    col = np.array(WEAPON_DUST)[shade]
    glow = made & edge
    body = made & ~glow
    if body.any():
        f.paint(body, col, group=name, lines=False)
    if glow.any():
        hot = np.broadcast_to(WEAPON_EDGE * (1 - heat) + WEAPON_HOT * heat, col.shape)
        f.paint(glow, hot, group=f"{name}_edge", emissive=True, lines=False)
    if loose.any():
        grain = np.broadcast_to(WEAPON_DUST[2], col.shape)
        f.paint(loose, grain, group=f"{name}_dust", lines=False, outline=False)


def axe_shape(grip, angle, size):
    """The axe's pixels: (haft and head, the head's cutting edge, how far
    along the axe each pixel is, 0 at the pommel and 1 at the head). `angle`
    points the haft from the lower hand to the head (0 forward, a quarter
    turn up); the edge faces the way the head swings down, a quarter turn
    clockwise from the haft."""
    u, v = _in_hand(grip, angle)
    u, v = u / size, v / size
    haft = (u > -3) & (u < HAFT + 2) & (np.abs(v) < 0.9)
    # the head: a cheek round the haft that flares out into a broad blade,
    # its edge curved, a horn above and a beard hanging below, and a short
    # poll behind
    w = u - HAFT
    rim = 11.0 - ((w + 2.5) / 6.5) ** 2 * 1.8
    k = np.clip((v - 3.0) / 8.0, 0, 1)
    low, high = -4.0 - 5.5 * k**1.4, 2.0 + 2.5 * k
    blade = (v > -0.5) & (v < rim) & (w > low) & (w < high)
    poll = (w > -3.5) & (w < 1.5) & (v <= -0.5) & (v > -3.5)
    shape = haft | blade | poll
    edge = blade & (v > rim - 1.6)
    along = np.clip((u + 3) / (HAFT + 6), 0, 1)
    return shape, edge, along


def axe(f, grip, angle, form, size=1.0, heat=0.0):
    """The axe of dust in the hands."""
    shape_dust(f, *axe_shape(grip, angle, size), angle, form, heat, "axe")


def sword_shape(hilt, angle, length, turn):
    """The sword's pixels, as `axe_shape` gives the axe's: a grip in the
    hand, a short guard, and a blade tapering to its point, its cutting edge
    on the side it swings toward (`turn` 1 clockwise, -1 the other way)."""
    u, v = _in_hand(hilt, angle)
    v = v * turn
    half = 2.3 * np.clip(1 - (u / length) ** 3, 0, 1) ** 0.6
    blade = (u >= 1.5) & (u < length) & (np.abs(v) <= np.maximum(half, 0.5))
    guard = (np.abs(u - 1.5) < 1.0) & (np.abs(v) < 3.8)
    grip = (u > -4) & (u < 2) & (np.abs(v) < 0.9)
    edge = blade & (v > half - 1.4)
    return blade | guard | grip, edge, np.clip((u + 4) / (length + 4), 0, 1)


def sword(f, hilt, angle, form, length, heat=0.0, turn=1):
    """The sword of dust in the hand."""
    shape = sword_shape(hilt, angle, length, turn)
    shape_dust(f, *shape, angle, form, heat, "sword")


def wrap(f, joint, end, form, heat):
    """The dust wrapped round a fist or a foot at `end` of the limb coming
    from `joint`: bands wound round the forearm or the shin, closing into a
    hard knot over the knuckles that burns on the blow."""
    angle = math.atan2(-(end[1] - joint[1]), end[0] - joint[0])
    u, v = _in_hand(end, angle)
    knot = (u + 0.5) ** 2 / 20 + v**2 / 15 < 1
    sleeve = (u > -10) & (u < 0) & (np.abs(v) < 2.4 + u * 0.06)
    bands = np.sin(u * 1.5 + v * 0.9) > -0.35
    edge = knot & (u > 1.4)
    along = np.clip((u + 10) / 15, 0, 1)
    shape_dust(f, knot | (sleeve & bands), edge, along, angle, form, heat, "wrap")


# How far the head is drawn back from where the poses put it, in the
# torso's frame: over the shoulders rather than out ahead of them.
HEAD_BACK = (-3.0, 0.5)


def head_at(pose: Pose):
    """Where the head is drawn for `pose`."""
    tor = Torso(rint(pose.pelvis), rint(pose.chest))
    d = rot(HEAD_BACK, tor.turn)
    return rint((pose.head[0] + d[0], pose.head[1] + d[1]))


def line_px(a, b):
    """The pixels along a straight line, one per step of its longer axis."""
    n = int(max(abs(b[0] - a[0]), abs(b[1] - a[1]))) + 1
    return [
        (
            a[0] + (b[0] - a[0]) * i / max(1, n - 1) + 0.5,
            a[1] + (b[1] - a[1]) * i / max(1, n - 1) + 0.5,
        )
        for i in range(n)
    ]
