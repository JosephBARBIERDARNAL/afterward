"""Poses shared by the Mirror’s glass actors."""

from dataclasses import dataclass
from math import cos, pi, sin, tau

from art.motion import smooth, wave


@dataclass(frozen=True)
class Pose:
    phase: float = 0.0
    stride: float = 0.0
    coil: float = 0.0
    thrust: float = 0.0
    tuck: float = 0.0
    recoil: float = 0.0
    fall: float = 0.0
    # Raised before it (the Framewarden’s guard), sunk into the floor (a
    # blink), and how bright what it carries glows.
    guard: float = 0.0
    sink: float = 0.0
    glow: float = 0.0

    def foot(self, offset, travel, lift):
        cycle = tau * (self.phase + offset)
        return (
            self.stride * travel * cos(cycle),
            self.stride * lift * max(0.0, sin(cycle)) + self.tuck * lift,
        )

    def breath(self, amount=1.0):
        return amount * sin(tau * self.phase)


def sample(clip, phase, *, strike=None):
    if clip == "idle":
        return Pose(phase=phase, glow=0.5 + 0.5 * sin(tau * phase))
    if clip == "walk":
        return Pose(phase=phase, stride=1.0, glow=0.4)
    if clip == "jump":
        return Pose(thrust=0.6 * (1 - smooth(phase)), tuck=0.5 + 0.5 * phase)
    if clip == "fall":
        return Pose(phase=phase, tuck=0.4 + 0.15 * wave(phase))
    if clip == "hurt":
        return Pose(recoil=1 - smooth(phase))
    if clip == "dead":
        fall = smooth(phase)
        return Pose(fall=fall, recoil=0.4 * (1 - fall))
    if clip == "guard":
        return Pose(guard=smooth(phase), coil=0.2 * smooth(phase))
    if strike is None:
        raise ValueError(f"No strike timing for {clip}")
    if clip == "blink":
        # It sinks into its reflection until the strike, then rises again
        # where it comes back.
        if phase < strike:
            return Pose(sink=smooth(phase / strike), glow=1.0)
        return Pose(sink=1 - smooth((phase - strike) / (1 - strike)), glow=1.0)
    if clip == "counter":
        if phase < strike:
            return Pose(guard=1.0, coil=smooth(phase / strike))
        release = 1 - smooth((phase - strike) / (1 - strike))
        return Pose(guard=release, thrust=release)
    if phase < strike:
        anticipation = phase / strike
        return Pose(
            coil=smooth(anticipation / 0.75),
            thrust=0.2 * smooth((anticipation - 0.85) / 0.15),
            glow=smooth(anticipation),
        )
    release = 1 - smooth((phase - strike) / (1 - strike))
    return Pose(
        thrust=release,
        recoil=0.3 * release * (1 - release) * 4,
        glow=release,
    )


def swing(phase, period=1.0, offset=0.0):
    return cos(tau * (phase / period + offset))


def lean(amount):
    return sin(amount * pi / 2)
