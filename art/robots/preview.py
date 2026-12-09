"""Render the chapter 1 robot concepts into target/robot-concepts/.


For each design: `<name>.gif` (4x, on the room's dark, with the game's bloom
on its emissive pixels; the loop ends on a wind-up) and `<name>_still.png`
(its first frame, 5x), and `<name>_strip.png`, a row of frames from rest
through the wind-up to the settle after the blow. With every design: `lineup.png`, the hero, the
robots the chapter already fights with and any pack robots still in the
repo, standing on one floor beside the concepts at the hero's 68 px to the
H, and `at_play_size.png`, the same line-up shrunk to the size the game
draws it, which is the one that settles whether it reads.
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
OUT = ROOT / "target" / "robot-concepts"
DESIGNS = [
    "a_cutter_torch",
    "b_cutter_saw",
    "c_riveter_surveyor",
    "d_riveter_turret",
    "e_hauler_coilback",
    "f_hauler_mule",
    "g_welder_arcfence",
]
# The moments `<name>_strip.png` shows: rest, the wind-up, the shot, the settle.
STRIP = [0.0, 0.25, 0.5, 0.66, 0.74, 0.8, 0.86, 0.89, 0.93, 0.97]
BG = np.array([18, 20, 36], dtype=np.float64)
# The pack's robots are 128 px cells drawn at 0.62 world units a pixel
# (`ENEMY_SPRITE_SCALE`), so 48 / 0.62 of their pixels make an H.
PACK = ROOT / "src/assets/enemies/type1"
OLD = ["Swordsman", "Infantryman", "Destroyer"]
# The robots the chapter fights with today: a concept is judged beside them,
# so the line-up holds them whichever names are asked for.
LIVE = ["cutter", "riveter", "hauler"]
OLD_PX_PER_H = 48.0 / 0.62
# The room draws 48 px to the H; the hero's 68 px body is drawn into 48.
ROOM_PX_PER_H = 48.0


def render(name: str):
    mod = importlib.import_module("." + name, __package__)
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
        strip = [cut[round(k * mod.FRAMES) % mod.FRAMES] for k in STRIP]
        Image.fromarray(np.concatenate([over(i, e, 3) for i, e in strip], axis=1)).save(
            OUT / f"{name}_strip.png"
        )
        print(f"{OUT / name}.gif  ({mod.TITLE}, {mod.HEIGHT_H} H)")
    tiles = line_tiles(rendered, names)
    save_row(tiles, 3, "lineup.png", 1.0)
    save_row(tiles, 4, "at_play_size.png", ROOM_PX_PER_H / PX_PER_H)


def line_tiles(rendered, names):
    """(image, emissive) of everything on the hero's grid, feet on row -1:
    the hero, any pack robots left in the repo, the robots the chapter
    already fights with, then each concept on its first frame and late in
    its wind-up."""
    hero = np.asarray(
        Image.open(ROOT / "src/assets/player/sheets/idle.png").convert("RGBA")
    )[:, :128]
    out = [(hero, np.zeros(hero.shape[:2], dtype=bool))]
    for robot in OLD:
        # the pack robots these replaced are gone from the repo once a
        # design has landed; the line-up is then the hero and the concepts
        if not (PACK / robot / "Idle.png").exists():
            continue
        old = np.asarray(Image.open(PACK / robot / "Idle.png").convert("RGBA"))[:, :128]
        k = PX_PER_H / OLD_PX_PER_H
        side = round(128 * k)
        old = np.asarray(
            Image.fromarray(old).resize((side, side), Image.Resampling.NEAREST)
        )
        out.append((old, np.zeros(old.shape[:2], dtype=bool)))
    for name in LIVE:
        if name in names:
            continue
        mod = importlib.import_module("." + name, __package__)
        out.append(as_pixels(mod.frame(0.0).render()))
    for name in names:
        mod, frames = rendered[name]
        out.append(frames[0])
        out.append(frames[round(0.78 * mod.FRAMES)])
    return out


def save_row(tiles, scale, file, k):
    cut = []
    for img, em in tiles:
        rows = np.nonzero(img[..., 3].any(axis=1))[0]
        cols = np.nonzero(img[..., 3].any(axis=0))[0]
        lo, hi = max(0, cols.min() - 4), min(img.shape[1], cols.max() + 5)
        img, em = (
            img[rows.min() : rows.max() + 1, lo:hi],
            em[rows.min() : rows.max() + 1, lo:hi],
        )
        if k != 1.0:
            size = (round(img.shape[1] * k), round(img.shape[0] * k))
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
