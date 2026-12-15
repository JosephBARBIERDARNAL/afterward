"""Chapter 8's ground: a shrine valley's earth, dead and waking.

Every sheet is a `Pair`: the ash and the living ground drawn by the same
strokes, so as the game turns one into the other pixel by pixel the same clod,
root and buried stone stays where it was and only wakes. At 32 px to the H,
like every other chapter's surfaces.

The ash is not one grey: the earth is a warm grey where it burnt and a cool,
bluer one where the dust settled, crossed by the dry cracks of a valley without
rain, with dead roots, the dressed stones of the shrine it buried and embers
long gone cold. Alive, the warm grey is a deep loam and the cool one a mossy
earth, the cracks are seams of moss, the roots run red-brown and put out
shoots, moss caps the stones, and the embers are small white mushrooms.

Everything stays between the near-black bodies and the pale sky: the earth is
dark enough to stand them out against the backdrop, and light enough at its
edges for them to read against it.
"""

from __future__ import annotations

import math
import random
from pathlib import Path

import numpy as np

from .paint import Pair, cracks, dither, noise

WALL_SIZE = (1024, 768)
TOP_SIZE = (768, 24)
UNDER_SIZE = (768, 16)
SIDE_SIZE = (16, 768)
CORNER = 20

INK = ("#1C1A1F", "#1D1513")
# The earth's four tones, warm then cool, as (ash, alive).
WARM = [
    ("#3A3537", "#33221F"),
    ("#433D3D", "#3D2924"),
    ("#4D4644", "#48302A"),
    ("#58504D", "#553A30"),
]
COOL = [
    ("#37373D", "#2E2820"),
    ("#403F46", "#372F24"),
    ("#4A4950", "#41382A"),
    ("#55545B", "#4C4231"),
]
CRACK = ("#211F25", "#2B3D22")
CRACK_LIP = ("#68625F", "#4F6E37")
ROOT = ("#6A625E", "#6E3F2E")
ROOT_LIT = ("#8A817A", "#94583C")
ROOT_DARK = ("#2B272C", "#2A1A18")
SHOOT = ("#5F9440", "#9BC85C")
STONE = ("#5E5F66", "#6B6F66")
STONE_MID = ("#76777E", "#868A7E")
STONE_LIT = ("#9496A0", "#A6AA98")
STONE_DARK = ("#3F4047", "#454A42")
MOSS = ("#4A6B30", "#6B9440", "#97BD5A")
EMBER = ("#2A2427", "#7A5246", "#A49D98")
MUSHROOM = ("#3A2824", "#CDBE9F", "#EFE6D2")
PEBBLE = (("#6B6460", "#73574A"), ("#837B76", "#8E7060"))
# The surface: a dry crust and stubble, or thick turf.
CRUST = ("#B0A79F", "#A9CE68")
CRUST_MID = ("#8E857E", "#6E9F45")
CRUST_LOW = ("#6E6661", "#527F38")
CRUST_DEEP = ("#575050", "#3C6230")
TOPSOIL = ("#4B4444", "#3B2A24")
TOPSOIL_DARK = ("#3B3537", "#2C1F1C")
UNDER = ("#2C292E", "#261B19")


def put(sheet, x, y, colour):
    sheet.dot(x, y, *colour)


def earth(width, height, seed):
    """The earth's tones, laid in strata that wander and lean, warm where it
    burnt and cool where the dust settled, speckled with grit, with the fine
    dark lines of old sediment between the beds."""
    rng = np.random.default_rng(seed)
    ys, xs = np.mgrid[0:height, 0:width]
    wobble = noise(width, height, 8, seed + 1, octaves=3)
    strata = noise(width, height, 6, seed + 2, octaves=4)
    bed = ys + wobble * 70 + xs * 0.05
    band = (np.sin(bed * 2 * math.pi / 72) + 1) / 2
    value = np.clip(0.5 * strata + 0.5 * band, 0, 0.999)
    shade = value * 4
    level = np.floor(shade).astype(int)
    level = np.minimum(3, level + dither(shade - level, xs, ys))
    # Grit: single pixels a tone up or down.
    grit = rng.random((height, width))
    level = np.clip(level + (grit < 0.05) - (grit > 0.95), 0, 3)
    cool_value = noise(width, height, 14, seed + 3, octaves=3)
    cool = (
        cool_value
        + (dither(np.clip((cool_value - 0.47) * 8, 0, 1), xs, ys) - 0.5) * 0.02
    ) > 0.53
    sheet = Pair(width, height)
    for index in range(4):
        sheet.fill((level == index) & ~cool, *WARM[index])
        sheet.fill((level == index) & cool, *COOL[index])
    # Sediment lines between the beds, broken where the earth slumped.
    phase = np.mod(bed, 36)
    breaks = noise(width, height, 24, seed + 4, octaves=2) > 0.42
    sheet.fill((phase < 1) & breaks & ~cool, *WARM[0])
    sheet.fill((phase < 1) & breaks & cool, *COOL[0])
    sheet.fill((np.abs(phase - 1.5) < 0.5) & breaks & ~cool, *WARM[3])
    sheet.fill((np.abs(phase - 1.5) < 0.5) & breaks & cool, *COOL[3])
    return sheet, level, cool


def clod(sheet, x, y, w, h, rng):
    """A clod or pebble: rounded, lit on top, dark beneath."""
    tone = PEBBLE[rng.randrange(2)]
    for row in range(h):
        inset = 1 if row in (0, h - 1) and w > 2 else 0
        for column in range(inset, w - inset):
            put(sheet, x + column, y + row, tone)
    for column in range(1, w - 1):
        put(sheet, x + column, y, PEBBLE[1])
        put(sheet, x + column, y + h, ROOT_DARK)


def root(sheet, rng, x, y, length, width, taken=None):
    """A root wandering down from (x, y), thinning as it goes and forking now
    and then; alive, it puts out shoots."""
    heading = math.pi / 2 + rng.uniform(-0.6, 0.6)
    fx, fy = float(x), float(y)
    for step in range(length):
        thick = max(1, round(width * (1 - step / length) + 0.3))
        heading += rng.uniform(-0.28, 0.28)
        heading = min(max(heading, 0.35), math.pi - 0.35)
        fx += math.cos(heading)
        fy += math.sin(heading) * 0.9
        px, py = round(fx), round(fy)
        for dx in range(-1, thick + 1):
            put(sheet, px + dx, py + 1, ROOT_DARK)
        for dx in range(thick):
            put(sheet, px + dx, py, ROOT_LIT if dx == 0 else ROOT)
        put(sheet, px - 1, py, ROOT_DARK)
        put(sheet, px + thick, py, ROOT_DARK)
        if taken is not None:
            taken.append((px, py))
        if step > 6 and rng.random() < 0.04 and length - step > 12:
            root(sheet, rng, px, py, (length - step) // 2, max(1, thick - 1), taken)
        if step % 9 == 5 and rng.random() < 0.6:
            shoot(sheet, rng, px + (thick if rng.random() < 0.5 else -1), py)


def shoot(sheet, rng, x, y):
    """A new shoot: two leaves on a stalk, on the living sheet alone."""
    way = 1 if rng.random() < 0.5 else -1
    sheet.alive_dot(x, y - 1, SHOOT[0])
    sheet.alive_dot(x + way, y - 2, SHOOT[0])
    sheet.alive_dot(x + way, y - 3, SHOOT[1])
    sheet.alive_dot(x + 2 * way, y - 3, SHOOT[1])
    sheet.alive_dot(x - way, y - 2, SHOOT[1])


def stone_block(sheet, rng, x, y, w, h, glyph=True):
    """A dressed stone of the shrine, half sunk: bevelled, chipped, a line of
    carving across it. Alive, moss caps it."""
    for row in range(h):
        for column in range(w):
            put(sheet, x + column, y + row, STONE)
    for column in range(w):
        put(sheet, x + column, y, STONE_LIT)
        put(sheet, x + column, y + 1, STONE_MID)
        put(sheet, x + column, y + h - 1, STONE_DARK)
        put(sheet, x + column, y - 1, INK)
        put(sheet, x + column, y + h, INK)
    for row in range(h):
        put(sheet, x, y + row, STONE_MID)
        put(sheet, x + w - 1, y + row, STONE_DARK)
        put(sheet, x - 1, y + row, INK)
        put(sheet, x + w, y + row, INK)
    for _ in range(w * h // 40):
        put(sheet, x + rng.randrange(2, w - 2), y + rng.randrange(2, h - 2), STONE_DARK)
    if glyph and w > 14 and h > 10:
        # A carved inscription: a few strokes, cut dark with a lit lower lip.
        gx = x + 4
        while gx < x + w - 6:
            top = y + 3 + rng.randrange(2)
            for stroke in range(rng.randrange(2, 4)):
                kind = rng.randrange(3)
                if kind == 0:
                    for column in range(rng.randrange(3, 5)):
                        put(sheet, gx + column, top + stroke * 2, STONE_DARK)
                        put(sheet, gx + column, top + stroke * 2 + 1, STONE_LIT)
                elif kind == 1:
                    for row in range(rng.randrange(3, 6)):
                        put(sheet, gx + 1, top + row, STONE_DARK)
                        put(sheet, gx + 2, top + row, STONE_LIT)
                else:
                    for step in range(3):
                        put(sheet, gx + step, top + step + stroke, STONE_DARK)
            gx += 6
    # A chip off one corner, earth showing.
    if rng.random() < 0.6:
        cx = x if rng.random() < 0.5 else x + w - 3
        for row in range(3):
            for column in range(3 - row):
                put(sheet, cx + (column if cx == x else 2 - column), y + row, INK)
    # Moss along the top, thick in places, a little trailing down the side.
    for column in range(w):
        thick = rng.choice((0, 1, 1, 2, 2, 3)) if (column // 4) % 3 else 0
        for row in range(thick):
            sheet.alive_dot(x + column, y - 1 + row, MOSS[2 if row == 0 else 1])
        if thick:
            sheet.alive_dot(x + column, y - 2, MOSS[0])


def lantern_cap(sheet, rng, x, y):
    """The roof of a stone lantern, fallen and buried on its side."""
    w = 28
    for row in range(9):
        inset = abs(row - 4) * 2 if row < 4 else (row - 4)
        for column in range(inset, w - inset):
            tone = STONE_LIT if row == 0 else STONE_MID if row < 3 else STONE
            put(sheet, x + column, y + row, tone)
        put(sheet, x + inset - 1, y + row, INK)
        put(sheet, x + w - inset, y + row, INK)
    for column in range(4, w - 4):
        put(sheet, x + column, y + 9, STONE_DARK)
        put(sheet, x + column, y + 10, INK)
    put(sheet, x + w // 2, y - 1, STONE_LIT)
    put(sheet, x + w // 2, y - 2, STONE_MID)
    for column in range(2, w - 2):
        if rng.random() < 0.7:
            sheet.alive_dot(
                x + column, y - 1 + (column % 5 == 0), MOSS[1 + (column % 3 == 0)]
            )


def round_stone(sheet, rng, x, y, r):
    """A river stone from the shrine's path, round and smooth."""
    for row in range(-r, r + 1):
        for column in range(-r - 2, r + 3):
            d = (column / (r + 2)) ** 2 + (row / r) ** 2
            if d <= 1:
                lit = row < -r // 2 and column < r // 2
                tone = (
                    STONE_LIT
                    if lit and d < 0.6
                    else STONE_DARK
                    if row > r // 2
                    else STONE_MID
                )
                put(sheet, x + column, y + row, tone)
            elif d <= 1.35:
                put(sheet, x + column, y + row, INK)
    for column in range(-r, r):
        if rng.random() < 0.6:
            sheet.alive_dot(x + column, y - r, MOSS[1])


def ember(sheet, x, y):
    """A cold ember, charcoal under its ash; alive, a white mushroom."""
    for dx, dy in ((0, 0), (1, 0), (2, 0), (0, 1), (1, 1), (2, 1), (1, -1)):
        put(sheet, x + dx, y + dy, (EMBER[0], MUSHROOM[0]))
    put(sheet, x + 1, y, (EMBER[1], MUSHROOM[1]))
    put(sheet, x + 1, y - 1, (EMBER[2], MUSHROOM[2]))
    put(sheet, x, y, (EMBER[0], MUSHROOM[2]))
    put(sheet, x + 2, y, (EMBER[0], MUSHROOM[2]))


def mud_cracks(sheet, width, height, seed, strength):
    """The dry cracks, in patches; alive, seams of moss."""
    gap = cracks(width, height, 34, seed, warp=26)
    patches = noise(width, height, 5, seed + 7, octaves=2) > 1 - strength
    line = (gap < 0.9) & patches
    lip = np.roll(line, -1, axis=0) & ~line
    sheet.fill(lip, *CRACK_LIP)
    sheet.fill(line, *CRACK)
    return line


def wall():
    """The mass of the ground, 32 H by 24 H."""
    rng = random.Random(808)
    width, height = WALL_SIZE
    sheet, _, _ = earth(width, height, 808)
    mud_cracks(sheet, width, height, 809, 0.62)
    taken = []

    def free(x, y, w, h):
        return not any(
            a - w - 10 < x < a + c + 10 and b - h - 10 < y < b + d + 10
            for a, b, c, d in taken
        )

    for _ in range(1500):
        x, y = rng.randrange(width), rng.randrange(height)
        w = rng.randrange(2, 6)
        clod(sheet, x, y, w, rng.randrange(2, 4), rng)
    # The shrine it buried: dressed stones, a lantern's roof, path stones.
    cells = [(cx * 64, cy * 64) for cy in range(12) for cx in range(16)]
    rng.shuffle(cells)
    kinds = ["block"] * 22 + ["cap"] * 6 + ["round"] * 30 + ["ember"] * 40
    rng.shuffle(kinds)
    for left, top in cells:
        if not kinds:
            break
        kind = kinds.pop()
        x, y = left + rng.randrange(4, 40), top + rng.randrange(6, 44)
        if kind == "block":
            w, h = rng.randrange(22, 44), rng.randrange(12, 22)
            if free(x, y, w, h):
                stone_block(sheet, rng, x, y, w, h)
                taken.append((x, y, w, h))
        elif kind == "cap":
            if free(x, y, 28, 11):
                lantern_cap(sheet, rng, x, y)
                taken.append((x, y, 28, 11))
        elif kind == "round":
            r = rng.randrange(4, 7)
            if free(x - r, y - r, 2 * r + 4, 2 * r):
                round_stone(sheet, rng, x, y, r)
                taken.append((x - r - 2, y - r, 2 * r + 4, 2 * r))
        else:
            for _ in range(rng.randrange(2, 5)):
                ember(sheet, x + rng.randrange(-12, 12), y + rng.randrange(-6, 6))
    for _ in range(48):
        x, y = rng.randrange(width), rng.randrange(height)
        root(sheet, rng, x, y, rng.randrange(40, 110), rng.choice((1, 2, 2, 3)))
    return sheet


def surface_band(sheet, rng, length, depth_at):
    """The crust or turf along the top of a floor, down to `depth_at(x)`:
    a lit lip, blades in clumps of their own height, their roots in the
    topsoil below."""
    clumps = noise(length, 1, 40, 815, octaves=2)[0]
    for x in range(length):
        depth = depth_at(x)
        blade = 2 + round(clumps[x] * 4) + (rng.random() < 0.3)
        lit = rng.random()
        put(sheet, x, 0, CRUST if lit < 0.8 else CRUST_MID)
        for y in range(1, blade):
            tone = CRUST_MID if (x + y) % 3 or lit < 0.3 else CRUST
            put(sheet, x, y, tone)
        put(sheet, x, blade, CRUST_LOW)
        for y in range(blade + 1, depth - 3):
            stripe = (x * 7 + y * 3) % 11
            put(
                sheet,
                x,
                y,
                CRUST_DEEP if stripe < 7 else CRUST_LOW if stripe < 9 else TOPSOIL,
            )
        for y in range(max(blade + 1, depth - 3), depth):
            put(sheet, x, y, TOPSOIL if rng.random() < 0.7 else TOPSOIL_DARK)
        put(sheet, x, depth, INK)


def top():
    """A floor's surface, 24 H long: crust or turf over topsoil, its lower
    edge ragged with roots, set here and there with the flat stones of an old
    path."""
    rng = random.Random(812)
    length, height = TOP_SIZE
    sheet = Pair(length, height, wrap=True)
    swell = noise(length, 1, 12, 813, octaves=3)[0]
    depths = [10 + round(swell[x] * 6) + (rng.random() < 0.25) for x in range(length)]
    surface_band(sheet, rng, length, lambda x: depths[x])
    # Root tips hanging below the band.
    x = rng.randrange(6)
    while x < length:
        reach = rng.randrange(3, height - depths[x % length])
        for step in range(reach):
            px = x + (step // 4) * rng.choice((0, 0, 1))
            put(
                sheet,
                px,
                depths[x % length] + step,
                ROOT if step < reach - 1 else ROOT_LIT,
            )
            put(sheet, px + 1, depths[x % length] + step, ROOT_DARK)
        if reach > 4 and rng.random() < 0.5:
            shoot(sheet, rng, x, depths[x % length] + reach - 1)
        x += rng.randrange(5, 19)
    sheet.clear(~opaque_rows(sheet, depths, height))
    return sheet


def opaque_rows(sheet, depths, height):
    """Everything drawn so far, plus the band down to its ragged edge."""
    drawn = sheet.ash[..., 3] > 0
    ys = np.arange(height)[:, None]
    band = ys <= np.asarray(depths)[None, :]
    return drawn | band


def under():
    """A floor's underside, 24 H long: the earth's dark lip, roots cut off by
    the edge, alive with moss."""
    rng = random.Random(821)
    length, height = UNDER_SIZE
    sheet = Pair(length, height, wrap=True)
    swell = noise(length, 1, 10, 822, octaves=3)[0]
    for x in range(length):
        top_edge = 6 + round(swell[x] * 6)
        for y in range(top_edge, height):
            put(sheet, x, y, UNDER if y < height - 3 else TOPSOIL_DARK)
        put(sheet, x, top_edge, TOPSOIL_DARK)
        put(sheet, x, height - 2, (WARM[2][0], WARM[1][1]))
        put(sheet, x, height - 1, INK)
    x = rng.randrange(8)
    while x < length:
        # A root cut where the ground ends, running along it a little.
        y = rng.randrange(7, 12)
        lean = rng.choice((-1, 1))
        for step in range(height - 1 - y):
            px = x + lean * (step // 2)
            put(sheet, px, y + step, ROOT)
            put(sheet, px + 1, y + step, ROOT_DARK)
        x += rng.randrange(18, 70)
    for _ in range(length // 5):
        x = rng.randrange(length)
        for y in range(height - 4, height - 1):
            if rng.random() < 0.7:
                sheet.alive_dot(x, y, MOSS[0 if y > height - 3 else 1])
    return sheet


def side():
    """A wall's left face, 24 H tall: the earth broken off in a lit edge,
    clods standing out of it, roots across. The right face is its mirror,
    in shadow."""
    rng = random.Random(831)
    width, length = SIDE_SIZE
    sheet = Pair(width, length, wrap=True)
    swell = noise(1, length, 1, 832, octaves=3)[:, 0]
    for y in range(length):
        reach = 7 + round(swell[y] * 7)
        for x in range(1, reach):
            put(sheet, x, y, WARM[3] if x < 3 else WARM[2] if x < 5 else WARM[1])
        put(sheet, 0, y, INK)
        put(sheet, 1, y, CRUST_LOW if y % 11 else CRUST_DEEP)
    y = rng.randrange(6)
    while y < length:
        w = rng.randrange(3, 7)
        for row in range(rng.randrange(2, 4)):
            for column in range(w):
                put(sheet, 2 + column, y + row, PEBBLE[row == 0])
        put(sheet, 2 + w, y + 1, ROOT_DARK)
        y += rng.randrange(24, 70)
    y = rng.randrange(20)
    while y < length:
        for column in range(1, rng.randrange(4, 9)):
            put(sheet, column, y + column // 4, ROOT_LIT if column < 3 else ROOT)
            put(sheet, column, y + 1 + column // 4, ROOT_DARK)
        if rng.random() < 0.6:
            shoot(sheet, rng, 2, y)
        y += rng.randrange(50, 130)
    for _ in range(length // 3):
        y = rng.randrange(length)
        for row in range(rng.randrange(1, 4)):
            sheet.alive_dot(1, y + row, MOSS[1])
            sheet.alive_dot(2, y + row, MOSS[0])
    return sheet


def shaded(sheet):
    """The mirror of a face, turned away from the light: its lit pixels
    brought down to the earth's own tones."""
    other = sheet.mirrored()
    for layer, index in ((other.ash, 0), (other.alive, 1)):
        for light, dark in ((CRUST_LOW, WARM[1]), (CRUST_DEEP, WARM[0]), (WARM[3], WARM[1]),
                            (ROOT_LIT, ROOT), (PEBBLE[1], PEBBLE[0])):  # fmt: skip
            match = np.all(layer[..., :3] == np.array(hex_rgb(light[index])), axis=-1)
            layer[match, :3] = hex_rgb(dark[index])
    return other


def hex_rgb(colour):
    return tuple(int(colour[i : i + 2], 16) for i in (1, 3, 5))


def boulder(seed, size=CORNER):
    """A rough boulder of the shrine's old footing set where two edges meet,
    its top flush with the floor: granite, lit from the upper left, cracked;
    alive, moss on its head. Its own outline, so the ground shows round it."""
    rng = random.Random(seed)
    sheet = Pair(size, size, wrap=False)
    radii = [size * (0.42 + 0.08 * rng.random()) for _ in range(12)]
    middle = (size - 1) / 2
    for y in range(size):
        for x in range(size):
            dx, dy = x - middle, y - middle
            angle = math.atan2(dy, dx) % (2 * math.pi)
            index = angle / (2 * math.pi) * 12
            low = radii[int(index) % 12]
            high = radii[(int(index) + 1) % 12]
            reach = low + (high - low) * (index % 1)
            if y < 3:
                reach = size  # flush with the floor along its top
            d = math.hypot(dx, dy)
            if d > reach + 1.0 or (y < 3 and abs(dx) > middle + 0.5):
                continue
            if d > reach:
                put(sheet, x, y, INK)
                continue
            light = -(dx + dy) / size
            tone = (
                STONE_LIT
                if light > 0.25
                else STONE_MID
                if light > -0.05
                else STONE
                if light > -0.35
                else STONE_DARK
            )
            put(sheet, x, y, tone)
    for step in range(rng.randrange(4, 8)):
        put(sheet, round(middle) + step // 2 + rng.randrange(2), 5 + step, INK)
    for x in range(size):
        for y in range(rng.choice((0, 1, 2, 2, 3))):
            if sheet.ash[y, x, 3]:
                sheet.alive_dot(x, y, MOSS[2 if y == 0 else 1])
    return sheet


def corner():
    """The boulder under a floor's top corner."""
    return boulder(841)


def corner_low():
    """The same under a floor's lower corner, turned over."""
    sheet = boulder(842)
    flipped = Pair(CORNER, CORNER, wrap=False)
    flipped.ash = sheet.ash[::-1].copy()
    flipped.alive = sheet.alive[::-1].copy()
    return flipped


def export(output):
    folder = Path(output) / "surfaces/bloom"
    left = side()
    for name, sheet in (
        ("wall", wall()),
        ("top", top()),
        ("under", under()),
        ("side_left", left),
        ("side_right", shaded(left)),
        ("corner", corner()),
        ("corner_low", corner_low()),
    ):
        sheet.save(folder / f"{name}.png")
