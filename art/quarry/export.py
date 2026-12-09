"""Render the Quarry bodies' sheets for the game, from their rigs.


Writes one sheet per clip into `src/assets/enemies/<type>/<clip>.png` — a row
of cells, the body standing on the middle of each — and prints the lines
`src/game/assets/quarry_sheets.rs` and `enemies/enemy_types.yaml` must give.

Every clip is authored at the pace it is played, so a frame of the source is
a frame of the sheet: no resampling. A looping clip's frames are its phase
over `[0, 1)`, so the last one is never the first again and none is dropped.

Two things are worked out over all of a body's clips at once, because the
game reads them off the idle sheet and never looks again when the clip
changes: the rows kept, and `bottom_padding_px`. A clip's cell is only as
wide as that clip needs, since the sprite is anchored on the middle of its
frame, but every clip of a body keeps the same height.
"""

from __future__ import annotations

import importlib
from pathlib import Path

import numpy as np
from PIL import Image

from art.pixels import as_pixels
from tinyworld import Canvas, Style

from . import palette
from .palette import OUTLINE, PX_PER_H, RIM, lit, vein
from .parts import shard
from .space import space

ROOT = Path(__file__).resolve().parents[2]
ASSETS = ROOT / "src" / "assets" / "enemies"
EFFECTS = ROOT / "src" / "assets" / "effects" / "quarry"
# Which rig draws which of the chapter's enemy types.
TYPES = {
    "a_knapper": "knapper",
    "b_anvil": "anvil",
    "c_geode": "geode",
    "d_splinter": "splinter",
    "e_lode": "lode",
}
# A world unit is 48 px and the art is drawn at the hero's 68, so a source
# pixel is drawn at this many world units.
SCALE = 48.0 / PX_PER_H


def export(names, vein_name="cobalt", output=ASSETS):
    palette.use_vein(vein_name)
    # A stronger type is the same sheets in another vein, under a name of
    # its own: `ember_knapper` beside `knapper`, as chapter 1 and 2 put
    # `dark_blade_unit` beside `blade_unit`.
    prefix = "" if vein_name == "cobalt" else f"{vein_name}_"
    for name in names:
        # A boss has no stronger type: a chapter fights it once, and the
        # thing a variant is for — telling two of the same body apart in one
        # room — never comes up.
        if prefix and name == "e_lode":
            continue
        mod = importlib.import_module("." + name, __package__)
        type_id = prefix + TYPES[name]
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
        out = output / type_id
        out.mkdir(parents=True, exist_ok=True)
        mid = int(round(mod.MID))
        lines = []
        for clip, frames in shots.items():
            cols = np.zeros(mod.CELL, dtype=bool)
            for img, _ in frames:
                cols |= (img[..., 3] > 0).any(axis=0)
            used = np.nonzero(cols)[0]
            half = max(mid - int(used.min()), int(used.max()) + 1 - mid) + 2
            if half > min(mid, mod.CELL - mid):
                raise SystemExit(
                    f"{name}/{clip}: the frame is anchored on the middle of the cell, so "
                    f"it has to reach {half} px either side of MID={mid}, which a "
                    f"{mod.CELL} px cell cannot do. Put MID at the cell's centre and grow "
                    f"CELL to at least {2 * half}: ink runs from x={int(used.min())} to "
                    f"x={int(used.max())}."
                )
            cut = (slice(top, floor_row + 1), slice(mid - half, mid + half))
            sheet = np.concatenate([img[cut] for img, _ in frames], axis=1)
            Image.fromarray(sheet).save(out / f"{clip}.png")
            n, fps, _ = mod.CLIPS[clip]
            lines.append(f'                ("{clip}", {2 * half}, {n}, {fps:g}),')
            if 2 * half * n > 16384:
                print(
                    f"    WARNING: {clip} is {2 * half * n} px wide; a GPU may refuse it"
                )
        hx, hy, hs = mod.HEAD_PX
        idle_half = Image.open(out / "idle.png").width // mod.CLIPS["idle"][0] // 2
        print(f"--- {type_id} ({mod.TITLE}, {mod.HEIGHT_H} H, cell {mod.CELL}) ---")
        print("quarry_sheets.rs:")
        print(f"            {floor_row + 1 - top},")
        print("\n".join(lines))
        print("enemy_types.yaml:")
        print(
            f"    sprite: {{ scale: {SCALE:.7f}, top_padding_px: 0, "
            f"bottom_padding_px: {bottom}, origin_above_feet_px: "
            f"{round((floor_row - top - bottom) / 2)} }}"
        )
        print(
            f"    head_px: {{ x: {hx - (mid - idle_half)}, y: {hy - top}, size: {hs} }}"
        )
        print()


def shot_sheets(vein_name="cobalt", output=EFFECTS):
    """The Geode's shot and what is left of it, cut from the same crystal as
    the bodies. A chapter that throws another chapter's bolt reads as a
    chapter that borrowed one."""
    palette.use_vein(vein_name)
    stem = "quarry_shard" if vein_name == "cobalt" else f"{vein_name}_shard"
    output.mkdir(parents=True, exist_ok=True)
    # The shard in flight: it turns a whole way over the loop, so the sheet
    # can be played at any speed without a hitch at the wrap.
    side, frames = 24, 12
    palette.use_cell(side)
    row = []
    for i in range(frames):
        f = Canvas(
            size=space.size, style=Style(rim=RIM, rim_strength=0.0, outline=OUTLINE)
        )
        a = 2.0 * np.pi * i / frames
        # Drawn from the middle outward both ways, so the thing spins about
        # its own waist rather than about its root.
        mid = side / 2.0
        base = (mid - 7.0 * np.cos(a), mid - 7.0 * np.sin(a))
        shard(f, base, float(a), 14.0, 3.4, mat=vein(), group="shot", seat=False)
        f.ellipse((mid, mid), (2.2, 2.2), lit(1.0), group="core")
        row.append(as_pixels(f.render())[0])
    Image.fromarray(np.concatenate(row, axis=1)).save(output / f"{stem}.png")

    # And the break: four chips thrown out of where it landed, shrinking.
    side, frames = 28, 8
    palette.use_cell(side)
    row = []
    for i in range(frames):
        f = Canvas(
            size=space.size, style=Style(rim=RIM, rim_strength=0.0, outline=OUTLINE)
        )
        k = i / (frames - 1)
        mid = side / 2.0
        if k < 1.0:
            for j in range(5):
                a = 2.0 * np.pi * (j / 5 + 0.07)
                reach = 2.0 + 9.0 * k
                shard(
                    f,
                    (mid + reach * np.cos(a), mid + reach * np.sin(a)),
                    float(a),
                    6.0 * (1.0 - k),
                    2.0 * (1.0 - k),
                    mat=vein(),
                    group=f"chip{j}",
                    seat=False,
                )
            if k < 0.5:
                f.ellipse(
                    (mid, mid),
                    (4.0 * (1 - 2 * k), 4.0 * (1 - 2 * k)),
                    lit(1.0),
                    group="flash",
                )
        row.append(as_pixels(f.render())[0])
    Image.fromarray(np.concatenate(row, axis=1)).save(output / f"{stem}_burst.png")
    print(f"--- the shot, {vein_name} ---")
    print("quarry_sheets.rs:")
    print(f'    ("{stem}", "effects/quarry/{stem}.png", 24, 12),')
    print(f'    ("{stem}_burst", "effects/quarry/{stem}_burst.png", 28, 8),')
