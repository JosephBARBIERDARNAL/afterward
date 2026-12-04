"""C — The Riveter, surveyor (rifle unit).

An upright, narrow frame that walked the hull lines marking where the
plates went. Its head is one big camera lens; on its back, a hopper with a
window full of rivet heads; in both hands, the rivet gun, carried at the
hip like a rifle. Winding up, it shoulders the gun, the lens's iris closes
down to a red pinpoint, and the hopper's feed ticks a rivet into place.
"""

from __future__ import annotations

from palette import (
    BRASS,
    EYE_DIM,
    GRILLE,
    HAZARD,
    OUTLINE,
    PISTON,
    PLATE,
    RIM,
    STEEL,
    STEEL_DEEP,
    VOID,
    charge,
    aim,
    eye,
    recoil,
)
from parts import arm, leg
from rig import Frame, capsule, dots, ease_wave, ellipse, poly, wave

TITLE = "The Riveter (surveyor)"
HEIGHT_H = 1.0
FRAMES = 48
FPS = 24


def frame(t: float) -> Frame:
    f = Frame(rim_color=RIM, rim_strength=0.42, outline=OUTLINE)
    # the game's wind-up is 0.4 s: a fifth of the 2 s loop
    hot = charge(t, start=0.66)
    bob = round(0.5 + 0.5 * ease_wave(t, 1))
    # the gun comes up to eye height, sways a little while it is carried,
    # and is thrown back by the shot
    lift = round(14 * aim(t, start=0.66))
    sway = round(0.8 * wave(t, 2)) if hot == 0 and t < 0.66 else 0
    kick = recoil(t)

    def p(x, y):
        return (x, y + bob)

    leg(f, p(74, 129), p(72, 142), (74, 153), 83, "far_leg", near=False, w=(4.6, 3.4, 3.0), pad=(5, 5))
    arm(f, p(76, 105), p(80, 118 - lift), p(92 + kick, 119 - lift + sway), "far_arm", near=False, w=(3.4, 2.8, 2.6))

    # the hopper on its back, a window onto the rivets
    # the hopper rides a beat behind the body
    lag = round(1.0 * ease_wave(t, 1, 0.15))

    def q(x, y):
        return (x, y + bob + lag)

    hop = poly([q(59, 100), q(70, 99), q(71, 122), q(61, 123), q(57, 112)], normal=(-0.3, -0.2, 1), bulge=0.8)
    f.draw(hop, PLATE, group="hopper")
    f.draw(poly([q(61, 104), q(67, 104), q(67, 116), q(61, 116)]), VOID, group="hopper", clip=hop.mask, lines=False)
    # one tick of the feed during the wind-up: a rivet drops into the gun
    feed = 2 if 0.75 <= t < 0.95 else 0
    heads = [q(62 + (i % 2) * 3, 105 + (i // 2) * 3 + feed) for i in range(8)]
    f.draw(dots([h for h in heads if h[1] < 116 + bob + lag]), BRASS, group="hopper")
    f.draw(capsule(p(66, 122), p(78, 124), 1.2), STEEL_DEEP, group="feed")

    # pelvis and a narrow, upright hull
    f.draw(ellipse(p(77, 127), 7.0, 4.0), STEEL_DEEP, group="hips")
    hull = poly([p(70, 127), p(85, 127), p(89, 110), p(86, 100), p(71, 100), p(68, 110)], normal=(-0.15, -0.3, 1), bulge=0.9)
    f.draw(hull, STEEL, group="hull")
    f.draw(poly([p(71, 117), p(86, 116), p(86, 119), p(71, 120)]), HAZARD, group="hull", clip=hull.mask, lines=False)
    f.draw(poly([p(73, 104), p(82, 104), p(82, 107), p(73, 107)]), GRILLE, group="hull", clip=hull.mask, lines=False)
    f.draw(dots([p(84, 108)]), EYE_DIM, group="hull")

    # the camera head on a short neck
    f.draw(capsule(p(79, 101), p(83, 96), 2.6), STEEL_DEEP, group="neck")
    hx, hy = p(85, 92)
    f.draw(ellipse((hx, hy), 8.0, 7.5), PLATE, group="head")
    f.draw(capsule((hx + 6, hy - 6), (hx + 9, hy - 6), 1.4), STEEL_DEEP, group="hood")
    f.draw(ellipse((hx + 3.5, hy), 5.2, 5.2), STEEL_DEEP, group="lens")
    f.draw(ellipse((hx + 4, hy), 4.0, 4.0), VOID, group="lens", lines=False)
    # the lens stays a full disc; an iris of steel closes in round it
    lc = (hx + 4.4, hy)
    f.draw(ellipse(lc, 3.0, 3.0), eye(hot), group="lens")
    aperture = 3.0 - 1.0 * hot
    f.draw(ellipse(lc, 4.0, 4.0), STEEL_DEEP, group="iris", lines=False, clip=~ellipse(lc, aperture, aperture).mask)
    f.draw(dots([(hx - 3, hy + 3), (hx - 1, hy + 3)]), EYE_DIM, group="head")

    leg(f, p(80, 129), p(81, 142), (80, 153), 89, "near_leg", near=True, w=(4.6, 3.4, 3.0), pad=(5, 5))

    # the rivet gun: a long body, a magazine under it, a short heavy barrel
    gy = 117 - lift + sway
    k = kick
    gun = poly([p(78 + k, gy - 3), p(106 + k, gy - 4), p(107 + k, gy + 2), p(92 + k, gy + 3), p(80 + k, gy + 3)], normal=(0, -0.4, 1), bulge=0.5)
    f.draw(gun, STEEL_DEEP, group="gun")
    f.draw(poly([p(90 + k, gy + 2), p(96 + k, gy + 2), p(95 + k, gy + 8), p(90 + k, gy + 8)], bulge=0.4), BRASS, group="mag")
    # the barrel tips up a pixel at the muzzle
    tip = p(115 + k, gy - 2)
    f.draw(capsule(p(106 + k, gy - 1), tip, 2.2, 2.0), PISTON, group="barrel")
    f.draw(ellipse(tip, 1.0, 1.6), VOID, group="barrel", lines=False)
    if hot > 0.3:
        # the muzzle lights with the lens: where the shot will come from
        f.draw(ellipse(tip, 1.6, 1.6), eye(hot), group="muzzle_light")
    f.draw(poly([p(100 + k, gy - 4), p(103 + k, gy - 4), p(103 + k, gy + 2), p(100 + k, gy + 2)]), HAZARD, group="gun", lines=False)
    # the near hand grips the magazine
    sh, el, wr = p(83, 105), p(86, 119 - lift), p(96 + k, gy + 2)
    f.draw(capsule(sh, el, 3.6, 3.0), STEEL, group="near_arm")
    f.draw(ellipse(el, 3.6, 3.6), PISTON, group="near_arm")
    f.draw(capsule(el, wr, 3.0, 2.8), STEEL, group="near_arm")
    return f
