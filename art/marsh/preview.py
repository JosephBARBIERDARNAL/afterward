"""Render the Lantern Marsh concepts into target/marsh-concepts/.


For each design: `<name>.gif` (4x, on the Marsh's dark, with the game's bloom
on its emissive pixels) and `<name>_still.png` (its first frame, 5x). With
every design: `lineup.png`, the hero and the three bodies the chapter
already fights with standing on one floor beside the concepts at the hero's
68 px to the H, and `at_play_size.png`, the same line shrunk to the size the
game draws it, which is the one that settles whether a silhouette reads.
"""

from __future__ import annotations

import importlib
from pathlib import Path

import numpy as np
from PIL import Image

from art.hero.render import bloom_over, save_gif
from art.pixels import as_pixels

from . import palette  # noqa: F401  (sets the cell up before `rig` draws anything)
from .palette import CELL, PX_PER_H

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[1]
OUT = ROOT / "target" / "marsh-concepts"
DESIGNS = [
    "a_leaper",
    "b_stiltwalker",
    "c_lantern_bearer",
    "d_swordsman",
    "e_duelist",
    "f_warden",
]
# The Marsh's own dark, a shade off its backdrop (`chapters/chapter_03.yaml`).
BG = np.array([22, 42, 38], dtype=np.float64)
# The bodies a concept is judged beside: the chapter's three, their sheet's
# first idle frame, with the `sprite.scale` the game draws them at. A sheet
# pixel is `scale` world units and an H is 48, so `68 * scale / 48` of the
# hero's pixels cover one of theirs.
LIVE = {
    "jade_swordsman": (102, 76, 1.5),
    "crimson_duelist": (92, 35, 2.0),
    "hooded_warden": (52, 54, 0.85),
}
# Which of the chapter's own bodies a rig is a remake of, for the before and
# after row.
REMAKES = {
    "d_swordsman": "jade_swordsman",
    "e_duelist": "crimson_duelist",
    "f_warden": "hooded_warden",
}
ROOM_PX_PER_H = 48.0


def render(name: str):
    mod = importlib.import_module("." + name, __package__)
    palette.use_cell(getattr(mod, "CELL", CELL))
    return mod, [
        as_pixels(mod.frame(i / mod.FRAMES).render()) for i in range(mod.FRAMES)
    ]


def crop_box(frames):
    a = np.zeros(frames[0][0].shape[:2], dtype=bool)
    for img, _ in frames:
        a |= img[..., 3] > 0
    ys, xs = np.nonzero(a)
    return ys.min(), ys.max() + 1, xs.min(), xs.max() + 1


def over(img, em, scale, bg=BG):
    h, w = img.shape[:2]
    return bloom_over(img, em, np.broadcast_to(bg, (h * scale, w * scale, 3)), scale)


def live_tile(name):
    """The chapter's own body `name`, on the hero's grid, feet on the last row."""
    width, height, scale = LIVE[name]
    sheet = np.asarray(
        Image.open(ROOT / "src/assets/enemies" / name / "idle.png").convert("RGBA")
    )[:height, :width]
    k = PX_PER_H * scale / ROOM_PX_PER_H
    size = (max(1, round(width * k)), max(1, round(height * k)))
    tile = np.asarray(Image.fromarray(sheet).resize(size, Image.Resampling.NEAREST))
    return tile, np.zeros(tile.shape[:2], dtype=bool)


def preview(names):
    OUT.mkdir(parents=True, exist_ok=True)
    rendered = {}
    for name in names:
        mod, frames = render(name)
        rendered[name] = (mod, frames)
        side = getattr(mod, "CELL", CELL)
        y0, y1, x0, x1 = crop_box(frames)
        y0, x0 = max(0, y0 - 4), max(0, x0 - 4)
        y1, x1 = min(side, y1 + 4), min(side, x1 + 4)
        cut = [(i[y0:y1, x0:x1], e[y0:y1, x0:x1]) for i, e in frames]
        save_gif(OUT / f"{name}.gif", [over(i, e, 4) for i, e in cut], mod.FPS)
        Image.fromarray(over(*cut[0], 5)).save(OUT / f"{name}_still.png")
        # `HEIGHT_H` is a label: the export draws at a fixed 48/68 and ships
        # whatever is on the cell, so a rig that draws taller than it
        # declares ships taller than the body it replaces. Say so here.
        drawn_h = (y1 - y0 - 8) / PX_PER_H
        drawn_w = (x1 - x0 - 8) / PX_PER_H
        off = drawn_h / mod.HEIGHT_H
        flag = "" if 0.97 <= off <= 1.03 else f"   <-- {off:.0%} of what it declares"
        print(
            f"{OUT / name}.gif  ({mod.TITLE}, declared {mod.HEIGHT_H:.2f} H, "
            f"drawn {drawn_h:.2f} H x {drawn_w:.2f} H){flag}"
        )
    tiles = [hero_tile()] + [live_tile(n) for n in LIVE]
    tiles += [rendered[n][1][0] for n in names]
    save_row(tiles, 3, "lineup.png", 1.0)
    save_row(tiles, 4, "at_play_size.png", ROOM_PX_PER_H / PX_PER_H)
    # A rig that replaces one of the chapter's own bodies is only judged
    # against it: the two side by side, the pack's first.
    pairs = [
        tile
        for name in names
        if name in REMAKES
        for tile in (live_tile(REMAKES[name]), rendered[name][1][0])
    ]
    if pairs:
        save_row(pairs, 4, "before_after.png", 1.0)


def hero_tile():
    hero = np.asarray(
        Image.open(ROOT / "src/assets/player/sheets/idle.png").convert("RGBA")
    )[:, :128]
    return hero, np.zeros(hero.shape[:2], dtype=bool)


def save_row(tiles, scale, file, k):
    cut = []
    for img, em in tiles:
        rows = np.nonzero(img[..., 3].any(axis=1))[0]
        cols = np.nonzero(img[..., 3].any(axis=0))[0]
        lo, hi = max(0, cols.min() - 4), min(img.shape[1], cols.max() + 5)
        img = img[rows.min() : rows.max() + 1, lo:hi]
        em = em[rows.min() : rows.max() + 1, lo:hi]
        if k != 1.0:
            size = (max(1, round(img.shape[1] * k)), max(1, round(img.shape[0] * k)))
            lit = np.where(em[..., None], img, 0)
            img = np.asarray(
                Image.fromarray(img).resize(size, Image.Resampling.BILINEAR)
            )
            em = (
                np.asarray(
                    Image.fromarray(lit).resize(size, Image.Resampling.BILINEAR)
                )[..., 3]
                > 40
            )
        cut.append(over(img, em, scale))
    rows = max(t.shape[0] for t in cut) + 4 * scale
    out = np.concatenate(
        [
            np.pad(t, ((rows - t.shape[0], 0), (0, 0), (0, 0)), constant_values=0)
            for t in cut
        ],
        axis=1,
    )
    out[np.all(out == 0, axis=-1)] = BG.astype(np.uint8)
    Image.fromarray(out).save(OUT / file)
    print(OUT / file)
