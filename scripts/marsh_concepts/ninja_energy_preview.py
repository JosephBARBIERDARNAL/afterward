"""Sharp ninja head, haunted blade, and restrained teal energy studies.

Run with `uv run scripts/marsh_concepts/ninja_energy_preview.py`.
Only writes standalone previews under target/marsh-concepts/ninja-experiment/.
"""

# /// script
# dependencies = ["numpy", "pillow"]
# ///

import math

import numpy as np
import palette
from ninja_experiment import BG, CELL, FLOOR, OUT, draw, pose_at
from PIL import Image, ImageDraw, ImageFilter
from render import save_gif

TEAL = (56, 204, 183)


def energy_frame(
    pose,
    phase,
    attack_frame=None,
    *,
    shot=None,
    accent=(78, 204, 163),
    color=TEAL,
    weapon_length=66,
    weapon_half=8,
    transparent=False,
):
    charging = attack_frame is not None and 3 <= attack_frame <= 21
    charge = (attack_frame - 3) / 18 if charging else 0
    release_age = attack_frame - 23 if attack_frame is not None else -1
    release = (1 - release_age / 11) ** 1.5 if 0 <= release_age <= 11 else 0
    shot = draw(pose, "combined") if shot is None else shot
    size = (shot.shape[1], shot.shape[0])
    sprite = Image.fromarray(shot)
    blade = np.all(shot[..., :3] == accent, axis=2) & (shot[..., 3] > 0)
    body = (shot[..., 3] > 0) & ~blade
    sword_halo = np.asarray(
        Image.fromarray(blade.astype(np.uint8) * 255).filter(
            ImageFilter.GaussianBlur(3.6)
        )
    )
    body_halo = np.asarray(
        Image.fromarray(body.astype(np.uint8) * 255).filter(
            ImageFilter.GaussianBlur(2.6)
        )
    )
    pulse = 0.88 + 0.12 * math.sin(math.tau * phase)
    alpha = np.clip(
        sword_halo * (0.90 + charge * 0.90 + release * 0.80) * pulse
        + body_halo * (0.18 + charge * 0.10),
        0,
        255,
    ).astype(np.uint8)
    glow = Image.new("RGBA", size, color)
    glow.putalpha(Image.fromarray(alpha))
    motes = Image.new("RGBA", size)
    pen = ImageDraw.Draw(motes)
    ca, sa = math.cos(pose.blade), math.sin(pose.blade)
    base = (pose.hand[0] + ca * 4, pose.hand[1] + sa * 4)

    # Sparse drifting fragments follow the blade's edges, leaving its jade
    # face and chipped outline readable. No white bloom over the blade.
    count = 14 if charging else 8
    for n in range(count):
        life = (
            ((attack_frame - 3) / 12 + n / count) % 1
            if charging
            else (phase + n / count) % 1
        )
        strength = math.sin(math.pi * life) ** 2
        along = (9 + (n * 17 % 49) + life * 3) * weapon_length / 66
        side = -1 if n % 2 else 1
        across = (
            side * (weapon_half + 1 + 29 * (1 - life) ** 1.2)
            if charging
            else side * (weapon_half + 2 + life * 6)
        )
        x = base[0] + ca * along - sa * across
        y = base[1] + sa * along + ca * across - life * 3
        mote_color = (*color, round((165 if charging else 130) * strength))
        if charging:
            # The tail lies farther from the blade than the leading particle:
            # motes visibly converge instead of drifting away during the hold.
            tail = (x - sa * side * 4, y + ca * side * 4)
        else:
            tail = (x - ca * 4, y - sa * 4)
        pen.line(
            [(round(tail[0]), round(tail[1])), (round(x), round(y))],
            fill=mote_color,
            width=1,
        )
        if n % 3 == 0:
            pen.point((round(x + sa * 2), round(y - ca * 2)), fill=mote_color)

    # Fainter motes by the shoulder and flank: no trailing cloth shape.
    for n in range(3):
        life = (
            ((attack_frame - 3) / 16 + n / 3) % 1 if charging else (phase + n / 3) % 1
        )
        x = pose.chest[0] - 10 - n * 3 - life * 3
        y = pose.chest[1] + 8 + n * 12 - life * 15
        if charging:
            start = (pose.chest[0] - 12 - n * 2, pose.chest[1] + 12 + n * 10)
            target = (base[0] + ca * 8, base[1] + sa * 8)
            x = start[0] + (target[0] - start[0]) * life
            y = start[1] + (target[1] - start[1]) * life
        strength = math.sin(math.pi * life) ** 2
        pen.line(
            [(round(x), round(y + 2)), (round(x), round(y))],
            fill=(*color, round((85 if charging else 65) * strength)),
            width=1,
        )

    canvas = Image.new("RGBA", size, (0, 0, 0, 0) if transparent else (*BG, 255))
    if not transparent:
        ImageDraw.Draw(canvas).line(
            (0, FLOOR + 1, size[0], FLOOR + 1), fill=(51, 73, 63, 255)
        )
    canvas = Image.alpha_composite(canvas, glow)
    canvas = Image.alpha_composite(canvas, motes)
    # Ambient energy stays behind the opaque character, preserving the cloth.
    canvas = Image.alpha_composite(canvas, sprite)
    if release:
        burst = Image.new("RGBA", size)
        pen = ImageDraw.Draw(burst)
        # The release is a sheath on the current blade contour. Both the flare
        # and its short filaments turn and move with the sword throughout the cut.
        blade_mask = Image.fromarray(blade.astype(np.uint8) * 255)
        expanded = np.asarray(blade_mask.filter(ImageFilter.MaxFilter(5)))
        rim = np.clip(expanded.astype(float) - np.asarray(blade_mask), 0, 255)
        sheath = Image.new(
            "RGBA", size, tuple(min(255, v + d) for v, d in zip(color, (33, 27, 22)))
        )
        sheath.putalpha(Image.fromarray((rim * 0.65 * release).astype(np.uint8)))
        for n in range(8):
            along = (8 + (n * 7 + release_age * 1.6) % 50) * weapon_length / 66
            side = -1 if n % 2 else 1
            points = []
            for u, v in (
                (along - 4, side * weapon_half),
                (along, side * (weapon_half + 3 + release * 2)),
                (along + 3, side * weapon_half),
            ):
                points.append(
                    (round(base[0] + ca * u - sa * v), round(base[1] + sa * u + ca * v))
                )
            pen.line(
                points,
                fill=(*color, round(155 * release)),
                width=1,
            )
        canvas = Image.alpha_composite(canvas, sheath)
        canvas = Image.alpha_composite(
            canvas, burst.filter(ImageFilter.GaussianBlur(2))
        )
        canvas = Image.alpha_composite(canvas, burst)
    return canvas if transparent else canvas.convert("RGB")


def main():
    out = OUT / "combined-energy"
    out.mkdir(parents=True, exist_ok=True)
    palette.use_cell(CELL)
    for clip, count, fps in (("guard", 40, 20), ("run", 16, 24), ("slash", 66, 30)):
        frames = []
        for i in range(count):
            phase = i / (count - 1) if clip == "slash" else i / count
            tile = energy_frame(
                pose_at(clip, i), phase, i if clip == "slash" else None
            ).crop((25, 50, 255, 230))
            tile = tile.resize((920, 720), Image.Resampling.NEAREST)
            ImageDraw.Draw(tile).text(
                (24, 22), f"JADE NINJA / {clip.upper()}", fill=(180, 203, 190)
            )
            frames.append(np.asarray(tile))
            if clip == "slash" and i in (18, 23, 27):
                tile.save(out / f"slash_{i}.png")
        save_gif(out / f"{clip}.gif", frames, fps)
        Image.fromarray(frames[0]).save(out / f"{clip}.png")
        print(out / f"{clip}.gif")


if __name__ == "__main__":
    main()
