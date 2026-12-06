"""D — The Jade Swordsman.

The pack gives this one three marks — a dark column, a white crest, an
oversized jade slab — and they are the right three. But a column with a
crest on it is a signpost, not a character, and a column 0.21 H across has
no room on it for anything else. So the marks are kept at the value and the
mass the pack sets, the body under them is widened until it can carry
something, and what it carries is armour.

What it is: a duelist of rank that the marsh got to. It still wears the
harness and it still stands on ceremony.

The chapter is drawn in two greys, and here they do a job: **plate is the
light one, cloth is the dark one.** Helmet, shoulder, sash and bracer stand
a clear step above the coat and the trousers, so at a glance you read a
figure in armour rather than a shape with lines on it — and at play size,
where the lines go, the two values survive.

- a helmet: a dome, a brim over the brow, a flare of neck plates behind, and
  a cord trailing off the back. The white crest mounts on its front, where a
  standard goes. The crest was always a helmet crest; the pack just never
  drew the helmet under it;
- a half-mask over the jaw with one pale line along its edge, the two white
  eye-points above it. One lit line on a dark face is enough to say a face
  is there;
- a shoulder plate of three lamellae on the sword arm and nothing on the
  other, because armour worn asymmetrically reads as worn rather than as a
  costume, and a bracer on the forearm that points the eye at the hand;
- an open coat with the darker inner layer down its front, tied with a sash
  whose tail hangs loose and swings a beat behind the breath;
- an empty scabbard angled back off the far hip. Empty because the blade is
  out: the one piece of storytelling here that costs four pixels;
- the slab untouched — one flat field of `#4ECCA3`, square tip, no fuller,
  no edge, no ring, hung at thigh height off a straight arm.

Jade is in exactly one place and it is the blade. White is in three: crest,
eyes, mask-line. Nothing else on it is saturated at all.
"""

from __future__ import annotations

import math
from dataclasses import dataclass

from palette import (
    HARDWARE,
    CHALK,
    JADE_FLAT,
    OUTLINE,
    RIM,
    RIM_STRENGTH,
    SHADE,
    SHADE_DEEP,
    SHADE_DEEP_THIN,
    SHADE_THIN,
    VOID,
)
from rig import Frame, capsule, ease_wave, ellipse, poly, pulse, ribbon, smooth

TITLE = "The Jade Swordsman"
HEIGHT_H = 1.12
CELL = 200
MID = 100.0
FLOOR = 160.0

# Every clip: its frames, the pace it is played at, and whether it loops. It
# stands with the blade sheathed until it notices anyone (`unarmed_idle`),
# draws on seeing them (`draw`), and fights out of `idle` from then on.
CLIPS = {
    "unarmed_idle": (48, 24.0, True),
    "draw": (18, 24.0, False),
    "idle": (48, 24.0, True),
    "walk": (32, 24.0, True),
    "attack": (14, 24.0, False),
    "thrust": (16, 24.0, False),
    "sweep": (16, 24.0, False),
    "heavy": (16, 24.0, False),
    "roll": (12, 24.0, False),
    "hurt": (6, 24.0, False),
    "dead": (24, 24.0, False),
}
# The frame each blow lands on. `enemy_types.yaml` must give these same
# numbers, and spreads the frames before each over that attack's `windup_s`.
STRIKE_FRAMES = {"attack": 6, "thrust": 7, "sweep": 8, "heavy": 8}

FRAMES = CLIPS["idle"][0]
FPS = CLIPS["idle"][1]

GROUND = 160.0
FEET = 160.0
HEM = 141.0
WAIST = 127.0
SHOULDER = 109.0
HEAD_Y = 99.0
BLADE_LEN = 66.0
BLADE_HALF = 7.5


@dataclass
class Pose:
    """Where the swordsman is in a clip."""

    sink: float = 0.0  # the breath, in pixels
    lean: float = 0.0  # the body's weight forward, in pixels
    crouch: float = 0.0  # how far it drops onto its legs, in pixels
    stride: float = 0.0  # the walk's lean, -1 to 1
    swing: float = 0.0  # how far the sash tail trails
    angle: float = 0.0  # where the blade points, radians, 0 is level
    reach: float = 0.0  # how far the fist is thrown forward, in pixels
    drawn: float = 1.0  # 0 sheathed, 1 out
    turn: float = 0.0  # the head's slow look
    blink: float = 0.0
    recoil: float = 0.0  # a blow landing, 0 to 1
    tuck: float = 0.0  # the roll, 0 to 1
    fall: float = 0.0  # going down, 0 to 1


def slab(base, angle, length, half):
    """The four corners of a blade `length` long and `2 * half` thick,
    thrown from `base` along `angle`. Zero points right, up is negative."""
    ca, sa = math.cos(angle), math.sin(angle)
    nx, ny = -sa, ca
    tip = (base[0] + ca * length, base[1] + sa * length)
    return [
        (base[0] + nx * half, base[1] + ny * half),
        (tip[0] + nx * half, tip[1] + ny * half),
        (tip[0] - nx * half, tip[1] - ny * half),
        (base[0] - nx * half, base[1] - ny * half),
    ]


def _swing(t, strike, back, through, settle):
    """A blow, in three beats: wound back to `back` over most of the
    wind-up, driven from there to `through` so that it ARRIVES on the strike
    frame, and let down to `settle` after. The contact pose has to be the
    frame the game hits on, or the blow lands while the blade is still
    going up."""
    wind = strike * 0.65
    if t <= wind:
        return back * smooth(t / max(wind, 1e-6))
    if t <= strike:
        return back + (through - back) * smooth((t - wind) / max(strike - wind, 1e-6))
    return through + (settle - through) * smooth((t - strike) / max(1 - strike, 1e-6))


def pose_at(clip: str, i: int) -> Pose:
    n, _, loops = CLIPS[clip]
    t = i / n if loops else i / max(1, n - 1)
    if clip in ("idle", "unarmed_idle"):
        return Pose(
            sink=1.2 * ease_wave(t, 1),
            swing=1.6 * ease_wave(t, 1, -0.2),
            turn=smooth(pulse(t, 0.62, 0.22)),
            blink=pulse(t, 0.3, 0.025),
            drawn=0.0 if clip == "unarmed_idle" else 1.0,
        )
    if clip == "walk":
        return Pose(
            sink=1.0 * ease_wave(t, 2),
            swing=2.8 * ease_wave(t, 2, -0.25),
            stride=ease_wave(t, 2, -0.1),
            lean=1.5,
        )
    if clip == "draw":
        # The hand goes to the hip, the slab comes out along the scabbard's
        # line, and swings up level.
        out = smooth(min(1.0, t / 0.55))
        level = smooth(max(0.0, (t - 0.45) / 0.55))
        return Pose(
            drawn=out,
            angle=-2.5 * (1 - level) + 0.0 * level,
            reach=-6.0 * (1 - out),
            lean=2.0 * out,
            crouch=1.5 * out,
        )
    if clip in STRIKE_FRAMES:
        strike = STRIKE_FRAMES[clip] / (n - 1)
        shape = {
            # wound back over the shoulder, cut down past level
            "attack": (-1.35, 0.55, 0.25, 0.0, 5.0),
            # drawn in, driven straight out: the telegraphed lunge
            "thrust": (-0.25, 0.0, 0.0, -9.0, 22.0),
            # taken behind, carried through in one flat arc
            "sweep": (-2.50, -0.15, 0.1, -2.0, 8.0),
            # over the head, down with the whole body behind it
            "heavy": (-2.05, 0.85, 0.55, 0.0, 7.0),
        }[clip]
        back, through, settle, pull, push = shape
        wind = strike * 0.65
        # The hand draws in over the wind-up and is thrown out with the blow.
        if t <= wind:
            reach = pull * smooth(t / max(wind, 1e-6))
        elif t <= strike:
            reach = pull + (push - pull) * smooth((t - wind) / max(strike - wind, 1e-6))
        else:
            reach = push * (1 - smooth((t - strike) / max(1 - strike, 1e-6)))
        gather = smooth(min(1.0, t / max(wind, 1e-6)))
        return Pose(
            angle=_swing(t, strike, back, through, settle),
            reach=reach,
            lean=-2.0 * gather + 5.0 * (0.0 if t <= wind else smooth((t - wind) / max(1 - wind, 1e-6))),
            crouch=2.0 * gather,
            swing=-2.0 * gather,
        )
    if clip == "roll":
        return Pose(tuck=smooth(min(1.0, t * 2)) * (1 - smooth(max(0.0, (t - 0.6) / 0.4))), angle=-0.6, crouch=10.0)
    if clip == "hurt":
        return Pose(recoil=1.0 - t, sink=2.0 * (1 - t), swing=-3.0 * (1 - t), angle=-0.3 * (1 - t))
    return Pose(fall=smooth(t), swing=4.0 * smooth(t), angle=0.5 * smooth(t), drawn=1.0)
# Hardware is its own material now: a bias on the body's ramp moved plate
# exactly one step, which measured eight points of luminance and vanished at
# play size.


def draw(q: Pose) -> Frame:
    f = Frame(rim_color=RIM, rim_strength=RIM_STRENGTH, outline=OUTLINE)

    turn, blink, swing = q.turn, q.blink, q.swing
    sink = round(q.sink + q.crouch + 20.0 * q.fall + 14.0 * q.tuck)
    lean = q.lean + 2.5 * q.stride - 4.0 * q.recoil + 10.0 * q.fall

    def p(x, y):
        return (x + lean * 0.35, y + sink)

    # --- behind the body ----------------------------------------------------
    f.draw(capsule(p(MID - 6, HEM - 8), p(MID - 8, FEET), 3.4, 2.6), SHADE_DEEP, group="far_leg")
    f.draw(
        capsule(p(MID - 1, SHOULDER + 4), p(MID + 2, WAIST - 4), 3.2, 2.4),
        SHADE_DEEP_THIN,
        group="far_arm",
    )
    # The empty scabbard, angled back off the far hip.
    f.draw(
        capsule(p(MID - 8, WAIST + 1), p(MID - 19, WAIST + 14), 3.2, 2.0),
        SHADE,
        group="scabbard",
        light_bias=-0.1,
    )
    if q.drawn < 0.98:
        # The slab still in it: a sliver of jade along the scabbard's mouth.
        f.draw(
            poly(slab(p(MID - 7, WAIST + 2), 2.27, 11.0 * (1 - q.drawn), 2.4)),
            JADE_FLAT,
            group="sheathed",
            lines=False,
            outline=False,
        )
    f.draw(capsule(p(MID - 7, WAIST - 1), p(MID - 10, WAIST + 3), 2.6, 2.2), SHADE_DEEP, group="scabbard")

    # --- the coat -----------------------------------------------------------
    coat = poly(
        [
            p(MID - 8, SHOULDER + 2),
            p(MID - 4, SHOULDER - 5),
            p(MID + 6, SHOULDER - 5),
            p(MID + 10, SHOULDER + 2),
            p(MID + 10, HEM - 10),
            p(MID - 9, HEM - 10),
        ],
        normal=(0.2, 0.1, 1),
        bulge=0.2,
    )
    f.draw(coat, SHADE, group="coat")
    # The inner layer down the open front, and the lapel edge that catches
    # the light where the cloth turns back on itself.
    f.draw(
        poly([p(MID + 2, SHOULDER - 4), p(MID + 6, SHOULDER - 4), p(MID + 5, HEM - 10), p(MID + 1, HEM - 10)]),
        SHADE,
        group="coat",
        clip=coat.mask,
        lines=False,
        light_bias=-0.25,
    )
    # --- the trousers -------------------------------------------------------
    f.draw(
        poly([p(MID - 10, HEM - 12), p(MID + 11, HEM - 12), p(MID + 12, HEM), p(MID - 11, HEM)]),
        SHADE,
        group="hakama",
    )
    f.draw(
        poly([p(MID, HEM - 11), p(MID + 1, HEM - 11), p(MID + 1, HEM), p(MID, HEM)]),
        SHADE_DEEP,
        group="hakama",
        lines=False,
    )
    f.draw(poly([p(MID - 11, HEM - 1), p(MID - 4, HEM - 1), p(MID - 5, FEET), p(MID - 12, FEET)]), SHADE_THIN, group="near_leg")
    f.draw(poly([p(MID + 4, HEM - 1), p(MID + 11, HEM - 1), p(MID + 13, FEET), p(MID + 6, FEET)]), SHADE_THIN, group="near_leg")

    # --- the sash -----------------------------------------------------------
    f.draw(
        poly([p(MID - 9, WAIST), p(MID + 10, WAIST - 1), p(MID + 10, WAIST + 5), p(MID - 9, WAIST + 6)]),
        HARDWARE,
        group="sash",
    )
    f.draw(
        ribbon(
            [p(MID + 7, WAIST + 4), p(MID + 8 + swing, WAIST + 13), p(MID + 7 + swing * 2.2, WAIST + 22)],
            [3.2, 2.6, 1.2],
        ),
        SHADE_THIN,
        group="sash_tail",
    )

    # --- the shoulder plate -------------------------------------------------
    # One bold pauldron on the sword arm and nothing on the other, with a
    # dark seam under its lip so it sits off the coat.
    f.draw(
        poly(
            [
                p(MID + 2, SHOULDER - 9),
                p(MID + 14, SHOULDER - 2),
                p(MID + 15, SHOULDER + 7),
                p(MID + 2, SHOULDER + 4),
            ],
            normal=(0.3, -0.1, 1),
            bulge=0.35,
        ),
        HARDWARE,
        group="sode",
    )
    f.draw(
        poly([p(MID + 3, SHOULDER + 4), p(MID + 15, SHOULDER + 7), p(MID + 15, SHOULDER + 8.4), p(MID + 3, SHOULDER + 5.4)]),
        SHADE_DEEP,
        group="sode",
        lines=False,
    )

    # --- the head -----------------------------------------------------------
    # Stacked back to front: neck plates, head, brim, mask, eyes. Nothing
    # above the eyes is drawn after them.
    hx, hy = MID + 1 + 1.5 * turn, HEAD_Y + sink
    f.draw(ellipse((hx, hy), 6.2, 7.0), SHADE_DEEP, group="head")
    f.draw(
        poly([(hx - 6, hy + 2.6), (hx + 6, hy + 2.6), (hx + 5, hy + 7.2), (hx - 5, hy + 7.2)]),
        VOID,
        group="mask",
        lines=False,
    )
    f.draw(
        poly([(hx - 1, hy + 2.6), (hx + 6, hy + 2.6), (hx + 6, hy + 3.6), (hx - 1, hy + 3.6)]),
        CHALK,
        group="mask",
        lines=False,
        outline=False,
    )
    if blink < 0.5:
        f.draw(ellipse((hx + 4.5, hy + 0.5), 1.2, 1.0), CHALK, group="eye", lines=False, outline=False)
        f.draw(ellipse((hx + 0.5, hy + 0.5), 1.2, 1.0), CHALK, group="eye", lines=False, outline=False)

    # --- the helmet ---------------------------------------------------------
    f.draw(ellipse((hx, hy - 5), 6.4, 5.0), HARDWARE, group="helm")
    f.draw(
        poly([(hx - 8, hy - 2.4), (hx + 7, hy - 3.4), (hx + 7, hy - 0.8), (hx - 8, hy + 0.2)]),
        HARDWARE,
        group="helm",
    )
    # --- the crest ----------------------------------------------------------
    # Tucked into a roll, the crest folds with the head and stops standing
    # proud of the silhouette.
    def tine(root, mid, tip, fork):
        f.draw(ribbon([root, mid, tip], [2.6, 2.2, 1.8]), CHALK, group="crest", lines=False, outline=False)
        f.draw(capsule(mid, fork, 1.4, 1.2), CHALK, group="crest", lines=False, outline=False)

    cy = hy - 9
    f.draw(
        poly([(hx - 6, cy), (hx + 5, cy), (hx + 5, cy + 1.5), (hx - 6, cy + 1.5)]),
        CHALK,
        group="crest",
        lines=False,
        outline=False,
    )
    tine((hx - 7, cy + 1), (hx - 11, cy - 3), (hx - 10, cy - 6), (hx - 15, cy - 4))
    tine((hx + 6, cy + 1), (hx + 10, cy - 3), (hx + 9, cy - 6), (hx + 14, cy - 4))

    # --- the arm and the slab -----------------------------------------------
    shoulder = p(MID + 8, SHOULDER + 4)
    elbow = p(MID + 11, WAIST - 4)
    fist = p(MID + 11, WAIST + 11)
    f.draw(capsule(shoulder, elbow, 3.0, 2.4), SHADE, group="near_arm")
    f.draw(capsule(elbow, fist, 2.4, 2.0), SHADE_THIN, group="near_arm")
    f.draw(
        capsule(p(MID + 11, WAIST + 2), p(MID + 11, WAIST + 8), 2.6, 2.4),
        HARDWARE,
        group="bracer",
    )
    f.draw(ellipse(fist, 2.2, 2.0), SHADE_DEEP_THIN, group="fist")

    gx, gy = fist[0] + 3.0, fist[1] - 1.0
    if q.drawn > 0.02:
        f.draw(
            capsule(
                slab((gx, gy), q.angle, 0.0, BLADE_HALF)[0],
                slab((gx, gy), q.angle, 0.0, BLADE_HALF)[3],
                1.3,
            ),
            HARDWARE,
            group="guard",
        )
        f.draw(
            poly(slab((gx, gy), q.angle, BLADE_LEN * q.drawn, BLADE_HALF)),
            JADE_FLAT,
            group="blade",
            lines=False,
            outline=False,
        )

    return f


def frame(t: float) -> Frame:
    """What the preview plays: the idle, by phase."""
    return draw(pose_at("idle", int(t * FRAMES) % FRAMES))


HEAD_PX = (round(MID + 1), round(HEAD_Y - 12), 20)
