"""The lamps a room places as props: a caged lamp hanging on its cord and a
slim tube let into the underside of a platform.

Both are drawn 32 px to the H as every prop, a whole number of half H tall so
they hang flush from what is above them, in the blue steel the colorways shift.
The glass is bright and saturated enough to give its own light
(`lighting.emissive` of `config/gameplay.yaml`, which also has the light each
gives under `lighting.props`).
"""

from pathlib import Path

from PIL import Image

from ..crossings.gangway import LINE, STEEL, blank, hx, rect

# The glass, from its edge to its heart.
GLASS = hx("#ffba34", "#ffec96")


def cage():
    """A lamp in a wire cage, on two H of cord and cap."""
    px = blank(32, 64)
    rect(px, 15, 0, 16, 34, LINE)
    rect(px, 16, 0, 17, 34, STEEL[3])
    # The socket, and the hood widening under it.
    rect(px, 12, 34, 20, 38, LINE)
    rect(px, 13, 35, 19, 37, STEEL[4])
    for row in range(5):
        half = 4 + row
        rect(px, 16 - half, 38 + row, 16 + half, 39 + row, LINE)
        rect(px, 17 - half, 38 + row, 15 + half, 39 + row, STEEL[3])
    rect(px, 12, 38, 16, 39, STEEL[5])
    rect(px, 7, 43, 25, 44, LINE)
    # The glass behind its wires.
    rect(px, 10, 44, 22, 55, GLASS[0])
    rect(px, 12, 45, 20, 53, GLASS[1])
    for x in (9, 15, 22):
        rect(px, x, 44, x + 1, 55, LINE)
    rect(px, 9, 49, 23, 50, LINE)
    # The plate closing the cage.
    rect(px, 9, 55, 23, 58, LINE)
    rect(px, 10, 55, 22, 56, STEEL[4])
    return px


def tube():
    """A tube in a slim housing, against the top of its frame."""
    px = blank(48, 16)
    rect(px, 0, 0, 48, 5, LINE)
    rect(px, 1, 0, 47, 2, STEEL[3])
    rect(px, 1, 0, 47, 1, STEEL[5])
    rect(px, 3, 3, 45, 5, GLASS[0])
    rect(px, 8, 3, 40, 4, GLASS[1])
    return px


def export(output):
    output = Path(output) / "lamps"
    output.mkdir(parents=True, exist_ok=True)
    for name, draw in (("cage_lamp", cage), ("tube_light", tube)):
        Image.fromarray(draw()).save(output / f"{name}.png")
