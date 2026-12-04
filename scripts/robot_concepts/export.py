"""Render the chapter 1 robots' sheets for the game, from their rigs.

    just robot-export

Writes one sheet per clip into `src/assets/enemies/<type>/<clip>.png` for
each robot and its dark variant (a row of cells, the body standing on the
middle of each) and prints the lines `src/game/assets/enemy_sheets.rs` and
`enemies/enemy_types.yaml` must give.

Every clip is authored at the pace it is played, so a frame of the source is
a frame of the sheet: no resampling. The rows kept are the same for every
clip of a robot, because the game reads `top_padding_px` off the idle sheet
when it spawns and never looks again; widths are per clip, because the
sprite is anchored on the middle of its frame and so may be as wide as that
clip needs.

The dark robots are the same bodies recoloured: the chassis taken down to a
violet near-black, the warm paint turned a cold magenta, and the lights (the
lens, the coils, the flash) left as bright as they were, so they are what
the eye finds.
"""

from __future__ import annotations

import colorsys
import importlib
import sys
from pathlib import Path

import numpy as np
from PIL import Image

import palette
from palette import PX_PER_H

ROOT = Path(__file__).resolve().parents[2]
ASSETS = ROOT / "src" / "assets" / "enemies"
# rig -> the enemy types drawn from it
ROBOTS = {
    "cutter": "blade_unit",
    "riveter": "rifle_unit",
    "hauler": "heavy_unit",
}
# A world unit is 48 px and the art is drawn at the hero's 68, so a source
# pixel is drawn at this many world units.
SCALE = 48.0 / PX_PER_H

# The dark chassis: how dark it goes, and the violet it leans into.
CHASSIS_VALUE = 0.72
CHASSIS_TINT = (0.62, 0.50, 1.0)
CHASSIS_TINT_MIX = 0.5
PAINT_HUE = 300 / 360
PAINT_VALUE = 0.85


def darker(rgb: np.ndarray, lit: np.ndarray) -> np.ndarray:
    """A sheet's pixels as the dark robot's: every pixel not lit."""
    out = rgb.copy()
    flat = rgb.reshape(-1, 3) / 255.0
    keep = lit.reshape(-1)
    res = out.reshape(-1, 3)
    for n, (r, g, b) in enumerate(flat):
        if keep[n]:
            continue
        h, s, v = colorsys.rgb_to_hsv(r, g, b)
        if 20 / 360 <= h <= 75 / 360 and s > 0.4:
            mixed = colorsys.hsv_to_rgb(PAINT_HUE, s * 0.8, v * PAINT_VALUE)
        else:
            level = v * CHASSIS_VALUE
            grey = [level * c for c in CHASSIS_TINT]
            plain = colorsys.hsv_to_rgb(h, s, level)
            mixed = [t * CHASSIS_TINT_MIX + k * (1 - CHASSIS_TINT_MIX) for t, k in zip(grey, plain)]
        res[n] = [round(c * 255) for c in mixed]
    return out


def render(mod, clip):
    palette.use_cell(mod.CELL)
    return [mod.draw(mod.pose_at(clip, i)).finish() for i in range(mod.CLIPS[clip][0])]


def main(names):
    for name in names:
        mod = importlib.import_module(name)
        kind = ROBOTS[name]
        shots = {clip: render(mod, clip) for clip in mod.CLIPS}
        ink = np.zeros((mod.CELL, mod.CELL), dtype=bool)
        for frames in shots.values():
            for img, _ in frames:
                ink |= img[..., 3] > 0
        rows = np.nonzero(ink.any(axis=1))[0]
        floor_row = int(mod.FLOOR)  # the bottom row, the feet on it
        top = int(rows.min())
        mid = int(round(mod.MID))
        lines = []
        for clip, frames in shots.items():
            cols = np.zeros(mod.CELL, dtype=bool)
            for img, _ in frames:
                cols |= (img[..., 3] > 0).any(axis=0)
            used = np.nonzero(cols)[0]
            half = max(mid - int(used.min()), int(used.max()) + 1 - mid) + 2
            half = min(half, mid, mod.CELL - mid)
            cells = [img[top : floor_row + 1, mid - half : mid + half] for img, _ in frames]
            lit = [em[top : floor_row + 1, mid - half : mid + half] for _, em in frames]
            sheet = np.concatenate(cells, axis=1)
            glow = np.concatenate(lit, axis=1)
            for type_id, art in ((kind, sheet), (f"dark_{kind}", None)):
                if art is None:
                    art = sheet.copy()
                    art[..., :3] = darker(sheet[..., :3], glow | (sheet[..., 3] == 0))
                out = ASSETS / type_id
                out.mkdir(parents=True, exist_ok=True)
                Image.fromarray(art).save(out / f"{clip}.png")
            n, fps, _ = mod.CLIPS[clip]
            lines.append(f'                ("{clip}", {2 * half}, {n}, {fps:g}),')
        hx, hy, hs = mod.HEAD_PX
        idle_half = Image.open(ASSETS / kind / "idle.png").width // mod.CLIPS["idle"][0] // 2
        print(f"--- {kind} and dark_{kind} ({mod.TITLE}, {mod.HEIGHT_H} H) ---")
        print(f"        frame_height: {floor_row + 1 - top},")
        print("\n".join(lines))
        print(
            f"    sprite: {{ scale: {SCALE:.7f}, top_padding_px: 0, "
            f"bottom_padding_px: 0, origin_above_feet_px: "
            f"{round((floor_row - top) / 2)} }}"
        )
        print(f"    head_px: {{ x: {hx - (mid - idle_half)}, y: {hy - top}, size: {hs} }}")
        print()


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:] or list(ROBOTS)))
