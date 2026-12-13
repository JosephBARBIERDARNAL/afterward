"""The smoke bloom, the item a cleared room's bonus is taken from: a heavy bud
of the hero's smoke round a crimson light, on a stem of twisted threads.

`idle` is its loop, the petals breathing; `opening` is its taking, where they
unfurl ring by ring until the flower bursts at `BURST`, all gone by the last
frame. Its petals are little curved surfaces turned in space, then drawn on
whole pixels. `room_flow.bonus_pickup` of `config/gameplay.yaml` plays both.
"""

import math
from pathlib import Path

import numpy as np
from PIL import Image

IDLE_FRAMES = 24
OPEN_FRAMES = 16
BURST = 11
W, H = 96, 128
TAU = math.tau
YY, XX = np.mgrid[0:H, 0:W].astype(float)


def hx(s):
    """A `#rrggbb` colour as an opaque pixel."""
    return np.array([int(s[i : i + 2], 16) for i in (1, 3, 5)] + [255], np.uint8)


LINE = hx("#050309")
SKIN = np.array(
    [hx(c) for c in ("#0d0917", "#171027", "#211a3a", "#2d2350", "#3f3166", "#564689")]
)
LIT = np.array(
    [hx(c) for c in ("#2c1230", "#4a1740", "#741c42", "#a52546", "#d63c56", "#f58496")]
)
TRAIL = [
    hx(c) for c in ("#ffffff", "#ffe4e8", "#ffa8b4", "#f06478", "#c8304c", "#8a1e44")
]
FLECK = [hx(c) for c in ("#30274a", "#3d3260", "#1c1630")]
TILT = math.radians(27)
# Each ring of petals: count, first bearing, length, half width, then the
# base's and the tip's lean off upright, shut and open.
RINGS = (
    (5, 90, 44, 18, (78, -44), (72, 126)),
    (5, 54, 46, 16, (66, -42), (50, 84)),
    (4, 45, 37, 12, (50, -32), (28, 44)),
)


def smooth(a, b, x):
    k = min(1.0, max(0.0, (x - a) / (b - a)))
    return k * k * (3 - 2 * k)


def dot(px, x, y, c):
    x, y = round(x), round(y)
    if 0 <= x < W and 0 <= y < H:
        px[y, x] = c


def line(px, pts, col):
    """A 1 px line; `col(u)` colours it, None skips."""
    n = len(pts) - 1
    for i in range(n):
        (ax, ay), (bx, by) = pts[i], pts[i + 1]
        s = int(max(abs(bx - ax), abs(by - ay))) + 1
        for j in range(s):
            c = col((i + j / s) / n)
            if c is not None:
                dot(px, ax + (bx - ax) * j / s, ay + (by - ay) * j / s, c)


def around(mask):
    e = np.zeros_like(mask)
    e[1:] |= mask[:-1]
    e[:-1] |= mask[1:]
    e[:, 1:] |= mask[:, :-1]
    e[:, :-1] |= mask[:, 1:]
    return e & ~mask


U, V = np.meshgrid(np.linspace(0.0, 1, 150), np.linspace(-1, 1, 121), indexing="ij")


def petal(phi, length, width, lean0, lean1):
    """A petal's surface: x right, z up, d toward the viewer."""
    u = U[:, 0]
    th = np.radians(lean0 + (lean1 - lean0) * u**0.85)
    r = 2 + np.cumsum(np.sin(th)) * length / len(u)
    z = np.cumsum(np.cos(th)) * length / len(u)
    w = width * np.sin(math.pi * np.clip(u, 0, 1) ** 0.72) ** 0.62 + 2.5 * (1 - u)
    turn = V * np.minimum(w / np.maximum(np.abs(r), 11), 1.15)[:, None]
    a = phi + turn
    R = r[:, None] * (1 + 0.06 * V**2)
    return R * np.cos(a), np.repeat(z[:, None], V.shape[1], 1), R * np.sin(a)


def flower(px, base, nod, opened, power, veins, shake=0.0):
    """The petals over `px`. Returns where its light stands and the tips."""
    cn, sn = math.cos(nod), math.sin(nod)
    ct, st = math.cos(TILT), math.sin(TILT)

    def project(x, z, d):
        sx, sy = x, -(z * ct) + d * st
        return base[0] + sx * cn - sy * sn, base[1] + sx * sn + sy * cn, d * ct + z * st

    heart = 27 - 5 * opened[2]
    core = project(0, heart, 0)
    depth = np.full(H * W, -1e9)
    ident = np.full(H * W, -1)
    color = np.zeros((H * W, 4), np.uint8)
    tips = []
    k = 0
    for ring, (n, first, length, width, shut, wide) in enumerate(RINGS):
        o = opened[ring]
        for i in range(n):
            phi = math.radians(first) + TAU * i / n + 0.05 * math.sin(i * 2.4 + ring)
            x, z, d = petal(
                phi,
                length * (1 + 0.05 * math.sin(i * 3.1 + ring * 2)),
                width,
                shut[0] + (wide[0] - shut[0]) * o,
                shut[1] + (wide[1] - shut[1]) * o + 5 * math.sin(i * 2.7 + ring),
            )
            du = [np.gradient(q, axis=0) for q in (x, z, d)]
            dv = [np.gradient(q, axis=1) for q in (x, z, d)]
            nx = du[1] * dv[2] - du[2] * dv[1]
            nz = du[2] * dv[0] - du[0] * dv[2]
            nd = du[0] * dv[1] - du[1] * dv[0]
            m = np.sqrt(nx**2 + nz**2 + nd**2) + 1e-9
            nx, nz, nd = nx / m, nz / m, nd / m
            sx, sy, sd = project(x, z, d)
            # which face is seen: the inner one looks at the light
            see = np.sign(nd * ct + nz * st)
            nx, nz, nd = nx * see, nz * see, nd * see
            lx, lz, ld = -x, heart - z, -d
            dist = np.sqrt(lx**2 + lz**2 + ld**2) + 1e-6
            warm = (nx * lx + nz * lz + nd * ld) / dist
            inner = warm > 0.02
            cool = np.clip(-0.5 * nx + 0.5 * nz + 0.45 * nd, 0, 1)
            lv = np.clip(cool * 5.2 + 0.5 - 1.3 * (1 - U), 0, 5).astype(int)
            col = SKIN[lv]
            glow = (
                np.clip(1.15 - dist / 25, 0.0, 1)
                * (0.5 + 0.5 * np.clip(warm, 0, 1))
                * power
            )
            gl = np.clip(glow * 5.6, 0, 5).astype(int)
            col = np.where((inner & (gl > 0))[..., None], LIT[gl], col)
            # veins: one down the middle, the others leaving it toward the rim
            av = np.abs(V)
            side = np.abs(((U * 4.2 - av * 1.15) % 1.0) - 0.5) < 0.055
            vein = ((av < 0.05) & (U < 0.9)) | (
                side & (av < 0.82) & (U > 0.16) & (U < 0.88)
            )
            vc = np.where(inner, np.clip(gl + 1, 0, 5), np.where(av < 0.05, 1, 0))
            col = np.where(vein[..., None], LIT[vc], col)
            if veins > 0:
                hot = vein & (U < veins * 1.05)
                col = np.where(
                    hot[..., None], TRAIL[0] if veins > 0.75 else TRAIL[2], col
                )
            rim = (av > 0.93) & (U > 0.3) | (U > 0.955)
            rc = np.clip(np.round(6.2 * U - 2.4 + power * 0.4), 0, 4).astype(int)
            edge = np.where((U > 0.6)[..., None], LIT[rc], SKIN[5])
            col = np.where(rim[..., None], edge, col)
            ix, iy = np.round(sx).astype(int), np.round(sy).astype(int)
            ok = (ix >= 0) & (ix < W) & (iy >= 0) & (iy < H)
            at, dd, cc = (iy * W + ix)[ok], sd[ok], col[ok]
            # the nearest sample of each pixel
            order = np.argsort(dd)
            at, dd, cc = at[order], dd[order], cc[order]
            last = np.full(H * W, -1)
            last[at] = np.arange(len(at))
            hit = np.flatnonzero(last >= 0)
            s = last[hit]
            win = dd[s] > depth[hit]
            hit, s = hit[win], s[win]
            depth[hit], color[hit], ident[hit] = dd[s], cc[s], k
            tips.append((sx[-1, 60], sy[-1, 60], phi))
            k += 1
    # the bare light, behind whatever petal stands before it
    rad = 4.4 + 3.2 * power
    far = np.hypot(XX - core[0], (YY - core[1]) * 0.9).ravel()
    light = (far < rad) & (depth < core[2] + 3)
    lv = np.clip((far / rad) ** 1.2 * 5, 0, 4).astype(int)
    color[light] = np.array(TRAIL)[lv][light]
    ident[light] = 99
    ident, depth = ident.reshape(H, W), depth.reshape(H, W)
    color = color.reshape(H, W, 4)
    mask = ident >= 0
    # a dark seam on the farther petal wherever two overlap
    seam = np.zeros((H, W), bool)
    for ax, s in ((0, 1), (0, -1), (1, 1), (1, -1)):
        other, od = np.roll(ident, s, ax), np.roll(depth, s, ax)
        seam |= (other != ident) & (other >= 0) & (od > depth + 0.5)
    seam &= mask & (ident != 99)
    color[seam] = LINE
    # the light leaks out where two petals meet close to it
    reach = np.hypot(XX - core[0], (YY - core[1]) * 0.8) / (12 + 9 * power)
    for lim, c in ((0.8, LIT[3]), (0.6, LIT[4]), (0.4, TRAIL[2])):
        color[seam & (reach < lim)] = c
    px[around(mask)] = LINE
    px[mask] = color[mask]
    return core, tips


def stem_at(v, sway):
    """The stem from the ground (0) to the bud (1), bent under its weight."""
    return (
        47.5 - 9 * math.sin(math.pi * v * 0.95) * (1 - 0.25 * v) + (sway + 1.5) * v * v,
        124 - 46 * v,
    )


def stem(px, t, sway, charge):
    back = np.zeros_like(px)
    for s in range(90):
        v = s / 89
        x, y = stem_at(v, sway)
        r = 3.1 + 2.0 * (1 - v) ** 3 + 0.9 * smooth(0.8, 1, v)
        for e in np.arange(-r, r + 0.5, 0.5):
            lvl = 5 if e < -r * 0.4 else 3 if e < r * 0.4 else 1
            dot(back, x + e, y, SKIN[lvl])
    for j, cols in enumerate((LIT[3], SKIN[0], LIT[4])):
        for s in range(160):
            v = s / 159
            x, y = stem_at(v, sway)
            a = TAU * (v * 1.7 + j / 3)
            if math.cos(a) < -0.1:
                continue
            r = 3.3 + 2.0 * (1 - v) ** 3
            c = cols
            if j != 1:  # light climbing the threads
                run = (v * 1.5 - t * 2 + j * 0.25) % 1.0
                if run > 0.86 - 0.3 * charge:
                    c = TRAIL[1 if run > 0.93 - 0.2 * charge else 3]
            dot(back, x + r * math.sin(a), y, c)
    mask = back[..., 3] > 0
    px[around(mask)] = LINE
    px[mask] = back[mask]


def leaf(px, sway, t):
    """One broad leaf off the stem, the stem's counterweight."""
    mask = np.zeros((H, W), bool)
    col = np.zeros((H, W, 4), np.uint8)
    x0, y0 = stem_at(0.34, sway)
    for u in np.linspace(0, 1, 90):
        ax = x0 + 23 * u
        ay = y0 - 15 * math.sin(u * 2.15) + 2 * u + 0.8 * math.sin(TAU * t + 1) * u
        w = 5.2 * math.sin(math.pi * u**0.8) ** 0.8
        for v in np.linspace(-1, 1, 30):
            x, y = round(ax + v * w * 0.35), round(ay + v * w)
            if 0 <= x < W and 0 <= y < H:
                mask[y, x] = True
                c = SKIN[5] if v < -0.35 else SKIN[3]
                if abs(v) < 0.12:
                    c = LIT[3]
                if v < -0.86 or u > 0.96:
                    c = LIT[3]
                col[y, x] = c
    px[around(mask)] = LINE
    px[mask] = col[mask]


def pool(px, t, size=1.0):
    """The smoke it is rooted in, curling low along the ground."""
    for x in range(W):
        e = abs(x - 47.5) / (31 * size + 1e-6)
        if e >= 1:
            continue
        h = (
            6.0
            * (1 - e**1.6)
            * (
                0.75
                + 0.25 * math.sin(x * 0.42 + TAU * t) * math.cos(x * 0.17 - TAU * t)
            )
        )
        top = round(127 - h)
        for y in range(max(top, 0), H):
            px[y, x] = (
                SKIN[5]
                if y == top and (x // 3) % 3
                else SKIN[3]
                if y < top + 2
                else SKIN[1]
            )
        if (x * 7 + 3) % 11 == 0:
            dot(px, x, top + 1, LIT[3])


def sheds(px, t, tips, strength=1.0):
    """Flecks and threads leaving the petal tips, as off the hero's back."""
    for i, (x, y, phi) in enumerate(tips[:10]):
        away = 1 if x > 47.5 else -1
        for j in range(3):
            u = (t * (1 + (i + j) % 2) + i * 0.37 + j / 3) % 1.0
            if u > 0.88:
                continue
            fx = x + away * (3 + u * 17) + 2 * math.sin(TAU * (u + i * 0.3))
            fy = y - 3 - u * 15 + 5 * math.sin(i * 1.9 + j)
            red = (i + j) % 3 == 0
            n = round((5 if red else 4) * (1 - 0.65 * u) * strength)
            for q in range(n):
                cx, cy = round(fx - away * q), round(fy + q * 0.45)
                if 0 <= cx < W and 0 <= cy < H and px[cy, cx, 3] == 0:
                    px[cy, cx] = (
                        TRAIL[3 + min(2, int(u * 3))] if red else FLECK[(i + j) % 2]
                    )


def beat(t):
    return 0.5 + 0.5 * math.sin(TAU * t - 0.6)


def render(t, opened, power, charge=0.0, shake=(0, 0)):
    px = np.zeros((H, W, 4), np.uint8)
    sway = 2.2 * math.sin(TAU * t) * (1 - charge)
    leaf(px, sway, t)
    stem(px, t, sway, charge)
    bx, by = stem_at(1, sway)
    nod = math.radians(7 + 2.2 * math.sin(TAU * t)) * (1 - charge)
    _, tips = flower(
        px, (bx + shake[0], by + shake[1]), nod, opened, power, smooth(0.35, 1, charge)
    )
    pool(px, t)
    sheds(px, t, tips, 1 + 0.4 * charge)
    return px


def idle_open(t):
    b = 0.5 - 0.5 * math.cos(TAU * t)
    return [0.13 + 0.11 * b, 0.12 + 0.1 * b, 0.16 + 0.1 * b]


def idle(i):
    """Frame `i` of the loop."""
    t = i / IDLE_FRAMES
    return render(t, idle_open(t), 0.5 + 0.35 * beat(t))


def opening(i):
    """Frame `i` of the taking, from the loop's first frame on."""
    if i >= BURST:
        return burst(i)
    c = i / (BURST - 1)
    rest = idle_open(0)
    k = [c**0.9, c**1.25, c**1.7]
    o = [a + (1 - a) * q for a, q in zip(rest, k)]
    shake = (round(1.2 * math.sin(i * 2.6) * smooth(0.5, 1, c)), 0)
    return render(i / IDLE_FRAMES, o, 0.5 + 0.35 * beat(0) + 0.9 * c, c, shake)


def shred(px, x, y, a, size, hot):
    """A petal torn loose: broad, pointed, curled."""
    mask = np.zeros((H, W), bool)
    col = np.zeros((H, W, 4), np.uint8)
    for u in np.linspace(-1, 1, 50):
        w = size * 0.55 * (1 - u * u) ** 0.6
        for v in np.linspace(-1, 1, 24):
            lx, ly = u * size, v * w + 0.25 * size * u * u
            qx, qy = (
                round(x + lx * math.cos(a) - ly * math.sin(a)),
                round(y + lx * math.sin(a) + ly * math.cos(a)),
            )
            if 0 <= qx < W and 0 <= qy < H:
                mask[qy, qx] = True
                col[qy, qx] = (
                    LIT[4]
                    if abs(v) > 0.82
                    else (TRAIL[2] if hot else LIT[2])
                    if abs(v) < 0.13
                    else SKIN[4 if v < 0 else 2]
                )
    px[around(mask)] = LINE
    px[mask] = col[mask]


def burst(i):
    """Petals and threads thrown out from the light, all gone by frame 15."""
    px = np.zeros((H, W, 4), np.uint8)
    k = i - BURST
    if k == 4:
        return px
    ox, oy = 48, 57
    rng = np.random.default_rng(4)
    if k < 3:
        pool(px, i / IDLE_FRAMES, (1, 0.75, 0.4)[k])
    if k == 0:
        stem(px, i / IDLE_FRAMES, 0, 1)
    # the stem comes apart into flecks
    for s in range((0, 46, 26, 9)[k]):
        x, y = stem_at(rng.random(), 0)
        x += rng.normal() * (2 + 3 * k)
        y -= rng.random() * 5 * k
        for q in range(rng.integers(1, 5 - k)):
            dot(px, x - q, y, (FLECK[0], FLECK[1], LIT[3])[s % 3])
    go = (20, 31, 38, 42)[k]
    for j in range(11):
        a = TAU * j / 11 + 0.2 + 0.15 * math.sin(j * 5)
        d = go * (0.82 + 0.2 * math.sin(j * 2.3))
        size = (11, 8, 5, 2.2)[k] * (0.85 + 0.2 * math.sin(j * 1.7))
        shred(
            px,
            ox + d * math.cos(a),
            oy + d * math.sin(a) + k * k * 0.9,
            a + k * (0.5 if j % 2 else -0.6),
            size,
            k < 2,
        )
    for j in range(16):  # threads, snapped and curling
        a = TAU * (j + 0.5) / 16
        far = 0.72 + 0.28 * math.sin(j * 2.7)
        lo, hi = ((6, 36), (18, 45), (30, 47), (42, 47))[k]
        lo, hi = lo * far, hi * far
        if k == 3 and j % 2:
            continue
        pts = []
        for s in range(9):
            r = lo + (hi - lo) * s / 8
            b = a + 0.07 * math.sin(s * 1.1 + j)
            pts.append((ox + r * math.cos(b), oy + r * math.sin(b)))
        line(
            px,
            pts,
            lambda u, j=j: (
                None
                if k > 1 and int(u * 8 + j) % 3 == 0
                else TRAIL[min(5, 1 + k + int(u * 3))]
            ),
        )
    for j in range((14, 34, 26, 12)[k]):
        a, d = rng.random() * TAU, go * (0.4 + 0.9 * rng.random())
        dot(
            px,
            ox + d * math.cos(a),
            oy + d * math.sin(a),
            TRAIL[2 + j % 3] if j % 2 else FLECK[0],
        )
    r = (17, 9, 3, 0)[k]
    if r:  # the flare: eight points, long ones upright and across
        dx, dy = np.abs(XX - ox), np.abs(YY - oy)
        dist, ang = np.hypot(dx, dy), np.arctan2(dy, dx)
        reach = r * (
            0.75
            + 1.5 * np.abs(np.cos(2 * ang)) ** 9
            + 0.6 * np.abs(np.sin(2 * ang)) ** 9
        )
        for f, c in ((1.18, TRAIL[4]), (1.0, TRAIL[2]), (0.8, TRAIL[0])):
            px[dist < reach * f] = c
    return px


def export(destination):
    """Write both clips, each one row of frames."""
    destination = Path(destination)
    destination.mkdir(parents=True, exist_ok=True)
    for name, draw, count in (
        ("smoke_bloom", idle, IDLE_FRAMES),
        ("smoke_bloom_open", opening, OPEN_FRAMES),
    ):
        sheet = np.concatenate([draw(i) for i in range(count)], axis=1)
        Image.fromarray(sheet).save(destination / f"{name}.png")
