"""Chapter 7 enemy cels and attack poses."""

from functools import cache
from math import cos, pi
from pathlib import Path

import numpy as np
from PIL import Image, ImageSequence

from tinyworld import Canvas, Material

CELL = (96, 64)
FLOOR = 58
# The idle cels retain the timings of the approved previews.
IDLE_FRAMES = {"coilback": 32, "puffskull": 20, "splitjaw": 29, "bellows_snail": 28}
CLIPS = {"walk": (12, 16), "attack": (24, 24), "hurt": (6, 24), "dead": (12, 24)}
LIGHT = Material(["#fff18b"], rim=False)
GOLD = Material(["#ffdd22"], rim=False)


@cache
def _idle_cels(actor):
    path = Path(__file__).with_name(f"{actor}.gif")
    cels = []
    with Image.open(path) as gif:
        for frame in ImageSequence.Iterator(gif):
            pixels = np.array(frame.convert("RGBA"))
            pixels[..., 3] = np.where(pixels[..., :3].any(axis=2), 255, 0)
            cel = Image.fromarray(pixels)
            if actor in {"bellows_snail", "coilback"}:
                cel = cel.transpose(Image.Transpose.FLIP_LEFT_RIGHT)
            cels.extend([cel] * (frame.info["duration"] // 10))
    return cels


def _pose(cel, *, sx=1, sy=1, dx=0, dy=0, turn=0):
    # The feet stay on the same baseline even when the body squashes.
    source = cel.crop((0, 0, 72, FLOOR))
    if turn:
        source = source.rotate(turn, center=(36, 36))
    width, height = round(72 * sx), round(FLOOR * sy)
    source = source.resize((width, height), Image.Resampling.NEAREST)
    result = Image.new("RGBA", CELL)
    result.paste(
        source, (round((CELL[0] - width) / 2 + dx), FLOOR - height + round(dy))
    )
    return result


def _attack(actor, cels, index):
    charge = min(index / 12, 1)
    release = max(0, 1 - abs(index - 12) / 5)
    if actor == "coilback":
        # Tuck low, then roll forward while the hitbox moves with the shove.
        turn = -28 * charge if index < 12 else 30 * (index - 12)
        return _pose(cels[0], sy=1 - 0.18 * charge + 0.14 * release, turn=turn)
    if actor == "puffskull":
        # Inflate, spit, and recoil. The projectile is drawn separately.
        return _pose(
            cels[0],
            sx=1 + 0.21 * charge - 0.17 * release,
            sy=1 + 0.12 * charge - 0.23 * release,
            dx=-6 * release,
            dy=-3 * release,
        )
    if actor == "splitjaw":
        # Each cheek strikes on its own beat.
        cel_tick = int((0.26 if index < 17 else 0.72) * len(cels))
        second = max(0, 1 - abs(index - 19) / 3)
        return _pose(
            cels[cel_tick],
            sx=1 + 0.26 * max(release, second),
            sy=1 - 0.16 * max(release, second),
            dx=6 * max(release, second),
        )
    # Raise the bellows plates, then stamp them shut to launch a floor wave.
    cel_tick = int((0.5 * charge if index < 12 else 0) * len(cels))
    return _pose(cels[cel_tick], sx=1 + 0.16 * release, sy=1 - 0.3 * release)


def frame(actor, clip, index):
    cels = _idle_cels(actor)
    if clip == "idle":
        return _pose(cels[index * len(cels) // IDLE_FRAMES[actor]])
    if clip == "attack":
        return _attack(actor, cels, index)
    if clip == "walk":
        tick = index * len(cels) // CLIPS[clip][0]
        step = cos(2 * pi * index / CLIPS[clip][0])
        if actor == "coilback":
            return _pose(cels[0], turn=30 * index)
        return _pose(cels[tick], sy=1 + 0.08 * step, dy=-2 * abs(step))
    if clip == "hurt":
        recoil = 1 - index / CLIPS[clip][0]
        return _pose(cels[0], sx=1 - 0.16 * recoil, dx=-4 * recoil, turn=-8 * recoil)
    collapse = index / (CLIPS["dead"][0] - 1)
    return _pose(cels[0], sy=1 - 0.85 * collapse)


def _sheet(frames, output):
    width, height = frames[0].size
    sheet = Image.new("RGBA", (len(frames) * width, height))
    for index, cel in enumerate(frames):
        sheet.paste(cel, (index * width, 0))
    output.parent.mkdir(parents=True, exist_ok=True)
    sheet.save(output)


def export(output):
    for actor, idle_count in IDLE_FRAMES.items():
        for clip, count in [
            ("idle", idle_count),
            *((key, info[0]) for key, info in CLIPS.items()),
        ]:
            frames = [frame(actor, clip, index) for index in range(count)]
            _sheet(frames, output / "enemies" / actor / f"{clip}.png")

    pellets = []
    for index in range(6):
        canvas = Canvas((16, 16))
        radius = 4 + 0.5 * cos(index * pi / 3)
        canvas.ellipse((8, 8), (radius + 1, radius), GOLD, outline=False)
        canvas.ellipse((9, 7), (radius / 2, 1), LIGHT, outline=False)
        pellets.append(Image.fromarray(canvas.render().rgba))
    _sheet(pellets, output / "effects" / "chapter_seven" / "pressure_pellet.png")
