"""Render the monster concepts into target/monster-concepts/.


For each monster: `<name>.gif` (4x, on the room's dark, with the game's bloom
on its emissive pixels) and `<name>_still.png` (its first frame, 5x). With
every one: `lineup.png` (all of them standing on one floor beside the hero,
at the hero's own 68 px to the H) and `beside_old.png`, which stands each
next to the horror pack's sheet it replaces, both on the hero's grid — the
one that settles whether this is sharper. `at_play_size.png` is the same
line-up shrunk to the size the game draws them at, which is the one that
settles whether it reads.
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
OUT = ROOT / "target" / "monster-concepts"
MONSTERS = ["abomination", "mage", "catto", "mad_ghost"]
BG = np.array([18, 20, 36], dtype=np.float64)
HORROR = ROOT / "src/assets/unused_enemies/horror"
# The pack's sheets, and the cell and frame of each one's idle: they are drawn
# at 48 px to 1.4 H, a touch under half the hero's grid, which is the whole
# of why they look coarse beside it.
OLD = {
    "abomination": (176, 48, 0),
    "mage": (112, 48, 0),
    "catto": (48, 32, 14),
    "mad_ghost": (64, 64, 0),
}
OLD_PX_PER_H = 48.0 / 1.4
# The room draws 48 px to the H, which is what a world unit is: the game
# draws the hero's 68 px body into 48 of them.
ROOM_PX_PER_H = 48.0


def render(name: str):
    mod = importlib.import_module("." + name, __package__)
    return mod, [
        as_pixels(mod.frame(i / mod.FRAMES).render()) for i in range(mod.FRAMES)
    ]


def crop_box(frames):
    a = np.zeros((CELL, CELL), dtype=bool)
    for img, _ in frames:
        a |= img[..., 3] > 0
    ys, xs = np.nonzero(a)
    return ys.min(), ys.max() + 1, xs.min(), xs.max() + 1


def over(img, em, scale, bg=BG):
    h, w = img.shape[:2]
    return bloom_over(img, em, np.broadcast_to(bg, (h * scale, w * scale, 3)), scale)


def preview(names):
    OUT.mkdir(parents=True, exist_ok=True)
    rendered = {}
    for name in names:
        mod, frames = render(name)
        rendered[name] = (mod, frames)
        y0, y1, x0, x1 = crop_box(frames)
        y0, x0 = max(0, y0 - 4), max(0, x0 - 4)
        y1, x1 = min(CELL, y1 + 4), min(CELL, x1 + 4)
        cut = [(i[y0:y1, x0:x1], e[y0:y1, x0:x1]) for i, e in frames]
        save_gif(OUT / f"{name}.gif", [over(i, e, 4) for i, e in cut], mod.FPS)
        Image.fromarray(over(*cut[0], 5)).save(OUT / f"{name}_still.png")
        print(f"{OUT / name}.gif  ({mod.TITLE}, {mod.HEIGHT_H} H)")
    lineup(rendered, names)
    beside_old(rendered, names)
    at_play_size(rendered, names)


def _hero():
    sheet = np.asarray(
        Image.open(ROOT / "src/assets/player/sheets/idle.png").convert("RGBA")
    )
    return sheet[:, :128]


def lineup(rendered, names):
    """Everything side by side on one floor, feet aligned, at 68 px to the H:
    the hero first, so each monster is read against the body it fights."""
    scale = 3
    parts = [(_hero(), np.zeros((128, 128), dtype=bool), 128)]
    for name in names:
        img, em = rendered[name][1][0]
        parts.append((img, em, CELL))
    height = max(c for _, _, c in parts)
    tiles = []
    for img, em, cell in parts:
        pad = height - cell
        img = np.pad(img, ((pad, 0), (0, 0), (0, 0)))
        em = np.pad(em, ((pad, 0), (0, 0)))
        cols = np.nonzero(img[..., 3].any(axis=0))[0]
        img, em = (
            img[:, cols.min() - 6 : cols.max() + 7],
            em[:, cols.min() - 6 : cols.max() + 7],
        )
        tiles.append(over(img, em, scale))
    rows = max(t.shape[0] for t in tiles)
    out = np.concatenate([t[-rows:] for t in tiles], axis=1)
    out[-3 * scale :, :] = out[-3 * scale :, :] * 0.55
    Image.fromarray(out).save(OUT / "lineup.png")
    print(OUT / "lineup.png")


def at_play_size(rendered, names):
    """The line-up at the size the game draws it: a world unit is 48 px, and
    the hero's 68 px body is drawn into 48 of them, so everything here is
    shrunk by exactly as much before it is blown back up to be looked at."""
    k = ROOM_PX_PER_H / PX_PER_H
    tiles = []
    for name in names:
        img, em = rendered[name][1][0]
        rows = np.nonzero(img[..., 3].any(axis=1))[0]
        cols = np.nonzero(img[..., 3].any(axis=0))[0]
        cut = img[: rows.max() + 1, cols.min() - 4 : cols.max() + 5]
        lit = np.where(
            em[: rows.max() + 1, cols.min() - 4 : cols.max() + 5, None], cut, 0
        )
        side = (round(cut.shape[1] * k), round(cut.shape[0] * k))
        small = np.asarray(Image.fromarray(cut).resize(side, Image.Resampling.BILINEAR))
        glow = np.asarray(Image.fromarray(lit).resize(side, Image.Resampling.BILINEAR))
        tiles.append(over(small, glow[..., 3] > 40, 4))
    rows = max(t.shape[0] for t in tiles)
    out = np.concatenate(
        [np.pad(t, ((rows - t.shape[0], 0), (0, 0), (0, 0))) for t in tiles], axis=1
    )
    Image.fromarray(out).save(OUT / "at_play_size.png")
    print(OUT / "at_play_size.png")


def beside_old(rendered, names):
    """Each monster beside the pack's sheet it replaces, both shown at the
    size the game draws them and then doubled, so the grids are comparable."""
    scale = 3
    tiles = []
    for name in names:
        fw, fh, first = OLD[name]
        sheet = np.asarray(Image.open(HORROR / f"{name}.png").convert("RGBA"))
        old = sheet[:fh, first * fw : (first + 1) * fw]
        # the pack's pixels blown up to the hero's grid, nearest-neighbour:
        # the same body, the same colours, at the density of the new sheets
        k = PX_PER_H / OLD_PX_PER_H
        big = np.asarray(
            Image.fromarray(old).resize(
                (round(fw * k), round(fh * k)), Image.Resampling.NEAREST
            )
        )
        new, em = rendered[name][1][0]
        h = max(big.shape[0], CELL)
        pair = []
        for img, e in ((big, np.zeros(big.shape[:2], dtype=bool)), (new, em)):
            img = np.pad(img, ((h - img.shape[0], 0), (0, 0), (0, 0)))
            e = np.pad(e, ((h - e.shape[0], 0), (0, 0)))
            cols = np.nonzero(img[..., 3].any(axis=0))[0]
            lo, hi = max(0, cols.min() - 5), min(img.shape[1], cols.max() + 6)
            pair.append(over(img[:, lo:hi], e[:, lo:hi], scale))
        gap = np.broadcast_to(BG * 0.6, (pair[0].shape[0], 2 * scale, 3)).astype(
            np.uint8
        )
        tiles.append(np.concatenate([pair[0], gap, pair[1]], axis=1))
        tiles.append(
            np.broadcast_to(BG * 0.35, (tiles[0].shape[0], 8 * scale, 3)).astype(
                np.uint8
            )
        )
    rows = max(t.shape[0] for t in tiles)
    out = np.concatenate(
        [np.pad(t, ((rows - t.shape[0], 0), (0, 0), (0, 0))) for t in tiles], axis=1
    )
    Image.fromarray(out).save(OUT / "beside_old.png")
    print(OUT / "beside_old.png")
