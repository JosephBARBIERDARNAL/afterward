"""Render the hero concepts' idles into target/hero-concepts/.

    uv run --with numpy --with pillow python scripts/hero_concepts/render.py [name...]

For each design: `<name>_sheet.png` (the frames side by side, 128 px cells,
as the game would load them), `<name>.gif` (4x, on the room's dark, with an
approximation of the game's bloom on emissive pixels) and `<name>_still.png`
(its first frame, 6x). With every design: `lineup_<round>.gif` (all side by side) and
`in_room_<round>.gif` (all standing on room 1's floor at the size they are played).
"""

from __future__ import annotations

import importlib
import sys
from pathlib import Path

import numpy as np
from PIL import Image

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[1]
OUT = ROOT / "target" / "hero-concepts"
sys.path.insert(0, str(HERE))

# Each round of concepts; `render.py 2` renders the whole of round 2 with its
# lineup_2.gif and in_room_2.gif.
ROUNDS = {
    "1": ["a_saint", "b_oni", "c_obsidian", "d_psychopomp", "e_monk"],
    "2": ["f_glass_saint", "g_comet", "h_starglass", "i_threadbare", "j_shade"],
    "3": ["k_vermilion", "l_ivory", "m_crimson", "n_glassmask", "o_marble"],
    "4": ["p_currents", "q_shedding", "r_ember", "s_tall", "t_broken"],
    "5": ["u_swarm", "v_shroud", "w_driftash"],
    "6": ["w2_cowl", "w2_mantle", "w2_peak"],
    "7": ["w3_lean", "w3_heroic", "w3_onepiece"],
}
BG = np.array([18, 20, 36], dtype=np.float64)


def blur(a: np.ndarray, r: int) -> np.ndarray:
    """A box blur run three times, near enough a gaussian."""
    out = a.astype(np.float64)
    for _ in range(3):
        for axis in (0, 1):
            pad = [(0, 0)] * out.ndim
            pad[axis] = (r + 1, r)
            c = np.cumsum(np.pad(out, pad, mode="constant"), axis=axis)
            hi = np.take(c, range(2 * r + 1, c.shape[axis]), axis=axis)
            lo = np.take(c, range(0, c.shape[axis] - 2 * r - 1), axis=axis)
            out = (hi - lo) / (2 * r + 1)
    return out


def bloom_over(img: np.ndarray, emissive: np.ndarray, bg: np.ndarray, scale: int):
    """The sprite over `bg` (scaled `scale` times), with a glow round its
    emissive pixels."""
    big = img.repeat(scale, 0).repeat(scale, 1).astype(np.float64)
    em = emissive.repeat(scale, 0).repeat(scale, 1)
    a = big[..., 3:4] / 255.0
    out = bg * (1 - a) + big[..., :3] * a
    glow = blur(big[..., :3] * em[..., None], max(2, scale * 2))
    glow2 = blur(big[..., :3] * em[..., None], max(4, scale * 6))
    out = out + glow * 0.9 + glow2 * 0.55
    return np.clip(out, 0, 255).astype(np.uint8)


def render(name: str):
    mod = importlib.import_module(name)
    frames = []
    for i in range(mod.FRAMES):
        f = mod.frame(i / mod.FRAMES)
        frames.append(f.finish())
    return mod, frames


def render_bare(mod):
    """The idle with the face bare, from a design's `frame_bare(t)`."""
    return [mod.frame_bare(i / mod.FRAMES).finish() for i in range(mod.FRAMES)]


def pair_gif(name, mod, frames, bare):
    """The bare idle beside the masked one, 4x, on the room's dark."""
    both = bare + frames
    y0, y1, x0, x1 = crop_box(both)
    y0, x0 = max(0, y0 - 8), max(0, x0 - 8)
    y1, x1 = min(128, y1 + 2), min(128, x1 + 8)
    scale = 4
    bg = np.broadcast_to(BG, ((y1 - y0) * scale, (x1 - x0) * scale, 3))
    gap = np.broadcast_to(BG, ((y1 - y0) * scale, 8 * scale, 3)).astype(np.uint8)
    out = []
    for (b, be), (m, me) in zip(bare, frames):
        left = bloom_over(b[y0:y1, x0:x1], be[y0:y1, x0:x1], bg, scale)
        right = bloom_over(m[y0:y1, x0:x1], me[y0:y1, x0:x1], bg, scale)
        out.append(np.concatenate([left, gap, right], axis=1))
    save_gif(OUT / f"{name}_pair.gif", out, mod.FPS)
    print(OUT / f"{name}_pair.gif")


def save_gif(path: Path, images: list[np.ndarray], fps: float):
    # each frame gets its own octree palette, undithered: a median cut lumps
    # the few pink pixels of the threads with a room's green floor and
    # averages them into yellow
    pil = [Image.fromarray(im).quantize(colors=255, method=Image.Quantize.FASTOCTREE, dither=Image.Dither.NONE) for im in images]
    pil[0].save(
        path,
        save_all=True,
        append_images=pil[1:],
        duration=round(1000 / fps),
        loop=0,
        disposal=1,
        optimize=False,
    )


def crop_box(frames):
    a = np.zeros((128, 128), dtype=bool)
    for img, _ in frames:
        a |= img[..., 3] > 0
    ys, xs = np.nonzero(a)
    return ys.min(), ys.max() + 1, xs.min(), xs.max() + 1


def main(names):
    OUT.mkdir(parents=True, exist_ok=True)
    rendered = {}
    for name in names:
        mod, frames = render(name)
        rendered[name] = (mod, frames)
        sheet = np.concatenate([img for img, _ in frames], axis=1)
        Image.fromarray(sheet).save(OUT / f"{name}_sheet.png")
        y0, y1, x0, x1 = crop_box(frames)
        y0, x0 = max(0, y0 - 6), max(0, x0 - 6)
        y1, x1 = min(128, y1 + 2), min(128, x1 + 6)
        scale = 4
        bg = np.broadcast_to(BG, ((y1 - y0) * scale, (x1 - x0) * scale, 3))
        gif = [
            bloom_over(img[y0:y1, x0:x1], em[y0:y1, x0:x1], bg, scale)
            for img, em in frames
        ]
        save_gif(OUT / f"{name}.gif", gif, mod.FPS)
        still = bloom_over(
            frames[0][0][y0:y1, x0:x1],
            frames[0][1][y0:y1, x0:x1],
            np.broadcast_to(BG, ((y1 - y0) * 6, (x1 - x0) * 6, 3)),
            6,
        )
        Image.fromarray(still).save(OUT / f"{name}_still.png")
        print(OUT / f"{name}.gif")
        if hasattr(mod, "frame_bare"):
            bare = render_bare(mod)
            Image.fromarray(np.concatenate([img for img, _ in bare], axis=1)).save(
                OUT / f"{name}_bare_sheet.png"
            )
            pair_gif(name, mod, frames, bare)
    for key, designs in ROUNDS.items():
        if set(names) == set(designs):
            lineup(rendered, designs, key)
            in_room(rendered, designs, key)


def lineup(rendered, designs, key):
    """All designs side by side, 3x, each looping its own frames."""
    scale = 3
    cells = []
    n = max(len(f) for _, f in rendered.values())
    for name in designs:
        mod, frames = rendered[name]
        cells.append((mod, frames))
    out = []
    for i in range(n * 2):
        row = []
        for mod, frames in cells:
            # step each design at its own pace against a 24 fps clock
            k = int(i * mod.FPS / 24) % len(frames)
            img, em = frames[k]
            img, em = img[40:128, 14:114], em[40:128, 14:114]
            bg = np.broadcast_to(BG, (img.shape[0] * scale, img.shape[1] * scale, 3))
            row.append(bloom_over(img, em, bg, scale))
        out.append(np.concatenate(row, axis=1))
    save_gif(OUT / f"lineup_{key}.gif", out, 24)
    print(OUT / f"lineup_{key}.gif")


def in_room(rendered, designs, key):
    """All designs on room 1's floor, at the size they are played (the room
    shot draws 65 px to the H, the hero 68), then doubled."""
    shot = ROOT / "target" / "room-shots" / "room_001.png"
    if not shot.exists():
        print("no room shot; run `just shot 1` for in_room.gif")
        return
    room = np.asarray(Image.open(shot).convert("RGB")).astype(np.float64)
    floor_y = 601  # the floor's top in the 1824 px shot
    x_start, width = 120, 640
    crop = room[floor_y - 150 : floor_y + 20, x_start : x_start + width]
    n = max(len(f) for _, f in rendered.values())
    out = []
    for i in range(n * 2):
        canvas = crop.copy()
        glow_layer = np.zeros_like(canvas)
        for j, name in enumerate(designs):
            mod, frames = rendered[name]
            k = int(i * mod.FPS / 24) % len(frames)
            img, em = frames[k]
            x = 70 + j * 120 - 64
            y = 150 - 128
            a = img[..., 3:4] / 255.0
            region = canvas[y : y + 128, x : x + 128]
            canvas[y : y + 128, x : x + 128] = region * (1 - a) + img[..., :3] * a
            glow_layer[y : y + 128, x : x + 128] += img[..., :3] * em[..., None]
        big = canvas.repeat(2, 0).repeat(2, 1)
        g = glow_layer.repeat(2, 0).repeat(2, 1)
        big = big + blur(g, 4) * 0.8 + blur(g, 12) * 0.5
        out.append(np.clip(big, 0, 255).astype(np.uint8))
    save_gif(OUT / f"in_room_{key}.gif", out, 24)
    print(OUT / f"in_room_{key}.gif")


if __name__ == "__main__":
    args = sys.argv[1:] or ["1"]
    main([d for a in args for d in ROUNDS.get(a, [a])])
