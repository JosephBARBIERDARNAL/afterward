"""The monsters of chapters 2 and up, and the palette they are drawn in.

Everything is drawn at the hero's own 68 px to the H, its feet on the bottom
row, facing right (as every enemy sheet is). The authoring grid uses
the monsters' cell; an entry point calls `use_cell` before it draws if it
wants another.

The horror pack these replace is two flat colours: a body of `#181425` and
the `#FF0044` of an eye and of what an attack throws. That reads as a hole
cut in the room, which is the whole of their design and is kept here. What
is added is depth: the body's ramp is five steps of near-black, so a
shoulder, a fold or a tendril reads at the size it is played without the
mass ever turning grey, and the chapter's cold backlight catches its
right-facing edges exactly as it catches the hero's. The red stays the only
saturated colour on them, and so stays a warning.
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

# The city's cold backlight on every right-facing edge, as the hero and the
# Foreman catch it. Theirs is a touch dimmer: nothing of them is polished.
RIM = "#8fb6ff"
RIM_STRENGTH = 0.30
OUTLINE = "#04030a"

# The body. Five steps of near-black, the top one barely a violet grey: the
# silhouette has to survive being read against the chapter's own #161731
# tiles, so the ramp is narrow on purpose. Its fourth step is the pack's own
# `#181425`, which is what a face turned flat at the viewer lands on, so the
# body is the colour it always was and the four steps around it are the only
# new thing.
SHADE = Material(
    ["#05040c", "#0a0816", "#110f20", "#181425", "#241f3a"],
    line="#040308",
    ambient=0.10,
)
# A step under it, for what hangs behind the body: a far limb, a far leg, the
# inside of a cloak.
SHADE_DEEP = Material(
    ["#030208", "#06050e", "#0b0917", "#110f20"], line="#030207", ambient=0.08
)
# Hide stretched tight over a mass: the same colours, read more roundly.
HIDE = Material(
    ["#06050e", "#0b0918", "#121022", "#1a1630", "#262040"],
    line="#040308",
    ambient=0.10,
)
# A limb only a couple of pixels across is all edge: the backlight would run
# the length of it and turn it into a lit wire, so the thin parts take the
# body's ramp with the rim left off and are read by their outline alone.
SHADE_THIN = Material(
    ["#05040c", "#0a0816", "#110f20", "#181425", "#241f3a"],
    line="#040308",
    ambient=0.10,
    rim=False,
)
SHADE_DEEP_THIN = Material(
    ["#030208", "#06050e", "#0b0917", "#110f20"],
    line="#030207",
    ambient=0.08,
    rim=False,
)
# Flat black, never lit or rimmed: inside a hood, under a fringe, the gap
# between two tatters.
VOID = Material(["#030207"], rim=False, ambient=1.0, dither=0)

# The pack's red. An eye is lit flat so it reads as a point rather than
# blowing out to white, and the cluster of a brute's eyes is dimmer than the
# one eye of a thing that has only one.
EYE = Material(["#ff2a5a"], emissive=True)
EYE_DIM = Material(["#b4123c"], emissive=True)
EYE_HOT = Material(["#ff5c7e"], emissive=True)
# What an attack throws, and what is seen inside a body opened up: the gums
# behind the cat's teeth, the mage's shards, the ghost's crescent.
BLOOD = Material(["#56041a", "#8c0a2c", "#c41040", "#f02a5c"], line="#26020e")

# Teeth, claws and bone: the one thing on them that is pale, so it is what
# the eye goes to when a mouth opens.
BONE = Material(["#443f52", "#6b6680", "#9792ab", "#c6c1d4", "#e8e5f0"], line="#1b1832")
