"""The chapter's bodies in each of its veins, side by side.


Writes into `target/quarry-concepts/`: `veins.png`, every body in every vein
of `palette.VEINS` at the hero's own 68 px to the H, and `veins_at_play.png`,
the same shrunk to the size the game draws them.

The boss is in the rows although it has no stronger type — a chapter fights
it once, so the thing a variant is for never comes up. It is here because it
is the largest surface a vein has to hold, and a colour that falls apart
anywhere falls apart there first.

The second one is the sheet that settles a vein. At 48 px to the H a golem
is a black silhouette and its crystal is the whole of the signal, so a
stronger type has to move across the colour wheel rather than up the value
scale — a candidate that only gets brighter reads as a bloom on the base
body, not as another enemy, and it is at this size that you find that out.
"""

from __future__ import annotations

import importlib
from pathlib import Path

import numpy as np
from PIL import Image

from art.hero.render import bloom_over
from art.pixels import as_pixels

from . import palette
from .palette import PX_PER_H, VEINS

ROOT = Path(__file__).resolve().parents[2]
OUT = ROOT / "target" / "quarry-concepts"
BODIES = ["a_knapper", "b_anvil", "c_geode", "d_splinter", "e_lode"]
BG = np.array([14, 18, 32], dtype=np.float64)
ROOM_PX_PER_H = 48.0


def tile(name: str):
    """One body, at the middle of its idle — where its light is up."""
    mod = importlib.import_module("." + name, __package__)
    palette.use_cell(mod.CELL)
    img, em = as_pixels(
        mod.draw(mod.pose_at("idle", mod.CLIPS["idle"][0] // 2)).render()
    )
    ys, xs = np.nonzero(img[..., 3] > 0)
    cut = (slice(ys.min(), ys.max() + 1), slice(xs.min(), xs.max() + 1))
    return img[cut], em[cut]


def row(scale: int, shrink: float):
    tiles = []
    for name in BODIES:
        img, em = tile(name)
        if shrink != 1.0:
            size = (
                max(1, round(img.shape[1] * shrink)),
                max(1, round(img.shape[0] * shrink)),
            )
            glow = np.where(em[..., None], img, 0)
            img = np.asarray(
                Image.fromarray(img).resize(size, Image.Resampling.BILINEAR)
            )
            em = (
                np.asarray(
                    Image.fromarray(glow).resize(size, Image.Resampling.BILINEAR)
                )[..., 3]
                > 40
            )
        h, w = img.shape[:2]
        tiles.append(
            bloom_over(img, em, np.broadcast_to(BG, (h * scale, w * scale, 3)), scale)
        )
    tall = max(t.shape[0] for t in tiles) + 6 * scale
    return np.concatenate(
        [
            np.pad(
                t, ((tall - t.shape[0], 0), (0, 4 * scale), (0, 0)), constant_values=0
            )
            for t in tiles
        ],
        axis=1,
    )


def sheet(file: str, scale: int, shrink: float):
    rows = []
    for name in VEINS:
        palette.use_vein(name)
        rows.append(row(scale, shrink))
    palette.use_vein("cobalt")
    width = max(r.shape[1] for r in rows)
    out = np.concatenate(
        [np.pad(r, ((0, 4), (0, width - r.shape[1]), (0, 0))) for r in rows], axis=0
    )
    out[np.all(out == 0, axis=-1)] = BG.astype(np.uint8)
    OUT.mkdir(parents=True, exist_ok=True)
    Image.fromarray(out).save(OUT / file)
    print(f"{OUT / file}  ({', '.join(VEINS)}, top to bottom)")


def preview():
    sheet("veins.png", 3, 1.0)
    sheet("veins_at_play.png", 5, ROOM_PX_PER_H / PX_PER_H)
