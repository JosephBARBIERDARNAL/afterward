"""C — The Heliograph.

The Dunes' caster: no body to speak of, a signal-engine of scorched bronze
left out in the sun until it learned to throw the sun back. It hangs in the
air at a distance and talks in light.

- the silhouette is a fan: five panes of desert glass spread behind a squat
  bronze drum like the tail of a bird or the petals of a flower turned to
  the sun, and a short lens barrel juts forward out of the drum. Fan behind,
  snout ahead: it points the way it fires at any size, and nothing else in
  the game is a disc of shards (the Burrower is low, the Scarab round, the
  Lancer a tall dog; the casters elsewhere are all hooded figures);
- the drum is seen three-quarter on, its face turned to the right, a sundial's
  fin raked back off its top and one armillary hoop crossing the fan. A
  plumb-bob hangs under it on a short chain and sways: the gap of sand
  between the bob and the floor says it floats;
- the glass never blooms into a blob: each pane sits in a black edge and a
  thin bronze frame, its two facets on the low and mid steps, and only the
  ridge between them, the lens and a passing glint reach the pale top;
- the decoy it conjures is this same drawing, so the real one's tell lives
  in the motion, not the shape.

Its idle: the whole engine bobs on the hot air, the fan breathes open and
shut a few degrees, and the panes turn on their own spokes one after
another, so a glint runs down the fan from the top pane to the bottom one.
Then the lens, dim the rest of the loop, flares with what they gathered.
"""

from __future__ import annotations

import math
from dataclasses import dataclass

from art.motion import TAU, ease_wave, pulse, smooth, wave
from tinyworld import Canvas, Material, Style

from .palette import (
    BODY,
    BODY_DEEP,
    BODY_THIN,
    OUTLINE,
    RIM,
    RIM_STRENGTH,
    eye,
    glass,
    use_cell,
)
from .space import space

TITLE = "The Heliograph"
HEIGHT_H = 1.2
CELL = 144
FLOOR = CELL - 1

CLIPS = {
    "idle": (48, 22.0, True),
}

use_cell(CELL)

PANES = 5
# The black seat each pane sits in: a hard edge the bloom cannot eat.
EDGE = Material([OUTLINE], rim=False, ambient=1.0, dither=0)
GLINT = Material(["#F2FAFF"], emissive=True)
# The spokes and frames: a lit line of bronze that stays a line.
FRAME = Material(
    ["#24140C", "#3A2414", "#56361C", "#74502A"],
    line="#120A06",
    ambient=0.35,
    dither=0,
    rim=False,
)


@dataclass
class Pose:
    """Where the Heliograph is, in the terms the drawing uses."""

    bob: float = 0.0  # up and down on the hot air, -1 to 1
    fan: float = 0.0  # the fan opening (1) and closing (-1)
    turn: float = 0.0  # the panes turning on their spokes, in turns
    sway: float = 0.0  # the plumb-bob swinging, -1 to 1
    glow: float = 0.5  # the lens, 0 to 1


def pose_at(clip: str, i: int) -> Pose:
    n, _, loops = CLIPS[clip]
    t = i / n if loops else i / max(1, n - 1)
    # idle: the glint runs down the fan from the top pane to the bottom one,
    # then the lens flares with what the panes gathered.
    return Pose(
        bob=ease_wave(t, 2),
        fan=wave(t, 1, 0.1),
        turn=t,
        sway=ease_wave(t, 2, -0.15),
        glow=0.35 + 0.6 * smooth(pulse(t, 0.86, 0.14)),
    )


def _r(v):
    return float(round(v))


def _facing(z):
    """A unit normal whose z is `z`, tipped up toward the sun."""
    return (0.0, -math.sqrt(1 - z * z), z)


def _pane(f, root, angle, length, width, face, glint, k):
    """One pane of glass on its spoke from `root` along `angle`. `face` is how
    squarely it turns to the viewer (0 edge-on, 1 face-on); `glint` puts a
    flash on its ridge (off below 0)."""
    ca, sa = math.cos(angle), math.sin(angle)
    nx, ny = -sa, ca

    def at(s, off=0.0):
        return (root[0] + ca * s + nx * off, root[1] + sa * s + ny * off)

    w = width * (0.35 + 0.65 * face)
    near, shoulder, tip = 13.0, 13.0 + 0.45 * length, 13.0 + length
    leaf = [at(near), at(shoulder, -w), at(tip), at(shoulder, w)]
    # The spoke, out through the pane to a bronze cap at the tip.
    f.capsule(at(4.0), at(near + 2), 1.6, FRAME, group=f"spoke{k}")
    grow = [
        at(near - 1.2),
        at(shoulder, -w - 1.2),
        at(tip + 1.6),
        at(shoulder, w + 1.2),
    ]
    f.polygon(grow, EDGE, group=f"pane_edge{k}", lines=False, outline=False)
    # Two facets off the ridge. Which faces the sun swaps as the pane turns:
    # the lit one climbs to the mid step, never past it.
    # The ramp step is the facet normal's z: under 0.25 the low step, under
    # 0.5 the mid one.
    lit = _facing(0.3 + 0.18 * face)
    shade = _facing(0.08 + 0.12 * face)
    f.polygon(
        [leaf[0], leaf[1], leaf[2]],
        glass(0.5),
        normal=lit,
        group=f"pane{k}",
        lines=False,
    )
    f.polygon(
        [leaf[0], leaf[3], leaf[2]],
        glass(0.5),
        normal=shade,
        group=f"pane{k}",
        lines=False,
    )
    # The ridge, where the light in the glass gathers: dim until it turns.
    f.capsule(
        at(near + 3),
        at(tip - 4),
        0.5,
        eye(0.2 + 0.5 * face),
        group=f"ridge{k}",
        lines=False,
        outline=False,
    )
    if glint >= 0.0:
        s = near + 4 + (length - 9) * glint
        f.capsule(
            at(s - 2.5, -0.6),
            at(s + 2.5, -0.6),
            0.6,
            GLINT,
            group=f"glint{k}",
            lines=False,
            outline=False,
        )
    # A bronze clamp holding the pane's root to its spoke.
    f.capsule(at(near - 1, -2.5), at(near - 1, 2.5), 1.5, FRAME, group=f"clamp{k}")


def draw(q: Pose) -> Canvas:
    use_cell(CELL)
    f = Canvas(
        size=space.size,
        style=Style(rim=RIM, rim_strength=RIM_STRENGTH, outline=OUTLINE),
    )

    # Whole pixels for the mass: a sub-pixel bob only crawls the shading.
    cx = 70.0
    cy = 84.0 + _r(2.0 * q.bob)
    hub = (cx - 4.0, cy)

    # --- the fan of panes, behind everything -------------------------------
    # Spread round the back of the drum from over it to under it, the top
    # and bottom ones shorter so the fan rounds off behind the drum.
    spread = 0.62 + 0.04 * q.fan
    order = sorted(range(PANES), key=lambda k: -abs(k - (PANES - 1) / 2))
    for k in order:
        u = k - (PANES - 1) / 2
        angle = math.pi + u * spread
        length = 30.0 - 4.0 * abs(u)
        # Each pane turns on its spoke a beat after the one above it.
        ph = (q.turn - 0.04 - 0.17 * k) % 1.0
        face = 0.5 + 0.5 * math.cos(TAU * ph)
        glint = -1.0
        if ph > 0.92 or ph < 0.08:
            glint = smooth(((ph + 0.08) % 1.0) / 0.16)
        _pane(f, hub, angle, length, 7.5, face, glint, k)

    # --- the armillary hoop round the back of the drum -------------------------
    pts = []
    for j in range(15):
        a = math.pi * (0.5 + j / 14)
        pts.append((hub[0] + 17 * math.cos(a), hub[1] + 22 * math.sin(a)))
    f.ribbon(pts, [2.0] * len(pts), FRAME, group="hoop")

    # --- the plumb-bob on its chain ----------------------------------------------
    swing = 0.12 * q.sway
    top = (cx - 1.0, cy + 14.0)

    def hang(s):
        return (top[0] + math.sin(swing) * s, top[1] + math.cos(swing) * s)

    for s in (4.0, 8.0, 12.0):
        f.ellipse(hang(s), (1.4, 1.8), BODY_THIN, group=f"link{int(s)}")
    bob_c = hang(18.0)
    f.polygon(
        [
            (bob_c[0] - 4.5, bob_c[1] - 3),
            (bob_c[0] + 4.5, bob_c[1] - 3),
            (bob_c[0] + 0.6, bob_c[1] + 12),
            (bob_c[0] - 0.6, bob_c[1] + 12),
        ],
        BODY,
        normal=(0.3, -0.2, 0.9),
        bulge=0.6,
        group="plumb",
    )
    f.ellipse(bob_c, (4.5, 2.2), BODY, group="plumb")
    f.ellipse(
        (bob_c[0] + 0.5, bob_c[1] + 2.0), (1.0, 1.2), glass(0.4), group="plumb_eye"
    )

    # --- the drum ----------------------------------------------------------------
    # Seen three-quarter on: its side a dark band on the left, its face an
    # ellipse turned to the right.
    f.ellipse(hub, (10.0, 16.0), BODY_DEEP, group="drum_side")
    f.ellipse((cx + 3, cy), (9.5, 15.5), BODY, group="drum", flat=0.3)
    # A sunken ring on the face, and the barrel's root in it.
    f.ellipse((cx + 5, cy), (6.0, 10.5), BODY_DEEP, group="well")
    # A sundial's gnomon on top: one thin fin, raked back.
    f.polygon(
        [(cx - 3, cy - 14), (cx - 5, cy - 23), (cx - 1, cy - 22), (cx + 4, cy - 14)],
        BODY,
        normal=(0.2, -0.6, 0.8),
        group="gnomon",
    )

    # --- the lens barrel ------------------------------------------------------------
    # A short, wide barrel out of the face and the lens across its mouth:
    # one big eye of glass, bright only at its centre and only at the flare.
    f.polygon(
        [(cx + 4, cy - 8), (cx + 13, cy - 8), (cx + 13, cy + 8), (cx + 4, cy + 8)],
        BODY,
        normal=(0.2, -0.4, 0.9),
        bulge=0.6,
        group="barrel",
    )
    f.ellipse((cx + 13.5, cy), (3.5, 10.0), BODY, group="bezel")
    f.ellipse((cx + 15.0, cy), (2.6, 8.4), EDGE, group="lens_seat", lines=False)
    f.ellipse(
        (cx + 15.4, cy), (2.0, 7.4), glass(0.5 if q.glow > 0.6 else 0.1), group="lens"
    )
    f.ellipse(
        (cx + 15.8, cy - 1.5),
        (0.8, 1.2 + 3.0 * q.glow * q.glow),
        eye(q.glow if q.glow > 0.6 else 0.1),
        group="pupil",
    )
    return f
