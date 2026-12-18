"""Chapter 7's backdrop: the hall the station stands in, hundreds of H deep.

It is black but for a few seconds now and then, when a swell of light goes by
far behind the room (`blackout.glimpse` of the chapter). What it passes over is
the sci-fi pack's industrial skyline (`background/sci_fi/`), which no chapter
plays, stood underground: a row of it far off, a nearer one with the pylons that
fed the city marching through it, and the rotor of a dead turbine, ten H across.

The far wall is the light thing here and the machines are the dark ones, with
no lit top on any of them: a pale level edge is what a floor looks like in this
chapter, and nothing back here may be taken for one. For the same reason the
rotor is round, the pylons taper and every row is cut off by the dark below.

The turbine is not quite dead. Every so often something in it catches: the
rotor shudders, lurches round a good way and rocks back a little as it
settles, and the slack cables of the pylon behind it shiver after the blow.
The rotor and the cables each play on a layer of frames of their own over the
still housing and pylons, on one long, uneven loop (`catches`).
"""

from __future__ import annotations

import math
from pathlib import Path

import numpy as np
from PIL import Image, ImageDraw

from art.pixels import save_preview
from art.ruins.backdrop import BAYER, rgb

ROOT = Path(__file__).resolve().parents[2]
PACK = ROOT / "src/assets/background/sci_fi"
# Two of the pack's tiles side by side, at its own 20 px to the H.
SIZE = (960, 270)
TURBINE_X = 90
# Where the rotor turns while it is drawn, clear of the tile's edges.
ROTOR = (330, 132)
PYLON_X, GAP = 116, SIZE[0] // 4
# The loop the turbine and the cables play, `FRAMES` frames at `FPS`: long and
# uneven, so a glimpse lands on it moving now and then and still more often.
FPS = 8
FRAMES = 200
# When the rotor catches, how far it lurches round and rocks back as it
# settles, in degrees, and how far the cables then shiver, in pixels. It slips
# back as far as it went, so every loop leaves it where it started; the last
# catch only shudders.
CATCHES = ((2.5, 16, 4, 8), (11.0, -15, -3, 7), (17.5, 0, 0, 2.5))
SHUDDER_S, LURCH_S, SETTLE_S, SHIVER_S = 0.5, 0.45, 1.5, 3.0

WALL = ("#8D9299", "#767B83", "#5C616A", "#42464F", "#2C2F37", "#1B1D23")
FAR, MIDDLE, TURBINE, NEAR = "#585D67", "#3C4049", "#2B2E36", "#16181D"


def blank():
    return np.zeros((SIZE[1], SIZE[0], 4), np.uint8)


def hall():
    """The far wall: light in the middle of its height and lost at both ends,
    ribbed by the arches that hold the roof."""
    ys, xs = np.mgrid[0 : SIZE[1], 0 : SIZE[0]]
    depth = np.abs(ys - 118) / 152 * (len(WALL) - 1)
    rib = np.abs((xs % 120) - 60) < 4 + np.clip(90 - ys, 0, 90) ** 2 / 190
    noise = np.tile(BAYER, (SIZE[1] // 4 + 1, SIZE[0] // 4))[: SIZE[1]]
    # Wide flat bands, hardly dithered: dots would pass for lit windows.
    step = np.floor(depth + rib * 0.9 + 0.5 + (noise - 0.5) * 0.3)
    tones = np.array([rgb(colour) for colour in WALL])
    rgba = blank()
    rgba[..., :3] = tones[np.clip(step, 0, len(WALL) - 1).astype(int)].round()
    rgba[..., 3] = 255
    return rgba


def skyline(number, colour, lowered, mirrored):
    """One of the pack's rows in one tone, the second half turned round so it
    does not come back within a view, sinking into the dark at its foot."""
    solid = np.asarray(Image.open(PACK / f"layer-{number}.png").convert("RGBA"))[..., 3]
    solid = np.roll(solid > 127, lowered, axis=0)
    solid[:lowered] = False
    half = solid[:, ::-1] if mirrored else solid
    solid = np.hstack([solid, half])
    rgba = blank()
    rows = np.arange(SIZE[1])[:, None] / SIZE[1]
    sunk = np.clip(np.floor((rows - 0.62) / 0.38 * 6) / 6, 0, 1)
    tone = rgb(colour) + (rgb("#0B0C10") - rgb(colour)) * sunk[..., None]
    rgba[..., :3] = np.broadcast_to(tone, (*rgba.shape[:2], 3)).round()
    rgba[..., 3] = solid * 255
    return rgba


def pylon(draw, x, foot, tall, tone):
    """A lattice tower: splayed legs, crossed braces, three pairs of arms."""

    def leg(t):
        return 3 + 17 * (1 - t) ** 1.7

    last = 0.0
    for step in (0.2, 0.38, 0.54, 0.68, 0.8, 0.9, 1.0):
        low, high = foot - tall * last, foot - tall * step
        a, b = leg(last), leg(step)
        for way in (-1, 1):
            draw.line((x + way * a, low, x + way * b, high), fill=tone, width=2)
            draw.line((x + way * a, low, x - way * b, high), fill=tone)
        last = step
    for share, reach in ((0.62, 27), (0.76, 34), (0.9, 24)):
        y = round(foot - tall * share)
        for way in (-1, 1):
            draw.line((x, y - 7, x + way * reach, y), fill=tone, width=2)
            draw.line((x, y + 1, x + way * reach, y), fill=tone)
            draw.line((x + way * reach, y, x + way * reach, y + 8), fill=tone, width=2)


def cables(draw, x, tone, sway=None):
    """The wires of the span from the pylon at `x` to the next, sagging from
    arm to arm, each moved `sway(cable, along)` px down where it is `along`
    of the way across."""
    for arm, (share, reach) in enumerate(((0.62, 27), (0.76, 34), (0.9, 24))):
        y = round(236 - 186 * share) + 8
        for way in (-1, 1):
            cable = arm * 2 + (way > 0)
            points = [
                (
                    x + way * reach + GAP * t / 16,
                    y
                    + 88 * (t / 16) * (1 - t / 16)
                    + (sway(cable, t / 16) if sway else 0),
                )
                for t in range(17)
            ]
            draw.line(points, fill=tone)


def pylons(tone):
    """The line that fed the city. The two spans either side of the pylon
    behind the turbine are left to `shivering`, which moves them."""
    image = Image.fromarray(blank())
    draw = ImageDraw.Draw(image)
    for number in range(-1, 5):
        x = PYLON_X + number * GAP
        pylon(draw, x, 236, 186, tone)
        if number in (1, 2):
            cables(draw, x, tone)
    return np.asarray(image).copy()


def catches(time):
    """What the turbine is doing `time` s into the loop: how far round its
    rotor has gone, in degrees, how far it is thrown off its axle, in pixels,
    and how hard the cables shiver, with the seconds each shiver has gone on.

    Each catch: a shudder that grows, the lurch, quick to start and to stop,
    then the rotor rocking back a little and settling. The cables take the
    blow as the lurch stops and shake it off.
    """
    angle, thrown, shivers = 0.0, (0, 0), []
    beat = 1 if round(time * FPS) % 2 else -1
    for start, turn, back, shiver in CATCHES:
        u = time - start
        if u < 0:
            continue
        if u < SHUDDER_S:
            ramp = u / SHUDDER_S
            angle += beat * (0.6 + 1.4 * ramp)
            thrown = (beat * round(ramp + 0.3), round(ramp * 0.8) * -beat)
            continue
        u -= SHUDDER_S
        if u < LURCH_S:
            w = u / LURCH_S
            angle += turn * (1 - (1 - w) ** 2.5)
            continue
        u -= LURCH_S
        settled = turn - back
        if u < SETTLE_S:
            angle += settled + back * math.exp(-3 * u) * math.cos(math.tau * 1.1 * u)
        else:
            angle += settled
        if u < SHIVER_S:
            shivers.append((shiver * min(1.0, u / 0.12) * math.exp(-1.5 * u), u))
    return angle, thrown, shivers


def shivering():
    """The cables either side of the turbine's pylon taking each catch's blow:
    `FRAMES` frames at `FPS`, still most of the time, each the wires alone.
    Returns the grid and its box."""
    frames = []
    for index in range(FRAMES):
        _, _, shivers = catches(index / FPS)

        def sway(cable, along, shivers=shivers):
            return sum(
                amplitude
                * math.sin(math.pi * along)
                * math.sin(math.tau * 2.2 * u + cable * 1.7 - along * 1.1)
                for amplitude, u in shivers
            )

        image = Image.fromarray(blank())
        draw = ImageDraw.Draw(image)
        # Drawn a span on, so both spans stand inside the tile.
        for number in (0, 1):
            cables(draw, PYLON_X + number * GAP, MIDDLE, sway)
        frames.append(np.asarray(image).copy())
    return laid(frames, 6, -GAP)


def casing(draw):
    """The rotor's housing and its pale face, which stay put."""
    x, y = ROTOR
    draw.ellipse((x - 118, y - 118, x + 118, y + 118), fill=TURBINE)
    draw.ellipse((x - 106, y - 106, x + 106, y + 106), fill="#5A5F69")


def cradle(draw):
    """The shaft and the cradle, going down into nothing, before the rotor."""
    x, y = ROTOR
    draw.polygon(
        ((x - 84, SIZE[1]), (x - 58, y + 92), (x + 58, y + 92), (x + 84, SIZE[1])),
        fill=TURBINE,
    )
    for pipe in (-112, -96, 98):
        draw.rectangle((x + pipe, y + 30, x + pipe + 11, SIZE[1]), fill=TURBINE)


def rotor(draw, angle, thrown):
    """The blades and the hub, turned `angle` degrees and `thrown` px off
    the axle."""
    x, y = ROTOR[0] + thrown[0], ROTOR[1] + thrown[1]
    turned = math.radians(angle)
    dark, mid, pale = TURBINE, "#3B3F48", "#4B505A"
    for blade in range(30):
        if blade in (4, 5, 17):  # thrown, long ago
            continue
        start = blade / 30 * math.tau + turned
        rim = [
            (x + math.cos(start + turn) * far, y + math.sin(start + turn) * far)
            for turn, far in ((0, 34), (0.16, 66), (0.3, 104), (0.43, 104),
                              (0.27, 66), (0.12, 34))
        ]  # fmt: skip
        draw.polygon(rim, fill=mid if blade % 3 else dark)
    for far, tone in ((46, dark), (38, mid), (26, pale), (14, dark)):
        draw.ellipse((x - far, y - far, x + far, y + far), fill=tone)
    for bolt in range(10):
        start = bolt / 10 * math.tau + turned
        bx, by = x + math.cos(start) * 32, y + math.sin(start) * 32
        draw.ellipse((bx - 2, by - 2, bx + 2, by + 2), fill=dark)


def turbine():
    """The landmark: a turbine's housing on its side, half gone, its rotor
    left to `turning`. It stands where a far layer, which barely moves, has
    it whole in most views: drawn clear of the tile's edges, then rolled round
    to `TURBINE_X`."""
    image = Image.fromarray(blank())
    draw = ImageDraw.Draw(image)
    casing(draw)
    cradle(draw)
    return np.roll(np.asarray(image), TURBINE_X - ROTOR[0], axis=1)


def turning():
    """The rotor catching now and then (`catches`): `FRAMES` frames at `FPS`,
    each the blades and the hub alone, behind the cradle. Returns the grid
    and its box."""
    image = Image.fromarray(blank())
    cradle(ImageDraw.Draw(image))
    before = np.asarray(image)[..., 3] > 0
    frames = []
    for index in range(FRAMES):
        angle, thrown, _ = catches(index / FPS)
        image = Image.fromarray(blank())
        rotor(ImageDraw.Draw(image), angle, thrown)
        rgba = np.asarray(image).copy()
        rgba[before] = 0
        frames.append(rgba)
    return laid(frames, 16, TURBINE_X - ROTOR[0])


def laid(frames, columns, shift):
    """The part of the tile `frames` cover, two pixels of air round it for the
    lights' look at their neighbours, laid `columns` to a row; and that box,
    `shift` px on round the tile, as the profile's `region_px`."""
    drawn = np.any([frame[..., 3] > 0 for frame in frames], axis=0)
    rows, across = np.nonzero(drawn.any(axis=1))[0], np.nonzero(drawn.any(axis=0))[0]
    left, top = int(across.min()) - 2, int(rows.min()) - 2
    right, bottom = int(across.max()) + 3, int(rows.max()) + 3
    width, height = right - left, bottom - top
    grid = np.zeros((height * -(-len(frames) // columns), width * columns, 4), np.uint8)
    for index, frame in enumerate(frames):
        row, column = divmod(index, columns)
        grid[
            row * height : (row + 1) * height, column * width : (column + 1) * width
        ] = frame[top:bottom, left:right]
    return grid, ((left + shift) % SIZE[0], top, width, height)


def export(output):
    output = Path(output)
    output.mkdir(parents=True, exist_ok=True)
    wires, wires_box = shivering()
    rotor_frames, rotor_box = turning()
    boxes = {3: wires_box, 5: rotor_box}
    layers = [
        hall(),
        skyline(2, FAR, 0, mirrored=True),
        pylons(MIDDLE),
        wires,
        turbine(),
        rotor_frames,
        skyline(4, NEAR, 46, mirrored=True),
    ]
    preview = Image.new("RGBA", SIZE)
    for index, rgba in enumerate(layers):
        rgba[rgba[..., 3] == 0, :3] = rgb(FAR)
        layer = Image.fromarray(rgba)
        layer.save(output / f"layer-{index + 1}.png", optimize=True)
        if index in boxes:
            left, top, width, height = boxes[index]
            first = np.zeros_like(blank())
            first[top : top + height, :width] = rgba[:height, :width]
            layer = Image.fromarray(np.roll(first, left, axis=1))
            print(
                f"layer-{index + 1}: frames {FRAMES}, fps {FPS}, columns "
                f"{rgba.shape[1] // width}, region_px {{ x: {left}, y: {top}, "
                f"width: {width}, height: {height} }}"
            )
        preview.alpha_composite(layer)
    save_preview(preview, f"backdrop-{Path(output).name}")
