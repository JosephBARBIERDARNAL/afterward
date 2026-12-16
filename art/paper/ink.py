"""The ink Chapter 6's paper bodies leave: the pool an Inkclaw falls into, which
a Scribe redraws it from, and the splat its thrown blot ends in."""

import math
from pathlib import Path

import numpy as np
from PIL import Image

from art.motion import smooth
from art.pixels import as_pixels
from tinyworld import Canvas, Style

from .c_inkwing import INK_FLAT, OUTLINE, SHINE

POOL = (112, 20, 10)  # width, height, frames
SPLAT = (64, 64, 9)
# Drops thrown out round the pool: across from its middle, size, when.
DROPS = ((-45, 2.6, 0.35), (-34, 1.7, 0.5), (39, 2.2, 0.3), (48, 1.4, 0.55))


def pool(step):
    """The pool spreading over the floor (the sheet's last row)."""
    width, height, frames = POOL
    k = smooth((step + 1) / frames)
    canvas = Canvas(size=(width, height), style=Style(outline=OUTLINE, rim_strength=0))
    mid, floor = width / 2, height - 1
    # Lobes of ink lying on the floor, so its rim is never one clean oval.
    for across, reach, thick in ((0, 25, 5.5), (-20, 15, 3.8), (19, 17, 4.2)):
        canvas.ellipse(
            (mid + across * k, floor - 1),
            (max(1.0, reach * k), thick * (0.5 + 0.5 * k)),
            INK_FLAT,
            group="pool",
            lines=False,
            outline=False,
        )
    for across, size, when in DROPS:
        grown = smooth((k - when) / 0.4)
        if grown > 0.0:
            canvas.ellipse(
                (mid + across, floor - 0.5),
                (size * 1.6 * grown, size * grown),
                INK_FLAT,
                group=f"drop{across}",
                lines=False,
                outline=False,
            )
    if k > 0.5:
        # The light lying along its wet back.
        canvas.pixels(
            [(mid - 12 + j, floor - 5) for j in range(7)] + [(mid + 14, floor - 4)],
            SHINE,
            group="shine",
        )
    return canvas


def splat(step):
    """A blot bursting: a star of ink flung out, thinning into drops."""
    width, height, frames = SPLAT
    t = step / (frames - 1)
    canvas = Canvas(size=(width, height), style=Style(outline=OUTLINE, rim_strength=0))
    mid = width / 2
    heart = 10.0 * (1.0 - smooth(t / 0.7))
    if heart > 0.5:
        canvas.ellipse(
            (mid, mid), heart, INK_FLAT, group="heart", lines=False, outline=False
        )
    for j in range(11):
        turn = math.tau * (j + 0.35 * math.sin(5.1 * j)) / 11
        reach = (13 + 13 * abs(math.sin(2.3 * j))) * smooth(t / 0.55) + 3
        size = (3.4 - 1.5 * abs(math.sin(3.7 * j))) * (1.0 - t)
        if size > 0.45:
            # Each drop falls as it flies.
            at = (
                mid + math.cos(turn) * reach,
                mid + math.sin(turn) * reach + 9 * t * t,
            )
            canvas.ellipse(
                at, size, INK_FLAT, group=f"drop{j}", lines=False, outline=False
            )
    return canvas


def export(output):
    effects = Path(output) / "effects" / "paper"
    effects.mkdir(parents=True, exist_ok=True)
    for name, draw, (width, height, frames) in (
        ("ink_pool", pool, POOL),
        ("ink_splat", splat, SPLAT),
    ):
        cells = [as_pixels(draw(step).render())[0] for step in range(frames)]
        Image.fromarray(np.concatenate(cells, axis=1)).save(effects / f"{name}.png")
        print(f"{name}: {width} x {height} px, {frames} frames")
