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
from dataclasses import dataclass

from art.motion import ease_wave, pulse, smooth
from tinyworld import Canvas, Style

from .forms import swing, thrown
from .palette import (
    JADE_FLAT,
    JADE_HOT,
    OUTLINE,
    RIM,
    RIM_STRENGTH,
    SHADE_DEEP_THIN,
    SHADE_THIN,
    VOID,
)
from .space import space

TITLE = "The Reed Stilt"
HEIGHT_H = 1.15
CELL = 128
MID = 58.0
FLOOR = 127.0

# Every clip: its frames, the pace it is played at, and whether it loops. It
# carries no weapon, so there is no stance to draw one from: it fights with
# the head on the end of its neck, and it crosses a room by stepping over
# what is in the way, which is what `jump` and `fall` are for.
CLIPS = {
    "idle": (40, 24.0, True),
    "walk": (28, 24.0, True),
    "jump": (6, 24.0, False),
    "fall": (6, 24.0, False),
    "attack": (14, 24.0, False),
    "hurt": (6, 24.0, False),
    "dead": (20, 24.0, False),
}
STRIKE_FRAMES = {"attack": 6}

FRAMES = CLIPS["idle"][0]
FPS = CLIPS["idle"][1]

GROUND = 127.0
# Where the two feet stand. A third of an H apart: wide enough that the
# stance is a stride caught mid-count rather than a tripod.
FAR_FOOT = 46.0
NEAR_FOOT = 70.0
# The ankles ride here; the toes carry the rest of the way to the floor.
ANKLE_Y = 118.0


@dataclass
class Pose:
    """Where the stilt is in a clip."""

    sway: float = 0.0  # the weight rolling between the feet, -1 to 1
    step: float = 0.0  # which leg is forward, -1 to 1
    lift: float = 0.0  # the far foot off the floor, in pixels
    tuck: float = 0.0  # both legs gathered under it, 0 to 1
    cock: float = 0.0  # the neck loaded, 0 to 1
    stab: float = 0.0  # the head driven out, in pixels
    sink: float = 0.0
    recoil: float = 0.0
    fall: float = 0.0


def pose_at(clip: str, i: int) -> Pose:
    n, _, loops = CLIPS[clip]
    t = i / n if loops else i / max(1, n - 1)
    if clip == "idle":
        return Pose(
            sway=ease_wave(t, 1),
            lift=10.0 * smooth(pulse(t, 0.4, 0.25)),
            cock=smooth(pulse(t, 0.72, 0.16)),
        )
    if clip == "walk":
        # Two strides a loop, the body riding highest as it passes over the
        # planted leg.
        return Pose(
            step=ease_wave(t, 2),
            sway=0.5 * ease_wave(t, 2, -0.1),
            sink=-1.5 * abs(ease_wave(t, 4)),
        )
    if clip == "jump":
        # Gathered, then thrown: the legs fold under it and the neck lays
        # back over the body.
        return Pose(tuck=smooth(t), cock=0.5 * smooth(t), sink=-4.0 * smooth(t))
    if clip == "fall":
        return Pose(
            tuck=0.45 * (1 - smooth(t)), step=-0.5 * smooth(t), sink=2.0 * smooth(t)
        )
    if clip == "attack":
        # The head is the weapon: the neck draws back, then drives out.
        strike = STRIKE_FRAMES["attack"] / (n - 1)
        return Pose(
            cock=swing(t, strike, 1.0, 0.0, 0.25),
            stab=thrown(t, strike, -3.0, 16.0),
            sink=2.0 * smooth(min(1.0, t / strike)),
        )
    if clip == "hurt":
        return Pose(recoil=1.0 - t, sink=2.0 * (1 - t), cock=0.4 * (1 - t))
    return Pose(fall=smooth(t), step=0.6 * smooth(t), cock=-0.5 * smooth(t))


def leg(f, hip, hock, foot, mat, group, toes=True):
    """One reed leg: a thigh down to the hock, a long shank, two toes."""
    f.capsule(hip, hock, 3.0, mat, end_radius=1.8, group=group)
    f.capsule(hock, foot, 2.0, mat, end_radius=1.3, group=group)
    if toes:
        for reach in (7.0, -4.0):
            f.capsule(
                foot,
                (foot[0] + reach, space.ground),
                1.3,
                mat,
                end_radius=1.0,
                group=group,
            )


def draw(q: Pose) -> Canvas:
    f = Canvas(
        size=space.size,
        style=Style(rim=RIM, rim_strength=RIM_STRENGTH, outline=OUTLINE),
    )

    sway, cock = q.sway, q.cock
    # The far foot comes off the floor, and in a jump both legs fold up.
    lift = q.lift + 14.0 * q.tuck
    near_lift = 12.0 * q.tuck
    lean = 3.0 * sway + 4.0 * q.step - 5.0 * q.recoil + 6.0 * q.fall
    rise = 1.2 * abs(sway) - q.sink - 16.0 * q.fall

    # --- the far leg, a step deeper ----------------------------------------
    far_hip = (MID + lean * 0.4, 74 - rise)
    leg(
        f,
        far_hip,
        (44 + lean * 0.2, 92 - lift * 0.4),
        (FAR_FOOT + 9.0 * q.step, ANKLE_Y - lift),
        SHADE_DEEP_THIN,
        "far_leg",
        toes=lift < 1.0,
    )

    # --- the crest ----------------------------------------------------------
    # Two short reeds off the nape, standing up and back. The marsh is in the
    # silhouette without putting a swept wing where the body should read.
    for i, length in enumerate((9.0, 6.0)):
        root = (MID - 2 + lean * 0.5, 61 - rise + i * 2.0)
        tip = (root[0] - length, root[1] - length * 0.5 + sway * 1.5)
        f.ribbon([root, tip], [1.8, 0.6], SHADE_DEEP_THIN, group=f"reed{i}")

    # --- the body -----------------------------------------------------------
    # Small, and joined to the hips by a trunk no wider than a thigh: the
    # legs are the design, so the mass stays out of their way.
    bx, by = MID + 1 + lean, 67 - rise
    f.capsule(
        (bx, by + 2),
        (bx + 1, 75 - rise),
        4.0,
        SHADE_THIN,
        end_radius=3.2,
        group="trunk",
    )
    f.ellipse((bx, by), (6.0, 5.0), SHADE_THIN, rotation=-0.3, group="body")

    # --- the neck and the head ----------------------------------------------
    # Up out of the shoulders, then forward: the head sits over the body, not
    # ahead of it. `cock` draws it back on itself.
    reach = 1.0 - 0.3 * cock
    nape = (bx + 3, by - 4)
    throat = (bx + 9 * reach + 2.0 * sway + q.stab * 0.4, by - 9 - 3.0 * cock)
    jaw = (bx + 14 * reach + 3.0 * sway + q.stab, by - 6 - 5.0 * cock + 2.0 * q.fall)
    f.ribbon([nape, throat, jaw], [4.4, 3.2, 2.6], SHADE_THIN, group="neck")

    # The head: a billhook cut from the chapter's jade, flat, all of it in
    # front of the eye. It is the one saturated mass on the body.
    ang = -0.35 - 0.5 * cock + 0.06 * sway
    hx, hy = jaw
    tip = (hx + 15 * math.cos(ang), hy + 15 * math.sin(ang))
    head = space.geometry.poly(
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
    f.polygon(
        [(hx + 3, hy - 1), (hx + 8, hy - 1), (hx + 8, hy + 1), (hx + 3, hy + 2)],
        VOID,
        group="head",
        clip=head.mask,
        lines=False,
    )
    # One vertical slit, widening and burning as the neck loads.
    f.ellipse(
        (hx - 1, hy - 1), (0.9 + 0.5 * cock, 2.4 + 0.8 * cock), JADE_HOT, group="eye"
    )

    # --- the near leg -------------------------------------------------------
    # Carrying the weight: the hock is the one piece of mass on the legs, and
    # the rim light finds it.
    near_hip = (MID + 4 + lean * 0.6, 74 - rise)
    leg(
        f,
        near_hip,
        (56 + lean * 0.3, 94 - near_lift * 0.4),
        (NEAR_FOOT - 9.0 * q.step, ANKLE_Y - near_lift),
        SHADE_THIN,
        "near_leg",
        toes=near_lift < 1.0,
    )
    f.ellipse(near_hip, (3.6, 3.2), SHADE_THIN, rotation=0.2, group="haunch")
    return f


def frame(t: float) -> Canvas:
    """What the preview plays: the idle, by phase."""
    return draw(pose_at("idle", int(t * FRAMES) % FRAMES))


# The head is the thing to track, so it is what the edge marker shows.
HEAD_PX = (round(MID + 18), 52, 18)
