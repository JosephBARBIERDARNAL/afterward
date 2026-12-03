"""Look at the Stoker's moves.

    just foreman-moves [clip...]

Writes `<clip>.gif` (3x, on the room's dark, with the game's bloom) and
`<clip>_grid.png` (every frame side by side, 2x) into
target/foreman-concepts/moves/, and `sheet.png`, a column of one telling
frame from each clip. The grid is the one to read: a move is right when its
wind-up and its follow-through are legible as stills.
"""

from __future__ import annotations

import sys
from pathlib import Path

import numpy as np
from PIL import Image

import palette
from palette import BOSS_CELL

palette.use_cell(BOSS_CELL)

import d_moves  # noqa: E402
import d_rig  # noqa: E402
from render import bloom_over, save_gif  # noqa: E402

OUT = Path(__file__).resolve().parents[2] / "target" / "foreman-concepts" / "moves"
BG = np.array([18, 20, 36], dtype=np.float64)
# The frame each clip is shown by in sheet.png: the one that carries it.
TELLING = {"ram": 9, "pull": 10, "volley": 6, "land": 2, "buff": 8, "dead": 18}


def frames_of(name: str):
    out = []
    for i in range(int(d_moves.LENGTHS[name]) + 1):
        pose, t, fx = d_moves.clip_frame(name, i)
        out.append(d_rig.draw(pose, t, fx).finish())
    return out


def main(names):
    OUT.mkdir(parents=True, exist_ok=True)
    telling = []
    for name in names:
        frames = frames_of(name)
        y0, y1, x0, x1 = 30, BOSS_CELL, 10, BOSS_CELL - 10
        bg3 = np.broadcast_to(BG, ((y1 - y0) * 3, (x1 - x0) * 3, 3))
        save_gif(
            OUT / f"{name}.gif",
            [bloom_over(i[y0:y1, x0:x1], e[y0:y1, x0:x1], bg3, 3) for i, e in frames],
            24,
        )
        bg2 = np.broadcast_to(BG, ((y1 - y0) * 2, (x1 - x0) * 2, 3))
        grid = np.concatenate(
            [bloom_over(i[y0:y1, x0:x1], e[y0:y1, x0:x1], bg2, 2) for i, e in frames], axis=1
        )
        Image.fromarray(grid).save(OUT / f"{name}_grid.png")
        k = min(TELLING.get(name, len(frames) // 2), len(frames) - 1)
        telling.append(bloom_over(frames[k][0][y0:y1, x0:x1], frames[k][1][y0:y1, x0:x1], bg2, 2))
        print(f"{OUT / name}.gif  ({len(frames)} frames)")
    if len(telling) > 1:
        Image.fromarray(np.concatenate(telling, axis=1)).save(OUT / "sheet.png")
        print(OUT / "sheet.png")


if __name__ == "__main__":
    main(sys.argv[1:] or list(d_moves.LENGTHS))
