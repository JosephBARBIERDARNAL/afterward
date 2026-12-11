"""Render the Glass Dunes bodies' sheets for the game, from their rigs.

Writes one sheet per clip into `src/assets/enemies/<type>/<clip>.png` — a row
of cells, the body standing on the middle of each — and prints the lines
`src/game/assets/dunes_sheets.rs` and `enemies/enemy_types.yaml` must give.
It follows `art/quarry/export.py`: a frame of the source is a frame of the
sheet, every clip of a body keeps the rows kept over all of its clips (the
game reads the padding off the idle sheet and never looks again), and a
clip's cell is only as wide as that clip needs.

The rigs draw on cells of different sizes (the Scarab's 96, the Lancer's
256) but all at the hero's 68 px to the H, so they share one scale. They
carry no `MID` or `HEAD_PX` of their own; both are read off the idle here,
in `BODIES`. A clip reaching further from `MID` than the cell allows is cut
from the cell widened with empty columns, rather than refused.
"""

from __future__ import annotations

import importlib
from pathlib import Path

import numpy as np
from PIL import Image

from art.pixels import as_pixels

from . import palette
from .amethyst import recolor
from .palette import PX_PER_H

ROOT = Path(__file__).resolve().parents[2]
ASSETS = ROOT / "src" / "assets" / "enemies"
# Which rig draws which of the chapter's enemy types, the column the body
# is anchored on (its hurtbox's middle) and the square of its first idle
# frame the screen-edge marker shows (x, y, size), both in cell pixels.
BODIES = {
    # The middle of the plated back, between the laid-out tail and the claws.
    "a_burrower": ("burrower", 67, (96, 96, 30)),
    "b_scarab": ("scarab", 48, (60, 70, 22)),
    # The drum, a little behind it for the fan: the lens points the way it
    # fires and the fan streams back.
    "c_heliograph": ("heliograph", 62, (56, 62, 30)),
    # The body over its feet, not the lance, which reaches well ahead of it.
    "d_lancer": ("lancer", 82, (90, 147, 26)),
}
TYPES = {name: body[0] for name, body in BODIES.items()}
# A world unit is 48 px and the art is drawn at the hero's 68, so a source
# pixel is drawn at this many world units.
SCALE = 48.0 / PX_PER_H


def export(names, output=ASSETS):
    for name in names:
        type_id, mid, (hx, hy, hs) = BODIES[name]
        mod = importlib.import_module("." + name, __package__)
        palette.use_cell(mod.CELL)
        shots = {
            clip: [as_pixels(mod.draw(mod.pose_at(clip, i)).render()) for i in range(n)]
            for clip, (n, _, _) in mod.CLIPS.items()
        }
        ink = np.zeros((mod.CELL, mod.CELL), dtype=bool)
        for frames in shots.values():
            for img, _ in frames:
                ink |= img[..., 3] > 0
        rows = np.nonzero(ink.any(axis=1))[0]
        floor_row = int(round(mod.FLOOR))
        top, bottom = int(rows.min()), max(0, floor_row - int(rows.max()))
        idle_ink = np.zeros((mod.CELL, mod.CELL), dtype=bool)
        for img, _ in shots["idle"]:
            idle_ink |= img[..., 3] > 0
        idle_top = int(np.nonzero(idle_ink.any(axis=1))[0].min())
        out = output / type_id
        out.mkdir(parents=True, exist_ok=True)
        stronger = output / f"amethyst_{type_id}"
        stronger.mkdir(parents=True, exist_ok=True)
        lines = []
        widths = {}
        for clip, frames in shots.items():
            cols = np.zeros(mod.CELL, dtype=bool)
            for img, _ in frames:
                cols |= (img[..., 3] > 0).any(axis=0)
            used = np.nonzero(cols)[0]
            half = max(mid - int(used.min()), int(used.max()) + 1 - mid) + 2
            pad = max(0, half - min(mid, mod.CELL - mid))
            cut = (slice(top, floor_row + 1), slice(pad + mid - half, pad + mid + half))
            sheet = np.concatenate(
                [np.pad(img, ((0, 0), (pad, pad), (0, 0)))[cut] for img, _ in frames],
                axis=1,
            )
            Image.fromarray(sheet).save(out / f"{clip}.png")
            variant = np.concatenate(
                [
                    np.pad(recolor(img, em), ((0, 0), (pad, pad), (0, 0)))[cut]
                    for img, em in frames
                ],
                axis=1,
            )
            Image.fromarray(variant).save(stronger / f"{clip}.png")
            n, fps, _ = mod.CLIPS[clip]
            widths[clip] = 2 * half
            lines.append(f'                ("{clip}", {2 * half}, {n}, {fps:g}),')
            if 2 * half * n > 16384:
                print(
                    f"    WARNING: {clip} is {2 * half * n} px wide; a GPU may refuse it"
                )
        idle_half = widths["idle"] // 2
        print(f"--- {type_id} ({mod.TITLE}, {mod.HEIGHT_H} H, cell {mod.CELL}) ---")
        print("dunes_sheets.rs:")
        print(f"            {floor_row + 1 - top},")
        print("\n".join(lines))
        print("enemy_types.yaml:")
        # The origin sits mid-body: halfway up the idle, not up the tallest
        # clip, since a dying Scarab thrown on its back reaches twice as high
        # as it stands.
        print(
            f"    sprite: {{ scale: {SCALE:.7f}, top_padding_px: {idle_top - top}, "
            f"bottom_padding_px: {bottom}, origin_above_feet_px: "
            f"{round((floor_row - idle_top) / 2)} }}"
        )
        print(
            f"    head_px: {{ x: {hx - (mid - idle_half)}, y: {hy - top}, size: {hs} }}"
        )
        print()


# The chapter's boss, its type, the column it is anchored on and the square
# of its first idle frame the screen-edge marker shows, in cell pixels. The
# rig draws the body in the left third of a 576 px cell, so the strike and
# the sweep have room to its right: the anchor is the reared S's base, over
# the middle of the coil, not the cell's middle.
BOSS = ("boss_serpent", "glass_serpent", 175, (262, 430, 72))


def export_boss(output=ASSETS):
    """The Glass Serpent's sheets: one per clip, the anchor on the middle
    column of every frame. A clip's cell is as wide as its farthest reach
    from the anchor either way, which pads the side the body does not reach
    with empty columns; a clip too long for one row of 16384 px wraps onto
    the next, as `atlas_layout` reads it. No amethyst variant: a chapter
    fights its boss once."""
    name, type_id, mid, (hx, hy, hs) = BOSS
    mod = importlib.import_module("." + name, __package__)
    shots = {
        clip: [as_pixels(mod.draw(mod.pose_at(clip, i)).render())[0] for i in range(n)]
        for clip, (n, _, _) in mod.CLIPS.items()
    }
    ink = np.zeros((mod.CELL, mod.CELL), dtype=bool)
    for frames in shots.values():
        for img in frames:
            ink |= img[..., 3] > 0
    # The drift lies on the cell's bottom row: the floor is under it.
    floor_row = mod.CELL - 1
    top = int(np.nonzero(ink.any(axis=1))[0].min())
    height = floor_row + 1 - top
    out = output / type_id
    out.mkdir(parents=True, exist_ok=True)
    lines = []
    widths = {}
    for clip, frames in shots.items():
        cols = np.zeros(mod.CELL, dtype=bool)
        for img in frames:
            cols |= (img[..., 3] > 0).any(axis=0)
        used = np.nonzero(cols)[0]
        half = max(mid - int(used.min()), int(used.max()) + 1 - mid) + 2
        pad = max(0, half - min(mid, mod.CELL - mid))
        cut = (slice(top, floor_row + 1), slice(pad + mid - half, pad + mid + half))
        width = 2 * half
        per_row = min(len(frames), 16384 // width)
        rows = -(-len(frames) // per_row)
        sheet = np.zeros((height * rows, width * per_row, 4), dtype=np.uint8)
        for k, img in enumerate(frames):
            r, c = divmod(k, per_row)
            sheet[r * height : (r + 1) * height, c * width : (c + 1) * width] = np.pad(
                img, ((0, 0), (pad, pad), (0, 0))
            )[cut]
        Image.fromarray(sheet).save(out / f"{clip}.png")
        n, fps, _ = mod.CLIPS[clip]
        widths[clip] = width
        lines.append(f'        ("{clip}", {width}, {n}, {fps:.1f}),')
    idle_half = widths["idle"] // 2
    print(f"--- {type_id} ({mod.TITLE}, {mod.HEIGHT_H} H, cell {mod.CELL}) ---")
    print(f"dunes_sheets.rs: height {height}")
    print("\n".join(lines))
    print("enemy_types.yaml:")
    print(
        f"    sprite: {{ scale: {SCALE:.7f}, top_padding_px: 0, "
        f"bottom_padding_px: 0, origin_above_feet_px: {round(height / 2)} }}"
    )
    print(f"    head_px: {{ x: {hx - (mid - idle_half)}, y: {hy - top}, size: {hs} }}")
