"""Lean's body: one mass of dark violet dust in a wind that always blows
from the right.

The body is long and a little gaunt: a small head, narrow shoulders that
slope away, a long torso tapering to a narrow waist, long limbs thinning to
wrists and ankles and coming apart into dust at the hands and feet. Every
part is a soft capsule in a single distance field joined by smooth unions
(`body_field`), lit from a height field of the same parts, the far limbs
only a little darker; `dissolve` breaks its outline into grain, and the
motes of `BARE_MOTES` stream off its back. `l_rig.py` lays it over the
skeleton of `q_rig.py`.
"""

from __future__ import annotations

import numpy as np
from tinyworld.material import rgb

from tinyworld import Canvas

from .space import space

_YY, _XX = np.mgrid[0 : space.height, 0 : space.width].astype(np.float64) + 0.5

# The smoke: two steps of thin dust, then the body from near black to a
# dim violet light.
DUST = np.array([rgb(c) for c in ("#251c3e", "#1c1530")])
BODY = np.array(
    [
        rgb(c)
        for c in (
            "#050309",
            "#09060f",
            "#0e0918",
            "#140d22",
            "#1b122e",
            "#25183e",
            "#342356",
        )
    ]
)
RIM = "#6f5cae"
OUTLINE = "#040209"
MOTE = [rgb(c) for c in ("#4a3a78", "#382b5e", "#2a2048", "#1f1836")]


# Light from the upper left, toward the viewer.
LX, LY, LZ = -0.55, -0.6, 0.58


# -- the body as one field --------------------------------------------------------


def _segment(a, b, ra, rb):
    """Distance to a tapered segment's surface, and its height above the
    picture plane (a round section)."""
    ax, ay = a
    bx, by = b
    dx, dy = bx - ax, by - ay
    ll = dx * dx + dy * dy + 1e-9
    u = np.clip(
        ((space.geometry.xx - ax) * dx + (space.geometry.yy - ay) * dy) / ll, 0, 1
    )
    ox, oy = space.geometry.xx - (ax + u * dx), space.geometry.yy - (ay + u * dy)
    d = np.sqrt(ox * ox + oy * oy)
    r = ra + (rb - ra) * u
    return d - r, r


def _blob(c, rx, ry):
    q = np.sqrt(
        ((space.geometry.xx - c[0]) / rx) ** 2 + ((space.geometry.yy - c[1]) / ry) ** 2
    )
    r = min(rx, ry)
    return (q - 1) * r, np.full((space.height, space.width), r)


def smin(a, b, k):
    h = np.clip(0.5 + 0.5 * (b - a) / k, 0, 1)
    return b * (1 - h) + a * h - k * h * (1 - h)


def body_field(parts):
    """Parts (kind, args, z, far, blend) into one smooth distance field, and
    a light from a height field of the same parts. `z` lifts a part toward
    the viewer, `far` darkens it, `blend` is how softly it joins the rest."""
    sdf = None
    hs = []
    for kind, args, z, far, k in parts:
        d, r = _segment(*args) if kind == "seg" else _blob(*args)
        sdf = d if sdf is None else smin(sdf, d, k)
        inside = np.clip(-d / r, 0, 1)
        hgt = z + r * np.sqrt(1 - (1 - inside) ** 2) - np.clip(d, 0, None) * 1.2
        hs.append((hgt, far))
    if sdf is None:
        raise ValueError("A body needs at least one part")
    # a soft maximum of the heights, so the parts swell into each other
    stack = np.array([h for h, _ in hs])
    top = stack.max(axis=0)
    wts = np.exp((stack - top) / 0.9)
    wts /= wts.sum(axis=0)
    hf = top + 0.9 * np.log(np.exp((stack - top) / 0.9).sum(axis=0))
    farness = (wts * np.array([fa for _, fa in hs])[:, None, None]).sum(axis=0)
    gx = np.zeros_like(hf)
    gy = np.zeros_like(hf)
    gx[:, 1:-1] = (hf[:, 2:] - hf[:, :-2]) / 2
    gy[1:-1, :] = (hf[2:, :] - hf[:-2, :]) / 2
    nz = 1.0 / np.sqrt(gx * gx + gy * gy + 1)
    lam = (-gx * LX - gy * LY + LZ) * nz
    light = 0.02 + 1.05 * np.clip(lam, 0, 1) - 0.13 * farness
    dens = np.clip(0.5 - sdf / 2.4, 0, 1)
    return dens, light, sdf


def paint(f: Canvas, dens, light, sdf, thr=0.18, core=0.42, dither=0.05):
    """Thin dust and the lit body; dust caught in the narrow gaps close to
    the body (under an arm, between the legs) takes the body's dark."""
    vis = dens > thr
    dusty = vis & (dens <= core)
    body = dens > core
    col = np.zeros((space.height, space.width, 3))
    thin = np.where(dens > (thr + core) / 2, 1, 0)
    col[dusty] = DUST[thin[dusty]]
    near = dusty & (sdf < 1.6)
    col[near] = BODY[1]
    lv = np.clip(light + space.geometry.bayer * dither, 0, 0.999)
    idx = (lv * len(BODY)).astype(int)
    col[body] = BODY[idx[body]]
    f.paint(dusty, col, group="smoke", outline=False)
    f.paint(body, col, group="smoke", outline=True)
    f.rim_on[body] = True


def lean_parts(p):
    """The body's parts from a pose's joints."""
    seg = "seg"
    return [
        # far leg and arm, behind
        (seg, (p["fhip"], p["fknee"], 3.0, 2.2), -2.0, 1, 1.5),
        (seg, (p["fknee"], p["fankle"], 2.2, 1.0), -2.0, 1, 1.2),
        (seg, (p["fankle"], p["ftoe"], 1.1, 0.6), -2.0, 1, 1.0),
        (seg, (p["fsho"], p["felb"], 1.9, 1.5), -1.5, 1, 2.2),
        (seg, (p["felb"], p["fwri"], 1.5, 0.8), -1.5, 1, 1.0),
        (seg, (p["fwri"], p["fhand"], 0.9, 0.4), -1.5, 1, 0.8),
        # the trunk: a long chest tapering to the waist, the pelvis, a thin
        # neck, shoulders sloping away from it
        (seg, (p["chest"], p["waist"], 4.4, 2.6), 0.0, 0, 2.0),
        (seg, (p["waist"], p["pelvis"], 2.6, 3.5), 0.0, 0, 2.0),
        (seg, (p["neck"], p["chest"], 1.7, 2.6), 0.0, 0, 1.6),
        (seg, (p["neck"], p["nsho"], 1.5, 2.0), 0.0, 0, 1.8),
        (seg, (p["neck"], p["fsho"], 1.4, 1.8), -0.5, 0.3, 1.8),
        ("blob", (p["skull"], 4.6, 5.8), 0.5, 0, 1.4),
        # near leg and arm, in front
        (seg, (p["nhip"], p["nknee"], 3.1, 2.3), 1.0, 0, 1.8),
        (seg, (p["nknee"], p["nankle"], 2.3, 1.0), 1.0, 0, 1.2),
        (seg, (p["nankle"], p["ntoe"], 1.1, 0.6), 1.0, 0, 1.0),
        (seg, (p["nsho"], p["nelb"], 2.0, 1.6), 4.0, -0.5, 2.2),
        (seg, (p["nelb"], p["nwri"], 1.6, 0.8), 4.0, -0.5, 1.0),
        (seg, (p["nwri"], p["nhand"], 0.9, 0.4), 4.0, -0.5, 0.8),
    ]


def dissolve(dens, g, nb, points, radius):
    """The hands and feet come apart: near them the grain eats the smoke."""
    eat = np.zeros((space.height, space.width))
    for x, y in points:
        eat = np.maximum(
            eat,
            np.exp(
                -(
                    ((space.geometry.xx - x) ** 2 + (space.geometry.yy - y) ** 2)
                    / radius**2
                )
            ),
        )
    return dens * (1 - eat * np.clip(1.1 - g * (0.8 + 0.6 * nb), 0, 1))


def mote_spots(seed, n, y0, y1, back, reach):
    rng = np.random.default_rng(seed)
    out = []
    for _ in range(n):
        y = y0 + rng.random() * (y1 - y0)
        x = back(y) + rng.random() * 6 - 2
        out.append(
            (
                x,
                y,
                reach[0] + rng.random() * (reach[1] - reach[0]),
                int(rng.integers(1, 3)),
                rng.random(),
                rng.random(),
            )
        )
    return out


BARE_MOTES = mote_spots(
    5,
    240,
    62,
    127,
    lambda y: 64 - 5 * (1 - abs(y - 92) / 40) + (4 if y < 80 else 0),
    (18, 70),
)
