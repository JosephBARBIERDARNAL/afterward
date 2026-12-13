"""The mad ghost: a tall rag of a thing with one standing eye.

The pack draws it as a cone, widest at the floor, tapering to a point, its
hem cut into a fringe. That reads from across a room, so it is kept whole.
What is new is that the cone is cloth: a hood pulled to a point over a head
that is not there, a slot cut where the face would be, folds falling from
the shoulders into the gaps of the hem, and a hem of strips of their own
lengths. It does not stand: it hangs a few pixels clear of the floor, which
in the game is `bottom_padding_px`.

The cloth is what sells it, so it is never posed directly:

- every strip of the hem is a chain of links on springs, stiff at the root
  and loose at the tip, so a strip trails the body, overshoots and settles,
  each a little out of step with its neighbours, and the far ones ripple
  against the near ones;
- the hood's point is a spring too: it lags behind every sway and nods
  after every stop;
- the cone breathes (taller and narrower, then shorter and wider, its
  volume kept), bunches on the side it drifts toward, dents where it is hit
  and swells where the arm is about to push through.

The eye is where the thing looks out from: a hot core that glances about,
a slot it lights from inside, a blink now and then, a slit when it gathers
and a flare when it strikes.

Its moves are `CLIPS`. It has no legs, so the walk is a lean into a drift
with the hem streaming behind. The attack bulges the cloth, tears an arm
out of it, winds back over the hood and rakes down through a smear, carries
past and settles, and putting the claws away again is the opening. The
blink twists it up into a spinning sliver that unravels into threads, and
winds it back together where it lands. Dead, the eye flickers out, the hood
folds over and the empty cloth drops and spills across the floor.

A clip is keyed on frames (`_track`, eased so a key that turns back holds
and one that carries on flows through), then the springs are run against
those keys at the pace the game plays them: a loop three laps round with
its last one kept, so it closes on itself; a one-shot from the idle's rest.
"""

from __future__ import annotations

import math
from dataclasses import dataclass, replace
from functools import cache
from typing import Any

import numpy as np

from art.motion import ease_wave, pulse, smooth, wave
from art.pixels import as_pixels
from tinyworld import Canvas, Frame, Material, Shape, Style

from .palette import (
    BONE,
    EYE,
    EYE_HOT,
    OUTLINE,
    RIM,
    RIM_STRENGTH,
    SHADE,
    SHADE_DEEP,
    SHADE_DEEP_THIN,
    SHADE_THIN,
    VOID,
)
from .space import space

TITLE = "the mad ghost"
HEIGHT_H = 1.05
CELL = 128

# clip -> (frames, fps, loops). A looping clip's frames are its phase over
# [0, 1); a one-shot holds its last.
CLIPS = {
    "idle": (32, 16.0, True),
    "walk": (20, 16.0, True),
    "attack": (24, 24.0, False),
    "blink": (20, 24.0, False),
    "hurt": (6, 24.0, False),
    "dead": (24, 20.0, False),
}
# The frame each attack lands on: everything before it is spread by the game
# over the attack's `windup_s` (enemies/enemy_types.yaml), so the springs
# are run at that pace too. The blink's is the frame it is gone on; the
# frames after it are it winding back together where it lands.
STRIKE = 10
WINDUP_S = 0.5
BLINK_STRIKE = 12
BLINK_WINDUP_S = 0.6
STRIKE_FRAMES = {"attack": STRIKE, "blink": BLINK_STRIKE}

MID = 64.0  # the body's axis, on the middle of the cell
TOP = 52.0  # the point of the hood, at rest
HEM = 105.0  # where the cloth starts coming apart
FLOOR = 127.0
HOVER = 6.0  # how far clear of the floor the lowest thread hangs
ROOT = 18.0  # how far up inside the body the middle strips are rooted
HALF = 19.0  # the cloth's half-width at the hem
# Each strip of the hem: how far off the middle it hangs, how far below the
# hem it reaches, how wide it is where it leaves the body, and whether it
# hangs behind. They are cut wide enough at the root to overlap into solid
# cloth and only come apart as they taper, so the cone splits rather than
# stops.
HEM_STRIPS = (
    (-13.0, 9, 5.0, True),
    (-9.5, 18, 5.4, False),
    (-6.5, 11, 4.8, True),
    (-3.5, 20, 5.4, False),
    (-0.5, 13, 5.0, False),
    (2.5, 8, 4.6, True),
    (5.5, 17, 5.2, False),
    (8.5, 11, 4.8, False),
    (12.0, 19, 5.2, True),
)
# The hem hangs away from the light, so it is biased a touch down its ramp —
# but only a touch: any more and the row the strips root on reads as a line
# drawn across the cloth, which is the one thing the fringe must not do.
HEM_BIAS = -0.07
# A strip is this many links, each chasing its keyed place on a spring that
# is stiff at the root and loose at the tip.
LINKS = 5
OMEGA_ROOT, OMEGA_TIP, DAMPING = 44.0, 11.0, 0.32
# The hood's point: a looser spring, and how far it may wander off its place.
HOOD_OMEGA, HOOD_DAMPING, HOOD_SLACK = 15.0, 0.26, 5.0
STEP_S = 1 / 480
# Folds from the shoulders into the gaps of the hem: where each starts (a
# share of the half-width across, and how far down the cone) and which gap
# between two strips it ends in.
FOLDS = ((-0.62, 0.27, -8.0), (0.05, 0.64, -2.0), (0.58, 0.30, 7.0))
# The red the eye throws on the cloth round its slot.
GLOW = np.array([118.0, 20.0, 64.0])
# The streak the claws leave across the frames they cross.
SMEAR = Material(
    ["#221f33", "#2e2a42", "#3d3856"], line="#1b1832", rim=False, ambient=0.55
)
# What rises off the cloth once it has dropped.
WISP = Material(
    ["#1d1930", "#2c2645", "#3d3660"], rim=False, ambient=0.5, line="#120f20"
)

# The square of the idle's first frame the off-screen marker shows: the
# hood, which is all the face it has.
HEAD_PX = (51, 76, 30)


@dataclass
class Pose:
    mid: float = MID  # the body's axis
    lift: float = 1.6  # how far above its rest height it hangs
    lean: float = 0.0  # the hood carried ahead of the hem, in px
    squash: float = 1.0  # the cloth's height, as a share of its rest height
    width: float = 1.0  # and its width
    turn: float = 1.0  # facing: 1 front on, 0 edge on, -1 its back
    spin: float = 0.0  # the angle `turn` comes from, which the hem whirls on
    bunch: float = 0.0  # the side it drifts toward bunched, the back billowing
    dent: float = 0.0  # the front pushed in by a blow
    bulge: float = 0.0  # the front swelling where the arm pushes through
    droop: float = 0.0  # the hood folding over as it dies
    swing: float = 0.0  # the hem's tips carried off their place, in px
    spread: float = 0.0  # the hem spilling outward, in px at the tips
    swim: float = 0.0  # a wave running down each strip, in px
    clock: float = 0.0  # the phase that wave runs on
    strip_len: float = 1.0  # the strips drawn out, as a share of their length
    whirl: float = 0.0  # the strips flung round the spin, in px
    wind: float = 0.0  # a push on the strips' tips, px/s² along x
    eye: float = 0.92  # 0 shut, 1 open; past 1 it flares
    narrow: float = 1.0  # the eye's width: a slit under 1
    glow: float = 1.0  # how strongly it lights the slot round it
    look: tuple = (0.8, 0.0)  # where its core has turned, in px
    claw: float = 0.0  # 0 the arm inside the cloth, 1 fully out
    arm: float = -0.6  # the upper arm's angle from the shoulder, radians
    bend: float = 1.0  # the elbow's bend, the forearm turned on from it
    reach: float = 0.0  # the forearm drawn out, in px
    splay: float = 0.3  # the claws fanned: 0 together, 1 spread
    curl: float = 0.7  # the claws hooked at their joints
    smear: float = 0.0  # the streak left behind the claws
    fray: float = 0.0  # the cloth come apart into threads, 0..1
    wisps: float = 0.0  # what rises off it once it is down, 0..1
    # Filled in by the springs (`_clip`) and the frames before this one.
    hood: tuple = (0.0, 0.0)
    cuff: float = math.pi / 2
    trail: tuple = ()
    chains: np.ndarray | None = None


class Body(Canvas):
    """A frame whose eye lights the cloth round it, in a few dithered steps
    so it stays pixel art, and that can come apart into threads from the
    hood down, each column unravelling at its own rate."""

    def __init__(self, *, size, style=None, glows=None, fray=0.0):
        super().__init__(size=size, style=style)
        self.glows = [] if glows is None else glows
        self.fray = fray

    def render(self):
        img, em = as_pixels(super().render())
        if self.glows:
            light = np.zeros(self.alpha.shape)
            for x, y, strength, reach in self.glows:
                light += strength * np.exp(
                    -((space.geometry.xx - x) ** 2 + (space.geometry.yy - y) ** 2)
                    / reach**2
                )
            light = np.clip(light + space.geometry.bayer * 0.12, 0, 0.62)
            light = np.floor(light / 0.14) * 0.14
            lit = self.alpha & ~em & (light > 0)
            rgb = img[..., :3].astype(np.float64)
            rgb[lit] = rgb[lit] * (1 - light[lit, None]) + GLOW * light[lit, None]
            img[..., :3] = np.clip(rgb, 0, 255).astype(np.uint8)
        if self.fray > 0:
            rows = np.nonzero((img[..., 3] > 0).any(axis=1))[0]
            if len(rows):
                y0, y1 = rows.min(), rows.max() + 1
                v = (space.geometry.yy - y0) / max(1, y1 - y0)
                threads = np.random.default_rng(11).random(space.width) - 0.5
                v = v + 0.35 * threads[None, :] + 0.5 * space.geometry.bayer
                gone = v < self.fray * 1.9 - 0.45
                img[gone] = 0
                em = em & ~gone
        return Frame(img, em)


def _half(dy):
    """The cloth's half-width `dy` of the way down from the hood's point to
    the hem: a cone with a little shoulder to it."""
    return HALF * (1 - (1 - dy) ** 1.6)


def _bump(dy, at, width):
    return math.exp(-(((dy - at) / width) ** 2))


def _span(p: Pose):
    hem = HEM - p.lift
    return hem, hem - (HEM - TOP) * p.squash


def _at(p: Pose, dy, off):
    """A point of the cloth `dy` of the way down and `off` px across from
    its axis. Everything above the hem leans with its height, so tipping the
    hood carries the cloth with it instead of shearing it off the fringe,
    and the point itself is carried further by its spring and its droop."""
    hem, top = _span(p)
    up = 1 - dy
    bend = up**2.2
    x = (
        p.mid
        + off * p.width * math.copysign(max(0.3, abs(p.turn)), p.turn)
        + p.lean * up
    )
    x += (p.hood[0] + 11.0 * p.droop) * bend
    y = top + (hem - top) * dy + (p.hood[1] + 9.0 * p.droop * p.squash) * bend
    return x, y


def _outline(p: Pose):
    """The cone, point by point: the front edge down, the back edge up."""
    front, back = [], []
    for dy in (0, 0.04, 0.1, 0.18, 0.27, 0.37, 0.47, 0.57, 0.67, 0.77, 0.86, 0.93, 1.0):
        w = _half(dy)
        f = w + 3.5 * p.bulge * _bump(dy, 0.40, 0.1)
        f -= 5.0 * p.dent * _bump(dy, 0.48, 0.16) + 2.0 * p.bunch * _bump(
            dy, 0.62, 0.15
        )
        b = (
            w
            + 2.5 * p.bunch * _bump(dy, 0.8, 0.14)
            + 1.5 * p.dent * _bump(dy, 0.5, 0.2)
        )
        front.append(_at(p, dy, f * (1 if dy else 0)))
        back.append(_at(p, dy, -b * (1 if dy else 0)))
    return front + back[::-1]


def _strip_targets(p: Pose) -> np.ndarray:
    """Where each strip's links want to be: rooted inside the cloth, falling
    to its tip, with the waves of the pose run down it."""
    hem, top = _span(p)
    lowest = min(FLOOR - 1.0, FLOOR - HOVER - p.lift)
    out = np.zeros((len(HEM_STRIPS), LINKS + 1, 2))
    for j, (dx, length, _, behind) in enumerate(HEM_STRIPS):
        # How far up it roots follows the cone's own taper — an outer strip
        # rooted as deep as a middle one would stand out past the cloth and
        # the thing would read as a mushroom.
        depth = ROOT * (1.0 - (abs(dx) / HALF) ** 2) * p.squash
        rx, ry = _at(p, 1 - depth / max(1.0, hem - top), dx)
        tx = rx + dx * p.turn * (0.45 + p.spread * 0.06) + p.swing
        ty = min(lowest, hem + length * p.squash * p.strip_len)
        side = math.pi if behind else 0.0
        for k in range(LINKS + 1):
            s = k / LINKS
            x = rx + (tx - rx) * s + dx * 0.05 * math.sin(math.pi * s)
            x += (
                p.swim
                * s**1.3
                * math.sin(math.tau * p.clock - s * 2.4 + j * 1.9 + side)
            )
            x += p.whirl * s * math.sin(p.spin + j * 0.8)
            out[j, k] = (x, min(ry + (ty - ry) * s, lowest))
    return out


def _hand(p: Pose):
    """The arm out of the cloth: shoulder, elbow, wrist, and each claw as
    its knuckle and its tip."""
    ext = max(0.0, min(1.0, p.claw))
    sx, sy = _at(p, 0.40, _half(0.40) - 3.0 + 2.5 * p.bulge)
    a1, a2 = 11.0 * ext, (12.0 + p.reach) * ext
    ex, ey = sx + math.cos(p.arm) * a1, sy + math.sin(p.arm) * a1
    fa = p.arm + p.bend
    wx, wy = ex + math.cos(fa) * a2, ey + math.sin(fa) * a2
    claws = []
    for k in (-1, 0, 1):
        a0 = fa + k * (0.16 + 0.34 * p.splay)
        seg = (4.0 + (1.0 if k == 0 else 0.0)) * ext
        kx, ky = wx + math.cos(a0) * seg, wy + math.sin(a0) * seg
        a1_ = a0 + p.curl * 0.9
        claws.append(((kx, ky), (kx + math.cos(a1_) * seg, ky + math.sin(a1_) * seg)))
    return (sx, sy), (ex, ey), (wx, wy), claws


def _tube(points, radii) -> Shape:
    """A tapered tube along `points`, lit round across its width and never
    across its joints: each pixel takes the link it lies deepest inside, so
    no link's end shows as a ring on the next."""
    shape = (space.height, space.width)
    mask = np.zeros(shape, dtype=bool)
    depth = np.full(shape, np.inf)
    normal = np.zeros((3, *shape))
    for k in range(len(points) - 1):
        link = space.geometry.capsule(points[k], points[k + 1], radii[k], radii[k + 1])
        assert link.n is not None  # a capsule is always rounded
        d = np.where(link.mask, np.hypot(link.n[0], link.n[1]), np.inf)
        deeper = d < depth
        normal = np.where(deeper[None], link.n, normal)
        depth = np.minimum(depth, d)
        mask |= link.mask
    return Shape(mask, normal)


def draw(p: Pose) -> Canvas:
    f = Body(
        size=space.size,
        style=Style(rim=RIM, rim_strength=RIM_STRENGTH, outline=OUTLINE),
        fray=p.fray,
    )
    chains = p.chains if p.chains is not None else _strip_targets(p)
    thin = 0.35 + 0.65 * abs(p.turn)

    def strip(j, mat, group):
        width = HEM_STRIPS[j][2] * thin
        radii = [width * (1 - s) + 0.9 * s for s in np.arange(LINKS + 1) / LINKS]
        f.draw(_tube(chains[j], radii), mat, group=group, light_bias=HEM_BIAS)

    for j, strip_spec in enumerate(HEM_STRIPS):
        if strip_spec[3]:
            strip(j, SHADE_DEEP_THIN, "far_hem")

    # --- the cloth ----------------------------------------------------------
    body = space.geometry.poly(_outline(p), normal=(-0.18, -0.3, 1), bulge=0.62)
    f.draw(body, SHADE, group="body")
    if abs(p.turn) > 0.3:
        # Each fold runs from the shoulder into a gap of the hem, so the
        # cone and the fringe read as one cloth; the light catches the ridge
        # on its upper-left side.
        for u, dy, gap in FOLDS:
            a = _at(p, dy, u * _half(dy))
            m = _at(p, (dy + 1) / 2 + 0.06, u * _half(dy) * 0.5 + gap * 0.6)
            e = _at(p, 0.985, gap)
            e = (e[0] + p.swing * 0.25, e[1])
            f.ribbon(
                [a, m, e], [0.5, 1.6, 2.4], SHADE_DEEP, group="body", clip=body.mask
            )
            ridge = [(x - 1.6, y) for x, y in (a, m, e)]
            f.ribbon(
                ridge,
                [0.4, 0.9, 1.2],
                SHADE,
                group="body",
                clip=body.mask,
                light_bias=0.22,
            )

    # --- the hem in front, drawn as part of the body ------------------------
    # Its own group would have the renderer line every strip against the
    # cone, which is exactly the seam across the middle this is meant to be
    # rid of: the cloth is one piece, so it is drawn as one.
    for j, strip_spec in enumerate(HEM_STRIPS):
        if not strip_spec[3]:
            strip(j, SHADE_THIN, "body")

    # --- the arm: torn out of the cloth, so it is drawn over it -------------
    if p.claw > 0.05:
        shoulder, elbow, wrist, claws = _hand(p)
        if p.smear > 0.05 and p.trail:
            # The streak behind the sweep: where the wrist and every claw
            # tip were across the frame, thinning toward the oldest.
            wrists = [h[2] for h in p.trail] + [wrist]
            n = len(wrists)
            f.ribbon(
                wrists,
                [1.0 + 3.5 * p.smear * i / (n - 1) for i in range(n)],
                SHADE_DEEP_THIN,
                group="smear",
                lines=False,
            )
            for c in range(3):
                tips = [h[3][c][1] for h in p.trail] + [claws[c][1]]
                for i in range(n - 1):
                    r0 = 0.3 + 0.5 * p.smear * i / (n - 1)
                    r1 = 0.3 + 0.5 * p.smear * (i + 1) / (n - 1)
                    f.capsule(
                        tips[i],
                        tips[i + 1],
                        r0,
                        SMEAR,
                        end_radius=r1,
                        group="smear",
                        lines=False,
                    )
        ext = max(0.4, min(1.0, p.claw))
        mid_arm = ((shoulder[0] + elbow[0]) / 2, (shoulder[1] + elbow[1]) / 2)
        f.ribbon(
            [shoulder, mid_arm, elbow],
            [8.5 * ext, 7.5 * ext, 6.5 * ext],
            SHADE,
            group="arm",
        )
        # The torn cuff, hanging off the elbow and trailing the swing.
        for da, length in ((-0.35, 5.0), (0.3, 4.0)):
            a = p.cuff + da
            tip = (
                elbow[0] + math.cos(a) * length * ext,
                elbow[1] + math.sin(a) * length * ext,
            )
            f.capsule(elbow, tip, 1.4, SHADE_THIN, end_radius=0.5, group="arm")
        f.ribbon([elbow, wrist], [4.4 * ext, 3.2 * ext], SHADE, group="arm")
        # Three jointed claws off the wrist, the only pale thing it owns.
        f.capsule(wrist, wrist, 1.9 * ext, BONE, group="claws", light_bias=-0.2)
        for knuckle, tip in claws:
            f.capsule(
                wrist,
                knuckle,
                1.2,
                BONE,
                end_radius=1.0,
                group="claws",
                light_bias=-0.2,
            )
            f.capsule(
                knuckle, tip, 1.0, BONE, end_radius=0.45, group="claws", light_bias=-0.1
            )

    # --- the slot where a face would be, and the one eye standing in it ----
    if p.turn > 0.3:
        ex, ey = _at(p, 0.42, 2.0)
        sq = p.squash
        slot = space.geometry.capsule(
            (ex, ey - 9 * sq), (ex, ey + 8 * sq), max(1.2, 2.6 * p.turn)
        )
        if sq > 0.55:
            f.draw(slot, VOID, group="body", clip=body.mask, lines=False)
        if p.eye > 0.02:
            half = 6.0 * min(p.eye, 1.0) * sq
            r = max(0.5, (0.9 + 0.5 * min(p.eye, 1.6)) * p.narrow * p.turn)
            outer = space.geometry.capsule((ex, ey - half), (ex, ey + half), r)
            f.draw(
                outer,
                EYE,
                group="eye",
                clip=slot.mask if p.eye <= 1.0 else None,
                lines=False,
            )
            if p.eye > 0.3:
                cx, cy = ex + p.look[0] * 0.8, ey + p.look[1] * sq
                core_half = 1.6 * min(p.eye, 1.3)
                core = space.geometry.capsule(
                    (cx, cy - core_half), (cx, cy + core_half), 0.75
                )
                f.draw(core, EYE_HOT, group="eye", clip=outer.mask, lines=False)
            f.glows.append(
                (ex, ey, 0.32 * p.glow * min(p.eye, 1.5), 6.5 + 2.0 * p.glow)
            )

    # --- what rises off it once it is down ---------------------------------
    if 0.0 < p.wisps < 1.0:
        for j, (dx, rate, drift) in enumerate(
            ((-8.0, 1.0, -2.0), (1.0, 0.8, 1.5), (9.0, 1.15, 3.0))
        ):
            k = min(1.0, p.wisps * rate)
            if k >= 1.0:
                continue
            x = p.mid + dx + drift * k + 1.2 * math.sin(k * 7 + j)
            y = FLOOR - 6 - 34 * k - 3 * j
            r = 1.1 * (1 - k)
            if r > 0.3:
                f.capsule(
                    (x, y),
                    (x - 0.6, y + 4 * (1 - k) + 1),
                    r,
                    WISP,
                    end_radius=0.4,
                    outline=False,
                )
    return f


# What a key leaves out is carried from the key before it, and the first key
# of a clip from this.
REST = dict(
    mid=0.0,
    lift=1.6,
    lean=0.0,
    squash=1.0,
    width=1.0,
    spin=0.0,
    bunch=0.0,
    dent=0.0,
    bulge=0.0,
    droop=0.0,
    swing=0.0,
    spread=0.0,
    strip_len=1.0,
    whirl=0.0,
    eye=0.92,
    narrow=1.0,
    glow=1.0,
    look_x=0.8,
    look_y=0.0,
    claw=0.0,
    arm=-0.6,
    bend=1.0,
    reach=0.0,
    splay=0.3,
    curl=0.7,
    smear=0.0,
    fray=0.0,
)


def _track(keys, x):
    """The keyed values at frame position `x`, eased between keys: a key
    that carries on in the same direction is flowed through, one that turns
    back is held, so nothing overshoots a key it was not given."""
    full, cur = [], dict(REST)
    for fx, k in keys:
        cur = {**cur, **k}
        full.append((fx, cur))
    xs = [fx for fx, _ in full]
    if x <= xs[0]:
        return full[0][1]
    if x >= xs[-1]:
        return full[-1][1]
    i = max(n for n in range(len(xs) - 1) if xs[n] <= x)
    h = xs[i + 1] - xs[i]
    u = (x - xs[i]) / h
    h00, h10 = 2 * u**3 - 3 * u**2 + 1, u**3 - 2 * u**2 + u
    h01, h11 = -2 * u**3 + 3 * u**2, u**3 - u**2
    out = {}
    for name in REST:
        v = [d[name] for _, d in full]

        def slope(m):
            if m == 0 or m == len(xs) - 1 or (v[m] - v[m - 1]) * (v[m + 1] - v[m]) <= 0:
                return 0.0
            return (v[m + 1] - v[m - 1]) / (xs[m + 1] - xs[m - 1])

        out[name] = (
            h00 * v[i] + h10 * h * slope(i) + h01 * v[i + 1] + h11 * h * slope(i + 1)
        )
    return out


def _pose(k, **extra) -> Pose:
    names = {n: k[n] for n in REST if n not in ("mid", "spin", "look_x", "look_y")}
    return Pose(
        mid=MID + k["mid"],
        spin=k["spin"],
        turn=math.cos(k["spin"]),
        look=(k["look_x"], k["look_y"]),
        **names,
        **extra,
    )


# The attack, on the frames it is drawn on. Up to STRIKE is the telegraph:
# the cloth swells, the sleeve tears out, the arm winds up over the hood
# while the body pulls back, gathers and rises, holds, then the rake down
# through the smear. After it: the carry past, the settle, the claws away.
ATTACK = (
    (0, {}),
    (
        2,
        dict(
            bulge=1.0, squash=0.97, width=1.03, lean=-1.0, eye=1.0, narrow=0.7, lift=2.0
        ),
    ),
    (3.5, dict(claw=0.45, bulge=0.5, arm=-0.9, bend=1.3, splay=0.2, curl=1.0)),
    (
        6,
        dict(
            claw=1.0,
            arm=-2.0,
            bend=0.8,
            reach=2.0,
            splay=1.0,
            curl=0.2,
            lean=-5.0,
            squash=0.93,
            width=1.06,
            lift=6.0,
            swing=3.0,
            narrow=0.35,
            eye=1.1,
            glow=1.4,
            bulge=0.0,
        ),
    ),
    (8, dict(arm=-2.15, lean=-5.5, squash=0.92, narrow=0.3, eye=1.2)),
    (
        9,
        dict(
            arm=-0.6,
            bend=0.25,
            reach=8.0,
            lean=3.0,
            squash=1.05,
            width=0.97,
            lift=3.0,
            splay=0.7,
            narrow=1.0,
            eye=1.5,
            glow=2.0,
            smear=1.0,
            swing=-2.0,
        ),
    ),
    (
        10,
        dict(
            arm=0.75,
            bend=0.15,
            reach=11.0,
            lean=7.0,
            squash=1.07,
            lift=1.0,
            swing=-6.0,
            splay=0.1,
            curl=1.1,
            eye=1.7,
            narrow=1.3,
            glow=2.2,
            smear=0.6,
        ),
    ),
    (
        12,
        dict(
            arm=1.15,
            bend=0.3,
            reach=10.0,
            lean=8.0,
            squash=1.03,
            lift=0.5,
            eye=1.5,
            smear=0.0,
        ),
    ),
    (14, dict(arm=0.95, bend=0.5, reach=7.0, lean=5.0, squash=0.99, swing=-3.0)),
    (
        17,
        dict(
            claw=0.7,
            arm=0.6,
            bend=1.0,
            reach=3.0,
            lean=2.0,
            eye=1.1,
            narrow=1.0,
            glow=1.2,
            curl=0.9,
            lift=1.4,
            squash=1.0,
            swing=0.0,
        ),
    ),
    (
        20,
        dict(
            claw=0.25,
            arm=0.2,
            bend=1.4,
            lean=0.0,
            bulge=0.4,
            lift=2.0,
            eye=0.95,
            glow=1.0,
        ),
    ),
    (23, dict(claw=0.0, bulge=0.0, lift=1.6)),
)
# The blink, to the frame it is gone on: a crouch, then the turn winding up
# into a spin as it stretches into a sliver and unravels from the hood down.
BLINK_OUT = (
    (0, {}),
    (
        3,
        dict(
            squash=0.9, width=1.08, lift=0.6, lean=-2.0, eye=1.15, narrow=0.45, glow=1.5
        ),
    ),
    (
        6,
        dict(
            squash=1.0,
            width=0.95,
            lift=2.5,
            spin=0.5 * math.pi,
            whirl=2.0,
            strip_len=1.1,
            lean=0.0,
        ),
    ),
    (
        9,
        dict(
            squash=1.18,
            width=0.7,
            lift=5.5,
            spin=1.8 * math.pi,
            whirl=5.0,
            strip_len=1.3,
            fray=0.15,
        ),
    ),
    (
        12,
        dict(
            squash=1.35,
            width=0.42,
            lift=9.0,
            spin=3.5 * math.pi,
            whirl=7.0,
            strip_len=1.55,
            fray=1.0,
            eye=1.3,
        ),
    ),
)
# And back: the threads wind together from the hem up, the spin runs down,
# and it lands with a squash and the eye flaring open.
BLINK_IN = (
    (
        12,
        dict(
            squash=1.3,
            width=0.45,
            lift=9.0,
            spin=-2.5 * math.pi,
            fray=1.0,
            strip_len=1.5,
            whirl=6.0,
            eye=0.0,
            glow=0.0,
            lean=0.0,
            narrow=1.0,
        ),
    ),
    (
        14,
        dict(
            squash=1.15,
            width=0.7,
            lift=5.0,
            spin=-0.9 * math.pi,
            fray=0.55,
            whirl=3.0,
            strip_len=1.25,
        ),
    ),
    (
        16,
        dict(
            squash=0.9,
            width=1.1,
            lift=0.5,
            spin=0.0,
            fray=0.0,
            whirl=0.5,
            strip_len=1.0,
            eye=1.4,
            narrow=1.3,
            glow=1.6,
        ),
    ),
    (
        18,
        dict(
            squash=1.04, width=0.98, lift=2.2, eye=1.0, narrow=1.0, glow=1.1, whirl=0.0
        ),
    ),
    (19, dict(squash=1.0, width=1.0, lift=1.6, eye=0.92, glow=1.0)),
)
# Dead: struck, the eye stutters out, the hood folds over, then the empty
# cloth drops onto the floor it never stood on, spills and settles.
DEAD = (
    (0, dict(eye=1.5, narrow=1.4, glow=1.6)),
    (1, dict(mid=-2.5, lean=-4.0, lift=3.0, eye=0.2, dent=0.8, glow=0.6)),
    (2, dict(eye=1.1, glow=1.0, dent=0.4)),
    (3, dict(eye=0.15, glow=0.3, lean=-3.5)),
    (4, dict(eye=0.6, glow=0.5)),
    (
        6,
        dict(eye=0.0, glow=0.0, droop=0.35, lean=-1.0, dent=0.0, lift=3.5, squash=1.02),
    ),
    (
        9,
        dict(
            droop=0.8, squash=0.7, width=1.12, lift=0.0, mid=-1.0, lean=1.0, spread=3.0
        ),
    ),
    (
        12,
        dict(
            droop=1.0,
            squash=0.32,
            width=1.38,
            lift=-10.0,
            spread=9.0,
            swing=4.0,
            strip_len=2.2,
        ),
    ),
    (14, dict(squash=0.38, width=1.32)),
    (16, dict(squash=0.3, width=1.4, spread=10.0)),
    (23, {}),
)


def _plateau(t, start, end, ramp=0.03):
    return smooth((t - start) / ramp) * (1 - smooth((t - end) / ramp))


def key(clip: str, x: float) -> Pose:
    """The pose at frame position `x` (fractional between frames), before
    the springs have been run."""
    frames = CLIPS[clip][0]
    t = (x % frames) / frames
    if clip == "idle":
        # Two and three turns over the slow one, so it never quite repeats
        # within the loop: it breathes (taller and narrower, then shorter and
        # wider), drifts on a lagging rise, and its eye glances up, blinks
        # and twitches back once a loop.
        breath = wave(t, 1)
        k = dict(REST)
        k.update(
            mid=1.6 * wave(t, 1, 0.35) + 0.5 * wave(t, 2, 0.1),
            lift=1.6 + 1.4 * wave(t, 1, 0.12) + 0.4 * wave(t, 3, 0.3),
            lean=1.2 * wave(t, 1, 0.6),
            squash=1.0 + 0.025 * breath,
            width=1.0 - 0.02 * breath,
            swing=1.5 * wave(t, 1, 0.45),
            eye=(0.9 + 0.08 * wave(t, 2)) * (1 - smooth(1.6 * pulse(t, 0.63, 0.05))),
            narrow=1.0 - 0.3 * pulse(t, 0.36, 0.03),
            look_x=0.8 - 1.6 * _plateau(t, 0.82, 0.88),
            look_y=-2.0 * _plateau(t, 0.18, 0.32),
        )
        return _pose(k, swim=1.6, clock=2 * t)
    if clip == "walk":
        # No legs: it leans into a surge of a drift, the side it moves to
        # bunched, the hem streaming behind on the air it pushes through.
        surge = ease_wave(t, 1)
        k = dict(REST)
        k.update(
            mid=1.2 * wave(t, 1, -0.1),
            lift=5.0 + 2.4 * wave(t, 1, 0.15),
            lean=6.5 + 2.0 * surge,
            squash=1.0 - 0.02 * surge,
            width=1.0 + 0.02 * surge,
            bunch=0.7 + 0.3 * surge,
            swing=-8.5 + 3.0 * wave(t, 1, -0.12),
            spread=-1.0,
            strip_len=1.05,
            eye=0.95,
            narrow=0.9,
            look_x=1.0,
        )
        return _pose(k, swim=2.2, clock=2 * t, wind=-90.0)
    if clip == "attack":
        return _pose(_track(ATTACK, x))
    if clip == "blink":
        if x <= BLINK_STRIKE:
            return _pose(_track(BLINK_OUT, x))
        return _pose(_track(BLINK_IN, x))
    if clip == "hurt":
        # The blow lands at full strength on the first frame and rings out:
        # the front dented, the body knocked back and up, the eye squeezed
        # shut and stuttering back on. The hem's whip is the springs'.
        r = math.exp(-x / 1.6) * math.cos(x * 0.9)
        n = min(frames - 1, int(x))
        k = dict(REST)
        k.update(
            mid=-2.5 * r,
            lean=-4.0 * r,
            dent=max(0.0, r),
            squash=1.0 - 0.07 * r,
            width=1.0 + 0.06 * r,
            lift=1.6 + 2.5 * r,
            eye=(0.05, 0.1, 0.9, 0.25, 0.85, 0.95)[n],
            narrow=1.3,
            glow=(2.0, 0.6, 1.4, 0.5, 1.2, 1.0)[n],
            look_x=-0.8 if n < 3 else 0.8,
        )
        return _pose(k)
    return _pose(_track(DEAD, x), wisps=max(0.0, (x - 12) / 11))


def _durations(clip):
    frames, fps, _ = CLIPS[clip]
    windup = {
        "attack": (STRIKE, WINDUP_S),
        "blink": (BLINK_STRIKE, BLINK_WINDUP_S),
    }.get(clip)
    return [
        windup[1] / windup[0] if windup and i < windup[0] else 1 / fps
        for i in range(frames)
    ]


@cache
def _clip(clip: str) -> tuple[Pose, ...]:
    """Every frame of a clip with the hem and the hood run on their springs,
    at the pace the game plays it."""
    frames, _, loops = CLIPS[clip]
    durations = _durations(clip)
    first = key(clip, 0) if loops else key("idle", 0)
    pos = _strip_targets(first)
    vel = np.zeros_like(pos)
    hood = np.array(_at(first, 0, 0))
    hood_vel = np.zeros(2)
    s = np.arange(LINKS + 1) / LINKS
    omega = (OMEGA_ROOT * (OMEGA_TIP / OMEGA_ROOT) ** s)[None, :, None]
    on_floor = np.array([0.7, 0.0])

    def run(p, seconds):
        nonlocal hood_vel
        target = _strip_targets(p)
        seg = np.linalg.norm(np.diff(target, axis=1), axis=2) * 1.1
        wind = np.array([p.wind, 0.0])[None, None, :] * s[None, :, None]
        point = np.array(_at(p, 0, 0))
        steps = max(1, round(seconds / STEP_S))
        dt = seconds / steps
        for _ in range(steps):
            vel[:] += (
                omega**2 * (target - pos) - 2 * DAMPING * omega * vel + wind
            ) * dt
            pos[:] += vel * dt
            pos[:, 0], vel[:, 0] = target[:, 0], 0.0
            # The cloth gives a little but does not stretch: a link that
            # has been left behind is dragged along by the one above it.
            for k in range(1, LINKS + 1):
                d = pos[:, k] - pos[:, k - 1]
                length = np.linalg.norm(d, axis=1)
                over = length > seg[:, k - 1]
                if over.any():
                    pos[over, k] = (
                        pos[over, k - 1]
                        + d[over] / length[over, None] * seg[over, k - 1, None]
                    )
            down = pos[..., 1] > FLOOR - 1
            if down.any():
                pos[..., 1] = np.minimum(pos[..., 1], FLOOR - 1)
                vel[down] = vel[down] * on_floor
            hood_vel += (
                HOOD_OMEGA**2 * (point - hood)
                - 2 * HOOD_DAMPING * HOOD_OMEGA * hood_vel
            ) * dt
            hood[:] += hood_vel * dt

    if not loops:
        run(first, 0.8)
    laps = 3 if loops else 1
    starts = np.concatenate([[0.0], np.cumsum(durations)])
    out = []
    for lap in range(laps):
        for i in range(frames):
            if lap == laps - 1:
                p = key(clip, i)
                lag = np.clip(hood - np.array(_at(p, 0, 0)), -HOOD_SLACK, HOOD_SLACK)
                extra: dict[str, Any] = dict(chains=pos.copy(), hood=tuple(lag))
                if p.claw > 0.05:
                    # The cuff hangs and trails the wrist; the smear is where
                    # the hand was across the frame before this one.
                    before = key(clip, max(0.0, i - 0.5))
                    wx, wy = _hand(p)[2]
                    bx, by = _hand(before)[2]
                    extra["cuff"] = math.atan2(3.0 - (wy - by) * 0.6, -(wx - bx) * 0.6)
                    if p.smear > 0.05:
                        extra["trail"] = tuple(
                            _hand(key(clip, max(0.0, i - d)))
                            for d in (0.6, 0.45, 0.3, 0.15)
                        )
                out.append(replace(p, **extra))
            sub = 4
            for q in range(sub):
                x = i + (q + 0.5) / sub
                if not loops:
                    x = min(x, frames - 1)
                run(key(clip, x), (starts[i + 1] - starts[i]) / sub)
    return tuple(out)


def pose_at(clip: str, i: int) -> Pose:
    """The pose of frame `i` of `clip`."""
    return _clip(clip)[i]


# What the lineup preview shows.
FRAMES, FPS = CLIPS["idle"][0], CLIPS["idle"][1]


def frame(t: float) -> Canvas:
    return draw(pose_at("idle", round(t * FRAMES) % FRAMES))
