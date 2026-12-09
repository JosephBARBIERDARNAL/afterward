"""G — The Welder, arc fence (fourth unit).

A seam welder off the dry dock: a chamfered transformer box slung low on
three short splayed legs, an earth spike driven into the deck behind it on a
cable, a work lamp craned over its front and a jointed boom with an earthing
shoe on the end. It never strikes anyone. Winding up, it plants and sinks
onto its legs, the charge fills the channel along its waist toward the boom,
the lamp swings from green to red, the shoe comes down a finger above the
deck ahead and marks it out, and the arc earths there and leaves the floor
live behind it.
"""

from __future__ import annotations

from art.motion import ease_wave, pulse
from tinyworld import Canvas, Style

from .palette import (
    ARC,
    ARC_FAINT,
    ARC_HALO,
    BRASS,
    COIL,
    COIL_DIM,
    FLASH,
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
)
from .parts import arm, crackle, fold, leg, zap
from .space import space

TITLE = "The Welder (arc fence)"
HEIGHT_H = 0.9
FRAMES = 48
FPS = 24

GROUND = 158.0


def frame(t: float) -> Canvas:
    f = Canvas(
        size=space.size, style=Style(rim=RIM, rim_strength=0.42, outline=OUTLINE)
    )
    # the charge leads the body: the lamp is red a good half second before
    # the shoe is down, which is the warning the player is owed
    hot = charge(t, start=0.40)
    pose = aim(t, start=0.46)
    # it idles with the box humming, and plants as it charges: the body
    # sinks onto the legs and bottoms out a pixel past where it holds
    sink = round(1 + ease_wave(t, 2)) + round(4 * pose + 1.5 * pulse(t, 0.84, 0.05))
    seed = int(t * 100)

    def p(x, y):
        return (x, y + sink)

    # the earth, driven into the deck behind it: the cable lights as the
    # charge comes up, so the circuit through the floor is visible
    f.capsule(p(64, 128), (48, 143), 2.0, STEEL_DEEP, end_radius=1.6, group="cable")
    f.capsule((48, 143), (36, 148), 1.6, STEEL_DEEP, end_radius=1.4, group="cable")
    if hot > 0.12:
        f.capsule(
            p(64, 128),
            (48, 143),
            0.7,
            ARC if hot > 0.8 else ARC_HALO,
            group="cable_live",
        )
        f.capsule(
            (48, 143),
            (36, 148),
            0.7,
            ARC if hot > 0.8 else ARC_HALO,
            group="cable_live",
        )
    f.polygon(
        [(31, 142), (41, 143), (38, 157), (35, 157)], PLATE, bulge=0.4, group="spike"
    )
    f.polygon(
        [(31, 142), (41, 143), (41, 146), (31, 145)], HAZARD, group="spike", lines=False
    )

    thick = (5.6, 4.4, 3.6)
    # the tripod: the hips gathered under the box, one leg braced back and
    # two splayed forward, the far one of them in the shade
    back_hip, far_hip, near_hip = p(72, 132), p(80, 132), p(86, 133)
    leg(
        f,
        back_hip,
        fold((72, 132), (62, 142), (50, 152), back_hip),
        (50, 152),
        58,
        "back_leg",
        w=thick,
        pad=(9, 6),
    )
    leg(
        f,
        far_hip,
        fold((80, 132), (88, 142), (92, 152), far_hip),
        (92, 152),
        100,
        "far_leg",
        near=False,
        w=thick,
        pad=(9, 6),
    )

    # the box: a transformer chamfered off at the corners, wider than it is
    # tall, with cooling slats at the back and a hazard block at the front
    box = space.geometry.poly(
        [
            p(62, 112),
            p(67, 107),
            p(92, 107),
            p(97, 113),
            p(97, 128),
            p(92, 133),
            p(66, 133),
            p(62, 127),
        ],
        normal=(-0.05, -0.3, 1),
        bulge=0.75,
    )
    f.draw(box, STEEL, group="box")
    for k in range(3):
        x = 65 + k * 4
        f.polygon(
            [p(x, 111), p(x + 2, 111), p(x + 2, 119), p(x, 119)],
            GRILLE,
            group="box",
            clip=box.mask,
            lines=False,
        )
    f.polygon(
        [p(85, 108), p(93, 109), p(93, 114), p(85, 113)],
        HAZARD,
        group="box",
        clip=box.mask,
        lines=False,
    )
    f.capsule(
        p(63, 110), p(96, 109), 0.8, BRASS, group="box", clip=box.mask, lines=False
    )

    # the charge channel along its waist: a conductor at rest, filling left
    # to right toward the boom as it winds up
    f.polygon(
        [p(63, 120), p(96, 119), p(96, 127), p(63, 128)],
        STEEL_DEEP,
        group="box",
        clip=box.mask,
        lines=False,
    )
    f.polygon(
        [p(64, 123), p(95, 122), p(95, 125), p(64, 126)],
        COIL_DIM,
        group="box",
        clip=box.mask,
        lines=False,
    )
    if hot > 0.02:
        end = 64 + 31 * hot
        f.polygon(
            [p(64, 122), p(end, 121), p(end, 126), p(64, 127)],
            COIL,
            group="charge",
            clip=box.mask,
            lines=False,
        )
        if hot < 0.96:
            crackle(f, p(end, 124), 3.4, seed * 7, n=1, faint=hot < 0.6)

    # the skirt the legs hang from: light, so a line separates box from legs
    f.polygon(
        [p(66, 131), p(94, 130), p(93, 136), p(67, 137)],
        PLATE,
        bulge=0.5,
        group="skirt",
    )
    f.polygon(
        [p(68, 135), p(92, 134), p(92, 137), p(68, 138)],
        HAZARD,
        group="skirt",
        lines=False,
    )

    # the work lamp, craned over the front and turned down at the deck
    f.capsule(p(88, 110), p(95, 104), 3.2, STEEL_DEEP, end_radius=2.8, group="crane")
    f.ellipse(p(99, 104), (6.2, 5.6), PLATE, group="lamp")
    f.ellipse(p(99, 100), (6.4, 3.4), STEEL, group="lamp")
    f.ellipse(p(100, 106), (3.8, 3.4), VOID, group="lamp", lines=False)
    f.ellipse(p(101, 106), (3.0, 2.8), eye(hot), group="lamp")

    leg(
        f,
        near_hip,
        fold((86, 133), (98, 144), (106, 152), near_hip),
        (106, 152),
        115,
        "near_leg",
        w=thick,
        pad=(9, 6),
    )

    # the boom: hanging off the box at rest, reaching out and setting the
    # shoe down a finger above the deck ahead as it charges
    shoulder = p(97, 125)
    elbow = (106 + 6 * pose, (132 + sink) * (1 - pose) + 138 * pose)
    wx = 112 + 14 * pose
    wy = (136 + sink) * (1 - pose) + 146 * pose
    f.ellipse(shoulder, (5.4, 5.4), PISTON, group="boom")
    arm(f, shoulder, elbow, (wx, wy), "boom", w=(4.6, 3.8, 3.2))

    # the earthing shoe: a housing under a skirt, the two prongs hanging out
    # of it with the arc standing in the gap between them
    housing = space.geometry.poly(
        [(wx - 6, wy - 5), (wx + 5, wy - 4), (wx + 5, wy + 4), (wx - 6, wy + 3)],
        normal=(0.1, -0.35, 1),
        bulge=0.7,
    )
    f.draw(housing, PLATE, group="shoe")
    f.polygon(
        [(wx - 4, wy - 5), (wx + 1, wy - 4), (wx + 1, wy - 1), (wx - 4, wy - 2)],
        HAZARD,
        group="shoe",
        clip=housing.mask,
        lines=False,
    )
    f.polygon(
        [(wx - 5, wy + 2), (wx + 6, wy + 3), (wx + 5, wy + 9), (wx - 4, wy + 8)],
        STEEL_DEEP,
        bulge=0.6,
        group="skirt_shoe",
    )
    tips = [(wx - 2, wy + 12), (wx + 3, wy + 12)]
    for i, tip in enumerate(tips):
        f.capsule((tip[0], wy + 6), tip, 2.2, PISTON, end_radius=1.2, group=f"prong{i}")
    gap = ((tips[0][0] + tips[1][0]) / 2, tips[0][1] + 1)
    deck = space.ground - 1

    # what it is doing to the floor, which is the whole of this machine: the
    # shoe marks the deck out, then earths into it and leaves it live
    if hot > 0.4:
        k = (hot - 0.4) / 0.6
        mark = ARC_HALO if k > 0.6 else ARC_FAINT
        f.capsule((gap[0] - 20, deck), (gap[0] + 20, deck), 0.6, mark, group="mark")
        for dx in (-18, -6, 6, 18):
            f.capsule(
                (gap[0] + dx, deck),
                (gap[0] + dx, deck - 2 - 3 * k),
                0.6,
                mark,
                group="mark",
            )
    if 0.55 < hot < 0.96:
        zap(f, tips[0], tips[1], seed * 13, jag=1.6, segs=3, faint=hot < 0.75)
    if hot > 0.8:
        crackle(f, gap, 4.0 * hot, seed * 3, n=2, faint=hot < 0.92)
    if t >= 0.86:
        burst = min(1.0, (t - 0.86) / 0.06)
        live = min(1.0, (t - 0.86) / 0.12)
        half = 8 + 20 * live
        f.capsule(
            (gap[0] - half, deck), (gap[0] + half, deck), 2.8, ARC_HALO, group="live"
        )
        f.capsule(
            (gap[0] - half * 0.8, deck),
            (gap[0] + half * 0.8, deck),
            1.4,
            ARC,
            group="live",
        )
        # the fence it stands up out of the deck, arcs licking off the strip
        for j in range(3):
            x = gap[0] - half * 0.7 + half * 0.7 * j
            zap(
                f,
                (x, deck),
                (x + 2, deck - 7 - 5 * (j % 2)),
                seed * 11 + j,
                jag=2.0,
                segs=3,
            )
        if burst < 1.0:
            f.ellipse(
                gap,
                (3.0 + 4.0 * (1 - burst), 3.0 + 4.0 * (1 - burst)),
                FLASH,
                group="flash",
            )
            zap(f, gap, (gap[0], deck), seed * 29, jag=2.5, segs=4)
    return f
