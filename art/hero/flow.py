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
from .w2_mantle import GRAIN
from .w_driftash import BANDS, SHRED, _sample

TAU = math.tau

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


def smear(body, length, decay, phi, still, spread=None, grow=1.0):
    """The body dragged downwind (each pixel takes the densest body a few
    pixels upwind, fading with the distance) or, still, spreading out from
    it every way, `spread` as far. Blown, only `grow` of the trail has
    reached out yet."""

    def blown():
        wx, wy = heading(phi)
        m = max(abs(wx), abs(wy))
        sx, sy = wx / m, wy / m  # one whole pixel a step on the longer axis
        out = np.zeros_like(body)
        h, w = body.shape
        for s in range(1, round(length * grow) + 1):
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


def outward(sdf, x, y):
    """The angle (thread convention: x + cos, y - sin) out of the body at
    (x, y), along the distance field's slope."""
    xi = min(126, max(1, int(x)))
    yi = min(126, max(1, int(y)))
    gx = sdf[yi, xi + 1] - sdf[yi, xi - 1]
    gy = sdf[yi + 1, xi] - sdf[yi - 1, xi]
    return math.atan2(-gy, gx)


def thread_angle(ang0, wr, phi_lift, still, sdf, x, y):
    """A thread's angle: its own off the wind, or out of the body, gently
    lifted, when still."""
    blown = ang0 + wr - phi_lift
    if still <= 0:
        return blown
    out = outward(sdf, x, y) + (ang0 - math.pi) * 0.6
    d = (out - blown + math.pi) % TAU - math.pi
    return blown + d * still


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
