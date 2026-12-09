"""Render the monsters' sheets for the game, from their rigs.


Writes one sheet per clip into `src/assets/enemies/<monster>/<clip>.png` (a
row of cells, the body standing on the middle of each) and the same for the
forged monster into `dark_<monster>/`, and prints the lines
`src/game/assets/monster_sheets.rs` and `enemies/enemy_types.yaml` must
give.

The forged monsters are the same bodies recoloured, as chapter 1's dark
robots are. Chapter 1 takes its elite's chassis down and leaves its lights
alone, so the lights are what the eye finds. The body here is taken down the
same 0.72 and has its violet drained with it, and both lights move: the red
of an eye goes to an ember that burns white at its hottest, and the cold
backlight the city lays along a right-facing edge goes to a dull ember of
its own. The recolour is done on the rendered pixels rather than on a second
palette because every rig carries local materials besides the shared ones --
the cat's coat, the mage's robe, the brute's hide -- which a palette swap
would leave behind.

Every clip is authored at the pace it is played, so a frame of the source is
a frame of the sheet: no resampling. A looping clip's frames are its phase
over `[0, 1)`, so the last one is never the first again and none is dropped.

Two things are the same for every clip of a monster and so are worked out
over all of them at once: the rows kept, because the game reads
`top_padding_px` off the idle sheet and never looks again when the clip
changes, and `bottom_padding_px`, which is the gap the mad ghost hangs
above the floor on. Widths are per clip, because the sprite is anchored on
the middle of its frame and so may be as wide as that clip needs: the
abomination's lash reaches 2.3 H and its idle does not.
"""

from __future__ import annotations

import colorsys
import importlib
from pathlib import Path

import numpy as np
from PIL import Image

from art.pixels import as_pixels

from . import palette
from .palette import PX_PER_H

ROOT = Path(__file__).resolve().parents[2]
ASSETS = ROOT / "src" / "assets" / "enemies"
MONSTERS = ["abomination", "mage", "catto", "mad_ghost"]
# A world unit is 48 px and the art is drawn at the hero's 68, so a source
# pixel is drawn at this many world units.
SCALE = 48.0 / PX_PER_H

# The forge. The body goes down to chapter 1's own value and loses half its
# violet on the way; the ember hue every light is turned to; how far the
# hottest of them burn through to white.
BODY_VALUE = 0.72
BODY_DRAIN = 0.5
BODY_HUE = 0.07
EYE_HUE = 0.105
EYE_VALUE = 1.3
EYE_WHITE = 0.55
IVORY = (1.0, 0.88, 0.62)
BONE_MIX = 0.6
# Teeth and claws are the one pale thing on a monster: nothing of a body's
# ramp reaches this value, and nothing else this pale is as grey.
BONE_VALUE = 0.28
BONE_SAT = 0.28
# The ember the city's cold backlight is replaced by. It is mixed in at the
# rig's own strength, over the forged body, exactly where the renderer put
# the cold one -- the rim lies over the whole top surface of the cat and the
# brute, not just an edge, so where it falls is not worth guessing at. It is
# darker than the light it replaces because it has to be: against a pink
# dusk an orange of the same value advances where a blue-violet recedes, and
# a bright one fills the mass in until the body stops being a hole.
EMBER_RIM = "#b35f1c"


def forged(rgb: np.ndarray, lit: np.ndarray) -> np.ndarray:
    """A sheet's pixels as the forged monster's, the rim not yet on it.
    `lit` marks the emissive ones, which are the eyes."""
    out = rgb.copy()
    flat = rgb.reshape(-1, 3) / 255.0
    glow = lit.reshape(-1)
    res = out.reshape(-1, 3)
    for n, (r, g, b) in enumerate(flat):
        h, s, v = colorsys.rgb_to_hsv(r, g, b)
        if glow[n] or (s > 0.5 and (h < 0.08 or h > 0.9)):
            # An eye, or what an attack throws and what is seen inside a
            # body opened up: the one red there was, turned ember. Only its
            # hot end whitens, so a dim eye stays a colour and a lit one
            # reads as a core.
            white = EYE_WHITE * max(0.0, (v - 0.5) / 0.5)
            mixed = colorsys.hsv_to_rgb(
                EYE_HUE, min(1.0, s * 0.9) * (1 - white), min(1.0, v * EYE_VALUE)
            )
        elif s < BONE_SAT and v > BONE_VALUE:
            mixed = [
                c * (1 - BONE_MIX) + t * BONE_MIX for c, t in zip((r, g, b), IVORY)
            ]
        else:
            mixed = colorsys.hsv_to_rgb(BODY_HUE, s * (1 - BODY_DRAIN), v * BODY_VALUE)
        res[n] = [round(c * 255) for c in mixed]
    return out


def render(mod, clip, rim: bool = True):
    """The frames of `clip`, each (RGBA, emissive mask). Without `rim` the
    city's backlight is left off, which is how the forged sheet is told
    where it fell: the two renders differ on exactly those pixels."""
    palette.use_cell(mod.CELL)
    was = mod.RIM_STRENGTH
    mod.RIM_STRENGTH = was if rim else 0.0
    try:
        return [
            as_pixels(mod.draw(mod.pose_at(clip, i)).render())
            for i in range(mod.CLIPS[clip][0])
        ]
    finally:
        mod.RIM_STRENGTH = was


def export(names, output=ASSETS):
    for name in names:
        mod = importlib.import_module("." + name, __package__)
        shots = {clip: render(mod, clip) for clip in mod.CLIPS}
        bare = {clip: render(mod, clip, rim=False) for clip in mod.CLIPS}
        ink = np.zeros((mod.CELL, mod.CELL), dtype=bool)
        for frames in shots.values():
            for img, _ in frames:
                ink |= img[..., 3] > 0
        # The rows kept run from the highest ink of any clip down to the
        # floor, which is not the bottom of the cell: a cell is as tall as it
        # is wide, and the abomination's is three times the animal so its
        # lash has room. What is left under the ink is the gap the mad ghost
        # hangs above the ground on.
        rows = np.nonzero(ink.any(axis=1))[0]
        floor_row = int(round(mod.FLOOR))
        top, bottom = int(rows.min()), max(0, floor_row - int(rows.max()))
        out = output / name
        dark = output / f"dark_{name}"
        for folder in (out, dark):
            folder.mkdir(parents=True, exist_ok=True)
        mid = int(round(mod.MID))
        lines = []
        for clip, frames in shots.items():
            cols = np.zeros(mod.CELL, dtype=bool)
            for img, _ in frames:
                cols |= (img[..., 3] > 0).any(axis=0)
            used = np.nonzero(cols)[0]
            half = max(mid - int(used.min()), int(used.max()) + 1 - mid) + 2
            half = min(half, mid, mod.CELL - mid)
            cut = (slice(top, floor_row + 1), slice(mid - half, mid + half))
            sheet = np.concatenate([img[cut] for img, _ in frames], axis=1)
            glow = np.concatenate([em[cut] for _, em in frames], axis=1)
            Image.fromarray(sheet).save(out / f"{clip}.png")
            # The same body under the forge: lit from the pixels the city's
            # backlight never reached, then given an ember one in its place,
            # on exactly the pixels it did.
            flat = np.concatenate([img[cut] for img, _ in bare[clip]], axis=1)
            rim = (flat[..., :3] != sheet[..., :3]).any(axis=-1)
            art = sheet.copy()
            art[..., :3] = forged(flat[..., :3], glow)
            ember = np.array([int(EMBER_RIM[i : i + 2], 16) for i in (1, 3, 5)])
            art[rim, :3] = np.round(
                art[rim, :3] * (1 - mod.RIM_STRENGTH) + ember * mod.RIM_STRENGTH
            ).astype(np.uint8)
            art[sheet[..., 3] == 0] = 0
            Image.fromarray(art).save(dark / f"{clip}.png")
            n, fps, _ = mod.CLIPS[clip]
            lines.append(f'            ("{clip}", {2 * half}, {n}, {fps:g}),')
        hx, hy, hs = mod.HEAD_PX
        idle_half = Image.open(out / "idle.png").width // mod.CLIPS["idle"][0] // 2
        print(
            f"--- {name} and dark_{name} ({mod.TITLE}, {mod.HEIGHT_H} H, cell {mod.CELL}) ---"
        )
        print("\n".join(lines))
        print(f"        frame_height: {floor_row + 1 - top},")
        print(
            f"    sprite: {{ scale: {SCALE:.7f}, top_padding_px: 0, "
            f"bottom_padding_px: {bottom}, origin_above_feet_px: "
            f"{round((floor_row - top - bottom) / 2)} }}"
        )
        print(
            f"    head_px: {{ x: {hx - (mid - idle_half)}, y: {hy - top}, size: {hs} }}"
        )
        print()
