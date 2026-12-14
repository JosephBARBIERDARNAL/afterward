"""The way between two rooms: the gate in a room's outer wall, the sections of
the gangway past it, and the facade of the buildings it runs between.

The gate is locked by the smoke bloom's own flower: its petals turn, its light
goes from crimson to the chapter's glow, and the two leaves part along it. All
of it is drawn 48 px to the H, in the colour families the colorways shift
(`surfaces/colorways.yaml`): blue steel, green trim, cyan glow, crimson.
"""

import math
from pathlib import Path

import numpy as np
from PIL import Image

from art.paper import cut as cutouts

PX_PER_H = 48
GATE_W, GATE_H = 72, 144
GATE_FRAMES = 16
# Where the opening starts under the hood, and the floor it stands on.
LINTEL, FLOOR = 36, 132
SECTION_W, SECTION_H = 96, 128
DECK = 60
FACADE = 192
TAU = math.tau


def hx(*colors):
    return [tuple(int(c[i : i + 2], 16) for i in (1, 3, 5)) + (255,) for c in colors]


LINE = hx("#04060d")[0]
STEEL = hx("#0a0e1c", "#11172c", "#1a2242", "#26315c", "#37457c", "#5467a6", "#8a9dd6")
TRIM = hx("#0f3b2a", "#1a6543", "#2f9e5c", "#86e0a6")
GLOW = hx("#0b4c5a", "#13a3bb", "#40e4f0", "#dcffff")
WARM = hx("#4d1020", "#a51f3a", "#ff4d6a", "#ffd3d9")


def blank(w, h):
    return np.zeros((h, w, 4), np.uint8)


def rect(px, x0, y0, x1, y1, color):
    """Fills pixels `x0..x1` by `y0..y1`, the last ones left out."""
    h, w = px.shape[:2]
    px[max(0, y0) : max(0, min(h, y1)), max(0, x0) : max(0, min(w, x1))] = color


def plate(px, x0, y0, x1, y1, shade=2):
    """A bevelled plate, lit from the upper left."""
    rect(px, x0, y0, x1, y1, LINE)
    rect(px, x0 + 1, y0 + 1, x1 - 1, y1 - 1, STEEL[shade])
    rect(px, x0 + 1, y0 + 1, x1 - 1, y0 + 2, STEEL[shade + 2])
    rect(px, x0 + 1, y0 + 1, x0 + 2, y1 - 1, STEEL[shade + 1])
    rect(px, x1 - 2, y0 + 2, x1 - 1, y1 - 1, STEEL[shade - 1])
    rect(px, x0 + 1, y1 - 2, x1 - 1, y1 - 1, STEEL[shade - 1])


def bolt(px, x, y):
    rect(px, x, y, x + 2, y + 2, STEEL[1])
    rect(px, x, y, x + 1, y + 1, STEEL[6])


def smooth(a, b, x):
    k = min(1.0, max(0.0, (x - a) / (b - a)))
    return k * k * (3 - 2 * k)


def seam(x):
    """How far down the two leaves meet at `x`: a chevron under the flower."""
    return 86 + round(max(0, abs(x - 35.5) - 13) * 0.55)


def leaves(turn, power, light):
    """Both leaves shut, with the flower that locks them."""
    px = blank(GATE_W, GATE_H)
    rect(px, 15, LINTEL, 57, FLOOR, LINE)
    for y0, y1 in ((36, 55), (55, 74), (74, 99), (99, 116), (116, 132)):
        plate(px, 16, y0, 56, y1, 2)
        # Two sunken ribs either side of the conduit.
        for x in (21, 47):
            rect(px, x, y0 + 4, x + 4, y1 - 4, STEEL[0])
            rect(px, x + 3, y0 + 5, x + 4, y1 - 4, STEEL[4])
        bolt(px, 18, y0 + 3)
        bolt(px, 52, y0 + 3)
    # The conduit up the middle, its light running to the flower.
    rect(px, 32, LINTEL, 40, FLOOR, LINE)
    rect(px, 33, LINTEL, 39, FLOOR, STEEL[1])
    for y in range(LINTEL, FLOOR):
        near = 1 - abs(y - 86) / 50
        lv = 2 if near + power > 1.15 else 1 if near + power > 0.55 else 0
        rect(px, 35, y, 37, y + 1, light[lv])
    yy, xx = np.mgrid[0:GATE_H, 0:GATE_W].astype(float)
    dx, dy = xx - 35.5, yy - 86
    r, a = np.hypot(dx, dy), np.arctan2(dy, dx)
    # The ring the flower sits in.
    for reach, color in (
        (17.5, LINE),
        (16.5, STEEL[4]),
        (14.8, STEEL[2]),
        (13.4, LINE),
        (12.6, STEEL[0]),
    ):
        px[r < reach] = color
    lit = (r < 16.5) & (r > 14.8) & (dy + dx < -4)
    px[lit] = STEEL[6]
    # Five petals, each half in the light, half in its own shade.
    b = (a - math.pi / 2 + turn) % (TAU / 5) - TAU / 10
    rim = 4 + 8.6 * np.cos(b * 2.5) ** 0.7
    petal = (r < rim) & (r > 2.5)
    px[petal] = light[0]
    px[petal & (b < 0)] = light[1]
    px[petal & (r > rim - 1.2)] = light[2 if power > 0.45 else 1]
    px[r < 3.6 + power] = light[2]
    px[r < 2.0 + power] = light[3]
    return px


def frame_of_the_gate(px, light, power):
    """The hood over the opening, its two guide rails and its sill."""
    # The rails, thin enough to see the city between them.
    for x in (12, 57):
        rect(px, x, LINTEL, x + 3, FLOOR, LINE)
        rect(px, x + 1, LINTEL, x + 2, FLOOR, STEEL[3])
    hood = blank(GATE_W, GATE_H)
    for y in range(2, LINTEL + 2):
        # Chamfered at the top, stepped in at the bottom.
        cut = max(0, 13 - y) + (4 if y > 29 else 0)
        rect(hood, cut, y, GATE_W - cut, y + 1, STEEL[3 if y < 20 else 2])
    body = hood[..., 3] > 0
    for y in range(GATE_H):
        xs = np.flatnonzero(body[y])
        if len(xs):
            hood[y, xs[0]] = hood[y, xs[-1]] = LINE
            hood[y, xs[0] + 1] = STEEL[5]
            hood[y, xs[-1] - 1] = STEEL[1]
    rect(hood, 11, 2, 61, 3, LINE)
    rect(hood, 11, 3, 61, 4, STEEL[6])
    rect(hood, 4, 19, 68, 20, LINE)
    rect(hood, 4, 20, 68, 22, TRIM[2])
    rect(hood, 4, 20, 68, 21, TRIM[3])
    rect(hood, 4, 22, 68, 23, TRIM[0])
    rect(hood, 5, LINTEL + 1, 67, LINTEL + 2, LINE)
    for x in (16, 52):
        bolt(hood, x, 8)
    for x in range(8, 64, 8):
        rect(hood, x, 26, x + 4, 28, STEEL[0])
    # The lamp in the hood, said from across the room.
    plate(hood, 24, 7, 48, 17, 1)
    rect(hood, 26, 9, 46, 15, light[0])
    rect(hood, 27, 10, 45, 14, light[1])
    rect(hood, 30, 11, 42, 13, light[2])
    if power > 0.45:
        rect(hood, 28, 10, 44, 14, light[2])
        rect(hood, 31, 11, 41, 13, light[3])
    px[body] = hood[body]
    # The sill: its top is the floor.
    plate(px, 4, FLOOR, 68, GATE_H, 2)
    rect(px, 5, FLOOR, 67, FLOOR + 1, TRIM[3])
    rect(px, 5, FLOOR + 1, 67, FLOOR + 3, TRIM[2])
    for x in range(10, 62, 6):
        rect(px, x, FLOOR + 6, x + 3, FLOOR + 8, STEEL[0])


def gate(i):
    """Frame `i`, from locked to standing open."""
    t = i / (GATE_FRAMES - 1)
    turn = TAU / 5 * smooth(0.06, 0.36, t)
    power = 0.2 + 0.8 * smooth(0.1, 0.34, t)
    light = GLOW if t >= 0.18 else WARM
    shut = leaves(turn, power, light)
    apart = 2 * smooth(0.33, 0.4, t) + 54 * smooth(0.42, 0.96, t) ** 1.15
    up, down = round(apart), round(apart * 0.92)
    px = blank(GATE_W, GATE_H)
    if 0 < apart < 40:  # the light let out between them
        fade = 1 - apart / 40
        for x in range(16, 56):
            for y in range(seam(x) - up, seam(x) + down):
                edge = abs(x - 35.5) / 20
                alpha = round(230 * fade * (1 - edge**2 * 0.6))
                if LINTEL <= y < FLOOR and alpha > 0:
                    hot = GLOW[3] if edge < 0.45 * fade + 0.1 else GLOW[2]
                    px[y, x] = hot[:3] + (alpha,)
    for x in range(GATE_W):
        s = seam(x)
        for y in range(LINTEL, FLOOR):
            above, under = y + up, y - down
            if above < s and shut[above, x, 3]:
                px[y, x] = LINE if apart and above == s - 1 else shut[above, x]
            elif under >= s and under < FLOOR and shut[under, x, 3]:
                px[y, x] = LINE if apart and under == s else shut[under, x]
    frame_of_the_gate(px, light, power)
    return px


def line(px, x0, y0, x1, y1, color):
    n = int(max(abs(x1 - x0), abs(y1 - y0))) + 1
    for s in range(n + 1):
        x, y = round(x0 + (x1 - x0) * s / n), round(y0 + (y1 - y0) * s / n)
        if 0 <= x < px.shape[1] and 0 <= y < px.shape[0]:
            px[y, x] = color


def section():
    """One stretch of the gangway, two H long: rail, deck and truss."""
    px = blank(SECTION_W, SECTION_H)
    under = DECK + 16
    # The truss, an arch of fine struts under the deck.
    for x in range(SECTION_W):
        drop = round(18 + 20 * (2 * abs(x - 47.5) / SECTION_W) ** 2)
        rect(px, x, under + drop - 3, x + 1, under + drop, STEEL[3])
        rect(px, x, under + drop - 3, x + 1, under + drop - 2, STEEL[5])
        rect(px, x, under + drop, x + 1, under + drop + 1, LINE)
    for x in range(0, SECTION_W, 16):
        mid = round(18 + 20 * (2 * abs(x - 47.5) / SECTION_W) ** 2)
        nxt = round(18 + 20 * (2 * abs(x + 16 - 47.5) / SECTION_W) ** 2)
        rect(px, x, under, x + 2, under + mid - 2, STEEL[2])
        rect(px, x, under, x + 1, under + mid - 2, STEEL[3])
        line(px, x + 2, under + 1, x + 15, under + nxt - 4, STEEL[2])
        line(px, x + 2, under + mid - 4, x + 15, under + 1, STEEL[3])
    # The rail behind the runner: a post, its lamp, two slack cables.
    for low, dip, color in ((20, 5, STEEL[5]), (38, 3, STEEL[4])):
        for x in range(4, SECTION_W + 4):
            u = (x - 4) / SECTION_W
            y = round(low + dip * 4 * u * (1 - u))
            rect(px, x % SECTION_W, y, x % SECTION_W + 1, y + 1, color)
    plate(px, 2, 12, 8, DECK, 2)
    plate(px, 0, 4, 10, 14, 2)
    rect(px, 2, 6, 8, 12, GLOW[1])
    rect(px, 3, 7, 7, 11, GLOW[2])
    rect(px, 4, 8, 6, 10, GLOW[3])
    rect(px, 1, DECK - 5, 9, DECK, STEEL[1])
    # The deck: a lit lip, grating, and a beam with its running lights.
    rect(px, 0, DECK, SECTION_W, under, LINE)
    rect(px, 0, DECK, SECTION_W, DECK + 1, TRIM[3])
    rect(px, 0, DECK + 1, SECTION_W, DECK + 3, TRIM[2])
    rect(px, 0, DECK + 3, SECTION_W, DECK + 4, TRIM[0])
    rect(px, 0, DECK + 5, SECTION_W, under - 1, STEEL[2])
    rect(px, 0, DECK + 5, SECTION_W, DECK + 6, STEEL[4])
    rect(px, 0, under - 3, SECTION_W, under - 1, STEEL[1])
    for x in range(6, SECTION_W, 12):
        rect(px, x, DECK + 8, x + 6, DECK + 11, STEEL[0])
        rect(px, x, DECK + 10, x + 6, DECK + 11, STEEL[3])
    for x in (0, SECTION_W - 2):  # the joint with the next one
        rect(px, x, DECK + 4, x + 2, under, LINE)
    for x in (3, SECTION_W - 6):
        bolt(px, x, DECK + 8)
    return px


def facade():
    """The outside of a building, repeating every four H."""
    px = blank(FACADE, FACADE)
    px[:] = STEEL[0]
    rng = np.random.default_rng(11)
    for y in range(0, FACADE, 48):
        for x in range(0, FACADE, 48):
            x0 = x + (24 if (y // 48) % 2 else 0)
            for dx in (0, FACADE, -FACADE):
                rect(px, x0 + dx, y, x0 + dx + 48, y + 1, LINE)
                rect(px, x0 + dx, y + 1, x0 + dx + 48, y + 2, STEEL[1])
                rect(px, x0 + dx, y, x0 + dx + 1, y + 48, LINE)
            if rng.random() < 0.5:
                bolt(px, (x0 + 4) % (FACADE - 2), y + 5)
    # A run of pipes climbing it.
    for x, w in ((106, 7), (116, 4)):
        rect(px, x, 0, x + w, FACADE, LINE)
        rect(px, x + 1, 0, x + w - 1, FACADE, STEEL[1])
        rect(px, x + 1, 0, x + 2, FACADE, STEEL[3])
        for y in (30, 126):
            rect(px, x - 1, y, x + w + 1, y + 5, LINE)
            rect(px, x, y + 1, x + w, y + 4, STEEL[2])
    # Windows: a few still lit.
    for x, y, lit in (
        (18, 14, 1),
        (18, 110, 0),
        (62, 62, 2),
        (146, 158, 1),
        (146, 62, 0),
    ):
        rect(px, x, y, x + 26, y + 20, LINE)
        rect(px, x + 1, y + 1, x + 25, y + 19, STEEL[2])
        rect(px, x + 3, y + 3, x + 23, y + 17, STEEL[0])
        for c in range(3):
            for r in range(2):
                on = lit and (c * 2 + r + lit) % 3 != 0
                cell = (GLOW[0] if (c + r) % 2 else GLOW[1]) if on else STEEL[1]
                rect(
                    px, x + 4 + c * 6, y + 4 + r * 6, x + 9 + c * 6, y + 9 + r * 6, cell
                )
        rect(px, x - 1, y + 20, x + 27, y + 22, STEEL[2])
    return px


def marker():
    """The gate's flower in a ring, pointing the way out from the screen's edge."""
    px = blank(27, 27)
    yy, xx = np.mgrid[0:27, 0:27].astype(float)
    dx, dy = xx - 13, yy - 13
    r, a = np.hypot(dx, dy), np.arctan2(dy, dx)
    for reach, color in ((12.4, LINE), (11.4, GLOW[2]), (9.8, LINE), (9.0, STEEL[0])):
        px[r < reach] = color
    b = (a - math.pi / 2) % (TAU / 5) - TAU / 10
    petal = (r < 3 + 5.4 * np.cos(b * 2.5) ** 0.7) & (r > 1.5)
    px[petal] = GLOW[1]
    px[petal & (b < 0)] = GLOW[2]
    px[r < 2.3] = GLOW[3]
    return px


def pointer():
    """The arrowhead on the marker's rim, pointing right."""
    px = blank(9, 13)
    for x in range(9):
        half = round(6 * (1 - x / 8))
        rect(px, x, 6 - half, x + 1, 7 + half, LINE)
        if half > 1 and x:
            rect(px, x, 7 - half, x + 1, 6 + half, GLOW[2 if x < 5 else 3])
    return px


def paper(px):
    """The same shapes cut from Chapter 6's card, each tone a sheet of its own:
    the lines turn to shaded cuts, and the lamps and the flower to graphite while
    the gate is locked, then to blue ink."""
    colors = px[..., :3].astype(float)
    light = colors @ (0.299, 0.587, 0.114)
    card = np.interp(
        light, (0, 9, 20, 45, 90, 160, 255), (74, 92, 158, 196, 222, 240, 250)
    )
    lit = colors.max(axis=2) - colors.min(axis=2) > 70
    steel = (colors[..., 2] > colors[..., 0]) & (colors[..., 2] > colors[..., 1] * 1.15)
    trim = (colors[..., 1] > colors[..., 2] * 1.15) & (colors[..., 1] > colors[..., 0])
    glow = lit & ~steel & ~trim
    locked = glow & (colors[..., 0] > colors[..., 1])
    card = np.where(glow, np.where(locked, 70 + light * 0.45, 84 + light * 0.42), card)
    card = np.where(colors.min(axis=2) > 190, 246, card)
    # What is cut out throws its shade on the sheet under it.
    solid = px[..., 3] > 0
    line = solid & (light < 9)
    for step, shade in ((1, 26), (2, 12)):
        cast = np.zeros_like(line)
        cast[step:, step:] = line[:-step, :-step]
        card = np.where(cast & ~line, card - shade, card)
    rows, columns = card.shape
    card = card + cutouts.grain(rows, columns, strength=0.8)
    out = px.copy()
    out[..., :3] = np.where(
        (glow & ~locked)[..., None],
        cutouts.WARM.dye(card, 1.0),
        cutouts.WARM.dye(card),
    ).astype(np.uint8)
    out[~solid] = px[~solid]
    return out


def sheets():
    return {
        "gate": np.concatenate([gate(i) for i in range(GATE_FRAMES)], axis=1),
        "gangway": section(),
        "facade": facade(),
        "marker": marker(),
        "pointer": pointer(),
    }


def export(destination):
    """Writes every sheet, and its paper cut, under `props`."""
    destination = Path(destination)
    for folder, cut in (("crossings", lambda px: px), ("paper/crossings", paper)):
        (destination / folder).mkdir(parents=True, exist_ok=True)
        for name, sheet in sheets().items():
            if cut is paper and name == "facade":
                continue  # Its own, cut from the platforms' board (`theatre.py`).
            Image.fromarray(cut(sheet)).save(destination / folder / f"{name}.png")
