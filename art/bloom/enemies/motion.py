"""Poses shared by Bloom’s root-limbed actors."""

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
    reach: float = 0.0
    recoil: float = 0.0
    fall: float = 0.0

    def foot(self, offset, travel, lift, *, tuck_x=0):
        cycle = tau * (self.phase + offset)
        return (
            round(self.stride * travel * cos(cycle) + self.tuck * tuck_x),
            round(-self.stride * lift * max(0, sin(cycle)) - self.tuck * lift),
        )


def move_limb(points, offset, joint, tip):
    """Keep the joint attached to the body while moving the end of the limb."""
    dx, dy = offset
    moved = []
    for x, y in points:
        blend = min(1.0, max(0.0, (y - joint) / (tip - joint)))
        moved.append((x + blend * dx, y + blend * dy))
    return moved


def sample(clip, phase, *, strike=None):
    if clip == "idle":
        return Pose(phase=phase)
    if clip == "walk":
        return Pose(phase=phase, stride=1.0)
    if clip == "climb":
        return Pose(
            phase=phase,
            stride=0.8,
            reach=sin(phase * pi),
            tuck=0.45 * sin(phase * pi),
        )
    if clip == "jump":
        return Pose(thrust=0.65 * (1 - smooth(phase)), tuck=0.4 + 0.6 * phase)
    if clip == "fall":
        return Pose(phase=phase, tuck=0.35 + 0.15 * wave(phase))
    if clip == "hurt":
        return Pose(recoil=1 - smooth(phase))
    if clip == "dead":
        fall = smooth(phase)
        return Pose(fall=fall, recoil=0.35 * (1 - fall), coil=0.35 * fall)
    if clip == "tuck":
        # The roots drawn in under the plates, the shell set low to charge.
        settle = smooth(min(1.0, phase / strike) if strike else phase)
        return Pose(coil=0.75 * settle, tuck=settle, recoil=0.3 * sin(pi * settle))
    if clip == "roll":
        # Charging shell first, roots tucked and scrabbling under it.
        return Pose(phase=phase, coil=0.75, tuck=1.0, stride=0.35)
    if clip == "uncurl":
        opened = smooth(phase)
        return Pose(
            coil=0.75 * (1 - opened), tuck=1 - opened, thrust=0.25 * sin(pi * opened)
        )
    if strike is None:
        raise ValueError(f"No strike timing for {clip}")
    if phase < strike:
        anticipation = phase / strike
        return Pose(
            coil=smooth(anticipation / 0.7),
            thrust=0.22 * smooth((anticipation - 0.83) / 0.17),
        )
    release = 1 - smooth((phase - strike) / (1 - strike))
    return Pose(thrust=release, recoil=0.35 * release * (1 - release) * 4)
