"""The abomination: a mass of a body under a crown of tendrils, all eyes.

The pack draws it as a black sun — a lumpy core, a corona of short spikes,
and a scatter of red pinpricks across its face — and then throws three of
those spikes out to three H to hit with. Nothing about that is worth losing:
the crown is what says the reach is the danger before it has reached, the
scatter of eyes is the only cluster of red in the game, and the lash is the
one attack in the chapter that comes from further away than it looks like it
can. So the shape stands, and what is added is weight and a face:

- one great eye on the side it turns on the player, half shut while it waits
  and opening as it gathers, so there is somewhere to look and the opening is
  the warning;
- the red lights the flesh around it, so the body is read as a lump of
  something wet rather than a hole in the room;
- four jointed legs, bent the wrong way and splayed wider than the body,
  solved from hip to foot so they keep their length while the feet stay
  planted;
- tendrils that are chains with springs in them: every segment chases the
  pose a little later than the one before it, so a tip lags, overshoots and
  settles, and the lash cracks like a whip instead of swinging like a spoke.

It is drawn on a cell wide enough for that lash with the body still on the
middle of it, so it turns around on the spot: that is why the cell is three
times as wide as the animal.
"""

from __future__ import annotations

import math
from dataclasses import dataclass, field, replace
from functools import cache

import numpy as np

from art.motion import smooth, wave
from art.pixels import as_pixels
from tinyworld import Canvas, Frame, Material, Style

from .palette import (
    EYE,
    EYE_DIM,
    EYE_HOT,
    OUTLINE,
    RIM,
    SHADE_DEEP,
    SHADE_DEEP_THIN,
    VOID,
)
from .space import space

TITLE = "the abomination"
HEIGHT_H = 1.4
# Wide enough for the lash, with the body still standing on the middle: the
# strike reaches 2.3 H ahead of the core, which is 157 px at the hero's grid.
CELL = 352

CLIPS = {
    "idle": (32, 12.0, True),
    "walk": (12, 16.0, True),
    "attack": (28, 20.0, False),
    "hurt": (6, 24.0, False),
    "dead": (24, 18.0, False),
    "climb": (16, 16.0, False),
}
# The frame the lash lands on: everything before it is the gather, which the
# game spreads over `windup_s` (enemies/enemy_types.yaml), so the tendrils are
# simulated at that pace too.
STRIKE = 12
WINDUP_S = 0.7
# How fast it walks (`movement_speed_h_s`), in px a second: a planted foot
# slides back at exactly this, so nothing skates.
WALK_PX_S = 1.4 * 68.0

MID = 176.0
CORE_Y = 108.0
FLOOR = 158.5
LASH_REACH = 157.0  # 2.3 H ahead of the core, where the hitbox ends
# Where the face of a ledge it climbs stands, from the middle of the cell: the
# game holds its middle half a body's collision width (0.3 H) off the side.
WALL_PX = 20.0

# The body's colours: the palette's hide a step lighter, so the mass holds
# its shape against the chapter's dark, and a fleshier step for the brow
# that rings the great eye. The red of the eyes is the only light it has of
# its own, and it lights what is around it (`Body.finish`).
HIDE = Material(
    ["#07060f", "#0d0b1b", "#16122a", "#211b3b", "#2e2650"],
    line="#040308",
    ambient=0.10,
)
BROW = Material(
    ["#0b0918", "#161229", "#231d3e", "#322a58"], line="#040308", ambient=0.12
)
LIMB = Material(
    ["#05040c", "#0b0918", "#13102a", "#1c1834", "#28214a"],
    line="#040308",
    ambient=0.10,
)
# A tendril is a few pixels across, so the backlight would run the length
# of it and turn it into a lit wire: it has no rim, and its top step is
# lighter instead, so its upper side still catches the light.
TENDRIL = Material(
    ["#05040c", "#0b0918", "#14112b", "#201b3c", "#2f2853"],
    line="#040308",
    ambient=0.10,
    rim=False,
)
RIM_STRENGTH = 0.42
GLOW = np.array([118.0, 20.0, 64.0])

# The mass is an ellipse with a few swellings worked into its edge: each is
# an angle it sits at, how far out it pushes and how wide a stretch of the
# edge it carries. Lumps belong in the outline and nowhere else — an ellipse
# laid over another draws its own rim straight across the body, and the eye
# reads that as a circle rather than as a swelling.
MASS_RX, MASS_RY = 26.0, 24.0
MASS_LUMPS = ((0.55, 2.6, 0.8), (2.05, -2.2, 0.7), (3.40, 2.2, 0.9), (4.85, -1.8, 0.7))
MASS_POINTS = 36
# The body turns about a point low in it, where the legs carry it.
PIVOT = 16.0

# Each tendril of the crown: the angle it leaves the mass at (0 is to the
# right, counter-clockwise), how long it is, how thick at the root, how far
# it curls, and whether it is one of the back ones.
TENDRILS = (
    (0.10, 20, 3.6, -0.5, False),
    (0.42, 17, 3.2, -0.4, False),
    (0.72, 21, 3.6, -0.3, False),
    (1.02, 16, 3.0, 0.2, False),
    (1.32, 19, 3.4, 0.3, False),
    (1.64, 15, 2.8, 0.4, True),
    (1.96, 20, 3.4, 0.4, True),
    (2.28, 16, 3.0, 0.5, True),
    (2.58, 19, 3.2, 0.5, True),
    (2.90, 14, 2.6, 0.4, True),
    (3.46, 13, 2.6, 0.3, True),
    (5.62, 15, 2.8, -0.5, False),
    (5.95, 18, 3.2, -0.6, False),
)
# A tendril is this many links; each chases its pose on a spring that is
# stiff at the root and loose at the tip, so a tip trails its root.
LINKS = 8
OMEGA_ROOT, OMEGA_TIP, DAMPING = 46.0, 16.0, 0.42
STEP_S = 1 / 400

# An eye is never a square of red: it is one pixel of core with a few dimmer
# ones falling off it, and no two fall the same way. These are the shapes
# the scatter draws from, as offsets from the core pixel — the first entry
# of each is what burns, the rest are what it bleeds into.
EYE_SHAPES = (
    (((0, 0),), ((1, 0), (0, 1), (-1, 0), (0, -1))),
    (((0, 0), (1, 0)), ((0, -1), (2, 0), (1, 1), (-1, 0))),
    (((0, 0),), ((1, 0), (0, 1), (1, 1))),
    (((0, 0), (0, 1)), ((-1, 0), (1, 1), (1, -1), (0, 2))),
    (((0, 0),), ((-1, 1), (1, 0))),
    (((0, 0), (1, 1)), ((1, 0), (0, 1), (2, 1), (-1, 0))),
)
# The great eye, as an offset from the core: on the face it turns on the
# player, where the scatter is thickest.
GREAT_EYE = (12.0, -2.0)
# The scatter, as offsets from the core: never a pattern, none close enough
# to the great eye to crowd it, and few enough that each survives being drawn
# at play size; every one that burns has a core two pixels across. The third number picks the shape, the
# fourth whether it is one of the ones that burns.
EYES = tuple(
    e
    for e in (
        (-14, -12, 1, 1),
        (-6, -16, 2, 0),
        (2, -13, 3, 1),
        (-16, -3, 2, 0),
        (-8, -6, 5, 1),
        (-1, -3, 4, 0),
        (-12, 5, 3, 1),
        (-3, 4, 2, 0),
        (3, 9, 5, 1),
        (-6, 12, 4, 0),
        (12, 10, 1, 1),
    )
    if math.hypot(e[0] - GREAT_EYE[0], e[1] - GREAT_EYE[1]) > 8.0
)
# The order they go out in as it dies: a scatter too.
EYE_OUT = tuple((k * 0.618034) % 1.0 for k in range(len(EYES)))

# The four legs: where the hip sits on the body (as an offset from the
# core), where the foot stands (from the middle of the cell), whether it is
# a near one, and where in the walk it plants. They are put down near back,
# near front, far back, far front, a walk's lateral sequence.
LEGS = (
    (-16.0, 8.0, -38.0, False, 0.5),
    (18.0, 8.0, 42.0, False, 0.75),
    (-15.0, 16.0, -50.0, True, 0.0),
    (15.0, 16.0, 56.0, True, 0.25),
)
THIGH, SHIN = 31.0, 59.0
# The share of a stride a foot is planted for, and so the length of a stride.
STANCE = 0.62

# The square of the idle's first frame the off-screen marker shows: the
# mass is the head, so it is the mass.
HEAD_PX = (148, 78, 56)


@dataclass
class Pose:
    mid: float = MID
    core: float = CORE_Y
    sink: float = 0.0  # the mass settling onto its legs, in px
    rot: float = 0.0  # the body turned forward (+) or reared back (-), radians
    squash: float = 1.0  # the mass losing its height (and gaining width)
    wobble: float = 0.0  # its flesh still moving after a jolt
    shake: float = 0.0  # a tremble, in px
    writhe: float = 0.0  # the clock the crown turns on
    coil: float = 0.0  # the forward tendrils drawn back over the body
    lash: float = 0.0  # and thrown out, 0..1
    sag: float = 0.0  # the crown going limp, toward the floor
    flinch: float = 0.0  # the crown pulled in from a blow
    gape: float = 0.6  # the great eye: 0 shut, 1 open; past 1 it burns
    glow: float = 0.0  # the lash's tips lit as it gathers
    eyes: float = 1.0  # 0 all out, 1 open; past 1 they burn
    # Each foot as (from the middle of the cell, lift off the floor).
    feet: tuple = field(default_factory=lambda: tuple((leg[2], 0.0) for leg in LEGS))
    # The tendrils' links, as angles, once the springs have had their say.
    chains: tuple = ()


class Body(Canvas):
    """A frame whose eyes light the flesh round them: each glow is a point,
    how strongly and how far, mixed into the body in a few dithered steps so
    it stays pixel art."""

    def __init__(self, *, size, style=None, glows=None):
        super().__init__(size=size, style=style)
        self.glows = [] if glows is None else glows

    def render(self):
        img, em = as_pixels(super().render())
        if not self.glows:
            return Frame(img, em)
        light = np.zeros(self.alpha.shape)
        for x, y, strength, reach in self.glows:
            light += strength * np.exp(
                -((space.geometry.xx - x) ** 2 + (space.geometry.yy - y) ** 2)
                / reach**2
            )
        light = np.clip(light + space.geometry.bayer * 0.12, 0, 0.62)
        light = np.floor(light / 0.14) * 0.14
        lit = self.alpha & ~em & (light > 0)
        rgb = img[..., :3].astype(np.float64)
        rgb[lit] = rgb[lit] * (1 - light[lit, None]) + GLOW * light[lit, None]
        img[..., :3] = np.clip(rgb, 0, 255).astype(np.uint8)
        return Frame(img, em)


def _centre(p: Pose):
    return p.mid + p.shake, p.core + p.sink


def _on_body(p: Pose, dx, dy):
    """A point given as an offset from the core at rest, squashed with the
    body and turned with it about its pivot."""
    cx, cy = _centre(p)
    sx, sy = dx / p.squash**0.5, (dy - PIVOT) * p.squash
    c, s = math.cos(p.rot), math.sin(p.rot)
    return (cx + sx * c - sy * s, cy + PIVOT + sx * s + sy * c)


def _swell(ang):
    swell = 0.0
    for at, far, width in MASS_LUMPS:
        d = (ang - at + math.pi) % math.tau - math.pi
        swell += far * math.exp(-((d / width) ** 2))
    return swell


def _edge(ang):
    """How far the outline of the mass at rest is from the core at `ang`."""
    c, s = math.cos(ang), math.sin(ang)
    return 1 / math.hypot(c / MASS_RX, s / MASS_RY) + _swell(ang)


def _mass_outline(p: Pose):
    """The closed outline of the body, smooth enough that no segment of it
    reads as a straight edge at the size it is played."""
    pts = []
    for i in range(MASS_POINTS):
        ang = math.tau * i / MASS_POINTS
        swell = _swell(ang) + p.wobble * 1.6 * math.sin(3 * ang + math.tau * p.writhe)
        pts.append(
            _on_body(
                p, math.cos(ang) * (MASS_RX + swell), -math.sin(ang) * (MASS_RY + swell)
            )
        )
    return pts


def _ik(hip, foot, out):
    """The knee of a leg from hip to foot: two bones that keep their
    length, the joint thrown up and away from the body like a spider's."""
    dx, dy = foot[0] - hip[0], foot[1] - hip[1]
    reach = math.hypot(dx, dy) or 1e-6
    ux, uy = dx / reach, dy / reach
    d = min(max(reach, abs(THIGH - SHIN) + 0.5), THIGH + SHIN - 0.5)
    along = (THIGH**2 - SHIN**2 + d * d) / (2 * d)
    h = math.sqrt(max(0.0, THIGH**2 - along**2))
    bx, by = hip[0] + ux * along, hip[1] + uy * along
    a, b = (bx - uy * h, by + ux * h), (bx + uy * h, by - ux * h)
    return max((a, b), key=lambda k: -k[1] + 0.15 * out * k[0])


def _forward(angle):
    """How much a tendril leaving the mass at `angle` is one of the ones it
    strikes with: all of it straight ahead, none of it past about 57° off.
    A soft falloff would leave a half-thrown tendril pointing at the sky."""
    return smooth((math.cos(angle) - 0.55) / 0.45)


def _targets(p: Pose, j: int):
    """Where tendril `j` wants its links to point, and how long each is. A
    forward one is also what the thing hits with: `coil` gathers it up and
    back over the mass and `lash` throws it out low along the floor, and how
    much of either it takes is how far forward it points to begin with."""
    angle, length, _, curl, _ = TENDRILS[j]
    a = (angle + math.pi) % math.tau - math.pi  # -pi..pi, 0 dead ahead
    forward = _forward(angle)
    base = a * (1 - p.coil * forward) + (2.1 + a * 0.3) * (p.coil * forward)
    # The thrown ones converge, fanned a little: a fan of spokes reads as a
    # sun, and this has to read as whips.
    aim = a * 0.28 - 0.16 + (0.07 if j % 2 else -0.05)
    base = base * (1 - p.lash * forward) + aim * (p.lash * forward)
    base += p.flinch * (math.pi / 2 - base) * 0.6
    base -= p.rot
    bend = (
        curl * 1.1 + p.coil * forward * 1.3 + p.flinch * 0.9 * (1 if curl >= 0 else -1)
    )
    bend += p.lash * forward * 0.22 * (1 if j % 2 else -1)
    swim = 0.34 * (1 - p.lash * forward) * (1 - min(1.0, p.sag))
    # The length follows the arc rather than leading it: a whip overhead is
    # still short, and it pays out on the way down, which is the crack. The
    # gathered ones are drawn out a little, so the coil reads.
    # A limp one falls to the side it hangs on and lies fanned on the floor,
    # where it can still be seen, rather than straight down behind the mass.
    floor = -0.35 if math.cos(angle) > 0 else math.pi + 0.35
    reach = (
        length + (LASH_REACH - length) * forward * p.lash**2.5 + 12.0 * p.coil * forward
    )
    out = []
    for k in range(LINKS):
        s = (k + 0.5) / LINKS
        phi = base + bend * s
        phi += swim * s * math.sin(math.tau * p.writhe + angle * 2.1 - s * 2.6)
        down = (floor - phi + math.pi) % math.tau - math.pi
        phi += p.sag * down * (0.3 + 0.6 * s)
        out.append(phi)
    return out, reach / LINKS


def draw(p: Pose) -> Canvas:
    f = Body(
        size=space.size,
        style=Style(rim=RIM, rim_strength=RIM_STRENGTH, outline=OUTLINE),
    )
    chains = p.chains or tuple(tuple(_targets(p, j)[0]) for j in range(len(TENDRILS)))

    def tendril(j, mat, group):
        angle, length, width, _, _ = TENDRILS[j]
        forward = _forward(angle)
        _, link = _targets(p, j)
        # It grows out of the edge of the mass, clear of the face.
        edge = _edge(angle) - 4.0
        x, y = _on_body(p, math.cos(angle) * edge, -math.sin(angle) * edge)
        pts = [(x, y)]
        for phi in chains[j]:
            x, y = x + math.cos(phi) * link, y - math.sin(phi) * link
            # Nothing of it goes under the floor it stands on: a tendril
            # that reaches it lies along it and is dragged.
            y = min(FLOOR - 2, y)
            pts.append((x, y))
        root = (
            width
            * (1.0 + p.lash * forward * 0.6 + 0.4 * p.coil * forward)
            * (1.0 + 0.2 * p.flinch)
        )
        widths = [
            max(0.9, 1.25 * root * (1 - k / LINKS) ** 0.7) for k in range(LINKS + 1)
        ]
        f.ribbon(pts, widths, mat, group=f"{group}{j}")
        if p.glow > 0.05 and forward > 0.25:
            # The gathering whips light up from the tip down: a red edge
            # running along them while the great eye opens.
            lit = pts[-4:]
            f.pixels(lit[1:], EYE_DIM, group="eyes", lines=False)
            f.pixels(
                lit[-2:], EYE if p.glow > 0.6 else EYE_DIM, group="eyes", lines=False
            )
            for x, y in lit[1:]:
                f.glows.append((x, y, 0.55 * p.glow, 5.0))

    def leg(spec, foot, mat):
        hip_dx, hip_dy, rest, near, _ = spec
        out = 1.0 if rest > 0 else -1.0
        hip = _on_body(p, hip_dx, hip_dy)
        ankle = (MID + foot[0], FLOOR - 2.5 - foot[1])
        knee = _ik(hip, ankle, out)
        toe = (ankle[0] + out * 5.5, min(FLOOR - 1.0, ankle[1] + 2.0))
        group = f"leg{rest}"
        f.capsule(hip, knee, 4.6, mat, end_radius=3.4, group=group)
        f.ellipse(knee, (3.8, 3.6), mat, group=group)
        f.capsule(knee, ankle, 3.4, mat, end_radius=1.6, group=group)
        f.capsule(ankle, toe, 2.0, mat, end_radius=0.7, group=group)

    for j, (*_, back) in enumerate(TENDRILS):
        if back:
            tendril(j, SHADE_DEEP_THIN, "back")

    for spec, foot in zip(LEGS, p.feet):
        if not spec[3]:
            leg(spec, foot, SHADE_DEEP)

    mass = space.geometry.poly(_mass_outline(p), normal=(-0.15, -0.3, 1), bulge=0.92)
    f.draw(mass, HIDE, group="mass", light_bias=-0.06)
    flesh = mass.mask

    # --- the scatter of eyes: a field of them, a few always shut ------------
    if p.eyes > 0.02:
        for k, (dx, dy, shape, bright) in enumerate(EYES):
            if math.sin(math.tau * (p.writhe * 2 + k * 0.137)) < -0.88:
                continue
            if EYE_OUT[k] * 0.95 >= p.eyes:
                continue
            core, falloff = EYE_SHAPES[shape]
            x, y = _on_body(p, dx, dy)
            x, y = round(x), round(y)
            f.pixels(
                [(x + ox, y + oy) for ox, oy in falloff],
                EYE_DIM,
                group="eyes",
                lines=False,
                clip=flesh,
            )
            hot = bright or p.eyes > 1.2
            f.pixels(
                [(x + ox, y + oy) for ox, oy in core],
                EYE_HOT if hot else EYE,
                group="eyes",
                lines=False,
                clip=flesh,
            )
            f.glows.append((x, y, (0.16 if bright else 0.1) * min(p.eyes, 1.7), 4.5))

    # --- the great eye -------------------------------------------------------
    ex, ey = _on_body(p, *GREAT_EYE)
    # A heavy brow over it, which is what the lid slides under.
    f.ellipse(
        (ex - 0.4, ey - 2.2), (9.2, 4.8 * p.squash), BROW, group="brow", clip=flesh
    )
    gape = min(max(p.gape, 0.0), 1.35)
    lid = 4.6 * min(gape, 1.0) * p.squash
    if lid < 0.9:
        f.capsule((ex - 6.6, ey + 0.4), (ex + 6.6, ey + 0.4), 0.7, VOID, group="eye")
        f.glows.append((ex, ey + 1, 0.12, 6.0))
    else:
        socket = space.geometry.ellipse((ex, ey), 7.5, lid)
        f.draw(socket, VOID, group="eye")
        look = ex + 1.3
        f.ellipse((look, ey), (4.6, 4.6), EYE_DIM, group="eye", clip=socket.mask)
        f.ellipse(
            (look, ey),
            (3.2, 3.2),
            EYE_HOT if gape > 1.0 else EYE,
            group="eye",
            clip=socket.mask,
        )
        slit = 0.55 if gape > 1.0 else 0.95
        if lid > 2.6:
            f.capsule(
                (look, ey - 3.5),
                (look, ey + 3.5),
                slit,
                VOID,
                group="pupil",
                clip=socket.mask,
                lines=False,
            )
        f.glows.append((ex + 1, ey, 0.5 * min(gape, 1.35), 10.0))

    for spec, foot in zip(LEGS, p.feet):
        if spec[3]:
            leg(spec, foot, LIMB)

    for j, (*_, back) in enumerate(TENDRILS):
        if not back:
            tendril(j, TENDRIL, "crown")
    return f


# --- the moves ---------------------------------------------------------------

# The attack as keys: the frame each is reached on and what changes there;
# between them it eases. It gathers over the long telegraph the reach asks
# for, dips first so the rearing reads as a rearing, holds trembling, throws
# (one frame of the throw in flight, so the eye sees it travel), lands with
# everything out, then lets the tendrils fall and drags them home along the
# floor: a long opening, which is the price of the reach.
ATTACK = (
    (0, dict()),
    (2, dict(sink=3.0, rot=0.05, squash=0.94, coil=-0.15, gape=0.7, eyes=1.1)),
    (
        8,
        dict(
            sink=-3.5,
            rot=-0.24,
            mid=-4,
            squash=1.07,
            coil=1.0,
            gape=1.0,
            glow=0.8,
            eyes=1.4,
        ),
    ),
    (
        10,
        dict(
            sink=-4.0,
            rot=-0.25,
            mid=-4,
            squash=1.08,
            coil=1.0,
            gape=1.1,
            glow=1.0,
            eyes=1.45,
        ),
    ),
    (
        11,
        dict(
            sink=1.0,
            rot=0.08,
            mid=4,
            squash=0.93,
            coil=0.25,
            lash=0.55,
            gape=1.2,
            glow=1.0,
            eyes=1.5,
        ),
    ),
    (
        12,
        dict(
            sink=4.0,
            rot=0.2,
            mid=8,
            squash=0.85,
            lash=1.0,
            gape=1.3,
            glow=0.6,
            eyes=1.7,
        ),
    ),
    (
        14,
        dict(
            sink=3.2,
            rot=0.16,
            mid=7,
            squash=0.9,
            lash=0.95,
            sag=0.55,
            gape=1.1,
            glow=0.2,
            eyes=1.5,
        ),
    ),
    (
        17,
        dict(
            sink=2.5,
            rot=0.1,
            mid=5,
            squash=0.96,
            lash=0.85,
            sag=0.8,
            gape=0.8,
            eyes=1.2,
        ),
    ),
    (23, dict(sink=1.4, rot=0.02, mid=1, squash=1.01, lash=0.1, sag=0.3, gape=0.6)),
    (27, dict()),
)
REST = dict(
    sink=1.0,
    rot=0.0,
    mid=0.0,
    squash=1.0,
    coil=0.0,
    lash=0.0,
    sag=0.0,
    gape=0.6,
    glow=0.0,
    eyes=1.0,
)


def _keyed(keys, x):
    for (f0, k0), (f1, k1) in zip(keys, keys[1:]):
        if x <= f1:
            u = smooth((x - f0) / (f1 - f0))
            a, b = {**REST, **k0}, {**REST, **k1}
            return {n: a[n] + (b[n] - a[n]) * u for n in REST}
    return {**REST, **keys[-1][1]}


def _walk_feet(t):
    """Each foot planted for `STANCE` of the stride and sliding back under the
    body at its walking pace, then lifted heel first and swung forward."""
    period = CLIPS["walk"][0] / CLIPS["walk"][1]
    stride = WALK_PX_S * STANCE * period
    feet = []
    for _, _, rest, _, at in LEGS:
        u = (t - at) % 1.0
        if u < STANCE:
            feet.append((rest + stride / 2 - stride * u / STANCE, 0.0))
        else:
            v = (u - STANCE) / (1 - STANCE)
            feet.append(
                (
                    rest - stride / 2 + stride * smooth(v),
                    6.5 * math.sin(math.pi * v**0.85),
                )
            )
    return feet


def key(clip: str, x: float) -> Pose:
    """The pose at frame position `x` (fractional between frames), before the
    tendrils' springs have been run."""
    frames = CLIPS[clip][0]
    t = x / frames
    if clip == "idle":
        breath = wave(t, 1)
        blink = max(0.0, 1.0 - abs(t - 0.72) / 0.045)
        return Pose(
            sink=1.0 + 0.9 * breath,
            squash=1.0 - 0.022 * breath,
            wobble=0.12 * wave(t, 2),
            writhe=2 * t,
            gape=0.6 * (1.0 - smooth(blink * 1.6)),
        )
    if clip == "walk":
        # Every foot that lands sends a jolt up into the mass, which dips,
        # flattens and jiggles back.
        period = frames / CLIPS["walk"][1]
        dip = 0.0
        for *_, at in LEGS:
            since = ((t - at) % 1.0) * period
            dip += 0.5 * math.exp(-since / 0.11) * math.cos(math.tau * since / 0.24)
        return Pose(
            sink=1.4 + 1.3 * dip,
            rot=0.05 + 0.015 * wave(t, 2),
            squash=1.0 - 0.03 * dip,
            wobble=0.35 * dip,
            writhe=t,
            sag=0.05 * dip,
            feet=tuple(_walk_feet(t)),
        )
    if clip == "attack":
        k = _keyed(ATTACK, x)
        shake = 1.1 * math.cos(math.pi * x) if 8.5 <= x <= 10.6 else 0.0
        return Pose(
            mid=MID + k["mid"],
            sink=k["sink"],
            rot=k["rot"],
            squash=k["squash"],
            wobble=0.5 * max(0.0, 1 - abs(x - 12.5) / 3),
            shake=shake,
            writhe=0.3 * t,
            coil=k["coil"],
            lash=k["lash"],
            sag=k["sag"],
            gape=k["gape"],
            glow=k["glow"],
            eyes=k["eyes"],
        )
    if clip == "climb":
        # Hauling itself up a ledge's side, which stands ahead of it: the
        # game raises it along the side and pulls it over the lip, spreading
        # the clip over the whole climb. It hangs reared back off the face,
        # the front feet planted on it and walked up hand over hand, the
        # hind ones scrabbling under it and the forward tendrils hooked up
        # over the lip; over the last part it tips forward onto the top and
        # its legs come back under it.
        k = x / (frames - 1)
        over = smooth((k - 0.72) / 0.28)
        hold = 1 - over
        haul = math.tau * 3 * min(k, 0.72) / 0.72
        feet = []
        for _, _, rest, _, at in LEGS:
            beat = math.sin(haul + math.tau * at)
            if rest > 0:
                on_face = (WALL_PX, 34.0 + 9.0 * beat)
            else:
                on_face = (rest * 0.45 + 12.0, 6.0 + 5.0 * max(0.0, beat))
            feet.append((rest + (on_face[0] - rest) * hold, on_face[1] * hold))
        return Pose(
            mid=MID - 9.0 * hold,
            sink=1.0 + 1.6 * math.sin(haul) * hold,
            rot=-0.5 * hold + 0.18 * math.sin(math.pi * over),
            squash=1.0 - 0.05 * hold,
            wobble=0.3 * abs(math.sin(haul)) * hold + 0.4 * math.sin(math.pi * over),
            writhe=t,
            coil=0.55 * hold,
            flinch=0.3 * hold,
            gape=0.85,
            feet=tuple(feet),
        )
    if clip == "hurt":
        k = x / (frames - 1)
        # The blow lands at full strength and is held a beat before it eases.
        r = math.exp(-3.0 * k) * math.cos(3.2 * k) * (1 + 0.3 * max(0.0, 1 - x))
        return Pose(
            mid=MID - 5.0 * r,
            sink=1.0 + 3.0 * r,
            rot=-0.14 * r,
            squash=1.0 - 0.12 * r,
            wobble=1.0 * r,
            flinch=max(0.0, r),
            gape=0.0 if k < 0.6 else 0.6 * (k - 0.6) / 0.4,
            eyes=1.0 - 0.75 * max(0.0, r),
        )
    # Dead: it staggers, the crown goes slack and falls fanned out along the
    # floor, the feet skid out and the knees fold up like a dead spider's,
    # near ones first, the mass drops onto the floor, flattens and bounces
    # once, and the eyes go out a few at a time, two of the scatter lingering
    # after the great one has shut.
    stagger = smooth(x / 3) * (1 - smooth((x - 3) / 4))
    fall = smooth((x - 3) / 7)
    after = x - 10
    bounce = math.exp(-after / 2.5) * math.cos(after * 1.4) if after > 0 else 0.0
    squash = 1.0 - 0.4 * fall**2 if after <= 0 else 0.7 - 0.1 * bounce
    rest_core = FLOOR - 1.5 - MASS_RY * squash
    core = CORE_Y + (rest_core - 1.0 - CORE_Y) * fall if after <= 0 else rest_core - 1.0
    eyes = max(0.1 if x < 22 else 0.0, 1.3 - max(0.0, x - 4) / 14 * 1.3)
    feet = []
    for _, _, rest, near, _ in LEGS:
        curl = smooth((x - 4 - (0.0 if near else 2.5)) / 7)
        # The feet skid out as the body drops onto its hips, just far enough
        # that each knee is thrown up beside it rather than across it.
        feet.append((rest + (20.0 if rest > 0 else -20.0) * curl, 0.0))
    return Pose(
        mid=MID - 4.0 * smooth(x / 4),
        core=core,
        sink=1.0,
        rot=-0.12 * stagger + 0.06 * fall,
        squash=squash,
        wobble=0.8 * bounce + 0.3 * stagger,
        writhe=0.2 * t,
        sag=smooth((x - 2) / 6),
        flinch=0.6 * stagger,
        gape=0.9 * (1 - smooth((x - 12) / 8)),
        eyes=eyes,
        feet=tuple(feet),
    )


def _durations(clip):
    frames, fps, _ = CLIPS[clip]
    return [
        WINDUP_S / STRIKE if clip == "attack" and i < STRIKE else 1 / fps
        for i in range(frames)
    ]


@cache
def _clip(clip: str) -> tuple[Pose, ...]:
    """Every frame of a clip with its tendrils run on their springs, at the
    pace the game plays it. A loop is run three times round and its last lap
    kept, so it closes on itself; a one-shot starts from the idle's rest, so
    the crown is still catching up with whatever the clip opens on."""
    frames, _, loops = CLIPS[clip]
    durations = _durations(clip)
    starts = np.concatenate([[0.0], np.cumsum(durations)])
    n = len(TENDRILS)
    first = key("idle", 0) if not loops else key(clip, 0)
    phi = np.array([_targets(first, j)[0] for j in range(n)])
    vel = np.zeros_like(phi)
    s = (np.arange(LINKS) + 0.5) / LINKS
    omega = OMEGA_ROOT * (OMEGA_TIP / OMEGA_ROOT) ** s
    forward = np.array([_forward(a) for a, *_ in TENDRILS])

    def run(p, seconds):
        nonlocal phi, vel
        target = np.array([_targets(p, j)[0] for j in range(n)])
        # A tendril about to strike is tensed: its links follow hard.
        w = omega[None, :] * (1 + 2.5 * p.lash * forward[:, None])
        for _ in range(max(1, round(seconds / STEP_S))):
            vel += (w * w * (target - phi) - 2 * DAMPING * w * vel) * STEP_S
            phi += vel * STEP_S

    laps = 3 if loops else 1
    if not loops:
        run(key("idle", 0), 0.8)
    out = []
    for lap in range(laps):
        for i in range(frames):
            if lap == laps - 1:
                out.append(replace(key(clip, i), chains=tuple(map(tuple, phi))))
            # Between this frame and the next, the pose eases on, and the
            # springs are run against it a few times a frame.
            sub = 4
            for q in range(sub):
                x = i + (q + 0.5) / sub
                if not loops:
                    x = min(x, frames - 1)
                run(key(clip, x % frames), (starts[i + 1] - starts[i]) / sub)
    return tuple(out)


def pose_at(clip: str, i: int) -> Pose:
    return _clip(clip)[i]


FRAMES, FPS = CLIPS["idle"][0], CLIPS["idle"][1]


def frame(t: float) -> Canvas:
    return draw(pose_at("idle", round(t * FRAMES) % FRAMES))
