"""Chapter 6's whole set: the platforms (`theatre.py`), the backdrop (`stage.py`)
and folded versions of the shared props.

Solid props retain the licensed sci-fi pack's footprints.
"""

from __future__ import annotations

from pathlib import Path

import numpy as np
from PIL import Image, ImageFilter

from art.paper import stage, theatre
from art.paper.cut import COOL, WARM
from tinyworld import Canvas, Material, Style

ROOT = Path(__file__).resolve().parents[2]
ASSETS = ROOT / "src/assets"
STYLE = Style(outline="#C8C8C8", rim="#FFFFFF", rim_strength=0)


def stock(value):
    return Material([f"#{value:02X}{value:02X}{value:02X}"], rim=False, dither=0)


def polygon(canvas, points, value):
    return canvas.polygon(points, stock(value), lines=False, outline=False)


def paper_image(canvas, seed):
    """Fine neutral fibers within one tile's bounds."""
    rgba = canvas.render().rgba.copy()
    rng = np.random.default_rng(seed)
    grain = rng.choice([-2, -1, 0, 0, 0, 0, 1], rgba.shape[:2])
    rgba[..., :3] = np.clip(rgba[..., :3].astype(int) + grain[..., None], 0, 255)
    return Image.fromarray(rgba)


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


def export(output=ASSETS, *, card=WARM, box=COOL):
    """Writes the chapter's surfaces and props in `card` and its backdrop in
    `box`: the light front of warm paper, the shade behind it of cool. Both
    carry one sparing blue ink; `cut.NEUTRAL` is plain grey paper."""
    output = Path(output)
    stage.export(output / "background/paper", box)
    theatre.export(output, card)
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
            continue  # The rosettes of `theatre.py`.
        sheet = Image.new("RGBA", source.size)
        for frame in range(source.width // width):
            cell = source.crop((frame * width, 0, (frame + 1) * width, height))
            sheet.paste(prop_frame(cell, name, frame), (frame * width, 0))
        path = output / "props/paper" / Path(prop["sprite"]).name
        path.parent.mkdir(parents=True, exist_ok=True)
        sheet.save(path)
    (output / "background/paper/license.txt").write_text(
        "Original paper scenery: planes generated with the built-in image tool, and\n"
        "a sky, castle and moon authored in Python (art/paper/stage.py).\n"
        "Sources and prompts: art/paper/sources/. Export: art/paper/environment.py.\n"
        "Paper props preserve sci-fi pack silhouettes; its source and license\n"
        "are retained in src/assets/packs/sci_fi/.\n"
    )
