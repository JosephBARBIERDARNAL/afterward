"""The Sun Dial, the Glass Dunes' boss.

The chapter's casters learned to throw the sun back; this is the engine they
were cut from. A sundial the size of a courtyard's middle, planted where the
shadows used to be read, still keeping an hour nobody else keeps.

- it is a monument before it is a machine: a round plinth of three tiers,
  sunk to its first step in sand, every face cut with hour notches; on top a
  dial plate with its ring of hours, and on the plate a great bronze drum
  turned to the right on a collar, its face the Heliograph's face grown
  heavy, turned three-quarter to us so its dial reads: an hour ring round
  the lens, a crown of bronze rays round the rim (the sun it keeps) and a
  low brow over the eye. Wide and still at the bottom, everything that moves
  is up high;
- the gnomon is the menace: one long triangular blade raked up and back off
  the drum like a sail, a row of five mirror panes standing off its upper
  edge. It is what sweeps the strip of burning light across the floor, so
  it is the one big shape that turns. The panes are framed rectangles, not
  the Heliograph's leaves, and each sits in a black seat so it stays a pane
  under bloom: facets on the low and mid steps, only the ridge and a glint
  reach the pale top;
- the weak point is the lens on the drum's face, and it is shut: an iris of
  bronze blades over it, a crack of light at its centre. After a big blast
  the iris stays open, and that is when it can be hurt. Its refracted
  copies are this lens drawn again, so the shape alone gives nothing away;
- the light lives in the cuts: the hour notches hum a dim glass blue, a
  brighter pulse running round them, so the stone looks charged without
  any surface of it glowing.

Its idle: the gnomon ticks a little way round and back like a clock hand,
holding still between ticks; the panes turn on their spokes one after
another, so a glint runs up the row from the drum to the tip; when it gets
there the iris breathes open a crack and the lens brightens, then shuts.
The hour rings on the plate and the drum creep round one notch a loop.
"""

from __future__ import annotations

import math
from dataclasses import dataclass

from art.motion import TAU, pulse, smooth
from tinyworld import Canvas, Material, Style

from .palette import (
    BODY,
    BODY_DEEP,
    OUTLINE,
    RIM,
    RIM_STRENGTH,
    eye,
    glass,
    use_cell,
)
from .space import space

TITLE = "The Sun Dial"
HEIGHT_H = 4.15
CELL = 352
FLOOR = CELL - 1

CLIPS = {
    "idle": (60, 20.0, True),
}

use_cell(CELL)

# Where the engine stands: the plinth's axis, and the drum on top of it.
MID = 186.0
DRUM_Y = 218.0
DRUM_R = 54.0
# The drum's back rim and face: their centres and half-widths.
BACK_X, BACK_RX = MID - 22.0, 30.0
FACE_X, FACE_RX = MID + 2.0, 38.0
# The plinth's tiers, bottom to top: half-width, depth of its round top seen
# from a little above, top row, bottom row. The top one is the dial plate.
TIERS = [
    (118.0, 12.0, 314.0, 362.0),
    (96.0, 10.0, 298.0, 316.0),
    (76.0, 8.0, 285.0, 300.0),
]
# Cracks in the plinth's faces: polylines from the axis.
CRACKS = [
    [(-104.0, 318.0), (-98.0, 326.0), (-100.0, 333.0), (-94.0, 340.0)],
    [(58.0, 300.0), (62.0, 306.0), (60.0, 312.0)],
    [(86.0, 326.0), (80.0, 333.0), (83.0, 339.0)],
    [(-60.0, 287.0), (-56.0, 294.0)],
]
HOURS = 24
PANES = 5
# The gnomon at rest: its root on the drum's crown, the angle it is raked up
# and back at, and its length.
ARM_ROOT = (MID - 10.0, DRUM_Y - 50.0)
ARM_ANGLE = -2.5
ARM_LENGTH = 120.0

EDGE = Material([OUTLINE], rim=False, ambient=1.0, dither=0)
GLINT = Material(["#F2FAFF"], emissive=True)
# The frames, spokes and blades: lit bronze that holds a line.
FRAME = Material(
    ["#24140C", "#3A2414", "#56361C", "#74502A"],
    line="#120A06",
    ambient=0.35,
    dither=0,
    rim=False,
)
# The cut of an engraving: a step under the darkest bronze.
CUT = Material(["#0A0603"], rim=False, ambient=1.0, dither=0)
# The hum in the cuts: the glass ramp's low steps, one colour each, so a
# notch is never a bright blob.
HUM = [
    Material(["#122436"], emissive=True),
    Material(["#24527E"], emissive=True),
    Material(["#4A8CC8"], emissive=True),
]
# The sunlit edge of a tier's top.
LIP = Material(["#8A6234"], rim=False, ambient=1.0, dither=0)
LIP_DEEP = Material(["#6A4626"], rim=False, ambient=1.0, dither=0)
# The mirrors' glass, one step each: the pane and the sheen across it.
GLASS_LOW = Material(["#24527E"], emissive=True)
GLASS_MID = Material(["#4A8CC8"], emissive=True)
# The sand it is sunk in: a warm step or two under the room's sand, so the
# drift reads as ground heaped against it and not as part of the backdrop.
SAND = Material(
    ["#7E5E38", "#9A7748", "#B08C58", "#C4A26A"],
    line="#5E4428",
    ambient=0.42,
    dither=0.05,
    rim=False,
)


@dataclass
class Pose:
    """Where the Sun Dial is, in the terms the drawing uses."""

    sweep: float = 0.0  # the gnomon turned round from rest, radians
    turn: float = 0.0  # the panes turning on their spokes, in turns
    iris: float = 0.25  # the iris over the lens, 0 shut to 1 wide
    glow: float = 0.3  # the light in the lens, 0 to 1
    creep: float = 0.0  # the hour rings turned round, in notches
    hum: float = 0.0  # where the pulse round the cuts is, in turns


def _ticked(t: float, ticks: int) -> float:
    """`t` advanced in `ticks` jumps: a quick move and a long hold."""
    k = math.floor(t * ticks)
    return (k + smooth((t * ticks - k) / 0.25)) / ticks


def pose_at(clip: str, i: int) -> Pose:
    n = CLIPS[clip][0]
    t = i / n
    # The gnomon ticks out and back like a hand: twelve ticks a loop.
    tt = _ticked(t, 12)
    # The glint reaches the top pane, and the iris breathes open behind it.
    breath = smooth(pulse(t, 0.64, 0.16))
    return Pose(
        sweep=0.065 * math.sin(TAU * tt),
        turn=t,
        iris=0.24 + 0.3 * breath,
        glow=0.3 + 0.65 * breath,
        creep=tt,
        hum=t,
    )


def _at(cx, cy, rx, ry, a):
    """The point at angle `a` round an ellipse."""
    return (cx + rx * math.cos(a), cy + ry * math.sin(a))


def _hum(a: float, hum: float) -> Material:
    """The light in a cut at angle `a` round its ring: dim, with one pulse
    running round once a loop."""
    d = abs(((a / TAU - hum) % 1.0) - 0.5)
    return HUM[2 if d > 0.45 else 1 if d > 0.36 else 0]


def _tier(f, rx, ry, top, bottom, group, bias, mat=BODY):
    """A round tier seen from a little above: its front as flat facets, its
    top an ellipse with a lit lip."""
    f.polygon(
        [_at(MID, top, rx, ry, TAU * j / 48) for j in range(48)],
        mat,
        normal=(-0.1, -0.8, 0.55),
        group=group + "_top",
    )
    facets = 16
    for j in range(facets):
        a0, a1 = math.pi * j / facets, math.pi * (j + 1) / facets
        am = (a0 + a1) / 2
        (x0, y0), (x1, y1) = _at(0, 0, rx, ry, a0), _at(0, 0, rx, ry, a1)
        f.polygon(
            [
                (MID + x0, top + y0),
                (MID + x1, top + y1),
                (MID + x1, bottom + y1),
                (MID + x0, bottom + y0),
            ],
            mat,
            normal=(math.cos(am), 0.2, 0.5 * math.sin(am) + 0.15),
            group=group,
            light_bias=bias,
        )
    # The worn front edge of its top, catching the sun.
    edge = [_at(MID, top + 0.5, rx - 1, ry, math.pi * j / 32) for j in range(4, 29)]
    f.ribbon(
        edge,
        [0.6] * len(edge),
        LIP if mat is BODY else LIP_DEEP,
        group=group + "_lip",
        lines=False,
        outline=False,
    )


def _mirror(f, root, angle, length, width, face, glint, k):
    """One mirror pane on its spoke from `root` along `angle`: a rectangle of
    glass in a bronze frame with a bar across it. `face` is how squarely it
    turns to us (0 edge-on, 1 face-on); `glint` runs a flash along it."""
    ca, sa = math.cos(angle), math.sin(angle)
    nx, ny = -sa, ca

    def at(s, off=0.0):
        return (root[0] + ca * s + nx * off, root[1] + sa * s + ny * off)

    w = width * (0.3 + 0.7 * face)
    near, far = 8.0, 8.0 + length
    f.capsule(at(-2.0), at(near + 2), 2.0, FRAME, group=f"spoke{k}")

    def plate(grow):
        return [
            at(near - grow, -w - grow),
            at(far + grow, -w - grow),
            at(far + grow, w + grow),
            at(near - grow, w + grow),
        ]

    # The bronze frame and the black seat, then the glass: the low step all
    # over, a broad diagonal sheen on the mid step that slides as it turns,
    # and a hairline of the top step along the sheen's edge.
    f.polygon(plate(2.0), FRAME, normal=(-0.3, -0.5, 0.8), group=f"frame{k}")
    f.polygon(plate(0.8), EDGE, group=f"seat{k}", lines=False, outline=False)
    pane = f.geometry.poly(plate(0.0)).mask
    f.polygon(plate(0.0), GLASS_LOW, group=f"pane{k}", lines=False)
    slide = near + length * (0.15 + 0.7 * (1.0 - face))
    band = [
        at(slide - 1, -w - 1),
        at(slide + 5, -w - 1),
        at(slide - 3, w + 1),
        at(slide - 9, w + 1),
    ]
    f.polygon(band, GLASS_MID, group=f"sheen{k}", lines=False, clip=pane)
    f.capsule(
        at(slide + 4.5, -w),
        at(slide - 3.5, w),
        0.5,
        eye(0.2 + 0.6 * face),
        group=f"edge{k}",
        lines=False,
        outline=False,
        clip=pane,
    )
    if glint >= 0.0:
        s = near + 3 + (length - 6) * glint
        f.capsule(
            at(s - 2.0, -w * 0.6),
            at(s + 2.0, -w * 0.6),
            0.6,
            GLINT,
            group=f"glint{k}",
            lines=False,
            outline=False,
        )
    # The bar across its middle, and the clamp at its root.
    mid = (near + far) / 2
    f.capsule(at(mid, -w - 1.5), at(mid, w + 1.5), 0.9, FRAME, group=f"bar{k}")
    f.capsule(at(near - 1, -w - 2), at(near - 1, w + 2), 1.4, FRAME, group=f"clamp{k}")


def _sand(f, left, right, peak, lean, group, normal):
    """A drift of sand along the floor from `left` to `right`, `peak` high in
    the middle and piled `lean` higher toward the left."""
    pts: list[tuple[float, float]] = [(left, FLOOR + 1)]
    for j in range(25):
        u = j / 24
        h = peak * smooth(min(u, 1 - u) / 0.2) * (1 + lean * (1 - u))
        h += 2.0 * math.sin(13 * u + left) + 1.2 * math.sin(29 * u)
        pts.append((left + (right - left) * u, FLOOR - max(0.0, h)))
    pts.append((right, FLOOR + 1))
    f.polygon(pts, SAND, normal=normal, bulge=0.35, group=group)


def draw(q: Pose) -> Canvas:
    use_cell(CELL)
    f = Canvas(
        size=space.size,
        style=Style(rim=RIM, rim_strength=RIM_STRENGTH, outline=OUTLINE),
    )

    # --- sand heaped behind the plinth -----------------------------------------
    _sand(f, MID - 158, MID + 146, 18.0, 1.5, "sand_back", (-0.2, -0.7, 0.7))

    # --- the plinth ---------------------------------------------------------------
    for n, (rx, ry, top, bottom) in enumerate(TIERS):
        _tier(f, rx, ry, top, bottom, f"tier{n}", 0.0, BODY_DEEP if n < 2 else BODY)
        # A groove cut round its face, and hour marks in it humming.
        y = top + (11.0 if n == 0 else (bottom - top) / 2 + 1)
        band = [_at(MID, y, rx - 0.5, ry, math.pi * j / 32) for j in range(33)]
        f.ribbon(band, [0.8] * len(band), CUT, group=f"band{n}", lines=False)
        # The dial plate turns; the stone under it does not.
        shift = q.creep if n == 2 else 0.0
        count = (7, 6, 6)[n]
        for j in range(-1, count + 1):
            a = math.pi * (j + 0.5 + shift) / count
            if not 0.14 < a < math.pi - 0.14:
                continue
            x, yy = _at(MID, y, rx, ry, a)
            f.capsule(
                (x, yy - 4.0),
                (x, yy + 4.0),
                0.7,
                _hum(a + 1.3 * n, q.hum),
                group=f"notch{n}_{j}",
                lines=False,
                outline=False,
            )

    # --- the dial plate's hours ----------------------------------------------------
    rx, ry, top, _ = TIERS[2]
    for j in range(HOURS):
        a = TAU * (j + q.creep) / HOURS
        p0 = _at(MID, top, rx * 0.8, ry * 0.8, a)
        p1 = _at(MID, top, rx * 0.95, ry * 0.95, a)
        f.capsule(p0, p1, 0.6, CUT, group=f"hour{j}", lines=False, outline=False)

    # --- the cradle the drum sits in -------------------------------------------------
    _tier(f, 40.0, 6.0, DRUM_Y + DRUM_R - 14, TIERS[2][2] + 2, "cradle", -0.08)
    for x in (-26.0, -6.0, 14.0, 32.0):
        dy = 6.0 * math.sqrt(max(0.0, 1 - (x / 40.0) ** 2))
        f.capsule(
            (MID + x, DRUM_Y + DRUM_R - 6 + dy),
            (MID + x, TIERS[2][2] + dy),
            1.2,
            FRAME,
            group=f"rib{x}",
        )
    # Old cracks in the stone.
    for pts in CRACKS:
        f.ribbon(
            [(MID + x, y) for x, y in pts],
            [0.7] * len(pts),
            CUT,
            group="crack",
            lines=False,
            outline=False,
        )

    # --- the gnomon -------------------------------------------------------------------
    angle = ARM_ANGLE + q.sweep
    ca, sa = math.cos(angle), math.sin(angle)
    ox, oy = ARM_ROOT

    def arm(s, off=0.0):
        """A point along the gnomon's spine, `off` toward the sky side."""
        return (ox + ca * s - sa * off, oy + sa * s + ca * off)

    # The fin: a long triangle between the spine and the drum's back, as a
    # sundial's gnomon stands on its plate, with a sunken panel in it.
    foot = (BACK_X - 16.0, DRUM_Y + 4.0)
    f.polygon(
        [arm(-4.0, 0.0), arm(ARM_LENGTH, 0.0), foot],
        BODY,
        normal=(-0.3, -0.25, 0.9),
        group="fin",
    )

    def toward(p, k):
        return (p[0] + (foot[0] - p[0]) * k, p[1] + (foot[1] - p[1]) * k)

    f.polygon(
        [
            toward(arm(22.0, -4.0), 0.05),
            toward(arm(ARM_LENGTH - 14, -3.0), 0.06),
            toward(arm(30.0, -4.0), 0.72),
        ],
        BODY_DEEP,
        normal=(-0.2, -0.1, 0.95),
        group="fin_panel",
    )
    # Hour lines across the panel from the fin's foot, a light at each end.
    for j in range(4):
        p = arm(34.0 + 18.0 * j, -5.0)
        f.capsule(
            p,
            toward(p, 0.35 + 0.08 * j),
            0.6,
            CUT,
            group=f"fin_line{j}",
            lines=False,
            outline=False,
        )
        f.capsule(
            p,
            toward(p, 0.06),
            0.7,
            _hum(TAU * j / 4, q.hum + 0.25),
            group=f"fin_hum{j}",
            lines=False,
            outline=False,
        )
    f.capsule(arm(-6.0, 0.5), arm(ARM_LENGTH + 3.0, 0.5), 3.0, FRAME, group="spine")
    f.ellipse(arm(ARM_LENGTH + 3.0, 0.5), 4.0, FRAME, group="finial")
    # The mirrors stand off the spine's sky side, leaning toward the tip.
    for k in range(PANES):
        s = 22.0 + 21.0 * k
        ph = (q.turn - 0.05 - 0.12 * k) % 1.0
        face = 0.5 + 0.5 * math.cos(TAU * ph)
        glint = -1.0
        if ph > 0.9 or ph < 0.1:
            glint = smooth(((ph + 0.1) % 1.0) / 0.2)
        _mirror(
            f,
            arm(s, 2.0),
            angle + math.pi / 2 - 0.12,
            26.0 - 1.5 * k,
            8.0,
            face,
            glint,
            k,
        )

    # --- the drum ------------------------------------------------------------------------
    # Its axis points right: the back rim on the left, the face on the right,
    # the curved side between them faceted like the plinth.
    f.ellipse((BACK_X, DRUM_Y), (BACK_RX, DRUM_R + 1), BODY_DEEP, group="drum_back")
    steps = 14
    for j in range(steps):
        a0 = math.pi / 2 + math.pi * j / steps
        a1 = math.pi / 2 + math.pi * (j + 1) / steps
        am = (a0 + a1) / 2
        f.polygon(
            [
                _at(BACK_X, DRUM_Y, BACK_RX, DRUM_R + 1, a0),
                _at(BACK_X, DRUM_Y, BACK_RX, DRUM_R + 1, a1),
                _at(FACE_X, DRUM_Y, FACE_RX, DRUM_R, a1),
                _at(FACE_X, DRUM_Y, FACE_RX, DRUM_R, a0),
            ],
            BODY,
            normal=(0.7 * math.cos(am), math.sin(am), 0.5),
            group="drum_side",
        )
    # Two bronze hoops round the drum.
    for s in (0.62,):
        hx = BACK_X + (FACE_X - BACK_X) * s
        hrx = BACK_RX + (FACE_RX - BACK_RX) * s
        pts = [
            _at(hx, DRUM_Y, hrx + 1, DRUM_R + 1.5, math.pi / 2 + math.pi * j / 20)
            for j in range(21)
        ]
        f.ribbon(pts, [1.8] * len(pts), FRAME, group=f"hoop{s}")
    # A crown of bronze rays round the face's rim: the sun it keeps.
    for j in range(18):
        a = TAU * j / 18 - math.pi / 2
        if math.sin(a) > 0.6 or math.cos(a) < -0.45:
            continue
        reach = 1.42 if j % 2 else 1.24
        f.polygon(
            [
                _at(FACE_X, DRUM_Y, FACE_RX * 0.95, DRUM_R * 0.95, a - 0.1),
                _at(FACE_X, DRUM_Y, FACE_RX * reach, DRUM_R * reach, a),
                _at(FACE_X, DRUM_Y, FACE_RX * 0.95, DRUM_R * 0.95, a + 0.1),
            ],
            BODY_DEEP if j % 2 else BODY,
            normal=(0.5 * math.cos(a + 0.5), 0.5 * math.sin(a + 0.5), 0.75),
            group=f"ray{j}",
        )
    # The face, a little in shade: the sun is behind and above it.
    f.ellipse((FACE_X, DRUM_Y), (FACE_RX, DRUM_R), BODY, flat=0.5, group="face")
    # Its hour ring, creeping the other way round from the plate's.
    for j in range(HOURS):
        a = TAU * (j - q.creep) / HOURS
        p0 = _at(FACE_X, DRUM_Y, FACE_RX * 0.8, DRUM_R * 0.8, a)
        p1 = _at(FACE_X, DRUM_Y, FACE_RX * 0.94, DRUM_R * 0.94, a)
        f.capsule(
            p0, p1, 0.6, _hum(a, q.hum), group=f"dial{j}", lines=False, outline=False
        )
    ring = [
        _at(FACE_X, DRUM_Y, FACE_RX * 0.74, DRUM_R * 0.74, TAU * j / 48)
        for j in range(49)
    ]
    f.ribbon(ring, [0.6] * len(ring), CUT, group="dial_ring", lines=False)

    # --- the lens --------------------------------------------------------------------------
    # A short barrel out of the face, the lens across its mouth behind an iris.
    lx, ly = FACE_X + 8.0, DRUM_Y
    lrx, lry = 19.0, 29.0
    f.polygon(
        [
            (FACE_X, ly - lry - 3),
            (lx, ly - lry - 4),
            (lx, ly + lry + 4),
            (FACE_X, ly + lry + 3),
        ],
        BODY,
        normal=(0.3, -0.3, 0.9),
        bulge=0.6,
        group="barrel",
    )
    f.ellipse((lx, ly), (lrx + 4, lry + 4), FRAME, group="bezel")
    for j in range(8):
        a = TAU * (j + 0.5) / 8
        f.ellipse(
            _at(lx, ly, lrx + 2, lry + 2, a),
            1.0,
            CUT,
            group=f"bolt{j}",
            lines=False,
            outline=False,
        )
    f.ellipse((lx + 1, ly), (lrx, lry), EDGE, group="seat", lines=False)
    # The glass: two facets on the low steps, the core bright only with the glow.
    lens = f.geometry.ellipse((lx + 1, ly), lrx - 1, lry - 1).mask
    for pts, z in (
        ([(lx - 30, ly - 60), (lx + 30, ly - 60), (lx - 30, ly + 60)], 0.4),
        ([(lx + 30, ly - 60), (lx + 30, ly + 60), (lx - 30, ly + 60)], 0.15),
    ):
        f.polygon(
            pts,
            glass(0.5),
            normal=(0.0, -math.sqrt(1 - z * z), z),
            group="lens",
            lines=False,
            clip=lens,
        )
    g = q.glow
    f.polygon(
        [_at(lx + 1.5, ly, lrx * 0.55, lry * 0.55, TAU * j / 24) for j in range(24)],
        glass(0.5),
        normal=(0.0, -0.95, 0.3 if g > 0.6 else 0.15),
        group="core_ring",
        lines=False,
        outline=False,
        clip=lens,
    )
    f.ellipse(
        (lx + 1.5, ly),
        (1.0 + 2.0 * g, 2.5 + 5.0 * g),
        eye(g),
        group="core",
        lines=False,
        outline=False,
        clip=lens,
    )
    # The iris: bronze blades over the glass round an opening that breathes.
    open_ = f.geometry.ellipse((lx + 1, ly), lrx * q.iris, lry * q.iris).mask
    shut = lens & ~open_
    blades = 8
    turn = 0.5 * q.iris
    for j in range(blades):
        a0 = TAU * j / blades + turn
        a1 = a0 + TAU / blades

        def unit(a, r):
            return (lx + 1 + lrx * r * math.cos(a), ly + lry * r * math.sin(a))

        am = a0 + 0.9 + (0.35 if j % 2 else 0.0)

        def edge(a):
            return [
                unit(a + 1.5 * u * u, q.iris * 0.8 + (1.7 - q.iris * 0.8) * u)
                for u in (k / 6 for k in range(7))
            ]

        f.polygon(
            edge(a0) + edge(a1)[::-1],
            FRAME,
            normal=(0.6 * math.cos(am), 0.6 * math.sin(am), 0.8),
            group=f"blade{j}",
            clip=shut,
        )

    # --- the brow: a sun-hood over the lens, so the eye looks out from under it --
    top_y = ly - lry
    f.polygon(
        [
            (lx - 20, top_y - 2),
            (lx - 2, top_y - 9),
            (lx + lrx + 9, top_y + 1),
            (lx + lrx + 7, top_y + 6),
            (lx + 6, top_y + 1),
            (lx - 18, top_y + 4),
        ],
        BODY,
        normal=(0.1, -0.75, 0.65),
        bulge=0.3,
        group="brow",
    )
    f.capsule(
        (lx - 1, top_y - 8),
        (lx + lrx + 7, top_y + 1),
        0.6,
        LIP,
        group="brow_edge",
        lines=False,
        outline=False,
    )

    # --- the cradle's front lip over the drum's foot ----------------------------------
    lip_y = DRUM_Y + DRUM_R - 12
    lip = [_at(MID - 2, lip_y, 40, 12, math.pi * j / 16) for j in range(17)]
    lip += [
        (MID - 42, lip_y - 8),
        (MID - 20, lip_y - 2),
        (MID + 16, lip_y - 2),
        (MID + 38, lip_y - 8),
    ]
    f.polygon(lip, BODY, normal=(0.1, -0.55, 0.8), bulge=0.4, group="lip")

    # --- sand drifted against the front, and a broken pane in it ---------------------------
    _shard(f, (MID - 112, FLOOR - 7), -1.9, 10.0)
    _sand(f, MID - 142, MID + 130, 9.0, 1.2, "sand_front", (0.1, -0.8, 0.6))
    return f


def _shard(f, base, angle, length):
    """A broken mirror pane standing in the sand, dim: what fell off before."""
    ca, sa = math.cos(angle), math.sin(angle)
    nx, ny = -sa, ca
    pts = [
        (base[0] - nx * 5, base[1] - ny * 5),
        (base[0] + ca * length - nx * 3, base[1] + sa * length - ny * 3),
        (base[0] + ca * (length - 4) + nx * 4, base[1] + sa * (length - 4) + ny * 4),
        (base[0] + nx * 5, base[1] + ny * 5),
    ]
    f.polygon(pts, FRAME, normal=(-0.3, -0.5, 0.8), group="shard_frame")
    inner = [
        (x * 0.8 + base[0] * 0.2 + ca * 1.5, y * 0.8 + base[1] * 0.2 + sa * 1.5)
        for x, y in pts
    ]
    f.polygon(inner, glass(0.1), normal=(0.0, -0.98, 0.2), group="shard", lines=False)
