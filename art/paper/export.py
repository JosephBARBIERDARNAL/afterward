"""Render Chapter 6's paper bodies' sheets for the game, from their rigs.

Writes one sheet per clip into `src/assets/enemies/<type>/<clip>.png` — a row
of cells, the body standing on the middle of each — and the stronger type's
vermilion paper beside it in `vermilion_<type>/`, then prints the lines
`src/game/assets/paper_sheets.rs` and `enemies/enemy_types.yaml` must give.
It follows `art/dunes/export.py`: a frame of the source is a frame of the
sheet, every clip of a body keeps the rows kept over all of its clips, and a
clip's cell is only as wide as that clip needs.

The rigs draw on cells of different sizes but all at the hero's 68 px to the
H. `MID` (the column the body stands on) and the head square the off-screen
marker shows are read off each idle, in `BODIES`. The Inkwing's ink glob is
written to `effects/paper/ink_shot.png`.
"""

from __future__ import annotations

import importlib
from pathlib import Path

import numpy as np
from PIL import Image

from art.pixels import as_pixels

ROOT = Path(__file__).resolve().parents[2]
ASSETS = ROOT / "src" / "assets"
PX_PER_H = 68.0
BODIES = {
    "a_inkclaw": ("inkclaw", 82, (92, 140, 30)),
    "b_scribe": ("scribe", 100, (86, 111, 28)),
    "c_inkwing": ("inkwing", 76, (95, 40, 26)),
}
TYPES = {name: body[0] for name, body in BODIES.items()}
# Keep the original cells and anchors when the outline changes.
CELL_WIDTHS = {
    "a_inkclaw": {"dead": 160},
    "b_scribe": {"hurt": 116},
    "c_inkwing": {"idle": 108, "walk": 112, "hurt": 106, "dead": 130},
}
SCALE = 48.0 / PX_PER_H
# The stronger types fold the same bodies out of vermilion paper: every
# paper tone keeps its place on a red ramp, and the black outline, creases
# and ink stay as they are.
DEEP = np.array([0x86, 0x1C, 0x18], dtype=np.float64)
LIGHT = np.array([0xF4, 0x6E, 0x52], dtype=np.float64)
INK_LEVEL = 0.32


def vermilion(img: np.ndarray) -> np.ndarray:
    rgb = img[..., :3].astype(np.float64) / 255.0
    lum = rgb @ np.array([0.299, 0.587, 0.114])
    paper = (lum > INK_LEVEL) & (img[..., 3] > 0)
    t = np.clip((lum - INK_LEVEL) / (1.0 - INK_LEVEL), 0.0, 1.0)[..., None]
    red = DEEP + (LIGHT - DEEP) * t
    out = img.copy()
    out[..., :3] = np.where(paper[..., None], np.round(red), img[..., :3]).astype(
        np.uint8
    )
    return out


def export(names, output=ASSETS):
    enemies = Path(output) / "enemies"
    for name in names:
        type_id, mid, (hx, hy, hs) = BODIES[name]
        mod = importlib.import_module("." + name, __package__)
        shots = {
            clip: [
                as_pixels(mod.draw(mod.pose_at(clip, i)).render())[0] for i in range(n)
            ]
            for clip, (n, _, _) in mod.CLIPS.items()
            if clip != "shot"
        }
        ink = np.zeros((mod.CELL, mod.CELL), dtype=bool)
        for frames in shots.values():
            for img in frames:
                ink |= img[..., 3] > 0
        rows = np.nonzero(ink.any(axis=1))[0]
        floor_row = int(round(mod.FLOOR))
        top = int(rows.min()) - (name == "c_inkwing")
        bottom = max(0, floor_row - int(rows.max()))
        idle_ink = np.zeros((mod.CELL, mod.CELL), dtype=bool)
        for img in shots["idle"]:
            idle_ink |= img[..., 3] > 0
        idle_top = int(np.nonzero(idle_ink.any(axis=1))[0].min())
        out = enemies / type_id
        out.mkdir(parents=True, exist_ok=True)
        stronger = enemies / f"vermilion_{type_id}"
        stronger.mkdir(parents=True, exist_ok=True)
        lines = []
        widths = {}
        for clip, frames in shots.items():
            cols = np.zeros(mod.CELL, dtype=bool)
            for img in frames:
                cols |= (img[..., 3] > 0).any(axis=0)
            used = np.nonzero(cols)[0]
            half = max(mid - int(used.min()), int(used.max()) + 1 - mid) + 2
            half = max(half, CELL_WIDTHS.get(name, {}).get(clip, 0) // 2)
            pad = max(0, half - min(mid, mod.CELL - mid))
            cut = (slice(top, floor_row + 1), slice(pad + mid - half, pad + mid + half))
            cells = [np.pad(img, ((0, 0), (pad, pad), (0, 0)))[cut] for img in frames]
            Image.fromarray(np.concatenate(cells, axis=1)).save(out / f"{clip}.png")
            Image.fromarray(np.concatenate([vermilion(c) for c in cells], axis=1)).save(
                stronger / f"{clip}.png"
            )
            n, fps, _ = mod.CLIPS[clip]
            widths[clip] = 2 * half
            lines.append(f'                ("{clip}", {2 * half}, {n}, {fps:g}),')
            if 2 * half * n > 16384:
                print(
                    f"    WARNING: {clip} is {2 * half * n} px wide; a GPU may refuse it"
                )
        idle_half = widths["idle"] // 2
        print(f"--- {type_id} ({mod.TITLE}, {mod.HEIGHT_H} H, cell {mod.CELL}) ---")
        print("paper_sheets.rs:")
        print(f"            {floor_row + 1 - top},")
        print("\n".join(lines))
        print("enemy_types.yaml:")
        print(
            f"    sprite: {{ scale: {SCALE:.7f}, top_padding_px: {idle_top - top}, "
            f"bottom_padding_px: {bottom}, origin_above_feet_px: "
            f"{round((floor_row - idle_top) / 2)} }}"
        )
        print(
            f"    head_px: {{ x: {hx - (mid - idle_half)}, y: {hy - top}, size: {hs} }}"
        )
        print()
        if "shot" in mod.CLIPS:
            n = mod.CLIPS["shot"][0]
            glob = [
                as_pixels(mod.draw(mod.pose_at("shot", i)).render())[0]
                for i in range(n)
            ]
            effects = Path(output) / "effects" / "paper"
            effects.mkdir(parents=True, exist_ok=True)
            Image.fromarray(np.concatenate(glob, axis=1)).save(effects / "ink_shot.png")
            print(f"ink_shot: {mod.SHOT_CELL} px, {n} frames")
