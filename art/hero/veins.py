"""The dust the hero holds, seen on the body: veins of light that spread from
the heart as it fills.

Every clip that shows the body whole has a sheet of them laid over its own,
frame for frame (`src/assets/player/veins/<clip>.png`), with a row for each
stage of `STAGES`: the heart and the spine, on to the shoulders and the
hips, to the forearms, the knees and the throat, and at last to the hands,
the feet and the crown. They are drawn in greys, brightest where a pulse
runs out from the heart, for the game to lay its own violet over.
"""

from __future__ import annotations

import math

import numpy as np

from .l_rig import joints, slouched
from .q_rig import Pose, axe_shape, sword_shape
from .space import space
from .w3_lean import _segment

STAGES = 4
# The dimmest and the brightest a vein gets.
DIM, BRIGHT = 150.0, 255.0


def paths(p):
    """Every vein as [(points, stage of each stretch, how far from the heart
    it starts, whether it is on a far limb)]."""
    heart = p["chest"]
    return [
        ([heart, p["waist"], p["pelvis"]], [1, 2], 0.0, False),
        ([heart, p["neck"], p["skull"]], [1, 3], 0.0, False),
        ([heart, p["nsho"], p["nelb"], p["nwri"], p["nhand"]], [1, 2, 3, 4], 0, False),
        ([heart, p["fsho"], p["felb"], p["fwri"], p["fhand"]], [1, 2, 3, 4], 0, True),
        ([p["pelvis"], p["nhip"], p["nknee"], p["nankle"]], [2, 3, 4], 18.0, False),
        ([p["pelvis"], p["fhip"], p["fknee"], p["fankle"]], [2, 3, 4], 18.0, True),
    ]


def trace(points, stages, start, seed):
    """The pixels of a vein [(x, y, stage, how far from the heart)]: it
    wanders off its bone, and throws a short branch now and then."""
    out = []
    far = start
    for (a, b), stage in zip(zip(points, points[1:]), stages):
        length = math.hypot(b[0] - a[0], b[1] - a[1])
        n = max(1, int(length))
        nx, ny = -(b[1] - a[1]) / max(length, 1e-6), (b[0] - a[0]) / max(length, 1e-6)
        for k in range(n):
            u = k / n
            off = 0.9 * math.sin((far + k) * 0.75 + seed * 1.9)
            x, y = a[0] + (b[0] - a[0]) * u, a[1] + (b[1] - a[1]) * u
            out.append((x + nx * off, y + ny * off, stage, far + k))
            if (int(far) + k + seed * 3) % 6 == 0:
                side = 1 if (int(far) + k) % 12 < 6 else -1
                for j in (1, 2):
                    out.append(
                        (
                            x + nx * (off + side * j) + (b[0] - a[0]) / n * j,
                            y + ny * (off + side * j) + (b[1] - a[1]) / n * j,
                            stage,
                            far + k + j,
                        )
                    )
        far += length
    return out


def frame(pose: Pose, t: float, fx, body):
    """The stages of one frame, one under the other: (4 cells tall) RGBA.
    `body` is the frame they are laid over, its light not in it."""
    p = joints(slouched(pose))
    # what stands before a far limb: the trunk and the near limbs
    near = np.minimum.reduce(
        [
            _segment(p["chest"], p["waist"], 4.4, 2.6)[0],
            _segment(p["waist"], p["pelvis"], 2.6, 3.5)[0],
            _segment(p["nhip"], p["nknee"], 3.1, 2.3)[0],
            _segment(p["nknee"], p["nankle"], 2.3, 1.0)[0],
            _segment(p["nsho"], p["nelb"], 2.0, 1.6)[0],
            _segment(p["nelb"], p["nwri"], 1.6, 0.8)[0],
        ]
    )
    # and before the whole body: the weapon in hand
    covered = np.zeros((space.height, space.width), dtype=bool)
    for grip, angle, _, size, _ in fx.axes:
        covered |= axe_shape(grip, angle, size)[0]
    for hilt, angle, _, length, _, turn in fx.swords:
        covered |= sword_shape(hilt, angle, length, turn)[0]
    out = np.zeros((STAGES, space.height, space.width, 4), dtype=np.uint8)
    for seed, (points, stages, start, behind) in enumerate(paths(p)):
        for x, y, stage, far in trace(points, stages, start, seed):
            xi, yi = int(x), int(y)
            if not (0 <= xi < space.width and 0 <= yi < space.height):
                continue
            if not body[yi, xi] or covered[yi, xi] or (behind and near[yi, xi] < 0):
                continue
            pulse = 0.5 + 0.5 * math.cos(math.tau * (far / 28 - t * 2))
            grey = int(DIM + (BRIGHT - DIM) * pulse**2)
            for row in range(stage - 1, STAGES):
                if grey > out[row, yi, xi, 0]:
                    out[row, yi, xi] = (grey, grey, grey, 255)
    return out.reshape(STAGES * space.height, space.width, 4)
