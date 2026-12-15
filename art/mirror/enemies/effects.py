"""What the Mirror’s enemies’ attacks leave in the air: the Lensbearer’s
shard of light and its burst, the Framewarden’s ripple along the floor, and
the crimson rift a reflection is stepped out of."""

from functools import partial
from math import cos, pi, sin, tau

from tinyworld import Animation

from .rig import EYE, EYE_CORE, GLASS_LIGHT, SHEEN, WATER, WHITE, flat, glow

CRIMSON = "#ff3355"
CRIMSON_DEEP = "#a0142c"
CRIMSON_PALE = "#ffd6dc"


def shard(canvas, phase):
    """A sliver of light, flying right, flickering as it turns."""
    turn = 0.5 + 0.5 * sin(tau * phase)
    canvas.polygon(
        [(1, 8), (6, 6 - turn), (15, 8), (6, 10 + turn)],
        glow(EYE),
        outline=False,
        lines=False,
    )
    canvas.polygon(
        [(5, 8), (8, 7), (14, 8), (8, 9)],
        glow(EYE_CORE),
        outline=False,
        lines=False,
    )
    canvas.pixels(
        [(2 - turn, 8), (0, 7 + turn)], glow(SHEEN), outline=False, lines=False
    )


def burst(canvas, phase):
    """The shard breaking on what it hit: splinters flying apart."""
    for k in range(6):
        a = tau * k / 6 + 0.3
        reach = 1.5 + 6 * phase
        length = 2.5 * (1 - phase)
        if length < 0.4:
            continue
        x0, y0 = 8 + cos(a) * reach, 8 + sin(a) * reach
        x1, y1 = x0 + cos(a) * length, y0 + sin(a) * length
        canvas.ribbon(
            [(x0, y0), (x1, y1)],
            [1.2, 0.5],
            glow(EYE_CORE if phase < 0.4 else EYE),
            outline=False,
            lines=False,
        )


def ripple(canvas, phase):
    """Still water thrown up from the floor and falling back."""
    rise = sin((0.06 + 0.94 * phase) * pi)
    height = 13 * rise
    if height < 1:
        return
    for x, share in ((6, 0.55), (13, 1.0), (21, 0.7)):
        top = 18 - height * share
        canvas.polygon(
            [
                (x - 4, 18),
                (x - 1.5, top + 2),
                (x, top),
                (x + 1.5, top + 2),
                (x + 4, 18),
            ],
            flat(WATER),
            lines=False,
        )
        canvas.polygon(
            [(x - 1.5, 17), (x - 0.5, top + 2.5), (x + 0.5, top + 2.5), (x + 1, 17)],
            flat(GLASS_LIGHT),
            outline=False,
            lines=False,
        )
        if rise > 0.5:
            canvas.pixels(
                [(x, top - 2 * rise)], flat(SHEEN), outline=False, lines=False
            )
    canvas.ellipse(
        (13, 18), (12 * rise + 1, 1.4), flat(SHEEN), outline=False, lines=False
    )


def rift(canvas, phase):
    """An upright crack of crimson, opening and closing: where a reflection
    is stepped out of."""
    open_ = sin(pi * phase)
    if open_ < 0.05:
        return
    width = 1 + 5 * open_
    points = [
        (16, 2),
        (16 + width * 0.6, 12),
        (16 + width, 22),
        (16 + width * 0.5, 32),
        (16, 38),
    ]
    back = [(16 - width * 0.6, 30), (16 - width, 20), (16 - width * 0.5, 9)]
    canvas.polygon(points + back, glow(CRIMSON_DEEP), outline=False, lines=False)
    canvas.polygon(
        [(16, 6), (16 + width * 0.35, 20), (16, 34), (16 - width * 0.4, 20)],
        glow(CRIMSON),
        outline=False,
        lines=False,
    )
    canvas.ribbon(
        [(16, 10), (16, 30)], [0.8, 0.8], glow(CRIMSON_PALE), outline=False, lines=False
    )
    for k in range(4):
        a = tau * (k / 4 + phase * 0.5)
        canvas.pixels(
            [(16 + cos(a) * (6 + 8 * phase), 20 + sin(a) * (10 + 6 * phase))],
            glow(CRIMSON if k % 2 else WHITE),
            outline=False,
            lines=False,
        )


SHEETS = {
    "shard": (shard, (16, 16), 6, 18, True),
    "shard_burst": (burst, (16, 16), 8, 24, False),
    "ripple": (ripple, (28, 20), 12, 24, False),
    "rift": (rift, (32, 40), 12, 24, False),
}


def export(output, style):
    output.mkdir(parents=True, exist_ok=True)
    for name, (draw, size, frames, fps, loop) in SHEETS.items():
        Animation(
            partial(lambda canvas, phase, draw: draw(canvas, phase), draw=draw),
            size=size,
            frames=frames,
            fps=fps,
            loop=loop,
            style=style,
        ).save_sheet(output / f"{name}.png")
