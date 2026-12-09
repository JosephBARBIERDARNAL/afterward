"""Render the chapter 1 robots' sheets for the game, from their rigs.


Writes one sheet per clip into `src/assets/enemies/<type>/<clip>.png` for
each robot and its dark variant (a row of cells, the body standing on the
middle of each) and its `pieces.png`, and prints the lines `src/game/assets/enemy_sheets.rs`
and `enemies/enemy_types.yaml` must give.

Every clip is authored at the pace it is played, so a frame of the source is
a frame of the sheet: no resampling. The rows kept are the same for every
clip of a robot, because the game reads `top_padding_px` off the idle sheet
when it spawns and never looks again; widths are per clip, because the
sprite is anchored on the middle of its frame and so may be as wide as that
clip needs.

A robot comes apart on the blow that kills it, and its pieces are cut out
of its standing body: split into cracked shards (seeds spread over the body, each pixel going to the nearest, the
cracks between them jagged and lined), and a few loose bolts are added.
`pieces.png` holds one piece a cell, and the offsets printed with it put
each piece back where it was on the body, so the game throws them from
exactly where the sheet stops drawing them.

The dark robots are the same bodies recoloured: the chassis taken down to a
violet near-black, the warm paint turned a cold magenta, and the lights (the
lens, the coils, the flash) left as bright as they were, so they are what
the eye finds.
"""

from __future__ import annotations

import colorsys
import importlib
import random
from pathlib import Path

import numpy as np
from PIL import Image
from tinyworld.material import rgb

from art.pixels import as_pixels

from . import palette
from .palette import OUTLINE, PISTON, PX_PER_H

ROOT = Path(__file__).resolve().parents[2]
ASSETS = ROOT / "src" / "assets" / "enemies"
# rig -> the enemy types drawn from it
ROBOTS = {
    "cutter": "blade_unit",
    "riveter": "rifle_unit",
    "hauler": "heavy_unit",
    "welder": "welder_unit",
}
# A world unit is 48 px and the art is drawn at the hero's 68, so a source
# pixel is drawn at this many world units.
SCALE = 48.0 / PX_PER_H

# How many shards each robot breaks into, before the loose bolts.
SHARDS = {"cutter": 9, "riveter": 9, "hauler": 12, "welder": 11}
BOLTS = 3

# The dark chassis: how dark it goes, and the violet it leans into.
CHASSIS_VALUE = 0.72
CHASSIS_TINT = (0.62, 0.50, 1.0)
CHASSIS_TINT_MIX = 0.5
PAINT_HUE = 300 / 360
PAINT_VALUE = 0.85


def darker(rgb: np.ndarray, lit: np.ndarray) -> np.ndarray:
    """A sheet's pixels as the dark robot's: every pixel not lit."""
    out = rgb.copy()
    flat = rgb.reshape(-1, 3) / 255.0
    keep = lit.reshape(-1)
    res = out.reshape(-1, 3)
    for n, (r, g, b) in enumerate(flat):
        if keep[n]:
            continue
        h, s, v = colorsys.rgb_to_hsv(r, g, b)
        if 20 / 360 <= h <= 75 / 360 and s > 0.4:
            mixed = colorsys.hsv_to_rgb(PAINT_HUE, s * 0.8, v * PAINT_VALUE)
        else:
            level = v * CHASSIS_VALUE
            grey = [level * c for c in CHASSIS_TINT]
            plain = colorsys.hsv_to_rgb(h, s, level)
            mixed = [
                t * CHASSIS_TINT_MIX + k * (1 - CHASSIS_TINT_MIX)
                for t, k in zip(grey, plain)
            ]
        res[n] = [round(c * 255) for c in mixed]
    return out


def shards(mod, name):
    """The pieces the body breaks into: (rgba, x, y) for each, its pixels
    and where its top left sat in the cell."""
    palette.use_cell(mod.CELL)
    img, _ = as_pixels(mod.draw(mod.G).render())
    ink = img[..., 3] > 0
    ys, xs = np.nonzero(ink)
    rng = random.Random(name)
    # seeds spread evenly over the body: each the pixel furthest from those
    # already taken
    points = np.stack([xs, ys], axis=1).astype(float)
    seeds = [points[rng.randrange(len(points))]]
    far = np.full(len(points), np.inf)
    for _ in range(SHARDS[name] - 1):
        far = np.minimum(far, np.hypot(*(points - seeds[-1]).T))
        seeds.append(points[int(far.argmax())])
    seeds = np.array(seeds)
    # each pixel to its nearest seed, shaken a little so the cracks are jagged
    jitter = np.array(
        [rng.uniform(-1.6, 1.6) for _ in range(len(points) * len(seeds))]
    ).reshape(len(points), len(seeds))
    owner = (
        np.hypot(
            points[:, None, 0] - seeds[None, :, 0],
            points[:, None, 1] - seeds[None, :, 1],
        )
        + jitter
    ).argmin(axis=1)
    region = np.full(ink.shape, -1)
    region[ys, xs] = owner
    pieces = []
    line = np.array([*rgb(OUTLINE), 255])
    for k in range(len(seeds)):
        mask = region == k
        # a region split by a gap is two pieces
        for part in components(mask):
            if part.sum() < 4:
                continue
            py, px = np.nonzero(part)
            y0, y1, x0, x1 = py.min(), py.max() + 1, px.min(), px.max() + 1
            cut = img[y0:y1, x0:x1].copy()
            here = part[y0:y1, x0:x1]
            cut[~here] = 0
            # line the cracks: a pixel of the piece next to another piece
            padded = np.pad(here, 1)
            edge = here & ~(
                padded[:-2, 1:-1]
                & padded[2:, 1:-1]
                & padded[1:-1, :-2]
                & padded[1:-1, 2:]
            )
            inside = ink[y0:y1, x0:x1]
            pad_in = np.pad(inside, 1)
            crack = edge & (
                pad_in[:-2, 1:-1]
                & pad_in[2:, 1:-1]
                & pad_in[1:-1, :-2]
                & pad_in[1:-1, 2:]
            )
            cut[crack] = line.astype(np.uint8)
            pieces.append((cut, x0, y0))
    # a few loose bolts, thrown out of the middle of it
    bolt = np.zeros((4, 4, 4), dtype=np.uint8)
    for y, x in ((0, 1), (0, 2), (1, 0), (2, 0), (1, 3), (2, 3), (3, 1), (3, 2)):
        bolt[y, x] = (*rgb(OUTLINE), 255)
    bolt[1:3, 1:3] = (*rgb(PISTON.ramp[-2]), 255)
    bolt[1, 1] = (*rgb(PISTON.ramp[-1]), 255)
    cx, cy = mod.CORE
    for k in range(BOLTS):
        pieces.append((bolt, round(cx) - 2 + (k - 1) * 5, round(cy) - 2 - k * 3))
    return pieces


def components(mask):
    """The 4-connected parts of `mask`, each as a mask of its own."""
    seen = np.zeros_like(mask)
    for y, x in zip(*np.nonzero(mask)):
        if seen[y, x]:
            continue
        part = np.zeros_like(mask)
        stack = [(y, x)]
        seen[y, x] = True
        while stack:
            cy, cx = stack.pop()
            part[cy, cx] = True
            for ny, nx in ((cy - 1, cx), (cy + 1, cx), (cy, cx - 1), (cy, cx + 1)):
                if (
                    0 <= ny < mask.shape[0]
                    and 0 <= nx < mask.shape[1]
                    and mask[ny, nx]
                    and not seen[ny, nx]
                ):
                    seen[ny, nx] = True
                    stack.append((ny, nx))
        yield part


def render(mod, clip):
    palette.use_cell(mod.CELL)
    return [
        as_pixels(mod.draw(mod.pose_at(clip, i)).render())
        for i in range(mod.CLIPS[clip][0])
    ]


def export(names, output=ASSETS):
    for name in names:
        mod = importlib.import_module("." + name, __package__)
        kind = ROBOTS[name]
        shots = {clip: render(mod, clip) for clip in mod.CLIPS}
        ink = np.zeros((mod.CELL, mod.CELL), dtype=bool)
        for frames in shots.values():
            for img, _ in frames:
                ink |= img[..., 3] > 0
        rows = np.nonzero(ink.any(axis=1))[0]
        floor_row = int(mod.FLOOR)  # the bottom row, the feet on it
        top = int(rows.min())
        mid = int(round(mod.MID))
        lines = []
        for clip, frames in shots.items():
            cols = np.zeros(mod.CELL, dtype=bool)
            for img, _ in frames:
                cols |= (img[..., 3] > 0).any(axis=0)
            used = np.nonzero(cols)[0]
            half = max(mid - int(used.min()), int(used.max()) + 1 - mid) + 2
            half = min(half, mid, mod.CELL - mid)
            cells = [
                img[top : floor_row + 1, mid - half : mid + half] for img, _ in frames
            ]
            lit = [em[top : floor_row + 1, mid - half : mid + half] for _, em in frames]
            sheet = np.concatenate(cells, axis=1)
            glow = np.concatenate(lit, axis=1)
            for type_id, art in ((kind, sheet), (f"dark_{kind}", None)):
                if art is None:
                    art = sheet.copy()
                    art[..., :3] = darker(sheet[..., :3], glow | (sheet[..., 3] == 0))
                out = output / type_id
                out.mkdir(parents=True, exist_ok=True)
                Image.fromarray(art).save(out / f"{clip}.png")
            n, fps, _ = mod.CLIPS[clip]
            lines.append(f'                ("{clip}", {2 * half}, {n}, {fps:g}),')
        # the pieces, one a cell, each centred in it
        pieces = shards(mod, name)
        side = max(max(cut.shape[0], cut.shape[1]) for cut, _, _ in pieces) + 2
        side += side % 2
        strip = np.zeros((side, side * len(pieces), 4), dtype=np.uint8)
        at = []
        for n, (cut, x0, y0) in enumerate(pieces):
            h, w = cut.shape[:2]
            left, top_px = (side - w) // 2, (side - h) // 2
            strip[top_px : top_px + h, n * side + left : n * side + left + w] = cut
            # the cell's middle, from the feet: across from the body's
            # middle, up from the floor
            mx = x0 - left + side / 2
            my = y0 - top_px + side / 2
            at.append(f"[{mx - mid:g}, {floor_row + 1 - my:g}]")
        for type_id, art in ((kind, strip), (f"dark_{kind}", None)):
            if art is None:
                art = strip.copy()
                art[..., :3] = darker(strip[..., :3], strip[..., 3] == 0)
            Image.fromarray(art).save(output / type_id / "pieces.png")
        hx, hy, hs = mod.HEAD_PX
        idle_half = (
            Image.open(output / kind / "idle.png").width // mod.CLIPS["idle"][0] // 2
        )
        print(f"--- {kind} and dark_{kind} ({mod.TITLE}, {mod.HEIGHT_H} H) ---")
        print(f"        frame_height: {floor_row + 1 - top},")
        print("\n".join(lines))
        print(
            f"    sprite: {{ scale: {SCALE:.7f}, top_padding_px: 0, "
            f"bottom_padding_px: 0, origin_above_feet_px: "
            f"{round((floor_row - top) / 2)} }}"
        )
        print(
            f"    head_px: {{ x: {hx - (mid - idle_half)}, y: {hy - top}, size: {hs} }}"
        )
        print(f'                ("{kind}", {side}, {len(pieces)}),')
        print(f"    wreckage: {{ sheet: {kind}_pieces, pieces_px: [{', '.join(at)}] }}")
        print()
