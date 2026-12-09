"""The chapter 1 robots' cell and palette.

Everything is drawn at the hero's own 68 px to the H, the feet on the bottom
row, facing right (as every enemy sheet is). The authoring grid uses
the robots' cell.

The robots are built from the same steel as the Foreman and the rooms they
stand in, so their materials are the Foreman's (`art/foreman/
palette.py`), loaded from there rather than copied. What is theirs is the
lights and the charge they run on. A robot at rest shows the chapter's
green; a robot winding up shows red. They are electric: a thin arc now and
then crawls over a working part, their blows and shots are discharges, and
dying, they short out. That charge is electric blue round a yellow-hot core, and
the red lens stays the one thing a player has to watch.
"""

from __future__ import annotations

import math

from art.foreman import palette as _foreman
from art.motion import smooth
from tinyworld import Material

from .space import space

CELL = 160
PX_PER_H = 68.0


def use_cell(side: int):
    """Draw on a `side` x `side` cell, the feet on its bottom row."""
    space.resize(side, side)


use_cell(CELL)

RIM = _foreman.RIM
OUTLINE = _foreman.OUTLINE
STEEL = _foreman.STEEL
STEEL_DEEP = _foreman.STEEL_DEEP
PLATE = _foreman.PLATE
PISTON = _foreman.PISTON
BRASS = _foreman.BRASS
GREEN = _foreman.GREEN
HAZARD = _foreman.HAZARD
VOID = _foreman.VOID
GRILLE = _foreman.GRILLE
SMOKE = _foreman.SMOKE

# The lights: green at rest, red while it winds up.
EYE = Material(["#88d660"], emissive=True)
EYE_DIM = Material(["#2d814f"], emissive=True)
EYE_HOT = Material(["#ff3a2a"], emissive=True)
EYE_WHITE = Material(["#ffd8cc"], emissive=True)
# The charge: the coils' glow, and the arcs it throws, a pale core in a
# darker halo, white at their hottest.
COIL_DIM = Material(["#1d2f5c"], emissive=True)
COIL = Material(["#4f8cf0", "#ffef9a"], emissive=True)
SPARK = Material(["#fff4b0"], emissive=True)
ARC = Material(["#fff0a0"], emissive=True)
ARC_HALO = Material(["#3f7dff"], emissive=True)
ARC_FAINT = Material(["#1f3a8a"], emissive=True)
FLASH = Material(["#9fd0ff", "#fff8d0"], emissive=True)
# The cold torch flame the concepts (a_ to f_) were drawn with.
FLAME = Material(["#2f7a55", "#8fdcaa", "#d8ffe6"], emissive=True)
FLAME_CORE = Material(["#e8fff0"], emissive=True)


def eye(hot: float):
    """The lens at a wind-up's `hot` (0 at rest, 1 on the frame it fires)."""
    if hot > 0.92:
        return EYE_WHITE
    if hot > 0.3:
        return EYE_HOT
    return EYE


def charge(t: float, start=0.5, peak=0.86, fade=0.06) -> float:
    """A wind-up through the loop: 0 until `start`, rising eased to 1 at
    `peak`, then dropping back over `fade`. Every concept idles with one, so
    the still and the GIF both show what it looks like before it strikes."""
    if t < start:
        return 0.0
    if t < peak:
        return smooth((t - start) / (peak - start))
    return max(0.0, 1.0 - (t - peak) / fade)


def recoil(t: float, at=0.86, kick=3.0) -> int:
    """How far a shot throws a gun back, in px: the full `kick` on the shot,
    then eased home with one pixel of overshoot before it settles."""
    u = t - at
    if u < 0:
        return 0
    if u < 0.03:
        return -round(kick)
    s = min(1.0, (u - 0.03) / 0.1)
    return round(-kick * (1 - smooth(s)) + 1.2 * math.sin(math.pi * s) * (s > 0.4))


def aim(t: float, start=0.5, peak=0.86, back=0.99) -> float:
    """The pose a wind-up takes: eased in with the charge, held through the
    shot and its recoil, then eased back out, so the body never snaps home
    on the frame the lights go out."""
    if t < start:
        return 0.0
    if t < peak:
        return smooth((t - start) / (peak - start))
    if t < peak + 0.04:
        return 1.0
    return 1.0 - smooth((t - peak - 0.04) / (back - peak - 0.04))
