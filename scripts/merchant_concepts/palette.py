"""The Hub merchant's cell and its palette.

Everything is drawn at the hero's own 68 px to the H, the feet on the bottom
row of a 160 px cell. The merchant stands right of the hero's spawn, so it
faces left, toward whoever walks in.

It is one of the very few things in the game that is not an enemy, and its
colours say so before its shape does. The enemies are near-black with one
hot pink-red; the hero is violet shot with the same pink; the Foreman is cold
steel and electric blue; the Hub itself is blue-violet with green trim. So the
merchant is drawn warm: candle amber, brass, saffron cloth, cream and a deep
teal, none of which anything hostile wears. Its light is soft and steady
rather than flashing, and nothing on it is red.
"""

from __future__ import annotations

import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "hero_concepts"))

import rig  # noqa: E402
from rig import Mat  # noqa: E402

CELL = 160
PX_PER_H = 68.0


def use_cell(side: int):
    """Draw on a `side` x `side` cell, the feet on its bottom row."""
    rig.resize(side, side)


use_cell(CELL)

# The same cold backlight on every right-facing edge as the hero catches, a
# little softer: it lives in the Hub, under the lamps.
RIM = "#8fb6ff"
RIM_STRENGTH = 0.32
OUTLINE = "#07050c"

# Cloth: a deep sea teal, and a saffron for whoever wears warm colours.
TEAL = Mat(["#081a20", "#0f2d35", "#174450", "#22606a", "#357f84"], line="#040e12")
TEAL_DEEP = Mat(["#050f14", "#0a1f26", "#112f38", "#184049"], line="#030a0d")
SAFFRON = Mat(["#2e1407", "#55250c", "#874017", "#b85e22", "#df8a3c"], line="#1a0b04")
SAFFRON_DEEP = Mat(["#1e0d05", "#3a1a09", "#5c2d10", "#7c4116"], line="#120703")
OLIVE = Mat(["#15160a", "#282a12", "#40431c", "#5b5e29", "#7a7e3a"], line="#0b0c05")
PLUM = Mat(["#170b1c", "#28142f", "#3d2246", "#55345e"], line="#0c0610")

# Materials.
WOOD = Mat(["#1c0f08", "#331c10", "#4e2e19", "#6e4426", "#8d5c35"], line="#0f0804")
BRASS = Mat(["#2c1b08", "#573a12", "#8a611d", "#c0912f", "#ebc463"], line="#170e04", gloss=0.18, spec="#fff1c2")
BONE = Mat(["#3d342d", "#6a5d50", "#9c8d78", "#cdbf9f", "#efe6cc"], line="#1d1814")
FUR = Mat(["#2c221e", "#4c3c31", "#75604b", "#a38867", "#cdb48c"], line="#150f0c", dither=0.06)
FUR_DEEP = Mat(["#1b1411", "#30251f", "#4b3b2f", "#665140"], line="#0e0a08", dither=0.06)
GLASS = Mat(["#10262c", "#1b3d45", "#2a5a60", "#4b8a88"], line="#071316", gloss=0.25, spec="#e8fff6")
IRON = Mat(["#121019", "#1f1c29", "#2f2b3c", "#454056", "#5f5a72"], line="#08070d")
CANVAS = Mat(["#2a2219", "#463a2b", "#6a5a43", "#8f7c5c", "#b29d78"], line="#140f0a")
SHELL = Mat(["#201a12", "#3c3020", "#5d4b30", "#857046", "#ae9862"], line="#120d08")

# Flat darks: inside a hood, a mouth, a slot.
VOID = Mat(["#06040a"], rim=False, ambient=1.0, dither=0)

# Its lights: a candle's amber and the mint of a fair trade. Lit flat when
# small, so they read as a point rather than a white blob.
FLAME = Mat(["#ff8a2a", "#ffbe5c", "#fff0bc"], emissive=True)
EMBER = Mat(["#ffb45a"], emissive=True)
EYE_WARM = Mat(["#ffd27a"], emissive=True)
MINT = Mat(["#38c99a", "#7ef2cc", "#dcfff2"], emissive=True)
MINT_DOT = Mat(["#8cf5d2"], emissive=True)
GOLD_GLINT = Mat(["#ffe9a0"], emissive=True)
# A lantern's glass, lit from inside: dim enough that the flame still reads.
LANTERN_GLASS = Mat(["#7a3e12", "#ab5d1c", "#d9842c"], emissive=True)
# Steam and smoke, flat and never outlined.
STEAM = [
    Mat(["#55606e", "#6f7b88"], rim=False, ambient=0.7, dither=0),
    Mat(["#414b5a", "#55606e"], rim=False, ambient=0.7, dither=0),
]
# A shadow on the floor under something that floats.
SHADOW = Mat(["#06050c"], rim=False, ambient=1.0, dither=0)
