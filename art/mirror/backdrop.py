"""Chapter 9's skyline: a city of glass standing in still water, and the
cracked mirror over it.

Reads the city pack's `night-stars/` and `neon-pink/` rows and reworks them
into `background/mirror/`. The towers are the pack's, side by side, turned to
pale glass: each takes the sky's own colour, a sheen running down one side
and its windows as panes a shade off. Every row stands at a waterline of its
own, lower in the picture the nearer it is, and the water under it is still:
the row's reflection lies there whole, only a faint line of ripple through
it now and then, fading into the pale surface.

The landmark is a mirror eight H tall in a silver frame, standing in the
water, cracked from corner to corner, a piece of it gone; in the crack, the
faintest thread of crimson, for the reflections are waking.

Now and then one walks across it: inside the glass, though nothing stands in
front of it, a crimson reflection comes in at the right at a person's pace,
stops by the crack, turns its head to look out at the room, holds, and walks
on out at the left. A beat after it passes, a branch of the crack runs on by
a hair and a thread of crimson pulses down the crack once; then the glass is
empty and silver again for a long while. The still water under the mirror
shows all of it. It is a layer of frames over the still mirror, holding only
what changes (`walking`): the long empty stretch is what makes it rare.

All of it is pale: a silver sky, silver water, glass between. The near-black
bodies of the cast, and the crimson of the reflections, are what stand out.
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

SKY = ["#7F94AD", "#93A7BD", "#A9BACB", "#BECBD8", "#D2DCE5", "#E3E9EF"]
HORIZON = 196
WATER = ["#DCE4EC", "#CFD9E3", "#C3CFDB", "#B9C7D4", "#B2C1CF"]
# For each row: its two sources, its glass dark and light, how far it is let
# down, its waterline, how many towers are gone, and its haze.
ROWS = [
    (
        "night-stars/layer-2",
        "neon-pink/layer-2",
        "#A6B5C6",
        "#C4D0DC",
        6,
        200,
        0.1,
        0.5,
    ),
    (
        "night-stars/layer-3",
        "neon-pink/layer-3",
        "#94A5B8",
        "#B5C3D2",
        18,
        214,
        0.15,
        0.32,
    ),
    (
        "night-stars/layer-4",
        "neon-pink/layer-4",
        "#8094A9",
        "#A6B6C7",
        26,
        242,
        0.25,
        0.16,
    ),
    (
        "night-stars/layer-5",
        "neon-pink/layer-6",
        "#6F8399",
        "#97A9BC",
        30,
        290,
        0.35,
        0.04,
    ),
]
MIRROR_X = 330
MIRROR_LINE = 228
FRAME = ["#4A5463", "#6E7988", "#9AA5B3", "#C7CFD9", "#EEF2F6"]
CRIMSON = ("#8E1A2E", "#D0203E", "#FF5A6E")
# The reflection that walks across the glass: the loop it is played on,
# `FRAMES` frames at `FPS`; where its feet stand; how far a step takes it and
# how many it takes a second; where it comes in, stops by the crack and is
# gone; and when, after it, the crack runs on and its thread pulses.
FPS = 12
FRAMES = 360
FEET = 221
STEP, PACE = 16, 1.7
ENTER_X, STOP_X, GONE_X = 394, 298, 266
LOOK_AT = (4.65, 5.0, 6.8, 7.15, 7.55)
CRACK_AT, PULSE_S, HAIR = 10.1, 1.0, 4


def dither():
    return np.tile(BAYER, (SIZE[1] // 4, SIZE[0] // 4))


def rows():
    return np.broadcast_to(np.arange(SIZE[1])[:, None], (SIZE[1], SIZE[0]))


def ramp(colours, along):
    """`along` from 0 to 1 through `colours`, in flat dithered bands."""
    tones = np.array([rgb(colour) for colour in colours])
    between = (tones[:-1] + tones[1:]) / 2
    tones = np.insert(tones, range(1, len(tones)), between, axis=0)
    band = np.floor(along * (len(tones) - 1) + 0.5 + (dither() - 0.5) * 0.45)
    return tones[np.clip(band, 0, len(tones) - 1).astype(int)]


def surface():
    return ramp(WATER, np.clip((rows() - HORIZON) / (SIZE[1] - HORIZON), 0, 1))


def sky():
    """A high, even overcast, silver, with long bars of brighter cloud and
    the water under it."""
    colours = np.where(
        (rows() < HORIZON)[..., None],
        ramp(SKY, np.clip(rows() / HORIZON, 0, 1)),
        surface(),
    )
    rng = random.Random(941)
    for _ in range(26):
        y = rng.randrange(40, HORIZON - 10)
        x, run = rng.randrange(SIZE[0]), rng.randrange(60, 240)
        for column in range(run):
            thick = min(column, run - column) / 22
            for row in range(round(min(2, thick))):
                spot = colours[y + row, (x + column) % SIZE[0]]
                spot += (rgb(SKY[-1]) - spot) * 0.35
    still(colours, HORIZON, 947, 70)
    rgba = np.zeros((*colours.shape[:2], 4), np.uint8)
    rgba[..., :3] = colours.round()
    rgba[..., 3] = 255
    return rgba


def still(colours, below, seed, count):
    """The few long, faint lines still water shows."""
    rng = random.Random(seed)
    for _ in range(count):
        depth = rng.random() ** 1.4
        y = round(below + 3 + depth * (SIZE[1] - below - 4))
        run = round(20 + depth * rng.uniform(30, 120))
        x = rng.randrange(SIZE[0])
        way = rng.choice((6, 6, -5))
        for column in range(x, x + run):
            spot = colours[min(y, SIZE[1] - 1), column % SIZE[0]]
            spot[:] = np.clip(spot + way, 0, 255)


def source(left, right):
    """Two rows of the pack side by side: what is solid, and its windows."""
    halves = []
    for name in (left, right):
        pixels = np.asarray(Image.open(CITY / f"{name}.png").convert("RGBA"))
        value = pixels[..., :3] @ np.array([0.3, 0.59, 0.11])
        solid = pixels[..., 3] > 127
        tones, counts = np.unique(value[solid].round(), return_counts=True)
        halves.append((solid, np.abs(value - tones[counts.argmax()]) > 8))
    return [np.hstack(pair) for pair in zip(*halves, strict=True)]


def towers(solid, line):
    tops = rooflines(solid)
    start = 0
    for x in range(1, len(tops) + 1):
        if x == len(tops) or abs(int(tops[x]) - int(tops[start])) > 6:
            top = int(tops[start:x].min())
            if x - start > 4 and top < line - 6:
                yield start, x, top
            start = x


def reflected(rgba, line, strength=0.7):
    """What stands over `line`, laid under it upside down and whole, as
    still water shows it, fading as it deepens; a faint ripple now and then."""
    water = surface()
    height = SIZE[1]
    for y in range(line, height):
        depth = y - line
        above = line - 1 - depth
        if above < 0:
            break
        row = rgba[above]
        if depth > 3 and depth % 13 == 7:
            row = np.roll(row, 1, axis=0)
        amount = strength * max(0.0, 1 - depth / 110)
        steps = np.floor(amount * 8 + dither()[y % 4][: SIZE[0]]) / 8
        there = (row[:, 3] > 0) & (steps > 0)
        blend = water[y] + (row[:, :3].astype(float) - water[y]) * steps[:, None]
        rgba[y, there, :3] = blend[there].round()
        rgba[y, there, 3] = 255


def row_of(index):
    left, right, dark, light, lowered, line, gone, haze = ROWS[index]
    rng = random.Random(950 + index)
    solid, window = source(left, right)
    blank = np.zeros((lowered, SIZE[0]), bool)
    solid = np.vstack([blank, solid[:-lowered]])
    window = np.vstack([blank, window[:-lowered]])
    rgba = np.zeros((SIZE[1], SIZE[0], 4), np.uint8)
    glass, lit = rgb(dark), rgb(light)
    pane = glass * 0.93 + rgb(SKY[0]) * 0.07
    for start, end, top in towers(solid, line):
        # The landmark is seen whole: nothing near stands in front of it.
        near = index >= 2 and start < MIRROR_X + 80 and end > MIRROR_X - 80
        if near or rng.random() < gone:
            continue
        sheen = rng.uniform(0.15, 0.35)
        bright = rng.random() < 0.3
        for x in range(start, end):
            across = (x - start) / (end - start)
            for y in range(max(0, top - 2), line):
                if not solid[y, x]:
                    continue
                tone = lit if abs(across - sheen) < 0.07 else glass
                if across < 0.05:
                    tone = lit
                if window[y, x]:
                    tone = pane
                    if bright and hash((x // 4, y // 6, index)) % 97 < 2:
                        tone = rgb("#F4FAFF")
                rgba[y, x] = (*np.asarray(tone).round().astype(int), 255)
    body = rgba[..., 3] > 0
    damp = np.clip((rows() - (line - 80)) / 80, 0, 1)
    damp = np.floor(damp * 6 + dither() * 0.9) / 6 * 0.35 + haze * 0.5
    colours = rgba[..., :3].astype(float)
    colours += (rgb(WATER[0]) - colours) * damp[..., None]
    rgba[body, :3] = colours[body].round()
    reflected(rgba, line)
    return rgba


def ease_walk(t, start, steps, way):
    """How far a walk of `steps` steps begun at `start` has gone `t` s in: the
    first step eased in from a stand (`way` "in"), or the last eased down to
    one ("out"), the rest at `PACE`."""
    speed = STEP * PACE
    easing = 2 * STEP / speed
    t = max(0.0, t - start)
    if way == "in":
        if t < easing:
            return STEP * (t / easing) ** 2
        return min(steps * STEP, STEP + (t - easing) * speed)
    plain = (steps - 1) * STEP / speed
    if t < plain:
        return t * speed
    u = min(1.0, (t - plain) / easing)
    return (steps - 1) * STEP + STEP * (1 - (1 - u) ** 2)


def moment(time):
    """What the glass shows `time` s into the loop: where the reflection
    stands, how far its legs swing (-1 to 1), how far its head has turned to
    look out (0 to 1); how far the crack has run on, and how far down it the
    thread's pulse has gone (0 to 1; none: no pulse)."""
    stop, turned, hold, back, leave = LOOK_AT
    coming = (ENTER_X - STOP_X) // STEP
    going = (STOP_X - GONE_X) // STEP
    walked = ease_walk(time, 0.0, coming, "out")
    if time >= leave:
        walked += ease_walk(time, leave, going, "in")
    x = ENTER_X - walked
    swing = math.sin(math.pi * walked / STEP)
    look = 0.0
    if stop <= time < back:
        look = min(1.0, (time - stop) / (turned - stop))
        if time >= hold:
            look = 1 - (time - hold) / (back - hold)
    hair = HAIR if time >= CRACK_AT else 0
    pulse = None
    if CRACK_AT <= time < CRACK_AT + PULSE_S:
        pulse = (time - CRACK_AT) / PULSE_S
    return (x if x > GONE_X else None), swing, look, hair, pulse


def walker(x, swing, look):
    """The reflection, its feet at `x` on `FEET`, facing left: a figure the
    size of a person, all crimson, its far limbs darker, its back lit, its
    eyes the brightest crimson there is."""
    image = Image.new("RGBA", SIZE)
    draw = ImageDraw.Draw(image)

    def tone(colour, dim=1.0):
        return (*(rgb(colour) * dim).round().astype(int), 255)

    near, far = tone(CRIMSON[0]), tone(CRIMSON[0], 0.68)
    reach = 0.38 * swing
    hip = (x, FEET - 22 * math.cos(reach))
    shoulder = (x - 1, hip[1] - 16)
    head = (x - 1 + round(look), shoulder[1] - 7)

    def leg(angle, colour):
        foot = (hip[0] - 22 * math.sin(angle), hip[1] + 22 * math.cos(angle))
        draw.line([hip, foot], fill=colour, width=3)
        draw.line(
            [(foot[0] - 3, foot[1]), (foot[0] + 1, foot[1])], fill=colour, width=2
        )

    def arm(angle, colour):
        hand = (
            shoulder[0] - 15 * math.sin(angle),
            shoulder[1] + 1 + 15 * math.cos(angle),
        )
        draw.line([(shoulder[0], shoulder[1] + 1), hand], fill=colour, width=2)

    arm(0.8 * reach, far)
    leg(-reach, far)
    draw.polygon(
        [
            (shoulder[0] - 3, shoulder[1]),
            (shoulder[0] + 3, shoulder[1]),
            (hip[0] + 2, hip[1]),
            (hip[0] - 3, hip[1]),
        ],
        fill=near,
    )
    draw.line([(head[0], head[1] + 3), (shoulder[0], shoulder[1])], fill=near, width=2)
    draw.ellipse([head[0] - 3, head[1] - 4, head[0] + 3, head[1] + 4], fill=near)
    leg(reach, near)
    arm(-0.8 * reach, near)
    rgba = np.asarray(image).copy()
    solid = rgba[..., 3] > 0
    # The light behind it catches its back.
    back = solid & ~np.roll(solid, -1, axis=1)
    rgba[back, :3] = rgb(CRIMSON[1]).astype(int)
    hx, hy = round(head[0]), round(head[1])
    if look < 0.3:
        rgba[hy, hx - 4] = near
        eyes = [hx - 2]
    elif look < 0.75:
        eyes = [hx - 2, hx + 1]
    else:
        eyes = [hx - 1, hx + 1]
    for ex in eyes:
        rgba[hy - 1, ex, :3] = rgb(CRIMSON[2]).astype(int)
    return rgba


def mirror(walking=None, hair=0, pulse=None):
    """The landmark: a mirror eight H tall in a silver frame, stood in the
    water, cracked across, a piece of it gone, crimson in the crack.

    `walking`, a picture of the reflection walking in the glass, is shown
    through it; `hair`, px the crack's nearest branch has run on by; `pulse`,
    how far down the crack a thread of crimson has gone, 0 to 1."""
    rgba = np.zeros((SIZE[1], SIZE[0], 4), np.uint8)
    rng = random.Random(971)
    width, height = 112, 188
    left, bottom = MIRROR_X - width // 2, MIRROR_LINE
    top = bottom - height
    ys, xs = np.mgrid[0 : SIZE[1], 0 : SIZE[0]]
    # An arched frame: straight sides, a round head.
    cx = MIRROR_X
    arch = top + width // 2

    def inside(margin):
        within_sides = (xs >= left + margin) & (xs < left + width - margin)
        under = (ys >= arch) & (ys < bottom - margin // 2)
        head = (np.hypot(xs - cx, ys - arch) < width / 2 - margin) & (ys < arch)
        return within_sides & under | head

    frame, glass = inside(0), inside(9)
    lip = inside(7) & ~glass
    rgba[frame] = (*rgb(FRAME[1]).astype(int), 255)
    rgba[frame & ~inside(2)] = (*rgb(FRAME[0]).astype(int), 255)
    rgba[lip] = (*rgb(FRAME[0]).astype(int), 255)
    # The frame's light down its left, and studs round it.
    shine = frame & ~inside(3) & (xs < cx - 20)
    rgba[shine] = (*rgb(FRAME[3]).astype(int), 255)
    for k in range(26):
        angle = math.pi * k / 25
        sx = round(cx - math.cos(angle) * (width / 2 - 4))
        sy = round(arch - math.sin(angle) * (width / 2 - 4))
        rgba[sy, sx] = (*rgb(FRAME[4]).astype(int), 255)
    for sy in range(arch, bottom - 4, 12):
        for sx in (left + 4, left + width - 5):
            rgba[sy, sx] = (*rgb(FRAME[4]).astype(int), 255)
    # The glass: the sky turned over, brighter, two long streaks of sheen.
    along = np.clip((ys - top) / height, 0, 1)
    sky_in = ramp(list(reversed(SKY)), along)
    rgba[glass, :3] = sky_in[glass].round()
    rgba[glass, 3] = 255
    seen = np.zeros_like(glass)
    if walking is not None:
        seen = glass & (walking[..., 3] > 0)
        rgba[seen, :3] = walking[seen, :3]
    sheen = rgb("#F2F6FA")
    for offset in (-26, -10):
        streak = glass & (np.abs((xs - cx) + (ys - arch) * 0.35 - offset) < 3)
        rgba[streak & ~seen, :3] = sheen.astype(int)
        # Over the reflection, the sheen only lightens it.
        over = streak & seen
        rgba[over, :3] = (rgba[over, :3] * 0.65 + sheen * 0.35).round()
    # The crack, from the head down across to the foot, forking; a piece
    # gone from beside it, and crimson in it.
    path = []
    x, y = cx + 30, arch - 34
    while y < bottom - 12:
        path.append((round(x), round(y)))
        x += rng.uniform(-1.6, 0.3)
        y += 1
    for px, py in path:
        for dx in (0, 1):
            if glass[py, px + dx]:
                rgba[py, px + dx, :3] = rgb(FRAME[0]).astype(int)
        if glass[py, px + 1] and (py * 7) % 9 < 2:
            rgba[py, px + 1, :3] = rgb(CRIMSON[1]).astype(int)
    if pulse is not None:
        # The thread: a short run of crimson going down the crack, its head
        # the brightest, fading behind it.
        ahead = pulse * (len(path) + 16)
        for index, (px, py) in enumerate(path):
            behind = ahead - index
            if not 0 <= behind < 16:
                continue
            colour = CRIMSON[2] if behind < 3 else CRIMSON[1 if behind < 8 else 0]
            for dx in (0, 1):
                if glass[py, px + dx]:
                    rgba[py, px + dx, :3] = rgb(colour).astype(int)
    ends = []
    for fork in range(6):
        fx, fy = path[rng.randrange(10, len(path) - 10)]
        way = rng.choice((-1, 1))
        for step in range(rng.randrange(10, 30)):
            fx += way * rng.uniform(0.6, 1.4)
            fy += rng.uniform(-0.6, 0.9)
            px, py = round(fx), round(fy)
            if not glass[py, px]:
                break
            rgba[py, px, :3] = rgb(FRAME[0] if step % 6 else FRAME[4]).astype(int)
        else:
            ends.append((fx, fy, way))
        del fork
    # A beat after the reflection has passed, the branch nearest where it
    # stood runs on by a hair.
    if hair and ends:
        fx, fy, way = min(ends, key=lambda end: math.dist(end[:2], (STOP_X, FEET - 30)))
        for step in range(1, hair + 1):
            px, py = round(fx + way * step), round(fy + step * 0.3)
            if glass[py, px]:
                rgba[py, px, :3] = rgb(FRAME[0]).astype(int)
    # The missing piece: a wedge by the crack, the sky showing through.
    gx, gy = path[len(path) // 3]
    gone = glass & (np.abs(xs - gx - 6) + np.abs(ys - gy) * 0.6 < 12) & (xs > gx)
    rgba[gone] = 0
    edge = (
        glass & ~gone & (np.abs(xs - gx - 6) + np.abs(ys - gy) * 0.6 < 13.5) & (xs > gx)
    )
    rgba[edge, :3] = rgb(FRAME[0]).astype(int)
    rgba[edge, 3] = 255
    # Shards of it fallen into the water at its foot.
    for _ in range(9):
        sx = cx + rng.randrange(-60, 60)
        sy = bottom - rng.randrange(0, 3)
        for step in range(rng.randrange(2, 6)):
            rgba[sy - step, sx + step // 2] = (*rgb(FRAME[3]).astype(int), 255)
    reflected(rgba, MIRROR_LINE, strength=0.75)
    return rgba


def walking():
    """The reflection's walk across the glass (`moment`): `FRAMES` frames at
    `FPS`, each only what differs from the still mirror, its reflection in the
    water with it, cut to the part of the tile they cover with two pixels of
    air round it, for the lights' look at their neighbours, and laid 16 to a
    row. Returns the grid and that box, the profile's `region_px`."""
    still = mirror()
    shown = {}
    frames = []
    for index in range(FRAMES):
        x, swing, look, hair, pulse = moment(index / FPS)
        key = (x, round(swing, 4), look, hair, pulse)
        if key not in shown:
            figure = None if x is None else walker(x, swing, look)
            rgba = mirror(figure, hair, pulse)
            rgba[~np.any(rgba != still, axis=2)] = 0
            shown[key] = rgba
        frames.append(shown[key])
    drawn = np.any([frame[..., 3] > 0 for frame in frames], axis=0)
    rows, across = np.nonzero(drawn.any(axis=1))[0], np.nonzero(drawn.any(axis=0))[0]
    left, top = int(across.min()) - 2, int(rows.min()) - 2
    right, bottom = int(across.max()) + 3, min(SIZE[1], int(rows.max()) + 3)
    width, height = right - left, bottom - top
    columns = 16
    grid = np.zeros((height * -(-FRAMES // columns), width * columns, 4), np.uint8)
    for index, frame in enumerate(frames):
        row, column = divmod(index, columns)
        grid[
            row * height : (row + 1) * height, column * width : (column + 1) * width
        ] = frame[top:bottom, left:right]
    return grid, (left, top, width, height)


def export(output):
    output = Path(output)
    output.mkdir(parents=True, exist_ok=True)
    reflection, (left, top, width, height) = walking()
    layers = [sky(), row_of(0), row_of(1), mirror(), reflection, row_of(2), row_of(3)]
    preview = Image.new("RGBA", SIZE)
    for number, rgba in enumerate(layers, start=1):
        rgba = rgba.copy()
        rgba[rgba[..., 3] == 0, :3] = rgb(WATER[1]).astype(int)
        layer = Image.fromarray(rgba)
        layer.save(output / f"layer-{number}.png", optimize=True)
        if rgba.shape[:2] != (SIZE[1], SIZE[0]):
            first = Image.new("RGBA", SIZE)
            first.paste(layer.crop((0, 0, width, height)), (left, top))
            layer = first
        preview.alpha_composite(layer)
    print(
        f"reflection: frames {FRAMES}, fps {FPS}, columns 16, region_px "
        f"{{ x: {left}, y: {top}, width: {width}, height: {height} }}"
    )
    save_preview(preview, f"backdrop-{Path(output).name}")
    (output / "license.txt").write_text(
        "Derived from background/city/night-stars and neon-pink by\n"
        "art/mirror/backdrop.py. The pack's own licence governs it.\n"
        "\n"
        "https://craftpix.net/file-licenses/\n"
    )
