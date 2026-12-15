"""Render the training targets' sheets for the game: the Sparring Post and
the Hanged Hull, bodies the hero may strike anywhere a room places them.

Writes one sheet per clip into `src/assets/enemies/<type>/<clip>.png`, as
`export.py` does for the robots (a row of cells, the body on the middle of
each, every clip of a type the same height), the hull's chain link beside
them, and prints the lines `src/game/assets/enemy_sheets.rs` and
`enemies/enemy_types.yaml` must give. Neither ever dies, so neither has
pieces nor a dark variant.
"""

from __future__ import annotations

from pathlib import Path

import numpy as np
from PIL import Image

from art.pixels import as_pixels

from . import hanged_hull, palette, sparring_post

ROOT = Path(__file__).resolve().parents[2]
ASSETS = ROOT / "src" / "assets" / "enemies"


def _cut(shots, rows, mid):
    """Each clip's frames laid in a row, cut to `rows` and to columns as
    wide as the clip needs on either side of `mid`."""
    cut = {}
    for clip, frames in shots.items():
        cols = np.zeros(frames[0].shape[1], dtype=bool)
        for img in frames:
            cols |= (img[..., 3] > 0).any(axis=0)
        used = np.nonzero(cols)[0]
        half = max(mid - int(used.min()), int(used.max()) + 1 - mid) + 2
        half = min(half, mid, frames[0].shape[1] - mid)
        cut[clip] = np.concatenate(
            [img[rows[0] : rows[1], mid - half : mid + half] for img in frames], axis=1
        )
    return cut


def _ink_rows(shots):
    ink = np.zeros(next(iter(shots.values()))[0].shape[:2], dtype=bool)
    for frames in shots.values():
        for img in frames:
            ink |= img[..., 3] > 0
    return np.nonzero(ink.any(axis=1))[0]


def _write(type_id, cut, clips, output):
    out = output / type_id
    out.mkdir(parents=True, exist_ok=True)
    lines = []
    for clip, sheet in cut.items():
        Image.fromarray(sheet).save(out / f"{clip}.png")
        n, fps = clips[clip][:2]
        lines.append(
            f'                ("{clip}", {sheet.shape[1] // n}, {n}, {fps:g}),'
        )
    return lines


def export(output=ASSETS):
    output = Path(output)

    # The post stands on the bottom row of the robots' square cell.
    palette.use_cell(sparring_post.CELL)
    shots = {
        clip: [
            as_pixels(sparring_post.draw(sparring_post.pose_at(clip, i)).render())[0]
            for i in range(n)
        ]
        for clip, (n, *_) in sparring_post.CLIPS.items()
    }
    top = int(_ink_rows(shots).min())
    floor = sparring_post.CELL - 1
    cut = _cut(shots, (top, floor + 1), sparring_post.CELL // 2)
    lines = _write("sparring_post", cut, sparring_post.CLIPS, output)
    print(f"--- sparring_post: frame_height {floor + 1 - top} ---")
    print("\n".join(lines))

    # The hull hangs from its pin, whatever row its ink ends on.
    shots = {
        clip: [as_pixels(hanged_hull.frame(clip, i).render())[0] for i in range(n)]
        for clip, (n, _) in hanged_hull.CLIPS.items()
    }
    rows = _ink_rows(shots)
    top, bottom = 0, int(rows.max()) + 1
    cut = _cut(shots, (top, bottom), round(hanged_hull.PIN[0]))
    lines = _write("hanged_hull", cut, hanged_hull.CLIPS, output)
    link = as_pixels(hanged_hull.link().render())[0]
    Image.fromarray(link).save(output / "hanged_hull" / "chain.png")
    print(
        f"--- hanged_hull: frame_height {bottom - top}, pin {hanged_hull.PIN[1] - top:g} "
        f"px below the top, chain link {link.shape[1]}x{link.shape[0]} ---"
    )
    print("\n".join(lines))
