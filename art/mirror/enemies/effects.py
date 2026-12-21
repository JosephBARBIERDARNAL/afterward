"""What the Mirror’s enemies’ attacks leave in the air: the Lensbearer’s
shard of light and its burst, the Framewarden’s ripple along the floor, the
crimson rift a reflection is stepped out of, the drops of quicksilver along
the path a Quickmere retraces, and the sign of the blow a Framewarden reads."""

from functools import partial
from math import cos, pi, sin, tau

from tinyworld import Animation

from .rig import (
    EYE,
    EYE_CORE,
    GLASS_DARK,
    GLASS_LIGHT,
    SHEEN,
    SILVER,
    SILVER_LIGHT,
    WATER,
    WHITE,
    flat,
    glow,
)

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


def drop(canvas, phase):
    """A bead of quicksilver on the floor, a glint running over it."""
    canvas.ellipse((4, 4), (3.4, 1.7), flat(SILVER), outline=False, lines=False)
    canvas.ellipse((4, 3.6), (2.4, 1.0), flat(SILVER_LIGHT), outline=False, lines=False)
    canvas.pixels([(1.5 + 5 * phase, 3)], glow(WHITE), outline=False, lines=False)


def _arrowhead(canvas, tip, toward, size=3.5):
    """A crimson arrowhead at `tip`, pointing along `toward`."""
    (x, y), (dx, dy) = tip, toward
    canvas.polygon(
        [
            (x, y),
            (x - dx * size - dy * size * 0.8, y - dy * size + dx * size * 0.8),
            (x - dx * size + dy * size * 0.8, y - dy * size - dx * size * 0.8),
        ],
        glow(CRIMSON),
        outline=False,
        lines=False,
    )


def _stroke(canvas, points, width=1.6):
    canvas.ribbon(
        points, [width] * len(points), glow(CRIMSON), outline=False, lines=False
    )


# The blows a Framewarden reads, in the order of `combat::BlowKind`.
def _combo(canvas):
    for x in (5.5, 9, 12.5):
        _stroke(canvas, [(x, 14.5), (x + 3.5, 5.5)])


def _heavy(canvas):
    # The rush: blows piling onto one another, the last the heaviest.
    for x, size, width in ((6, 2.5, 1.2), (10.5, 3.2, 1.4), (15.5, 4.2, 1.8)):
        _stroke(canvas, [(x - size, 10 - size), (x, 10), (x - size, 10 + size)], width)


def _slam(canvas):
    _stroke(canvas, [(10, 3.5), (10, 10.5)])
    _arrowhead(canvas, (10, 14), (0, 1))
    _stroke(canvas, [(4, 16), (16, 16)], width=1.2)


def _pounce(canvas):
    _stroke(canvas, [(3.5, 16), (5, 10.5), (8, 6.5), (11.5, 6.5), (14, 10)])
    canvas.polygon(
        [(15.5, 16.5), (11.5, 11.5), (17.5, 10.5)],
        glow(CRIMSON),
        outline=False,
        lines=False,
    )


def _dash_strike(canvas):
    for y, left in ((6.5, 4.5), (10, 3), (13.5, 4.5)):
        _stroke(canvas, [(left, y), (11, y)], width=1.2)
    _arrowhead(canvas, (17, 10), (1, 0), size=4.5)


GLYPHS = (_combo, _heavy, _slam, _pounce, _dash_strike)


def habit(canvas, phase):
    """A small plate of smoked glass in a silver frame, the blow it reads
    drawn on it in the crimson of a reflection: a frame a kind of blow."""
    canvas.polygon(
        [(3, 1), (17, 1), (19, 3), (19, 17), (17, 19), (3, 19), (1, 17), (1, 3)],
        flat(SILVER),
        lines=False,
    )
    canvas.polygon(
        [
            (3, 2.5),
            (17, 2.5),
            (17.5, 3),
            (17.5, 17),
            (17, 17.5),
            (3, 17.5),
            (2.5, 17),
            (2.5, 3),
        ],
        flat(GLASS_DARK),
        outline=False,
        lines=False,
    )
    canvas.pixels([(4, 4), (5, 4), (4, 5)], flat(SHEEN), outline=False, lines=False)
    GLYPHS[round(phase * (len(GLYPHS) - 1))](canvas)


SHEETS = {
    "shard": (shard, (16, 16), 6, 18, True),
    "shard_burst": (burst, (16, 16), 8, 24, False),
    "ripple": (ripple, (28, 20), 12, 24, False),
    "rift": (rift, (32, 40), 12, 24, False),
    "drop": (drop, (8, 6), 6, 10, True),
    "habit": (habit, (20, 20), len(GLYPHS), 1, False),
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
