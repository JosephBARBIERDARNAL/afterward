"""Reproducible cut-paper scenery, tiles and folded versions of shared props.

Scenery is original artwork. Prop silhouettes retain the existing licensed
sci-fi pack's alpha and frame cells, so their shared collision stays accurate.
Only their surfaces change: paper grain, cut edges, folds and paper rosettes.
"""

from __future__ import annotations

import math
import shutil
from pathlib import Path

import numpy as np
from PIL import Image, ImageFilter

from tinyworld import Canvas, Material, Style

ROOT = Path(__file__).resolve().parents[2]
ASSETS = ROOT / "src/assets"
SIZE = (1672, 941)
STYLE = Style(outline="#C8C8C8", rim="#FFFFFF", rim_strength=0)


def stock(value):
    return Material([f"#{value:02X}{value:02X}{value:02X}"], rim=False, dither=0)


def polygon(canvas, points, value):
    return canvas.polygon(points, stock(value), lines=False, outline=False)


def rectangle(canvas, x, y, w, h, value):
    return polygon(canvas, [(x, y), (x + w, y), (x + w, y + h), (x, y + h)], value)


def paper_image(canvas, seed):
    """Fine neutral fibers within one tile's bounds."""
    rgba = canvas.render().rgba.copy()
    rng = np.random.default_rng(seed)
    grain = rng.choice([-2, -1, 0, 0, 0, 0, 1], rgba.shape[:2])
    rgba[..., :3] = np.clip(rgba[..., :3].astype(int) + grain[..., None], 0, 255)
    return Image.fromarray(rgba)


def backdrop(output):
    """Export the approved paper relief sources as independent parallax planes."""
    output.mkdir(parents=True, exist_ok=True)
    sky = Canvas(SIZE, STYLE)
    rectangle(sky, 0, 0, *SIZE, 249)
    sky_image = paper_image(sky, 600)
    sky_image.save(output / "layer-1.png")
    preview = sky_image.copy()
    for index, name in enumerate(
        ("distant-woodland", "hills", "hanging-shapes", "depth", "overhead"), start=2
    ):
        source = Path(__file__).parent / "sources" / f"{name}.png"
        layer = Image.open(source).convert("RGBA")
        if layer.size != SIZE:
            # Keep generated source pixels intact when its transparent canvas
            # differs by a pixel from the shared parallax plane.
            if (
                max(
                    abs(actual - expected) for actual, expected in zip(layer.size, SIZE)
                )
                > 1
            ):
                raise ValueError(f"{source} does not fit the paper backdrop canvas")
            plane = Image.new("RGBA", SIZE)
            plane.alpha_composite(layer)
            layer = plane
            layer.save(output / f"layer-{index}.png")
        else:
            shutil.copyfile(source, output / f"layer-{index}.png")
        preview.alpha_composite(layer)
    preview.save(output / "preview.png")


def prop_frame(source, name, frame):
    """Keep every source cell's alpha, including any solid prop's silhouette."""
    alpha = np.asarray(source.convert("RGBA"))[..., 3]
    height, width = alpha.shape
    canvas = Canvas((width, height), STYLE)
    colors = np.full((height, width, 3), 246)
    canvas.paint(alpha > 0, colors, lines=False, outline=False)
    structural = any(
        part in name
        for part in ("block", "cap", "trim", "plate", "slab", "step", "panel", "frame")
    )
    if not structural:
        yy, xx = np.mgrid[:height, :width]
        fold = (xx / max(1, width) + yy / max(1, height)) > 1
        canvas.paint(
            (alpha > 0) & fold, np.full_like(colors, 231), lines=False, outline=False
        )
    if "fan" in name:
        # Animated folded-paper rosettes occupy the original fan's frame.
        for spoke in range(8):
            angle = (spoke + frame / 4) * math.tau / 8
            cx, cy = width / 2, height / 2
            radius = min(width, height) * 0.37
            points = [
                (cx, cy),
                (cx + math.cos(angle) * radius, cy + math.sin(angle) * radius),
                (
                    cx + math.cos(angle + 0.5) * radius,
                    cy + math.sin(angle + 0.5) * radius,
                ),
            ]
            shape = canvas.geometry.poly(points)
            canvas.draw(
                shape,
                stock(218 if spoke % 2 else 252),
                clip=alpha > 0,
                lines=False,
                outline=False,
            )
    rgba = np.array(paper_image(canvas, 630))
    # An ink edge inside the source silhouette, never expanding solid shapes.
    mask = Image.fromarray(alpha)
    inner = np.asarray(mask.filter(ImageFilter.MinFilter(3)))
    if not structural:
        rgba[(alpha > 0) & (inner == 0), :3] = 100
    rgba[..., 3] = alpha
    return Image.fromarray(rgba)


def relief(textures):
    """Authored torn lips and a lifted corner over the common paper grain."""
    rng = np.random.default_rng(661)
    edge = Canvas((1024, 64), STYLE)
    xs = np.arange(1024)
    # Repeatable torn contour: the endpoints meet at the texture seam.
    torn = 33 + 2 * np.sin(xs * math.tau / 128) + rng.integers(-2, 3, 1024)
    torn[-1] = torn[0]
    for spread in range(14, 0, -1):
        points = [(0, 0), (1023, 0)] + [
            (int(x), float(torn[x] + spread)) for x in xs[::-1]
        ]
        polygon(edge, points, 249 - (14 - spread) * 3)
    polygon(
        edge,
        [(0, 0), (1023, 0)] + [(int(x), float(torn[x])) for x in xs[::-1]],
        244,
    )
    # Thin, uneven cut line; the rest of the border is white paper relief.
    yy, xx = np.mgrid[:64, :1024]
    fibers = np.asarray(Image.open(Path(__file__).parent / "sources/stock.png"))[
        :64, :1024, :3
    ]
    edge.paint(yy < torn[None, :], fibers, lines=False, outline=False)
    edge.paint(
        yy < 5 + (xx // 13) % 2,
        np.full((64, 1024, 3), 80),
        lines=False,
        outline=False,
    )
    paper_image(edge, 662).save(textures / "edge.png")

    shutil.copyfile(Path(__file__).parent / "sources/curl.png", textures / "fold.png")


def export(output=ASSETS):
    output = Path(output)
    backdrop(output / "background/paper")
    textures = output / "surfaces/textures/paper"
    textures.mkdir(parents=True, exist_ok=True)
    shutil.copyfile(Path(__file__).parent / "sources/stock.png", textures / "stock.png")
    relief(textures)
    preview = Image.open(output / "background/paper/layer-1.png").convert("RGBA")
    for index in (5, 2, 3, 4, 6):
        preview.alpha_composite(
            Image.open(output / f"background/paper/layer-{index}.png")
        )
    preview.save(output / "background/paper/preview.png")
    effects = output / "effects/paper"
    effects.mkdir(parents=True, exist_ok=True)
    scrap = Canvas((32, 32), STYLE)
    polygon(scrap, [(15, 2), (28, 12), (18, 30), (4, 17)], 248)
    polygon(scrap, [(15, 2), (18, 30), (4, 17)], 205)
    paper_image(scrap, 650).save(effects / "scrap.png")
    # The catalog supplies frame sizes, including animated and solid props.
    import yaml

    catalog = yaml.safe_load((ASSETS / "props/props.yaml").read_text())
    for name, prop in catalog["props"].items():
        if not prop["sprite"].startswith("props/sci_fi/"):
            continue
        source = Image.open(ASSETS / prop["sprite"]).convert("RGBA")
        width, height = prop["size_px"]
        sheet = Image.new("RGBA", source.size)
        for frame in range(source.width // width):
            cell = source.crop((frame * width, 0, (frame + 1) * width, height))
            sheet.paste(prop_frame(cell, name, frame), (frame * width, 0))
        path = output / "props/paper" / Path(prop["sprite"]).name
        path.parent.mkdir(parents=True, exist_ok=True)
        sheet.save(path)
    (output / "background/paper/license.txt").write_text(
        "Original paper scenery generated with the built-in image tool.\n"
        "Sources and prompts: art/paper/sources/. Export: art/paper/environment.py.\n"
        "Paper props preserve sci-fi pack silhouettes; its source and license\n"
        "are retained in src/assets/packs/sci_fi/.\n"
    )
