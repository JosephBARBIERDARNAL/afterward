"""Chapter 7 enemy cels and attack poses, and what they hear (`perception.py`)."""

from functools import cache
from math import cos, pi
from pathlib import Path

import numpy as np
from PIL import Image, ImageSequence

from . import perception

CELL = (96, 64)
FLOOR = 58
# The idle cels retain the timings of the approved previews.
IDLE_FRAMES = {"coilback": 32, "puffskull": 20, "splitjaw": 29, "bellows_snail": 28}
CLIPS = {"walk": (12, 16), "attack": (24, 24), "hurt": (6, 24), "dead": (12, 24)}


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
        # Rear back with the jaws parted, then lunge and snap them shut once.
        cel_tick = int((0.26 if index < 12 else 0.72) * len(cels))
        return _pose(
            cels[cel_tick],
            sx=1 - 0.08 * charge + 0.34 * release,
            sy=1 + 0.1 * charge - 0.2 * release,
            dx=-5 * charge * (index < 12) + 8 * release,
        )
    # Draw the bellows full, then squeeze them shut to throw the gust ahead.
    cel_tick = int((0.5 * charge if index < 12 else 0) * len(cels))
    return _pose(
        cels[cel_tick],
        sx=1 - 0.1 * charge + 0.22 * release,
        sy=1 + 0.18 * charge - 0.3 * release,
        dx=-3 * charge * (index < 12) + 4 * release,
    )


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

    perception.export(output)
