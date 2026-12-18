"""Chapter 4's skyline: the city dug open for its crystal, and the crane.

Reads rows of the city pack no other chapter plays (`night-stars/` and
`neon-pink/`) and reworks them into `background/quarry/`. The towers are the
pack's, lifted out one by one and stood back on what is left of the ground: the
quarry has been cut down in benches between them, so they stand along its rim.
The landmark is the hoist that does the work, a hammerhead crane nine H tall on
a stump of rock nobody dug out. It is still working, on a layer of frames of
its own over the still one: the trolley runs out along the jib, the hook lets
a block down onto a shelf in the pit, holds, hauls it back up and runs in,
and between loads the jib slews toward the view and back, foreshortening as
it turns. The machinery starts and stops dead; the block, hung as a pendulum,
swings on after every stop and settles a beat later, and raises a thin puff
of dust where it touches down.

Every row is darkest at its rim and goes down into pale stone dust, so the part
of the view a fight stands in is the light one: the golems are near black. The
rock is slate and plain grey by turns and the sky overcast. Crystal shows in the
benches as a few thin seams, washed out by the air between, because the bright
blue and the bright orange belong to the golems.
"""

from __future__ import annotations

import math
import random
from pathlib import Path

import numpy as np
from PIL import Image, ImageDraw

from art.dunes.backdrop import rooflines
from art.pixels import save_preview
from art.ruins.backdrop import BAYER, rgb

ROOT = Path(__file__).resolve().parents[2]
CITY = ROOT / "src/assets/background/city"
SIZE = (1152, 324)

SKY = ["#596B8B", "#70819C", "#8B99AD", "#A6B0BD", "#BFC5CA", "#D2D3D0", "#DFDBD1"]
DUST = "#CFCFC8"
SEAM = "#6482AB"
# Towers of the pack, as its rows hold them: pack, row, first and last column.
TOWERS = {
    "slab": ("night-stars", 3, 22, 59),
    "wide": ("night-stars", 3, 106, 164),
    "pair": ("night-stars", 3, 189, 241),
    "spire": ("night-stars", 3, 242, 286),
    "dome": ("night-stars", 3, 294, 344),
    "twin": ("night-stars", 3, 398, 435),
    "broad": ("night-stars", 3, 444, 498),
    "low": ("night-stars", 3, 505, 558),
    "office": ("night-stars", 4, 12, 78),
    "ribbed": ("night-stars", 4, 205, 275),
    "bank": ("night-stars", 4, 348, 415),
    "wedge": ("night-stars", 4, 419, 486),
    "flat": ("neon-pink", 3, 15, 68),
    "stepped": ("neon-pink", 3, 273, 340),
    "hall": ("neon-pink", 3, 439, 513),
    "tall": ("neon-pink", 4, 174, 250),
    "great": ("neon-pink", 4, 325, 410),
}


def dither():
    return np.tile(BAYER, (SIZE[1] // 4, SIZE[0] // 4))


def rows():
    return np.broadcast_to(np.arange(SIZE[1])[:, None], (SIZE[1], SIZE[0]))


def blank():
    return np.zeros((SIZE[1], SIZE[0], 4), np.uint8)


def put(rgba, y, x, colour):
    if 0 <= y < SIZE[1]:
        rgba[y, x % SIZE[0]] = (*np.clip(colour, 0, 255).round().astype(int), 255)


def sky():
    """Overcast, in flat bands that pale toward the dust over the pit, with
    long shelves of cloud lying across them."""
    tones = np.array([rgb(colour) for colour in SKY])
    # A tone between each two: where bands a whole step apart meet in a dither,
    # the game takes the paler dots for lit windows (`city_lights.wesl`).
    between = (tones[:-1] + tones[1:]) / 2
    tones = np.insert(tones, range(1, len(tones)), between, axis=0)
    last = len(tones) - 1
    along = np.clip(rows() / 190, 0, 1) * last
    rng = random.Random(461)
    around = np.arange(SIZE[0]) / SIZE[0] * math.tau
    # The bands are not level: the cloud's underside rolls a little.
    roll = np.zeros(SIZE[0])
    for turns in (1, 2, 3, 5):
        roll += np.sin(around * turns + rng.uniform(0, math.tau)) / turns
    band = np.floor(along + roll[None, :] * 0.56 + 0.5 + (dither() - 0.5) * 0.4)
    colours = tones[np.clip(band, 0, last).astype(int)]
    for _ in range(26):
        y, x = rng.randrange(14, 150), rng.randrange(SIZE[0])
        run, thick = rng.randrange(70, 260), rng.randrange(3, 9)
        lit = rng.random() < 0.55
        for column in range(run):
            edge = min(column, run - column) / 26
            lump = 1 + 0.5 * math.sin(column / 13) + 0.3 * math.sin(column / 5)
            for row in range(round(min(1, edge) * thick * lump * 0.7)):
                spot = colours[y - row if lit else y + row, (x + column) % SIZE[0]]
                goal = tones[min(last, y * last // 190 + 4)] if lit else tones[0]
                spot += (goal - spot) * (0.34 if lit else 0.16)
    rgba = blank()
    rgba[..., :3] = colours.round()
    rgba[..., 3] = 255
    return rgba


def tower(rgba, rng, name, x, base, dark, light, keep=1.0, broken=0):
    """Stand one of the pack's towers at `x` with its foot at `base`: its left
    face lit, its windows dark, its top `broken` px down on one side."""
    pack, row, left, right = TOWERS[name]
    source = np.asarray(Image.open(CITY / pack / f"layer-{row}.png").convert("RGBA"))[
        :, left:right
    ]
    solid = source[..., 3] > 127
    value = source[..., :3] @ np.array([0.3, 0.59, 0.11])
    tones, counts = np.unique(value[solid].round(), return_counts=True)
    window = np.abs(value - tones[counts.argmax()]) > 6
    tops = rooflines(solid)
    top, width = int(tops.min()), right - left
    tall = round((min(SIZE[1], 250) - top) * keep)
    fall, side = broken, rng.random() < 0.5
    jag = [rng.randrange(0, 4) for _ in range(width)]
    for column in range(width):
        across = column / width
        worn = round(fall * (across if side else 1 - across) ** 1.6)
        worn += jag[column // 3] if fall else 0
        wall = rgb(light) if across < 0.34 else rgb(dark)
        for step in range(worn, tall):
            at = min(top + step, SIZE[1] - 1)
            if step < 24 and not solid[at, column]:
                continue
            hole = window[at, column] and solid[at, column]
            put(rgba, base - tall + step, x + column, wall * (0.86 if hole else 1))
    return tall


def benches(rng, first, count, rise):
    """The heights the benches are cut at, from the rim down."""
    levels = [first]
    for _ in range(count - 1):
        levels.append(levels[-1] + rng.randrange(*rise))
    return levels


def massif(rng, levels, left, right, run):
    """Where each column's ground begins, for a hill cut in steps on both
    sides. A column past the last step has none."""
    ground = np.full(SIZE[0], SIZE[1])
    for number, level in enumerate(levels):
        for x in range(left, right):
            column = x % SIZE[0]
            ground[column] = min(ground[column], level)
        if number + 1 < len(levels):
            left -= rng.randrange(*run)
            right += rng.randrange(*run)
    return ground


def cut(rgba, seed, ground, levels, dark, light, lip, sag=0.0):
    """Fill in the rock under `ground`, benched at `levels`: a pale sill to
    each, the face under it split along its drill holes."""
    rng = random.Random(seed)
    around = np.arange(SIZE[0]) / SIZE[0] * math.tau
    bend = sag * np.sin(around * 2 + 0.6) + sag * 0.5 * np.sin(around * 3 + seed)
    levels = [*levels]
    while levels[-1] < SIZE[1]:
        levels.append(levels[-1] + rng.randrange(13, 21))
    shades = [rng.uniform(-0.12, 0.3) for _ in levels]
    warm = [rng.random() < 0.4 for _ in levels]
    # Each bench is split into faces a few metres wide, no two lit alike.
    faces = []
    for _ in levels:
        line, x = np.zeros(SIZE[0]), 0
        while x < SIZE[0]:
            wide = rng.randrange(9, 46)
            line[x : x + wide] = rng.uniform(-0.13, 0.13)
            x += wide
        faces.append(line)
    holes = [rng.sample(range(SIZE[0]), 150) for _ in levels]
    split = np.zeros((len(levels), SIZE[0]), bool)
    for number, hole in enumerate(holes):
        split[number, hole] = True
    low, high = rgb(dark), rgb(light)
    # A sill is lit, but never so sharply that it passes for a platform.
    sill = high + (rgb(lip) - high) * 0.5
    shift = np.round(bend).astype(int)
    for x in range(SIZE[0]):
        if ground[x] >= SIZE[1]:
            continue
        top = int(ground[x]) + shift[x]
        for y in range(top, SIZE[1]):
            number = 0
            while number + 1 < len(levels) and levels[number + 1] + shift[x] <= y:
                number += 1
            into = y - levels[number] - shift[x]
            if into < 2:
                tone = sill if into == 0 else sill + (low - sill) * 0.45
            else:
                amount = 0.3 + shades[number] + faces[number][x]
                tone = low + (high - low) * amount
                if warm[number]:
                    tone = tone + np.array((7, 1, -8))
                if into == 2:
                    tone = tone * 0.86
                elif split[number, x] and into < 11:
                    tone = tone * 0.9
            put(rgba, y, x, tone)
    return shift


def seam(rgba, rng, x, y, length, slope, amount=0.6):
    """A seam of crystal across the benches, only ever on rock."""
    level = float(y)
    for step in range(length):
        for row in range(2 if (step // 9) % 3 else 1):
            spot = rgba[min(SIZE[1] - 1, round(level) + row), (x + step) % SIZE[0]]
            if spot[3]:
                spot[:3] = (spot[:3] + (rgb(SEAM) - spot[:3]) * amount).round()
        level += slope * rng.choice((0.4, 1, 1.6))


def haze(rgba, start, full, thickness, air):
    """The air over a whole row, then the dust that fills the pit, in steps."""
    body = rgba[..., 3] > 0
    depth = np.clip((rows() - start) / (full - start), 0, 1) * 7
    step = np.clip(np.floor(depth + 0.5 + (dither() - 0.5) * 0.45), 0, 7) / 7
    amount = air + (thickness - air) * step
    colours = rgba[..., :3].astype(float)
    colours += (rgb(DUST) - colours) * amount[..., None]
    rgba[body, :3] = colours[body].round()


def derrick(draw, x, foot, tall, reach, tone):
    """A small hand derrick on a bench: a mast, its boom, its guys."""
    draw.line((x, foot, x, foot - tall), fill=tone, width=2)
    tip = (x + reach, foot - round(tall * 0.85))
    draw.line((x, foot - 3, *tip), fill=tone)
    draw.line((x, foot - tall, *tip), fill=tone)
    draw.line((x, foot - tall, x - reach * 2 // 3, foot), fill=tone)
    draw.line((*tip, tip[0], tip[1] + tall // 3), fill=tone)
    draw.rectangle(
        (tip[0] - 2, tip[1] + tall // 3, tip[0] + 2, tip[1] + tall // 3 + 3), fill=tone
    )


def headframe(draw, x, foot, tall, tone, lit):
    """The winding tower over a shaft: splayed legs, two wheels at the top."""
    for a, b in ((-13, -5), (13, 5)):
        draw.line((x + a, foot, x + b, foot - tall), fill=tone, width=3)
    draw.line((x + 34, foot, x + 6, foot - tall + 4), fill=tone, width=3)
    for step in range(1, 5):
        y = foot - tall * step // 5
        half = 13 - 8 * step // 5
        draw.line((x - half, y, x + half, y), fill=tone)
        draw.line((x - half, y, x + half - 2, y - tall // 5), fill=tone)
    draw.rectangle((x - 9, foot - tall - 2, x + 9, foot - tall), fill=lit)
    for wheel in (-5, 6):
        middle = foot - tall - 8
        draw.ellipse(
            (x + wheel - 6, middle - 6, x + wheel + 6, middle + 6),
            outline=tone,
            width=2,
        )
        draw.line((x + wheel - 5, middle, x + wheel + 5, middle), fill=tone)
        draw.line((x + wheel, middle - 5, x + wheel, middle + 5), fill=tone)


def stack(draw, rng, x, foot, columns, tones):
    """Squared blocks waiting by the edge, two or three high."""
    dark, light, lip = tones
    for column in range(columns):
        top = foot
        for _ in range(rng.randrange(1, 4)):
            wide, tall = rng.randrange(15, 20), rng.randrange(8, 11)
            left = x + column * 20 + rng.randrange(0, 3)
            draw.rectangle((left, top - tall, left + wide, top - 1), fill=dark)
            draw.rectangle((left, top - tall, left + wide // 2, top - 1), fill=light)
            draw.line((left, top - tall, left + wide, top - tall), fill=lip)
            top -= tall


def truss(draw, x0, x1, top, depth0, depth1, tone, lit, bay=13.0):
    """A length of lattice girder, its underside rising from one end to the
    other. Its bays are `bay` px apart, fewer than 13 where it is seen
    turned away."""

    def under(x):
        return top + depth0 + (depth1 - depth0) * (x - x0) / (x1 - x0)

    way = 1 if x1 > x0 else -1
    number = 0
    while number * bay < abs(x1 - x0) - bay / 2:
        x = x0 + way * bay * number
        after = x + way * bay if way * (x1 - x - way * bay) > 0 else x1
        draw.line((x, top, x, under(x)), fill=tone, width=2)
        if number % 2:
            draw.line((x, top, after, under(after)), fill=tone)
        else:
            draw.line((x, under(x), after, top), fill=tone)
        number += 1
    draw.line((x0, under(x0), x1, under(x1)), fill=tone, width=3)
    draw.line((x0, top, x1, top), fill=tone, width=3)
    draw.line((x0, top - 1, x1, top - 1), fill=lit)
    draw.line((x1, top, x1, under(x1)), fill=tone, width=2)


CRANE_X = 330
CRANE_FOOT = 226
DECK = 66
STEEL = ("#46525F", "#7F8D99", "#A9B2B8")
# The crane at work, one cycle: each move and how long it takes, in seconds,
# a pause where there is none. The trolley runs between two places along the
# jib, the hook lowers the block onto the shelf under the outer one, and
# between loads the jib slews toward the view as far as `SLEW` and back.
WORK = (
    (0.4, None),
    (3.4, "out"),
    (2.4, None),
    (3.4, "lower"),
    (1.6, None),
    (3.4, "raise"),
    (0.8, None),
    (3.4, "in"),
    (2.2, None),
    (3.0, "slew"),
    (1.4, None),
    (3.0, "back"),
    (2.4, None),
)
TROLLEY = (72, 138)
SLEW = math.radians(50)
# The shelf the block is set down on, its top and the run of it under the
# trolley's outer place; and how far the hook goes on down once it is there.
SHELF = 261
SLACK = 3
FPS = 8
COLUMNS = 16
# Where the frames are cut into the top and the hoist under it: below the
# trolley wherever it runs and the counterweight.
BAND = 93


def crane():
    """The landmark: the hoist, left standing on the rock under its own feet,
    with a shelf of it left in the pit under its jib. Only what does not move:
    the rock, the legs and the ring the top turns on. Returns the picture, the
    block it hoists and the rock's top along each column."""
    rng = random.Random(479)
    rgba = blank()
    levels = benches(rng, CRANE_FOOT, 6, (14, 19))
    ground = massif(rng, levels, CRANE_X - 52, CRANE_X + 56, (9, 26))
    shelf = massif(
        random.Random(4793), levels[2:], CRANE_X + 102, CRANE_X + 176, (8, 18)
    )
    ground = np.minimum(ground, shelf)
    cut(rgba, 479, ground, levels, "#5C6978", "#8E9AA5", "#C9CBC6")
    seam(rgba, rng, CRANE_X - 70, CRANE_FOOT + 10, 150, 0.28)
    image = Image.fromarray(rgba)
    draw = ImageDraw.Draw(image)
    tone, lit, pale = STEEL
    deck, x = DECK, CRANE_X

    # Four legs, seen as two pairs, braced in bays that narrow as they rise.
    def leg(y):
        return 17 + (y - deck - 24) / (CRANE_FOOT - deck - 24) * 21

    bays = [deck + 24, 116, 145, 180, CRANE_FOOT]
    for high, low in zip(bays, bays[1:], strict=False):
        a, b = leg(high), leg(low)
        draw.line((x - a, high, x + b, low), fill=tone, width=2)
        draw.line((x + a, high, x - b, low), fill=tone, width=2)
        draw.line((x - b, low, x + b, low), fill=tone, width=3)
        draw.line((x - b, low - 2, x + b, low - 2), fill=lit)
    for way in (-1, 1):
        a, b = leg(deck + 24), leg(CRANE_FOOT)
        draw.line((x + way * a, deck + 24, x + way * b, CRANE_FOOT), fill=tone, width=5)
        draw.line((x + way * a - 2, deck + 24, x + way * b - 2, CRANE_FOOT), fill=lit)
        draw.rectangle(
            (x + way * b - 8, CRANE_FOOT - 5, x + way * b + 8, CRANE_FOOT), fill=tone
        )
        draw.line(
            (x + way * b - 8, CRANE_FOOT - 6, x + way * b + 8, CRANE_FOOT - 6),
            fill=pale,
        )
    # The ring the top turns on.
    draw.rectangle((x - 25, deck + 17, x + 25, deck + 24), fill=tone)
    draw.line((x - 25, deck + 17, x + 25, deck + 17), fill=pale)
    block = Image.new("RGBA", (64, 46))
    face = ImageDraw.Draw(block)
    face.rectangle((0, 0, 63, 45), fill="#5F6D7D")
    face.rectangle((0, 0, 20, 45), fill="#788594")
    face.rectangle((0, 0, 63, 2), fill="#C3C7C6")
    for hole in range(5, 62, 5):
        face.line((hole, 4, hole, rng.randrange(14, 40)), fill="#566474")
    for column in range(64):
        row = 16 + column // 3 + (column // 7) % 2
        face.rectangle((column, row, column, row + 1), fill=SEAM)
    for strap in (9, 53):
        face.rectangle((strap, 0, strap + 2, 45), fill=tone)
    face.rectangle((44, 38, 63, 45), fill=(0, 0, 0, 0))
    rgba = np.asarray(image).copy()
    haze(rgba, 178, 300, 0.86, 0.12)
    return rgba, block, ground


def travel(u):
    """How far through a move the machinery is, `u` of the way through its
    time: up to speed at once, on at it, and stopped dead."""
    ramp = 0.08
    u = min(1.0, max(0.0, u))
    speed = 1 / (1 - ramp)
    if u < ramp:
        return speed * u * u / (2 * ramp)
    if u < 1 - ramp:
        return speed * (u - ramp / 2)
    return 1 - speed * (1 - u) ** 2 / (2 * ramp)


def machinery(time, landed):
    """Where the trolley stands along the jib, how far round the jib has
    slewed, and how far the hook is let down, `time` s into the cycle."""
    reach, turn, drop = TROLLEY[0], 0.0, 0.0
    start = 0.0
    for seconds, move in WORK:
        if time < start:
            break
        done = travel((time - start) / seconds)
        if move == "out":
            reach = TROLLEY[0] + (TROLLEY[1] - TROLLEY[0]) * done
        elif move == "in":
            reach = TROLLEY[1] + (TROLLEY[0] - TROLLEY[1]) * done
        elif move == "lower":
            drop = (landed + SLACK) * done
        elif move == "raise":
            drop = (landed + SLACK) * (1 - done)
        elif move == "slew":
            turn = SLEW * done
        elif move == "back":
            turn = SLEW * (1 - done)
        start += seconds
    return reach, turn, drop


def under_jib(reach):
    """The underside of the jib, `reach` px out along it."""
    return DECK - 8 + 25 + (9 - 25) * (reach + 8) / 176


def hoisting(ground, block):
    """The crane's state in each frame of a cycle: the trolley's place along
    the jib, the slew, how far the hook and the block are let down, and how
    far the block has swung on its cables and bounced on them.

    The machinery starts and stops dead; the block does not. It hangs as a
    pendulum from the trolley, as seen from the side, so wherever the trolley
    is carried, by running along the jib or by the jib slewing, the block
    lags as it starts, swings on past as it stops and settles a beat later,
    slower the longer its cables. The cables stretch a little as the hoist
    stops, and the block bobs on them.
    """
    hang = CRANE_X + TROLLEY[1]
    footing = int(ground[hang - block.width // 2 : hang + block.width // 2 - 20].min())
    landed = footing - 1 - (157 + block.height - 1)
    seconds = sum(seconds for seconds, _ in WORK)
    frames = round(seconds * FPS)
    substeps = 40
    step = 1 / (FPS * substeps)
    swing, swing_speed, bob, bob_speed = 0.0, 0.0, 0.0, 0.0
    before = None
    states = []
    for tick in range(frames * substeps):
        time = tick * step
        reach, turn, drop = machinery(time, landed)
        x = CRANE_X + reach * math.cos(turn)
        if before is None:
            before = (x, drop, x, drop)
        x_was, drop_was, x_before, drop_before = before
        carried = (x - 2 * x_was + x_before) / step**2
        hauled = (drop - 2 * drop_was + drop_before) / step**2
        before = (x, drop, x_was, drop_was)
        resting = drop >= landed
        cables = 138 + drop - (under_jib(reach) + 6) + 36
        if resting:
            swing, swing_speed, bob, bob_speed = 0.0, 0.0, 0.0, 0.0
        else:
            # Swung by 0.7 of what the trolley does, so the swing stays a
            # few px however short the stop.
            pull = 680 / cables
            swing_speed += (
                -pull * swing - 2 * 0.2 * math.sqrt(pull) * swing_speed - 0.7 * carried
            ) * step
            swing += swing_speed * step
            stretch = (math.tau / 0.7) ** 2
            bob_speed += (
                -stretch * bob
                - 2 * 0.3 * math.sqrt(stretch) * bob_speed
                - 0.35 * hauled
            ) * step
            bob += bob_speed * step
        if tick % substeps == 0:
            states.append((reach, turn, drop, min(drop, landed), swing, bob))
    return states, landed


def puffs(states, landed, block):
    """The dust the block raises where it touches down: a thin puff off both
    its feet, drifting out and up as it thins."""
    rng = random.Random(4799)
    touch = next(index for index, state in enumerate(states) if state[3] >= landed)
    hang = CRANE_X + TROLLEY[1]
    bottom = 157 + block.height - 1 + landed
    feet = (hang - block.width // 2, hang + block.width // 2 - 21)
    grains = []
    for number in range(36):
        side = -1 if number % 2 else 1
        foot = feet[0] if side < 0 else feet[1]
        grains.append(
            (
                foot + side * rng.uniform(-3, 2),
                bottom - rng.uniform(0, 2),
                side * rng.uniform(2, 11),
                -rng.uniform(3, 10),
                rng.uniform(1.2, 2.8),
            )
        )
    clouds = []
    for index in range(len(states)):
        age = (index - touch) / FPS
        here = []
        for x, y, onward, up, life in grains:
            if 0 <= age < life:
                slowed = age * (1 - age / (2 * life))
                big = age < life * 0.5
                here.append((x + onward * slowed, y + up * slowed, big))
        clouds.append(here)
    return clouds


def crane_top(draw, turn):
    """The top of the crane, slewed `turn` toward the view, so everything along
    its arms comes in toward the ring by its cosine: the jib, the counter-jib
    and its weight the other way, the winch house, the A-frame and its stays."""
    tone, lit, pale = STEEL
    deck, closer = DECK, math.cos(turn)

    def at(along):
        return CRANE_X + along * closer

    truss(draw, at(-8), at(168), deck - 8, 25, 9, tone, lit, 13 * closer)
    truss(draw, at(8), at(-88), deck - 8, 25, 13, tone, lit, 13 * closer)
    draw.rectangle((at(-92), deck - 2, at(-58), deck + 24), fill=tone)
    draw.rectangle((at(-92), deck - 2, at(-80), deck + 24), fill=lit)
    draw.line((at(-92), deck - 3, at(-58), deck - 3), fill=pale)
    for row in (deck + 7, deck + 16):
        draw.line((at(-92), row, at(-58), row), fill=tone)
    # The winch house, its roof half gone, and the stays.
    draw.rectangle((at(-26), deck - 28, at(12), deck - 10), fill=tone)
    draw.rectangle((at(-26), deck - 28, at(-14), deck - 10), fill=lit)
    draw.polygon(
        (
            (at(-29), deck - 28),
            (at(-20), deck - 36),
            (at(4), deck - 36),
            (at(8), deck - 28),
        ),
        fill=tone,
    )
    for left in (-9, -1, 6):
        draw.rectangle((at(left), deck - 23, at(left + 3), deck - 18), fill=pale)
    draw.line((at(18), deck - 10, at(26), deck - 44), fill=tone, width=3)
    draw.line((at(34), deck - 10, at(26), deck - 44), fill=tone, width=2)
    draw.line((at(26), deck - 44, at(138), deck - 9), fill=tone)
    draw.line((at(26), deck - 44, at(-72), deck - 4), fill=tone)


def working(block, ground):
    """The crane at work, `FPS` frames a second over one cycle of `WORK`.

    Every frame is the whole of what moves, over the still crane: the top,
    slewed; the trolley along the jib; the falls down to the hook, slanting as
    the block swings; the block, and its dust. Only the box they cover is
    kept, the frames laid `COLUMNS` to a row: the profile's `animation` gives
    that box as `region_px`. The box would be mostly empty air under the
    counter-jib, so the frames are cut in two bands, the top and the hoist
    below it, each with its own box, played together. Returns each band's
    grid and box.
    """
    tone, _, pale = STEEL
    states, landed = hoisting(ground, block)
    clouds = puffs(states, landed, block)
    frames = []
    for (reach, turn, drop, lowered, swing, bob), cloud in zip(states, clouds):
        image = Image.new("RGBA", SIZE)
        draw = ImageDraw.Draw(image)
        crane_top(draw, turn)
        hang = round(CRANE_X + reach * math.cos(turn))
        top = int(under_jib(reach))
        below = hang + round(swing)
        bounce = 0 if lowered >= landed else round(bob)
        hook = round(138 + drop) + bounce
        draw.rectangle((hang - 13, top, hang + 13, top + 6), fill=tone)
        draw.line((hang - 13, top, hang + 13, top), fill=pale)
        for fall in (-6, -2, 3, 7):
            draw.line((hang + fall, top + 6, below + fall, hook), fill=tone)
        draw.rectangle((below - 9, hook, below + 10, hook + 6), fill=tone)
        draw.line((below - 9, hook, below + 10, hook), fill=pale)
        seat = round(157 + lowered) + bounce
        for way in (-1, 1):
            draw.line((below, hook + 6, below + way * 25, seat + 3), fill=tone, width=2)
        image.alpha_composite(block, (below - block.width // 2, seat))
        rgba = np.asarray(image).copy()
        haze(rgba, 178, 300, 0.86, 0.12)
        # The dust after the haze, as pale as the air or paler.
        for x, y, big in cloud:
            rgba[round(y) - big : round(y) + 1, round(x) : round(x) + 1 + big] = (
                *rgb("#E2E1DA").astype(int),
                255,
            )
        frames.append(rgba)
    _, _, _, _, swing, bob = states[-1]
    print(f"crane: cycle ends {swing:+.2f} px swung, {bob:+.2f} px bobbed")
    drawn = np.any([frame[..., 3] > 0 for frame in frames], axis=0)
    bands = []
    # Each band overlaps the other by the two pixels of air the lights look
    # at round a box, so neither has an edge where the falls cross.
    for first, last in ((0, BAND + 2), (BAND - 2, SIZE[1])):
        rows = np.nonzero(drawn[first:last].any(axis=1))[0] + first
        columns = np.nonzero(drawn[first:last].any(axis=0))[0]
        left, right = int(columns.min()) - 2, int(columns.max()) + 3
        top = max(first, int(rows.min()) - 2)
        bottom = min(last, int(rows.max()) + 3)
        width, height = right - left, bottom - top
        grid = np.zeros(
            (height * -(-len(frames) // COLUMNS), width * COLUMNS, 4), np.uint8
        )
        for index, frame in enumerate(frames):
            row, column = divmod(index, COLUMNS)
            grid[
                row * height : (row + 1) * height, column * width : (column + 1) * width
            ] = frame[top:bottom, left:right]
        bands.append((grid, (left, top, width, height)))
    return bands, len(frames)


def far():
    """The far side of the pit: benches the whole way round, the road that
    climbs them, and the towers along the rim."""
    rng = random.Random(463)
    rgba = blank()
    levels = benches(rng, 168, 5, (12, 17))
    x = 8
    order = ["slab", "hall", "flat", "spire", "twin", "pair", "dome", "low", "stepped"]
    order += ["wide", "slab", "broad", "low", "twin", "flat", "dome"]
    for name in order:
        width = TOWERS[name][3] - TOWERS[name][2]
        if x + width > SIZE[0] - 6:
            break
        tower(
            rgba, rng, name, x, 176, "#97A3AF", "#AAB3BA",
            rng.uniform(0.42, 0.72), rng.choice((0, 0, 9, 16)),
        )  # fmt: skip
        x += width + rng.choice((3, 8, 14, 34, 52))
    ground = np.full(SIZE[0], levels[0])
    shift = cut(rgba, 463, ground, levels, "#8593A1", "#AAB2B7", "#D6D6CF", 5)
    for start, width, first in ((70, 210, 1), (420, 260, 0), (800, 230, 1)):
        # The haul road: across two benches, down to the next two.
        for step in range(width):
            x = start + step
            y = levels[first] + shift[x] + round(step / width * 42)
            for row, tone in enumerate(("#D3D3CB", "#C6C8C3", "#7F8C99")):
                put(rgba, y + row, x, rgb(tone))
    for x, y, length, slope in ((120, 196, 150, 0.12), (610, 190, 190, 0.16)):
        seam(rgba, rng, x, y, length, slope, 0.45)
    haze(rgba, 176, 262, 0.94, 0.26)
    return rgba


def middle():
    """Two hills the diggers left, with a few towers on each, cut down in
    steps toward the pit between them."""
    rng = random.Random(467)
    rgba = blank()
    levels = benches(rng, 172, 8, (13, 18))
    for name, x, keep, broken in (
        ("office", 590, 0.78, 0), ("great", 668, 0.62, 22), ("wedge", 764, 0.94, 0),
        ("ribbed", 1036, 0.8, 26), ("bank", 1112, 0.66, 0), ("tall", 34, 0.56, 14),
    ):  # fmt: skip
        tower(rgba, rng, name, x, 182, "#77869A", "#929EAB", keep, broken)
    ground = np.minimum(
        massif(rng, levels, 572, 852, (10, 34)),
        massif(rng, levels, 1014, SIZE[0] + 126, (10, 34)),
    )
    cut(rgba, 467, ground, levels, "#66778F", "#94A1B0", "#CFD0CA")
    for x, y, length, slope in ((600, 190, 190, 0.2), (1040, 214, 150, -0.16)):
        seam(rgba, rng, x, y, length, slope)
    image = Image.fromarray(rgba)
    draw = ImageDraw.Draw(image)
    derrick(draw, 838, levels[0], 34, 26, "#5D6B7A")
    derrick(draw, 1004, levels[1], 28, -22, "#5D6B7A")
    rgba = np.asarray(image).copy()
    haze(rgba, 176, 286, 0.92, 0.14)
    return rgba


def near():
    """The lip of the nearer cut, low in the view: a shaft's headframe, blocks
    waiting to go up, one tower the digging got too close to."""
    rng = random.Random(487)
    rgba = blank()
    levels = benches(rng, 232, 6, (13, 18))
    tower(rgba, rng, "broad", 872, 236, "#5F6E80", "#7D8A98", 0.7, 30)
    ground = np.minimum(
        massif(rng, levels, 800, 1000, (12, 40)),
        massif(rng, levels[1:], 80, 214, (12, 40)),
    )
    ground = np.minimum(ground, massif(rng, levels[2:], 486, 610, (12, 36)))
    cut(rgba, 487, ground, levels, "#52637A", "#8492A3", "#C6C8C3")
    image = Image.fromarray(rgba)
    draw = ImageDraw.Draw(image)
    headframe(draw, 148, levels[1], 62, "#4A5664", "#7D8A96")
    draw.rectangle((184, levels[1] - 15, 212, levels[1] - 1), fill="#55626F")
    draw.rectangle((184, levels[1] - 15, 194, levels[1] - 1), fill="#77848F")
    draw.line((182, levels[1] - 16, 214, levels[1] - 16), fill="#B4B9BA")
    derrick(draw, 548, levels[2], 44, 34, "#4A5664")
    blocks = ("#6B7886", "#87929C", "#C6C8C3")
    stack(draw, rng, 950, levels[0], 2, blocks)
    stack(draw, rng, 576, levels[2], 2, blocks)
    stack(draw, rng, 86, levels[1], 2, blocks)
    rgba = np.asarray(image).copy()
    haze(rgba, 216, 304, 0.9, 0.08)
    return rgba


def nearest():
    """What lies between here and there: heaps of spoil, and the tram line on
    its trestle, all of it deep in the dust."""
    rng = random.Random(491)
    rgba = blank()
    around = np.arange(SIZE[0]) / SIZE[0] * math.tau
    crest = (
        293 - 8 * np.sin(around * 2 + 1) - 6 * np.sin(around * 5 + 2)
        - 3 * np.sin(around * 9)
    )  # fmt: skip
    dark, light = rgb("#8D979F"), rgb("#B9BDBC")
    for x in range(SIZE[0]):
        top = round(crest[x] + rng.choice((0, 0, 0, 1)))
        for y in range(top, SIZE[1]):
            into = y - top
            speck = rng.random() < 0.06
            put(rgba, y, x, light if into < 2 or speck else dark)
    image = Image.fromarray(rgba)
    draw = ImageDraw.Draw(image)
    tone, lit = "#6D7985", "#A4ACB0"
    for left, right in ((250, 452), (742, 900)):
        draw.line((left, 266, right, 266), fill=lit)
        draw.line((left, 267, right, 267), fill=tone, width=2)
        for x in range(left + 8, right, 24):
            draw.line((x, 268, x - 4, 306), fill=tone, width=2)
            draw.line((x + 6, 268, x + 10, 306), fill=tone, width=2)
            draw.line((x - 2, 282, x + 18, 276), fill=tone)
    for x in (300, 322, 344, 812):
        draw.polygon(((x, 254), (x + 18, 254), (x + 15, 263), (x + 3, 263)), fill=tone)
        draw.line((x, 254, x + 18, 254), fill=lit)
        for wheel in (x + 4, x + 12):
            draw.rectangle((wheel, 263, wheel + 2, 265), fill=tone)
    rgba = np.asarray(image).copy()
    haze(rgba, 262, 312, 0.82, 0.3)
    return rgba


def export(output):
    output = Path(output)
    output.mkdir(parents=True, exist_ok=True)
    still, block, ground = crane()
    bands, frames = working(block, ground)
    boxes = {id(grid): box for grid, box in bands}
    layers = [sky(), far(), middle(), still, *(grid for grid, _ in bands)]
    layers += [near(), nearest()]
    preview = Image.new("RGBA", SIZE)
    for number, rgba in enumerate(layers, start=1):
        # What is clear still has a colour, so no edge blends toward black.
        rgba[rgba[..., 3] == 0, :3] = rgb(DUST)
        layer = Image.fromarray(rgba)
        layer.save(output / f"layer-{number}.png", optimize=True)
        if box := boxes.get(id(rgba)):
            left, top, width, height = box
            first = Image.new("RGBA", SIZE)
            first.paste(layer.crop((0, 0, width, height)), (left, top))
            layer = first
            print(
                f"crane, layer {number}: frames {frames}, fps {FPS}, columns "
                f"{COLUMNS}, region_px {{ x: {left}, y: {top}, width: {width}, "
                f"height: {height} }}"
            )
        preview.alpha_composite(layer)
    save_preview(preview, f"backdrop-{Path(output).name}")
    (output / "license.txt").write_text(
        "Derived from background/city/night-stars and neon-pink by\n"
        "art/quarry/backdrop.py. The pack's own licence governs it.\n"
        "\n"
        "https://craftpix.net/file-licenses/\n"
    )
