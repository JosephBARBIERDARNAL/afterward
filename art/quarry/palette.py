"""The Cobalt Quarry's bodies, and the palette they are drawn in.

Everything is drawn at the hero's own 68 px to the H, its feet on the bottom
row, facing right (as every enemy sheet is). The authoring grid uses
the Quarry's cell; an entry point calls `use_cell` before it draws if it
wants another.

The chapter is golems: black quarry stone with cobalt crystal grown through
it, taken from the golem pack dropped in `src/assets/Golems_Free_Version/` and
read the way the Marsh read its own. It is eight colours and no more — a body of
`#0A0B0F`, `#20243A`, `#313B55` and `#576A8F`, and a crystal of `#0E2385`,
`#1047AD`, `#36A0F1` and `#90D8FF` — and both halves of that are kept
whole. The pack ships that crystal in an Orange as well as a Blue, and the
chapter uses both: the Blue is what a golem is, and the Orange is what its
stronger type wears (`VEINS`). What is added is depth and a rule: the stone is never the brightest
thing on the body and the crystal always is, so a golem reads as a dark
mass with a lit seam running through it at any size.

The pack's own golems are cartooned — a head a third of the body, arms that
stop at the hip, feet drawn as two blocks. These are not. They are built
like the Marsh's bodies and the chapter 1 robots: real shoulders over real
hips, a limb that bends where a limb bends, and a mass that carries its own
weight. The reference is in the material and the crystal, not the cartoon.

Nothing here is worked stone and nothing is drawn with a compass. An
ellipse lit as a sphere has one smooth highlight sliding round one smooth
edge, which at any size is rubber; a cut slab of a lighter grey is sheet
metal bolted to a boulder. Every mass on every body is therefore a chipped
outline with PLANES cut into it — `parts.rock` and `parts.facet` — and the
only thing on a golem allowed to be brighter than the stone is the
crystal.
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

# The Quarry's backlight. Its crystal throws cold blue into the room, so
# what catches the light on a right-facing edge is bluer than the city's and
# colder than the Marsh's. Held low: wet stone is not polished.
RIM = "#9CC4FF"
RIM_STRENGTH = 0.30
OUTLINE = "#05060A"

# The stone. The pack's four, with steps cut in between them: a shoulder on
# a body this black needs somewhere to turn before it reaches the outline.
# The ramp sits one step LOWER than the pack's, so a mass facing the viewer
# lands on `#20243A` and not on `#313B55` — the pack's own golem is
# two-thirds near-black by pixel count, and a body that drifts up the ramp
# stops being a hole in the room. `#576A8F` is left out of it entirely: it
# belongs to the backlight, so the one time the eye sees it is on an edge
# turned to the light. Dithered a little, unlike the Marsh's cloth — this
# is rock, and up close the grain is part of what says so.
STONE = Material(
    ["#06070B", "#0A0B0F", "#161A2A", "#20243A", "#313B55"],
    line="#06070B",
    ambient=0.24,
    dither=0.05,
)
# A step under it, for what hangs behind the body: a far arm, a far leg.
STONE_DEEP = Material(
    ["#04050A", "#06070B", "#0A0B0F", "#161A2A", "#20243A"],
    line="#04050A",
    ambient=0.24,
    dither=0.05,
)
# A limb a couple of pixels across is all edge: the backlight would run the
# length of it and turn it into a lit wire, so the thin parts take the
# stone's ramp with the rim left off.
STONE_THIN = Material(
    ["#06070B", "#0A0B0F", "#161A2A", "#20243A", "#313B55"],
    line="#06070B",
    ambient=0.24,
    dither=0,
    rim=False,
)
STONE_DEEP_THIN = Material(
    ["#04050A", "#06070B", "#0A0B0F", "#161A2A", "#20243A"],
    line="#04050A",
    ambient=0.24,
    dither=0,
    rim=False,
)
# Flat black, never lit or rimmed: a socket, the gap under a slab, the
# inside of a hollow skull.
VOID = Material(["#030509"], rim=False, ambient=1.0, dither=0)

# The crystal: the chapter's one saturated colour, and the only thing a
# stronger type changes. A stronger golem in this game is the same sheets in
# another palette (`scripts/recolour_monsters.py`), and the chapter's law —
# the stone is never the brightest thing and the crystal always is — leaves
# the crystal as the only place a variant can speak.
#
# Each vein is four colours, dark to light. The rest is built off them: the
# dim mineral is the ramp with the light taken out of it, and the hot step
# is the ramp's own top colour taken most of the way to white. Not white
# itself — a shared white burns the difference out of every core on the
# body, which is exactly where the eye goes first.
VEINS = {
    # The pack's own Blue, which the chapter is cut from.
    "cobalt": ["#0E2385", "#1047AD", "#36A0F1", "#90D8FF"],
    # And its Orange, which ships beside it. What the stronger types wear:
    # the seam burnt through. At 48 px to the H a body is a black
    # silhouette and the crystal is the whole of the signal, so a variant
    # has to move across the colour wheel rather than up the value scale.
    "ember": ["#7E2809", "#AD4F05", "#D19015", "#F3DD48"],
}


def _shift(code: str, k: float) -> str:
    """The same colour `k` of the way to white, or toward black for k < 0."""
    r, g, b = (int(code[i : i + 2], 16) for i in (1, 3, 5))
    if k >= 0:
        return "#%02X%02X%02X" % tuple(round(c + (255 - c) * k) for c in (r, g, b))
    return "#%02X%02X%02X" % tuple(round(c * (1 + k)) for c in (r, g, b))


CRYSTAL: Material
CRYSTAL_DIM: Material
CRYSTAL_HOT: Material
EYE: Material
EYE_DIM: Material
EYE_HOT: Material
FLASH: Material
VEIN: str


def use_vein(name: str):
    """Put the chapter in one of `VEINS`. Everything that draws crystal asks
    for its material through `lit`, `spark`, `vein` or `dull`, so this is the
    whole of what a stronger type changes."""
    global CRYSTAL, CRYSTAL_DIM, CRYSTAL_HOT, EYE, EYE_DIM, EYE_HOT, FLASH, VEIN
    VEIN = name
    low, mid, high, top = VEINS[name]
    blaze = _shift(top, 0.6)
    CRYSTAL = Material([low, mid, high, top], emissive=True)
    CRYSTAL_DIM = Material(
        [_shift(c, -0.45) for c in (low, mid, high, top)], emissive=True
    )
    CRYSTAL_HOT = Material([mid, high, top, blaze], emissive=True)
    EYE = Material([top], emissive=True)
    EYE_DIM = Material([mid], emissive=True)
    EYE_HOT = Material([blaze], emissive=True)
    FLASH = EYE_HOT


use_vein("cobalt")


def vein() -> Material:
    """The crystal as it is, lit from inside."""
    return CRYSTAL


def dull() -> Material:
    """The crystal gone cold — a shard that is only mineral. What a golem
    wears while it has not seen anyone."""
    return CRYSTAL_DIM


def lit(level: float) -> Material:
    """The crystal at `level`, 0 to 1: a seam coming up to burn."""
    if level > 0.66:
        return CRYSTAL_HOT
    return CRYSTAL if level > 0.3 else CRYSTAL_DIM


def spark(level: float) -> Material:
    """An eye or a core at `level`, 0 to 1."""
    if level > 0.8:
        return EYE_HOT
    return EYE if level > 0.3 else EYE_DIM
