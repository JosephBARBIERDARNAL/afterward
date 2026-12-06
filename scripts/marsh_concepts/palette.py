"""The Lantern Marsh's own bodies, and the palette they are drawn in.

Everything is drawn at the hero's own 68 px to the H, its feet on the bottom
row, facing right (as every enemy sheet is). Importing this sets `rig` up for
the Marsh's cell; an entry point calls `use_cell` before it draws if it wants
another.

The chapter's three pack bodies — the swordsman, the duelist, the warden —
are four colours and no more: a body of `#232931` over flat black, one
accent (`#4ECCA3` jade, `#FF175C` crimson), and `#EEEEEE` where something
has to be the brightest thing on screen. Read against the Marsh's own teal
dark they are holes with one lit edge, and that is the chapter's whole look.

What is added here is depth, the same way the monsters got it: the body's
ramp is five steps around the pack's own `#232931`, so a shoulder, a fold or
a haunch reads at the size it is played without the mass ever turning grey.
The jade stays the only saturated colour on these three, and so stays a
warning: the crimson belongs to the duelist and is left to it.
"""

from __future__ import annotations

import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "hero_concepts"))

import rig  # noqa: E402
from rig import Mat  # noqa: E402

CELL = 128
PX_PER_H = 68.0


def use_cell(side: int):
    """Draw on a `side` x `side` cell, the feet on its bottom row."""
    rig.resize(side, side)


use_cell(CELL)

# The Marsh's backlight: its haze is `#49776A` and its shafts `#C2D98A`, so
# what catches the light on a right-facing edge is a cold green rather than
# the city's blue. Held a little under the hero's: nothing out here is
# polished.
RIM = "#8FD9C4"
RIM_STRENGTH = 0.32
OUTLINE = "#04070A"

# The body. The pack draws it in two greys and nothing else — `#232931`
# where it is turned away and `#393E46` where it is lit — and both of those
# sit at about the luminance of the Marsh's own backdrop. A body is read
# there by its outline and its accent, not by being black: a ramp that runs
# down into near-black is DARKER than the pack's darkest and takes the
# volume with it. So the ramp is four steps, it holds the pack's two
# anchors, and it is not dithered: a 15 px column has no room for noise.
SHADE = Mat(
    ["#1A2029", "#232931", "#2F3640", "#393E46"],
    line="#111720",
    ambient=0.28,
    dither=0,
)
# A step under it, for what hangs behind the body: a far limb, a far leg, the
# inside of a cowl.
SHADE_DEEP = Mat(
    ["#0D1117", "#141921", "#1A2029", "#232931"],
    line="#090D12",
    ambient=0.28,
    dither=0,
)
# Hide stretched tight over a mass — a haunch, a throat, a swollen sac: the
# same colours, read more roundly.
HIDE = Mat(
    ["#080B0F", "#0E1319", "#171D25", "#262D37", "#3E444D"],
    line="#04070A",
    ambient=0.12,
)
# Hardware: a helmet, a pauldron, a collar, a sash, a guard. The chapter's
# two greys cannot do this on their own — a `light_bias` on SHADE moves a
# surface exactly one ramp step, about eight points of luminance, and on a
# shape two or three pixels across at play size that is invisible. So plate
# gets two steps of its own above the pack's light grey. They are
# desaturated blue-greys, so jade stays the only saturated colour on these
# bodies and the white budget is untouched. Both swordsmen draw their hard
# parts from this, so the chapter keeps one material language.
HARDWARE = Mat(
    ["#2F3640", "#393E46", "#4E5664", "#646D7E"],
    line="#111720",
    ambient=0.28,
    dither=0,
)

# A limb a couple of pixels across is all edge: the backlight would run the
# length of it and turn it into a lit wire, so the thin parts take the body's
# ramp with the rim left off and are read by their outline alone.
SHADE_THIN = Mat(
    ["#1A2029", "#232931", "#2F3640", "#393E46"],
    line="#111720",
    ambient=0.28,
    dither=0,
    rim=False,
)
SHADE_DEEP_THIN = Mat(
    ["#0D1117", "#141921", "#1A2029", "#232931"],
    line="#090D12",
    ambient=0.28,
    dither=0,
    rim=False,
)
# Flat black, never lit or rimmed: inside a cowl, under a jaw, the gap
# between two tatters.
VOID = Mat(["#030608"], rim=False, ambient=1.0, dither=0)

# The chapter's jade. An eye is lit flat so it reads as a point rather than
# blowing out, and what only smoulders is held a long way under what burns.
JADE = Mat(["#4ECCA3"], emissive=True)
JADE_DIM = Mat(["#246F59"], emissive=True)
JADE_HOT = Mat(["#A6F2D6"], emissive=True)
# A light with a body to it — a throat lit from the inside, a marsh-light
# cupped in two hands: read round rather than flat, so it has a near side.
GLOW = Mat(["#1C5B49", "#2E8E72", "#4ECCA3", "#8FE8C8", "#D8FAEE"], emissive=True)

# What the chapter's blades and charms are cut from: one flat colour, lit by
# nothing, rimmed by nothing, and drawn with `lines=False, outline=False`.
# The pack's slabs are a single unbroken field of it — no ramp, no fuller, no
# edge highlight, no black ring. Each of those costs rows out of a shape only
# seven rows thick, and at the size the game draws it they turn a slab into a
# hollow capsule. They are not emissive either: a blade that blooms turns
# white and stops being jade.
JADE_FLAT = Mat(["#4ECCA3"], ambient=1.0, dither=0, rim=False)

# The duelist's crimson, the chapter's other accent, cut the same way and for
# the same reasons. It belongs to the duelist alone — nothing else in Lantern Marsh carries it,
# which is how you know at a glance which of the two swordsmen parries.
CRIMSON_FLAT = Mat(["#FF175C"], ambient=1.0, dither=0, rim=False)
CRIMSON = Mat(["#FF175C"], emissive=True)

# Teeth, claws and bone: the pack's `#EEEEEE` and the greys under it. The one
# pale thing on these bodies, so it is what the eye goes to when a mouth
# opens.
BONE = Mat(["#4A505A", "#767C86", "#A9AEB6", "#CFD3D9", "#EEEEEE"], line="#141920")
# The pack's `#EEEEEE`, flat: the swordsman's crest and eyes, the warden's
# charm. Drawn with `lines=False, outline=False` — a 2 px tine that is given
# a black ring is more ring than tine, and the mark goes grey.
CHALK = Mat(["#EEEEEE"], ambient=1.0, dither=0, rim=False)


def lit(level: float) -> Mat:
    """The jade at `level`, 0 to 1: a throat or an eye coming up to burn."""
    if level > 0.66:
        return JADE_HOT
    return JADE if level > 0.28 else JADE_DIM
