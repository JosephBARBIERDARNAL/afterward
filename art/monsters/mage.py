"""The mage: a robe with nothing in it, hanging off the floor, one eye in the
hood.

The pack draws it as a chess pawn — a knob of a head, a pinch of a collar, a
skirt flaring to the floor — and that profile is why it reads at a distance
as the thing to kill first. The pawn is still there, but it is cloth now and
it floats:

- a deep cowl whose peak leans out over the face, the hollow under it lit
  from inside by the eye, so the face is a lit hole rather than a sticker;
- a capelet over sloping shoulders in place of the pack's bolster;
- a hem that never touches the floor: it ends in tatters that thin into
  smoke, a shadow under it, so nothing about it says feet;
- a stronger backlight than the rest of the cast and a ring of runes over
  the hem that breathe with the eye and burn as it casts, the one thing on
  it that still reads at play size;
- cloth with springs in it: the hem's tatters, the hood's peak and the cuffs
  each chase where the body puts them a little late, so they trail, overshoot
  and settle (the abomination's tendrils are run the same way);
- bone hands with fingers that open, cup and clench, out of sleeves whose
  cuffs hang open.

It casts two ways, one clip each, so the player can tell them apart from the
wind-up:

- `summon` (the pillar under the player): the hands rise over the hood
  palms up, the light gathers in them, they clench and are dragged down at
  the floor, and the hem flares out with the blow;
- `throw` (the skull wisp): it twists back, an orb gathers between its
  cupped hands, and it shoves it forward with its whole body, the robe
  whipping back.

The frames before each strike are what the game spreads over `windup_s`, so
there are enough of them to stay smooth at that pace, and the springs are
run at it too.
"""

from __future__ import annotations

import math
from dataclasses import dataclass, replace
from functools import cache

import numpy as np

from art.motion import smooth, wave
from art.pixels import as_pixels
from tinyworld import Canvas, Frame, Material, Style

from .palette import BONE, EYE, EYE_DIM, EYE_HOT, OUTLINE, RIM, SHADE_DEEP, VOID
from .space import space

TITLE = "the mage"
HEIGHT_H = 0.9
CELL = 120

CLIPS = {
    "idle": (48, 24.0, True),
    "walk": (32, 24.0, True),
    "summon": (25, 24.0, False),
    "throw": (23, 24.0, False),
    "hurt": (6, 24.0, False),
    "dead": (20, 24.0, False),
}
# The frame each cast goes out on, and the wind-up (`windup_s` in
# enemies/enemy_types.yaml) the game spreads the frames before it over.
STRIKE_FRAMES = {"summon": 16, "throw": 14}
WINDUP_S = {"summon": 0.8, "throw": 0.6}

MID = 60.0
FLOOR = 116.5
# How far the tatters' tips hang off the floor at rest.
HOVER = 7.0
# From the line the tatters hang to, up to the middle of the hood.
BODY = 45.0
UPPER_ARM = FOREARM = 12.0

# The backlight catches it harder than the rest of the cast: it is the one
# to find first.
RIM_STRENGTH = 0.44
# The robe: SHADE's ramp nudged toward violet at the top, so a fold still
# lifts off the chapter's tiles.
ROBE = Material(
    ["#05040c", "#0b0918", "#131027", "#1c1834", "#2b2549"],
    line="#040308",
    ambient=0.12,
)
ROBE_THIN = replace(ROBE, rim=False)
ROBE_DEEP = replace(SHADE_DEEP, rim=False)
SHADOW = Material(["#06050c"], rim=False, ambient=1.0, dither=0)
MOTE = Material(["#2a2342"], rim=False, ambient=1.0, dither=0)
# The runes over the hem: three steps from banked to burning.
RUNES = (
    Material(["#4a0a22"], emissive=True),
    Material(["#7c0f34"], emissive=True),
    EYE_DIM,
    EYE,
)
# What the eye and a cast light the cloth round them with.
GLOW = np.array([150.0, 22.0, 70.0])

# Nine tatters across the hem, from the back of the robe to the front, each
# its own length below the line the hem hangs to.
TATTERS = 9
TATTER_U = np.linspace(-1.0, 1.0, TATTERS)
TATTER_LEN = (2.0, 4.5, 1.5, 5.0, 3.0, 5.5, 2.0, 4.0, 1.0)
# The springs: every tatter, the hood's peak, then the two cuffs. The outer
# tatters are loosest, so the hem's corners swing furthest.
HOOD, CUFF_FAR, CUFF_NEAR = TATTERS, TATTERS + 1, TATTERS + 2
OMEGA = np.array([11.0 + 7.0 * (1 - abs(u)) for u in TATTER_U] + [19.0, 15.0, 15.0])
DAMPING = 0.34
STEP_S = 1 / 400

# Three glyphs over the hem, each a few pixels: where they sit across the
# robe, and their pixels as offsets.
GLYPHS = (
    (-0.45, ((0, 0), (1, -1), (2, 0), (1, 1), (1, 2))),
    (0.05, ((0, -1), (0, 0), (0, 1), (1, 0), (2, -1), (2, 1))),
    (0.55, ((0, 1), (1, 0), (1, -1), (2, 1), (1, 2))),
)


@dataclass
class Pose:
    mid: float = MID
    lift: float = 0.0  # how far above its rest it hangs
    lean: float = 0.0  # the hood carried ahead of the hem, px
    trail: float = 0.0  # the hem blown back, px (a glide, a recoil)
    spread: float = 0.0  # the hem flaring, px
    ripple: float = 0.0  # the clock the hem's flutter turns on
    flutter: float = 0.6  # and how far it flutters, px
    fold: float = 0.0  # 0 hanging, 1 the robe emptied onto the floor
    eye: float = 1.0  # 0 out, 1 open; past 1 it burns
    # The hands, as offsets from the middle of the shoulders.
    near: tuple = (6.0, 19.0)
    far: tuple = (3.0, 20.0)
    curl: float = 0.85  # the fingers: 0 open, 1 a fist
    point: float = 0.0  # which way the fingers point: 0 down the arm, 1 up
    charge: float = 0.0  # light gathered in the hands, 0..1
    orb: float = 0.0  # an orb between the hands instead, 0..1
    flash: float = 0.0  # the light let go on a strike
    motes: float = 0.0  # what escapes the hood as it dies
    clock: float = 0.0  # the loop's phase, for the smoke
    # Where the springs have put the cloth: (x, y) of every tatter, the
    # hood's peak and the cuffs.
    cloth: tuple = ()


class Lit(Canvas):
    """A frame whose eye and hands light the cloth round them: each glow is a
    point, how strongly and how far, mixed in a few dithered steps so it
    stays pixel art."""

    def __init__(self, *, size, style=None, glows=None):
        super().__init__(size=size, style=style)
        self.glows = [] if glows is None else glows

    def render(self):
        img, em = as_pixels(super().render())
        if not self.glows:
            return Frame(img, em)
        light = np.zeros(self.alpha.shape)
        for x, y, strength, reach in self.glows:
            light += strength * np.exp(
                -((space.geometry.xx - x) ** 2 + (space.geometry.yy - y) ** 2)
                / reach**2
            )
        light = np.clip(light + space.geometry.bayer * 0.12, 0, 0.6)
        light = np.floor(light / 0.15) * 0.15
        lit = self.alpha & ~em & (light > 0)
        rgb = img[..., :3].astype(np.float64)
        rgb[lit] = rgb[lit] * (1 - light[lit, None]) + GLOW * light[lit, None]
        img[..., :3] = np.clip(rgb, 0, 255).astype(np.uint8)
        return Frame(img, em)


def _skeleton(p: Pose):
    """Where the body puts things before the cloth has its say."""
    fall = p.fold
    hang = FLOOR - HOVER - p.lift + (HOVER + p.lift) * smooth(fall * 1.6)
    head = (p.mid + p.lean, hang - BODY + fall**1.6 * 27)
    shoulders = (head[0] - 0.3 * p.lean, head[1] + 14 - fall * 6)
    hip = p.mid + 0.35 * p.lean
    return hang, head, shoulders, hip


def _arm(base, hand):
    """Shoulder, elbow and hand, the elbow bent low, the reach kept."""
    dx, dy = hand[0] - base[0], hand[1] - base[1]
    d = math.hypot(dx, dy)
    reach = UPPER_ARM + FOREARM - 0.3
    if d > reach:
        hand = (base[0] + dx / d * reach, base[1] + dy / d * reach)
        d = reach
    if hand[1] > FLOOR - 3:
        hand = (hand[0], FLOOR - 3)
        dx, dy = hand[0] - base[0], hand[1] - base[1]
        d = min(math.hypot(dx, dy), reach)
    d = max(d, 2.0)
    a = (UPPER_ARM**2 - FOREARM**2 + d * d) / (2 * d)
    h = math.sqrt(max(0.0, UPPER_ARM**2 - a * a))
    ux, uy = (hand[0] - base[0]) / d, (hand[1] - base[1]) / d
    mx, my = base[0] + ux * a, base[1] + uy * a
    elbows = [(mx - uy * h, my + ux * h), (mx + uy * h, my - ux * h)]
    return hand, max(elbows, key=lambda e: e[1])


def _shoulder_points(p: Pose):
    _, _, (sx, sy), _ = _skeleton(p)
    lean_in = 1.0 - p.fold
    return (sx - 6.5 * lean_in, sy + 2), (sx + 6.0 * lean_in, sy + 2)


def _hands(p: Pose):
    _, _, (sx, sy), _ = _skeleton(p)
    far_base, near_base = _shoulder_points(p)
    far = _arm(far_base, (sx + p.far[0], sy + p.far[1]))
    near = _arm(near_base, (sx + p.near[0], sy + p.near[1]))
    return (far_base, *far), (near_base, *near)


def targets(p: Pose) -> np.ndarray:
    """Where each spring is pulled to."""
    hang, head, _, hip = _skeleton(p)
    out = np.zeros((TATTERS + 3, 2))
    half = 20.0 + p.spread + 4.0 * p.fold
    for k, u in enumerate(TATTER_U):
        flutter = p.flutter * wave(p.ripple, 1, phase=0.37 * k)
        out[k] = (
            hip + u * half - p.trail * (0.6 + 0.4 * abs(u)) + 0.5 * flutter,
            hang + TATTER_LEN[k] * (1 - p.fold) + flutter * (1 - p.fold),
        )
    # The peak droops a little over the face, more as the hood empties.
    out[HOOD] = (head[0] + 2.5 + 3 * p.fold - 0.4 * p.trail, head[1] - 12 + 8 * p.fold)
    (_, far_hand, _), (_, near_hand, _) = _hands(p)
    for j, hand in ((CUFF_FAR, far_hand), (CUFF_NEAR, near_hand)):
        out[j] = (hand[0] - 1.5 - 0.3 * p.trail, hand[1] + 5.5)
    return out


def _hand(f: Canvas, wrist, elbow, p: Pose, group: str, mat: Material):
    """A bone hand out of the cuff: a palm, four fingers and a thumb, bent at
    the knuckle and again at the middle joint as it closes."""
    ax = math.atan2(wrist[1] - elbow[1], wrist[0] - elbow[0])
    # Open, the fingers point on down the forearm or turn up from it.
    ang = ax - p.point * 1.25
    palm = (wrist[0] + math.cos(ax) * 2.2, wrist[1] + math.sin(ax) * 2.2)
    f.ellipse(palm, (2.3, 1.9), mat, rotation=ax, group=group)
    for k in range(5):
        thumb = k == 4
        spread = (-1.2 if thumb else (k - 1.5) * 0.3) * (1 - 0.5 * p.curl)
        a0 = ang + spread
        base = (palm[0] + math.cos(a0) * 1.6, palm[1] + math.sin(a0) * 1.6)
        first = 1.6 if thumb else 2.0
        mid = (base[0] + math.cos(a0) * first, base[1] + math.sin(a0) * first)
        a1 = a0 + p.curl * 1.7
        tip = (mid[0] + math.cos(a1) * 1.7, mid[1] + math.sin(a1) * 1.7)
        f.capsule(base, mid, 0.75, mat, end_radius=0.65, group=group, light_bias=-0.15)
        f.capsule(mid, tip, 0.65, mat, end_radius=0.5, group=group, light_bias=-0.25)
    return palm


def draw(p: Pose) -> Canvas:
    f = Lit(
        size=space.size,
        style=Style(rim=RIM, rim_strength=RIM_STRENGTH, outline=OUTLINE),
    )
    hang, head, (sx, sy), hip = _skeleton(p)
    cloth = np.array(p.cloth) if len(p.cloth) else targets(p)
    tips = cloth[:TATTERS]
    fall = p.fold
    live = 1.0 - fall

    # --- the shadow it hangs over, smaller and fainter the higher it is ----
    height = FLOOR - tips[:, 1].max()
    reach = 15.0 + 6.0 * fall - 0.5 * height
    if reach > 3:
        shade = space.geometry.ellipse((hip, FLOOR - 0.6), reach, 1.4).mask
        core = space.geometry.ellipse(
            (hip, FLOOR - 0.6), reach * (0.55 if height > 3 else 0.85), 1.4
        ).mask
        checker = (
            space.geometry.xx.astype(int) + space.geometry.yy.astype(int)
        ) % 2 == 0
        f.draw(
            space.geometry._flat(shade & (core | checker)),
            SHADOW,
            group="shadow",
            lines=False,
            outline=False,
        )

    # --- smoke off the tatters' tips, behind the robe ----------------------
    if live > 0.2:
        for k in (1, 3, 5, 7):
            x, y = tips[k]
            drift = wave(p.clock, 1, phase=0.23 * k)
            end = (x - 2.0 - 0.35 * p.trail + 1.2 * drift, y + 3.5 + 1.2 * (1 + drift))
            f.capsule(
                (x, y - 1),
                end,
                1.3,
                ROBE_DEEP,
                end_radius=0.4,
                group="smoke",
                outline=False,
            )
        # Motes come loose and sink, a few at a time.
        motes = []
        for k in range(6):
            ph = (p.clock * 2 + k * 0.37) % 1.0
            if ph < 0.75:
                u = TATTER_U[(k * 4) % TATTERS]
                motes.append(
                    (hip + u * 17 - p.trail * 0.8 - ph * 2.5, hang + 3 + ph * 7)
                )
        f.pixels(motes, MOTE, group="motes", lines=False, outline=False)

    # --- the robe -------------------------------------------------------------
    waist = sy + 13 * live + 2
    sides = 11.0 + 5 * fall
    outline = [
        (sx - sides, sy + 2),
        (sx + sides, sy + 2),
        (hip + 13 + 0.2 * p.lean, waist),
    ]
    # The front edge swells out a little on its way down, a bell rather than
    # a cone.
    outline.append(
        ((outline[-1][0] + tips[-1][0]) / 2 + 2.0, (waist + tips[-1][1]) / 2)
    )
    for k in range(TATTERS - 1, -1, -1):
        outline.append(tuple(tips[k]))
        if k:
            nx, ny = (tips[k] + tips[k - 1]) / 2
            outline.append((nx, ny - 3.5 * live - 1.0 * (k % 2)))
    outline.append(((hip - 12 + tips[0][0]) / 2 - 2.0, (waist + tips[0][1]) / 2))
    outline.append((hip - 12 + 0.2 * p.lean, waist))
    robe = space.geometry.poly(outline, normal=(-0.2, -0.3, 1), bulge=0.62)
    f.draw(robe, ROBE, group="robe")
    # Folds run from under the capelet to the tatters, so they swing with
    # them. A shade down its own ramp, never a darker cloth.
    for k in (2, 4, 6):
        x, y = tips[k]
        top = (hip + TATTER_U[k] * 5, sy + 8)
        bend = (
            (top[0] + x) / 2 + 0.25 * (x - hip - TATTER_U[k] * 18),
            (top[1] + y) / 2,
        )
        f.ribbon(
            [top, bend, (x, y - 2)],
            [1.6, 2.6, 2.4],
            ROBE,
            group="robe",
            clip=robe.mask,
            light_bias=-0.32,
        )
    # The runes over the hem, breathing with the eye and burning as it casts.
    burn = min(1.0, max(0.25 * p.eye + 0.1, p.charge, p.orb, p.flash)) * live
    if burn > 0.12:
        mat = RUNES[min(len(RUNES) - 1, int(burn * len(RUNES)))]
        pts = []
        for u, glyph in GLYPHS:
            k = (u + 1) / 2 * (TATTERS - 1)
            i = min(TATTERS - 2, int(k))
            x, y = tips[i] + (tips[i + 1] - tips[i]) * (k - i)
            pts += [(x - 1 + gx + 0.5, y - 9 + gy + 0.5) for gx, gy in glyph]
        f.draw(
            space.geometry._flat(space.geometry.dots(pts).mask & robe.mask),
            mat,
            group="runes",
            lines=False,
        )

    # --- the sleeves, out from under the capelet ----------------------------
    # A sleeve raised over the shoulder is drawn over the capelet, the far
    # one behind the hood and the near one in front of it.
    arms = _hands(p)
    cuffs = (cloth[CUFF_FAR], cloth[CUFF_NEAR])

    def sleeve(arm, cuff, near):
        base, hand, elbow = arm
        mat = ROBE if near else ROBE_DEEP
        group = "arm" if near else "far_arm"
        f.ribbon(
            [base, elbow, hand],
            [7.4, 6.4, 7.2],
            mat,
            twist=[0.2, 0.0, -0.2],
            group=group,
        )
        # The cuff hangs open off the wrist, below the forearm.
        ax = math.atan2(hand[1] - elbow[1], hand[0] - elbow[0])
        px, py = -math.sin(ax), math.cos(ax)
        mouth = [
            (hand[0] - px * 4.2, hand[1] - py * 4.2),
            (hand[0] + px * 4.2, hand[1] + py * 4.2),
        ]
        back = (hand[0] - math.cos(ax) * 4.5, hand[1] - math.sin(ax) * 4.5)
        f.polygon(
            [back, mouth[0], mouth[1], tuple(cuff)],
            mat,
            normal=(-0.3, 0.2, 1),
            bulge=0.4,
            group=group,
        )
        f.ellipse(hand, (1.5, 2.6), VOID, rotation=ax, group=group, lines=False)

    raised = [arm[1][1] < arm[0][1] - 2 for arm in arms]
    for arm, cuff, near, up in zip(arms, cuffs, (False, True), raised):
        if not up:
            sleeve(arm, cuff, near)

    # --- the capelet over the shoulders, and the cowl -----------------------
    neck = sy - 4
    capelet = [
        (sx - 5, neck),
        (sx + 5, neck),
        (sx + 12.5, sy + 4),
        (sx + 11, sy + 8 * live + 2),
        (sx + 6, sy + 6.5 * live + 2),
        (sx + 0.5, sy + 8.5 * live + 2),
        (sx - 5, sy + 6.5 * live + 2),
        (sx - 11, sy + 8 * live + 2),
        (sx - 12.5, sy + 4),
    ]
    f.polygon(capelet, ROBE, normal=(-0.25, -0.55, 1), bulge=0.7, group="capelet")
    if raised[0]:
        sleeve(arms[0], cuffs[0], False)
    hx, hy = head
    flat = 1 - 0.4 * fall
    cowl = space.geometry.ellipse((hx - 0.5, hy + 0.5), 8.6, 8.8 * flat)
    f.draw(cowl, ROBE, group="hood")
    peak = tuple(cloth[HOOD])
    f.polygon(
        [(hx - 7.5, hy - 1), peak, (hx + 6.5, hy - 3.5), (hx + 1, hy - 6)],
        ROBE,
        normal=(-0.45, -0.4, 1),
        bulge=0.4,
        group="hood",
    )
    # The brim over the face, and the hollow it is cut out of.
    face = space.geometry.ellipse((hx + 4.2, hy + 1.2), 4.3, 5.4 * flat)
    f.draw(face, VOID, group="face", clip=cowl.mask, lines=False)
    f.capsule(
        (hx + 1, hy - 4.6 * flat),
        (hx + 8.2, hy - 3.2 * flat),
        1.3,
        ROBE_THIN,
        end_radius=1.0,
        group="hood",
    )
    if p.eye > 0.02:
        tall = 1.2 * min(p.eye, 1.7)
        ex, ey = hx + 5.2, hy + 0.6
        f.capsule(
            (ex, ey - tall),
            (ex, ey + tall),
            0.8 + 0.4 * min(p.eye, 1.7),
            EYE_HOT if p.eye > 1.5 else EYE,
            group="eye",
            lines=False,
        )
        f.glows.append((ex, ey, 0.5 * min(p.eye, 1.8), 5.0 + 1.5 * min(p.eye, 1.8)))

    if raised[1]:
        sleeve(arms[1], cuffs[1], True)

    # --- the hands, and what they gather -------------------------------------
    palms = []
    for (base, hand, elbow), near in zip(arms, (False, True)):
        mat = BONE
        palms.append(_hand(f, hand, elbow, p, "hand" if near else "far_hand", mat))
    if p.charge > 0.05:
        for x, y in palms:
            r = 0.7 + 1.3 * p.charge
            f.ellipse(
                (x, y - 1),
                (r, r * 1.2),
                EYE_HOT if p.charge > 0.7 else EYE,
                group="charge",
                lines=False,
            )
            f.glows.append((x, y, 0.55 * p.charge, 7.0))
    if p.orb > 0.05:
        (x0, y0), (x1, y1) = palms
        c = ((x0 + x1) / 2 + 1.5, (y0 + y1) / 2 - 1)
        r = 0.8 + 2.4 * p.orb
        f.ellipse(c, (r, r), EYE, group="orb", lines=False)
        f.ellipse(
            (c[0] - 0.4, c[1] - 0.4),
            (r * 0.5, r * 0.5),
            EYE_HOT,
            group="orb",
            lines=False,
        )
        f.glows.append((c[0], c[1], 0.65 * p.orb, 9.0))
    if p.flash > 0.05:
        x = sum(px for px, _ in palms) / 2
        y = sum(py for _, py in palms) / 2
        f.glows.append((x, y, 0.8 * p.flash, 13.0))

    # --- dark motes and embers escaping the hood as it dies -----------------
    if p.motes > 0.02:
        dark, embers = [], []
        for k in range(7):
            rise = p.motes * (10 + 3 * (k % 3)) + k * 0.8
            x = hx + 3 + (k - 3) * 1.6 + 1.5 * math.sin(k * 1.9 + p.motes * 4)
            y = hy - 4 - rise
            if p.motes < 0.85 or k % 2:
                (embers if k % 3 == 0 and p.motes < 0.6 else dark).append((x, y))
        f.pixels(dark, MOTE, group="motes", lines=False, outline=False)
        f.pixels(embers, EYE_DIM, group="embers", lines=False)
    return f


# --- the clips ---------------------------------------------------------------

REST = dict(
    lift=0.0,
    lean=0.0,
    trail=0.0,
    spread=0.0,
    nx=6.0,
    ny=19.0,
    fx=3.0,
    fy=20.0,
    curl=0.85,
    point=0.0,
    charge=0.0,
    orb=0.0,
    flash=0.0,
    eye=1.0,
)
SUMMON = (
    (0, dict(lift=1.5)),
    (
        3,
        dict(
            lift=0.0, lean=-1.2, nx=5, ny=6, fx=2, fy=7, curl=0.6, eye=1.1, charge=0.1
        ),
    ),
    (
        9,
        dict(
            lift=4.0,
            lean=-2.5,
            trail=-1.0,
            spread=2.0,
            nx=13,
            ny=-17,
            fx=-10,
            fy=-18,
            curl=0.15,
            point=0.9,
            charge=0.6,
            eye=1.4,
        ),
    ),
    (
        13,
        dict(
            lift=5.5,
            lean=-3.0,
            trail=-1.5,
            spread=2.5,
            nx=12,
            ny=-21,
            fx=-8,
            fy=-22,
            curl=0.25,
            point=1.0,
            charge=1.0,
            eye=1.8,
        ),
    ),
    (
        15,
        dict(
            lift=6.0,
            lean=-3.2,
            trail=-1.5,
            spread=2.5,
            nx=11,
            ny=-22,
            fx=-7,
            fy=-23,
            curl=1.0,
            point=1.0,
            charge=1.0,
            eye=1.9,
        ),
    ),
    (
        16,
        dict(
            lift=-1.5,
            lean=4.5,
            trail=-2.0,
            spread=5.0,
            nx=17,
            ny=19,
            fx=12,
            fy=21,
            curl=1.0,
            point=0.0,
            flash=1.0,
            eye=2.0,
        ),
    ),
    (
        19,
        dict(
            lift=-0.5,
            lean=3.2,
            trail=-1.0,
            spread=3.0,
            nx=15,
            ny=20,
            fx=10,
            fy=22,
            curl=0.9,
            flash=0.3,
            eye=1.6,
        ),
    ),
    (24, dict(lift=1.0, lean=0.6, nx=7, ny=19, fx=3.5, fy=20, eye=1.1)),
)
THROW = (
    (0, dict(lift=1.5)),
    (
        3,
        dict(
            lift=1.0,
            lean=-2.0,
            trail=-0.5,
            nx=-3,
            ny=10,
            fx=-7,
            fy=9,
            curl=0.45,
            point=0.3,
            orb=0.2,
            eye=1.2,
        ),
    ),
    (
        10,
        dict(
            lift=2.5,
            lean=-4.0,
            trail=-1.5,
            nx=-7,
            ny=6,
            fx=-11,
            fy=8,
            curl=0.35,
            point=0.4,
            orb=1.0,
            eye=1.6,
        ),
    ),
    (
        13,
        dict(
            lift=2.8,
            lean=-4.6,
            trail=-1.8,
            nx=-8,
            ny=5,
            fx=-12,
            fy=7,
            curl=0.35,
            point=0.4,
            orb=1.0,
            eye=1.7,
        ),
    ),
    (
        14,
        dict(
            lift=1.5,
            lean=5.5,
            trail=3.0,
            spread=2.0,
            nx=21,
            ny=1,
            fx=18,
            fy=-1,
            curl=0.0,
            point=0.9,
            flash=1.0,
            eye=2.0,
        ),
    ),
    (
        16,
        dict(
            lift=1.0,
            lean=6.0,
            trail=3.0,
            spread=1.5,
            nx=22,
            ny=2,
            fx=19,
            fy=1,
            curl=0.05,
            point=0.8,
            flash=0.3,
            eye=1.7,
        ),
    ),
    (
        22,
        dict(
            lift=1.2, lean=0.8, trail=0.5, nx=8, ny=17, fx=4, fy=19, curl=0.7, eye=1.1
        ),
    ),
)


def _keyed(keys, x):
    for (f0, k0), (f1, k1) in zip(keys, keys[1:]):
        if x <= f1:
            u = smooth((x - f0) / (f1 - f0))
            a, b = {**REST, **k0}, {**REST, **k1}
            return {n: a[n] + (b[n] - a[n]) * u for n in REST}
    return {**REST, **keys[-1][1]}


def _from_keys(k, **extra) -> Pose:
    return Pose(
        lift=k["lift"],
        lean=k["lean"],
        trail=k["trail"],
        spread=k["spread"],
        near=(k["nx"], k["ny"]),
        far=(k["fx"], k["fy"]),
        curl=k["curl"],
        point=k["point"],
        charge=k["charge"],
        orb=k["orb"],
        flash=k["flash"],
        eye=k["eye"],
        **extra,
    )


def key(clip: str, x: float) -> Pose:
    """The pose at frame position `x` (fractional between frames), before the
    cloth's springs have been run."""
    frames = CLIPS[clip][0]
    t = x / frames
    if clip == "idle":
        breath = wave(t, 1)
        drift = wave(t, 1, phase=0.25)
        blink = max(0.0, 1.0 - abs(t - 0.68) / 0.04)
        return Pose(
            lift=1.5 * (1 + breath),
            lean=0.9 * drift,
            trail=0.8 * drift,
            ripple=2 * t,
            flutter=0.7,
            near=(6.0 + 0.4 * drift, 19.0 - 0.6 * breath),
            far=(3.0 + 0.4 * drift, 20.0 - 0.6 * breath),
            eye=(0.85 + 0.2 * math.cos(math.tau * t * 2)) * (1 - smooth(blink * 1.5)),
            clock=t,
        )
    if clip == "walk":
        # It never walks: it glides, leaning into it, and the hem streams
        # back and ripples from the front to the back.
        bob = wave(t, 1)
        return Pose(
            lift=2.0 + 1.0 * bob,
            lean=3.0 + 0.6 * wave(t, 1, phase=0.2),
            trail=4.5 + 1.0 * wave(t, 2, phase=0.1),
            spread=-1.0,
            ripple=2 * t,
            flutter=1.2,
            near=(8.0, 18.0 - 0.6 * bob),
            far=(5.0, 19.0 - 0.6 * bob),
            eye=1.0,
            clock=2 * t,
        )
    if clip == "summon":
        return _from_keys(_keyed(SUMMON, x), ripple=t, clock=t)
    if clip == "throw":
        return _from_keys(_keyed(THROW, x), ripple=t, clock=t)
    if clip == "hurt":
        # The blow lands at once and is held a beat before it eases: the hood
        # snaps back, the eye gutters, and the springs send a ripple down.
        k = x / (frames - 1)
        r = math.exp(-2.6 * k) * math.cos(3.4 * k) * (1 if x >= 0.5 else 2 * x)
        return Pose(
            mid=MID - 3.0 * r,
            lift=1.5 + 2.0 * r,
            lean=-5.5 * r,
            trail=-3.0 * r,
            spread=1.5 * r,
            near=(6.0 - 6 * r, 19.0 - 7 * r),
            far=(3.0 - 6 * r, 20.0 - 6 * r),
            curl=0.85 - 0.6 * max(0.0, r),
            eye=0.3 if 0.5 <= x < 1.5 else 1.7 - 0.6 * k,
            ripple=k,
            clock=k,
        )
    # Dead: the eye flares and gutters out, a few motes of it escaping the
    # hood; the sleeves go limp first, then the robe comes down under its own
    # weight, the hem landing and spreading as the hood drops onto the heap,
    # and it settles with one small bounce.
    fall = smooth((x - 3) / 8) ** 1.4
    after = x - 11
    bounce = 0.12 * math.exp(-after / 2.0) * math.sin(after * 1.6) if after > 0 else 0.0
    limp = smooth((x - 1) / 4)
    eye = 1.8 if x < 1 else max(0.0, 1.6 - (x - 1) / 4.5 * 1.6)
    return Pose(
        mid=MID - 2.5 * smooth(x / 3),
        lift=1.5 * (1 - smooth(x / 2)),
        lean=-3.0 * smooth(x / 2) * (1 - fall) + 3.0 * fall,
        trail=-1.5 * (1 - fall),
        spread=3.0 * fall,
        fold=min(1.0, fall - bounce),
        near=(5.0 - 1 * limp, 19.0 + 3 * limp),
        far=(1.0 - 2 * limp, 20.0 + 3 * limp),
        curl=0.85 - 0.5 * limp,
        eye=eye,
        motes=smooth((x - 1) / 13),
        ripple=x / frames,
        flutter=0.6 * (1 - fall),
        clock=x / frames,
    )


def _durations(clip):
    frames, fps, _ = CLIPS[clip]
    strike = STRIKE_FRAMES.get(clip, 0)
    return [WINDUP_S[clip] / strike if i < strike else 1 / fps for i in range(frames)]


@cache
def _clip(clip: str) -> tuple[Pose, ...]:
    """Every frame of a clip with the cloth run on its springs, at the pace
    the game plays it. A loop is run three times round and its last lap
    kept, so it closes on itself; a one-shot starts from the idle's rest, so
    the cloth is still catching up with whatever the clip opens on."""
    frames, _, loops = CLIPS[clip]
    durations = _durations(clip)
    first = key(clip, 0) if loops else key("idle", 0)
    pos = targets(first)
    vel = np.zeros_like(pos)

    def run(p, seconds):
        nonlocal pos, vel
        target = targets(p)
        w = OMEGA[:, None]
        for _ in range(max(1, round(seconds / STEP_S))):
            vel += (w * w * (target - pos) - 2 * DAMPING * w * vel) * STEP_S
            pos += vel * STEP_S
        # A tatter never passes through the floor.
        np.minimum(pos[:, 1], FLOOR - 0.6, out=pos[:, 1])

    laps = 3 if loops else 1
    if not loops:
        run(key("idle", 0), 0.6)
    out = []
    for lap in range(laps):
        for i in range(frames):
            if lap == laps - 1:
                out.append(replace(key(clip, i), cloth=tuple(map(tuple, pos))))
            sub = 4
            for q in range(sub):
                x = i + (q + 0.5) / sub
                if not loops:
                    x = min(x, frames - 1)
                run(key(clip, x % frames), durations[i] / sub)
    return tuple(out)


def pose_at(clip: str, i: int) -> Pose:
    return _clip(clip)[i]


_HEAD = _skeleton(key("idle", 0))[1]
# The square of the idle's first frame the off-screen marker shows.
HEAD_PX = (round(_HEAD[0]) - 15, round(_HEAD[1]) - 15, 30)

FRAMES, FPS = CLIPS["idle"][0], CLIPS["idle"][1]


def frame(t: float) -> Canvas:
    return draw(pose_at("idle", round(t * FRAMES) % FRAMES))
