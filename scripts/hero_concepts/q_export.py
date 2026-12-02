"""Render the hero's sheets for the game, from `q_moves.py`.

    uv run --with numpy --with pillow python scripts/hero_concepts/q_export.py

Writes one sheet per clip of `src/assets/player/animations.yaml` into
`src/assets/player/sheets/<clip>.png` (128 px cells, side by side) and prints
the `frames` and `fps` each clip's line must give. A clip is a source clip of
`q_moves.py` sampled to the game's own timing: its length is gameplay (a
blow, a landing, the wall push, the grab and the slam last exactly as long as
their clip), and a blow lands on its `contact_s` of `config/gameplay.yaml`.

The clips the hero can play before the mask is on (the Hub, as a run
begins) are drawn again with the face bare into `sheets/bare/`, and the mask
as it lies waiting there into `sheets/lying_mask.png`, one frame for each
of its scars.

Only what belongs to the body is baked in: its threads, the smears of its
fists and feet, the glow of its knuckles and mask, the dash's afterimages,
the light leaving its chest, its burning and embers. The game plays its own
dust, hit sparks and hit flash.
"""

from __future__ import annotations

import sys
from dataclasses import dataclass, replace
from pathlib import Path

import numpy as np
from PIL import Image

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))

from q_moves import JUMP, MASK_LYING, Shown, clip_frame, keyed  # noqa: E402
from q_preview import render_frames, shift_x  # noqa: E402
from q_rig import SCARS, Fx, ShedFrame, draw_mask  # noqa: E402

ROOT = HERE.parents[1]
SHEETS = ROOT / "src" / "assets" / "player" / "sheets"
# The game centres the cell on the collision box and turns the sprite round
# about the cell's middle, so the body (drawn about x 66.5 of the cell, its
# feet about 66) is moved to stand on x 64, lest it hop sideways when it turns.
CENTRE_SHIFT = -3
# Whose embers and motes are the body's own (the rest are thrown into the
# world: sparks off a wall, light drawn in by a bonus).
BODY_MOTES = {"death", "healing", "dissolve"}


@dataclass
class Sheet:
    """A game clip: `frames` of `source` sampled at `fps`."""

    source: str
    frames: int
    fps: float
    span: tuple = (
        0.0,
        None,
    )  # the source's frames it covers (end exclusive for a loop)
    loop: bool = False
    contact: tuple | None = None  # (contact_s, the source frame the blow lands on)
    reverse: bool = False
    hold: float | None = None  # a loop of one held pose of the source (frame)


# Each clip of animations.yaml, and how its sheet is drawn. The lengths are
# the game's: strike_1 0.29 s, strike_2 0.33, kick 0.27, uppercut 0.33, land
# 0.35, wall_jump 0.125, hit 0.21, grab 0.44, grab_whiff 0.36, ground_slam
# 0.5, healing 0.58, dissolve 0.42, empowered 0.8.
SPECS = {
    "idle": Sheet("idle", 64, 24, (0, 64), loop=True),
    "walk": Sheet("walk", 48, 40, (0, 48), loop=True),
    "jog": Sheet("run", 32, 40, (0, 32), loop=True),
    "jump": Sheet("jump", 12, 48, (5, 11)),
    "ascend": Sheet("jump", 16, 24, hold=12, loop=True),
    "descend": Sheet("jump", 16, 24, hold=27, loop=True),
    "land": Sheet("jump", 17, 48, (31, 40)),
    "wall_slide": Sheet("wall_jump", 12, 24, (0, 12), loop=True),
    "wall_jump": Sheet("wall_jump", 6, 48, (15, 21)),
    "ledge_climb": Sheet("wall_jump", 10, 40, (37, 46)),
    "hit": Sheet("hit", 10, 48, (0, 15)),
    "death": Sheet("death", 84, 30, (0, 83)),
    "strike_1": Sheet("punch_1", 14, 48, (0, 15), contact=(0.12, 5)),
    "strike_2": Sheet("punch_2", 16, 48, (0, 19), contact=(0.14, 7)),
    "kick": Sheet("punch_3", 13, 48, (0, 23), contact=(0.11, 7)),
    "uppercut": Sheet("uppercut", 16, 48, (0, 19), contact=(0.13, 8)),
    "grab": Sheet("grab", 22, 50, (0, 21)),
    "grab_whiff": Sheet("grab_whiff", 18, 50, (0, 17)),
    "pounce": Sheet("jump", 24, 36, (3, 38)),
    "ground_slam": Sheet("ground_slam", 24, 48, (0, 23)),
    "dash": Sheet("dash", 16, 48, (2, 15)),
    "healing": Sheet("healing", 28, 48, (0, 27)),
    "summon": Sheet("empowered", 16, 32, (0, 10)),
    "dissolve": Sheet("dissolve", 20, 48, (0, 19)),
    "materialize": Sheet("dissolve", 20, 48, (0, 19), reverse=True),
    "empowered": Sheet("empowered_game", 40, 50, (0, 40)),
    # 60 frames keep the sheet within a texture's 8192 px; the source's frame
    # 42 (the mask meeting the face) falls on the sheet's frame 35.
    "don": Sheet("don", 60, 24, (0, 70.8)),
}
# The sheets drawn again with the face bare, for the hero before the mask
# is on: whatever it can do in the Hub.
# The clips only the bare-faced hero plays, drawn into `sheets/bare/` alone:
# a blow thrown without the mask, coming to nothing.
BARE_ONLY = {"fizzle": Sheet("fizzle", 14, 30, (0, 15))}
BARE = ["idle", "walk", "jog", "jump", "ascend", "descend", "land", "wall_slide", "wall_jump", "ledge_climb", "hit", "dissolve", "materialize"]
# Clips that play another's sheet (the moves left for later borrow the
# nearest one): clip -> (sheet, first frame, frames, fps).
BORROWED = {
    "riposte": ("strike_2", 0, 16, 48),
    "parry": ("idle", 0, 4, 16),
    "climb": ("idle", 0, 8, 18),
    "rise": ("land", 0, 17, 21),
    "wall_run": ("wall_run", 0, 32, 40),
}


def source_frame(spec: Sheet, j: int) -> float:
    """The source frame the game's frame `j` shows."""
    a, b = spec.span
    if spec.contact:
        contact_s, hit = spec.contact
        tau = j / spec.fps
        last = (spec.frames - 1) / spec.fps
        if tau <= contact_s:
            return a + (hit - a) * tau / contact_s
        return hit + (b - hit) * (tau - contact_s) / (last - contact_s)
    k = j / spec.frames if spec.loop else j / max(1, spec.frames - 1)
    s = a + (b - a) * k
    return b - (s - a) if spec.reverse else s


def body_only(name, fx: Fx, shown: Shown):
    """What of a frame's effects the sheet keeps."""
    keep = Fx(
        streaks=fx.streaks,
        glows=fx.glows,
        motes=fx.motes if name in BODY_MOTES | {"don"} else [],
        rings=fx.rings if name == "don" else [],
        puffs=fx.puffs,
    )
    kept = Shown(ghosts=shown.ghosts, dissolve=shown.dissolve, mask=shown.mask, face=shown.face)
    return keep, kept


def frames_of(spec: Sheet, bare: bool = False):
    out = []
    for j in range(spec.frames):
        if spec.hold is not None:
            # one pose held, its threads streaming through one loop
            held = keyed(JUMP, spec.hold)
            if bare:
                held = replace(held, power=0.0)
            out.append((held, j / spec.frames, Fx(), Shown(face=not bare)))
            continue
        s = source_frame(spec, j)
        p, t, fx, shown = clip_frame(spec.source, s)
        if spec.loop:
            t = j / spec.frames  # the threads close their loop with the clip's
        fx, shown = body_only(spec.source, fx, shown)
        if bare:
            p = replace(p, power=0.0)
            shown.face, shown.mask = False, None
        out.append((p, t, fx, shown))
    return out


def main():
    SHEETS.mkdir(parents=True, exist_ok=True)
    rendered = {}
    for name, spec in SPECS.items():
        frames = [
            shift_x(img, CENTRE_SHIFT) for img, _, _ in render_frames(frames_of(spec))
        ]
        rendered[name] = frames
        Image.fromarray(np.concatenate(frames, axis=1)).save(SHEETS / f"{name}.png")
        print(f"{name}: frames {spec.frames}, fps {spec.fps:g}")
    # Wall Runner: the jog turned a quarter turn, the feet on the wall to
    # the right and the head out over the room, running up it.
    turned = [np.rot90(img, 1) for img in rendered["jog"]]
    Image.fromarray(np.concatenate(turned, axis=1)).save(SHEETS / "wall_run.png")
    print("wall_run: frames 32, fps 40")
    (SHEETS / "bare").mkdir(exist_ok=True)
    for name, spec in [(name, SPECS[name]) for name in BARE] + list(BARE_ONLY.items()):
        frames = [
            shift_x(img, CENTRE_SHIFT)
            for img, _, _ in render_frames(frames_of(spec, bare=True))
        ]
        Image.fromarray(np.concatenate(frames, axis=1)).save(SHEETS / "bare" / f"{name}.png")
        print(f"bare/{name}: frames {spec.frames}, fps {spec.fps:g}")
    # The mask lying where the hero takes it up, as the `don` clip has it,
    # without a scar, then with each of `SCARS` in turn.
    lying = []
    for scars in range(len(SCARS) + 1):
        f = ShedFrame(rim_color="#9c86ff", rim_strength=0.5, outline="#030207")
        at, turn = MASK_LYING
        draw_mask(f, at, 0.0, 0.0, turn, 0.0, scars)
        img, _ = f.finish()
        lying.append(shift_x(img, CENTRE_SHIFT))
    Image.fromarray(np.concatenate(lying, axis=1)).save(SHEETS / "lying_mask.png")
    print(f"lying_mask: frames {len(lying)}")


if __name__ == "__main__":
    main()
