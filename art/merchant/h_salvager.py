"""H — The Salvager.

A person, the only living human-shaped thing in the game besides the hero:
a stout scavenger in a padded orange vacuum suit, a round glass helmet with
a tired, kind face inside it, and a heavy salvage pack with a little crane
arm reaching up over their shoulder, still holding the last thing they
found. A slate in one gloved hand is the shop's ledger.

Bulky and bright where the hero is lean and dark, with a face you can see:
the warmest, plainest read of "someone to talk to".

Idle: they breathe, and their breath fogs the helmet glass and clears; they
tap at the slate and its rows scroll; the crane arm bobs the crate it holds,
swinging it gently on its hook; the helmet's beacon blinks.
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
    GLASS,
    HOLO,
    HOLO_DIM,
    MINT_DOT,
    OUTLINE,
    POLY,
    RIM,
    RIM_STRENGTH,
    SKIN,
    SUIT,
    VOID,
)
from .space import space

TITLE = "The Salvager"
HEIGHT_H = 1.85
FRAMES = 48
FPS = 12

FOG = Material(["#9fb3bd"], rim=False, ambient=1.0, dither=0)
HAIR = Material(["#1e1612", "#33261e", "#4a382c"], line="#0e0a08")


def frame(t: float) -> Canvas:
    f = Canvas(
        size=space.size,
        style=Style(rim=RIM, rim_strength=RIM_STRENGTH, outline=OUTLINE),
    )
    b = round(1.0 * wave(t, 2, 0.25))  # breathing
    fog = max(0.0, wave(t, 2, 0.0))  # breath out fogs the glass
    tap = pulse((t * 4) % 1.0, 0.5, 0.2)
    lift = 3 * wave(t, 1)  # the crane arm's slow bob
    swing = 0.25 * wave(t, 1, 0.22)

    # --- the crane arm over the shoulder, and its crate -----------------------
    base = (96, 82 + b)
    elbow = (104, 50 + b + lift * 0.4)
    tip = (78, 34 + b + lift)
    f.capsule(base, elbow, 2.6, CERAMIC_DEEP, end_radius=2.2, group="crane")
    f.ellipse(elbow, (2.8, 2.8), POLY, group="crane")
    f.capsule(elbow, tip, 2.2, CERAMIC_DEEP, end_radius=1.8, group="crane")
    f.capsule(
        (elbow[0] - 2, elbow[1] + 5),
        (tip[0] + 8, tip[1] + 4),
        0.8,
        POLY,
        group="crane",
        lines=False,
    )
    cord = 10.0
    cx = tip[0] - cord * math.sin(swing)
    cy = tip[1] + cord * math.cos(swing)
    f.capsule(tip, (cx, cy - 4), 0.5, POLY, group="cord", lines=False)
    crate = space.geometry.poly(
        [(cx - 6, cy - 4), (cx + 6, cy - 4), (cx + 6, cy + 7), (cx - 6, cy + 7)],
        bulge=0.3,
    )
    f.draw(crate, CERAMIC, group="crate")
    f.capsule(
        (cx - 6, cy + 1),
        (cx + 6, cy + 1),
        0.6,
        CERAMIC_DEEP,
        group="crate",
        clip=crate.mask,
        lines=False,
    )
    f.pixels(
        [(cx - 3, cy + 4), (cx - 2, cy + 4)],
        HOLO if int(t * 6) % 2 else HOLO_DIM,
        group="crate_lamp",
    )

    # --- the pack ------------------------------------------------------------------
    pack = space.geometry.poly(
        [(86, 78 + b), (110, 80 + b), (114, 120 + b), (90, 124 + b)],
        normal=(-0.2, -0.1, 1),
        bulge=0.5,
    )
    f.draw(pack, POLY, group="pack")
    f.polygon(
        [(106, 86 + b), (112, 86 + b), (114, 116 + b), (108, 116 + b)],
        SUIT,
        group="pack",
        clip=pack.mask,
        lines=False,
    )
    for k in range(3):
        f.pixels(
            [(96, 98 + b + k * 5), (97, 98 + b + k * 5)],
            AMBER if k == int(t * 3) % 3 else AMBER_DIM,
            group=f"pack_lamp{k}",
        )

    # --- legs and boots ---------------------------------------------------------------
    for x, mat, name in ((86, SUIT, "far_leg"), (72, SUIT, "near_leg")):
        f.capsule((x + 4, 124), (x, 148), 8.0, mat, end_radius=7.0, group=name)
        f.ellipse((x - 2, 138), (4.6, 3.6), CERAMIC_DEEP, group=f"{name}_pad")
        f.polygon(
            [(x - 11, 150), (x + 7, 150), (x + 8, 159), (x - 13, 159)],
            CERAMIC,
            bulge=0.5,
            group=f"{name}_boot",
        )

    # --- the suit's body ----------------------------------------------------------------
    body = space.geometry.ellipse((82, 106 + b), 20.0, 24.0)
    f.draw(body, SUIT, group="body")
    for y in (100, 112, 122):
        f.capsule(
            (60, y + b),
            (104, y + b + 1),
            0.7,
            Material(["#572a0a"]),
            group="body",
            clip=body.mask,
            lines=False,
        )
    plate = space.geometry.poly(
        [(70, 90 + b), (90, 90 + b), (92, 108 + b), (68, 108 + b)],
        normal=(-0.1, -0.2, 1),
        bulge=0.5,
    )
    f.draw(plate, CERAMIC, group="plate")
    f.pixels(
        [(74, 96 + b), (75, 96 + b), (78, 96 + b), (79, 96 + b)],
        HOLO,
        group="plate_lamps",
    )
    f.capsule(
        (70, 102 + b), (88, 102 + b), 0.6, CERAMIC_DEEP, group="plate", lines=False
    )
    f.capsule(
        (60, 124 + b),
        (104, 124 + b),
        2.6,
        POLY,
        group="belt",
        clip=space.geometry.ellipse((82, 106 + b), 21.0, 25.0).mask,
    )

    # --- the far arm, behind the slate ----------------------------------------------------
    f.capsule((92, 92 + b), (82, 112 + b), 6.0, SUIT, end_radius=5.4, group="far_arm")
    f.capsule((82, 112 + b), (64, 110 + b), 5.4, SUIT, end_radius=5.0, group="far_arm")
    f.ellipse((62, 110 + b), (4.6, 4.2), CERAMIC, group="far_glove")

    # --- the slate, its rows scrolling ---------------------------------------------------------
    sx, sy = 56, 101 + b
    slate = space.geometry.poly(
        [(sx - 8, sy - 6), (sx + 6, sy - 9), (sx + 8, sy + 5), (sx - 6, sy + 8)]
    )
    f.draw(slate, POLY, group="slate")
    screen = space.geometry.poly(
        [(sx - 6, sy - 4), (sx + 4, sy - 7), (sx + 6, sy + 3), (sx - 4, sy + 6)]
    )
    f.draw(screen, HOLO_DIM, group="slate_screen")
    scroll = int(t * 16) % 3
    for k in range(4):
        y = sy - 4 + k * 3 + scroll - 1
        w = (7, 4, 6, 3)[(k + int(t * 16) // 3) % 4]
        f.capsule(
            (sx - 4, y),
            (sx - 4 + w, y - 1),
            0.5,
            HOLO,
            group="slate_rows",
            clip=screen.mask,
        )

    # --- the helmet -----------------------------------------------------------------------------
    hx, hy = 76, 70 + b
    f.ellipse((hx + 2, hy + 14), (13.0, 4.0), CERAMIC, group="collar")
    f.ellipse((hx + 1, hy + 2), (8.0, 9.0), SKIN, group="head")
    f.ellipse((hx + 3, hy - 5), (8.0, 4.5), HAIR, group="hair")
    blink = pulse(t, 0.42, 0.025) > 0
    for ex in (hx - 4, hx + 1):
        f.pixels(
            [(ex, hy + 1)] if blink else [(ex, hy), (ex, hy + 1)], VOID, group="face"
        )
    f.capsule(
        (hx - 3, hy + 6),
        (hx, hy + 6),
        0.5,
        Material(["#6a4030"]),
        group="face",
        lines=False,
    )
    glass = space.geometry.ellipse((hx + 1, hy), 14.0, 14.0)
    f.draw(
        glass,
        GLASS,
        group="glass",
        clip=~f.alpha
        | (f.group == f._groups["head"])
        | (f.group == f._groups["hair"])
        | (f.group == f._groups["face"]),
    )
    # the head is seen through the glass: draw it again on top, tinted by nothing
    f.ellipse((hx + 1, hy + 2), (8.0, 9.0), SKIN, group="head2")
    f.ellipse((hx + 3, hy - 5), (8.0, 4.5), HAIR, group="hair2")
    for ex in (hx - 4, hx + 1):
        f.pixels(
            [(ex, hy + 1)] if blink else [(ex, hy), (ex, hy + 1)], VOID, group="face2"
        )
    f.capsule(
        (hx - 3, hy + 6),
        (hx, hy + 6),
        0.5,
        Material(["#6a4030"]),
        group="face2",
        lines=False,
    )
    f.pixels(
        [(hx - 8, hy - 7), (hx - 7, hy - 8), (hx - 9, hy - 5), (hx - 6, hy - 9)],
        Material(["#e8fff6"]),
        group="glint",
        lines=False,
        outline=False,
    )
    if fog > 0.2:
        r = 2 + 3 * fog
        f.ellipse(
            (hx - 7, hy + 6),
            (r, r * 0.7),
            FOG,
            group="fog",
            lines=False,
            outline=False,
            clip=glass.mask,
        )
    f.capsule((hx + 12, hy - 8), (hx + 16, hy - 16), 0.7, POLY, group="antenna")
    f.pixels(
        [(hx + 16, hy - 17), (hx + 17, hy - 17)],
        AMBER if pulse(t, 0.0, 0.12) > 0 or pulse(t, 0.5, 0.12) > 0 else AMBER_DIM,
        group="beacon",
    )

    # --- the near arm, tapping the slate ---------------------------------------------------------
    tip_ = (sx + 1 - tap, sy - 1 - 3 * tap)
    f.capsule((70, 92 + b), (66, 112 + b), 6.2, SUIT, end_radius=5.6, group="near_arm")
    f.capsule(
        (66, 112 + b),
        (tip_[0] + 3, tip_[1] + 4),
        5.6,
        SUIT,
        end_radius=4.8,
        group="near_arm",
    )
    f.ellipse((tip_[0] + 2, tip_[1] + 3), (4.6, 4.2), CERAMIC, group="near_glove")
    f.capsule((tip_[0] + 1, tip_[1] + 1), tip_, 1.2, CERAMIC, group="finger")
    if tap > 0.8:
        f.pixels([tip_], MINT_DOT, group="touch")
    return f
