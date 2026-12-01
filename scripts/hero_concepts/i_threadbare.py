"""I — The Unravelling.

A's faceless hooded figure: a deep cowl, a void for a face, two pinpoint
eyes. No halo. The cloak is coming undone: its hem and the cuffs of its
sleeves unravel into long glowing threads, white where they leave the cloth
and cooling to crimson toward their frayed ends, which drift up and back as
if the figure stood underwater, shedding motes. Under the cloak, slim dark
legs, bare dark fists and pointed boots.
"""

import math

from rig import Frame, Mat, capsule, dots, ellipse, poly, pulse, wave

TITLE = "The Unravelling"
FRAMES = 64
FPS = 20

CLOAK = Mat(["#0b0a0e", "#131116", "#1c1a21", "#28252d"], line="#050407", ambient=0.2)
ROBE = Mat(["#09080b", "#100e13", "#18161c", "#221f27"], line="#040305", ambient=0.2)
CLOAK_IN = Mat(["#14060c", "#220a14", "#33101e"], line="#070205")
BODY = Mat(["#0c0b0f", "#16141a", "#221f27", "#302c36"], line="#050407")
SKIN = Mat(["#1f1c24", "#2f2b36", "#433e4c", "#5a5466"], line="#0a090c")
BOOT = Mat(["#0d0c10", "#18161c", "#26232b", "#36323d"], line="#050407")
VOID = Mat(["#040306"], rim=False, ambient=1.0, dither=0)
EYE = Mat(["#fff1f1"], emissive=True)
HEM = Mat(["#ff9aa8"], emissive=True)
THREAD = [
    Mat(["#ffe4e6"], emissive=True),
    Mat(["#ff8f9c"], emissive=True),
    Mat(["#f04a64"], emissive=True),
    Mat(["#b81e44"], emissive=True),
    Mat(["#7a1232"], emissive=True),
]
MOTE = [Mat(["#ff8f9c"], emissive=True), Mat(["#b81e44"], emissive=True)]


def thread(f: Frame, root, t, length, a0, curl, phase, start_dark=0.12):
    """One loose thread: leaves the cloth heading `a0` degrees (0 right, 90
    up) and curls by `curl` along its length, a slow travelling wave down it.
    Its first stretch is still cloth; the rest burns from white to crimson,
    and its last pixels come apart."""
    n = 14
    length *= 1 + 0.12 * math.sin(math.tau * (t + phase * 0.5))
    step = length / n
    pts = [root]
    for i in range(1, n + 1):
        u = i / n
        ang = math.radians(a0 + curl * math.sqrt(u)) + 0.55 * u * math.sin(math.tau * (t * 2 + phase - u * 1.1)) + 0.15 * math.sin(math.tau * (t + phase))
        x, y = pts[-1]
        pts.append((x + step * math.cos(ang), y - step * math.sin(ang)))
    for i in range(n):
        u = i / n
        if u < start_dark:
            mat = CLOAK
            r = 0.9
        else:
            k = (u - start_dark) / (1 - start_dark)
            mat = THREAD[min(len(THREAD) - 1, int(k * len(THREAD)))]
            r = 0.62
            # the frayed end: every other stretch gone
            if u > 0.86 and i % 2:
                continue
        f.draw(capsule(pts[i], pts[i + 1], r), mat, group="threads")
    return pts


def frame(t: float) -> Frame:
    f = Frame(rim_color="#ffc4cc", rim_strength=0.28, outline="#050407")
    breath = (1 - math.cos(math.tau * t * 2)) / 2  # two breaths a loop
    lift = round(breath)  # shoulders, arms and head rise a pixel
    flut = lambda ph: math.sin(math.tau * (t * 2 + ph))  # noqa: E731

    hx, hy = 68, 63 - lift  # middle of the hood
    sy = 73 - lift  # shoulder line
    hem_y = 112

    # --- the cloak's back panel and the threads off its hem --------------
    back_hem = [(x, hem_y + 1 + 0.8 * flut(0.1 + i * 0.13)) for i, x in enumerate(range(52, 85, 4))]
    back = [(hx - 9, sy - 2), (hx + 9, sy - 2), (80, 96), (83, back_hem[-1][1])] + back_hem[::-1] + [(51, 98)]
    f.draw(poly(back, normal=(-0.2, -0.3, 1), bulge=0.4), CLOAK_IN, group="cloakback")
    for i, (x, y) in enumerate(back_hem[1:4:2]):
        thread(f, (x, y), t, 22 + i * 5, 215, -115, 0.2 + i * 0.37)

    # --- legs: slim, the weight on the near one, pointed boots -----------
    f.draw(capsule((70, 96), (73, 109), 3.0, 2.4), BODY, group="farleg")
    f.draw(capsule((73, 109), (74, 121), 2.4, 1.9), BODY, group="farleg")
    f.draw(poly([(71.5, 119), (76, 119), (78, 122.5), (82, 124.5), (82, 126), (71, 126)], normal=(0.1, -0.5, 1), bulge=0.4), BOOT, group="farboot")
    f.draw(capsule((64, 96), (62, 109), 3.2, 2.6), BODY, group="nearleg")
    f.draw(capsule((62, 109), (61, 121), 2.6, 2.0), BODY, group="nearleg")
    f.draw(poly([(58.5, 119), (63.5, 119), (65, 122.5), (69, 124.5), (69, 126), (58, 126)], normal=(-0.1, -0.5, 1), bulge=0.4), BOOT, group="nearboot")

    # --- the far arm, just forward, its sleeve fraying at the cuff -------
    fsh, felb, fhand = (76, sy + 2), (79, sy + 11), (80.5, sy + 21)
    f.draw(capsule(felb, fhand, 2.1, 1.9), SKIN, group="farm")
    f.draw(ellipse((fhand[0] + 0.4, fhand[1] + 1.4), 2.3, 2.5), SKIN, group="farm")
    f.draw(capsule(fsh, (79.5, sy + 15), 3.0, 3.4), CLOAK, group="farsleeve")
    for k in range(2):
        thread(f, (78.5 + k * 2, sy + 17.5), t, 13 + k * 3, 215, -115, 0.55 + k * 0.33, 0.08)

    # --- the cloak over the body, open below the waist over the legs -----
    # the far panel first, its threads trailing back behind the near one
    far_hem = [(x, hem_y - 1 + 0.9 * flut(0.6 + i * 0.15)) for i, x in enumerate((74.5, 77, 79.5, 82))]
    far_panel = [(hx, sy - 1), (hx + 9, sy - 2), (79, sy + 6), (82, 100)] + far_hem[::-1] + [(74, 102), (70, 90)]
    f.draw(poly(far_panel, normal=(0.4, -0.2, 1), bulge=0.7), ROBE, group="cloakfar")
    f.draw(capsule((78, 96), (79.5, hem_y - 2), 0.6), CLOAK_IN, group="cloakfar")
    for j, (x, y) in enumerate(far_hem):
        if j % 2 == 0:
            f.draw(dots([(x, y + 0.5)]), HEM, group="hem")

    near_hem = [(x, hem_y + 0.9 * flut(0.35 + i * 0.15)) for i, x in enumerate((51, 53.5, 56, 58.5, 60.5, 62))]
    near_panel = [(hx - 8, sy - 3), (hx + 1, sy - 1), (68, 90), (64, 102), near_hem[-1]] + near_hem[::-1][1:] + [(51, 100), (55, sy + 6)]
    f.draw(poly(near_panel, normal=(-0.35, -0.25, 1), bulge=0.7), ROBE, group="cloak")
    # folds falling from the shoulder and the waist
    f.draw(capsule((60, sy + 16), (56.5 + 0.4 * flut(0.4), hem_y - 2), 0.6), CLOAK_IN, group="cloak")
    f.draw(capsule((64.5, 94), (61, hem_y - 3), 0.55), CLOAK_IN, group="cloak")
    for j, (x, y) in enumerate(near_hem):
        if j % 2 == 0:
            f.draw(dots([(x, y + 0.5)]), HEM, group="hem")
    for i, (x, y) in enumerate(near_hem[::2]):
        thread(f, (x, y), t, 26 - i * 3, 220, -120 + i * 10, i * 0.29)

    # --- the near arm hanging at ease, its sleeve fraying -----------------
    nsh, nelb, nhand = (59, sy + 2), (56.5, sy + 11), (58, sy + 21)
    f.draw(capsule(nelb, nhand, 2.3, 2.0), SKIN, group="narm")
    f.draw(ellipse((nhand[0] + 0.3, nhand[1] + 1.4), 2.5, 2.7), SKIN, group="narm")
    f.draw(dots([(nhand[0] + 1.6, nhand[1] + 0.6 + i) for i in range(3)]), Mat(["#14121a"], rim=False), group="narm")
    f.draw(capsule(nsh, (56.5, sy + 15), 3.3, 3.8), CLOAK, group="sleeve")
    for k in range(3):
        thread(f, (54.5 + k * 2, sy + 18), t, 14 + k * 3, 215, -115 + k * 8, 0.1 + k * 0.29, 0.08)

    # --- the cowl, a void for a face --------------------------------------
    hood = [
        (hx - 6, hy + 9),
        (hx - 7, hy + 1),
        (hx - 9, hy - 4),
        (hx - 12, hy - 6),
        (hx - 4, hy - 8),
        (hx + 3, hy - 8),
        (hx + 7, hy - 4),
        (hx + 7.5, hy + 3),
        (hx + 6, hy + 10),
    ]
    f.draw(poly(hood, normal=(-0.3, -0.5, 1), bulge=1.0), CLOAK, group="hood")
    f.draw(ellipse((hx + 3, hy + 1.5), 3.8, 5.2, rot=0.12), VOID, group="face", lines=False)
    if pulse(t, 0.64, 0.03) <= 0.5:  # a slow blink once a loop
        f.draw(dots([(hx + 2, hy + 1), (hx + 5, hy + 1)]), EYE, group="face")

    # --- motes coming off the frayed ends, drifting up and back ----------
    for k, (x0, y0, ph, trips) in enumerate(((44, 104, 0.0, 1), (52, 100, 0.37, 1), (40, 96, 0.7, 2), (60, 92, 0.2, 2), (48, 88, 0.55, 1))):
        u = (t * trips + ph) % 1.0
        x = x0 - u * 10 + 1.2 * math.sin(math.tau * (u + k * 0.3))
        y = y0 - u * 22
        if u < 0.9:
            f.draw(dots([(x, y)]), MOTE[0 if u < 0.5 else 1])
    _ = wave
    return f
