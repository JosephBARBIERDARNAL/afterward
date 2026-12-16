"""B — The Scribe.

A hooded warrior folded out of one sheet: a tall paper hood with a black
ink slit for a face, a faceted chest under a folded collar, a block of a
shoulder pad, wide sleeves, and a robe that flares from an ink-black sash
into four panels over a wide stance. It fights with a calligraphy brush as
long as a spear, held two-handed in a low guard: the butt behind its
shoulder, the bristles low in front of it, loaded with ink. Its attacks are
brush strokes, so the brush is the threat and the only black thing on it
besides the face, the sash and the ink.

Paper, not cloth: every plane is one flat tone set by the way it faces, and
creases are hard lines. Nothing squashes. The body rises as one sheet on a
draft and settles, the hood's tail and the sleeve lag behind and flick at
the tip, the robe's hem corners lift and ripple in turn from back to front,
and the rear flap turns on its crease, foreshortening to a sliver and back,
its shade flipping as it shows its other face. A small rustle shivers the
free tips. The brush sways from the near fist with the bristles a beat late;
a bead of ink gathers at their tip, falls and soaks into the floor.

It walks with a measured glide, low steps under a body that barely rises,
the robe and the hood's tail trailing and fluttering behind. The attack
raises the brush back over its shoulder, bristles looming behind the hood
and a fat bead swelling on them, holds it trembling, then sweeps it over
the top and down in front in four frames, painting a thick black crescent
on the air; the stroke hangs there, dries grey and flakes away. A blow
creases it back on the fold of its waist and it springs upright, a scrap
of hem torn off and flicked away. It dies folding: the brush falls and
blots the floor, the legs fold out flat, and the body hinges forward at
the waist and lies down over its own robe.

Drawn at the hero's 68 px to the H, feet on the bottom row, facing right.
The figure is authored on a 144 cell and set down whole (OX, OY) on a
larger one, for the stroke's reach and the fall.
"""

from __future__ import annotations

import math
from dataclasses import dataclass, fields, replace
from pathlib import Path

import numpy as np
from PIL import Image

from art.joints import limb, rigid
from art.motion import TAU, ease_wave, pulse, smooth, wave
from art.pixels import Space
from tinyworld import Canvas, Material, Style

TITLE = "The Scribe"
HEIGHT_H = 1.4
PX_PER_H = 68.0
CELL = 208
FLOOR = CELL - 1
# The 144 cell the figure is authored on, set down here.
OX, OY = 40.0, float(CELL - 144)
GROUND = 143.0

CLIPS = {
    "idle": (40, 24.0, True),
    "walk": (32, 24.0, True),
    "attack": (36, 24.0, False),
    "redraw": (24, 24.0, True),
    "hurt": (6, 24.0, False),
    "dead": (40, 24.0, False),
}
# The stroke crosses the space in front of it at head-to-chest height here.
STRIKE_FRAMES = {"attack": 15}

space = Space(CELL, CELL)

OUTLINE = "#0B0B0E"
STYLE = Style(outline=OUTLINE, rim="#FFFFFF", rim_strength=0.0)

# Folded paper: one flat tone per plane, from the plane turned to the light
# (0) to the plane turned away (4). Creases between planes are a graphite line.
CREASE = "#45454D"
TONES = ["#FFFFFB", "#EBEBE7", "#D2D2D2", "#B4B4B9", "#94949C"]
PAPER = [Material([c], line=CREASE, ambient=1.0, dither=0, rim=False) for c in TONES]
# The shaft: rolled paper a step darker than the body, so the thin line of it
# holds against white.
SHAFT = Material(["#62626A"], line="#2A2A30", ambient=1.0, dither=0, rim=False)
INK = Material([OUTLINE], line=OUTLINE, rim=False, ambient=1.0, dither=0)
# Ink drying into paper, and the faint stroke the swaying tip leaves.
SOAK = Material(["#56565E"], rim=False, ambient=1.0, dither=0)
TRAIL = Material(["#C2C2C8"], rim=False, ambient=1.0, dither=0)
# The brush's line at rest, about the near fist.
ANGLE = math.atan2(50.0, 70.0)
GRIP_S = 62.0
TIP_S = 108.0
# The body hinges at the crease of its waist.
PIVOT = (60.0, 101.0)
# The stroke turns the brush about the shoulders, arms straight along it.
SWING_C = (62.0, 80.0)
SWING_GRIP = 14.0
# Rest of the legs: knee, ankle, toe, heel.
FAR_LEG = ((51.0, 114.0), (40.0, 139.0), (31.0, 143.0), (45.0, 143.0))
NEAR_LEG = ((67.0, 114.0), (80.0, 139.0), (91.0, 143.0), (76.0, 143.0))


@dataclass
class Pose:
    t: float = 0.0  # the loop's phase, for the wind through the planes
    breath: float = 0.0  # the sheet lifted by a draft and let down, -1 to 1
    lag: float = 0.0  # the hood and the sleeve following a beat late
    gust: float = 0.5  # how hard the draft blows, 0 to 1
    turn: float = 0.6  # the rear flap's turn on its crease, radians
    side: float = 0.6  # the front panel's turn on its crease, radians
    sway: float = 0.0  # the brush rocked about the near fist, radians
    bend: float = 0.0  # the bristles trailing the sway, -1 to 1
    bead: float = 0.0  # the ink gathering at the tip, 0 to 1 (off below 0)
    fall: float = -1.0  # the drop falling, 0 to 1 (off below 0)
    splat: float = -1.0  # the drop soaking into the floor, 0 to 1 (off below 0)
    curl: float = 0.0  # the hood tail's tip curled up, 0 to 1
    rustle: int = 0  # a seed for the shiver on the free tips
    # The body, above the waist: moved (px) and hinged forward at the waist.
    bx: float = 0.0
    by: float = 0.0
    lean: float = 0.0
    drag: float = 0.0  # the hem trailing behind the body, px
    nf: float = 0.0  # the near foot moved forward, px
    nl: float = 0.0  # and lifted
    ff: float = 0.0  # the far foot moved forward
    fl: float = 0.0  # and lifted
    flat: float = 0.0  # the robe and the legs folded down flat, 0 to 1
    # The near fist and the brush's angle, in the body's frame (None: at rest).
    grip: tuple[float, float] | None = None
    aim: float | None = None
    behind: bool = False  # the brush raised behind the body
    # Once let go: where the brush lies (its grip, cell px), its angle, and
    # how far it has fallen there, 0 to 1.
    loose: tuple[float, float, float, float] | None = None
    blot: float = -1.0  # the ink pooling out of the dropped bristles
    stroke: tuple[tuple[float, float, float], ...] = ()  # the arc: x, y, width
    dry: float = 0.0  # the stroke drying grey and flaking off, 0 to 1
    crease: float = 0.0  # a blow's crease across the chest, 0 to 1
    tear: float = -1.0  # a scrap torn off the hem and flicked away, 0 to 1


def _mix(a: Pose, b: Pose, k: float) -> Pose:
    """Every number of `a` taken `k` of the way to `b`; the brush too."""
    out = replace(
        a,
        **{
            f.name: getattr(a, f.name) + (getattr(b, f.name) - getattr(a, f.name)) * k
            for f in fields(Pose)
            if f.name != "aim" and isinstance(getattr(a, f.name), float)
        },
    )
    ga, gb = _grip_of(a), _grip_of(b)
    out.grip = (ga[0] + (gb[0] - ga[0]) * k, ga[1] + (gb[1] - ga[1]) * k)
    out.aim = _aim_of(a) + (_aim_of(b) - _aim_of(a)) * k
    return out


def _grip_of(q: Pose):
    return q.grip if q.grip is not None else (76.0, 108.0)


def _aim_of(q: Pose):
    return q.aim if q.aim is not None else ANGLE + q.sway


def _swung(q: Pose, a: float) -> Pose:
    """The brush turned to `a` about the shoulders, arms along it."""
    q.grip = (
        SWING_C[0] + SWING_GRIP * math.cos(a),
        SWING_C[1] + SWING_GRIP * math.sin(a),
    )
    q.aim = a
    return q


def _gait(p, stride, stance, height):
    """A foot over one stride: planted and pushed back for `stance` of it,
    then lifted low and glided through."""
    p %= 1.0
    if p < stance:
        return stride / 2 - stride * p / stance, 0.0
    k = (p - stance) / (1 - stance)
    return -stride / 2 + stride * smooth(k), height * math.sin(math.pi * k)


def _idle(clip: str, i: int) -> Pose:
    n, _, _ = CLIPS[clip]
    t = i / n
    drop = 0.62
    return Pose(
        t=t,
        breath=ease_wave(t, 1),
        lag=ease_wave(t, 1, -0.14),
        gust=0.45 + 0.4 * smooth(pulse(t, 0.35, 0.35)),
        turn=0.85 + 0.62 * wave(t, 1, 0.1),
        side=0.82 + 0.48 * wave(t, 1, 0.32),
        sway=0.07 * wave(t, 1, 0.05),
        bend=wave(t, 1, -0.12),
        bead=smooth(min(1.0, t / drop)),
        fall=(t - drop) / 0.1 if drop <= t < drop + 0.1 else -1.0,
        splat=(t - drop - 0.1) / 0.28 if drop + 0.1 <= t < drop + 0.38 else -1.0,
        curl=smooth(pulse(t, 0.8, 0.09)),
        rustle=i // 2,
    )


# The attack, keyed on fractional frames so the stroke can be traced finely.
WIND_A = -2.35  # the brush raised back over the shoulder
SWING = ((12.0, WIND_A), (13.0, -1.6), (14.0, -0.6), (15.0, 0.2), (16.0, 0.7))


def _attack_body(fi: float) -> Pose:
    """The attack's body and brush at fractional frame `fi`."""
    rest = _idle("idle", 0)
    rest.bead = 0.2
    wound = replace(rest, lean=-0.12, bx=-3.0, by=1.0, ff=-3.0, gust=0.7)
    wound = _swung(wound, WIND_A)
    wound.behind = True
    wound.bend = 1.0
    struck = replace(
        rest, lean=0.15, bx=8.0, by=3.0, nf=11.0, ff=1.0, gust=0.95, bend=-1.0
    )
    struck = _swung(struck, SWING[-1][1])
    if fi <= 10.0:
        q = _mix(rest, wound, smooth(fi / 10.0))
        # The fists come up first, then the brush turns back over them.
        g = smooth(min(1.0, fi / 6.0))
        (rx, ry), (wx, wy) = _grip_of(rest), _grip_of(wound)
        q.grip = (rx + (wx - rx) * g, ry + (wy - ry) * g)
        q.behind = fi > 4.0
        q.bead = 0.2 + 0.8 * smooth(fi / 10.0)
        return q
    if fi <= 12.0:
        # Held up, trembling: the telegraph.
        q = replace(wound, by=wound.by + (int(fi) % 2) * 0.6)
        q.bead = 1.0
        return q
    if fi <= 16.0:
        a = WIND_A
        for (f0, a0), (f1, a1) in zip(SWING, SWING[1:]):
            if f0 <= fi <= f1:
                k = (fi - f0) / (f1 - f0)
                a = a0 + (a1 - a0) * k
                break
        g = smooth((fi - 12.0) / 4.0)
        q = _mix(wound, struck, g)
        q = _swung(q, a)
        q.behind = a < -1.75
        q.bend = -1.0
        q.bead = -1.0
        q.nl = 6.0 * math.sin(math.pi * min(1.0, (fi - 12.0) / 3.0))
        return q
    if fi <= 20.0:
        q = replace(struck, bead=-1.0, bend=-1.0 + 0.5 * (fi - 16.0) / 4.0)
        return q
    k = smooth(min(1.0, (fi - 20.0) / 11.0))
    q = _mix(replace(struck, bead=-1.0), rest, k)
    q.bead = -1.0 if k < 0.7 else 0.0
    q.nl = 4.0 * math.sin(math.pi * k)
    return q


def _brush(q: Pose):
    """The near fist and the brush's angle, in the cell."""
    to = _frame(q)
    gx, gy = _grip_of(q)
    rise = float(round(-1.2 * q.breath))
    return to(gx, gy + rise), _aim_of(q) + q.lean


def _tip(q: Pose):
    (gx, gy), a = _brush(q)
    bend = 3.0 * q.bend
    r = TIP_S - GRIP_S
    return (
        gx + math.cos(a) * r - math.sin(a) * bend,
        gy + math.sin(a) * r + math.cos(a) * bend,
    )


def pose_at(clip: str, i: int) -> Pose:
    n, _, loops = CLIPS[clip]
    t = i / n if loops else i / max(1, n - 1)
    if clip == "idle":
        return _idle(clip, i)
    rest = _idle("idle", 0)
    if clip == "walk":
        # Two gliding steps a loop: low lifts, a body that barely rises, and
        # everything loose trailing and fluttering behind.
        nf, nl = _gait(t, 18.0, 0.62, 4.5)
        ff, fl = _gait(t + 0.5, 18.0, 0.62, 4.5)
        return replace(
            rest,
            t=(2 * t) % 1.0,
            breath=0.6 * math.cos(TAU * (2 * t - 0.1)),
            lag=0.8 * math.cos(TAU * (2 * t - 0.25)),
            gust=0.85,
            turn=0.85 + 0.62 * wave(t, 2, 0.1),
            side=0.82 + 0.48 * wave(t, 2, 0.32),
            sway=0.05 * math.cos(TAU * (2 * t - 0.2)),
            bend=math.cos(TAU * (2 * t - 0.35)),
            bead=0.3,
            curl=smooth(pulse(t, 0.4, 0.07)) + smooth(pulse(t, 0.9, 0.07)),
            rustle=i // 2,
            nf=nf,
            nl=nl,
            ff=ff,
            fl=fl,
            lean=0.04,
            drag=-2.5 - 1.0 * math.cos(TAU * (2 * t - 0.3)),
        )
    if clip == "attack":
        q = _attack_body(float(i))
        q.t = (0.3 + 0.8 * t) % 1.0
        q.rustle = i // 2
        # The stroke: the tip's path from where the sweep begins painting to
        # where the brush is now, tapered at both ends. Thin: the blot thrown
        # off the tip is what hurts, not the sweep.
        if i >= 13:
            end = min(float(i), 16.0)
            steps = int((end - 12.4) / 0.1) + 1
            total = int((16.0 - 12.4) / 0.1)
            arc = []
            for k in range(steps):
                fi = 12.4 + 0.1 * k
                x, y = _tip(_attack_body(fi))
                u = k / total
                arc.append((x, y, 1.0 + 3.0 * math.sin(math.pi * u) ** 0.7))
            q.stroke = tuple(arc)
            q.dry = max(0.0, (i - 19) / (n - 1 - 19))
        return q
    if clip == "redraw":
        # The brush held out high, writing on the air: two quick strokes a
        # loop, the body leaning into each and the bristles trailing.
        stroke = math.sin(TAU * 2 * t)
        q = _swung(
            replace(
                rest,
                t=t,
                lean=0.06 + 0.03 * stroke,
                bx=2.0,
                by=1.0 + 0.8 * math.cos(TAU * 2 * t),
                gust=0.9,
                bend=-math.cos(TAU * 2 * t),
                bead=1.0,
                curl=smooth(pulse(t, 0.5, 0.2)),
                rustle=i // 2,
            ),
            -0.5 + 0.42 * stroke,
        )
        return q
    if clip == "hurt":
        # Creased back on the fold of the waist, then springing past upright
        # and settling; a scrap of hem torn off and flicked away.
        lean = (0.0, -0.24, -0.17, 0.07, -0.025, 0.0)[i]
        return replace(
            rest,
            lean=lean,
            bx=4.0 * lean,
            lag=(0.0, -1.0, 1.0, 0.6, -0.2, 0.0)[i],
            sway=(0.0, 0.14, 0.1, -0.06, 0.02, 0.0)[i],
            bend=(0.0, 1.0, 0.8, -0.6, 0.2, 0.0)[i],
            gust=(0.5, 1.0, 0.9, 0.7, 0.6, 0.5)[i],
            curl=(0.0, 1.0, 0.6, 0.2, 0.0, 0.0)[i],
            crease=(0.0, 1.0, 0.8, 0.45, 0.15, 0.0)[i],
            tear=i / 5.0,
            bead=-1.0,
            rustle=i,
            t=0.1 * i,
        )
    # Dead: rocked by the blow, the brush let go; the legs fold out flat and
    # the body hinges forward at the waist and lies down over its robe.
    rock = smooth(t / 0.1) * (1 - smooth((t - 0.1) / 0.15))
    sink = smooth((t - 0.1) / 0.4)
    over = smooth((t - 0.32) / 0.4) ** 1.3
    settle = math.sin(math.pi * min(1.0, max(0.0, (t - 0.72) / 0.14)))
    q = replace(
        rest,
        lean=-0.14 * rock + 0.35 * sink + 1.12 * over - 0.05 * settle,
        bx=-2.0 * rock + 4.0 * sink + 2.0 * over,
        by=14.0 * sink + 15.0 * over - 1.5 * settle,
        flat=0.55 * sink + 0.4 * over,
        nf=8.0 * sink,
        ff=-8.0 * sink,
        lag=-1.0 * rock + 1.0 * sink * (1 - over),
        gust=0.9 - 0.8 * smooth((t - 0.6) / 0.4),
        t=0.6 * t,
        curl=smooth(pulse(t, 0.55, 0.1)),
        rustle=min(i, 30) // 2,
        bead=-1.0,
        grip=(72.0, 100.0 - 6.0 * rock),
        aim=ANGLE - 0.3 * rock,
    )
    drop = min(1.0, max(0.0, (t - 0.08) / 0.24))
    if drop > 0.0:
        bounce = math.sin(math.pi * min(1.0, max(0.0, (t - 0.32) / 0.1)))
        q.loose = (
            OX + 104.0,
            FLOOR - 2.5 - 2.5 * bounce,
            0.02 - 0.04 * bounce,
            drop * drop,
        )
    if t > 0.3:
        q.blot = min(1.0, (t - 0.3) / 0.5)
    return q


def _shiver(seed: int, k: int) -> tuple[float, float]:
    """A small fixed jitter for free tip `k`, changing every other frame."""
    a = math.sin(seed * 12.9898 + k * 78.233) * 43758.5453
    b = math.sin(seed * 39.3468 + k * 11.135) * 24634.6345
    return 0.7 * (2 * (a % 1.0) - 1), 0.5 * (2 * (b % 1.0) - 1)


def _frame(q: Pose):
    """The body's frame: authored points hinged `lean` about the waist,
    moved (bx, by), and set down on the cell."""
    bx, by = float(round(q.bx)), float(round(q.by))
    if q.lean == 0.0:
        return lambda x, y: (x + bx + OX, y + by + OY)
    cl, sl = math.cos(q.lean), math.sin(q.lean)
    px, py = PIVOT

    def to(x, y):
        dx, dy = x - px, y - py
        return (px + cl * dx - sl * dy + bx + OX, py + sl * dx + cl * dy + by + OY)

    return to


def draw(q: Pose) -> Canvas:
    space.resize(CELL, CELL)
    f = Canvas(size=space.size, style=STYLE)
    t, gust = q.t, q.gust
    rise = float(round(-1.2 * q.breath))
    late = float(round(-1.4 * q.lag))
    to = _frame(q)
    bx, by = float(round(q.bx)), float(round(q.by))

    def up(x, y):
        return to(x, y + rise)

    def hood(x, y):
        return to(x, y + round(0.5 * (late + rise)))

    def low(x, y):
        """A point of the robe or the legs: it follows the body down, and the
        planes fold flat to the floor as `flat` rises."""
        y = min(GROUND, y)
        y = GROUND - (GROUND - y) * (1.0 - q.flat)
        return (x + OX, y + OY)

    def hem(x, y):
        return low(x + bx + q.drag, y + by)

    def flutter(phase, amp=1.0):
        """A free corner's drift on the draft: out, and lifted as it goes."""
        s = wave(t, 1, phase) + 0.5 * wave(t, 2, phase * 1.7)
        return amp * (1.0 + 1.6 * gust) * s, -amp * gust * max(0.0, s) * 1.2

    def plane(points, tone, group, **kw):
        f.polygon(points, PAPER[tone], group=group, **kw)

    # --- the brush's line -----------------------------------------------------
    # Pivoting in the near fist: the butt swings behind the far shoulder, the
    # bristles low in front, and the far fist rides along the shaft.
    grip, angle = _brush(q)
    held = (grip[0], grip[1], angle)
    if q.loose is not None:
        lx, ly, la, k = q.loose
        held = (
            grip[0] + (lx - grip[0]) * k,
            grip[1] + (ly - grip[1]) * k,
            angle + (la - angle) * k,
        )
    ca, sa = math.cos(held[2]), math.sin(held[2])
    nx, ny = -sa, ca

    def along(s, off=0.0):
        return (
            held[0] + ca * (s - GRIP_S) + nx * off,
            held[1] + sa * (s - GRIP_S) + ny * off,
        )

    bend = 3.0 * q.bend
    tip = along(TIP_S, bend)

    def brush():
        f.capsule(along(10.0), along(88.0), 1.1, SHAFT, group="shaft")
        for s in (24.0, 42.0):
            f.capsule(along(s - 0.5), along(s + 0.5), 1.8, SHAFT, group=f"node{s}")
        f.capsule(along(8.5), along(11.5), 2.2, INK, group="butt")
        f.capsule(along(86.0), along(92.0), 2.4, INK, end_radius=2.6, group="ferrule")
        # The bristles: a pale dry root, then black with ink to a point that
        # trails the sway.
        plane(
            [along(91.5, -2.8), along(97.0, -3.5), along(97.0, 3.5), along(91.5, 2.8)],
            0,
            "bristle_root",
        )
        f.polygon(
            [
                along(96.5, -3.5),
                along(100.0, -3.6 + bend * 0.3),
                along(104.0, -2.2 + bend * 0.7),
                tip,
                along(104.0, 2.2 + bend * 0.7),
                along(100.0, 3.6 + bend * 0.3),
                along(96.5, 3.5),
            ],
            INK,
            group="bristles",
        )

    # --- the hood's tail, hanging down the back ------------------------------
    # A long flap off the back of the hood, lagging the body, its tip lifted
    # and flicked by the draft.
    jx, jy = _shiver(q.rustle, 0)
    tx, ty = flutter(0.55, 1.4)
    tail_tip = hood(35.0 - tx + jx - 1.5 * gust, 99.0 + ty + 1.5 * q.lag + jy)
    plane([hood(50, 62), hood(54, 80), hood(44, 103), tail_tip], 3, "tail")
    plane([hood(50, 62), tail_tip, hood(44, 72)], 2, "tail_fold")
    if q.curl > 0.05:
        c = q.curl
        plane(
            [
                (tail_tip[0] + 1.0, tail_tip[1] - 2.5),
                (tail_tip[0] - 2.0 - 2.0 * c, tail_tip[1] - 1.0 - 1.5 * c),
                (tail_tip[0] + 0.5, tail_tip[1] + 0.5),
            ],
            0,
            "curl",
        )

    if q.behind and q.loose is None:
        brush()

    # --- the far arm, behind the chest, out to the shaft --------------------------
    # The far fist holds the shaft where the arm reaches it, nearest its
    # place two fists' width behind the near one.
    far_shoulder = up(48.0, 83.0)
    reach = 23.0 - 1e-3
    if q.loose is None:
        s = 42.0
        far_hand = along(s)
        if math.dist(far_shoulder, far_hand) > reach:
            ox, oy = held[0] - far_shoulder[0], held[1] - far_shoulder[1]
            c0 = ox * ox + oy * oy
            # |far_shoulder - along(s)| = reach, as a quadratic in s
            bq = ca * ox + sa * oy
            disc = bq * bq - (c0 - reach * reach)
            if disc >= 0:
                roots = (-bq - math.sqrt(disc) + GRIP_S, -bq + math.sqrt(disc) + GRIP_S)
                s = min(roots, key=lambda r: abs(r - 42.0))
            else:
                s = GRIP_S - bq
            far_hand = along(s)
    else:
        far_hand = up(62.0, 99.0)
    far_elbow, far_hand = limb(far_shoulder, up(45.0, 96.0), far_hand, 11.0, 12.0)
    f.capsule(far_shoulder, far_elbow, 3.2, PAPER[3], end_radius=2.8, group="far_arm")
    f.capsule(far_elbow, far_hand, 2.8, PAPER[3], end_radius=2.4, group="far_arm")
    plane([up(42, 80), up(50, 78), up(51, 88), up(42, 88)], 3, "far_pad")

    # --- the back of the robe, and the rear flap turning on its crease ------------
    rx, ry = flutter(0.35, 1.2)
    plane(
        [
            to(47, 101),
            to(71, 101),
            hem(75 - rx * 0.4, 124 + ry),
            hem(36 + rx, 122 + ry),
        ],
        4,
        "robe_back",
    )
    phi = q.turn
    c = math.cos(phi)
    w = 12.0 * c
    fx, fy = flutter(0.2, 1.4)
    jx, jy = _shiver(q.rustle, 1)
    top, bot = (49.0, 102.0), (42.0, 122.0)
    plane(
        [
            to(*top),
            hem(*bot),
            hem(bot[0] - w + fx + jx, bot[1] + 1 + fy + jy),
            to(top[0] - 0.7 * w, top[1] + 3),
        ],
        1 if c > 0.72 else 2 if c > 0.4 else 3,
        "rear_flap",
    )

    # --- the legs: thin folded shins over folded-paper feet -----------------------
    for (knee, ankle, toe, heel), dim, g, fwd, lift in (
        (FAR_LEG, 1, "far", q.ff, q.fl),
        (NEAR_LEG, 0, "near", q.nf, q.nl),
    ):
        if fwd or lift or bx or by:
            moved = (ankle[0] + fwd, ankle[1] - lift)
            posed = (knee[0] + bx + 0.4 * fwd, knee[1] + by)
            knee = rigid(moved, posed, math.dist(knee, ankle))
            toe = (toe[0] + fwd, toe[1] - lift)
            heel = (heel[0] + fwd, heel[1] - lift)
            ankle = moved
        dx, dy = ankle[0] - knee[0], ankle[1] - knee[1]
        d = math.hypot(dx, dy)
        px, py = -dy / d, dx / d
        plane(
            [
                low(knee[0] - px * 3.2, knee[1] - py * 3.2),
                low(*knee),
                low(*ankle),
                low(ankle[0] - px * 2.0, ankle[1] - py * 2.0),
            ],
            0 + dim,
            g + "_shin_a",
        )
        plane(
            [
                low(*knee),
                low(knee[0] + px * 3.2, knee[1] + py * 3.2),
                low(ankle[0] + px * 2.0, ankle[1] + py * 2.0),
                low(*ankle),
            ],
            2 + dim,
            g + "_shin_b",
        )
        a, b = low(ankle[0] - 3, ankle[1] - 1), low(ankle[0] + 3, ankle[1] - 1)
        toe, heel = low(*toe), low(*heel)
        plane(
            [a, b, toe, heel] if toe[0] > heel[0] else [a, b, heel, toe],
            1 + dim,
            g + "_foot",
        )

    # --- the robe's front panels -------------------------------------------------
    # Four planes off the sash, each hem corner riding the draft a beat after
    # the one behind it.
    hem_rest = [
        (35.0, 120.0, 0.25),
        (52.0, 125.0, 0.15),
        (60.0, 127.0, 0.05),
        (70.0, 126.0, -0.05),
        (87.0, 120.0, -0.15),
    ]
    corners = []
    for k, (x, y, ph) in enumerate(hem_rest):
        hx, hy = flutter(ph, 1.0 + 0.3 * abs(k - 2))
        jx, jy = _shiver(q.rustle, 2 + k)
        if k in (0, 4):
            hx, hy = hx + jx, hy + jy
        corners.append((x + hx * (1 if k < 2 else 0.6), y + hy))
    waist = [(48.5, 100.0), (55.0, 101.0), (60.5, 101.5), (66.0, 101.0), (71.5, 100.0)]
    # The front panel turns on the crease it hangs from: edge on, it is a
    # sliver; turned to us, it is wide and a step lighter.
    c = math.cos(q.side)
    corners[4] = (corners[3][0] + 19.0 * c + corners[4][0] - 87.0, corners[4][1])
    for k, tone in enumerate((0, 1, 2, 2 if c > 0.62 else 3 if c > 0.38 else 4)):
        plane(
            [to(*waist[k]), to(*waist[k + 1]), hem(*corners[k + 1]), hem(*corners[k])],
            tone,
            f"panel{k}",
        )
    # Ink pooled in the deepest fold of the robe.
    f.capsule(
        to(60.5, 103.0),
        to(60.0 + 0.4 * (corners[2][0] - 60), 110.0),
        0.6,
        INK,
        group="fold_ink",
    )
    # A scrap torn off the front corner of the hem, flicked up and away.
    if 0.0 < q.tear < 1.0:
        k = q.tear
        cx, cy = hem(*corners[4])
        cx, cy = cx + 3 + 16 * k, cy - 4 - 18 * k + 14 * k * k
        r = 3.0 * (1.0 - 0.4 * k)
        spin = 5.0 * k
        pts = [
            (
                cx + r * math.cos(spin + j * TAU / 3),
                cy + r * math.sin(spin + j * TAU / 3),
            )
            for j in range(3)
        ]
        plane(pts, 1 if math.cos(spin) > 0 else 3, "scrap")

    # --- the chest ------------------------------------------------------------------
    plane([up(47, 79), up(60, 80), up(59, 100), up(50, 100)], 0, "chest_l")
    plane([up(60, 80), up(73, 79), up(71, 100), up(59, 100)], 2, "chest_r")
    # The folded collar: a V turned down over the chest.
    plane([up(51, 78), up(61, 79), up(59, 90)], 1, "collar_l")
    plane([up(61, 79), up(70, 78), up(59, 90)], 0, "collar_r")
    # The sash: a band of ink.
    f.capsule(to(49.0, 100.5), to(71.0, 100.5), 1.8, INK, group="sash")
    # A blow's crease: the chest folds along a line and the fold shows dark.
    if q.crease > 0.05:
        k = q.crease
        plane(
            [up(48, 86), up(72, 91), up(72, 91 + 4 * k), up(48, 86 + 3 * k)], 3, "dent"
        )
        f.capsule(up(48, 86), up(72, 91), 0.5, INK, group="crease")

    # --- the hood ----------------------------------------------------------------------
    # Two planes either side of a crease from the point, a lit fold at the
    # crown, and the ink slit of the face.
    plane(
        [
            hood(48, 78),
            hood(47, 70),
            hood(48, 63),
            hood(51, 57),
            hood(55, 52),
            hood(59, 49),
            hood(60, 78),
        ],
        1,
        "hood_l",
    )
    plane(
        [
            hood(59, 49),
            hood(63, 52),
            hood(67, 56),
            hood(70, 62),
            hood(71, 70),
            hood(71, 78),
            hood(60, 78),
        ],
        2,
        "hood_r",
    )
    plane([hood(50, 59), hood(59, 49), hood(56, 61)], 0, "crown")
    # The front of the hood folded forward round the face.
    plane([hood(60, 54), hood(67, 59), hood(68.5, 78), hood(60, 78)], 0, "brow")
    f.polygon(
        [
            hood(63.5, 58.5),
            hood(66.5, 62.5),
            hood(66.5, 73),
            hood(62, 73),
            hood(61.5, 62.5),
        ],
        INK,
        group="face",
        lines=False,
    )

    # --- the brush, in front ---------------------------------------------------
    if not q.behind or q.loose is not None:
        brush()

    # --- the far fist on the shaft, the near arm and its sleeve -------------------
    f.ellipse(far_hand, (2.6, 2.4), PAPER[2], group="far_fist")
    near_shoulder = up(71.0, 84.0)
    near_elbow, fist = limb(near_shoulder, up(83.0, 94.0), grip, 13.0, 13.0)
    if q.loose is None:
        fist = grip
    # The wide sleeve: a plane hanging off the forearm, lagging the body.
    sx, sy = flutter(0.45, 1.3)
    jx, jy = _shiver(q.rustle, 9)
    cuff = (0.4 * near_elbow[0] + 0.6 * fist[0], 0.4 * near_elbow[1] + 0.6 * fist[1])
    drop = (cuff[0] - 7 - sx * 0.6 + jx, cuff[1] + 12 + late * 0.6 + sy + jy)
    plane(
        [
            near_elbow,
            cuff,
            drop,
            (near_elbow[0] - 4 - sx * 0.3, near_elbow[1] + 7 + late * 0.4),
        ],
        2,
        "sleeve",
    )
    plane([cuff, drop, (cuff[0] - 1.5, cuff[1] + 3)], 3, "sleeve_fold")
    f.capsule(
        near_shoulder, near_elbow, 3.6, PAPER[1], end_radius=3.2, group="upper_arm"
    )
    f.capsule(near_elbow, fist, 3.2, PAPER[1], end_radius=2.6, group="forearm")
    f.ellipse(fist, (2.9, 2.7), PAPER[0], group="fist")
    # The shoulder pad: a folded block, its top face catching the light.
    plane([up(66, 79), up(78, 80), up(79, 89), up(67, 89)], 2, "pad_side")
    plane([up(65, 77), up(75, 76), up(79, 80), up(66, 80)], 0, "pad_top")

    # --- the ink: the bead, the drop and its streak, the soak --------------------
    paint = {"lines": False, "outline": False}
    if q.loose is None and q.fall < 0 and q.bead >= 0:
        # The bead swells at the point and hangs off it on a thinning neck.
        r = 0.6 + 1.8 * q.bead
        hang = (tip[0], tip[1] + 0.5 + r + 1.5 * q.bead)
        f.capsule(tip, hang, 0.9 - 0.4 * q.bead, INK, group="neck", **paint)
        f.ellipse(hang, (r * 0.85, r), INK, group="bead", **paint)
    elif q.loose is None and q.fall >= 0:
        k = q.fall * q.fall
        y = tip[1] + 5 + (FLOOR - 6 - tip[1]) * k
        f.capsule(
            (tip[0], tip[1] + 1), (tip[0], y - 2), 0.5, TRAIL, group="streak", **paint
        )
        f.ellipse((tip[0], y), (1.2, 1.5 + 1.2 * k), INK, group="drop", **paint)
    if q.splat >= 0:
        s = q.splat
        spread = 3.0 + 4.0 * smooth(s * 3)
        mat = INK if s < 0.45 else SOAK if s < 0.8 else TRAIL
        f.ellipse((tip[0], FLOOR - 0.5), (spread, 1.0), mat, group="pool", **paint)
        if s < 0.5:
            hop = 2.5 * math.sin(math.pi * min(1.0, s * 3))
            for side in (-1, 1):
                f.ellipse(
                    (tip[0] + side * (spread + 2.5 * smooth(s * 4)), FLOOR - 1 - hop),
                    0.8,
                    mat,
                    group=f"fleck{side}",
                    **paint,
                )
    # The dropped brush bleeds a blot of ink into the floor round its bristles.
    if q.blot >= 0:
        k = smooth(q.blot)
        x = along(102.0)[0]
        f.ellipse(
            (x, FLOOR - 0.5), (3.0 + 9.0 * k, 1.0 + 1.0 * k), INK, group="blot", **paint
        )
        for j, (dx, r) in enumerate(((-11, 1.0), (13, 1.2), (8, 0.7))):
            if k > 0.3 + 0.15 * j:
                f.ellipse((x + dx * k, FLOOR - 0.5), r, INK, group=f"spot{j}", **paint)
    # The stroke: a thick crescent of ink on the air. Drying, it greys and
    # breaks into flakes that fall away, a few at a time, until none is left.
    if q.stroke:
        pts = q.stroke
        pieces = max(1, (len(pts) - 1) // 3)
        for j in range(pieces):
            seg = pts[j * 3 : j * 3 + 4]
            if len(seg) < 2:
                continue
            gone = q.dry * 1.6 - 0.6 * ((j * 7) % pieces) / pieces
            if gone >= 1.0:
                continue
            fallen = max(0.0, gone) ** 2 * 26.0
            drift = max(0.0, gone) * (3.0 if j % 2 else -2.0)
            shrink = 1.0 - 0.7 * max(0.0, gone)
            mat = INK if q.dry < 0.25 else SOAK if q.dry < 0.6 else TRAIL
            f.ribbon(
                [(x + drift, y + fallen) for x, y, _ in seg],
                [w * shrink for _, _, w in seg],
                mat,
                group=f"stroke{j}",
                **paint,
            )
        # A spray of ink thrown off the end of the stroke as it lands.
        if q.dry < 0.2:
            x, y, _ = pts[-1]
            px, py, _ = pts[max(0, len(pts) - 4)]
            dx, dy = x - px, y - py
            d = math.hypot(dx, dy) or 1.0
            for j in range(6):
                s = 3.0 + 3.2 * j
                off = 3.0 * math.sin(j * 2.7)
                f.ellipse(
                    (x + dx / d * s - dy / d * off, y + dy / d * s + dx / d * off),
                    1.1 - 0.12 * j,
                    INK,
                    group=f"spray{j}",
                    **paint,
                )
    return f


# --- preview -----------------------------------------------------------------------

ROOT = Path(__file__).resolve().parents[2]
OUT = ROOT / "target" / "paper-concepts"
BG = (247, 246, 242)


def _over(rgba: np.ndarray, bg: np.ndarray) -> np.ndarray:
    a = rgba[..., 3:4] / 255.0
    return (rgba[..., :3] * a + bg * (1 - a)).astype(np.uint8)


def preview(clip: str = "idle", scale: int = 4) -> Path:
    """Write b_scribe[_<clip>].gif (4x on the chapter's paper white, the hero
    standing beside it facing it) and, for the idle, b_scribe_still.png;
    returns the GIF. One-shots hold their last frame a moment."""
    from art.assets import animation

    count, fps, loops = CLIPS[clip]
    frames = [draw(pose_at(clip, i)).render().rgba for i in range(count)]
    seen = np.zeros((CELL, CELL), dtype=bool)
    for img in frames:
        seen |= img[..., 3] > 0
    ys, xs = np.nonzero(seen)
    # The hero, turned to face it, where it stands at the idle.
    hero = animation("hero").render_frame(0).rgba[:, ::-1]
    hx = int(OX) + 130
    x0 = max(0, min(xs.min(), hx + 10) - 6)
    x1 = max(xs.max() + 7, hx + 80)
    y0 = max(0, min(ys.min(), CELL - 70) - 6)
    width, height = x1 - x0, CELL + 4 - y0
    page = np.zeros((height, width, 4), dtype=np.uint8)
    skip = max(0, y0 - (CELL - 128))
    page[CELL - 128 - y0 + skip : CELL - y0, hx - x0 : hx - x0 + 80] = hero[
        skip:, 40:120
    ]
    bg = np.empty((height, width, 3))
    bg[:] = BG
    bg[CELL - y0 :] = (214, 213, 208)
    out = []
    for img in frames:
        layer = page.copy()
        cut = img[y0:, x0 : x0 + width]
        mask = cut[..., 3] > 0
        layer[: cut.shape[0], : cut.shape[1]][mask] = cut[mask]
        rgb = _over(layer.astype(np.float64), bg)
        out.append(Image.fromarray(np.kron(rgb, np.ones((scale, scale, 1), np.uint8))))
    OUT.mkdir(parents=True, exist_ok=True)
    gif = OUT / ("b_scribe.gif" if clip == "idle" else f"b_scribe_{clip}.gif")
    pal = [
        im.quantize(
            colors=255, method=Image.Quantize.FASTOCTREE, dither=Image.Dither.NONE
        )
        for im in out
    ]
    step = round(1000 / fps)
    durations = [step] * len(pal)
    if not loops:
        durations[-1] += 700
    pal[0].save(gif, save_all=True, append_images=pal[1:], duration=durations, loop=0)
    if clip == "idle":
        out[0].save(OUT / "b_scribe_still.png")
    drawn = (ys.max() + 1 - ys.min()) / PX_PER_H
    print(
        f"{gif}  ({TITLE} {clip}: {count} frames at {fps:g} fps, drawn {drawn:.2f} H)"
    )
    return gif
