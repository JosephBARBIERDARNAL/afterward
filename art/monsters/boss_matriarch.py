"""The Ash Matriarch: a concept for the boss of chapter 2, the dead city.

The cattos are her litter. She is what one of them grows into if it is let
live long enough in a burnt-out city: a great cat-hound the size of a
house, starved down to its frame, crouched at the end of a street with its
head held low and level at the hero. Everything that reads on the small
monsters reads on her, scaled up, so she is plainly their mother:

- the SILHOUETTE is a hyena's: shoulders heaped high under a mane, the back
  falling away to a low haunch, the head carried below the withers on a
  thick neck and aimed forward. Crouched and coiled, the forelegs bent with
  the elbows thrown back, the hind legs folded under her on their toes:
  every line of her says she is about to go. 3.4 H to the top of the mane,
  nearly 6 H from tail root to nose, so the hero reaches her knee;
- the MANE is the city's smoke, not fur: a crest of shadow tendrils from the
  nape to the middle of the back, tapering to points and swept back, each
  one swaying a beat after the one before it. It is the mad ghost's stuff,
  the abomination's crown, worn as a hackle;
- the FACE is the abomination's scatter of red eyes set in the cat's skull:
  two great slanted eyes under a heavy brow and four small ones trailing
  back along the cheek, each blinking on its own clock. The cat's absurd
  jaw is hers too: long fangs hang over the lip even with the mouth shut,
  and in the idle she peels her lips back once in a low snarl;
- the WEAK POINT is her heart. Her left flank is torn open, and through the
  bars of her ribs the city's last fire shows: an ember heart, the pack's
  red at its hottest, that beats twice a loop (lub-dub) and lights a web of
  cracks spreading across her hide from the wound. Embers rise off it, the
  same embers that drift through the chapter's rooms. It is the only large
  lit thing on her, so it is where the eye goes, and it sits at the hero's
  sword height between her fore and hind legs: the fight is about getting
  under her;
- the rest is gaunt: bone knobs of the spine standing up along the loin,
  a waist tucked up behind the ribs, a long whip of a tail with a crest of
  smoke at its tip, claws (the palette's bone) curled into the floor.

Her idle is a predator holding still on purpose. She breathes slowly and
deeply, the ribs spreading around the heart and the shoulders lifting; the
heart beats and the cracks flare with it; the mane ripples back from the
nape; the tail swings low and its tip curls and flicks; the eyes blink out
of step, so the cluster never goes dark at once; an ear twitches back; the
near forepaw's claws flex out into the floor and draw in; and once a loop
she lifts her lip and shows the gums, her head dipping a little lower.
"""

from __future__ import annotations

import math
from dataclasses import dataclass
from pathlib import Path

import numpy as np

from art.motion import ease_wave, pulse, smooth, wave
from tinyworld import Canvas, Material, Shape, Style

from .palette import (
    BLOOD,
    BONE,
    EYE,
    EYE_DIM,
    EYE_HOT,
    OUTLINE,
    RIM,
    RIM_STRENGTH,
    VOID,
    use_cell,
)
from .space import space

TITLE = "The Ash Matriarch"
HEIGHT_H = 3.4
CELL = 480
FLOOR = CELL - 0.5
HS = 1.42  # the head's drawing scale

CLIPS = {"idle": (48, 16.0, True)}

# Her hide: the cat's ramp, the top step lifted a little further so a body
# this large still has a modelled shoulder against the chapter's tiles.
HIDE = Material(
    ["#06050e", "#0d0b1c", "#15122a", "#1f1a38", "#2e2852"],
    line="#040308",
    ambient=0.12,
)
FAR = Material(
    ["#040309", "#08071a", "#0e0c20", "#15122a"], line="#030207", ambient=0.10
)
# The mane: smoke, a step under the hide so the shoulder reads in front of
# it, and unrimmed at its thin tips so it never becomes a fringe of wire.
SMOKE = Material(
    ["#05040c", "#0a0818", "#110e22", "#1a1630"],
    line="#040308",
    ambient=0.12,
)
# Old bone, dulled: the spine's knobs and the ribs' far ends. The palette's
# BONE is kept for claws and teeth, where the eye should land.
OLD_BONE = Material(["#1b1832", "#2a2546", "#3d3858", "#565070"], line="#0c0a18")
INNER_EAR = Material(["#0b0610", "#2a0c22"], rim=False, ambient=0.4, dither=0)
MAW = Material(["#12010a", "#26020e"], rim=False, dither=0)
# The heart: the pack's red, at three heats, emissive.
HEART_DEEP = Material(["#8c0a2c", "#c41040"], emissive=True, rim=False, dither=0)
EMBER = Material(["#ffb0a0"], emissive=True, rim=False, dither=0)


@dataclass
class Pose:
    t: float = 0.0  # the loop's time, 0 to 1
    breath: float = 0.0  # -1 out, 1 in: ribs spread, shoulders lift
    crouch: float = 0.0  # the whole body sunk onto its legs, px
    head: tuple = (0.0, 0.0)  # the head off its rest, px
    head_rot: float = 0.0  # the head tipped, nose down (+), radians
    snarl: float = 0.0  # 0 shut, 1 lips peeled and jaw dropped
    beat: float = 0.0  # the heart's swell, 0 to 1
    blinks: tuple = (1.0,) * 6  # each eye's openness
    ear: float = 0.0  # the near ear flicked back
    claws: float = 0.0  # the near forepaw's claws out
    tail_swing: float = 0.0  # the tail's root swing
    tail_wave: float = 0.0  # phase of the wave down the tail, turns
    mane_phase: float = 0.0  # phase of the ripple back along the mane, turns


# --- geometry ---------------------------------------------------------------


def _v(x, y):
    return np.array([x, y], dtype=np.float64)


def P(x, h):
    """A point `h` px above the floor."""
    return _v(x + 22, FLOOR - h)


def _rot(v, a):
    c, s = math.cos(a), math.sin(a)
    return _v(v[0] * c - v[1] * s, v[0] * s + v[1] * c)


def tube(points, radii) -> Shape:
    """One smooth limb through `points`, `radii[i]` thick at each: each pixel
    is lit by the stretch it is nearest to, relative to that stretch's own
    thickness, so the joins carry no seam. Worked out only over the box the
    tube can reach, as the cell is large."""
    xx, yy = space.geometry.xx, space.geometry.yy
    h, w = xx.shape
    pts = np.array(points, dtype=np.float64)
    pad = max(radii) + 2
    x0 = max(0, math.floor(pts[:, 0].min() - pad))
    x1 = min(w, math.ceil(pts[:, 0].max() + pad))
    y0 = max(0, math.floor(pts[:, 1].min() - pad))
    y1 = min(h, math.ceil(pts[:, 1].max() + pad))
    mask = np.zeros((h, w), dtype=bool)
    normals = np.zeros((3, h, w))
    if x1 <= x0 or y1 <= y0:
        return Shape(mask, normals)
    sx, sy = xx[y0:y1, x0:x1], yy[y0:y1, x0:x1]
    best = np.full(sx.shape, np.inf)
    nx = np.zeros(sx.shape)
    ny = np.zeros(sx.shape)
    for i in range(min(len(pts), len(radii)) - 1):
        a, b = pts[i], pts[i + 1]
        ra, rb = radii[i], radii[i + 1]
        dx, dy = b[0] - a[0], b[1] - a[1]
        ll = dx * dx + dy * dy
        t = (
            np.zeros_like(sx)
            if ll < 1e-9
            else np.clip(((sx - a[0]) * dx + (sy - a[1]) * dy) / ll, 0, 1)
        )
        r = ra + (rb - ra) * t
        ox, oy = sx - (a[0] + t * dx), sy - (a[1] + t * dy)
        q = np.sqrt(ox * ox + oy * oy) / r
        closer = q < best
        best = np.where(closer, q, best)
        nx = np.where(closer, ox / r, nx)
        ny = np.where(closer, oy / r, ny)
    nz = np.sqrt(np.clip(1 - nx * nx - ny * ny, 0, 1))
    mask[y0:y1, x0:x1] = best <= 1
    normals[:, y0:y1, x0:x1] = np.stack([nx, ny, nz])
    return Shape(mask, normals)


def _reach(a, c, l1, l2, bend):
    """The middle joint of a two-bone limb from `a` to `c`, bent to the side
    `bend` names (+1 or -1)."""
    d = c - a
    dist = float(np.hypot(*d)) or 1e-6
    dist = min(max(dist, abs(l1 - l2) + 1e-3), l1 + l2 - 1e-3)
    cos_a = (l1 * l1 + dist * dist - l2 * l2) / (2 * l1 * dist)
    ang = math.acos(max(-1.0, min(1.0, cos_a)))
    base = math.atan2(d[1], d[0])
    return a + l1 * _v(math.cos(base + bend * ang), math.sin(base + bend * ang))


def chain(root, angle, n, link, curl, swing, phase, lag):
    """A chain of `n` links from `root`, each turned `curl` further than the
    last, with a wave of `swing` radians that grows toward the tip and runs
    out along it (`lag` turns per link), so the tip follows through."""
    pts, a = [root], angle
    for k in range(n):
        f = (k + 1) / n
        a += curl + swing * f * math.sin(math.tau * (phase - k * lag)) / n * 2.2
        pts.append(pts[-1] + link * _v(math.cos(a), math.sin(a)))
    return pts


def _sliver(f, root, tip, wide, mat, group, **kw):
    d = tip - root
    n = _v(-d[1], d[0]) / (np.hypot(*d) or 1.0) * wide
    f.polygon([root + n, tip, root - n], mat, normal=(-0.2, -0.5, 1), group=group, **kw)


# --- the drawing ------------------------------------------------------------


def _hind(f, hip, paw, mat, group, bias=0.0):
    """Folded under her on its toes: the knee forward, the hock low behind,
    the long foot laid along the floor ready to drive."""
    hock = paw + _v(-40.0, -13.0)
    knee = _reach(hip, hock, 66.0, 60.0, -1)
    f.draw(
        tube([hip, knee, hock, paw + _v(-2, -6)], [26.0, 15.0, 9.0, 9.5]),
        mat,
        group=group,
        light_bias=bias,
    )
    f.ellipse(paw + _v(4.0, -4.0), (14.0, 7.0), mat, group=group, light_bias=bias)
    # Ragged fur off the back of the thigh and the hock.
    back = hip + (knee - hip) * 0.45
    for k, (dx, dy) in enumerate(((-26, 4), (-22, 14), (-16, 22))):
        root = back + _v(-12 + k * 3, -10 + k * 9)
        _sliver(f, root, root + _v(dx * 0.6, dy * 0.6), 5.5, mat, group)
    _sliver(f, hock + _v(-2, -2), hock + _v(-16, 4), 4.0, mat, group)
    return knee, hock


def _fore(f, joint, paw, mat, group, bias=0.0):
    """A thick column bent at the elbow, the elbow thrown back: the crouch
    of something about to spring."""
    wrist = paw + _v(-6.0, -20.0)
    elbow = _reach(joint, wrist, 66.0, 70.0, 1)
    f.draw(
        tube([joint, elbow, wrist, paw + _v(0, -6)], [23.0, 15.0, 11.0, 11.5]),
        mat,
        group=group,
        light_bias=bias,
    )
    f.ellipse(paw + _v(6.0, -5.0), (16.0, 7.5), mat, group=group, light_bias=bias)
    for k in range(3):
        root = elbow + _v(-6 + k * 4, -4 + k * 9)
        _sliver(f, root, root + _v(-18 + k * 3, 12 - k * 2), 5.0, mat, group)
    return elbow


def _claws(f, paw, out, count=3):
    """Hooked claws curled over the front of a paw and into the floor."""
    for k in range(count):
        base = paw + _v(12.0 + k * 6.5, -6.5 + k * 0.6)
        length = 6.0 + 6.0 * out
        tip = base + _v(length * 0.65, length * 0.75 - out * 1.5)
        mid = base + _v(length * 0.55, -0.5)
        f.polygon(
            [base + _v(-2.2, -1.2), mid, tip, base + _v(1.8, 2.4)],
            BONE,
            normal=(-0.3, -0.5, 1),
            group="claws",
            light_bias=-0.1,
        )


def _mane(f, p, roots, mat, group, curl=-0.13):
    for k, (root, ang, length, width) in enumerate(roots):
        pts = chain(
            root,
            ang,
            6,
            length / 6,
            curl,
            0.45,
            p.mane_phase + k * 0.09,
            0.11,
        )
        f.draw(
            tube(pts, [width * (1 - j / 6.5) + 0.6 for j in range(7)]),
            mat,
            group=group,
        )


def _head(f, hc, p):
    th = p.head_rot - p.snarl * 0.05
    low = p.head_rot + p.snarl * 0.30

    def at(x, y, a=th):
        return hc + _rot((x * HS, y * HS), a)

    def rs(v, a):
        return _rot((v[0] * HS, v[1] * HS), a)

    # The far ear, behind everything.
    f.polygon(
        [at(-16, -12), at(-4, -18), at(-46, -42)],
        FAR,
        normal=(-0.3, -0.4, 1),
        group="far_ear",
    )
    # The lower jaw, and the mouth behind the lips when she snarls.
    hinge = at(-8, 10)
    jaw_tip = hinge + rs((52.0, 7.0), low)
    if p.snarl > 0.05:
        f.polygon(
            [hinge + rs((4, -4), th), at(54, 12), jaw_tip + rs((0, -3), low)],
            MAW,
            group="maw",
            lines=False,
        )
        f.capsule(
            hinge + rs((10, 3), low),
            hinge + rs((40, 6), low),
            3.0 * HS,
            BLOOD,
            end_radius=2.0,
            group="tongue",
            lines=False,
        )
    f.draw(
        tube(
            [hinge + rs((-4, 2), low), hinge + rs((26, 8), low), jaw_tip],
            [12.0 * HS, 8.0 * HS, 5.0 * HS],
        ),
        HIDE,
        group="jaw",
    )
    # Lower fangs, standing up off the jaw.
    for x, ln in ((44.0, 6.0 + 4 * p.snarl), (30.0, 4.0 + 2 * p.snarl)):
        root = hinge + rs((x, 3.0), low)
        _sliver(f, root, root + rs((1.0, -ln), low), 1.8 * HS, BONE, "teeth")

    # The skull and the long muzzle.
    f.ellipse(hc, (27.0 * HS, 22.0 * HS), HIDE, rotation=th, group="head")
    f.ellipse(at(30, 6), (26.0 * HS, 12.5 * HS), HIDE, rotation=th + 0.05, group="head")
    f.ellipse(at(54, 4), (5.0 * HS, 3.5 * HS), VOID, rotation=th, group="nose")
    # Cheek ruff, standing back off the jaw.
    for dy, ln in ((4.0, 20.0), (12.0, 16.0), (-4.0, 14.0)):
        _sliver(f, at(-18, dy), at(-18 - ln, dy + 8), 5.0 * HS, HIDE, "head")

    # The upper lip and its gums, peeled up as she snarls.
    lift = p.snarl
    if lift > 0.05:
        f.polygon(
            [at(14, 12), at(52, 9), at(52, 12 - 3.5 * lift), at(16, 15 - 4 * lift)],
            BLOOD,
            group="gum",
            lines=False,
        )
    # Upper fangs: two long ones overhang the lip even when shut, the rest
    # come in as the lip lifts.
    teeth = [(46.0, 14.0, 2.6, 0.0), (22.0, 12.0, 2.4, 0.0)]
    teeth += [(38.0, 6.0, 1.8, 0.35), (30.0, 6.0, 1.7, 0.35), (15.0, 5.0, 1.6, 0.6)]
    for x, ln, wide, shown in teeth:
        if lift < shown:
            continue
        root = at(x, 13.5 - 3.0 * lift)
        _sliver(
            f, root, root + rs((1.5, ln + 2.0 * lift), th), wide * HS, BONE, "teeth"
        )

    # The near ear, swept back, notched by an old fight.
    flick = p.ear
    tip = _v(-50, -48) + flick * _v(-10, 12)
    ear = [at(-14, -14), at(4, -20), at(*(tip + _v(30, 18))), at(*tip), at(-22, -6)]
    f.polygon(ear, HIDE, normal=(-0.3, -0.4, 1), group="ear")
    f.polygon(
        [at(-10, -14), at(0, -17), at(*(tip * 0.7 + _v(6, 0)))],
        INNER_EAR,
        group="ear",
        lines=False,
    )
    # The eyes: two great ones under the brow, four small ones trailing
    # back along the cheek, each with its own blink.
    eyes = [
        ((14.0, -6.0), 9.0, 2.6),
        ((-1.0, -9.0), 7.0, 2.2),
        ((-12.0, -2.0), 4.0, 1.5),
        ((2.0, 0.0), 3.6, 1.4),
        ((-16.0, -11.0), 3.4, 1.3),
        ((-6.0, 6.0), 3.0, 1.2),
    ]
    for ((x, y), length, r), open_ in zip(eyes, p.blinks):
        if open_ < 0.15:
            continue
        c = np.floor(at(x, y)) + 0.5
        # Slanted down toward the nose: a glare.
        d = rs((length * 0.5, length * 0.18), th)
        rr = HS * r * (0.45 + 0.55 * open_)
        f.capsule(c - d, c + d, rr, EYE, group="eye", lines=False)
        if length > 6 and open_ > 0.8:
            f.capsule(
                c - d * 0.5, c + d * 0.5, max(0.8, rr - 1.2), EYE_HOT, group="eye"
            )
    # The brow, a heavy ridge pressed down over the great eyes.
    f.polygon(
        [at(-8, -17), at(26, -12), at(25, -8.5), at(4, -12.5), at(-6, -12)],
        HIDE,
        normal=(0, -0.6, 1),
        group="brow",
    )


def draw(p: Pose) -> Canvas:
    use_cell(CELL)
    f = Canvas(
        size=space.size,
        style=Style(rim=RIM, rim_strength=RIM_STRENGTH, outline=OUTLINE),
    )
    b, cr = p.breath, p.crouch

    # The spine, rump to nape: a stalking crouch, the back dipping between a
    # heavy haunch and shoulder blades heaped high, the head below them.
    rump = P(70, 112 - cr)
    pelvis = P(108, 120 - cr)
    loin = P(168, 112 - cr + 0.5 * b)
    ribs = P(226, 116 - cr + 1.2 * b)
    withers = P(282, 146 - cr + 2.0 * b)
    nape = P(322, 124 - cr + 1.6 * b)
    hc = P(364, 88 - cr + 1.0 * b) + _v(*p.head)

    # --- behind everything: the tail, the far legs and the mane ------------
    tail = chain(
        rump + _v(-4, 0),
        math.pi - 0.75 + p.tail_swing,
        12,
        11.0,
        0.15,
        0.6,
        p.tail_wave,
        0.06,
    )
    f.draw(tube(tail, [14.0 - 0.85 * k for k in range(13)]), HIDE, group="tail")
    tip_dir = math.atan2(*(tail[-1] - tail[-2])[::-1])
    _mane(
        f,
        p,
        [
            (tail[-2], tip_dir + 0.5, 20.0, 4.5),
            (tail[-2], tip_dir - 0.1, 26.0, 5.0),
            (tail[-3], tip_dir + 0.9, 18.0, 4.0),
        ],
        HIDE,
        "tail_tip",
        curl=-0.1,
    )

    _hind(f, pelvis + _v(-18, 2), P(124, 2), FAR, "far_hind", -0.2)
    _fore(f, withers + _v(-26, 30), P(306, 2), FAR, "far_fore", -0.2)

    # The mane, a crest of hackles from the poll down to the loin, longest
    # over the shoulders, every one swept back.
    crest = []
    count = 17
    for k in range(count):
        s = k / (count - 1)
        root = nape * (1 - s) + loin * s + _v(4 * (1 - s), -30 + 8 * s)
        root = root + _v(0, -16 * math.sin(math.pi * min(1.0, s * 1.6)))
        ang = -math.pi / 2 - 0.3 - 0.55 * s + 0.12 * ((k * 5) % 3 - 1)
        length = (76.0 - 70 * (s - 0.3) ** 2 - 26 * s) * (0.8 + 0.12 * ((k * 7) % 4))
        crest.append((root, ang, length + 3 * b, 10.5 - 4 * s))
    _mane(f, p, crest[::-1], SMOKE, "mane")

    # --- the body: one tube along the spine, belly tucked behind the ribs ---
    body = [
        (rump, 28.0),
        (pelvis + _v(0, -2), 36.0),
        (loin + _v(0, -2), 28.0 + 0.6 * b),
        (ribs + _v(0, 4), 44.0 + 2.0 * b),
        (withers + _v(0, 8), 42.0 + 1.0 * b),
        (nape + _v(8, 8), 32.0),
    ]
    f.draw(tube([q for q, _ in body], [r for _, r in body]), HIDE, group="body")
    # Fur hanging ragged off the belly and the chest.
    for k in range(7):
        s = k / 6
        under = loin * (1 - s) + withers * s + _v(0, 24 + 14 * math.sin(math.pi * s))
        sway = 1.5 * wave(p.t, 1, k * 0.13)
        _sliver(f, under, under + _v(-7 + sway, 12 + 3 * (k % 2)), 5.0, HIDE, "body")

    # Neck, under the head.
    f.draw(
        tube([withers + _v(10, 0), nape + _v(18, 14), hc + _v(-10, 2)], [38, 30, 24]),
        HIDE,
        group="body",
    )
    # Hackles over the near side of the neck and shoulder.
    _mane(
        f,
        p,
        [
            (withers + _v(-34, -22), -math.pi / 2 - 1.05, 40.0, 8.0),
            (withers + _v(-16, -28), -math.pi / 2 - 0.95, 50.0, 9.0),
            (withers + _v(2, -28), -math.pi / 2 - 0.85, 46.0, 9.0),
            (nape + _v(-4, -20), -math.pi / 2 - 0.8, 42.0, 8.5),
            (nape + _v(14, -12), -math.pi / 2 - 0.7, 32.0, 7.5),
        ],
        HIDE,
        "near_mane",
    )

    # --- the weak point: the ember heart in the torn flank ------------------
    wc = ribs + _v(6, 18 + 0.6 * b)
    f.ellipse(wc + _v(-2, 0), (27.0 + b, 21.0 + b), VOID, rotation=-0.25, group="wound")
    f.ellipse(wc, (22.0 + b, 16.0 + b), BLOOD, rotation=-0.25, group="wound")
    heart = 1.0 + 0.22 * p.beat
    f.ellipse(wc + _v(2, 1), (14.5 * heart, 11.5 * heart), HEART_DEEP, group="heart")
    f.ellipse(wc + _v(3, 0), (10.0 * heart, 7.5 * heart), EYE, group="heart")
    f.ellipse(
        wc + _v(5, -1),
        (4.0 + 4.0 * p.beat, 2.8 + 2.4 * p.beat),
        EMBER if p.beat > 0.55 else EYE_HOT,
        group="heart",
        lines=False,
        outline=False,
    )
    # The cracks it lights, reaching out across her side.
    hot = EYE if p.beat > 0.4 else EYE_DIM
    for ang, length, bend in (
        (-2.5, 30, 0.4),
        (-1.4, 26, -0.5),
        (-0.4, 36, 0.3),
        (0.5, 22, -0.4),
        (2.6, 30, -0.3),
        (3.4, 20, 0.5),
    ):
        a = wc + _v(math.cos(ang) * 24, math.sin(ang) * 18)
        m = a + length * 0.5 * _v(math.cos(ang + bend), math.sin(ang + bend))
        e = m + length * 0.5 * _v(math.cos(ang - bend), math.sin(ang - bend))
        for u, w in ((a, m), (m, e)):
            f.capsule(u, w, 0.9, hot, end_radius=0.6, group="crack", lines=False)
    # The ribs: bone bars arched over the heart, spreading as she breathes.
    for k in range(5):
        x = -26 + k * 12.5 + b * (k - 2) * 0.8
        top = wc + _v(x - 4, -24)
        mid = wc + _v(x + 2, 0)
        bot = wc + _v(x - 3, 20 - abs(k - 2) * 2.5)
        f.draw(
            tube([top, mid, bot], [3.4, 3.0, 2.4]),
            OLD_BONE if k in (0, 4) else BONE,
            group="ribs",
            light_bias=-0.15,
        )

    # --- the near legs over the body ---------------------------------------
    _hind(f, pelvis + _v(4, 2), P(148, 0), HIDE, "body")
    paw = P(336, 0)
    _fore(f, withers + _v(-8, 24), paw, HIDE, "body")
    _claws(f, paw, p.claws)
    _claws(f, P(148, 0) + _v(-2, 0), 0.2, count=2)

    # --- the head -----------------------------------------------------------
    _head(f, hc, p)

    # --- embers rising off the heart ----------------------------------------
    for k in range(7):
        age = (p.t * 2 + k / 7 * 1.37) % 1.0
        x = wc[0] + 8 + (k * 7.3) % 18 - 9 + 6 * math.sin(math.tau * (age + k * 0.3))
        y = wc[1] - 6 - 70 * age
        r = 1.3 * (1 - age) + 0.5
        if age < 0.85:
            f.ellipse(
                _v(x, y),
                (r, r),
                EMBER if age < 0.3 else EYE,
                group="ember",
                lines=False,
                outline=False,
            )
    return f


# --- motion -----------------------------------------------------------------


def pose_at(clip: str, i: int) -> Pose:
    if clip != "idle":
        raise KeyError(clip)
    frames = CLIPS["idle"][0]
    t = i / frames
    breath = ease_wave(t, 1, -0.25)
    # Lub-dub, twice a loop.
    beat = 0.0
    for at in (0.0, 0.5):
        beat = max(beat, pulse(t, at, 0.06), 0.7 * pulse(t, at + 0.11, 0.05))
    snarl = smooth(pulse(t, 0.72, 0.16) * 1.6)
    blinks = tuple(
        1.0 - smooth(pulse(t, at, 0.045) * 1.5)
        for at in (0.30, 0.34, 0.58, 0.12, 0.86, 0.66)
    )
    return Pose(
        t=t,
        breath=breath,
        crouch=1.5 * breath + 2.0 * snarl,
        head=(1.5 * wave(t, 1, 0.1) - 2.0 * snarl, -1.2 * breath + 3.0 * snarl),
        head_rot=0.03 * wave(t, 1, 0.2) + 0.06 * snarl,
        snarl=snarl,
        beat=beat,
        blinks=blinks,
        ear=smooth(pulse(t, 0.42, 0.05) * 1.4),
        claws=smooth(pulse(t, 0.55, 0.18) * 1.3),
        tail_swing=0.10 * wave(t, 1, 0.05),
        tail_wave=t,
        mane_phase=t * 2,
    )


# --- preview ----------------------------------------------------------------


def preview(scale: int = 3) -> Path:
    """`target/ch2-boss-concepts/boss_matriarch.gif` (the idle, `scale` x,
    on the chapter's dusk, with bloom) and `_still.png` (its first frame
    with the hero's idle standing beside it, same grid)."""
    from PIL import Image

    from art.hero.render import bloom_over, save_gif
    from art.pixels import as_pixels

    root = Path(__file__).resolve().parents[2]
    out = root / "target" / "ch2-boss-concepts"
    out.mkdir(parents=True, exist_ok=True)
    bg = np.array([24, 22, 46], dtype=np.float64)
    frames = [
        as_pixels(draw(pose_at("idle", i)).render()) for i in range(CLIPS["idle"][0])
    ]
    seen = np.zeros((CELL, CELL), dtype=bool)
    for img, _ in frames:
        seen |= img[..., 3] > 0
    ys, xs = np.nonzero(seen)
    y0, x0 = max(0, ys.min() - 8), max(0, xs.min() - 8)
    x1 = min(CELL, xs.max() + 9)

    def over(img, em, k):
        h, w = img.shape[:2]
        pic = bloom_over(img, em, np.broadcast_to(bg, (h * k, w * k, 3)), k)
        pic[-2 * k :] = (pic[-2 * k :] * 0.45).astype(np.uint8)
        return pic

    pad = ((0, 2), (0, 0))
    cut = [
        (np.pad(i[y0:, x0:x1], pad + ((0, 0),)), np.pad(e[y0:, x0:x1], pad))
        for i, e in frames
    ]
    gif = out / "boss_matriarch.gif"
    save_gif(gif, [over(i, e, scale) for i, e in cut], CLIPS["idle"][1])

    hero = np.asarray(
        Image.open(root / "src/assets/player/sheets/idle.png").convert("RGBA")
    )[:, :128]
    hero = hero[:, 4:84]
    img, em = frames[0]
    img, em = img[y0:, x0:x1], em[y0:, x0:x1]
    hh = img.shape[0]
    hero = np.pad(hero, ((hh - 128, 0), (0, 0), (0, 0)))
    both = np.concatenate([hero, img], axis=1)
    bem = np.concatenate([np.zeros(hero.shape[:2], dtype=bool), em], axis=1)
    both = np.pad(both, pad + ((0, 0),))
    bem = np.pad(bem, pad)
    Image.fromarray(over(both, bem, scale)).save(out / "boss_matriarch_still.png")
    drawn = (ys.max() + 1 - ys.min()) / 68.0
    wide = (xs.max() + 1 - xs.min()) / 68.0
    print(f"{gif}  ({TITLE}: drawn {drawn:.2f} H tall, {wide:.2f} H long)")
    return gif
