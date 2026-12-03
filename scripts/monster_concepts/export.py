"""Render the monsters' sheets for the game, from their rigs.

    just monster-export

Writes one sheet per clip into `src/assets/enemies/<monster>/<clip>.png` (a
row of cells, the body standing on the middle of each) and prints the lines
`src/game/assets/monster_sheets.rs` and `enemies/enemy_types.yaml` must
give.

Every clip is authored at the pace it is played, so a frame of the source is
a frame of the sheet: no resampling. A looping clip's frames are its phase
over `[0, 1)`, so the last one is never the first again and none is dropped.

Two things are the same for every clip of a monster and so are worked out
over all of them at once: the rows kept, because the game reads
`top_padding_px` off the idle sheet and never looks again when the clip
changes, and `bottom_padding_px`, which is the gap the mad ghost hangs
above the floor on. Widths are per clip, because the sprite is anchored on
the middle of its frame and so may be as wide as that clip needs: the
abomination's lash reaches 2.3 H and its idle does not.
"""

from __future__ import annotations

import importlib
import sys
from pathlib import Path

import numpy as np
from PIL import Image

import palette
from palette import PX_PER_H

ROOT = Path(__file__).resolve().parents[2]
ASSETS = ROOT / "src" / "assets" / "enemies"
MONSTERS = ["abomination", "mage", "catto", "mad_ghost"]
# A world unit is 48 px and the art is drawn at the hero's 68, so a source
# pixel is drawn at this many world units.
SCALE = 48.0 / PX_PER_H


def render(mod, clip):
    palette.use_cell(mod.CELL)
    return [mod.draw(mod.pose_at(clip, i)).finish()[0] for i in range(mod.CLIPS[clip][0])]


def main(names):
    for name in names:
        mod = importlib.import_module(name)
        shots = {clip: render(mod, clip) for clip in mod.CLIPS}
        ink = np.zeros((mod.CELL, mod.CELL), dtype=bool)
        for frames in shots.values():
            for img in frames:
                ink |= img[..., 3] > 0
        # The rows kept run from the highest ink of any clip down to the
        # floor, which is not the bottom of the cell: a cell is as tall as it
        # is wide, and the abomination's is three times the animal so its
        # lash has room. What is left under the ink is the gap the mad ghost
        # hangs above the ground on.
        rows = np.nonzero(ink.any(axis=1))[0]
        floor_row = int(round(mod.FLOOR))
        top, bottom = int(rows.min()), max(0, floor_row - int(rows.max()))
        out = ASSETS / name
        out.mkdir(parents=True, exist_ok=True)
        mid = int(round(mod.MID))
        lines = []
        for clip, frames in shots.items():
            cols = np.zeros(mod.CELL, dtype=bool)
            for img in frames:
                cols |= (img[..., 3] > 0).any(axis=0)
            used = np.nonzero(cols)[0]
            half = max(mid - int(used.min()), int(used.max()) + 1 - mid) + 2
            half = min(half, mid, mod.CELL - mid)
            cells = [img[top : floor_row + 1, mid - half : mid + half] for img in frames]
            Image.fromarray(np.concatenate(cells, axis=1)).save(out / f"{clip}.png")
            n, fps, _ = mod.CLIPS[clip]
            lines.append(f'            ("{clip}", {2 * half}, {n}, {fps:g}),')
        hx, hy, hs = mod.HEAD_PX
        idle_half = Image.open(out / "idle.png").width // mod.CLIPS["idle"][0] // 2
        print(f"--- {name} ({mod.TITLE}, {mod.HEIGHT_H} H, cell {mod.CELL}) ---")
        print("\n".join(lines))
        print(f"        frame_height: {floor_row + 1 - top},")
        print(
            f"    sprite: {{ scale: {SCALE:.7f}, top_padding_px: 0, "
            f"bottom_padding_px: {bottom}, origin_above_feet_px: "
            f"{round((floor_row - top - bottom) / 2)} }}"
        )
        print(f"    head_px: {{ x: {hx - (mid - idle_half)}, y: {hy - top}, size: {hs} }}")
        print()


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:] or MONSTERS))
