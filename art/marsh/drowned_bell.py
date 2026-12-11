"""The Drowned Bell, the Lantern Marsh's boss.

A diving bell that walked up out of the marsh: one riveted iron dome on two
short legs in weighted boots, a single porthole for an eye, lit from inside.
A yoke is balanced across its crown and steadied by two long thin arms out
of its sides, so the marsh's lanterns hang round the dome like a
chandelier's. Where every other body in the chapter is thin, this one is a
round mass under a long bar.

It fights with what it carries. It flings a lantern at anyone who keeps
away, swings the whole yoke down in front of it like a club, and tolls:
hops and drops the bell on the floor so the sound runs along the water. From
half health the toll also raises the marsh's spirits under the player.
"""

from __future__ import annotations

import math
from dataclasses import dataclass, replace

from art.motion import ease_wave, pulse, smooth, wave
from tinyworld import Canvas, Style

from .palette import (
    GLOW,
    HARDWARE,
    JADE,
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

TITLE = "The Drowned Bell"
HEIGHT_H = 2.9
CELL = 320
MID = 160.0
FLOOR = 319.0

# A boss is never flinched and never leaves the floor, so it has no `hurt`,
# `jump` or `fall`.
CLIPS = {
    "idle": (44, 12.0, True),
    "walk": (16, 12.0, True),
    "fling": (18, 24.0, False),
    "toll": (22, 24.0, False),
    "sweep": (20, 24.0, False),
    "dead": (30, 14.0, False),
}
STRIKE_FRAMES = {"fling": 10, "toll": 13, "sweep": 11}
# The frames of `walk` a boot comes down on.
FOOTFALLS = (0, 8)
FRAMES = CLIPS["idle"][0]
FPS = CLIPS["idle"][1]

# The bell at rest: its crown and its lip, and the profile of its right
# side down from the crown. Everything on the bell is drawn in these terms
# and then carried by the pose.
CX = MID
TOP = 138.0
LIP = 278.0
PROFILE = [
    (22, 2),
    (38, 14),
    (48, 32),
    (52, 52),
    (54, 90),
    (58, 118),
    (66, LIP - TOP - 8),
    (70, LIP - TOP),
]
PORT = (CX + 30, TOP + 66)
# Each lantern: where on the yoke it hangs (-1 back end, 1 front end), its
# cord, its phase, how bright it burns, and whether it hangs in front.
LANTERNS = [
    (-1.0, 46, 0.0, 0.6, False),
    (-0.74, 100, 0.38, 0.4, False),
    (0.28, 30, 0.2, 0.55, True),
    (0.74, 92, 0.55, 0.5, True),
    (1.0, 52, 0.85, 0.6, True),
]
THROWN = 4  # the one `fling` throws
# The porthole, which the edge marker shows.
HEAD_PX = (round(PORT[0]), round(PORT[1]), 44)


@dataclass
class Pose:
    t: float = 0.0  # the clip's phase, for what moves on its own
    sink: float = 0.0  # the bell down onto its knees, in pixels
    lift: float = 0.0  # the bell up off the floor, in pixels
    hop: float = 0.0  # the boots up off the floor, in pixels
    lean: float = 0.0  # the bell tipped forward, in radians
    shift: float = 0.0  # the bell along the floor, in pixels
    yoke: float = 0.0  # the yoke turned front end down, in radians
    whip: float = 0.0  # the lanterns thrown back on their cords, in radians
    slack: float = 0.0  # the cords gone slack (lanterns jumping up), 0 to 1
    eye: float = 0.45  # the light in the porthole, 0 to 1
    flare: float = 0.0  # the thrown lantern burning up, 0 to 1
    thrown: bool = False
    regrow: float = 1.0  # a new lantern let down in its place, 0 to 1
    step: float | None = None  # where in its stride the walk is
    ring: float = 0.0  # the toll, sounding off the bell, 0 to 1
    out: float = 0.0  # lanterns gone dark, 0 to 1 (one after another)
    down: float = 0.0  # gone, 0 to 1


def _keys(t, keys):
    """Smoothly between (time, value) keys."""
    for (t0, a), (t1, b) in zip(keys, keys[1:], strict=False):
        if t <= t1:
            return a + (b - a) * smooth((t - t0) / max(1e-6, t1 - t0))
    return keys[-1][1]


def pose_at(clip: str, i: int) -> Pose:
    n, _, loops = CLIPS[clip]
    t = i / n if loops else i / max(1, n - 1)
    if clip == "idle":
        # It settles on its knees and rises again; the boots never move.
        # The eye looks forward once over the loop.
        return Pose(
            t=t,
            sink=3.0 * ease_wave(t, 1),
            lean=0.03 * wave(t, 1, 0.12),
            eye=0.35 + 0.5 * smooth(pulse(t, 0.5, 0.22)),
        )
    if clip == "walk":
        # Two heavy steps a loop, the bell dropping onto each.
        return Pose(
            t=t,
            step=t,
            sink=2.0 + 3.0 * abs(math.sin(math.tau * t)),
            lean=0.05 + 0.02 * math.sin(math.tau * 2 * t),
            whip=-0.1 + 0.08 * math.sin(math.tau * 2 * t + 0.6),
            eye=0.55,
        )
    if clip == "fling":
        # The front lantern burns up while the arm draws the yoke back, then
        # the yoke is snapped forward and the lantern lets go of its cord.
        # A new one is let down in its place.
        s = STRIKE_FRAMES[clip] / (n - 1)
        return Pose(
            t=t,
            yoke=_keys(t, [(0, 0.0), (s * 0.75, -0.35), (s, 0.28), (1, 0.0)]),
            lean=_keys(t, [(0, 0.0), (s * 0.75, -0.08), (s, 0.1), (1, 0.0)]),
            whip=_keys(
                t, [(0, 0.0), (s * 0.75, 0.35), (s, -0.5), (s + 0.2, 0.2), (1, 0.0)]
            ),
            sink=_keys(t, [(0, 0.0), (s * 0.75, 4.0), (s, 0.0), (1, 0.0)]),
            flare=_keys(t, [(0, 0.0), (s * 0.9, 1.0)]) if t <= s else 0.0,
            thrown=t > s,
            regrow=_keys(t, [(s, 0.0), (1, 1.0)]) if t > s else 1.0,
            eye=_keys(t, [(0, 0.45), (s * 0.75, 0.95), (1, 0.45)]),
        )
    if clip == "toll":
        # Down onto its knees, up off the floor, and the whole bell dropped
        # back down on the lip: the floor rings with it.
        s = STRIKE_FRAMES[clip] / (n - 1)
        crouch = s * 0.45
        top = s * 0.82
        return Pose(
            t=t,
            sink=_keys(
                t,
                [
                    (0, 0.0),
                    (crouch, 12.0),
                    (top, 0.0),
                    (s, 7.0),
                    (s + 0.15, 0.0),
                    (1, 0.0),
                ],
            ),
            lift=_keys(t, [(0, 0.0), (crouch, 0.0), (top, 36.0), (s, 0.0), (1, 0.0)]),
            hop=_keys(t, [(0, 0.0), (crouch, 0.0), (top, 12.0), (s, 0.0), (1, 0.0)]),
            lean=_keys(
                t, [(0, 0.0), (crouch, 0.04), (top, -0.05), (s, 0.04), (1, 0.0)]
            ),
            slack=_keys(t, [(0, 0.0), (top, 0.0), (s, 0.55), (s + 0.2, 0.0), (1, 0.0)]),
            whip=_keys(
                t, [(0, 0.0), (s, 0.0), (s + 0.12, -0.2), (s + 0.3, 0.12), (1, 0.0)]
            ),
            ring=_keys(t, [(0, 0.0), (s - 0.01, 0.0), (s, 0.15), (1, 1.0)])
            if t >= s
            else 0.0,
            eye=_keys(t, [(0, 0.45), (top, 1.0), (s + 0.2, 1.0), (1, 0.45)]),
        )
    if clip == "sweep":
        # The yoke heaved up at the front and brought down in front of it
        # like a club, the lanterns dragged along behind.
        s = STRIKE_FRAMES[clip] / (n - 1)
        wind = s * 0.7
        return Pose(
            t=t,
            yoke=_keys(
                t, [(0, 0.0), (wind, -0.55), (s, 0.62), (s + 0.15, 0.55), (1, 0.0)]
            ),
            lean=_keys(t, [(0, 0.0), (wind, -0.1), (s, 0.14), (1, 0.0)]),
            sink=_keys(t, [(0, 0.0), (wind, 2.0), (s, 7.0), (1, 0.0)]),
            shift=_keys(t, [(0, 0.0), (wind, -3.0), (s, 6.0), (1, 0.0)]),
            whip=_keys(
                t,
                [
                    (0, 0.0),
                    (wind, 0.25),
                    (s, -0.7),
                    (s + 0.2, 0.3),
                    (s + 0.4, -0.1),
                    (1, 0.0),
                ],
            ),
            eye=_keys(t, [(0, 0.45), (wind, 0.95), (1, 0.45)]),
        )
    # Dead: the knees give, the bell comes down on its lip and tips, the
    # yoke slides off it, and the lanterns go out one after another, the
    # eye last.
    return Pose(
        t=t,
        down=smooth(min(1.0, t * 1.8)),
        sink=26.0 * smooth(min(1.0, t * 1.8)),
        lean=0.16 * smooth(min(1.0, max(0.0, t * 2.2 - 0.3))),
        yoke=0.5 * smooth(min(1.0, max(0.0, t * 2.0 - 0.4))),
        whip=0.15 * wave(min(t, 0.5), 2),
        out=smooth(min(1.0, t * 1.4)),
        eye=max(0.0, 0.9 - 1.1 * t),
    )


def _lantern(f, anchor, length, swing, level, group, slack=0.0):
    """A cord off the yoke and a lantern at its end, swung about the anchor.
    Slack shortens the cord as the lantern jumps up on it."""
    length *= 1.0 - 0.6 * slack
    x = anchor[0] + length * math.sin(swing)
    y = min(anchor[1] + length * math.cos(swing), FLOOR - 10)
    if length > 2:
        f.ribbon(
            [anchor, (x, y - 6)],
            [1.0, 1.0],
            SHADE_THIN,
            group=group + "c",
            outline=False,
        )
    f.polygon(
        [(x - 5, y - 6), (x + 5, y - 6), (x + 3, y - 9), (x - 3, y - 9)],
        HARDWARE,
        group=group,
    )
    f.ellipse((x, y), (5.0, 6.5), VOID, group=group)
    if level > 0.02:
        mat = JADE_HOT if level > 1.0 else GLOW if level > 0.5 else lit(level)
        f.ellipse((x, y), (3.6, 5.2), mat, group=group + "g")
    f.polygon(
        [(x - 4, y + 6), (x + 4, y + 6), (x + 3, y + 9), (x - 3, y + 9)],
        HARDWARE,
        group=group,
    )
    return x, y


def lantern_at(q: Pose, index: int):
    """Where a lantern hangs, without drawing anything: what a shot leaves."""
    f = Canvas(size=space.size, style=Style(rim=RIM, rim_strength=0.0, outline=OUTLINE))
    k, length, ph, _, _ = LANTERNS[index]
    body, yoke = _frame(q)
    return _lantern(f, yoke(k), length, _swing(q, ph), 0.5, "probe", q.slack)


def _swing(q, ph):
    return 0.13 * wave(q.t, 1, ph) + 0.04 * wave(q.t, 2, ph) + q.whip


def _frame(q: Pose):
    """The two maps from rest to this pose: one for what is on the bell,
    one for the yoke across its crown."""
    pivot = (CX, LIP)
    c, s = math.cos(q.lean), math.sin(q.lean)

    def body(p):
        x, y = p[0] - pivot[0], p[1] - pivot[1]
        return (
            pivot[0] + x * c - y * s + q.shift,
            pivot[1] + x * s + y * c + q.sink - q.lift,
        )

    crown = body((CX, TOP - 4))
    turn = q.lean + q.yoke
    yc, ys = math.cos(turn), math.sin(turn)

    def yoke(k):
        x, y = 102 * k, 3 * k * k
        return (crown[0] + x * yc - y * ys, crown[1] + x * ys + y * yc)

    return body, yoke


def _arm(f, socket, grip, out, mat, group):
    """A long thin arm from a socket in the bell's side up to the yoke,
    bent outward at the elbow."""
    mx, my = (socket[0] + grip[0]) / 2, (socket[1] + grip[1]) / 2
    elbow = (mx + out * 14, my - 8)
    f.ribbon(
        [socket, elbow, (grip[0], grip[1] + 3)],
        [9.0 if mat is SHADE else 8.0, 7.0, 5.0],
        mat,
        group=group,
    )
    f.ellipse(
        (grip[0], grip[1] + 1),
        (4.5, 4.5),
        SHADE_THIN if mat is SHADE else mat,
        group=group + "h",
    )


def draw(q: Pose) -> Canvas:
    f = Canvas(
        size=space.size,
        style=Style(rim=RIM, rim_strength=RIM_STRENGTH, outline=OUTLINE),
    )
    body, yoke = _frame(q)

    def level(index, base, ph):
        # One after another as it dies: the back of the yoke first.
        gone = q.out * (len(LANTERNS) + 1) - index
        dim = max(0.0, 1.0 - gone)
        return (base + 0.3 * pulse(q.t, (ph + 0.5) % 1, 0.15)) * dim

    # --- lanterns behind the bell ------------------------------------------------------
    for index, (k, length, ph, g, front) in enumerate(LANTERNS):
        if not front:
            _lantern(
                f,
                yoke(k),
                length,
                _swing(q, ph),
                level(index, g, ph),
                f"lb{index}",
                q.slack,
            )

    # --- the far arm, out of the bell's back and up to the pole ---------------------------
    _arm(f, body((CX - 44, TOP + 40)), yoke(-0.5), -1, SHADE_DEEP, "farArm")

    # --- legs and weighted boots ---------------------------------------------------------
    # A stride moves each boot forward through the air and back along the
    # floor; the far one is half a stride behind.
    def boot(x0, phase):
        if q.step is None:
            return x0, q.hop
        a = math.tau * (q.step + phase)
        return x0 + 9.0 * math.cos(a), q.hop + 7.0 * max(0.0, math.sin(a))

    fold = q.down
    fx, fy = boot(CX - 23, 0.5)
    nx, ny = boot(CX + 26, 0.0)
    far_hip = body((CX - 22, LIP - 6))
    near_hip = body((CX + 18, LIP - 6))
    if fold < 0.9:
        f.ribbon(
            [
                far_hip,
                (
                    (far_hip[0] + fx) / 2 - 6 - 6 * fold,
                    (far_hip[1] + FLOOR - 15 - fy) / 2,
                ),
                (fx, FLOOR - 15 - fy),
            ],
            [16.0, 15.0, 13.0],
            SHADE_DEEP,
            group="farLeg",
        )
    f.polygon(
        [
            (fx - 17, FLOOR - fy),
            (fx + 17, FLOOR - fy),
            (fx + 13, FLOOR - 15 - fy),
            (fx - 13, FLOOR - 15 - fy),
        ],
        SHADE_DEEP,
        group="farBoot",
    )
    if fold < 0.9:
        f.ribbon(
            [
                near_hip,
                (
                    (near_hip[0] + nx) / 2 + 8 + 6 * fold,
                    (near_hip[1] + FLOOR - 17 - ny) / 2,
                ),
                (nx, FLOOR - 17 - ny),
            ],
            [18.0, 16.0, 14.0],
            SHADE,
            group="leg",
        )
    f.polygon(
        [
            (nx - 20, FLOOR - ny),
            (nx + 20, FLOOR - ny),
            (nx + 14, FLOOR - 17 - ny),
            (nx - 16, FLOOR - 17 - ny),
        ],
        HARDWARE,
        normal=(0.2, -0.4, 0.9),
        group="boot",
    )
    f.capsule(
        (nx - 18, FLOOR - 8 - ny),
        (nx + 18, FLOOR - 8 - ny),
        1.5,
        SHADE_DEEP,
        group="boot",
        outline=False,
    )

    # --- the toll, sounding off the bell: jade arcs thrown off its sides -------------------------
    if 0.0 < q.ring < 1.0:
        mat = JADE if q.ring < 0.55 else lit(0.2)
        for side in (1, -1):
            for j, lag in enumerate((0.0, 0.25)):
                r = q.ring - lag
                if r <= 0:
                    continue
                reach = 80 + 70 * r
                arc = [
                    (
                        CX + side * reach * math.cos(a),
                        LIP - 10 - 0.75 * reach * math.sin(a),
                    )
                    for a in (0.15, 0.45, 0.75, 1.05)
                ]
                width = max(0.8, 3.0 * (1 - r))
                f.ribbon(
                    arc,
                    [width] * 4,
                    mat,
                    group=f"ring{side}{j}",
                    lines=False,
                    outline=False,
                )

    # --- the bell ----------------------------------------------------------------------------
    right = [body((CX + x, TOP + y)) for x, y in PROFILE]
    left = [body((CX - x, TOP + y)) for x, y in PROFILE]
    mouth = body((CX, LIP - 2))
    f.ellipse(mouth, (62.0, 8.0), VOID, rotation=q.lean, group="mouth")
    f.polygon(
        [body((CX, TOP))] + right + left[::-1],
        SHADE,
        normal=(0.3, -0.35, 0.9),
        bulge=0.75,
        group="bell",
    )

    def half(y):
        pts = [(0, 0)] + PROFILE
        for (w0, y0), (w1, y1) in zip(pts, pts[1:], strict=False):
            if y0 <= y <= y1:
                return w0 + (w1 - w0) * (y - y0) / max(1e-6, y1 - y0)
        return pts[-1][0]

    # riveted bands and the lip
    for y in (42, 96):
        w = half(y) - 1
        f.ribbon(
            [
                body((CX - w, TOP + y + 2)),
                body((CX, TOP + y - 1)),
                body((CX + w, TOP + y + 2)),
            ],
            [5.0, 5.0, 5.0],
            HARDWARE,
            group="band",
            lines=False,
        )
        for i in range(-3, 4):
            x, yy = body((CX + i * w / 3.6, TOP + y))
            f.pixels([(round(x), round(yy))], SHADE_DEEP, group="band", outline=False)
    f.ribbon(
        [body((CX - 70, LIP - 2)), body((CX, LIP - 4)), body((CX + 70, LIP - 2))],
        [7.0, 7.0, 7.0],
        HARDWARE,
        group="lip",
    )
    # weed caught on the lip, dripping
    for x, n, ph in ((-54, 12, 0.0), (-36, 8, 0.3), (42, 14, 0.6), (60, 9, 0.8)):
        d = n + 2 * wave(q.t, 1, ph) - 6 * q.slack
        root = body((CX + x, LIP))
        f.ribbon(
            [root, (root[0] + 1, root[1] + d * 0.5), (root[0] - 1, root[1] + d)],
            [4.0, 3.0, 1.5],
            SHADE_DEEP,
            group="weed",
            outline=False,
        )
    # a seam down the front, riveted
    for i in range(9):
        y = 24 + i * 20
        x, yy = body((CX + 8 + 0.18 * y, TOP + y))
        f.pixels([(round(x), round(yy))], SHADE_DEEP, group="bell", outline=False)
    f.ribbon(
        [
            body((CX + 10, TOP + 16)),
            body((CX + 14, TOP + 60)),
            body((CX + 22, LIP - 6)),
        ],
        [1.0, 1.0, 1.0],
        SHADE_DEEP,
        group="bell",
        outline=False,
    )
    # the crown: a lifting eye the pole rests in
    f.capsule(
        body((CX - 8, TOP + 2)), body((CX + 8, TOP + 2)), 3.0, HARDWARE, group="crown"
    )

    # --- the porthole --------------------------------------------------------------------------
    px, py = body(PORT)
    f.ellipse((px, py), (14.0, 15.0), HARDWARE, group="port")
    f.ellipse((px + 1, py), (10.0, 11.0), VOID, group="portGlass", outline=False)
    if q.eye > 0.04:
        look = max(0.0, q.eye - 0.45) * 2
        f.ellipse((px + 2 + 2 * look, py + 1), (5.0, 5.5), lit(q.eye), group="eye")
    for a in range(4):  # the porthole's bolts
        ang = a * math.pi / 2 + math.pi / 4
        f.pixels(
            [(round(px + 12 * math.cos(ang)), round(py + 13 * math.sin(ang)))],
            SHADE_DEEP,
            group="port",
            outline=False,
        )

    # --- the yoke across the crown, and the near arm steadying it ----------------------------------
    f.capsule(yoke(-1.0), yoke(1.0), 3.0, HARDWARE, group="yoke")
    turn = q.lean + q.yoke
    for k in (-1.0, 1.0):
        x, y = yoke(k)
        cap = (
            x + 2 * k * math.cos(turn) + 7 * math.sin(turn),
            y + 2 * k * math.sin(turn) - 7 * math.cos(turn),
        )
        f.capsule((x, y), cap, 2.0, HARDWARE, group="yoke")
    f.ellipse(body((CX + 47, TOP + 40)), (6.0, 7.0), HARDWARE, group="socket")
    _arm(f, body((CX + 44, TOP + 40)), yoke(0.52), 1, SHADE, "arm")

    # --- lanterns in front ------------------------------------------------------------------------
    for index, (k, length, ph, g, front) in enumerate(LANTERNS):
        if not front:
            continue
        lv = level(index, g, ph)
        if index == THROWN:
            if q.thrown:
                if q.regrow < 0.15:
                    continue
                length *= q.regrow
                lv *= q.regrow
            lv += 1.2 * q.flare
        _lantern(f, yoke(k), length, _swing(q, ph), lv, f"lf{index}", q.slack)
    return f


def frame(t: float) -> Canvas:
    """What the preview plays: the idle, by phase."""
    return draw(pose_at("idle", int(t * FRAMES) % FRAMES))


def strike_pose(clip: str) -> Pose:
    return pose_at(clip, STRIKE_FRAMES[clip])


def thrown_from() -> tuple[float, float]:
    """Where the flung lantern is on the frame it leaves the yoke, in H from
    the feet, facing right: the shot's `muzzle_h`."""
    q = replace(strike_pose("fling"), thrown=False)
    x, y = lantern_at(q, THROWN)
    return (x - MID) / 68.0, (FLOOR - y) / 68.0
