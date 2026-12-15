"""Drawing helpers and the palette shared by the Mirror’s glass actors.

Every actor is drawn facing right in its own coordinates: x forward from
its feet, y up from the floor. `Rig` lays those on the game’s cell.
"""

from functools import cache

import numpy as np

from tinyworld import Material

CELL = (144, 104)
FEET = (72, 88)

# Cold and silvery: ink, smoked glass, pale glass, silver and the glint on
# it. Crimson belongs to reflections alone (the stronger forms’ eyes and
# seams), so nothing here is warm.
INK = "#141a26"
DEEP = "#1a2436"
GLASS_DARK = "#22324a"
GLASS = "#36557a"
GLASS_LIGHT = "#6a9ac2"
SHEEN = "#c8ecff"
SILVER_DARK = "#3e4656"
SILVER = "#7a8698"
SILVER_LIGHT = "#b8c2d0"
WHITE = "#f6fbff"
EYE = "#7ff0ff"
EYE_CORE = "#e6fdff"
WATER = "#4f86a4"

# The stronger forms are mirror glass: darker, with the crimson of a
# reflection in their eyes and along their seams.
STRONGER = {
    GLASS_DARK: "#1c1a2a",
    GLASS: "#2e2c44",
    GLASS_LIGHT: "#5c5a7c",
    SHEEN: "#d8d4ee",
    EYE: "#ff3355",
    EYE_CORE: "#ffd6dc",
    WATER: "#5a4a66",
    DEEP: "#241a2e",
}
# A seam of crimson drawn only on the stronger forms: on the ordinary ones
# it is the glass’s own pale line.
SEAM = "#8fd0f0"
STRONGER[SEAM] = "#d0203e"


@cache
def flat(color):
    return Material([color], rim=False)


@cache
def shaded(*ramp, gloss=0.0, spec=None):
    return Material(list(ramp), rim=False, gloss=gloss, spec=spec, dither=0.02)


@cache
def glow(color):
    return Material([color], emissive=True, rim=False)


GLASS_BODY = shaded(GLASS_DARK, GLASS, GLASS_LIGHT, SHEEN, gloss=0.25, spec=WHITE)
SILVER_BODY = shaded(SILVER_DARK, SILVER, SILVER_LIGHT, gloss=0.2, spec=WHITE)
MERCURY = shaded(DEEP, SILVER_DARK, SILVER, SILVER_LIGHT, gloss=0.4, spec=WHITE)


class Rig:
    """Lays an actor’s own coordinates (x forward, y up from its feet) on
    the cell, shifted by `at`."""

    def __init__(self, canvas, at=(0.0, 0.0), clip=None, feet=FEET):
        self.canvas = canvas
        self.at = at
        self.clip = clip
        self.feet = feet

    def moved(self, dx=0.0, dy=0.0):
        return Rig(
            self.canvas, (self.at[0] + dx, self.at[1] + dy), self.clip, self.feet
        )

    def above_the_floor(self):
        """The same rig, drawing nothing under the floor line: what sinks
        into it is gone from sight."""
        rows = np.arange(self.canvas.height)[:, None] <= self.feet[1]
        clip = np.broadcast_to(rows, (self.canvas.height, self.canvas.width)).copy()
        return Rig(self.canvas, self.at, clip, self.feet)

    def point(self, point):
        x, y = point
        return (self.feet[0] + self.at[0] + x, self.feet[1] - self.at[1] - y)

    def points(self, points):
        return [self.point(point) for point in points]

    def poly(self, points, material, *, outline=True, bulge=0.0):
        self.canvas.polygon(
            self.points(points),
            material,
            outline=outline,
            lines=False,
            bulge=bulge,
            clip=self.clip,
        )

    def ribbon(self, points, widths, material, *, outline=True):
        self.canvas.ribbon(
            self.points(points),
            widths,
            material,
            outline=outline,
            lines=False,
            clip=self.clip,
        )

    def ellipse(self, center, radius, material, *, outline=True, rotation=0.0):
        """`rotation` turns it counter-clockwise, in radians, as y points up."""
        self.canvas.ellipse(
            self.point(center),
            radius,
            material,
            outline=outline,
            lines=False,
            rotation=-rotation,
            clip=self.clip,
        )

    def pixels(self, points, color, *, emissive=False):
        self.canvas.pixels(
            self.points(points),
            glow(color) if emissive else flat(color),
            outline=False,
            lines=False,
            clip=self.clip,
        )
