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

Its moves never touch the floor. It drifts rather than walks: the drum leans
into the way it goes, the fan streams behind it and the plumb-bob hangs
back. It shoots by swinging the panes forward round the drum like a dish
turned on the sun, so the light runs down them into the lens, which climbs
from dim to its hottest before the shot kicks it back. It conjures its decoy
by throwing the fan wide and flashing the panes one after another, top to
bottom, until the whole fan goes off at once in a burst of split light. A
blow knocks it back with its panes rattling out of line; dying, the panes
crack and fall off their spokes, and the bare drum drops into the sand.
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

# Every clip: its frames, the pace it is played at, and whether it loops.
CLIPS = {
    "idle": (48, 22.0, True),
    "walk": (24, 22.0, True),
    "attack": (22, 24.0, False),
    "summon": (26, 24.0, False),
    "hurt": (6, 24.0, False),
    "dead": (32, 24.0, False),
}
# The frame each cast lets go on: the shot leaves the lens, the decoy is
# thrown off the burst. Everything before it is the wind-up.
STRIKE_FRAMES = {"attack": 13, "summon": 16}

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
# The lens once the light has gone out of it.
LENS_DEAD = Material(["#0E1A26", "#183048", "#24527E"], ambient=0.3, dither=0)
# Where each pane comes to rest in the sand when it dies: the centre of the
# shard along the floor, which way it points, and how much of it is left.
WRECK = [
    (30.0, 0.06, 0.8),
    (46.0, -0.05, 0.6),
    (102.0, 3.1, 0.7),
    (58.0, 3.2, 0.9),
    (116.0, -0.08, 0.55),
]
# The order the panes break off in.
BREAK = [2, 0, 4, 1, 3]


@dataclass
class Pose:
    """Where the Heliograph is, in the terms the drawing uses."""

    bob: float = 0.0  # up and down on the hot air, -1 to 1
    fan: float = 0.0  # the fan opening (1) and closing (-1)
    turn: float = 0.0  # the panes turning on their spokes, in turns
    sway: float = 0.0  # the plumb-bob swinging, -1 to 1 (more in the moves)
    glow: float = 0.5  # the lens, 0 to 1
    dx: float = 0.0  # the whole engine moved, in pixels
    dy: float = 0.0
    tilt: float = 0.0  # leaned forward (positive) round the drum, radians
    trail: float = 0.0  # the fan streaming behind a drift, 0 to 1
    phase: float = 0.0  # where the ripple down a trailing fan is, in turns
    focus: float = 0.0  # the panes swung forward round the lens, 0 to 1
    charge: float = -1.0  # light running down the panes into the lens, in turns
    muzzle: float = 0.0  # the flare off the lens as the shot leaves, 0 to 1
    flash: float = -9.0  # which pane is flashing, top (4) to bottom (0)
    blaze: float = 0.0  # every pane flashing at once, 0 to 1
    burst: float = -1.0  # the split light thrown off, 0 (let go) to 1 (gone)
    rattle: float = 0.0  # the panes knocked out of line, -1 to 1
    fall: float = -1.0  # dying, 0 to 1: the panes break off, the drum drops


def pose_at(clip: str, i: int) -> Pose:
    n, _, loops = CLIPS[clip]
    t = i / n if loops else i / max(1, n - 1)
    if clip == "idle":
        # idle: the glint runs down the fan from the top pane to the bottom
        # one, then the lens flares with what the panes gathered.
        return Pose(
            bob=ease_wave(t, 2),
            fan=wave(t, 1, 0.1),
            turn=t,
            sway=ease_wave(t, 2, -0.15),
            glow=0.35 + 0.6 * smooth(pulse(t, 0.86, 0.14)),
        )
    rest = pose_at("idle", 0)
    if clip == "walk":
        # A drift on the hot air: leaned into the way it goes, the fan drawn
        # in behind it with a ripple running down it, and the plumb-bob
        # hanging back on its chain, swinging a little each bob.
        return Pose(
            bob=0.7 * ease_wave(t, 2, 0.1),
            fan=-0.4 + 0.3 * wave(t, 2),
            turn=2 * t,
            sway=-2.6 + 0.6 * wave(t, 2, -0.15),
            glow=0.35,
            dx=0.0,
            tilt=0.11 + 0.03 * wave(t, 2, 0.05),
            trail=1.0,
            phase=2 * t,
        )
    if clip == "attack":
        # It draws back and swings the panes forward round the lens like a
        # dish turned on the sun; the light runs down them into the lens,
        # which climbs from dim to white. On the strike frame it lets go:
        # a flare off the lens and a kick back up the way it came.
        strike = STRIKE_FRAMES["attack"]
        if i < strike:
            k = smooth(i / (strike - 1))
            # The last frames before the shot: held, trembling.
            shake = (0.8 if i % 2 else -0.8) if i >= strike - 3 else 0.0
            return Pose(
                bob=rest.bob,
                fan=rest.fan,
                turn=rest.turn + 0.3 * k,
                sway=rest.sway + 0.8 * k,
                glow=0.2 + 0.8 * k,
                dx=-3.0 * k + shake,
                tilt=-0.05 * k,
                focus=k,
                charge=2.2 * k,
            )
        k = smooth((i - strike) / (n - 1 - strike))
        return Pose(
            bob=rest.bob,
            fan=rest.fan,
            turn=rest.turn + 0.3 * (1 - k),
            sway=rest.sway + 2.4 * (1 - k) * math.cos(4.0 * k),
            glow=0.35 + 0.65 * (1 - smooth(min(1.0, (i - strike) / 4))),
            dx=-8.0 * (1 - k),
            tilt=-0.16 * (1 - k),
            focus=0.25 * (1 - smooth(min(1.0, (i - strike) / 3))),
            muzzle=max(0.0, 1.0 - (i - strike) / 3.5),
        )
    if clip == "summon":
        # It rises and throws the fan wide; the panes flash one after
        # another, top to bottom, then all at once, and the gathered light
        # bursts off it split into rays. That burst is the decoy.
        strike = STRIKE_FRAMES["summon"]
        if i < strike:
            k = smooth(i / (strike - 1))
            return Pose(
                bob=rest.bob,
                fan=rest.fan + 8.0 * k,
                turn=rest.turn + 0.5 * k,
                sway=rest.sway + 0.6 * k,
                glow=0.35 + 0.4 * k,
                dy=-4.0 * k,
                flash=4.6 - 6.0 * (i / (strike - 3)),
                blaze=smooth((i - (strike - 3)) / 2),
            )
        k = smooth((i - strike) / (n - 1 - strike))
        return Pose(
            bob=rest.bob,
            fan=rest.fan + 8.0 * (1 - k) - 2.0 * math.sin(math.pi * k),
            turn=rest.turn + 0.5 * (1 - k),
            sway=rest.sway + 0.6 * (1 - k),
            glow=0.35 + 0.6 * (1 - smooth(min(1.0, (i - strike) / 4))),
            dy=-4.0 * (1 - k) + 2.0 * math.sin(math.pi * k),
            blaze=max(0.0, 1.0 - (i - strike) / 2.5),
            burst=(i - strike) / 7,
        )
    if clip == "hurt":
        # Knocked back and up, the panes jangling out of line, a flicker in
        # the lens, then back to hanging where it was.
        k = 1.0 - smooth(t)
        return Pose(
            bob=rest.bob,
            fan=rest.fan,
            turn=rest.turn,
            sway=rest.sway + 3.0 * k,
            glow=(0.9, 0.15, 0.6, 0.2, 0.35, 0.35)[i],
            dx=-6.0 * k,
            dy=-1.0 * k,
            tilt=-0.22 * k,
            rattle=k * (1 if i % 2 == 0 else -1),
        )
    # Dead: a last flare, the panes crack and fall off their spokes one by
    # one, and the bare drum drops into the sand, bounces once and lies
    # there on its side.
    return Pose(
        bob=rest.bob,
        fan=rest.fan,
        turn=rest.turn,
        sway=rest.sway,
        glow=0.9 * max(0.0, 1.0 - t / 0.2) * (0.4 if i in (2, 4) else 1.0),
        dx=(1.5 if i % 2 else -1.5) if i < 5 else 0.0,
        fall=t,
    )


def _r(v):
    return float(round(v))


def _facing(z):
    """A unit normal whose z is `z`, tipped up toward the sun."""
    return (0.0, -math.sqrt(1 - z * z), z)


def _pane(
    f,
    root,
    angle,
    length,
    width,
    face,
    glint,
    k,
    *,
    hot=0.0,
    dim=False,
    frame=True,
    pane=True,
    crack=False,
):
    """One pane of glass on its spoke from `root` along `angle`. `face` is how
    squarely it turns to the viewer (0 edge-on, 1 face-on); `glint` puts a
    flash on its ridge (off below 0); `hot` flashes it, `dim` puts it out.
    `frame` draws the spoke and clamp, `pane` the glass: a dying pane falls
    off and leaves its spoke behind."""
    ca, sa = math.cos(angle), math.sin(angle)
    nx, ny = -sa, ca

    def at(s, off=0.0):
        return (root[0] + ca * s + nx * off, root[1] + sa * s + ny * off)

    w = width * (0.35 + 0.65 * face)
    near, shoulder, tip = 13.0, 13.0 + 0.45 * length, 13.0 + length
    leaf = [at(near), at(shoulder, -w), at(tip), at(shoulder, w)]
    # The spoke, out through the pane to a bronze cap at the tip.
    if frame:
        f.capsule(at(4.0), at(near + 2), 1.6, FRAME, group=f"spoke{k}")
    if pane:
        grow = [
            at(near - 1.2),
            at(shoulder, -w - 1.2),
            at(tip + 1.6),
            at(shoulder, w + 1.2),
        ]
        f.polygon(grow, EDGE, group=f"pane_edge{k}", lines=False, outline=False)
        # Two facets off the ridge. Which faces the sun swaps as the pane
        # turns: the lit one climbs to the mid step, never past it, unless
        # the pane flashes.
        # The ramp step is the facet normal's z: under 0.25 the low step,
        # under 0.5 the mid one.
        lit = _facing(0.3 + 0.18 * face + 0.3 * hot)
        shade = _facing(0.08 + 0.12 * face + 0.15 * hot)
        level = 0.1 if dim else 0.5
        f.polygon(
            [leaf[0], leaf[1], leaf[2]],
            glass(level),
            normal=lit,
            group=f"pane{k}",
            lines=False,
        )
        f.polygon(
            [leaf[0], leaf[3], leaf[2]],
            glass(level),
            normal=shade,
            group=f"pane{k}",
            lines=False,
        )
        if crack:
            # A dark break across the pane, where it will come apart.
            f.polygon(
                [at(shoulder - 3, -w), at(shoulder + 1, 0), at(shoulder - 1, w)],
                EDGE,
                group=f"crack{k}",
                lines=False,
                outline=False,
            )
        # The ridge, where the light in the glass gathers: dim until it
        # turns.
        f.capsule(
            at(near + 3),
            at(tip - 4),
            0.5,
            eye(0.05 if dim else 0.2 + 0.5 * face + 0.5 * hot),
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
    if frame:
        f.capsule(at(near - 1, -2.5), at(near - 1, 2.5), 1.5, FRAME, group=f"clamp{k}")


def _lowest(cx, cy, hub, tilt):
    """The lowest point of the bare drum, its hoop and spokes leaned by
    `tilt` round (cx, cy): what it lands on."""
    ct, st = math.cos(tilt), math.sin(tilt)
    pts = []
    for j in range(24):
        a = TAU * j / 24
        pts.append((hub[0] + 10 * math.cos(a), hub[1] + 16 * math.sin(a)))
        pts.append((cx + 3 + 9.5 * math.cos(a), cy + 15.5 * math.sin(a)))
        pts.append((cx + 13.5 + 3.5 * math.cos(a), cy + 10 * math.sin(a)))
    for j in range(15):
        a = math.pi * (0.5 + j / 14)
        pts.append((hub[0] + 18 * math.cos(a), hub[1] + 23 * math.sin(a)))
    for u in range(-2, 3):
        a = math.pi + 0.64 * u
        pts.append((hub[0] + 17 * math.cos(a), hub[1] + 17 * math.sin(a)))
    pts += [(cx - 5, cy - 24), (cx - 1, cy - 23)]
    return max(cy + (x - cx) * st + (y - cy) * ct for x, y in pts)


def _shard(f, c, angle, size, mat, group):
    """A small sliver of glass: a thin diamond along `angle`."""
    ca, sa = math.cos(angle), math.sin(angle)
    f.polygon(
        [
            (c[0] - ca * size, c[1] - sa * size),
            (c[0] - sa * size * 0.35, c[1] + ca * size * 0.35),
            (c[0] + ca * size, c[1] + sa * size),
            (c[0] + sa * size * 0.35, c[1] - ca * size * 0.35),
        ],
        mat,
        group=group,
        lines=False,
        outline=False,
    )


def draw(q: Pose) -> Canvas:
    use_cell(CELL)
    f = Canvas(
        size=space.size,
        style=Style(rim=RIM, rim_strength=RIM_STRENGTH, outline=OUTLINE),
    )
    dying = q.fall >= 0.0
    fall = max(0.0, q.fall)

    # Whole pixels for the mass: a sub-pixel bob only crawls the shading.
    cx = 70.0 + _r(q.dx)
    cy = 84.0 + _r(2.0 * q.bob) + _r(q.dy)
    tilt = q.tilt
    if dying:
        # It sags, then drops with gravity, bounces once and lies on its side.
        tilt = -0.55 * smooth((fall - 0.28) / 0.5) + 0.06 * math.sin(
            math.pi * smooth(fall / 0.28)
        )
        drop = min(1.0, max(0.0, (fall - 0.3) / 0.3)) ** 2
        bounce = pulse(fall, 0.68, 0.07)
        land = FLOOR - _lowest(cx, cy, (cx - 4.0, cy), tilt)
        cy += _r(2.0 * smooth(fall / 0.3) + (land - 2.0) * drop - 5.0 * bounce)
    hub0 = (cx - 4.0, cy)
    ct, st = math.cos(tilt), math.sin(tilt)

    def P(x, y):
        """A point on the engine, leaned round the drum's centre."""
        ox, oy = x - cx, y - cy
        return (cx + ox * ct - oy * st, cy + ox * st + oy * ct)

    hub = P(*hub0)

    # --- the fan of panes, behind everything -------------------------------
    # Spread round the back of the drum from over it to under it, the top
    # and bottom ones shorter so the fan rounds off behind the drum.
    spread = 0.62 + 0.04 * q.fan - 0.1 * q.trail + 0.55 * q.focus
    order = sorted(range(PANES), key=lambda k: -abs(k - (PANES - 1) / 2))
    for k in order:
        u = k - (PANES - 1) / 2
        angle = math.pi + u * spread + tilt
        # A trailing fan ripples down from its top pane to its bottom one.
        angle += q.trail * 0.07 * math.sin(TAU * q.phase - 1.1 * (4 - k))
        angle += q.rattle * 0.22 * math.sin(2.7 * k + 1.3)
        length = 30.0 - 4.0 * abs(u)
        # Each pane turns on its spoke a beat after the one above it.
        ph = (q.turn - 0.04 - 0.17 * k) % 1.0
        face = 0.5 + 0.5 * math.cos(TAU * ph)
        face += (1.0 - face) * q.focus
        if q.rattle:
            face = 0.5 + 0.5 * math.cos(TAU * ph + 2.4 * q.rattle * (k % 2 - 0.5))
        glint = -1.0
        if ph > 0.92 or ph < 0.08:
            glint = smooth(((ph + 0.08) % 1.0) / 0.16)
        if q.charge >= 0.0:
            # The light runs down each pane toward the drum, again and again.
            glint = 1.0 - (q.charge + 0.13 * k) % 1.0
        hot = max(q.blaze, max(0.0, 1.0 - abs(q.flash - k)))
        if hot > 0.5:
            glint = 0.5
        if not dying:
            _pane(f, hub, angle, length, 7.5, face, glint, k, hot=hot)
            continue
        # Dying: the pane cracks, sags on its spoke and falls off it, down
        # into the sand, where it lies broken; the spoke stays on the drum.
        go = 0.08 + 0.075 * BREAK.index(k)
        if fall < go:
            sag = 0.25 * smooth(fall / go) * (1 if u <= 0 else -1) * (u != 0)
            _pane(f, hub, angle + sag, length, 7.5, face, -1.0, k, crack=fall > 0.03)
            continue
        _pane(f, hub, angle, length, 7.5, face, -1.0, k, pane=False)
        tau = min(1.0, (fall - go) / 0.26)
        mid, turn_to, left = WRECK[k]
        cut = length * (1.0 - (1.0 - left) * smooth(tau * 3))
        # Where the pane starts falling from, and where it lies at the end.
        a0 = angle + 0.25 * (1 if u <= 0 else -1) * (u != 0)
        r0 = hub
        r1x = mid - math.cos(turn_to) * (13.0 + cut / 2)
        r1 = (r1x, FLOOR - 3.5 - math.sin(turn_to) * (13.0 + cut / 2))
        root = (
            r0[0] + (r1[0] - r0[0]) * smooth(tau),
            r0[1] + (r1[1] - r0[1]) * tau * tau,
        )
        spin = turn_to - a0
        spin -= TAU * round(spin / TAU)
        _pane(
            f,
            root,
            a0 + spin * smooth(tau),
            cut,
            7.5,
            face * (1.0 - tau),
            -1.0,
            k,
            dim=tau > 0.5,
            frame=False,
        )
        if tau >= 1.0:
            # What broke off it as it landed.
            for j in range(2):
                _shard(
                    f,
                    (mid + (cut / 2 + 6 + 4 * j) * (1 if j else -1), FLOOR - 1.5),
                    0.3 * (j - 0.5),
                    2.5,
                    glass(0.1),
                    f"chip{k}{j}",
                )

    # --- the armillary hoop round the back of the drum -------------------------
    pts = []
    for j in range(15):
        a = math.pi * (0.5 + j / 14)
        pts.append(P(hub0[0] + 17 * math.cos(a), hub0[1] + 22 * math.sin(a)))
    f.ribbon(pts, [2.0] * len(pts), FRAME, group="hoop")

    # --- the plumb-bob on its chain ----------------------------------------------
    # It hangs straight down from the drum whichever way the drum leans; on
    # the floor it tips over and lies there.
    swing = 0.12 * q.sway
    top = P(cx - 1.0, cy + 14.0)

    def hang(s):
        return (top[0] + math.sin(swing) * s, top[1] + math.cos(swing) * s)

    bob_c = hang(18.0)
    lie = min(1.0, max(0.0, (bob_c[1] + 12.0 - FLOOR) / 8.0))
    roll = -0.5 * math.pi * smooth(lie) + (swing if lie <= 0 else 0.0)
    cr, sr = math.cos(roll), math.sin(roll)

    def B(x, y):
        return (bob_c[0] + x * cr - y * sr, bob_c[1] + x * sr + y * cr)

    shape = [(-4.5, -3), (4.5, -3), (0.6, 12), (-0.6, 12)]
    lift = max(0.0, max(B(*p)[1] for p in shape) - FLOOR)
    bob_c = (bob_c[0], bob_c[1] - lift)
    for s in (4.0, 8.0, 12.0):
        x, y = hang(s)
        x += (bob_c[0] - hang(18.0)[0]) * s / 18
        f.ellipse(
            (x, min(y, FLOOR - 1.8)), (1.4, 1.8), BODY_THIN, group=f"link{int(s)}"
        )
    if roll == swing and not dying:
        # Hanging free (always, outside death): the drawing it always had.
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
            (bob_c[0] + 0.5, bob_c[1] + 2.0),
            (1.0, 1.2),
            glass(0.4),
            group="plumb_eye",
        )
    else:
        f.polygon(
            [B(*p) for p in shape],
            BODY,
            normal=(0.3, -0.2, 0.9),
            bulge=0.6,
            group="plumb",
        )
        f.ellipse(bob_c, (4.5, 2.2), BODY, rotation=roll, group="plumb")
        f.ellipse(B(0.5, 2.0), (1.0, 1.2), glass(0.4), rotation=roll, group="plumb_eye")

    # --- the drum ----------------------------------------------------------------
    # Seen three-quarter on: its side a dark band on the left, its face an
    # ellipse turned to the right.
    f.ellipse(hub, (10.0, 16.0), BODY_DEEP, rotation=tilt, group="drum_side")
    f.ellipse(P(cx + 3, cy), (9.5, 15.5), BODY, rotation=tilt, group="drum", flat=0.3)
    # A sunken ring on the face, and the barrel's root in it.
    f.ellipse(P(cx + 5, cy), (6.0, 10.5), BODY_DEEP, rotation=tilt, group="well")
    # A sundial's gnomon on top: one thin fin, raked back.
    f.polygon(
        [
            P(cx - 3, cy - 14),
            P(cx - 5, cy - 23),
            P(cx - 1, cy - 22),
            P(cx + 4, cy - 14),
        ],
        BODY,
        normal=(0.2, -0.6, 0.8),
        group="gnomon",
    )

    # --- the lens barrel ------------------------------------------------------------
    # A short, wide barrel out of the face and the lens across its mouth:
    # one big eye of glass, bright only at its centre and only at the flare.
    f.polygon(
        [P(cx + 4, cy - 8), P(cx + 13, cy - 8), P(cx + 13, cy + 8), P(cx + 4, cy + 8)],
        BODY,
        normal=(0.2, -0.4, 0.9),
        bulge=0.6,
        group="barrel",
    )
    f.ellipse(P(cx + 13.5, cy), (3.5, 10.0), BODY, rotation=tilt, group="bezel")
    f.ellipse(
        P(cx + 15.0, cy),
        (2.6, 8.4),
        EDGE,
        rotation=tilt,
        group="lens_seat",
        lines=False,
    )
    # Dead, the lens is only glass: no light left in it.
    out = dying and q.glow <= 0.0
    f.ellipse(
        P(cx + 15.4, cy),
        (2.0, 7.4),
        LENS_DEAD if out else glass(0.5 if q.glow > 0.6 else 0.1),
        rotation=tilt,
        group="lens",
    )
    if not out:
        f.ellipse(
            P(cx + 15.8, cy - 1.5),
            (0.8, 1.2 + 3.0 * q.glow * q.glow),
            eye(q.glow if q.glow > 0.6 else 0.1),
            rotation=tilt,
            group="pupil",
        )

    # --- light ------------------------------------------------------------------------
    lens = P(cx + 16.0, cy - 0.5)
    if q.charge >= 0.0 and q.glow > 0.45:
        # Motes of gathered light closing in on the lens.
        r = 12.0 * (1.0 - (q.charge * 1.5) % 1.0) + 2.0
        for j in range(4):
            a = TAU * (j / 4 + 0.125) + 0.6 * q.charge
            f.ellipse(
                (lens[0] + r * math.cos(a), lens[1] + 1.3 * r * math.sin(a)),
                (1.1, 1.1),
                GLINT,
                group=f"mote{j}",
                lines=False,
                outline=False,
            )
    if q.muzzle > 0.0:
        # The flare as the shot leaves: a star off the lens, longest forward.
        m = q.muzzle
        fwd = (math.cos(tilt), math.sin(tilt))
        up = (-fwd[1], fwd[0])

        def L(a, b):
            return (lens[0] + fwd[0] * a + up[0] * b, lens[1] + fwd[1] * a + up[1] * b)

        # A ring of hot blue round the lens, then a white star: one long
        # ray forward, a shorter cross and two short diagonals.
        f.ellipse(
            L(1.0, 0),
            (2.0 + 3.0 * m, 3.0 + 6.0 * m),
            eye(0.5),
            rotation=tilt,
            group="flare",
            lines=False,
            outline=False,
        )
        f.capsule(
            L(-1.0, 0),
            L(6.0 + 18.0 * m, 0),
            0.5 + 0.7 * m,
            GLINT,
            group="flare_ray",
            lines=False,
            outline=False,
        )
        f.capsule(
            L(2.0, -3.0 - 9.0 * m),
            L(2.0, 3.0 + 9.0 * m),
            0.5,
            GLINT,
            group="flare_ray",
            lines=False,
            outline=False,
        )
        for side in (-1, 1):
            f.capsule(
                L(3.0, 0),
                L(3.0 + 6.0 * m, side * 6.0 * m),
                0.5,
                eye(0.5),
                group="flare_ray",
                lines=False,
                outline=False,
            )
    if 0.0 <= q.burst < 1.0:
        # The burst: the fan's light thrown off split, rays and splinters
        # flying out of the drum and gone.
        b = q.burst
        c = P(cx - 2.0, cy)
        for j in range(10):
            a = TAU * j / 10 + 0.3
            r0 = 24.0 + 26.0 * smooth(b)
            r1 = r0 + 14.0 * (1.0 - b) + 2.0
            mat = eye((0.9, 0.5, 0.2)[j % 3] * (1.0 - 0.6 * b))
            f.capsule(
                (c[0] + r0 * math.cos(a), c[1] + r0 * math.sin(a)),
                (c[0] + r1 * math.cos(a), c[1] + r1 * math.sin(a)),
                1.1 * (1.0 - 0.5 * b),
                mat,
                group=f"ray{j}",
                lines=False,
                outline=False,
            )
            r = 22.0 + 30.0 * smooth(b)
            a2 = a + TAU / 20
            _shard(
                f,
                (c[0] + r * math.cos(a2), c[1] + r * math.sin(a2)),
                a2,
                2.5 * (1.0 - 0.5 * b),
                glass(0.5),
                f"splinter{j}",
            )
    return f
