"""The Hanged Hull: a wrecked riveter chest hung on a chain, to swing.

A chapter-1 robot's chest torn from its legs, wrapped in cable, an amber
cage-lamp eye taped back on, a loose shoulder plate on one rivet and a torn
cable with a live copper end below. It hangs by a shackle from a chain the
game draws link by link (`chain`), and the game swings, tosses and turns it
itself: its clips are only `idle`, `hurt` (a blow's shudder), `spin` (one
frame per eighth of a turn, picked by the angle it has turned to) and
`rattle` (its plates jarred as the chain snaps taut or it hits the floor).

Drawn at the robots' 68 px to the H with the shackle's pin at `PIN`.
"""

from __future__ import annotations

import math
import random
from dataclasses import dataclass, replace

from tinyworld import Canvas, Material, Style

from .palette import (
    BRASS,
    GRILLE,
    HAZARD,
    OUTLINE,
    PISTON,
    PLATE,
    RIM,
    SPARK,
    STEEL,
    STEEL_DEEP,
    VOID,
)
from .parts import crackle, zap

# The cage lamp's amber (art/lamps/lamps.py GLASS), edge to heart.
GLASS = Material(["#ffba34", "#ffec96"], emissive=True)
GLASS_DIM = Material(["#6b3c08", "#99590e"], emissive=True)
GLASS_FLARE = Material(["#ffec96", "#fff8e0"], emissive=True)
CABLE = Material(["#120c1a", "#1d1626", "#2e2538", "#45394f"], line="#07040c")
COPPER = Material(["#4a2a12", "#8a5226", "#c47f42"], line="#1c0e04")
TAPE = Material(["#3b435c", "#525b78", "#6f7a9c"], line="#0e0b20")

REST_YAW = -0.42
# The chest's profile: (y below the shackle pin, half width), px at 68 px/H.
PROFILE = [(13, 12.0), (17, 16.0), (25, 17.0), (37, 15.5), (47, 12.0), (53, 9.0)]
DEPTH = 0.55


def half_w(y):
    for (y0, w0), (y1, w1) in zip(PROFILE, PROFILE[1:]):
        if y0 <= y <= y1:
            return w0 + (w1 - w0) * (y - y0) / (y1 - y0)
    return PROFILE[0][1] if y < PROFILE[0][0] else PROFILE[-1][1]


@dataclass
class Pose:
    yaw: float = REST_YAW
    roll: float = 0.0  # tilt in the screen plane about the pin, radians
    at: tuple = (0.0, 0.0)  # where the shackle pin is on the canvas
    eye: float = 1.0  # 0 dark, 1 lit, 2 flare
    shake: float = 0.0  # plates jolted apart, px
    plate: float = 0.25  # the loose shoulder plate's swing, radians
    dangle: float = 0.0  # the torn cable's lag, radians
    sparks: float = 0.0  # 0..1
    seed: int = 0


G = Pose()


class Xf:
    def __init__(self, p: Pose):
        self.c, self.s = math.cos(p.roll), math.sin(p.roll)
        self.ox, self.oy = p.at
        self.roll = p.roll

    def __call__(self, x, y):
        return (self.ox + self.c * x - self.s * y, self.oy + self.s * x + self.c * y)


def face_pts(face, yaw, ys, jit):
    """Screen-local X of a face's left/right edges down the profile."""
    ca, sa = math.cos(yaw), math.sin(yaw)
    out_l, out_r = [], []
    for y in ys:
        w = half_w(y)
        d = w * DEPTH
        if face == "front":
            a, b = (-w, d), (w, d)
        elif face == "right":
            a, b = (w, d), (w, -d)
        elif face == "back":
            a, b = (w, -d), (-w, -d)
        else:
            a, b = (-w, -d), (-w, d)
        xa = a[0] * ca + a[1] * sa
        xb = b[0] * ca + b[1] * sa
        out_l.append((xa + jit, y))
        out_r.append((xb + jit, y))
    return out_l, out_r


def normal_of(face, yaw):
    ca, sa = math.cos(yaw), math.sin(yaw)
    return {
        "front": (sa, ca),
        "right": (ca, -sa),
        "back": (-sa, -ca),
        "left": (-ca, sa),
    }[face]


def on_face(face, yaw, u, y):
    """Screen-local X of a point `u` (-1..1, left to right) across a face."""
    left, right = face_pts(face, yaw, [y], 0)
    return left[0][0] + (right[0][0] - left[0][0]) * (u + 1) / 2


def draw(p: Pose, f: Canvas | None = None, size=(76, 76)) -> Canvas:
    if f is None:
        f = Canvas(size=size, style=Style(rim=RIM, rim_strength=0.42, outline=OUTLINE))
    T = Xf(p)
    rng = random.Random(p.seed * 7 + 3)

    def jit():
        return rng.uniform(-p.shake, p.shake)

    yaw = p.yaw
    ys = [y for y, _ in PROFILE]

    # the loose plate hangs from the right shoulder; behind the body when
    # the right side turns away
    ca, sa = math.cos(yaw), math.sin(yaw)
    pin_local = (16.0 * ca + 0.0 * sa, 18.0)
    pin_depth = -16.0 * sa
    if pin_depth < 0:
        loose_plate(f, T, pin_local, p, "plate_back")

    faces = []
    for face in ("front", "right", "back", "left"):
        nx, nz = normal_of(face, yaw)
        if nz > 0.02:
            faces.append((face, nx, nz))
    masks = {}
    for face, nx, nz in faces:
        left, right = face_pts(face, yaw, ys, 0)
        j = jit()
        pts = [(x + j, y) for x, y in left] + [(x + j, y) for x, y in reversed(right)]
        mat = STEEL
        shape = f.polygon(
            [T(*q) for q in pts],
            mat,
            normal=(nx * 0.9, -0.25, max(0.25, nz)),
            bulge=0.55,
            group=f"face_{face}",
        )
        masks[face] = (shape.mask, j)

    # the collar where the neck was torn off, and the shackle through it
    f.ellipse(T(0, 12), (8.5, 2.6), STEEL_DEEP, rotation=T.roll, group="collar")
    f.ellipse(T(0, 11), (6.0, 1.6), VOID, rotation=T.roll, group="collar", lines=False)
    for sx in (-4.0, 4.0):
        f.capsule(T(sx, 11), T(sx * 0.6, 3), 1.4, PISTON, group="shackle")
    f.capsule(T(-2.5, 2), T(2.5, 2), 1.4, PISTON, group="shackle")
    f.capsule(T(-5.5, 9), T(5.5, 9), 1.0, STEEL_DEEP, group="pin")

    if "front" in masks:
        front(f, T, p, masks["front"])
    if "back" in masks:
        back(f, T, p, masks["back"])
    for side in ("right", "left"):
        if side in masks:
            m, j = masks[side]
            xs = on_face(side, yaw, 0.0, 30) + j
            f.capsule(
                T(xs, 15), T(xs, 50), 0.5, STEEL_DEEP, group="seam", clip=m, lines=False
            )
            f.pixels(
                [
                    T(on_face(side, yaw, u, y) + j, y)
                    for u in (-0.6, 0.6)
                    for y in (16, 46)
                ],
                PISTON,
                clip=m,
            )

    # torn hip ring and the wires hanging out of it
    f.ellipse(T(0, 54), (9.0, 2.6), STEEL_DEEP, rotation=T.roll, group="hip")
    f.ellipse(T(0, 54.5), (6.0, 1.4), VOID, rotation=T.roll, group="hip", lines=False)
    for k, (x0, ln, lag) in enumerate(
        ((-4.0, 6.0, 0.6), (-1.0, 4.0, 0.9), (2.5, 7.0, 0.4))
    ):
        a = p.dangle * lag + 0.15 * k - 0.15
        end = (x0 + ln * math.sin(a), 55 + ln * math.cos(a))
        f.capsule(T(x0, 55), T(*end), 0.6, CABLE if k != 1 else BRASS, group=f"wire{k}")
        f.pixels([T(*end)], COPPER, group=f"wire{k}")

    cable_wrap(f, T, p)
    lamp_eye(f, T, p, masks)

    if pin_depth >= 0:
        loose_plate(f, T, pin_local, p, "plate_front")

    # the torn power cable swinging from the right hip, its copper end live
    base = (on_face("front", yaw, 0.7, 50), 50)
    a = 0.35 + p.dangle
    mid = (base[0] + 4 + 6 * math.sin(a * 0.6), base[1] + 6)
    end = (mid[0] + 9 * math.sin(a), mid[1] + 9 * math.cos(a))
    f.capsule(T(*base), T(*mid), 1.2, CABLE, group="torn")
    f.capsule(T(*mid), T(*end), 1.2, CABLE, end_radius=1.0, group="torn")
    tip = (end[0] + 1.5 * math.sin(a), end[1] + 1.5 * math.cos(a))
    f.capsule(T(*end), T(*tip), 0.8, COPPER, group="torn_tip")

    if p.sparks > 0:
        c = T(on_face("front", yaw, 0.45, 24), 24) if "front" in masks else T(0, 30)
        crackle(
            f,
            c,
            4 + 5 * p.sparks,
            p.seed + 11,
            n=1 + round(2 * p.sparks),
            faint=p.sparks < 0.7,
        )
        crackle(f, T(*tip), 3 + 4 * p.sparks, p.seed + 5, n=2, faint=True)
        sr = random.Random(p.seed + 99)
        for _ in range(round(9 * p.sparks)):
            ang = (
                sr.uniform(-math.pi * 0.95, -0.05)
                if sr.random() < 0.7
                else sr.uniform(0, math.tau)
            )
            d = sr.uniform(10, 24) * (1.4 - p.sparks)
            x, y = c[0] + d * math.cos(ang), c[1] + d * math.sin(ang)
            f.capsule(
                (x, y),
                (x - 2.5 * math.cos(ang), y - 2.5 * math.sin(ang)),
                0.5,
                SPARK,
                group="spark",
            )
    elif p.eye > 0 and p.seed % 11 == 4:
        zap(f, T(*end), T(*tip), p.seed, jag=1.0, segs=2, faint=True)
    return f


def front(f, T, p, mask_j):
    m, j = mask_j
    yaw = p.yaw
    rng = random.Random(p.seed * 13 + 1)

    def X(u, y):
        return on_face("front", yaw, u, y) + j

    sj = lambda: round(rng.uniform(-p.shake, p.shake))  # noqa: E731
    o = sj()
    f.polygon(
        [
            T(X(-0.85, 15) + o, 15 + o),
            T(X(0.85, 15) + o, 15 + o),
            T(X(0.9, 31) + o, 31 + o),
            T(X(-0.9, 32) + o, 32 + o),
        ],
        PLATE,
        normal=(-0.2, -0.3, 1),
        bulge=0.7,
        clip=m,
        group="chestplate",
    )
    # the grille, its slots
    o = sj()
    f.polygon(
        [
            T(X(-0.75, 16) + o, 16),
            T(X(-0.05, 16) + o, 16),
            T(X(-0.05, 21) + o, 21),
            T(X(-0.75, 21) + o, 21),
        ],
        GRILLE,
        clip=m,
        lines=False,
        group="grille",
    )
    for y in (17, 19):
        f.capsule(
            T(X(-0.7, y) + o, y),
            T(X(-0.1, y) + o, y),
            0.4,
            STEEL_DEEP,
            clip=m,
            lines=False,
            group="grille",
        )
    # the hazard band, dented
    o = sj()
    band = [
        T(X(-1.1, 35) + o, 35),
        T(X(1.1, 34) + o, 34),
        T(X(1.1, 38.5) + o, 38.5),
        T(X(-1.1, 39) + o, 39),
    ]
    f.polygon(band, HAZARD, clip=m, lines=False, group="hazard")
    f.pixels(
        [T(X(-0.3, 36), 36), T(X(-0.2, 36), 36)],
        VOID,
        clip=m,
        lines=False,
        group="hazard",
    )
    # rivets along the plate's edges, one gone
    pts = [T(X(u, 14.5), 14.5) for u in (-0.8, -0.4, 0.4, 0.8)]
    pts += [T(X(u, 44), 44) for u in (-0.6, 0.0, 0.6)]
    f.pixels(pts, PISTON, clip=m, group="rivets")
    f.pixels([T(X(0.0, 14.5), 14.5)], VOID, clip=m, group="rivets", lines=False)
    # a crack across the upper left
    f.capsule(T(X(-0.95, 25), 25), T(X(-0.6, 28), 28), 0.5, VOID, clip=m, lines=False)
    f.capsule(T(X(-0.6, 28), 28), T(X(-0.45, 32), 32), 0.5, VOID, clip=m, lines=False)


def back(f, T, p, mask_j):
    # the rivet hopper's window, a few brass heads still in it
    m, j = mask_j

    def X(u, y):
        return on_face("back", p.yaw, u, y) + j

    frame = [
        T(X(-0.75, 16), 16),
        T(X(0.75, 16), 16),
        T(X(0.8, 40), 40),
        T(X(-0.8, 40), 40),
    ]
    f.polygon(
        frame, PLATE, normal=(-0.3, -0.3, 1), bulge=0.8, clip=m, group="hopper_plate"
    )
    win = [
        T(X(-0.35, 21), 21),
        T(X(0.35, 21), 21),
        T(X(0.35, 35), 35),
        T(X(-0.35, 35), 35),
    ]
    shape = f.polygon(win, VOID, clip=m, lines=False, group="hopper")
    heads = [
        T(X(-0.18 + 0.36 * (i % 2), 28 + 2.5 * (i // 2)), 28 + 2.5 * (i // 2))
        for i in range(6)
    ]
    f.pixels(heads, BRASS, clip=m & shape.mask, group="hopper")
    f.pixels([T(X(u, 16), 16) for u in (-0.7, 0.7)], PISTON, clip=m)


def loose_plate(f, T, pin, p, group):
    a = p.plate
    px, py = pin
    c, s = math.cos(a), math.sin(a)

    def R(x, y):
        return T(px + c * x - s * y, py + s * x + c * y)

    f.polygon(
        [R(-2, -1), R(4, -1), R(5, 11), R(-1, 12)],
        PLATE,
        normal=(0.5, -0.3, 0.8),
        bulge=0.4,
        group=group,
    )
    f.pixels([R(0.5, 0.5)], PISTON, group=group)
    f.capsule(R(0, 8), R(4, 7.5), 0.6, HAZARD, group=group, lines=False)


def cable_wrap(f, T, p):
    """Two turns of cable round the chest, the visible half of each."""
    yaw = p.yaw
    ca, sa = math.cos(yaw), math.sin(yaw)
    for start, rise, r, grp in (
        (22.0, 12.0, 1.8, "wrap_a"),
        (41.0, 5.0, 1.5, "wrap_b"),
    ):
        prev = None
        n = 40
        for i in range(n + 1):
            phi = -math.pi + math.tau * i / n
            y = start + rise * i / n
            w = half_w(y) + 0.8
            sp, cp = math.sin(phi), math.cos(phi)
            x = w * math.copysign(abs(sp) ** 0.45, sp)
            z = w * DEPTH * math.copysign(abs(cp) ** 0.45, cp) + 0.8
            X = x * ca + z * sa
            Z = -x * sa + z * ca
            pt = (X, y)
            if prev is not None and Z > 0 and prev[1] > 0:
                f.capsule(T(*prev[0]), T(*pt), r, CABLE, group=grp)
            prev = (pt, Z)
    # tape bands holding the lamp's wire to the wrap
    if math.cos(yaw) > 0.1:
        x = on_face("front", yaw, 0.85, 30)
        f.capsule(T(x - 1.5, 28.5), T(x + 1.5, 28.5), 1.0, TAPE, group="tape")


def lamp_eye(f, T, p, masks):
    yaw = p.yaw
    if math.cos(yaw) <= 0.15:
        return
    m, j = masks.get("front", (None, 0))
    cx = on_face("front", yaw, 0.42, 25) + j
    k = max(0.45, math.cos(yaw))
    c = T(cx, 25)
    # its wire, run down to the wrap
    f.capsule(
        T(cx + 4 * k, 27),
        T(on_face("front", yaw, 0.85, 30) + j, 30),
        0.6,
        CABLE,
        group="lampwire",
    )
    f.ellipse(c, (6.2 * k, 6.2), STEEL_DEEP, rotation=T.roll, group="socket")
    f.ellipse(c, (4.8 * k, 4.8), VOID, rotation=T.roll, group="socket", lines=False)
    glass = (
        GLASS_FLARE
        if p.eye > 1.5
        else GLASS
        if p.eye > 0.5
        else GLASS_DIM
        if p.eye > 0.1
        else None
    )
    if glass is not None:
        f.ellipse(c, (4.2 * k, 4.2), glass, rotation=T.roll, group="glass")
    # the cage's wires across the glass
    f.capsule(
        T(cx - 4 * k, 25.5),
        T(cx + 4 * k, 25.5),
        0.45,
        STEEL_DEEP,
        group="cage",
        lines=False,
    )
    # its rim, the cage lamp's
    f.capsule(T(cx - 4.5 * k, 20), T(cx + 4.5 * k, 20), 0.8, PISTON, group="hood")


# --- the chain -----------------------------------------------------------


def chain(f: Canvas, pts, pitch=6.0, phase=0.0, group="chain"):
    """Links laid along a polyline `pts`, alternating open and edge-on."""
    seg = []
    total = 0.0
    for a, b in zip(pts, pts[1:]):
        L = math.dist(a, b)
        seg.append((a, b, total, L))
        total += L
    s = phase % pitch
    k = 0
    while s <= total:
        for a, b, t0, L in seg:
            if t0 <= s <= t0 + L + 1e-6:
                u = (s - t0) / max(L, 1e-6)
                c = (a[0] + (b[0] - a[0]) * u, a[1] + (b[1] - a[1]) * u)
                ang = math.atan2(b[1] - a[1], b[0] - a[0])
                dx, dy = math.cos(ang), math.sin(ang)
                if k % 2 == 0:
                    f.ellipse(c, (4.6, 2.9), PISTON, rotation=ang, group=f"{group}{k}")
                    hole = f.geometry.ellipse(c, 2.4, 0.9, rot=ang).mask
                    f.ellipse(
                        c,
                        (2.4, 0.9),
                        VOID,
                        rotation=ang,
                        group=f"{group}{k}",
                        lines=False,
                        clip=hole,
                    )
                else:
                    f.capsule(
                        (c[0] - 4 * dx, c[1] - 4 * dy),
                        (c[0] + 4 * dx, c[1] + 4 * dy),
                        1.1,
                        STEEL,
                        group=f"{group}{k}",
                    )
                break
        s += pitch
        k += 1


def girder(f: Canvas, x, y, w=44):
    """A stub of I-beam with its bracket, the chain's anchor."""
    f.polygon(
        [
            (x - w / 2, y - 8),
            (x + w / 2, y - 8),
            (x + w / 2, y - 5),
            (x - w / 2, y - 5),
        ],
        STEEL,
        normal=(0, -0.6, 0.8),
        group="beam",
    )
    f.polygon(
        [
            (x - w / 2, y - 5),
            (x + w / 2, y - 5),
            (x + w / 2, y - 3),
            (x - w / 2, y - 3),
        ],
        STEEL_DEEP,
        group="beam_web",
    )
    f.polygon(
        [(x - 5, y - 3), (x + 5, y - 3), (x + 3, y + 1), (x - 3, y + 1)],
        PLATE,
        bulge=0.4,
        group="bracket",
    )
    f.pixels(
        [(x - w / 2 + 3 + 6 * i, y - 7) for i in range(int(w // 6))],
        PISTON,
        group="beam",
    )
    f.ellipse((x, y + 2), (2.0, 2.0), PISTON, group="eyebolt")


# --- the clips -----------------------------------------------------------

FLICKER = [1, 1, 1, 1, 1, 1, 0.6, 1, 1, 0, 1, 1, 1, 1, 1, 1, 1, 1, 0.6, 0, 0.6, 1, 1, 1]


def clip_pose(clip, i):
    if clip == "idle":
        t = i / 24
        return replace(
            G,
            roll=0.035 * math.sin(math.tau * t),
            yaw=REST_YAW + 0.07 * math.sin(math.tau * t + 0.6),
            plate=0.25 + 0.08 * math.sin(math.tau * t - 0.8),
            dangle=-0.15 * math.sin(math.tau * t - 0.5),
            eye=FLICKER[i],
            seed=i,
        )
    if clip == "spin":
        return replace(
            G,
            yaw=REST_YAW + math.tau * i / 8,
            plate=0.25 + 0.5 * math.sin(math.tau * i / 8),
            dangle=0.4,
            seed=i,
        )
    if clip == "hurt":
        return [
            replace(
                G,
                shake=2.0,
                eye=2,
                sparks=1.0,
                plate=-0.5,
                dangle=-0.6,
                roll=0.06,
                seed=1,
            ),
            replace(
                G,
                shake=1.0,
                eye=2,
                sparks=0.6,
                plate=0.8,
                dangle=0.5,
                roll=-0.03,
                seed=2,
            ),
            replace(G, shake=0.4, eye=0.3, sparks=0.25, plate=0.45, dangle=0.2, seed=3),
        ][i]
    if clip == "rattle":
        return replace(
            G,
            shake=0.6 if i % 2 else 0.0,
            plate=0.25 + (0.35 if i % 2 else -0.2) * (1 - i / 10),
            dangle=0.25 * math.sin(i * 1.7),
            roll=0.02 * (1 if i % 2 else -1),
            eye=1 if i not in (3, 4) else 0.6,
            seed=i + 20,
        )
    raise KeyError(clip)


CLIPS = {"idle": (24, 12.0), "spin": (8, 16.0), "hurt": (3, 24.0), "rattle": (8, 24.0)}


# The cell a clip's frames are drawn on, and where the shackle's pin sits
# in it: the game hangs the hull from that point.
CELL = (96, 84)
PIN = (48.0, 6.0)


def frame(clip: str, i: int) -> Canvas:
    """Frame `i` of `clip`, hung from `PIN`."""
    canvas = Canvas(size=CELL, style=Style(rim=RIM, rim_strength=0.42, outline=OUTLINE))
    return draw(replace(clip_pose(clip, i), at=PIN), canvas)


def link() -> Canvas:
    """Two links of the chain, one open and one edge-on: the game lays it
    end to end from the anchor down to the shackle."""
    canvas = Canvas(
        size=(10, 12), style=Style(rim=RIM, rim_strength=0.42, outline=OUTLINE)
    )
    chain(canvas, [(5.0, -6.0), (5.0, 20.0)], phase=0.0)
    return canvas
