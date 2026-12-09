"""Deterministic looping motion and color interpolation."""

import math

import numpy as np

TAU = math.tau


def mix(a, b, k):
    return (
        np.asarray(a, dtype=np.float64) * (1 - k) + np.asarray(b, dtype=np.float64) * k
    )


def wave(t, cycles=1, phase=0.0):
    """A sine that turns `cycles` whole times per loop."""
    return math.sin(TAU * (t * cycles + phase))


def ease_wave(t, cycles=1, phase=0.0):
    """A sine with its turns softened at the ends, for breathing."""
    s = wave(t, cycles, phase)
    return math.copysign(abs(s) ** 0.8, s)


def pulse(t, at, width):
    """1 at phase `at`, falling to 0 `width` away (wrapping round the loop)."""
    d = abs((t - at + 0.5) % 1.0 - 0.5)
    return max(0.0, 1.0 - d / width) if width > 0 else 0.0


def smooth(x):
    x = min(1.0, max(0.0, x))
    return x * x * (3 - 2 * x)
