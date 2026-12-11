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
"""

from __future__ import annotations

import math
from dataclasses import dataclass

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
CELL = 192
FLOOR = CELL - 1

CLIPS = {
    "idle": (48, 24.0, True),
}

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


def pose_at(clip: str, i: int) -> Pose:
    n, _, loops = CLIPS[clip]
    t = i / n if loops else i / max(1, n - 1)
    # idle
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
            (toe[0] + 9, FLOOR + 0.5),
            (toe[0] - 4, FLOOR + 0.5),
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

    # The skeleton, facing right, the hips over the feet.
    x = 64.0
    hip = (x, 141.0)
    chest = (x + 6, 122.0 + rise)
    neck = (x + 16, 111.0 + rise)
    hx, hy = x + 23, 101.0 + rise

    # --- the lance's line ---------------------------------------------------
    # Couched: the near fist at the hip clamps it under the forearm, the far
    # hand guides it out in front of the chest. It pivots in the near fist,
    # so the breath lifts the fist a pixel and the blade answers with three.
    grip = (x + 8, 139.0 + lift)
    tilt = 0.03 - 0.02 * q.carry
    ca, sa = math.cos(tilt), math.sin(tilt)
    nx, ny = -sa, ca

    def along(s, off=0.0):
        return (grip[0] + ca * s + nx * off, grip[1] + sa * s + ny * off)

    # --- the headcloth, streaming back off the skull ----------------------------
    # Linen knotted behind the ears and thrown back by the hot wind: the
    # only thing above the shaft that moves.
    for k, (ln, wd, ph) in enumerate(((19.0, 6.0, 0.0), (14.0, 4.6, 0.22))):
        _wave(
            f,
            (hx - 5, hy + 2 + 3 * k),
            ln + 5.0 * gust,
            math.pi - 0.12 + 0.18 * k - 0.08 * gust,
            (wd, 2.4),
            w + ph,
            1.2 + 0.8 * gust,
            CLOTH_DEEP if k else CLOTH,
            f"headcloth{k}",
        )

    # --- the far arm, reaching forward to guide the shaft -----------------------
    # The upper arm is hidden by the chest; the forearm comes out in front of
    # it and the hand closes on the shaft ahead of the body.
    far_shoulder = (x + 4, 118.0 + rise)
    far_elbow = (x + 25, 130.0 + 0.5 * (rise + lift))
    far_hand = along(30.0)
    f.capsule(far_shoulder, far_elbow, 4.6, BODY_DEEP, end_radius=3.8, group="far_arm")
    f.capsule(far_elbow, far_hand, 3.8, BODY_DEEP, end_radius=3.2, group="far_arm")

    # --- the legs -----------------------------------------------------------------
    # The far one a step deeper and a pace back.
    _leg(
        f,
        (x - 4, 141.0),
        (x + 2, 155.0),
        (x - 14, 165.0),
        (x - 9, FLOOR - 3),
        BODY_DEEP,
        "far_leg",
        0.95,
    )
    _leg(
        f,
        (x + 6, 141.0),
        (x + 17, 154.0),
        (x + 5, 165.0),
        (x + 12, FLOOR - 3),
        BODY,
        "near_leg",
        1.0,
    )

    # --- the body --------------------------------------------------------------
    # A barrel of bronze over narrow hips: the weight is all above the belt.
    f.capsule(hip, chest, 7.0, BODY, end_radius=13.0, group="trunk")
    f.ellipse((x + 9, 121.0 + rise), (13.5, 11.0 + 0.4 * q.breath), BODY, group="trunk")

    # The linen at the belt: a short wrap, and one long flap off the back of
    # it that the wind lifts.
    f.polygon(
        [
            (x - 9, 137),
            (x + 11, 136),
            (x + 14, 148),
            (x + 4, 150),
            (x - 6, 149),
            (x - 12, 146 - 2.0 * gust),
        ],
        CLOTH,
        normal=(0.15, -0.3, 0.9),
        bulge=0.6,
        group="kilt",
    )
    f.capsule((x - 9, 138), (x + 11, 137), 1.4, BODY_DEEP, group="belt")
    _wave(
        f,
        (x - 9, 140.0),
        11.0,
        math.pi * 0.62 + 0.15 * gust,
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
        [(hx - 7, hy - 4), (hx - 9, hy - 16), (hx - 1, hy - 6)],
        BODY_DEEP,
        normal=(-0.2, -0.3, 0.9),
        group="far_ear",
    )
    flick = 3.0 * q.ear
    f.polygon(
        [(hx - 4, hy - 4), (hx - 4 - flick, hy - 17 + flick * 0.5), (hx + 3, hy - 6)],
        BODY,
        normal=(0.2, -0.4, 0.9),
        group="ear",
    )
    f.polygon(
        [
            (hx - 3, hy - 7),
            (hx - 3.5 - flick, hy - 13 + flick * 0.5),
            (hx + 0.6, hy - 7),
        ],
        VOID,
        group="ear",
        lines=False,
    )
    f.ellipse((hx, hy), (7.5, 6.5), BODY, group="head")
    # The muzzle: long and narrow, tipped slightly down.
    f.polygon(
        [(hx + 2, hy - 4), (hx + 17, hy + 1), (hx + 17, hy + 4), (hx + 2, hy + 5)],
        BODY,
        normal=(0.25, -0.5, 0.8),
        group="head",
    )
    f.polygon(
        [(hx + 4, hy + 5), (hx + 15, hy + 4), (hx + 3, hy + 8)],
        BODY_DEEP,
        normal=(0.0, 0.4, 0.9),
        group="jaw",
    )
    # A band of black across the eye, and the eye burning in it.
    f.polygon(
        [(hx - 2, hy - 2), (hx + 7, hy - 1), (hx + 6, hy + 2), (hx - 2, hy + 1)],
        VOID,
        group="head",
        lines=False,
    )
    f.ellipse((hx + 3.5, hy + 0.2), (1.6, 1.0), eye(q.glow), group="eye")

    # The collar: a broad bronze gorget with the one inlay of glass at its
    # front, beating with the blade.
    f.ellipse((x + 12, 113.0 + rise), (10.0, 5.0), BODY, rotation=0.35, group="collar")
    f.ellipse((x + 19, 116.0 + rise), (1.6, 1.6), glass(q.glow * 0.8), group="inlay")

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
    near_shoulder = (x + 12, 119.0 + rise)
    near_elbow = (x - 1, 131.0 + 0.5 * (rise + lift))
    f.ellipse(near_shoulder, (8.0, 6.5), BODY, rotation=0.3, group="pauldron")
    f.capsule(near_shoulder, near_elbow, 5.0, BODY, end_radius=4.0, group="near_arm")
    f.capsule(near_elbow, grip, 4.0, BODY, end_radius=3.6, group="near_arm")
    f.ellipse(grip, (3.8, 3.6), BODY, group="fist")
    return f
