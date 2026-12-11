"""I — The Bellow, a Lantern Marsh boss concept.

The marsh itself, sat up. A toad the width of a room's middle, so heavy it
has settled into the mud it squats in, with reeds grown out of its back and
a marsh-light caught at the tip of each. Its throat is the chapter's one
lantern that is alive: it fills with jade light before every attack and
lets it out as sound, as a wave along the water, as shot.

Low and wide where the Lamplighter and the Heron stand tall: what a player
jumps over and what they jump onto.
"""

from __future__ import annotations

from art.motion import ease_wave, pulse, smooth, wave
from tinyworld import Canvas, Style

from .palette import (
    CHALK,
    HIDE,
    JADE,
    JADE_DIM,
    JADE_HOT,
    OUTLINE,
    RIM,
    RIM_STRENGTH,
    SHADE,
    SHADE_DEEP,
    SHADE_THIN,
    VOID,
    lit,
)
from .space import space

TITLE = "The Bellow"
HEIGHT_H = 2.3
CELL = 256
CLIPS = {"idle": (48, 12.0, True)}
FRAMES, FPS = CLIPS["idle"][:2]
FLOOR = 255


def draw(t: float) -> Canvas:
    f = Canvas(
        size=space.size,
        style=Style(rim=RIM, rim_strength=RIM_STRENGTH, outline=OUTLINE),
    )
    # Two croaks a loop, the second fuller: the sac swells, holds, empties.
    sac = 0.55 * smooth(pulse(t, 0.25, 0.14)) + 1.0 * smooth(pulse(t, 0.7, 0.16))
    breath = ease_wave(t, 1)
    rise = 2.0 * breath + 3.0 * sac
    blink = pulse(t, 0.45, 0.025) > 0.2

    # --- the far legs ---------------------------------------------------------------
    f.ellipse((64, 224 - rise * 0.2), (26.0, 24.0), SHADE_DEEP, group="farhaunch")
    f.ribbon(
        [(182, 214 - rise * 0.4), (190, 250)], [8.0, 6.0], SHADE_DEEP, group="farfore"
    )

    # --- reeds off the back, each with a marsh-light at its tip ----------------------------
    for i, (x, h, ph) in enumerate(
        (
            (84, 76, 0.0),
            (100, 100, 0.2),
            (114, 64, 0.45),
            (128, 88, 0.7),
            (72, 52, 0.85),
        )
    ):
        root = (x, 168 - rise + (i % 2) * 4)
        sway = 6.0 * wave(t, 1, ph)
        top = (x - 10 + sway, root[1] - h)
        f.ribbon(
            [root, (x - 4 + sway * 0.4, root[1] - h * 0.5), top],
            [2.6, 1.8, 1.0],
            SHADE_THIN,
            group=f"reed{i}",
        )
        level = 0.4 + 0.5 * smooth(pulse(t, (ph + 0.3) % 1, 0.18))
        f.ellipse(top, (2.6, 3.2), lit(level), group=f"wisp{i}")

    # --- the body: settled into the mud -------------------------------------------------
    f.ellipse((116, 206 - rise * 0.6), (76.0, 50.0), HIDE, rotation=-0.06, group="body")
    f.ellipse((92, 182 - rise * 0.8), (46.0, 30.0), HIDE, rotation=-0.25, group="body")
    # warts: a few raised bumps along the back, catching the rim
    for i, (x, y, r) in enumerate(
        ((70, 180, 5), (92, 164, 6), (118, 166, 4), (58, 200, 4), (104, 176, 3))
    ):
        f.ellipse((x, y - rise * 0.8), (r, r * 0.8), SHADE, group=f"wart{i}")
    # the near haunch, folded under it
    f.ellipse((74, 226 - rise * 0.2), (34.0, 28.0), HIDE, rotation=0.2, group="haunch")
    f.polygon(
        [(52, 252), (98, 246), (112, FLOOR), (46, FLOOR)], SHADE, group="hindfoot"
    )

    # --- the head: one with the body, eyes up on top --------------------------------------
    head = (170, 190 - rise)
    f.ellipse(head, (40.0, 28.0), HIDE, rotation=0.1, group="head")
    # the mouth: a long line that does not stop
    f.ribbon(
        [(136, 198 - rise), (166, 204 - rise), (206, 198 - rise)],
        [1.6, 2.0, 1.4],
        VOID,
        group="mouth",
        outline=False,
    )
    # the throat sac, under the jaw: the chapter's lantern, alive
    if sac > 0.02:
        r = 8.0 + 18.0 * sac
        c = (192, 212 - rise * 0.4 + r * 0.3)
        f.ellipse(c, (r * 1.1, r * 0.85), JADE_DIM, group="sac")
        f.ellipse((c[0] + 2, c[1] - 1), (r * 0.8, r * 0.6), JADE, group="sac")
        if sac > 0.7:
            f.ellipse((c[0] + 4, c[1] - 3), (r * 0.3, r * 0.22), JADE_HOT, group="sac")
    else:
        f.ellipse((192, 214 - rise * 0.4), (10.0, 5.0), HIDE, group="sac")
    # eyes: two bumps on the brow with chalk in them, the near one larger
    for (x, y, r), grp in (((154, 166, 9.0), "eyefar"), ((178, 170, 11.0), "eyenear")):
        f.ellipse((x, y - rise), (r, r * 0.8), SHADE, group=grp)
        if blink:
            f.ribbon(
                [(x - r * 0.6, y - rise), (x + r * 0.6, y - rise)],
                [1.2, 1.2],
                VOID,
                group=grp + "l",
                outline=False,
            )
        else:
            f.ellipse(
                (x + 1, y - rise),
                (r * 0.62, r * 0.5),
                CHALK,
                group=grp + "w",
                lines=False,
                outline=False,
            )
            f.ellipse(
                (x + 3, y - rise),
                (r * 0.18, r * 0.44),
                VOID,
                group=grp + "p",
                lines=False,
                outline=False,
            )

    # --- the near forelimb, splayed in the mud ------------------------------------------------
    f.ribbon(
        [(160, 214 - rise * 0.5), (166, 236), (170, 251)],
        [10.0, 7.0, 6.0],
        SHADE,
        group="fore",
    )
    for dx in (-10, 2, 14):
        f.ribbon([(170, 251), (170 + dx, FLOOR)], [3.0, 1.6], SHADE, group="fingers")
    return f


def frame(t: float) -> Canvas:
    return draw(t % 1.0)
