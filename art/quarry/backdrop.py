"""The Cobalt Quarry's backdrop, made out of a skyline the game already has.


Reads `background/city/night-stars/layer-{1..5}.png` — the craftpix skyline
nothing in the game uses — recolours it into the chapter's own blues, grows
crystal out of its rooflines, and writes the result to
`background/quarry/`, at the pack's own 576 x 324.

The buildings are the pack's. Nothing here draws a tower: a skyline hand-cut
beside a bought one reads as two different cities, and the chapter is still
the same drowned city as the other three. What is added is the two things
that make it chapter 4 — the colour, and the seam.

- COLOUR. Every layer is mapped through a ramp of its own by luminance, so
  the pack's own shapes and lit windows survive while the whole thing comes
  into the eight colours the golems are cut from. The ramps darken as the
  rows come forward, because the light is behind the skyline: a near tower
  is nearly black and a far one is washed toward the sky.
- THE SEAM. Crystal is grown out of the actual rooflines, found per column
  off each layer's own alpha, so a shard always stands on a building rather
  than beside one. It is the only saturated thing in the picture and it is
  the brightest, which is the chapter's rule on the bodies too.
"""

from __future__ import annotations

import math
import random
from pathlib import Path

import numpy as np
from PIL import Image, ImageColor, ImageDraw

from tinyworld import Canvas, Frame

ROOT = Path(__file__).resolve().parents[2]
# The skyline this is cut from: the one profile of the city pack that no
# chapter plays in (`src/assets/unused/loose.md`).
SOURCE = ROOT / "src" / "assets" / "background" / "city" / "night-stars"
OUT = ROOT / "src" / "assets" / "background" / "quarry"
LAYERS = 5


def ramp(colors):
    """A lookup from 0..255 of luminance to one of `colors`, evenly spread."""
    stops = np.array(
        [[int(c[i : i + 2], 16) for i in (1, 3, 5)] for c in colors], dtype=np.float64
    )
    table = np.zeros((256, 3), dtype=np.uint8)
    for value in range(256):
        k = value / 255.0 * (len(stops) - 1)
        i = min(len(stops) - 2, int(k))
        table[value] = np.clip(stops[i] + (stops[i + 1] - stops[i]) * (k - i), 0, 255)
    return table


# One ramp a layer, back to front. The sky keeps a range wide enough for the
# pack's stars and clouds; every row of towers after it is flatter and
# darker than the one behind, which is what makes the depth read without a
# single pixel of the shapes changing.
RAMPS = [
    # the sky, and the clouds the pack drew in it
    ramp(["#101A38", "#1A2A58", "#27407C", "#3A5CA4", "#5C86C8", "#A8C8EC"]),
    ramp(["#2A3860", "#36487C", "#45599C", "#5C72B4", "#95AAD4"]),
    ramp(["#202C50", "#2A3A68", "#374C88", "#4C62A0", "#8296C4"]),
    ramp(["#16203C", "#1E2C52", "#293A6C", "#3A4E8C", "#6E82B4"]),
    ramp(["#0D1326", "#141E3C", "#1E2C58", "#2C3E72", "#5468A0"]),
]
# What the seam does on each row: how many shards, how long, and the three
# colours they are cut from. Small, and held well under the crystal on the
# bodies: the backdrop is drawn 13.5 H tall, so a 40 px spire is already
# most of a hero high in the room, and a seam cut for the picture rather
# than for the game turns into pale blades floating behind the fight.
SEAMS = [
    None,  # nothing grows in the sky
    {
        "count": 4,
        "length": (9, 18),
        "dark": "#1B3C6E",
        "lit": "#27547F",
        "edge": "#5E82AC",
    },
    {
        "count": 5,
        "length": (11, 24),
        "dark": "#153E7A",
        "lit": "#2A6BA8",
        "edge": "#7FA8CC",
    },
    {
        "count": 5,
        "length": (14, 30),
        "dark": "#103A82",
        "lit": "#2B7AC2",
        "edge": "#9CC8EC",
    },
    {
        "count": 4,
        "length": (18, 40),
        "dark": "#0E2385",
        "lit": "#2E86D4",
        "edge": "#B4DCF8",
    },
]


def recolour(image: Image.Image, table: np.ndarray) -> Image.Image:
    """The pack's pixels, mapped by how light they are into one of `RAMPS`."""
    source = np.asarray(image.convert("RGBA")).astype(np.float64)
    luma = (
        0.2126 * source[..., 0] + 0.7152 * source[..., 1] + 0.0722 * source[..., 2]
    ).astype(np.uint8)
    out = np.zeros_like(source, dtype=np.uint8)
    out[..., :3] = table[luma]
    out[..., 3] = source[..., 3].astype(np.uint8)
    return Image.fromarray(out)


def rooflines(image: Image.Image) -> list[int | None]:
    """For each column, the topmost row the layer has anything on: where a
    shard growing out of this row of towers has to stand."""
    alpha = np.asarray(image.convert("RGBA"))[..., 3] > 0
    tops: list[int | None] = []
    for x in range(alpha.shape[1]):
        rows = np.nonzero(alpha[:, x])[0]
        tops.append(int(rows.min()) if len(rows) else None)
    return tops


def grow(image: Image.Image, seam, seed: int) -> Image.Image:
    """Crystal out of the rooflines: a dark facet, a lit one, and a hot edge
    along the ridge between them — the same three steps the bodies' shards
    are cut in, at the size a backdrop can carry."""
    standing = [(x, top) for x, top in enumerate(rooflines(image)) if top is not None]
    if not standing:
        return image
    canvas = Canvas(image.size)

    def paint(points, color, *, line=False):
        # The borrowed skyline's historical Pillow masks keep its exact pixel edges.
        mask = Image.new("L", image.size)
        pen = ImageDraw.Draw(mask)
        if line:
            pen.line(points, fill=255, width=1)
        else:
            pen.polygon(points, fill=255)
        colors = np.broadcast_to(
            np.array(ImageColor.getrgb(color)), (*np.asarray(mask).shape, 3)
        )
        canvas.paint(np.asarray(mask) > 0, colors, lines=False, outline=False)

    rng = random.Random(seed)
    # Spread the shards across the width rather than letting the seed clump
    # them: a skyline with every spire in one place is a mistake, not a vein.
    step = len(standing) // seam["count"]
    for i in range(seam["count"]):
        x, top = standing[
            min(len(standing) - 1, i * step + rng.randrange(0, max(1, step)))
        ]
        y = top + rng.randrange(0, 6)
        length = rng.randrange(*seam["length"])
        half = max(2, length // 7)
        angle = -math.pi / 2 + rng.uniform(-0.4, 0.4)
        ca, sa = math.cos(angle), math.sin(angle)
        nx, ny = -sa, ca
        tip = (x + ca * length, y + sa * length)
        sx, sy = x + ca * length * 0.3, y + sa * length * 0.3
        paint(
            [
                (x - nx * half * 0.5, y - ny * half * 0.5),
                (sx - nx * half, sy - ny * half),
                tip,
                (x, y),
            ],
            seam["dark"],
        )
        paint(
            [
                (x, y),
                tip,
                (sx + nx * half, sy + ny * half),
                (x + nx * half * 0.5, y + ny * half * 0.5),
            ],
            seam["lit"],
        )
        paint([(x, y), tip], seam["edge"], line=True)
    rgba = np.array(image.convert("RGBA"))
    rendered = canvas.render()
    rgba[canvas.alpha] = rendered.rgba[canvas.alpha]
    return Image.fromarray(Frame(rgba, rendered.emissive).rgba)


def export(output=OUT):
    output.mkdir(parents=True, exist_ok=True)
    layers = []
    for i in range(1, LAYERS + 1):
        layer = recolour(Image.open(SOURCE / f"layer-{i}.png"), RAMPS[i - 1])
        seam = SEAMS[i - 1]
        if seam:
            layer = grow(layer, seam, 20 + i)
        layer.save(output / f"layer-{i}.png")
        layers.append(layer)
    preview = layers[0].copy()
    for layer in layers[1:]:
        preview.alpha_composite(layer)
    preview.save(output / "preview.png")
    print(f"wrote {LAYERS} layers and a preview to {output}")
