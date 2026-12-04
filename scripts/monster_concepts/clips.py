"""Look at the monsters' moves.

    just monster-moves [monster...] [clip...]

For every clip of every monster asked for, writes into
`target/monster-concepts/moves/`: `<monster>_<clip>.gif`, played at the pace
the sheet will be read at, and `<monster>_<clip>.png`, a grid of every frame
with the one an attack lands on marked. A looping clip is shown looping; a
one-shot holds its last frame for a beat.
"""

from __future__ import annotations

import importlib
import sys
from pathlib import Path

import numpy as np
from PIL import Image

import palette
from render import bloom_over, save_gif

ROOT = Path(__file__).resolve().parents[2]
OUT = ROOT / "target" / "monster-concepts" / "moves"
MONSTERS = ["abomination", "mage", "catto", "mad_ghost"]
BG = np.array([18, 20, 36], dtype=np.float64)
MARK = np.array([110, 40, 60], dtype=np.float64)  # behind the frame it lands on


def render(mod, clip):
    palette.use_cell(mod.CELL)
    return [mod.draw(mod.pose_at(clip, i)).finish() for i in range(mod.CLIPS[clip][0])]


def main(args):
    monsters = [a for a in args if a in MONSTERS] or MONSTERS
    wanted = [a for a in args if a not in MONSTERS]
    OUT.mkdir(parents=True, exist_ok=True)
    for name in monsters:
        mod = importlib.import_module(name)
        for clip, (frames, fps, loops) in mod.CLIPS.items():
            if wanted and clip not in wanted:
                continue
            shots = render(mod, clip)
            cells = [
                bloom_over(img, em, np.broadcast_to(BG, (mod.CELL * 3, mod.CELL * 3, 3)), 3)
                for img, em in shots
            ]
            save_gif(OUT / f"{name}_{clip}.gif", cells if loops else cells + [cells[-1]] * 4, fps)
            grid(OUT / f"{name}_{clip}.png", shots, mod, clip)
            print(f"{OUT / name}_{clip}.gif  ({frames} frames, {fps:g} fps)")


def grid(path: Path, shots, mod, clip):
    """Every frame of the clip in a row, the one it lands on picked out."""
    strike = getattr(mod, "STRIKE_FRAMES", {}).get(clip, getattr(mod, "STRIKE", None))
    scale = 2
    cells = []
    for i, (img, em) in enumerate(shots):
        marked = clip in ("attack", "pounce") or clip in getattr(mod, "STRIKE_FRAMES", {})
        back = MARK if (marked and i == strike) else BG
        cells.append(bloom_over(img, em, np.broadcast_to(back, (mod.CELL * scale,) * 2 + (3,)), scale))
    Image.fromarray(np.concatenate(cells, axis=1)).save(path)


if __name__ == "__main__":
    main(sys.argv[1:])
