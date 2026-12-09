"""Shapes both of the Marsh's swordsmen are built from.

A blade is a flat slab thrown from the fist along an angle, and a blow is
three beats, not two: the arm winds back over most of the telegraph, drives
from there to contact, and lets down afterwards. The middle beat is the one
worth naming — the contact pose has to ARRIVE on the frame the game lands
its hit on (`strike_frame` in `enemies/enemy_types.yaml`), because the
frames before it are what gets spread over the attack's `windup_s`. Wind all
the way to the strike instead and the blow connects while the blade is still
going up.
"""

from __future__ import annotations

import math

from art.motion import smooth


def slab(base, angle, length, half):
    """The four corners of a blade `length` long and `2 * half` thick, thrown
    from `base` along `angle`. Zero points right; up is negative."""
    ca, sa = math.cos(angle), math.sin(angle)
    nx, ny = -sa, ca
    tip = (base[0] + ca * length, base[1] + sa * length)
    return [
        (base[0] + nx * half, base[1] + ny * half),
        (tip[0] + nx * half, tip[1] + ny * half),
        (tip[0] - nx * half, tip[1] - ny * half),
        (base[0] - nx * half, base[1] - ny * half),
    ]


def swing(t, strike, back, through, settle, wind_fraction=0.65):
    """A blow's three beats, by phase: wound back to `back`, driven to
    `through` so that it arrives exactly on `strike`, then let down to
    `settle`."""
    wind = strike * wind_fraction
    if t <= wind:
        return back * smooth(t / max(wind, 1e-6))
    if t <= strike:
        return back + (through - back) * smooth((t - wind) / max(strike - wind, 1e-6))
    return through + (settle - through) * smooth((t - strike) / max(1 - strike, 1e-6))


def thrown(t, strike, pull, push, wind_fraction=0.65):
    """How far the fist is from where it rests, by phase: drawn in to `pull`
    over the wind-up, thrown out to `push` on the strike, recovered after."""
    wind = strike * wind_fraction
    if t <= wind:
        return pull * smooth(t / max(wind, 1e-6))
    if t <= strike:
        return pull + (push - pull) * smooth((t - wind) / max(strike - wind, 1e-6))
    return push * (1 - smooth((t - strike) / max(1 - strike, 1e-6)))
