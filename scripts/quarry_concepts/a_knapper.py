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
- its crystal is the least of the four, and the most scattered. It is the
  common body: the one the player sees most and should think least about.

The idle is two breaths over two seconds. The weight rolls forward onto the
hands and back onto the haunches, the ridge comes up with the second breath,
and the near hand lifts off the floor once and sets itself down — a body
this heavy standing perfectly still reads as scenery.
"""

from __future__ import annotations

from palette import (
    CRYSTAL_DIM,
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
from parts import bone, mass, scatter
from rig import Frame, capsule, ease_wave, ellipse, poly, pulse, smooth

TITLE = "The Knapper"
HEIGHT_H = 1.05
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
    # The ridge wakes on both breaths, the second the bigger. A single pulse
    # left the light sitting flat on its floor for nearly half the loop, and
    # `lit`/`spark` test strictly above 0.3, so the ridge and the eyes went
    # out together on the body the player fights most. The floor is over
    # that threshold now and the peak clears 0.8, so the top of the second
    # breath is the one frame the eyes burn.
    glow = 0.4 + 0.22 * smooth(pulse(t, 0.24, 0.26)) + 0.42 * smooth(pulse(t, 0.74, 0.3))

    # Both are read at 48 px to the H, where 1.6 px of rise never crosses a
    # pixel boundary: the breath was in the numbers and not on the screen.
    lean = 3.6 * roll
    rise = 3.4 * breath

    hip = (49 + lean * 0.4, 112 - rise * 0.5)
    shoulder = (80 + lean, 88 - rise)
    far_shoulder = (70 + lean * 0.8, 86 - rise * 0.9)
    mat = lit(glow)

    # --- the far limbs, a step deeper ---------------------------------------
    bone(f, far_shoulder, (82 + lean * 1.2, 112 - rise * 0.4), 6.0, 4.6, mat=STONE_DEEP, seed=11, group="far_arm")
    bone(f, (82 + lean * 1.2, 112 - rise * 0.4), (80 + lean * 1.4, 137), 4.6, 4.2, mat=STONE_DEEP, seed=12, group="far_arm")
    mass(f, (80 + lean * 1.4, 138), 5.4, 4.6, mat=STONE_DEEP, seed=13, group="far_arm", cuts=2)
    bone(f, (45 + lean * 0.3, 112), (53, 128), 7.0, 5.0, mat=STONE_DEEP, seed=14, group="far_leg")
    bone(f, (53, 128), (43, 139), 5.0, 4.0, mat=STONE_DEEP, seed=15, group="far_leg")
    f.draw(
        poly([(42, 137), (60, 135), (61, 143), (41, 143)], normal=(-0.1, -0.6, 0.8)),
        STONE_DEEP,
        group="far_leg",
    )

    # --- the back ------------------------------------------------------------
    # One mass from haunch to shoulder, widest over the shoulder blades: the
    # arms hang off the top of it, which is what makes it an ape and not a
    # man leaning over. Hip to shoulder is half an H of ground, so the body
    # is longer front-to-back than it is tall — the one proportion that
    # keeps it from reading as the Anvil's boulder at play size.
    f.draw(capsule(hip, shoulder, 13.0, 15.0), STONE, group="trunk")
    mass(f, (hip[0] + 2, hip[1] - 2), 14.0, 12.0, rot=-0.35, seed=2, group="trunk", cuts=3)
    mass(f, ((hip[0] + shoulder[0]) / 2, (hip[1] + shoulder[1]) / 2 - 1), 14.0, 11.0, rot=-0.5, seed=3, group="trunk", cuts=3)
    # The shoulder blade, standing proud of the back: without it the trunk
    # is one unbroken dome and the arm looks stuck to a boulder.
    mass(f, (shoulder[0] - 9, shoulder[1] + 3), 9.0, 7.4, rot=-0.5, seed=4, group="blade", cuts=2)
    # The chest, filling a beat behind: a lower, rounder mass slung under the
    # shoulders and in front of the hips.
    mass(
        f,
        (68 + lean * 0.8, 108 - rise * 0.4),
        11.5 + 0.7 * chest,
        10.0,
        rot=0.25,
        seed=5,
        group="chest",
        cuts=3,
    )

    # --- the ridge ------------------------------------------------------------
    # Shards along the spine, standing up and back off the shoulder blades,
    # tallest over the shoulders where the weight gathers — but knocked off
    # the line they were set on. Evenly spaced, evenly angled, evenly sized,
    # they read as something somebody screwed to its back; a seam is uneven
    # or it is not a seam.
    for (at, angle, length, half), seed in zip(
        (
            ((55 + lean * 0.5, 105 - rise * 0.6), -2.0, 6.0, 3.0),
            ((61 + lean * 0.6, 97 - rise * 0.7), -2.15, 8.5, 3.8),
            ((68 + lean * 0.8, 90 - rise * 0.85), -2.3, 11.0, 4.4),
            ((76 + lean, 83 - rise), -2.5, 8.5, 3.4),
        ),
        (21, 22, 23, 24),
    ):
        scatter(f, at, 2.2, [(angle + 0.05 * breath, length, half)], mat=mat, group="ridge", seed=seed)
    # Chips broken off the seam, scattered down the flank: the crystal did
    # not grow in one tidy line, so it should not stop in one either.
    scatter(
        f,
        (62 + lean * 0.6, 108 - rise * 0.5),
        5.0,
        [(-2.2, 3.5, 1.6), (-1.8, 2.8, 1.3), (-2.6, 3.0, 1.4)],
        mat=CRYSTAL_DIM,
        group="chips",
        seed=31,
    )

    # --- the near leg ---------------------------------------------------------
    # Folded under the mass, the knee forward, the foot flat and wide: it
    # props, it does not stride.
    bone(f, (53 + lean * 0.3, 113 - rise * 0.3), (63, 128), 8.0, 5.6, seed=16, group="leg")
    mass(f, (63, 128), 6.4, 5.8, seed=17, group="leg", cuts=1)
    bone(f, (63, 128), (53, 138), 5.6, 4.4, seed=18, group="leg")
    f.draw(
        poly([(50, 136), (70, 134), (71, 143), (52, 143)], normal=(-0.1, -0.6, 0.8), bulge=0.4),
        STONE,
        group="leg",
    )

    # --- the near arm ---------------------------------------------------------
    # Long, straight, and bearing: the elbow stays under the shoulder and the
    # knuckles take the floor. Drawn as two chipped lengths with a knuckle of
    # a joint between them — one tapered capsule shoulder to floor is a
    # sausage, and that is exactly what it looked like.
    knuckle = (89 + lean * 1.6 + 2.0 * (hand / 7.0), 138 - hand)
    elbow = (88 + lean * 1.4, 114 - rise * 0.3 - hand * 0.35)
    bone(f, shoulder, elbow, 9.0, 6.4, seed=19, group="arm")
    mass(f, elbow, 7.4, 6.6, seed=20, group="arm", cuts=1)
    bone(f, elbow, knuckle, 6.4, 5.4, seed=25, group="arm")
    kx, ky = knuckle
    # The hand: knuckles down, the fingers curled under and the thumb out of
    # the silhouette — a fist of rock, not a hand.
    mass(f, (kx, ky + 1), 7.6, 5.0, seed=26, group="arm", cuts=2)
    f.draw(
        poly([(kx - 6, ky + 2), (kx + 7, ky + 3), (kx + 7, ky + 5), (kx - 6, ky + 5)], normal=(0.2, 0.45, 0.87)),
        STONE_THIN,
        group="arm",
    )
    # A seam of crystal up the back of the forearm: it is the part of the
    # animal that is about to be swung, and it says so.
    scatter(
        f,
        ((elbow[0] + kx) / 2 + 4, (elbow[1] + ky) / 2 - 3),
        2.6,
        [(-1.2 + 0.08 * breath, 6.5, 2.2), (-1.65, 4.5, 1.7)],
        mat=mat,
        group="forearm_seam",
        seed=42,
    )

    # --- the head, last of all --------------------------------------------------
    # Drawn over the near arm, not under it. The skull is hung forward of
    # the shoulder, so in a side view it IS in front of the arm that hangs
    # off that shoulder — drawn first, the arm wiped the face off.
    # Hung forward of the shoulders and under their line, on a neck that is
    # all trapezius: there is no throat on this thing. It is carried clear of
    # the forearm on purpose — the daylight under the jaw IS the pose.
    #
    # The face is built as three planes at three values, because at 48 px a
    # head is read by its steps and not by its features: a brow worn flat
    # and catching the light, the sockets cut black under it, and a muzzle
    # pushed forward a step darker than the brow with the mouth across it.
    head = (97 + lean * 1.3, 99 - rise * 0.7 + 1.2 * chest)
    hx, hy = head
    f.draw(capsule((shoulder[0] - 2, shoulder[1] + 4), (hx - 7, hy - 1), 10.0, 8.0), STONE, group="neck")
    mass(f, (hx - 1, hy + 1), 10.0, 8.2, rot=0.18, seed=6, group="head", cuts=2)
    # The brow, worn flat: the one plane on the animal that takes the light
    # square on, and the reason the face reads before anything else.
    mass(f, (hx, hy - 3.5), 9.4, 3.6, rot=0.1, seed=7, group="brow", cuts=1, lift=0.22)
    # The sockets, cut deep under it.
    f.draw(ellipse((hx + 2, hy + 1.5), 7.6, 2.8, rot=0.08), VOID, group="socket")
    for dx in (0.0, 4.6):
        f.draw(ellipse((hx + 0.5 + dx, hy + 1.4), 1.5, 1.3), spark(glow), group="eye")
    # The muzzle, pushed out in front of the sockets and held a step under
    # the brow, with the mouth cut across it as a black seam.
    mass(f, (hx + 3, hy + 6.0), 8.0, 4.4, rot=0.12, seed=8, group="jaw", cuts=2, lift=-0.05)
    f.draw(
        poly([(hx - 2, hy + 5.6), (hx + 10, hy + 4.8), (hx + 10, hy + 6.2), (hx - 2, hy + 7.0)]),
        VOID,
        group="mouth",
    )
    # The tusks, up out of the lower jaw at its corners.
    scatter(
        f,
        (hx + 7.5, hy + 8.5),
        1.8,
        [(-0.45, 5.5, 1.7), (-0.18, 4.0, 1.5)],
        mat=mat,
        group="tusk",
        seed=41,
    )
    return f


# The head is what the edge marker shows: the tusks and the two lit slits
# are the whole of the animal's face.
HEAD_PX = (round(MID + 18), 90, 22)
