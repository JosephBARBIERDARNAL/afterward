"""J — The Hover Broker.

Someone from much further away: a small round alien of warm amber gel, with
a lit nucleus floating inside it and two large, gentle eyes, sitting in a
hovering pod chair it never gets out of. A ceramic collar rings its neck so
it can breathe the city's air. Four short tentacles: two on the chair's arm
console, two holding a mint data-slate it reads its prices from.

The only design that is round, soft and lit from inside, sitting in a
machine: an egg in a cup, hovering. Nothing that fights is built like it.

Idle: the pod bobs on its thruster, whose flame flickers; the gel body
wobbles and settles a beat behind the pod, its nucleus drifting; the
tentacles tap at the console, whose lights answer; it blinks slowly and the
slate's rows scroll.
"""

from __future__ import annotations

import math

from art.motion import pulse, wave
from tinyworld import Canvas, Material, Style

from .palette import (
    AMBER,
    AMBER_DIM,
    CERAMIC,
    CERAMIC_DEEP,
    GEL,
    GLASS,
    HOLO,
    HOLO_DIM,
    MINT_DOT,
    OUTLINE,
    POLY,
    RIM,
    RIM_STRENGTH,
    SHADOW,
    THRUST,
    VOID,
)
from .space import space

TITLE = "The Hover Broker"
HEIGHT_H = 1.6
FRAMES = 48
FPS = 12

NUCLEUS = Material(["#ff9c2e", "#ffd27a", "#fff2c8"], emissive=True)
GEL_DEEP = Material(["#3a2006", "#5e380c", "#8a5616", "#b47420"], line="#1c0f03")


def frame(t: float) -> Canvas:
    f = Canvas(
        size=space.size,
        style=Style(rim=RIM, rim_strength=RIM_STRENGTH, outline=OUTLINE),
    )
    b = round(3.0 * wave(t, 1))  # the pod's bob
    lag = 3.0 * wave(t, 1, -0.1)  # the gel follows a beat late
    squash = 0.06 * wave(t, 2, -0.1)
    blink = pulse(t, 0.55, 0.035) > 0
    tap = [pulse((t * 4 + k * 0.5) % 1.0, 0.5, 0.18) for k in range(2)]

    # --- the shadow and the thruster ---------------------------------------------
    f.ellipse(
        (84, 157),
        (16 - b * 0.7, 2.2),
        SHADOW,
        group="shadow",
        lines=False,
        outline=False,
    )
    fl = 1 + 0.25 * wave(t, 6) + 0.15 * wave(t, 11, 0.3)
    f.ellipse((84, 141 + b + 4 * fl), (4.0, 6.0 * fl), THRUST, group="thrust")
    for k in range(3):
        v = (t * 4 + k / 3) % 1.0
        f.pixels(
            [(84 + (k - 1) * 3, 146 + b + v * 10)],
            AMBER if v < 0.5 else AMBER_DIM,
            group=f"spark{k}",
        )

    # --- the pod chair -------------------------------------------------------------------
    f.capsule(
        (96, 132 + b),
        (106, 92 + b),
        5.0,
        CERAMIC_DEEP,
        end_radius=4.0,
        group="backrest",
    )
    f.capsule((104, 100 + b), (106, 94 + b), 1.4, HOLO_DIM, group="backrest_light")
    # a saucer: a shallow dome under a wide rim
    f.ellipse((84, 128 + b), (17.0, 10.0), CERAMIC_DEEP, group="pod_belly")
    f.capsule(
        (70, 130 + b), (98, 130 + b), 0.7, HOLO_DIM, group="pod_belly", lines=False
    )
    f.ellipse((84, 138 + b), (6.0, 2.6), POLY, group="nozzle")
    f.ellipse((84, 121 + b), (30.0, 6.0), CERAMIC, group="pod_rim")
    lit = int(t * 8) % 4
    for k in range(4):
        f.pixels(
            [(62 + k * 14, 123 + b), (63 + k * 14, 123 + b)],
            HOLO if k == lit else HOLO_DIM,
            group=f"rim_light{k}",
        )

    # --- the gel body ---------------------------------------------------------------------
    gx, gy = 84 + round(lag * 0.3), 98 + b + round(lag * 0.4)
    rx, ry = 17.0 * (1 + squash), 18.0 * (1 - squash)
    body = space.geometry.ellipse((gx, gy), rx, ry)
    f.draw(body, GEL, group="gel")
    # the nucleus, drifting inside
    nx = gx + 5 + 2 * math.cos(math.tau * t)
    ny = gy + 5 + 2 * math.sin(math.tau * 2 * t)
    f.ellipse((nx, ny), (3.4, 3.0), NUCLEUS, group="nucleus", clip=body.mask)
    for k, (dx, dy) in enumerate(((-8, 8), (9, -2), (-2, 12))):
        f.pixels(
            [(gx + dx + round(wave(t, 1, k * 0.3)), gy + dy)],
            Material(["#ffe7b0"], emissive=True),
            group=f"mote{k}",
            clip=body.mask,
        )
    # eyes: big, dark, gentle; slow blink
    for ex in (gx - 10, gx + 1):
        ey = gy - 4
        if blink:
            f.capsule(
                (ex - 3, ey + 1),
                (ex + 3, ey + 1),
                0.8,
                GEL_DEEP,
                group="eyes",
                lines=False,
            )
        else:
            f.ellipse((ex, ey + 0.5), (3.2, 4.4), VOID, group="eyes", lines=False)
            f.pixels(
                [
                    (ex - 1, ey - 2),
                    (ex, ey - 2),
                    (ex - 1, ey - 1),
                    (ex, ey - 1),
                    (ex + 1, ey + 2),
                ],
                Material(["#fff2c8"]),
                group="eye_glint",
                lines=False,
                outline=False,
            )
    f.pixels(
        [
            (gx - 7, gy + 5),
            (gx - 6, gy + 6),
            (gx - 5, gy + 6),
            (gx - 4, gy + 6),
            (gx - 3, gy + 5),
        ],
        GEL_DEEP,
        group="mouth",
        lines=False,
    )
    # the breathing collar
    f.ellipse((gx + 1, gy + 16), (15.0, 3.6), CERAMIC, group="collar")
    f.pixels(
        [(gx - 8, gy + 16), (gx - 4, gy + 17), (gx + 4, gy + 17)],
        HOLO,
        group="collar_lights",
    )
    f.capsule((gx + 10, gy - 14), (gx + 15, gy - 22), 0.8, GLASS, group="tube")
    f.ellipse((gx + 15, gy - 23), (2.0, 2.0), CERAMIC, group="tube")

    # --- the console on the chair's arm, two tentacles tapping it -----------------------------
    cx, cy = 58, 116 + b
    f.polygon(
        [(cx - 8, cy - 2), (cx + 8, cy - 4), (cx + 8, cy + 3), (cx - 8, cy + 4)],
        POLY,
        bulge=0.3,
        group="console",
    )
    for k in range(3):
        on = tap[k % 2] > 0.6 and k != 2 or (k == 2 and int(t * 6) % 2)
        f.pixels(
            [(cx - 5 + k * 5, cy), (cx - 4 + k * 5, cy)],
            AMBER if on else AMBER_DIM,
            group=f"key{k}",
        )
    for k, base in enumerate(((gx - 12, gy + 8), (gx - 6, gy + 12))):
        tip = (cx - 4 + k * 6, cy - 2 - round(3 * (1 - tap[k])))
        mid = ((base[0] + tip[0]) / 2 - 2, (base[1] + tip[1]) / 2 + 1)
        f.capsule(base, mid, 2.4, GEL, end_radius=1.8, group=f"tent{k}")
        f.capsule(mid, tip, 1.8, GEL, end_radius=1.2, group=f"tent{k}")

    # --- the data-slate held up in the other two -------------------------------------------------
    sx, sy = gx + 18, gy + 2
    slate = space.geometry.poly(
        [(sx - 5, sy - 10), (sx + 6, sy - 9), (sx + 6, sy + 6), (sx - 5, sy + 5)]
    )
    f.draw(slate, POLY, group="slate")
    screen = space.geometry.poly(
        [(sx - 3, sy - 8), (sx + 4, sy - 7), (sx + 4, sy + 4), (sx - 3, sy + 3)]
    )
    f.draw(screen, HOLO_DIM, group="slate_screen")
    scroll = int(t * 12) % 3
    for k in range(4):
        y = sy - 7 + k * 3 + scroll
        f.capsule(
            (sx - 2, y),
            (sx - 2 + (3, 5, 2, 4)[(k + int(t * 12) // 3) % 4], y),
            0.5,
            HOLO,
            group="slate_rows",
            clip=screen.mask,
        )
    for k, base in enumerate(((gx + 12, gy + 6), (gx + 14, gy + 10))):
        grip = (sx - 4 + k * 8, sy + 4 - k * 6)
        f.capsule(base, grip, 2.0, GEL, end_radius=1.4, group=f"hold{k}")
    if pulse(t, 0.3, 0.04) > 0:
        f.pixels([(sx + 7, sy - 12), (sx + 9, sy - 10)], MINT_DOT, group="ping")
    return f
