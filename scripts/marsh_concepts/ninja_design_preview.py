"""Compare three head/sword studies on the same Jade ninja body and timing.

Run with `uv run scripts/marsh_concepts/ninja_design_preview.py`.
Writes one idle/slash GIF per design and a head close-up comparison PNG.
"""

# /// script
# dependencies = ["numpy", "pillow"]
# ///

import numpy as np
import palette
from ninja_designs import DESIGNS
from ninja_experiment import BG, CELL, FLOOR, OUT, draw, pose_at
from PIL import Image, ImageDraw
from render import save_gif


def main():
    out = OUT / "head-sword-designs"
    out.mkdir(parents=True, exist_ok=True)
    palette.use_cell(CELL)
    closeups = Image.new("RGB", (330 * 3, 390), BG)
    for column, (design, title) in enumerate(DESIGNS.items()):
        poses = [pose_at("guard", int(i * 20 / 30)) for i in range(24)]
        poses += [pose_at("slash", i) for i in range(66)]
        shots = [draw(pose, design) for pose in poses]
        frames = []
        for shot in shots:
            tile = Image.new("RGB", (230, 170), BG)
            sprite = Image.fromarray(shot).crop((25, 60, 255, 230))
            tile.paste(sprite, (0, 0), sprite)
            ImageDraw.Draw(tile).line(
                (0, FLOOR - 59, 230, FLOOR - 59), fill=(51, 73, 63)
            )
            tile = tile.resize((920, 680), Image.Resampling.NEAREST)
            ImageDraw.Draw(tile).text((24, 22), title, fill=(180, 203, 190))
            frames.append(np.asarray(tile))
        save_gif(out / f"{design}.gif", frames, 30)
        Image.fromarray(frames[0]).save(out / f"{design}.png")
        head = Image.fromarray(shots[0]).crop((100, 128, 137, 168))
        panel = Image.new("RGB", head.size, BG)
        panel.paste(head, (0, 0), head)
        panel = panel.resize((296, 320), Image.Resampling.NEAREST)
        closeups.paste(panel, (column * 330 + 17, 45))
        ImageDraw.Draw(closeups).text(
            (column * 330 + 16, 16), title, fill=(180, 203, 190)
        )
        print(out / f"{design}.gif")
    closeups.save(out / "heads.png")


if __name__ == "__main__":
    main()
