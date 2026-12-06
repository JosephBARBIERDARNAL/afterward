"""B — The Reed Stilt.

The chapter's fast, fragile skirmisher: the thing that climbs to the ledge
the swordsman and the duelist give up on, and that dies in two hits once it
gets there. Two reed legs with the hock set high and bending backward, a
small mass riding on top of them, and a jade billhook of a head carried
above it.

- the hock above the midline and bending the wrong way, so the leg reads as
  cocked standing still and a stride looks like it could cross a platform.
  It is the one body in Lantern Marsh that is not an upright person;
- the head is the accent. The other three carry a blade or a shield and the
  chapter's law is a black silhouette plus one saturated mass, so with no
  held object the head is cut from the same jade the swordsman's blade is:
  it is what the player tracks, and it is where the attack comes from;
- the head rides above the body rather than out in front of it. A long neck
  hanging forward in front of a low mass is a wader fishing — patient, the
  opposite of what this is for. Long legs under a small high mass is the
  stilt;
- nothing on it is thicker than three pixels but the hock, so it reads as
  fragile, which it is: it carries less ink than anything else in the
  chapter and the player should believe that on sight;
- one foot comes off the floor every loop. A sprite has to sell its role in
  a single still frame, and a planted tripod sells patience.

The idle is one long sway with the weight rolling between the feet, the far
foot cocking off the floor as it goes, and the slit coming up as the neck
loads — the shape the strike is thrown from, shown without being thrown.
"""

from __future__ import annotations

import math

from palette import (
    JADE_HOT,
    JADE_FLAT,
    OUTLINE,
    RIM,
    RIM_STRENGTH,
    SHADE,
    SHADE_DEEP_THIN,
    SHADE_THIN,
    VOID,
)
from rig import Frame, capsule, ease_wave, ellipse, poly, pulse, ribbon, smooth

TITLE = "The Reed Stilt"
HEIGHT_H = 1.15
FRAMES = 40
FPS = 24

GROUND = 127.0
# Where the two feet stand. A third of an H apart: wide enough that the
# stance is a stride caught mid-count rather than a tripod.
FAR_FOOT = 46.0
NEAR_FOOT = 70.0
# The ankles ride here; the toes carry the rest of the way to the floor.
ANKLE_Y = 118.0


def leg(f, hip, hock, foot, mat, group, toes=True):
    """One reed leg: a thigh down to the hock, a long shank, two toes."""
    f.draw(capsule(hip, hock, 3.0, 1.8), mat, group=group)
    f.draw(capsule(hock, foot, 2.0, 1.3), mat, group=group)
    if toes:
        for reach in (7.0, -4.0):
            f.draw(capsule(foot, (foot[0] + reach, GROUND), 1.3, 1.0), mat, group=group)


def frame(t: float) -> Frame:
    f = Frame(rim_color=RIM, rim_strength=RIM_STRENGTH, outline=OUTLINE)

    # One sway over the loop, the weight rolling between the feet.
    sway = ease_wave(t, 1)
    # The far foot cocks off the floor on the way through.
    lift = 10.0 * smooth(pulse(t, 0.4, 0.25))
    # Once a loop the neck loads and the slit comes up: the shape the strike
    # is thrown from, shown without being thrown.
    cock = smooth(pulse(t, 0.72, 0.16))

    lean = 3.0 * sway
    rise = 1.2 * abs(sway)

    # --- the far leg, a step deeper ----------------------------------------
    far_hip = (58 + lean * 0.4, 74 - rise)
    leg(
        f,
        far_hip,
        (44 + lean * 0.2, 92 - lift * 0.4),
        (FAR_FOOT, ANKLE_Y - lift),
        SHADE_DEEP_THIN,
        "far_leg",
        toes=lift < 1.0,
    )

    # --- the crest ----------------------------------------------------------
    # Two short reeds off the nape, standing up and back. The marsh is in the
    # silhouette without putting a swept wing where the body should read.
    for i, length in enumerate((9.0, 6.0)):
        root = (56 + lean * 0.5, 61 - rise + i * 2.0)
        tip = (root[0] - length, root[1] - length * 0.5 + sway * 1.5)
        f.draw(ribbon([root, tip], [1.8, 0.6]), SHADE_DEEP_THIN, group=f"reed{i}")

    # --- the body -----------------------------------------------------------
    # Small, and joined to the hips by a trunk no wider than a thigh: the
    # legs are the design, so the mass stays out of their way.
    bx, by = 59 + lean, 67 - rise
    f.draw(capsule((bx, by + 2), (bx + 1, 75 - rise), 4.0, 3.2), SHADE_THIN, group="trunk")
    f.draw(ellipse((bx, by), 6.0, 5.0, rot=-0.3), SHADE_THIN, group="body")

    # --- the neck and the head ----------------------------------------------
    # Up out of the shoulders, then forward: the head sits over the body, not
    # ahead of it. `cock` draws it back on itself.
    reach = 1.0 - 0.3 * cock
    nape = (bx + 3, by - 4)
    throat = (bx + 9 * reach + 2.0 * sway, by - 9 - 3.0 * cock)
    jaw = (bx + 14 * reach + 3.0 * sway, by - 6 - 5.0 * cock)
    f.draw(ribbon([nape, throat, jaw], [4.4, 3.2, 2.6]), SHADE_THIN, group="neck")

    # The head: a billhook cut from the chapter's jade, flat, all of it in
    # front of the eye. It is the one saturated mass on the body.
    ang = -0.35 - 0.5 * cock + 0.06 * sway
    hx, hy = jaw
    tip = (hx + 15 * math.cos(ang), hy + 15 * math.sin(ang))
    head = poly(
        [
            (hx - 4, hy - 4),
            (hx + 4, hy - 5),
            tip,
            (hx + 5, hy + 3),
            (hx - 3, hy + 4),
        ],
        normal=(0.1, -0.2, 1),
    )
    f.draw(head, JADE_FLAT, group="head", lines=False, outline=False)
    f.draw(
        poly([(hx + 3, hy - 1), (hx + 8, hy - 1), (hx + 8, hy + 1), (hx + 3, hy + 2)]),
        VOID,
        group="head",
        clip=head.mask,
        lines=False,
    )
    # One vertical slit, widening and burning as the neck loads.
    f.draw(
        ellipse((hx - 1, hy - 1), 0.9 + 0.5 * cock, 2.4 + 0.8 * cock),
        JADE_HOT,
        group="eye",
    )

    # --- the near leg -------------------------------------------------------
    # Carrying the weight: the hock is the one piece of mass on the legs, and
    # the rim light finds it.
    near_hip = (62 + lean * 0.6, 74 - rise)
    leg(f, near_hip, (56 + lean * 0.3, 94), (NEAR_FOOT + lean * 0.2, ANKLE_Y), SHADE_THIN, "near_leg")
    f.draw(ellipse(near_hip, 3.6, 3.2, rot=0.2), SHADE_THIN, group="haunch")
    return f
