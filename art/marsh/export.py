"""Render the Marsh bodies' sheets for the game, from their rigs.


Writes one sheet per clip into `src/assets/enemies/<type>/<clip>.png` — a row
of cells, the body standing on the middle of each — and prints the lines
`src/game/assets/marsh_sheets.rs` and `enemies/enemy_types.yaml` must give.

Every clip is authored at the pace it is played, so a frame of the source is
a frame of the sheet: no resampling. A looping clip's frames are its phase
over `[0, 1)`, so the last one is never the first again and none is dropped.

Two things are worked out over all of a body's clips at once, because the
game reads them off the idle sheet and never looks again when the clip
changes: the rows kept, and `bottom_padding_px`. The cell's width is the widest clip's, because the game
gives one frame size per enemy; every clip is drawn into that same box,
centred on the body.
"""

from __future__ import annotations

import importlib
from pathlib import Path

import numpy as np
from PIL import Image

from art.pixels import as_pixels

from . import palette
from .palette import PX_PER_H

ROOT = Path(__file__).resolve().parents[2]
ASSETS = ROOT / "src" / "assets" / "enemies"
# Which rig draws which of the chapter's enemy types.
TYPES = {
    "f_warden": "hooded_warden",
    "d_swordsman": "jade_swordsman",
    "e_duelist": "crimson_duelist",
    "b_stiltwalker": "reed_stilt",
}
# A world unit is 48 px and the art is drawn at the hero's 68, so a source
# pixel is drawn at this many world units.
SCALE = 48.0 / PX_PER_H


def export(names):
    for name in names:
        mod = importlib.import_module("." + name, __package__)
        type_id = TYPES[name]
        palette.use_cell(mod.CELL)
        shots = {
            clip: [as_pixels(mod.draw(mod.pose_at(clip, i)).render()) for i in range(n)]
            for clip, (n, _, _) in mod.CLIPS.items()
        }
        ink = np.zeros((mod.CELL, mod.CELL), dtype=bool)
        for frames in shots.values():
            for img, _ in frames:
                ink |= img[..., 3] > 0
        rows = np.nonzero(ink.any(axis=1))[0]
        floor_row = int(round(mod.FLOOR))
        top, bottom = int(rows.min()), max(0, floor_row - int(rows.max()))
        out = ASSETS / type_id
        out.mkdir(parents=True, exist_ok=True)
        mid = int(round(mod.MID))
        # A clip's cell is only as wide as that clip needs: the sprite is
        # anchored on the middle of its frame, so the lunge may have the room
        # to throw a blade a body-and-a-half while the idle keeps to its own
        # width. Every clip keeps the same height, because the game reads a
        # type's padding off the idle sheet when it spawns and never looks
        # again. One sheet per clip also keeps each texture inside what a GPU
        # will load: a wide cell times a long idle runs past 16k pixels.
        lines = []
        for clip, frames in shots.items():
            cols = np.zeros(mod.CELL, dtype=bool)
            for img, _ in frames:
                cols |= (img[..., 3] > 0).any(axis=0)
            used = np.nonzero(cols)[0]
            half = max(mid - int(used.min()), int(used.max()) + 1 - mid) + 2
            if half > min(mid, mod.CELL - mid):
                raise SystemExit(
                    f"{name}/{clip}: the frame is anchored on the middle of the cell, so "
                    f"it has to reach {half} px either side of MID={mid}, which a "
                    f"{mod.CELL} px cell cannot do. Put MID at the cell's centre and grow "
                    f"CELL to at least {2 * half}: ink runs from x={int(used.min())} to "
                    f"x={int(used.max())}."
                )
            cut = (slice(top, floor_row + 1), slice(mid - half, mid + half))
            sheet = np.concatenate([img[cut] for img, _ in frames], axis=1)
            Image.fromarray(sheet).save(out / f"{clip}.png")
            n, fps, _ = mod.CLIPS[clip]
            lines.append(f'                ("{clip}", {2 * half}, {n}, {fps:g}),')
            if 2 * half * n > 16384:
                print(
                    f"    WARNING: {clip} is {2 * half * n} px wide; a GPU may refuse it"
                )
        hx, hy, hs = mod.HEAD_PX
        idle_half = Image.open(out / "idle.png").width // mod.CLIPS["idle"][0] // 2
        print(f"--- {type_id} ({mod.TITLE}, {mod.HEIGHT_H} H, cell {mod.CELL}) ---")
        print("marsh_sheets.rs:")
        print(f"            {floor_row + 1 - top},")
        print("\n".join(lines))
        print("enemy_types.yaml:")
        print(
            f"    sprite: {{ scale: {SCALE:.7f}, top_padding_px: 0, "
            f"bottom_padding_px: {bottom}, origin_above_feet_px: "
            f"{round((floor_row - top - bottom) / 2)} }}"
        )
        print(
            f"    head_px: {{ x: {hx - (mid - idle_half)}, y: {hy - top}, size: {hs} }}"
        )
        print()
