"""Look at the Cobalt Quarry bodies' moves.


For every clip asked for, writes into `target/quarry-concepts/moves/`:
`<body>_<clip>.gif`, played at the pace the sheet will be read at, and
`<body>_<clip>.png`, a row of every frame with the one an attack lands on
picked out. A looping clip is shown looping; a one-shot holds its last
frame for a beat.

With every clip of a body it also writes `<body>_moves.png` — every clip of
that body as a labelled row, which is the sheet to read when you want to
judge the whole set at once — and `<body>_all.gif`, which plays them one
after another.
"""

from __future__ import annotations

import importlib
from pathlib import Path

import numpy as np
from PIL import Image

from art.hero.render import bloom_over, save_gif
from art.pixels import as_pixels

from . import palette

ROOT = Path(__file__).resolve().parents[2]
OUT = ROOT / "target" / "quarry-concepts" / "moves"
BODIES = ["a_knapper", "b_anvil", "c_geode", "d_splinter", "e_lode"]
BG = np.array([14, 18, 32], dtype=np.float64)
MARK = np.array([34, 54, 92], dtype=np.float64)  # behind the frame it lands on
# How many frames of a clip the moves sheet shows; the per-clip PNG beside
# it keeps every one.
SHEET_FRAMES = 14
# A 3 x 5 font for the clip names down the side of the moves sheet. Anything
# that needs a letter not in here gets a blank, which is fine: these are
# labels, not prose.
GLYPHS = {
    "a": "111101111101101",
    "c": "111100100100111",
    "d": "110101101101110",
    "e": "111100111100111",
    "f": "111100111100100",
    "h": "101101111101101",
    "i": "111010010010111",
    "j": "001001001101111",
    "k": "101101110101101",
    "l": "100100100100111",
    "m": "101111111101101",
    "n": "110101101101101",
    "p": "111101111100100",
    "r": "111101110101101",
    "s": "111100111001111",
    "t": "111010010010010",
    "u": "101101101101111",
    "w": "101101111111101",
    "_": "000000000000111",
}


def label(name: str, height: int) -> np.ndarray:
    """The clip's name, in 3 x 5 pixels a letter, on the chapter's dark."""
    cols = 4 * len(name) + 1
    tile = np.broadcast_to(BG, (height, cols * 2, 3)).copy()
    for i, ch in enumerate(name):
        bits = GLYPHS.get(ch)
        if not bits:
            continue
        for j, bit in enumerate(bits):
            if bit == "1":
                y, x = 2 * (j // 3), 2 * (4 * i + 1 + j % 3)
                tile[y : y + 2, x : x + 2] = (150, 165, 200)
    return tile.astype(np.uint8)


def preview(args):
    bodies = [a for a in args if a in BODIES] or BODIES
    wanted = [a for a in args if a not in BODIES]
    OUT.mkdir(parents=True, exist_ok=True)
    for name in bodies:
        mod = importlib.import_module("." + name, __package__)
        clips = getattr(mod, "CLIPS", None)
        if clips is None:
            print(f"{name}: no clips yet, only an idle")
            continue
        palette.use_cell(mod.CELL)
        asked = [c for c in clips if not wanted or c in wanted]
        # One crop for the whole body, taken over every clip it has: the
        # cell is mostly empty and a 144 px box per frame leaves the body
        # too small to judge, but cropping each clip to its own ink would
        # slide them against each other down the sheet.
        shot = {
            clip: [
                as_pixels(mod.draw(mod.pose_at(clip, i)).render())
                for i in range(clips[clip][0])
            ]
            for clip in asked
        }
        ink = np.zeros((mod.CELL, mod.CELL), dtype=bool)
        for frames_ in shot.values():
            for img, _ in frames_:
                ink |= img[..., 3] > 0
        ys, xs = np.nonzero(ink)
        box = (
            slice(max(0, ys.min() - 2), min(mod.CELL, ys.max() + 3)),
            slice(max(0, xs.min() - 2), min(mod.CELL, xs.max() + 3)),
        )
        bh = box[0].stop - box[0].start
        bw = box[1].stop - box[1].start
        rows, whole = [], []
        for clip in asked:
            frames, fps, loops = clips[clip]
            shots = [(img[box], em[box]) for img, em in shot[clip]]
            cells = [
                bloom_over(img, em, np.broadcast_to(BG, (bh * 3, bw * 3, 3)), 3)
                for img, em in shots
            ]
            save_gif(
                OUT / f"{name}_{clip}.gif",
                cells if loops else cells + [cells[-1]] * 4,
                fps,
            )
            whole += cells if loops else cells + [cells[-1]] * 6
            strike = getattr(mod, "STRIKE_FRAMES", {}).get(clip)
            row = []
            for i, (img, em) in enumerate(shots):
                back = MARK if i == strike else BG
                row.append(
                    bloom_over(img, em, np.broadcast_to(back, (bh * 2, bw * 2, 3)), 2)
                )
            strip = np.concatenate(row, axis=1)
            Image.fromarray(strip).save(OUT / f"{name}_{clip}.png")
            # The sheet samples a long clip down to SHEET_FRAMES, the strike
            # kept whatever else goes: a 48 frame idle laid out whole makes
            # the row ten thousand pixels wide and nothing in it readable.
            keep = sorted(
                {
                    round(k * (len(row) - 1) / (SHEET_FRAMES - 1))
                    for k in range(SHEET_FRAMES)
                }
                | ({strike} if strike is not None else set())
            )
            thin = np.concatenate([row[k] for k in keep], axis=1)
            rows.append(np.concatenate([label(clip, thin.shape[0]), thin], axis=1))
            print(f"{OUT / name}_{clip}.gif  ({frames} frames, {fps:g} fps)")
        if not rows:
            continue
        width = max(r.shape[1] for r in rows)
        sheet = np.concatenate(
            [np.pad(r, ((0, 4), (0, width - r.shape[1]), (0, 0))) for r in rows], axis=0
        )
        sheet[np.all(sheet == 0, axis=-1)] = BG.astype(np.uint8)
        Image.fromarray(sheet).save(OUT / f"{name}_moves.png")
        save_gif(OUT / f"{name}_all.gif", whole, 24.0)
        print(f"{OUT / name}_moves.png")
