"""Chapter 8’s rooted enemies, stronger palettes, and combat effects."""

from functools import partial
from math import pi, sin, tau

from tinyworld.material import rgb

from tinyworld import Animation, Material, Style

from . import ash_censer, ash_hare, gravebough, shrineback
from .motion import sample

CELL = (144, 104)
FEET = (72, 88)
STYLE = Style(outline="#211d27", rim_strength=0)
CLIPS = {"walk": (12, 16), "fall": (6, 12), "hurt": (6, 24), "dead": (16, 24)}
# Keep every row of an actor on the idle’s foot and body anchors. The strike
# indexes are the contact frames in enemies/enemy_types.yaml.
ACTORS = {
    "ash_hare": (
        ash_hare.draw,
        (39, 53),
        {"idle": (30, 12), "attack": (16, 24), "pounce": (16, 24), "jump": (8, 24)},
        {"attack": 6, "pounce": 9},
    ),
    "ash_censer": (
        ash_censer.draw,
        (40, 54),
        {"idle": (28, 12), "attack": (26, 24)},
        {"attack": 13},
    ),
    "shrineback": (
        shrineback.draw,
        (49, 74),
        {"idle": (40, 15), "attack": (18, 24)},
        {"attack": 8},
    ),
    "gravebough": (
        gravebough.draw,
        (52, 76),
        {"idle": (36, 12), "attack": (25, 24), "climb": (14, 24)},
        {"attack": 12},
    ),
}
ELDER_COLORS = {
    "#40343a": "#441f32",
    "#594748": "#633443",
    "#6a5653": "#794651",
    "#978177": "#a3646c",
    "#bfaa98": "#c89289",
    "#d77b84": "#fd7d91",
    "#f2ada6": "#ffbdac",
}


class RigCanvas:
    """Place the actor’s own drawing coordinates in the game’s larger cell."""

    def __init__(self, canvas, origin):
        self.canvas = canvas
        self.dx = FEET[0] - origin[0]
        self.dy = FEET[1] - origin[1]

    def points(self, points):
        return [(x + self.dx, y + self.dy) for x, y in points]

    def polygon(self, points, material, **kwargs):
        self.canvas.polygon(self.points(points), material, **kwargs)

    def ribbon(self, points, widths, material, **kwargs):
        self.canvas.ribbon(self.points(points), widths, material, **kwargs)

    def ellipse(self, center, radii, material, **kwargs):
        self.canvas.ellipse(self.points([center])[0], radii, material, **kwargs)

    def pixels(self, points, material, **kwargs):
        self.canvas.pixels(self.points(points), material, **kwargs)


def animation(actor, clip):
    elder = actor.startswith("elder_")
    draw, origin, clips, strikes = ACTORS[actor.removeprefix("elder_")]
    frames, fps = (clips | CLIPS)[clip]
    strike = strikes.get(clip)
    recolors = (
        [(rgb(old), rgb(new)) for old, new in ELDER_COLORS.items()] if elder else []
    )

    def frame(canvas, phase):
        draw(
            RigCanvas(canvas, origin),
            sample(clip, phase, strike=strike / (frames - 1) if strike else None),
        )
        if elder:
            frame = canvas.render()
            for old, new in recolors:
                colors = frame.rgba[..., :3]
                colors[(colors == old).all(axis=2)] = new
            return frame
        return None

    return Animation(
        frame,
        size=CELL,
        frames=frames,
        fps=fps,
        style=STYLE,
        loop=clip in {"idle", "walk", "fall"},
    )


def _paint(color):
    return Material([color], rim=False)


INK = _paint("#211d27")
WOOD = _paint("#6a5653")
EDGE = _paint("#bfaa98")
CORAL = _paint("#d77b84")
PETAL = _paint("#f2ada6")
SEED = _paint("#72464e")


def _seed(canvas, phase, *, burst=False):
    if burst:
        for dx, dy in ((-5, -2), (-2, -5), (3, -4), (5, 0), (1, 4), (-4, 3)):
            radius = 1.3 * (1 - phase)
            if radius > 0.3:
                canvas.ellipse(
                    (8 + dx * (0.25 + phase), 8 + dy * (0.25 + phase)),
                    (radius, radius),
                    PETAL if phase < 0.55 else CORAL,
                    outline=False,
                )
    else:
        ripple = sin(tau * phase)
        canvas.polygon(
            [(2, 8), (6, 5), (11, 4), (15, 7), (14, 10), (9, 12), (5, 11)],
            INK,
            outline=False,
        )
        canvas.polygon(
            [(3, 8), (7, 6), (11, 5), (14, 7), (13, 9), (9, 11), (6, 10)],
            SEED,
            outline=False,
        )
        canvas.ribbon(
            [(5, 9), (8, 8 + ripple), (11, 6), (13, 7)],
            [1, 1.7, 1.5, 0.5],
            CORAL,
            outline=False,
        )
        canvas.pixels([(11, 7), (12, 6)], PETAL, outline=False)


def _root_wave(canvas, phase):
    rise = sin((0.07 + 0.93 * phase) * pi)
    height = 13 * rise
    if height < 1:
        return
    for x, proportion in ((7, 0.56), (13, 1.0), (20, 0.72)):
        tip = (x + 4, 18 - height * proportion)
        canvas.ribbon([(x - 3, 18), (x, 13 + 4 * (1 - rise)), tip], [5, 3, 0.5], WOOD)
        canvas.ribbon([(x - 2, 17), (x, 14 + 3 * (1 - rise)), tip], [1.5, 1, 0.4], EDGE)
        if rise > 0.55:
            canvas.pixels([tip], CORAL, outline=False)


def export(output):
    for actor, (_, _, clips, _) in ACTORS.items():
        for variant in (actor, f"elder_{actor}"):
            directory = output / "enemies" / variant
            directory.mkdir(parents=True, exist_ok=True)
            for clip in clips | CLIPS:
                animation(variant, clip).save_sheet(directory / f"{clip}.png")

    effects = output / "effects" / "bloom"
    effects.mkdir(parents=True, exist_ok=True)
    for name, draw, size, frames, fps, loop in (
        ("seed", _seed, (16, 16), 6, 18, True),
        ("seed_burst", partial(_seed, burst=True), (16, 16), 8, 24, False),
        ("root_wave", _root_wave, (28, 20), 12, 24, False),
    ):
        Animation(
            draw, size=size, frames=frames, fps=fps, loop=loop, style=STYLE
        ).save_sheet(effects / f"{name}.png")
