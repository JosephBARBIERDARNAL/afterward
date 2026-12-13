"""The Lamplighter, the Dead City's boss (Chapter 2).

Every evening someone walked the city with a long pole and lit its lamps.
One evening it walked the other way, and put them out, one by one, and
kept what it took. This is the keeper of the curfew: the last light in the
city burns inside its ribs, and it is still making its rounds.

- a tall, stooped presence, four H to the peak of its hood: a robe that
  pools on the floor in tatters (nothing about it says feet), a hunched
  back that rises over the shoulders, and a deep cowl thrust out ahead of
  it, its peak hooked forward. It reads as a hole cut in the room, as the
  rest of the chapter's horror does, with the five-step ramp to keep the
  hump, the mantle and the folds apart, and the chapter's cold backlight
  on every right-facing edge;
- the pole is the silhouette's second line: an iron lamplighter's pole,
  taller than the Lamplighter, planted ahead of it and gripped high by a
  long bone hand, its top bent into a crook from which a lantern hangs on
  a short chain. The lantern is out: smoked glass, a cold wick with one
  dim ember in it. It swings, which is what makes the whole still figure
  feel like it has just stopped walking;
- the face is the hollow of the cowl, lit from inside by two red slits
  and a third, dimmer one under them, the family's eyes grown cruel;
- the weak point is the chest: the robe hangs open there in a long
  almond, and behind a cage of bone ribs the stolen light beats like a
  heart. It is the brightest thing on it, it lights the ribs and the lips
  of the robe round it, and embers leak out between the ribs and rise.
  Nothing else red on it is as big, so the eye goes there first;
- the far arm hangs down past its knees, longer than an arm should be,
  and its fingers are bone claws that slowly close and open.

Its idle: a slow, heavy breath lifts the hump and the hood and widens
the gap in the ribs; the heart beats twice a loop (a double thump each
time) and the lantern's ember answers it a moment late; the lantern swings
on its chain and the hood sways the other way; the hem's tatters ripple
from back to front and shed smoke along the floor; the far hand's claws
curl and open once, and the eyes narrow for a beat.

It never walks. Its fight clips, each starting (and, but for `dead`,
ending) on the idle's first frame:

- `blink`: it folds down into its robe and gutters out, from the top
  down, into smoke and embers, gone on its strike frame (the frame the
  game moves it on), then pulls itself back together out of smoke that
  gathers in;
- `call`: it sets itself, lifts the pole high, and the lantern flares hot
  on the strike frame, the heart with it (the lamps start falling then);
  it stands still and open the whole time;
- `sweep`: it slides its hand down the pole, draws it back over its
  shoulder and swings it low, the crook hooking along the floor in front
  of it with the lantern flung out on its chain, a smear of smoke and a
  red edge behind it;
- `buff`: the phase turn: it gathers itself, then rears up, pole and claw
  raised, and the heart and the lantern blaze and throw a ring of embers;
- `dead`: the heart gutters out, the pole falls back out of its hand
  and the lantern smashes out, and the robe sinks in on itself, empty, to
  a heap.

The effects the fight throws are drawn here too: `lamp` (one of the
city's dead street lanterns, falling), `lamp_burst` (it smashing on the
floor) and `mark` (the light on the floor where one will land).

`uv run python -m art.monsters.boss_lamplighter` previews every clip and
effect into `target/ch2-boss-concepts/`; `export()` writes the game's
sheets (`art.assets.export_lamplighter()`).
"""

from __future__ import annotations

import math
from dataclasses import dataclass, replace
from pathlib import Path

import numpy as np

from art.motion import TAU, pulse, smooth, wave
from art.pixels import as_pixels
from tinyworld import Canvas, Frame, Material, Style

from .palette import (
    BONE,
    EYE,
    EYE_DIM,
    EYE_HOT,
    OUTLINE,
    RIM,
    SHADE_DEEP,
    VOID,
)

TITLE = "The Lamplighter"
TYPE_ID = "lamplighter"
HEIGHT_H = 4.25  # the hood's peak; the pole's crook stands 4.57 H
PX_PER_H = 68.0
# The drawing's own coordinates: the floor is its row 319, and the body is
# drawn where the approved concept had it. The canvas adds a margin round
# that (a multiple of four, so the dither lines up the same) for the pole
# raised over its head and swung or fallen out to the sides.
FLOOR = 319
OX, OY = 64, 64
WIDTH, HEIGHT = 512, FLOOR + 1 + OY
# The anchor: the body's middle, under the heart, in drawing coordinates.
ANCHOR = 150

CLIPS = {
    "idle": (60, 24.0, True),
    "blink": (36, 24.0, False),
    "call": (29, 24.0, False),
    "sweep": (24, 24.0, False),
    "buff": (26, 24.0, False),
    "dead": (36, 24.0, False),
}
# The frame each one-shot acts on: blink is gone (the game moves it), call's
# lamps start falling, sweep's crook is at the far end of its arc, buff's
# embers burst.
STRIKE_FRAMES = {"blink": 14, "call": 16, "sweep": 13, "buff": 14}
EFFECTS = {
    # name: (frames, fps, loops, (width, height))
    "lamp": (8, 12.0, True, (44, 72)),
    "lamp_burst": (12, 24.0, False, (112, 72)),
    "mark": (10, 24.0, False, (100, 28)),
}

RIM_STRENGTH = 0.38
# The robe: SHADE's ramp a half step darker. A mass this big lands most of
# its pixels on the upper steps, so they are pulled down to keep it a hole
# cut in the room, the top one still violet enough to lift a fold.
ROBE = Material(
    ["#040309", "#08070f", "#0e0c1b", "#151226", "#1f1a35"],
    line="#030207",
    ambient=0.04,
)
ROBE_DEEP = SHADE_DEEP
# Iron: the pole, the crook, the lantern's frame. A cold grey-violet a step
# above the body, so the pole reads as a made thing.
IRON = Material(
    ["#0c0b16", "#171527", "#24213a", "#363250"],
    line="#040308",
    ambient=0.18,
    dither=0,
)
IRON_THIN = Material(
    ["#0c0b16", "#171527", "#24213a", "#363250"],
    line="#040308",
    ambient=0.18,
    dither=0,
    rim=False,
)
# The lantern's smoked glass.
SMOKE_GLASS = Material(["#120d1c", "#1d1428", "#2a1a30"], ambient=0.3, rim=False)
GLINT = Material(["#c6c1d4"], rim=False, ambient=1.0, dither=0)
SHADOW = Material(["#06050c"], rim=False, ambient=1.0, dither=0)
SMOKE = Material(["#0b0917", "#110f20"], rim=False, ambient=0.4, dither=0.05)
# Smoke a body comes apart into: a step lighter on top, so a puff reads
# against the robe it leaves.
VAPOR = Material(["#0b0917", "#151226", "#1f1a35"], rim=False, ambient=0.3)
# The heart's light, banked to burning.
HEART = (
    Material(["#56041a"], emissive=True),
    Material(["#8c0a2c"], emissive=True),
    EYE_DIM,
    EYE,
    EYE_HOT,
)
CORE = Material(["#ffd0dc"], emissive=True)
# The ribs are seen against the light they cage: bone in its own shadow, a
# dark bar with only its top edge catching the cold backlight.
RIB = Material(["#0d0b18", "#16132a", "#2a2540"], line="#030207", ambient=0.1)
# What the heart and the eyes light the bone and cloth round them with.
GLOW = np.array([170.0, 24.0, 64.0])
# What an ember is, as RGB, where a body comes apart.
EMBER_RGB = (np.array([0xB4, 0x12, 0x3C]), np.array([0xFF, 0x2A, 0x5A]))
VAPOR_RGB = np.array([0x15, 0x12, 0x26])

MID = 138.0
# The hem's tatters, from the back of the robe to the front.
TATTERS = 13
HEM_BACK, HEM_FRONT = 62.0, 214.0
TATTER_LIFT = (2, 9, 3, 12, 5, 8, 2, 11, 4, 9, 3, 7, 1)
# The pole at rest: its foot on the floor and its top under the crook.
FOOT0 = (MID + 98.0, FLOOR - 0.5)
TOP0 = (MID + 88.0, 30.0)
CROOK = [(0.0, 0.0), (-0.5, -9), (5, -17), (15, -18), (22, -11), (23, -3)]
# The near arm's two lengths, from the approved idle's shoulder, elbow and
# wrist.
UPPER_ARM, FOREARM = 59.0, 34.0


@dataclass
class Pose:
    t: float = 0.0  # the idle's clock
    breath: float = 0.0  # -1 out .. 1 in
    beat: float = 0.0  # the heart's thump, 0..1
    ember: float = 0.0  # the lantern's ember answering it, 0..1
    swing: float = 0.0  # the lantern's angle off plumb, radians
    sway: float = 0.0  # the hood's sway, px forward
    curl: float = 0.4  # the far claws, 0 open .. 1 closed
    squint: float = 0.0  # the eyes narrowing, 0..1
    # --- what the fight adds; the defaults are the idle ---
    rise: float = 0.0  # the upper body raised, px (negative: crouched)
    heart: float = 1.0  # the heart's light, 0 out .. 1
    flare: float = 0.0  # the heart blazing, 0..1
    lamp: float = 1.0  # the lantern's ember, 0 out .. 1
    lamp_flare: float = 0.0  # the lantern blazing, 0..1
    eyes: float = 1.0  # 0 out, 1 open, past 1 burning
    grip: tuple = (0.0, 0.0)  # the near hand moved, px
    pole_rot: float = 0.0  # the pole turned about the hand, radians
    pole_slide: float = 0.0  # the pole pushed up through the hand, px
    fling: float = 0.0  # the lantern flung out along the pole, 0..1
    far: tuple = (0.0, 0.0)  # the far hand moved, px
    topple: float | None = None  # let go: the pole fallen about its foot
    trail: tuple = ()  # where the crook was, the frames before (a smear)
    squash: float = 1.0  # the whole body squashed to the floor
    spread: float = 1.0  # and widened about the anchor
    dissolve: float = 0.0  # 0 whole .. 1 gone, from the top down
    vapor: float = 0.0  # smoke round it, 0..1
    vapor_t: float = 0.0  # how far the smoke has drifted, 0..1
    gather: bool = False  # the smoke drawn in rather than let go
    burst: float = -1.0  # the ring of embers thrown out, 0..1 (-1 none)
    smash: float = -1.0  # the lantern's spark as it lands, 0..1 (-1 none)
    jolt: float = 0.0  # a shudder, px


def _thump(t: float, at: float) -> float:
    """A heartbeat at `at`: a hard thump and a softer second one after it."""
    return max(smooth(pulse(t, at, 0.05)), 0.6 * smooth(pulse(t, at + 0.09, 0.05)))


def _idle(t: float) -> Pose:
    beat = max(_thump(t, 0.08), _thump(t, 0.58))
    ember = max(_thump(t, 0.13), _thump(t, 0.63))
    return Pose(
        t=t,
        breath=wave(t, 1, -0.05),
        beat=beat,
        ember=ember,
        swing=0.16 * wave(t, 1, 0.1),
        sway=1.6 * wave(t, 1, 0.55),
        curl=0.45 + 0.45 * wave(t, 1, 0.3),
        squint=smooth(pulse(t, 0.82, 0.08)),
    )


def _keys(u: float, keys) -> float:
    """`u` through `keys` [(u, value), ...], eased between each pair."""
    if u <= keys[0][0]:
        return keys[0][1]
    for (u0, v0), (u1, v1) in zip(keys, keys[1:]):
        if u <= u1:
            return v0 + (v1 - v0) * smooth((u - u0) / (u1 - u0))
    return keys[-1][1]


def _peak(u: float, start: float, at: float, end: float) -> float:
    """0 before `start`, up to 1 at `at`, back to 0 by `end`."""
    if u <= at:
        return smooth((u - start) / (at - start))
    return 1.0 - smooth((u - at) / (end - at))


def pose_at(clip: str, i: int) -> Pose:
    n = CLIPS[clip][0]
    if clip == "idle":
        return _idle(i / n)
    # A one-shot starts on the idle's first frame and, but for `dead`, ends on
    # it; its own clock runs the idle's motion once round between them.
    if i == 0 or (i == n - 1 and clip != "dead"):
        return _idle(0.0)
    u = i / (n - 1)
    base = _idle(u)
    return {
        "blink": _blink,
        "call": _call,
        "sweep": _sweep,
        "buff": _buff,
        "dead": _dead,
    }[clip](base, i, u)


def _blink(q: Pose, i: int, u: float) -> Pose:
    strike = STRIKE_FRAMES["blink"]
    n = CLIPS["blink"][0]
    if i <= strike:
        k = i / strike
        return replace(
            q,
            squash=1.0 - 0.38 * smooth(k / 0.85),
            spread=1.0 - 0.45 * smooth((k - 0.1) / 0.9),
            dissolve=smooth((k - 0.3) / 0.7),
            eyes=1.0 + 0.9 * _peak(k, 0.0, 0.25, 0.7),
            heart=1.0 - 0.6 * smooth((k - 0.4) / 0.6),
            flare=0.5 * _peak(k, 0.0, 0.25, 0.7),
            curl=1.0,
            vapor=_peak(k, 0.05, 0.55, 1.0),
            vapor_t=k,
        )
    back = strike + 4
    if i < back:
        return replace(q, dissolve=1.0)
    k = (i - back) / (n - 1 - back)
    return replace(
        q,
        squash=0.62 + 0.38 * smooth((k - 0.1) / 0.85),
        spread=0.55 + 0.45 * smooth((k - 0.05) / 0.85),
        dissolve=1.0 - smooth((k - 0.12) / 0.68),
        eyes=1.0 + 0.6 * _peak(k, 0.5, 0.8, 1.0),
        vapor=_peak(k, 0.0, 0.35, 0.85),
        vapor_t=1.0 - k,
        gather=True,
    )


def _call(q: Pose, i: int, u: float) -> Pose:
    s = STRIKE_FRAMES["call"] / (CLIPS["call"][0] - 1)
    lift = smooth((u - 0.12) / 0.36) * (1.0 - smooth((u - 0.74) / 0.24))
    crouch = 4.0 * pulse(u, 0.1, 0.1)
    flare = smooth((u - 0.42) / (s - 0.42)) if u <= s else 1 - smooth((u - s) / 0.3)
    return replace(
        q,
        rise=7.0 * lift - crouch,
        sway=q.sway - 3.0 * lift,
        grip=(-6.0 * lift, -58.0 * lift + 2.0 * crouch),
        pole_rot=-0.06 * lift,
        swing=q.swing * (1 - lift) + 0.1 * lift * wave(u * 1.5, 1, 0.1),
        lamp_flare=flare,
        flare=0.8 * flare,
        eyes=1.0 + 0.8 * flare,
        curl=q.curl + (0.95 - q.curl) * lift,
    )


SWEEP_KEYS = {
    "slide": [(0, 0), (0.25, 85), (0.34, 75), (0.42, 22), (0.7, 20), (1, 0)],
    "dx": [(0, 0), (0.25, -12), (0.42, -16), (0.565, 12), (0.68, 14), (1, 0)],
    "dy": [(0, 0), (0.25, -18), (0.42, 50), (0.565, 95), (0.68, 95), (1, 0)],
    "rise": [(0, 0), (0.25, 6), (0.42, -6), (0.565, -16), (0.68, -16), (1, 0)],
    "sway": [(0, 0), (0.25, -5), (0.565, 9), (0.68, 9), (1, 0)],
    "fling": [(0, 0), (0.42, 0.2), (0.565, 1), (0.7, 0.7), (1, 0)],
}


def _sweep_at(q: Pose, u: float) -> Pose:
    """The pole turned one whole way round, against the clock: the crook
    back over its shoulder, down behind it, forward along the floor (the
    strike), and up in front of it to where it started."""
    k = SWEEP_KEYS
    if u < 0.42:
        rot = _keys(u, [(0, 0), (0.25, -1.0), (0.42, -2.95)])
    elif u < 0.565:
        # The swing itself is thrown: slow off the back, fastest at the floor.
        w = (u - 0.42) / 0.145
        rot = -2.95 - 1.05 * w * (2 - w)
    else:
        rot = _keys(u, [(0.565, -4.0), (0.68, -4.4), (1, -TAU)])
    p = replace(
        q,
        pole_rot=rot,
        pole_slide=_keys(u, k["slide"]),
        grip=(_keys(u, k["dx"]), _keys(u, k["dy"])),
        rise=_keys(u, k["rise"]),
        sway=q.sway + _keys(u, k["sway"]),
        fling=_keys(u, k["fling"]),
        curl=1.0,
        eyes=1.0 + 0.5 * _peak(u, 0.3, 0.55, 0.8),
    )
    # Neither end of the pole goes through the floor: the hand is raised.
    tf, _ = _pole_tf(p)
    low = max(tf(FOOT0)[1], _crook_end(p)[1] + 3, tf(TOP0)[1])
    if low > FLOOR - 4:
        p = replace(p, grip=(p.grip[0], p.grip[1] - (low - (FLOOR - 4))))
    return p


def _sweep(q: Pose, i: int, u: float) -> Pose:
    p = _sweep_at(q, u)
    trail = ()
    if 0.45 < u < 0.75:
        step = 1 / (CLIPS["sweep"][0] - 1)
        trail = tuple(
            _crook_end(_sweep_at(q, u - step * j / 2))
            for j in range(0, 6)
            if u - step * j / 2 > 0.42
        )
    return replace(p, trail=trail)


def _buff(q: Pose, i: int, u: float) -> Pose:
    b = STRIKE_FRAMES["buff"] / (CLIPS["buff"][0] - 1)
    flare = smooth((u - 0.4) / (b - 0.4)) if u <= b else 1 - smooth((u - 0.7) / 0.3)
    return replace(
        q,
        rise=_keys(u, [(0, 0), (0.35, -7), (b, 16), (0.75, 12), (1, 0)]),
        sway=q.sway + _keys(u, [(0, 0), (0.35, 3), (b, -6), (0.75, -4), (1, 0)]),
        grip=(
            _keys(u, [(0, 0), (b, -4), (1, 0)]),
            _keys(u, [(0, 0), (0.35, 6), (b, -30), (0.75, -24), (1, 0)]),
        ),
        far=(
            _keys(u, [(0, 0), (0.35, 4), (b, -26), (0.75, -22), (1, 0)]),
            _keys(u, [(0, 0), (0.35, 4), (b, -82), (0.75, -70), (1, 0)]),
        ),
        curl=_keys(u, [(0, q.curl), (0.35, 1.0), (b, 0.0), (0.75, 0.1), (1, q.curl)]),
        heart=1.0 - 0.45 * _peak(u, 0.15, 0.36, b),
        flare=flare,
        lamp_flare=flare,
        eyes=1.0 + 1.0 * flare,
        swing=q.swing + 0.3 * _peak(u, b - 0.05, b + 0.08, 1.0) * wave(u * 2, 1),
        burst=(u - b) / (1 - b) if u >= b else -1.0,
        jolt=1.5 * pulse(u, 0.3, 0.08) * wave(u * 12, 1),
    )


def _dead(q: Pose, i: int, u: float) -> Pose:
    flicker = 0.75 + 0.25 * math.sin(i * 2.7)
    heart = 1.0 if u < 0.04 else (1 - smooth((u - 0.04) / 0.36)) * flicker
    if u < 0.12:
        topple = -0.04 * smooth(u / 0.12)
    elif u < 0.54:
        w = (u - 0.12) / 0.42
        topple = -0.04 - 1.49 * w * w
    else:
        topple = -1.53 + 0.05 * math.sin(math.pi * min(1.0, (u - 0.54) / 0.1))
    fall = (u - 0.2) / 0.5
    fall = 0.0 if fall < 0 else min(1.0, fall)
    return replace(
        q,
        heart=heart,
        flare=0.6 * pulse(u, 0.05, 0.05),
        eyes=1.0 - smooth((u - 0.14) / 0.2),
        lamp=0.0 if u >= 0.54 else 1.0 - 0.6 * smooth((u - 0.2) / 0.3),
        topple=topple,
        squash=1.0 - 0.84 * fall * fall,
        spread=1.0 + 0.3 * smooth((u - 0.25) / 0.6),
        vapor=0.8 * _peak(u, 0.3, 0.6, 1.0),
        vapor_t=smooth((u - 0.3) / 0.7),
        smash=(u - 0.54) / 0.2 if 0.54 <= u <= 0.74 else -1.0,
        jolt=2.0 * (1 - smooth(u / 0.25)) * math.sin(i * 2.1),
        curl=1.0,
        swing=q.swing * (1 - smooth(u / 0.3)),
    )


class Lit(Canvas):
    """A frame whose heart and eyes light what is round them, in a few
    dithered steps so it stays pixel art (the mage's eye light, bigger).

    It is drawn in the drawing's own coordinates, offset into the canvas by
    (OX, OY). It may be squashed to the floor and widened about the anchor
    as it renders, come apart from the top into smoke and embers, and carry
    a layer drawn under it (what it has let go of) and one over it (smoke).
    """

    def __init__(self, *, size, style=None):
        super().__init__(size=size, style=style)
        self.geometry.xx -= OX
        self.geometry.yy -= OY
        self.glows = []
        # Groups the glow leaves alone: what stands against the light.
        self.unlit = ("rib", "sternum")
        self.squash = 1.0
        self.spread = 1.0
        self.dissolve = 0.0
        self.lamp_at = (0.0, 0.0)  # where the lantern on the crook hangs
        self.under: Lit | None = None
        self.over: Canvas | None = None

    def render(self):
        img, em = as_pixels(super().render())
        light = np.zeros(self.alpha.shape)
        g = self.geometry
        for x, y, strength, reach in self.glows:
            light += strength * np.exp(-((g.xx - x) ** 2 + (g.yy - y) ** 2) / reach**2)
        light = np.clip(light + g.bayer * 0.1, 0, 0.6)
        light = np.floor(light / 0.15) * 0.15
        lit = self.alpha & ~em & (light > 0)
        for name, gid in self._groups.items():
            if name.startswith(self.unlit):
                lit &= self.group != gid
        rgb = img[..., :3].astype(np.float64)
        rgb[lit] = rgb[lit] * (1 - light[lit, None]) + GLOW * light[lit, None]
        img[..., :3] = np.clip(rgb, 0, 255).astype(np.uint8)
        if self.squash != 1.0 or self.spread != 1.0:
            img, em = self._squashed(img, em)
        if self.dissolve > 0.0:
            img, em = self._dissolved(img, em)
        for layer, below in ((self.under, True), (self.over, False)):
            if layer is None:
                continue
            limg, lem = as_pixels(layer.render())
            on = limg[..., 3] > 0
            if below:
                on &= img[..., 3] == 0
            img[on] = limg[on]
            em = np.where(on, lem, em)
        return Frame(img, em)

    def _squashed(self, img, em):
        rows = np.arange(self.height) + 0.5 - OY
        cols = np.arange(self.width) + 0.5 - OX
        bottom = FLOOR + 1.0
        sy = np.floor(bottom - (bottom - rows) / self.squash + OY).astype(int)
        sx = np.floor(ANCHOR + 0.5 + (cols - ANCHOR - 0.5) / self.spread + OX)
        sx = sx.astype(int)
        oky = (sy >= 0) & (sy < self.height)
        okx = (sx >= 0) & (sx < self.width)
        out = np.zeros_like(img)
        oem = np.zeros_like(em)
        yy, xx = np.ix_(np.nonzero(oky)[0], np.nonzero(okx)[0])
        out[yy, xx] = img[sy[oky][:, None], sx[okx][None, :]]
        oem[yy, xx] = em[sy[oky][:, None], sx[okx][None, :]]
        return out, oem

    def _dissolved(self, img, em):
        ink = img[..., 3] > 0
        if not ink.any():
            return img, em
        rows = np.nonzero(ink.any(axis=1))[0]
        top, bottom = rows.min(), rows.max() + 1
        yy, xx = np.mgrid[0 : self.height, 0 : self.width] // 2
        noise = np.modf(np.abs(np.sin(xx * 12.9898 + yy * 78.233) * 43758.5453))[0]
        other = np.modf(np.abs(np.sin(xx * 39.346 + yy * 11.135) * 24634.6345))[0]
        height = np.clip((yy * 2 - top) / max(1, bottom - top), 0, 1)
        n = 0.55 * noise + 0.45 * height
        d = self.dissolve * 1.08
        gone = ink & (n < d)
        edge = ink & ~gone & (n < d + 0.05)
        img = img.copy()
        em = em.copy()
        img[gone] = 0
        em[gone] = False
        hot = edge & (other > 0.8)
        dim = edge & ~hot & (other > 0.55)
        img[hot, :3] = EMBER_RGB[1]
        img[dim, :3] = EMBER_RGB[0]
        em[hot | dim] = True
        smoke = edge & ~hot & ~dim
        img[smoke, :3] = VAPOR_RGB
        em[smoke] = False
        return img, em


def _rot(pts, about, a):
    ca, sa = math.cos(a), math.sin(a)
    ox, oy = about
    return [
        (ox + (x - ox) * ca - (y - oy) * sa, oy + (x - ox) * sa + (y - oy) * ca)
        for x, y in pts
    ]


def _dots(f: Canvas, points, material, **paint):
    """Single pixels at drawing coordinates (the canvas may be offset)."""
    g = f.geometry
    mask = np.zeros((f.height, f.width), dtype=bool)
    ox = int(round(0.5 - g.xx[0, 0]))
    oy = int(round(0.5 - g.yy[0, 0]))
    for x, y in points:
        xi, yi = math.floor(x) + ox, math.floor(y) + oy
        if 0 <= xi < f.width and 0 <= yi < f.height:
            mask[yi, xi] = True
    f.draw(g._flat(mask), material, **paint)


def _lift(q: Pose) -> float:
    return 1.6 * q.breath + q.rise


def _grip0(q: Pose):
    return (MID + 89.5, 124.0 - 0.4 * _lift(q))


def _pole_tf(q: Pose):
    """Where a point of the pole at rest is now, and the pole's angle."""
    rest = math.atan2(TOP0[1] - FOOT0[1], TOP0[0] - FOOT0[0])
    if q.topple is not None:
        a = q.topple
        return (lambda p: _rot([p], FOOT0, a)[0]), rest + a
    if q.pole_rot == 0.0 and q.pole_slide == 0.0 and q.grip == (0.0, 0.0):
        return (lambda p: p), rest
    gx, gy = _grip0(q)
    ux, uy = math.cos(rest), math.sin(rest)
    ca, sa = math.cos(q.pole_rot), math.sin(q.pole_rot)
    hx, hy = gx + q.grip[0], gy + q.grip[1]

    def tf(p):
        x = p[0] - gx + q.pole_slide * ux
        y = p[1] - gy + q.pole_slide * uy
        return (hx + x * ca - y * sa, hy + x * sa + y * ca)

    return tf, rest + q.pole_rot


def _crook_end(q: Pose):
    tf, _ = _pole_tf(q)
    return tf((TOP0[0] + CROOK[-1][0], TOP0[1] + CROOK[-1][1]))


def _lantern(f, hang, swing, scale=1.0, ember=0.0, lamp=1.0, flare=0.0, tag=""):
    """The lantern hanging from `hang` (its ring), `swing` off plumb: an iron
    cap, a cage of smoked glass with a wick and its ember, a base and a
    finial."""

    def at(pts):
        return _rot(
            [(hang[0] + x * scale, hang[1] + y * scale) for x, y in pts], hang, swing
        )

    g = f.geometry
    f.polygon(
        at([(-3, 0), (3, 0), (9, 7), (-9, 7)]),
        IRON,
        normal=(-0.2, -0.8, 0.6),
        group=tag + "lantern_cap",
    )
    glass = at([(-7, 7), (7, 7), (8, 25), (-8, 25)])
    f.polygon(glass, SMOKE_GLASS, normal=(-0.1, -0.3, 0.9), group=tag + "lantern_glass")
    gmask = g.poly(glass).mask
    if flare > 0.0:
        # Blazing, the glass itself fills with the light.
        f.polygon(
            glass,
            HEART[min(4, 1 + int(flare * 3.2))],
            group=tag + "lantern_fire",
            lines=False,
        )
    wick = at([(0, 22), (0, 17)])
    f.capsule(wick[0], wick[1], 0.6 * scale, IRON_THIN, group=tag + "wick", clip=gmask)
    if lamp > 0.0:
        em = (0.25 + 0.75 * ember) * lamp
        f.ellipse(
            wick[1],
            (
                (0.8 + 1.2 * em + 4.0 * flare) * scale,
                (1.2 + 1.8 * em + 6.0 * flare) * scale,
            ),
            CORE if flare > 0.6 else HEART[min(4, int(1 + em * 2.5))],
            group=tag + "ember",
            lines=False,
            clip=gmask,
        )
        if hasattr(f, "glows"):
            f.glows.append(
                (*wick[1], (0.25 + 0.35 * ember) * lamp + 0.7 * flare, 7.0 + 18 * flare)
            )
    for x in (-7.5, 0.0, 7.5):
        bar = at([(x * 0.94, 7), (x, 25)])
        f.capsule(bar[0], bar[1], 0.7 * scale, IRON_THIN, group=tag + "lantern_bars")
    f.polygon(
        at([(-9, 25), (9, 25), (6, 29), (-6, 29)]),
        IRON,
        normal=(-0.2, 0.3, 0.9),
        group=tag + "lantern_base",
    )
    fin = at([(0, 29), (0, 33)])
    f.capsule(
        fin[0],
        fin[1],
        1.0 * scale,
        IRON,
        end_radius=0.5 * scale,
        group=tag + "lantern_base",
    )
    return gmask


def _pole(f: Canvas, q: Pose):
    """The pole, its crook, and the lantern on its chain."""
    tf, angle = _pole_tf(q)
    foot, top = tf(FOOT0), tf(TOP0)
    f.capsule(foot, top, 2.3, IRON, end_radius=2.0, group="pole")
    # A ferrule at the foot.
    f.capsule(tf((FOOT0[0] - 0.2, FOOT0[1] - 7)), foot, 3.0, IRON, group="ferrule")
    crook = [tf((TOP0[0] + x, TOP0[1] + y)) for x, y in CROOK]
    f.ribbon(crook, [4.2, 4.2, 4.0, 3.8, 3.4, 3.0], IRON, group="pole")
    f.ellipse(crook[-1], 2.2, IRON, group="pole")
    # The lantern on its chain: swinging, or flung out along the pole.
    hook = tf((TOP0[0] + CROOK[-1][0], TOP0[1] + CROOK[-1][1] + 2))
    swing = q.swing
    if q.fling:
        # Flung out ahead of it, along the floor.
        swing = q.swing * (1 - q.fling) + q.fling * (0.25 - math.pi / 2)
    if q.topple is not None:
        swing = q.swing - 0.4 * q.topple * (1 + q.topple / 1.53)
    chain = 15.0
    ca, sa = math.cos(swing), math.sin(swing)
    hang = (hook[0] - sa * chain, hook[1] + ca * chain)
    lying = q.topple is not None and hang[1] + 33 * math.cos(swing) > FLOOR - 1
    if lying:
        # Fallen with the pole: it lies on its side by the crook.
        swing = math.pi / 2 + 0.08
        hang = (hook[0] + 22.0, FLOOR - 9.0)
        chain = math.hypot(hang[0] - hook[0], hang[1] - hook[1])
        ca, sa = (hang[1] - hook[1]) / chain, -(hang[0] - hook[0]) / chain
    links = [
        (hook[0] - sa * chain * k / 5, hook[1] + ca * chain * k / 5) for k in range(6)
    ]
    for k, p in enumerate(links[:-1]):
        f.ellipse(
            p, (1.0, 1.6), IRON_THIN, rotation=swing, group=f"link{k}", outline=True
        )
    _lantern(f, hang, swing, ember=q.ember, lamp=q.lamp, flare=q.lamp_flare)
    return hang


def _trail(f: Canvas, pts):
    """The crook's smear along its arc: smoke, a red edge on the outside."""
    if len(pts) < 2:
        return
    n = len(pts)
    f.ribbon(
        list(pts),
        [7.0 - 5.0 * k / (n - 1) for k in range(n)],
        SMOKE,
        group="trail",
        lines=False,
        outline=False,
    )
    edge = [(x, y + 2.0) for x, y in pts[: max(2, n - 1)]]
    f.ribbon(
        edge,
        [2.0 - 1.0 * k / max(1, len(edge) - 1) for k in range(len(edge))],
        HEART[1],
        group="trail_edge",
        lines=False,
        outline=False,
    )


def _vapor(o: Canvas, q: Pose):
    """Smoke and embers round the body as it comes apart (or together): a
    few big puffs in a column over where it stands, soft at their edges,
    rising and spreading as they go (drawn back in, when it gathers)."""
    s = q.vapor_t
    g = o.geometry
    checker = (g.xx.astype(int) + g.yy.astype(int)) % 2 == 0
    cloud = np.zeros((o.height, o.width), dtype=bool)
    haze = np.zeros_like(cloud)
    for k in range(12):
        u = k / 11
        x0 = ANCHOR - 30 + 60 * ((k * 0.618) % 1.0)
        y0 = FLOOR - 24 - 240 * u
        if q.gather:
            x = ANCHOR + (x0 - ANCHOR) * (1 + 0.9 * s)
            y = y0 - 30 * s
        else:
            x = x0 + (x0 - ANCHOR) * 0.9 * s + 8 * math.sin(k + 3 * s)
            y = y0 - 70 * s * (0.4 + u)
        r = (13 + 12 * s + 5 * (k % 3)) * q.vapor
        if r < 2.0:
            continue
        cloud |= g.ellipse((x, y), r, r * 0.75).mask
        haze |= g.ellipse((x, y), r + 5, r * 0.75 + 4).mask
    # One cloud, soft at its edge, its puffs' tops catching a little light.
    o.draw(
        g._flat(haze & ~cloud & checker),
        SMOKE,
        group="haze",
        lines=False,
        outline=False,
    )
    o.draw(g._flat(cloud), SMOKE, group="cloud", lines=False, outline=False)
    tops = cloud & ~np.roll(cloud, 2, axis=0)
    o.draw(g._flat(tops), VAPOR, group="cloud_tops", lines=False, outline=False)
    sparks_hot, sparks_dim = [], []
    for k in range(22):
        a = TAU * k / 22 + math.sin(k * 3.1)
        r = 20 + 60 * s * (0.5 + 0.5 * abs(math.sin(k * 1.3)))
        x = ANCHOR + r * math.cos(a) * 1.2
        y = 200.0 + r * math.sin(a) * 1.6 - (40 * s if not q.gather else -10 * s)
        if (k * 0.37 + s) % 1.0 < q.vapor:
            (sparks_hot if k % 3 == 0 else sparks_dim).append((x, y))
    if sparks_hot:
        _dots(o, sparks_hot, HEART[3], group="embers", lines=False, outline=False)
    if sparks_dim:
        _dots(o, sparks_dim, HEART[2], group="embers_dim", lines=False, outline=False)


def _burst(o: Canvas, centre, p: float, count=26, reach=95.0):
    """A ring of embers thrown out from `centre`, `p` of the way out."""
    cx, cy = centre
    if p < 0.3:
        r = 14 + 120 * p
        ring = o.geometry.ellipse((cx, cy), r, r * 0.9).mask & ~(
            o.geometry.ellipse((cx, cy), r - 2.0, r * 0.9 - 2.0).mask
        )
        o.draw(
            o.geometry._flat(ring),
            HEART[3] if p < 0.15 else HEART[1],
            group="ring",
            lines=False,
            outline=False,
        )
    hot, dim = [], []
    for k in range(count):
        a = TAU * k / count + 0.3 * math.sin(k * 2.9)
        speed = 0.55 + 0.45 * abs(math.sin(k * 1.7))
        d = reach * speed * (1 - (1 - min(p, 1.0)) ** 2)
        x = cx + d * math.cos(a)
        y = cy + d * math.sin(a) + 30 * p * p
        if p < 0.85 - 0.3 * (k % 3) / 3:
            pts = hot if k % 2 == 0 and p < 0.5 else dim
            pts.append((x, y))
            if p < 0.4:
                pts.append((x - 1.5 * math.cos(a), y - 1.5 * math.sin(a)))
    if hot:
        _dots(o, hot, HEART[4], group="burst_hot", lines=False, outline=False)
    if dim:
        _dots(o, dim, HEART[2], group="burst_dim", lines=False, outline=False)


def draw(q: Pose) -> Canvas:
    f = Lit(
        size=(WIDTH, HEIGHT),
        style=Style(rim=RIM, rim_strength=RIM_STRENGTH, outline=OUTLINE),
    )
    g = f.geometry
    t = q.t
    lift = _lift(q)  # the breath lifts the upper body
    sway = q.sway + q.jolt

    # The skeleton: the hump, the shoulders, the neck thrust forward, the hood.
    hump = (MID - 10.0, 86.0 - lift)
    back_sh = (MID - 16.0, 108.0 - lift)
    near_sh = (MID + 36.0, 108.0 - lift)
    hood = (MID + 44.0 + sway, 70.0 - lift * 1.2)
    chest = (MID + 10.0, 166.0 - 0.6 * lift)

    # --- the floor's shadow, and smoke shed along it ---------------------------
    shade = g.ellipse((MID + 8, FLOOR - 0.5), 98, 3.0).mask
    core = g.ellipse((MID + 8, FLOOR - 0.5), 70, 3.0).mask
    checker = (g.xx.astype(int) + g.yy.astype(int)) % 2 == 0
    f.draw(g._flat(shade & (core | checker)), SHADOW, group="shadow", lines=False)
    for k in range(5):
        ph = (t + k / 5) % 1.0
        x = HEM_BACK + 8 + k * 32 - 22 * ph
        y = FLOOR - 4 - 7 * ph
        f.ellipse(
            (x, y),
            (6 + 8 * ph, 2.5 + 2 * ph * (1 - ph)),
            SMOKE,
            group="smoke",
            lines=False,
            outline=False,
        )

    # --- the crook's smear, and the pole, planted ahead of it -----------------
    if q.trail:
        _trail(f, q.trail)
    if q.topple is None:
        hang = _pole(f, q)
        f.lamp_at = (hang[0], hang[1] + 18)
    else:
        f.under = Lit(size=(WIDTH, HEIGHT), style=f.style)
        _pole(f.under, q)

    # --- the far arm, hanging past its knees, behind the robe ---------------
    far_elbow = (MID - 46.0 + 0.5 * q.far[0], 168.0 - 0.5 * lift + 0.5 * q.far[1])
    far_wrist = (MID - 62.0 + q.far[0], 214.0 - 0.3 * lift + q.far[1])
    f.ribbon(
        [back_sh, far_elbow, far_wrist],
        [22.0, 16.0, 15.0],
        ROBE_DEEP,
        twist=[-0.2, -0.3, -0.1],
        group="far_sleeve",
    )
    # The cuff hangs open below the wrist.
    f.polygon(
        [
            (far_wrist[0] - 8, far_wrist[1] - 6),
            (far_wrist[0] + 8, far_wrist[1] - 2),
            (far_wrist[0] + 6, far_wrist[1] + 9),
            (far_wrist[0] - 1, far_wrist[1] + 14 + wave(t, 1, 0.5)),
            (far_wrist[0] - 9, far_wrist[1] + 5),
        ],
        ROBE_DEEP,
        normal=(-0.3, 0.2, 1),
        bulge=0.4,
        group="far_sleeve",
    )
    wrist = (far_wrist[0] - 1, far_wrist[1] + 7)
    f.ellipse(wrist, (3.6, 2.6), VOID, group="far_sleeve", lines=False)
    _claws(f, wrist, q.curl)

    # --- the robe ---------------------------------------------------------
    tips = []
    for k in range(TATTERS):
        u = k / (TATTERS - 1)
        x = HEM_BACK + (HEM_FRONT - HEM_BACK) * u
        flutter = wave(t, 1, -0.6 * u + 0.07 * k)
        tips.append((x + 1.8 * flutter, FLOOR - 1 - 1.2 * max(0.0, flutter)))
    outline = [hump, (hump[0] - 20, hump[1] + 30), (MID - 42, 180), (MID - 58, 250)]
    outline.append((HEM_BACK - 4, FLOOR - 16))
    for k, (x, y) in enumerate(tips):
        outline.append((x, y))
        if k < TATTERS - 1:
            nx = (x + tips[k + 1][0]) / 2
            ny = y - TATTER_LIFT[k] - 2 * wave(t, 1, 0.13 * k)
            outline.append((nx, ny))
    outline += [
        (HEM_FRONT + 3, FLOOR - 14),
        (MID + 60, 250),
        (MID + 44, 196),
        (MID + 42, 160),
        (near_sh[0] + 10, near_sh[1] + 6),
        (near_sh[0], near_sh[1] - 8),
    ]
    robe = g.poly(outline, normal=(-0.2, -0.3, 1), bulge=0.55)
    f.draw(robe, ROBE, group="robe")
    # Long folds from the waist to the tatters' points.
    for k in (1, 3, 5, 7, 9, 11):
        x, y = tips[k]
        top_ = (MID - 18 + 3.2 * k, 176)
        bend = ((top_[0] + x) / 2 + 0.12 * (x - MID), (top_[1] + y) / 2)
        f.ribbon(
            [top_, bend, (x, y - 6)],
            [2.0, 4.0, 5.0],
            ROBE,
            group="robe",
            clip=robe.mask,
            light_bias=-0.3 if k % 4 == 1 else 0.12,
        )

    # --- the chest, open: ribs over the stolen light -------------------------
    cx, cy = chest
    gap = 1.0 + 0.06 * q.breath
    lips = [
        (cx + 2, cy - 38 * gap),
        (cx + 19 * gap, cy - 14),
        (cx + 20 * gap, cy + 10),
        (cx + 5, cy + 40 * gap),
        (cx - 14 * gap, cy + 12),
        (cx - 15 * gap, cy - 12),
    ]
    hollow = g.poly(lips)
    f.draw(hollow, VOID, group="hollow", lines=False)
    b = max(q.beat, q.flare)
    lit = q.heart
    hx, hy = cx + 3, cy + 3
    if lit > 0.15:
        # The inside of the chest, banked red: the light fills the cage, so
        # every rib stands dark against it, and is brightest round the heart.
        f.ellipse(
            (cx + 3, cy + 3),
            (15 + 2 * b, 30 + 3 * b),
            HEART[0],
            group="heart",
            clip=hollow.mask,
            lines=False,
        )
    if lit >= 1.0:
        # The heart: a bloom of light with a hot core, swelling on each thump.
        r = 8.0 + 2.5 * b + 3.0 * q.flare
        f.ellipse(
            (hx, hy), (r + 4, r * 1.2 + 5), HEART[1], group="heart", clip=hollow.mask
        )
        f.ellipse(
            (hx, hy),
            (r, r * 1.2),
            HEART[3 if b < 0.5 else 4],
            group="heart",
            clip=hollow.mask,
        )
        f.ellipse(
            (hx + 0.5, hy - 1),
            (2.0 + 2.2 * b + 2.0 * q.flare, 2.8 + 2.8 * b + 3.0 * q.flare),
            CORE if b > 0.3 else HEART[4],
            group="heart",
            clip=hollow.mask,
        )
        f.glows.append((hx, hy, 0.6 + 0.45 * b + 0.3 * q.flare, 20.0 + 8.0 * b))
    elif lit > 0.02:
        # Guttering: a smaller, dimmer coal.
        r = 3.0 + 6.0 * lit
        f.ellipse(
            (hx, hy),
            (r, r * 1.2),
            HEART[min(3, int(1 + lit * 3))],
            group="heart",
            clip=hollow.mask,
        )
        f.ellipse(
            (hx + 0.5, hy - 1),
            (1.0 + 1.5 * lit, 1.5 + 2.0 * lit),
            HEART[min(4, int(2 + lit * 2.5))],
            group="heart",
            clip=hollow.mask,
        )
        f.glows.append((hx, hy, 0.6 * lit, 8.0 + 12.0 * lit))
    # The ribs: a short breastbone and four bars bowed round the light, the
    # cage it is kept in. They part a little as it breathes in.
    f.capsule(
        (cx + 2, cy - 34 * gap),
        (cx + 3, cy - 18),
        2.0,
        RIB,
        end_radius=1.4,
        group="sternum",
    )
    for k in range(4):
        y = cy - 22 + 14.0 * gap * k
        w = 19.0
        droop = 4.0 + 1.5 * k
        pts = [
            (cx - w, y - 5),
            (cx - w * 0.45, y + droop * 0.6),
            (cx + 3, y + droop),
            (cx + w * 0.6, y + droop * 0.5),
            (cx + w + 2, y - 6),
        ]
        f.ribbon(
            pts,
            [2.2, 3.2, 3.4, 3.0, 2.0],
            RIB,
            group=f"rib{k}",
            clip=hollow.mask,
            light_bias=-0.2,
        )
    # Embers leaking between the ribs and rising.
    sparks = []
    for k in range(7):
        ph = (t * 2 + k * 0.29) % 1.0
        if ph < 0.8 and k < 7 * lit + 0.01:
            sparks.append(
                (
                    cx + 4 + 9 * math.sin(k * 2.3) + 4 * math.sin(TAU * ph + k),
                    cy - 20 - 70 * ph - 6 * (k % 3),
                )
            )
    # The robe's lips over the hollow's edges, a fold each.
    f.ribbon(
        [lips[0], (cx - 14 * gap, cy - 12), (cx - 13 * gap, cy + 12), lips[3]],
        [2.0, 3.5, 3.5, 2.0],
        ROBE,
        twist=[0.4, 0.5, 0.5, 0.4],
        group="lip_back",
    )
    f.ribbon(
        [lips[0], (cx + 19 * gap, cy - 14), (cx + 20 * gap, cy + 10), lips[3]],
        [2.0, 3.5, 3.5, 2.0],
        ROBE,
        twist=[-0.5, -0.6, -0.6, -0.4],
        group="lip_front",
    )

    # --- the mantle over the shoulders, its hem in tatters -----------------
    mantle = [
        (hump[0] - 10, hump[1] + 2),
        (hump[0] - 2, hump[1] - 8),
        (hump[0] + 14, hump[1] - 10),
        (hump[0] + 28, hump[1] - 5),
        (hood[0] - 14, hood[1] + 6),
        (near_sh[0] + 12, near_sh[1] + 2),
        (near_sh[0] + 14, near_sh[1] + 18),
        (near_sh[0] + 4, near_sh[1] + 12),
        (near_sh[0] - 2, near_sh[1] + 26 + wave(t, 1, 0.2)),
    ]
    mantle += [
        (MID + 6, 136 - lift + 2 * wave(t, 1, 0.3)),
        (MID - 2, 130 - lift),
        (MID - 10, 146 - lift + 2 * wave(t, 1, 0.4)),
        (MID - 19, 138 - lift),
        (MID - 27, 156 - lift + 2.5 * wave(t, 1, 0.5)),
        (MID - 33, 144 - lift),
        (hump[0] - 26, hump[1] + 50 + 2 * wave(t, 1, 0.6)),
        (hump[0] - 22, hump[1] + 20),
    ]
    f.polygon(mantle, ROBE, normal=(-0.35, -0.6, 1), bulge=0.7, group="mantle")
    # A crease from the hump down the back of the mantle.
    f.ribbon(
        [(hump[0] + 4, hump[1] + 6), (MID - 4, 112 - lift), (MID - 8, 127 - lift)],
        [2.0, 3.0, 2.0],
        ROBE,
        group="mantle",
        light_bias=-0.3,
    )

    # --- the cowl, thrust out ahead, its peak hooked forward ------------------
    hx, hy = hood
    cowl = g.ellipse((hx - 2, hy + 2), 21, 25)
    f.draw(cowl, ROBE, group="hood")
    tip = 1.5 * sway
    f.polygon(
        [
            (hx - 20, hy - 2),
            (hx - 16, hy - 22),
            (hx - 7, hy - 34),
            (hx + 5 + 0.5 * tip, hy - 41),
            (hx + 16 + tip, hy - 40),
            (hx + 23 + tip, hy - 33),
            (hx + 18 + tip, hy - 30),
            (hx + 10, hy - 27),
            (hx + 15, hy - 12),
        ],
        ROBE,
        normal=(-0.45, -0.5, 1),
        bulge=0.45,
        group="hood",
    )
    face = g.ellipse((hx + 9, hy + 4), 11, 17)
    f.draw(face, VOID, group="face", clip=cowl.mask, lines=False)
    # The brim's lip over the hollow.
    f.ribbon(
        [(hx - 2, hy - 15), (hx + 9, hy - 14), (hx + 19, hy - 6)],
        [3.0, 3.6, 2.6],
        ROBE,
        group="hood",
        twist=[0.0, -0.3, -0.5],
    )
    # The eyes: two slits and a dimmer third under them.
    if q.eyes > 0.05:
        burn = max(0.0, q.eyes - 1.0)
        open_ = min(1.0, q.eyes)
        tall = 2.8 * (1 - 0.75 * q.squint) * open_ + 1.2 * burn
        for ex, ey in ((hx + 8, hy - 2), (hx + 18, hy - 1)):
            f.capsule(
                (ex - 1.2, ey - tall * 0.3),
                (ex + 1.2, ey + tall * 0.3),
                0.6 + 0.55 * tall,
                EYE_HOT if burn > 0.5 else EYE if open_ > 0.5 else EYE_DIM,
                group="eye",
                lines=False,
            )
        f.ellipse(
            (hx + 13, hy + 7),
            (1.0, (0.8 + 0.6 * (1 - q.squint)) * open_ + 0.5 * burn),
            EYE_DIM,
            group="eye",
            lines=False,
        )
        f.glows.append((hx + 12, hy, 0.4 * open_ + 0.3 * burn, 9.0 + 4 * burn))

    # --- the near arm, gripping the pole -------------------------------------
    g0 = _grip0(q)
    grip = (g0[0] + q.grip[0], g0[1] + q.grip[1])
    elbow = (MID + 64.0, 160.0 - 0.6 * lift)
    cw = (grip[0] - 9, grip[1] + 6)
    if q.grip != (0.0, 0.0):
        # The elbow follows the hand: where it would bend for the hand now,
        # less where it would bend for the hand at rest.
        rest = _elbow(near_sh, (g0[0] - 9, g0[1] + 6))
        now = _elbow(near_sh, cw)
        elbow = (elbow[0] + now[0] - rest[0], elbow[1] + now[1] - rest[1])
    f.ribbon(
        [near_sh, elbow, cw],
        [18.0, 14.0, 12.0],
        ROBE,
        twist=[0.2, 0.0, -0.3],
        group="sleeve",
    )
    # The cuff falls open under the forearm.
    f.polygon(
        [
            (cw[0] - 16, cw[1] - 1),
            (cw[0] + 3, cw[1] - 8),
            (cw[0] + 5, cw[1] + 4),
            (cw[0] - 1, cw[1] + 20 + 1.5 * wave(t, 1, 0.6)),
            (cw[0] - 6, cw[1] + 13),
            (cw[0] - 12, cw[1] + 25 + 2.0 * wave(t, 1, 0.7)),
            (cw[0] - 15, cw[1] + 12),
            (cw[0] - 20, cw[1] + 6),
        ],
        ROBE,
        normal=(-0.2, 0.3, 1),
        bulge=0.4,
        group="sleeve",
    )
    f.ellipse(
        (cw[0] + 2, cw[1] - 1),
        (2.2, 4.5),
        VOID,
        rotation=-0.5,
        group="sleeve",
        lines=False,
    )
    # Bone fingers wrapped round the pole, the knuckles standing out; turned
    # with the pole when it turns in the hand.
    turn = q.pole_rot if q.topple is None else 0.0

    def held(p):
        return _rot([p], grip, turn)[0] if turn else p

    for k in range(4):
        y = grip[1] - 5 + 3.4 * k
        f.capsule(
            held((grip[0] - 5, y + 1.5)),
            held((grip[0] + 3.2, y - 0.5)),
            1.3,
            BONE,
            end_radius=1.0,
            group=f"finger{k}",
            light_bias=-0.1,
        )
    f.capsule(
        held((grip[0] - 3, grip[1] - 8)),
        held((grip[0] + 2.5, grip[1] - 10)),
        1.1,
        BONE,
        group="thumb",
    )

    # --- embers over everything ------------------------------------------------
    if sparks:
        _dots(f, sparks[:4], HEART[2], group="sparks", lines=False, outline=False)
        _dots(f, sparks[4:], HEART[1], group="sparks", lines=False, outline=False)

    # --- what it does to itself, and what it throws ---------------------------
    f.squash, f.spread, f.dissolve = q.squash, q.spread, q.dissolve
    if q.vapor > 0.02 or q.burst >= 0.0 or q.smash >= 0.0:
        f.over = Canvas(size=(WIDTH, HEIGHT), style=f.style)
        f.over.geometry.xx -= OX
        f.over.geometry.yy -= OY
        if q.vapor > 0.02:
            _vapor(f.over, q)
        if q.burst >= 0.0:
            _burst(f.over, (cx + 3, cy + 3), q.burst, count=40, reach=130.0)
            _burst(f.over, f.lamp_at, q.burst, count=14, reach=50.0)
        if q.smash >= 0.0:
            tf, _ = _pole_tf(q)
            end = tf((TOP0[0], TOP0[1]))
            _burst(f.over, (end[0] + 10, FLOOR - 6), q.smash, count=14, reach=30.0)
    return f


def _elbow(shoulder, wrist):
    """Where the near arm's elbow bends, below the line to the wrist."""
    dx, dy = wrist[0] - shoulder[0], wrist[1] - shoulder[1]
    d = math.hypot(dx, dy)
    reach = min(max(d, abs(UPPER_ARM - FOREARM) + 1), UPPER_ARM + FOREARM - 0.5)
    a = (UPPER_ARM**2 - FOREARM**2 + reach**2) / (2 * reach)
    h = math.sqrt(max(0.0, UPPER_ARM**2 - a * a))
    ux, uy = dx / d, dy / d
    mx, my = shoulder[0] + ux * a, shoulder[1] + uy * a
    return max(
        [(mx - uy * h, my + ux * h), (mx + uy * h, my - ux * h)], key=lambda e: e[1]
    )


def _claws(f: Canvas, wrist, curl: float):
    """The far hand: a narrow palm and four long bone fingers with hooked
    tips, curling toward the robe as they close."""
    wx, wy = wrist
    palm = (wx - 1, wy + 5)
    f.ellipse(palm, (3.6, 5.0), BONE, rotation=0.2, group="far_hand", light_bias=-0.3)
    for k in range(4):
        a = math.pi / 2 + 0.3 - 0.22 * k  # pointing down, fanned
        a0 = a + 0.25 * curl
        base = (palm[0] + 2.4 * math.cos(a), palm[1] + 3.0 * math.sin(a))
        first = 12.0 - abs(k - 1.3) * 1.4
        mid = (base[0] + first * math.cos(a0), base[1] + first * math.sin(a0))
        a1 = a0 + 0.9 * curl
        tip = (mid[0] + 10.0 * math.cos(a1), mid[1] + 10.0 * math.sin(a1))
        a2 = a1 + 0.5 + 0.6 * curl
        hook = (tip[0] + 4.0 * math.cos(a2), tip[1] + 4.0 * math.sin(a2))
        f.capsule(
            base, mid, 1.4, BONE, end_radius=1.1, group="far_hand", light_bias=-0.25
        )
        f.capsule(
            mid, tip, 1.1, BONE, end_radius=0.8, group="far_hand", light_bias=-0.25
        )
        f.capsule(
            tip, hook, 0.8, BONE, end_radius=0.4, group="far_hand", light_bias=-0.1
        )
    # The thumb, short, hooked back.
    f.capsule(
        (palm[0] + 2, palm[1]),
        (palm[0] + 5, palm[1] + 6),
        1.0,
        BONE,
        group="far_hand",
        light_bias=-0.3,
    )


# --- the effects ------------------------------------------------------------------


def _effect_canvas(name: str) -> Lit:
    w, h = EFFECTS[name][3]
    return Lit(size=(w, h), style=Style(rim=RIM, rim_strength=0.3, outline=OUTLINE))


def _plain(f: Lit):
    """An effect is drawn in its own cell's coordinates."""
    f.geometry.xx += OX
    f.geometry.yy += OY
    return f


def draw_lamp(i: int) -> Canvas:
    """One of the city's dead street lanterns, falling: a hanging ring on
    its cap, the ember inside it flickering, the whole turning a little."""
    n = EFFECTS["lamp"][0]
    f = _plain(_effect_canvas("lamp"))
    w, h = EFFECTS["lamp"][3]
    t = i / n
    scale = 1.82
    hang = (w / 2, 6.0)
    swing = 0.06 * wave(t, 1)
    # The ring it hung from.
    ring = _rot([(hang[0], hang[1] - 2.5)], hang, swing)[0]
    f.ellipse(ring, (3.2, 3.2), IRON, group="ring")
    f.ellipse(ring, (1.6, 1.6), VOID, group="ring_hole", lines=False, outline=False)
    flicker = 0.5 + 0.5 * abs(wave(t, 2, 0.1)) * (0.7 + 0.3 * wave(t, 3))
    gmask = _lantern(f, hang, swing, scale=scale, ember=flicker, tag="l_")
    # A glint down the smoked glass.
    a, b = _rot(
        [
            (hang[0] - 4.5 * scale, hang[1] + 10 * scale),
            (hang[0] - 4.0 * scale, hang[1] + 15 * scale),
        ],
        hang,
        swing,
    )
    f.capsule(a, b, 0.6, GLINT, group="glint", lines=False, outline=False, clip=gmask)
    return f


def draw_lamp_burst(i: int) -> Canvas:
    """A lantern smashing on the floor: a red flare splashed up off it, the
    glass and the iron thrown out and settling, embers rising, all of it
    gone by the last frame but a few shards."""
    n = EFFECTS["lamp_burst"][0]
    f = _plain(_effect_canvas("lamp_burst"))
    w, h = EFFECTS["lamp_burst"][3]
    floor = h - 1
    cx = w / 2
    p = i / (n - 1)
    # The flare: tongues of light splashed up and out, shrinking.
    flare = 1.0 - smooth(p / 0.75)
    if flare > 0.02:
        for k in range(7):
            a = -math.pi / 2 + (k - 3) * 0.38
            length = (18 + 22 * abs(math.cos(k * 1.3))) * (0.3 + 0.7 * flare)
            length *= 0.55 + 0.45 * smooth(p / 0.12)
            base = (cx + (k - 3) * 2.5, floor - 2)
            tip = (base[0] + length * math.cos(a), base[1] + length * math.sin(a))
            f.capsule(
                base,
                tip,
                (3.5 + 2.5 * flare) * (1 - 0.3 * abs(k - 3) / 3),
                HEART[1 if flare < 0.4 else 2],
                end_radius=0.8,
                group=f"tongue{k}",
                lines=False,
            )
            if flare > 0.35:
                mid = ((base[0] + tip[0]) / 2, (base[1] + tip[1]) / 2)
                f.capsule(
                    base,
                    mid,
                    1.5 + 1.5 * flare,
                    HEART[3 if flare < 0.75 else 4],
                    end_radius=0.6,
                    group=f"tongue_hot{k}",
                    lines=False,
                )
        f.ellipse(
            (cx, floor - 3),
            (6 + 14 * flare, 3 + 5 * flare),
            CORE if flare > 0.7 else HEART[3],
            group="core",
            lines=False,
        )
        f.glows.append((cx, floor - 6, 0.6 * flare, 24.0))
    # The pool of light left on the floor.
    pool = (1 - smooth((p - 0.3) / 0.7)) * smooth(p / 0.1)
    if pool > 0.05:
        f.ellipse(
            (cx, floor - 0.5),
            (16 + 26 * p, 2.0),
            HEART[0 if pool < 0.5 else 1],
            group="pool",
            lines=False,
        )
    # The shards: glass and iron in arcs, settling on the floor.
    for k in range(12):
        a = -math.pi / 2 + (k - 5.5) * 0.26
        speed = 30 + 16 * abs(math.sin(k * 2.1))
        s = min(p * 1.25, 1.0)
        x = cx + speed * math.cos(a) * s * 1.3
        y = floor - 3 + speed * math.sin(a) * s * 1.4 + 52 * s * s
        y = min(y, floor - 1.5)
        size = 2.6 if k % 3 else 3.4
        mat = IRON if k % 3 == 0 else SMOKE_GLASS
        if p > 0.85 and k % 2:
            continue
        spin = k * 1.3 + p * 9 * (1 - s)
        pts = [
            (x + size * math.cos(spin), y + size * math.sin(spin)),
            (
                x + size * 0.6 * math.cos(spin + 2.2),
                y + size * 0.6 * math.sin(spin + 2.2),
            ),
            (
                x + size * 0.9 * math.cos(spin + 4.0),
                y + size * 0.9 * math.sin(spin + 4.0),
            ),
        ]
        f.polygon(pts, mat, group=f"shard{k}")
        if k % 3 != 0 and p < 0.75:
            f.ellipse((x, y), 0.6, GLINT, group=f"glint{k}", lines=False, outline=False)
    # Embers rising off it.
    hot, dim = [], []
    for k in range(10):
        ph = p * 1.2 - k * 0.04
        if 0 < ph < 1:
            x = cx + (k - 4.5) * 6 + 4 * math.sin(ph * 6 + k)
            y = floor - 6 - 50 * ph
            (hot if ph < 0.4 else dim).append((x, y))
    if hot:
        _dots(f, hot, HEART[3], group="ember_hot", lines=False, outline=False)
    if dim:
        _dots(f, dim, HEART[1], group="ember_dim", lines=False, outline=False)
    return f


def draw_mark(i: int) -> Canvas:
    """The light on the floor where a lamp will land: a thin ring that
    tightens and brightens over a faint pool, embers rising off it."""
    n = EFFECTS["mark"][0]
    f = _plain(_effect_canvas("mark"))
    w, h = EFFECTS["mark"][3]
    floor = h - 1
    cx = w / 2
    p = i / (n - 1)
    rx = 46.0 - 10.0 * smooth(p)
    ry = 4.5 - 0.8 * smooth(p)
    level = min(4, int(p * 4.6))
    g = f.geometry
    if p > 0.15:
        pool = g.ellipse((cx, floor - ry), rx - 2, ry - 1.0).mask
        checker = (g.xx.astype(int) + g.yy.astype(int)) % 2 == 0
        f.draw(
            g._flat(pool & (checker if p < 0.7 else np.ones_like(pool))),
            HEART[0],
            group="pool",
            lines=False,
            outline=False,
        )
    outer = g.ellipse((cx, floor - ry), rx, ry).mask
    inner = g.ellipse((cx, floor - ry), rx - 1.6, ry - 1.2).mask
    ring = outer & ~inner
    if p < 0.12:
        # Faint at first: only every other pixel of it.
        ring &= (g.xx.astype(int) % 2) == 0
    f.draw(g._flat(ring), HEART[level], group="ring", lines=False, outline=False)
    if p > 0.6:
        core = g.ellipse((cx, floor - ry), 6 + 8 * p, 1.2).mask
        f.draw(g._flat(core), HEART[2 + (p > 0.85)], group="core", lines=False)
    # Embers rising off the ring, more as it brightens.
    hot, dim = [], []
    for k in range(9):
        if k > p * 10:
            continue
        a = TAU * k / 9 + 0.4
        ph = (p * 1.5 + k * 0.31) % 1.0
        x = cx + rx * 0.85 * math.cos(a)
        y = floor - ry + ry * math.sin(a) - 18 * ph
        (hot if k % 3 == 0 else dim).append((x, y))
    if hot:
        _dots(f, hot, HEART[3], group="ember_hot", lines=False, outline=False)
    if dim:
        _dots(f, dim, HEART[2], group="ember_dim", lines=False, outline=False)
    return f


EFFECT_DRAW = {"lamp": draw_lamp, "lamp_burst": draw_lamp_burst, "mark": draw_mark}


# --- export -----------------------------------------------------------------------

ASSETS = Path(__file__).resolve().parents[2] / "src/assets"


def clip_frames(clip: str):
    n = CLIPS[clip][0]
    return [as_pixels(draw(pose_at(clip, i)).render()) for i in range(n)]


def export(output=ASSETS / "enemies" / TYPE_ID):
    """One sheet per clip, every clip the same height (the floor on the
    bottom row) and the anchor on the middle column of every frame, a clip's
    frames as wide as its farthest reach from the anchor either way; then
    the effects, one strip each."""
    from PIL import Image

    output = Path(output)
    output.mkdir(parents=True, exist_ok=True)
    shots = {clip: [img for img, _ in clip_frames(clip)] for clip in CLIPS}
    ink = np.zeros((HEIGHT, WIDTH), dtype=bool)
    for frames in shots.values():
        for img in frames:
            ink |= img[..., 3] > 0
    top = int(np.nonzero(ink.any(axis=1))[0].min())
    height = HEIGHT - top
    mid = ANCHOR + OX
    lines = []
    widths = {}
    for clip, frames in shots.items():
        cols = np.zeros(WIDTH, dtype=bool)
        for img in frames:
            cols |= (img[..., 3] > 0).any(axis=0)
        used = np.nonzero(cols)[0]
        half = max(mid - int(used.min()), int(used.max()) + 1 - mid) + 2
        pad = max(0, half - min(mid, WIDTH - mid))
        cut = (slice(top, HEIGHT), slice(pad + mid - half, pad + mid + half))
        width = 2 * half
        if width * len(frames) > 16384:
            raise ValueError(
                f"{clip}: {len(frames)} frames of {width} px overflow a row"
            )
        sheet = np.zeros((height, width * len(frames), 4), dtype=np.uint8)
        for k, img in enumerate(frames):
            sheet[:, k * width : (k + 1) * width] = np.pad(
                img, ((0, 0), (pad, pad), (0, 0))
            )[cut]
        Image.fromarray(sheet).save(output / f"{clip}.png")
        n, fps, loops = CLIPS[clip]
        widths[clip] = width
        strike = STRIKE_FRAMES.get(clip)
        lines.append(
            f"  {clip}: frame {width}x{height}, {n} frames, {fps:.0f} fps"
            + (", loops" if loops else "")
            + (f", strike frame {strike}" if strike is not None else "")
        )
    # The hood and eyes, on the idle's first frame.
    q = pose_at("idle", 0)
    hx = MID + 44.0 + q.sway
    hy = 70.0 - _lift(q) * 1.2
    size = 52
    head_x = round(hx + 4 - size / 2) + OX - (mid - widths["idle"] // 2)
    head_y = round(hy - 6 - size / 2) + OY - top
    print(f"--- {TYPE_ID} ({TITLE}, {HEIGHT_H} H) -> {output} ---")
    print(
        f"sheets ({height} px tall, feet on the bottom row, {PX_PER_H:.0f} px to the H):"
    )
    print("\n".join(lines))
    left = mid - widths["idle"] // 2
    heart = (MID + 13.0, 169.0 - 0.6 * _lift(q))
    end = _crook_end(pose_at("sweep", STRIKE_FRAMES["sweep"]))
    print(
        "anchor: column frame_width / 2 of every frame (the body's middle, "
        "under the heart); feet on the bottom row"
    )
    print(
        f"heart (weak point) centre in idle frames: x {round(heart[0]) + OX - left}, "
        f"y {round(heart[1]) + OY - top} (about 34 x 60 px of opening)"
    )
    print(
        f"sweep: the crook is {(end[0] - ANCHOR) / PX_PER_H:.2f} H ahead of the "
        "anchor on its strike frame, along the floor"
    )
    print(f"head_px: {{ x: {head_x}, y: {head_y}, size: {size} }}  (in idle frames)")
    print(f"sprite scale (48 world px to the H): {48.0 / PX_PER_H:.7f}")
    print("effects (single-row strips):")
    for name, (n, fps, loops, (w, h)) in EFFECTS.items():
        strip = np.zeros((h, w * n, 4), dtype=np.uint8)
        for k in range(n):
            img, _ = as_pixels(EFFECT_DRAW[name](k).render())
            strip[:, k * w : (k + 1) * w] = img
        Image.fromarray(strip).save(output / f"{name}.png")
        print(
            f"  {name}: frame {w}x{h}, {n} frames, {fps:.0f} fps"
            + (", loops" if loops else ", one-shot")
        )


# --- preview -----------------------------------------------------------------

DUSK = (24, 20, 44)
PREVIEWS = Path(__file__).resolve().parents[2] / "target" / "ch2-boss-concepts"


def _over(img, em, k):
    from art.hero.render import bloom_over

    h, w = img.shape[:2]
    bg = np.broadcast_to(np.array(DUSK, dtype=np.float64), (h * k, w * k, 3))
    return bloom_over(img, em, bg, k)


def preview_clip(clip: str, scale: int = 2):
    from art.hero.render import save_gif

    frames = clip_frames(clip)
    seen = np.zeros((HEIGHT, WIDTH), dtype=bool)
    for img, _ in frames:
        seen |= img[..., 3] > 0
    ys, xs = np.nonzero(seen)
    y0 = max(0, ys.min() - 6)
    x0, x1 = max(0, xs.min() - 6), min(WIDTH, xs.max() + 7)
    PREVIEWS.mkdir(parents=True, exist_ok=True)
    gif = PREVIEWS / f"lamplighter_{clip}.gif"
    images = [_over(i[y0:, x0:x1], e[y0:, x0:x1], scale) for i, e in frames]
    save_gif(gif, images, CLIPS[clip][1])
    print(gif)
    return gif


def preview_effect(name: str, scale: int = 4):
    from art.hero.render import save_gif

    n, fps, _, _ = EFFECTS[name]
    frames = [as_pixels(EFFECT_DRAW[name](k).render()) for k in range(n)]
    gif = PREVIEWS / f"lamplighter_{name}.gif"
    save_gif(gif, [_over(i, e, scale) for i, e in frames], fps)
    print(gif)
    return gif


def preview(scale: int = 3):
    """The approved concept's idle GIF and still (the hero beside it)."""
    from PIL import Image

    from art.hero.render import save_gif

    root = Path(__file__).resolve().parents[2]
    PREVIEWS.mkdir(parents=True, exist_ok=True)
    frames = clip_frames("idle")
    seen = np.zeros((HEIGHT, WIDTH), dtype=bool)
    for img, _ in frames:
        seen |= img[..., 3] > 0
    ys, xs = np.nonzero(seen)
    y0 = max(0, ys.min() - 6)
    x0, x1 = max(0, xs.min() - 6), min(WIDTH, xs.max() + 7)
    cut = [(i[y0:, x0:x1], e[y0:, x0:x1]) for i, e in frames]
    gif = PREVIEWS / "boss_lamplighter.gif"
    save_gif(gif, [_over(i, e, scale) for i, e in cut], CLIPS["idle"][1])
    hero = np.asarray(
        Image.open(root / "src/assets/player/sheets/idle.png").convert("RGBA")
    )[:, :128]
    hys, hxs = np.nonzero(hero[..., 3])
    hero = hero[hys.min() :, hxs.min() : hxs.max() + 1]
    img, em = cut[0]
    pad = 14
    h = img.shape[0]
    w = hero.shape[1] + pad * 2 + img.shape[1]
    canvas = np.zeros((h, w, 4), dtype=np.uint8)
    hem = np.zeros((h, w), dtype=bool)
    canvas[h - hero.shape[0] :, pad : pad + hero.shape[1]] = hero
    canvas[:, pad * 2 + hero.shape[1] :] = img
    hem[:, pad * 2 + hero.shape[1] :] = em
    Image.fromarray(_over(canvas, hem, scale + 1)).save(
        PREVIEWS / "boss_lamplighter_still.png"
    )
    return gif


if __name__ == "__main__":
    import sys

    names = sys.argv[1:] or [*CLIPS, *EFFECTS]
    for name in names:
        if name in CLIPS:
            preview_clip(name)
        else:
            preview_effect(name)
