"""Export the approved four Marsh enemies and their transparent energy.

Writes game sheets, their Rust catalog, and target/marsh-concepts/game-manifest.json.
"""

import json
import math
import re
import subprocess
from dataclasses import replace

import numpy as np
from PIL import Image, ImageDraw

from art.motion import smooth

from . import palette
from .chapter_three_rework import (
    ACTORS,
    CELL,
    actor_pose,
    effect_frame,
    render_actor,
    resting,
)
from .ninja_energy_preview import energy_frame
from .ninja_experiment import FLOOR, OUT, blend
from .stronger_variants import export_variants

ROOT = OUT.parents[2]
ASSETS = ROOT / "src/assets"


def game_pose(actor, clip, i, count):
    idle = resting(actor)
    if clip in ("idle", "walk", "attack"):
        return actor_pose(actor, clip, i), clip, i, effect_frame(actor, clip, i)
    if clip == "guard":
        return actor_pose(actor, "parry", i), "parry", i, None
    if clip == "counter":
        return actor_pose(actor, "parry", i + 12), "parry", i + 12, 21 + i
    if clip == "guard_miss":
        return (
            blend(actor_pose(actor, "parry", 4), idle, smooth(i / (count - 1))),
            clip,
            i,
            None,
        )
    if clip in ("jump", "fall", "land"):
        tuck = 1 if clip == "fall" else smooth(max(0, (i - 2) / max(1, count - 3)))
        if clip == "land":
            squash = 7 * math.sin(math.pi * i / (count - 1))
            q = replace(
                idle,
                hip=(idle.hip[0], idle.hip[1] + squash),
                chest=(idle.chest[0] + 2, idle.chest[1] + squash),
                hand=(idle.hand[0] + 2, idle.hand[1] + squash),
            )
        else:
            gather = 5 * max(0, 1 - i / 2) if clip == "jump" else 0
            q = replace(
                idle,
                hip=(idle.hip[0], idle.hip[1] + gather - tuck),
                chest=(idle.chest[0] + 3, idle.chest[1] + gather - tuck),
                hand=(idle.hand[0] + 3, idle.hand[1] + gather - tuck),
                rear_foot=(idle.rear_foot[0] + 3, 216 - 12 * tuck),
                front_foot=(idle.front_foot[0] - 3, 216 - 8 * tuck),
                rear_foot_angle=0.6 * tuck,
                front_foot_angle=0.4 * tuck,
            )
        return q, clip, i, None
    t = smooth(i / (count - 1))
    if clip == "hurt":
        q = replace(
            idle,
            hip=(idle.hip[0] - 2 * (1 - t), idle.hip[1] + 2 * (1 - t)),
            chest=(idle.chest[0] - 6 * (1 - t), idle.chest[1] + 2 * (1 - t)),
            hand=(idle.hand[0] - 8 * (1 - t), idle.hand[1]),
        )
    else:
        chest_y = (
            191 if actor == "chain_reaper" else 194 if actor == "hooded_warden" else 202
        )
        fallen = replace(
            idle,
            hip=(113, 207),
            chest=(127, chest_y),
            hand=(146, 208),
            blade=0.06,
            rear_foot=(96, 216),
            front_foot=(131, 216),
        )
        q = blend(idle, fallen, t)
    return q, clip, i, None


def frames_for(actor, clip, count):
    result = []
    for i in range(count):
        q, source_clip, step, effect = game_pose(actor, clip, i, count)
        shot, metadata = render_actor(actor, q, source_clip, step)
        length, half = {
            "crimson_duelist": (88, 10),
            "hooded_warden": (6, 5),
            "reed_stilt": (23, 5),
            "chain_reaper": (18, 7),
        }[actor]
        image = energy_frame(
            metadata,
            i / max(1, count - 1),
            effect,
            shot=shot,
            weapon_length=length,
            weapon_half=half,
            transparent=True,
        )
        if clip == "dead":
            fade = max(0.05, 1 - max(0, i / (count - 1) - 0.6) / 0.4)
            image.putalpha(
                image.getchannel("A").point(lambda a, fade=fade: round(a * fade))
            )
        result.append(image)
    return result


def write_spell_sheets(output=ASSETS):
    out = output / "effects/marsh"
    out.mkdir(parents=True, exist_ok=True)
    specs = []
    for name, count, side in (
        ("marsh_orb", 12, 20),
        ("marsh_orb_burst", 10, 28),
        ("marsh_spirit", 24, 64),
    ):
        frames = []
        for i in range(count):
            image = Image.new("RGBA", (side, side))
            pen = ImageDraw.Draw(image)
            t = i / (count - 1)
            if name == "marsh_orb":
                r = 5 + 0.6 * math.sin(math.tau * t)
                for extra, alpha in ((4, 15), (2, 45), (0, 220)):
                    pen.ellipse(
                        (
                            10 - r - extra,
                            10 - r - extra,
                            10 + r + extra,
                            10 + r + extra,
                        ),
                        fill=(56, 204, 183, alpha),
                    )
                pen.ellipse((7, 6, 10, 9), fill=(173, 241, 220, 230))
            elif name == "marsh_orb_burst":
                r = 3 + t * 9
                pen.ellipse(
                    (14 - r, 14 - r, 14 + r, 14 + r),
                    outline=(78, 220, 192, round(220 * (1 - t))),
                    width=2,
                )
            elif i < 8:
                r = 5 + t * 35
                pen.ellipse(
                    (32 - r, 59 - r * 0.14, 32 + r, 59 + r * 0.14),
                    outline=(56, 204, 183, 80 + i * 15),
                    width=2,
                )
            else:
                rise = min(1, (i - 7) / 4)
                height = 50 * rise
                width = 8 + 4 * math.sin(i * 0.7)
                alpha = round(220 * min(1, (count - i) / 5))
                pen.polygon(
                    [
                        (32 - width, 61),
                        (26, 61 - height * 0.55),
                        (29, 61 - height),
                        (35, 57 - height),
                        (39, 61 - height * 0.5),
                        (32 + width, 61),
                    ],
                    fill=(56, 204, 183, alpha),
                )
                pen.line(
                    [(32, 58), (32, 63 - height)], fill=(144, 237, 211, alpha), width=3
                )
            frames.append(image)
        sheet = Image.new("RGBA", (side * count, side))
        for i, image in enumerate(frames):
            sheet.paste(image, (i * side, 0))
        sheet.save(out / f"{name}.png")
        specs.append((name, side, count, 24))
    return specs


def export(output=ASSETS, update_catalogs=False):
    palette.use_cell(CELL)
    catalog, manifest = [], {}
    for actor in ACTORS:
        clips = {
            "idle": (40, 20),
            "walk": (16, 24),
            "attack": (84 if actor == "chain_reaper" else 66, 30),
            "jump": (12, 30),
            "fall": (8, 30),
            "land": (12, 30),
            "hurt": (6, 24),
            "dead": (24, 30),
        }
        if actor == "crimson_duelist":
            clips.update(guard=(5, 30), counter=(22, 30), guard_miss=(10, 30))
        shots = {
            clip: frames_for(actor, clip, count) for clip, (count, _) in clips.items()
        }
        union = np.zeros((CELL, CELL), dtype=bool)
        for frames in shots.values():
            for image in frames:
                union |= np.asarray(image)[..., 3] > 2
        top = int(np.nonzero(union.any(axis=1))[0].min()) - 2
        height = FLOOR + 1 - top
        folder = output / "enemies" / actor
        folder.mkdir(parents=True, exist_ok=True)
        # Clear only superseded sheets in these four owned output directories.
        for old in folder.glob("*.png"):
            if old.stem not in clips:
                old.unlink()
        records = []
        for clip, frames in shots.items():
            used = np.zeros(CELL, dtype=bool)
            for image in frames:
                used |= (np.asarray(image)[..., 3] > 2).any(axis=0)
            columns = np.nonzero(used)[0]
            half = max(108 - int(columns.min()), int(columns.max()) + 1 - 108) + 2
            width = half * 2
            per_row = min(len(frames), 16384 // width)
            sheet = Image.new(
                "RGBA", (width * per_row, height * math.ceil(len(frames) / per_row))
            )
            for n, image in enumerate(frames):
                cell = image.crop((108 - half, top, 108 + half, FLOOR + 1))
                sheet.paste(cell, ((n % per_row) * width, (n // per_row) * height))
            sheet.save(folder / f"{clip}.png")
            records.append((clip, width, len(frames), clips[clip][1]))
        idle = resting(actor)
        raw, _ = render_actor(actor, idle)
        physical_top = int(np.nonzero((raw[..., 3] > 0).any(axis=1))[0].min())
        head_x, head_y, head_size = {
            "crimson_duelist": (113, 141, 18),
            "hooded_warden": (106, 146, 20),
            "reed_stilt": (124, 139, 26),
            "chain_reaper": (119, 166, 18),
        }[actor]
        idle_half = records[0][1] // 2
        manifest[actor] = {
            "sprite": {
                "scale": 48 / 68,
                "top_padding_px": physical_top - top,
                "bottom_padding_px": 0,
                "origin_above_feet_px": 34,
            },
            "head_px": {
                "x": head_x - 108 + idle_half,
                "y": head_y - top,
                "size": head_size,
            },
        }
        catalog.append((actor, height, records))
        print(f"{actor}: {len(records)} clips, height {height}", flush=True)
    spells = write_spell_sheets(output)
    manifest_path = OUT.parent / "game-manifest.json"
    manifest_path.parent.mkdir(parents=True, exist_ok=True)
    manifest_path.write_text(json.dumps(manifest, indent=2) + "\n")
    export_variants(output, update_catalogs=update_catalogs)
    if not update_catalogs:
        return manifest
    data_path = output / "enemies/enemy_types.yaml"
    data = data_path.read_text()
    for actor, metadata in manifest.items():
        match = re.search(rf"(?ms)^  {actor}:\n.*?(?=^  \w+:|\Z)", data)
        if match is None:
            raise ValueError(f"missing game profile for {actor}")
        block = match.group()
        for field, value in metadata.items():
            block = re.sub(
                rf"(?m)^    {field}:.*$", f"    {field}: {json.dumps(value)}", block
            )
        data = data[: match.start()] + block + data[match.end() :]
    data_path.write_text(data)
    lines = [
        "// Generated by art/marsh/chapter_three_export.py.",
        "use super::super::{SpriteSheetSpec, UVec2};",
        "",
        "pub(super) fn sprites() -> Vec<SpriteSheetSpec> {",
        "    type Clips = &'static [(&'static str, u32, usize, f32)];",
        "    let actors: &[(&str, u32, Clips)] = &[",
    ]
    for actor, height, records in catalog:
        lines += [f'        ("{actor}", {height}, &[']
        lines += [
            f'            ("{clip}", {width}, {count}, {fps:.1f}),'
            for clip, width, count, fps in records
        ]
        lines += ["        ]),"]
    lines += [
        "    ];",
        "    let mut sheets = actors.iter().flat_map(|&(enemy, height, clips)| {",
        '        ["", "dark_"].into_iter().flat_map(move |prefix| clips.iter().map(move |&(clip, width, frames, fps)| SpriteSheetSpec {',
        '            key: format!("{prefix}{enemy}_{clip}"),',
        '            path: format!("enemies/{prefix}{enemy}/{clip}.png"),',
        "            frame_width: width, frame_height: height, frames, fps,",
        "            first_cell: UVec2::ZERO,",
        "        }))",
        "    }).collect::<Vec<_>>();",
        "    // Legacy guardian retained as the temporary Chapter 3 boss.",
        "    for (clip, frames, fps) in [",
        '        ("idle", 14, 10.0), ("walk", 14, 12.0), ("attack", 10, 12.0),',
        '        ("roll_attack", 14, 14.0), ("hurt", 1, 8.0), ("dead", 33, 14.0),',
        "    ] {",
        "        sheets.push(SpriteSheetSpec {",
        '            key: format!("wetlands_boss_{clip}"),',
        '            path: format!("enemies/wetlands_boss/{clip}.png"),',
        "            frame_width: 236, frame_height: 87, frames, fps, first_cell: UVec2::ZERO,",
        "        });",
        "    }",
    ]
    lines += ["    for (name, side, frames) in ["]
    lines += [
        f'        ("{name}", {side}, {count}),' for name, side, count, _ in spells
    ]
    lines += [
        "    ] {",
        '        for prefix in ["", "crimson_"] {',
        "            sheets.push(SpriteSheetSpec {",
        '                key: format!("{prefix}{name}"),',
        '                path: format!("effects/marsh/{prefix}{name}.png"),',
        "                frame_width: side, frame_height: side, frames, fps: 24.0,",
        "                first_cell: UVec2::ZERO,",
        "            });",
        "        }",
        "    }",
    ]
    lines += ["    sheets", "}", ""]
    catalog_path = ROOT / "src/game/assets/marsh_sheets.rs"
    catalog_path.write_text("\n".join(lines))
    subprocess.run(["rustfmt", "--edition", "2024", str(catalog_path)], check=True)
