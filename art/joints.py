"""Limbs of rigid segments, for bodies of stone, metal or glass.

A rig poses a limb by where its joints go. Moved one by one, those points pull
the segments between them longer and shorter from frame to frame, which reads
as rubber. These keep every segment the length it has at rest: the root stays,
the end goes where it was put or as near as the limb reaches, and the joint
between them is worked out, bent to the side the posed joint lies on.
"""

from __future__ import annotations

import math


def knee(hip, ankle, thigh, shin, forward=True):
    """Where the knee goes for a hip and an ankle with segments of fixed
    length, bent toward the facing (`forward`) or away from it. A crouch then
    folds the leg instead of stretching it."""
    dx, dy = ankle[0] - hip[0], ankle[1] - hip[1]
    d = max(1e-6, min(math.hypot(dx, dy), thigh + shin - 1e-3))
    a = (thigh * thigh - shin * shin + d * d) / (2 * d)
    h = math.sqrt(max(0.0, thigh * thigh - a * a))
    mx, my = hip[0] + dx * a / d, hip[1] + dy * a / d
    side = 1 if forward else -1
    # the perpendicular that points forward (+x) for a leg hanging down
    px, py = dy / d * side, -dx / d * side
    return (mx + px * h, my + py * h)


def rigid(root, toward, length):
    """The far end of a segment `length` long from `root`, pointed at
    `toward`."""
    dx, dy = toward[0] - root[0], toward[1] - root[1]
    d = math.hypot(dx, dy)
    if d < 1e-6:
        return (root[0], root[1] + length)
    return (root[0] + dx * length / d, root[1] + dy * length / d)


def limb(root, joint, end, upper, lower):
    """`root`, `joint`, `end` as posed, made a limb of an `upper` and a
    `lower` segment of fixed length: returns the joint and the end. The end
    stays where it was put unless the limb cannot reach it, or cannot fold
    that close, when it lies along the same way at the distance the limb can
    span; the joint bends to the side of the line root-to-end that the posed
    joint lies on."""
    span = min(
        max(math.dist(root, end), abs(upper - lower) + 1e-3), upper + lower - 1e-3
    )
    end = rigid(root, end, span)
    dx, dy = end[0] - root[0], end[1] - root[1]
    cross = dx * (joint[1] - root[1]) - dy * (joint[0] - root[0])
    # `knee`'s forward side is the one where this cross product is negative.
    return knee(root, end, upper, lower, forward=cross < 0), end
