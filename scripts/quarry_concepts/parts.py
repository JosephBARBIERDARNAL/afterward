"""What the Quarry's golems are built from: dressed stone limbs, and the
crystal that grows out of them.

A shard is cut, not drawn: the rig lights an emissive shape by how much each
pixel faces the viewer, so a flat polygon of crystal comes out one flat
colour. A shard is therefore two facets thrown from one ridge — one turned
to the viewer, one turned away — and the pack's four blues fall out of that
by themselves. Nothing here is lined or outlined: a 3 px spike given a black
ring is more ring than spike.
"""

from __future__ import annotations

import math

from palette import CRYSTAL, STONE
from rig import capsule, ellipse, poly


def _dir(angle):
    return math.cos(angle), math.sin(angle)


def shard(f, base, angle, length, half, mat=None, group="crystal", seat=True):
    """A crystal spike `length` long and `2 * half` across at its shoulder,
    thrown from `base` along `angle` (zero points right, up is negative).

    Drawn as two facets off the ridge that runs base to tip: the near one
    takes the top of the ramp, the far one a couple of steps down.
    """
    mat = CRYSTAL if mat is None else mat
    cx, cy = _dir(angle)
    nx, ny = -cy, cx
    bx, by = base
    tip = (bx + cx * length, by + cy * length)
    # the shoulder: the widest point, a third of the way up
    sx, sy = bx + cx * length * 0.34, by + cy * length * 0.34
    root = half * 0.55
    near = [
        (bx + nx * root, by + ny * root),
        (sx + nx * half, sy + ny * half),
        tip,
        (bx, by),
    ]
    far = [
        (bx, by),
        tip,
        (sx - nx * half, sy - ny * half),
        (bx - nx * root, by - ny * root),
    ]
    f.draw(poly(near, normal=(-0.25, -0.3, 0.92)), mat, group=group, lines=False, outline=False)
    f.draw(poly(far, normal=(0.78, 0.26, 0.4)), mat, group=group, lines=False, outline=False)
    if seat:
        # the root, sunk into the stone: the deepest step of the ramp, so a
        # shard never looks stuck on
        f.draw(
            poly(
                [
                    (bx + nx * root - cx * 2, by + ny * root - cy * 2),
                    (bx + nx * root + cx * 2, by + ny * root + cy * 2),
                    (bx - nx * root + cx * 2, by - ny * root + cy * 2),
                    (bx - nx * root - cx * 2, by - ny * root - cy * 2),
                ],
                normal=(0.9, 0.3, 0.12),
            ),
            mat,
            group=group,
            lines=False,
            outline=False,
        )
    return tip


def cluster(f, at, spec, mat=None, group="crystal", spread=0.0):
    """Several shards out of one place in the stone. `spec` is a list of
    (angle, length, half); `spread` fans them apart a little, which is how a
    seam breathes without any shard moving on its own."""
    tips = []
    n = max(1, len(spec) - 1)
    for i, (angle, length, half) in enumerate(spec):
        fan = spread * ((i / n) - 0.5) * 2
        tips.append(shard(f, at, angle + fan, length, half, mat=mat, group=group))
    return tips


def limb(f, a, b, c, radii, mat=None, group="limb", knuckle=0.0):
    """A stone limb: a to b to c, tapering, with the joint at b swollen the
    way a worn boulder joint is. Golems have no sinew to hide a joint, so
    the joint is a ball and it shows."""
    mat = STONE if mat is None else mat
    r0, r1, r2 = radii
    f.draw(capsule(a, b, r0, r1), mat, group=group)
    f.draw(ellipse(b, r1 + 0.6, r1 + 0.4), mat, group=group)
    f.draw(capsule(b, c, r1, r2), mat, group=group)
    if knuckle:
        f.draw(ellipse(c, r2 + knuckle, r2 + knuckle * 0.8), mat, group=group)
