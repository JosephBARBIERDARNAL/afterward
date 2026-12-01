"""O — The Statue.

A semi-god statue come alive: a body of dark basalt, matte and sculpted like
a classical statue (chest, abdomen, deltoids, calves), standing in
contrapposto, its weight on the rear leg. Its face is a smooth white marble
mask with a long crack from the brow to the temple, and the light inside
pours out of the crack and streams back through the air in white-hot lines
cooling to red. Fine stone dust trickles from the joints; red embers come
off the light.
"""

import math

import numpy as np

from rig import Frame, Mat, capsule, dots, ellipse, poly, stamp, wave

TITLE = "The Statue"
FRAMES = 64
FPS = 24

STONE = Mat(
    ["#141215", "#211e21", "#302b2d", "#433d3e", "#5c5455", "#776d6c"],
    line="#0b0a0c",
    dither=0.0,
    ambient=0.12,
)
STONE_FAR = Mat(["#0f0d10", "#191619", "#242022", "#312c2e", "#423c3d"], line="#08070a", dither=0.0, ambient=0.12)
MARBLE = Mat(["#8f8983", "#bdb6ae", "#ddd7cf", "#f4f0ea"], line="#3a3532", dither=0.0, ambient=0.35)
LIGHT = [
    Mat(["#fff8f0"], emissive=True),
    Mat(["#ffd9c8"], emissive=True),
    Mat(["#ff9a84"], emissive=True),
    Mat(["#f0503e"], emissive=True),
    Mat(["#b8222a"], emissive=True),
]
CRACK = Mat(["#ff6f55"], emissive=True)
CRACK_HOT = Mat(["#fff1e6"], emissive=True)
EMBER = Mat(["#ff5a40"], emissive=True)
EMBER_DIM = Mat(["#a8242a"], emissive=True)
DUST = Mat(["#8d8582"], rim=False, ambient=1.0, dither=0.0)
DUST_DIM = Mat(["#5a5452"], rim=False, ambient=1.0, dither=0.0)


def strand(f: Frame, root, t, length, spread, phase, width, lift):
    """A line of light out of the crack: a chain swept back and up from the
    temple, a travelling wave running down it, white-hot at the root and
    cooling to red at the tip. Returns its points (for the embers)."""
    n = 14
    pts = [root]
    for i in range(1, n + 1):
        u = i / n
        ang = (
            math.radians(170 + spread * 1.35)
            - lift * u
            + 0.55 * u * math.sin(math.tau * (t * 2 + phase - u * 1.2))
            + 0.1 * math.sin(math.tau * (t + phase) - u * 2.5)
        )
        x, y = pts[-1]
        step = length / n
        pts.append((x + step * math.cos(ang), y - step * math.sin(ang) + step * 0.35 * u * u))
    # a continuous line of pixels, two wide near its root, one wide on
    for i in range(n):
        u = i / n
        mat = LIGHT[min(len(LIGHT) - 1, int(max(0.0, u - 0.12) / 0.88 * len(LIGHT)))]
        px = _line(pts[i], pts[i + 1])
        if u < width * 0.25:
            px = px + [(x, y + 1) for x, y in px]
        f.draw(dots(px), mat, group="light")
    return pts


def frame(t: float) -> Frame:
    f = Frame(rim_color="#a9b8e8", rim_strength=0.4, outline="#060507")
    breath = (1 - math.cos(math.tau * t * 2)) / 2
    lift = round(breath)  # the chest, arms and head rise a pixel
    by = -lift

    hx, hy = 70, 64 + by  # middle of the head

    # --- the light, behind everything, pouring from the crack's end at the
    # temple and streaming back over the skull in separate fine lines ------
    tips = []
    for k, (spread, ph, length, w, up, dx, dy) in enumerate(
        (
            (34, 0.0, 26, 0.6, 0.55, 1.0, -1.0),
            (20, 0.12, 36, 0.62, 0.35, 0.0, 0.0),
            (7, 0.25, 42, 0.62, 0.18, -0.6, 1.2),
            (-6, 0.37, 38, 0.6, 0.05, -1.0, 2.4),
            (-18, 0.5, 32, 0.58, -0.08, -1.3, 3.6),
            (-30, 0.62, 26, 0.55, -0.2, -1.5, 4.8),
            (46, 0.75, 18, 0.55, 0.7, 1.8, -1.8),
        )
    ):
        tips.append(strand(f, (hx - 4 + dx, hy - 4 + dy), t, length, spread, ph, w, up))

    # --- the far leg, relaxed and a little forward, knee bent -------------
    f.draw(capsule((71.5, 97), (74, 109.5), 3.5, 2.6), STONE_FAR, group="farleg")
    f.draw(capsule((74, 109.5), (75, 121), 2.6, 1.2), STONE_FAR, group="farleg")
    f.draw(ellipse((73.2, 113.5), 2.1, 3.4, rot=-0.1), STONE_FAR, group="farleg")
    far_foot(f)

    # --- the far arm, bent, its fist held loosely forward at the waist ----
    fsh = (76, 74 + by)
    felb = (78.5, 83.5 + by)
    ffist = (82, 89 + by)
    f.draw(capsule(fsh, felb, 2.6, 2.1), STONE_FAR, group="farm")
    f.draw(capsule(felb, ffist, 2.3, 2.0), STONE_FAR, group="farm")
    f.draw(ellipse((ffist[0] + 0.6, ffist[1] + 0.4), 2.5, 2.3), STONE_FAR, group="farfist")

    # --- torso: a heroic wedge, broad at the shoulders, narrow at the
    # waist, with the trapezius sloping up into the neck ------------------
    f.draw(capsule((68.5, 66 + by), (68.5, 73 + by), 2.8, 3.4), STONE, group="torso")
    f.draw(
        poly(
            [(59, 74.5 + by), (62, 72 + by), (66, 70.5 + by), (71, 70.5 + by), (75, 72 + by), (78, 74 + by), (76.5, 80 + by), (73.5, 88), (73, 95), (63.5, 95.5), (62.5, 88), (60, 80 + by)],
            normal=(-0.1, -0.1, 1),
            bulge=0.9,
        ),
        STONE,
        group="torso",
    )
    # the abdomen, lit as one rounded block below the chest
    f.draw(poly([(63.5, 81 + by), (72.5, 81 + by), (71.5, 93), (64.5, 93.5)], normal=(-0.15, 0.1, 1), bulge=0.8), STONE, group="torso")
    # pelvis, the weight-bearing near hip set higher
    f.draw(poly([(62, 92.5), (73.5, 93.5), (74, 99), (68, 100.5), (61.5, 98)], normal=(-0.1, 0.35, 1), bulge=0.6), STONE, group="pelvis")
    # the chest: two pectoral planes, the far one foreshortened
    f.draw(ellipse((72, 77.5 + by), 3.6, 2.6, rot=0.15), STONE, group="torso")
    f.draw(ellipse((64.5, 78 + by), 4.2, 2.8, rot=-0.1), STONE, group="torso")
    # the abdomen's line and two notches, cut shallow
    cut = [(68, 83 + by), (68, 84 + by), (68, 86), (68, 87), (68, 89)]
    f.paint(*_cut(cut), group="torso", lines=False)
    under_pecs = [(61, 80), (62, 81), (63, 81), (64, 81), (65, 81), (66, 80), (67, 80), (69, 80), (70, 80), (71, 80), (72, 80), (73, 79)]
    f.paint(*_cut([(x, y + by) for x, y in under_pecs + [(68, 77), (68, 78), (68, 79)]]), group="torso", lines=False)
    f.paint(*_lit([(x, y - 1 + by) for x, y in under_pecs[1:6]]), group="torso", lines=False)

    # --- the near leg, straight, bearing the weight -----------------------
    f.draw(capsule((64.5, 97), (63.5, 110), 3.8, 2.8), STONE, group="nearleg")
    f.draw(ellipse((63.5, 110.5), 2.8, 2.3), STONE, group="nearleg")
    f.draw(capsule((63.5, 111), (63.5, 121), 2.8, 1.3), STONE, group="nearleg")
    f.draw(ellipse((62.2, 114.5), 2.4, 3.6, rot=0.08), STONE, group="nearleg")
    near_foot(f)

    # --- the near arm, hanging at ease ------------------------------------
    nsh = (60.5, 75.5 + by)
    nelb = (58.5, 85.5 + by)
    nfist = (60, 95.5 + by)
    f.draw(capsule(nsh, nelb, 2.7, 2.2), STONE, group="narm")
    f.draw(capsule(nelb, nfist, 2.3, 1.9), STONE, group="narm")
    f.draw(ellipse((nfist[0] + 0.3, nfist[1] + 1.4), 2.6, 2.7), STONE, group="nfist")
    f.paint(*_cut([(nfist[0] + 1.5, nfist[1] + 0.7), (nfist[0] + 1.5, nfist[1] + 1.8), (nfist[0] + 1.5, nfist[1] + 2.9)]), group="nfist", lines=False)
    # the deltoid caps the shoulder
    f.draw(ellipse((61, 76 + by), 3.0, 3.2, rot=0.2), STONE, group="delt")

    # --- the head: a stone skull with sculpted curls, a marble mask -----
    f.draw(ellipse((hx - 1.5, hy - 0.5), 5.4, 6.2), STONE, group="head")
    curls = [(-6, -3), (-5, -4), (-4, -5), (-6, 0), (-5, -1), (-4, -2), (-5, 2), (-6, 3), (-3, -1), (-2, -5), (-1, -6)]
    f.paint(*_cut([(hx + x, hy + y) for x, y in curls]), group="head", lines=False)
    f.paint(*_lit([(hx + x + 1, hy + y - 1) for x, y in curls]), group="head", lines=False)
    mask = stamp(
        """
..wWWWw..
.wWWWWWw.
.wWWWWWWw
.wddWWWdW
.wkkWWWkW
.wWWWWWWWw
.wWWWWWWWWm
.mwWWWWWdm
.mwWWWWkm
..mwWWWWm
..mmwWWm.
...mmmm..
""",
        (hx - 3, hy - 6),
        {"W": "#ece7e0", "w": "#cdc6bd", "m": "#9d968e", "d": "#8a837c", "k": "#3e3935"},
    )
    f.paint(*mask, group="mask")
    # the crack, from the middle of the brow back to the temple, burning
    cx0, cy0 = hx - 3, hy - 6
    crack = [(6, 3), (5, 2), (4, 2), (3, 1), (2, 1)]
    f.draw(dots([(cx0 + x + 0.5, cy0 + y + 0.5) for x, y in crack]), CRACK, group="mask")
    f.draw(dots([(cx0 + 1.5, cy0 + 0.5), (cx0 + 0.5, cy0 + 0.5)]), CRACK_HOT, group="mask")

    # --- dust trickling from the joints, cooling as it falls --------------
    for k, (jx, jy, ph) in enumerate(((58, 77 + by, 0.0), (57, 87 + by, 0.37), (61.5, 112, 0.71), (77, 76 + by, 0.55))):
        for g in range(3):
            u = (t * 2 + ph + g / 3) % 1.0
            x = jx - 0.5 - u * 2.5 + 0.8 * math.sin(math.tau * (u + k * 0.2 + g * 0.3))
            y = jy + u * 16
            if y < 126:
                f.draw(dots([(x, y)]), DUST if u < 0.55 else DUST_DIM, lines=False, outline=False)

    # --- embers shed off the light's tips --------------------------------
    for k, pts in enumerate(tips):
        for g in range(2):
            u = (t * (1 + g) + k * 0.17 + g * 0.5) % 1.0
            x0, y0 = pts[-3]
            x = x0 - u * 9
            y = y0 - u * 6 + 1.5 * math.sin(math.tau * (u + k * 0.3))
            if u < 0.85:
                f.draw(dots([(x, y)]), EMBER if u < 0.45 else EMBER_DIM, outline=False)
    return f


def _line(a, b):
    """The pixels of a line from a to b, 8-connected, without gaps."""
    x0, y0 = a
    x1, y1 = b
    steps = max(1, int(math.ceil(max(abs(x1 - x0), abs(y1 - y0)))))
    return [(x0 + (x1 - x0) * k / steps, y0 + (y1 - y0) * k / steps) for k in range(steps + 1)]


def _lit(points):
    """Pixels of the stone's highlight, for the edge of a carving."""
    from rig import H, W

    mask = np.zeros((H, W), dtype=bool)
    col = np.zeros((H, W, 3))
    for x, y in points:
        xi, yi = int(math.floor(x)), int(math.floor(y))
        mask[yi, xi] = True
        col[yi, xi] = (80, 74, 74)
    return mask, col


def _cut(points):
    """Pixels carved a shade darker into the stone."""
    from rig import H, W

    mask = np.zeros((H, W), dtype=bool)
    col = np.zeros((H, W, 3))
    for x, y in points:
        xi, yi = int(math.floor(x)), int(math.floor(y))
        mask[yi, xi] = True
        col[yi, xi] = (24, 21, 24)
    return mask, col


def near_foot(f: Frame):
    """The weight-bearing foot, bare stone in 3/4, pointing right: a slim
    ankle, the heel jutting behind it under the notch of the tendon, the
    instep sloping down to the toes, the big toe's joint creased on top."""
    art = """
....565.......
....4564......
...k45654.....
..4k445654....
.44334455k54..
.432334445554.
.3222233334443
"""
    _foot(f, art, (59, 120), STONE, "nearfoot")


def far_foot(f: Frame):
    art = """
...454.....
...3453....
..k34543...
.33k34543..
.3322344k43
.2111222332
"""
    _foot(f, art, (71, 121), STONE_FAR, "farfoot")


def _foot(f: Frame, art, at, mat, group):
    tones = {str(i + 1): "#%02x%02x%02x" % tuple(int(c) for c in mat._ramp[min(i, len(mat._ramp) - 1)]) for i in range(6)}
    tones["k"] = "#0d0b0d"
    mask, col = stamp(art, at, tones)
    f.paint(mask, col, group=group)
    _ = wave
