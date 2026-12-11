"""Boss — The Sand King.

The Lancers' king, woken in a buried throne room. It is the Lancer's
anatomy grown monumental and set upright: the same jackal head with the two
tall ears, the same digitigrade legs standing on their toes, the same
bleached linen. Where the Lancer is a tall dog hunched behind a spear, the
King stands straight and still, and makes the room wait for it:

- a statue that has started to live. The bronze is cracked through at the
  chest, the thigh and the arm, and sand pours from the cracks and from a
  chipped shoulder, a thin stream that never stops. One crack in the chest
  shows the glass light inside it;
- the head is a king's: a striped linen headcloth falling in a lappet over
  the near shoulder, a tall bronze crown rising between the ears with glass
  set in it, and a sun-disc of bronze ringed with glass hanging behind the
  head. The ring is the boss's mark: nothing else in the chapter carries a
  halo, and no knight wears one. Under the chin, a broad collar of bands
  and glass beads; at the waist a long linen kilt, an apron, and a royal
  sash the hot wind lifts behind it;
- the weapon is planted, not held level: a glaive taller than the King,
  butt in the sand ahead of the toes and a broad leaf of desert glass at the
  top, seated in a black edge in a bronze crescent. The Lancer's lance is a
  reach; this one is a standard, until it comes down;
- the far fist sits on the hip, the elbow thrown back: the width of a
  confident body, not a guard.

The idle is one slow breath over three seconds. The chest rises two
pixels and the head a beat after, the weight rolls from the far foot to the
near one and back, the glaive leans with the hand a pixel, and the glass in
the crown, the collar and the chest crack pulse with the breath while a light
runs round the sun-disc once a loop. A glint climbs the blade, the sash and
the apron stir in the wind, an ear flicks, and sand trickles all
the while.
"""

from __future__ import annotations

import math
from dataclasses import dataclass

from art.motion import TAU, ease_wave, pulse, smooth, wave
from tinyworld import Canvas, Material, Style

from .palette import (
    BODY,
    BODY_DEEP,
    CLOTH,
    OUTLINE,
    RIM,
    RIM_STRENGTH,
    VOID,
    eye,
    glass,
    use_cell,
)
from .space import space

TITLE = "The Sand King"
HEIGHT_H = 3.6  # to the crown's tip; the ears stand at 3.5
CELL = 384
FLOOR = CELL - 1.0
X = 150.0  # the hips, at rest
HEAD_DROP = 10.0  # the head set down into the shoulders from where it was drawn

CLIPS = {
    "idle": (64, 20.0, True),
}

use_cell(CELL)

SHAFT = Material(
    ["#1A0F08", "#3A2414", "#56361C", "#74502A"],
    line="#120A06",
    ambient=0.3,
    dither=0,
    rim=False,
)
CLOTH_DEEP = Material(
    ["#2A2018", "#3A2E22", "#5E4C38", "#86704F"],
    line="#1A120A",
    ambient=0.3,
    dither=0.02,
)
# The headcloth's dark stripes and the cracks' lips: bronze gone black.
STRIPE = Material(["#24140C", "#3A2414"], rim=False, ambient=0.5, dither=0)
# The headcloth's stripes: linen dyed a step down, not bronze, so the cloth
# stays one shape.
LINEN_STRIPE = Material(["#4A3A2A", "#5E4C38"], rim=False, ambient=0.5, dither=0)
EDGE = Material([OUTLINE], rim=False, ambient=1.0, dither=0)
GLINT = Material(["#F2FAFF"], emissive=True)
SAND = Material(["#9A7A4C"], rim=False, ambient=1.0, dither=0)
SAND_DARK = Material(["#7A5C36"], rim=False, ambient=1.0, dither=0)


@dataclass
class Pose:
    breath: float = 0.0  # the chest swelling and settling, -1 to 1
    nod: float = 0.0  # the head following the breath a beat late, -1 to 1
    shift: float = 0.0  # the weight rolled onto the near foot, -1 to 1
    wind: float = 0.0  # the phase of the hot wind, 0 to 1
    gust: float = 0.5  # how hard it blows, 0 to 1
    glow: float = 0.5  # the glass, 0 to 1
    ring: float = 0.0  # where the light running round the sun-disc is, 0 to 1
    glint: float = -1.0  # a glint climbing the blade, 0 to 1 (off below 0)
    ear: float = 0.0  # the near ear flicking back, 0 to 1
    sand: float = 0.0  # the phase of the sand pouring from the cracks, 0 to 1


def pose_at(clip: str, i: int) -> Pose:
    n = CLIPS[clip][0]
    t = i / n
    run = (t - 0.18) / 0.3
    return Pose(
        breath=ease_wave(t, 1),
        nod=ease_wave(t, 1, -0.08),
        shift=wave(t, 1, 0.25),
        wind=2 * t,
        gust=0.55 + 0.35 * ease_wave(t, 2, 0.2),
        glow=0.4 + 0.5 * smooth(pulse(t, 0.25, 0.4)),
        ring=t,
        glint=run if 0.0 <= run <= 1.0 else -1.0,
        ear=smooth(pulse(t, 0.72, 0.05)),
        sand=4 * t,
    )


def _r(v):
    return float(round(v))


def _bend(a, b, la, lb, side):
    """The joint between `a` and `b` on two lengths, bent to `side`."""
    dx, dy = b[0] - a[0], b[1] - a[1]
    d0 = max(math.hypot(dx, dy), 1e-6)
    d = min(d0, la + lb - 1e-6)
    ux, uy = dx / d0, dy / d0
    s = (la * la - lb * lb + d * d) / (2 * d)
    h = side * math.sqrt(max(0.0, la * la - s * s))
    return (a[0] + ux * s - uy * h, a[1] + uy * s + ux * h)


def _wave(f, root, length, angle, widths, phase, amp, mat, group, segs=7):
    """A strip of cloth thrown from `root` along `angle`, a ripple running
    from the root to the free end; `phase` is in turns."""
    pts = []
    ca, sa = math.cos(angle), math.sin(angle)
    nx, ny = -sa, ca
    for k in range(segs + 1):
        s = k / segs
        d = amp * s * math.sin(TAU * (phase - 0.9 * s))
        pts.append(
            (root[0] + ca * length * s + nx * d, root[1] + sa * length * s + ny * d)
        )
    ws = [widths[0] + (widths[1] - widths[0]) * k / segs for k in range(segs + 1)]
    f.ribbon(pts, ws, mat, group=group)


def _gem(f, c, rx, ry, level, group, rot=0.0):
    """A cabochon of glass in a black seat: low and mid steps on its faces,
    the top step only on a glint pixel when it pulses high."""
    f.ellipse(c, (rx + 1, ry + 1), EDGE, rotation=rot, group=group + "_seat")
    f.ellipse(c, (rx, ry), glass(min(level, 0.6)), rotation=rot, group=group)
    if level > 0.6 and rx >= 2:
        f.pixels([(c[0] - 1, c[1] - 1)], eye(level), group=group + "_hi")


def _crack(f, pts, group):
    f.ribbon(pts, [1.6] + [1.2] * (len(pts) - 2) + [0.6], VOID, group=group)


def _trickle(f, src, fall, phase, count, drift, group, seed=0.0):
    """A thin stream of sand from `src` down `fall` px, grains spaced along
    it and sliding down with `phase` (whole turns loop)."""
    pts = []
    for k in range(count):
        a = (phase + k / count + 0.13 * seed) % 1.0
        y = src[1] + fall * a * a
        x = src[0] + drift * a + 0.7 * math.sin(seed + 9.1 * k)
        pts.append((round(x), round(y)))
    f.pixels(pts, SAND, group=group, lines=False, outline=False)
    # The stream's head, a 2 px column right under the crack.
    f.pixels(
        [(round(src[0]), round(src[1]) + d) for d in range(7)]
        + [(round(src[0]) + 1, round(src[1]) + d) for d in range(3)],
        SAND_DARK,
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
    F = FLOOR
    rise = _r(-2.0 * q.breath)
    nod = _r(-1.6 * q.nod)
    sway = _r(1.5 * q.shift)
    gust = q.gust
    w = q.wind

    # The upper body rides the hips' sway and the breath.
    def up(px, py, k=1.0):
        return (X + px + sway, F - py + k * rise)

    def hd(px, py):
        return (X + px + sway, F - py + HEAD_DROP + rise + nod)

    # --- the glaive's line: planted ahead of the toes, leaning forward ------
    butt = (X + 68.0, F - 1.0)
    lean = 0.075 + 0.003 * round(q.breath)
    ca, sa = math.sin(lean), -math.cos(lean)  # up the shaft
    nx, ny = -sa, ca  # across it, toward the face of the blade

    def along(s, off=0.0):
        return (butt[0] + ca * s + nx * off, butt[1] + sa * s + ny * off)

    # --- the sun-disc behind the head ----------------------------------------
    disc_c = hd(12, 204)
    disc_r = 40.0
    ring = [
        (
            disc_c[0] + disc_r * math.cos(a),
            disc_c[1] + disc_r * 1.06 * math.sin(a),
        )
        for a in (TAU * k / 48 for k in range(49))
    ]
    f.ribbon(ring, [6.0] * 49, BODY_DEEP, group="disc")
    for k in range(6):
        a = TAU * k / 6 - math.pi / 2
        level = 0.2 + 0.75 * pulse((k / 6 - q.ring) % 1.0, 0.0, 0.2) + 0.1 * q.glow
        _gem(
            f,
            (disc_c[0] + disc_r * math.cos(a), disc_c[1] + disc_r * 1.06 * math.sin(a)),
            2.4,
            4.2,
            level,
            f"disc_gem{k}",
            rot=a,
        )

    # --- the far arm: the fist on the hip, the elbow thrown back ------------
    f_sh = up(-12, 156)
    f_el = up(-38, 128, 0.6)
    f_fi = up(-16, 104, 0.2)
    f.capsule(f_sh, f_el, 10.0, BODY_DEEP, end_radius=8.0, group="far_arm")
    f.capsule(f_el, f_fi, 8.0, BODY_DEEP, end_radius=7.0, group="far_arm")
    f.ellipse(f_fi, (7.5, 7.0), BODY_DEEP, group="far_fist")
    f.capsule(up(-30, 136, 0.7), up(-37, 140, 0.7), 4.0, STRIPE, group="far_band")

    # --- the legs -----------------------------------------------------------
    # Short thighs forward, shins back to a high hock, long feet on the toes.
    # The weight rolls between them: the loaded hock sinks a pixel.
    def leg(hip, toe, mat, group, thick, load):
        hock = (toe[0] - 12, F - 40 + _r(load))
        knee = _bend(hip, hock, 35.0, 34.0, -1.0)
        f.capsule(hip, knee, 15.0 * thick, mat, end_radius=10.0 * thick, group=group)
        f.capsule(knee, hock, 13.0 * thick, mat, end_radius=9.0 * thick, group=group)
        f.ellipse(hock, (9.0 * thick, 8.5 * thick), mat, group=group)
        f.capsule(hock, toe, 7.5 * thick, mat, end_radius=6.5 * thick, group=group)
        f.polygon(
            [
                (toe[0] - 8, toe[1] - 8),
                (toe[0] + 9, toe[1] - 8),
                (toe[0] + 25, toe[1] + 5),
                (toe[0] - 10, toe[1] + 5),
            ],
            mat,
            normal=(0.1, -0.6, 0.8),
            group=group,
        )
        # A bronze greave-band at the hock.
        f.capsule(
            (hock[0] - 5, hock[1] - 7),
            (hock[0] + 6, hock[1] - 9),
            2.2,
            BODY_DEEP if mat is BODY else STRIPE,
            group=group + "_band",
        )
        return knee, hock

    leg(up(-10, 100, 0), (X - 24.0, F - 5), BODY_DEEP, "far_leg", 0.95, 1 - q.shift)
    # The royal sash, off the back of the belt, lifted by the wind.
    _wave(
        f,
        up(-22, 102, 0),
        64.0 + 4 * gust,
        math.pi * 0.58 + 0.1 * gust,
        (12.0, 7.0),
        w + 0.15,
        3.0 + 2.0 * gust,
        CLOTH_DEEP,
        "sash",
    )
    n_knee, _ = leg(
        up(8, 100, 0), (X + 20.0, F - 5), BODY, "near_leg", 1.0, 1 + q.shift
    )
    # The crack in the near thigh, sand running out of it.
    _crack(
        f,
        [
            (n_knee[0] - 6, n_knee[1] - 20),
            (n_knee[0] - 2, n_knee[1] - 13),
            (n_knee[0] - 4, n_knee[1] - 7),
            (n_knee[0] + 1, n_knee[1] - 1),
        ],
        "thigh_crack",
    )

    # --- the trunk ------------------------------------------------------------
    f.ellipse(up(2, 112, 0.5), (18.0, 19.0), BODY, group="trunk")
    f.ellipse(
        up(6, 144), (32.0, 26.0 + 0.6 * q.breath), BODY, rotation=0.1, group="trunk"
    )
    # The chest crack, with the glass light inside.
    cpts = [up(14, 156), up(10, 146), up(16, 138), up(12, 126), up(17, 118, 0.7)]
    f.ribbon(cpts, [2.4, 2.2, 2.6, 2.0, 0.8], EDGE, group="chest_crack")
    f.ribbon(cpts[1:4], [0.8, 1.1, 0.6], glass(0.2 + 0.4 * q.glow), group="chest_glow")
    _crack(f, [up(-14, 150), up(-8, 140), up(-12, 128)], "chest_crack2")

    # --- the kilt, the belt and the apron ----------------------------------
    f.polygon(
        [
            up(-24, 108, 0.3),
            up(22, 108, 0.3),
            (X + 30 + sway, F - 80),
            (X + 6 + sway, F - 76),
            (X - 28 + sway, F - 80 + 2 * gust),
        ],
        CLOTH,
        normal=(0.15, -0.3, 0.9),
        bulge=0.5,
        group="kilt",
    )
    for k in range(4):
        x0 = -14 + 11 * k
        f.capsule(
            up(x0, 102, 0.3),
            (X + x0 * 1.25 + 3 + sway, F - 80 + (2 if k == 2 else 0)),
            0.5,
            CLOTH_DEEP,
            group="pleat",
            lines=False,
            outline=False,
        )
    # The apron: a stiff panel off the belt's front, its fringe stirring.
    fl = 2.0 * math.sin(TAU * (w + 0.4)) * gust
    f.polygon(
        [
            up(10, 104, 0.3),
            up(26, 104, 0.3),
            (X + 30 + sway + fl, F - 62),
            (X + 12 + sway + fl, F - 60),
        ],
        CLOTH_DEEP,
        normal=(0.3, -0.2, 0.9),
        group="apron",
    )
    f.capsule(
        (X + 13 + sway + fl, F - 65),
        (X + 29 + sway + fl, F - 66),
        1.0,
        STRIPE,
        group="apron_band",
    )
    f.capsule(up(-24, 108, 0.3), up(26, 106, 0.3), 3.8, BODY_DEEP, group="belt")
    _gem(f, up(18, 107, 0.3), 3.2, 2.6, q.glow, "buckle")

    # --- the neck, the headcloth and the head --------------------------------
    f.capsule(up(10, 162), hd(20, 184), 15.0, BODY, end_radius=12.0, group="neck")
    # The headcloth: linen over the back of the skull, falling to the shoulders.
    f.polygon(
        [hd(10, 204), hd(-10, 198), hd(-16, 166), hd(0, 158), hd(14, 170)],
        CLOTH,
        normal=(-0.2, -0.2, 0.9),
        bulge=0.6,
        group="nemes",
    )
    for k in range(4):
        f.capsule(
            hd(-12 + 1 * k, 192 - 8 * k),
            hd(6 + 2 * k, 194 - 8 * k),
            1.0,
            LINEN_STRIPE,
            group="nemes_stripe",
            lines=False,
            outline=False,
        )
    # The crown: a tall bronze cap raked back off the skull behind the ears,
    # banded at the brow, a long lozenge of glass set up its face.
    f.polygon(
        [
            hd(-6, 196),
            hd(12, 206),
            hd(0, 232),
            hd(-16, 254),
            hd(-21, 250),
            hd(-14, 216),
        ],
        BODY,
        normal=(-0.1, -0.4, 0.9),
        bulge=0.5,
        group="crown",
    )
    f.capsule(hd(-6, 200), hd(15, 207), 2.8, BODY_DEEP, group="crown_band")
    _gem(f, hd(-6, 224), 2.4, 6.0, q.glow, "crown_gem", rot=-0.65)
    # The far ear, a step darker and behind.
    f.polygon(
        [hd(6, 204), hd(5, 234), hd(8, 231), hd(10, 236), hd(13, 228), hd(19, 206)],
        BODY_DEEP,
        normal=(-0.2, -0.3, 0.9),
        group="far_ear",
    )
    f.ellipse(hd(24, 192), (17.0, 14.0), BODY, group="head")
    # The muzzle: long, narrow, tipped a little down.
    f.polygon(
        [hd(30, 205), hd(74, 191), hd(73, 186), hd(30, 180)],
        BODY,
        normal=(0.25, -0.5, 0.8),
        group="head",
    )
    f.polygon(
        [hd(32, 181), hd(66, 185), hd(34, 174)],
        BODY_DEEP,
        normal=(0.0, 0.4, 0.9),
        group="jaw",
    )
    f.ellipse(hd(73, 189), (2.6, 2.2), VOID, group="nose", lines=False)
    # The near ear: tall, set back, flicking once.
    flick = 5.0 * q.ear
    f.polygon(
        [hd(15, 204), hd(19 - flick, 250 - flick * 0.4), hd(33, 204)],
        BODY,
        normal=(0.2, -0.4, 0.9),
        group="ear",
    )
    f.polygon(
        [hd(20, 208), hd(21 - flick, 240 - flick * 0.4), hd(28, 208)],
        VOID,
        group="ear",
        lines=False,
    )
    # The kohl band across the eye, and the eye burning in it.
    f.polygon(
        [hd(20, 200), hd(48, 194), hd(47, 189), hd(21, 194)],
        VOID,
        group="head",
        lines=False,
    )
    f.ellipse(hd(35, 194.0), (3.4, 1.3), eye(q.glow + 0.1), rotation=0.22, group="eye")
    # A heavy brow over it, sloping down to the snout: the King scowls.
    f.polygon(
        [hd(22, 204), hd(46, 198), hd(46, 195), hd(24, 199)],
        BODY_DEEP,
        normal=(0.1, -0.7, 0.7),
        group="brow",
    )
    # The mouth: a black seam along the jaw.
    f.capsule(hd(36, 181), hd(62, 185), 0.6, VOID, group="mouth", lines=False)
    # --- the near shoulder and upper arm, the elbow hanging under the grip ---
    grip_s = 136.0
    n_sh = up(16, 150)
    hand = along(grip_s)
    n_el = _bend(n_sh, hand, 40.0, 38.0, 1.0)
    f.ellipse(n_sh, (15.0, 13.0), BODY, rotation=0.3, group="shoulder")
    f.capsule(n_sh, n_el, 12.0, BODY, end_radius=9.5, group="near_arm")
    _crack(
        f,
        [up(20, 146), (n_sh[0] + 10, n_sh[1] + 12), (n_el[0] - 2, n_el[1] - 6)],
        "arm_crack",
    )

    # --- the collar ----------------------------------------------------------
    cc = up(14, 160)
    for k, (rr, mat) in enumerate(((30.0, BODY_DEEP), (24.0, CLOTH), (18.0, BODY))):
        arc = [
            (cc[0] + rr * math.cos(a), cc[1] + rr * 0.72 * math.sin(a))
            for a in (math.pi * (0.95 - 0.95 * j / 12) for j in range(13))
        ]
        f.ribbon(arc, [6.0] * 13, mat, group=f"collar{k}")
    for j in range(5):
        a = math.pi * (0.8 - 0.65 * j / 4)
        _gem(
            f,
            (cc[0] + 24 * math.cos(a), cc[1] + 24 * 0.72 * math.sin(a)),
            1.6,
            1.6,
            min(0.55, q.glow * (0.5 + 0.5 * pulse(j / 4, (q.ring * 2) % 1.0, 0.3))),
            f"bead{j}",
        )
    # The headcloth's lappet over the near shoulder, on top of the collar.
    f.polygon(
        [hd(6, 186), hd(16, 180), up(18, 150), up(8, 148)],
        CLOTH,
        normal=(0.1, -0.2, 0.9),
        group="lappet",
    )
    for k in range(3):
        y = 176 - 9 * k
        f.capsule(
            hd(8 + k * 1.5, y),
            hd(16 + k * 0.8, y - 2),
            0.9,
            LINEN_STRIPE,
            group="lappet_stripe",
            lines=False,
            outline=False,
        )

    # A chip knocked out of the upper arm: the statue is hollow, and sand
    # pours from it.
    cx = n_sh[0] + 0.62 * (n_el[0] - n_sh[0])
    cy = n_sh[1] + 0.62 * (n_el[1] - n_sh[1])
    chip = [
        (cx - 7, cy - 6),
        (cx - 2, cy - 10),
        (cx + 2, cy - 7),
        (cx + 6, cy - 9),
        (cx + 5, cy - 3),
        (cx, cy - 1),
        (cx - 5, cy - 2),
    ]
    f.polygon(chip, VOID, group="chip", lines=False)
    f.polygon(
        [(x, y + 2) for x, y in chip[4:]] + [(cx - 6, cy - 3)],
        SAND_DARK,
        group="chip_sand",
        lines=False,
        outline=False,
    )

    # --- the glaive ------------------------------------------------------------
    f.capsule(butt, along(236.0), 3.0, SHAFT, group="shaft")
    f.ellipse(along(4.0), (5.0, 4.0), BODY, group="ferrule")
    for s in (150.0, 158.0):
        f.capsule(along(s, -4), along(s, 4), 1.6, BODY_DEEP, group="wrap")
    # The bronze crescent the blade is seated in.
    f.polygon(
        [
            along(226, -15),
            along(232, -8),
            along(238, 0),
            along(232, 8),
            along(226, 15),
            along(238, 13),
            along(246, 0),
            along(238, -13),
        ],
        BODY,
        normal=(0.3, -0.4, 0.85),
        group="crescent",
    )
    tip = along(310.0)

    def leaf(grow):
        return [
            along(242 - grow, 0),
            along(248 - grow, -6 - grow),
            along(266, -16 - grow),
            along(310 + 1.6 * grow, 0),
            along(266, 16 + grow),
            along(248 - grow, 6 + grow),
        ]

    f.polygon(leaf(1.4), EDGE, group="blade_edge", lines=False, outline=False)
    mat = glass(min(q.glow, 0.6))
    f.polygon(
        [along(244), along(248, -6), along(266, -16), tip],
        mat,
        normal=(0.0, -0.85, 0.4),
        group="blade",
        lines=False,
    )
    f.polygon(
        [along(244), along(248, 6), along(266, 16), tip],
        mat,
        normal=(0.0, 0.95, 0.2),
        group="blade",
        lines=False,
    )
    f.capsule(
        along(248),
        along(303),
        0.7,
        eye(q.glow),
        group="ridge",
        lines=False,
        outline=False,
    )
    if q.glint >= 0.0:
        s = 254.0 + 50.0 * smooth(q.glint)
        f.capsule(
            along(s - 4, -3.0),
            along(s + 4, -2.0),
            0.7,
            GLINT,
            group="glint",
            lines=False,
            outline=False,
        )

    # --- the near arm, holding the glaive at chest height --------------------
    f.capsule(n_el, hand, 10.0, BODY, end_radius=7.5, group="forearm")
    f.capsule(
        (n_el[0] + 0.3 * (hand[0] - n_el[0]), n_el[1] + 0.3 * (hand[1] - n_el[1])),
        (n_el[0] + 0.45 * (hand[0] - n_el[0]), n_el[1] + 0.45 * (hand[1] - n_el[1])),
        9.6,
        BODY_DEEP,
        group="bracer",
    )
    f.ellipse(hand, (8.0, 7.5), BODY, group="fist")
    f.capsule(
        along(grip_s - 5, -7), along(grip_s - 5, 6), 1.0, BODY_DEEP, group="knuckle"
    )

    # --- sand pouring from the cracks ----------------------------------------
    _trickle(f, (cx - 1, cy + 1), F - cy - 1, q.sand * 0.5, 16, -3, "sand3", 0.7)
    _trickle(f, (n_el[0], n_el[1] + 9), F - n_el[1] - 9, q.sand, 14, -3, "sand0", 0.0)
    _trickle(
        f,
        (f_el[0] - 3, f_el[1] + 8),
        F - f_el[1] - 8,
        q.sand * 0.75,
        12,
        -4,
        "sand1",
        1.3,
    )
    _trickle(
        f,
        (n_knee[0] + 1, n_knee[1] + 1),
        F - n_knee[1],
        q.sand * 1.25,
        8,
        -2,
        "sand2",
        2.1,
    )
    # Where the streams land: low drifts that never quite build.
    for sx, wdt in ((n_el[0] - 3, 7.0), (f_el[0] - 7, 6.0), (n_knee[0] - 1, 5.0)):
        f.ellipse((sx, F - 1), (wdt, 2.0), SAND, group="drift", lines=False)
    return f
