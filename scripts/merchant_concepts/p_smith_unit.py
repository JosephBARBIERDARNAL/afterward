"""P — The Smith Unit (after I).

A heavy, broad-shouldered android, all plate and piston, at a floating
anvil: a black block held up off the floor by a mint field between two
emitters. On it a blade glows white-hot. One arm is a hammer; the other
holds the blade with tongs. Its head is small and low between its
shoulders, a single amber slit for a visor.

I is a slender maker with a beam; this one is massive and makes by force.
Its silhouette is a wedge, wide at the shoulders, and the hammer raised
over its head is its tallest point.

Idle: it raises the hammer and brings it down, three strikes a loop; each
blow throws sparks, dips its body, and flares the blade hot before it
cools a little. Between the second and third it turns the blade over.
"""

from __future__ import annotations

import math

from palette import (
    AMBER,
    AMBER_RAMP,
    CERAMIC,
    CERAMIC_DEEP,
    GOLD_GLINT,
    HOLO,
    HOLO_DIM,
    OUTLINE,
    POLY,
    RIM,
    RIM_STRENGTH,
    SAFFRON,
    VOID,
    WHITE_HOT,
)
from rig import Frame, Mat, capsule, dots, ellipse, poly, wave

TITLE = "The Smith Unit"
HEIGHT_H = 1.9
FRAMES = 48
FPS = 14

STRIKES = (0.18, 0.48, 0.82)
BLADE_COOL = Mat(["#7a2c06", "#c4520e", "#ff8a2a"], emissive=True)


def hammer_phase(t):
    """How high the hammer is (1 raised, 0 down on the blade) and how long
    ago the last strike landed (in loops)."""
    since = min(((t - s) % 1.0) for s in STRIKES)
    until = min(((s - t) % 1.0) for s in STRIKES)
    if until < 0.09:  # coming down fast
        h = (until / 0.09) ** 0.6
    elif since < 0.04:  # resting on the blow
        h = 0.0
    else:  # lifting slowly
        h = min(1.0, (since - 0.04) / 0.12)
    return h, since


def frame(t: float) -> Frame:
    f = Frame(rim_color=RIM, rim_strength=RIM_STRENGTH, outline=OUTLINE)
    h, since = hammer_phase(t)
    impact = since < 0.03
    dip = 2 if impact else 0
    heat = max(0.0, 1 - since / 0.2)
    flipped = STRIKES[1] + 0.12 < t < STRIKES[2]
    breath = round(0.6 * wave(t, 1))

    # --- the anvil and its field --------------------------------------------------
    ax, ay = 52, 122  # the anvil's top centre
    for x in (40, 64):
        f.draw(poly([(x - 5, 159), (x + 5, 159), (x + 4, 154), (x - 4, 154)], bulge=0.4), POLY, group=f"emitter{x}")
        f.draw(ellipse((x, 153), 3.6, 1.4), HOLO, group=f"emitter{x}_light")
    for k in range(4):
        u = (t * 3 + k / 4) % 1.0
        y = 152 - u * 18
        f.draw(capsule((38 + k % 2 * 2, y), (66 - k % 2 * 2, y), 0.5), HOLO_DIM, group=f"field{k}")
    hover = round(wave(t, 1, 0.3)) + (1 if impact else 0)
    anvil = poly([(ax - 18, ay + hover), (ax + 18, ay + hover), (ax + 12, ay + 8 + hover), (ax + 8, ay + 18 + hover), (ax - 8, ay + 18 + hover), (ax - 12, ay + 8 + hover)], normal=(0, -0.3, 1), bulge=0.4)
    f.draw(anvil, POLY, group="anvil")
    f.draw(capsule((ax - 18, ay + hover), (ax + 18, ay + hover), 1.4), CERAMIC_DEEP, group="anvil_top")

    # --- the blade on it ---------------------------------------------------------------
    by = ay - 2 + hover
    blade = poly([(ax - 16, by), (ax + 6, by - 2 if not flipped else by - 1), (ax + 10, by), (ax + 6, by + 1), (ax - 16, by + 1)])
    hot_mat = WHITE_HOT if heat > 0.8 else AMBER_RAMP if heat > 0.3 else BLADE_COOL
    f.draw(blade, hot_mat, group="blade")
    f.draw(capsule((ax + 10, by), (ax + 18, by - 1), 1.0), POLY, group="tang")

    # --- the body ---------------------------------------------------------------------
    cy = 96 + dip + breath
    for x, mat, name in ((106, POLY, "far_leg"), (92, CERAMIC_DEEP, "near_leg")):
        f.draw(capsule((x, cy + 30), (x - 2, 142), 6.4, 5.4), mat, group=name)
        f.draw(ellipse((x - 2, 142), 5.0, 4.4), POLY, group=name)
        f.draw(capsule((x - 2, 142), (x, 154), 5.0, 4.4), mat, group=name)
        f.draw(poly([(x - 9, 153), (x + 6, 153), (x + 7, 159), (x - 11, 159)], bulge=0.5), CERAMIC_DEEP, group=f"{name}_foot")
    f.draw(poly([(88, cy + 22), (112, cy + 22), (114, cy + 34), (86, cy + 34)], bulge=0.5), POLY, group="hips")
    torso = poly([(84, cy + 26), (114, cy + 26), (124, cy - 6), (118, cy - 18), (80, cy - 18), (74, cy - 6)], normal=(-0.15, -0.25, 1), bulge=0.8)
    f.draw(torso, CERAMIC, group="torso")
    f.draw(poly([(90, cy - 8), (108, cy - 8), (106, cy + 12), (92, cy + 12)]), CERAMIC_DEEP, group="torso", clip=torso.mask, lines=False)
    f.draw(ellipse((99, cy + 2), 4.0, 4.0), AMBER_RAMP if heat > 0.3 else AMBER, group="core")
    f.draw(capsule((76, cy - 12), (122, cy - 12), 1.4), SAFFRON, group="torso", clip=torso.mask, lines=False)
    # shoulders: two big plates
    f.draw(ellipse((80, cy - 14), 11.0, 9.0, rot=-0.3), CERAMIC, group="near_pauldron")
    f.draw(ellipse((118, cy - 14), 10.0, 8.0, rot=0.3), CERAMIC_DEEP, group="far_pauldron")
    # the head, low between them
    hx, hy = 96, cy - 24
    f.draw(poly([(hx - 9, hy - 6), (hx + 8, hy - 7), (hx + 10, hy + 6), (hx - 10, hy + 7)], normal=(-0.2, -0.3, 1), bulge=0.7), CERAMIC, group="head")
    f.draw(capsule((hx - 9, hy), (hx + 1, hy), 1.4), VOID, group="head", lines=False)
    lit = AMBER if not impact else Mat(["#fff0bc"], emissive=True)
    f.draw(capsule((hx - 8, hy), (hx - 1, hy), 0.6), lit, group="visor")

    # --- the tongs arm (far), holding the blade's tang -----------------------------------
    sh = (112, cy - 10)
    hand = (ax + 18, by - 2)
    el = (114, cy + 14)
    f.draw(capsule(sh, el, 5.0, 4.4), POLY, group="tong_arm")
    f.draw(capsule(el, (hand[0] + 4, hand[1] + 2), 4.4, 3.8), POLY, group="tong_arm")
    f.draw(capsule((hand[0] + 4, hand[1] + 2), hand, 1.0), CERAMIC_DEEP, group="tongs")

    # --- the hammer arm (near) -----------------------------------------------------------
    sh = (80, cy - 10)
    # the arm's angle: 0 straight down, pi/2 out to the left, pi overhead;
    # down on the blade at the blow, swung up and back over the head between
    rest = math.atan2(sh[0] - (ax - 2), (by - 6) - sh[1])
    a = rest + 2.0 * h
    up = (-math.sin(a), math.cos(a))
    reach = math.hypot(sh[0] - (ax - 2), (by - 6) - sh[1]) - 5
    el = (sh[0] + reach / 2 * up[0], sh[1] + reach / 2 * up[1])
    wr = (el[0] + reach / 2 * up[0], el[1] + reach / 2 * up[1])
    f.draw(capsule(sh, el, 6.0, 5.2), CERAMIC, group="hammer_arm")
    f.draw(ellipse(el, 4.4, 4.4), POLY, group="hammer_arm")
    f.draw(capsule(el, wr, 5.2, 5.6), CERAMIC, group="hammer_arm")
    # the hammer head across the end of the arm
    px, py = -up[1], up[0]
    hc = (wr[0] + 5 * up[0], wr[1] + 5 * up[1])
    head = poly([(hc[0] + 8 * px - 5 * up[0], hc[1] + 8 * py - 5 * up[1]), (hc[0] + 8 * px + 5 * up[0], hc[1] + 8 * py + 5 * up[1]), (hc[0] - 8 * px + 5 * up[0], hc[1] - 8 * py + 5 * up[1]), (hc[0] - 8 * px - 5 * up[0], hc[1] - 8 * py - 5 * up[1])], bulge=0.5)
    f.draw(head, POLY, group="hammer")
    f.draw(capsule((hc[0] - 8 * px, hc[1] - 8 * py), (hc[0] + 8 * px, hc[1] + 8 * py), 1.0), SAFFRON, group="hammer", lines=False)

    # --- the sparks of the blow ---------------------------------------------------------------
    if since < 0.12:
        k = since / 0.12
        for j in range(8):
            ang = math.pi + (j / 7) * math.pi  # fanning upward
            r = 4 + 20 * k * (0.6 + 0.4 * ((j * 37) % 5) / 5)
            x = ax - 4 + r * math.cos(ang)
            y = by - 2 + r * math.sin(ang) + 30 * k * k
            f.draw(dots([(x, y)] if k > 0.5 else [(x, y), (x + 1, y)]), GOLD_GLINT if j % 2 else AMBER, group=f"spark{j}")
    return f
