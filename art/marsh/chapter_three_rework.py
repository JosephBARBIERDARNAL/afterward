"""GIF previews and renderable rigs for the four approved Lantern Marsh enemies.

Use chapter_three_export.py to export these rigs to the game's sprite sheets.
"""

from __future__ import annotations

import math
from dataclasses import replace
from itertools import pairwise

import numpy as np
from PIL import Image, ImageDraw

from art.hero.render import save_gif
from art.motion import smooth
from art.pixels import as_pixels
from tinyworld import Canvas, Material, Style

from . import palette
from .ninja_energy_preview import energy_frame
from .ninja_experiment import BG, FLOOR, OUT, Pose, blend, draw, joint, pose_at
from .palette import CHALK, HARDWARE, JADE_FLAT, SHADE_THIN, VOID
from .space import space

CELL = 320
BACK_TEAL = Material(["#389B80"], emissive=True)
ACTORS = {
    "crimson_duelist": "CRIMSON DUELIST",
    "hooded_warden": "HOODED WARDEN",
    "reed_stilt": "REED STILT",
    "chain_reaper": "CHAIN REAPER",
}


def keyed(keys, i):
    for (start, a), (end, b) in pairwise(keys):
        if i <= end:
            return blend(a, b, smooth((i - start) / (end - start)))
    return keys[-1][1]


def resting(actor):
    if actor == "chain_reaper":
        return Pose(
            hip=(108, 196),
            chest=(117, 175),
            hand=(137, 178),
            blade=0.75,
            rear_foot=(94, 216),
            front_foot=(126, 216),
        )
    if actor == "crimson_duelist":
        return Pose(hip=(108, 182), chest=(116, 154), hand=(138, 175), blade=-0.12)
    if actor == "hooded_warden":
        return Pose(
            hip=(108, 194),
            chest=(112, 168),
            hand=(130, 182),
            rear_foot=(100, 216),
            front_foot=(119, 216),
            blade=math.pi / 2,
        )
    if actor == "reed_stilt":
        return Pose(
            hip=(110, 176),
            chest=(120, 156),
            hand=(128, 150),
            rear_foot=(96, 216),
            front_foot=(126, 216),
            blade=-0.25,
        )
    return Pose(hand=(139, 179), blade=-0.22)


def action_poses(actor):
    if actor == "chain_reaper":
        return (
            Pose(
                hip=(101, 200),
                chest=(108, 178),
                hand=(126, 150),
                blade=-1.3,
                rear_foot=(94, 216),
                front_foot=(126, 216),
            ),
            Pose(
                hip=(123, 196),
                chest=(138, 178),
                hand=(159, 177),
                blade=0.06,
                rear_foot=(94, 216),
                front_foot=(150, 216),
                rear_foot_angle=0.35,
            ),
            Pose(
                hip=(124, 198),
                chest=(137, 183),
                hand=(158, 184),
                blade=0.35,
                rear_foot=(94, 216),
                front_foot=(150, 216),
                rear_foot_angle=0.35,
            ),
        )
    if actor == "crimson_duelist":
        return (
            Pose(hip=(101, 188), chest=(104, 158), hand=(122, 166), blade=-0.12),
            Pose(
                hip=(126, 185),
                chest=(139, 156),
                hand=(165, 163),
                front_foot=(151, 216),
                rear_foot=(81, 216),
                rear_foot_angle=0.4,
            ),
            Pose(
                hip=(127, 189),
                chest=(138, 162),
                hand=(162, 172),
                blade=0.12,
                front_foot=(151, 216),
                rear_foot=(81, 216),
                rear_foot_angle=0.4,
            ),
        )
    if actor == "hooded_warden":
        return (
            Pose(
                hip=(105, 197),
                chest=(106, 170),
                hand=(133, 150),
                blade=math.pi / 2,
                rear_foot=(98, 216),
                front_foot=(121, 216),
            ),
            Pose(
                hip=(113, 195),
                chest=(122, 168),
                hand=(148, 173),
                blade=math.pi / 2,
                rear_foot=(98, 216),
                front_foot=(124, 216),
            ),
            Pose(
                hip=(112, 197),
                chest=(120, 171),
                hand=(144, 180),
                blade=math.pi / 2,
                rear_foot=(98, 216),
                front_foot=(124, 216),
            ),
        )
    if actor == "reed_stilt":
        return (
            Pose(
                hip=(102, 182),
                chest=(105, 159),
                hand=(113, 153),
                blade=-0.45,
                rear_foot=(92, 216),
                front_foot=(128, 216),
            ),
            Pose(
                hip=(123, 183),
                chest=(136, 161),
                hand=(151, 156),
                blade=0.35,
                rear_foot=(87, 216),
                front_foot=(149, 216),
                rear_foot_angle=0.35,
            ),
            Pose(
                hip=(122, 185),
                chest=(132, 166),
                hand=(148, 165),
                blade=0.42,
                rear_foot=(87, 216),
                front_foot=(149, 216),
                rear_foot_angle=0.35,
            ),
        )
    return (
        Pose(
            hip=(99, 190),
            chest=(97, 163),
            hand=(95, 143),
            blade=-1.95,
            balance=(-11, 29),
            balance_elbow=(-11, 14),
        ),
        Pose(
            hip=(125, 185),
            chest=(138, 158),
            hand=(160, 174),
            blade=0.15,
            front_foot=(150, 216),
            rear_foot=(79, 216),
            rear_foot_angle=0.35,
            balance=(-25, 20),
            balance_elbow=(-15, 13),
        ),
        Pose(
            hip=(128, 191),
            chest=(142, 165),
            hand=(159, 186),
            blade=0.32,
            front_foot=(150, 216),
            rear_foot=(79, 216),
            rear_foot_angle=0.45,
            balance=(-25, 22),
            balance_elbow=(-15, 14),
        ),
    )


def actor_pose(actor, clip, i):
    idle = resting(actor)
    if actor == "chain_reaper" and clip == "attack":
        gather = replace(
            idle, hip=(106, 199), chest=(115, 178), hand=(128, 170), blade=-0.2
        )
        raised = replace(
            idle, hip=(104, 199), chest=(112, 179), hand=(124, 149), blade=-1.6
        )
        thrown = replace(
            idle,
            hip=(123, 196),
            chest=(138, 178),
            hand=(162, 176),
            blade=0.06,
            front_foot=(150, 216),
            rear_foot_angle=0.35,
        )
        held = replace(
            thrown, hip=(124, 198), chest=(137, 183), hand=(158, 184), blade=0.18
        )
        result = keyed(
            [
                (0, idle),
                (6, gather),
                (10, raised),
                (39, raised),
                (44, thrown),
                (49, held),
                (55, held),
                (75, idle),
                (83, idle),
            ],
            i,
        )
        if 10 <= i <= 39:
            spin = (i - 10) / 29
            theta = -math.pi / 2 + math.tau * (spin + 1.25 * spin * spin)
            result = replace(
                result,
                hand=(124 + math.cos(theta) * 1.3, 149 + math.sin(theta)),
                chest=(112 + math.sin(theta) * 0.6, 179),
            )
        return result
    if clip == "idle":
        breath = math.sin(math.tau * i / 40)
        return replace(
            idle,
            chest=(idle.chest[0] + breath * 0.6, idle.chest[1] + breath * 0.7),
            hand=(idle.hand[0] + breath * 0.6, idle.hand[1] + breath * 0.7),
        )
    if clip == "walk":
        gait = pose_at("run", i % 16)
        if actor == "chain_reaper":
            bob = (gait.hip[1] - 177) * 0.6
            return replace(
                gait,
                hip=(108, 196 + bob),
                chest=(121, 174 + bob),
                hand=(139, 179 + bob),
                blade=0.75,
            )
        if actor == "hooded_warden":
            step = math.sin(math.tau * i / 16)
            return replace(
                idle,
                hip=(108 + 2 * step, 194 + 1.5 * abs(step)),
                chest=(114 + step, 168 + 1.5 * abs(step)),
                rear_foot=(106 - 10 * step, 216 - 5 * max(0, -step)),
                front_foot=(112 + 10 * step, 216 - 5 * max(0, step)),
                hand=(132 + 0.7 * step, 182 + 1.5 * abs(step)),
            )
        if actor == "reed_stilt":
            return replace(
                gait, hand=(gait.chest[0] + 8, gait.chest[1] - 4), blade=-0.25
            )
        return replace(
            gait,
            blade={"crimson_duelist": -0.12, "chain_reaper": 0.75}.get(actor, -0.3),
        )
    if clip == "jump":
        t = i / 41
        if t < 0.14:
            sink = 8 * smooth(t / 0.14)
            rise, tuck = -sink, 0
        elif t < 0.75:
            flight = (t - 0.14) / 0.61
            rise = 29 * math.sin(math.pi * flight)
            tuck = 16 * math.sin(math.pi * flight)
        else:
            rise = -8 * math.sin(math.pi * (t - 0.75) / 0.25)
            tuck = 0
        return replace(
            idle,
            hip=(110, idle.hip[1] - rise),
            chest=(120, idle.chest[1] - rise),
            hand=(133, idle.hand[1] - rise),
            rear_foot=(100, 216 - max(0, rise) - tuck),
            front_foot=(123, 216 - max(0, rise) - tuck * 0.7),
            front_foot_angle=0.5 * tuck / 16,
            rear_foot_angle=0.65 * tuck / 16,
        )
    if clip == "parry":
        guard = replace(
            idle, hip=(104, 187), chest=(109, 158), hand=(130, 159), blade=-1.25
        )
        counter = replace(
            idle,
            hip=(122, 187),
            chest=(136, 158),
            hand=(162, 171),
            front_foot=(148, 216),
            rear_foot=(84, 216),
            blade=0.18,
        )
        return keyed(
            [
                (0, idle),
                (4, guard),
                (12, guard),
                (14, counter),
                (24, counter),
                (33, idle),
            ],
            i,
        )
    charge, strike, finish = action_poses(actor)
    if clip == "roll_attack":
        tuck = replace(
            charge,
            hip=(109, 200),
            chest=(118, 184),
            hand=(132, 174),
            blade=-0.65,
            rear_foot=(96, 216),
            front_foot=(124, 216),
        )
        rush = replace(
            finish,
            hip=(132, 198),
            chest=(148, 176),
            hand=(167, 182),
            blade=0.15,
            rear_foot=(95, 216),
            front_foot=(157, 216),
        )
        return keyed(
            [(0, idle), (4, tuck), (19, tuck), (22, rush), (33, rush), (47, idle)], i
        )
    keys = [
        (0, idle),
        (3, charge),
        (21, charge),
        (23, strike),
        (26, finish),
        (46, finish),
        (55, idle),
        (65, idle),
    ]
    if actor == "wetlands_boss":
        second_coil = replace(
            charge, hip=(112, 190), chest=(114, 162), hand=(112, 145), blade=-1.6
        )
        second_cut = replace(strike, hand=(164, 163), blade=-0.4)
        keys = [
            (0, idle),
            (3, charge),
            (21, charge),
            (23, strike),
            (27, finish),
            (32, finish),
            (35, second_coil),
            (43, second_coil),
            (45, second_cut),
            (49, finish),
            (70, finish),
            (82, idle),
            (89, idle),
        ]
    result = keyed(keys, i)
    if 3 <= i <= 21 or (actor == "wetlands_boss" and 35 <= i <= 43):
        shake = (0.55 + 0.3 * (i % 19) / 18) * (-1 if i % 2 else 1)
        result = replace(
            result,
            chest=(result.chest[0] + shake * 0.35, result.chest[1]),
            hand=(result.hand[0] + shake, result.hand[1] - shake * 0.5),
            blade=result.blade + shake * 0.014,
        )
    return result


def draw_boot(f, foot, angle, group):
    ca, sa = math.cos(angle), math.sin(angle)
    points = []
    for x, y in ((-3, -3), (-1, -5), (2, -4), (2, -1), (5, 0), (5, 1), (-3, 1)):
        points.append(
            (
                foot[0] + 5 + ca * (x - 5) - sa * (y - 1),
                foot[1] + 1 + sa * (x - 5) + ca * (y - 1),
            )
        )
    f.polygon(points, SHADE_THIN, group=group, lines=False)
    return (foot[0] + 5 - ca * 5 + sa * 4, foot[1] + 1 - sa * 5 - ca * 4)


def draw_caster_or_stilt(actor, q):
    f = Canvas(
        size=space.size,
        style=Style(rim=palette.RIM, rim_strength=0.2, outline=palette.OUTLINE),
    )
    hx, hy = q.hip[0], q.hip[1] - 3
    sx, sy = q.chest
    warden = actor == "hooded_warden"
    for near, foot, angle in (
        (False, q.rear_foot, q.rear_foot_angle),
        (True, q.front_foot, q.front_foot_angle),
    ):
        if warden:
            continue
        group = "body" if near else "far_leg"
        ankle = draw_boot(f, foot, angle, group)
        root = (hx + (1 if near else -1), hy)
        knee = joint(
            root, ankle, 15 if warden else 25, 15 if warden else 28, -1 if warden else 1
        )
        bias = 0 if near else -0.1
        f.capsule(
            root,
            knee,
            3.1 if warden else 3.5,
            SHADE_THIN,
            end_radius=2.4,
            group=group,
            lines=False,
            light_bias=bias,
        )
        f.capsule(
            knee,
            ankle,
            2.7,
            SHADE_THIN,
            end_radius=1.7,
            group=group,
            lines=False,
            light_bias=bias,
        )
    if warden:
        # A floor-length robe conceals the legs, with a soft hem and two folds.
        robe = space.geometry.poly(
            [
                (sx - 6, sy - 2),
                (sx + 6, sy - 2),
                (hx + 8, hy),
                (hx + 14, FLOOR - 3),
                (hx + 6, FLOOR - 1),
                (hx - 2, FLOOR - 3),
                (hx - 13, FLOOR - 1),
                (hx - 9, hy),
            ],
            bulge=0.15,
        )
        f.draw(
            robe,
            SHADE_THIN,
            group="body",
            lines=False,
        )
        for offset in (-4, 4):
            f.ribbon(
                [(hx + offset, hy - 4), (hx + offset * 1.5, FLOOR - 3)],
                [0.6, 1.5],
                SHADE_THIN,
                group="body",
                lines=False,
                light_bias=-0.15,
                clip=robe.mask,
            )
        head = (sx + 3, sy - 9)
        x, y = head
        f.polygon(
            [
                (x - 7, y + 9),
                (x - 7, y - 3),
                (x - 2, y - 11),
                (x + 4, y - 8),
                (x + 7, y - 2),
                (x + 6, y + 9),
            ],
            SHADE_THIN,
            group="body",
            lines=False,
        )
        f.ellipse((x + 2, y), (4.5, 7), VOID, group="face", lines=False)
        f.polygon(
            [(x, y - 6), (x + 5, y - 6), (x + 5, y + 7), (x, y + 7)],
            CHALK,
            group="charm",
            lines=False,
            outline=False,
        )
        f.capsule(
            (x + 1, y - 5),
            (x + 1, y + 6),
            0.6,
            JADE_FLAT,
            group="glyph",
            lines=False,
            outline=False,
        )
        shoulder = (sx + 4, sy + 3)
        elbow = joint(shoulder, q.hand, 18, 18, 1)
        f.capsule(
            shoulder, elbow, 3.3, SHADE_THIN, end_radius=2.3, group="body", lines=False
        )
        f.capsule(
            elbow, q.hand, 2.7, SHADE_THIN, end_radius=2, group="body", lines=False
        )
        f.ellipse(q.hand, (2.3, 2.3), SHADE_THIN, group="body", lines=False)
        # A staff with a suspended teal orb reads as a casting tool, not a shield.
        staff_x, staff_y = q.hand[0] + 4, q.hand[1]
        f.capsule(
            (staff_x, staff_y + 24),
            (staff_x, staff_y - 15),
            1.2,
            SHADE_THIN,
            group="staff",
            lines=False,
        )
        f.capsule(q.hand, (staff_x, staff_y), 2, SHADE_THIN, group="body", lines=False)
        for side in (-1, 1):
            f.ribbon(
                [
                    (staff_x, staff_y - 14),
                    (staff_x + side * 6, staff_y - 20),
                    (staff_x + side * 6, staff_y - 27),
                ],
                [1.4, 1.2, 0.8],
                SHADE_THIN,
                group="staff",
                lines=False,
            )
        f.ellipse(
            (staff_x, staff_y - 24),
            (4.5, 5),
            JADE_FLAT,
            group="focus",
            lines=False,
            outline=False,
        )
        f.ellipse(
            (staff_x - 1.5, staff_y - 25.5),
            (1, 1),
            CHALK,
            group="focus",
            lines=False,
            outline=False,
        )
    else:
        # Spring legs, compact trunk, and a tucked billhook head. The head
        # remains the weapon; this skirmisher does not acquire a sword or arms.
        f.ribbon(
            [(hx, hy + 2), (sx - 2, sy + 6), (sx, sy)],
            [4.2, 6.0, 6.0],
            SHADE_THIN,
            group="body",
            lines=False,
        )
        f.capsule(
            (sx, sy), q.hand, 4.3, SHADE_THIN, end_radius=3.5, group="body", lines=False
        )
        ca, sa = math.cos(q.blade), math.sin(q.blade)
        points = [
            (q.hand[0] + ca * u - sa * v, q.hand[1] + sa * u + ca * v)
            for u, v in ((-4, -4), (6, -6), (23, -3), (18, 2), (9, 3), (6, 6), (-3, 5))
        ]
        f.polygon(points, JADE_FLAT, group="head", lines=False, outline=False)
        f.capsule(
            (q.hand[0] + 2, q.hand[1] - 1),
            (q.hand[0] + 7, q.hand[1] - 1),
            0.7,
            VOID,
            group="eye",
            lines=False,
            outline=False,
        )
    return as_pixels(f.render())[0]


def draw_chain_body(q):
    """A low, broad scavenger humanoid, separate from the slender sword rig."""
    f = Canvas(
        size=space.size,
        style=Style(rim=palette.RIM, rim_strength=0.2, outline=palette.OUTLINE),
    )
    hx, hy = q.hip[0], q.hip[1] - 3
    sx, sy = q.chest
    for near, foot, angle in (
        (False, q.rear_foot, q.rear_foot_angle),
        (True, q.front_foot, q.front_foot_angle),
    ):
        group = "body" if near else "far_leg"
        ankle = draw_boot(f, foot, angle, group)
        root = (hx + (5 if near else -5), hy)
        knee = joint(root, ankle, 17, 18, -1)
        bias = 0 if near else -0.10
        f.capsule(
            root,
            knee,
            5.2,
            SHADE_THIN,
            end_radius=3.8,
            group=group,
            lines=False,
            light_bias=bias,
        )
        f.capsule(
            knee,
            ankle,
            3.8,
            SHADE_THIN,
            end_radius=2.2,
            group=group,
            lines=False,
            light_bias=bias,
        )

    # The free arm drops along the far flank and is mostly hidden by the back.
    f.capsule(
        (sx - 7, sy + 6),
        (hx - 9, hy - 2),
        3.4,
        SHADE_THIN,
        end_radius=2.7,
        group="far_arm",
        lines=False,
        light_bias=-0.10,
    )
    f.capsule(
        (hx - 9, hy - 2),
        (hx - 5, hy + 5),
        3.2,
        SHADE_THIN,
        end_radius=2.3,
        group="far_arm",
        lines=False,
        light_bias=-0.10,
    )

    # A rounded forward hunch, thick lower trunk, and no separate waist/belt.
    f.capsule(
        (hx, hy + 1),
        (sx - 7, sy + 6),
        8,
        SHADE_THIN,
        end_radius=11,
        group="body",
        lines=False,
    )
    back = space.geometry.ellipse((sx - 9, sy + 5), 14, 16, rot=0.25)
    f.draw(
        back,
        SHADE_THIN,
        group="body",
        lines=False,
    )
    # Muted teal gills follow the back's curve, rather than forming an extra
    # plate or protrusion on the silhouette.
    for offset in (0, 5, 10):
        f.ribbon(
            [
                (sx - 19, sy + 4 + offset),
                (sx - 15, sy - 1 + offset),
                (sx - 10, sy - 2 + offset),
            ],
            [1.0, 1.3, 0.7],
            BACK_TEAL,
            group="back_marks",
            lines=False,
            outline=False,
            clip=back.mask,
        )
    head = (sx + 9, sy)
    x, y = head
    f.ellipse(head, (5.5, 6.5), SHADE_THIN, group="body", lines=False)
    f.polygon(
        [(x + 1, y - 2), (x + 6, y - 2), (x + 5, y + 4), (x + 1, y + 5)],
        VOID,
        group="mask",
        lines=False,
    )
    f.capsule(
        (x + 3, y - 1),
        (x + 5, y - 1),
        0.7,
        JADE_FLAT,
        group="eye",
        lines=False,
        outline=False,
    )

    # Short upper arms and long, tapered forearms drive the chain from the low
    # torso. This is a different joint layout, not a wider copy of the duelist.
    shoulder = (sx + 2, sy + 8)
    elbow = joint(shoulder, q.hand, 16, 25, 1)
    f.capsule(
        shoulder, elbow, 4.5, SHADE_THIN, end_radius=3.2, group="body", lines=False
    )
    f.capsule(elbow, q.hand, 4.2, SHADE_THIN, end_radius=2.6, group="body", lines=False)
    ca, sa = math.cos(q.blade), math.sin(q.blade)
    f.capsule(
        (q.hand[0] - ca * 4, q.hand[1] - sa * 4),
        (q.hand[0] + ca * 4, q.hand[1] + sa * 4),
        1.5,
        HARDWARE,
        group="grip",
        lines=False,
    )
    f.ellipse(q.hand, (3.1, 2.8), SHADE_THIN, group="body", lines=False)
    return as_pixels(f.render())[0]


def chain_curve(q, clip, i):
    """A slack cubic curve, an overhead orbit, then a paid-out throw and recoil."""
    ca, sa = math.cos(q.blade), math.sin(q.blade)
    start = np.array((q.hand[0] + ca * 4, q.hand[1] + sa * 4))
    resting_end = start + (ca * 28, sa * 28)
    end = resting_end
    sag, wave = 14.0, 1.5
    control_a = control_b = None
    if clip == "attack":
        if i <= 6:
            gather = smooth(i / 6)
            end = resting_end * (1 - gather) + (start + (10, 8)) * gather
            delta = end - start
            control_a = start + delta * 0.25 + (-8 * gather, 14)
            control_b = start + delta * 0.75 + (8 * gather, 12)
        elif i <= 39:
            lift = smooth(min(1, (i - 6) / 4))
            spin = max(0, (i - 10) / 29)
            theta = -math.pi / 2 + math.tau * (spin + 1.25 * spin * spin)
            center = start + (0, -6)
            orbit_end = center + (36 * math.cos(theta), 11 * math.sin(theta))
            end = (start + (10, 8)) * (1 - lift) + orbit_end * lift
            control_a = (start + (-8, 14)) * (1 - lift) + (
                center + (22 * math.cos(theta - 0.9), 8 * math.sin(theta - 0.9))
            ) * lift
            control_b = (end + (8, 12)) * (1 - lift) + (
                center + (36 * math.cos(theta - 0.45), 11 * math.sin(theta - 0.45))
            ) * lift
            wave = 1.2
        elif i <= 44:
            throw = smooth((i - 39) / 5)
            # The last orbit exits toward the opponent; the blade remains
            # tethered as the character pays out the rest of the chain.
            spin_end = np.array(
                (124 + math.cos(-1.6) * 4 + 36, 149 + math.sin(-1.6) * 4 - 6)
            )
            end = spin_end * (1 - throw) + np.array((246, 177)) * throw
            control_a = start + (18, -20 * (1 - throw))
            control_b = end + (-24, -24 * math.sin(math.pi * throw))
            wave = 3 * math.sin(math.pi * throw)
        elif i <= 55:
            end = np.array((246, 177))
            sag, wave = 8, 2
        elif i <= 75:
            recall = smooth((i - 55) / 20)
            end = np.array((246, 177)) * (1 - recall) + resting_end * recall
            sag = 14 + 10 * math.sin(math.pi * recall)
            wave = 1.5 + 5 * math.sin(math.pi * recall)
    delta = end - start
    if control_a is None:
        control_a = start + delta * 0.28 + (0, sag)
        control_b = start + delta * 0.72 + (0, sag)
    t = np.linspace(0, 1, 65)[:, None]
    points = (
        (1 - t) ** 3 * start
        + 3 * (1 - t) ** 2 * t * control_a
        + 3 * (1 - t) * t**2 * control_b
        + t**3 * end
    )
    points[:, 1] += (
        wave * np.sin(math.pi * t[:, 0]) * np.sin(t[:, 0] * math.tau * 2 - i * 0.6)
    )
    return points


def render_actor(actor, q, clip="idle", i=0):
    if actor == "chain_reaper":
        body = Image.fromarray(draw_chain_body(q))
        f = Canvas(
            size=space.size,
            style=Style(rim=palette.RIM, rim_strength=0.2, outline=palette.OUTLINE),
        )
        points = chain_curve(q, clip, i)
        distances = np.concatenate(
            ([0], np.cumsum(np.linalg.norm(np.diff(points, axis=0), axis=1)))
        )
        links = max(6, round(distances[-1] / 4))
        for n in range(links + 1):
            at = distances[-1] * n / links
            point = tuple(np.interp(at, distances, points[:, axis]) for axis in (0, 1))
            tangent = [
                np.interp(at + 0.5, distances, points[:, axis])
                - np.interp(at - 0.5, distances, points[:, axis])
                for axis in (0, 1)
            ]
            angle = math.atan2(tangent[1], tangent[0])
            f.ellipse(
                point,
                (2, 1.15),
                HARDWARE,
                rotation=angle,
                group="chain",
                lines=False,
                outline=False,
            )
            f.ellipse(
                point,
                (0.8, 0.35),
                VOID,
                rotation=angle,
                group="chain_hole",
                lines=False,
                outline=False,
            )
        end = points[-1]
        angle = math.atan2(*(end - points[-2])[::-1])
        ca, sa = math.cos(angle), math.sin(angle)
        hook = [
            (end[0] + ca * u - sa * v, end[1] + sa * u + ca * v)
            for u, v in (
                (0, -5),
                (7, -8),
                (14, -6),
                (18, -1),
                (13, -1),
                (10, -3),
                (8, 1),
                (3, 7),
                (-1, 5),
                (3, 0),
            )
        ]
        f.polygon(hook, JADE_FLAT, group="sickle", lines=False, outline=False)
        shot = Image.alpha_composite(body, Image.fromarray(as_pixels(f.render())[0]))
        return np.asarray(shot), replace(
            q, hand=(end[0] - ca * 4, end[1] - sa * 4), blade=angle
        )
    if actor == "hooded_warden":
        return draw_caster_or_stilt(actor, q), replace(
            q, hand=(q.hand[0] + 4, q.hand[1] - 20), blade=-math.pi / 2
        )
    if actor == "reed_stilt":
        return draw_caster_or_stilt(actor, q), q
    if actor == "crimson_duelist":
        return draw(q, "duelist"), q
    shot = Image.fromarray(draw(q, "marsh_boss"))
    scale = 1.25
    anchor = (108, FLOOR)
    inverse = (
        1 / scale,
        0,
        anchor[0] * (1 - 1 / scale),
        0,
        1 / scale,
        anchor[1] * (1 - 1 / scale),
    )
    shot = shot.transform(
        (CELL, CELL), Image.Transform.AFFINE, inverse, resample=Image.Resampling.NEAREST
    )
    metadata = {}
    for name in ("hip", "chest", "hand", "rear_foot", "front_foot"):
        point = getattr(q, name)
        metadata[name] = tuple(a + (v - a) * scale for a, v in zip(anchor, point))
    return np.asarray(shot), replace(q, **metadata)


def effect_frame(actor, clip, i):
    if clip == "attack":
        if actor == "chain_reaper":
            if 10 <= i <= 39:
                return 3 + (i - 10) * 18 / 29
            return 23 + i - 44 if i >= 44 else None
        if actor == "wetlands_boss" and i >= 35:
            return 3 + (i - 35) * 18 / 8 if i <= 43 else 23 + i - 45
        return i
    if clip == "parry":
        return 3 + i * 18 / 12 if i <= 12 else 23 + i - 14
    if clip == "roll_attack":
        return 3 + i * 18 / 19 if i <= 19 else 23 + i - 22
    return None


def preview(names):
    out = OUT / "chapter-three"
    out.mkdir(parents=True, exist_ok=True)
    palette.use_cell(CELL)
    stills = {}
    actors = [name for name in names if name in ACTORS] or list(ACTORS)
    wanted = [name for name in names if name not in ACTORS]
    for actor in actors:
        title = ACTORS[actor]
        sequences = [
            ("idle", 18),
            ("walk", 20),
            ("attack", {"wetlands_boss": 90, "chain_reaper": 84}.get(actor, 66)),
        ]
        if actor == "crimson_duelist":
            sequences.append(("parry", 34))
        elif actor == "reed_stilt":
            sequences.append(("jump", 42))
        elif actor == "wetlands_boss":
            sequences.append(("roll_attack", 48))
        if wanted:
            sequences = [(clip, count) for clip, count in sequences if clip in wanted]
        if not sequences:
            continue
        frames = []
        for clip, count in sequences:
            for i in range(count):
                step = (
                    int(i * 20 / 30)
                    if clip == "idle"
                    else int(i * 24 / 30)
                    if clip == "walk"
                    else i
                )
                q = actor_pose(actor, clip, step)
                shot, metadata = render_actor(actor, q, clip, i)
                length, half = {
                    "crimson_duelist": (88, 10),
                    "hooded_warden": (6, 5),
                    "reed_stilt": (23, 5),
                    "wetlands_boss": (110, 14),
                    "chain_reaper": (18, 7),
                }[actor]
                image = energy_frame(
                    metadata,
                    i / max(1, count - 1),
                    effect_frame(actor, clip, i),
                    shot=shot,
                    weapon_length=length,
                    weapon_half=half,
                )
                tile = image.crop((25, 0, CELL, 230)).resize(
                    (885, 690), Image.Resampling.NEAREST
                )
                ImageDraw.Draw(tile).text(
                    (20, 20),
                    f"{title} / {clip.upper().replace('_', ' ')}",
                    fill=(180, 203, 190),
                )
                if i == 0 and clip == "idle":
                    tile.save(out / f"{actor}.png")
                    stills[actor] = image.crop((35, 75, 315, 230))
                if clip == "attack" and i in (18, 23, 27, 35, 44, 45):
                    tile.save(out / f"{actor}_{i}.png")
                frames.append(np.asarray(tile))
        save_gif(out / f"{actor}.gif", frames, 30)
        print(out / f"{actor}.gif", flush=True)
    if len(stills) >= 4:
        lineup = Image.new("RGB", (280 * len(stills), 175), BG)
        for n, (actor, image) in enumerate(stills.items()):
            lineup.paste(image, (n * 280, 20))
            ImageDraw.Draw(lineup).text(
                (n * 280 + 10, 5), ACTORS[actor], fill=(180, 203, 190)
            )
        lineup.resize((560 * len(stills), 350), Image.Resampling.NEAREST).save(
            out / "lineup.png"
        )
