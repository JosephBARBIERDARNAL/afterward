"""A tiny renderer for hero concept idles.

A frame is a list of shapes (tapered capsules, ellipses, polygons, ribbons,
single pixels), each drawn on a 128 x 128 cell in painter's order and lit like
a 3D body with no anti-aliasing: every shape gives a pseudo normal per pixel,
the normal is lit from the upper left and the light is cut into the bands of
the shape's ramp. A pass then lines where a nearer part overlaps a farther
one, rims the figure's right edge with the city's backlight and outlines the
silhouette. Emissive shapes are drawn flat and bright, never lined or
outlined.

Coordinates are pixels, y down; the feet stand on row 127 (the hero is 68 px,
1 H, tall). Everything that moves is a function of the loop's phase t in
[0, 1), so every sine must turn a whole number of times per loop.
"""

from __future__ import annotations

import math
from dataclasses import dataclass, field

import numpy as np

W = H = 128
GROUND = 127.5
_YY, _XX = np.mgrid[0:H, 0:W].astype(np.float64) + 0.5

LIGHT = np.array([-0.55, -0.62, 0.56])
LIGHT = LIGHT / np.linalg.norm(LIGHT)

BAYER = (
    np.array([[0, 8, 2, 10], [12, 4, 14, 6], [3, 11, 1, 9], [15, 7, 13, 5]]) / 16.0
    - 0.47
)
BAYER_FULL = np.tile(BAYER, (H // 4, W // 4))

TAU = math.tau


def rgb(code: str) -> np.ndarray:
    code = code.lstrip("#")
    return np.array([int(code[i : i + 2], 16) for i in (0, 2, 4)], dtype=np.float64)


def mix(a, b, k):
    return np.asarray(a, dtype=np.float64) * (1 - k) + np.asarray(b, dtype=np.float64) * k


def wave(t, cycles=1, phase=0.0):
    """A sine that turns `cycles` whole times per loop."""
    return math.sin(TAU * (t * cycles + phase))


def ease_wave(t, cycles=1, phase=0.0):
    """A sine with its turns softened at the ends, for breathing."""
    s = wave(t, cycles, phase)
    return math.copysign(abs(s) ** 0.8, s)


def pulse(t, at, width):
    """1 at phase `at`, falling to 0 `width` away (wrapping round the loop)."""
    d = abs((t - at + 0.5) % 1.0 - 0.5)
    return max(0.0, 1.0 - d / width) if width > 0 else 0.0


def smooth(x):
    x = min(1.0, max(0.0, x))
    return x * x * (3 - 2 * x)


@dataclass
class Mat:
    """A ramp of colours from shadow to highlight, and how it is cut."""

    ramp: list[str]
    line: str | None = None
    emissive: bool = False
    dither: float = 0.03
    ambient: float = 0.28
    rim: bool = True
    gloss: float = 0.0  # a specular band past the ramp's top
    spec: str | None = None

    def __post_init__(self):
        self._ramp = np.array([rgb(c) for c in self.ramp])
        self._line = rgb(self.line) if self.line else self._ramp[0] * 0.55
        self._spec = rgb(self.spec) if self.spec else None


@dataclass
class Shape:
    mask: np.ndarray
    n: np.ndarray | None  # (3, H, W) normals, None for flat


def _flat(mask, normal=(0.0, 0.0, 1.0)):
    n = np.zeros((3, H, W))
    nv = np.asarray(normal, dtype=np.float64)
    nv = nv / np.linalg.norm(nv)
    for i in range(3):
        n[i] = nv[i]
    return Shape(mask, n)


def capsule(a, b, ra, rb=None, flat=0.0) -> Shape:
    """A tapered capsule from a (radius ra) to b (radius rb)."""
    rb = ra if rb is None else rb
    ax, ay = a
    bx, by = b
    dx, dy = bx - ax, by - ay
    ll = dx * dx + dy * dy
    if ll < 1e-9:
        t = np.zeros_like(_XX)
    else:
        t = np.clip(((_XX - ax) * dx + (_YY - ay) * dy) / ll, 0, 1)
    px = ax + t * dx
    py = ay + t * dy
    r = ra + (rb - ra) * t
    ox = _XX - px
    oy = _YY - py
    d2 = ox * ox + oy * oy
    mask = d2 <= r * r
    rr = np.maximum(r, 1e-6)
    nx = ox / rr
    ny = oy / rr
    nz = np.sqrt(np.clip(1 - nx * nx - ny * ny, 0, 1))
    if flat:
        nx, ny = nx * (1 - flat), ny * (1 - flat)
        nz = nz * (1 - flat) + flat
    return Shape(mask, np.stack([nx, ny, nz]))


def ellipse(c, rx, ry, rot=0.0, flat=0.0) -> Shape:
    cx, cy = c
    cr, sr = math.cos(rot), math.sin(rot)
    ox = _XX - cx
    oy = _YY - cy
    u = (ox * cr + oy * sr) / rx
    v = (-ox * sr + oy * cr) / ry
    mask = u * u + v * v <= 1
    nx = u * cr - v * sr
    ny = u * sr + v * cr
    nz = np.sqrt(np.clip(1 - u * u - v * v, 0, 1))
    if flat:
        nx, ny = nx * (1 - flat), ny * (1 - flat)
        nz = nz * (1 - flat) + flat
    return Shape(mask, np.stack([nx, ny, nz]))


def _poly_mask(pts) -> np.ndarray:
    pts = list(pts)
    inside = np.zeros((H, W), dtype=bool)
    n = len(pts)
    for i in range(n):
        x1, y1 = pts[i]
        x2, y2 = pts[(i + 1) % n]
        if y1 == y2:
            continue
        cond = (_YY >= min(y1, y2)) & (_YY < max(y1, y2))
        xint = x1 + (_YY - y1) * (x2 - x1) / (y2 - y1)
        inside ^= cond & (_XX < xint)
    return inside


def poly(pts, normal=(0.0, 0.0, 1.0), bulge=0.0) -> Shape:
    """A polygon, lit as a flat facet facing `normal`; `bulge` rounds it a
    little toward its edges, judged from its bounding box."""
    mask = _poly_mask(pts)
    s = _flat(mask, normal)
    if bulge:
        xs = [p[0] for p in pts]
        ys = [p[1] for p in pts]
        cx, cy = (min(xs) + max(xs)) / 2, (min(ys) + max(ys)) / 2
        rx, ry = max(1.0, (max(xs) - min(xs)) / 2), max(1.0, (max(ys) - min(ys)) / 2)
        ux = np.clip((_XX - cx) / rx, -1, 1) * bulge
        uy = np.clip((_YY - cy) / ry, -1, 1) * bulge
        n = s.n.copy()
        n[0] += ux
        n[1] += uy
        n /= np.linalg.norm(n, axis=0, keepdims=True)
        s = Shape(mask, n)
    return s


def ribbon(points, widths, twist=None) -> Shape:
    """A strip along `points`, `widths[i]` across at each, lit by which way
    each stretch leans (a cloth's folds catch the light as it turns), and
    by `twist[i]` (-1..1) turning it toward or away from the viewer."""
    pts = [np.asarray(p, dtype=np.float64) for p in points]
    k = len(pts)
    left, right, normals = [], [], []
    for i in range(k):
        a = pts[max(0, i - 1)]
        b = pts[min(k - 1, i + 1)]
        d = b - a
        d = d / (np.linalg.norm(d) + 1e-9)
        perp = np.array([-d[1], d[0]])
        w = widths[i] / 2
        left.append(pts[i] + perp * w)
        right.append(pts[i] - perp * w)
    mask = _poly_mask(left + right[::-1])
    # shade by nearest segment's direction and twist
    n = np.zeros((3, H, W))
    n[2] = 1.0
    best = np.full((H, W), np.inf)
    for i in range(k - 1):
        a, b = pts[i], pts[i + 1]
        d = b - a
        ll = float(d @ d) + 1e-9
        t = np.clip(((_XX - a[0]) * d[0] + (_YY - a[1]) * d[1]) / ll, 0, 1)
        dist = (_XX - a[0] - t * d[0]) ** 2 + (_YY - a[1] - t * d[1]) ** 2
        closer = dist < best
        best = np.where(closer, dist, best)
        dn = d / math.sqrt(ll)
        tw = 0.0 if twist is None else (twist[i] * (1 - t) + twist[i + 1] * t)
        # a stretch leaning right turns away from the light; a twist turns
        # the cloth toward (+) or away from (-) the viewer's left
        n[0] = np.where(closer, dn[0] * 0.6 + tw * 0.7, n[0])
        n[1] = np.where(closer, -abs(dn[0]) * 0.2, n[1])
        n[2] = np.where(closer, 0.8, n[2])
    n /= np.linalg.norm(n, axis=0, keepdims=True)
    return Shape(mask, n)


def dots(points) -> Shape:
    mask = np.zeros((H, W), dtype=bool)
    for x, y in points:
        xi, yi = int(math.floor(x)), int(math.floor(y))
        if 0 <= xi < W and 0 <= yi < H:
            mask[yi, xi] = True
    return _flat(mask)


def stamp(art: str, at, palette: dict[str, str]):
    """Hand-drawn pixels: text art, one character per pixel, looked up in
    `palette`; any other character is left empty. Returns (mask, colours)."""
    rows = [r for r in art.strip("\n").split("\n")]
    x0, y0 = int(round(at[0])), int(round(at[1]))
    mask = np.zeros((H, W), dtype=bool)
    col = np.zeros((H, W, 3))
    pal = {k: rgb(v) for k, v in palette.items()}
    for j, row in enumerate(rows):
        for i, ch in enumerate(row.strip() if False else row):
            if ch in pal:
                x, y = x0 + i, y0 + j
                if 0 <= x < W and 0 <= y < H:
                    mask[y, x] = True
                    col[y, x] = pal[ch]
    return mask, col


def _shift(a, dx, dy, fill):
    out = np.full_like(a, fill)
    ys = slice(max(0, dy), H + min(0, dy))
    yd = slice(max(0, -dy), H + min(0, -dy))
    xs = slice(max(0, dx), W + min(0, dx))
    xd = slice(max(0, -dx), W + min(0, -dx))
    out[ys, xs] = a[yd, xd]
    return out


@dataclass
class Frame:
    rim_color: str = "#7fd8ff"
    rim_strength: float = 0.45
    outline: str = "#0a0910"
    color: np.ndarray = field(default_factory=lambda: np.zeros((H, W, 3)))
    alpha: np.ndarray = field(default_factory=lambda: np.zeros((H, W), dtype=bool))
    part: np.ndarray = field(default_factory=lambda: np.full((H, W), -1, dtype=np.int32))
    group: np.ndarray = field(default_factory=lambda: np.full((H, W), -1, dtype=np.int32))
    line: np.ndarray = field(default_factory=lambda: np.zeros((H, W, 3)))
    emissive: np.ndarray = field(default_factory=lambda: np.zeros((H, W), dtype=bool))
    lines_on: np.ndarray = field(default_factory=lambda: np.zeros((H, W), dtype=bool))
    rim_on: np.ndarray = field(default_factory=lambda: np.zeros((H, W), dtype=bool))
    outline_on: np.ndarray = field(default_factory=lambda: np.zeros((H, W), dtype=bool))
    shaded: np.ndarray = field(default_factory=lambda: np.zeros((H, W), dtype=bool))
    _next: int = 0
    _groups: dict = field(default_factory=dict)

    def draw(
        self,
        shape: Shape,
        mat: Mat,
        group: str | None = None,
        lines: bool = True,
        outline: bool = True,
        light_bias: float = 0.0,
        clip: np.ndarray | None = None,
    ):
        """Paint a shape over what is there. Parts of one `group` are never
        lined against each other (an arm's two halves)."""
        mask = shape.mask
        if clip is not None:
            mask = mask & clip
        if not mask.any():
            return
        pid = self._next
        self._next += 1
        gname = group if group is not None else f"_{pid}"
        gid = self._groups.setdefault(gname, len(self._groups))
        if mat.emissive:
            n_ramp = len(mat._ramp)
            if shape.n is not None and n_ramp > 1:
                v = np.clip(shape.n[2], 0, 1)
                idx = np.clip((v * n_ramp).astype(int), 0, n_ramp - 1)
                col = mat._ramp[idx]
            else:
                col = np.broadcast_to(mat._ramp[-1], (H, W, 3))
        else:
            n = shape.n
            lit = np.clip(n[0] * LIGHT[0] + n[1] * LIGHT[1] + n[2] * LIGHT[2], 0, 1)
            v = mat.ambient + (1 - mat.ambient) * lit + light_bias
            v = v + BAYER_FULL * mat.dither
            n_ramp = len(mat._ramp)
            idx = np.clip((v * n_ramp).astype(int), 0, n_ramp - 1)
            col = mat._ramp[idx]
            if mat.gloss and mat._spec is not None:
                # reflection of the light, a tight spot
                spec = n[2] * 2 * (n[0] * LIGHT[0] + n[1] * LIGHT[1] + n[2] * LIGHT[2]) - LIGHT[2]
                hot = spec + BAYER_FULL * 0.04 > (1 - mat.gloss)
                col = np.where(hot[..., None], mat._spec, col)
        self.color = np.where(mask[..., None], col, self.color)
        self.alpha |= mask
        self.part[mask] = pid
        self.group[mask] = gid
        self.line[mask] = mat._line
        self.emissive[mask] = mat.emissive
        self.lines_on[mask] = lines and not mat.emissive
        self.rim_on[mask] = mat.rim and not mat.emissive
        self.outline_on[mask] = outline and not mat.emissive
        self.shaded[mask] = not mat.emissive

    def paint(self, mask, colours, group=None, emissive=False, lines=True, outline=True):
        """Hand-drawn pixels from `stamp`."""
        pid = self._next
        self._next += 1
        gname = group if group is not None else f"_{pid}"
        gid = self._groups.setdefault(gname, len(self._groups))
        self.color = np.where(mask[..., None], colours, self.color)
        self.alpha |= mask
        self.part[mask] = pid
        self.group[mask] = gid
        self.line[mask] = colours[mask].mean(axis=0) * 0.5 if mask.any() else 0
        self.emissive[mask] = emissive
        self.lines_on[mask] = lines and not emissive
        self.rim_on[mask] = False
        self.shaded[mask] = False
        self.outline_on[mask] = outline and not emissive

    def finish(self) -> tuple[np.ndarray, np.ndarray]:
        """Line, rim and outline; returns (RGBA uint8 image, emissive mask)."""
        col = self.color.copy()
        a = self.alpha
        # a lone pixel of a shading band, its four neighbours all one other
        # colour of the same part, is noise: it takes their colour
        same = np.ones((H, W), dtype=bool)
        ref = _shift(col, 1, 0, 0)
        for dx, dy in ((1, 0), (-1, 0), (0, 1), (0, -1)):
            ncol = _shift(col, dx, dy, 0)
            npart = _shift(self.part, dx, dy, -1)
            same &= (npart == self.part) & np.all(ncol == ref, axis=-1)
        lone = same & a & self.shaded & np.any(col != ref, axis=-1)
        col[lone] = ref[lone]
        # inner lines: a pixel next to a nearer part of another group
        line_mask = np.zeros((H, W), dtype=bool)
        for dx, dy in ((1, 0), (-1, 0), (0, 1), (0, -1)):
            npart = _shift(self.part, dx, dy, -1)
            ngroup = _shift(self.group, dx, dy, -1)
            nemis = _shift(self.emissive, dx, dy, False)
            line_mask |= (
                a
                & self.lines_on
                & (npart > self.part)
                & (ngroup != self.group)
                & (npart >= 0)
                & ~nemis
            )
        col[line_mask] = self.line[line_mask]
        # rim light on edges facing the right and the top right
        outside = ~a
        rim = np.zeros((H, W), dtype=bool)
        for dx, dy in ((1, 0), (1, -1)):
            rim |= _shift(outside, -dx, -dy, True)
        rim &= a & self.rim_on & ~line_mask
        rc = rgb(self.rim_color)
        col[rim] = mix(col[rim], rc, self.rim_strength)
        # outline outside the silhouette, around outlined pixels only
        ring = np.zeros((H, W), dtype=bool)
        src = a & self.outline_on
        for dx, dy in ((1, 0), (-1, 0), (0, 1), (0, -1)):
            ring |= _shift(src, dx, dy, False)
        ring &= ~a
        oc = rgb(self.outline)
        col[ring] = oc
        alpha = a | ring
        img = np.zeros((H, W, 4), dtype=np.uint8)
        img[..., :3] = np.clip(col, 0, 255).astype(np.uint8)
        img[..., 3] = np.where(alpha, 255, 0)
        return img, self.emissive & a


def resize(w: int, h: int, ground: float | None = None):
    """Draw on a `w` x `h` cell instead of the hero's 128 x 128, the feet on
    `ground` (its bottom row by default). A boss is drawn at the hero's own
    68 px to the H and so needs the room: `scripts/foreman_concepts/` calls
    this before it builds a shape. Everything above reads these as globals,
    so nothing of the hero's changes while it is left alone.
    """
    global W, H, GROUND, _YY, _XX, BAYER_FULL
    W, H = w, h
    GROUND = (h - 0.5) if ground is None else ground
    _YY, _XX = np.mgrid[0:H, 0:W].astype(np.float64) + 0.5
    BAYER_FULL = np.tile(BAYER, (-(-H // 4), -(-W // 4)))[:H, :W]
