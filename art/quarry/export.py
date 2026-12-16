"""Render the Quarry bodies' sheets for the game, from their rigs.


Writes one sheet per clip into `src/assets/enemies/<type>/<clip>.png` — a row
of cells, the body standing on the middle of each — and prints the lines
`src/game/assets/quarry_sheets.rs` and `enemies/enemy_types.yaml` must give.

Every clip is authored at the pace it is played, so a frame of the source is
a frame of the sheet: no resampling. A looping clip's frames are its phase
over `[0, 1)`, so the last one is never the first again and none is dropped.

Two things are worked out over all of a body's clips at once, because the
game reads them off the idle sheet and never looks again when the clip
changes: the rows kept, and `bottom_padding_px`. A clip's cell is only as
wide as that clip needs, since the sprite is anchored on the middle of its
frame, but every clip of a body keeps the same height.
"""

from __future__ import annotations

import importlib
from pathlib import Path

import numpy as np
from PIL import Image, ImageDraw

from art.pixels import as_pixels
from tinyworld import Canvas, Style

from . import palette
from .palette import OUTLINE, PX_PER_H, RIM, STONE, lit, vein
from .parts import mass, shard
from .space import space

ROOT = Path(__file__).resolve().parents[2]
ASSETS = ROOT / "src" / "assets" / "enemies"
EFFECTS = ROOT / "src" / "assets" / "effects" / "quarry"
# Which rig draws which of the chapter's enemy types.
TYPES = {
    "a_knapper": "knapper",
    "b_anvil": "anvil",
    "c_geode": "geode",
    "d_splinter": "splinter",
    "e_lode": "lode",
}
# A world unit is 48 px and the art is drawn at the hero's 68, so a source
# pixel is drawn at this many world units.
SCALE = 48.0 / PX_PER_H


def export(names, vein_name="cobalt", output=ASSETS):
    palette.use_vein(vein_name)
    # A stronger type is the same sheets in another vein, under a name of
    # its own: `ember_knapper` beside `knapper`, as chapter 1 and 2 put
    # `dark_blade_unit` beside `blade_unit`.
    prefix = "" if vein_name == "cobalt" else f"{vein_name}_"
    for name in names:
        # A boss has no stronger type: a chapter fights it once, and the
        # thing a variant is for — telling two of the same body apart in one
        # room — never comes up.
        if prefix and name == "e_lode":
            continue
        mod = importlib.import_module("." + name, __package__)
        type_id = prefix + TYPES[name]
        palette.use_cell(mod.CELL)
        shots = {
            clip: [as_pixels(mod.draw(mod.pose_at(clip, i)).render()) for i in range(n)]
            for clip, (n, _, _) in mod.CLIPS.items()
        }
        ink = np.zeros((mod.CELL, mod.CELL), dtype=bool)
        for frames in shots.values():
            for img, _ in frames:
                ink |= img[..., 3] > 0
        rows = np.nonzero(ink.any(axis=1))[0]
        floor_row = int(round(mod.FLOOR))
        top, bottom = int(rows.min()), max(0, floor_row - int(rows.max()))
        out = output / type_id
        out.mkdir(parents=True, exist_ok=True)
        mid = int(round(mod.MID))
        lines = []
        for clip, frames in shots.items():
            cols = np.zeros(mod.CELL, dtype=bool)
            for img, _ in frames:
                cols |= (img[..., 3] > 0).any(axis=0)
            used = np.nonzero(cols)[0]
            half = max(mid - int(used.min()), int(used.max()) + 1 - mid) + 2
            if half > min(mid, mod.CELL - mid):
                raise SystemExit(
                    f"{name}/{clip}: the frame is anchored on the middle of the cell, so "
                    f"it has to reach {half} px either side of MID={mid}, which a "
                    f"{mod.CELL} px cell cannot do. Put MID at the cell's centre and grow "
                    f"CELL to at least {2 * half}: ink runs from x={int(used.min())} to "
                    f"x={int(used.max())}."
                )
            cut = (slice(top, floor_row + 1), slice(mid - half, mid + half))
            sheet = np.concatenate([img[cut] for img, _ in frames], axis=1)
            Image.fromarray(sheet).save(out / f"{clip}.png")
            n, fps, _ = mod.CLIPS[clip]
            lines.append(f'                ("{clip}", {2 * half}, {n}, {fps:g}),')
            if 2 * half * n > 16384:
                print(
                    f"    WARNING: {clip} is {2 * half * n} px wide; a GPU may refuse it"
                )
        hx, hy, hs = mod.HEAD_PX
        idle_half = Image.open(out / "idle.png").width // mod.CLIPS["idle"][0] // 2
        print(f"--- {type_id} ({mod.TITLE}, {mod.HEIGHT_H} H, cell {mod.CELL}) ---")
        print("quarry_sheets.rs:")
        print(f"            {floor_row + 1 - top},")
        print("\n".join(lines))
        print("enemy_types.yaml:")
        print(
            f"    sprite: {{ scale: {SCALE:.7f}, top_padding_px: 0, "
            f"bottom_padding_px: {bottom}, origin_above_feet_px: "
            f"{round((floor_row - top - bottom) / 2)} }}"
        )
        print(
            f"    head_px: {{ x: {hx - (mid - idle_half)}, y: {hy - top}, size: {hs} }}"
        )
        print()


def shot_sheets(vein_name="cobalt", output=EFFECTS):
    """The Geode's shot and what is left of it, cut from the same crystal as
    the bodies. A chapter that throws another chapter's bolt reads as a
    chapter that borrowed one."""
    palette.use_vein(vein_name)
    stem = "quarry_shard" if vein_name == "cobalt" else f"{vein_name}_shard"
    output.mkdir(parents=True, exist_ok=True)
    # The shard in flight: it turns a whole way over the loop, so the sheet
    # can be played at any speed without a hitch at the wrap.
    side, frames = 24, 12
    palette.use_cell(side)
    row = []
    for i in range(frames):
        f = Canvas(
            size=space.size, style=Style(rim=RIM, rim_strength=0.0, outline=OUTLINE)
        )
        a = 2.0 * np.pi * i / frames
        # Drawn from the middle outward both ways, so the thing spins about
        # its own waist rather than about its root.
        mid = side / 2.0
        base = (mid - 7.0 * np.cos(a), mid - 7.0 * np.sin(a))
        shard(f, base, float(a), 14.0, 3.4, mat=vein(), group="shot", seat=False)
        f.ellipse((mid, mid), (2.2, 2.2), lit(1.0), group="core")
        row.append(as_pixels(f.render())[0])
    Image.fromarray(np.concatenate(row, axis=1)).save(output / f"{stem}.png")

    # And the break: four chips thrown out of where it landed, shrinking.
    side, frames = 28, 8
    palette.use_cell(side)
    row = []
    for i in range(frames):
        f = Canvas(
            size=space.size, style=Style(rim=RIM, rim_strength=0.0, outline=OUTLINE)
        )
        k = i / (frames - 1)
        mid = side / 2.0
        if k < 1.0:
            for j in range(5):
                a = 2.0 * np.pi * (j / 5 + 0.07)
                reach = 2.0 + 9.0 * k
                shard(
                    f,
                    (mid + reach * np.cos(a), mid + reach * np.sin(a)),
                    float(a),
                    6.0 * (1.0 - k),
                    2.0 * (1.0 - k),
                    mat=vein(),
                    group=f"chip{j}",
                    seat=False,
                )
            if k < 0.5:
                f.ellipse(
                    (mid, mid),
                    (4.0 * (1 - 2 * k), 4.0 * (1 - 2 * k)),
                    lit(1.0),
                    group="flash",
                )
        row.append(as_pixels(f.render())[0])
    Image.fromarray(np.concatenate(row, axis=1)).save(output / f"{stem}_burst.png")
    print(f"--- the shot, {vein_name} ---")
    print("quarry_sheets.rs:")
    print(f'    ("{stem}", "effects/quarry/{stem}.png", 24, 12),')
    print(f'    ("{stem}_burst", "effects/quarry/{stem}_burst.png", 28, 8),')


def shrapnel_sheets(vein_name="cobalt", output=EFFECTS):
    """The Knapper's shrapnel: a flake of black stone knapped off the floor
    with a sliver of the vein along its edge, turning end over end. The
    game stops it on whatever frame it strikes a floor or a wall on, so
    every frame is a flake worth seeing stuck in a face."""
    palette.use_vein(vein_name)
    stem = "quarry_shrapnel" if vein_name == "cobalt" else f"{vein_name}_shrapnel"
    output.mkdir(parents=True, exist_ok=True)
    side, frames = 20, 8
    palette.use_cell(side)
    row = []
    for i in range(frames):
        f = Canvas(
            size=space.size, style=Style(rim=RIM, rim_strength=0.0, outline=OUTLINE)
        )
        a = 2.0 * np.pi * i / frames
        mid = side / 2.0
        ca, sa = float(np.cos(a)), float(np.sin(a))
        # A wedge of stone, long and thin, its broad end leading.
        flake = space.geometry.poly(
            [
                (mid + 7.0 * ca, mid + 7.0 * sa),
                (mid - 2.0 * ca - 3.2 * sa, mid - 2.0 * sa + 3.2 * ca),
                (mid - 7.0 * ca, mid - 7.0 * sa),
                (mid - 1.0 * ca + 2.4 * sa, mid - 1.0 * sa - 2.4 * ca),
            ],
            bulge=0.2,
        )
        f.draw(flake, STONE, group="flake")
        # The vein it was knapped off, along the edge: the part that cuts.
        shard(
            f,
            (mid - 5.0 * ca, mid - 5.0 * sa),
            float(a),
            11.0,
            1.6,
            mat=lit(0.8),
            group="edge",
            seat=False,
        )
        row.append(as_pixels(f.render())[0])
    Image.fromarray(np.concatenate(row, axis=1)).save(output / f"{stem}.png")
    print(f"--- the shrapnel, {vein_name} ---")
    print(f'    ("{stem}", "effects/quarry/{stem}.png", {side}, {frames}),')


def rockfall_sheets(output=EFFECTS):
    """What the Anvil's slam shakes loose from the ceiling: grit trickling
    down over the spot first, then a block of quarry stone tumbling onto it,
    then the block breaking on the floor. Plain stone, no vein: it is the
    quarry coming down, not a golem's doing, so the ember Anvil brings down
    the same rock as the blue one."""
    palette.use_vein("cobalt")
    output.mkdir(parents=True, exist_ok=True)

    # The block, turning a quarter over the loop: a quarry block is
    # square enough that a quarter turn wraps.
    side, frames = 28, 8
    palette.use_cell(side)
    row = []
    for i in range(frames):
        f = Canvas(
            size=space.size, style=Style(rim=RIM, rim_strength=0.3, outline=OUTLINE)
        )
        rot = 0.5 * np.pi * i / frames
        mid = side / 2.0
        mass(f, (mid, mid), 11.0, 9.5, rot=float(rot), seed=41, group="block", cuts=3)
        row.append(as_pixels(f.render())[0])
    Image.fromarray(np.concatenate(row, axis=1)).save(output / "quarry_rock.png")

    # The break: chunks thrown out sideways and up from the floor, falling
    # back, and a puff of the pit's pale dust under them.
    width, height, frames = 40, 28, 8
    palette.use_cell(width)
    row = []
    for i in range(frames):
        f = Canvas(
            size=space.size, style=Style(rim=RIM, rim_strength=0.3, outline=OUTLINE)
        )
        k = i / (frames - 1)
        floor = width - 2.0
        if k < 1.0:
            for j, (spread, lift, size) in enumerate(
                [(-1.0, 1.0, 4.5), (1.0, 0.9, 4.0), (-0.45, 1.5, 3.2), (0.5, 1.4, 3.5)]
            ):
                x = width / 2.0 + spread * 15.0 * k
                y = floor - size - 18.0 * lift * k + 22.0 * k * k
                r = size * (1.0 - 0.45 * k)
                mass(
                    f,
                    (x, min(y, floor - r)),
                    r,
                    r * 0.8,
                    rot=float(spread * 3 * k),
                    seed=50 + j,
                    group=f"chunk{j}",
                    cuts=2,
                )
        frame = as_pixels(f.render())[0][width - height :]
        dust = Image.new("RGBA", (width, height))
        draw = ImageDraw.Draw(dust)
        puff = 1.0 - k
        if puff > 0:
            rx, ry = 6 + 13 * k, 2 + 4 * k
            cx, cy = width / 2, height - 2 - ry
            draw.ellipse(
                (round(cx - rx), round(cy - ry), round(cx + rx), round(cy + ry)),
                fill=(196, 200, 202, round(150 * puff)),
            )
        row.append(np.asarray(Image.alpha_composite(dust, Image.fromarray(frame))))
    Image.fromarray(np.concatenate(row, axis=1)).save(output / "quarry_rock_burst.png")

    # The warning: grit trickling down a column onto the spot, thicker as
    # the block comes, and a pale ring of it gathering on the floor. Drawn
    # tall, so the column reads from across the room.
    width, height, frames = 24, 64, 12
    row = []
    rng = np.random.default_rng(7)
    grains = [
        (float(rng.uniform(-5, 5)), float(rng.uniform(0, 1)), int(rng.integers(1, 3)))
        for _ in range(40)
    ]
    for i in range(frames):
        k = (i + 1) / frames
        layer = Image.new("RGBA", (width, height))
        draw = ImageDraw.Draw(layer)
        shown = round(len(grains) * (0.25 + 0.75 * k))
        for g, (dx, phase, size) in enumerate(grains[:shown]):
            y = round(((phase + 0.37 * i) % 1.0) * (height - 6))
            x = round(width / 2 + dx * (0.6 + 0.4 * k))
            shade = (224, 220, 208) if g % 3 else (139, 149, 161)
            draw.rectangle((x, y, x + size - 1, y + size), fill=(*shade, 230))
        rx = round(3 + 7 * k)
        draw.rectangle(
            (width // 2 - rx, height - 3, width // 2 + rx - 1, height - 1),
            fill=(224, 220, 208, round(140 + 100 * k)),
        )
        draw.rectangle(
            (width // 2 - rx + 2, height - 4, width // 2 + rx - 3, height - 4),
            fill=(224, 220, 208, round(90 + 100 * k)),
        )
        row.append(np.asarray(layer))
    Image.fromarray(np.concatenate(row, axis=1)).save(output / "quarry_rock_mark.png")
    print("--- the rockfall ---")
    print('    ("quarry_rock", "effects/quarry/quarry_rock.png", 28, 28, 8),')
    print(
        '    ("quarry_rock_burst", "effects/quarry/quarry_rock_burst.png", 40, 28, 8),'
    )
    print(
        '    ("quarry_rock_mark", "effects/quarry/quarry_rock_mark.png", 24, 64, 12),'
    )


def fuse_sheet(output=EFFECTS):
    """What an ember golem leaves where it falls while its seam burns down:
    the blast's reach drawn as a ring of embers at the sheet's edge, the
    game sizing the sheet to the blast, and a second ring swelling out from
    the middle to meet it over the fuse. When the two meet it goes off."""
    output.mkdir(parents=True, exist_ok=True)
    low, mid, high, top = (
        tuple(int(c[i : i + 2], 16) for i in (1, 3, 5)) for c in palette.VEINS["ember"]
    )
    side, frames = 64, 16
    row = []
    centre = (side - 1) / 2.0
    ys, xs = np.mgrid[0:side, 0:side]
    distance = np.hypot(xs - centre, ys - centre)
    angle = np.arctan2(ys - centre, xs - centre)
    for i in range(frames):
        k = i / (frames - 1)
        pixels = np.zeros((side, side, 4), dtype=np.uint8)
        # A faint glow over the whole of the reach, warming as it comes.
        inside = distance <= centre
        pixels[inside] = (*low, round(24 + 40 * k))
        # The edge: dashes of ember, so it reads as a reach and not a disc.
        edge = (np.abs(distance - (centre - 1)) <= 1.0) & (
            np.mod(angle * 12 / np.pi, 2.0) < 1.4
        )
        pixels[edge] = (*high, 255)
        # The swelling ring, hotter the nearer it comes.
        radius = 3 + (centre - 4) * k
        swell = np.abs(distance - radius) <= 1.0
        pixels[swell] = (*(top if k > 0.6 else mid), 255)
        row.append(pixels)
    Image.fromarray(np.concatenate(row, axis=1)).save(output / "ember_fuse.png")
    print("--- the fuse ---")
    print('    ("ember_fuse", "effects/quarry/ember_fuse.png", 64, 64, 16),')
