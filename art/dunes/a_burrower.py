"""A — The Burrower.

The Glass Dunes' common body: a digger nearly two H long and one H high at
the glass on its hump, built like a pangolin crossed with a mole. It swims through the sand and comes up under the player.

- the silhouette is LOW and LONG: an arched back of overlapping plates, a
  wedge of a head carried down at the sand, two spade hands planted in front
  and a tail laid out behind. Nothing else in the chapter lies along the
  floor; the Priest and the Lancer stand, the Scarabs are small;
- the head is a shovel. A keeled, pointed snout, the brow plate swept back
  over a small sunk eye: the face is a tool before it is a face;
- the hands are the second thing read. Short thick forearms ending in three
  long claws laid flat on the floor in front of it, the way a mole's are: a
  thing built to pull sand past itself;
- the glass grows in the seams between the back plates, swept backward as if
  the sand had combed it, brightest over the hump where the weight is. It is
  the one saturated thing on the body, with the eye.

Its idle is an animal waiting at the surface: the plates lift and settle on
the breath, the snout dips to the sand and sniffs, the near claws rake once
and set down, the tail tip turns, and the seams brighten on each breath in.
"""

from __future__ import annotations

import math
import random
from dataclasses import dataclass

import numpy as np

from art.motion import ease_wave, pulse, smooth, wave
from tinyworld import Canvas, Material, Style

from .palette import (
    BODY,
    BODY_DEEP,
    OUTLINE,
    RIM,
    RIM_STRENGTH,
    VOID,
    eye,
    glass,
)
from .space import space

TITLE = "The Burrower"
HEIGHT_H = 1.0
CELL = 144
FLOOR = CELL - 1

CLIPS = {
    "idle": (48, 24.0, True),
}

# The plates: the top of the body ramp, so the armour steps up from the hide
# under it. Still darker than the room's sand.
PLATE = Material(
    ["#160D07", "#28170C", "#3E2614", "#5A3A1E", "#7A532B"],
    line="#120A06",
    ambient=0.24,
    dither=0,
)
# Claws and the snout's keel: horn, a little paler and glossier than plate.
HORN = Material(
    ["#2A1A0E", "#54391F", "#8A6A3E", "#B8986A"],
    line="#120A06",
    ambient=0.32,
    dither=0,
    gloss=0.08,
)


@dataclass
class Pose:
    """Where the Burrower is, in the terms the drawing uses."""

    breath: float = 0.0  # the plates, -1 to 1
    belly: float = 0.0  # the same, a beat behind
    sniff: float = 0.0  # the snout down to the sand, 0 to 1
    twitch: float = 0.0  # the snout's quick flicks, -1 to 1
    rake: float = 0.0  # the near claws drawn back through the sand, 0 to 1
    lift: float = 0.0  # the near hand off the floor, in pixels
    shift: float = 0.0  # weight forward (+) or back (-), in pixels
    tail: float = 0.0  # the tail tip's turn, -1 to 1
    glow: float = 0.4  # the seams and the eye, 0 to 1


def pose_at(clip: str, i: int) -> Pose:
    n, _, loops = CLIPS[clip]
    t = i / n if loops else i / max(1, n - 1)
    # Idle. Two breaths a loop, the belly a beat behind the plates. The
    # weight rolls forward once, slower, onto the hands; at the front of
    # that roll the snout goes down and sniffs the sand (three flicks), and
    # as it comes back up the near hand lifts, rakes and sets down. The
    # tail tip answers once, late. The seams brighten on each breath in and
    # flare with the rake.
    sniff = smooth(pulse(t, 0.3, 0.2) * 1.6)
    rake_k = pulse(t, 0.7, 0.12)
    return Pose(
        breath=ease_wave(t, 2),
        belly=ease_wave(t, 2, -0.07),
        sniff=sniff,
        twitch=sniff * wave(t, 6),
        rake=smooth(rake_k * 1.3),
        lift=5.0 * smooth(pulse(t, 0.66, 0.09)),
        shift=2.4 * ease_wave(t, 1, 0.05),
        tail=ease_wave(t, 1, -0.2),
        glow=0.38
        + 0.18 * (0.5 + 0.5 * wave(t, 2, 0.0))
        + 0.38 * smooth(pulse(t, 0.7, 0.14)),
    )


# --- parts -------------------------------------------------------------------


def _rock(f, c, rx, ry, rot=0.0, seed=0, rough=0.14, sides=13, bulge=0.8):
    """A lump whose edge wanders on a fixed seed, so it keeps its breaks."""
    rng = random.Random(seed)
    cs, sn = math.cos(rot), math.sin(rot)
    pts = []
    for i in range(sides):
        a = math.tau * i / sides
        k = 1.0 - rough * rng.random()
        x, y = rx * k * math.cos(a), ry * k * math.sin(a)
        pts.append((c[0] + x * cs - y * sn, c[1] + x * sn + y * cs))
    return f.geometry.poly(pts, bulge=bulge)


def _facet(f, shape, mat, seed, group, n=2, lift=0.0):
    """Cut a mass into a few flat planes so it reads as plate, not balloon."""
    ys, xs = np.nonzero(shape.mask)
    if not len(xs):
        return
    cx, cy = (xs.min() + xs.max()) / 2.0, (ys.min() + ys.max()) / 2.0
    reach = float(max(xs.max() - xs.min(), ys.max() - ys.min())) + 2.0
    light = math.atan2(space.light[1], space.light[0])
    rng = random.Random(seed)
    for _ in range(n):
        a = rng.uniform(0, math.tau)
        dx, dy = math.cos(a), math.sin(a)
        px, py = -dy, dx
        off = rng.uniform(-0.45, 0.45) * reach
        half = rng.uniform(0.16, 0.34) * reach
        bx, by = cx + dx * off, cy + dy * off
        quad = [
            (bx + px * reach - dx * half, by + py * reach - dy * half),
            (bx - px * reach - dx * half, by - py * reach - dy * half),
            (bx - px * reach + dx * half, by - py * reach + dy * half),
            (bx + px * reach + dx * half, by + py * reach + dy * half),
        ]
        nz = rng.uniform(0.78, 0.94)
        tilt = math.sqrt(max(0.0, 1.0 - nz * nz))
        lean = light + rng.uniform(-1.3, 1.3)
        f.polygon(
            quad,
            mat,
            normal=(math.cos(lean) * tilt, math.sin(lean) * tilt, nz),
            group=group,
            clip=shape.mask,
            light_bias=lift,
        )


def _mass(f, c, rx, ry, mat, rot=0.0, seed=0, group="mass", cuts=2, lift=0.0):
    shape = _rock(f, c, rx, ry, rot=rot, seed=seed)
    f.draw(shape, mat, group=group)
    _facet(f, shape, mat, seed * 7 + 1, group, n=cuts, lift=lift)
    return shape


def _shard(f, base, angle, length, half, mat, group="glass"):
    """A glass spike as two facets off one ridge: one to the viewer, one
    away, so the emissive ramp shows its steps. Never outlined."""
    cx, cy = math.cos(angle), math.sin(angle)
    nx, ny = -cy, cx
    bx, by = base
    tip = (bx + cx * length, by + cy * length)
    sx, sy = bx + cx * length * 0.34, by + cy * length * 0.34
    root = half * 0.55
    f.polygon(
        [(bx + nx * root, by + ny * root), (sx + nx * half, sy + ny * half), tip, base],
        mat,
        normal=(-0.25, -0.3, 0.92),
        group=group,
        lines=False,
        outline=False,
    )
    f.polygon(
        [base, tip, (sx - nx * half, sy - ny * half), (bx - nx * root, by - ny * root)],
        mat,
        normal=(0.78, 0.26, 0.4),
        group=group,
        lines=False,
        outline=False,
    )


def _claws(f, wrist, rake, mat, group, spread=1.0):
    """Three long hooked claws fanned forward off a spade hand, their points
    down in the sand. `rake` curls them back and up."""
    wx, wy = wrist
    for k, (dy, length) in reversed(
        list(enumerate(((-3.0, 14.0), (0.0, 17.0), (3.0, 13.0))))
    ):
        root = (wx + 3, wy + dy * spread)
        a = -0.32 + 0.24 * k * spread - 0.55 * rake
        cx, cy = math.cos(a), math.sin(a)
        mid = (root[0] + cx * length * 0.55, root[1] + cy * length * 0.55)
        hook = 0.32 * length * (1.0 - 0.6 * rake)
        tip = (root[0] + cx * length * 0.95, root[1] + cy * length * 0.95 + hook)
        tip = (tip[0], min(tip[1], FLOOR - 0.5))
        f.ribbon([root, mid, tip], [4.0, 2.8, 1.0], mat, group=f"{group}{k}")


# --- the drawing ---------------------------------------------------------------


def draw(q: Pose) -> Canvas:
    f = Canvas(
        size=space.size,
        style=Style(rim=RIM, rim_strength=RIM_STRENGTH, outline=OUTLINE),
    )
    sh = q.shift
    br = q.breath
    seam = glass(q.glow)

    # The spine: an arch from the haunch to the neck, highest a little ahead
    # of the middle, which is where the shoulders and the digging are.
    x0, x1 = 34.0 + sh * 0.4, 96.0 + sh
    base_y = 118.0
    arch = 27.0 + 1.3 * br

    def spine(u):
        x = x0 + (x1 - x0) * u
        y = base_y - arch * math.sin(math.pi * (0.12 + 0.8 * u)) ** 0.8 + 5.0 * u
        return x, y

    def normal(u):
        (ax, ay), (bx, by) = spine(u - 0.01), spine(u + 0.01)
        d = math.hypot(bx - ax, by - ay)
        return (by - ay) / d, -(bx - ax) / d  # up and out of the back

    # --- the far limbs ---------------------------------------------------------
    far_shoulder = (86 + sh, 112)
    far_wrist = (98 + sh * 1.2, 136)
    f.capsule(far_shoulder, far_wrist, 6.0, BODY_DEEP, end_radius=4.4, group="far_arm")
    _mass(f, far_wrist, 6.0, 4.0, BODY_DEEP, seed=51, group="far_arm", cuts=1)
    _claws(f, (far_wrist[0] - 2, far_wrist[1] + 2), 0.0, BODY_DEEP, "far_arm", 0.8)
    f.capsule(
        (48 + sh * 0.4, 118), (52 + sh * 0.3, 136), 6.5, BODY_DEEP, end_radius=4.0
    )
    f.polygon(
        [(47, 135), (60, 136), (61, 141), (46, 141)],
        BODY_DEEP,
        normal=(-0.1, -0.6, 0.8),
        group="far_leg",
    )

    # --- the tail --------------------------------------------------------------
    # Laid out behind along the sand, lifting a little at the end; the tip
    # turns once a loop.
    tw = q.tail
    tail_pts = [
        (40 + sh * 0.4, 120),
        (28 + sh * 0.3, 127),
        (17 + sh * 0.2, 131),
        (8, 130 - 1.0 * tw),
        (2.5, 125 - 3.0 * tw),
    ]
    f.ribbon(tail_pts, [17, 12, 8, 5, 2.5], BODY, group="tail")
    # Rings across it: plates, smaller as it goes.
    for (x, y), r, seed in zip(tail_pts[1:4], (6.0, 4.4, 3.0), (61, 62, 63)):
        _mass(f, (x, y - r * 0.35), r, r * 0.8, PLATE, seed=seed, group=f"tail{seed}")

    # --- the body --------------------------------------------------------------
    # The hide under the plates, and the belly slung under it.
    mid = spine(0.5)
    f.ellipse(
        (mid[0] + 1, mid[1] + 15 + 0.5 * q.belly),
        (33, 15 + 0.6 * q.belly),
        BODY,
        rotation=0.06,
        group="trunk",
    )
    _mass(
        f,
        (mid[0] + 4, 126 + 0.5 * q.belly),
        26,
        8 + 0.5 * q.belly,
        BODY_DEEP,
        rot=0.05,
        seed=3,
        group="belly",
        cuts=1,
    )

    # --- the near hind leg -----------------------------------------------------
    hip = (44 + sh * 0.4, 117)
    knee = (55 + sh * 0.3, 128)
    foot = (50 + sh * 0.2, 138)
    f.capsule(hip, knee, 8.0, BODY, end_radius=6.0, group="leg")
    f.capsule(knee, foot, 5.5, BODY, end_radius=4.0, group="leg")
    f.polygon(
        [
            (foot[0] - 4, foot[1] - 2),
            (foot[0] + 11, foot[1]),
            (foot[0] + 12, 142),
            (foot[0] - 4, 142),
        ],
        BODY,
        normal=(-0.1, -0.6, 0.8),
        bulge=0.4,
        group="leg",
    )
    for k in range(3):
        f.polygon(
            [
                (foot[0] + 9 + k * 0.5, 138 + k * 1.3),
                (foot[0] + 15, 140.5 + k * 0.6),
                (foot[0] + 9, 141 + k * 0.4),
            ],
            HORN,
            group="toes",
        )

    # A lower row down the flank, smaller and a step darker, so the armour
    # carries down the side instead of stopping at a ridge.
    for k, (u, r) in enumerate(zip((0.14, 0.3, 0.46, 0.62, 0.78), (7, 8.5, 9, 8.5, 7))):
        (x, y), (nx, ny) = spine(u), normal(u)
        (ax, ay), (bx, by) = spine(u - 0.05), spine(u + 0.05)
        _mass(
            f,
            (x - nx * 9.0 - 3, y - ny * 9.0 + 0.4 * q.belly),
            r,
            r * 0.55,
            PLATE,
            rot=math.atan2(by - ay, bx - ax) * 0.6,
            seed=70 + k,
            group=f"flank{k}",
            cuts=1,
            lift=-0.06,
        )

    # --- the plates ------------------------------------------------------------
    # Overlapping like a pangolin's, drawn from the tail forward so each one
    # lies over the one behind it; each is its own group, so the seams are
    # lined and the back reads as armour even at play size. The plates rise
    # and part on the breath.
    us = [0.02, 0.16, 0.3, 0.44, 0.58, 0.72, 0.86]
    sizes = [8.0, 10.5, 12.0, 12.5, 12.0, 11.0, 9.0]
    seams = []
    for k, (u, r) in enumerate(zip(us, sizes)):
        (x, y), (nx, ny) = spine(u), normal(u)
        lift = 2.2 + 0.7 * br * (0.5 + 0.5 * math.sin(math.pi * u))
        c = (x + nx * lift, y + ny * lift)
        (ax, ay), (bx, by) = spine(u - 0.05), spine(u + 0.05)
        rot = math.atan2(by - ay, bx - ax)
        _mass(
            f,
            c,
            r,
            r * 0.6,
            PLATE,
            rot=rot,
            seed=10 + k,
            group=f"plate{k}",
            cuts=2,
            lift=0.06,
        )
        seams.append((c, rot, r))

    # --- the glass ---------------------------------------------------------------
    # Grown in the seams between plates and swept back, as if combed by the
    # sand: tallest over the hump, fewer toward the ends. Knocked off its
    # line on a fixed seed so it reads as grown, not fixed on.
    rng = random.Random(7)
    for k, (length, half) in zip(
        (1, 2, 3, 4, 5), ((5.0, 2.2), (8.0, 3.0), (11.0, 3.6), (9.0, 3.2), (5.5, 2.4))
    ):
        (cx, cy), rot, r = seams[k]
        back = (cx - math.cos(rot) * r * 0.55, cy - math.sin(rot) * r * 0.55 - r * 0.5)
        a = rot - math.pi * 0.5 - 0.75 + rng.uniform(-0.2, 0.2) + 0.04 * br
        _shard(f, back, a, length * rng.uniform(0.85, 1.15), half, seam)
    # Two chips low on the flank, between the plate rows.
    for x, y, a, length, half in (
        (spine(0.4)[0] - 2, spine(0.4)[1] + 13, -2.3, 3.5, 1.6),
        (spine(0.62)[0] + 1, spine(0.62)[1] + 12, -2.1, 3.0, 1.4),
    ):
        _shard(f, (x, y), a, length, half, glass(q.glow * 0.6))

    # --- the head -----------------------------------------------------------------
    # A shovel carried low: the neck comes forward and down off the last
    # plate, the skull is a wedge with a keel of horn along the top, and the
    # snout ends in a hard point a little above the sand. Sniffing, the
    # whole head dips and the point flicks.
    dip = 8.0 * q.sniff
    hx, hy = 106 + sh * 1.1 + 1.5 * q.sniff, 113 + dip * 0.7 - 0.6 * br
    tip = (129 + sh * 1.1 + 2.0 * q.sniff, 121 + dip + 0.9 * q.twitch)
    f.capsule(spine(0.9), (hx - 6, hy), 10.0, BODY, end_radius=8.0, group="neck")
    # the skull
    skull = [
        (hx - 9, hy - 7),
        (hx + 2, hy - 8.5),
        (tip[0] - 4, tip[1] - 4.5),
        tip,
        (tip[0] - 5, tip[1] + 2.5),
        (hx + 2, hy + 8),
        (hx - 9, hy + 6),
    ]
    f.polygon(skull, BODY, normal=(-0.1, -0.35, 0.93), bulge=0.7, group="head")
    # the lower jaw, a step darker, with the mouth cut between
    f.polygon(
        [
            (hx - 4, hy + 3),
            (tip[0] - 7, tip[1] + 0.5),
            (tip[0] - 8, tip[1] + 3),
            (hx + 1, hy + 8.5),
            (hx - 6, hy + 7),
        ],
        BODY_DEEP,
        normal=(0.1, 0.5, 0.86),
        group="jaw",
    )
    f.polygon(
        [
            (hx - 2, hy + 2.6),
            (tip[0] - 6, tip[1] - 0.2),
            (tip[0] - 7, tip[1] + 1.0),
            (hx - 2, hy + 4),
        ],
        VOID,
        group="mouth",
    )
    # the keel: a blade of horn from brow to snout, the digging edge
    f.polygon(
        [
            (hx - 3, hy - 8.5),
            (tip[0] - 2, tip[1] - 2.2),
            tip,
            (tip[0] - 4, tip[1] - 4),
            (hx - 1, hy - 5),
        ],
        HORN,
        normal=(-0.3, -0.6, 0.75),
        group="keel",
    )
    # the brow plate, swept back over the eye like the first plate of the back
    a = math.atan2(tip[1] - hy, tip[0] - hx)
    _mass(
        f,
        (hx - 3, hy - 4.5),
        8.5,
        5.0,
        PLATE,
        rot=a - 0.1,
        seed=31,
        group="brow",
        cuts=2,
        lift=0.08,
    )
    # the eye: small, sunk under the brow's back edge
    ex, ey = hx + 2.5, hy - 0.5
    f.ellipse((ex, ey), (2.6, 1.8), VOID, rotation=a, group="socket")
    f.ellipse((ex + 0.6, ey), (1.4, 0.9), eye(q.glow), rotation=a, group="eye")

    # --- the near arm --------------------------------------------------------------
    # Short and thick, out of the front of the chest, ending in a spade hand
    # with three long claws flat on the sand. Lifting, it comes up and back;
    # raking, the claws curl and drag.
    shoulder = (90 + sh, 116)
    wrist = (106 + sh * 1.3 - 3.0 * q.rake, 135 - q.lift)
    elbow = (95 + sh * 1.1 - 1.5 * q.rake, 128 - q.lift * 0.4)
    _mass(f, shoulder, 9.5, 8.0, PLATE, rot=0.9, seed=41, group="arm", cuts=2)
    f.capsule(shoulder, elbow, 7.5, BODY, end_radius=6.0, group="arm")
    f.capsule(elbow, wrist, 6.0, BODY, end_radius=5.0, group="arm")
    _mass(
        f,
        (wrist[0] + 1, wrist[1] + 1),
        7.0,
        4.6,
        BODY,
        rot=0.1,
        seed=42,
        group="arm",
        cuts=1,
    )
    _claws(f, (wrist[0], wrist[1] + 2), q.rake, HORN, "claws")
    return f
