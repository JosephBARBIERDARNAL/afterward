"""D — The Riveter, stilt turret (rifle unit).

No arms to speak of: a turret head carried high on two long reverse legs,
like a heron made of a survey tripod. The head is a box with one lens and a
drum of rivets on its side; the gun is slung under it and points wherever
it looks. Winding up, it plants and leans in, shutters close over the lens to
a red slit, the muzzle lights, and the barrel telescopes out; the shot
throws it back.
"""

from __future__ import annotations

from art.motion import ease_wave, wave
from tinyworld import Canvas, Style

from .palette import (
    BRASS,
    EYE_DIM,
    GRILLE,
    HAZARD,
    OUTLINE,
    PISTON,
    PLATE,
    RIM,
    STEEL,
    STEEL_DEEP,
    VOID,
    aim,
    charge,
    eye,
    recoil,
)
from .parts import bird_leg, fold
from .space import space

TITLE = "The Riveter (stilt turret)"
HEIGHT_H = 1.1
FRAMES = 48
FPS = 24


def frame(t: float) -> Canvas:
    f = Canvas(
        size=space.size, style=Style(rim=RIM, rim_strength=0.42, outline=OUTLINE)
    )
    # the game's wind-up is 0.4 s: a fifth of the 2 s loop
    hot = charge(t, start=0.66)
    pose = aim(t, start=0.66)
    kick = recoil(t, kick=2.0)
    bob = round(0.5 + 0.5 * ease_wave(t, 1)) + round(2 * pose)
    # the head scans at rest, one pixel each way with a hold at each end,
    # and locks on as it winds up
    w = wave(t, 1)
    scan = 0 if pose > 0 else (1 if w > 0.5 else -1 if w < -0.5 else 0)
    lean = round(3 * pose)

    def p(x, y):
        return (x, y + bob)

    thin = (3.4, 2.6, 2.0)
    # reverse knees: the joint under the body points back, the hock forward
    far_hip, near_hip = p(75 + round(pose), 118), p(80 + round(pose), 118)
    far_hock, near_hock = (80, 146), (87, 146)
    bird_leg(
        f,
        far_hip,
        fold((75, 118), (69, 132), far_hock, far_hip),
        far_hock,
        (86, 157),
        "far_leg",
        near=False,
        w=thin,
        spur=False,
    )

    # the small body the legs hang from, a striped band round it
    bx = round(pose)
    body = space.geometry.ellipse(p(78 + bx, 114), 10.0, 7.0, rot=-0.15)
    f.draw(body, STEEL, group="body")
    f.polygon(
        [p(68 + bx, 114), p(88 + bx, 110), p(88 + bx, 113), p(68 + bx, 117)],
        HAZARD,
        group="body",
        clip=body.mask,
        lines=False,
    )
    f.polygon(
        [p(71 + bx, 108), p(78 + bx, 107), p(78 + bx, 110), p(71 + bx, 111)],
        GRILLE,
        group="body",
        clip=body.mask,
        lines=False,
    )
    # a dish on its back, a tell-tale on it
    f.capsule(p(70 + bx, 110), p(64 + bx, 104), 1.2, STEEL_DEEP, group="dish")
    f.ellipse(p(63 + bx, 103), (2.0, 4.0), PLATE, rotation=0.6, group="dish")
    f.pixels([p(63 + bx, 103)], EYE_DIM, group="dish")

    bird_leg(
        f,
        near_hip,
        fold((80, 118), (74, 132), near_hock, near_hip),
        near_hock,
        (93, 157),
        "near_leg",
        near=True,
        w=thin,
        spur=False,
    )

    hx, hy = 92 + scan + lean, 93 + bob + round(pose)
    # the neck: a pivot post that follows the head
    f.capsule(
        p(81 + bx, 109), (hx - 6, hy + 6), 2.8, STEEL_DEEP, end_radius=2.4, group="neck"
    )
    head = space.geometry.poly(
        [
            (hx - 12, hy - 6),
            (hx + 8, hy - 7),
            (hx + 11, hy - 3),
            (hx + 11, hy + 5),
            (hx - 10, hy + 6),
            (hx - 13, hy),
        ],
        normal=(0.1, -0.35, 1),
        bulge=0.8,
    )
    f.draw(head, PLATE, group="head")
    f.capsule(
        (hx - 11, hy - 6),
        (hx + 7, hy - 7),
        0.6,
        STEEL,
        group="head",
        clip=head.mask,
        lines=False,
    )
    # the rivet magazine on its side: a squat cylinder, rivets showing
    f.polygon(
        [(hx - 9, hy - 3), (hx - 2, hy - 3), (hx - 2, hy + 5), (hx - 9, hy + 5)],
        STEEL_DEEP,
        normal=(0, -0.2, 1),
        bulge=0.7,
        group="drum",
    )
    f.pixels(
        [(hx - 5, hy - 2), (hx - 5, hy + 1), (hx - 5, hy + 4)], BRASS, group="drum"
    )
    # the lens, its shutters closing to a slit
    lx, ly = hx + 7, hy - 1
    f.ellipse((lx, ly), (4.6, 4.6), STEEL_DEEP, group="lens")
    f.ellipse((lx + 0.5, ly), (3.6, 3.6), VOID, group="lens", lines=False)
    lit = space.geometry.ellipse((lx + 1, ly), 2.8, 2.8)
    f.draw(lit, eye(hot), group="lens")
    gap = 2.8 - 1.8 * hot
    f.polygon(
        [(lx - 4, ly - 5), (lx + 5, ly - 5), (lx + 5, ly - gap), (lx - 4, ly - gap)],
        STEEL_DEEP,
        group="shutter",
        clip=lit.mask,
        lines=False,
    )
    f.polygon(
        [(lx - 4, ly + gap), (lx + 5, ly + gap), (lx + 5, ly + 5), (lx - 4, ly + 5)],
        STEEL_DEEP,
        group="shutter",
        clip=lit.mask,
        lines=False,
    )

    # the gun slung under the head: a housing and a telescoping barrel that
    # the shot throws back
    reach = round(6 * pose) + kick
    f.polygon(
        [(hx - 4, hy + 5), (hx + 8, hy + 5), (hx + 8, hy + 10), (hx - 2, hy + 10)],
        STEEL_DEEP,
        bulge=0.5,
        group="gun",
    )
    mouth = (hx + 14 + reach, hy + 7)
    f.capsule((hx + 7, hy + 7), mouth, 2.4, PISTON, end_radius=2.0, group="barrel")
    if reach > 1:
        f.capsule((hx + 13, hy + 7), (hx + 14, hy + 7), 2.7, STEEL, group="collar")
    f.ellipse(mouth, (1.0, 1.4), VOID, group="barrel", lines=False)
    if hot > 0.3:
        f.ellipse(mouth, (1.6, 1.6), eye(hot), group="muzzle_light")
    f.polygon(
        [(hx + 2, hy + 5), (hx + 4, hy + 5), (hx + 4, hy + 10), (hx + 2, hy + 10)],
        HAZARD,
        group="gun",
        lines=False,
    )
    return f
