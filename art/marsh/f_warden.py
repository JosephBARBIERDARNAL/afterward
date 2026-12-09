"""F — The Hooded Warden.

The pack gives it one idea and it is a good one: a cowl with no face in it, a
pale paper charm hung where the face should be, and a jade slab at its side.
Measured off the sheet in the units the game draws it at, the whole thing is
0.96 H tall and 0.48 H wide — a slit of black with two marks on it. The body
is a hole; the charm and the shield are the only things that are not.

- the charm is a PALE card with jade pinstripes, not a jade frame with a
  white centre. White is two thirds of it, and it is the one pure pale thing
  in the chapter. Its bars are uneven — one inset from the left edge, one
  riding on the right — because the card is seen a little from the left, and
  its two dashes sit in the right half. Symmetry would turn it into a letter;
- a dark knot under the card, so it reads as hung in the hollow rather than
  painted on a face;
- the shield is a flat slab, not a kite: straight sides, the bottom corner
  chamfered away where the hem passes in front, and a gap of background
  between it and the robe. That gap is a silhouette feature;
- no arms. The pack draws none — the body is one unbroken dark fall from the
  crown to the floor, and a rim-lit sleeve down the chest is what turns a
  wraith into a knight. The robe's folds are the same cloth drawn darker,
  never a second material;
- the hem reaches the ground: it used to hang off the floor and the game put
  it down on its feet.

The charm holds still at rest. Stepping through the pack's idle, nothing on
it changes value frame to frame — the only motion is the body's sway. The
jade rising is the attack's tell and it lives in `cast`, where the game
spends a 0.8 s wind-up before the pillar comes up out of the floor.
"""

from __future__ import annotations

from dataclasses import dataclass

from art.motion import ease_wave, smooth
from tinyworld import Canvas, Style

from .palette import (
    CHALK,
    JADE,
    JADE_FLAT,
    JADE_HOT,
    OUTLINE,
    RIM,
    RIM_STRENGTH,
    SHADE,
    SHADE_DEEP,
    SHADE_DEEP_THIN,
    VOID,
)
from .space import space

TITLE = "The Hooded Warden"
HEIGHT_H = 0.96
CELL = 128
MID = 50.0
FLOOR = 127.0

# Every clip: its frames, the pace it is played at, and whether it loops.
CLIPS = {
    "idle": (48, 24.0, True),
    "walk": (32, 24.0, True),
    "attack": (24, 24.0, False),
    "hurt": (6, 24.0, False),
    "dead": (24, 24.0, False),
}
# The frame the cast goes out on, and the wind-up the game spreads the
# frames before it over (`windup_s` in enemies/enemy_types.yaml).
STRIKE_FRAMES = {"attack": 14}
WINDUP_S = {"attack": 0.8}

# What the preview plays.
FRAMES = CLIPS["idle"][0]
FPS = CLIPS["idle"][1]

CROWN = 62.0
CHARM_TOP = 75.0
CHARM_BOTTOM = 91.0
SHIELD_TOP = 93.0
SHOULDER = 88.0
FOLDS = 3


@dataclass
class Pose:
    """Where the warden is in a clip."""

    sink: float = 0.0  # the body's breath, in pixels
    swing: float = 0.0  # how far the hem and the shield trail
    stride: float = 0.0  # the walk's lean, -1 to 1
    cast: float = 0.0  # the charm drawn up for a cast, 0 to 1
    burn: float = 0.0  # how hard the charm's jade is lit, 0 to 1
    recoil: float = 0.0  # a blow landing, 0 to 1
    fall: float = 0.0  # going down, 0 to 1


def pose_at(clip: str, i: int) -> Pose:
    n = CLIPS[clip][0]
    t = i / n if CLIPS[clip][2] else (i / max(1, n - 1))
    if clip == "idle":
        return Pose(sink=1.0 * ease_wave(t, 1), swing=1.4 * ease_wave(t, 1, -0.22))
    if clip == "walk":
        # Two steps a loop. The hem answers the lean a beat late, which is
        # the whole of what says this thing walks rather than drifts.
        return Pose(
            sink=0.8 * ease_wave(t, 2),
            swing=2.6 * ease_wave(t, 2, -0.25),
            stride=ease_wave(t, 2, -0.1),
        )
    if clip == "attack":
        strike = STRIKE_FRAMES["attack"] / (n - 1)
        rise = smooth(min(1.0, t / strike))
        after = smooth(max(0.0, (t - strike) / (1 - strike)))
        return Pose(
            sink=-2.0 * rise + 3.0 * after,
            swing=-2.0 * rise + 3.0 * after,
            cast=rise * (1 - after * 0.6),
            burn=rise * (1 - after * 0.8),
        )
    if clip == "hurt":
        return Pose(recoil=1.0 - t, sink=2.0 * (1.0 - t), swing=-2.5 * (1.0 - t))
    # Going down: it folds at the hem and the charm goes out first.
    return Pose(fall=smooth(t), swing=3.0 * smooth(t), burn=max(0.0, 0.3 - t))


def draw(q: Pose) -> Canvas:
    f = Canvas(
        size=space.size,
        style=Style(rim=RIM, rim_strength=RIM_STRENGTH, outline=OUTLINE),
    )

    sink = round(q.sink) + round(14.0 * q.fall)
    swing = q.swing + 2.0 * q.stride
    lean = 2.0 * q.stride - 3.0 * q.recoil

    def p(x, y):
        return (x + lean * 0.4, y + sink)

    # --- the staff ----------------------------------------------------------
    f.capsule(
        p(MID + 15, 78),
        p(MID + 16, 89),
        0.7,
        SHADE_DEEP_THIN,
        end_radius=0.6,
        group="staff",
        lines=False,
        outline=False,
    )

    # --- the robe -----------------------------------------------------------
    # One fall of cloth, its hem on the floor. The swing is in the silhouette
    # rather than in separate ribbons, so the bottom edge stays whole.
    hem_y = FLOOR - 10.0 * q.fall
    hem = [
        (MID - 10 + swing * 0.4 - 6 * q.fall, hem_y),
        (MID - 4 + swing * 0.8, hem_y),
        (MID + 3 + swing, hem_y),
        (MID + 10 + swing * 0.6 + 6 * q.fall, hem_y),
    ]
    robe = space.geometry.poly(
        [
            p(MID - 8, SHOULDER),
            p(MID + 8, SHOULDER),
            p(MID + 10, 104),
            *[(x, y) for x, y in reversed(hem)],
            p(MID - 10, 104),
        ],
        normal=(0.22, 0.12, 1),
        bulge=0.18,
    )
    f.draw(robe, SHADE, group="robe")
    for i in range(FOLDS):
        u = (i / (FOLDS - 1)) * 2 - 1
        top = p(MID + u * 7.0, 100.0)
        tip = (MID + u * 10.0 + swing * (0.5 + 0.4 * u), hem_y)
        f.ribbon(
            [top, ((top[0] + tip[0]) / 2, (top[1] + tip[1]) / 2), tip],
            [2.0, 2.4, 2.6],
            SHADE,
            group="robe",
            clip=robe.mask,
            lines=False,
            light_bias=-0.2,
        )
    f.polygon(
        [p(MID + 2, 112), p(MID + 9, 112), (MID + 7, hem_y), (MID + 1, hem_y)],
        SHADE_DEEP,
        group="robe",
        clip=robe.mask,
        lines=False,
    )

    # --- the cowl -----------------------------------------------------------
    # It tips forward as the thing casts, and keeps going as it goes down.
    tip_fwd = 2.0 * q.cast + 6.0 * q.fall
    cx, cy = MID + 1 + tip_fwd, CROWN + sink + 2.0 * q.fall
    cowl = space.geometry.poly(
        [
            (cx - 9, cy + 30),
            (cx - 8, cy + 10),
            (cx - 5, cy + 3),
            (cx - 1, cy),
            (cx + 4, cy + 1),
            (cx + 8, cy + 7),
            (cx + 9, cy + 15),
            (cx + 7, cy + 30),
        ],
        normal=(0.2, 0.12, 1),
        bulge=0.18,
    )
    f.draw(cowl, SHADE, group="cowl")
    f.ellipse(
        (cx + 1, cy + 18), (5.6, 8.4), VOID, group="cowl", clip=cowl.mask, lines=False
    )

    # --- the charm ----------------------------------------------------------
    # Flat, pale and unlit: a card, not a plate. It rides up out of the
    # hollow as the cast gathers.
    px = cx
    py = (CHARM_TOP + CHARM_BOTTOM) / 2 + sink - 4.0 * q.cast + 2.0 * q.fall
    half = (CHARM_BOTTOM - CHARM_TOP) / 2
    plate = space.geometry.poly(
        [
            (px - 4, py - half),
            (px + 5, py - half),
            (px + 5, py + half),
            (px - 4, py + half),
        ]
    )
    f.draw(plate, CHALK, group="charm")
    bar = JADE_HOT if q.burn > 0.55 else JADE
    for x0, width in ((px - 2.0, 1.5), (px + 3.5, 1.5)):
        f.polygon(
            [
                (x0, py - half),
                (x0 + width, py - half),
                (x0 + width, py + half),
                (x0, py + half),
            ],
            bar,
            group="charm_bar",
            clip=plate.mask,
        )
    for dy in (-4.0, -1.0):
        f.polygon(
            [
                (px + 1, py + dy),
                (px + 2.6, py + dy),
                (px + 2.6, py + dy + 0.9),
                (px + 1, py + dy + 0.9),
            ],
            bar,
            group="charm_mark",
            clip=plate.mask,
        )
    for x0, x1 in ((px - 4, px - 2), (px + 3, px + 5)):
        f.polygon(
            [(x0, py + 1), (x1, py + 1), (x1, py + 2), (x0, py + 2)],
            VOID,
            group="charm_seam",
            clip=plate.mask,
            lines=False,
        )
    f.polygon(
        [
            (px - 3, py + half + 2),
            (px, py + half + 2),
            (px, py + half + 3),
            (px - 3, py + half + 3),
        ],
        SHADE_DEEP,
        group="knot",
    )

    # --- the shield ---------------------------------------------------------
    # A flat slab at the side, hanging, with daylight between it and the
    # robe. It swings out as the body turns into a cast.
    sx = MID + 12 + swing * 0.7 + 3.0 * q.cast
    sy = SHIELD_TOP + sink + 6.0 * q.fall
    bottom = FLOOR - 1 - 12.0 * q.fall
    f.polygon(
        [
            (sx, sy),
            (sx + 12, sy),
            (sx + 12, bottom),
            (sx + 5, bottom),
            (sx, bottom - 10),
        ],
        JADE_FLAT,
        group="shield",
        lines=False,
        outline=False,
    )
    return f


def frame(t: float) -> Canvas:
    """What the preview plays: the idle, by phase."""
    return draw(pose_at("idle", int(t * FRAMES) % FRAMES))


_HEAD = (round(MID + 1), round(CHARM_TOP), 16)
HEAD_PX = _HEAD
