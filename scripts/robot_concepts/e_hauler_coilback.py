"""E — The Hauler, coilback (heavy unit).

A dock loader, all shoulders: a wide hull on two short thick legs, long arms
hanging to its knees, no head but a visor slot cut low in its chest. On its
back sits a coil gun, salvaged off a crane and laid over its shoulder. At
rest its coils sit dark; winding up, the hull sinks, the fists plant on the
floor and the coils light one after another toward a muzzle ringed in red.
Three lit is the shot, and it throws the whole hull back.
"""

from __future__ import annotations

from palette import (
    BRASS,
    COIL,
    COIL_DIM,
    EYE_DIM,
    FLAME_CORE,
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
from parts import arm, fold, leg
from rig import Frame, capsule, dots, ease_wave, ellipse, poly

TITLE = "The Hauler (coilback)"
HEIGHT_H = 1.15
FRAMES = 48
FPS = 24


def frame(t: float) -> Frame:
    f = Frame(rim_color=RIM, rim_strength=0.42, outline=OUTLINE)
    # the game's wind-up is 0.7 s: about a third of the 2 s loop
    hot = charge(t, start=0.51)
    pose = aim(t, start=0.51)
    kick = recoil(t, kick=3.0)
    # a slow, heavy breath that hangs at the bottom, and the brace a charge
    # sinks into; the shot throws the whole hull back
    sink = round(1 + ease_wave(t, 1)) + round(5 * pose)

    def p(x, y):
        return (x + kick, y + sink)

    thick = (7.0, 5.6, 5.0)
    far_hip, near_hip = p(70, 133), p(88, 133)
    leg(f, far_hip, fold((70, 133), (68, 145), (70, 152), far_hip), (70, 152), 82, "far_leg", near=False, w=thick, pad=(9, 6))
    reach = round(6 * pose)
    arm(f, p(66, 110), p(58, 126), p(60 - reach, 141), "far_arm", near=False, w=(6.0, 5.0, 4.6))
    f.draw(ellipse(p(60 - reach, 145), 5.4, 4.6), STEEL_DEEP, group="far_fist")

    # the coil gun's cradle, then the hull in front of it
    f.draw(poly([p(62, 96), p(74, 94), p(74, 104), p(63, 106)], bulge=0.5), STEEL_DEEP, group="cradle")
    f.draw(ellipse(p(82, 133), 14.0, 5.0), STEEL_DEEP, group="hips")
    hull = poly([p(60, 108), p(68, 99), p(96, 98), p(104, 108), p(100, 134), p(64, 134)], normal=(-0.1, -0.25, 1), bulge=1.0)
    f.draw(hull, STEEL, group="hull")
    # vent slats low on the belly
    for k in range(3):
        f.draw(poly([p(68 + k * 3, 117), p(69 + k * 3, 117), p(69 + k * 3, 123), p(68 + k * 3, 123)]), STEEL_DEEP, group="hull", clip=hull.mask, lines=False)
    # the visor slot, low in the chest
    f.draw(poly([p(72, 104), p(94, 103), p(94, 112), p(72, 113)]), VOID, group="hull", clip=hull.mask, lines=False)
    f.draw(poly([p(76, 106), p(92, 106), p(92, 109), p(76, 109)]), eye(hot), group="visor")
    f.draw(dots([p(70, 128), p(72, 128)]), EYE_DIM, group="hull")
    # shoulder plates
    f.draw(ellipse(p(68, 103), 8.0, 6.0, rot=-0.3), PLATE, group="far_pauldron")

    # the coil gun, over the near shoulder, a capped breech at the back
    a, b = p(64, 95), p(112, 88)
    f.draw(capsule(a, b, 4.2, 3.6), STEEL_DEEP, group="gun")
    f.draw(ellipse(a, 3.4, 4.4, rot=0.14), PISTON, group="breech")
    f.draw(capsule(p(104, 89), b, 4.4, 4.0), PISTON, group="muzzle")
    # a lamp ring at the muzzle: red where the shot will leave
    f.draw(ellipse(p(105, 89), 1.0, 4.2, rot=0.14), eye(hot) if hot > 0.05 else STEEL, group="muzzle_lamp")
    f.draw(ellipse(b, 1.6, 3.0), VOID, group="muzzle", lines=False)
    for i, x in enumerate((76, 86, 96)):
        y = 95 - (x - 64) * 7 / 48
        lit = hot > (i + 1) / 3.2
        f.draw(ellipse(p(x, y), 2.4, 5.6, rot=0.14), BRASS, group=f"coil{i}")
        f.draw(ellipse(p(x, y), 1.2, 4.6, rot=0.14), COIL if lit else COIL_DIM, group=f"coil{i}")
    if 0.86 <= t < 0.92:
        r = 3.0 + 2.0 * (t - 0.86) / 0.06
        f.draw(ellipse((b[0] + 4, b[1]), r, r), FLAME_CORE, group="flash")

    f.draw(ellipse(p(97, 104), 9.0, 7.0, rot=0.3), PLATE, group="near_pauldron")
    f.draw(poly([p(91, 99), p(102, 100), p(103, 103), p(91, 102)]), HAZARD, group="near_pauldron", lines=False)
    leg(f, near_hip, fold((88, 133), (89, 145), (87, 152), near_hip), (87, 152), 100, "near_leg", near=True, w=thick, pad=(9, 6))
    arm(f, p(98, 110), p(106, 125), p(106 + reach, 140), "near_arm", w=(6.0, 5.0, 4.6))
    f.draw(ellipse(p(106 + reach, 144), 5.8, 5.0), STEEL, group="near_fist")
    return f
