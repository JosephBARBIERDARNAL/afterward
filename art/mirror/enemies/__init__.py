"""Chapter 9’s glass actors, their stronger mirror-glass forms, and the
effects their attacks use."""

from pathlib import Path

from tinyworld.material import rgb

from tinyworld import Animation, Style

from . import effects, framewarden, glint, lensbearer, quickmere
from .motion import sample
from .rig import CELL, INK, STRONGER

STYLE = Style(outline=INK, rim_strength=0)
CLIPS = {"walk": (12, 16), "fall": (6, 12), "hurt": (6, 24), "dead": (16, 24)}
# Every clip with a blow names its contact frame, which
# enemies/enemy_types.yaml strikes on.
ACTORS = {
    "glint": (
        glint.draw,
        {"idle": (24, 12), "attack": (14, 24), "pounce": (16, 24), "jump": (8, 24)},
        {"attack": 6, "pounce": 9},
    ),
    "lensbearer": (
        lensbearer.draw,
        {"idle": (24, 12), "attack": (22, 24), "blink": (18, 24)},
        {"attack": 13, "blink": 9},
    ),
    "quickmere": (
        quickmere.draw,
        {"idle": (24, 12), "attack": (16, 24)},
        {"attack": 8},
    ),
    "framewarden": (
        framewarden.draw,
        {"idle": (24, 12), "attack": (24, 24), "guard": (8, 24), "counter": (10, 24)},
        {"attack": 14, "guard": 4, "counter": 2},
    ),
}
STRONGER_PREFIX = "silvered_"


def animation(actor, clip):
    stronger = actor.startswith(STRONGER_PREFIX)
    draw, clips, strikes = ACTORS[actor.removeprefix(STRONGER_PREFIX)]
    frames, fps = (clips | CLIPS)[clip]
    strike = strikes.get(clip)
    recolors = (
        [(rgb(old), rgb(new)) for old, new in STRONGER.items()] if stronger else []
    )

    def frame(canvas, phase):
        draw(
            canvas,
            sample(clip, phase, strike=strike / (frames - 1) if strike else None),
        )
        if not recolors:
            return None
        rendered = canvas.render()
        colors = rendered.rgba[..., :3]
        before = colors.copy()
        for old, new in recolors:
            colors[(before == old).all(axis=2)] = new
        return rendered

    return Animation(
        frame,
        size=CELL,
        frames=frames,
        fps=fps,
        style=STYLE,
        loop=clip in {"idle", "walk", "fall"},
    )


def export(output):
    output = Path(output)
    for actor, (_, clips, _) in ACTORS.items():
        for variant in (actor, f"{STRONGER_PREFIX}{actor}"):
            directory = output / "enemies" / variant
            directory.mkdir(parents=True, exist_ok=True)
            for clip in clips | CLIPS:
                animation(variant, clip).save_sheet(directory / f"{clip}.png")
    effects.export(output / "effects" / "mirror", STYLE)
