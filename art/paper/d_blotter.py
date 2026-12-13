"""D — The Blotter.

Chapter 6's leaper: the classic folded jumping frog, a wedge of white paper
crouched on a pleated spring, its toes dipped in ink and an ink-soaked
pocket folded into its back.

- the silhouette is the origami jumping frog's wedge: a low pointed head in
  front with two folded eye bumps standing on it just behind the snout, a
  back rising to two big folded triangles of haunch at the rear (the far one
  peeking up behind the near one), and two front legs, angled straps
  reaching forward and down. Tucked under the haunches is the spring, a Z
  of pleats, the fold a paper frog jumps on;
- it is seen from the side, tilted a touch toward the viewer: the far eye,
  haunch and front leg show a step behind and above the near ones, a shade
  darker; the far back leg is hidden behind the body;
- every plane is one flat tone of paper chosen by the way it faces, split
  from its neighbours by a grey crease, held by a thick black outline;
- black ink is the only accent: the toe tips dipped in it, an eye cut, and
  the pocket on its back, a triangular flap folded over a well of ink that
  glistens. Nothing drips, least of all from the face: the ink is for the
  landing, which slams it out onto the floor as a puddle.

Its idle is a spring at rest. Nothing squashes: the pleats under the
haunches close and open like breathing, so the haunches sink and rise and
the back legs hinge at the knee; the head tilts up on its neck crease and
back; the pocket flap twitches twice and settles, a glint sliding across the
ink beneath it; a back toe lifts and taps; and once a loop the frog winds
the spring tighter, pushes off its back feet and pops clear of the floor,
lands on the pleats and settles.

The pose already holds what the moves will need: the spring wound tight or
let out long (the crouch and the leap), the feet clear of the floor and the
back legs stretched behind in the air, the body pitched along its arc, and
the puddle left by the landing.

Drawn at the hero's 68 px to the H, feet on the bottom row, facing right.
The module is self-contained (palette and preview included) while Chapter 6's
designs are concepts.
"""

from __future__ import annotations

import math
from dataclasses import dataclass
from pathlib import Path

import numpy as np
from PIL import Image

from art.motion import ease_wave, pulse, smooth
from tinyworld import Canvas, Frame, Material, Style

TITLE = "The Blotter"
HEIGHT_H = 0.8
PX_PER_H = 68.0
CELL = 144
FLOOR = CELL - 1

CLIPS = {
    "idle": (40, 20.0, True),
}
STRIKE_FRAMES: dict[str, int] = {}

# --- palette ------------------------------------------------------------------

OUTLINE = "#0A0A0C"
STYLE = Style(outline=OUTLINE, rim="#FFFFFF", rim_strength=0.0)

# Folded white paper: flat tones, one per plane, picked by which way it faces.
PAPER = Material(
    ["#8A8A90", "#AAAAB0", "#C6C6CA", "#DCDCDD", "#ECECEA", "#F8F8F5"],
    line="#4A4A50",
    ambient=0.12,
    dither=0,
    rim=False,
)
# The far side, a step into the shadow behind the body.
PAPER_FAR = Material(
    ["#6E6E74", "#86868C", "#9C9CA2", "#B2B2B6", "#C4C4C7"],
    line="#3A3A40",
    ambient=0.12,
    dither=0,
    rim=False,
)
INK = Material(
    ["#0A0A0C", "#0E0E11", "#16161A", "#202026"],
    line="#000000",
    ambient=0.1,
    dither=0,
    rim=False,
)
INK_FLAT = Material(["#0E0E11"], line="#000000", ambient=1.0, dither=0, rim=False)
# The wet glint sliding across the ink.
SHINE = Material(["#9A9AA2"], ambient=1.0, dither=0, rim=False)
SHINE_HOT = Material(["#D8D8DE"], ambient=1.0, dither=0, rim=False)

# The ground the previews stand on: the chapter's paper.
PREVIEW_BG = (249, 249, 249)
PREVIEW_FLOOR = (222, 222, 220)

# The drawing is written at this fraction of its size.
SCALE = 1.2
# Where the body's origin lands across the cell.
CX = 70.0
# The far side's step behind the near one, on screen: back is up and right.
FAR = (4.0, 2.5)


class InkCanvas(Canvas):
    """A canvas whose outline is two pixels thick, so a white body still cuts
    out of a white room."""

    def render(self) -> Frame:
        frame = super().render()
        rgba = frame.rgba.copy()
        alpha = rgba[..., 3] > 0
        ring = alpha & ~self.alpha
        grow = np.zeros_like(ring)
        grow[1:] |= ring[:-1]
        grow[:-1] |= ring[1:]
        grow[:, 1:] |= ring[:, :-1]
        grow[:, :-1] |= ring[:, 1:]
        grow &= ~alpha
        rgba[grow, :3] = [10, 10, 12]
        rgba[grow, 3] = 255
        return Frame(rgba, frame.emissive)


# --- pose ---------------------------------------------------------------------


@dataclass
class Pose:
    """Where the Blotter is, in the terms the drawing uses. Lengths are in
    pixels, angles in radians."""

    t: float = 0.0  # phase through the loop
    spring: float = 0.5  # the pleats wound: 0 let out long, 1 closed flat
    pitch: float = 0.0  # the body nose up (+) about the chest
    head: float = 0.0  # the head tilted nose up (+) on its neck crease
    air: float = 0.0  # the body up off the floor
    clear: float = 0.0  # the feet up off the floor
    dx: float = 0.0  # the whole frog moved forward
    kick: float = 0.0  # the back feet stretched out behind, 0 to 1 (a leap)
    reach: float = 0.0  # the front feet thrown forward
    tuck: float = 0.0  # the front feet drawn up under the chin, 0 to 1
    flap: float = 0.05  # the pocket flap lifted off the ink on its hinge
    toe: float = 0.0  # the near back toe lifted
    glint: float = -1.0  # the glint across the ink, 0 to 1; <0 none
    rustle: tuple[float, float, float] = (0.0, 0.0, 0.0)  # a paper tremor
    puddle: float = 0.0  # the ink slammed out onto the floor, its half width


def _rustle(i: int, k: int) -> float:
    """A small fixed pseudo-random value in -1..1 for frame `i`, channel `k`."""
    return math.sin(i * 12.9898 + k * 78.233) * 43758.5453 % 1.0 * 2 - 1


# The hop, frame by frame: the spring wound tighter (+) or let out (-), the
# body's and the feet's height off the floor, the back legs' stretch and the
# front feet's reach. It winds (27-30), pushes off its back feet (31), flies
# clear (32-34), lands on the pleats (35) and settles.
HOP = {
    27: (0.12, 0.0, 0.0, 0.0, 0.0),
    28: (0.28, 0.0, 0.0, 0.0, 0.0),
    29: (0.42, 0.0, 0.0, 0.0, 0.0),
    30: (0.5, 0.0, 0.0, 0.0, 0.0),
    31: (-0.45, 3.0, 0.0, 0.3, 1.0),
    32: (-0.5, 7.0, 2.5, 0.55, 3.0),
    33: (-0.35, 8.0, 3.5, 0.4, 3.0),
    34: (-0.1, 5.0, 2.0, 0.15, 1.5),
    35: (0.4, 0.0, 0.0, 0.0, 0.0),
    36: (0.55, 0.0, 0.0, 0.0, 0.0),
    37: (0.3, 0.0, 0.0, 0.0, 0.0),
    38: (0.12, 0.0, 0.0, 0.0, 0.0),
    39: (0.04, 0.0, 0.0, 0.0, 0.0),
}


def pose_at(clip: str, i: int) -> Pose:
    n, _, loops = CLIPS[clip]
    t = i / n if loops else i / max(1, n - 1)
    # The breath: the pleats close and open, slow, once a loop with a
    # shallower second breath in it.
    breath = 0.5 + 0.28 * ease_wave(t, 1, 0.1) + 0.08 * ease_wave(t, 2, 0.3)
    wind, air, clear, kick, reach = HOP.get(i, (0.0,) * 5)
    up = air / 8.0
    land = max(0.0, wind) if i >= 35 else 0.0
    # The head tilts up on its neck crease, holds, and comes back down; the
    # hop lifts it on the push and nods it on the landing.
    head = 0.12 * smooth(pulse(t, 0.45, 0.13)) + 0.08 * up - 0.1 * land
    # The pocket flap twitches twice and lies back; the hop shakes it open.
    flap = (
        0.05
        + 0.6 * smooth(pulse(t, 0.22, 0.04))
        + 0.35 * smooth(pulse(t, 0.31, 0.04))
        + 0.5 * up
    )
    spring = breath + wind
    return Pose(
        t=t,
        spring=spring,
        pitch=0.06 * up - 0.03 * land,
        head=head,
        air=air,
        clear=clear,
        kick=kick,
        reach=reach,
        tuck=0.4 * up,
        flap=flap,
        toe=2.0 * smooth(pulse(t, 0.6, 0.05)),
        glint=(t - 0.3) / 0.3 if 0.3 <= t < 0.6 else -1.0,
        rustle=(_rustle(i, 0), _rustle(i, 1), _rustle(i, 2)),
    )


# --- drawing ------------------------------------------------------------------
# Points are (x forward, y up off the floor) in pixels.


def _rot(p, a, c):
    """Turn `p` by `a` (nose up) round `c`."""
    x, y = p[0] - c[0], p[1] - c[1]
    ca, sa = math.cos(a), math.sin(a)
    return (c[0] + x * ca - y * sa, c[1] + x * sa + y * ca)


def _lerp(a, b, k):
    return (a[0] + (b[0] - a[0]) * k, a[1] + (b[1] - a[1]) * k)


def _bend(hip, foot, upper, lower):
    """The knee of a leg of fixed segments from `hip` to `foot`, bent
    forward: the back leg's Z. It hinges, never stretches."""
    dx, dy = foot[0] - hip[0], foot[1] - hip[1]
    d = max(1e-6, min(math.hypot(dx, dy), upper + lower - 1e-3))
    a = (upper * upper - lower * lower + d * d) / (2 * d)
    h = math.sqrt(max(0.0, upper * upper - a * a))
    mx, my = hip[0] + dx * a / d, hip[1] + dy * a / d
    px, py = -dy / d, dx / d
    if px < 0:
        px, py = -px, -py
    return (mx + px * h, my + py * h)


def _n(x, y, z):
    """A facet's facing (screen space, y down), normalised."""
    d = math.sqrt(x * x + y * y + z * z)
    return (x / d, y / d, z / d)


# Back leg segments: thigh (hip to knee) and shin (knee to heel).
THIGH, SHIN = 16.0, 13.0
# The pleats: three plates, each this long, under the haunches.
PLEAT = 7.0


def draw(q: Pose) -> Canvas:
    f = InkCanvas(size=(CELL, CELL), style=STYLE)
    sink = 9.0 * (q.spring - 0.5)

    def scr(p, far=False):
        x, y = CX + SCALE * p[0], FLOOR - 1.0 - SCALE * p[1]
        if far:
            x, y = x + FAR[0], y - FAR[1]
        return (x, y)

    def torso(p):
        """A point on the body: it pitches about the chest and the haunches
        sink with the spring, the more the further back."""
        p = _rot(p, q.pitch, (18.0, 8.0))
        w = 0.1 + 0.9 * min(1.0, max(0.0, (18.0 - p[0]) / 44.0))
        return (p[0] + q.dx, p[1] - sink * w + q.air)

    def head(p):
        return torso(_rot(p, q.head, (12.0, 18.0)))

    def poly(pts, mat, normal, name, far=False, outline=True, clip=None):
        return f.polygon(
            [scr(p, far) for p in pts],
            mat,
            normal=normal,
            group=name,
            outline=outline,
            clip=clip,
        )

    def contour(pts, far=False):
        flat = [scr(p, far) for p in pts]
        for ox, oy in ((1, 0), (-1, 0), (0, 1), (0, -1)):
            f.polygon([(x + ox, y + oy) for x, y in flat], INK_FLAT, group="contour")

    def strap(a, b, wa, wb, mat, name, far=False):
        """A leg strap from `a` to `b`, folded once along its length: the
        upper half takes the light, the lower does not."""
        dx, dy = b[0] - a[0], b[1] - a[1]
        d = math.hypot(dx, dy) or 1.0
        nx, ny = -dy / d, dx / d
        if ny < 0:
            nx, ny = -nx, -ny
        halves = []
        for side, nrm in ((1, _n(-0.4, -0.7, 0.6)), (-1, _n(0.3, 0.5, 0.8))):
            pts = [
                a,
                (a[0] + side * nx * wa / 2, a[1] + side * ny * wa / 2),
                (b[0] + side * nx * wb / 2, b[1] + side * ny * wb / 2),
                b,
            ]
            halves.append((pts, nrm))
        if not far:
            contour(halves[0][0] + halves[1][0][::-1])
        for k, (pts, nrm) in enumerate(halves):
            poly(pts, mat, nrm, f"{name}_{k}", far)

    def foot(heel, length, mat, name, far=False, lift=0.0, rise=3.5):
        """A webbed foot from `heel` forward along the floor, folded up like a
        tent so it shows from the side, two toes at its end dipped in ink."""
        x, y = heel
        toe = (x + length, y + lift)
        back = (x + length - 5.0, y + 0.3 * lift)
        notch = (x + length - 3.0, y + 1.8 + 0.6 * lift)
        top = (x + 1.0, y + rise)
        sole = [heel, top, toe, notch, back]
        if not far:
            contour(sole)
        body = poly(sole, mat, _n(-0.2, -0.6, 0.77), name, far)
        dip = x + length - 6.0
        poly(
            [
                (dip, y - 2),
                (dip - 1.0, y + 6 + lift),
                (x + length + 3, y + 6 + lift),
                (x + length + 3, y - 2),
            ],
            INK,
            _n(0.2, -0.5, 0.84),
            name + "_ink",
            far,
            clip=body.mask,
        )

    # --- the body's points ------------------------------------------------------
    snout = head((38.0, 12.5))
    chin = head((30.0, 6.0))
    jaw = head((23.0, 11.0))
    cheek = head((21.0, 16.5))
    brow = head((22.0, 23.5))
    nape = head((8.0, 26.5))
    back = torso((-6.0, 31.0))
    rump = torso((-28.0, 22.0))
    seat = torso((-19.0, 12.0))
    belly = torso((6.0, 7.5))
    flank = torso((2.0, 18.0))
    side = torso((-16.0, 20.0))
    hip = torso((-11.0, 23.0))
    peak = torso((-14.0, 41.0))
    corner = torso((-28.0, 18.0))
    front = torso((1.0, 29.5))
    shoulder = torso((14.0, 14.0))
    shoulder_far = torso((19.0, 15.0))

    # --- the puddle ---------------------------------------------------------------
    if q.puddle > 0.5:
        cx, cy = scr((q.dx + 4.0, 0.0))
        f.ellipse(
            (cx, cy + 1.0),
            (q.puddle, 1.5 + 0.06 * q.puddle),
            INK_FLAT,
            group="puddle",
            outline=False,
        )

    # --- the far side: front leg and haunch, a step behind ------------------------
    wrist_far = (31.0 + q.dx + q.reach + 3.0 * q.tuck, 2.0 + q.clear + 6.0 * q.tuck)
    foot(
        (wrist_far[0] - 1.0, q.clear + 4.0 * q.tuck),
        8.0,
        PAPER_FAR,
        "far_hand",
        far=True,
        rise=2.5,
    )
    strap(shoulder_far, wrist_far, 3.2, 2.6, PAPER_FAR, "far_arm", far=True)
    knee_far = _bend(
        hip,
        (-16.0 - 12.0 * q.kick + q.dx, 2.0 + q.clear + 6.0 * q.kick),
        THIGH,
        SHIN,
    )
    poly([peak, front, knee_far], PAPER_FAR, _n(-0.3, -0.6, 0.74), "far_haunch_a", True)
    poly([peak, knee_far, corner], PAPER_FAR, _n(0.25, 0.1, 0.96), "far_haunch_b", True)

    # --- the spring, tucked under the haunches --------------------------------------
    # Three plates zig-zagging from the seat to the floor, each the same
    # length, so as the haunches sink they fold flatter and stick out further.
    # Seen a little from the side, each plate shows as a slanted band; they
    # alternate toward and away from the light.
    top = (seat[0] - 1.0, seat[1] + 1.0)
    bottom = q.clear + 0.5
    step = max(0.3, top[1] - bottom) / 3
    run = math.sqrt(max(0.5, PLEAT * PLEAT - step * step))
    zig = [top]
    for j in range(3):
        zig.append(
            (zig[-1][0] + (-run if j % 2 == 0 else run), top[1] - step * (j + 1))
        )
    for j in range(3):
        a, b = zig[j], zig[j + 1]
        poly(
            [a, b, (b[0] + 7.0, b[1]), (a[0] + 7.0, a[1])],
            PAPER,
            _n(-0.5, -0.6, 0.62) if j % 2 == 0 else _n(0.4, 0.55, 0.73),
            f"pleat_{j}",
        )

    # --- the body -------------------------------------------------------------------
    for name, pts, nrm in (
        ("rear_low", [side, rump, seat], _n(-0.4, 0.3, 0.86)),
        ("flank_low", [flank, side, seat, belly], _n(0.0, 0.5, 0.86)),
        ("rear_top", [back, rump, side], _n(-0.6, -0.4, 0.7)),
        ("back", [nape, back, side, flank], _n(-0.2, -0.7, 0.68)),
        ("throat", [jaw, cheek, flank, belly, chin], _n(0.1, 0.35, 0.93)),
        ("chin", [snout, jaw, chin], _n(0.3, 0.65, 0.7)),
        ("lip", [snout, cheek, jaw], _n(0.55, 0.05, 0.83)),
        ("crown", [brow, nape, flank, cheek], _n(0.0, -0.75, 0.66)),
        ("snout", [snout, brow, cheek], _n(0.25, -0.7, 0.67)),
    ):
        poly(pts, PAPER, nrm, name)

    # --- the eyes ---------------------------------------------------------------------
    # Two folded mounds standing on the head behind the snout, three facets
    # each round a crease: the far one a step behind and darker, the near
    # one with a slanted cut of ink.
    for k, (centre, mat, far, r) in enumerate(
        (
            (head((22.0, 25.0)), PAPER_FAR, True, 1.0),
            (head((13.5, 24.5)), PAPER, False, 1.2),
        )
    ):
        cx, cy = centre
        mound = [
            (cx - 5.5 * r, cy - 1.5 * r),
            (cx - 3.0 * r, cy + 4.5 * r),
            (cx + 2.5 * r, cy + 5.0 * r),
            (cx + 5.5 * r, cy - 1.0 * r),
        ]
        mid = (cx + 0.5, cy - 2.5 * r)
        if not far:
            contour(mound)
        for j, nrm in enumerate(
            (_n(-0.6, -0.4, 0.7), _n(0.0, -0.75, 0.66), _n(0.55, 0.0, 0.83))
        ):
            poly([mound[j], mound[j + 1], mid], mat, nrm, f"eye{k}_{j}", far)
        poly(
            [
                (cx + 1.0, cy + 2.8 * r),
                (cx + 3.8 * r, cy + 1.8 * r),
                (cx + 3.5 * r, cy - 0.2 * r),
                (cx + 1.0, cy + 0.6 * r),
            ],
            INK,
            _n(0.3, -0.3, 0.9),
            f"pupil{k}",
            far,
            outline=False,
        )

    # --- the near front leg -----------------------------------------------------------
    wrist = (25.0 + q.dx + q.reach + 3.0 * q.tuck, 2.0 + q.clear + 6.0 * q.tuck)
    strap(shoulder, wrist, 3.6, 2.8, PAPER, "arm")
    foot((wrist[0] - 1.0, q.clear + 4.0 * q.tuck), 9.0, PAPER, "hand", rise=3.0)

    # --- the near haunch: the big folded triangle -------------------------------------
    heel = (-16.0 - 12.0 * q.kick + q.dx, 2.0 + q.clear + 6.0 * q.kick)
    knee = _bend(hip, heel, THIGH, SHIN)
    haunch = [peak, front, knee, corner]
    contour(haunch)
    poly([peak, front, knee], PAPER, _n(-0.35, -0.55, 0.76), "haunch_a")
    poly([peak, knee, corner], PAPER, _n(0.2, 0.15, 0.97), "haunch_b")

    # --- the pocket -------------------------------------------------------------------
    # On the back, folded into the haunch's broad face: ink filling a
    # triangle, the flap folded up over its lower half from a hinge on its
    # lower edge.
    mid = ((peak[0] + knee[0] + corner[0]) / 3, (peak[1] + knee[1] + corner[1]) / 3)
    wa, wb = _lerp(mid, peak, 0.55), _lerp(mid, corner, 0.6)
    wc = _lerp(_lerp(wa, wb, 0.55), knee, 0.2)
    well = poly([wa, wb, wc], INK, _n(0.0, -0.6, 0.8), "well", outline=False)
    if q.glint >= 0.0:
        g = smooth(q.glint)
        x, y = scr(_lerp(_lerp(wa, wb, 0.2 + 0.4 * g), wc, 0.35))
        f.pixels([(x, y), (x + 1, y)], SHINE, group="glint", clip=well.mask)
        if 0.3 < q.glint < 0.7:
            f.pixels([(x, y)], SHINE_HOT, group="glint_hot", clip=well.mask)
    hinge = _lerp(wb, wc, 0.5)
    tip = _lerp(hinge, wa, 0.35)
    # lifting, the flap turns toward the viewer: it shortens along the haunch
    # and rises off it
    c, s = math.cos(q.flap), math.sin(q.flap)
    tip = (
        hinge[0] + (tip[0] - hinge[0]) * c + 0.3 * q.rustle[0],
        hinge[1] + (tip[1] - hinge[1]) * c + 6.0 * s,
    )
    poly(
        [_lerp(wb, wa, 0.04), tip, _lerp(wc, wa, 0.06)],
        PAPER,
        _n(-0.3, -0.7 + 0.4 * s, 0.65),
        "flap",
    )

    # --- the near back foot, in front of the haunch's knee ------------------------------
    # The shin stays folded flat behind the haunch; only the webbed foot shows,
    # forward along the floor from under the knee, or stretched out behind in
    # a leap.
    foot(
        (knee[0] - 9.0 + (heel[0] - knee[0] + 9.0) * q.kick, q.clear + 6.0 * q.kick),
        21.0 - 6.0 * q.kick,
        PAPER,
        "foot",
        lift=q.toe - 3.0 * q.kick,
    )

    return f


# --- preview ------------------------------------------------------------------

ROOT = Path(__file__).resolve().parents[2]
OUT = ROOT / "target" / "paper-concepts"


def frames(clip: str = "idle"):
    return [draw(pose_at(clip, i)).render().rgba for i in range(CLIPS[clip][0])]


def _hero():
    """The hero's first idle frame, facing left, without the smoke trailing
    off it: only what joins its feet, cut to its feet."""
    from art.assets import animation

    hero = animation("hero").render_frame(0).rgba[:, ::-1].copy()
    solid = hero[..., 3] > 0
    keep = np.zeros_like(solid)
    keep[120, int(np.argmax(solid[100:].sum(0)))] = True
    while True:
        grown = keep.copy()
        grown[1:] |= keep[:-1]
        grown[:-1] |= keep[1:]
        grown[:, 1:] |= keep[:, :-1]
        grown[:, :-1] |= keep[:, 1:]
        grown &= solid
        if (grown == keep).all():
            break
        keep = grown
    hero[~keep] = 0
    hy = np.nonzero(hero[..., 3].any(1))[0]
    hx = np.nonzero(hero[..., 3].any(0))[0]
    return hero[: hy.max() + 1, max(0, hx.min() - 6) : hx.max() + 7]


def preview(clip: str = "idle", scale: int = 4) -> Path:
    """Write target/paper-concepts/d_blotter[_<clip>].gif (4x, on the
    chapter's paper, the hero standing beside it for scale) and, for the
    idle, d_blotter_still.png; return the GIF path."""
    from art.hero.render import save_gif

    n, fps, _ = CLIPS[clip]
    own = frames(clip)
    seen = np.zeros((CELL, CELL), dtype=bool)
    for img in own:
        seen |= img[..., 3] > 0
    ys, xs = np.nonzero(seen)
    x0, x1 = max(0, xs.min() - 6), min(CELL, xs.max() + 7)
    hero = _hero()
    h = max(CELL - max(0, ys.min() - 8), hero.shape[0] + 8)
    w = (x1 - x0) + hero.shape[1]
    pad = 6

    def compose(img):
        out = np.empty((h + pad, w, 3), dtype=np.float64)
        out[:] = PREVIEW_BG
        out[h:] = PREVIEW_FLOOR
        out[h] = (190, 190, 188)

        def over(src, ox):
            sh, sw = src.shape[:2]
            sh = min(sh, h)
            src = src[-sh:]
            a = src[..., 3:4] / 255.0
            dst = out[h - sh : h, ox : ox + sw]
            dst[:] = dst * (1 - a) + src[..., :3] * a

        over(hero, 0)
        over(img[:, x0:x1], hero.shape[1])
        big = out.repeat(scale, 0).repeat(scale, 1)
        return np.clip(big, 0, 255).astype(np.uint8)

    OUT.mkdir(parents=True, exist_ok=True)
    gif = OUT / ("d_blotter.gif" if clip == "idle" else f"d_blotter_{clip}.gif")
    save_gif(gif, [compose(img) for img in own], fps)
    if clip == "idle":
        Image.fromarray(compose(own[0])).save(OUT / "d_blotter_still.png")
    first = own[0][..., 3] > 0
    fy, fx = np.nonzero(first)
    tall = (fy.max() + 1 - fy.min()) / PX_PER_H
    long = (fx.max() + 1 - fx.min()) / PX_PER_H
    print(
        f"{gif}  ({TITLE} {clip}: {n} frames at {fps:g} fps; "
        f"{tall:.2f} H tall, {long:.2f} H long; lowest row {fy.max()})"
    )
    return gif
