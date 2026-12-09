"""Render the Foreman concepts into target/foreman-concepts/.


For each design: `<name>.gif` (3x, on the room's dark, with the game's bloom
on its emissive pixels) and `<name>_still.png` (its first frame, 4x). With
every design: `lineup.gif` (all side by side) and `in_room.png` (all standing
on Chapter 1's boss room floor beside the hero, at the size they are played, then
doubled) — the one that settles whether a silhouette reads.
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
OUT = ROOT / "target" / "foreman-concepts"
DESIGNS = ["a_dockhand", "b_gantry", "c_clamp", "d_stoker"]
BG = np.array([18, 20, 36], dtype=np.float64)
# The room shots draw 48 px to the H, which is what a world unit is: the game
# draws the hero's 68 px body into 48 of them, so a concept is shown shrunk
# by exactly as much.
ROOM_PX_PER_H = 48.0
FLOOR_ROW = 600  # Chapter 1's boss room floor top in its 1152 x 648 shot


def render(name: str):
    mod = importlib.import_module("." + name, __package__)
    return mod, [
        as_pixels(mod.frame(i / mod.FRAMES).render()) for i in range(mod.FRAMES)
    ]


def crop_box(frames, cell):
    a = np.zeros((cell, cell), dtype=bool)
    for img, _ in frames:
        a |= img[..., 3] > 0
    ys, xs = np.nonzero(a)
    return ys.min(), ys.max() + 1, xs.min(), xs.max() + 1


def to_play_size(img: np.ndarray) -> Image.Image:
    """A cell shrunk to the size it is drawn at, as the game shrinks it."""
    side = round(CELL * ROOM_PX_PER_H / PX_PER_H)
    return Image.fromarray(img).resize((side, side), Image.Resampling.BILINEAR)


def preview(names):
    OUT.mkdir(parents=True, exist_ok=True)
    rendered = {}
    for name in names:
        mod, frames = render(name)
        rendered[name] = (mod, frames)
        y0, y1, x0, x1 = crop_box(frames, CELL)
        y0, x0 = max(0, y0 - 4), max(0, x0 - 4)
        y1, x1 = min(CELL, y1 + 3), min(CELL, x1 + 4)
        scale = 3
        bg = np.broadcast_to(BG, ((y1 - y0) * scale, (x1 - x0) * scale, 3))
        save_gif(
            OUT / f"{name}.gif",
            [
                bloom_over(i[y0:y1, x0:x1], e[y0:y1, x0:x1], bg, scale)
                for i, e in frames
            ],
            mod.FPS,
        )
        still = bloom_over(
            frames[0][0][y0:y1, x0:x1],
            frames[0][1][y0:y1, x0:x1],
            np.broadcast_to(BG, ((y1 - y0) * 4, (x1 - x0) * 4, 3)),
            4,
        )
        Image.fromarray(still).save(OUT / f"{name}_still.png")
        print(f"{OUT / name}.gif  ({mod.TITLE}, {mod.HEIGHT_H} H)")
    if len(names) > 1:
        lineup(rendered, names)
    in_room(rendered, names)


def lineup(rendered, names):
    """All designs side by side, 3x, each looping at its own pace."""
    scale = 3
    n = max(len(f) for _, f in rendered.values())
    out = []
    for i in range(n):
        row = []
        for name in names:
            mod, frames = rendered[name]
            img, em = frames[int(i * mod.FPS / 24) % len(frames)]
            img, em = img[16:CELL, 24 : CELL - 24], em[16:CELL, 24 : CELL - 24]
            bg = np.broadcast_to(BG, (img.shape[0] * scale, img.shape[1] * scale, 3))
            row.append(bloom_over(img, em, bg, scale))
        out.append(np.concatenate(row, axis=1))
    save_gif(OUT / "lineup.gif", out, 24)
    print(OUT / "lineup.gif")


def in_room(rendered, names):
    """Every design on Chapter 1's boss room floor at the size it is played, the hero at
    the left for scale."""
    shot = ROOT / "target" / "room-shots" / "room_901.png"
    if not shot.exists():
        print("no room shot; run `just shot 901` for in_room.png")
        return
    room = np.asarray(Image.open(shot).convert("RGB")).astype(np.float64)
    canvas = room[FLOOR_ROW - 420 : FLOOR_ROW + 24].copy()
    glow = np.zeros_like(canvas)
    floor = 420

    def put(img, em, cx):
        small = np.asarray(to_play_size(img)).astype(np.float64)
        side = small.shape[0]
        x, y = int(cx - side / 2), floor - side
        a = small[..., 3:4] / 255.0
        region = canvas[y : y + side, x : x + side]
        canvas[y : y + side, x : x + side] = region * (1 - a) + small[..., :3] * a
        lit = np.asarray(to_play_size(np.where(em[..., None], img, 0))).astype(
            np.float64
        )
        glow[y : y + side, x : x + side] += lit[..., :3]

    hero = np.asarray(
        Image.open(ROOT / "src/assets/player/sheets/idle.png").convert("RGBA")
    )
    put(hero[:, :128], np.zeros((128, 128), dtype=bool), 110)
    for j, name in enumerate(names):
        _, frames = rendered[name]
        put(frames[0][0], frames[0][1], 250 + j * 230)
    big = canvas.repeat(2, 0).repeat(2, 1)
    g = glow.repeat(2, 0).repeat(2, 1)
    big = big + blur(g, 4) * 0.8 + blur(g, 12) * 0.5
    Image.fromarray(np.clip(big, 0, 255).astype(np.uint8)).save(OUT / "in_room.png")
    print(OUT / "in_room.png")
