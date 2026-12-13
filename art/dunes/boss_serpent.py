"""The Glass Serpent, the Glass Dunes' boss.

A horned desert viper grown to the size of a dune. Every other body in the
chapter digs or catches the sun; this is the animal the sand moves over.

- it is a REAL SNAKE first: a Cerastes, the horned viper of the sand seas. A
  thick, muscular body coiled on the floor, its front third reared in a
  striking S, the head held level and low and aimed at the room. The menace
  is the posture, not teeth: a broad flat triangle of a head on a thin neck,
  the jowls swollen with venom, a dark stripe from the eye to the angle of
  the jaw, the brow raised over the eye. It shows its fangs only to strike;
- the skin is keeled scales, rows of small clusters that follow the body
  round and shrink toward the head, a pale band of broad scutes along the
  belly, faint darker blotches across the back. Lit from the midday sun
  above, dark underneath; the scales roughen the back's outline;
- the glass is its own, grown, one idea: desert glass (fulgurite) where the
  sun has struck its back for centuries. A short ridge of shards along the
  spine, largest over the top of the S and shrinking away from it, the
  horns over the eyes, and the eyes themselves. The ridge glows from
  within, its cores swelling up the shards and back twice a breath: it is
  the weak point, and the horns and the eye catch its light;
- the sand piles against the body where it goes under, with a lit crest
  and a shaded lee, and slides off it.

Its idle is a viper loading a strike: the S tightens and holds and eases
and rises on the breath, the head rides on the end of the neck a beat
behind the body, drawn back and the snout lifted as the S loads, the
tongue flicks twice, the scales slide on the breath, the glass ridge rides
the back and its light pulses, a glint runs up it, and grains slip down
the drift.

The rest of its clips bend the same S toward a few held shapes (`SHAPES`):
it slithers with a wave running down the body into the sand (`walk`),
loads deep and shoots its head far along the floor (`strike`), whips its
tail out of the drift and low across the floor (`sweep`), rears and spits
glass (`spit`), pours itself into the sand and bursts up out of it where
the game has moved it (`dive`), rears with the ridge flaring at half
health (`buff`), and thrashes, loses its glass and sinks (`dead`). Every
one-shot starts and ends on the idle's first frame.

The idle was approved on a 384 px cell; the cell has grown to 576 for the
strike's and the sweep's reach. The idle is drawn the same, on the same
floor (the bottom row) and the same left edge: the extra room is above it
and to its right.
"""

from __future__ import annotations

import math
import random
from dataclasses import dataclass

import numpy as np
from tinyworld.geometry import Geometry

from art.motion import smooth, wave
from tinyworld import Canvas, Style

from .palette import GLASS, OUTLINE, RIM, RIM_STRENGTH, use_cell
from .space import space

TITLE = "The Glass Serpent"
HEIGHT_H = 3.9
BASE = 384  # the approved idle's cell: the drawing's coordinates
CELL = 576
OY = CELL - BASE  # the drawing sits on the cell's floor; the room is above
FLOOR = float(BASE)  # the floor's surface, in the drawing's coordinates

CLIPS = {
    "idle": (64, 20.0, True),
    "walk": (32, 20.0, True),
    "strike": (28, 20.0, False),
    "sweep": (26, 20.0, False),
    "spit": (24, 20.0, False),
    "dive": (40, 20.0, False),
    "buff": (26, 20.0, False),
    "dead": (40, 20.0, False),
}
# The frame each attack lands on. `dive` is the frame it is wholly under
# the sand: the game moves it there, and it comes up where it now is.
STRIKE_FRAMES = {"strike": 15, "sweep": 14, "spit": 13, "dive": 16}
# The frame the half-health turn bursts on (the ridge's flare), which
# `enemy_types.yaml` repeats in its transition's `pose`.
BURST_FRAME = 14


def _hex(*codes):
    return np.array(
        [[int(c[i : i + 2], 16) for i in (1, 3, 5)] for c in codes], dtype=np.float64
    )


# The hide: the chapter's bronze-to-umber body ramp, one paler step on top
# for the keels that catch the sun.
HIDE = _hex("#0E0805", "#1E110A", "#341F11", "#4C2F18", "#664222", "#82592E")
# The belly scutes and the lips: horn, a ramp paler than the hide.
BONE = _hex("#24160C", "#3E2814", "#5E4024", "#806038", "#A4824E")
# The sand it lies in: darker and warmer than the room's.
SAND = _hex("#7E5C38", "#98744A", "#B08A5A", "#C6A06C", "#D8B680")
LOW, MID, HIGH, TOP = _hex(*GLASS["sky"])
WHITE = _hex("#F2FAFF")[0]
GLASS_EDGE = _hex("#0C1826")[0]
# Glass with the light gone out of it: not emissive, a cold dark blue.
DEAD_GLASS = _hex("#13243A", "#20395A", "#2F4F72")
VOID = _hex("#070403")[0]
LINE = _hex(OUTLINE)[0]
TONGUE = _hex("#2A0C0A", "#7A2A1E")
RIM_RGB = _hex(RIM)[0]

# Midday: the sun high, a little to the left and in front.
SUN = np.array([-0.32, -0.86, 0.4])
SUN /= np.linalg.norm(SUN)

# The drawing's coordinates: x from the cell's left, y from the old cell's
# top, so the floor is at y = BASE whatever the cell.
G = Geometry((CELL, CELL))
G.yy -= OY
YY, XX = G.yy, G.xx


@dataclass
class Pose:
    load: float = 0.0  # the S drawn tight for a strike, 0 to 1
    breath: float = 0.0  # the body swelling and rising, -1 to 1
    head_load: float = 0.0  # `load`, a beat later, for the head
    head_breath: float = 0.0  # `breath`, a beat later, for the head
    tongue: float = 0.0  # the tongue out, 0 to 1
    flick: float = 0.0  # the tongue's flick, -1 to 1
    glow: float = 0.5  # the glass ridge's light, 0 to 1
    glint: float = -1.0  # a glint up the ridge, 0 (tail end) to 1, off < 0
    t: float = 0.0  # the loop's time, for everything that falls
    # The S bent toward held shapes, in order: ((name in SHAPES, weight), ...)
    shapes: tuple = ()
    wave_amp: float = 0.0  # a wave across the body, px
    wave_phase: float = 0.0  # its phase, in turns; it runs toward the tail
    head_wave: float = 0.25  # how much of the wave the head takes
    sink: float = 0.0  # the whole body down into the sand, px
    coil_sink: float = 0.0  # the coil alone, further
    coil_slide: float = 0.0  # the coil's scales rolling along it
    throat: float = 0.0  # the throat swollen to spit, 0 to 1
    flare: float = 0.0  # the jowls and the neck flared in threat, 0 to 1
    jaw: float = 0.0  # the mouth open, radians
    grow: float = 0.0  # the ridge's shards grown longer, 0 to 1
    crack: float = 0.0  # light through cracks in the shards, 0 to 1
    dark: float = 0.0  # the glass gone out, 0 to 1
    stubs: bool = False  # the ridge broken off to stubs
    eye: float = 1.0  # the eye's light, 0 (dead) to 1
    tail: tuple = ()  # (out of the sand 0..1, swing -1 curled .. 1 swept)
    drift: float = 1.0  # the drift's height, a share of its own
    mound: tuple = ()  # a churning mound: (x, height)
    column: float = 0.0  # a column of sand bursting up, 0 to 1
    flash: float = 0.0  # light at the mouth, 0 to 1
    # Loose things in the air: grains ((x, y, size, shade), ...) and glass
    # ((x, y, angle, length, width, glow), ...).
    grains: tuple = ()
    frags: tuple = ()


def _seg(i, a, b):
    """0 before frame `a`, eased to 1 by frame `b`."""
    return smooth((i - a) / (b - a))


def _pulse(t):
    """The ridge's breath: dim, bright, dim, bright, over the loop."""
    return 0.5 - 0.5 * math.cos(math.tau * 2 * t)


def _idle(i: int) -> Pose:
    n = CLIPS["idle"][0]
    t = i / n

    def load_at(t):
        # Load over a third of the loop, hold, ease back over the rest.
        t %= 1.0
        if t < 0.12:
            return 0.0
        if t < 0.42:
            return smooth((t - 0.12) / 0.3)
        if t < 0.6:
            return 1.0
        return 1.0 - smooth((t - 0.6) / 0.34)

    lag = 0.04  # the head follows the body through, a little behind
    tongue, flick = 0.0, 0.0
    for at in (0.2, 0.3, 0.74):
        k = (t - at) / 0.075
        if 0.0 <= k <= 1.0:
            tongue = math.sin(math.pi * k) ** 0.6
            flick = math.sin(math.tau * 2 * k)
    g = (t - 0.46) / 0.3
    load = load_at(t)
    return Pose(
        load=load,
        breath=wave(t, 2, 0.1),
        head_load=load_at(t - lag),
        head_breath=wave(t - lag, 2, 0.1),
        tongue=tongue,
        flick=flick,
        glow=min(1.0, 0.06 + 0.94 * _pulse(t) + 0.1 * load),
        glint=g if 0.0 <= g <= 1.0 else -1.0,
        t=t,
    )


def _rest() -> Pose:
    """The idle's first frame, which every one-shot starts and ends on."""
    return _idle(0)


def _grains(now, emitters, seed, gravity=1.6):
    """Grains thrown up by `emitters`, each (frame, x, y, vx, vy, spread,
    count), `now` frames on; each grain falls until it reaches the floor."""
    out = []
    for e, (t0, x, y, vx, vy, spread, count) in enumerate(emitters):
        age = now - t0
        if age < 0:
            continue
        for g in range(count):
            r = [_hash(seed, e, g, k) for k in range(5)]
            gx = x + (r[0] - 0.5) * spread
            gvx = vx * (0.5 + r[1]) + (r[0] - 0.5) * spread * 0.12
            gvy = vy * (0.55 + 0.9 * r[2])
            px = gx + gvx * age
            py = y + gvy * age + 0.5 * gravity * age * age
            if py > FLOOR - 1 or not 2 <= px < CELL - 3:
                continue
            out.append((px, py, 2 if r[3] < 0.55 else 1, int(r[4] * 2.99)))
    return tuple(out)


def _spit(i: int) -> Pose:
    """The spit's body, before what leaves the mouth."""
    n, s = CLIPS["spit"][0], STRIKE_FRAMES["spit"]
    q = _rest()
    g0 = q.glow
    rear = _seg(i, 0, 9) * (1 - _seg(i, s, n - 2))
    snap = _seg(i, s - 2.5, s) * (1 - _seg(i, s + 2, n - 1))
    q.shapes = (("tall", rear), ("spit", snap))
    q.throat = _seg(i, 3, s - 2) * (1 - _seg(i, s - 0.5, s + 1))
    q.jaw = 0.5 * _seg(i, s - 2, s) * (1 - _seg(i, s + 2, s + 6))
    q.glow = g0 + (1.0 - g0) * _seg(i, 2, s) * (1 - _seg(i, s + 2, n - 1))
    return q


def pose_at(clip: str, i: int) -> Pose:
    n = CLIPS[clip][0]
    if clip == "idle":
        return _idle(i)
    q = _rest()
    g0 = q.glow
    t = i / n

    if clip == "walk":
        # The S held reared and swaying, a wave running down it into the
        # coil and the sand, twice a loop; the head held, riding it.
        q = _idle(0)
        q.breath = 0.55 * wave(t, 2, 0.1) + 0.05
        q.head_breath = 0.55 * wave(t - 0.04, 2, 0.1) + 0.05
        q.wave_amp = 9.0
        q.wave_phase = 2 * t
        q.coil_slide = 0.22 * wave(t, 2, 0.35)
        q.glow = 0.06 + 0.94 * _pulse(t)
        q.t = t
        # Sand shoved off the front of the drift as the coil rolls.
        q.grains = _grains(
            i % 16 + 16,
            [(at, 298, 366, 1.6, -3.4, 14, 5) for at in (6, 14, 22, 30)],
            seed=3,
        ) + _grains(
            i % 16 + 16,
            [(at, 70, 352, -0.9, -2.6, 16, 3) for at in (2, 10, 18, 26)],
            seed=4,
        )
        return q

    if clip == "strike":
        s = STRIKE_FRAMES["strike"]
        load = _seg(i, 0, 11)  # deep, slow: the telegraph
        shot = _seg(i, 11.5, s)  # fast
        back = _seg(i, s + 2, n - 1)
        if i <= s + 2:
            q.shapes = (("loaded", load), ("lunge", shot))
        else:
            q.shapes = (
                ("loaded", 0.45 * math.sin(math.pi * back)),
                ("lunge", 1 - back),
            )
        q.jaw = 0.12 * _seg(i, 8, 11) + 0.32 * shot - 0.62 * _seg(i, s + 1, s + 5)
        q.jaw = max(0.0, q.jaw)
        q.glow = g0 + (1.0 - g0) * load * (1 - back)
        q.tongue = 0.0
        q.grains = _grains(i, [(s - 1, 330, 372, 2.0, -3.0, 70, 10)], seed=5)
        return q

    if clip == "sweep":
        s = STRIKE_FRAMES["sweep"]
        out = _seg(i, 1, 6) * (1 - _seg(i, s + 3, n - 2))
        swing = -1.0 + 2.0 * _seg(i, 8.5, s)
        q.tail = (out, swing, i)
        q.mound = (306, 12 * out)
        q.shapes = (("loaded", 0.55 * _seg(i, 0, 8) * (1 - _seg(i, 10, s + 6))),)
        q.glow = g0 + (1.0 - g0) * _seg(i, 1, s) * (1 - _seg(i, s + 2, n - 1))
        q.grains = _grains(
            i,
            [
                (2, 304, 368, 0.6, -2.4, 20, 6),
                (s - 2, 400, 368, 3.0, -4.0, 60, 9),
                (s, 470, 370, 3.5, -4.6, 70, 12),
                (s + 2, 420, 374, 0.5, -3.0, 160, 14),
            ],
            seed=6,
        )
        return q

    if clip == "spit":
        s = STRIKE_FRAMES["spit"]
        q = _spit(i)
        q.flash = {s: 1.0, s + 1: 0.55, s + 2: 0.2}.get(i, 0.0)
        if s <= i <= s + 2:
            # A few slivers out of the mouth: the game sends the shot itself.
            sx, sy, heading = _mouth(_spit(s))
            a = i - s
            q.frags = tuple(
                (
                    sx + (17 + 2 * k) * a * math.cos(heading + d),
                    sy + (17 + 2 * k) * a * math.sin(heading + d),
                    heading + d,
                    13.0 - 2 * k,
                    3.2 - 0.4 * k,
                    0.9,
                )
                for k, d in enumerate((-0.05, -0.32, 0.24))
            )
        return q

    if clip == "dive":
        s = STRIKE_FRAMES["dive"]
        up = 22  # the frame it bursts up
        if i <= s:
            q.shapes = (
                ("tall", 0.35 * _seg(i, 0, 4) * (1 - _seg(i, 4, 8))),
                ("dive", _seg(i, 3, 10)),
                ("slump", _seg(i, 9, s)),
            )
            q.sink = 135 * _seg(i, 8, s) ** 1.2
            q.coil_sink = 30 * _seg(i, 7, s)
            q.drift = 1.0 - 0.65 * _seg(i, 10, s)
            q.mound = (
                360 - 150 * _seg(i, 12, s),
                24 * _seg(i, 6, 10) - 4 * _seg(i, 12, s),
            )
            q.glow = g0 + (0.9 - g0) * _seg(i, 0, 5)
            q.grains = _grains(
                i,
                [(7, 356, 374, 1.5, -4.2, 30, 10), (10, 340, 374, 2.0, -3.4, 40, 8)],
                seed=7,
            )
        else:
            rise = _seg(i, up - 1, up + 3)
            q.shapes = (("tall", 1 - _seg(i, up + 5, n - 1)),)
            q.sink = 340 * (1 - rise)
            q.coil_sink = 30 * (1 - _seg(i, up, up + 6))
            q.drift = 0.35 + 0.65 * _seg(i, up + 1, up + 12)
            churn = _seg(i, s, up - 1) * (1 - _seg(i, up, up + 2))
            q.mound = (210, (20 + 12 * churn) * (1 - _seg(i, up, up + 8)))
            q.column = _seg(i, up - 1.5, up + 1) + _seg(i, up + 2, up + 9)
            q.glow = g0 + (1.0 - g0) * rise * (1 - _seg(i, up + 3, n - 1))
            q.grains = _grains(
                i,
                [
                    (s + 1, 205, 368, 0.0, -2.6, 50, 4),
                    (s + 3, 205, 366, 0.0, -3.0, 50, 5),
                    (up - 1, 200, 372, 0.0, -9.0, 130, 30),
                    (up + 1, 200, 330, 0.0, -5.0, 170, 26),
                ],
                seed=8,
                gravity=1.8,
            )
        return q

    if clip == "buff":
        b = BURST_FRAME
        tall = _seg(i, 0, 10) * (1 - _seg(i, b + 2, n - 1))
        q.shapes = (("tall", tall),)
        q.flare = _seg(i, 5, b - 1) * (1 - _seg(i, b + 3, n - 2))
        q.jaw = 0.42 * _seg(i, 7, b - 1) * (1 - _seg(i, b + 3, b + 9))
        q.glow = g0 + (1.0 - g0) * _seg(i, 1, b - 1) * (1 - _seg(i, b + 4, n - 1))
        q.grow = _seg(i, 7, b) * (1 - _seg(i, b + 3, n - 1))
        q.crack = _seg(i, b - 2, b) * (1 - _seg(i, b + 3, b + 9))
        q.grains = _grains(
            i,
            [(4, 120, 352, -0.6, -1.6, 50, 6), (6, 250, 352, 0.8, -1.8, 50, 6)],
            seed=9,
        )
        return q

    if clip == "dead":
        brk = 8  # the ridge breaks
        thrash = 1 - _seg(i, 4, 18)
        q.wave_amp = 22.0 * _seg(i, 0, 2) * thrash
        q.head_wave = 0.7
        q.wave_phase = 0.21 * i
        q.shapes = (
            ("tall", 0.45 * _seg(i, 0, 4) * (1 - _seg(i, 7, 14))),
            ("slump", _seg(i, 11, 27) ** 1.3),
        )
        q.jaw = 0.48 * _seg(i, 1, 4) * (1 - _seg(i, 14, 24))
        q.glow = min(1.0, g0 + 0.9 * _seg(i, 0, 3)) * (1 - _seg(i, brk, brk + 8))
        q.dark = _seg(i, brk, brk + 9)
        q.stubs = i >= brk
        q.eye = 1 - _seg(i, 12, 22)
        q.coil_sink = 16 * _seg(i, 14, 32)
        q.drift = 1.0 + 0.2 * _seg(i, 20, 34)
        if i >= brk:
            q.frags = _shatter(i - brk)
        q.grains = _grains(
            i,
            [
                (25, 400, 374, 1.2, -3.0, 60, 10),
                (26, 300, 370, 0.0, -2.6, 110, 12),
            ],
            seed=10,
        )
        return q

    raise KeyError(clip)


# --- small tools -------------------------------------------------------------


def _hash(*k) -> float:
    """A stable random number in [0, 1) for integer keys."""
    h = 2166136261
    for v in k:
        h = ((h ^ (int(v) & 0xFFFFFFFF)) * 16777619) & 0xFFFFFFFF
    h ^= h >> 13
    h = (h * 1274126177) & 0xFFFFFFFF
    return (h & 0xFFFFFF) / float(0x1000000)


def _hash_grid(a, b, seed):
    """`_hash` over integer arrays."""
    h = (a.astype(np.int64) * 73856093) ^ (b.astype(np.int64) * 19349663) ^ seed
    h = (h ^ (h >> 13)) * 1274126177
    h = h ^ (h >> 16)
    return (h & 0xFFFF) / 65536.0


def _noise(x, y, seed):
    """Smooth value noise, about -1 to 1, one bump per unit."""
    xi, yi = np.floor(x), np.floor(y)
    fx, fy = x - xi, y - yi
    fx, fy = fx * fx * (3 - 2 * fx), fy * fy * (3 - 2 * fy)

    def h(dx, dy):
        return _hash_grid(xi + dx, yi + dy, seed) * 2 - 1

    top = h(0, 0) * (1 - fx) + h(1, 0) * fx
    bot = h(0, 1) * (1 - fx) + h(1, 1) * fx
    return top * (1 - fy) + bot * fy


def _shift(a, dx, dy, fill):
    out = np.full_like(a, fill)
    h, w = a.shape[:2]
    out[max(0, dy) : h + min(0, dy), max(0, dx) : w + min(0, dx)] = a[
        max(0, -dy) : h + min(0, -dy), max(0, -dx) : w + min(0, -dx)
    ]
    return out


def _grow(mask):
    out = mask.copy()
    for dx, dy in ((1, 0), (-1, 0), (0, 1), (0, -1)):
        out |= _shift(mask, dx, dy, False)
    return out


def _depth(mask, steps):
    """How many pixels in from the mask's edge, up to `steps`."""
    d = np.zeros(mask.shape)
    m = mask.copy()
    for _ in range(steps):
        d += m
        m = m & ~_grow(~m)
    return d


class Pix:
    """The picture, back to front, in exact colours. A form laid over
    another draws a dark seam on the one behind where they meet."""

    def __init__(self):
        self.col = np.zeros((CELL, CELL, 3))
        self.a = np.zeros((CELL, CELL), dtype=bool)
        self.em = np.zeros((CELL, CELL), dtype=bool)
        self.rim = np.zeros((CELL, CELL), dtype=bool)

    def put(self, mask, col, em=False, rim=False, seam=True):
        if seam:
            near = _grow(mask) & ~mask & self.a
            self.col[near] = LINE
            self.em[near] = False
        col = np.asarray(col, dtype=np.float64)
        self.col[mask] = col[mask] if col.ndim == 3 else col
        self.a |= mask
        self.em[mask] = em
        self.rim[mask] = rim

    def canvas(self) -> Canvas:
        # The sun's rim on the top and right edges of the hide.
        out = ~self.a
        edge = _shift(out, 0, 1, True) | _shift(out, -1, 1, True)
        edge &= self.rim & ~self.em
        self.col[edge] = self.col[edge] * (1 - RIM_STRENGTH) + RIM_RGB * RIM_STRENGTH
        f = Canvas(
            size=space.size,
            style=Style(rim=RIM, rim_strength=RIM_STRENGTH, outline=OUTLINE),
        )
        flat = self.a & ~self.em
        f.paint(flat, self.col, group="body", lines=False, outline=True)
        if self.em.any():
            f.paint(
                self.em,
                self.col,
                group="glass",
                emissive=True,
                lines=False,
                outline=False,
            )
        return f


def _clean(col, mask):
    """Lone pixels take the colour all four neighbours agree on."""
    for _ in range(2):
        ref = _shift(col, 1, 0, 0)
        same = mask.copy()
        for dx, dy in ((1, 0), (-1, 0), (0, 1), (0, -1)):
            same &= _shift(mask, dx, dy, False)
            same &= np.all(_shift(col, dx, dy, 0) == ref, axis=-1)
        lone = same & np.any(col != ref, axis=-1)
        col[lone] = ref[lone]
    return col


# --- the body ----------------------------------------------------------------


class Spine:
    """A Catmull-Rom curve through control points, sampled by arc length."""

    def __init__(self, pts):
        pts = [np.asarray(p, dtype=np.float64) for p in pts]
        ext = [2 * pts[0] - pts[1], *pts, 2 * pts[-1] - pts[-2]]
        out = []
        for k in range(1, len(ext) - 2):
            p0, p1, p2, p3 = ext[k - 1], ext[k], ext[k + 1], ext[k + 2]
            for s in np.linspace(0, 1, 32, endpoint=False):
                out.append(
                    0.5
                    * (
                        2 * p1
                        + (-p0 + p2) * s
                        + (2 * p0 - 5 * p1 + 4 * p2 - p3) * s * s
                        + (-p0 + 3 * p1 - 3 * p2 + p3) * s**3
                    )
                )
        out.append(pts[-1])
        self.p = np.array(out)
        self.s = np.concatenate(
            [[0.0], np.cumsum(np.hypot(*np.diff(self.p, axis=0).T))]
        )
        self.length = float(self.s[-1])

    def sample(self, step):
        d = np.arange(0.0, self.length + step * 0.5, step)
        x = np.interp(d, self.s, self.p[:, 0])
        y = np.interp(d, self.s, self.p[:, 1])
        tx, ty = np.gradient(x), np.gradient(y)
        n = np.hypot(tx, ty)
        return d, np.stack([x, y], 1), np.stack([tx / n, ty / n], 1)

    def at(self, s):
        return (
            float(np.interp(s, self.s, self.p[:, 0])),
            float(np.interp(s, self.s, self.p[:, 1])),
        )


@dataclass
class Body:
    """A swept body: per pixel, where along the spine and how far round."""

    mask: np.ndarray
    s: np.ndarray  # arc length from the tail end
    v: np.ndarray  # -1 belly edge, 0 the middle of the flank, 1 the back
    r: np.ndarray
    w: np.ndarray  # scale columns counted from the tail end
    bx: np.ndarray  # the back's direction
    by: np.ndarray
    tx: np.ndarray  # the way to the head
    ty: np.ndarray
    spine: Spine
    radius: object
    pitch: float


def sweep(sp, radius, pitch, slide=0.0, rough=1.0) -> Body:
    """The body along `sp`, `radius(s)` thick, scales `pitch` radii long.
    `slide` moves the scales along it (a breath); `rough` the keels that
    break the back's outline."""
    step = 0.7
    d, P, T = sp.sample(step)
    R = radius(d)
    W = np.concatenate([[0.0], np.cumsum(step / (pitch * R[1:]))]) + slide
    pad = 4
    x0 = max(0, int((P[:, 0] - R).min() - pad))
    x1 = min(CELL, int((P[:, 0] + R).max() + pad))
    y0 = max(0, int((P[:, 1] - R).min() - pad + OY))
    y1 = min(CELL, int((P[:, 1] + R).max() + pad + OY))
    X, Y = XX[y0:y1, x0:x1], YY[y0:y1, x0:x1]
    best = np.full(X.shape, np.inf)
    bi = np.zeros(X.shape, dtype=int)
    for i in range(len(d)):
        dd = np.hypot(X - P[i, 0], Y - P[i, 1]) - R[i]
        m = dd < best
        best[m] = dd[m]
        bi[m] = i
    cx, cy = P[bi, 0], P[bi, 1]
    tx, ty = T[bi, 0], T[bi, 1]
    bx, by = ty, -tx
    r = R[bi]
    along = (X - cx) * tx + (Y - cy) * ty
    v = np.clip(((X - cx) * bx + (Y - cy) * by) / r, -1, 1)
    w = W[bi] + along / (pitch * r)
    # Keeled scales stand proud of the back's outline, one tooth a scale.
    tooth = np.clip(1 - 2.6 * np.abs((w % 1.0) - 0.45), 0, 1)
    amp = np.clip(0.055 * r, 0.6, 2.2) * rough
    inside = (best <= 0) | ((v > 0.55) & (best <= amp * tooth))

    def full(a, fill=0.0):
        out = np.full((CELL, CELL), fill, dtype=np.asarray(a).dtype)
        out[y0:y1, x0:x1] = a
        return out

    return Body(
        mask=full(inside, False),
        s=full(d[bi] + along),
        v=full(v),
        r=full(r, 1.0),
        w=full(w),
        bx=full(bx),
        by=full(by),
        tx=full(tx),
        ty=full(ty),
        spine=sp,
        radius=radius,
        pitch=pitch,
    )


def _lattice(c, rho, m, seed):
    """Scales over `m`: `c` counts them along (toward the head), `rho`
    round. Each pixel belongs to the nearest scale of a staggered lattice, a
    scale reaching further toward the tail than the head, so they lie like
    tiles. Returns each pixel's scale (column, row), where it is on it, and
    the scale's edges: against the scale ahead, and against its neighbours
    in the next row."""
    r0 = np.floor(rho)
    d1 = np.full(m.shape, np.inf)
    own_c = np.zeros(m.shape)
    own_r = np.zeros(m.shape)
    own_du = np.zeros(m.shape)
    own_dv = np.zeros(m.shape)
    for dr in (-1, 0, 1):
        rr = r0 + dr
        off = 0.5 * (rr % 2)
        c0 = np.floor(c - off)
        for dc in (-1, 0, 1):
            cc = c0 + dc
            jx = (_hash_grid(cc, rr, seed + 3) - 0.5) * 0.22
            jy = (_hash_grid(cc, rr, seed + 4) - 0.5) * 0.16
            du = c - (cc + off + 0.5 + jx)
            dv = rho - (rr + 0.5 + jy)
            au = np.abs(np.where(du < 0, du * 0.8, du * 1.3))
            d = (au**1.25 + np.abs(dv * 1.05) ** 1.25) ** 0.8
            new = d < d1
            d1 = np.where(new, d, d1)
            own_c = np.where(new, cc + off, own_c)
            own_r = np.where(new, rr, own_r)
            own_du = np.where(new, du, own_du)
            own_dv = np.where(new, dv, own_dv)
    oid = own_c * 4096 + own_r
    ahead = np.zeros(m.shape, dtype=bool)
    side = np.zeros(m.shape, dtype=bool)
    for dx, dy in ((1, 0), (-1, 0), (0, 1), (0, -1)):
        oc = _shift(own_c, dx, dy, np.nan)
        diff = (_shift(oid, dx, dy, np.nan) != oid) & _shift(m, dx, dy, False)
        ahead |= diff & (oc > own_c + 0.2)
        side |= diff & (np.abs(oc - own_c) <= 0.2) & (dy == 1)
    return own_c, own_r, own_du, own_dv, ahead, side


def hide(b: Body, seed: int, belly=-0.5, shade=0.0):
    """The colours of a swept body: keeled scales over the flank and back,
    scutes along the belly, saddles across the back. `shade` darkens it
    (for the parts further back).

    Where a scale meets the one ahead of it, it lies in that scale's
    shadow; down its middle the keel catches the sun."""
    m = b.mask
    v = b.v
    th = np.arcsin(v)
    th_b = math.asin(belly)
    nz = np.sqrt(np.clip(1 - v * v, 0, 1))
    lit = np.clip(b.bx * v * SUN[0] + b.by * v * SUN[1] + nz * SUN[2], -1, 1)

    rho = (th - th_b) / 0.27
    rho = rho + 0.1 * _noise(b.w * 0.3, rho * 0.25, seed)
    c = b.w + 0.1 * _noise(b.w * 0.4, rho * 0.4, seed + 1)
    own_c, own_r, own_du, own_dv, ahead, side_b = _lattice(c, rho, m, seed)
    base = 0.2 + 0.78 * lit - shade
    step = np.floor(base * len(HIDE))
    jit = _hash_grid(np.floor(own_c * 2), own_r, seed + 5)
    # The keel down the middle of each scale catches the sun.
    keel = (np.abs(own_dv) < 0.13) & (own_du > -0.3) & (own_du < 0.2) & (lit > 0.35)
    step = step + keel * 1
    # The shadow under the scale ahead, and between the rows in the shade.
    step = step - ahead * 1 - side_b * (lit < 0.4) * 1
    # Mottling, whole scales: a few dark, blotches across the back.
    step = step - (jit < 0.08)
    # Saddles: dark bands across the back every few scales, ragged at
    # their ends, reaching half way down the flank.
    rows = (math.pi / 2 - th_b) / 0.27
    wob = 0.12 * _noise(own_c * 0.5, own_r * 0.5, seed + 2)
    saddle = ((own_c / 5.5 + wob) % 1.0 < 0.36) & (own_r > rows * (0.42 + 0.15 * jit))
    step = step - saddle * 1
    step = np.clip(np.floor(step), 0, len(HIDE) - 1).astype(int)
    out = HIDE[step]

    # The belly: broad scutes, crossing it, each rear edge a dark seam.
    cb = b.s / (b.pitch * 1.25 * b.r) + (th_b - th) * 0.9
    ab = cb % 1.0
    vb = 0.25 + 0.75 * (0.5 + 0.5 * lit) + 0.06 * (ab - 0.5) - shade
    vb = np.where(ab < 1.2 / (b.pitch * 1.25 * b.r), vb - 0.28, vb)
    bstep = np.clip(np.floor(vb * len(BONE)), 0, len(BONE) - 1).astype(int)
    is_belly = th < th_b
    out = np.where(is_belly[..., None], BONE[bstep], out)
    edge = (th >= th_b) & (rho < 0.55)
    out = np.where(edge[..., None], HIDE[np.clip(step - 1, 0, 5)], out)
    out = out * m[..., None]
    return _clean(out, m)


# --- the glass ---------------------------------------------------------------


def shard(
    pix,
    base,
    dirn,
    length,
    width,
    seed,
    level=0.5,
    glint=-1.0,
    skew=0.0,
    glow=0.0,
    crack=0.0,
    dark=False,
):
    """A prism of desert glass out of `base` along `dirn`, `width` either
    side of its axis. Two faces, a lit and a shaded, meet along a ridge
    that runs off-centre to a tip cut at a slant (`skew` moves the tip
    across); the cut is a third, bright face. A dark edge goes round it.

    `glow` lights its core from within, up from the root, 0 to 1: the
    faces stay on the low steps and only the core, the ridge, the tip and
    the glints take the bright ones, so the shards keep their facets when
    they bloom. `crack` lights a crack up it; `dark` puts it out."""
    rng = random.Random(seed)
    dx, dy = dirn
    px, py = -dy, dx  # across, to its left

    def at(u, w):
        return (base[0] + dx * u + px * w, base[1] + dy * u + py * w)

    sl, sr = rng.uniform(0.55, 0.8), rng.uniform(0.6, 0.85)
    tip_w = skew * width
    wl, wr = width * rng.uniform(0.85, 1.0), width * rng.uniform(0.75, 0.95)
    poly = [
        at(-2, -width),
        at(length * sl, -wl),
        at(length, tip_w),
        at(length * sr, wr),
        at(-2, width),
    ]
    mask = G._poly_mask(poly) | G.capsule(at(0, 0), at(length, tip_w), 0.5).mask
    if not mask.any():
        return mask
    rel_x, rel_y = XX - base[0], YY - base[1]
    u = rel_x * dx + rel_y * dy
    w = rel_x * px + rel_y * py
    ridge_w = 0.2 * width + (tip_w - 0.2 * width) * np.clip(u / length, 0, 1)
    off = np.abs(w - ridge_w)
    # The face whose across points up takes the sun.
    lit_left = py < 0
    on_left = w < ridge_w
    lit = on_left == lit_left
    edge = _grow(mask) & ~mask
    if dark:
        col = np.broadcast_to(
            np.where(lit[..., None], DEAD_GLASS[1], DEAD_GLASS[0]), (CELL, CELL, 3)
        ).copy()
        col[mask & (off < 0.6) & (u > length * 0.25)] = DEAD_GLASS[2]
        pix.put(edge, GLASS_EDGE, seam=False)
        pix.put(mask, col, seam=False)
        return mask
    col = np.broadcast_to(np.where(lit[..., None], MID, LOW), (CELL, CELL, 3)).copy()
    if level < 0.3:
        col[mask] = LOW
        col[mask & lit & (u > length * 0.6)] = MID
    # The slanted cut at the top, on the lit side: a bright face.
    cut_u = length * (sl if lit_left else sr)
    cut = mask & lit & (u > cut_u + (length - cut_u) * np.abs(w - tip_w) / width * 0.2)
    if level > 0.45:
        col[cut] = HIGH
    ridge = mask & (off < 0.6) & (u > length * 0.25)
    col[ridge] = HIGH
    # The light inside: a core up from the root, wider and further up the
    # brighter it is, white-hot at the root at the top of a pulse. It keeps
    # off the faces' outer pixels, so a facet and the dark edge always
    # frame it. Dim, the shard goes down to its low step.
    rim_px = mask & ~(mask & ~_grow(~mask))
    if glow < 0.3:
        col[mask & ~cut & (u < length * 0.7)] = LOW
    if glow > 0.08:
        core = mask & ~rim_px & (off < 0.6 + 0.45 * width * glow)
        col[core & (u < length * (0.3 + 0.62 * glow))] = MID if glow < 0.3 else HIGH
        if glow > 0.45:
            inner = mask & ~rim_px & (off < 0.4 + 0.13 * width * glow)
            col[inner & (u < length * (0.15 + 0.7 * glow))] = TOP
        if glow > 0.8:
            col[mask & ~rim_px & (off < 0.8) & (u < length * 0.35)] = WHITE
    col[mask & (u > length - 2.2)] = TOP
    if crack > 0.2:
        zig = 0.3 * width * np.sin(u * 0.9 + seed)
        line = mask & ~rim_px & (np.abs(w - ridge_w - zig) < 0.5) & (u > length * 0.12)
        col[line & (u < length * 0.92)] = WHITE if crack > 0.8 else TOP
    if 0.0 <= glint <= 1.0:
        g = mask & (np.abs(u - length * (0.15 + 0.8 * glint)) < 1.6) & (off < 1.6)
        col[g] = WHITE
    pix.put(edge, GLASS_EDGE, seam=False)
    pix.put(mask, col, em=True, seam=False)
    return mask


# --- the shapes ----------------------------------------------------------------


HEAD = (262.0, 280.0)  # where the neck meets the head, at rest
HEAD_ANGLE = math.atan(0.08)  # the head's heading at rest, a hair nose-down
HS = 1.42  # the head's drawing scale
ROOT = (148.0, 450.0)  # where the reared body comes up out of the coil

# Held shapes the S bends toward: the spine's points from the coil to the
# neck, where the neck meets the head, and the head's turn (+ nose down).
SHAPES = {
    # The S wound deep, the head drawn back and up: the strike's telegraph.
    "loaded": (
        [(132, 364), (114, 300), (116, 236), (140, 190), (182, 164),
         (220, 168), (232, 192), (216, 220), (196, 238)],
        (222, 252),
        -0.2,
    ),
    # The S thrown open, the head two and a half H out along the floor.
    "lunge": (
        [(146, 362), (148, 300), (166, 250), (200, 226), (246, 222),
         (292, 236), (334, 254), (370, 270), (398, 282)],
        (440, 300),
        0.22,
    ),
    # Reared to full height, more of it out of the coil, the head high.
    "tall": (
        [(138, 330), (130, 220), (140, 150), (162, 112), (196, 96),
         (228, 104), (246, 128), (244, 156), (232, 180)],
        (262, 200),
        -0.1,
    ),
    # High and thrown forward: the spit.
    "spit": (
        [(142, 362), (134, 292), (142, 226), (166, 180), (204, 158),
         (240, 166), (256, 192), (254, 220), (250, 240)],
        (290, 256),
        0.1,
    ),
    # The head over and down into the floor in front.
    "dive": (
        [(150, 360), (150, 300), (166, 252), (200, 226), (244, 220),
         (284, 232), (314, 256), (334, 288), (344, 330)],
        (360, 400),
        1.0,
    ),
    # Fallen along the sand, the head on the floor.
    "slump": (
        [(150, 380), (168, 350), (200, 334), (240, 330), (280, 336),
         (316, 344), (344, 349), (364, 350), (378, 348)],
        (424, 352),
        0.02,
    ),
}  # fmt: skip


def _rest_shape(k, breath, hk, hbreath):
    """The reared S of the idle for the body's load `k` and `breath`, and
    the head it carries for the same, a beat later (`hk`, `hbreath`). The S
    rises on the breath, more the higher it is; the head rides the neck's
    end, drawn back and its snout lifted as the S loads."""

    def rise(x, y, b=breath):
        return (x, y - 1.8 * b * (450 - y) / 270)

    pts = [
        rise(140, 362),
        rise(128 - 4 * k, 296),
        rise(136 - 6 * k, 232 - 2 * k),
        rise(164 - 6 * k, 188 - 5 * k),
        rise(204 - 5 * k, 170 - 6 * k),
        rise(238 - 5 * k, 182 - 5 * k),
        rise(246 - 5 * k, 210 - 3 * k),
        rise(234 - 6 * k, 238 - 1 * k),
        rise(222 - 5 * hk, 258 - 1 * hk, (breath + hbreath) / 2),
    ]
    head = rise(HEAD[0] - 6 * hk, HEAD[1] - 2.5 * hk, hbreath)
    return pts, head, -0.05 * hk


def reared(q: Pose):
    """The reared body's spine for `q`, and the head it carries: where the
    neck ends and the head's heading. The head sits on whole pixels and
    turns in whole steps so its scales move as one; the neck's last stretch
    is laid along the head, so the two meet without a slide."""
    pts, head, turn = _rest_shape(q.load, q.breath, q.head_load, q.head_breath)
    pts = np.array(pts, dtype=np.float64)
    head = np.array(head, dtype=np.float64)
    for name, w in q.shapes:
        if w <= 0.0:
            continue
        tp, th, tt = SHAPES[name]
        pts += (np.array(tp, dtype=np.float64) - pts) * w
        head += (np.array(th, dtype=np.float64) - head) * w
        turn += (tt - turn) * w
    if q.wave_amp:
        # A wave across the body, running from the neck down into the coil;
        # the head barely moves with it.
        chain = np.vstack([ROOT, pts, head])
        env = [0.45, 0.75, 1.0, 1.0, 1.0, 0.9, 0.75, 0.55, 0.4]
        for j in range(len(pts)):
            d = chain[j + 2] - chain[j]
            nrm = np.array([d[1], -d[0]]) / (np.hypot(*d) or 1.0)
            a = math.sin(math.tau * (q.wave_phase + 0.11 * (j + 1)))
            pts[j] += nrm * q.wave_amp * env[j] * a
        head[1] += q.head_wave * q.wave_amp * math.sin(math.tau * (q.wave_phase + 1.1))
    pts[:, 1] += q.sink
    head[1] += q.sink
    head = (float(round(head[0])), float(round(head[1])))
    turn = round(turn / 0.025) * 0.025
    c, s = math.cos(turn), math.sin(turn)
    # The neck's approach to the head, turned with it.
    ax, ay = -26 * c + 6 * s, -26 * s - 6 * c
    root = (ROOT[0], ROOT[1] + q.sink)
    sp = Spine([root, *((x, y) for x, y in pts), (head[0] + ax, head[1] + ay), head])
    return sp, head, HEAD_ANGLE + turn


def _body_r(q: Pose, length):
    def body_r(s):
        u = s / length
        r = np.interp(
            u,
            [0, 0.18, 0.36, 0.5, 0.62, 0.74, 0.86, 1.0],
            [40, 39, 36, 31, 26, 22, 19, 17],
        )
        r = r * (1 + 0.018 * q.breath)
        # The throat swollen behind the jaw; the neck flared under the head.
        r = r * (1 + 0.55 * q.throat * np.exp(-(((u - 0.95) / 0.05) ** 2)))
        return r * (1 + 0.45 * q.flare * np.clip((u - 0.78) / 0.16, 0, 1))

    return body_r


def _ridge_root() -> float:
    """Where along the reared spine the ridge grows, as a share of its
    length: over the top of the S at rest. Fixed, so the ridge rides the
    body instead of hunting for its highest point every frame."""
    sp = reared(Pose())[0]
    ss = np.linspace(0.3 * sp.length, 0.7 * sp.length, 400)
    return float(ss[np.argmin([sp.at(s)[1] for s in ss])]) / sp.length


RIDGE_ROOT = _ridge_root()
RIDGE_LENGTH = reared(Pose())[0].length  # the spine's, at rest

# The ridge: a clump fanned out of one root over the top of the S, then a
# few shards down the back toward the tail, fewer toward the head,
# shrinking away. (offset along the spine, lean toward the head in
# radians, length, width)
RIDGE = [
    (-40, -0.9, 5, 1.8),
    (-30, -0.85, 8, 2.4),
    (-19, -0.8, 13, 3.2),
    (-8, -0.72, 19, 4.0),
    (2, -0.6, 27, 4.8),
    (11, -0.45, 14, 3.2),
    (19, -0.5, 7, 2.2),
    (27, -0.55, 4, 1.6),
]


def ridge_shards(sp, body_r, q: Pose):
    """Each shard of the ridge on spine `sp`: (base, direction, length,
    width, level), level its light's share by its size. The idle's ridge
    rides a share of the spine; as the S is bent to a held shape it keeps
    its distance from the head instead, so it stays over the S's top when
    more of the body comes out of the coil."""
    L = sp.length
    held = max((w for _, w in q.shapes), default=0.0)
    shift = held * (1 - RIDGE_ROOT) * (L - RIDGE_LENGTH)
    grow = q.grow
    out = []
    for off, lean, length, width in RIDGE:
        s = RIDGE_ROOT * L + off * L / RIDGE_LENGTH + shift
        (x, y) = sp.at(s)
        (x2, y2) = sp.at(s + 1.0)
        tx, ty = x2 - x, y2 - y
        n = math.hypot(tx, ty) or 1.0
        tx, ty = tx / n, ty / n
        bx, by = ty, -tx
        r = float(body_r(s))
        dirn = (
            bx * math.cos(lean) + tx * math.sin(lean),
            by * math.cos(lean) + ty * math.sin(lean),
        )
        level = 0.25 + 0.5 * math.exp(-((off / 12.0) ** 2))
        base = (x + bx * (r - 5), y + by * (r - 5))
        k = 0.45 * grow * (0.5 + level)
        out.append((base, dirn, length * (1 + k), width * (1 + 0.4 * k), level))
    return out


def _shatter(age):
    """The ridge's glass flying off as it breaks, `age` frames on."""
    q = pose_at("dead", 7)
    sp = reared(q)[0]
    out = []
    for j, (base, (dx, dy), length, width, _) in enumerate(
        ridge_shards(sp, _body_r(q, sp.length), q)
    ):
        if length < 7:
            continue
        for m in range(2):
            h = [_hash(j, m, k, 77) for k in range(4)]
            u = length * (0.45 + 0.35 * m)
            x0, y0 = base[0] + dx * u, base[1] + dy * u
            vx = dx * (2.0 + 2.0 * h[0]) + (h[1] - 0.5) * 5
            vy = dy * (1.5 + 1.5 * h[0]) - 1.0
            x = x0 + vx * age
            y = y0 + vy * age + 0.5 * 2.6 * age * age
            if y > FLOOR - 3:
                continue
            spin = math.atan2(dy, dx) + (h[2] - 0.5) * 0.9 * age
            out.append(
                (x, y, spin, max(3.0, length * (0.3 + 0.15 * h[3])),
                 max(1.4, width * 0.55), max(0.0, 0.9 - 0.15 * age))
            )  # fmt: skip
    return tuple(out)


def _mouth(q: Pose):
    """Where the open mouth is, and the head's heading, for `q`."""
    _, (hx, hy), heading = reared(q)
    fx, fy = math.cos(heading), math.sin(heading)
    j = q.jaw
    # Between the snout's tip and the lower jaw's, turned down.
    la = 6 + 48 * math.cos(j) + 11.4 * math.sin(j)
    lb = 14 + 48 * math.sin(j) - 11.4 * math.cos(j)
    a, b = (56 + la) / 2 + 2, (0.5 + lb) / 2
    return (
        hx + HS * (fx * a - fy * b),
        hy + HS * (fy * a + fx * b),
        heading + j / 2,
    )


# --- the drawing ---------------------------------------------------------------


def draw(q: Pose) -> Canvas:
    use_cell(CELL)
    pix = Pix()

    # --- the coil on the floor: the body's back half, lying in loops ---------
    cs = q.sink + q.coil_sink
    cpts: list[tuple[float, float]] = [
        (30, 440),
        (56, 368),
        (114, 336),
        (180, 340),
        (224, 370),
        (240, 440),
    ]
    if q.wave_amp:
        # The wave runs on into the coil, along it toward the tail end.
        for j in (1, 2, 3, 4):
            a = math.sin(math.tau * (q.wave_phase + 0.11 * (j + 9)))
            cpts[j] = (cpts[j][0], cpts[j][1] + 0.4 * q.wave_amp * a)
    coil = Spine([(x, y + cs) for x, y in cpts])

    def coil_r(s):
        u = s / coil.length
        return 25.0 + 4.0 * np.sin(np.pi * u) + 0.4 * q.breath

    # --- the reared S: up out of the coil, over, and the neck folded back ---
    sp, (hx, hy), heading = reared(q)
    body_r = _body_r(q, sp.length)
    body = sweep(sp, body_r, 0.3, slide=-0.18 * q.breath)

    # --- the glass ridge: fulgurite out of the spine, behind the scales -------
    dark = q.dark > 0.55
    for j, (base, dirn, length, width, level) in enumerate(ridge_shards(sp, body_r, q)):
        if q.stubs:
            length, width = max(2.5, length * 0.3), width * 0.85
        g = -1.0
        if q.glint >= 0.0:
            p = q.glint * (len(RIDGE) + 2) - j
            g = p if 0.0 <= p <= 1.0 else -1.0
        shard(
            pix,
            base,
            dirn,
            length,
            width,
            seed=40 + j,
            level=level,
            glint=g,
            skew=0.6 * (_hash(j, 7) - 0.5),
            glow=min(1.0, q.glow * (0.55 + 0.6 * level)),
            crack=q.crack * (level > 0.4),
            dark=dark,
        )

    # The reared body over its shards.
    pix.put(body.mask, hide(body, 11), rim=True, seam=True)

    head_(pix, q, hx, hy, heading, dark)

    # --- the coil, in front of the reared body ---------------------------------
    cb = sweep(coil, coil_r, 0.32, slide=-0.18 * q.breath + 0.3 + q.coil_slide)
    pix.put(cb.mask, hide(cb, 23, belly=-0.6), rim=True, seam=True)

    # --- the tail, whipped out of the drift ------------------------------------
    if q.tail and q.tail[0] > 0:
        tail_(pix, q)

    # --- a column of sand, as it bursts up --------------------------------------
    if 0 < q.column < 2:
        column(pix, q)

    # --- the sand ----------------------------------------------------------------
    sand(pix, q)

    # --- what is in the air --------------------------------------------------------
    for x, y, size, shade in q.grains:
        m = (
            (np.floor(XX) >= math.floor(x))
            & (np.floor(XX) < math.floor(x) + size)
            & (np.floor(YY) >= math.floor(y))
            & (np.floor(YY) < math.floor(y) + size)
        )
        pix.put(m, SAND[shade], seam=False)
    for j, (x, y, ang, length, width, glow) in enumerate(q.frags):
        shard(
            pix,
            (x, y),
            (math.cos(ang), math.sin(ang)),
            length,
            width,
            seed=60 + j,
            level=0.5,
            glow=glow,
            dark=glow <= 0.0,
        )
    if q.flash > 0:
        mouth_flash(pix, q)
    return pix.canvas()


def head_(pix, q, hx, hy, heading, dark):
    """The head, the horns, the eye and the tongue, at (hx, hy)."""
    fx, fy = math.cos(heading), math.sin(heading)
    gx_, gy_ = -fy, fx
    # The jowls swell, and the lower half of the head with them.
    sb = 1 + 0.3 * q.flare + 0.22 * q.throat

    def H(a, b):
        b = b * sb if b > 0 else b
        return (hx + HS * (fx * a + gx_ * b), hy + HS * (fy * a + gy_ * b))

    ha = ((XX - hx) * fx + (YY - hy) * fy) / HS  # along the head
    hb = ((XX - hx) * gx_ + (YY - hy) * gy_) / HS  # down it
    hb = np.where(hb > 0, hb / sb, hb)

    # The far horn, behind the head.
    def turned(dx, dy):
        a = heading - HEAD_ANGLE
        return (
            dx * math.cos(a) - dy * math.sin(a),
            dx * math.sin(a) + dy * math.cos(a),
        )

    horn_glow = 0.5 * q.glow * (1 - q.dark)
    shard(
        pix,
        H(28, -18),
        turned(-0.5, -0.86),
        14.0,
        2.6,
        seed=91,
        level=0.2,
        skew=-0.4,
        glow=0.6 * horn_glow,
        dark=dark,
    )

    # A broad flat triangle of a head: a flat crown, the brow raised over
    # the eye, a short blunt snout, the jowls swollen behind the eye.
    top = [
        (-14, -13),
        (-2, -15),
        (10, -16.5),
        (20, -17.6),
        (28, -19.2),
        (34, -20.4),
        (40, -19.6),
        (45, -16.4),
        (49, -12.4),
        (52, -8.4),
        (54, -4.4),
        (54.6, -0.6),
    ]
    bottom = [
        (54, 2.6),
        (51.5, 4.8),
        (45, 6.2),
        (36, 8.2),
        (27, 11),
        (19, 14.5),
        (12, 18.4),
        (5, 20.4),
        (-2, 19.6),
        (-8, 16.6),
        (-14, 13.2),
    ]
    head = G._poly_mask([H(a, b) for a, b in top + bottom])
    top_b = np.interp(ha, [p[0] for p in top], [p[1] for p in top])
    bot_b = np.interp(ha, [p[0] for p in bottom[::-1]], [p[1] for p in bottom[::-1]])
    dt = hb - top_b  # down from the crown's edge
    db = bot_b - hb  # up from the underside
    # The crown: the top of the broad triangle, seen a little from above,
    # wide over the jowls and narrowing to the snout. Its edge is the ridge
    # from the brow to the snout's tip.
    tp = np.interp(
        ha, [-14, 4, 24, 34, 42, 49, 55], [3.5, 7.5, 7.0, 5.0, 4.0, 2.6, 1.2]
    )
    val = np.full(head.shape, 3.0)
    val = np.where(dt < tp, 4.0, val)
    val = np.where((dt >= tp) & (dt < tp + 1.2) & (ha > 40), 5.0, val)
    val = np.where((dt >= tp) & (dt < tp + 1.0) & (ha <= 40), 2.0, val)
    val = np.where((hb > 2.5) & (dt >= tp + 1.0), 2.0, val)
    val = np.where(db < 2.6, 1.0, val)
    # The jowl: a round swelling behind and under the eye, lit on top.
    jx, jy = (ha - 8) / 16.0, (hb - 9) / 11.0
    jd = jx * jx + jy * jy
    jn = np.stack(
        [jx * fx + jy * gx_, jx * fy + jy * gy_, np.sqrt(np.clip(1 - jd, 0, 1))]
    )
    jl = jn[0] * SUN[0] + jn[1] * SUN[1] + jn[2] * SUN[2]
    jowl = (jd < 1.0) & (dt > tp + 1.0)
    val = np.where(jowl, np.minimum(np.floor((0.2 + 0.78 * jl) * len(HIDE)), 4), val)
    # Small keeled scales all over it, finer toward the snout.
    fine = np.interp(ha, [0, 40, 55], [1.0, 0.85, 0.7])
    sc, sr, sdu, sdv, ahead, side = _lattice(
        ha * HS / (4.2 * fine), -hb * HS / (3.4 * fine), head, 7
    )
    jit = _hash_grid(sc * 2, sr, 8)
    keel = (np.abs(sdv) < 0.16) & (sdu > -0.3) & (sdu < 0.2) & (val >= 4) & (jit > 0.3)
    val = val + keel * (dt > 1.0)
    val = val - (ahead & (val >= 2)) - (side & (val >= 2) & (val < 4))
    val = val - ((jit < 0.12) & (dt > tp + 1.0))
    hcol = HIDE[np.clip(val, 0, 5).astype(int)]
    # The mouth: a long line from the snout back to the angle of the jaw.
    mouth_xs, mouth_ys = [4, 10, 20, 34, 46, 54], [17.0, 12.6, 10.2, 6.6, 4.2, 2.4]
    mouth_y = np.interp(ha, mouth_xs, mouth_ys)
    lips = head & (ha > 9) & (ha < 54)
    upper = lips & (hb > mouth_y - 2.8) & (hb <= mouth_y - 0.4)
    lab = np.floor(ha / 4.6)
    lab_seam = (ha - lab * 4.6) < 0.8
    hcol[upper] = BONE[3]
    hcol[upper & lab_seam] = BONE[1]
    hcol[upper & (hb > mouth_y - 1.2)] = BONE[2]
    lower_lip = head & (ha > 10) & (hb > mouth_y + 0.4)
    hcol[lower_lip] = BONE[2]
    hcol[lower_lip & (db < 2.2)] = BONE[1]
    hcol[lower_lip & lab_seam & (hb < mouth_y + 2.6)] = BONE[0]
    mline = head & (ha > 5) & (np.abs(hb - mouth_y) < 0.45)
    hcol[mline] = LINE
    # The stripe from the eye to the angle of the jaw.
    stripe_b = np.interp(ha, [6, 16, 28, 38], [12.0, 5, -4, -10])
    stripe = head & (ha > 7) & (ha < 37) & (np.abs(hb - stripe_b) < 2.1) & ~upper
    hcol[stripe] = HIDE[1]
    hcol[stripe & (hb < stripe_b - 0.9) & (ha > 18)] = HIDE[0]
    pale = head & (ha > 11) & (ha < 31) & (np.abs(hb - stripe_b - 2.6) < 0.55) & ~upper
    hcol[pale] = BONE[2]
    # The brow: a plate raised over the eye, lit, dark under its edge.
    bd = ((ha - 36) / 7.5) ** 2 + ((hb + 17.0) / 3.0) ** 2
    brow = head & (bd < 1.0)
    hcol[brow] = HIDE[4]
    hcol[brow & (hb < -17.2)] = HIDE[5]
    under = head & (bd >= 1.0) & (bd < 2.0) & (hb > -16.4) & (np.abs(ha - 36.5) < 6)
    hcol[under] = HIDE[0]
    # The nostril, at the top of the snout's blunt end.
    nos = head & (np.abs(ha - 50.5) < 1.0) & (np.abs(hb + 4.0) < 0.8)
    hcol[nos] = HIDE[0]
    hcol = _clean(hcol, head)

    if q.jaw > 0.02:
        # The lower jaw swung down about the angle of the mouth, the inside
        # of the mouth dark between the jaws, a fang down from the upper.
        j = q.jaw
        lower = head & (ha > 4) & (hb > mouth_y)
        da, dbb = ha - 6, hb - 14
        sa = 6 + da * math.cos(j) + dbb * math.sin(j)
        sbb = 14 - da * math.sin(j) + dbb * math.cos(j)
        sbw = np.where(sbb > 0, sbb * sb, sbb)
        ix = np.floor(hx + HS * (fx * sa + gx_ * sbw)).astype(int)
        iy = np.floor(hy + HS * (fy * sa + gy_ * sbw) + OY).astype(int)
        ok = (ix >= 0) & (ix < CELL) & (iy >= 0) & (iy < CELL)
        ix, iy = np.clip(ix, 0, CELL - 1), np.clip(iy, 0, CELL - 1)
        jaw_m = lower[iy, ix] & ok
        jaw_c = hcol[iy, ix]
        d = np.hypot(da, dbb)
        phi = np.arctan2(dbb, da)
        phi0 = np.arctan2(np.interp(6 + d, mouth_xs, mouth_ys) - 14, np.maximum(d, 1.0))
        inside = (d < 49.5) & (phi > phi0 - 0.08) & (phi < phi0 + j) & (ha > 6)
        upper_head = head & ~lower
        mcol = np.broadcast_to(VOID, (CELL, CELL, 3)).copy()
        mcol[inside & (phi > phi0 + 0.55 * j)] = TONGUE[0]
        pix.put(inside & ~upper_head, mcol, seam=True)
        pix.put(jaw_m & ~upper_head, jaw_c, rim=True, seam=True)
        # The fang, folded down out of the upper jaw near the snout.
        fl = 8.5 * min(1.0, j / 0.35)
        ftop = float(np.interp(46.0, mouth_xs, mouth_ys)) - 0.5
        p = (hb - ftop) / fl
        fang = (
            (p >= 0)
            & (p <= 1)
            & (np.abs(ha - 46.0 + 1.8 * p * p) < 1.4 * (1 - p) + 0.4)
        )
        fang &= ~upper_head
        pix.put(fang, BONE[4], seam=True)
        lips_seam = _grow(upper_head) & ~upper_head & (jaw_m | inside | fang)
        jaw_seam = _grow(upper_head | jaw_m) & ~(upper_head | jaw_m) & pix.a & (hb > 7)
        pix.put(jaw_seam & ~inside & ~fang, LINE, seam=False)
        pix.put(upper_head, hcol, rim=True, seam=False)
        pix.put(lips_seam, LINE, seam=False)
        head = upper_head | jaw_m
    else:
        # The neck runs into the head: a seam only under the jowl.
        jaw_seam = _grow(head) & ~head & pix.a & (hb > 7)
        pix.put(jaw_seam, LINE, seam=False)
        pix.put(head, hcol, rim=True, seam=False)

    # The eye: glass in the shade of the brow, a slit for a pupil. It
    # catches the ridge's light, softly; dead, it is dark glass.
    ex, ey = H(36, -11.4)
    ex, ey = math.floor(ex) + 0.5, math.floor(ey) + 0.5
    er = np.hypot(XX - ex, (YY - ey) * 1.1)
    eye = (er < 4.6) & head
    lit_eye = q.eye > 0.5
    ecol = np.broadcast_to(MID if lit_eye else DEAD_GLASS[1], (CELL, CELL, 3)).copy()
    ecol[eye & (YY < ey - 1.5)] = LOW if lit_eye else DEAD_GLASS[0]
    if lit_eye:
        eg = q.glow * q.eye
        ecol[eye & (YY > ey + 1.5) & (XX < ex)] = HIGH
        if eg > 0.5:
            ecol[eye & (er < 2.8) & (YY > ey - 1.5)] = HIGH
    ecol[eye & (np.abs(XX - ex) < 0.6) & (np.abs(YY - ey) < 3.8)] = VOID
    shine = (np.floor(XX) == math.floor(ex) + 2) & (np.floor(YY) == math.floor(ey) - 1)
    if lit_eye:
        ecol[eye & shine] = TOP if q.glow * q.eye <= 0.85 else WHITE
    pix.put(_grow(eye) & ~eye & head, GLASS_EDGE, seam=False)
    pix.put(eye, ecol, em=lit_eye, seam=False)
    # The near horn, out of the brow: a scale grown into a spike of glass.
    shard(
        pix,
        H(35, -19),
        turned(-0.3, -0.95),
        24.0,
        3.8,
        seed=90,
        level=0.6,
        skew=-0.5,
        glow=horn_glow,
        dark=dark,
    )
    sock = head & (((ha - 35) / 4.5) ** 2 + ((hb + 19.2) / 1.8) ** 2 < 1.0)
    pix.put(sock, HIDE[5], seam=False)

    # The tongue, out of the notch at the snout's tip.
    if q.tongue > 0.05:
        ln = 16.0 * q.tongue
        tm = np.zeros((CELL, CELL), dtype=bool)

        def dot(a, b):
            px_, py_ = H(a, b)
            return (np.floor(XX) == math.floor(px_)) & (np.floor(YY) == math.floor(py_))

        def bend(a):
            return 1.2 + 1.3 * q.flick * math.sin((a - 54) * 0.45) * ((a - 54) / 16.0)

        a = 54.0
        while a <= 54.0 + ln:
            tm |= dot(a, bend(a))
            a += 0.5
        if ln > 7:
            ta, tb = 54.0 + ln, bend(54.0 + ln)
            for j in np.arange(0.5, 3.6, 0.5):
                tm |= dot(ta + j * 0.8, tb - j * 0.6) | dot(ta + j * 0.8, tb + j * 0.6)
        tm &= ~head
        pix.put(tm, TONGUE[1], seam=False)


# The tail's held shapes, from where it goes under the drift to its tip:
# curled up out of the sand under the head, thrown out in an arc, and laid
# long and low across the floor in front.
TAIL_CURL = [(272, 432), (294, 388), (318, 366), (338, 356), (346, 342), (338, 330)]
TAIL_ARC = [(272, 432), (302, 380), (348, 344), (404, 334), (454, 344), (494, 358)]
TAIL_WIDE = [(272, 432), (308, 378), (372, 366), (440, 368), (500, 371), (542, 372)]


def tail_(pix, q):
    out, swing, i = q.tail
    a, b = (TAIL_CURL, TAIL_ARC) if swing < 0 else (TAIL_ARC, TAIL_WIDE)
    k = swing + 1 if swing < 0 else swing
    pts = [
        (ax + (bx - ax) * k, ay + (by - ay) * k + (1 - out) * 95)
        for (ax, ay), (bx, by) in zip(a, b, strict=True)
    ]
    if swing <= -0.99:
        # Curled and shivering: the tip trembles before it lets go.
        d = 2.0 * math.sin(i * 2.4)
        pts[-1] = (pts[-1][0] + d, pts[-1][1] - abs(d))
        pts[-2] = (pts[-2][0] + 0.5 * d, pts[-2][1])
    sp = Spine(pts)

    def tail_r(s):
        u = s / sp.length
        return 2.5 + 19.0 * np.clip(1 - u, 0, 1) ** 0.85

    tb = sweep(sp, tail_r, 0.32, rough=0.7)
    pix.put(tb.mask, hide(tb, 31, belly=-0.6), rim=True, seam=True)


def column(pix, q):
    """A column of sand thrown up out of the drift as it bursts out, in
    front of its body: a fountain widening as it rises, its top rounded and
    ragged, lit on the left; then it breaks into clumps and falls."""
    rise, fall = min(q.column, 1.0), max(0.0, q.column - 1.0)
    h = 300.0 * rise
    top = FLOOR - h + 150 * fall
    cx = 212.0
    rel = np.clip((FLOOR - YY) / max(h, 1.0), 0, 1)
    half = 40 + 40 * rel**0.8 + 6 * _noise(YY * 0.07, np.full_like(XX, 1.0), 41)
    dx = XX - cx
    lip = (
        top
        + 64 * (dx / half) ** 2
        + 9 * _noise(XX * 0.1, np.full_like(XX, q.column * 3), 43)
    )
    m = (np.abs(dx) < half) & (YY > lip) & (YY < FLOOR)
    # Breaking up: clumps thin out as it falls.
    m &= _noise(XX * 0.08, YY * 0.08 + fall * 3, 49) > -1.2 + 2.3 * fall
    streak = _noise(XX * 0.3, YY * 0.02 - q.column * 3, 45)
    col = np.broadcast_to(SAND[2], (CELL, CELL, 3)).copy()
    col[streak > 0.3] = SAND[3]
    col[dx < -0.45 * half] = SAND[3]
    col[(dx < -0.75 * half) & (streak > 0)] = SAND[4]
    col[(dx > 0.5 * half) | (streak < -0.4)] = SAND[1]
    pix.put(m, col, seam=False)


def mouth_flash(pix, q):
    """Light at the mouth as the glass leaves it: a white heart and short
    rays forward."""
    mx, my, heading = _mouth(q)
    r = 7.5 * q.flash
    d = np.hypot(XX - mx, YY - my)
    ang = np.arctan2(YY - my, XX - mx) - heading
    ang = (ang + math.pi) % math.tau - math.pi
    rays = np.zeros((CELL, CELL), dtype=bool)
    for a, ln in ((-0.6, 14), (-0.28, 22), (0.0, 30), (0.28, 20), (0.65, 13)):
        rays |= (np.abs(ang - a) < 0.09) & (d < ln * q.flash + r)
    m = (d < r + 1.5) | rays
    col = np.broadcast_to(HIGH, (CELL, CELL, 3)).copy()
    col[d < r + 0.6] = TOP
    col[d < r * 0.6] = WHITE
    pix.put(_grow(m) & ~m, GLASS_EDGE, seam=False)
    pix.put(m, col, em=True, seam=False)


def sand(pix, q):
    """The drift the body lies in, heaped where it goes under: long lit
    windward faces to the left with ripples down them and a bright crest, short
    slip faces to the right in shade, their edge slanting down from the
    crest, and grains slipping down them. It sinks away as the body goes
    under, and a mound churns where the body moves beneath it."""
    # (crest x, height, windward reach, lee reach)
    piles = [(52, 29, 60, 40), (128, 25, 44, 36), (236, 35, 60, 42), (306, 9, 30, 18)]
    piles = [(cx, h * q.drift, wl, wr) for cx, h, wl, wr in piles]
    if q.mound and q.mound[1] > 0.5:
        piles.append((q.mound[0], q.mound[1], 46, 38))
    xs = XX[0]
    # The drift's level: the coil half under it, rising from the left edge
    # and falling away to the right past the body.
    level = 22.0 * np.clip((xs + 40) / 70, 0, 1) * np.clip((290 - xs) / 30, 0, 1) ** 0.7
    acc = np.exp(level * min(1.0, q.drift) / 4.0)
    for cx, h, wl, wr in piles:
        u = np.clip(np.where(xs < cx, (cx - xs) / wl, (xs - cx) / wr), 0, 1)
        acc = acc + np.exp(h * (0.5 + 0.5 * np.cos(np.pi * u)) / 4.0) - 1
    hh = 4.0 * np.log(np.maximum(acc, 1.0))
    hh += 0.8 * _noise(xs * 0.1, np.zeros_like(xs), 5)
    if q.mound and q.mound[1] > 0.5:
        # Churning: the mound's skin boils as the body turns under it.
        near = np.clip(1 - np.abs(xs - q.mound[0]) / 40, 0, 1)
        hh += 3.0 * near * _noise(xs * 0.15, np.full_like(xs, q.t * 40), 47)
    top = FLOOR - hh
    mask = (YY >= top[None, :]) & (hh[None, :] > 1.0)
    depth = YY - top[None, :]
    slope = np.gradient(hh)  # rising to the right: a face to the sun
    at = np.clip((XX - 0.5 * depth).astype(int), 0, CELL - 1)
    sl = slope[at]
    lee = sl < -0.3
    val = np.where(depth < 3.0, 3.0, 2.0)
    crest = (depth < 1.3) & (np.abs(slope[None, :]) < 0.25) & (hh[None, :] > 12)
    val = np.where(crest, 4.0, val)
    # Ripples down the windward faces, following their curve.
    for k, d0 in enumerate((6.0, 11.0, 17.0, 24.0)):
        wob = d0 + 1.2 * _noise(XX * 0.07, np.full_like(XX, k * 1.0), 21)
        on = (_noise(XX * 0.06, np.full_like(XX, k * 7.0), 31) > -0.1) & (sl > 0.12)
        val = np.where((np.abs(depth - wob) < 0.5) & on, 1.0, val)
        val = np.where((np.abs(depth - wob + 1.0) < 0.5) & on, 3.0, val)
    val = np.where(lee, np.where(depth < 1.5, 2.0, 1.0), val)
    val = np.where(depth > 28, val - 1, val)
    col = SAND[np.clip(val, 0, 4).astype(int)]
    col = _clean(col, mask)
    pix.put(mask, col, seam=False)
    # Grains slipping down the slip faces.
    for j, (cx, h, _, wr) in enumerate(piles[:4]):
        if h < 6:
            continue
        for g in range(3):
            p = (q.t * 2 + g / 3 + _hash(j, g)) % 1.0
            gx = cx + 2 + p * wr * 0.8
            gy = top[min(CELL - 1, int(gx))] - 1 + 0.5 * math.sin(p * 9)
            m = (np.floor(XX) == math.floor(gx)) & (np.floor(YY) == math.floor(gy))
            pix.put(m, SAND[0], seam=False)
