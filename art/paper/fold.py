"""Origami transitions, sampled from the paper actors' articulated rigs."""

import importlib
import math
from dataclasses import replace
from pathlib import Path

import numpy as np
from PIL import Image

from art.motion import smooth
from art.pixels import as_pixels
from tinyworld import Canvas, Material, Style

from .export import BODIES, negative

FRAMES = 25
FPS = 30
# Match the idle sheet's anchor. Each strip has the same width as its source cell.
HEIGHTS = {"inkclaw": 68, "scribe": 130, "inkwing": 142}
STOCK = [
    Material([tone], line="#595960", ambient=1.0, dither=0, rim=False)
    for tone in ("#FCFCF7", "#C9C9C7", "#929298")
]


def draw(rig, actor, mid, step):
    t = step / (FRAMES - 1)
    if t >= 0.79:
        # The last tuck closes two faces around a central crease. The
        # packet turns edge-on on its way out, leaving only the paper edge.
        k = smooth((t - 0.79) / 0.21)
        x, y = mid, rig.FLOOR - (66 if actor == "inkwing" else 7)
        w = 17 + 3 * math.sin(math.pi * k)
        h = 1 + 8 * math.cos(k * math.pi / 2)
        left, right = (x - w, y + h * 0.15), (x + w, y - h * 0.15)
        top, bottom = (x + 4, y - h), (x - 5, y + h * 0.7)
        ridge = (x + 1, y - h * 0.16)
        canvas = Canvas(size=(rig.CELL, rig.CELL), style=Style(outline="#26262A"))
        for points, stock in zip(
            [(left, top, ridge), (top, right, ridge), (left, ridge, right, bottom)],
            STOCK,
        ):
            canvas.polygon(points, stock, group="packet")
        return canvas

    pose = rig.pose_at("idle", 0)
    tuck = smooth(t / 0.78)
    early = smooth(t / 0.42)
    if actor == "inkclaw":
        pose = replace(
            pose,
            turn=pose.turn + 1.2 * early,
            wing=pose.wing + 0.7 * early,
            fold=1.9 * tuck,
            sink=22 * tuck,
            jaw=-0.38 * tuck,
            feeler=-1.6 * tuck,
            flat=0.76 * tuck,
            near=((0, -18 * early), (0, -12 * early), (0, -15 * early)),
            far=((0, -12 * early), (0, 8 * early), (0, -15 * early)),
        )
    elif actor == "scribe":
        pose = replace(
            pose,
            turn=pose.turn + 1.1 * early,
            side=pose.side + early,
            lean=1.45 * tuck,
            by=29 * tuck,
            flat=0.92 * tuck,
            curl=early,
            sway=-1.55 * early,
            bead=-1.0,
        )
    else:
        pose = replace(
            pose,
            flap=pose.flap + 1.35 * early,
            crease=1.7 * early,
            trail=1.2 * early,
            tail=2.3 * tuck,
            neck=-1.8 * tuck,
            head=-0.9 * tuck,
            spin=0.85 * tuck,
            roll=0.5 * tuck,
        )
    return rig.draw(pose)


def export(names, output):
    for name in names:
        actor, mid, _ = BODIES[name]
        rig = importlib.import_module("." + name, __package__)
        # Equal padding on both sides of the actor's anchor.
        half = max(mid, rig.CELL - mid)
        cells = []
        for step in range(FRAMES):
            pixels = as_pixels(draw(rig, actor, mid, step).render())[0]
            rows = pixels[-HEIGHTS[actor] :]
            cells.append(
                np.pad(rows, ((0, 0), (half - mid, half + mid - rig.CELL), (0, 0)))
            )
        for prefix, frames in (
            ("", cells),
            ("vermilion_", [negative(c) for c in cells]),
        ):
            folder = Path(output) / "enemies" / (prefix + actor)
            folder.mkdir(parents=True, exist_ok=True)
            Image.fromarray(np.concatenate(frames, axis=1)).save(folder / "fold.png")
        print(actor, 2 * half)
