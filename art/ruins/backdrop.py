"""Chapter 1's skyline: the city after everyone left, in the early morning.

Reads the pack's `background/city/peach-sunset/` rows and reworks them into
`background/ruins/` at their own 576 x 324. The towers are the pack's, their
tops broken off and their windows dark. The colossus among them is the
chapter's own boss, the Foreman, pixel for pixel, its lights out, walking
slowly through the city: its layer is a grid of the walk's frames, cut to
the part of the tile it covers.

It walks slowly without looking slowed down: short steps, each leg swung at
a giant's pace, then the weight coming down onto it and the machine standing
a while before the next. Its body goes forward in the frames themselves, the
planted foot held still, and the game moves the layer on a stride as each
cycle starts again (`stride_px`), so nothing ever slides.

The bodies are near black, so the picture is built backwards from the usual:
each row is dark slate at its rooflines and dissolves downward into pale
street mist. Skyline stays dark against the dawn, and the part of the view a
fight stands in stays light. Warmth is kept to a low band of sky.
"""

from __future__ import annotations

import math
import random
from pathlib import Path

import numpy as np
from PIL import Image, ImageColor

from art.dunes.backdrop import erode, rooflines
from art.pixels import save_preview

ROOT = Path(__file__).resolve().parents[2]
SOURCE = ROOT / "src/assets/background/city/peach-sunset"
# The colossus's walk: how far a foot reaches either side of the hip, so
# each cycle of two steps takes it 4 * STRIDE px on; the share of a step a
# leg swings for, the rest spent coming down onto it and standing; and the
# frames a cycle is drawn in, how many to a row.
STRIDE = 8
SWING = 0.35
FRAMES = 64
COLUMNS = 8
SIZE = (576, 324)
BAYER = (
    np.array([[0, 8, 2, 10], [12, 4, 14, 6], [3, 11, 1, 9], [15, 7, 13, 5]]) + 0.5
) / 16

SKY = ["#6F97B2", "#86A9BD", "#A3BDC4", "#C6CDC2", "#E4D0B2", "#F0C8A0", "#F3D2AC"]
MIST = "#C9CFC5"
# For each row: the wall's dark and light, how far down the picture its mist
# starts and is full, how thick it gets, and the towers that lost their tops.
ROWS = [
    ("#8DA3AB", "#A6B6B8", 110, 230, 0.85, 2, (6, 18)),
    ("#64808C", "#86999E", 130, 260, 0.82, 4, (8, 28)),
    ("#466170", "#6C848C", 150, 290, 0.78, 4, (12, 36)),
    ("#2F4757", "#526B76", 190, 318, 0.74, 5, (12, 40)),
]
# The rows from this one on stand behind the fighting: their windows are shut
# and their mist laid in fine steps, so neither draws the eye from the bodies.
QUIET = 2
MOSS = ("#4F6B50", "#71884F")


def rgb(colour):
    return np.array(ImageColor.getrgb(colour), dtype=float)


def dither():
    return np.tile(BAYER, (SIZE[1] // 4, SIZE[0] // 4))


def sky():
    """Flat bands from cool to warm, each meeting the next in a dither."""
    rows = np.arange(SIZE[1])[:, None] / 215 * (len(SKY) - 1)
    band = np.clip(np.floor(rows + (dither() - 0.5) * 0.4), 0, len(SKY) - 1)
    colours = np.array([rgb(colour) for colour in SKY])[band.astype(int)]
    ys, xs = np.mgrid[0 : SIZE[1], 0 : SIZE[0]]
    # The sun, low and veiled: two steps of light round a pale disc.
    far = np.hypot(xs - 392, ys - 132)
    for radius, colour, amount in (
        (88, "#F3DDBB", 0.35),
        (52, "#F7E5C6", 0.5),
        (19, "#FFF6DF", 1),
    ):
        inside = far + (dither() - 0.5) * (18 if radius > 20 else 0) < radius
        colours[inside] += (rgb(colour) - colours[inside]) * amount
    return Image.fromarray(colours.round().astype(np.uint8)).convert("RGBA")


def misted(rgba, start, full, thickness, steps=6):
    """Lay the mist over a row in dithered `steps`, thicker further down."""
    rows = np.arange(SIZE[1])[:, None]
    depth = np.clip((rows - start) / (full - start), 0, 1) * steps
    step = (
        np.clip(np.floor(depth + 0.5 + (dither() - 0.5) * 0.4), 0, steps)
        / steps
        * thickness
    )
    colours = rgba[..., :3].astype(float)
    colours += (rgb(MIST) - colours) * step[..., None]
    rgba[..., :3] = colours.round().astype(np.uint8)


def overgrow(rgba, seed):
    """Moss along some rooflines, and ivy let down the walls under it."""
    rng = random.Random(seed)
    tops = rooflines(rgba[..., 3] > 0)
    x = 0
    while x < SIZE[0]:
        width = rng.randrange(8, 30)
        if rng.random() < 0.45:
            for column in range(x, min(SIZE[0], x + width)):
                top = int(tops[column])
                for y in range(top, min(SIZE[1], top + rng.choice((1, 2, 2, 3, 5, 9)))):
                    rgba[y, column, :3] = rgb(MOSS[y - top < 1])
        x += width + rng.randrange(6, 34)


def shut_windows(rgba, colour):
    """Fill the holes the pack leaves for windows (the clear pixels the sky
    cannot reach from the top or the sides) with a muted wall tone, so the
    paler rows behind stop shining through them."""
    clear = rgba[..., 3] == 0
    open_ = np.zeros_like(clear)
    open_[0], open_[:, 0], open_[:, -1] = clear[0], clear[:, 0], clear[:, -1]
    while True:
        grown = np.pad(open_, 1)
        grown = grown[:-2, 1:-1] | grown[2:, 1:-1] | grown[1:-1, :-2] | grown[1:-1, 2:]
        grown = (grown | open_) & clear
        if (grown == open_).all():
            break
        open_ = grown
    holes = clear & ~open_
    rgba[holes, :3] = colour.round().astype(np.uint8)
    rgba[holes, 3] = 255


def tower_row(index):
    dark, light, start, full, thickness, broken, depth = ROWS[index]
    source = Image.open(SOURCE / f"layer-{index + 2}.png").convert("RGBA")
    rgba = np.asarray(source).copy()
    rgba[..., 3] = np.where(rgba[..., 3] > 127, 255, 0)
    value = rgba[..., :3] @ np.array([0.3, 0.59, 0.11])
    solid = rgba[..., 3] > 0
    tones = np.unique(value[solid])
    # The pack lights its windows brightest. Here they are the darkest holes.
    spread = (value - tones[0]) / max(1.0, tones[-1] - tones[0])
    walls = (
        rgb(dark) + (rgb(light) - rgb(dark)) * np.clip(spread * 1.3, 0, 1)[..., None]
    )
    quiet = index >= QUIET
    if quiet:
        walls[spread > 0.72] = rgb(dark) + (rgb(light) - rgb(dark)) * 0.35
    else:
        walls[spread > 0.72] = rgb(dark) * 0.82
    rgba[..., :3] = walls.round().astype(np.uint8)
    erode(rgba, broken, depth, 40 + index)
    if quiet:
        shut_windows(rgba, rgb(dark) + (rgb(light) - rgb(dark)) * 0.6)
    if index:
        overgrow(rgba, 60 + index)
    misted(rgba, start, full, thickness, 16 if quiet else 6)
    return rgba


def heavy_step(time):
    """The colossus's pose `time` of the way through a cycle of two steps, and
    how far on its body has gone, in pixels.

    Each step: a leg swings through in the first `SWING` of it, the other
    sliding back under the body as it goes; then the foot comes down, the
    body sinks onto it and rises, and the arms swing on a moment longer.
    """
    from art.foreman import d_moves

    G = d_moves.G
    half, u = divmod(time * 2, 1.0)
    moving = d_moves.ease("inout", u / SWING)
    arms = d_moves.ease("inout", (u - 0.06) / (SWING + 0.12))
    phase = (half + moving) / 2
    arm_phase = (half + arms) / 2
    # The thud: down quickly as the foot lands, back up slowly.
    landed = max(0.0, (u - SWING * 0.85) / (1 - SWING * 0.85))
    sink = 3.0 * min(1.0, landed * 8) * (1 - landed) ** 2
    bob = -1.5 * math.cos(math.tau * 2 * phase) + sink
    rock = 1.2 * math.sin(math.tau * phase)
    swing = math.sin(math.tau * arm_phase)

    def step(leg, hip_x):
        """A foot's ankle and knee: bearing weight in the first half of the
        cycle, sliding back, and swung through the second."""
        if leg < 0.5:
            ankle = (hip_x + STRIDE - 4 * STRIDE * leg, 210.0)
            lift = 0.0
        else:
            w = (leg - 0.5) / 0.5
            lift = math.sin(math.pi * w)
            ankle = (hip_x - STRIDE + 2 * STRIDE * w, 210.0 - 9 * lift)
        knee = ((hip_x + ankle[0]) / 2 + 5 + 4 * lift, 210.0 - 26 - 3 * lift)
        return ankle, knee

    n_ankle, n_knee = step(phase, 110.0)
    f_ankle, f_knee = step((phase + 0.5) % 1.0, 88.0)
    pose = d_moves.pose(
        hips=(G.hips[0] + rock * 0.5, G.hips[1] + bob),
        core=(G.core[0] + rock, G.core[1] + bob),
        head=(G.head[0] + rock * 1.4, G.head[1] + bob * 1.1),
        n_ankle=n_ankle,
        n_knee=n_knee,
        f_ankle=f_ankle,
        f_knee=f_knee,
        n_elbow=(G.n_elbow[0] - 3 * swing, G.n_elbow[1] + bob),
        n_wrist=(G.n_wrist[0] - 7 * swing, G.n_wrist[1] + bob * 1.2),
        f_elbow=(G.f_elbow[0] + 3 * swing, G.f_elbow[1] + bob),
        f_wrist=(G.f_wrist[0] + 7 * swing, G.f_wrist[1] + bob * 1.2),
        charge=0.5,
    )
    return pose, round(4 * STRIDE * phase)


def colossus_frame(cell, bounds, onward):
    """One frame of the machine, its lights out, cut to `bounds` of its cell
    and moved `onward` px."""
    pixels = np.asarray(cell).copy()
    solid = pixels[..., 3] > 127
    body = np.zeros_like(solid)
    body[solid.shape[0] * 2 // 3] = solid[solid.shape[0] * 2 // 3]
    while True:
        grown = np.pad(body, 1)
        grown = grown[:-2, 1:-1] | grown[2:, 1:-1] | grown[1:-1, :-2] | grown[1:-1, 2:]
        grown = (grown | body) & solid
        if (grown == body).all():
            break
        body = grown
    pixels[~body, 3] = 0
    pixels = np.asarray(Image.fromarray(pixels).crop(bounds)).copy()
    solid = pixels[..., 3] > 127
    value = pixels[..., :3] @ np.array([0.3, 0.59, 0.11]) / 255
    steps = np.floor(np.clip(value * 1.5, 0, 0.99) * 4) / 4
    pixels[..., :3] = (
        rgb("#3F5966") + (rgb("#7C9298") - rgb("#3F5966")) * steps[..., None]
    )
    pixels[..., 3] = np.where(solid, 255, 0)
    layer = Image.new("RGBA", SIZE)
    layer.paste(Image.fromarray(pixels), (236, 236 - pixels.shape[0]))
    rgba = np.asarray(layer).copy()
    # Grown where it stands, then carried on with it, so the moss goes along.
    overgrow(rgba, 7)
    rgba = np.roll(rgba, onward, axis=1)
    misted(rgba, 130, 270, 0.85)
    return rgba


def colossus():
    """The machine walking between two rows with its lights out, slowly.

    Drawn on the Foreman's rig in `heavy_step`'s walk, `FRAMES` frames a
    cycle. Every frame is cut to the same box so the body keeps its place,
    then carried on as far as its planted foot holds it to, and only the part
    of the tile it covers is kept, the frames laid `COLUMNS` to a row: the
    profile's `animation` gives that box as `region_px`. Returns the grid
    and that box.
    """
    from art.foreman import d_export, d_rig
    from art.pixels import as_pixels

    cells, onwards = [], []
    for index in range(FRAMES):
        pose, onward = heavy_step(index / FRAMES)
        img, _ = as_pixels(d_rig.draw(pose, 0.0, d_rig.Fx()).render())
        cells.append(Image.fromarray(d_export.shift_x(img, d_export.CENTRE_SHIFT)))
        onwards.append(onward)
    boxes = [box for cell in cells if (box := cell.getbbox())]
    bounds = (
        min(box[0] for box in boxes),
        min(box[1] for box in boxes),
        max(box[2] for box in boxes),
        max(box[3] for box in boxes),
    )
    frames = [
        colossus_frame(cell, bounds, onward) for cell, onward in zip(cells, onwards)
    ]
    drawn = np.any([frame[..., 3] > 0 for frame in frames], axis=0)
    rows, columns = np.nonzero(drawn.any(axis=1))[0], np.nonzero(drawn.any(axis=0))[0]
    # Two pixels of air round it, for the lights' look at their neighbours.
    left, top = int(columns.min()) - 2, int(rows.min()) - 2
    right, bottom = int(columns.max()) + 3, int(rows.max()) + 3
    width, height = right - left, bottom - top
    grid = np.zeros((height * -(-FRAMES // COLUMNS), width * COLUMNS, 4), np.uint8)
    for index, frame in enumerate(frames):
        row, column = divmod(index, COLUMNS)
        grid[
            row * height : (row + 1) * height, column * width : (column + 1) * width
        ] = frame[top:bottom, left:right]
    return grid, (left, top, width, height)


def export(output):
    output.mkdir(parents=True, exist_ok=True)
    walking, (left, top, width, height) = colossus()
    layers = [np.asarray(sky()), tower_row(0), tower_row(1), walking]
    layers += [tower_row(2), tower_row(3)]
    preview = Image.new("RGBA", SIZE)
    for number, rgba in enumerate(layers, start=1):
        layer = Image.fromarray(rgba)
        layer.save(output / f"layer-{number}.png", optimize=True)
        if rgba is walking:
            first = Image.new("RGBA", SIZE)
            first.paste(layer.crop((0, 0, width, height)), (left, top))
            layer = first
        preview.alpha_composite(layer)
    print(
        f"colossus: frames {FRAMES}, columns {COLUMNS}, stride_px {4 * STRIDE}, "
        f"region_px {{ x: {left}, y: {top}, width: {width}, height: {height} }}"
    )
    save_preview(preview, f"backdrop-{Path(output).name}")
