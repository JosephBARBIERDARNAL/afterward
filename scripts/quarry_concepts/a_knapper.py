"""A — The Knapper.

The Quarry's common body, and the one every other design in the chapter is
read against: a knuckle-walker of black stone, long in the arm and short in
the leg, with a crystal ridge grown along its back and a pair of shard tusks
off the jaw.

- the shoulders are the highest point and the head hangs forward and BELOW
  them. The pack's golems stand upright with the head on top, which is a
  person wearing rock; a mass that carries itself on its hands is not a
  person, and that is the first thing the chapter should say;
- the arms reach the floor and the legs are folded under. At play size the
  silhouette is a wedge rising from front to back — nothing else in the
  chapter leans that way, and nothing in Lantern Marsh did either;
- the back ridge is the accent. It is the only saturated thing above the
  waist, so the player tracks the back of the animal, which is where the
  weight is: the thing winds up by gathering over its hands, and the ridge
  is what shows that;
- the tusks are short and point forward along the jaw, so the head reads as
  a head and not a boulder even where the face is two lit slits;
- nothing of it is dressed stone. It was never worked: the one golem in the
  chapter the Quarry grew on its own.

The idle is two breaths over two seconds. The weight rolls forward onto the
hands and back onto the haunches, the ridge comes up with the second breath,
and the near hand lifts off the floor once and sets itself down — a body
this heavy standing perfectly still reads as scenery.
"""

from __future__ import annotations

from palette import (
    CRYSTAL,
    OUTLINE,
    RIM,
    RIM_STRENGTH,
    STONE,
    STONE_DEEP,
    STONE_THIN,
    VOID,
    lit,
    spark,
)
from parts import cluster, limb, shard
from rig import Frame, capsule, ease_wave, ellipse, poly, pulse, smooth

TITLE = "The Knapper"
HEIGHT_H = 1.0
CELL = 144
MID = 72.0
FLOOR = 143.0
FRAMES = 48
FPS = 24


def frame(t: float) -> Frame:
    f = Frame(rim_color=RIM, rim_strength=RIM_STRENGTH, outline=OUTLINE)

    # Two breaths a loop. The chest fills a beat before the shoulders rise,
    # so the mass looks pushed up by the breath rather than lifted.
    breath = ease_wave(t, 2)
    chest = ease_wave(t, 2, -0.06)
    # The weight rolls forward onto the hands and back onto the haunches,
    # once a loop: slower than the breathing, so the two never line up.
    roll = ease_wave(t, 1, 0.12)
    # The near hand comes off the floor on the second breath and sets down.
    hand = 7.0 * smooth(pulse(t, 0.68, 0.14))
    # The ridge wakes with the breath it gathers on.
    glow = 0.3 + 0.5 * smooth(pulse(t, 0.74, 0.3))

    lean = 2.6 * roll
    rise = 1.6 * breath

    hip = (56 + lean * 0.4, 112 - rise * 0.5)
    shoulder = (78 + lean, 88 - rise)
    far_shoulder = (68 + lean * 0.8, 86 - rise * 0.9)

    # --- the far limbs, a step deeper ---------------------------------------
    limb(
        f,
        far_shoulder,
        (80 + lean * 1.2, 112 - rise * 0.4),
        (78 + lean * 1.4, 137),
        (6.0, 4.6, 4.2),
        mat=STONE_DEEP,
        group="far_arm",
        knuckle=1.4,
    )
    limb(
        f,
        (52 + lean * 0.3, 112),
        (62, 128),
        (52, 139),
        (7.0, 5.0, 4.0),
        mat=STONE_DEEP,
        group="far_leg",
    )
    f.draw(
        poly([(46, 136), (66, 134), (67, 143), (45, 143)], normal=(-0.1, -0.6, 0.8)),
        STONE_DEEP,
        group="far_leg",
    )

    # --- the back ------------------------------------------------------------
    # One mass from haunch to shoulder, widest over the shoulder blades: the
    # arms hang off the top of it, which is what makes it an ape and not a
    # man leaning over.
    f.draw(capsule(hip, shoulder, 13.0, 15.0), STONE, group="trunk")
    f.draw(ellipse((hip[0] + 2, hip[1] - 2), 13.0, 11.5, rot=-0.35), STONE, group="trunk")
    # The shoulder blade, standing proud of the back: without it the trunk
    # is one unbroken dome and the arm looks stuck to a boulder.
    f.draw(
        ellipse((shoulder[0] - 9, shoulder[1] + 3), 8.5, 7.0, rot=-0.5),
        STONE,
        group="blade",
    )
    # The chest, filling a beat behind: a lower, rounder mass slung under the
    # shoulders and in front of the hips.
    f.draw(
        ellipse((70 + lean * 0.8, 108 - rise * 0.4), 11.5 + 0.7 * chest, 10.0, rot=0.25),
        STONE,
        group="chest",
    )

    # --- the ridge ------------------------------------------------------------
    # Shards along the spine, standing up and back off the shoulder blades,
    # tallest over the shoulders where the weight gathers.
    mat = lit(glow)
    spine = [
        ((60 + lean * 0.5, 104 - rise * 0.6), -2.0, 7.0, 2.0),
        ((64 + lean * 0.6, 97 - rise * 0.7), -2.15, 10.0, 2.6),
        ((69 + lean * 0.8, 90 - rise * 0.85), -2.3, 13.0, 3.0),
        ((75 + lean, 83 - rise), -2.5, 10.0, 2.4),
    ]
    for at, angle, length, half in spine:
        shard(f, at, angle + 0.05 * breath, length, half, mat=mat, group="ridge")

    # --- the head -------------------------------------------------------------
    # Hung forward of the shoulders and under their line, on a neck that is
    # all trapezius: there is no throat on this thing.
    head = (92 + lean * 1.3, 99 - rise * 0.7 + 1.2 * chest)
    hx, hy = head
    f.draw(capsule((shoulder[0] - 2, shoulder[1] + 4), (hx - 6, hy - 2), 10.0, 8.0), STONE, group="neck")
    f.draw(ellipse(head, 10.5, 8.0, rot=0.18), STONE, group="head")
    # A heavy brow over the sockets, the one plane on the body that is flat.
    f.draw(
        poly(
            [(hx - 9, hy - 6), (hx + 9, hy - 3), (hx + 9, hy + 1), (hx - 8, hy - 1)],
            normal=(0.15, -0.75, 0.64),
            bulge=0.3,
        ),
        STONE,
        group="head",
    )
    # The sockets: flat black, so the eyes sit in a hole rather than on a
    # face.
    f.draw(ellipse((hx + 3, hy + 2.5), 7.0, 3.4, rot=0.1), VOID, group="head")
    for dx in (0.0, 5.0):
        f.draw(ellipse((hx + 1 + dx, hy + 2.4), 1.5, 1.3), spark(glow), group="eye")
    # The jaw, and the tusks off it: short, forward, and the only crystal on
    # the body below the shoulder line.
    f.draw(ellipse((hx + 2, hy + 7), 8.0, 4.2, rot=0.12), STONE, group="jaw")
    for dx, ang, length in ((7.0, -0.5, 9.0), (2.5, -0.25, 6.5)):
        shard(f, (hx + dx, hy + 9.5), ang, length, 2.0, mat=CRYSTAL, group="tusk")

    # --- the near leg ---------------------------------------------------------
    # Folded under the mass, the knee forward, the foot flat and wide: it
    # props, it does not stride.
    limb(
        f,
        (58 + lean * 0.3, 113 - rise * 0.3),
        (68, 128),
        (58, 138),
        (8.0, 5.6, 4.4),
        group="leg",
    )
    f.draw(
        poly([(50, 135), (72, 133), (73, 143), (49, 143)], normal=(-0.1, -0.6, 0.8), bulge=0.4),
        STONE,
        group="leg",
    )

    # --- the near arm ---------------------------------------------------------
    # Long, straight, and bearing: the elbow stays under the shoulder and the
    # knuckles take the floor. Lifting, it swings forward from the shoulder.
    knuckle = (88 + lean * 1.6 + 2.0 * (hand / 7.0), 138 - hand)
    elbow = (90 + lean * 1.4, 114 - rise * 0.3 - hand * 0.35)
    limb(f, shoulder, elbow, knuckle, (9.0, 6.4, 5.4), group="arm", knuckle=1.8)
    kx, ky = knuckle
    # The hand: knuckles down, the fingers curled under and the thumb out of
    # the silhouette — a fist of rock, not a hand.
    f.draw(
        poly(
            [(kx - 6, ky - 3), (kx + 7, ky - 2), (kx + 8, ky + 5), (kx - 7, ky + 5)],
            normal=(0.3, -0.4, 0.86),
            bulge=0.5,
        ),
        STONE,
        group="arm",
    )
    for i in range(3):
        f.draw(ellipse((kx - 4 + i * 4.5, ky + 4), 2.4, 2.0), STONE_THIN, group="arm")
    # A seam of crystal up the back of the forearm: it is the part of the
    # animal that is about to be swung, and it says so.
    cluster(
        f,
        ((elbow[0] + kx) / 2 + 4, (elbow[1] + ky) / 2 + 2),
        [(-1.2 + 0.08 * breath, 9.0, 2.2), (-1.65, 6.0, 1.7)],
        mat=mat,
        group="forearm_seam",
    )
    return f


# The head is what the edge marker shows: the tusks and the two lit slits
# are the whole of the animal's face.
HEAD_PX = (round(MID + 14), 90, 22)
