"""C — The Inkwing.

The paper chapter's flyer: a crane folded from one white sheet, hanging in
the air on drafts, its beak a steel nib dipped in ink. It keeps its distance
and flicks globs of ink at the hero.

- the silhouette is the classic folded crane, wings up in a wide V: a faceted
  diamond of a body, a long thin neck raked forward and a matching tail raked
  back, both points rising, and two great flat triangles of wing. Nothing else
  in the chapter is wider than it is tall and off the ground (the crawler is
  low, the swordsman upright);
- it is seen a little from above and a quarter turned, so the near wing
  sweeps back toward the viewer and the far one rises behind the neck;
- every plane is one flat tone of paper chosen by which way it faces, split
  from its neighbours by a grey crease; a thick black outline holds the whole
  sheet against the white rooms;
- black ink is the only accent: the nib, the wingtips dipped in it and a
  line of ink soaked up the neck's crease from the nib. Nothing drips: the
  ink leaves the nib only when it is thrown.

Its idle: one slow flap. The wings hinge at the back and never bend; on the
downstroke they pass edge-on and thin to slivers, the trailing facet and the
inked tip lag behind the leading edge and flick over at each turn. The body
rides up on the lift a beat after the stroke, rocks nose-up, and rustles; the
head holds steadier than the body on its folded neck.

Its moves are all hinges. Flying forward it pitches nose-down and beats
harder and faster, neck out ahead and tail streaming. It attacks by rearing
its neck back with both wings thrown up and trembling, then snapping the
neck down and the wings with it, flicking a glob of ink off the nib. A blow
knocks it back and creases the near wing across a fold, which springs flat
again. Dying, its folds come undone: neck and tail fall open, the wings go
flat, and the loose sheet sways and turns down through the air like a
dropped page, landing flat with one corner lifting and settling.
"""

from __future__ import annotations

import math
from dataclasses import dataclass
from pathlib import Path

import numpy as np
from PIL import Image

from art.motion import TAU, pulse, smooth
from art.pixels import Space
from tinyworld import Canvas, Frame, Material, Style

TITLE = "The Inkwing"
HEIGHT_H = 0.9
CELL = 144
FLOOR = CELL - 1
PX_PER_H = 68.0

# Every clip: its frames, the pace it is played at, and whether it loops.
# "shot" is the ink glob it throws, drawn on its own SHOT_CELL.
CLIPS = {
    "idle": (40, 24.0, True),
    "walk": (16, 24.0, True),
    "attack": (22, 24.0, False),
    "hurt": (6, 24.0, False),
    "dead": (34, 24.0, False),
    "shot": (8, 24.0, True),
}
# The frame the glob leaves the nib on; everything before it is the wind-up.
STRIKE_FRAMES = {"attack": 12}
SHOT_CELL = 32

space = Space(CELL, CELL)

# --- palette -----------------------------------------------------------------
OUTLINE = "#0B0B0D"
# White paper, one flat step per facet (no dither, so no gradients).
PAPER = Material(
    ["#8E8E94", "#A8A8AD", "#C0C0C4", "#D6D6D8", "#E8E8E6", "#F6F5F1"],
    line="#6C6C72",
    ambient=0.12,
    dither=0,
    rim=False,
)
# The same paper a shade under, for the far wing and the far flank.
PAPER_FAR = Material(
    ["#7C7C82", "#94949A", "#ABABB0", "#C2C2C6", "#D6D6D8", "#E4E4E2"],
    line="#606066",
    ambient=0.12,
    dither=0,
    rim=False,
)
# Ink: wet black with one lifted step on the planes that face the light.
INK = Material(
    ["#0B0B0D", "#0B0B0D", "#1C1C20", "#2C2C32"],
    line="#000000",
    ambient=0.1,
    dither=0,
    rim=False,
)
INK_FLAT = Material(["#0B0B0D"], line="#000000", ambient=1.0, dither=0, rim=False)
SHINE = Material(["#7A7A82"], ambient=1.0, dither=0, rim=False)
SLIT = Material(["#8A8A92"], ambient=1.0, dither=0, rim=False)

# The ground the previews hang over: the chapter's paper white.
PREVIEW_BG = (249, 249, 248)
PREVIEW_FLOOR = (214, 214, 214)

# --- camera --------------------------------------------------------------------
# A quarter turn (the near wing swept back toward the viewer) and a little
# from above, so the wings read as planes, not lines, except where the flap
# turns them edge-on.
YAW = -0.3
PITCH = 0.3
SCALE = 1.15
CX, CY = 74.0, 72.0


@dataclass
class Pose:
    flap: float = 0.6  # the wings' rise from level, radians
    skew: float = 0.0  # the far wing's flap apart from the near one's
    trail: float = 0.15  # the trailing facet folded up off the leading one
    curl: float = 0.2  # the inked tip folded up off the wing
    crease: float = 0.0  # the near wing bent down across its middle fold
    bob: float = 0.0  # the body lifted, in pixels (up)
    dx: float = 0.0  # the whole sheet moved, in pixels
    tilt: float = 0.0  # nose up, radians
    roll: float = 0.0  # banked, near wing down, radians
    spin: float = 0.0  # turned about the vertical, radians
    neck: float = 0.0  # the neck swung up and back, radians
    head: float = 0.0  # the head and nib turned up on the neck's point
    tail: float = 0.0  # the tail swung up and forward, radians
    rustle: float = 0.0  # a paper tremor, -1 to 1
    unfold: float = 0.0  # the folds let go, 0 to 1 (dying)
    ground: float = 0.0  # brought down onto the floor, 0 to 1
    flick: float = -1.0  # the ink thrown off the nib, 0 (let go) to 1 (gone)
    shot: float = -1.0  # the glob alone, where in its wobble (the shot clip)


# The flap: the downstroke is quick (40% of the beat), the recovery slow.
DOWN = 0.4


def _flap(t: float, mid=0.3, amp=0.62) -> float:
    t %= 1.0
    w = t / DOWN * 0.5 if t < DOWN else 0.5 + (t - DOWN) / (1 - DOWN) * 0.5
    return mid + amp * math.cos(TAU * w)


def _rustle(t: float, seed: float) -> float:
    """A small looping tremor made of quick, unrelated turns."""
    return (
        0.5 * math.sin(TAU * (7 * t + seed))
        + 0.3 * math.sin(TAU * (11 * t + 2.3 * seed))
        + 0.2 * math.sin(TAU * (17 * t + 4.1 * seed))
    )


def _loose(flap, i, gain=1.0):
    """The trailing facet and the inked tip, pushed by the air against the
    stroke a beat late: up on a downstroke, down on the way up, flicking over
    at each turn. `flap(s)` gives the wings' rise at (fractional) frame s."""

    def vel(s):
        return (flap(s + 0.5) - flap(s - 0.5)) * gain

    trail = 0.18 + 0.5 * math.tanh(-4.4 * vel(i - 2))
    curl = 0.25 + 0.6 * math.tanh(-5.0 * vel(i - 4))
    return trail, curl


def _idle(i: float) -> Pose:
    n = CLIPS["idle"][0]
    t = i / n

    def flap(s):
        return _flap(s / n)

    trail, curl = _loose(flap, i)
    # The lift comes after the stroke: the body rides highest as the wings
    # finish coming down, and drops back as they rise again.
    lift = math.cos(TAU * (t - 0.42))
    return Pose(
        flap=flap(i) + 0.025 * _rustle(t, 0.3),
        trail=trail + 0.04 * _rustle(t, 0.7),
        curl=curl + 0.06 * _rustle(t, 0.1),
        bob=2.5 * lift + 0.6 * math.sin(TAU * (2 * t + 0.2)),
        tilt=0.07 * math.cos(TAU * (t - 0.32)),
        neck=-0.06 * math.cos(TAU * (t - 0.42)),
        tail=0.09 * math.cos(TAU * (t - 0.55)),
        rustle=_rustle(t, 0.5),
    )


def pose_at(clip: str, i: int) -> Pose:
    n, _, loops = CLIPS[clip]
    t = i / n if loops else i / max(1, n - 1)
    if clip == "idle":
        return _idle(i)
    if clip == "shot":
        return Pose(shot=t)
    rest = _idle(0)
    if clip == "walk":
        # Flying forward: pitched nose-down, beating harder and faster, the
        # neck reaching out ahead and the tail streaming level behind.
        def flap(s):
            return _flap(s / n, 0.25, 0.85)

        trail, curl = _loose(flap, i, 0.8)
        return Pose(
            flap=flap(i) + 0.03 * _rustle(t, 0.3),
            trail=trail + 0.05 * _rustle(t, 0.7),
            curl=curl + 0.08 * _rustle(t, 0.1),
            bob=2.0 * math.cos(TAU * (t - 0.45)),
            tilt=-0.17 + 0.04 * math.cos(TAU * (t - 0.35)),
            neck=-0.2 - 0.05 * math.cos(TAU * (t - 0.45)),
            head=-0.05,
            tail=0.3 + 0.08 * math.cos(TAU * (t - 0.6)),
            rustle=_rustle(t, 0.5),
        )
    if clip == "attack":
        # It rears: neck back, nib up, both wings thrown high and held,
        # trembling. On the strike frame the neck snaps down and forward, the
        # wings slap down with it and the ink leaves the nib.
        strike = STRIKE_FRAMES["attack"]

        def flap(s):
            if s < strike:
                return rest.flap + (1.2 - rest.flap) * smooth(s / (strike - 2))
            k = (s - strike) / (n - 1 - strike)
            down = 1.2 - 1.55 * smooth(min(1.0, (s - strike + 1) / 2.5))
            return down + (rest.flap - down) * smooth((k - 0.15) / 0.85)

        trail, curl = _loose(flap, i, 0.7)
        if i < strike:
            k = smooth(i / (strike - 2))
            shake = (0.04 if i % 2 else -0.04) if i >= strike - 4 else 0.0
            return Pose(
                flap=flap(i) + shake,
                trail=trail,
                curl=curl,
                bob=rest.bob + 2.0 * k,
                dx=-3.0 * k,
                tilt=rest.tilt + 0.1 * k,
                neck=rest.neck + 0.6 * k + shake,
                head=0.35 * k,
                tail=rest.tail - 0.15 * k,
                rustle=_rustle(t, 0.5) * (1 + 2 * k),
            )
        k = smooth((i - strike) / (n - 1 - strike))
        snap = 1.0 - smooth(min(1.0, (i - strike) / 3.0))
        out = 1.0 - k
        return Pose(
            flap=flap(i),
            trail=trail,
            curl=curl,
            bob=rest.bob + 2.0 * out - 2.0 * math.sin(math.pi * min(1.0, 2 * k)),
            dx=-3.0 * out + 2.0 * snap,
            tilt=rest.tilt - 0.14 * out,
            neck=rest.neck - 0.32 * out + 0.1 * math.sin(TAU * k) * out,
            head=0.3 * out,
            tail=rest.tail + 0.2 * out * math.cos(5.0 * k),
            rustle=_rustle(t, 0.5),
            flick=(i - strike) / 4.0 if i - strike < 4 else -1.0,
        )
    if clip == "hurt":
        # Knocked back and up; the near wing creases across its middle fold
        # and springs flat again, overshooting once.
        k = 1.0 - smooth(t)
        return Pose(
            flap=rest.flap + 0.25 * k,
            skew=-0.15 * k,
            trail=rest.trail + (0.6, 0.4, -0.2, 0.15, 0.0, 0.0)[i],
            curl=rest.curl + (0.6, -0.3, 0.3, -0.1, 0.0, 0.0)[i],
            crease=(1.25, 0.9, -0.3, 0.15, -0.05, 0.0)[i],
            bob=rest.bob + 2.0 * k,
            dx=-6.0 * k,
            tilt=rest.tilt + 0.22 * k,
            neck=rest.neck + 0.3 * k,
            head=0.25 * k,
            tail=rest.tail - 0.2 * k,
            rustle=(1 if i % 2 else -1) * k,
        )
    # Dead: a jolt, then the folds let go: neck and tail fall open, the wings
    # go flat and the loose sheet drops, swaying side to side and turning
    # like a page, lands flat, and one corner lifts and lays down.
    jolt = max(0.0, 1.0 - abs(t - 0.03) / 0.08)
    undo = smooth((t - 0.06) / 0.45)
    fall = min(1.0, max(0.0, (t - 0.12) / 0.66))
    sway = math.sin(math.pi * 3.0 * fall) * (1.0 - 0.5 * fall)
    land = t >= 0.78
    settle = pulse(t, 0.86, 0.08) if land else 0.0
    # Landing, the limp neck and tail lie down flat under the sheet.
    lay = smooth((t - 0.72) / 0.16)
    return Pose(
        flap=rest.flap * (1 - undo) + 0.4 * jolt + (0.2 * sway + 0.15) * (1 - fall),
        skew=0.15 * sway * (1 - fall) - 0.3 * jolt,
        trail=rest.trail * (1 - undo) + 0.3 * sway,
        curl=rest.curl * (1 - undo) + 0.5 * sway + 0.9 * settle,
        bob=rest.bob * (1 - fall),
        dx=-4.0 * jolt + 14.0 * sway,
        tilt=rest.tilt + 0.2 * jolt + (-rest.tilt) * undo + 0.12 * sway,
        roll=0.7 * sway,
        spin=(math.pi / 2 - YAW) * smooth((fall - 0.35) / 0.65),
        neck=rest.neck + 0.3 * jolt - 1.8 * undo + 0.2 * sway - 2.1 * lay,
        head=-0.4 * undo,
        tail=rest.tail + 1.5 * undo - 0.2 * sway + 2.0 * lay,
        rustle=_rustle(t, 0.5) * (1.0 - fall) + (1 - undo) * jolt,
        unfold=undo,
        ground=smooth(fall),
    )


# --- 3D helpers ------------------------------------------------------------------
# Body coordinates in pixels: x forward (right), y up, z toward the viewer.


def _rot_z(p, a, c=(0.0, 0.0)):
    """Turn `p` in the side plane by `a` (nose up) round `c`."""
    x, y = p[0] - c[0], p[1] - c[1]
    ca, sa = math.cos(a), math.sin(a)
    return (c[0] + x * ca - y * sa, c[1] + x * sa + y * ca, p[2])


def _axis_rot(p, a, b, ang):
    """Turn `p` by `ang` round the line from `a` to `b` (Rodrigues)."""
    p, a, b = np.asarray(p, float), np.asarray(a, float), np.asarray(b, float)
    k = b - a
    k /= np.linalg.norm(k)
    v = p - a
    c, s = math.cos(ang), math.sin(ang)
    return tuple(a + v * c + np.cross(k, v) * s + k * np.dot(k, v) * (1 - c))


def _cam(p):
    """Camera space: x right, y up, z toward the viewer."""
    x, y, z = p
    cy, sy = math.cos(YAW), math.sin(YAW)
    x1, z1 = x * cy + z * sy, -x * sy + z * cy
    cp, sp = math.cos(PITCH), math.sin(PITCH)
    # Seen from above: what is nearer sits lower on the screen.
    y2, z2 = y * cp - z1 * sp, z1 * cp + y * sp
    return (x1, y2, z2)


# --- the sheet ---------------------------------------------------------------------
# The body: a diamond with a ridge along its back where the wings fold out.
FRONT = (13.0, -1.0, 0.0)
REAR = (-19.0, 1.0, 0.0)
RIDGE_F = (6.0, 5.0, 0.0)
RIDGE_B = (-11.0, 5.0, 0.0)
KEEL = (-3.0, -15.0, 0.0)
FLANK = 7.0
# The wing in its own plane: u along the body, v out along the span.
W_FRONT = (6.0, 0.0)
W_BACK = (-11.0, 0.0)
W_MID = (-1.0, 0.0)
W_TIP = (-13.0, 54.0)
FOLD = 0.42  # the fold across the wing a blow creases it on, along the span
DIP = 0.72  # where the ink starts, along the span


def _lerp(a, b, k):
    return tuple(a[j] + (b[j] - a[j]) * k for j in range(3))


def _wing(q: Pose, side: int):
    """The facets of one wing (side 1 near, -1 far): each a list of 3D points
    in body space and whether it is inked."""

    def flat(uv):
        return (uv[0], uv[1], 0.0)

    a, b, m, tip = flat(W_FRONT), flat(W_BACK), flat(W_MID), flat(W_TIP)
    # The trailing facet folds on the crease from the root to the tip.
    trail = q.trail + 0.03 * side * q.rustle
    b2 = _axis_rot(b, m, tip, trail)
    a_f, m_f = _lerp(a, tip, FOLD), _lerp(m, tip, FOLD)
    b_f = _axis_rot(_lerp(b, tip, FOLD), m, tip, trail)
    p1 = _lerp(a, tip, DIP)
    qm = _lerp(m, tip, DIP)
    p2 = _axis_rot(_lerp(b, tip, DIP), m, tip, trail)
    # The inked tip folds on the line across it.
    tip_t = _axis_rot(_axis_rot(tip, m, tip, trail * 0.5), p1, p2, -q.curl)
    outer = [p1, qm, p2, tip_t]
    if side == 1 and q.crease:
        # A blow bends the outer wing down across the fold.
        outer = [_axis_rot(p, a_f, b_f, q.crease) for p in outer]
    p1, qm, p2, tip_t = outer
    facets = [
        ([a, m, m_f, a_f], False),
        ([m, b2, b_f, m_f], False),
        ([a_f, m_f, qm, p1], False),
        ([m_f, b_f, p2, qm], False),
        ([p1, qm, tip_t], True),
        ([qm, p2, tip_t], True),
    ]
    th = q.flap + (q.skew if side == -1 else 0.0)
    lat = (0.0, math.sin(th), side * math.cos(th))
    nor = (0.0, math.cos(th), -side * math.sin(th))
    root_y, root_z = RIDGE_F[1], side * 1.0

    def place(p):
        u, v, w = p
        return (
            u,
            root_y + v * lat[1] + w * nor[1],
            root_z + v * lat[2] + w * nor[2],
        )

    return [([place(p) for p in pts], ink) for pts, ink in facets]


def _body(q: Pose):
    near = (-3.0, -3.0, FLANK)
    far = (-3.0, -3.0, -FLANK)
    out = []
    for fl, mat in ((far, PAPER_FAR), (near, PAPER)):
        out += [
            ([FRONT, RIDGE_F, fl], mat, False),
            ([RIDGE_F, RIDGE_B, fl], mat, False),
            ([RIDGE_B, REAR, fl], mat, False),
            ([REAR, KEEL, fl], mat, False),
            ([KEEL, FRONT, fl], mat, False),
        ]
    # The neck: a thin folded point from the front of the body, swung on its
    # root so the head holds steadier than the body.
    root = (12.0, -2.0, 0.0)
    nk = [(9.0, 2.0, 0.0), (16.0, -7.0, 0.0), (13.0, -3.0, 2.6), (29.0, 27.0, 0.0)]
    nk = [_rot_z(p, q.neck, root) for p in nk]
    out += [
        ([nk[0], nk[2], nk[3]], PAPER, False),
        ([nk[2], nk[1], nk[3]], PAPER, False),
    ]
    # The head: the neck's point folded down and forward, ending in the nib.
    hd = [
        (26.5, 29.0, 0.0),
        (30.0, 21.5, 0.0),
        (30.5, 26.5, 2.2),
        (37.5, 23.5, 0.0),
    ]
    nib = [(35.0, 25.5, 0.0), (36.5, 20.0, 0.0), (36.2, 23.2, 1.4), (47.0, 14.0, 0.0)]
    tip = nk[3]
    hd = [_rot_z(_rot_z(p, q.neck, root), q.head, tip) for p in hd]
    nib = [_rot_z(_rot_z(p, q.neck, root), q.head, tip) for p in nib]
    out += [
        ([hd[0], hd[2], hd[3]], PAPER, False),
        ([hd[2], hd[1], hd[3]], PAPER, False),
        ([nib[0], nib[2], nib[3]], INK, True),
        ([nib[2], nib[1], nib[3]], INK, True),
    ]
    # The tail: the neck's twin, raked back and up, flicking a beat late.
    troot = (-17.0, 0.0, 0.0)
    tl = [(-13.0, 3.0, 0.0), (-19.0, -5.0, 0.0), (-16.0, -1.0, 2.4), (-40.0, 17.0, 0.0)]
    tl = [_rot_z(p, q.tail, troot) for p in tl]
    out += [
        ([tl[0], tl[2], tl[3]], PAPER, False),
        ([tl[2], tl[1], tl[3]], PAPER, False),
    ]
    return out, nk, nib


class InkCanvas(Canvas):
    """A canvas whose outline is two pixels of black, not one. Shapes drawn
    with `outline=False` (the loose ink) stay bare."""

    def render(self) -> Frame:
        frame = super().render()
        a = (frame.rgba[..., 3] > 0) & ~self.alpha | self.alpha & self.outline_on
        ring = np.zeros_like(a)
        ring[1:] |= a[:-1]
        ring[:-1] |= a[1:]
        ring[:, 1:] |= a[:, :-1]
        ring[:, :-1] |= a[:, 1:]
        ring &= frame.rgba[..., 3] == 0
        rgba = frame.rgba.copy()
        rgba[ring] = (11, 11, 13, 255)
        return Frame(rgba, frame.emissive)


def _normal(pts):
    a, b, c = (np.asarray(p, float) for p in pts[:3])
    n = np.cross(b - a, c - a)
    norm = np.linalg.norm(n)
    if norm < 1e-9:
        return (0.0, 0.0, 1.0)
    n /= norm
    # Paper is the same on both sides: always shade the side we see.
    if n[2] < 0:
        n = -n
    # tinyworld lights in screen space, y down.
    return (float(n[0]), float(-n[1]), float(n[2]))


def _glob(f, c, t, size=1.0, group="glob"):
    """A glob of ink flying right from `c`: a round head that wobbles as it
    goes and a tail of smaller drops thrown off behind it."""
    w = math.sin(TAU * t)
    rx, ry = size * (4.0 + 0.5 * w), size * (3.8 - 0.5 * w)
    tail = [
        (c[0] - size * s, c[1] + size * 1.2 * math.sin(TAU * t - 0.5 * s))
        for s in (0.0, 3.0, 6.0, 9.0, 12.0)
    ]
    f.ribbon(
        tail,
        [size * r for r in (6.0, 4.6, 3.2, 2.0, 0.9)],
        INK_FLAT,
        group=group,
        lines=False,
        outline=False,
    )
    f.ellipse(c, (rx, ry), INK_FLAT, group=group, lines=False, outline=False)
    k = (t * 2) % 1.0
    drop = (c[0] - size * (14.0 + 5.0 * k), c[1] + size * 1.5 * math.cos(TAU * t))
    if size * (1.3 - k) > 0.4:
        f.ellipse(drop, size * (1.3 - k), INK_FLAT, group=group, outline=False)
    f.pixels([(c[0] + 0.8 * size, c[1] - 1.6 * size)], SHINE, group=f"{group}_shine")


def _draw_shot(q: Pose) -> Canvas:
    f = Canvas(
        size=(SHOT_CELL, SHOT_CELL), style=Style(outline=OUTLINE, rim_strength=0)
    )
    _glob(f, (SHOT_CELL / 2 + 6, SHOT_CELL / 2), q.shot)
    return f


def draw(q: Pose) -> Canvas:
    if q.shot >= 0.0:
        return _draw_shot(q)
    f = InkCanvas(size=space.size, style=Style(outline=OUTLINE, rim_strength=0))
    cs, sn = math.cos(q.spin), math.sin(q.spin)
    cr, sr = math.cos(q.roll), math.sin(q.roll)

    def world(p):
        # Unfolding presses the sheet flat as its creases let go.
        x, y, z = _rot_z(p, q.tilt)
        y *= 1.0 - 0.8 * q.unfold
        # Banked round the long axis, then turned about the vertical.
        y, z = y * cr - z * sr, y * sr + z * cr
        x, z = x * cs + z * sn, -x * sn + z * cs
        return _cam((x, y, z))

    # Everything is painted back to front: the far wing, then the body's
    # planes sorted by depth, then the near wing over them. A dying sheet
    # banks and turns, so it is sorted whole.
    far = [(pts, INK if ink else PAPER_FAR) for pts, ink in _wing(q, -1)]
    near = [(pts, INK if ink else PAPER) for pts, ink in _wing(q, 1)]
    body, nk, nib = _body(q)
    body = [(pts, mat) for pts, mat, _ in body]
    layers = [far + body + near] if q.unfold > 0.3 else [far, body, near]
    projected = []
    for layer in layers:
        items = []
        for pts, mat in layer:
            cam = [world(p) for p in pts]
            items.append((sum(c[2] for c in cam) / len(cam), cam, mat))
        items.sort(key=lambda it: it[0])
        projected.append(items)
    # Down onto the floor: the lowest point of the sheet comes to rest on it.
    low = max(-c[1] for items in projected for _, cam, _ in items for c in cam)
    base_y = CY - round(q.bob)
    drop = q.ground * (FLOOR - 2.5 - (base_y + SCALE * low))
    ox, oy = CX + round(q.dx), base_y + drop

    def scr(c):
        return (ox + SCALE * c[0], oy - SCALE * c[1])

    k = 0
    for items in projected:
        for _, cam, mat in items:
            f.polygon([scr(c) for c in cam], mat, normal=_normal(cam), group=f"f{k}")
            k += 1

    # Ink soaked up the neck's crease from the nib, thinning as it climbs.
    (x0, y0), (x1, y1) = scr(world(nk[2])), scr(world(nk[3]))
    pts = [(x1 + (x0 - x1) * s, y1 + (y0 - y1) * s) for s in (0.05, 0.2, 0.35)]
    f.ribbon(pts, [0.9, 0.6, 0.3], INK_FLAT, group="wick", lines=False)
    # The nib's slit: a pale cut down the ink from the shoulder.
    (sx0, sy0), (sx1, sy1) = scr(world(nib[2])), scr(world(nib[3]))
    f.capsule(
        (sx0 + (sx1 - sx0) * 0.2, sy0 + (sy1 - sy0) * 0.2),
        (sx0 + (sx1 - sx0) * 0.55, sy0 + (sy1 - sy0) * 0.55),
        0.45,
        SLIT,
        group="slit",
        lines=False,
        outline=False,
    )
    if q.flick >= 0.0:
        # The ink thrown off the nib: the glob leaving along the snap, and a
        # few specks that tear off it and are gone.
        tx, ty = scr(world(nib[3]))
        (bx, by) = scr(world(_lerp(nib[0], nib[1], 0.5)))
        d = math.hypot(tx - bx, ty - by)
        ux, uy = (tx - bx) / d, (ty - by) / d
        s = q.flick
        if s < 0.5:
            _glob(f, (tx + ux * (4 + 14 * s), ty + uy * (4 + 14 * s)), 0.25, 1.0)
        for j, (a, r) in enumerate(((0.5, 6), (-0.45, 9), (0.2, 12), (-0.15, 4))):
            ca, sa = math.cos(a), math.sin(a)
            vx, vy = ux * ca - uy * sa, ux * sa + uy * ca
            dist = r + 16 * s
            size = 1.2 * (1 - s) + 0.2
            if size > 0.4:
                f.ellipse(
                    (tx + vx * dist, ty + vy * dist),
                    size,
                    INK_FLAT,
                    group=f"speck{j}",
                    outline=False,
                )
    return f


# --- preview -----------------------------------------------------------------------
ROOT = Path(__file__).resolve().parents[2]
OUT = ROOT / "target" / "paper-concepts"


def _hero():
    """The hero's first idle frame, facing left, without the smoke trailing
    off it: only what joins its feet."""
    from art.assets import animation

    hero = animation("hero").render_frame(0).rgba[:, ::-1].copy()
    solid = hero[..., 3] > 0
    keep = np.zeros_like(solid)
    keep[120, int(np.argmax(solid[100:].sum(0)))] = True
    while True:
        grown = keep.copy()
        grown[1:] |= keep[:-1]
        grown[:-1] |= keep[1:]
        grown[:, 1:] |= keep[:, :-1]
        grown[:, :-1] |= keep[:, 1:]
        grown &= solid
        if (grown == keep).all():
            break
        keep = grown
    hero[~keep] = 0
    hx = np.nonzero(hero[..., 3].any(0))[0]
    return hero[:, max(0, hx.min() - 6) : hx.max() + 7]


def frames_of(clip: str):
    """Every frame of a clip as RGBA on the body's cell (the glob is set
    where the nib would throw it from)."""
    n = CLIPS[clip][0]
    out = []
    for i in range(n):
        img = draw(pose_at(clip, i)).render().rgba
        if clip == "shot":
            cell = np.zeros((CELL, CELL, 4), dtype=np.uint8)
            cell[70 : 70 + SHOT_CELL, 90 : 90 + SHOT_CELL] = img
            img = cell
        out.append(img)
    return out


def preview(clip: str = "idle", scale: int = 4) -> Path:
    """Write target/paper-concepts/c_inkwing[_<clip>].gif (the hero standing
    beside it for scale) and, for the idle, c_inkwing_still.png."""
    from art.hero.render import save_gif

    n, fps, _ = CLIPS[clip]
    frames = frames_of(clip)
    seen = np.zeros((CELL, CELL), dtype=bool)
    for img in frames + frames_of("idle")[:1]:
        seen |= img[..., 3] > 0
    ys, xs = np.nonzero(seen)
    x0, x1 = max(0, xs.min() - 6), min(CELL, xs.max() + 7)
    y0 = max(0, ys.min() - 6)
    hero = _hero()
    h = CELL - y0 + 8
    w = (x1 - x0) + hero.shape[1]

    def compose(img):
        out = np.empty((h, w, 3), dtype=np.float64)
        out[:] = PREVIEW_BG
        out[CELL - y0 :] = PREVIEW_FLOOR

        def over(src, ox, oy):
            sh, sw = src.shape[:2]
            a = src[..., 3:4] / 255.0
            dst = out[oy : oy + sh, ox : ox + sw]
            dst[:] = dst * (1 - a) + src[..., :3] * a

        over(img[y0:CELL, x0:x1], 0, 0)
        over(hero[-(CELL - y0) :], x1 - x0, max(0, (CELL - y0) - hero.shape[0]))
        big = out.repeat(scale, 0).repeat(scale, 1)
        return np.clip(big, 0, 255).astype(np.uint8)

    OUT.mkdir(parents=True, exist_ok=True)
    gif = OUT / ("c_inkwing.gif" if clip == "idle" else f"c_inkwing_{clip}.gif")
    save_gif(gif, [compose(img) for img in frames], fps)
    if clip == "idle":
        Image.fromarray(compose(frames[0])).save(OUT / "c_inkwing_still.png")
    print(f"{gif}  ({TITLE} {clip}: {n} frames at {fps:g} fps)")
    return gif


def preview_all() -> list[Path]:
    """Every clip's GIF; the idle also as c_inkwing_idle.gif."""
    paths = [preview(clip) for clip in CLIPS]
    idle = OUT / "c_inkwing_idle.gif"
    idle.write_bytes(paths[0].read_bytes())
    return paths
