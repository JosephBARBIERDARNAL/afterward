"""Render the Drowned Bell's sheets for the game, from its rig.

Writes one sheet per clip into `src/assets/enemies/drowned_bell/<clip>.png`,
a row of cells with the body standing on the middle of each, and prints the
lines `src/game/assets/boss_sheets.rs` and `enemies/enemy_types.yaml` must
give. Every clip is authored at the pace it is played, so a frame of the rig
is a frame of the sheet.

Every clip shares one cell, as wide as the widest of them needs: the rows
kept and `bottom_padding_px` are read off the idle sheet by the game and
never looked at again when the clip changes.
"""

from __future__ import annotations

from pathlib import Path

import numpy as np
from PIL import Image

from art.pixels import as_pixels

from . import drowned_bell as rig
from . import palette

TYPE_ID = "drowned_bell"
# A world unit is 48 px and the art is drawn at the hero's 68.
SCALE = 48.0 / palette.PX_PER_H


def export(output: Path):
    palette.use_cell(rig.CELL)
    shots = {
        clip: [as_pixels(rig.draw(rig.pose_at(clip, i)).render()) for i in range(n)]
        for clip, (n, _, _) in rig.CLIPS.items()
    }
    ink = np.zeros((rig.CELL, rig.CELL), dtype=bool)
    for frames in shots.values():
        for img, _ in frames:
            ink |= img[..., 3] > 0
    rows = np.nonzero(ink.any(axis=1))[0]
    cols = np.nonzero(ink.any(axis=0))[0]
    floor_row = int(round(rig.FLOOR))
    top = int(rows.min())
    mid = int(round(rig.MID))
    half = max(mid - int(cols.min()), int(cols.max()) + 1 - mid) + 2
    if half > min(mid, rig.CELL - mid):
        raise SystemExit(f"the Drowned Bell reaches {half} px from MID; grow CELL")
    cut = (slice(top, floor_row + 1), slice(mid - half, mid + half))
    output.mkdir(parents=True, exist_ok=True)
    lines = []
    for clip, frames in shots.items():
        sheet = np.concatenate([img[cut] for img, _ in frames], axis=1)
        Image.fromarray(sheet).save(output / f"{clip}.png")
        n, fps, _ = rig.CLIPS[clip]
        lines.append(f'        ("{clip}", {n}, {fps:.1f}),')
    hx, hy, hs = rig.HEAD_PX
    mx, my = rig.thrown_from()
    height = floor_row + 1 - top
    print(f"--- {TYPE_ID} ({rig.TITLE}, {rig.HEIGHT_H} H, cell {rig.CELL}) ---")
    print(f"boss_sheets.rs: frame {2 * half} x {height}")
    print("\n".join(lines))
    print("enemy_types.yaml:")
    print(
        f"    sprite: {{ scale: {SCALE:.7f}, top_padding_px: 0, "
        f"bottom_padding_px: 0, origin_above_feet_px: {round(height / 2)} }}"
    )
    print(f"    head_px: {{ x: {hx - (mid - half)}, y: {hy - top}, size: {hs} }}")
    print(f"    fling muzzle_h: {{ x_h: {mx:.2f}, y_h: {my:.2f} }}")
    print(f"    walk footsteps: {list(rig.FOOTFALLS)}")
