"""Render the Stoker's sheets for the game, from `d_moves.py`.


Writes one sheet per clip into `src/assets/enemies/foreman/<clip>.png` (224 px
cells side by side, one row) and prints the `frames` and `fps` each clip's
line of `src/game/assets/boss_sheets.rs` must give.

Every clip is authored at the pace it is played, so a frame of the source is
a frame of the sheet: no resampling. The game spreads the frames before an
attack's `strike_frame` over its `windup_s`, so a wind-up stretches to
whatever `enemies/enemy_types.yaml` asks of it and the blow still lands on
the frame it is drawn landing on.

Three clips are left out, because nothing would play them. `hurt`: every
path that sets a flinch (`combat/blows.rs`, `combat/mark.rs`,
`combat/techniques.rs`) skips `behavior: boss`, so the Foreman takes its
wounds and carries on. `pull`: it no longer grabs. `land`: it no longer
leaps, and only a slam's touchdown plays that. All three are keyed in
`d_moves.py` and cost nothing while they wait.

"""

from __future__ import annotations

from pathlib import Path

import numpy as np
from PIL import Image

from art.pixels import as_pixels

from . import (
    d_moves,  # noqa: E402
    d_rig,  # noqa: E402
    palette,
)
from .palette import BOSS_CELL, PX_PER_H

palette.use_cell(BOSS_CELL)

ROOT = Path(__file__).resolve().parents[2]
SHEETS = ROOT / "src" / "assets" / "enemies" / "foreman"
# The game centres the cell on the collision box and turns the sprite about
# the cell's middle, so the body (drawn standing on x 98.5, between its
# ankles) is moved to stand on the middle of the cell: without this it hops
# sideways every time it turns.
CENTRE_SHIFT = round(BOSS_CELL / 2 - 98.5)
# clip -> (frames, fps). A one-shot clip holds its last frame; `idle`, `walk`
# and `fall` loop, so their last authored frame is the first again and is
# dropped.
SHEETS_SPEC = {
    "idle": (24, 12.0, True),
    "walk": (16, 14.0, True),
    "ram": (18, 24.0, False),
    "volley": (14, 24.0, False),
    "discharge": (17, 24.0, False),
    "jump": (12, 20.0, False),
    "fall": (6, 14.0, True),
    "buff": (14, 20.0, False),
    "dead": (24, 14.0, False),
}


def shift_x(img: np.ndarray, dx: int) -> np.ndarray:
    out = np.zeros_like(img)
    if dx >= 0:
        out[:, dx:] = img[:, : img.shape[1] - dx]
    else:
        out[:, :dx] = img[:, -dx:]
    return out


def export(output=SHEETS):
    output.mkdir(parents=True, exist_ok=True)
    used = np.zeros((BOSS_CELL, BOSS_CELL), dtype=bool)
    for name, (frames, fps, _loop) in SHEETS_SPEC.items():
        cells = []
        for i in range(frames):
            pose, t, fx = d_moves.clip_frame(name, i)
            img, _ = as_pixels(d_rig.draw(pose, t, fx).render())
            img = shift_x(img, CENTRE_SHIFT)
            used |= img[..., 3] > 0
            cells.append(img)
        Image.fromarray(np.concatenate(cells, axis=1)).save(output / f"{name}.png")
        print(f'("{name}", {frames}, {fps:g}),')
    rows = used.any(axis=1).nonzero()[0]
    cols = used.any(axis=0).nonzero()[0]
    top, bottom = int(rows.min()), BOSS_CELL - 1 - int(rows.max())
    print()
    print(
        f"cell {BOSS_CELL} px, the body shifted {CENTRE_SHIFT} px to stand on its middle"
    )
    print(
        f"enemy_types.yaml sprite: scale {48 / PX_PER_H:.7f}, top_padding_px {top}, bottom_padding_px {bottom}"
    )
    print(f"ink spans columns {int(cols.min())}..{int(cols.max())} of {BOSS_CELL}")
