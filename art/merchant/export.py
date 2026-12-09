"""Render the Hub merchant's idle sheet for the game, from its rig.


Writes `src/assets/devices/merchant/oracle.png` (one row of frames) and
prints the frame size `devices/devices.yaml` must give the merchant.

The idle is authored at the pace it is played, so a frame of the source is
a frame of the sheet. The cell is cropped to the ink of every frame: rows
from the highest ink down to the cell's bottom, which stands on the
device's spot, and columns kept symmetric about the cell's middle, which
the device is centred on.
"""

from __future__ import annotations

from pathlib import Path

import numpy as np
from PIL import Image

from art.pixels import as_pixels

from . import k_ceiling_oracle as oracle  # noqa: E402
from .palette import CELL  # sets the rig up before the oracle draws

ROOT = Path(__file__).resolve().parents[2]
SHEET = ROOT / "src" / "assets" / "devices" / "merchant" / "oracle.png"


def export(output=SHEET):
    frames = [
        as_pixels(oracle.frame(i / oracle.FRAMES).render())[0]
        for i in range(oracle.FRAMES)
    ]
    ink = np.zeros((CELL, CELL), dtype=bool)
    for img in frames:
        ink |= img[..., 3] > 0
    ys, xs = np.nonzero(ink)
    half = max(CELL // 2 - xs.min(), xs.max() + 1 - CELL // 2)
    x0, x1 = CELL // 2 - half, CELL // 2 + half
    y0 = ys.min()
    sheet = np.concatenate([img[y0:CELL, x0:x1] for img in frames], axis=1)
    output.parent.mkdir(parents=True, exist_ok=True)
    Image.fromarray(sheet).save(output, optimize=True)
    print(
        f"{output}: {oracle.FRAMES} frames of [{x1 - x0}, {CELL - y0}] at {oracle.FPS} fps"
    )
