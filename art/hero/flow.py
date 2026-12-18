"""Which way the hero's dust goes.

Blown (`still` 0), it all streams one way: `phi` radians above straight
behind (0 behind, + up, - down), the air the hero's own motion makes. Still
(`still` 1), it leaves the body every way at once, out from `centre`.
Between, the two are mixed, so a clip can settle from one into the other.
"""

from __future__ import annotations

import math

import numpy as np

from .space import space

TAU = math.tau


# -- noise that loops -------------------------------------------------------------


def _lattice(seed, gx, gy):
    return np.random.default_rng(seed).random((gy, gx))


def _sample(lat, u, v):
    """Smooth value noise on a wrapping lattice, at lattice coordinates."""
    gy, gx = lat.shape
    x0 = np.floor(u).astype(int)
    y0 = np.floor(v).astype(int)
    fx = u - x0
    fy = v - y0
    fx = fx * fx * (3 - 2 * fx)
    fy = fy * fy * (3 - 2 * fy)
    x0 %= gx
    y0 %= gy
    x1 = (x0 + 1) % gx
    y1 = (y0 + 1) % gy
    a = lat[y0, x0] * (1 - fx) + lat[y0, x1] * fx
    b = lat[y1, x0] * (1 - fx) + lat[y1, x1] * fx
    return a * (1 - fy) + b * fy


# Broad bands (8 cells of 7 px across, rows of 3 px) and a fine shred (12 of
# 3 px, rows of 2): each blown one whole period a loop, so the loop closes.
BANDS = _lattice(7, 8, 20)
SHRED = _lattice(11, 12, 30)
# Fine grain, 32 cells of 4 px across (rows of 3 px): blown one whole period
# (128 px) a loop.
GRAIN = _lattice(23, 32, 48)

# Still dust: how far the haze spreads (a share of the blown trail's length),
# how dense it is, how far the motes travel (a share of their blown drift),
# and one mote in how many is drawn. Kept close: the more dust the hero
# holds, the more the game's own flecks spread round them (`combat/dust.rs`).
SPREAD = 0.35
HALO = 0.85
MOTE_REACH = 0.3
MOTE_EVERY = 3


def heading(phi):
    """The unit vector the dust is blown along (y down, behind is -x)."""
    return -math.cos(phi), -math.sin(phi)


def _polar(centre):
    dx = space.geometry.xx - centre[0]
    dy = space.geometry.yy - centre[1]
    return np.hypot(dx, dy), np.arctan2(dy, dx) / TAU  # turns, -0.5..0.5


def _blown(phi):
    """(along, across) in px: along grows upwind, so a pattern sampled at
    `along + speed * t` drifts downwind."""
    wx, wy = heading(phi)
    xx, yy = space.geometry.xx, space.geometry.yy
    return -(xx * wx + yy * wy), xx * wy - yy * wx


def _mix(a, b, s):
    if s <= 0:
        return a
    if s >= 1:
        return b
    return a + (b - a) * s


def noise(t, phi, still, centre):
    """The streak noise (broad bands, fine shred) carried on the flow: each
    pattern moves one whole lattice period a loop, so the loop closes."""

    def blown():
        along, across = _blown(phi)
        a = _sample(BANDS, (along + 72 * t) / 9.0, across / 2.5)
        b = _sample(SHRED, (along + 72 * t) / 3.0, across / 2.0 + 0.5)
        return a, b

    def out():
        r, turn = _polar(centre)
        a = _sample(BANDS, (-r + 72 * t) / 9.0, turn * 60)
        b = _sample(SHRED, (-r + 72 * t) / 3.0, turn * 90 + 0.5)
        return a, b

    if still <= 0:
        return blown()
    if still >= 1:
        return out()
    (a0, b0), (a1, b1) = blown(), out()
    return _mix(a0, a1, still), _mix(b0, b1, still)


def grain(t, phi, still, centre):
    """The body's fine grain, drifting with the flow."""

    def blown():
        along, across = _blown(phi)
        return _sample(GRAIN, (along + 128 * t) / 4.0, across / 3.0)

    def out():
        r, turn = _polar(centre)
        return _sample(GRAIN, (-r + 128 * t) / 4.0, turn * 48)

    if still <= 0:
        return blown()
    if still >= 1:
        return out()
    return _mix(blown(), out(), still)


def smear(body, length, decay, phi, still, spread=None):
    """The body dragged downwind (each pixel takes the densest body a few
    pixels upwind, fading with the distance) or, still, spreading out from
    it every way, `spread` as far."""

    def blown():
        wx, wy = heading(phi)
        m = max(abs(wx), abs(wy))
        sx, sy = wx / m, wy / m  # one whole pixel a step on the longer axis
        out = np.zeros_like(body)
        h, w = body.shape
        for s in range(1, length + 1):
            dx, dy = round(sx * s), round(sy * s)
            sh = np.zeros_like(body)
            # sh[y, x] = body[y - dy, x - dx]
            sh[max(0, dy) : h + min(0, dy), max(0, dx) : w + min(0, dx)] = body[
                max(0, -dy) : h + min(0, -dy), max(0, -dx) : w + min(0, -dx)
            ]
            out = np.maximum(out, sh * math.exp(-s / decay))
        return out

    spread = SPREAD if spread is None else spread

    def out():
        # a dilation fading a step at a time, square and cross in turn so it
        # grows round
        g = body.copy()
        fade = math.exp(-1 / (decay * spread))
        for s in range(int(length * spread)):
            p = np.pad(g, 1)
            nb = [p[1:-1, :-2], p[1:-1, 2:], p[:-2, 1:-1], p[2:, 1:-1]]
            if s % 2:
                nb += [p[:-2, :-2], p[:-2, 2:], p[2:, :-2], p[2:, 2:]]
            g = np.maximum(g, np.maximum.reduce(nb) * fade)
        return g

    if still <= 0:
        return blown()
    if still >= 1:
        return out()
    return _mix(blown(), out(), still)


def trailing(centre, span, phi, still):
    """0..1, how far downwind of `centre` each pixel lies (the side the
    dust thins on); still, every side alike."""
    wx, wy = heading(phi)
    xx, yy = space.geometry.xx, space.geometry.yy
    blown = np.clip(((xx - centre[0]) * wx + (yy - centre[1]) * wy) / span, 0, 1)
    return _mix(blown, np.full_like(blown, 0.35), still)


def surface(sdf, centre, turn):
    """Where a ray out of `centre` at `turn` (0..1) leaves the body."""
    cx, cy = centre
    a = turn * TAU
    dx, dy = math.cos(a), math.sin(a)
    x, y = cx, cy
    for _ in range(80):
        xi, yi = int(x), int(y)
        if not (0 <= xi < 128 and 0 <= yi < 128) or sdf[yi, xi] > -0.5:
            break
        x, y = x + dx, y + dy
    return x, y, dx, dy
