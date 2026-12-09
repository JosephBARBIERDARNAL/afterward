"""Render the Hub merchant concepts into target/merchant-concepts/.


For each design: `<name>.gif` (4x, on the Hub's dark, with the game's bloom
on its emissive pixels) and `<name>_still.png` (its first frame, 4x). With
every design: `lineup.gif` (all side by side, the hero at the left for
scale) and `in_room.gif` (all standing on the Hub's floor at the size they
are played, then doubled) — the one that settles whether a silhouette reads
against the room and apart from the hero.
"""

from __future__ import annotations

import importlib
from pathlib import Path

import numpy as np
from PIL import Image

from art.hero.render import bloom_over, blur, save_gif
from art.pixels import as_pixels

from . import palette  # noqa: F401  (sets the cell up before `rig` draws anything)
from .palette import CELL, PX_PER_H

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[1]
OUT = ROOT / "target" / "merchant-concepts"
# The current round: G and the three drawn after it, then I and its three.
DESIGNS = [
    "g_holo_clerk",
    "k_ceiling_oracle",
    "l_voxel_familiar",
    "m_wireframe_peddler",
    "i_fabricator",
    "n_repair_arm",
    "o_chemist",
    "p_smith_unit",
]
BG = np.array([26, 32, 56], dtype=np.float64)  # the Hub's own #1A2038
HUB_WIDTH_H = 28
HUB_FLOOR_H = 2.0  # the floor trim's top, in H from the bottom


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


def hero_idle():
    """The hero's idle frames, padded onto a merchant cell, feet down."""
    sheet = np.asarray(
        Image.open(ROOT / "src/assets/player/sheets/idle.png").convert("RGBA")
    )
    out = []
    for i in range(sheet.shape[1] // 128):
        cell = np.zeros((CELL, CELL, 4), dtype=np.uint8)
        off = (CELL - 128) // 2
        cell[CELL - 128 :, off : off + 128] = sheet[:, i * 128 : (i + 1) * 128]
        out.append((cell, np.zeros((CELL, CELL), dtype=bool)))
    return out


def preview(names):
    OUT.mkdir(parents=True, exist_ok=True)
    rendered = {}
    for name in names:
        mod, frames = render(name)
        rendered[name] = (mod, frames)
        y0, y1, x0, x1 = crop_box(frames)
        y0, x0 = max(0, y0 - 6), max(0, x0 - 6)
        y1, x1 = min(CELL, y1 + 3), min(CELL, x1 + 6)
        scale = 4
        bg = np.broadcast_to(BG, ((y1 - y0) * scale, (x1 - x0) * scale, 3))
        save_gif(
            OUT / f"{name}.gif",
            [
                bloom_over(i[y0:y1, x0:x1], e[y0:y1, x0:x1], bg, scale)
                for i, e in frames
            ],
            mod.FPS,
        )
        Image.fromarray(
            bloom_over(
                frames[0][0][y0:y1, x0:x1], frames[0][1][y0:y1, x0:x1], bg, scale
            )
        ).save(OUT / f"{name}_still.png")
        print(f"{OUT / name}.gif  ({mod.TITLE}, {mod.HEIGHT_H} H)")
    if len(names) > 1:
        lineup(rendered, names)
        in_room(rendered, names)


def lineup(rendered, names):
    """The hero, then every design, 3x (2x past five), each looping at its
    own pace."""
    scale = 3 if len(names) <= 5 else 2
    hero = hero_idle()
    n = 96
    out = []
    for i in range(n):
        row = []
        cells = [(hero, 12)] + [(rendered[m][1], rendered[m][0].FPS) for m in names]
        for frames, fps in cells:
            img, em = frames[int(i * fps / 24) % len(frames)]
            img, em = img[0:CELL, 16 : CELL - 16], em[0:CELL, 16 : CELL - 16]
            bg = np.broadcast_to(BG, (img.shape[0] * scale, img.shape[1] * scale, 3))
            row.append(bloom_over(img, em, bg, scale))
        out.append(np.concatenate(row, axis=1))
    save_gif(OUT / "lineup.gif", out, 24)
    print(OUT / "lineup.gif")


def in_room(rendered, names):
    """Every design on the Hub's floor at the size it is played, the hero at
    the left, then doubled."""
    shot = ROOT / "target" / "room-shots" / "room_000.png"
    if not shot.exists():
        print("no room shot; run `just shot 0` for in_room.gif")
        return
    room = np.asarray(Image.open(shot).convert("RGB")).astype(np.float64)
    px_per_h = room.shape[1] / HUB_WIDTH_H
    floor = round(room.shape[0] - HUB_FLOOR_H * px_per_h)
    side = round(CELL * px_per_h / PX_PER_H)
    width = round(side * (1.4 + 0.62 * len(names)))
    x_start = round(3 * px_per_h)
    crop = room[floor - side - 10 : floor + 14, x_start : x_start + width]
    top = side + 10
    hero = hero_idle()

    def small(a):
        return np.asarray(
            Image.fromarray(a).resize((side, side), Image.Resampling.BILINEAR)
        ).astype(np.float64)

    cells = [(hero, 12)] + [(rendered[m][1], rendered[m][0].FPS) for m in names]
    out = []
    for i in range(96):
        canvas = crop.copy()
        glow = np.zeros_like(canvas)
        for j, (frames, fps) in enumerate(cells):
            img, em = frames[int(i * fps / 24) % len(frames)]
            x = round(side * 0.2 + j * side * 0.62)
            y = top - side
            s = small(img)
            a = s[..., 3:4] / 255.0
            canvas[y : y + side, x : x + side] = (
                canvas[y : y + side, x : x + side] * (1 - a) + s[..., :3] * a
            )
            glow[y : y + side, x : x + side] += small(np.where(em[..., None], img, 0))[
                ..., :3
            ]
        big = canvas.repeat(2, 0).repeat(2, 1)
        g = glow.repeat(2, 0).repeat(2, 1)
        big = big + blur(g, 4) * 0.8 + blur(g, 12) * 0.5
        out.append(np.clip(big, 0, 255).astype(np.uint8))
    save_gif(OUT / "in_room.gif", out, 24)
    print(OUT / "in_room.gif")
