"""Standalone Jade ninja study; does not export or replace game sheets.

Previews and a pose sheet go to target/marsh-concepts/ninja-experiment/.
"""

from __future__ import annotations

import math
from dataclasses import dataclass
from itertools import pairwise
from pathlib import Path
from typing import Any

import numpy as np
from PIL import Image, ImageDraw

from art.hero.render import save_gif
from art.motion import smooth
from art.pixels import as_pixels
from tinyworld import Canvas, Style

from . import palette
from .ninja_designs import blade_shape, draw_head
from .palette import HARDWARE, JADE_FLAT, SHADE_THIN
from .space import space

OUT = Path(__file__).resolve().parents[2] / "target/marsh-concepts/ninja-experiment"
CELL = 260
FLOOR = 218
BG = (22, 42, 38)


@dataclass
class Pose:
    hip: tuple[float, float] = (108, 184)
    chest: tuple[float, float] = (116, 158)
    hand: tuple[float, float] = (137, 180)
    rear_foot: tuple[float, float] = (84, 216)
    front_foot: tuple[float, float] = (137, 216)
    blade: float = -0.23
    balance: tuple[float, float] = (-5, 23)
    balance_elbow: tuple[float, float] = (-4, 13)
    rear_foot_angle: float = 0
    front_foot_angle: float = 0


def blend(a: Pose, b: Pose, t: float) -> Pose:
    values: dict[str, Any] = {}
    for name in a.__dataclass_fields__:
        start, end = getattr(a, name), getattr(b, name)
        if isinstance(start, tuple):
            values[name] = tuple(x + (y - x) * t for x, y in zip(start, end))
        else:
            values[name] = start + (end - start) * t
    return Pose(**values)


def pose_at(clip: str, i: int) -> Pose:
    if clip == "guard":
        breath = math.sin(math.tau * i / 40)
        return Pose(
            chest=(116 + 0.6 * breath, 158 + 0.8 * breath),
            hand=(137 + 0.6 * breath, 180 + 0.8 * breath),
        )
    if clip == "run":
        phase = i / 16
        bob = -2.5 * math.cos(math.tau * phase * 2)

        def foot(t):
            t %= 1
            if t < 0.5:
                heel_lift = 0.45 * smooth(max(0, (t - 0.25) / 0.25))
                return (133 - 50 * t / 0.5, 216), heel_lift
            swing = (t - 0.5) / 0.5
            return (
                (83 + 50 * smooth(swing), 216 - 26 * math.sin(math.pi * swing)),
                0.45 * (1 - smooth(swing)) + 0.5 * math.sin(math.pi * swing),
            )

        front_foot, front_angle = foot(phase)
        rear_foot, rear_angle = foot(phase + 0.5)

        return Pose(
            hip=(108, 177 + bob),
            chest=(125, 154 + bob),
            hand=(145, 172 + bob),
            rear_foot=rear_foot,
            front_foot=front_foot,
            blade=-0.38 + 0.07 * math.sin(math.tau * phase * 2),
            balance=(-13, 19 + math.sin(math.tau * phase)),
            balance_elbow=(-8, 10 + math.sin(math.tau * phase)),
            rear_foot_angle=rear_angle,
            front_foot_angle=front_angle,
        )
    # Snap overhead, tremble under tension, release, then hold the follow-through.
    # This is an animation study; these timings are not wired to game hits.
    charged = Pose(
        hip=(99, 190),
        chest=(97, 163),
        hand=(95, 140),
        blade=-1.95,
        balance=(-11, 29),
        balance_elbow=(-11, 14),
    )
    finish = Pose(
        hip=(128, 191),
        chest=(142, 165),
        hand=(159, 186),
        rear_foot=(79, 216),
        front_foot=(150, 216),
        blade=0.32,
        balance=(-25, 22),
        balance_elbow=(-15, 14),
        rear_foot_angle=0.45,
    )
    if 3 <= i <= 21:
        tension = (i - 3) / 18
        shake = (-1 if i % 2 else 1) * (0.55 + 0.4 * tension)
        return Pose(
            hip=charged.hip,
            chest=(97 + shake * 0.35, 163),
            hand=(95 + shake, 140 - shake * 0.5),
            blade=-1.95 + shake * 0.022,
            balance=charged.balance,
            balance_elbow=charged.balance_elbow,
        )
    keys = [
        (0, Pose()),
        (3, charged),
        (21, charged),
        (
            23,
            Pose(
                hip=(125, 185),
                chest=(138, 158),
                hand=(160, 174),
                rear_foot=(79, 216),
                front_foot=(150, 216),
                blade=0.15,
                balance=(-25, 20),
                balance_elbow=(-15, 13),
                rear_foot_angle=0.35,
            ),
        ),
        (26, finish),
        (46, finish),
        (55, Pose()),
        (65, Pose()),
    ]
    for (start, a), (end, b) in pairwise(keys):
        if i <= end:
            return blend(a, b, smooth((i - start) / (end - start)))
    return keys[-1][1]


def joint(root, end, upper, lower, bend=1):
    """Solve a bent elbow or knee from its two segment lengths."""
    dx, dy = end[0] - root[0], end[1] - root[1]
    distance = max(0.001, math.hypot(dx, dy))
    reach = min(distance, upper + lower - 0.01)
    along = (upper * upper - lower * lower + reach * reach) / (2 * reach)
    height = math.sqrt(max(0, upper * upper - along * along))
    return (
        root[0] + dx / distance * along - dy / distance * height * bend,
        root[1] + dy / distance * along + dx / distance * height * bend,
    )


def draw(q: Pose, design: str = "original") -> np.ndarray:
    f = Canvas(
        size=space.size,
        style=Style(rim=palette.RIM, rim_strength=0.20, outline=palette.OUTLINE),
    )
    # A compact cloth silhouette with one sword arm and a free balancing arm.
    hx, hy = q.hip[0], q.hip[1] - 3
    sx, sy = q.chest
    dx, dy = sx - hx, sy - hy
    length = math.hypot(dx, dy)
    right = (-dy / length, dx / length)

    def torso_point(t, side):
        return (hx + dx * t + right[0] * side, hy + dy * t + right[1] * side)

    # One cloth ramp covers the whole body; depth comes from overlap and a
    # small lighting shift on the far limbs rather than contrasting materials.
    for near, foot, angle in (
        (False, q.rear_foot, q.rear_foot_angle),
        (True, q.front_foot, q.front_foot_angle),
    ):
        # Rotate the boot about its toe so support stays on the floor as the
        # heel lifts. The leg terminates at the boot's actual articulated ankle.
        ca, sa = math.cos(angle), math.sin(angle)

        def boot_point(x, y, foot=foot, ca=ca, sa=sa):
            return (
                foot[0] + 5 + ca * (x - 5) - sa * (y - 1),
                foot[1] + 1 + sa * (x - 5) + ca * (y - 1),
            )

        ankle = boot_point(0, -3)
        root = (hx + (1 if near else -1), hy)
        knee = joint(root, ankle, 24, 26, -1)
        group = "body" if near else "rear_leg"
        bias = 0 if near else -0.10
        f.capsule(
            root,
            knee,
            4.7,
            SHADE_THIN,
            end_radius=3.8,
            group=group,
            lines=False,
            light_bias=bias,
        )
        calf = tuple(a * 0.65 + b * 0.35 for a, b in zip(knee, ankle))
        f.capsule(
            knee,
            calf,
            4.0,
            SHADE_THIN,
            end_radius=4.5,
            group=group,
            lines=False,
            light_bias=bias,
        )
        f.capsule(
            calf,
            ankle,
            4.2,
            SHADE_THIN,
            end_radius=2.0,
            group=group,
            lines=False,
            light_bias=bias,
        )
        f.polygon(
            [
                boot_point(-3, -3),
                boot_point(-1, -5),
                boot_point(2, -4),
                boot_point(2, -1),
                boot_point(5, 0),
                boot_point(5, 1),
                boot_point(-3, 1),
            ],
            SHADE_THIN,
            group=group,
            lines=False,
            light_bias=bias,
        )

    # In profile the far arm drops from the far shoulder along the flank.
    # Its upper segment is naturally occluded by the torso; the hand trails
    # low behind the hip instead of echoing the sword arm's raised forearm.
    far_shoulder = torso_point(0.85, -2)
    far_hand = (sx + q.balance[0], sy + q.balance[1])
    elbow = (sx + q.balance_elbow[0], sy + q.balance_elbow[1])
    f.capsule(
        far_shoulder,
        elbow,
        2.9,
        SHADE_THIN,
        end_radius=2.2,
        group="far_arm",
        lines=False,
        light_bias=-0.10,
    )
    f.capsule(
        elbow,
        far_hand,
        2.6,
        SHADE_THIN,
        end_radius=1.8,
        group="far_arm",
        lines=False,
        light_bias=-0.10,
    )
    f.ellipse(
        far_hand, (2.4, 2.2), SHADE_THIN, group="far_arm", lines=False, light_bias=-0.10
    )

    # Rounded back and shoulders flow into the waist without plate-like corners.
    f.ribbon(
        [
            (hx, hy + 2),
            torso_point(0.5, 0),
            torso_point(0.85, 0),
            torso_point(1.04, 0),
        ],
        [5.4, 6.1, 6.6, 4.8],
        SHADE_THIN,
        group="body",
        lines=False,
    )

    # The hood sits forward inside the shoulder mass, with no exposed stalk neck.
    head = (
        sx + dx / length * 4 + right[0] * 4,
        sy + dy / length * 4 + right[1] * 4 - 1,
    )
    draw_head(f, head, design)

    shoulder = torso_point(0.8, 3)
    elbow = joint(shoulder, q.hand, 18, 20, 1)
    f.capsule(
        shoulder, elbow, 3.4, SHADE_THIN, end_radius=2.3, group="body", lines=False
    )
    f.capsule(elbow, q.hand, 3.0, SHADE_THIN, end_radius=2.0, group="body", lines=False)

    # One hand holds the slab; the free arm never follows the sword grip.
    ca, sa = math.cos(q.blade), math.sin(q.blade)
    grip_end = (q.hand[0] - ca * 5, q.hand[1] - sa * 5)
    base = (q.hand[0] + ca * 4, q.hand[1] + sa * 4)
    f.capsule(grip_end, base, 1.6, HARDWARE, group="grip")
    f.ellipse(q.hand, (2.7, 2.5), SHADE_THIN, group="body", lines=False)
    guard_half = 8 if design == "original" else 6
    f.capsule(
        (base[0] - sa * guard_half, base[1] + ca * guard_half),
        (base[0] + sa * guard_half, base[1] - ca * guard_half),
        1.1,
        HARDWARE,
        group="guard",
    )
    f.polygon(
        blade_shape(base, q.blade, design),
        JADE_FLAT,
        group="blade",
        lines=False,
        outline=False,
    )
    rgba, _ = as_pixels(f.render())
    return rgba


def preview():
    OUT.mkdir(parents=True, exist_ok=True)
    palette.use_cell(CELL)
    rendered = {}
    for clip, count, fps in (("guard", 40, 20), ("run", 16, 24), ("slash", 66, 30)):
        shots = [draw(pose_at(clip, i)) for i in range(count)]
        rendered[clip] = shots
        frames = []
        for shot in shots:
            # One fixed crop across clips keeps the floor and apparent scale stable.
            tile = Image.new("RGB", (230, 160), BG)
            sprite = Image.fromarray(shot).crop((25, 70, 255, 230))
            tile.paste(sprite, (0, 0), sprite)
            pen = ImageDraw.Draw(tile)
            pen.line((0, FLOOR - 70 + 1, 230, FLOOR - 70 + 1), fill=(51, 73, 63))
            tile = tile.resize((920, 640), Image.Resampling.NEAREST)
            ImageDraw.Draw(tile).text(
                (24, 22), f"JADE / {clip.upper()} / EXPERIMENT", fill=(160, 185, 171)
            )
            frames.append(np.asarray(tile))
        save_gif(OUT / f"{clip}.gif", frames, fps)
        print(OUT / f"{clip}.gif")

    # Large key poses make the anatomy and floor contact inspectable.
    poses = [
        ("GUARD", "guard", 0),
        ("RUN / CONTACT", "run", 0),
        ("RUN / PASS", "run", 4),
        ("CHARGE", "slash", 12),
        ("STRIKE", "slash", 23),
        ("END HOLD", "slash", 35),
    ]
    sheet = Image.new("RGB", (230 * 3, 160 * 2), BG)
    for n, (label, clip, index) in enumerate(poses):
        x, y = n % 3 * 230, n // 3 * 160
        sprite = Image.fromarray(rendered[clip][index]).crop((25, 70, 255, 230))
        sheet.paste(sprite, (x, y), sprite)
        ImageDraw.Draw(sheet).text((x + 8, y + 8), label, fill=(160, 185, 171))
    sheet.resize((2070, 960), Image.Resampling.NEAREST).save(OUT / "poses.png")
