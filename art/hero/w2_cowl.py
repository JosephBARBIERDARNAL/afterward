"""W2 — Cowl (from W, Driftash).

The same dark-purple smoke in the same slow wind from the right, now held
in a relaxed standing figure: weight settled on the back leg, arms hanging
loose, the breath lifting the shoulders.

Bare, the figure is dense smoke you can read as a person (head, shoulders,
arms, legs), its edges eroded by the wind, inside a loose halo of dust:
motes that wheel round it and motes that tear off its back and blow away
downwind, dimming, while others drift back in to it.

Masked, the body smooths into one plain smoke form with soft shading under
a close dark grey cowl that hugs the head, frames the mask and drapes onto
the shoulders, its back edge frayed into grey smoke. Long glowing crimson
trails stream from the cowl's back and from both shoulders, waving in the
wind and breaking into embers far downwind; white ash flakes drift past.
"""

from __future__ import annotations

import math

import numpy as np
from tinyworld.material import rgb

from tinyworld import Canvas, Material, Style

from .q_rig import draw_mask
from .q_shedding import flare
from .space import space
from .w_driftash import RAMP, RIM, gradient_light, smear, soft_capsule, wind_noise

TITLE = "Cowl"
FRAMES = 48
FPS = 20

_YY, _XX = np.mgrid[0 : space.height, 0 : space.width].astype(np.float64) + 0.5

# The cowl's greys, shadow to light, and the backlight on its edge.
HOOD = np.array(
    [rgb(c) for c in ("#18181e", "#202028", "#2a2a33", "#35353f", "#42424d", "#52525e")]
)
HOOD_DUST = np.array([rgb(c) for c in ("#2c2c36", "#3c3c48")])
HOOD_RIM = rgb("#8a8a9c")

# Light motes of dust round the bare form, nearest to farthest.
MOTE = [
    Material(["#9478d0"], rim=False, ambient=1.0, dither=0),
    Material(["#6e58a6"], rim=False, ambient=1.0, dither=0),
    Material(["#4e3e7c"], rim=False, ambient=1.0, dither=0),
    Material(["#352a58"], rim=False, ambient=1.0, dither=0),
]

# The trails: each step a ramp from its edges to its hot core (an emissive
# shape picks its colour by how squarely its normal faces the viewer).
GLOW = [
    Material(["#b01e3e", "#e8385a", "#ff8a9c"], emissive=True),
    Material(["#a01a3a", "#d82c4c", "#f8607a"], emissive=True),
    Material(["#8e1636", "#c42444", "#ec4462"], emissive=True),
    Material(["#741230", "#a81c3c", "#d8334f"], emissive=True),
    Material(["#5e1030", "#8e1636", "#b82242"], emissive=True),
]
EMBER = [
    Material(["#ff8a9c"], emissive=True),
    Material(["#e0405a"], emissive=True),
    Material(["#b82242"], emissive=True),
    Material(["#8e1636"], emissive=True),
    Material(["#5e1030"], emissive=True),
]
ASH = [
    Material(["#ffffff"], emissive=True),
    Material(["#fff0f2"], emissive=True),
    Material(["#e8c8d4"], emissive=True),
]


def breath(t):
    """0..1, once a loop: in through the first half, out through the second."""
    return (1 - math.cos(math.tau * t)) / 2


def skeleton(t):
    """The relaxed stance, facing right: (a, b, radius at a, at b, depth)
    for each part, depth 0 behind the torso, 2 in front of it. Returns the
    head, the lift of the shoulders (whole pixels) and the parts."""
    b = breath(t)
    lift = round(b)
    sw = math.sin(math.tau * t)
    sy = 80 - lift
    head = (67, 70 - lift)
    parts = [
        # far leg (forward, straight, bearing little) and far arm, behind
        ((68, 99), (70, 111), 3.6, 2.9, 0),
        ((70, 111), (71, 123), 2.8, 2.1, 0),
        ((70, 125), (75, 126), 1.6, 1.3, 0),
        ((71, sy + 1), (74, sy + 11), 2.4, 2.1, 0),
        ((74, sy + 11), (75 + 0.3 * sw, sy + 20), 2.0, 1.7, 0),
        ((75 + 0.3 * sw, sy + 20), (76 + 0.3 * sw, sy + 23), 1.8, 1.4, 0),
        # torso, hips and neck
        ((66, sy + 3), (65, 97), 5.2, 4.2, 1),
        ((65, 96), (66, 100), 5.2, 4.6, 1),
        ((59, sy + 1), (71, sy + 1), 3.0, 2.8, 1),
        ((66, sy), (67, head[1] + 4), 2.3, 2.2, 1),
        # near leg (back, bearing the weight, knee easy) and near arm, in front
        ((63, 100), (62, 112), 3.9, 3.0, 2),
        ((62, 112), (60, 123), 3.0, 2.1, 2),
        ((59, 125), (65, 126), 1.7, 1.3, 2),
        ((59, sy + 1), (57, sy + 11), 2.7, 2.3, 2),
        ((57, sy + 11), (57 - 0.3 * sw, sy + 20), 2.2, 1.9, 2),
        ((57 - 0.3 * sw, sy + 20), (58 - 0.3 * sw, sy + 23), 2.0, 1.5, 2),
    ]
    return head, lift, parts


def body_field(parts):
    """The parts as one density field, with who owns each pixel (by part,
    a limb's three pieces one owner) and how deep it sits."""
    dens = np.zeros((space.height, space.width))
    owner = np.full((space.height, space.width), -1)
    rank = np.full((space.height, space.width), -1)
    for i, (a, b, ra, rb, depth) in sorted(enumerate(parts), key=lambda p: p[1][4]):
        d = np.clip(soft_capsule(a, b, ra, rb)[0] * 2.0, 0, 1)
        on = d > 0.35
        owner = np.where(on, i // 3, owner)
        rank = np.where(on, depth, rank)
        dens = np.maximum(dens, d)
    return dens, owner, rank


def seams(owner, rank):
    """Where a nearer part passes over a farther one."""
    seam = np.zeros((space.height, space.width), dtype=bool)
    for dx, dy in ((1, 0), (-1, 0), (0, 1), (0, -1)):
        no = np.roll(owner, (-dy, -dx), (0, 1))
        nr = np.roll(rank, (-dy, -dx), (0, 1))
        seam |= (owner >= 0) & (no >= 0) & (no != owner) & (nr > rank)
    return seam


def head_field(head, rx=6.2, ry=6.6):
    hd = np.sqrt(
        ((space.geometry.xx - head[0] - 1.5) / rx) ** 2
        + ((space.geometry.yy - head[1] + 0.5) / ry) ** 2
    )
    return np.clip((1 - hd) * 2.5, 0, 1)


def blur3(a):
    out = a.copy()
    for axis in (0, 1):
        out = (np.roll(out, 1, axis) + out + np.roll(out, -1, axis)) / 3
    return out


def paint_ramp(f, mask, ramp, light, group, outline=True, rim=True):
    lv = np.clip(light, 0, 0.999)
    col = np.zeros((space.height, space.width, 3))
    col[mask] = ramp[(lv * len(ramp)).astype(int)[mask]]
    f.paint(mask, col, group=group, outline=outline)
    f.rim_on[mask] = rim


# -- the bare form ----------------------------------------------------------------


def halo(f, t, centre, front):
    """Dust wheeling loosely round the body, stretched downwind: the half of
    each orbit behind the body drawn before it, dimmer."""
    rng = np.random.default_rng(5)
    for k in range(40):
        turns = 1 if k % 3 else 2
        ph = rng.random()
        rx = 10 + 10 * rng.random()
        ry = 3 + 3 * rng.random()
        cy = centre[1] - 26 + 54 * rng.random()
        a = math.tau * (t * turns * (1 if k % 2 else -1) + ph)
        z = math.sin(a)
        if (z > 0) != front:
            continue
        x = centre[0] - 4 + rx * math.cos(a) - 3 * (1 + math.cos(a))
        y = cy + ry * math.sin(a) + 1.5 * math.sin(math.tau * (t * 2 + ph))
        m = MOTE[1 if z > 0.4 else 2 if z > -0.4 else 3]
        f.pixels([(x, y)], m, group="dust", outline=False, lines=False)


def stream(f, t, home):
    """Motes torn off the body's back and blown away, dimming as they go;
    others ride back in from the far side (the same paths run backwards)."""
    rng = np.random.default_rng(9)
    for k in range(52):
        speed = 1 + (k % 2)
        ph = rng.random()
        hx, hy = home[int(rng.integers(len(home)))]
        reach = 22 + 26 * rng.random()
        rise = 0.15 + 0.25 * rng.random()
        u = (t * speed + ph) % 1.0
        back = k % 5 == 0
        s = 1 - u if back else u
        x = hx - s * reach + 1.5 * math.sin(math.tau * (u * 2 + ph))
        y = hy - s * reach * rise + 1.2 * math.sin(math.tau * (u * 3 + ph * 2))
        step = min(3, int(s * 4.2))
        if step >= 3 and (k + int(t * FRAMES)) % 2:
            continue
        pts = [(x, y)]
        if s < 0.35 and k % 3 == 0:
            pts.append((x - 1, y))
        f.pixels(pts, MOTE[step], group="dust", outline=False, lines=False)


def frame_bare(t: float) -> Canvas:
    f = Canvas(
        size=space.size, style=Style(rim=RIM, rim_strength=0.5, outline="#07040e")
    )
    na, nb = wind_noise(t)
    head, lift, parts = skeleton(t)
    centre = (66, 92 - lift)

    halo(f, t, centre, front=False)
    # dust leaving from along the back of the head, shoulders, arm and legs
    home = [
        (62, head[1] - 3),
        (61, head[1] + 3),
        (58, 82),
        (56, 92),
        (57, 101),
        (59, 110),
        (57, 121),
        (64, 88),
    ]
    stream(f, t, home)

    dens, owner, rank = body_field(parts)
    hdens = head_field(head)
    dens = np.maximum(dens, hdens)
    # the wind eats the edges and tugs them back in short wisps
    dens = dens * (0.84 + 0.34 * nb)
    tail = smear(dens, 12, 0.3, 4.0)
    streak = np.clip((na - 0.4) * 2.6, 0, 1) * (0.4 + 0.8 * nb)
    dens = np.maximum(dens, tail * streak)
    # a thin veil of dust hangs round it
    veil = blur3(blur3(blur3(np.clip(dens * 1.4, 0, 1))))
    veil = (
        np.maximum(veil, smear(veil, 10, 0.3, 5.0))
        * np.clip((nb - 0.25) * 2.0, 0, 1)
        * (0.6 + 0.6 * na)
    )
    veil = np.clip(veil * 0.7, 0, 0.4)
    dens = np.maximum(dens, veil)
    sm = blur3(dens)
    seam = seams(owner, rank)
    light = 0.4 + 2.4 * gradient_light(blur3(sm)) + 0.25 * (na - 0.5)
    light = np.where(rank == 0, light - 0.15, light)
    light = np.where(seam, light - 0.5, light)
    light = np.clip(light + space.geometry.bayer * 0.06, 0, 0.999)
    vis = dens > 0.16
    dusty = vis & (dens <= 0.42)
    solid = dens > 0.42
    col = np.zeros((space.height, space.width, 3))
    col[dusty] = RAMP[np.where(dens > 0.3, 1, 0)[dusty]]
    col[solid] = RAMP[(2 + light * (len(RAMP) - 2)).astype(int)[solid]]
    f.paint(dusty, col, group="smoke", outline=False)
    f.paint(solid, col, group="smoke", outline=True)
    f.rim_on[solid] = True

    halo(f, t, centre, front=True)
    return f


# -- the masked form --------------------------------------------------------------


def cowl(f, t, head, lift, na, nb):
    """The dark grey cowl: a close shell round the skull, open at the face,
    falling onto the shoulders as a short capelet; its back edge frayed into
    the wind."""
    hx, hy = head
    # the shell, a little larger than the head and set back from the face
    sd = np.sqrt(
        ((space.geometry.xx - hx - 0.3) / 7.6) ** 2
        + ((space.geometry.yy - hy + 0.6) / 8.2) ** 2
    )
    shell = np.clip((1 - sd) * 3.0, 0, 1)
    # open at the face, which the mask fills
    shell *= ~(
        (space.geometry.xx > hx + 2)
        & (space.geometry.yy > hy - 5)
        & (space.geometry.yy < hy + 7)
    )
    # the capelet: a rounded bell from the neck over the shoulders
    top = hy + 3
    yy = (space.geometry.yy - top) / (82 - lift - top)
    half = 3.5 + 5.5 * np.clip(yy, 0, 1) ** 0.6
    cx = 65.5 + 1.0 * np.clip(yy, 0, 1)
    cape = (
        np.clip((half - np.abs(space.geometry.xx - cx)) / 1.5, 0, 1)
        * (yy > 0)
        * (yy < 1.0)
    )
    # its hem dips at the front and back of the chest
    hem = 82 - lift + 1.0 * np.cos((space.geometry.xx - cx) / half * 2.2)
    cape = cape * (space.geometry.yy < hem)
    dens = np.maximum(shell, cape)
    # the back edge, frayed into the wind
    frayed = (
        smear(dens, 16, 0.25, 6.0) * np.clip((na - 0.25) * 2.4, 0, 1) * (0.5 + 0.9 * nb)
    )
    frayed *= space.geometry.xx < hx - 2
    solid = dens > 0.4
    dust = (frayed > 0.25) & ~solid & ~(f.alpha & ~f.emissive)
    col = np.zeros((space.height, space.width, 3))
    col[dust] = HOOD_DUST[np.where(frayed > 0.5, 1, 0)[dust]]
    f.paint(dust, col, group="cowl", outline=False)
    # shading: lit from the upper left, deep inside the opening at the face
    sm = blur3(dens)
    light = (
        0.5
        + 2.2 * gradient_light(sm)
        - 0.2 * np.clip((space.geometry.yy - hy - 6) / 10, 0, 1)
    )
    light += 0.12 * np.clip((hx + 2 - space.geometry.xx) / 8, -1, 1)
    # the crown rounded like a skull under cloth
    light += (
        0.7
        * np.clip(1 - sd, 0, 1)
        * np.clip((hx + 1 - space.geometry.xx + hy - 2 - space.geometry.yy) / 9, -1, 1)
    )
    # folds down the capelet
    fold = np.sin((space.geometry.xx - cx) * 1.1 + 0.4) * (yy > 0.25)
    light = light - 0.14 * (fold < -0.6)
    # the shadow inside the opening, round the mask
    light -= 0.35 * (
        (space.geometry.xx > hx)
        & (space.geometry.xx < hx + 3)
        & (space.geometry.yy > hy - 6)
        & (space.geometry.yy < hy + 7)
    )
    paint_ramp(f, solid, HOOD, light, "cowl", rim=False)
    # the backlight along its right and top edges
    empty = ~f.alpha
    edge = solid & (
        np.roll(empty, -1, 1) | (np.roll(empty, 1, 0) & (space.geometry.xx > hx - 3))
    )
    f.color[edge] = HOOD_RIM * 0.7 + f.color[edge] * 0.3
    return solid


def lip(f, head):
    """The cowl's front edge over the mask's brow, so the mask sits inside it."""
    hx, hy = head
    pts = [(hx + i, hy - 7) for i in range(0, 4)] + [
        (hx + 4, hy - 7),
        (hx + 5, hy - 6),
        (hx + 6, hy - 6),
    ]
    pts += [(hx - 1, hy - 6), (hx, hy - 6)]
    m = np.zeros((space.height, space.width), dtype=bool)
    for x, y in pts:
        m[int(y), int(x)] = True
    col = np.zeros((space.height, space.width, 3))
    col[m] = HOOD[4]
    rimp = [(hx + 4, hy - 7), (hx + 5, hy - 6), (hx + 6, hy - 6)]
    for x, y in rimp:
        col[int(y), int(x)] = HOOD_RIM * 0.7 + HOOD[3] * 0.3
    f.paint(m, col, group="cowl")
    f.rim_on[m] = False


def trail(f, root, t, length, phase, amp, rise, width, cycles=1):
    """A ribbon of crimson light off the cowl or a shoulder, blown downwind:
    a wave running down it, thinning and cooling, its end breaking into
    embers that drift on."""
    n = int(length)
    pts = []
    for i in range(n + 1):
        s = i / length
        x = root[0] - i
        y = root[1] - rise * i
        y += amp * s * math.sin(math.tau * (t * cycles * 2 - s * 1.3 + phase))
        y += (
            0.5
            * amp
            * s
            * s
            * math.sin(math.tau * (t * cycles - s * 0.6 + phase * 1.7))
        )
        pts.append((x, y))
    solid_to = int(n * 0.78)
    for i in range(solid_to):
        s = i / length
        r = width * (1 - 0.75 * s) + 0.25 * math.sin(
            math.tau * (t * 2 - s * 2.5 + phase)
        )
        mat = GLOW[min(len(GLOW) - 1, int(s * 5.5))]
        f.capsule(pts[i], pts[i + 1], max(0.55, r), mat, group="trail", outline=False)
    # the end comes apart into beads, then into embers blown on
    for i in range(solid_to, n):
        if (i + int(t * FRAMES / 2)) % 3:
            continue
        f.pixels([pts[i]], EMBER[3], group="trail", outline=False)
    end = pts[solid_to]
    for k in range(6):
        u = (t * (1 + k % 2) + k / 6 + phase) % 1.0
        x = end[0] - 4 - u * 26
        y = (
            end[1]
            - u * 26 * rise
            - u * 3
            + 1.5 * math.sin(math.tau * (u * 2 + k * 0.3 + phase))
        )
        if u > 0.75 and (k + int(t * FRAMES)) % 2:
            continue
        f.pixels([(x, y)], EMBER[min(4, 1 + int(u * 4))], group="ember", outline=False)


def flakes(f, t, centre):
    """White ash on the wind, carried past and away to the left."""
    for k in range(7):
        u = (t * (1 + k % 2) + k * 0.31) % 1.0
        x = centre[0] + 18 - u * 78 + 2 * math.sin(math.tau * (u * 2 + k * 0.3))
        y = centre[1] - 26 + k * 8 - u * 14 + 1.5 * math.sin(math.tau * (u * 3 + k))
        m = ASH[min(2, int(u * 3))]
        pts = [(x, y)]
        if math.sin(math.tau * (t * 4 + k * 0.37)) > 0.2:
            pts.append((x + 1, y - 1))
        f.pixels(pts, m, group="ash", outline=False, lines=False)


def frame(t: float) -> Canvas:
    f = Canvas(
        size=space.size, style=Style(rim=RIM, rim_strength=0.5, outline="#07040e")
    )
    na, nb = wind_noise(t)
    head, lift, parts = skeleton(t)
    centre = (66, 92 - lift)
    hx, hy = head

    # the trails, rooted behind the cowl and the shoulders
    trail(f, (hx - 6, hy - 3), t, 56, 0.0, 4.0, 0.16, 1.5)
    trail(f, (hx - 7, hy + 4), t, 50, 0.35, 4.5, 0.1, 1.3)
    trail(f, (59, 81 - lift), t, 46, 0.7, 5.0, 0.06, 1.3)
    trail(f, (63, 84 - lift), t, 38, 0.15, 3.5, 0.02, 1.0, cycles=2)

    # the body: one plain smoke form, shaded softly
    dens, owner, rank = body_field(parts)
    dens = np.maximum(dens, head_field(head) * (space.geometry.yy > hy))
    sm = blur3(blur3(dens))
    light = 0.38 + 2.2 * gradient_light(sm)
    light = np.where(rank == 0, light - 0.16, light)
    light = np.where(seams(owner, rank), light - 0.45, light)
    light = np.clip(light + space.geometry.bayer * 0.04, 0, 0.999)
    solid = dens > 0.4
    paint_ramp(f, solid, RAMP[2:], light, "smoke")

    cowl(f, t, head, lift, na, nb)
    draw_mask(f, head, t, flare(t))
    lip(f, head)
    flakes(f, t, centre)
    return f
