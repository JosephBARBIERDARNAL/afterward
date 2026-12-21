"""Render the hero's sheets for the game, from `q_moves.py`, with
Lean's body (`l_rig.py`).


Writes one sheet per clip of `src/assets/player/animations.yaml` into
`src/assets/player/sheets/<clip>.png` (128 px cells, side by side), the veins
the dust held shows as over it (`veins.py`) into `player/veins/`, and prints
the `frames` and `fps` each clip's line must give. A clip is a source clip of
`q_moves.py` sampled to the game's own timing: its length is gameplay (a
blow, a landing, the wall push, the grab and the slam last exactly as long as
their clip), and a blow lands on its `contact_s` of `config/weapons.yaml`.

Only what belongs to the body is baked in: its threads, the smears of its
fists, feet and weapons, the weapon of dust a blow makes (wraps round the
fists and feet, a sword, an axe), the glow of its knuckles, the dash's
afterimages,
the light leaving its chest, its burning and embers. The game plays its own
dust, hit sparks and hit flash.
"""

from __future__ import annotations

from dataclasses import dataclass, replace
from pathlib import Path

import numpy as np
from PIL import Image

HERE = Path(__file__).resolve().parent


from . import veins  # noqa: E402
from .q_moves import JUMP, Shown, clip_frame, keyed  # noqa: E402
from .q_preview import render_frames, shift_x  # noqa: E402
from .q_rig import Fx  # noqa: E402

ROOT = HERE.parents[1]
PLAYER = ROOT / "src" / "assets" / "player"
# The game centres the cell on the collision box and turns the sprite round
# about the cell's middle, so the body (drawn about x 66.5 of the cell, its
# feet about 66) is moved to stand on x 64, lest it hop sideways when it turns.
CENTRE_SHIFT = -3
# Whose embers and motes are the body's own (the rest are thrown into the
# world: sparks off a wall, light drawn in by a bonus).
BODY_MOTES = {"healing", "dissolve", "release"}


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
# the game's: strike_1 0.29 s, strike_2 0.33, kick 0.27, sword_sweep 0.33,
# sword_rise 0.35, sword_thrust 0.46, land 0.35, wall_jump
# 0.125, ledge_step 0.3, ledge_climb 0.5, ledge_pull 0.7, hit 0.21, grab 0.44,
# grab_whiff 0.36, ground_slam 0.5, healing 0.58, dissolve 0.42, empowered 0.8.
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
    "ledge_step": Sheet("ledge_step", 12, 40, (0, 15)),
    "ledge_climb": Sheet("ledge_climb", 20, 40, (0, 24)),
    "ledge_pull": Sheet("ledge_pull", 28, 40, (0, 29)),
    "hit": Sheet("hit", 10, 48, (0, 15)),
    "strike_1": Sheet("punch_1", 14, 48, (0, 15), contact=(0.12, 5)),
    "strike_2": Sheet("punch_2", 16, 48, (0, 19), contact=(0.14, 7)),
    "kick": Sheet("punch_3", 13, 48, (0, 23), contact=(0.11, 7)),
    "sword_sweep": Sheet("sword_sweep", 16, 48, (0, 16), contact=(0.14, 6)),
    "sword_rise": Sheet("sword_rise", 17, 48, (0, 17), contact=(0.15, 7)),
    "sword_thrust": Sheet("sword_thrust", 22, 48, (0, 22), contact=(0.21, 9)),
    # The Axe's blows (`config/weapons.yaml`): the chop 0.56 s, the cleave
    # (its Heavy) 0.5, the chop in mid-air 0.42, and its slam 0.5.
    "axe_chop": Sheet("axe_chop", 27, 48, (0, 26), contact=(0.3, 14)),
    "axe_cleave": Sheet("axe_cleave", 24, 48, (0, 23), contact=(0.16, 8)),
    "axe_air": Sheet("axe_air", 20, 48, (0, 19), contact=(0.2, 9)),
    "axe_slam": Sheet("axe_slam", 24, 48, (0, 23)),
    # The Sword's slam, 0.5 s.
    "sword_slam": Sheet("sword_slam", 24, 48, (0, 23)),
    # Turning to a weapon in the Hub, 0.65 s.
    "draw_hands": Sheet("draw_hands", 26, 40, (0, 25)),
    "draw_sword": Sheet("draw_sword", 26, 40, (0, 25)),
    "draw_axe": Sheet("draw_axe", 26, 40, (0, 25)),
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
    # Release: the gather, the burst on the source's frame 8, and the
    # settle, 0.42 s in all.
    "release": Sheet("release", 20, 48, (0, 20)),
    # Sitting on a rooftop's edge, under the main menu.
    "sit": Sheet("sit", 64, 24, (0, 64), loop=True),
    # Getting up off it once Begin is pressed, into the jump's crouch, 1.125 s.
    "stand_up": Sheet("stand_up", 27, 24, (0, 36)),
}
# Clips that play another's sheet (the moves left for later borrow the
# nearest one): clip -> (sheet, first frame, frames, fps).
BORROWED = {
    "rise": ("land", 0, 17, 21),
}


# The clips the body is not whole in, or that no run plays: none of the dust
# held shows on them.
UNVEINED = {"dissolve", "materialize", "sit", "stand_up"}


def still(p):
    """`p` with its dust leaving the body every way, whatever the hero does."""
    return replace(p, still=1.0)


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
        wraps=fx.wraps,
        swords=fx.swords,
        specks=fx.specks,
        glows=fx.glows,
        motes=fx.motes if name in BODY_MOTES else [],
        rings=[],
        puffs=fx.puffs,
        axes=fx.axes,
    )
    kept = Shown(ghosts=shown.ghosts, dissolve=shown.dissolve)
    return keep, kept


def frames_of(spec: Sheet):
    out = []
    for j in range(spec.frames):
        if spec.hold is not None:
            # one pose held, its threads streaming through one loop
            held = keyed(JUMP, spec.hold)
            out.append((still(held), j / spec.frames, Fx(), Shown()))
            continue
        s = source_frame(spec, j)
        p, t, fx, shown = clip_frame(spec.source, s)
        if spec.loop:
            t = j / spec.frames  # the threads close their loop with the clip's
        fx, shown = body_only(spec.source, fx, shown)
        out.append((still(p), t, fx, shown))
    return out


def export(output=PLAYER, names=None):
    """Writes the sheets of `names` (all of them by default) under
    `<output>/sheets`, and the veins laid over them under `<output>/veins`."""
    for folder in ("sheets", "veins"):
        (output / folder).mkdir(parents=True, exist_ok=True)
    for name in SPECS if names is None else names:
        spec = SPECS[name]
        posed = frames_of(spec)
        drawn = render_frames(posed)
        sheet = np.concatenate([shift_x(img, CENTRE_SHIFT) for img, _, _ in drawn], 1)
        Image.fromarray(sheet).save(output / "sheets" / f"{name}.png")
        if name not in UNVEINED:
            laid = [
                shift_x(
                    veins.frame(p, j / spec.frames, fx, (img[..., 3] > 0) & ~glow),
                    CENTRE_SHIFT,
                )
                for j, ((p, _, fx, _), (img, glow, _)) in enumerate(zip(posed, drawn))
            ]
            Image.fromarray(np.concatenate(laid, 1)).save(
                output / "veins" / f"{name}.png", optimize=True
            )
        print(f"{name}: frames {spec.frames}, fps {spec.fps:g}")
