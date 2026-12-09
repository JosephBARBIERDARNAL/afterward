"""M — The Wireframe Peddler (after G).

A projection that never finished rendering: a tall figure in a long coat
and a wide-brimmed hat, drawn only as the low-poly wireframe of its model,
mint lines and bright vertices with nothing filled in. Around its waist
three amber cards orbit, each one a thing for sale.

G is a filled shell of light; this is the skeleton of one, all line and no
surface, and the orbiting cards make a wide moving ring no other design has.

Idle: the cards circle, passing in front of and behind it; a bright scan
line sweeps down the model, lighting the edges it crosses; the near hand
presents the card coming round, and the head turns to follow it.
"""

from __future__ import annotations

import math

from art.motion import wave
from tinyworld import Canvas, Material, Style

from .palette import (
    AMBER,
    AMBER_DIM,
    AMBER_EDGE,
    AMBER_INK,
    CERAMIC,
    HOLO_DIM,
    MINT_DOT,
    OUTLINE,
    POLY,
    RIM,
    RIM_STRENGTH,
)
from .space import space

TITLE = "The Wireframe Peddler"
HEIGHT_H = 2.0
FRAMES = 48
FPS = 12

LINE = Material(["#2fb88c"], emissive=True)
LINE_HOT = Material(["#c8fff0"], emissive=True)
VERTEX = Material(["#8cf5d2"], emissive=True)
CARD = Material(["#6a3a0c"], emissive=True)


def model(t: float):
    """The figure's vertices and edges, posed for phase t."""
    turn = round(1.5 * wave(t, 1, 0.1))
    present = 0.5 + 0.5 * wave(t, 1, -0.05)
    v = {
        # the hat: brim and crown
        "b0": (62 + turn, 44),
        "b1": (98 + turn, 42),
        "c0": (70 + turn, 44),
        "c1": (90 + turn, 43),
        "c2": (72 + turn, 30),
        "c3": (88 + turn, 29),
        # the head
        "h0": (73 + turn, 47),
        "h1": (87 + turn, 46),
        "h2": (75 + turn, 58),
        "h3": (85 + turn, 58),
        "h4": (80 + turn, 61),
        # shoulders, chest, waist
        "s0": (66, 66),
        "s1": (94, 65),
        "n": (80, 64),
        "ch": (80, 82),
        "w0": (70, 100),
        "w1": (90, 100),
        # the coat's hem
        "m0": (60, 146),
        "m1": (72, 148),
        "m2": (88, 148),
        "m3": (100, 146),
        # legs below it
        "k0": (74, 158),
        "k1": (86, 158),
        # the far arm hanging, the near arm presenting
        "fe": (98, 86),
        "fh": (97, 104),
        "ne": (60, 82 - 4 * present),
        "nh": (48 - 2 * present, 76 - 8 * present),
    }
    edges = [
        ("b0", "b1"),
        ("c0", "c2"),
        ("c2", "c3"),
        ("c3", "c1"),
        ("c0", "c3"),
        ("h0", "h2"),
        ("h2", "h4"),
        ("h4", "h3"),
        ("h3", "h1"),
        ("h0", "h3"),
        ("h4", "n"),
        ("s0", "n"),
        ("n", "s1"),
        ("s0", "ch"),
        ("s1", "ch"),
        ("n", "ch"),
        ("s0", "w0"),
        ("s1", "w1"),
        ("ch", "w0"),
        ("ch", "w1"),
        ("w0", "w1"),
        ("w0", "m0"),
        ("w0", "m1"),
        ("w1", "m2"),
        ("w1", "m3"),
        ("w0", "m2"),
        ("m0", "m1"),
        ("m1", "m2"),
        ("m2", "m3"),
        ("m1", "k0"),
        ("m2", "k1"),
        ("s1", "fe"),
        ("fe", "fh"),
        ("s0", "ne"),
        ("ne", "nh"),
    ]
    return v, edges


def card(f, c, w, k, near):
    x, y = c
    hw = max(1.0, 6.0 * w)
    shape = space.geometry.poly(
        [(x - hw, y - 8), (x + hw, y - 8), (x + hw, y + 8), (x - hw, y + 8)]
    )
    f.draw(shape, CARD if near else AMBER_INK, group=f"card{k}")
    f.capsule(
        (x - hw, y - 8),
        (x + hw, y - 8),
        0.5,
        AMBER_EDGE if near else AMBER_DIM,
        group=f"card{k}_edge",
    )
    f.capsule(
        (x - hw, y + 8),
        (x + hw, y + 8),
        0.5,
        AMBER_EDGE if near else AMBER_DIM,
        group=f"card{k}_edge",
    )
    if hw > 3:
        # what is on it: a mark of the thing for sale
        icon = (
            [((0, -3), (0, 3)), ((-2, 0), (2, 0))]
            if k == 0
            else [((-2, -2), (2, 2)), ((-2, 2), (2, -2))]
            if k == 1
            else [((-2, 3), (0, -3)), ((0, -3), (2, 3))]
        )
        for a, z in icon:
            f.capsule(
                (x + a[0] * w, y + a[1]),
                (x + z[0] * w, y + z[1]),
                0.5,
                AMBER if near else AMBER_DIM,
                group=f"card{k}_icon",
            )


def frame(t: float) -> Canvas:
    f = Canvas(
        size=space.size,
        style=Style(rim=RIM, rim_strength=RIM_STRENGTH, outline=OUTLINE),
    )

    # --- the floor ring that throws it ----------------------------------------
    f.ellipse((80, 156), (22.0, 3.6), POLY, group="ring")
    f.ellipse((80, 155), (17.0, 2.0), CERAMIC, group="ring_top")
    f.ellipse((80, 155), (12.0, 1.0), HOLO_DIM, group="ring_light")

    # --- the cards behind it ----------------------------------------------------
    cards = []
    for k in range(3):
        a = math.tau * (t + k / 3)
        cards.append(
            (
                (80 + 32 * math.cos(a), 108 + 5 * math.sin(a)),
                abs(math.sin(a)) * 0.6 + 0.4,
                k,
                math.sin(a) > 0,
            )
        )
    for c, w, k, near in cards:
        if not near:
            card(f, c, w, k, near)

    # --- the model ---------------------------------------------------------------------
    v, edges = model(t)
    scan_y = 26 + (t * 2 % 1.0) * 136
    for a, z in edges:
        pa, pz = v[a], v[z]
        hot = min(pa[1], pz[1]) - 2 <= scan_y <= max(pa[1], pz[1]) + 2
        f.capsule(pa, pz, 0.55, LINE_HOT if hot else LINE, group="wire")
    for name, p in v.items():
        f.pixels(
            [p, (p[0] + 1, p[1])] if abs(p[1] - scan_y) < 4 else [p],
            VERTEX,
            group="verts",
        )
    # the eyes, the only thing filled in
    hx = v["h0"][0]
    f.pixels(
        [(hx + 3, 52), (hx + 4, 52), (hx + 8, 52), (hx + 9, 52)], AMBER, group="eyes"
    )
    # the scan line itself, faint, across the model's width
    f.pixels(
        [(x, scan_y) for x in range(58, 102, 3)],
        Material(["#1a6e55"], emissive=True),
        group="scan",
    )

    # --- the cards in front ---------------------------------------------------------------
    for c, w, k, near in cards:
        if near:
            card(f, c, w, k, near)
    if wave(t, 1, -0.05) > 0.95:
        f.pixels(
            [(v["nh"][0] - 3, v["nh"][1] - 4), (v["nh"][0] + 2, v["nh"][1] - 6)],
            MINT_DOT,
            group="spark",
        )
    return f
