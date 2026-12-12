"""A — The Inkclaw.

Chapter 6's ground hunter: a mantis-cricket folded out of one white sheet,
long and low on thin creased legs, holding forward a pair of saw-toothed
mandibles whose ends have been dipped in ink like a brush.

- the body is origami, not a lump: every plane is one flat tone with a crisp
  crease between it and the next, so it reads as folded paper. A thick black
  outline cuts it out of the white room;
- black ink is its only accent: the soaked ends of the mandibles, an eye,
  a stain in the deepest creases. It never drips: the ink belongs to the
  attack;
- the silhouette points forward: the mandibles, the snout and the folded
  wing laid along its back all run the way it comes, the big hind leg cocked
  above the body behind.

Its idle is a sheet in a draft. Nothing squashes: the abdomen hinges at the
waist and lifts like a page, the wing along its back ripples from root to tip
and once a loop turns edge-on to a sliver and back, the back corner of the
abdomen curls and flicks, the feelers trail like paper strips, and the
mandibles scissor once on their hinge.

It walks on a skitter of alternating tripods, every leg hinging at its folds
while the wing and feelers trail. It attacks by rearing back onto its hind
thigh, jaws spread and the ink climbing up them (the telegraph, held and
trembling), then lunges and snaps them shut, flinging a black crescent of ink
off the tips in front of it. Hurt buckles the abdomen on its middle crease
and springs it back; dead folds the legs flat at every hinge, creases the
abdomen up and tips the whole sheet over flat while the ink runs back up the
mandibles and out onto the floor.

Drawn at the hero's 68 px to the H, feet on the bottom row, facing right.
The module is self-contained (palette and preview included) while Chapter 6's
designs are concepts.
"""

from __future__ import annotations

import math
from dataclasses import dataclass, fields, replace
from pathlib import Path

import numpy as np

from art.joints import limb
from art.motion import ease_wave, pulse, smooth, wave
from tinyworld import Canvas, Frame, Material, Style

TITLE = "The Inkclaw"
HEIGHT_H = 0.9
PX_PER_H = 68.0
CELL = 192
FLOOR = CELL - 1
# The design is written with its floor on row 159; it is drawn this much
# lower, so the cell leaves room ahead of the jaws for the ink slash.
Y0 = CELL - 160

CLIPS = {
    "idle": (40, 20.0, True),
    "walk": (16, 24.0, True),
    "attack": (26, 24.0, False),
    "hurt": (6, 24.0, False),
    "dead": (30, 24.0, False),
}
# The mandibles snap shut and the ink slash leaves them on this frame: ten
# frames of rearing back with the jaws spread and the ink climbing, two of
# lunging.
STRIKE_FRAMES = {"attack": 12}

# --- palette ------------------------------------------------------------------

OUTLINE = "#0A0A0C"
CREASE = "#4A4A50"
STYLE = Style(outline=OUTLINE, rim="#FFFFFF", rim_strength=0.0)

# Folded white paper: flat tones, one per plane, picked by which way it faces.
PAPER = Material(
    ["#8A8A90", "#AAAAB0", "#C6C6CA", "#DCDCDD", "#ECECEA", "#F8F8F5"],
    line=CREASE,
    ambient=0.12,
    dither=0,
    rim=False,
)
# The far legs, a step into the shadow under the body.
PAPER_FAR = Material(
    ["#6E6E74", "#86868C", "#9C9CA2", "#B2B2B6", "#C4C4C7"],
    line="#3A3A40",
    ambient=0.12,
    dither=0,
    rim=False,
)
# Ink: near black, with a cold sheen where a bead catches the light.
INK = Material(
    ["#0A0A0C", "#121216", "#1C1C22"],
    line=OUTLINE,
    ambient=0.2,
    dither=0,
    rim=False,
    gloss=0.18,
    spec="#D8D8DE",
)
INK_FLAT = Material(["#0E0E11"], line=OUTLINE, ambient=1.0, dither=0, rim=False)
# Paper drinking ink: the grey bleed ahead of the soaked part.
BLEED = Material(["#5C5C63"], line=OUTLINE, ambient=1.0, dither=0, rim=False)

# The ground the previews stand on: the chapter's paper.
PREVIEW_BG = (249, 249, 249)
PREVIEW_FLOOR = (222, 222, 220)


class InkCanvas(Canvas):
    """A canvas whose outline is two pixels thick, so a white body still cuts
    out of a white room."""

    def render(self) -> Frame:
        frame = super().render()
        rgba = frame.rgba.copy()
        alpha = rgba[..., 3] > 0
        ring = alpha & ~self.alpha
        grow = np.zeros_like(ring)
        grow[1:] |= ring[:-1]
        grow[:-1] |= ring[1:]
        grow[:, 1:] |= ring[:, :-1]
        grow[:, :-1] |= ring[:, 1:]
        grow &= ~alpha
        rgba[grow, :3] = [10, 10, 12]
        rgba[grow, 3] = 255
        return Frame(rgba, frame.emissive)


# --- pose ---------------------------------------------------------------------


@dataclass
class Pose:
    """Where the Inkclaw is, in the terms the drawing uses."""

    t: float = 0.0  # phase through the loop, for the travelling ripples
    bob: float = 0.0  # the body up off its legs, in pixels
    tilt: float = 0.0  # the body's nose down (+), in radians
    lift: float = 0.0  # the abdomen hinged up at the waist, in radians
    wing: float = 0.0  # the wing's tip raised about its root, in radians
    turn: float = 0.35  # the wing turned on its spine; ~1.57 is edge-on
    ripple: float = 1.0  # how much the wing and feelers ripple
    curl: float = 0.6  # the abdomen's back corner folded up, in radians
    jaw: float = 0.0  # the mandibles opened on their hinge, in radians
    feeler: float = 0.0  # the feelers flicked up, 0 to 1
    # each foot off the floor and moved forward, in pixels: hind, middle,
    # front, as (lift, reach)
    near: tuple = ((0.0, 0.0), (0.0, 0.0), (0.0, 0.0))
    far: tuple = ((0.0, 0.0), (0.0, 0.0), (0.0, 0.0))
    jitter: tuple[float, float, float] = (0.0, 0.0, 0.0)  # a rustle
    dx: float = 0.0  # the whole insect moved forward, in pixels
    sink: float = 0.0  # the body lowered onto folding legs, in pixels
    fold: float = 0.0  # the abdomen buckled up on its middle crease, radians
    flat: float = 0.0  # the whole sheet tipped over to lie flat, 0 to 1
    wet: float = 0.0  # how far the ink has climbed back up the mandibles
    slash: float = -1.0  # the flung ink arc, 0 to 1 through its flight; <0 none
    stain: float = 0.0  # ink bled out onto the floor under the head, in pixels


def _mix(a: Pose, b: Pose, k: float) -> Pose:
    """A pose `k` of the way from `a` to `b`."""

    def lerp(x, y):
        if isinstance(x, tuple):
            return tuple(lerp(u, v) for u, v in zip(x, y))
        return x + (y - x) * k

    return Pose(
        **{
            fl.name: lerp(getattr(a, fl.name), getattr(b, fl.name))
            for fl in fields(Pose)
        }
    )


def _gait(u: float, phase: float, stride: float, lift: float):
    """One leg skittering at `u` through its step: a quick swing forward off
    the floor for the first third, a push back along it for the rest.
    Returns (lift, reach)."""
    v = (u + phase) % 1.0
    if v < 1 / 3:
        k = v * 3
        return lift * math.sin(math.pi * k), stride * (2 * smooth(k) - 1)
    return 0.0, stride * (1 - 2 * (v - 1 / 3) * 1.5)


def _rustle(i: int, k: int) -> float:
    """A small fixed pseudo-random value in -1..1 for frame `i`, channel `k`."""
    return math.sin(i * 12.9898 + k * 78.233) * 43758.5453 % 1.0 * 2 - 1


def pose_at(clip: str, i: int) -> Pose:
    n, _, loops = CLIPS[clip]
    t = i / n if loops else i / max(1, n - 1)
    if clip != "idle":
        return _moves(clip, i, n, t)
    # The breath: the abdomen lifts at the waist like a page caught by a
    # draft, and the wing along its back follows a beat late, further.
    breath = 0.5 + 0.5 * ease_wave(t, 1)
    late = 0.5 + 0.5 * ease_wave(t, 1, -0.1)
    # Once a loop the wing turns on its spine until it is a sliver, and
    # falls back past where it was before settling.
    k = t - 0.42
    spin = smooth(pulse(t, 0.47, 0.11))
    settle = -0.25 * math.sin(math.tau * max(0.0, min(1.0, k / 0.32))) * (k > 0.05)
    # The back corner flicks twice in a quick double, then lies back.
    flick = smooth(pulse(t, 0.2, 0.05)) + 0.7 * smooth(pulse(t, 0.3, 0.05))
    # The mandibles scissor open and shut once.
    jaw = 0.07 * smooth(pulse(t, 0.82, 0.12))
    return Pose(
        t=t,
        bob=round(0.7 * wave(t, 1, 0.05)),
        tilt=-0.012 * breath,
        lift=0.045 * breath,
        wing=0.02 + 0.05 * late + 0.02 * spin,
        turn=0.35 + 1.25 * spin + settle * (1 - spin),
        ripple=0.6 + 0.4 * late + 0.6 * spin,
        curl=0.55 + 0.75 * flick,
        jaw=jaw,
        feeler=smooth(pulse(t, 0.12, 0.08)) + 0.6 * smooth(pulse(t, 0.7, 0.07)),
        near=((0.0, 0.0), (2.5 * smooth(pulse(t, 0.08, 0.06)), 1.0), (0.0, 0.0)),
        jitter=tuple(0.35 * _rustle(i, c) for c in range(3)),
    )


def _moves(clip: str, i: int, n: int, t: float) -> Pose:
    rest = replace(pose_at("idle", 0), t=t)
    jit = tuple(0.35 * _rustle(i, c) for c in range(3))
    if clip == "walk":
        # A skitter, two strides a loop on alternating tripods: near hind,
        # near front and far middle, then the rest. Every leg hinges at its
        # folds; the body rides level, ticking a pixel as each tripod lands,
        # while the wing and the feelers trail and ripple in the air it moves.
        u = 2 * t + 0.5 / n
        a = [_gait(u, 0.0, 3.5, 3.5), _gait(u, 0.5, 3.5, 3.5)]
        land = math.cos(math.tau * (2 * t - 0.1))
        return replace(
            rest,
            near=(a[0], a[1], a[0]),
            far=(a[1], a[0], a[1]),
            bob=round(0.6 * land),
            tilt=-0.01 + 0.012 * wave(t, 2, 0.15),
            lift=0.02 + 0.02 * wave(t, 2, -0.1),
            wing=0.04 + 0.03 * wave(t, 2, -0.25),
            turn=0.45 + 0.2 * wave(t, 2, -0.3),
            ripple=1.6,
            curl=0.7 + 0.3 * wave(t, 4),
            feeler=0.3 + 0.2 * wave(t, 2),
            jitter=jit,
        )
    s = STRIKE_FRAMES["attack"]
    if clip == "attack":
        # Rear: back onto the hind thigh, nose up, the mandibles spread wide
        # and the ink climbing up them, the wing flared to a sliver; held,
        # trembling. Then a lunge, the jaws snap shut on the strike frame and
        # fling the ink off their tips in an arc in front of it.
        reared = replace(
            rest,
            dx=-6.0,
            bob=-1.0,
            tilt=-0.16,
            lift=-0.06,
            wing=0.16,
            turn=1.3,
            ripple=0.4,
            curl=1.25,
            jaw=0.5,
            feeler=1.2,
            wet=0.22,
            near=((0.0, -2.0), (0.0, -2.0), (5.0, 4.0)),
            far=((0.0, -2.0), (0.0, -1.0), (4.0, 3.0)),
        )
        lunge = replace(
            rest,
            dx=9.0,
            bob=1.0,
            tilt=0.09,
            lift=0.05,
            wing=-0.03,
            turn=0.2,
            curl=0.4,
            jaw=-0.07,
            feeler=-0.4,
            wet=0.05,
            near=((0.0, -4.0), (1.5, 6.0), (0.0, 11.0)),
            far=((0.0, -3.0), (0.0, 7.0), (0.0, 10.0)),
        )
        if i < s - 4:
            q = _mix(rest, reared, smooth(i / (s - 4)))
        elif i < s - 2:
            # held at the top, trembling: the telegraph
            q = replace(
                reared, bob=reared.bob + (i % 2), jaw=reared.jaw + 0.03 * (i % 2)
            )
        elif i <= s:
            k = ((i - (s - 2)) / 2) ** 1.3
            q = _mix(reared, lunge, k)
        elif i <= s + 4:
            q = replace(lunge, tilt=lunge.tilt + 0.02 * (-1) ** i * (s + 5 - i) / 5)
        else:
            k = smooth((i - s - 4) / (n - 1 - s - 4))
            q = _mix(lunge, rest, k)
        q.slash = (i - s) / 6 if s <= i <= s + 6 else -1.0
        q.jitter = jit
        q.t = t
        return q
    if clip == "hurt":
        # Struck, the abdomen buckles on its middle crease and the whole sheet
        # jolts back; then it springs flat again, past and back, on the fold.
        e = (1 - t) ** 1.3
        spring = e * math.cos(math.pi * 2.2 * t)
        return replace(
            rest,
            dx=-4.0 * e,
            tilt=-0.08 * spring,
            fold=0.55 * spring,
            lift=-0.05 * spring,
            wing=0.12 * spring,
            turn=0.35 + 1.1 * e,
            curl=0.55 + 0.9 * e,
            jaw=0.3 * e,
            feeler=1.4 * e,
            near=((0.0, -2 * e), (2 * e, -1 * e), (3 * e, 2 * e)),
            jitter=jit,
        )
    # Dead: knocked back with the abdomen buckling, then the legs fold flat at
    # every hinge and the body comes down onto them, the abdomen creasing up
    # over the back; the whole sheet tips over to lie flat, and the ink runs
    # back up the mandibles and out onto the floor.
    hit = smooth(min(1.0, t / 0.12))
    give = smooth((t - 0.12) / 0.4)
    tip = smooth((t - 0.45) / 0.35)
    bleed = smooth((t - 0.3) / 0.7)
    bounce = 0.6 * math.sin(math.pi * min(1.0, max(0.0, (t - 0.8) / 0.12)))
    return replace(
        rest,
        dx=-4.0 * hit,
        sink=17.0 * give,
        tilt=-0.08 * hit * (1 - give) + 0.05 * give,
        fold=0.4 * hit * (1 - give) + 0.75 * give,
        lift=0.0,
        wing=0.1 * hit + 0.1 * give,
        turn=0.35 + 1.2 * hit + 1.0 * give,
        ripple=0.4 * (1 - give),
        curl=0.55 + 1.0 * hit,
        jaw=0.35 * hit + 0.1 * give,
        feeler=1.4 * hit + 0.6 * give,
        flat=0.7 * tip - 0.05 * bounce,
        wet=0.35 * bleed,
        stain=13.0 * bleed,
        near=((0.0, -16 * give), (0.0, -11 * give), (0.0, 12 * give)),
        far=((0.0, -13 * give), (0.0, 8 * give), (0.0, 9 * give)),
        jitter=(0.0, 0.0, 0.0),
    )


# --- drawing ------------------------------------------------------------------


def _turn(p, o, a):
    cs, sn = math.cos(a), math.sin(a)
    dx, dy = p[0] - o[0], p[1] - o[1]
    return (o[0] + dx * cs - dy * sn, o[1] + dx * sn + dy * cs)


def _normal(nx, ny, nz, a=0.0):
    """A facet's facing, turned in the picture plane with its part."""
    cs, sn = math.cos(a), math.sin(a)
    x, y = nx * cs - ny * sn, nx * sn + ny * cs
    length = math.sqrt(x * x + y * y + nz * nz)
    return (x / length, y / length, nz / length)


def _fan(f, center, ring, mat, name, a):
    """A faceted dome: one flat triangle from `center` to each edge of
    `ring`, each facing out the way its edge lies from the center."""
    cx, cy = center
    for k in range(len(ring)):
        p, q = ring[k], ring[(k + 1) % len(ring)]
        mx, my = (p[0] + q[0]) / 2 - cx, (p[1] + q[1]) / 2 - cy
        d = math.hypot(mx, my) or 1.0
        f.polygon(
            [center, p, q],
            mat,
            normal=_normal(0.75 * mx / d, 0.75 * my / d, 0.62, a),
            group=f"{name}_{k}",
        )


def _strip(f, a, b, w0, w1, mat, name):
    """A leg segment: a paper strip folded once along its length, so one
    half takes the light and the other does not."""
    dx, dy = b[0] - a[0], b[1] - a[1]
    d = math.hypot(dx, dy) or 1.0
    nx, ny = -dy / d, dx / d
    if ny > 0:  # the first half is the upper one
        nx, ny = -nx, -ny
    for side, part in ((1, "lit"), (-1, "shade")):
        f.polygon(
            [
                a,
                (a[0] + side * nx * w0 / 2, a[1] + side * ny * w0 / 2),
                (b[0] + side * nx * w1 / 2, b[1] + side * ny * w1 / 2),
                b,
            ],
            mat,
            normal=_normal(0.7 * side * nx, 0.7 * side * ny, 0.6),
            group=f"{name}_{part}",
        )


def _leg(f, hip, knee, foot, widths, mat, name, contour=False):
    """A folded leg: thigh, shin, and a needle foot on the floor. A near leg
    gets a `contour` of ink under it, so it reads in front of the body."""
    tw0, tw1, sw0, sw1 = widths
    if contour:
        f.capsule(
            hip,
            knee,
            tw0 / 2 + 1.0,
            INK_FLAT,
            end_radius=tw1 / 2 + 1.0,
            group=name + "_contour",
            outline=False,
        )
    _strip(f, hip, knee, tw0, tw1, mat, name + "_thigh")
    _strip(f, knee, foot, sw0, sw1, mat, name + "_shin")
    # the knee: a small pointed fold sticking out past the joint
    dx, dy = knee[0] - hip[0], knee[1] - hip[1]
    d = math.hypot(dx, dy) or 1.0
    tip = (knee[0] + dx / d * 2.6, knee[1] + dy / d * 2.6)
    nx, ny = -dy / d * tw1 * 0.6, dx / d * tw1 * 0.6
    f.polygon(
        [(knee[0] + nx, knee[1] + ny), tip, (knee[0] - nx, knee[1] - ny)],
        mat,
        normal=(0.2, -0.6, 0.77),
        group=name + "_knee",
    )


def _blade(f, root, angle, length, width, curve, name, wet):
    """A mandible: a long folded blade, saw teeth along its outer edge, its
    last stretch soaked black. Returns the tip."""
    ux, uy = math.cos(angle), math.sin(angle)
    # `px, py` points to the blade's outer edge (away from the other blade)
    px, py = (uy, -ux) if curve > 0 else (-uy, ux)
    steps = 14

    def spine(s):
        c = abs(curve) * s * s
        return (
            root[0] + ux * length * s - px * c,
            root[1] + uy * length * s - py * c,
        )

    def half(s):
        return max(0.35, width * 0.5 * (1 - s) ** 0.75)

    outer, inner, mid = [], [], []
    for j in range(steps + 1):
        s = j / steps
        x, y = spine(s)
        w = half(s)
        if j in (3, 5, 7, 9, 11):
            # a saw tooth: a sheer face toward the root, sloping out to here
            b = s - 0.055
            bx, by = spine(b)
            wb = half(b)
            outer.append((bx + px * wb, by + py * wb))
            outer.append((bx + px * (wb + 3.5), by + py * (wb + 3.5)))
        mid.append((x, y))
        inner.append((x - px * w, y - py * w))
        outer.append((x + px * w, y + py * w))
    tip = mid[-1]
    # the outer half faces up and out, the inner half down: one crease
    # runs the blade's length
    out_pts = [mid[0], *outer[:-1], tip, *reversed(mid[1:-1])]
    in_pts = [mid[0], *inner[:-1], tip, *reversed(mid[1:-1])]
    a = f.polygon(
        in_pts, PAPER, normal=_normal(-px * 0.6, -py * 0.6, 0.8), group=name + "_in"
    )
    b = f.polygon(
        out_pts, PAPER, normal=_normal(px * 0.7, py * 0.7, 0.7), group=name + "_out"
    )
    blade = a.mask | b.mask
    # The ink: the paper drinks it unevenly, a grey bleed ahead of the black,
    # the edge ragged, a streak run back along the crease.
    for s0, mat, part in ((wet - 0.09, BLEED, "bleed"), (wet, INK_FLAT, "ink")):
        front = []
        for j in range(7):
            v = j / 6
            ragged = 0.05 * math.sin(v * 9.0 + s0 * 13) + (0.05 if j == 3 else 0)
            s = s0 + ragged - (0.12 if j == 3 and part == "ink" else 0)
            x, y = spine(s)
            w = half(s) + 3.5
            front.append((x + px * w * (1 - 2 * v), y + py * w * (1 - 2 * v)))
        ex, ey = spine(1.02)
        far = [
            (ex - px * 5 + ux * 2, ey - py * 5 + uy * 2),
            (ex + px * 5 + ux * 2, ey + py * 5 + uy * 2),
        ]
        f.polygon(
            [*front, *far],
            mat,
            group=name + "_" + part,
            clip=blade,
            outline=False,
        )
    return tip


# The body sits this far below where its parts are written, on legs that
# fold to reach the floor.
DROP = 9.0


def _shin(knee, foot):
    """A shin's length at rest, from a knee written on the body to a foot."""
    return math.dist((knee[0], knee[1] + DROP), foot)


# Thigh lengths at rest (hip to knee as written), so a leg keeps them
# however the body moves.
REST_THIGH = {
    "far": [
        math.dist(h, k)
        for h, k in (
            ((106, 128), (120, 126)),
            ((92, 130), (100, 141)),
            ((76, 127), (55, 104)),
        )
    ],
    "near": [
        math.dist(h, k)
        for h, k in (
            ((80, 127), (64, 99)),
            ((96, 131), (91, 140)),
            ((110, 128), (125, 124)),
        )
    ],
}


def draw(q: Pose) -> Canvas:
    f = InkCanvas(size=(CELL, CELL), style=STYLE)
    floor = 158.5  # as written
    shift = -12.0  # the whole design left in its cell
    pivot = (88.0, 125.0)
    waist = (86.0, 121.0)
    crease = (73.0, 120.0)

    def world(p, tipped=True):
        """Into the cell: moved along, and tipped over toward the floor as
        the sheet falls flat (a plane turning away, not a squash)."""
        p = (p[0] + shift + q.dx, p[1] + Y0)
        return lay(p) if tipped else p

    def lay(p):
        ground = floor + Y0
        return (p[0], ground - (ground - p[1]) * (1 - q.flat))

    def at(x, y, tipped=True):
        """A point on the body (thorax and head): it tilts and bobs."""
        b = q.bob - q.sink
        p = _turn((x, y - b), (pivot[0], pivot[1] - b), q.tilt)
        return world((p[0], p[1] + DROP), tipped)

    def ab(x, y, tipped=True):
        """A point on the abdomen: it hinges at the waist, and its back half
        buckles up on the middle crease."""
        if x < crease[0]:
            x, y = _turn((x, y), crease, q.fold)
        return at(*_turn((x, y), waist, q.lift), tipped)

    ab_turn = q.tilt + q.lift

    def feeler(base, a0, curve, length, name, phase):
        """A feeler: a narrow strip of inked paper trailing in the draft, a
        ripple running out along it."""
        pts = [at(*base)]
        a = a0 - 0.5 * q.feeler
        for k in range(9):
            s = k / 8
            a += curve + 0.14 * q.ripple * s * wave(q.t, 2, phase - 0.35 * s)
            x, y = pts[-1]
            pts.append((x + length * math.cos(a), y + length * math.sin(a)))
        f.ribbon(
            pts,
            [1.5 - 0.9 * k / 9 for k in range(10)],
            INK_FLAT,
            group=name,
            outline=False,
            lines=False,
        )

    # --- the far feeler and far legs ------------------------------------------
    feeler((113.0, 112.0), -1.85, -0.14, 2.8, "feeler_far", 0.3)
    far_legs = (
        ((106, 128), (120, 126), (128, floor)),
        ((92, 130), (100, 141), (104, floor)),
        ((76, 127), (55, 104), (48, floor)),
    )
    widths = ((3.0, 2.4, 2.2, 0.9), (3.0, 2.4, 2.2, 0.9), (7.0, 3.4, 2.4, 0.9))
    for k, ((hip, knee, foot), w) in enumerate(zip(far_legs, widths)):
        # posed upright, then tipped over with the rest, so a leg lying down
        # foreshortens instead of standing up out of the flattened body
        h = ab(*hip, False) if k == 2 else at(*hip, False)
        lift, reach = q.far[2 - k]
        kn, ft = limb(
            h,
            at(knee[0] + reach * 0.4, knee[1] - lift * 0.6, False),
            world((foot[0] + reach, foot[1] - lift), False),
            REST_THIGH["far"][k],
            _shin(knee, foot),
        )
        h, kn, ft = lay(h), lay(kn), lay(ft)
        _leg(f, h, kn, ft, w, PAPER_FAR, f"far_leg_{k}")

    # --- the abdomen ------------------------------------------------------------
    # A long spindle folded in pleats: a ridge along its side, the top planes
    # turned to the light and the belly planes away, alternating a little
    # from pleat to pleat.
    xs = [86, 73, 60, 49]
    top = [113, 110, 110, 113]
    mid = [121, 120, 119, 118]
    bot = [131, 133, 131, 126]
    R = [ab(x, y) for x, y in zip(xs, top)]
    M = [ab(x, y) for x, y in zip(xs, mid)]
    B = [ab(x, y) for x, y in zip(xs, bot)]
    T = ab(36.0, 116.0)
    for i in range(3):
        s = 1 if i % 2 else -1
        f.polygon(
            [R[i], R[i + 1], M[i + 1], M[i]],
            PAPER,
            normal=_normal(0.22 * s, -0.62, 0.72, ab_turn),
            group=f"abd_top_{i}",
        )
        f.polygon(
            [M[i], M[i + 1], B[i + 1], B[i]],
            PAPER,
            normal=_normal(-0.2 * s, 0.55, 0.8, ab_turn),
            group=f"abd_low_{i}",
        )
    f.polygon(
        [R[3], T, M[3]],
        PAPER,
        normal=_normal(-0.4, -0.5, 0.75, ab_turn),
        group="tail_a",
    )
    f.polygon(
        [M[3], T, B[3]], PAPER, normal=_normal(-0.3, 0.6, 0.74, ab_turn), group="tail_b"
    )
    # The back corner: a dog-ear folded up off the top of the tail. It turns
    # on its crease, foreshortening, so a flick reads as paper.
    h0, h1 = ab(49, 113.5), ab(37, 115.5)
    ex, ey = h1[0] - h0[0], h1[1] - h0[1]
    el = math.hypot(ex, ey)
    px, py = ey / el, -ex / el  # up, off the crease
    c = math.cos(q.curl + 0.1 * q.jitter[0])
    corner = (h0[0] + ex * 0.35 + px * 9.0 * c, h0[1] + ey * 0.35 + py * 9.0 * c)
    f.polygon(
        [h0, corner, h1],
        PAPER,
        normal=_normal(-0.5 * math.sin(q.curl), -0.6, 0.6 * c + 0.2),
        group="dog_ear",
    )

    # --- the thorax and the head -----------------------------------------------
    thorax = [
        at(84, 113),
        at(96, 107),
        at(111, 113),
        at(108, 129),
        at(90, 131),
    ]
    _fan(f, at(98, 121), thorax, PAPER, "thorax", q.tilt)
    # the pronotum's back lip: a flap folded over the waist
    f.polygon(
        [at(83, 112), at(94, 106.5), at(91, 117), at(82, 119)],
        PAPER,
        normal=_normal(-0.45, -0.6, 0.66, q.tilt),
        group="collar",
    )
    # the head: a folded wedge, brow, cheek and jaw planes to a snout
    snout, brow, nape = at(129, 120), at(117, 110), at(108, 113)
    cheek, chin, throat = at(115, 121), at(120, 129), at(109, 128)
    for k, (pts, nrm) in enumerate(
        (
            ([nape, brow, snout, cheek], (0.1, -0.75, 0.62)),
            ([nape, cheek, throat], (-0.5, 0.1, 0.85)),
            ([cheek, snout, chin, throat], (0.35, 0.55, 0.75)),
        )
    ):
        f.polygon(pts, PAPER, normal=_normal(*nrm, q.tilt), group=f"head_{k}")
    # ink pooled in the deep creases: under the head and at the waist
    f.polygon(
        [at(109, 126), at(114, 128.5), at(108, 129.5)],
        INK_FLAT,
        group="pool_head",
        outline=False,
    )
    f.polygon(
        [ab(85, 127), at(88, 130.5), ab(83, 131.2)],
        INK_FLAT,
        group="pool_waist",
        outline=False,
    )
    # the eye: a cut triangle of ink
    f.polygon(
        [at(116, 113.5), at(122, 115.5), at(117, 118.5)],
        INK,
        normal=(0.0, -0.3, 0.95),
        group="eye",
        outline=False,
    )

    # --- the wing laid along the back ---------------------------------------------
    # Folded down its spine into two flaps. Each flap is drawn in slices along
    # its length, so as a ripple runs from root to tip each slice tips its
    # plane a different way and the light runs down the wing with it.
    root = at(92, 112)
    tip0 = ab(30, 106)
    wing_len = math.dist(root, tip0)
    base = math.atan2(tip0[1] - root[1], tip0[0] - root[0]) + q.wing
    n_sl = 7
    spine = []
    for j in range(n_sl + 1):
        s = j / n_sl
        a = base + 0.06 * q.ripple * s * s * wave(q.t, 2, -0.4 * s)
        r = wing_len * s
        x, y = root[0] + r * math.cos(a), root[1] + r * math.sin(a)
        if j == n_sl:
            y += q.jitter[1]
        spine.append((x, y, a))

    def flap(theta0, width):
        pieces = []

        def edge(p, th, s):
            x, y, a = p
            w = width * (0.35 + 0.65 * math.sin(math.pi * min(1.0, 0.18 + s)))
            w *= 1.0 - 0.75 * s
            ux, uy = math.sin(a), -math.cos(a)  # up, across the spine
            if uy > 0:
                ux, uy = -ux, -uy
            return (x + ux * w * math.cos(th), y + uy * w * math.cos(th))

        for j in range(n_sl):
            s0, s1 = j / n_sl, (j + 1) / n_sl
            th0 = theta0 + 0.35 * q.ripple * s0 * wave(q.t, 2, 0.2 - 0.5 * s0)
            th1 = theta0 + 0.35 * q.ripple * s1 * wave(q.t, 2, 0.2 - 0.5 * s1)
            th = (th0 + th1) / 2
            pieces.append(
                (
                    math.sin(th),
                    [
                        spine[j][:2],
                        edge(spine[j], th0, s0),
                        edge(spine[j + 1], th1, s1),
                        spine[j + 1][:2],
                    ],
                    _normal(0.0, -math.sin(th) * 0.9, math.cos(th) * 0.9 + 0.15),
                )
            )
        return pieces

    flaps = [
        (flap(q.turn, 8.0), "wing_up"),
        (flap(q.turn + math.pi - 0.75, 5.0), "wing_low"),
    ]
    # the flap leaning away is drawn first
    flaps.sort(key=lambda fl: sum(d for d, *_ in fl[0]), reverse=True)
    # an ink contour first, so the white wing reads over the white back
    for pieces, _ in flaps:
        for _, pts, _ in pieces:
            for ox, oy in ((1, 0), (-1, 0), (0, 1), (0, -1)):
                f.polygon(
                    [(x + ox, y + oy) for x, y in pts],
                    INK_FLAT,
                    group="wing_contour",
                    outline=False,
                )
    for pieces, name in flaps:
        for _, pts, nrm in pieces:
            f.polygon(pts, PAPER, normal=nrm, group=name)

    # --- the near legs ----------------------------------------------------------
    near_legs = (
        ((80, 127), (64, 99), (38, floor)),
        ((96, 131), (91, 140), (80, floor)),
        ((110, 128), (125, 124), (139, floor)),
    )
    widths = ((10.0, 4.0, 2.8, 1.0), (3.4, 2.6, 2.4, 1.0), (3.4, 2.6, 2.4, 1.0))
    for k, ((hip, knee, foot), w) in enumerate(zip(near_legs, widths)):
        h = ab(*hip, False) if k == 0 else at(*hip, False)
        lift, reach = q.near[k]
        kn, ft = limb(
            h,
            at(knee[0] + reach * 0.4, knee[1] - lift * 0.6, False),
            world((foot[0] + reach, foot[1] - lift), False),
            REST_THIGH["near"][k],
            _shin(knee, foot),
        )
        h, kn, ft = lay(h), lay(kn), lay(ft)
        _leg(f, h, kn, ft, w, PAPER, f"leg_{k}", contour=True)

    # --- the mandibles ------------------------------------------------------------
    low_tip = _blade(
        f,
        at(125, 124),
        q.tilt + q.jaw + 0.01 * q.jitter[2],
        34.0,
        8.0,
        -4.0,
        "jaw_low",
        0.56 - q.wet,
    )
    up_tip = _blade(
        f, at(124, 118), -0.4 + q.tilt - q.jaw, 36.0, 8.5, 5.0, "jaw_up", 0.52 - q.wet
    )
    f.ellipse(at(125, 121), (2.0, 1.6), PAPER, group="hinge")

    feeler((115.0, 111.0), -2.0, -0.13, 3.0, "feeler", 0.0)

    # --- the ink slash ---------------------------------------------------------------
    # Flung off the mandible tips as they snap shut: a black crescent in front
    # of the jaws that sweeps from top to bottom, flies on, thins and breaks
    # into flecks.
    if q.slash >= 0.0:
        u = q.slash
        cx = (up_tip[0] + low_tip[0]) / 2 - 12.0 + 7.0 * smooth(u)
        cy = (up_tip[1] + low_tip[1]) / 2 + 1.0
        radius = 19.0 + 4.0 * u
        a0, a1 = -1.25, 1.15
        sweep = a0 + (a1 - a0) * min(1.0, 0.75 + u * 2.5)
        tail = a0 + (a1 - a0) * smooth(max(0.0, (u - 0.2) / 0.8))
        thick = 7.0 * (1 - 0.7 * u)
        steps = 14
        outer, inner = [], []
        for j in range(steps + 1):
            ang = tail + (sweep - tail) * j / steps
            v = j / steps
            w = thick * math.sin(math.pi * (0.1 + 0.85 * v)) ** 0.7
            outer.append((cx + radius * math.cos(ang), cy + radius * math.sin(ang)))
            inner.append(
                (cx + (radius - w) * math.cos(ang), cy + (radius - w) * math.sin(ang))
            )
        if sweep - tail > 0.08:
            f.polygon(
                [*outer, *reversed(inner)], INK_FLAT, group="slash", outline=False
            )
        # flecks thrown off the arc's front, scattering as it travels
        for k, (ang, spd) in enumerate(
            ((-0.8, 1.0), (-0.2, 1.3), (0.4, 1.1), (0.9, 0.9))
        ):
            if u < 0.25:
                continue
            r = radius + 3.0 + 10.0 * spd * (u - 0.25)
            size = 1.4 * (1 - u) + 0.4
            f.ellipse(
                (cx + r * math.cos(ang), cy + r * math.sin(ang) + 3.0 * u * u * k / 3),
                (size, size * 0.8),
                INK_FLAT,
                group="flecks",
                outline=False,
            )

    # --- ink bled out onto the floor ------------------------------------------------
    if q.stain > 0.5:
        sx = (low_tip[0] + at(125, 124)[0]) / 2
        f.ellipse(
            (sx, floor - 0.3 + Y0),
            (q.stain, 1.2 + 0.08 * q.stain),
            INK_FLAT,
            group="stain",
            outline=False,
        )
    return f


# --- preview ------------------------------------------------------------------

ROOT = Path(__file__).resolve().parents[2]
OUT = ROOT / "target" / "paper-concepts"


def frames(clip: str = "idle"):
    return [draw(pose_at(clip, i)).render().rgba for i in range(CLIPS[clip][0])]


def preview(clip: str = "idle", scale: int = 4) -> Path:
    """Save `a_inkclaw.gif` (or `a_inkclaw_<clip>.gif`; 4x, on the chapter's
    paper, the hero standing beside it for scale), with `a_inkclaw_still.png`
    for the idle; return the GIF path."""
    from PIL import Image

    from art.hero import q_export
    from art.hero.render import save_gif
    from art.hero.space import space as hero_space

    hero_space.resize(128, 128)
    hero = q_export.render_frames(q_export.frames_of(q_export.SPECS["idle"]))[0][0]
    own = frames(clip)
    seen = np.zeros((CELL, CELL), dtype=bool)
    for img in own:
        seen |= img[..., 3] > 0
    ys, xs = np.nonzero(seen)
    x0, x1 = max(0, xs.min() - 6), min(CELL, xs.max() + 7)
    y0 = max(0, ys.min() - 8)
    hys, hxs = np.nonzero(hero[..., 3] > 0)
    hx0, hx1 = hxs.min() - 6, hxs.max() + 4
    height = max(CELL - y0, 128 - hys.min() + 8)
    hero_cut = hero[max(0, 128 - height) :, hx0:hx1]
    width = (hx1 - hx0) + (x1 - x0)
    pad = 6

    def compose(img):
        bg = np.empty((height + pad, width, 3), dtype=np.float64)
        bg[:] = PREVIEW_BG
        bg[height:] = PREVIEW_FLOOR
        bg[height] = (190, 190, 188)
        for src, left in ((hero_cut, 0), (img[y0:, x0:x1], hx1 - hx0)):
            h, w = src.shape[:2]
            a = src[..., 3:4] / 255.0
            region = bg[height - h : height, left : left + w]
            region[:] = region * (1 - a) + src[..., :3] * a
        out = bg.astype(np.uint8)
        return np.repeat(np.repeat(out, scale, axis=0), scale, axis=1)

    OUT.mkdir(parents=True, exist_ok=True)
    gif = OUT / ("a_inkclaw.gif" if clip == "idle" else f"a_inkclaw_{clip}.gif")
    save_gif(gif, [compose(img) for img in own], CLIPS[clip][1])
    if clip == "idle":
        Image.fromarray(compose(own[0])).save(OUT / "a_inkclaw_still.png")
    drawn = (ys.max() + 1 - ys.min()) / PX_PER_H
    long = (xs.max() + 1 - xs.min()) / PX_PER_H
    print(f"{gif}  ({TITLE}: {drawn:.2f} H tall, {long:.2f} H long)")
    return gif
