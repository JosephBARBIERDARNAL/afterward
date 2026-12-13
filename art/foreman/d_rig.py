"""The Stoker on a frame, so it can be posed and animated.

A `Pose` places the hip block, the furnace barrel's middle, the cowl, both
knees and ankles and both elbows and wrists. The barrel's own frame runs from
the hips to its middle: everything that rides it — the arc chamber, the grate,
the hazard band, the stacks, the shoulders — is authored in the idle's frame
and carried into the pose's, so tipping the body forward takes the charge with
it. The limbs are rigid segments between the joints the pose gives: a machine
needs no IK.

`draw(pose, t, fx)` draws one frame, on a 224 x 224 cell at the hero's own
68 px to the H, facing right. `t` is the effects' clock (the idle loop), so
the stacks and the embers keep their pace through every move; `fx` is what a
move adds on top — a muzzle flash, dust, the body blanched by a blow.

A boss is drawn where the room can see it: the cell leaves 64 px over its
head for the ram swung up, which is the tallest it ever stands.
"""

from __future__ import annotations

import math
from dataclasses import dataclass, field, fields, replace
from typing import Any

from tinyworld import Canvas, Style

from .palette import (
    ARC,
    ARC_DIM,
    GREEN_LIT,
    GRILLE,
    HAZARD,
    OUTLINE,
    PISTON,
    PLATE,
    RIM,
    SLOT,
    SMOKE,
    SPARK,
    STEEL,
    STEEL_DEEP,
    VOID,
)
from .space import space

HEIGHT_H = 2.35  # what the body measures, feet to the top of the cowl

# The idle's body frame: the hip block's middle and the barrel's.
HIPS0 = (96.0, 154.0)
CORE0 = (100.0, 118.0)
_AX0 = (CORE0[0] - HIPS0[0], CORE0[1] - HIPS0[1])
_ANG0 = math.atan2(-_AX0[1], _AX0[0])


def rot(v, r):
    """A screen vector (y down) turned `r` radians counter-clockwise."""
    c, s = math.cos(r), math.sin(r)
    return (v[0] * c + v[1] * s, -v[0] * s + v[1] * c)


@dataclass
class Fx:
    """What a move adds to the body: `smoke` and `embers` are the furnace's
    own and run off the effects' clock."""

    smoke: bool = True
    embers: float = 1.0
    flash: tuple | None = None  # (x, y, size) at the ram's muzzle
    dust: list = field(default_factory=list)  # [(x, y, age 0..1)] on the floor
    sparks: list = field(default_factory=list)  # [(x, y)] struck off the body


@dataclass
class Pose:
    hips: tuple = HIPS0
    core: tuple = CORE0
    head: tuple = (104.0, 76.0)
    f_knee: tuple = (77.0, 184.0)
    f_ankle: tuple = (82.0, 210.0)
    n_knee: tuple = (119.0, 184.0)
    n_ankle: tuple = (115.0, 210.0)
    f_elbow: tuple = (60.0, 134.0)
    f_wrist: tuple = (56.0, 164.0)
    n_elbow: tuple = (136.0, 130.0)
    n_wrist: tuple = (142.0, 152.0)
    f_toe: float = 16.0  # how far the toe reaches past the ankle
    n_toe: float = 18.0
    charge: float = 0.55  # what the chamber is holding, 0 dead to 1 full
    claw: float = 0.0  # the claw's jaws, 0 slack to 1 thrown wide
    cowl: float = 0.0  # the cowl turned on its mount, radians
    f_over: float = 0.0  # the claw arm reaching across in front of the body
    fade: float = 0.0  # 0..1 the body going dark as it dies

    def mix(self, other: Pose, k: float) -> Pose:
        out: dict[str, Any] = {}
        for fd in fields(self):
            a, b = getattr(self, fd.name), getattr(other, fd.name)
            if isinstance(a, tuple):
                out[fd.name] = tuple(x + (y - x) * k for x, y in zip(a, b))
            else:
                out[fd.name] = a + (b - a) * k
        return Pose(**out)

    def moved(self, dx=0.0, dy=0.0) -> Pose:
        shift = lambda p: (p[0] + dx, p[1] + dy)  # noqa: E731
        return replace(
            self,
            hips=shift(self.hips),
            core=shift(self.core),
            head=shift(self.head),
            f_knee=shift(self.f_knee),
            f_ankle=shift(self.f_ankle),
            n_knee=shift(self.n_knee),
            n_ankle=shift(self.n_ankle),
            f_elbow=shift(self.f_elbow),
            f_wrist=shift(self.f_wrist),
            n_elbow=shift(self.n_elbow),
            n_wrist=shift(self.n_wrist),
        )


IDLE = Pose()


class Barrel:
    """Maps a point authored in the idle's body frame into a pose's."""

    def __init__(self, pose: Pose):
        ax = (pose.core[0] - pose.hips[0], pose.core[1] - pose.hips[1])
        self.core = pose.core
        self.turn = math.atan2(-ax[1], ax[0]) - _ANG0

    def at(self, v):
        d = rot((v[0] - CORE0[0], v[1] - CORE0[1]), self.turn)
        return (self.core[0] + d[0], self.core[1] + d[1])

    def box(self, pts):
        return [self.at(p) for p in pts]


def _leg(f: Canvas, hip, knee, ankle, toe, name, near, fade):
    mat = (STEEL if near else STEEL_DEEP) if fade < 0.5 else STEEL_DEEP
    joint = PISTON if near and fade < 0.5 else STEEL
    f.capsule(hip, knee, 10.5, mat, end_radius=7.5, group=name)
    f.ellipse(knee, (8.0, 7.5), joint, group=name)
    f.capsule(knee, ankle, 7.0, joint, end_radius=5.6, group=name)
    x, y = ankle
    f.polygon(
        [(x - 15, y - 4), (x + toe, y - 7), (x + toe + 3, y + 12), (x - 17, y + 12)],
        mat,
        normal=(-0.1, -0.5, 1),
        bulge=0.5,
        group=name,
    )


def _stacks(f: Canvas, b: Barrel, t: float, fx: Fx):
    """Two ribbed stacks over its back, and what they breathe."""
    for k, (foot, tip) in enumerate((((64, 112), (57, 88)), ((75, 102), (69, 74)))):
        a, c = b.at(foot), b.at(tip)
        f.capsule(a, c, 7.4, STEEL_DEEP, end_radius=6.2, group=f"stack{k}")
        for r in range(2):
            u = (r + 1) / 3
            mid = (a[0] + (c[0] - a[0]) * u, a[1] + (c[1] - a[1]) * u)
            f.capsule(
                (mid[0] - 7, mid[1]),
                (mid[0] + 7, mid[1]),
                1.4,
                STEEL,
                group=f"stack{k}",
                lines=False,
            )
        f.ellipse(c, (6.0, 2.4), GRILLE, rotation=0.35, group=f"stack{k}", lines=False)
        if not fx.smoke:
            continue
        u = (t * 2 + k * 0.5) % 1.0
        if u < 0.85:
            f.ellipse(
                (c[0] - 2 - u * 9, c[1] - 4 - u * 22),
                (2 + u * 5, 1.6 + u * 4),
                SMOKE[k % 2],
                group=f"puff{k}",
                lines=False,
                outline=False,
            )


def _core(f: Canvas, b: Barrel, pose: Pose, t: float, fx: Fx, torso_mask):
    """The open arc chamber, its charge, the grate over it, and what rises out."""
    charge = max(0.0, pose.charge * (1.0 - pose.fade))
    box = space.geometry.poly(b.box([(84, 100), (122, 96), (124, 132), (86, 136)]))
    f.draw(box, VOID, group="torso", clip=torso_mask, lines=False)
    if charge > 0.02:
        heart = b.at((104, 116))
        f.ellipse(
            heart,
            (13.0 + 7 * charge, 12.0 + 7 * charge),
            ARC if charge > 0.45 else ARC_DIM,
            group="torso",
            clip=box.mask,
            lines=False,
        )
        f.ellipse(
            (heart[0], heart[1] + 2),
            (5.0 + 6 * charge, 4.5 + 6 * charge),
            SLOT,
            group="torso",
            clip=box.mask,
            lines=False,
        )
    for k in range(5):
        x = 88 + k * 9
        a, c = b.at((x, 94)), b.at((x - 1, 138))
        f.capsule(a, c, 1.3, STEEL_DEEP, group="torso", clip=box.mask, lines=False)
    f.capsule(
        b.at((82, 118)),
        b.at((126, 114)),
        1.3,
        STEEL_DEEP,
        group="torso",
        clip=box.mask,
        lines=False,
    )
    for k, (x0, ph) in enumerate(((96, 0.1), (110, 0.55), (103, 0.8))):
        u = (t * 2 + ph) % 1.0
        if fx.embers * charge > 0.25 and 0.1 < u < 0.9:
            p = b.at((x0 + 3 * math.sin(math.tau * u), 94 - u * 26))
            f.pixels([p], SPARK, group=f"spark{k}")


def draw(pose: Pose, t: float, fx: Fx | None = None) -> Canvas:
    """One frame of the Stoker in `pose`."""
    fx = fx or Fx()
    f = Canvas(
        size=space.size,
        style=Style(rim=RIM, rim_strength=0.42 * (1 - pose.fade), outline=OUTLINE),
    )
    b = Barrel(pose)
    dim = pose.fade > 0.5
    plate = STEEL_DEEP if dim else PLATE
    steel = STEEL_DEEP if dim else STEEL

    _stacks(f, b, t, fx)

    # --- the far side: the leg, and the claw arm, which may reach across -----
    _leg(
        f,
        b.at((86, 154)),
        pose.f_knee,
        pose.f_ankle,
        pose.f_toe,
        "far_leg",
        False,
        pose.fade,
    )

    def claw_arm():
        f_sh = b.at((80, 98))
        f.capsule(f_sh, pose.f_elbow, 9.5, STEEL_DEEP, end_radius=6.8, group="far_arm")
        f.ellipse(pose.f_elbow, (7.2, 6.8), steel, group="far_arm")
        f.capsule(
            pose.f_elbow, pose.f_wrist, 6.6, STEEL_DEEP, end_radius=5.4, group="far_arm"
        )
        # the claw: three prongs on a drum, thrown wide as `claw` rises
        wx, wy = pose.f_wrist
        reach = 1.0 + 0.6 * pose.claw
        for spread in (-9, -1, 8):
            f.capsule(
                (wx + spread * 0.4, wy + 6),
                (wx + spread * reach, wy + 24 * reach),
                2.6,
                STEEL_DEEP,
                end_radius=1.6,
                group="claw",
            )
        f.ellipse((wx, wy + 5), (7.0, 6.0), steel, group="claw")
        f.ellipse(
            (wx, wy + 4),
            (2.8 + 1.4 * pose.claw, 2.4 + 1.2 * pose.claw),
            GREEN_LIT,
            group="claw",
            lines=False,
        )

    if pose.f_over <= 0.5:
        claw_arm()

    # --- hips and the barrel it carries --------------------------------------
    f.polygon(
        b.box([(76, 144), (116, 144), (120, 164), (72, 164)]),
        STEEL_DEEP,
        normal=(-0.1, -0.3, 1),
        bulge=0.6,
        group="hips",
    )
    torso = space.geometry.ellipse(pose.core, 30.0, 32.0, rot=0.12 + b.turn)
    f.draw(torso, steel, group="torso")
    f.polygon(
        b.box([(72, 142), (128, 138), (128, 145), (72, 149)]),
        HAZARD,
        group="torso",
        clip=torso.mask,
        lines=False,
    )
    _core(f, b, pose, t, fx, torso.mask)

    # pauldrons, then the cowl pulled down over the charge
    f.ellipse(
        b.at((78, 94)),
        (14.0, 11.5),
        STEEL_DEEP,
        rotation=-0.3 + b.turn,
        group="far_pauldron",
    )
    f.ellipse(
        b.at((120, 92)),
        (15.5, 13.0),
        plate,
        rotation=0.25 + b.turn,
        group="near_pauldron",
    )
    hx, hy = pose.head
    turn = pose.cowl
    cowl = [
        (hx + d[0], hy + d[1])
        for d in (
            rot(p, turn) for p in ((-16, 10), (-12, -7), (2, -12), (14, -6), (16, 9))
        )
    ]
    f.polygon(cowl, steel, normal=(-0.25, -0.5, 1), bulge=0.8, group="head")
    slot = [
        (hx + d[0], hy + d[1])
        for d in (rot(p, turn) for p in ((-10, 1), (14, -2), (14, 6), (-10, 8)))
    ]
    f.polygon(slot, VOID, group="head", lines=False)
    if pose.fade < 0.6:
        lit = [
            (hx + d[0], hy + d[1])
            for d in (rot(p, turn) for p in ((1, 1), (13, -1), (13, 5), (1, 6)))
        ]
        f.polygon(lit, SLOT, group="head", lines=False)
    brow = [
        (hx + d[0], hy + d[1])
        for d in (rot(p, turn) for p in ((-15, -3), (1, -9), (2, -4), (-14, 2)))
    ]
    f.polygon(brow, HAZARD, group="head", lines=False)

    if pose.f_over > 0.5:
        claw_arm()

    # --- the near side: leg, then the ram arm --------------------------------
    _leg(
        f,
        b.at((108, 154)),
        pose.n_knee,
        pose.n_ankle,
        pose.n_toe,
        "near_leg",
        True,
        pose.fade,
    )
    n_sh = b.at((120, 98))
    f.capsule(n_sh, pose.n_elbow, 10.0, steel, end_radius=7.5, group="near_arm")
    f.ellipse(pose.n_elbow, (8.0, 7.5), PISTON if not dim else STEEL, group="near_arm")
    f.capsule(
        pose.n_elbow,
        pose.n_wrist,
        7.5,
        PISTON if not dim else STEEL,
        end_radius=8.5,
        group="near_arm",
    )
    # the ram: a blunt drum on the wrist, pointing away from the elbow
    ex, ey = pose.n_elbow
    rx, ry = pose.n_wrist
    d = math.hypot(rx - ex, ry - ey) or 1.0
    ux, uy = (rx - ex) / d, (ry - ey) / d
    px, py = -uy, ux
    head = (rx + ux * 22, ry + uy * 22)
    quad = lambda a, bq, w: [  # noqa: E731
        (a[0] + px * w, a[1] + py * w),
        (a[0] - px * w, a[1] - py * w),
        (bq[0] - px * w, bq[1] - py * w),
        (bq[0] + px * w, bq[1] + py * w),
    ]
    f.polygon(
        quad((rx + ux * 4, ry + uy * 4), head, 12.0),
        steel,
        normal=(0.1, -0.2, 1),
        bulge=0.8,
        group="ram",
    )
    f.polygon(
        quad((rx + ux * 9, ry + uy * 9), (rx + ux * 15, ry + uy * 15), 12.0),
        HAZARD,
        group="ram",
        lines=False,
    )
    f.ellipse(
        head,
        (13.0, 4.0),
        PISTON if not dim else STEEL,
        rotation=math.atan2(-uy, ux),
        group="ram",
    )
    if fx.flash:
        fxx, fxy, size = fx.flash
        f.ellipse(
            (fxx, fxy),
            (size, size * 0.8),
            ARC,
            group="flash",
            lines=False,
            outline=False,
        )

    # --- what the move throws off -------------------------------------------
    for x, y, age in fx.dust:
        f.ellipse(
            (x, y - age * 10),
            (3 + age * 9, 2 + age * 6),
            SMOKE[int(age * 2) % 2],
            group="dust",
            lines=False,
            outline=False,
        )
    if fx.sparks:
        f.pixels(fx.sparks, SPARK, group="sparks")
    return f
