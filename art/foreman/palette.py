"""The Foreman's cell and its palette: chapter 1's own colours.

Everything is drawn at the hero's own 68 px to the H, its feet on the bottom
row, facing right (as every enemy sheet is). A concept is drawn on a 192 px
cell; the chosen body is drawn on a 224 px one, which leaves room over its
head for the ram swung up. The authoring grid uses the concepts'
cell, and `use_cell` changes it: an entry point calls it before it draws.

The steel ramp and the greens are read off the chapter's own tiles
(`surfaces/textures/sci_fi/dark_rivets.png` and `green_edge.png`), so the
Foreman is made of the room it stands in. The ambers are its own: nothing in
chapter 1 is warm, which is what makes a lamp coming on read as a warning.
"""

from __future__ import annotations

from tinyworld import Material

from .space import space

CONCEPT_CELL = 192
BOSS_CELL = 224
CELL = CONCEPT_CELL
PX_PER_H = 68.0


def use_cell(side: int):
    """Draw on a `side` x `side` cell, the feet on its bottom row."""
    space.resize(side, side)


use_cell(CONCEPT_CELL)

# The city's cold backlight on every right-facing edge, as the hero catches it.
RIM = "#8fb6ff"
OUTLINE = "#05040e"

# Chapter 1's tiles: #0e0b20 deep, #161731 body, #282c47 mid, #3b435c light.
STEEL = Material(
    ["#0e0b20", "#161731", "#282c47", "#3b435c", "#525b78"], line="#060412"
)
STEEL_DEEP = Material(["#08061a", "#0e0b20", "#161731", "#20243c"], line="#040310")
PLATE = Material(
    ["#161731", "#232743", "#343a5a", "#4a5374", "#636e92"], line="#09071a"
)
PISTON = Material(
    ["#282c47", "#3b435c", "#525b78", "#6f7a9c", "#919cc0"],
    line="#0e0b20",
    gloss=0.22,
    spec="#c3cbe4",
)
# A worn, warmer steel for the parts that do the work.
BRASS = Material(
    ["#2a2033", "#45354a", "#604b5c", "#7e6473", "#9c8089"], line="#140e1c"
)

# The chapter's greens: its trim, and so its lights.
GREEN = Material(
    ["#0a2420", "#13443f", "#1f6a46", "#2d814f", "#56af56"], line="#061613"
)
GREEN_LIT = Material(["#2d814f", "#56af56", "#88d660"], emissive=True)
EYE = Material(["#88d660"], emissive=True)

# Its own amber: the hazard stripes it is painted in, and the lamp it warns
# with. Nothing else in the chapter is this colour.
HAZARD = Material(
    ["#3a2408", "#6b4310", "#9c661a", "#cf9227", "#f5bb45"], line="#1c1004"
)
LAMP = Material(["#ff9c22", "#ffc457", "#ffe7b0"], emissive=True)
LAMP_DIM = Material(["#6b3c08", "#99590e"], emissive=True)
LAMP_RED = Material(["#ff3a2a", "#ff7a5a", "#ffc0a8"], emissive=True)
# A slot or a visor is lit flat: one colour, so it reads as amber rather
# than blowing out to the white at the top of a bulb's ramp.
VISOR = Material(["#ffb43a"], emissive=True)
VISOR_DIM = Material(["#a8650c"], emissive=True)
VISOR_RED = Material(["#ff5a2a"], emissive=True)

# The dark under a grille or inside a socket: flat, never lit or rimmed.
VOID = Material(["#040310"], rim=False, ambient=1.0, dither=0)
GRILLE = Material(["#0a0818"], rim=False, ambient=1.0, dither=0)

# What the Foreman turned out to run on. The concepts above were drawn as a
# furnace and are kept in those colours, because they are the record of a
# choice made in them; the body that was chosen runs on electricity instead,
# and everything it gives off is cold. The hazard paint stays warm, so the
# charge and the paint never read as the same thing.
ARC = Material(["#17306f", "#2f7fd0", "#7fd8ff", "#eaf8ff"], emissive=True)
ARC_DIM = Material(["#1e3f8f", "#3a7fd0"], emissive=True)
SPARK = Material(["#bfeaff"], emissive=True)
# A slot or a visor lit by that charge: flat, one colour, as the ambers are.
SLOT = Material(["#7fd8ff"], emissive=True)

# The furnace's own smoke and embers, shared by the concepts and the rig.
SMOKE = [
    Material(["#1a1b33", "#23253f"], rim=False, ambient=0.7, dither=0),
    Material(["#121327", "#1a1b33"], rim=False, ambient=0.7, dither=0),
]
EMBER = Material(["#ff7a28"], emissive=True)
