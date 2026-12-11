"""The Glass Dunes' backdrop: a city the sand took, at midday.

Reads `background/city/peach-sunset/layer-{1..5}.png` — a craftpix skyline no
chapter plays in — and reworks it into `background/dunes/`, at the pack's own
576 x 324. The pack's sixth layer, a black rooftop rail along the bottom, is
left out: the dunes are the foreground now.

The buildings are the pack's. Nothing here draws a tower. What is added:

- COLOUR. Each layer's few pack colours are mapped one to one into bleached
  sand: a pale gold sky, a washed ochre far row, warmer sandstone as the rows
  come forward. Everything stays light, because the chapter's bodies are
  scorched bronze and have to read as dark figures against it.
- RUIN. The nearer rows lose the tops of a few towers along a jagged break,
  and every row from the middle forward is buried in dune humps, a lit crest
  on each, so no building stands on a street any more.
- GLASS. A few broken pillars of desert glass stand half sunk in the dunes,
  placed by seed like the quarry's crystal. They are the only saturated thing
  in the picture, and there are only a handful.

Every horizontal feature is built from whole periods of the 576 px width, so
the layers still tile.
"""

from __future__ import annotations

import math
import random
from pathlib import Path

import numpy as np
from PIL import Image, ImageColor, ImageDraw

from tinyworld import Canvas

ROOT = Path(__file__).resolve().parents[2]
# The skyline this is cut from: a profile of the city pack that no chapter
# plays in (`src/assets/unused/loose.md`).
SOURCE = ROOT / "src" / "assets" / "background" / "city" / "peach-sunset"
OUT = ROOT / "src" / "assets" / "background" / "dunes"
LAYERS = 5

# Pack colour -> sand colour, one map a layer, back to front. The pack's
# layers use three to six flat colours each, so a straight swap keeps every
# shape and window exactly as drawn.
COLOURS = [
    # the sky: a dithered band at the top over a flat glow
    {"#f8bda9": "#F3DC9E", "#fad6b8": "#FBEDC8"},
    # the far row: ghost towers in the haze over a bleached ochre wall
    {
        "#f5a097": "#E8CD98",
        "#f8bda9": "#F0DDB2",
        "#fad6b8": "#F6E8C8",
        "#71badd": "#DDF3FF",
    },
    {
        "#c7555e": "#DDB680",
        "#dc766b": "#E5C592",
        "#f5a097": "#EDD3A4",
        "#f8bda9": "#F1DCB2",
        "#fad6b8": "#F6E6C4",
        "#cbe5d9": "#DDF3FF",
    },
    {"#77343a": "#D2A26A", "#c7555e": "#DDB680", "#fdb1a4": "#F1D9A6"},
    {
        "#442023": "#C18B54",
        "#5f2e32": "#CA9860",
        "#77343a": "#D2A26A",
        "#fdb1a4": "#EED19A",
        "#02151c": "#7A5230",
    },
]

# The dunes a layer is buried in: the row the sand reaches (from the top of
# the 324 px picture), the waves that make its humps (cycles across the width,
# amplitude in px), and its three tones. None for the rows that stay clear.
DUNES = [
    None,
    None,
    {
        "level": 226,
        "waves": [(2, 18), (5, 10), (9, 3)],
        "sand": "#E6C793",
        "crest": "#F3DEB0",
        "lee": "#D9B57C",
    },
    {
        "level": 262,
        "waves": [(3, 30), (4, 18), (11, 4)],
        "sand": "#DDB97F",
        "crest": "#F0D59E",
        "lee": "#CCA166",
    },
    {
        "level": 300,
        "waves": [(2, 40), (5, 22), (7, 6)],
        "sand": "#D3A86C",
        "crest": "#EBCB90",
        "lee": "#BF8F55",
    },
]

# How many towers a layer loses the top of, and how deep the break goes.
BREAKS = [0, 0, 0, 3, 3]
BREAK_DEPTH = [None, None, None, (10, 34), (12, 40)]

# The glass: how many pillars a row carries, their size, and their facets.
GLASS = [
    None,
    None,
    {"count": 2, "height": (10, 16), "width": (3, 4), "tones": ("#8CCBF5", "#DDF3FF")},
    {"count": 2, "height": (14, 24), "width": (4, 6), "tones": ("#4A8CC8", "#8CCBF5")},
    {"count": 3, "height": (24, 40), "width": (5, 8), "tones": ("#4A8CC8", "#8CCBF5")},
]
GLASS_EDGE = "#DDF3FF"


def recolour(image: Image.Image, colours: dict[str, str]) -> np.ndarray:
    """The pack's pixels with each of its flat colours swapped for sand."""
    source = np.asarray(image.convert("RGBA"))
    out = source.copy()
    for before, after in colours.items():
        hit = np.all(source[..., :3] == ImageColor.getrgb(before), axis=-1)
        out[hit, :3] = ImageColor.getrgb(after)
    return out


def rooflines(alpha: np.ndarray) -> np.ndarray:
    """For each column, the topmost row with anything on it (the height if
    the column is empty)."""
    filled = alpha.any(axis=0)
    return np.where(filled, alpha.argmax(axis=0), alpha.shape[0])


def erode(rgba: np.ndarray, count: int, depth, seed: int) -> None:
    """Break the tops off the `count` tallest towers along a jagged diagonal:
    a stepped line from one side of the roof down to the other."""
    alpha = rgba[..., 3] > 0
    tops = rooflines(alpha)
    width = len(tops)
    # Towers are runs of columns with roughly one roofline.
    runs, start = [], 0
    for x in range(1, width + 1):
        if x == width or abs(int(tops[x]) - int(tops[start])) > 3:
            if x - start >= 14:
                runs.append((start, x))
            start = x
    runs.sort(key=lambda run: tops[run[0] : run[1]].min())
    rng = random.Random(seed)
    for left, right in runs[:count]:
        roof = int(tops[left:right].min())
        high, low = rng.randrange(*depth), rng.randrange(*depth)
        if rng.random() < 0.5:
            high, low = low, high
        # Rubble breaks in steps of a few columns, not on a ruler.
        x = left
        while x < right:
            run = rng.randrange(2, 7)
            t = (x + run / 2 - left) / max(1, right - left)
            y = int(roof + high + (low - high) * t) + rng.choice((-2, 0, 0, 2))
            rgba[: max(0, y), x : min(right, x + run), 3] = 0
            x += run


def surface(dune, seed: int, width: int) -> np.ndarray:
    """The dune top for each column: whole cycles across the width, so it
    tiles, each wave sharpened toward a crest like wind-blown sand."""
    rng = random.Random(seed)
    xs = np.arange(width)
    height = np.zeros(width)
    for cycles, amplitude in dune["waves"]:
        phase = rng.uniform(0, 2 * math.pi)
        wave = np.sin(2 * math.pi * cycles * xs / width + phase)
        # Skew each wave so the windward side is long and the slip face short.
        wave = np.sin(2 * math.pi * cycles * xs / width + phase + 0.6 * wave)
        height += amplitude * (wave + 1) / 2
    return np.round(dune["level"] - height).astype(int)


def bury(canvas: Canvas, dune, top: np.ndarray) -> None:
    """Fill sand below `top`: a lit crest along the ridge, and a lee shade
    under it where the slope falls away from the sun."""
    height, width = canvas.alpha.shape
    rows = np.arange(height)[:, None]
    body = rows >= top[None, :]
    crest = body & (rows <= top[None, :])
    slope = np.roll(top, -1) - np.roll(top, 1)
    lee = body & ~crest & (rows <= top[None, :] + 3) & (slope[None, :] > 0)
    for mask, colour in ((body, "sand"), (lee, "lee"), (crest, "crest")):
        colours = np.broadcast_to(
            np.array(ImageColor.getrgb(dune[colour])), (height, width, 3)
        )
        canvas.paint(mask, colours, lines=False, outline=False)


def pillars(canvas: Canvas, glass, top: np.ndarray, seed: int) -> None:
    """Broken glass pillars standing in the dune: a shaded facet and a lit
    one, a bright edge between them, the top snapped off at a slant."""
    height, width = canvas.alpha.shape
    rng = random.Random(seed)

    def paint(points, colour, *, line=False):
        mask = Image.new("L", (width, height))
        pen = ImageDraw.Draw(mask)
        if line:
            pen.line(points, fill=255, width=1)
        else:
            pen.polygon(points, fill=255)
        colours = np.broadcast_to(
            np.array(ImageColor.getrgb(colour)), (height, width, 3)
        )
        canvas.paint(np.asarray(mask) > 0, colours, lines=False, outline=False)

    # Spread them across the width, clear of the seam where the layer tiles.
    step = (width - 40) // glass["count"]
    for i in range(glass["count"]):
        x = 20 + i * step + rng.randrange(0, step - 10)
        tall = rng.randrange(*glass["height"])
        half = rng.randrange(*glass["width"]) / 2
        lean = rng.uniform(-0.25, 0.25)
        base = int(top[x]) + 3
        # The break: one corner of the top higher than the other.
        snap = rng.randrange(3, max(4, tall // 3))
        left_top, right_top = tall, tall - snap
        if rng.random() < 0.5:
            left_top, right_top = right_top, left_top

        def at(dx, up):
            return (x + dx + lean * up, base - up)

        dark, lit = glass["tones"]
        paint(
            [
                at(-half, 0),
                at(-half, left_top),
                at(0, (left_top + right_top) / 2),
                at(0, 0),
            ],
            dark,
        )
        paint(
            [
                at(0, 0),
                at(0, (left_top + right_top) / 2),
                at(half, right_top),
                at(half, 0),
            ],
            lit,
        )
        paint([at(0, 0), at(0, (left_top + right_top) / 2)], GLASS_EDGE, line=True)


def export(output=OUT):
    output = Path(output)
    output.mkdir(parents=True, exist_ok=True)
    layers = []
    for i in range(1, LAYERS + 1):
        rgba = recolour(Image.open(SOURCE / f"layer-{i}.png"), COLOURS[i - 1])
        if BREAKS[i - 1]:
            erode(rgba, BREAKS[i - 1], BREAK_DEPTH[i - 1], 50 + i)
        dune = DUNES[i - 1]
        if dune:
            height, width = rgba.shape[:2]
            top = surface(dune, 30 + i, width)
            canvas = Canvas((width, height))
            glass = GLASS[i - 1]
            if glass:
                pillars(canvas, glass, top, 40 + i)
            bury(canvas, dune, top)
            rendered = canvas.render()
            rgba[canvas.alpha] = rendered.rgba[canvas.alpha]
        layer = Image.fromarray(rgba)
        layer.save(output / f"layer-{i}.png")
        layers.append(layer)
    preview = layers[0].copy()
    for layer in layers[1:]:
        preview.alpha_composite(layer)
    preview.save(output / "preview.png")
    (output / "license.txt").write_text(
        "Derived from background/city/peach-sunset by art/dunes/backdrop.py:\n"
        "the same craftpix skyline, recoloured, broken and buried in sand, with\n"
        "glass drawn over it. The pack's own licence governs it.\n"
        "\n"
        "https://craftpix.net/file-licenses/\n"
    )
    print(f"wrote {LAYERS} layers and a preview to {output}")
