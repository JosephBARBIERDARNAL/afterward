"""A — The Marsh Leaper.

The chapter's three pack bodies all stand upright and all fight at arm's
length. This one is the opposite on purpose: a low, wide, four-limbed thing
folded over its own haunches, so that at play size it is the one silhouette
in Lantern Marsh that is not a person. Nothing else in the chapter has to
be recognised — you know it by its outline before you know anything else.

- haunches folded above the line of the back, the way a frog carries them,
  so the body always looks cocked even standing still: the wind-up is the
  shape, not an animation you have to catch;
- forelimbs short and planted, propping the chest clear of the floor, which
  keeps the head low and reads as watching rather than advancing;
- a throat sac under the jaw lit from the inside. It pumps as it breathes,
  and it is the tell: it swells and burns before the thing springs, so a
  room full of them lights up a beat before they all come at you;
- a line of jade spots down the spine that breathe with the throat, dim
  enough to be texture up close and a readable dotted line at play size;
- eyes set on top of the skull, close together and small, so the head reads
  as an animal's rather than a mask's.

The idle is two breaths. The second one ends in a half-crouch — the haunches
gather, the throat burns up, the toes grip — and lets go without jumping, so
the player learns the tell in the two seconds before it ever uses it.
"""

from __future__ import annotations

from art.motion import ease_wave, pulse, smooth
from tinyworld import Canvas, Style

from .palette import (
    BONE,
    GLOW,
    HIDE,
    JADE,
    JADE_DIM,
    JADE_HOT,
    OUTLINE,
    RIM,
    RIM_STRENGTH,
    SHADE,
    SHADE_DEEP,
    SHADE_DEEP_THIN,
    SHADE_THIN,
    VOID,
    lit,
)
from .space import space

TITLE = "The Marsh Leaper"
HEIGHT_H = 0.66
FRAMES = 48
FPS = 24

GROUND = 127.0


def frame(t: float) -> Canvas:
    f = Canvas(
        size=space.size,
        style=Style(rim=RIM, rim_strength=RIM_STRENGTH, outline=OUTLINE),
    )

    # Two breaths over the loop; the throat pumps a beat behind the ribs, the
    # way a frog's does. The second breath gathers into a half-crouch at 0.78
    # and is let go of: the haunches sink, the throat burns, nothing jumps.
    breath = ease_wave(t, 2)
    throat = ease_wave(t, 2, -0.18)
    gather = smooth(pulse(t, 0.78, 0.17))
    # How far the body drops onto its haunches, and how hard the light is in
    # the throat: the two move together, so the tell is one thing.
    sink = round(3.0 * gather + 0.8 * breath)
    burn = 0.22 + 0.18 * (0.5 + 0.5 * throat) + 0.6 * gather
    # The head is carried a little late, so it dips after the body does.
    head_sink = round(3.0 * smooth(pulse(t, 0.81, 0.17)) + 1.2 * ease_wave(t, 2, -0.1))
    blink = pulse(t, 0.34, 0.03)

    def p(x, y):
        return (x, y + sink)

    # --- the far limbs, a step deeper, set back and up ----------------------
    far_hip, far_knee = p(52, 103), p(37, 86)
    far_ankle, far_toe = p(49, 115), p(66, 124)
    f.capsule(far_hip, far_knee, 7.0, SHADE_DEEP, end_radius=3.6, group="far_leg")
    f.capsule(
        far_knee, far_ankle, 3.4, SHADE_DEEP_THIN, end_radius=2.6, group="far_leg"
    )
    f.capsule(
        far_ankle, far_toe, 2.6, SHADE_DEEP_THIN, end_radius=1.6, group="far_foot"
    )
    f.capsule(
        p(74, 100), p(80, 114), 2.6, SHADE_DEEP_THIN, end_radius=1.9, group="far_arm"
    )
    f.capsule(
        p(80, 114), p(88, 124), 1.9, SHADE_DEEP_THIN, end_radius=1.4, group="far_arm"
    )

    # --- the trunk ----------------------------------------------------------
    # Round masses rather than cut planes: hide stretched over a back and a
    # belly, so the light turns along it instead of breaking into facets. The
    # back is the top of the silhouette and the one edge the rim runs along.
    f.ellipse(
        p(62, 99 - round(breath)), (18.0, 11.0), HIDE, rotation=-0.13, group="trunk"
    )
    f.ellipse(p(78, 102), (12.0, 9.0), HIDE, rotation=-0.25, group="trunk")
    # The belly, slung low between the forelimbs and the haunches.
    f.ellipse(p(68, 110 + round(0.6 * breath)), (14.0, 5.2), SHADE, group="belly")

    # --- the head: low, forward, flat on top --------------------------------
    hx, hy = 97, 103 + head_sink
    skull = space.geometry.poly(
        [
            (hx - 13, hy - 5),
            (hx - 2, hy - 7),
            (hx + 8, hy - 4),
            (hx + 11, hy + 1),
            (hx + 6, hy + 5),
            (hx - 10, hy + 6),
        ],
        normal=(0.15, -0.25, 1),
        bulge=0.6,
    )
    f.draw(skull, SHADE, group="head")
    # The mouth line: a flat black seam the length of the jaw, so the head
    # reads as all mouth without a single tooth being drawn.
    f.polygon(
        [(hx - 11, hy + 3), (hx + 9, hy + 1), (hx + 9, hy + 3), (hx - 11, hy + 5)],
        VOID,
        group="head",
        clip=skull.mask,
        lines=False,
    )
    # One tusk at the corner, the only pale thing on it.
    f.capsule(
        (hx + 4, hy + 3), (hx + 7, hy + 6), 1.1, BONE, end_radius=0.6, group="head"
    )

    # --- the throat sac -----------------------------------------------------
    # Hung under the jaw, swelling with the pump and lit from the inside. It
    # is drawn before the eyes so the eyes stay the sharper light.
    swell = 1.0 + 0.18 * (0.5 + 0.5 * throat) + 0.35 * gather
    f.ellipse(
        (hx - 6, hy + 8 + round(1.2 * gather)),
        (4.4 * swell, 3.4 * swell),
        GLOW,
        group="throat",
    )

    # --- the eyes -----------------------------------------------------------
    # Set on top of the skull and close together: an animal watching you, not
    # a face looking at you.
    if blink < 0.5:
        f.ellipse((hx - 1, hy - 5), (1.9, 1.5), JADE_HOT, group="eye")
        f.ellipse((hx - 6, hy - 5), (1.5, 1.2), JADE, group="eye")

    # --- the spine's spots --------------------------------------------------
    # Dim at rest, up with the throat: a dotted line along the back that says
    # which way it is pointed from across the room.
    spots = [p(52, 93), p(60, 88 - round(breath)), p(69, 87), p(78, 91)]
    f.pixels(spots, lit(burn - 0.18) if burn > 0.5 else JADE_DIM, group="spine")

    # --- the near limbs -----------------------------------------------------
    # The haunch is the readable half of the design: a thick folded mass whose
    # knee rides above the back when it gathers.
    hip = p(55, 104)
    knee = p(41, 85 - round(2.5 * gather))
    ankle = p(53, 116)
    f.capsule(hip, knee, 9.0, SHADE, end_radius=4.2, group="near_leg")
    f.capsule(knee, ankle, 4.0, SHADE_THIN, end_radius=3.0, group="near_leg")
    # The foot: a long flat sole with three toes that grip as it gathers.
    heel = p(53, 124)
    f.capsule(ankle, heel, 3.0, SHADE_THIN, end_radius=2.4, group="near_foot")
    spread = 1.0 - 0.35 * gather
    for reach, drop in ((17.0, 0.0), (14.0, 1.2), (10.0, 2.4)):
        f.capsule(
            heel,
            (heel[0] + reach * spread, space.ground - 1.0 + drop * (1 - spread) * 2),
            2.2,
            SHADE_THIN,
            end_radius=0.9,
            group="near_foot",
        )

    # The forelimb, propping the chest: short, straight, planted.
    shoulder = p(80, 99)
    elbow = (shoulder[0] + 6, shoulder[1] + 13)
    wrist = (elbow[0] + 4, space.ground - 3.0)
    f.capsule(shoulder, elbow, 3.4, SHADE, end_radius=2.4, group="near_arm")
    f.capsule(elbow, wrist, 2.4, SHADE_THIN, end_radius=1.8, group="near_arm")
    for reach in (8.0, 5.5, 3.0):
        f.capsule(
            wrist,
            (wrist[0] + reach, space.ground),
            1.8,
            SHADE_THIN,
            end_radius=0.8,
            group="near_hand",
        )
    return f
