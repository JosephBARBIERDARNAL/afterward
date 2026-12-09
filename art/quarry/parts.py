"""What the Quarry's golems are built from: broken stone, and the crystal
that grows out of it.

Nothing here is drawn with a compass. An ellipse lit as a sphere is a
balloon: it has one smooth highlight sliding round one smooth edge, and at
any size it reads as rubber. Stone has a chipped outline and it has PLANES,
each catching the light at its own angle, and the two together are the whole
difference. So a mass is a `rock` — an ellipse whose radius wanders on a
fixed seed — and it is then `facet`ed, cut by two or three wedges clipped to
it that are lit as flat faces. The seeds are per part and never per frame,
so a shoulder keeps its own breaks as the body moves instead of boiling.

A shard is cut the same way: the rig lights an emissive shape by how much
each pixel faces the viewer, so a flat polygon of crystal comes out one flat
colour. A shard is therefore two facets thrown from one ridge — one turned
to the viewer, one turned away — and the pack's four blues fall out of that
by themselves. Nothing crystal is lined or outlined: a 3 px spike given a
black ring is more ring than spike.
"""

from __future__ import annotations

import math
import random

import numpy as np

from .palette import STONE, vein
from .space import space

# Where the rig's light comes from, as an angle in the plane: every facet
# leans within a cone of it.
_LIGHT_XY = math.atan2(space.light[1], space.light[0])


def _dir(angle):
    return math.cos(angle), math.sin(angle)


def shard(f, base, angle, length, half, mat=None, group="crystal", seat=True):
    """A crystal spike `length` long and `2 * half` across at its shoulder,
    thrown from `base` along `angle` (zero points right, up is negative).

    Drawn as two facets off the ridge that runs base to tip: the near one
    takes the top of the ramp, the far one a couple of steps down.
    """
    mat = vein() if mat is None else mat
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
    f.polygon(
        near, mat, normal=(-0.25, -0.3, 0.92), group=group, lines=False, outline=False
    )
    f.polygon(
        far, mat, normal=(0.78, 0.26, 0.4), group=group, lines=False, outline=False
    )
    if seat:
        # the root, sunk into the stone: the deepest step of the ramp, so a
        # shard never looks stuck on
        f.polygon(
            [
                (bx + nx * root - cx * 2, by + ny * root - cy * 2),
                (bx + nx * root + cx * 2, by + ny * root + cy * 2),
                (bx - nx * root + cx * 2, by - ny * root + cy * 2),
                (bx - nx * root - cx * 2, by - ny * root - cy * 2),
            ],
            mat,
            normal=(0.9, 0.3, 0.12),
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
    f.capsule(a, b, r0, mat, end_radius=r1, group=group)
    f.ellipse(b, (r1 + 0.6, r1 + 0.4), mat, group=group)
    f.capsule(b, c, r1, mat, end_radius=r2, group=group)
    if knuckle:
        f.ellipse(c, (r2 + knuckle, r2 + knuckle * 0.8), mat, group=group)


def rock(c, rx, ry, rot=0.0, seed=0, rough=0.18, sides=13, bulge=0.8):
    """A lump of quarry stone: an ellipse whose radius wanders, so the edge
    is chipped rather than struck with a compass. `seed` fixes the wander,
    so a mass keeps its own breaks while the body moves under it."""
    rng = random.Random(seed)
    cs, sn = math.cos(rot), math.sin(rot)
    pts = []
    for i in range(sides):
        a = math.tau * i / sides
        k = 1.0 - rough * rng.random()
        x, y = rx * k * math.cos(a), ry * k * math.sin(a)
        pts.append((c[0] + x * cs - y * sn, c[1] + x * sn + y * cs))
    return space.geometry.poly(pts, bulge=bulge)


def facet(f, shape, mat, seed, group, n=3, lift=0.0):
    """Cut a mass into planes: `n` bands thrown across it, each lit as its
    own flat face and clipped to the mass. This is what stops a boulder
    reading as a balloon — one smooth highlight becomes faces that meet at
    an edge.

    Kept in the mass's own `group` so none of them is lined against it.
    """
    ys, xs = np.nonzero(shape.mask)
    if not len(xs):
        return
    cx, cy = (xs.min() + xs.max()) / 2.0, (ys.min() + ys.max()) / 2.0
    reach = float(max(xs.max() - xs.min(), ys.max() - ys.min())) + 2.0
    rng = random.Random(seed)
    for _ in range(n):
        a = rng.uniform(0, math.tau)
        dx, dy = math.cos(a), math.sin(a)
        px, py = -dy, dx
        off = rng.uniform(-0.45, 0.45) * reach
        half = rng.uniform(0.16, 0.34) * reach
        bx, by = cx + dx * off, cy + dy * off
        quad = [
            (bx + px * reach - dx * half, by + py * reach - dy * half),
            (bx - px * reach - dx * half, by - py * reach - dy * half),
            (bx - px * reach + dx * half, by - py * reach + dy * half),
            (bx + px * reach + dx * half, by + py * reach + dy * half),
        ]
        # Which way the face leans. It is taken off the light's own
        # direction and turned up to 80 degrees either side, never further:
        # a plane that turns its back on the light falls to the bottom of
        # this ramp, which on stone this black is a hole punched in the
        # body, not a shadow. Inside that cone a mass steps two or three
        # bands and reads as cut rock.
        nz = rng.uniform(0.76, 0.94)
        tilt = math.sqrt(max(0.0, 1.0 - nz * nz))
        lean = _LIGHT_XY + rng.uniform(-1.4, 1.4)
        fx, fy = math.cos(lean) * tilt, math.sin(lean) * tilt
        f.polygon(
            quad,
            mat,
            normal=(fx, fy, nz),
            group=group,
            clip=shape.mask,
            light_bias=lift,
        )


def mass(
    f, c, rx, ry, mat=None, rot=0.0, seed=0, group="mass", cuts=3, rough=0.18, lift=0.0
):
    """A faceted lump of stone, in one call: the shape, then the planes."""
    shape = rock(c, rx, ry, rot=rot, seed=seed, rough=rough)
    f.draw(shape, STONE if mat is None else mat, group=group)
    facet(
        f, shape, STONE if mat is None else mat, seed * 7 + 1, group, n=cuts, lift=lift
    )
    return shape


def bone(f, a, b, ra, rb, mat=None, seed=0, group="limb", cuts=2):
    """A length of limb. A tapered capsule for the mass, then a wedge of
    chipped stone laid along it and faceted: an arm drawn as one capsule is
    a sausage, and that is the first thing the eye calls out."""
    mat = STONE if mat is None else mat
    f.capsule(a, b, ra, mat, end_radius=rb, group=group)
    ang = math.atan2(b[1] - a[1], b[0] - a[0])
    px, py = -math.sin(ang), math.cos(ang)
    rng = random.Random(seed)
    mx, my = (a[0] + b[0]) / 2, (a[1] + b[1]) / 2
    chip = space.geometry.poly(
        [
            (
                a[0] + px * ra * rng.uniform(0.3, 0.9),
                a[1] + py * ra * rng.uniform(0.3, 0.9),
            ),
            (mx + px * (ra + rb) * 0.62, my + py * (ra + rb) * 0.62),
            (
                b[0] + px * rb * rng.uniform(0.2, 0.8),
                b[1] + py * rb * rng.uniform(0.2, 0.8),
            ),
            (b[0] - px * rb * 0.95, b[1] - py * rb * 0.95),
            (mx - px * (ra + rb) * 0.5, my - py * (ra + rb) * 0.5),
            (a[0] - px * ra * 0.95, a[1] - py * ra * 0.95),
        ],
        bulge=0.55,
    )
    f.draw(chip, mat, group=group)
    facet(f, chip, mat, seed * 11 + 3, group, n=cuts)


def scatter(f, at, spread, spec, mat=None, group="crystal", seed=0):
    """Crystal grown out of one patch of stone, not set in a row: each
    shard's root, angle, length and width are knocked off the given values
    on a fixed seed. A line of evenly spaced spikes is jewellery; a seam is
    uneven or it is not a seam."""
    rng = random.Random(seed)
    tips = []
    for angle, length, half in spec:
        root = (
            at[0] + rng.uniform(-spread, spread),
            at[1] + rng.uniform(-spread, spread),
        )
        tips.append(
            shard(
                f,
                root,
                angle + rng.uniform(-0.3, 0.3),
                length * rng.uniform(0.7, 1.25),
                half * rng.uniform(0.75, 1.2),
                mat=mat,
                group=group,
            )
        )
    return tips
