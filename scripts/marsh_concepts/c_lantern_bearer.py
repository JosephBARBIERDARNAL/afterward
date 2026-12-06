"""C — The Lantern Bearer.

The thing the chapter is named after: a stooped, ragged body carrying a
marsh-light cupped in both hands at its chest. It is the only enemy in
Lantern Marsh that is lit from the front, because it carries its own light,
and that is the whole of the design — the glow throws the underside of its
cowl and the inside of its arms into relief, so you read a face and two
hands out of what is otherwise a hole in the room.

- the light is held low and forward in two long hands, so the silhouette is
  a hunch with a hole burned through the middle of it: nothing else in the
  chapter has a gap in its body;
- the cowl hangs out over the light and catches it from below, which lights
  a jaw and nothing else — a face implied, never drawn;
- a hem of tatters that never quite reaches the floor, so it drifts rather
  than walks, the way the warden used to before it was put down on its feet;
- the light breathes. It is the tell and the health bar at once: it swells
  and whitens before the thing throws it, and the body goes dark and
  readable-as-harmless for the beat afterwards while it rekindles;
- the arms are the only straight lines on it, which points them, and the
  light, at whatever it is facing.

The idle is two slow drifts up and down, the tatters chasing them late, the
light breathing against them, and one gather near the end of the loop where
the hands draw the light in to the chest and let it back out.
"""

from __future__ import annotations

from palette import (
    BONE,
    GLOW,
    OUTLINE,
    RIM,
    RIM_STRENGTH,
    SHADE,
    SHADE_DEEP,
    SHADE_DEEP_THIN,
    SHADE_THIN,
    VOID,
)
from rig import Frame, capsule, ease_wave, ellipse, poly, pulse, ribbon, smooth

TITLE = "The Lantern Bearer"
HEIGHT_H = 1.04
FRAMES = 56
FPS = 24

GROUND = 127.0
MID = 58.0
# How far the lowest tatter hangs off the floor at rest: it never touches.
HOVER = 5.0
TATTERS = 7


def frame(t: float) -> Frame:
    f = Frame(rim_color=RIM, rim_strength=RIM_STRENGTH, outline=OUTLINE)

    # Two drifts over the loop; the tatters chase them a fifth of a cycle
    # late, so the hem is always answering a move the body has finished.
    drift = ease_wave(t, 2)
    lag = ease_wave(t, 2, -0.2)
    # Once a loop the hands draw the light in and let it back out: the shape
    # the throw is wound up from.
    gather = smooth(pulse(t, 0.74, 0.18))
    breath = 0.5 + 0.5 * ease_wave(t, 2, -0.1)
    burn = 0.55 + 0.45 * breath + 0.6 * gather

    rise = round(2.5 * drift)

    def p(x, y):
        return (x, y - rise)

    # --- the hem ------------------------------------------------------------
    # Drawn first and deepest: what hangs behind the body and under it.
    hem_y = GROUND - HOVER
    for i in range(TATTERS):
        u = (i / (TATTERS - 1)) * 2 - 1
        root = p(MID + u * 13.0, 86.0)
        length = 22.0 - 7.0 * abs(u) + (3.0 if i % 2 else 0.0)
        swing = lag * (3.0 + 2.0 * abs(u))
        mid = (root[0] + u * 3.0 - swing * 0.5, root[1] + length * 0.5)
        tip = (root[0] + u * 6.0 - swing, min(hem_y, root[1] + length))
        mat = SHADE_DEEP_THIN if i % 2 else SHADE_THIN
        f.draw(ribbon([root, mid, tip], [7.0, 4.5, 1.0]), mat, group=f"tatter{i}")

    # --- the body -----------------------------------------------------------
    # A stoop: shoulders rolled forward over the light, no waist to speak of.
    f.draw(ellipse(p(MID, 84), 15.0, 13.0, rot=0.12), SHADE, group="body")
    f.draw(ellipse(p(MID + 1, 70), 12.5, 10.0, rot=-0.15), SHADE, group="body")

    # --- the cowl -----------------------------------------------------------
    # Its peak leans out over the light; the hollow under it is flat black,
    # and the light is what finds the jaw inside.
    cx, cy = MID + 3, 58
    cowl = poly(
        [
            p(cx - 13, cy + 10),
            p(cx - 11, cy - 5),
            p(cx - 2, cy - 12),
            p(cx + 9, cy - 8),
            p(cx + 13, cy + 3),
            p(cx + 9, cy + 12),
        ],
        normal=(-0.1, -0.35, 1),
        bulge=0.6,
    )
    f.draw(cowl, SHADE, group="cowl")
    f.draw(
        ellipse(p(cx + 4, cy + 4), 7.0, 7.5),
        VOID,
        group="cowl",
        clip=cowl.mask,
        lines=False,
    )
    # The jaw the light picks out of the hollow, and nothing above it.
    f.draw(
        poly([p(cx + 1, cy + 8), p(cx + 9, cy + 6), p(cx + 9, cy + 10), p(cx + 2, cy + 11)]),
        BONE,
        group="jaw",
        clip=cowl.mask,
    )

    # --- the arms -----------------------------------------------------------
    # The one pair of straight lines on the body, out of sleeves that hang
    # open: they point the light at whatever it faces.
    pull = 4.0 * gather
    hands = p(MID + 17 - pull, 86 + round(1.5 * gather))
    far_sh, near_sh = p(MID - 2, 70), p(MID + 7, 72)
    f.draw(capsule(far_sh, (hands[0] - 4, hands[1] - 3), 5.0, 2.6), SHADE_DEEP, group="far_arm")
    f.draw(capsule(near_sh, (hands[0] - 1, hands[1] + 1), 5.4, 2.8), SHADE, group="near_arm")

    # --- the light ----------------------------------------------------------
    # Held between the two hands, swelling as they draw it in. Drawn over the
    # arms so the hands read as cupping it from behind and below.
    size = 5.2 + 1.3 * breath + 2.2 * gather
    f.draw(ellipse(hands, size, size), GLOW, group="light")
    # Two long fingers crossing in front of it: the hole in the silhouette.
    for dy, reach in ((-3.5, 7.5), (1.5, 8.5)):
        f.draw(
            capsule(
                (hands[0] - 3, hands[1] + dy),
                (hands[0] + reach, hands[1] + dy * 0.4),
                1.5,
                0.9,
            ),
            SHADE_THIN,
            group="fingers",
        )
    return f
