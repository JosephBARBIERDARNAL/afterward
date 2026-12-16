"""Recolor the approved Marsh sheets into ivory/crimson stronger alternatives.

Run with `uv run art/marsh/stronger_variants.py` after exporting
normal sheets. Alpha, cell layout, and frame timing are preserved exactly.
"""

import re
from pathlib import Path

import numpy as np
from PIL import Image, ImageDraw

ROOT = Path(__file__).resolve().parents[2]
ASSETS = ROOT / "src/assets"
ACTORS = ("crimson_duelist", "hooded_warden", "reed_stilt", "chain_reaper")
# The spells the stronger casters throw, recolored; the spirit is the boss's.
SPELLS = ("marsh_orb", "marsh_orb_burst")


def ivory_crimson(image):
    pixels = np.array(image.convert("RGBA"))
    rgb = pixels[..., :3].astype(float)
    red, green, blue = np.moveaxis(rgb, -1, 0)
    value = rgb.max(axis=-1)
    # Teal includes the faint body aura and back gills as well as solid blades.
    teal = (green > red + 2) & (blue > red + 2) & (green >= blue * 0.95)
    crimson = (red > green * 1.4) & (red > blue * 1.1)
    emissive = teal | crimson
    # Keep voids and the deepest outlines dark, preserving the existing joints.
    body = ~emissive & (value > 12)
    ramp = np.array(
        [
            (58, 57, 55),
            (115, 113, 104),
            (179, 176, 160),
            (225, 222, 204),
            (245, 242, 226),
            (255, 253, 240),
        ]
    )
    for channel in range(3):
        ivory = np.interp(value, [12, 25, 45, 75, 130, 255], ramp[:, channel])
        rgb[..., channel] = np.where(body, ivory, rgb[..., channel])
    # Preserve the intensity ramp of every particle and flare, in red/pink.
    for channel, scale in enumerate((1.0, 0.12, 0.28)):
        rgb[..., channel] = np.where(emissive, value * scale, rgb[..., channel])
    pixels[..., :3] = np.rint(rgb).clip(0, 255).astype(np.uint8)
    return Image.fromarray(pixels)


def export_variants(output=ASSETS, update_catalogs=False):
    for actor in ACTORS:
        folder = output / "enemies" / f"dark_{actor}"
        folder.mkdir(parents=True, exist_ok=True)
        sources = sorted((output / "enemies" / actor).glob("*.png"))
        for old in folder.glob("*.png"):
            if old.name not in {path.name for path in sources}:
                old.unlink()
        for path in sources:
            with Image.open(path) as image:
                ivory_crimson(image).save(folder / path.name)
    for spell in SPELLS:
        path = output / "effects/marsh" / f"{spell}.png"
        with Image.open(path) as image:
            ivory_crimson(image).save(path.with_name(f"crimson_{spell}.png"))

    if not update_catalogs:
        return
    # Each stronger type has combat data of its own (its twist): only the
    # fields that place its sheets are brought over from its base.
    path = output / "enemies/enemy_types.yaml"
    data = path.read_text()
    for actor in ACTORS:
        blocks = {}
        for name in (actor, f"dark_{actor}"):
            match = re.search(rf"(?ms)^  {name}:\n.*?(?=^  \w+:|\Z)", data)
            if match is None:
                raise ValueError(f"missing profile for {name}")
            blocks[name] = match
        base = blocks[actor].group()
        dark = blocks[f"dark_{actor}"]
        block = dark.group()
        for field in ("sprite", "head_px"):
            line = re.search(rf"(?m)^    {field}:.*$", base)
            if line is not None:
                block = re.sub(rf"(?m)^    {field}:.*$", line.group(), block)
        data = data[: dark.start()] + block + data[dark.end() :]
    path.write_text(data)


def preview():
    canvas = Image.new("RGB", (780, 4 * 184 + 40), "#162A28")
    pen = ImageDraw.Draw(canvas)
    pen.text((165, 12), "REGULAR", fill="#E7EDDE")
    pen.text((535, 12), "IVORY / CRIMSON", fill="#E7EDDE")
    for row, actor in enumerate(ACTORS):
        for column, prefix in enumerate(("", "dark_")):
            with Image.open(
                ASSETS / "enemies" / f"{prefix}{actor}" / "idle.png"
            ) as sheet:
                cell = sheet.crop((0, 0, sheet.width // 40, sheet.height))
                box = cell.getbbox()
                if box:
                    cell = cell.crop(box)
                cell.thumbnail((350, 145), Image.Resampling.NEAREST)
                cell = cell.resize(
                    (cell.width * 2, cell.height * 2), Image.Resampling.NEAREST
                )
                cell.thumbnail((350, 145), Image.Resampling.NEAREST)
                x = column * 390 + (390 - cell.width) // 2
                y = 40 + row * 184 + 145 - cell.height
                canvas.paste(cell, (x, y), cell)
        pen.text(
            (12, 40 + row * 184 + 151), actor.replace("_", " ").upper(), fill="#E7EDDE"
        )
    out = ROOT / "target/marsh-concepts/ivory-crimson-comparison.png"
    out.parent.mkdir(parents=True, exist_ok=True)
    canvas.save(out)
    print(out)
