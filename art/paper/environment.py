"""Reproducible cut-paper scenery, tiles and folded versions of shared props.

Scenery is original artwork. Solid props retain the licensed sci-fi pack's
footprints. Decorative fans use larger authored rosettes with the shared frame
count and timing. Paper grain stays fixed; relief adds cut edges and folds.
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
    rgba = np.array(paper_image(canvas, 630))
    # An ink edge inside the source silhouette, never expanding solid shapes.
    mask = Image.fromarray(alpha)
    inner = np.asarray(mask.filter(ImageFilter.MinFilter(3)))
    if not structural:
        rgba[(alpha > 0) & (inner == 0), :3] = 100
    rgba[..., 3] = alpha
    return Image.fromarray(rgba)


def rosette(frame, framed):
    """A 256 px accordion-paper rosette, sampled smoothly at the shared size."""
    size = 256
    canvas = Canvas((size, size), STYLE)
    radius = 105 if framed else 115
    center = (128, 128)
    fibers = np.asarray(Image.open(Path(__file__).parent / "sources/stock.png"))[
        80:336, 160:416, :3
    ].astype(float)
    fibers = np.repeat(fibers.mean(axis=2, keepdims=True), 3, axis=2)
    yy, xx = np.mgrid[:size, :size]
    distance = np.hypot(xx - 130, yy - 132)
    shadow = np.clip((radius + 8 - distance) / 12, 0, 1) * 0.25
    if framed:
        ring = np.hypot(xx - 128, yy - 128) < radius + 5
        canvas.paint(ring, np.clip(fibers - 9, 0, 255), lines=False, outline=False)
    phase = frame * math.tau / 56
    for petal in range(14):
        angle = petal * math.tau / 14 + phase
        for half in range(2):
            start = angle + half * math.tau / 28
            end = start + math.tau / 28
            points = [center] + [
                (
                    128 + radius * math.cos(a),
                    128 + radius * math.sin(a),
                )
                for a in np.linspace(start, end, 6)
            ]
            mask = canvas.geometry.poly(points).mask
            shade = -27 if half else 2
            light = 5 * math.cos(angle + 2.2)
            canvas.paint(
                mask,
                np.clip(fibers + shade + light, 0, 255),
                lines=False,
                outline=False,
            )
    canvas.ellipse(center, (8, 8), stock(240), lines=False, outline=False)
    rgba = np.array(paper_image(canvas, 671))
    outside = rgba[..., 3] == 0
    rgba[outside, :3] = 135
    rgba[outside, 3] = (shadow[outside] * 255).astype(np.uint8)
    return Image.fromarray(rgba)


def relief(textures, paper):
    """Uneven paper lips with a shaded layered edge, over the common grain."""
    rng = np.random.default_rng(661)
    width, height = 1024, 64
    yy, xx = np.mgrid[:height, :width]
    xs = np.arange(width)
    # Both cuts wander: broad torn sections with small fiber-sized nicks.
    cut = 7 + 4 * np.sin(xs * math.tau / 97) + rng.uniform(-2.2, 2.2, width)
    torn = (
        37
        + 5 * np.sin(xs * math.tau / 256)
        + 2 * np.sin(xs * math.tau / 73)
        + rng.uniform(-2, 2, width)
    )
    cut[-1], torn[-1] = cut[0], torn[0]
    canvas = Canvas((width, height), STYLE)
    fibers = np.asarray(paper)[:height, :width, :3].astype(float)
    interior = (yy >= cut) & (yy <= torn)
    # Light catches the raised lip; its uneven lower edge shadows the face.
    shading = 4 - 9 * np.clip((yy - cut) / (torn - cut), 0, 1)
    canvas.paint(
        interior,
        np.clip(fibers + shading[..., None], 0, 255),
        lines=False,
        outline=False,
    )
    line = (yy >= cut) & (yy < cut + 4.5 + np.sin(xs * math.tau / 73))
    canvas.paint(line, np.full_like(fibers, 112), lines=False, outline=False)
    rgba = np.array(paper_image(canvas, 662))
    below = yy > torn
    shadow = np.exp(-np.maximum(yy - torn, 0) / 5.5) * 0.37
    rgba[below, :3] = 100
    rgba[below, 3] = (shadow[below] * 255).astype(np.uint8)
    Image.fromarray(rgba).save(textures / "edge.png", optimize=True)
    shutil.copyfile(Path(__file__).parent / "sources/curl.png", textures / "fold.png")
    shutil.copyfile(
        Path(__file__).parent / "sources/crease.png", textures / "crease.png"
    )


def export(output=ASSETS):
    output = Path(output)
    backdrop(output / "background/paper")
    textures = output / "surfaces/textures/paper"
    textures.mkdir(parents=True, exist_ok=True)
    paper = Image.open(Path(__file__).parent / "sources/stock.png").convert("RGBA")
    shutil.copyfile(Path(__file__).parent / "sources/stock.png", textures / "stock.png")
    relief(textures, paper)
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
        if name in ("sci_fi_fan", "sci_fi_framed_fan"):
            width = height = 256
            sheet = Image.new("RGBA", (width * 4, height))
            for frame in range(4):
                sheet.paste(
                    rosette(frame, name == "sci_fi_framed_fan"), (frame * width, 0)
                )
            sheet.save(
                output / "props/paper" / Path(prop["sprite"]).name, optimize=True
            )
            continue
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
