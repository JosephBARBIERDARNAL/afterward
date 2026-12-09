"""The Hub merchant's cell and its palette.

Everything is drawn at the hero's own 68 px to the H, the feet on the bottom
row of a 160 px cell. The merchant stands right of the hero's spawn, so it
faces left, toward whoever walks in.

It is one of the very few things in the game that is not an enemy, and its
colours say so before its shape does. The enemies are near-black with one
hot pink-red; the hero is violet shot with the same pink; the Foreman is cold
steel and electric blue; the Hub itself is blue-violet with green trim. The
Hub is a city's ruin, and the merchant is what still works in it: clean white
ceramic and dark polymer where the enemies are rust and shadow, an orange
suit, a warm amber gel, and screens and holograms in amber and mint. Its
lights are soft and steady rather than flashing, and nothing on it is red.
"""

from __future__ import annotations

from tinyworld import Material

from .space import space

CELL = 160
PX_PER_H = 68.0


def use_cell(side: int):
    """Draw on a `side` x `side` cell, the feet on its bottom row."""
    space.resize(side, side)


use_cell(CELL)

# The same cold backlight on every right-facing edge as the hero catches, a
# little softer: it lives in the Hub, under the lamps.
RIM = "#8fb6ff"
RIM_STRENGTH = 0.32
OUTLINE = "#07050c"

# Its materials.
CERAMIC = Material(
    ["#262b37", "#454d5e", "#727c90", "#aab3c4", "#dfe5ee"],
    line="#10131a",
    gloss=0.12,
    spec="#ffffff",
)
CERAMIC_DEEP = Material(["#191d27", "#2e3442", "#4a5264", "#6b7489"], line="#0b0d13")
POLY = Material(["#0c0d14", "#171922", "#242734", "#353a4a", "#4a5064"], line="#06070b")
SUIT = Material(["#2c1405", "#572a0a", "#8f4812", "#c76a1e", "#ef9440"], line="#170a02")
SAFFRON = Material(
    ["#2e1407", "#55250c", "#874017", "#b85e22", "#df8a3c"], line="#1a0b04"
)
SKIN = Material(["#3a2218", "#6a4030", "#9a6448", "#c48c68", "#e2b48c"], line="#1c100b")
GLASS = Material(
    ["#10262c", "#1b3d45", "#2a5a60", "#4b8a88"],
    line="#071316",
    gloss=0.25,
    spec="#e8fff6",
)
# A gel body, lit from inside: warm, soft, never a wound's red.
GEL = Material(
    ["#4a2a08", "#7a4a10", "#b47420", "#e0a440", "#ffd27a"],
    line="#251404",
    gloss=0.2,
    spec="#fff6d8",
)

# Flat darks: a visor, a screen switched off, an eye.
VOID = Material(["#06040a"], rim=False, ambient=1.0, dither=0)
# A shadow on the floor under something that floats.
SHADOW = Material(["#06050c"], rim=False, ambient=1.0, dither=0)

# Screens, holograms and lamps: lit, so they bloom. Small ones are lit flat,
# so they read as a point rather than a white blob.
HOLO = Material(["#17664f", "#2fb88c", "#7cf0c8"], emissive=True)
HOLO_DIM = Material(["#0f4234", "#1a6e55"], emissive=True)
MINT_DOT = Material(["#8cf5d2"], emissive=True)
AMBER = Material(["#ffb347"], emissive=True)
AMBER_RAMP = Material(["#a8580e", "#ff9c2e", "#ffd27a"], emissive=True)
AMBER_DIM = Material(["#6a3a0c"], emissive=True)
GOLD_GLINT = Material(["#ffe9a0"], emissive=True)
THRUST = Material(["#ff8a2a", "#ffc46a", "#fff2c8"], emissive=True)

# A hologram's shell, edge-lit: the ramp runs from bright at a shape's rim to
# dim at its middle, so a figure reads as a skin of light.
HOLO_SHELL = Material(["#86f5cf", "#2fa47f", "#17654f", "#114d3d"], emissive=True)
HOLO_EDGE = Material(["#86f5cf"], emissive=True)
HOLO_INK = Material(["#06302a"], emissive=True)
AMBER_SHELL = Material(["#ffd890", "#d88a22", "#8e4f0e", "#5e340a"], emissive=True)
AMBER_EDGE = Material(["#ffd890"], emissive=True)
AMBER_INK = Material(["#2a1404"], emissive=True)
WHITE_HOT = Material(["#fff6dc"], emissive=True)
