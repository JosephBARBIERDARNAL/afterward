"""The Cobalt Quarry's bodies, and the palette they are drawn in.

Everything is drawn at the hero's own 68 px to the H, its feet on the bottom
row, facing right (as every enemy sheet is). Importing this sets `rig` up for
the Quarry's cell; an entry point calls `use_cell` before it draws if it
wants another.

The chapter is golems: black quarry stone with cobalt crystal grown through
it, taken from the golem pack dropped in `src/assets/Golems_Free_Version/` and
read the way the Marsh read its own. It is eight colours and no more — a body of
`#0A0B0F`, `#20243A`, `#313B55` and `#576A8F`, and a crystal of `#0E2385`,
`#1047AD`, `#36A0F1` and `#90D8FF` — and both halves of that are kept
whole. What is added is depth and a rule: the stone is never the brightest
thing on the body and the crystal always is, so a golem reads as a dark
mass with a lit seam running through it at any size.

The pack's own golems are cartooned — a head a third of the body, arms that
stop at the hip, feet drawn as two blocks. These are not. They are built
like the Marsh's bodies and the chapter 1 robots: real shoulders over real
hips, a limb that bends where a limb bends, and a mass that carries its own
weight. The reference is in the material and the crystal, not the cartoon.
"""

from __future__ import annotations

import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "hero_concepts"))

import rig  # noqa: E402
from rig import Mat  # noqa: E402

CELL = 144
PX_PER_H = 68.0


def use_cell(side: int):
    """Draw on a `side` x `side` cell, the feet on its bottom row."""
    rig.resize(side, side)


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
# belongs to dressed stone and to the backlight, which is how a cut face
# reads against a raw one. Dithered a little, unlike the Marsh's cloth —
# this is rock, and the grain is the only thing that says so up close.
STONE = Mat(
    ["#06070B", "#0A0B0F", "#161A2A", "#20243A", "#313B55"],
    line="#06070B",
    ambient=0.24,
    dither=0.05,
)
# A step under it, for what hangs behind the body: a far arm, a far leg.
STONE_DEEP = Mat(
    ["#04050A", "#06070B", "#0A0B0F", "#161A2A", "#20243A"],
    line="#04050A",
    ambient=0.24,
    dither=0.05,
)
# A limb a couple of pixels across is all edge: the backlight would run the
# length of it and turn it into a lit wire, so the thin parts take the
# stone's ramp with the rim left off.
STONE_THIN = Mat(
    ["#06070B", "#0A0B0F", "#161A2A", "#20243A", "#313B55"],
    line="#06070B",
    ambient=0.24,
    dither=0,
    rim=False,
)
STONE_DEEP_THIN = Mat(
    ["#04050A", "#06070B", "#0A0B0F", "#161A2A", "#20243A"],
    line="#04050A",
    ambient=0.24,
    dither=0,
    rim=False,
)
# Where the stone has been dressed flat and takes a sheen: a brow, a
# pauldron slab, the face of a maul. Two steps above the pack's lit grey so
# a plate still reads against the mass it sits on, and glossed, because a
# cut face is the one part of a golem that was ever worked.
DRESSED = Mat(
    ["#161A2A", "#20243A", "#313B55", "#44527A", "#576A8F"],
    line="#06070B",
    ambient=0.26,
    dither=0.03,
    gloss=0.22,
    spec="#7D90B8",
)
# Flat black, never lit or rimmed: a socket, the gap under a slab, the
# inside of a hollow skull.
VOID = Mat(["#030509"], rim=False, ambient=1.0, dither=0)

# The crystal, the chapter's one saturated colour. The pack's own four, read
# round: an emissive ramp is indexed by how much a pixel faces the viewer,
# so a shard has a near face and a far one without being shaded grey.
CRYSTAL = Mat(["#0E2385", "#1047AD", "#36A0F1", "#90D8FF"], emissive=True)
# The same crystal gone cold — a shard that is only mineral, not lit from
# inside. What a golem wears while it has not seen anyone.
CRYSTAL_DIM = Mat(["#0A1348", "#0E2385", "#1A4A9E", "#3B79C4"], emissive=True)
# Burning: a core under load, a seam about to let go.
CRYSTAL_HOT = Mat(["#1047AD", "#36A0F1", "#90D8FF", "#DCF3FF"], emissive=True)
# An eye, a core's centre: lit flat so it reads as a point rather than
# blowing out.
EYE = Mat(["#90D8FF"], emissive=True)
EYE_DIM = Mat(["#1047AD"], emissive=True)
EYE_HOT = Mat(["#EAF8FF"], emissive=True)
# The one pale thing in the chapter, and the only one brighter than the
# crystal: the flash inside a core at the top of its breath.
FLASH = Mat(["#EAF8FF"], emissive=True)


def lit(level: float) -> Mat:
    """The crystal at `level`, 0 to 1: a seam coming up to burn."""
    if level > 0.66:
        return CRYSTAL_HOT
    return CRYSTAL if level > 0.3 else CRYSTAL_DIM


def spark(level: float) -> Mat:
    """An eye or a core at `level`, 0 to 1."""
    if level > 0.8:
        return EYE_HOT
    return EYE if level > 0.3 else EYE_DIM
