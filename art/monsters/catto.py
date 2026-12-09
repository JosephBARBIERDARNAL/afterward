"""The cat: a half-H of shoulder blades, held low, with one red eye.

The pack draws it as a flat cut-out seen from the side, its tail a single
pixel-wide curl, and then opens a mouth taller than the whole animal to bite
with. Both are kept: the body is still only 34 px, and the mouth is still
absurd, because that is the joke the pack is telling and it is what makes a
34 px animal frightening.

Everything else is built like the animal. The body is one tube along a
spine that flexes, so the back dips between haunch and shoulder and the
belly tucks up behind the ribs. The legs are jointed as a cat's are and
solved from where their paws stand: a foreleg is a near-straight column
with its elbow behind, and a hind leg stands on its toes, its knee forward
and its hock back. The tail is a chain whose every link takes the root's
angle from a moment earlier, so it follows through after whatever the body
did. The mouth splits the head instead of growing out of it: the skull
tips back with the upper jaw, the lower one drops, and cheek skin stretches
across the hinge.

Its two attacks are drawn apart. `pounce` is the leap it opens from a few H
away, and `attack` is the bite it uses once it is on you. It moves at 4 H a
second, which is a gallop for an animal this size, so `walk` is a gallop.
"""

from __future__ import annotations

import math
from dataclasses import dataclass, field, replace

import numpy as np

from art.motion import ease_wave, pulse, smooth, wave
from tinyworld import Canvas, Material, Shape, Style

from .palette import (
    BLOOD,
    BONE,
    EYE,
    EYE_HOT,
    OUTLINE,
    RIM,
    RIM_STRENGTH,
    SHADE,
    SHADE_DEEP,
)
from .space import space

TITLE = "the cat"
HEIGHT_H = 0.5
CELL = 112

CLIPS = {
    "idle": (32, 12.0, True),
    "walk": (12, 36.0, True),
    "attack": (16, 24.0, False),
    "pounce": (10, 24.0, False),
    "jump": (8, 24.0, False),
    "fall": (6, 18.0, True),
    "hurt": (6, 24.0, False),
    "dead": (24, 24.0, False),
}
# The frame each attack lands on. The game spreads the frames before it over
# the wind-up. The bite lands as the jaws shut, so the gape is the telegraph
# and the snap is the blow. `pounce` is all telegraph: `update_enemy_ai`
# throws the cat into `jump` the instant the wind-up ends, so the last frame
# is where it leaves.
STRIKE_FRAMES = {"attack": 6, "pounce": 9}
STRIKE = None

MID = 56.0
FLOOR = 110.5
PAW_Y = FLOOR - 1.3
HIP_Y = 98.0
HALF = 9.0  # pelvis to the middle of the back, and on to the shoulder
# Bone lengths. The hind leg is thigh, shin and the long foot a cat stands
# on the toes of; the foreleg is upper arm, forearm and a short pastern.
THIGH, SHIN, META = 4.8, 5.0, 4.0
UPPER, FORE, PASTERN = 4.6, 4.4, 2.2
# Where each paw rests, ahead of its joint. Legs are listed far hind, far
# fore, near hind, near fore: drawn in that order, far pair behind the body.
REST_DX = (1.0, -0.5, 1.0, -0.5)
TAIL_LINKS, TAIL_LINK = 8, 2.7

# Hide with its top steps lifted a little over the palette's, so the cat's
# back and flank read against the chapter's dark tiles; the floor of the
# ramp is the palette's own near-black.
CAT = Material(
    ["#06050e", "#0d0b1c", "#15122a", "#1f1a38", "#2c2650"],
    line="#040308",
    ambient=0.12,
)
INNER_EAR = Material(["#0b0610", "#1d0a1c"], rim=False, ambient=0.4, dither=0)

# The square of the idle's first frame the off-screen marker shows.
HEAD_PX = (61, 78, 24)


@dataclass
class Pose:
    mid: float = MID
    base: float = 0.0  # the whole animal lifted off the floor
    crouch: float = 0.0  # the body sunk onto its legs, in px
    stretch: float = 0.0  # the spine drawn out (+) or gathered (-), in px
    arch: float = 0.0  # the back bowed up (+) or sagging (-), in px
    pitch: float = 0.0  # the body tipped, front up (+), radians
    hips: float = 0.0  # the haunch raised (+) off the spine's line, in px
    neck: float = 0.0  # the head carried higher (+) on the neck, in px
    head: tuple = (0.0, 0.0)  # the head off its rest, in px
    head_rot: float = 0.0  # the head tipped, nose down (+), radians
    jaw: float = 0.0  # 0 shut, 1 the mouth thrown wide
    eye: float = 1.0  # 0 shut, 1 open, 2 wide and burning
    ears: float = 0.0  # 0 up, 1 flat back
    ear_flick: float = 0.0  # the near ear turned back on its own
    tail_root: float = -1.0  # the root's angle, 0 straight back, + up
    tail_curl: float = 0.32  # added at each link
    tail_swish: float = 0.0  # a sway that grows toward the tip
    tail_puff: float = 0.0  # fur standing up along it, in px
    tail_drag: float = 1.0  # how far it hangs behind the body's rise or fall
    tail: tuple = ()  # every link's angle, filled in by `pose_at`
    smear: float = 0.0  # how far the head came this frame, drawn as a blur
    paws: tuple = field(default_factory=lambda: ((0.0, 0.0, 0.3),) * 4)


# --- geometry ---------------------------------------------------------------


def _v(x, y):
    return np.array([x, y], dtype=np.float64)


def _rot(v, a):
    c, s = math.cos(a), math.sin(a)
    return _v(v[0] * c - v[1] * s, v[0] * s + v[1] * c)


def tube(points, radii) -> Shape:
    """One smooth limb or body through `points`, `radii[i]` thick at each:
    every pixel is lit as part of whichever stretch it is nearest to,
    relative to that stretch's own thickness, so the joins carry no seam."""
    xx, yy = space.geometry.xx, space.geometry.yy
    best = np.full(xx.shape, np.inf)
    nx = np.zeros(xx.shape)
    ny = np.zeros(xx.shape)
    for (a, b), (ra, rb) in zip(zip(points, points[1:]), zip(radii, radii[1:])):
        dx, dy = b[0] - a[0], b[1] - a[1]
        ll = dx * dx + dy * dy
        t = (
            np.zeros_like(xx)
            if ll < 1e-9
            else np.clip(((xx - a[0]) * dx + (yy - a[1]) * dy) / ll, 0, 1)
        )
        r = ra + (rb - ra) * t
        ox, oy = xx - (a[0] + t * dx), yy - (a[1] + t * dy)
        q = np.sqrt(ox * ox + oy * oy) / r
        closer = q < best
        best = np.where(closer, q, best)
        nx = np.where(closer, ox / r, nx)
        ny = np.where(closer, oy / r, ny)
    nz = np.sqrt(np.clip(1 - nx * nx - ny * ny, 0, 1))
    return Shape(best <= 1, np.stack([nx, ny, nz]))


def _reach(a, c, l1, l2, bend):
    """The middle joint of a two-bone limb from `a` to `c`, bent to the side
    `bend` names (-1 forward of the line, +1 behind it). Out of reach, the
    bones give up to a fifth of their length before the end is pulled in."""
    d = c - a
    dist = float(np.hypot(*d)) or 1e-6
    total = l1 + l2
    if dist > total:
        k = min(dist / total, 1.2)
        l1, l2 = l1 * k, l2 * k
        dist = min(dist, l1 + l2 - 1e-3)
        c = a + d / np.hypot(*d) * dist
    dist = max(dist, abs(l1 - l2) + 1e-3)
    cos_a = (l1 * l1 + dist * dist - l2 * l2) / (2 * l1 * dist)
    ang = math.acos(max(-1.0, min(1.0, cos_a)))
    base = math.atan2(c[1] - a[1], c[0] - a[0])
    return a + l1 * _v(math.cos(base + bend * ang), math.sin(base + bend * ang)), c


def _tuft(f, root, toward, wide, mat, group):
    """A point of fur standing off an edge: a sliver from `root` to `toward`."""
    d = toward - root
    n = _v(-d[1], d[0]) / (np.hypot(*d) or 1.0) * wide
    f.polygon([root + n, toward, root - n], mat, normal=(-0.2, -0.5, 1), group=group)


# --- the drawing ------------------------------------------------------------


def _hind(f, hip, paw, tilt, mat, group, tufts, bias=0.0):
    """A hind leg: on its toes, knee forward, hock back. `tilt` lays the
    long foot over from upright, heel lifting as it pushes off."""
    hock = paw + META * _v(-math.sin(tilt), -math.cos(tilt))
    knee, hock = _reach(hip, hock, THIGH, SHIN, -1)
    f.draw(
        tube([hip, knee, hock, paw], [3.4, 2.0, 1.35, 1.25]),
        mat,
        group=group,
        light_bias=bias,
    )
    f.ellipse(paw + _v(1.0, 0.1), (2.1, 1.25), mat, group=group, light_bias=bias)
    if tufts:
        back = hock - knee
        _tuft(f, hock, hock + _v(-1.2, 0.4) + back * 0.15, 0.7, mat, group)


def _fore(f, joint, paw, flex, mat, group, bias=0.0):
    """A foreleg: a near-straight column, its elbow behind. `flex` swings
    the paw back under the wrist as it is picked up (-) or reaches (+)."""
    wrist = paw + PASTERN * _v(-math.sin(flex), -math.cos(flex))
    elbow, wrist = _reach(joint, wrist, UPPER, FORE, 1)
    f.draw(
        tube([joint, elbow, wrist, paw], [2.9, 1.9, 1.4, 1.25]),
        mat,
        group=group,
        light_bias=bias,
    )
    f.ellipse(paw + _v(0.9, 0.1), (2.0, 1.2), mat, group=group, light_bias=bias)
    _tuft(f, elbow + _v(-0.6, 0.4), elbow + _v(-2.0, 1.6), 0.6, mat, group)


def _jaw(f, hinge, ang, span, open_, upper):
    """One jaw: a bone tapering from the hinge to its tip, its gum along the
    edge that faces the gap, a canine near the front standing over the rest
    of the teeth. Teeth grow out as the mouth opens, so a mouth barely
    parted shows a glint of them rather than a comb."""
    d = _v(math.cos(ang), math.sin(ang))
    inner = _v(-d[1], d[0]) * (1 if upper else -1)  # toward the other jaw
    tip = hinge + d * span
    group = "jaw_up" if upper else "jaw_low"
    if not upper:
        # The tongue, lying along the floor of the mouth.
        f.capsule(
            hinge + d * span * 0.15 + inner * 0.9,
            hinge + d * span * 0.62 + inner * 1.1,
            1.3,
            BLOOD,
            end_radius=1.0,
            group="tongue",
            lines=False,
        )
    f.draw(
        tube(
            [hinge - inner * (2.6 if upper else 2.2), tip - inner * 0.9],
            [2.8 if upper else 2.4, 1.0],
        ),
        CAT if upper else SHADE,
        group=group,
    )
    if open_ < 0.08:
        return
    f.capsule(
        hinge + d * 1.5,
        tip - d * 0.6,
        0.8,
        BLOOD,
        end_radius=0.55,
        group="gum",
        lines=False,
        light_bias=-0.1,
    )
    grow = min(1.0, open_ / 0.45)
    # Barely parted, only the canine shows; the rest come in as it opens,
    # so a small gap never fills with a block of white.
    for at, long, wide, shown in (
        (0.42, 1.7, 0.9, 0.7),
        (0.57, 1.9, 0.9, 0.45),
        (0.79, 3.8, 1.15, 0.0),
        (0.94, 1.3, 0.7, 0.7),
    ):
        if open_ < shown:
            continue
        root = hinge + (tip - hinge) * at
        f.polygon(
            [root - d * wide, root + d * wide, root + inner * (0.6 + long * grow)],
            BONE,
            normal=(-0.3, -0.4, 1),
            group="teeth",
            light_bias=-0.12,
        )


def _head(f, hc, p):
    """Skull, muzzle, ears and eye about `hc`, and the mouth when it opens.
    Opening it tips the skull back with the upper jaw while the lower drops,
    and cheek skin stretches across the hinge, so the head splits."""
    gape = min(p.jaw, 1.0) * 1.2
    # Most of the gape is the lower jaw dropping, so the mouth opens at
    # what is in front of it rather than at the sky.
    th = p.head_rot - gape * 0.25  # the skull rides on the upper jaw
    low = p.head_rot + gape * 0.75

    def at(x, y, a=th):
        return hc + _rot((x, y), a)

    # The far ear, behind everything of the head.
    flick = p.ear_flick
    far_tip = (1 - p.ears) * _v(-2.4, -8.4) + p.ears * _v(-7.4, -3.6)
    f.polygon(
        [at(-4.0, -2.4), at(-0.6, -3.6), at(*far_tip)],
        SHADE_DEEP,
        normal=(-0.3, -0.4, 1),
        group="far_ear",
    )

    hinge = at(-0.6, 1.4)
    # Barely parted, the jaws are no longer than the muzzle; the absurd
    # length comes only as the mouth opens.
    reach = smooth(min(1.0, gape / 0.7))
    up_len, low_len = 7.0 + 9.0 * reach, 6.0 + 7.5 * reach
    if gape > 0.08:
        up_tip, low_tip = (
            hinge + _rot((up_len - 0.5, 0), th),
            hinge + _rot((low_len - 0.5, 0), low),
        )
        f.polygon(
            [hinge, up_tip, low_tip],
            Material(["#12010a", "#1e0210"], rim=False, dither=0),
            group="maw",
            lines=False,
        )
        _jaw(f, hinge, low, low_len, gape, upper=False)

    f.ellipse(hc, (4.7, 4.1), CAT, rotation=th, group="head")
    f.ellipse(at(3.8, 1.3), (2.7, 2.1), CAT, rotation=th, group="head")
    # A ruff at the cheek, standing back off the jaw.
    _tuft(f, at(-2.4, 2.2), at(-4.8, 3.4), 0.9, CAT, "head")

    if gape > 0.08:
        _jaw(f, hinge, th, up_len, gape, upper=True)
        # The corner of the mouth: skin pulled taut from behind the hinge to
        # a third of the way down each jaw, hiding the back teeth.
        f.polygon(
            [
                hinge + _rot((-2.4, -1.4), th),
                hinge + _rot((5.4, -0.2), th),
                hinge + _rot((4.6, 0.4), low),
                hinge + _rot((-2.0, 1.8), low),
            ],
            CAT,
            normal=(-0.1, -0.2, 1),
            bulge=0.5,
            group="head",
        )

    near_tip = (
        (1 - p.ears) * _v(1.6, -8.8) + p.ears * _v(-6.0, -4.8) + flick * _v(-3.0, 2.2)
    )
    ear = [at(-1.8, -3.4), at(2.8, -2.6), at(*near_tip)]
    f.polygon(ear, CAT, normal=(-0.3, -0.4, 1), group="ear")
    mid_base = (ear[0] + ear[1]) / 2
    inner = [
        mid_base + (q - mid_base) * 0.55 + (ear[2] - mid_base) * 0.12 for q in ear[:2]
    ] + [mid_base + (ear[2] - mid_base) * 0.7]
    f.polygon(inner, INNER_EAR, group="ear", lines=False)

    if p.eye > 0.12:
        open_ = min(p.eye, 1.0)
        # Snapped to the pixel grid, so it does not shimmer as the head bobs.
        c = np.floor(at(1.2, -0.8)) + 0.5
        tip = c + _rot((1.5 * open_, -0.15), th)
        r = 0.6 + 0.45 * open_ + 0.15 * max(0.0, p.eye - 1.0)
        f.capsule(c, tip, r, EYE, group="eye", lines=False)
        if p.eye >= 1.0:
            f.capsule(c, tip, max(0.5, r - 0.55), EYE_HOT, group="eye", lines=False)
    if p.ears > 0.25:
        # The brow coming down over the eye as it means harm.
        k = min(1.0, (p.ears - 0.25) / 0.6)
        f.polygon(
            [at(0.0, -2.6), at(3.6, -1.6 + 0.9 * k), at(0.2, -1.4 + 0.6 * k)],
            CAT,
            group="head",
        )
    if p.smear > 0.5:
        # The bite comes faster than a frame: the teeth leave streaks back
        # along the way the head came.
        for (x, y), r, mat in (((4.0, 2.8), 0.45, BONE), ((4.6, 1.6), 0.4, BONE)):
            f.capsule(
                at(x, y) - _v(p.smear, 0.4),
                at(x, y),
                0.25,
                mat,
                end_radius=r,
                group="smear",
                lines=False,
                outline=False,
            )


def draw(p: Pose) -> Canvas:
    f = Canvas(
        size=space.size,
        style=Style(rim=RIM, rim_strength=RIM_STRENGTH, outline=OUTLINE),
    )
    lift = p.base - p.crouch
    centre = _v(p.mid, HIP_Y - lift)
    u = _rot((1.0, 0.0), -p.pitch)
    up = _v(u[1], -u[0])
    half = HALF + p.stretch / 2
    pelvis = centre - u * half + up * p.hips
    shoulder = centre + u * half
    spine = shoulder - pelvis

    def along(k, height):
        return pelvis + spine * k + up * height

    # --- the tail, behind everything ---------------------------------------
    root = pelvis - u * 6.4 + up * 4.4
    pts, a = [root], 0.0
    for ang in p.tail:
        a = ang - p.pitch
        pts.append(pts[-1] + TAIL_LINK * _v(-math.cos(a), -math.sin(a)))
    widths = [2.8 + p.tail_puff * 0.5] + [
        2.5 - 1.1 * k / TAIL_LINKS + p.tail_puff * (0.6 + 0.4 * k / TAIL_LINKS)
        for k in range(1, TAIL_LINKS + 1)
    ]
    f.draw(tube(pts, widths), SHADE, group="tail")
    tip_dir = pts[-1] - pts[-2]
    _tuft(
        f,
        pts[-1] - tip_dir * 0.2,
        pts[-1] + tip_dir * 0.55,
        1.1 + p.tail_puff * 0.4,
        SHADE,
        "tail",
    )

    # --- legs and their joints ---------------------------------------------
    joints = (
        pelvis + up * 0.4 + u * 1.2,
        shoulder + up * 0.2 + u * 1.0,
        pelvis,
        shoulder - up * 0.3,
    )
    paws = []
    for j, (dx, lift_px, flex) in enumerate(p.paws):
        paws.append((_v(joints[j][0] + REST_DX[j] + dx, PAW_Y - lift_px), flex))

    # The far pair a step darker than the body, so four legs in a stride
    # read as two pairs rather than one dark mass.
    _hind(f, joints[0], paws[0][0], paws[0][1], SHADE_DEEP, "far_hind", False, -0.25)
    _fore(f, joints[1], paws[1][0], paws[1][1], SHADE_DEEP, "far_fore", -0.25)

    # --- the body: one tube along the spine --------------------------------
    body = [
        (pelvis - u * 4.0 + up * 3.0, 4.6),
        (pelvis + u * 0.4 + up * 3.4, 6.2),
        (along(0.40, 4.6 + p.arch * 0.8), 4.8),
        (along(0.70, 2.6 + p.arch * 0.5), 6.3),
        (shoulder - u * 0.8 + up * 2.4, 6.0),
        (shoulder + u * 0.8 + up * 4.4, 4.2),
    ]
    f.draw(tube([q for q, _ in body], [r for _, r in body]), CAT, group="body")
    # A little fur hanging off the belly behind the ribs.
    for k in (0.48, 0.58):
        belly = along(k, 4.6 + p.arch * 0.6 - 4.4)
        _tuft(f, belly + up * 0.8, belly - up * 1.4 - u * 1.2, 0.9, CAT, "body")

    # --- the neck, then the near legs over the body -------------------------
    neck_base = shoulder + u * 2.0 + up * 3.4
    hc = neck_base + _rot((6.4, -5.6 - p.neck), -p.pitch * 0.4) + _v(*p.head)
    f.draw(
        tube([shoulder + u * 0.2 + up * 4.6, neck_base, hc], [4.0, 3.6, 3.2]),
        CAT,
        group="body",
    )
    ruff = neck_base + _v(1.6, 2.6)
    _tuft(f, ruff, ruff + _v(0.6, 2.6), 1.1, CAT, "body")

    _hind(f, joints[2], paws[2][0], paws[2][1], CAT, "near_hind", True)
    _fore(f, joints[3], paws[3][0], paws[3][1], CAT, "near_fore")

    # --- the head -----------------------------------------------------------
    _head(f, hc, p)
    return f


# --- motion -----------------------------------------------------------------


def _ease_out(x):
    x = min(1.0, max(0.0, x))
    return 1 - (1 - x) ** 3


def _spring(x, cycles=1.25, decay=4.0):
    """0 at x = 0, 1 at rest: overshooting and settling as a damped spring."""
    x = max(0.0, x)
    return 1 - math.exp(-decay * x) * math.cos(math.tau * cycles * x)


def _stride(u, duty, reach_f, reach_b, lift, hind):
    """One leg of the gallop, `u` the phase since its paw touched down:
    planted and swept back for `duty` of the stride, then folded up under
    the body and thrown forward for the next. Returns (dx, lift, flex)."""
    u %= 1.0
    if u < duty:
        k = u / duty
        dx = reach_f - (reach_f + reach_b) * k
        flex = 0.25 + 0.95 * k * k if hind else 0.05 + 0.35 * k
        return dx, 0.0, flex
    s = (u - duty) / (1 - duty)
    dx = -reach_b + (reach_f + reach_b) * smooth(min(1.0, s * 1.15))
    up = lift * math.sin(math.pi * min(1.0, s * 1.08)) ** 0.8
    if hind:
        flex = (1.2 - 0.95 * smooth(s)) - 1.1 * math.sin(math.pi * s)
    else:
        flex = 0.4 * (1 - s) - 1.4 * math.sin(math.pi * min(1.0, s * 1.2))
    return dx, up, flex


def _raw(clip: str, s: float) -> Pose:
    """The pose at frame `s` of a clip, `s` any real: the tail is worked out
    from these at moments before the frame, so it lags what the body does."""
    frames = CLIPS[clip][0]
    t = s / frames
    if clip == "idle":
        breath = ease_wave(t, 2)
        look = smooth(pulse(t, 0.78, 0.2) * 1.4)
        return Pose(
            crouch=breath * 0.35,
            arch=-breath * 0.3,
            neck=breath * 0.25,
            head=(look * 0.5 + 0.6 * wave(t, 1, 0.3), 0.5 * wave(t, 1)),
            head_rot=-0.06 * look + 0.05 * wave(t, 1, 0.15),
            eye=1.0 - pulse(t, 20 / 32, 2 / 32),
            ear_flick=pulse(t, 10 / 32, 2.4 / 32) ** 0.7,
            tail_root=-1.05 + 0.06 * wave(t, 1),
            tail_curl=0.33,
            tail_swish=0.22 * wave(t, 1, 0.1) + 0.45 * pulse(t, 0.4, 0.05),
        )
    if clip == "walk":
        # A rotary gallop: near hind, far hind, far fore, near fore, each
        # paw down for under a third of the stride. The spine gathers as the
        # hind feet land under the chest and opens as the fore feet reach.
        open_ = math.cos(math.tau * (t - 0.45))
        legs = ((0.08, True), (0.40, False), (0.0, True), (0.50, False))
        paws = tuple(
            _stride(
                t - down,
                0.3,
                8.5 if hind else 9.0,
                8.5 if hind else 7.0,
                4.0 if hind else 5.0,
                hind,
            )
            for down, hind in legs
        )
        return Pose(
            base=1.0 + 1.0 * math.cos(math.tau * (t - 0.9)),
            crouch=1.4,
            stretch=2.6 * open_,
            arch=-2.2 * open_,
            pitch=0.07 * math.sin(math.tau * (t - 0.2)),
            hips=0.6 * math.sin(math.tau * (t - 0.05)),
            neck=-1.6,
            head=(0.6, 0.5 * math.sin(math.tau * (t + 0.1))),
            head_rot=0.06,
            eye=1.3,
            ears=0.2,
            tail_root=0.05,
            tail_curl=0.06,
            tail_swish=0.28 * math.sin(math.tau * t),
            paws=paws,
        )
    if clip == "attack":
        strike = STRIKE_FRAMES["attack"]
        if s <= strike - 1:
            # Gathered back over the hind legs with the mouth thrown wide:
            # the game holds this over `windup_s`, and it is what the player
            # rolls through. The gape comes late, as the body stops moving.
            k = smooth(s / (strike - 1))
            return Pose(
                crouch=2.2 * k,
                stretch=-2.4 * k,
                arch=1.2 * k,
                pitch=0.05 * k,
                hips=-0.6 * k,
                neck=1.2 * k,
                head=(-1.5 * k, 0.8 * k),
                head_rot=0.12 * k,
                jaw=smooth(min(1.0, s / (strike - 1) * 1.3 - 0.15)),
                ears=k,
                eye=1.0 + k,
                tail_root=-1.05 + 0.5 * k,
                tail_curl=0.33 - 0.08 * k,
                tail_puff=0.8 * k,
                tail_swish=0.35 * math.sin(math.tau * s / 5) * k,
                paws=(
                    (-1.2 * k, 0, 0.3 + 0.3 * k),
                    (0, 0, 0.05),
                    (-1.2 * k, 0, 0.3 + 0.3 * k),
                    (0, 0, 0.05),
                ),
            )
        # The snap, then the follow-through: the head goes through where
        # the jaws shut, tugs, and the body springs back to stand.
        k = s - strike
        lunge = 7.0 * (1 - _spring(k / 9.0, 1.0, 3.2)) if k > 0 else 7.0
        tug = (
            0.12 * math.sin(math.pi * min(1.0, max(0.0, (k - 1) / 2.0)))
            if k > 0
            else 0.0
        )
        settle = 1 - _spring(k / 9.0, 0.8, 3.6)
        return Pose(
            crouch=-0.6 * settle,
            stretch=2.6 * settle,
            arch=-0.8 * settle,
            pitch=-0.05 * settle,
            head=(lunge, 1.2 * settle),
            head_rot=0.08 * settle + tug + (0.07 if k == 0 else 0.0),
            jaw=0.15 if k == 0 else 0.0,
            ears=max(0.0, 1.0 - k / 8.0),
            eye=1.0 + max(0.0, 1.0 - k / 9.0),
            smear=8.0 if k == 0 else 0.0,
            tail_root=-1.05 + 0.5 * settle,
            tail_curl=0.33 - 0.08 * settle,
            tail_swish=-0.4 * settle,
            tail_puff=0.8 * settle,
            paws=(
                (1.6 * settle, 0, 0.5 * settle),
                (2.4 * settle, 0, 0.05),
                (1.6 * settle, 0, 0.5 * settle),
                (2.4 * settle, 0, 0.05),
            ),
        )
    if clip == "pounce":
        # Flattened to the floor, the haunch up and treading, the tail tip
        # twitching; then the hind legs load and the head goes forward. The
        # last frame is the lowest it ever gets: that drop is the whole tell.
        k = smooth(min(1.0, s / 4.0))
        load = smooth(max(0.0, (s - 6.0) / 3.0))
        wiggle = (
            math.sin(math.tau * s / 3.0)
            * smooth(min(1.0, max(0.0, (s - 2.0) / 2.0)))
            * (1 - load)
        )
        return Pose(
            crouch=3.6 * k + 1.6 * load,
            stretch=-1.0 * k + 1.0 * load,
            pitch=-0.05 * k,
            hips=1.6 * k + 0.6 * wiggle - 1.4 * load,
            neck=-2.0 * k,
            head=(1.2 * k + 1.4 * load, 1.6 * k),
            head_rot=0.06 * k - 0.08 * load,
            jaw=0.35 * load,
            ears=0.5 * k + 0.5 * load,
            eye=1.0 + k,
            tail_root=-0.2 * k - 0.6 * load,
            tail_curl=0.15,
            tail_swish=0.35 * wiggle,
            paws=(
                (-1.4 * k, max(0.0, wiggle) * 1.2, 0.4 + 0.5 * load),
                (1.0 * k, 0, 0.1),
                (-1.4 * k, max(0.0, -wiggle) * 1.2, 0.4 + 0.5 * load),
                (1.0 * k, 0, 0.1),
            ),
        )
    if clip == "jump":
        # The push-off, then the air. The hind paws stay on the floor for the
        # first frames, legs driving straight out behind as the front tips
        # up and the forepaws leave first; then the whole animal is drawn
        # long, and as it nears the top it already reaches down into the
        # pose `fall` opens on, so the swap between them does not pop. It
        # holds its last frame in the air.
        k = _ease_out(s / (frames - 1))
        push = 1 - smooth(min(1.0, s / 4.0))
        off = smooth(min(1.0, max(0.0, (s - 1.5) / 2.5)))
        land = smooth(min(1.0, max(0.0, (s - 4.0) / 3.0)))
        base = 1.0 + 5.0 * k
        fall = _raw("fall", 0)
        flight = (
            (-6.5 + 2.0 * k, base + 1.0 + 1.5 * k, 1.3 - 0.4 * k),
            (6.0 + 1.0 * k, base + 2.0 + 1.5 * k, 0.5),
            (-7.5 + 2.0 * k, base + 0.6 + 1.5 * k, 1.35 - 0.4 * k),
            (7.0 + 1.0 * k, base + 2.4 + 1.5 * k, 0.6),
        )
        planted = ((-9.0, 0.0, 1.3), flight[1], (-9.5, 0.0, 1.35), flight[3])
        paws = tuple(
            tuple(
                g + (q - g) * land
                for g, q in zip(
                    tuple(a + (b - a) * off for a, b in zip(on, up)), target
                )
            )
            for on, up, target in zip(planted, flight, fall.paws)
        )
        return Pose(
            base=base,
            stretch=2.0 + 2.6 * k + (fall.stretch - 4.6) * land,
            arch=-1.6 - 0.6 * k + (fall.arch + 2.2) * land,
            pitch=0.25 * push + fall.pitch * (1 - push),
            neck=-0.4,
            head=(1.8 * k, 0.3 * land),
            head_rot=0.1,
            jaw=0.2 + 0.65 * k,
            ears=1.0,
            eye=2.0,
            tail_root=-0.1 + 0.3 * smooth(min(1.0, s / 2.5)),
            tail_curl=0.05 - 0.07 * land,
            # By the top of the leap the tail has caught up with the body.
            tail_drag=1.0 - land,
            tail_puff=0.4,
            paws=paws,
        )
    if clip == "fall":
        # Coming down: the front tipped toward the floor, the forelegs
        # reaching down for it, the hind legs drawn in, the tail held out
        # behind to balance and swaying.
        sway = math.sin(math.tau * t)
        base = 6.0
        return Pose(
            base=base,
            stretch=3.8,
            arch=-1.6,
            pitch=-0.06 + 0.015 * sway,
            neck=-0.4,
            head=(1.8, 0.3),
            head_rot=0.1,
            jaw=0.85 + 0.05 * sway,
            ears=1.0,
            eye=2.0,
            tail_root=0.2 + 0.05 * sway,
            tail_curl=-0.02,
            tail_swish=0.08 * math.sin(math.tau * (t + 0.2)),
            tail_puff=0.4,
            paws=(
                (-3.0, base + 2.2, 0.6),
                (6.0 + 0.4 * sway, base + 0.4, 0.2),
                (-3.8, base + 1.8, 0.65),
                (6.5 - 0.4 * sway, base + 0.0, 0.25),
            ),
        )
    if clip == "hurt":
        # Struck: squashed and thrown back, eyes screwed shut, mouth open on
        # a yowl and the tail puffed out; then it springs back to stand.
        k = s / (frames - 1)
        hit = 1 - _spring(k, 0.7, 3.5)
        return Pose(
            mid=MID - 2.6 * hit,
            crouch=2.4 * hit,
            stretch=-2.2 * hit,
            arch=1.8 * hit,
            pitch=0.08 * hit,
            neck=1.6 * hit,
            head=(-2.6 * hit, -1.2 * hit),
            head_rot=-0.3 * hit,
            jaw=0.45 * max(0.0, hit),
            eye=1.0 - 0.8 * max(0.0, hit),
            ears=min(1.0, 1.2 * abs(hit)),
            tail_root=-1.05 + 0.9 * max(0.0, hit),
            tail_puff=1.4 * max(0.0, 1 - k * 0.6),
            paws=(
                (-1.2 * hit, 0, 0.3),
                (2.0 * hit, 0, 0.05),
                (-1.2 * hit, 0, 0.3),
                (2.0 * hit, 0, 0.05),
            ),
        )
    # Dead: thrown back by the blow, the forelegs give, then the haunch, and
    # it drops onto the floor with its legs splayed out ahead and behind,
    # bounces once, and the tail comes down last.
    recoil = max(0.0, 1.0 - abs(s - 1.5) / 3.0)
    drop = smooth(min(1.0, max(0.0, (s - 2.0) / 8.0)))
    front = smooth(min(1.0, max(0.0, (s - 2.0) / 5.0)))
    bounce = (
        0.0
        if s < 10
        else 2.5 * math.exp(-0.5 * (s - 10)) * abs(math.sin(math.pi * (s - 10) / 3.0))
    )
    return Pose(
        mid=MID - 2.0 * recoil - 2.0 * drop,
        base=bounce,
        crouch=6.5 * drop - 1.0 * recoil,
        stretch=-1.6 * recoil + 3.2 * drop,
        arch=1.4 * recoil - 0.8 * drop,
        pitch=0.14 * recoil - 0.18 * (front - drop),
        neck=2.0 * recoil - 3.0 * drop,
        head=(-2.0 * recoil + 1.2 * drop, -1.0 * recoil + 3.0 * drop - 0.4 * bounce),
        head_rot=-0.35 * recoil + 0.05 * drop,
        jaw=0.5 * recoil * (1 - drop),
        eye=max(0.0, 1.3 - s / 9.0),
        ears=min(1.0, 2.0 * recoil + drop),
        tail_root=-1.05 + 0.5 * recoil + 0.95 * drop,
        tail_curl=0.33 - 0.23 * smooth(min(1.0, s / 2.5)),
        tail_puff=1.0 * recoil,
        paws=(
            (-10.0 * drop, 1.0 * drop, 0.3 + 1.0 * drop),
            (5.0 * front + 5.0 * drop, 1.0 * drop, 0.05 + 1.1 * drop),
            (-12.0 * drop, 1.5 * drop, 0.3 + 1.2 * drop),
            (5.0 * front + 6.0 * drop, 1.5 * drop, 0.05 + 1.3 * drop),
        ),
    )


# How many frames behind the one before it each link of the tail is.
TAIL_LAG = {clip: 0.032 * fps for clip, (_, fps, _) in CLIPS.items()}


def pose_at(clip: str, i: int) -> Pose:
    frames, _, loops = CLIPS[clip]
    p = _raw(clip, i)
    tail = []
    for k in range(TAIL_LINKS):
        s = i - (k + 1) * TAIL_LAG[clip]
        s = s % frames if loops else max(0.0, s)
        q = _raw(clip, s)
        # A body that has just risen leaves its tail hanging behind it.
        sag = (
            max(
                -0.45,
                min(0.45, ((p.base - p.crouch) - (q.base - q.crouch)) * 0.05 * (k + 1)),
            )
            * p.tail_drag
        )
        swish = q.tail_swish * (k + 1) / TAIL_LINKS
        tail.append(q.tail_root + q.tail_curl * k + swish - sag + (p.pitch - q.pitch))
    return replace(p, tail=tuple(tail))


FRAMES, FPS = CLIPS["idle"][0], CLIPS["idle"][1]


def frame(t: float) -> Canvas:
    return draw(pose_at("idle", round(t * FRAMES) % FRAMES))
