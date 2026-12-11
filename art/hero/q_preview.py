"""Render the hero's moves (`q_moves.py`, drawn with `l_rig.py`) into
target/hero-concepts/q/.


For each clip: `<clip>_sheet.png` (its frames, 128 px cells, the body
anchored as the game draws it, with the hit's flash and the dash's
afterimages baked in) and `<clip>.gif` (4x, an approximation of the game's
bloom, between idle frames). With every clip: `grid.gif`, all of them side by
side, each looping on its own, and `showcase.gif`, the moves played in room 1.
"""

from __future__ import annotations

from pathlib import Path

import numpy as np
from PIL import Image, ImageDraw, ImageFont

from art.pixels import as_pixels
from tinyworld import Style

from .space import space

HERE = Path(__file__).resolve().parent


from .l_rig import draw  # noqa: E402
from .q_moves import CLIPS, FPS, LEAP, TICK, WALL_X, Shown, clip_frames, idle_pose  # noqa: E402
from .q_rig import Fx, ShedFrame, burst, cool, draw_mask  # noqa: E402
from .render import BG, bloom_over, blur, save_gif  # noqa: E402

ROOT = HERE.parents[1]
OUT = ROOT / "target" / "hero-concepts" / "q"
TITLES = {
    "idle": "Idle",
    "punch_1": "Punch 1 - jab",
    "punch_2": "Punch 2 - cross",
    "punch_3": "Punch 3 - kick",
    "dash": "Dash",
    "hit": "Getting hit",
    "jump": "Jump",
    "run": "Run",
    "empowered": "Empowered",
    "wall_jump": "Wall jump",
    "uppercut": "Uppercut",
    "death": "Death",
    "walk": "Walk",
    "grab": "Grab",
    "grab_whiff": "Grab (whiff)",
    "ground_slam": "Ground slam",
    "healing": "Healing",
    "dissolve": "Dissolve",
    "don": "Putting the mask on",
    "fizzle": "A blow thrown bare-faced",
    "ledge_climb": "Ledge climb",
}
# The afterimages, nearest first: a body-only silhouette, solid, darker the
# older it is; the nearest is edged in the threads' red.
GHOST_FILL = [
    np.array(c, dtype=np.uint8)
    for c in ((132, 30, 64), (98, 22, 54), (66, 15, 42), (40, 10, 30))
]
GHOST_EDGE = np.array([206, 44, 74], dtype=np.uint8)
FLASH = np.array([255, 222, 230], dtype=np.float64)


def ghost(pose, t, age):
    """An afterimage of a pose: the bare body's silhouette, in one flat
    colour by how old it is (0 the nearest, edged in the threads' red)."""
    img, _ = as_pixels(draw(pose, t, bare=True).render())
    a = img[..., 3] > 0
    out = np.zeros_like(img)
    out[a, :3] = GHOST_FILL[min(age, len(GHOST_FILL) - 1)]
    out[a, 3] = 255
    if age == 0:
        edge = a & ~(
            np.roll(a, 1, 0) & np.roll(a, -1, 0) & np.roll(a, 1, 1) & np.roll(a, -1, 1)
        )
        out[edge, :3] = GHOST_EDGE
    return out


def burn(img, em, d):
    """The body burning away (in place), `d` of the way: from the feet up,
    in clumps, its edges before its core; the edge still standing burns
    white-hot, cooling to red behind it."""
    a = img[..., 3] > 0
    depth = np.zeros(a.shape)
    cur = a.copy()
    for _ in range(9):
        cur = (
            cur
            & np.roll(cur, 1, 0)
            & np.roll(cur, -1, 0)
            & np.roll(cur, 1, 1)
            & np.roll(cur, -1, 1)
        )
        depth += cur
    yy, xx = np.mgrid[0 : a.shape[0], 0 : a.shape[1]]

    def noise(cell):
        h = np.sin((xx // cell) * 12.9898 + (yy // cell) * 78.233 + cell) * 43758.5453
        return h - np.floor(h)

    # it burns from the feet up, in clumps, the edges before the core
    rows = np.nonzero((a & ~em).any(axis=1))[0]  # the body, not its threads
    top, bottom = (rows.min(), rows.max()) if len(rows) else (0, 1)
    height = np.clip((bottom - yy) / max(1, bottom - top), 0, 1)
    v = noise(3) * 0.2 + noise(1) * 0.04 + depth / 9 * 0.08 + height * 0.68
    edge = d * 1.08
    gone = a & (v < edge)
    band = a & ~gone & (v < edge + 0.1)
    img[gone] = 0
    em[gone] = False
    k = ((v - edge) / 0.1)[band][:, None]
    white, red = np.array([255, 244, 240]), np.array([214, 40, 70])
    img[band, :3] = (white * (1 - k) + red * k).astype(np.uint8)
    em[band] = True


def shift_x(img, dx):
    out = np.zeros_like(img)
    if dx >= 0:
        out[:, dx:] = img[:, : img.shape[1] - dx]
    else:
        out[:, :dx] = img[:, -dx:]
    return out


def over(dst, src):
    a = src[..., 3:4] > 0
    return np.where(a, src, dst)


def render_clip(name):
    return render_frames(clip_frames(name))


def render_frames(frames):
    """[(image, emissive, shown)] for each (pose, t, fx, shown), with what
    is shown on the body itself (flash, shake, afterimages, burning, the
    mask apart) applied."""
    # while the body burns, what flies off it (embers, bursts) is drawn on a
    # layer above, so the burning does not eat it
    raw = [
        as_pixels(
            draw(
                pose,
                t,
                Fx(fx.streaks, [], fx.dust, [], fx.rings) if shown.dissolve else fx,
                masked=shown.face,
                detached_mask=shown.mask is not None,
            ).render()
        )
        for pose, t, fx, shown in frames
    ]
    out = []
    for i, ((img, em), (p, t, _, shown)) in enumerate(zip(raw, frames)):
        img, em = img.copy(), em.copy()
        if shown.dissolve:
            burn(img, em, shown.dissolve)
        if shown.mask is not None or shown.dissolve:
            f = ShedFrame(
                size=space.size,
                style=Style(rim="#9c86ff", rim_strength=0.5, outline="#030207"),
            )
            if shown.mask is not None:
                at, turn, eye = shown.mask
                draw_mask(f, at, t, 0.6 if eye > 0.5 else 0.0, turn, eye)
            if shown.dissolve:
                fx = frames[i][2]
                for b in fx.bursts + fx.glows:
                    burst(f, *b)
                for at_, heat in fx.motes:
                    f.pixels([at_], cool(1 - heat), group="motes")
            mimg, mem = as_pixels(f.render())
            img = over(img, mimg)
            em = np.where(mimg[..., 3] > 0, mem, em)
        if shown.flash:
            body = (img[..., 3] > 0) & ~em
            img[body, :3] = (
                img[body, :3] * (1 - shown.flash) + FLASH * shown.flash
            ).astype(np.uint8)
        if shown.ghosts:
            base = np.zeros_like(img)
            for age, (gp, gt, px) in sorted(
                enumerate(shown.ghosts), key=lambda g: -g[0]
            ):
                base = over(base, shift_x(ghost(gp, gt, age), -int(round(px))))
            img = over(base, img)
        if shown.shake:
            img = shift_x(img, shown.shake)
            em = shift_x(em[..., None].astype(np.uint8), shown.shake)[..., 0] > 0
        out.append((img, em, shown))
    return out


def idle_frames(start, n):
    return [
        (*as_pixels(draw(idle_pose(i), (i % 64) * TICK, Fx()).render()), Shown())
        for i in range(start, start + n)
    ]


TOP = 52  # room above the cell for the jump
STAGE_W = 112


WALL_FILL = np.array([34, 36, 60], dtype=np.float64)
WALL_SEAM = np.array([24, 25, 44], dtype=np.float64)
WALL_TRIM = np.array([56, 150, 92], dtype=np.float64)


def stage(
    img, em, lift, scale, scroll, label=None, slide_x=0.0, wall=False, mirror=False
):
    """A frame on a stage taller than its cell, lifted by its jump height and
    slid sideways by `slide_x` (turned round with `mirror`), over a floor
    line that scrolls by `scroll` px (the body moving); with `wall`, beside
    the wall it slid down, standing at the cell's `WALL_X`."""
    h, w = 128 + TOP, STAGE_W
    x0 = 4 if wall else 8  # a wall-jump stage keeps the wall in view
    if mirror:
        img, em = img[:, ::-1], em[:, ::-1]
    s = np.zeros((h, w, 4), dtype=np.uint8)
    e = np.zeros((h, w), dtype=bool)
    y = TOP - round(lift)
    dx = int(round(slide_x))
    y0, y1 = max(0, y), min(h, y + 128)
    for src, dst in ((img, s), (em, e)):
        part = np.zeros((128, w) + src.shape[2:], dtype=src.dtype)
        lo, hi = max(0, x0 - dx), min(128, x0 - dx + w)
        if hi > lo:
            part[:, lo - (x0 - dx) : hi - (x0 - dx)] = src[:, lo:hi]
        dst[y0:y1] = part[y0 - y : y1 - y]
    bg = np.broadcast_to(BG, (h * scale, w * scale, 3)).copy()
    if wall:
        wx = (WALL_X - x0) * scale
        bg[:, wx + scale :] = WALL_FILL
        for yy in range(0, h * scale, 16 * scale):  # panel seams every 16 px
            bg[yy : yy + scale, wx + scale :] = WALL_SEAM
        bg[:, wx + scale : wx + 2 * scale] = WALL_SEAM
        bg[:, wx : wx + scale] = WALL_TRIM
    fy = (TOP + 127) * scale
    floor = np.array([46, 42, 76], dtype=np.float64)
    off = int(round(scroll * scale)) % (12 * scale)
    for xx in range(-12 * scale, w * scale + 12 * scale, 12 * scale):
        a, b = xx - off, xx - off + 8 * scale
        bg[fy : fy + scale, max(0, a) : max(0, min(w * scale, b))] = floor
    out = bloom_over(s, e, bg, scale)
    if label:
        im = Image.fromarray(out)
        d = ImageDraw.Draw(im)
        try:
            font = ImageFont.load_default(size=11 * scale // 2)
        except TypeError:
            font = ImageFont.load_default()
        d.text((6 * scale // 2, 4 * scale // 2), label, fill=(200, 190, 230), font=font)
        out = np.asarray(im)
    return out


def present(name, clip, length):
    """A clip padded with idle to `length` frames: a short lead-in, the
    move, and idle running on to where the lead-in starts again."""
    if name in ("idle", "run"):
        return [clip[i % len(clip)] for i in range(length)]
    if name == "wall_jump":
        # it begins on the wall; after landing it idles facing away from it
        tail = max(0, length - len(clip))
        turned = Shown(mirror=True, slide_x=-LEAP, wall=True)
        return clip + [(img, em, turned) for img, em, _ in idle_frames(64 - tail, tail)]
    lead = min(4, length - len(clip))
    tail = max(0, length - lead - len(clip))
    if name == "death":  # nothing comes back: the mask lies there
        return idle_frames(0, lead) + clip + [clip[-1]] * tail
    return idle_frames(0, lead) + clip + idle_frames(64 - tail, tail)


def playback(frames, scale, label=None, wall=False):
    out, scroll = [], 0.0
    for img, em, shown in frames:
        scroll += shown.advance
        out.append(
            stage(
                img,
                em,
                shown.lift,
                scale,
                scroll,
                label,
                shown.slide_x,
                wall,
                shown.mirror,
            )
        )
    return out


COLS, ROWS = 4, 3
# How long each tile's loop lasts: the move with as little idle around it as
# fits, every one a divisor of the grid's 192 frames so all of them loop.
TILE_FRAMES = {
    "idle": 64,
    "punch_1": 24,
    "punch_2": 24,
    "punch_3": 32,
    "uppercut": 24,
    "dash": 24,
    "hit": 24,
    "jump": 48,
    "run": 32,
    "empowered": 64,
    "wall_jump": 48,
    "death": 96,
}


def grid(clips):
    """Every clip side by side, four to a row, each looping on its own; the
    whole lasts 192 frames, a whole number of every clip's loop."""
    total = 192
    lengths = TILE_FRAMES
    tiles = []
    for name in CLIPS:
        frames = present(name, clips[name], lengths.get(name, 48))
        tiles.append([frames[i % len(frames)] for i in range(total)])
    scale = 3
    rendered = [
        playback(t, scale, TITLES[n], wall=n == "wall_jump")
        for t, n in zip(tiles, CLIPS)
    ]
    gap = 6
    out = []
    for k in range(total):
        rows = []
        for r in range(ROWS):
            row = []
            for c in range(COLS):
                row.append(rendered[r * COLS + c][k])
                if c < COLS - 1:
                    row.append(np.zeros((row[-1].shape[0], gap, 3), dtype=np.uint8) + 8)
            rows.append(np.concatenate(row, axis=1))
            if r < ROWS - 1:
                rows.append(np.zeros((gap, rows[-1].shape[1], 3), dtype=np.uint8) + 8)
        out.append(np.concatenate(rows, axis=0))
    save_gif(OUT / "grid.gif", out, FPS)
    print(OUT / "grid.gif")


def showcase(clips):
    """The moves played in room 1, at the size they are played, doubled."""
    shot = ROOT / "target" / "room-shots" / "room_001.png"
    room = np.asarray(Image.open(shot).convert("RGB")).astype(np.float64).copy()
    # the shot has the current hero on its spawn: cover it with the backdrop
    room[536:600, 196:246] = room[536:600, 250:300]
    floor_y = 601
    crop = room[floor_y - 190 : floor_y + 20, 60:780]
    ground = 190
    seq = []
    x = 80.0

    def play(frames, dx=None):
        nonlocal x
        for img, em, shown in frames:
            x += shown.advance if dx is None else dx
            seq.append((img, em, x, shown.lift))

    play(idle_frames(0, 20))
    for name, gap in (("punch_1", 6), ("punch_2", 6), ("punch_3", 14)):
        play(clips[name])
        play(idle_frames(40, gap))
    play(clips["dash"])
    play(idle_frames(20, 10))
    play(clips["hit"])
    play(idle_frames(30, 8))
    run = clips["run"]
    play([run[k % len(run)] for k in range(24)])
    play(clips["jump"], dx=2.6)
    play(idle_frames(8, 26))
    out = []
    for img, em, x, lift in seq:
        canvas = crop.copy()
        glow = np.zeros_like(canvas)
        xi = int(round(x)) - 64
        yi = ground - 127 - int(round(lift))
        x0, x1 = max(0, xi), min(canvas.shape[1], xi + 128)
        y0, y1 = max(0, yi), min(canvas.shape[0], yi + 128)
        sub = img[y0 - yi : y1 - yi, x0 - xi : x1 - xi]
        sa = sub[..., 3:4] / 255.0
        canvas[y0:y1, x0:x1] = canvas[y0:y1, x0:x1] * (1 - sa) + sub[..., :3] * sa
        glow[y0:y1, x0:x1] += (
            sub[..., :3] * em[y0 - yi : y1 - yi, x0 - xi : x1 - xi][..., None]
        )
        big = canvas.repeat(2, 0).repeat(2, 1)
        g = glow.repeat(2, 0).repeat(2, 1)
        big = big + blur(g, 4) * 0.8 + blur(g, 12) * 0.5
        out.append(np.clip(big, 0, 255).astype(np.uint8))
    save_gif(OUT / "showcase.gif", out, FPS)
    print(OUT / "showcase.gif")


def preview(names):
    OUT.mkdir(parents=True, exist_ok=True)
    clips = {}
    for name in names:
        frames = render_clip(name)
        clips[name] = frames
        Image.fromarray(np.concatenate([img for img, _, _ in frames], axis=1)).save(
            OUT / f"{name}_sheet.png"
        )
        shown = present(
            name,
            frames,
            {
                "idle": 64,
                "run": 96,
                "jump": 64,
                "empowered": 64,
                "wall_jump": 64,
                "death": 96,
            }.get(name, 48),
        )
        save_gif(OUT / f"{name}.gif", playback(shown, 4, wall=name == "wall_jump"), FPS)
        print(OUT / f"{name}.gif")
    if set(names) == set(CLIPS):
        grid(clips)
        showcase(clips)
