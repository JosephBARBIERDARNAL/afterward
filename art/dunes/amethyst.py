"""The approved stronger palette: charcoal bodies and amethyst glass.

Recolor rendered pixels so local materials (chitin, cloth and spent glass)
follow the same ramp. Alpha, geometry, emissive masks and timing stay intact.
"""

from pathlib import Path

import numpy as np
from PIL import Image

BODY = np.array(
    [
        (8, 7, 11),
        (23, 20, 30),
        (48, 41, 54),
        (81, 72, 89),
        (110, 99, 121),
        (172, 154, 184),
        (230, 217, 239),
    ]
)
GLASS = np.array(
    [(72, 36, 111), (136, 74, 200), (207, 140, 245), (244, 221, 255), (255, 248, 255)]
)


def recolor(image, emissive):
    result = image.copy()
    value = image[..., :3].max(axis=-1).astype(float)
    for channel in range(3):
        body = np.interp(value, [0, 18, 58, 86, 116, 180, 255], BODY[:, channel])
        glass = np.interp(value, [0, 126, 200, 245, 255], GLASS[:, channel])
        result[..., channel] = np.rint(np.where(emissive, glass, body)).clip(0, 255)
    return result


def export_shots(assets):
    """The Heliograph's borrowed Quarry shot, in its own glass color."""
    output = assets / "effects/dunes"
    output.mkdir(parents=True, exist_ok=True)
    source = Path(__file__).resolve().parents[2] / "src/assets/effects/quarry"
    for clip in ("shard", "shard_burst"):
        with Image.open(source / f"quarry_{clip}.png") as image:
            pixels = np.array(image.convert("RGBA"))
        Image.fromarray(recolor(pixels, pixels[..., 3] > 0)).save(
            output / f"amethyst_{clip}.png"
        )
