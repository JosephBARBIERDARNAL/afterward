"""Glass Dunes: the chapter 5 bodies, and the palette they are drawn in.

A bleached desert at midday: pale gold sky, sandstone, broken glass pillars.
The backdrop is light, so the bodies are dark against it: scorched bronze and
sun-baked umber, never sand-coloured (a sand body on a sand room is a hole
in the picture). The accent is desert glass, light blue, lit from inside: the
one saturated, emissive thing on a body, the way the Quarry's crystal was.

Drawn at the hero's 68 px to the H, feet on the bottom row, facing right.
Shared by every design so the four read as one chapter. A design may add a
material of its own (a carapace sheen, cloth), but keeps to these ramps.
"""

from __future__ import annotations

from tinyworld import Material

from .space import space

CELL = 144
PX_PER_H = 68.0


def use_cell(side: int):
    """Draw on a `side` x `side` cell, the feet on its bottom row."""
    space.resize(side, side)


use_cell(CELL)

# Midday sun from above and in front: a warm, bright rim.
RIM = "#FFE2A8"
RIM_STRENGTH = 0.32
OUTLINE = "#140B06"

# The body: scorched bronze to umber. Its top step is still darker than the
# backdrop's sand, so a body always reads as a figure on the room.
BODY = Material(
    ["#120A06", "#24140C", "#3A2414", "#56361C", "#74502A"],
    line="#120A06",
    ambient=0.26,
    dither=0.04,
)
# A step under it, for the far limbs.
BODY_DEEP = Material(
    ["#0C0704", "#180E08", "#24140C", "#3A2414", "#56361C"],
    line="#0C0704",
    ambient=0.26,
    dither=0.04,
)
# Thin limbs take the ramp without the rim, so they do not turn into wire.
BODY_THIN = Material(
    ["#120A06", "#24140C", "#3A2414", "#56361C", "#74502A"],
    line="#120A06",
    ambient=0.26,
    dither=0,
    rim=False,
)
# Cloth and wrappings: bleached linen, dulled so it never outshines the glass.
CLOTH = Material(
    ["#3A2E22", "#5E4C38", "#86704F", "#AE966C"],
    line="#1A120A",
    ambient=0.3,
    dither=0.02,
)
VOID = Material(["#070403"], rim=False, ambient=1.0, dither=0)

# Desert glass. Base types wear light blue; `amethyst.py` recolors stronger ones.
GLASS = {
    "sky": ["#24527E", "#4A8CC8", "#8CCBF5", "#DDF3FF"],
}

# The ground the previews stand on: the chapter's pale sand at midday.
PREVIEW_BG = (226, 206, 160)


GLASS_LIT: Material
GLASS_DIM: Material
GLASS_HOT: Material
EYE: Material
EYE_DIM: Material
EYE_HOT: Material


def use_glass(name: str = "sky"):
    """Glass materials for `name`. `glass()` is lit, `glass_dim()` cold,
    `glass_hot()` flaring, `eye(level)` a core or an eye at 0..1."""
    global GLASS_LIT, GLASS_DIM, GLASS_HOT, EYE, EYE_DIM, EYE_HOT
    low, mid, high, top = GLASS[name]
    GLASS_LIT = Material([low, mid, high, top], emissive=True)
    GLASS_DIM = Material([low, low, mid, high], emissive=True)
    GLASS_HOT = Material([mid, high, top, "#F2FAFF"], emissive=True)
    EYE = Material([top], emissive=True)
    EYE_DIM = Material([mid], emissive=True)
    EYE_HOT = Material(["#F2FAFF"], emissive=True)


use_glass()


def glass(level: float = 0.5) -> Material:
    if level > 0.66:
        return GLASS_HOT
    return GLASS_LIT if level > 0.3 else GLASS_DIM


def eye(level: float = 0.5) -> Material:
    if level > 0.8:
        return EYE_HOT
    return EYE if level > 0.3 else EYE_DIM
