"""The Framewarden: a warden whose body is a tall mirror in a silver frame,
on armoured legs. It turns blows aside on the glass and answers them, and
brings the whole frame down on the floor, sending a ripple along it."""

from math import cos, sin, tau

from .rig import (
    EYE,
    EYE_CORE,
    GLASS,
    GLASS_DARK,
    GLASS_LIGHT,
    INK,
    SEAM,
    SHEEN,
    SILVER,
    SILVER_BODY,
    SILVER_DARK,
    SILVER_LIGHT,
    WHITE,
    Rig,
    flat,
    glow,
)


def draw(canvas, pose):
    rig = Rig(canvas)
    t = pose.phase
    bob = pose.breath(0.7) - 2 * pose.coil + 2 * pose.recoil
    # Raised back over it to slam, then down and forward; held out before
    # it on guard; tipped over as it falls.
    angle = 0.45 * pose.coil - 0.55 * pose.thrust + 0.2 * pose.recoil + 1.25 * pose.fall
    lift = 7 * pose.coil - 6 * pose.thrust - 4 * pose.fall
    forward = (
        5 * pose.guard
        + 6 * pose.thrust
        - 3 * pose.coil
        - 4 * pose.recoil
        - 6 * pose.fall
    )
    drop = 18 * pose.fall

    # The legs: plated, short, set wide under the weight.
    for offset, x, far in ((0.5, -6, True), (0.0, 5, False)):
        stride, step = pose.foot(offset, 4, 3)
        kneel = 6 * pose.fall
        hip = (x * 0.6, 20 + bob - drop)
        knee = (x + stride * 0.5 + 1, 10 + step * 0.6 + bob * 0.4 - kneel)
        foot = (x + stride, step * 0.8)
        color = flat(SILVER_DARK) if far else SILVER_BODY
        rig.ribbon([hip, knee, foot], [6, 5, 4.4], color)
        rig.poly(
            [
                (foot[0] - 4, foot[1]),
                (foot[0] + 6, foot[1]),
                (foot[0] + 4, foot[1] + 3),
                (foot[0] - 3, foot[1] + 3),
            ],
            color,
        )
        if not far:
            rig.ellipse(knee, (2.6, 2.4), flat(SILVER_LIGHT))

    # The frame, turned about its middle.
    center = (forward, 42 + bob + lift - drop)
    c, s = cos(angle), sin(angle)

    def at(x, y):
        return (center[0] + x * c - y * s, center[1] + x * s + y * c)

    # The far arm, behind the frame, gripping its back edge.
    shoulder = (-2 + forward * 0.3, 36 + bob - drop)
    rig.ribbon([shoulder, at(-12, -4)], [3.6, 3], flat(SILVER_DARK))
    # A helm crowning the frame, its slit the eye.
    helm = at(0, 30)
    rig.ellipse(helm, (6.5, 5.5), SILVER_BODY, rotation=angle)
    rig.poly(
        [at(-6, 30), at(6, 30), at(5, 27), at(-5, 27)], flat(SILVER_DARK), outline=False
    )
    rig.poly([at(1, 37), at(4, 41), at(5, 36)], flat(SILVER_LIGHT))
    slit = [at(1, 30.5), at(6, 30.5)]
    rig.ribbon(slit, [1.6, 1.6], flat(INK), outline=False)
    if pose.fall < 0.6:
        rig.ribbon(slit, [0.9, 0.9], glow(EYE), outline=False)
        if pose.glow > 0.5 or pose.guard > 0.5:
            rig.pixels([at(5, 30.5)], EYE_CORE, emissive=True)

    # The frame and its glass: the sky held in it, light above and deep
    # below, with the streaks of a mirror across it.
    rig.ellipse(center, (14, 26), flat(SILVER_DARK), rotation=angle)
    rig.ellipse(center, (12.6, 24.6), SILVER_BODY, rotation=angle)
    rig.ellipse(center, (10, 22), flat(INK), outline=False, rotation=angle)
    rig.ellipse(center, (9.2, 21.2), flat(GLASS_DARK), outline=False, rotation=angle)
    rig.ellipse(at(0, 5), (8.4, 15), flat(GLASS), outline=False, rotation=angle)
    rig.ellipse(at(0, 10), (7.2, 9), flat(GLASS_LIGHT), outline=False, rotation=angle)
    shine = 0.5 + 0.5 * sin(tau * t)
    for dx in (-4.0, 1.5):
        rig.ribbon(
            [at(dx - 4, -6 + 4 * shine), at(dx + 4, 10 + 4 * shine)],
            [1.2, 1.2],
            flat(SHEEN),
            outline=False,
        )
    if pose.guard > 0.4 or pose.glow > 0.8:
        # Turned on the hero, the glass flares as it catches the light.
        rig.ellipse(at(1, 8), (4.5, 7), glow(SHEEN), outline=False, rotation=angle)
        rig.ellipse(at(1, 9), (2, 3), glow(WHITE), outline=False, rotation=angle)
    # Its seam: the old crack through the glass.
    rig.ribbon(
        [at(-8, -12), at(-2, -4), at(1, -8), at(7, 4)],
        [0.8, 0.8, 0.8, 0.6],
        flat(SEAM),
        outline=False,
    )
    if pose.fall > 0.2 or pose.recoil > 0.6:
        rig.ribbon(
            [at(-6, 14), at(0, 6), at(5, 12), at(8, -2)],
            [0.7] * 4,
            flat(SHEEN),
            outline=False,
        )
    # Studs round the frame.
    for k in range(10):
        a = tau * k / 10
        rig.pixels([at(13.3 * sin(a), 25.3 * cos(a))], SILVER_LIGHT)

    # The near arm, gripping the frame’s front edge.
    near = (3 + forward * 0.3, 35 + bob - drop)
    grip = at(12, -2)
    elbow = ((near[0] + grip[0]) / 2 + 2, (near[1] + grip[1]) / 2 - 3)
    rig.ribbon([near, elbow, grip], [4, 3.4, 3], SILVER_BODY)
    rig.ellipse(grip, (2.6, 2.6), flat(SILVER))
    if pose.thrust > 0.6 and pose.guard == 0 and pose.fall == 0:
        # The slam’s splash where the frame meets the floor.
        for dx in (-10, -4, 4, 10):
            rig.pixels([(forward + 12 + dx, 2 + abs(dx) * 0.2)], SHEEN)
