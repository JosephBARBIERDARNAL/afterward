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

Drawn for polish: limbs that taper (a calf and a forearm swell, thin
wrists and ankles), a torso of round forms in a V, a head set back over the
shoulders (`head_at`), fists and feet by hand; the mask carved by hand
inside a smoke hood, glinting; the mask's warm light on what faces it, a
cool rim on the near parts' tops, the far limbs darker and cooler, an
outline that takes a dark shade of what it edges on top; three long
streamers and a white-cored ribbon whose threads cool to a violet ember;
forearm and shin wraps, the forearms' fraying into smoke.
"""

from __future__ import annotations

import math
from dataclasses import dataclass, field, fields, replace
from typing import Any

import numpy as np
from tinyworld.material import rgb

from art.motion import mix
from art.pixels import shift
from tinyworld import Canvas, Frame, Material, Style

from .q_shedding import CRACK, flare, line_px
from .space import space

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
# Knuckles with no light in them.
KNUCKLE_COLD = Material(["#1d162e"], rim=False, ambient=1.0, dither=0)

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
    # The dust's flow: `lift` turns the wind (radians, + up) and `still` (0..1)
    # lets the dust leave the body every way instead (`flow.py`).
    lift: float = 0.0
    still: float = 0.0
    # How far the blown dust has reached yet (0..1): a trail grows out of the
    # body as the hero sets off, rather than showing whole at once.
    grow: float = 1.0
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


# -- materials ---------------------------------------------------------------

# The smoke: shadows cool, lights a warmer violet, one more step of ramp
# than the first drafts so the forms turn instead of sitting flat.
SMOKE = Material(
    ["#06040b", "#0c0915", "#151022", "#201833", "#2e2347", "#3e3060"],
    line="#030206",
    dither=0.015,
    ambient=0.08,
)
SMOKE_NEAR = Material(
    ["#0a0712", "#120e1e", "#1d162e", "#2a2042", "#3b2e5a", "#4e3d74"],
    line="#030206",
    dither=0.015,
    ambient=0.1,
)
# The far limbs: darker and bluer, no rim, so they sit back.
SMOKE_DEEP = Material(
    ["#040409", "#080810", "#0d0e1a", "#141626", "#1c2034"],
    line="#020104",
    dither=0.015,
    ambient=0.08,
    rim=False,
)
WISP = [
    Material(["#3b2f5c", "#54437e"], rim=False, ambient=0.6, dither=0),
    Material(["#2b2244", "#3a2e58"], rim=False, ambient=0.6, dither=0),
    Material(["#161122", "#1e172e"], rim=False, ambient=0.6, dither=0),
]
# Cloth: matte, a middle value the smoke never reaches, so the wraps read.
CLOTH = Material(
    ["#1c1826", "#2b253a", "#3d3552", "#524870", "#6a5f8a"],
    line="#0a0810",
    dither=0.0,
    ambient=0.3,
)
CLOTH_FAR = Material(
    ["#0e0d16", "#161521", "#201e30", "#2b2840"],
    line="#050408",
    dither=0.0,
    ambient=0.25,
    rim=False,
)
SEAM = Material(["#141019"], rim=False, ambient=1.0, dither=0)
SEAM_FAR = Material(["#08070d"], rim=False, ambient=1.0, dither=0)
GLINT = Material(["#fffdf6"], emissive=True)
GLINT_SOFT = Material(["#d8ccb4"], rim=False, ambient=1.0, dither=0)
KNUCKLE = Material(["#a81e34"], emissive=True)
KNUCKLE_HOT = Material(["#ff6a7c"], emissive=True)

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


# -- frame: the light ---------------------------------------------------------

WARM = rgb("#7a2040")
RIM = rgb("#8c9cff")


class ShedFrame(Canvas):
    """A frame lit three ways: the cool rim on the near parts' top edges,
    the mask's warm light on whatever faces it (`key`, its strength
    `key_power`), the faint red of the smoke unravelling on the back edges.
    Its outline takes a dark shade of what it edges on top and is black
    below and behind."""

    unravel = 1.0
    key = None
    key_power = 1.0

    def _lighting(self):
        if "nrm" not in self.__dict__:
            self.nrm = np.zeros((3, space.height, space.width))
            self.nrm[2] = 1.0
            self.warmable = np.zeros((space.height, space.width), dtype=bool)

    def draw(
        self,
        shape,
        material,
        group=None,
        lines=True,
        outline=True,
        light_bias=0.0,
        clip=None,
    ):
        self._lighting()
        mask = shape.mask if clip is None else shape.mask & clip
        super().draw(shape, material, group, lines, outline, light_bias, clip)
        if not mask.any():
            return
        if shape.n is not None:
            self.nrm[:, mask] = shape.n[:, mask]
        self.warmable[mask] = not material.emissive and group not in ("mask", "trail")

    def paint(self, mask, colors, group=None, emissive=False, lines=True, outline=True):
        self._lighting()
        super().paint(mask, colors, group, emissive, lines, outline)
        self.nrm[:, mask] = np.array([0.0, 0.0, 1.0])[:, None]
        self.warmable[mask] = not emissive and group != "mask"

    def render(self):
        self._lighting()
        col = self.color
        a = self.alpha
        outside = ~a
        # the back edges unravel, a faint dark red
        back = (
            a & self.shaded & (shift(outside, 1, 0, True) | shift(outside, 1, 1, True))
        )
        k = self.unravel
        col[back] = col[back] * (0.45 + 0.55 * (1 - k)) + UNRAVEL * (0.55 * k)
        # the mask's light, in two bands, on what faces it
        if self.key is not None and self.key_power > 0:
            yy, xx = np.mgrid[0 : space.height, 0 : space.width] + 0.5
            lx, ly = self.key[0] - xx, self.key[1] - yy
            lz = np.full_like(lx, 7.0)
            ln = np.sqrt(lx * lx + ly * ly + lz * lz)
            lam = np.clip(
                (self.nrm[0] * lx + self.nrm[1] * ly + self.nrm[2] * lz) / ln, 0, 1
            )
            dist = np.sqrt(lx * lx + ly * ly)
            fall = np.clip(1 - dist / 24, 0, 1) ** 1.5
            v = lam * fall * self.key_power * 2.4 + space.geometry.bayer * 0.25
            band = np.clip(np.floor(v), 0, 2)
            hit = self.warmable & a & (band > 0)
            col[hit] = col[hit] + WARM * (band[hit, None] * 0.22)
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


# -- the body's pieces ----------------------------------------------------------

# Feet by hand: a thin ankle, a heel, the instep sloping to a toe break, a
# sole with an arch.
FOOT = """
....mll.....
....mll.....
...dmlh.....
..ddmlhh....
.dddmmlhhl..
dddmmmllhhl.
ddddmmmmllhh
.sss...sssss
"""
FOOT_ART = {"flat": FOOT, "toe": TOE, "kick": KICK, "high": HIGH}
# Where each stamp's ankle sits in it.
FOOT_AT = {"flat": (5, 3), "toe": (2, 1), "kick": (2, 2), "high": (2, 5)}
NEAR_FOOT = {
    "d": "#0b0814",
    "m": "#211932",
    "l": "#2e2446",
    "h": "#5a4a8c",
    "s": "#151021",
}
FAR_FOOT = {
    "d": "#040409",
    "m": "#0d0e1a",
    "l": "#141626",
    "h": "#2c3258",
    "s": "#080810",
}


def lerp(a, b, k):
    return (a[0] + (b[0] - a[0]) * k, a[1] + (b[1] - a[1]) * k)


def unit(a, b):
    dx, dy = b[0] - a[0], b[1] - a[1]
    d = math.hypot(dx, dy) or 1.0
    return dx / d, dy / d, d


def limb(f, a, b, ra, rm, rb, mat, group, at=0.35):
    """A bone with a swell `at` of the way down it: radius `ra` at the top,
    `rm` at the swell, `rb` at the bottom."""
    m = lerp(a, b, at)
    f.capsule(a, m, ra, mat, end_radius=rm, group=group)
    f.capsule(m, b, rm, mat, end_radius=rb, group=group)


def wrap(f, a, b, r0, r1, mat, seam, group, bands=3):
    """Cloth wound round a bone from `a` to `b`, slightly proud of it, with
    the edges of its turns crossing it on a slant."""
    f.capsule(a, b, r0, mat, end_radius=r1, group=group)
    ux, uy, d = unit(a, b)
    vx, vy = -uy, ux
    for k in range(1, bands + 1):
        p = lerp(a, b, k / (bands + 1))
        r = r0 + (r1 - r0) * k / (bands + 1)
        f.pixels(
            line_px(
                (p[0] + vx * r * 0.8 - ux * 0.7, p[1] + vy * r * 0.8 - uy * 0.7),
                (p[0] - vx * r * 0.8 + ux * 0.7, p[1] - vy * r * 0.8 + uy * 0.7),
            ),
            seam,
            group=group,
        )


def frayed(f, root, t, wr, ph, length=6.0):
    """A wrap's loose end streaming back, fraying into smoke."""
    n = int(length)
    pts = [root]
    for i in range(1, n + 1):
        u = i / n
        ang = math.pi - 0.25 + wr + 0.5 * u * math.sin(math.tau * (t * 2 - u + ph))
        x, y = pts[-1]
        pts.append((x + math.cos(ang), y - math.sin(ang) + 0.25 * u))
    for i in range(n):
        u = i / n
        mat = CLOTH if u < 0.35 else WISP[0] if u < 0.7 else WISP[1]
        if u < 0.7 or i % 2 == 0:
            f.capsule(
                pts[i],
                pts[i + 1],
                0.55,
                mat,
                group=f"fray{ph}",
                lines=False,
                outline=u < 0.35,
            )


def leg(f, hip, knee, ankle, style, mat, cloth, seam, palette, group, k=1.0):
    limb(f, hip, knee, 3.8 * k, 3.1 * k, 2.2 * k, mat, group, at=0.3)
    limb(f, knee, ankle, 2.2 * k, 2.6 * k, 1.4 * k, mat, group, at=0.3)
    wrap(
        f,
        lerp(knee, ankle, 0.55),
        lerp(knee, ankle, 0.95),
        2.2 * k,
        1.75 * k,
        cloth,
        seam,
        group,
        bands=2,
    )
    ox, oy = FOOT_AT[style]
    a = rint(ankle)
    f.paint(
        *space.geometry.stamp(FOOT_ART[style], (a[0] - ox, a[1] - oy), palette),
        group=group,
    )


# A fist by hand, pointing right: the back of the hand on top catching the
# light, the knuckle row at the front (k burns with the crack), the creases
# of the curled fingers on its side, the thumb folded across beneath (t).
FIST = """
...lhhh.
..llhhhh
.dmllhhk
dmmclmhk
dmmmclhk
.dttttl.
..ssss..
"""
FIST_ROWS = FIST.strip("\n").split("\n")
NEAR_HAND = {
    "s": "#0a0712",
    "d": "#151021",
    "m": "#221a35",
    "l": "#33284e",
    "h": "#5d4a8c",
    "t": "#46376a",
    "c": "#0a0712",
    "k": "#5d4a8c",
}
FAR_HAND = {
    "s": "#040409",
    "d": "#0a0a14",
    "m": "#11121f",
    "l": "#1a1c30",
    "h": "#343a66",
    "t": "#262a44",
    "c": "#040409",
    "k": "#343a66",
}


def turned_art(rows, origin, at, turn, pal, flip=False, mark=None):
    """Hand-drawn art turned `turn` radians (clockwise on screen) about the
    pixel `at`, its pixel `origin` (column, row) landing there; `flip`
    mirrors it top to bottom first. Each pixel of the cell samples the art
    where it turns back to. Returns (mask, colours, the pixels of `mark`)."""
    ax, ay = int(at[0]), int(at[1])
    c, s_ = math.cos(turn), math.sin(turn)
    m = np.zeros((space.height, space.width), dtype=bool)
    col = np.zeros((space.height, space.width, 3))
    marked = []
    p = {k: rgb(v) for k, v in pal.items()}
    for py in range(ay - 12, ay + 13):
        for px_ in range(ax - 12, ax + 13):
            if not (0 <= px_ < space.width and 0 <= py < space.height):
                continue
            dx, dy = px_ - ax, py - ay
            x, y = dx * c + dy * s_, -dx * s_ + dy * c
            if flip:
                y = -y
            i, j = round(x) + origin[0], round(y) + origin[1]
            if 0 <= j < len(rows) and 0 <= i < len(rows[j]) and rows[j][i] in p:
                m[py, px_] = True
                col[py, px_] = p[rows[j][i]]
                if rows[j][i] == mark:
                    marked.append((px_ + 0.0, py + 0.0))
    return m, col, marked


def fist(f, elbow, end, pal, hot, group, lit=True):
    """The fist at the end of the forearm, turned the way the forearm
    points; its thumb kept on the lower, forward side (mirrored when the
    fist points down or back); the knuckle crack burning with `hot` (cold
    without `lit`)."""
    ux, uy, _ = unit(elbow, end)
    a = math.atan2(uy, ux)
    flip = math.sin(a - math.pi / 2) + 0.6 * math.cos(a - math.pi / 2) > math.sin(
        a + math.pi / 2
    ) + 0.6 * math.cos(a + math.pi / 2)
    at = (end[0] + ux * 1.5, end[1] + uy * 1.5)
    m, col, knuckles = turned_art(FIST_ROWS, (3, 3), at, a, pal, flip, mark="k")
    f.paint(m, col, group=group)
    km = (
        KNUCKLE_COLD
        if not lit
        else KNUCKLE
        if hot < 0.3
        else KNUCKLE_HOT
        if hot < 0.75
        else WHITE
    )
    f.pixels(knuckles, km, group=group)


def arm(
    f,
    sh,
    elb,
    fst,
    mat,
    cloth,
    seam,
    hand,
    hot,
    group,
    lit,
    t,
    wr,
    ph,
    k=1.0,
    loose=True,
):
    limb(f, sh, elb, 3.3 * k, 2.6 * k, 1.9 * k, mat, group, at=0.3)
    limb(f, elb, fst, 1.9 * k, 2.4 * k, 1.5 * k, mat, group, at=0.3)
    wrap(
        f,
        lerp(elb, fst, 0.45),
        lerp(elb, fst, 0.92),
        2.25 * k,
        1.75 * k,
        cloth,
        seam,
        group,
    )
    if loose:
        frayed(f, lerp(elb, fst, 0.5), t, wr, ph, 5.0 * k + 1)
    fist(f, elb, fst, hand, hot, group, lit)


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
                f.capsule(
                    (x + back[0], y + back[1]),
                    (x, y),
                    r * 0.7,
                    mat,
                    end_radius=r,
                    lines=False,
                    outline=False,
                )


def lick(f, t, base, h, ph, mat, wr, group, spread=1.5, glow=True):
    """A tongue of smoke streaming off the body with the wind, the very tip
    burning with `glow`."""
    lift = 1.0 * math.sin(math.tau * (t * 2 + ph))
    d = rot((-h, -2 + lift + 0.6 * math.sin(math.tau * (t * 4 + ph))), wr)
    tip = (base[0] + d[0], base[1] + d[1])
    a = rot((0.5, -spread), wr)
    b = rot((1.0, spread), wr)
    f.polygon(
        [add(base, a), add(base, b), tip], mat, normal=(-0.3, -0.6, 1), group=group
    )
    if glow:
        heat = 0.5 + 0.5 * math.sin(math.tau * (t * 4 + ph))
        f.pixels([tip], cool(0.45 + (1 - heat) * 0.35), group=group)


def trail(f, root, t, wr, wl):
    """The ribbon off the back of the mask, the one bright thing about him:
    a broad band with a white core, swept back, thinning to a point; a
    thinner strand beside it."""
    for strand, (n, length, a0, droop, ph, off) in enumerate(
        (
            (18, 38.0, math.radians(168), 0.35, 0.0, (0, 0)),
            (12, 24.0, math.radians(178), 0.5, 0.35, (0, 2)),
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
            if strand == 0:
                r = 1.5 * (1 - u) ** 0.8 + 0.2 * math.sin(math.tau * (t * 2 - u * 2))
                if r < 0.45:
                    if i % 2 == 0:
                        f.pixels([pts[i]], cool(0.75 + u * 0.3), group="trail")
                    continue
                f.capsule(
                    pts[i],
                    pts[i + 1],
                    max(0.5, r),
                    cool(0.25 + u * 0.75),
                    group="trail",
                )
                if r > 1.1:
                    f.capsule(pts[i], pts[i + 1], r - 0.8, cool(u * 0.3), group="trail")
            elif u < 0.75:
                f.capsule(pts[i], pts[i + 1], 0.5, cool(0.2 + u * 0.8), group="trail")


def shed(f, t, emitters, wr, wl):
    """Threads of light torn off the body's edges: a streak while it tears
    free, then a single ember drifting on."""
    for k, (e, trips, ph, reach, rise) in enumerate(emitters):
        d = rot((-1.0, -rise), wr)
        reach *= wl
        u = (t * trips + ph) % 1.0
        if u > 0.94:
            continue
        seed = k * 1.7

        def at(v):
            curl = 2.2 * v * math.sin(math.tau * (v * 1.1 + seed))
            c = rot((0.3 * curl, curl), wr)
            return (e[0] + d[0] * v * reach + c[0], e[1] + d[1] * v * reach + c[1])

        if u > 0.55:
            f.pixels([at(u)], cool(0.55 + (u - 0.55) * 1.1), group="shed")
            continue
        length = 12 * math.sin(math.pi * min(1.0, u * 1.8)) + 2
        steps = max(2, int(length))
        pts = [at(max(0.0, u - i / reach)) for i in range(steps)]
        for i in range(steps - 1):
            f.capsule(
                pts[i], pts[i + 1], 0.5, cool(u * 0.6 + i / steps * 0.5), group="shed"
            )


def streamer(f, t, root, length, ang0, ph, droop=0.0, amp=0.8, hot=0.0):
    """A long thread rooted in the smoke, pulled back by the wind: crimson
    where it leaves the body, white-hot a third of the way out, cooling to
    violet and thinning to a dotted point."""
    n = max(4, int(length))
    pts = [root]
    for i in range(1, n + 1):
        u = i / n
        ang = ang0 + amp * u * math.sin(math.tau * (t * 2 - u * 1.2 + ph))
        ang += 0.15 * math.sin(math.tau * (t + ph * 0.7 - u * 0.5))
        x, y = pts[-1]
        pts.append((x + math.cos(ang), y - math.sin(ang) + droop * u))
    for i in range(n):
        u = i / n
        hottest = 0.32
        age = (
            0.7 - (u / hottest) * 0.68
            if u < hottest
            else 0.02 + (u - hottest) / (1 - hottest) * 0.95
        )
        age -= hot
        if u > 0.8 and i % 2:
            continue
        f.capsule(pts[i], pts[i + 1], 0.5, cool(max(0.0, age)), group="shed")


# -- the mask -------------------------------------------------------------------

# The mask by hand, facing right in three quarters, a column per pixel
# from x = -1 and a row per pixel from y = -7 about the head: the lit side
# of the face (S, s in its shade), the forehead's top (t), the dark front in
# profile (f, d where it falls back under the brow and the nose) with brow
# ridge, nose, lips and chin; the ridge between side and front (r), the
# shadow under the brow (b), the eye slit (e) and its crack (c), glints (g,
# h).
MASK = """
...ttt....
..tgttct..
.sStttctf.
sSSSScrrff
sSSbbbbbff
sSSeeeed..
sSSScSrff.
sSSchSrfff
.sScSSrfff
.scSSSrd..
.scsSSrff.
.cssSrff..
..sssrf...
....sf....
"""
MASK_ROWS = MASK.strip("\n").split("\n")
MASK_PAL = {
    "s": "#b8aa94",
    "S": "#ece3d0",
    "t": "#fbf5e8",
    "f": "#978a78",
    "d": "#665b4f",
    "b": "#2e2428",
    "r": "#d6cab4",
    "h": "#ffffff",
    "g": "#fbf5e8",
    "e": "#14090f",
    "c": "#ece3d0",
}


def mask_px(ch):
    """The mask's pixels marked `ch`, as (x, y) about the head."""
    return [
        (i - 1, j - 7)
        for j, row in enumerate(MASK_ROWS)
        for i, k in enumerate(row)
        if k == ch
    ]


EYE = mask_px("e")
CRACK_PX = mask_px("c")
RIDGE_PX = mask_px("r")
GLINT_PX = mask_px("g")
# The scars a mask takes, one run's death after another, in the order they
# come: hairline cracks across its planes, about the head.
SCARS = [
    [(round(x * 0.7), round(y * 0.7)) for x, y in scar]
    for scar in [
        [(-1, -6), (0, -5), (0, -4), (1, -3)],
        [(6, 2), (5, 3), (5, 4), (4, 5), (4, 6)],
        [(-2, 2), (-1, 3), (-1, 4), (0, 5)],
        [(3, -5), (4, -4), (3, -3)],
        [(4, 7), (3, 8), (3, 9)],
    ]
]
SCAR = Material(["#4e3f40"], rim=False, ambient=1.0, dither=0)


def draw_bare_face(f, head):
    pal = {k: v for k, v in zip("sStfdbrhgec", ["#1d162e"] * 11)}
    m, _, _ = turned_art(MASK_ROWS, (1, 7), head, 0.0, pal)
    f.draw(space.geometry._flat(m, (0.3, -0.2, 1)), SMOKE, group="head")


def draw_mask(f, head, t, fl, rot=0.0, eye=1.0, scars=0):
    """The carved ivory mask over the face at `head`, turned `rot`
    radians about it: its planes by hand, a glint on the forehead and one
    sliding down the ridge of the nose, and the eye-crack burning with the
    flare `fl` dimmed by `eye` (0 is out)."""
    hx, hy = head
    c, s_ = math.cos(rot), math.sin(rot)

    def px(points):
        return [
            (hx + round(x * c - y * s_) + 0.0, hy + round(x * s_ + y * c) + 0.0)
            for x, y in points
        ]

    m, col, _ = turned_art(MASK_ROWS, (1, 7), head, rot, MASK_PAL)
    f.paint(m, col, group="mask")
    for scar in SCARS[:scars]:
        f.pixels(px(scar), SCAR, group="mask")
    f.pixels(px(GLINT_PX), GLINT if eye > 0.5 else GLINT_SOFT, group="mask")
    ridge = px(RIDGE_PX)
    g = int(((t * 2) % 1.0) * 14)
    if g < len(ridge) and eye > 0.5:
        f.pixels([ridge[g]], GLINT, group="mask")
    if eye <= 0.05:
        dark = Material(["#2a0a14"], rim=False, ambient=1.0, dither=0)
        f.pixels(px(CRACK_PX + EYE), dark, group="mask")
        return
    fl = fl * eye
    cm = CRACK[2] if fl > 0.55 else CRACK[1] if fl > 0.12 else CRACK[0]
    f.pixels(px(CRACK_PX), cm, group="mask")
    f.pixels(
        px(EYE),
        CRACK[2]
        if fl > 0.12
        else Material(["#ff9aa8"] if eye > 0.5 else ["#8e1a2c"], emissive=True),
        group="mask",
    )


def lit_line(pose: Pose) -> float:
    """How far down the body (a row of the cell) the mask's light has run:
    above the crown with no power, below the feet with all of it."""
    top = pose.head[1] - 12
    return top + pose.power * (130 - top)


# -- one frame ------------------------------------------------------------------

# How far the head is drawn back from where the poses put it, in the
# torso's frame: over the shoulders rather than out ahead of them.
HEAD_BACK = (-3.0, 0.5)


def head_at(pose: Pose):
    """Where the head is drawn for `pose`."""
    tor = Torso(rint(pose.pelvis), rint(pose.chest))
    d = rot(HEAD_BACK, tor.turn)
    return rint((pose.head[0] + d[0], pose.head[1] + d[1]))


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
    unravelling edges, the mask's glow on it) shows as far as `pose.power`
    has run down it."""
    fx = fx or Fx()
    wr, wl = pose.wind_rot, pose.wind_len
    pelvis, chest, head = rint(pose.pelvis), rint(pose.chest), head_at(pose)
    tor = Torso(pelvis, chest)
    at = tor.at
    hx, hy = head
    lit_to = lit_line(pose)

    def lit(p):
        return p[1] <= lit_to

    f = ShedFrame(
        size=space.size,
        style=Style(
            rim="#8c9cff", rim_strength=0.28 + 0.2 * pose.power, outline="#030207"
        ),
    )
    f.unravel = min(1.0, pose.power * 2)
    if masked:
        f.key = (hx + 5, hy - 1)
        f.key_power = (
            pose.power
            * (0.75 + 0.25 * max(flare(t), pose.n_hot, pose.f_hot))
            * pose.eye
        )
    nsh, fsh = add(at((62, 80)), pose.n_shoulder), at((76, 79))

    for r in fx.rings:
        ring(f, *r, back=True)
    if not bare:
        emitters = [
            (*at((66, 77)), 2, 0.31, 13),
            (*at((57, 87)), 2, 0.62, 11),
            (*at((56, 104)), 2, 0.47, 9),
        ]
        wisps(f, t, [e for e in emitters if lit(e[:2])], wr)
        for d in fx.dust:
            dust(f, *d)
        if masked and lit(head):
            trail(f, (hx - 5, hy - 2), t, wr, wl)

    # far (lead) leg and arm: darker, cooler, no rim
    fhip = at((69, 99))
    fknee, fank = ik(fhip, rint(pose.f_ankle), THIGH, SHIN, pose.f_knee)
    leg(
        f,
        fhip,
        fknee,
        fank,
        pose.f_foot,
        SMOKE_DEEP,
        CLOTH_FAR,
        SEAM_FAR,
        FAR_FOOT,
        "farleg",
        k=0.92,
    )
    felb, ffist = ik(fsh, rint(pose.f_fist), UPPER, FORE, pose.f_elbow)
    arm(
        f,
        fsh,
        felb,
        ffist,
        SMOKE_DEEP,
        CLOTH_FAR,
        SEAM_FAR,
        FAR_HAND,
        pose.f_hot,
        "farm",
        lit(ffist),
        t,
        wr,
        0.4,
        k=0.9,
        loose=False,
    )
    lick(f, t, (felb[0] - 1, felb[1] + 2), 4, 0.4, SMOKE_DEEP, wr, "farm", glow=False)

    # torso: built of round forms so it turns in the light: the ribcage,
    # the back's lat, the chest, the waist and the pelvis, a V from the
    # shoulders down
    spin = -tor.turn
    f.capsule(at((68.5, 88)), at((67.5, 97)), 4.4, SMOKE, end_radius=4.8, group="torso")
    f.ellipse(at((67, 99.5)), (5.6, 4.2), SMOKE, rotation=spin, group="torso")
    f.ellipse(at((69.5, 82.5)), (7.6, 6.4), SMOKE, rotation=spin + 0.15, group="torso")
    f.ellipse(at((63.5, 84)), (3.4, 5.2), SMOKE, rotation=spin + 0.25, group="torso")
    f.ellipse(
        at((74.5, 81.5)),
        (3.6, 3.0),
        SMOKE,
        rotation=spin + 0.3,
        group="torso",
        light_bias=0.05,
    )
    for x0, y0, h, ph in ((59, 81, 6, 0.0), (65, 78, 4, 0.3), (59, 89, 4, 0.6)):
        base = at((x0 + 1, y0 + 2))
        lick(f, t, base, h, ph, SMOKE, wr - 0.25, "torso", spread=2.0, glow=lit(base))

    # near (rear) leg
    nhip = at((63, 99))
    nknee, nank = ik(
        nhip,
        rint(pose.n_ankle),
        THIGH * pose.n_leg_reach,
        SHIN * pose.n_leg_reach,
        pose.n_knee,
    )
    leg(
        f, nhip, nknee, nank, pose.n_foot, SMOKE_NEAR, CLOTH, SEAM, NEAR_FOOT, "nearleg"
    )

    # near arm
    nelb, nfist = ik(
        nsh, rint(pose.n_fist), UPPER * pose.n_reach, FORE * pose.n_reach, pose.n_elbow
    )
    nhot = max(pose.n_hot, 0.5 if flare(t) > 0.5 else 0.0)
    arm(
        f,
        nsh,
        nelb,
        nfist,
        SMOKE_NEAR,
        CLOTH,
        SEAM,
        NEAR_HAND,
        nhot,
        "narm",
        lit(nfist),
        t,
        wr,
        0.2,
    )
    lick(
        f,
        t,
        (nknee[0] - 1, nknee[1] + 2),
        4,
        0.55,
        SMOKE_NEAR,
        wr,
        "nearleg",
        glow=lit(nknee),
    )

    # the head: a smaller hood on a neck, its crown streaming smoke
    f.capsule(
        (hx - 1, hy + 3), (hx - 2.5, hy + 8), 1.8, SMOKE, end_radius=2.4, group="torso"
    )
    f.ellipse((hx - 1.6, hy - 0.8), (5.6, 6.4), SMOKE, group="head")
    for ox, oy, h, ph in ((-5, -3, 7, 0.1), (-3, -5, 6, 0.45), (-6, 1, 5, 0.75)):
        lick(
            f,
            t,
            (hx + ox + 1.5, hy + oy),
            h,
            ph,
            SMOKE,
            wr,
            "head",
            spread=2.0,
            glow=lit(head),
        )

    if not bare:
        threads = [
            (at((56, 78)), 1, 0.2, 22, 0.5),
            ((nelb[0] - 4, nelb[1] + 1), 1, 0.7, 18, 0.35),
        ]
        shed(f, t, [e for e in threads if lit(e[0])], wr, wl)
        for root, length, ang, ph, droop, hot in (
            (at((60, 80)), 28, 2.55, 0.0, -0.1, 0.05),
            ((nelb[0] - 1, nelb[1] + 1), 18, 2.65, 0.8, 0.0, 0.05),
            ((nknee[0] - 2, nknee[1] + 2), 15, 2.80, 0.45, 0.0, 0.0),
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
        arm(
            f,
            nsh,
            nelb,
            nfist,
            SMOKE_NEAR,
            CLOTH,
            SEAM,
            NEAR_HAND,
            pose.n_hot,
            "narm_over",
            True,
            t,
            wr,
            0.2,
            loose=False,
        )

    for p in fx.puffs:
        puff(f, *p)
    for b in fx.bursts + fx.glows:
        burst(f, *b)
    for r in fx.rings:
        ring(f, *r, back=False)
    for at_, heat in fx.motes:
        f.pixels([at_], cool(1 - heat), group="motes")
    return f
