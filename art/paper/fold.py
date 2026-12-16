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

from .export import BODIES, OUTLINE, negative

FRAMES = 25
FPS = 30
# Match the idle sheet's anchor. Each strip has the same width as its source cell.
HEIGHTS = {"inkclaw": 68, "scribe": 130, "inkwing": 142}
STOCK = [
    Material([tone], line="#595960", ambient=1.0, dither=0, rim=False)
    for tone in ("#FCFCF7", "#C9C9C7", "#929298")
]
# The turn edge-on of the bodies that slip out of a blow's way: the sheet
# swung about the vertical until only its edge faces the room.
EDGE_FRAMES = 7
EDGE_BODIES = ("inkclaw",)
EDGE_HEIGHT = 0.86  # the standing edge, over the body's own height


def edge(body, mid, step):
    """`body` (RGBA, standing on its last row) turned `step` of the way to
    edge-on about the column `mid`, redrawn inside its own outline."""
    out = np.zeros_like(body)
    k = step / (EDGE_FRAMES - 1)
    height = int(np.nonzero(body[..., 3].any(axis=1))[0].min())
    if step == EDGE_FRAMES - 1:
        # The edge of the sheet: a pale sliver between two black lines, with
        # a nick where the folds were creased.
        top = len(body) - round((len(body) - height) * EDGE_HEIGHT)
        out[top:, mid - 2 : mid + 2] = (*OUTLINE, 255)
        out[top + 1 : -1, mid - 1 : mid + 1] = (0xFC, 0xFC, 0xF7, 255)
        for nick in (0.35, 0.7):
            out[top + int((len(body) - top) * nick), mid - 1 : mid + 1, :3] = 0x92
        return out
    width = math.cos(k * math.pi / 2)
    columns = np.arange(body.shape[1])
    source = np.round((columns - mid) / width + mid).astype(int)
    seen = (source >= 0) & (source < body.shape[1])
    out[:, columns[seen]] = body[:, source[seen]]
    solid = np.pad(out[..., 3] > 0, 1)
    inside = solid[:-2, 1:-1] & solid[2:, 1:-1] & solid[1:-1, :-2] & solid[1:-1, 2:]
    # It darkens as it turns from the light.
    out[..., :3] = np.where(inside[..., None], out[..., :3] * (1 - 0.3 * k), OUTLINE)
    out[out[..., 3] == 0] = 0
    return out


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
        clips = {"fold": cells}
        if actor in EDGE_BODIES:
            # Held to the columns the standing body takes up.
            solid = np.nonzero(cells[0][..., 3].any(axis=0))[0]
            reach = max(half - int(solid.min()), int(solid.max()) + 1 - half) + 2
            standing = cells[0][:, half - reach : half + reach]
            clips["edge"] = [edge(standing, reach, step) for step in range(EDGE_FRAMES)]
        for clip, frames in clips.items():
            for prefix, strip in (
                ("", frames),
                ("vermilion_", [negative(c) for c in frames]),
            ):
                folder = Path(output) / "enemies" / (prefix + actor)
                folder.mkdir(parents=True, exist_ok=True)
                Image.fromarray(np.concatenate(strip, axis=1)).save(
                    folder / f"{clip}.png"
                )
            print(actor, clip, frames[0].shape[1], len(frames))
