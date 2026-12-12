"""D — The Dune Lancer.

The chapter's heavy: a jackal-headed sentinel of scorched bronze, half
again the hero's height, standing over a lance longer than it is tall. The
lance is the threat, so the lance is the design:

- it is carried level, couched under the near forearm with the fist at the
  hip and the far hand guiding it ahead of the chest, the butt trailing
  behind the heels and the blade well past the snout. A lance held upright is a flag;
  held level it is a reach, and the player reads the distance it covers
  before they read anything else about the body;
- the blade is the one saturated thing on it: a long leaf of light blue
  desert glass, lit from inside and seated in a black edge so the bloom
  never eats its shape, a fifth of the lance's length on its own.
  The eyes and one inlay at the collar share its light, nothing else;
- the jackal head with two tall ears and the backward-bending hocks put it
  apart from the others at any size: the Burrower is low, the Scarab is
  round, the Priest is robed and upright. This one is a tall dog standing
  on its toes behind a spear;
- the weight is in the chest. A barrel of bronze over narrow hips, the
  shoulders capped, linen at the belt, and two sun-bleached strands of a
  headcloth streaming back off the skull in the hot wind.

The idle is one slow breath over two seconds. The chest swells a pixel,
the shoulders carry the lance up with it a beat late so the blade bobs at
the far end of the lever, the glass pulses with the breath and a glint
runs down the blade's edge once a loop. The headcloth and the belt flap
ripple on the wind the whole time; an ear flicks once.

Its moves are slow until they are not. It walks a step at a time on its
toes, the lance held level and the blade nodding at the end of the lever a
beat after each foot lands. The thrust draws the whole lance back past the
hip with the weight sunk onto the back leg and a glint run down the glass,
holds that long enough to be read, then throws the body, the arm and the
shaft forward together in three frames, so the point arrives a long way
past where it rested. The charge crouches lower than anything else it does,
the ears go flat and the back foot digs in; then it runs, low, the lance
level ahead of it and sand thrown up behind. It dies on its knees: the
lance drops out of its hands, the light goes out of the eyes, and it
topples forward over the shaft.
"""

from __future__ import annotations

import math
from dataclasses import dataclass, fields, replace

from art.joints import rigid
from art.motion import TAU, ease_wave, pulse, smooth
from tinyworld import Canvas, Material, Style

from .palette import (
    BODY,
    BODY_DEEP,
    CLOTH,
    OUTLINE,
    RIM,
    RIM_STRENGTH,
    VOID,
    eye,
    glass,
    use_cell,
)
from .space import space

TITLE = "The Dune Lancer"
HEIGHT_H = 1.6
# Wider than the body needs, for the thrust: the point travels most of a
# body length past where it rests. The figure is drawn as it was on a 192
# cell and set down whole (OX, OY) on this one, feet on the bottom row.
CELL = 256
FLOOR = CELL - 1
OX, OY = 16.0, float(CELL - 192)

CLIPS = {
    "idle": (48, 24.0, True),
    "walk": (32, 24.0, True),
    "attack": (30, 24.0, False),
    "charge_windup": (18, 24.0, False),
    "charge": (12, 24.0, True),
    "hurt": (6, 24.0, False),
    "dead": (40, 24.0, False),
}
# The point arrives here: thirteen frames of drawing back and holding, three
# of throwing it.
STRIKE_FRAMES = {"attack": 16}

use_cell(CELL)

# The shaft: a step brighter than the body so a 3 px line of it does not sink
# into the outline, and unlit by the rim so it stays a line.
SHAFT = Material(
    ["#1A0F08", "#3A2414", "#56361C", "#74502A"],
    line="#120A06",
    ambient=0.3,
    dither=0,
    rim=False,
)
# The far strand of the headcloth: the same linen, a step down.
CLOTH_DEEP = Material(
    ["#2A2018", "#3A2E22", "#5E4C38", "#86704F"],
    line="#1A120A",
    ambient=0.3,
    dither=0.02,
)
# Half the blade's width at its shoulder.
BLADE = 6.0
GLINT = Material(["#F2FAFF"], emissive=True)
# The black seat the glass sits in: a hard edge the bloom cannot eat.
EDGE = Material([OUTLINE], rim=False, ambient=1.0, dither=0)
# Sand kicked up by the feet: darker than the room's sand so it shows on it.
SAND = Material(["#9A7A4C"], rim=False, ambient=1.0, dither=0)


@dataclass
class Pose:
    """Where the Lancer is, in the terms the drawing uses."""

    breath: float = 0.0  # the chest swelling and settling, -1 to 1
    carry: float = 0.0  # the lance riding a beat behind the breath, -1 to 1
    wind: float = 0.0  # the phase of the hot wind through the cloth, 0 to 1
    gust: float = 0.5  # how hard it blows, 0 to 1
    glow: float = 0.5  # the glass, 0 to 1
    glint: float = -1.0  # a glint running down the blade, 0 to 1 (off below 0)
    ear: float = 0.0  # the near ear flicking back, 0 to 1
    bx: float = 0.0  # the body moved forward, px
    by: float = 0.0  # and down, px
    lean: float = 0.0  # the body pitched forward about the hips, radians
    gx: float = 0.0  # the near fist moved forward from the hip, px
    gy: float = 0.0  # and down
    slide: float = 0.0  # the shaft run forward through the fist, px
    reach: float = 30.0  # where along the shaft the far hand holds it, px
    tilt: float = 0.0  # the lance's point dipped, radians
    nf: float = 0.0  # the near foot moved forward, px
    nl: float = 0.0  # and lifted off the floor
    nr: float = 0.0  # and its long foot rolled, the toe trailing back, radians
    ff: float = 0.0  # the far foot moved forward
    fl: float = 0.0  # and lifted
    fr: float = 0.0  # and rolled
    dark: float = 0.0  # the light gone out of the eyes and the collar, 0 to 1
    # Once it has let go: where the lance is falling to (its grip point, in
    # the cell's pixels), at what angle, and how far it has fallen, 0 to 1.
    lance: tuple[float, float, float, float] | None = None
    dust: tuple[tuple[float, float, float], ...] = ()  # sand grains: x, y, r


def _mix(a: Pose, b: Pose, k: float) -> Pose:
    """Every number of `a` taken `k` of the way to `b`."""
    return replace(
        a,
        **{
            f.name: getattr(a, f.name) + (getattr(b, f.name) - getattr(a, f.name)) * k
            for f in fields(Pose)
            if isinstance(getattr(a, f.name), (int, float))
        },
    )


def _gait(p, stride, stance, height, roll):
    """A foot over one stride: planted and pushed back at an even speed for
    `stance` of it (the floor does not slide), the hock rising over the toe
    as it pushes off; then lifted, trailing, and swung through to reach."""
    p %= 1.0
    if p < stance:
        k = p / stance
        return stride / 2 - stride * k, 0.0, roll * smooth((k - 0.6) / 0.4)
    k = (p - stance) / (1 - stance)
    return (
        -stride / 2 + stride * smooth(k),
        height * math.sin(math.pi * k),
        roll * (1 - smooth(k / 0.6)) - 0.5 * roll * math.sin(math.pi * k) * k,
    )


def _kicked(t, at, foot, count, spread, seed):
    """Sand thrown back and up off a foot, `t` a loop phase; grains born at
    `at` rise, slow and settle, each with its own reach."""
    out = []
    for k in range(count):
        age = (t - at - k * 0.04) % 1.0 / spread
        if age >= 1.0:
            continue
        r = 0.5 + 0.5 * math.sin(seed * 7.1 + k * 2.3)
        dx = -(7 + 11 * r) * smooth(min(1.0, age * 1.6))
        dy = -(5 + 6 * (1 - r)) * math.sin(math.pi * age)
        out.append((foot + dx - k, FLOOR - 2 + dy, 1.6 - 1.1 * age))
    return out


def pose_at(clip: str, i: int) -> Pose:
    n, _, loops = CLIPS[clip]
    t = i / n if loops else i / max(1, n - 1)
    if clip == "idle":
        run = (t - 0.52) / 0.22
        return Pose(
            breath=ease_wave(t, 1),
            carry=ease_wave(t, 1, -0.12),
            wind=t,
            gust=0.55 + 0.35 * ease_wave(t, 1, 0.3),
            glow=0.42 + 0.5 * smooth(pulse(t, 0.3, 0.4)),
            glint=run if 0.0 <= run <= 1.0 else -1.0,
            ear=smooth(pulse(t, 0.86, 0.06)),
        )
    rest = pose_at("idle", 0)
    if clip == "walk":
        # Two steps a loop. Each foot lands at the front of its stride and
        # the mass settles onto it a frame later; the blade, at the end of a
        # long lever, nods a beat after that.
        nf, nl, nr = _gait(t, 24.0, 0.6, 8.0, 0.45)
        ff, fl, fr = _gait(t + 0.5, 24.0, 0.6, 8.0, 0.45)
        land = math.cos(TAU * (2 * t - 0.06))
        return replace(
            rest,
            nf=nf - 1,
            nl=nl,
            nr=nr,
            ff=ff - 1,
            fl=fl,
            fr=fr,
            by=1.0 + land,
            breath=0.4 * land,
            carry=math.cos(TAU * (2 * t - 0.18)),
            tilt=-0.012 * math.cos(TAU * (2 * t - 0.24)),
            lean=0.03,
            wind=2 * t,
            gust=0.7 + 0.2 * ease_wave(t, 2),
            glow=0.45 + 0.15 * abs(ease_wave(t, 2)),
        )
    if clip == "attack":
        s = STRIKE_FRAMES["attack"]
        drawn = replace(
            rest,
            bx=-6,
            by=2,
            lean=-0.07,
            gx=-13,
            gy=-1,
            tilt=-0.03,
            carry=0.0,
            breath=-0.6,
            ff=-5,
            glow=0.95,
            gust=0.8,
        )
        thrust = replace(
            drawn,
            bx=12,
            by=5,
            lean=0.12,
            gx=24,
            gy=-3,
            slide=10,
            reach=14,
            tilt=0.005,
            breath=0.7,
            nf=18,
            ff=2,
            glow=1.0,
            ear=1.0,
        )
        if i <= s - 3:
            q = _mix(rest, drawn, smooth(i / (s - 3)))
            run = (i - (s - 9)) / 6
            q.glint = run if 0.0 <= run <= 1.0 else -1.0
        elif i <= s:
            k = ((i - (s - 3)) / 3) ** 1.4
            q = _mix(drawn, thrust, k)
            q.nl = 7.0 * math.sin(math.pi * k)
        elif i <= s + 5:
            # Held out at full length; the blade shivers from the stop.
            q = replace(thrust, tilt=thrust.tilt + 0.012 * (-1) ** i * (s + 6 - i) / 6)
        else:
            k = smooth((i - s - 5) / (n - 1 - s - 5))
            q = _mix(thrust, rest, k)
            q.nl = 6.0 * math.sin(math.pi * k)
        q.wind = 1.25 * t
        return q
    crouch = replace(
        rest,
        by=10,
        lean=0.22,
        gx=4,
        gy=2,
        tilt=-0.03,
        carry=0.0,
        breath=-0.4,
        nf=6,
        ff=-12,
        ear=1.0,
        glow=0.95,
        gust=0.9,
    )
    if clip == "charge_windup":
        # Down into the crouch over the first two thirds, the back foot
        # scraping back to dig in; then held, trembling, the glass hot.
        k = smooth(min(1.0, t / 0.62))
        q = _mix(rest, crouch, k)
        q.fl = 5.0 * math.sin(math.pi * smooth(min(1.0, max(0.0, (t - 0.15) / 0.4))))
        if t > 0.62:
            q.by += float(i % 2)
            q.glow = 1.0
        run = (t - 0.55) / 0.35
        q.glint = run if 0.0 <= run <= 1.0 else -1.0
        q.wind = 1.4 * t
        if 0.3 < t:
            q.dust = tuple(_kicked(min(t, 0.999), 0.3, OX + 52 + q.ff, 5, 0.7, 3.0))
        return q
    if clip == "charge":
        # A low run, two strides a loop, every foot off the floor for longer
        # than it is on it; the lance does not move off level.
        nf, nl, nr = _gait(t * 2, 40.0, 0.42, 9.0, 0.7)
        ff, fl, fr = _gait(t * 2 + 0.5, 40.0, 0.42, 9.0, 0.7)
        land = math.cos(TAU * (4 * t - 0.08))
        q = replace(
            crouch,
            nf=nf - 2,
            nl=nl,
            nr=nr,
            ff=ff - 6,
            fl=fl,
            fr=fr,
            by=9.0 + land,
            tilt=-0.03 - 0.008 * math.cos(TAU * (4 * t - 0.25)),
            wind=3 * t,
            gust=1.0,
            glow=0.85 + 0.1 * abs(ease_wave(t, 2)),
        )
        # Thrown back off each toe as it pushes off, twice a loop per foot.
        q.dust = tuple(
            grain
            for at, foot, seed in (
                (0.21, OX + 70, 1.0),
                (0.71, OX + 70, 2.0),
                (0.46, OX + 45, 3.0),
                (0.96, OX + 45, 4.0),
            )
            for grain in _kicked(t, at, foot, 3, 0.3, seed)
        )
        return q
    if clip == "hurt":
        flinch = replace(
            rest,
            bx=-4,
            by=1,
            lean=-0.13,
            gy=-2,
            tilt=-0.08,
            carry=0.0,
            breath=-1.0,
            glow=1.0,
            ear=1.0,
            gust=0.8,
        )
        return replace(_mix(rest, flinch, 1.0 - smooth(t)), wind=0.6 * t)
    # Dead: rocked back by the blow, down onto its knees as the lance drops
    # out of its hands, then over forward onto its face.
    rock = smooth(t / 0.12)
    kneel = smooth((t - 0.12) / 0.3)
    fall = min(1.0, max(0.0, (t - 0.42) / 0.3)) ** 2
    settle = math.sin(math.pi * min(1.0, max(0.0, (t - 0.72) / 0.12)))
    q = replace(
        rest,
        bx=-3 * rock * (1 - kneel) + 2 * kneel + 8 * fall,
        by=24 * kneel + 3 * fall - 1.5 * settle,
        lean=-0.12 * rock * (1 - kneel) + 0.2 * kneel + 1.12 * fall,
        gx=6 * kneel,
        gy=8 * kneel,
        nf=-4 * kneel,
        ff=-6 * kneel,
        nr=-1.15 * kneel,
        fr=-1.15 * kneel,
        carry=0.0,
        breath=-1.0 * kneel,
        glow=max(0.0, 0.9 - 1.4 * t),
        dark=smooth((t - 0.3) / 0.3),
        ear=rock * (1 - kneel),
        gust=0.6,
        wind=0.8 * t,
    )
    # The lance leaves the fist at 0.18 and falls point first, then lies
    # level on the sand in front of it with a small bounce.
    drop = min(1.0, max(0.0, (t - 0.18) / 0.22))
    land = math.sin(math.pi * min(1.0, max(0.0, (t - 0.4) / 0.1)))
    if drop > 0.0:
        q.lance = (
            OX + 82.0,
            FLOOR - 7.5 - 2.0 * land,
            0.14 * math.sin(math.pi * drop) - 0.02 * land,
            drop * drop,
        )
    return q


def _r(v):
    return float(round(v))


def _wave(f, root, length, angle, widths, phase, amp, mat, group, segs=6):
    """A strip of cloth thrown from `root` along `angle` and rippling with a
    wave that runs from the root out to the free end; `phase` is in turns."""
    pts = []
    ca, sa = math.cos(angle), math.sin(angle)
    nx, ny = -sa, ca
    for k in range(segs + 1):
        s = k / segs
        d = amp * s * math.sin(TAU * (phase - 0.8 * s))
        pts.append(
            (root[0] + ca * length * s + nx * d, root[1] + sa * length * s + ny * d)
        )
    ws = [widths[0] + (widths[1] - widths[0]) * k / segs for k in range(segs + 1)]
    f.ribbon(pts, ws, mat, group=group)


def _bend(a, b, la, lb, side):
    """The joint between `a` and `b` on two lengths, bent to `side`."""
    dx, dy = b[0] - a[0], b[1] - a[1]
    d = min(max(math.hypot(dx, dy), 1e-6), la + lb - 1e-6)
    ux, uy = dx / max(math.hypot(dx, dy), 1e-6), dy / max(math.hypot(dx, dy), 1e-6)
    s = (la * la - lb * lb + d * d) / (2 * d)
    h = side * math.sqrt(max(0.0, la * la - s * s))
    return (a[0] + ux * s - uy * h, a[1] + uy * s + ux * h)


def _limb(rest_a, rest_j, rest_b):
    """Lengths and bend of a two-length limb from its rest pose."""
    la = math.dist(rest_a, rest_j)
    lb = math.dist(rest_j, rest_b)
    side = min(
        (1.0, -1.0), key=lambda s: math.dist(_bend(rest_a, rest_b, la, lb, s), rest_j)
    )
    return la, lb, side


# The legs at rest, hip, knee, hock and toe, as the idle draws them.
X0 = 64.0
NEAR_LEG = ((X0 + 6, 141.0), (X0 + 17, 154.0), (X0 + 5, 165.0), (X0 + 12, 188.0))
FAR_LEG = ((X0 - 4, 141.0), (X0 + 2, 155.0), (X0 - 14, 165.0), (X0 - 9, 188.0))
# The arms at rest: shoulder, elbow, hand.
NEAR_ARM = _limb((X0 + 12, 119.0), (X0 - 1, 131.0), (X0 + 8, 139.0))
FAR_ARM = _limb(
    (X0 + 4, 118.0),
    (X0 + 25, 130.0),
    (X0 + 8 + 30 * math.cos(0.03), 139.0 + 30 * math.sin(0.03)),
)


def _fold(hip, toe, roll, rest):
    """Knee, hock and toe for a leg from `hip` to `toe`. The long foot keeps
    its rest slant, turned by `roll` (toe trailing back when positive); the
    thigh and shin keep their lengths and bend the knee forward to reach the
    hock. A hock out of their reach is drawn in to it, the foot with it."""
    h0, k0, c0, t0 = rest
    la, lb, side = _limb(h0, k0, c0)
    vx, vy = c0[0] - t0[0], c0[1] - t0[1]
    cr, sr = math.cos(roll), math.sin(roll)
    hock = (toe[0] + cr * vx - sr * vy, toe[1] + sr * vx + cr * vy)
    reach = rigid(hip, hock, min(math.dist(hip, hock), la + lb - 1e-3))
    toe = (toe[0] + reach[0] - hock[0], toe[1] + reach[1] - hock[1])
    return _bend(hip, reach, la, lb, side), reach, toe


def _leg(f, hip, knee, hock, toe, mat, group, thick):
    """A jackal's leg: a short thigh forward, the shin back to a hock set high
    off the floor, then the long, thin foot standing near upright on its toes."""
    f.capsule(hip, knee, 6.6 * thick, mat, end_radius=4.6 * thick, group=group)
    f.capsule(knee, hock, 4.2 * thick, mat, end_radius=3.0 * thick, group=group)
    f.ellipse(hock, (3.2 * thick, 3.0 * thick), mat, group=group)
    f.capsule(hock, toe, 2.6 * thick, mat, end_radius=2.2 * thick, group=group)
    f.polygon(
        [
            (toe[0] - 3, toe[1] - 3),
            (toe[0] + 4, toe[1] - 3),
            (toe[0] + 9, toe[1] + 3.5),
            (toe[0] - 4, toe[1] + 3.5),
        ],
        mat,
        normal=(0.1, -0.6, 0.8),
        group=group,
    )


def draw(q: Pose) -> Canvas:
    use_cell(CELL)
    f = Canvas(
        size=space.size,
        style=Style(rim=RIM, rim_strength=RIM_STRENGTH, outline=OUTLINE),
    )

    # Whole pixels for the mass: a sub-pixel settle only crawls the shading.
    rise = _r(-1.2 * q.breath)
    lift = _r(-1.4 * q.carry)
    w = q.wind
    gust = q.gust

    # The skeleton, facing right, the hips over the feet, drawn as on the
    # 192 cell and carried by `at`: pitched `lean` about the hips, moved by
    # (bx, by) and set down on this cell.
    x = X0
    bx, by = _r(q.bx) + OX, _r(q.by) + OY
    cl, sl = math.cos(q.lean), math.sin(q.lean)

    def at(px, py):
        dx, dy = px - x, py - 141.0
        return (x + cl * dx - sl * dy + bx, 141.0 + sl * dx + cl * dy + by)

    hip = at(x, 141.0)
    chest = at(x + 6, 122.0 + rise)
    neck = at(x + 16, 111.0 + rise)
    hx, hy = at(x + 23, 101.0 + rise)

    def head(px, py):
        return at(x + 23 + px, 101.0 + rise + py)

    # --- the lance's line ---------------------------------------------------
    # Couched: the near fist at the hip clamps it under the forearm, the far
    # hand guides it out in front of the chest. It pivots in the near fist,
    # so the breath lifts the fist a pixel and the blade answers with three.
    grip = at(x + 8 + q.gx, 139.0 + lift + q.gy)
    tilt = 0.03 - 0.02 * q.carry + q.tilt
    lx, ly = grip[0] + math.cos(tilt) * q.slide, grip[1] + math.sin(tilt) * q.slide
    if q.lance is not None:
        fx, fy, fa, k = q.lance
        lx, ly, tilt = lx + (fx - lx) * k, ly + (fy - ly) * k, tilt * (1 - k) + fa
    ca, sa = math.cos(tilt), math.sin(tilt)
    nx, ny = -sa, ca

    def along(s, off=0.0):
        return (lx + ca * s + nx * off, ly + sa * s + ny * off)

    # --- the headcloth, streaming back off the skull ----------------------------
    # Linen knotted behind the ears and thrown back by the hot wind: the
    # only thing above the shaft that moves.
    for k, (ln, wd, ph) in enumerate(((19.0, 6.0, 0.0), (14.0, 4.6, 0.22))):
        _wave(
            f,
            head(-5, 2 + 3 * k),
            ln + 5.0 * gust,
            math.pi - 0.12 + 0.18 * k - 0.08 * gust + 0.5 * q.lean,
            (wd, 2.4),
            w + ph,
            1.2 + 0.8 * gust,
            CLOTH_DEEP if k else CLOTH,
            f"headcloth{k}",
        )

    # --- the far arm, reaching forward to guide the shaft -----------------------
    # The upper arm is hidden by the chest; the forearm comes out in front of
    # it and the hand closes on the shaft ahead of the body.
    # Both lengths of the arm hold: a hand posed past its reach slides back
    # along the shaft to where the arm can hold it.
    far_shoulder = at(x + 4, 118.0 + rise)
    reach = FAR_ARM[0] + FAR_ARM[1] - 1e-3
    if q.lance is None:
        s = q.reach - q.slide
        far_hand = along(s)
        if math.dist(far_shoulder, far_hand) > reach:
            ox, oy = lx - far_shoulder[0], ly - far_shoulder[1]
            b = ca * ox + sa * oy
            disc = b * b - (ox * ox + oy * oy - reach * reach)
            if disc >= 0:
                s = min(
                    (-b - math.sqrt(disc), -b + math.sqrt(disc)),
                    key=lambda r: abs(r - s),
                )
            far_hand = along(s)
    else:
        far_hand = at(x + 30, 145.0)
    far_hand = rigid(
        far_shoulder, far_hand, min(math.dist(far_shoulder, far_hand), reach)
    )
    far_elbow = _bend(far_shoulder, far_hand, *FAR_ARM)
    f.capsule(far_shoulder, far_elbow, 4.6, BODY_DEEP, end_radius=3.8, group="far_arm")
    f.capsule(far_elbow, far_hand, 3.8, BODY_DEEP, end_radius=3.2, group="far_arm")

    # --- the legs -----------------------------------------------------------------
    # The far one a step deeper and a pace back.
    for rest, fwd, up, roll, mat, group, thick in (
        (FAR_LEG, q.ff, q.fl, q.fr, BODY_DEEP, "far_leg", 0.95),
        (NEAR_LEG, q.nf, q.nl, q.nr, BODY, "near_leg", 1.0),
    ):
        leg_hip = at(*rest[0])
        toe = (rest[3][0] + OX + fwd, rest[3][1] + OY - up)
        knee, hock, toe = _fold(leg_hip, toe, roll, rest)
        _leg(f, leg_hip, knee, hock, toe, mat, group, thick)

    # --- the body --------------------------------------------------------------
    # A barrel of bronze over narrow hips: the weight is all above the belt.
    f.capsule(hip, chest, 7.0, BODY, end_radius=13.0, group="trunk")
    f.ellipse(
        at(x + 9, 121.0 + rise),
        (13.5, 11.0 + 0.4 * q.breath),
        BODY,
        rotation=q.lean,
        group="trunk",
    )

    # The linen at the belt: a short wrap, and one long flap off the back of
    # it that the wind lifts.
    f.polygon(
        [
            at(x - 9, 137),
            at(x + 11, 136),
            at(x + 14, 148),
            at(x + 4, 150),
            at(x - 6, 149),
            at(x - 12, 146 - 2.0 * gust),
        ],
        CLOTH,
        normal=(0.15, -0.3, 0.9),
        bulge=0.6,
        group="kilt",
    )
    f.capsule(at(x - 9, 138), at(x + 11, 137), 1.4, BODY_DEEP, group="belt")
    _wave(
        f,
        at(x - 9, 140.0),
        11.0,
        math.pi * 0.62 + 0.15 * gust + q.lean,
        (5.0, 3.0),
        w + 0.1,
        1.0 + 0.6 * gust,
        CLOTH_DEEP,
        "flap",
        segs=5,
    )

    # --- the neck and the head -------------------------------------------------
    f.capsule(chest, neck, 9.0, BODY, end_radius=6.0, group="neck")
    # Two tall ears, set back on the skull: the shape that says jackal from
    # across the room. The far one a step darker and a little behind.
    f.polygon(
        [head(-7, -4), head(-9, -16), head(-1, -6)],
        BODY_DEEP,
        normal=(-0.2, -0.3, 0.9),
        group="far_ear",
    )
    flick = 3.0 * q.ear
    f.polygon(
        [head(-4, -4), head(-4 - flick, -17 + flick * 0.5), head(3, -6)],
        BODY,
        normal=(0.2, -0.4, 0.9),
        group="ear",
    )
    f.polygon(
        [head(-3, -7), head(-3.5 - flick, -13 + flick * 0.5), head(0.6, -7)],
        VOID,
        group="ear",
        lines=False,
    )
    f.ellipse((hx, hy), (7.5, 6.5), BODY, rotation=q.lean, group="head")
    # The muzzle: long and narrow, tipped slightly down.
    f.polygon(
        [head(2, -4), head(17, 1), head(17, 4), head(2, 5)],
        BODY,
        normal=(0.25, -0.5, 0.8),
        group="head",
    )
    f.polygon(
        [head(4, 5), head(15, 4), head(3, 8)],
        BODY_DEEP,
        normal=(0.0, 0.4, 0.9),
        group="jaw",
    )
    # A band of black across the eye, and the eye burning in it.
    f.polygon(
        [head(-2, -2), head(7, -1), head(6, 2), head(-2, 1)],
        VOID,
        group="head",
        lines=False,
    )
    lit = q.dark < 0.5
    f.ellipse(
        head(3.5, 0.2),
        (1.6, 1.0),
        eye(q.glow) if lit else VOID,
        rotation=q.lean,
        group="eye",
    )

    # The collar: a broad bronze gorget with the one inlay of glass at its
    # front, beating with the blade.
    f.ellipse(
        at(x + 12, 113.0 + rise),
        (10.0, 5.0),
        BODY,
        rotation=0.35 + q.lean,
        group="collar",
    )
    f.ellipse(
        at(x + 19, 116.0 + rise),
        (1.6, 1.6),
        glass(q.glow * 0.8) if lit else BODY_DEEP,
        group="inlay",
    )

    # --- the lance -------------------------------------------------------------
    # The shaft, end to end, in front of the belly, a weighted pommel at the
    # butt.
    butt = along(-50.0)
    f.capsule(butt, along(64.0), 1.9, SHAFT, group="shaft")
    f.ellipse(butt, (3.2, 2.6), BODY, rotation=tilt, group="butt")
    # The far hand closed on the shaft ahead of the chest.
    f.ellipse(far_hand, (3.4, 3.2), BODY_DEEP, group="far_fist")
    # The socket the glass is seated in, and a short bronze crossbar through
    # it: a wing-spear's stop, so the end reads as a spearhead.
    f.capsule(along(60.0), along(68.0), 2.8, BODY, end_radius=2.2, group="socket")
    f.polygon(
        [along(63.0, -6.5), along(66.0, -1.5), along(66.0, 1.5), along(63.0, 6.5)],
        BODY,
        normal=(0.3, -0.3, 0.9),
        group="socket",
    )
    # The blade: a long leaf of desert glass seated in a black edge so its
    # shape survives the bloom. Two facets off its ridge: the upper turned to
    # the sun and lit pale, the lower turned away and a deeper blue.
    tip = along(106.0)

    def leaf(grow):
        return [
            along(67.0 - grow, 0.0),
            along(68.0 - grow, -2.8 - grow),
            along(78.0, -BLADE - grow),
            (tip[0] + ca * grow, tip[1] + sa * grow),
            along(78.0, BLADE + grow),
            along(68.0 - grow, 2.8 + grow),
        ]

    f.polygon(leaf(1.0), EDGE, group="blade_edge", lines=False, outline=False)
    # Never the flaring ramp: at its peak the whole leaf would bloom to white
    # and lose its shape. The ridge carries the pulse to white instead.
    mat = glass(min(q.glow, 0.6))
    f.polygon(
        [along(68.0), along(68.0, -2.8), along(78.0, -BLADE), tip],
        mat,
        normal=(0.0, -0.85, 0.4),
        group="blade",
        lines=False,
    )
    f.polygon(
        [along(68.0), along(68.0, 2.8), along(78.0, BLADE), tip],
        mat,
        normal=(0.0, 0.95, 0.2),
        group="blade",
        lines=False,
    )
    # The ridge between the facets, where the light inside the glass gathers.
    f.capsule(
        along(69.0),
        along(100.0),
        0.5,
        eye(q.glow),
        group="ridge",
        lines=False,
        outline=False,
    )
    # A glint running from the socket to the point along the upper edge.
    if q.glint >= 0.0:
        s = 74.0 + 26.0 * smooth(q.glint)
        f.capsule(
            along(s - 2.5, -1.6),
            along(s + 2.5, -1.2),
            0.6,
            GLINT,
            group="glint",
            lines=False,
            outline=False,
        )

    # --- the near arm: elbow back, forearm clamping the shaft to the hip -------
    near_shoulder = at(x + 12, 119.0 + rise)
    near_elbow = _bend(near_shoulder, grip, *NEAR_ARM)
    f.ellipse(near_shoulder, (8.0, 6.5), BODY, rotation=0.3 + q.lean, group="pauldron")
    f.capsule(near_shoulder, near_elbow, 5.0, BODY, end_radius=4.0, group="near_arm")
    f.capsule(near_elbow, grip, 4.0, BODY, end_radius=3.6, group="near_arm")
    f.ellipse(grip, (3.8, 3.6), BODY, group="fist")

    # --- sand off the feet --------------------------------------------------------
    for gx, gy, r in q.dust:
        if r > 0.3:
            f.ellipse((gx, gy), (r, r * 0.8), SAND, group="sand", lines=False)
    return f
