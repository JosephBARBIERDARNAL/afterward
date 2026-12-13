"""Bloom's shrine valley, from cold stone to flowering earth."""

from random import Random

from tinyworld import Canvas, Material, Style

SIZE = (480, 270)
STYLE = Style(rim_strength=0)
PETALS = ("#EC665D", "#F8CE59", "#FFF2D4", "#B185DA", "#F48BA8")


def pigment(color):
    return Material([color], rim=False)


def polygon(canvas, points, color):
    canvas.polygon(points, pigment(color), lines=False, outline=False)


def dot(canvas, center, radius, color):
    canvas.ellipse(center, radius, pigment(color), lines=False, outline=False)


def stroke(canvas, points, widths, material):
    canvas.ribbon(points, widths, material, lines=False, outline=False)


def box(canvas, x, y, w, h, color):
    polygon(canvas, [(x, y), (x + w, y), (x + w, y + h), (x, y + h)], color)


def sky(alive):
    canvas = Canvas(SIZE, STYLE)
    stops = (
        [(73, 91, 128), (145, 137, 163), (217, 168, 162), (245, 204, 169)]
        if alive
        else [(58, 60, 67), (97, 96, 104), (147, 142, 145), (181, 175, 172)]
    )
    width, height = SIZE
    for y in range(0, height, 2):
        band = min(y // 62, 2)
        fraction = min((y - band * 62) / 62, 1)
        tone = tuple(
            round(a + (b - a) * fraction) for a, b in zip(stops[band], stops[band + 1])
        )
        box(canvas, 0, y, width, 2, "#{:02x}{:02x}{:02x}".format(*tone))
    for radius, color in zip(
        (52, 44, 36, 30, 25),
        ("#BE98A3", "#CFA1A6", "#DFACAC", "#ECB8AC", "#FFE2B5")
        if alive
        else ("#86828C", "#928E97", "#9E9AA1", "#AAA5AA", "#CDC7C2"),
    ):
        dot(canvas, (0, 76), (radius, radius), color)
    cloud, light = ("#D5A5AD", "#E0B1AE") if alive else ("#9F99A0", "#AAA4A7")
    for x, y, width, rise in [
        (31, 99, 143, 11),
        (77, 126, 112, 7),
        (116, 87, 100, 8),
        (190, 107, 136, 14),
        (296, 64, 87, 10),
        (337, 114, 132, 9),
        (-58, 112, 96, 6),
        (434, 132, 86, 7),
    ]:
        polygon(
            canvas,
            [
                (x, y),
                (x + width // 5, y - 2),
                (x + width // 3, y - rise),
                (x + width // 2, y - rise),
                (x + 3 * width // 5, y - 4),
                (x + width, y),
                (x + 3 * width // 4, y + 3),
                (x + 18, y + 2),
            ],
            cloud,
        )
        box(canvas, x + width // 3, y - rise, width // 7, 1, light)
    return canvas


def ridge(canvas, profile, color):
    width, height = SIZE
    polygon(canvas, [*profile, (width, height), (0, height)], color)


def distant(alive):
    canvas = Canvas(SIZE, STYLE)
    pale, rock, light, shade, mist = (
        ("#B5A3AA", "#9F8E9E", "#BAA4A7", "#897F94", "#C2AEB1")
        if alive
        else ("#AAA4A8", "#96929A", "#ADA5A8", "#87838D", "#B4ADB0")
    )
    ridge(
        canvas,
        [
            (0, 159),
            (21, 159),
            (61, 145),
            (82, 141),
            (113, 120),
            (123, 123),
            (152, 148),
            (172, 142),
            (203, 146),
            (246, 122),
            (258, 126),
            (284, 147),
            (308, 141),
            (331, 118),
            (341, 115),
            (370, 140),
            (417, 155),
            (480, 155),
        ],
        pale,
    )
    ridge(
        canvas,
        [
            (0, 183),
            (27, 178),
            (59, 157),
            (93, 117),
            (107, 114),
            (129, 128),
            (143, 142),
            (163, 147),
            (193, 172),
            (224, 169),
            (256, 150),
            (284, 113),
            (298, 104),
            (306, 89),
            (322, 92),
            (344, 117),
            (356, 122),
            (389, 154),
            (427, 171),
            (480, 178),
        ],
        rock,
    )
    for face, color in [
        (
            [
                (56, 160),
                (93, 117),
                (107, 114),
                (123, 124),
                (108, 121),
                (92, 130),
                (82, 149),
            ],
            light,
        ),
        (
            [
                (108, 121),
                (129, 128),
                (143, 142),
                (163, 147),
                (184, 164),
                (146, 156),
                (128, 138),
            ],
            shade,
        ),
        (
            [
                (245, 166),
                (284, 113),
                (298, 104),
                (306, 89),
                (322, 92),
                (304, 109),
                (304, 121),
                (277, 136),
            ],
            light,
        ),
        (
            [
                (322, 92),
                (344, 117),
                (356, 122),
                (389, 154),
                (362, 149),
                (342, 133),
                (331, 130),
                (317, 106),
            ],
            shade,
        ),
        ([(280, 141), (299, 119), (292, 143), (277, 162), (263, 168)], shade),
    ]:
        polygon(canvas, face, color)
    for x, y, w in [
        (0, 172, 133),
        (65, 159, 62),
        (151, 181, 162),
        (224, 167, 127),
        (339, 171, 141),
    ]:
        polygon(canvas, [(x, y), (x + w, y), (x + w - 24, y + 3), (x + 9, y + 4)], mist)
    return canvas


def shrine(canvas, x, y, colors):
    shadow, wall, roof, trim = colors
    box(canvas, x - 8, y - 37, 16, 36, wall)
    box(canvas, x - 1, y - 38, 9, 37, shadow)
    box(canvas, x - 1, y - 55, 2, 10, trim)
    for height, span in [(45, 10), (34, 15), (22, 21), (10, 28)]:
        a = y - height
        eaves = [
            (x - span, a - 2),
            (x - span + 5, a - 1),
            (x - 5, a - 7),
            (x + 5, a - 7),
            (x + span - 5, a - 1),
            (x + span, a - 2),
            (x + span - 3, a + 2),
            (x - span + 3, a + 2),
        ]
        polygon(canvas, eaves, shadow)
        polygon(canvas, eaves[:6] + [(x + span - 7, a), (x - span + 7, a)], roof)
        box(canvas, x - 3, a + 3, 2, 3, trim)
    box(canvas, x - 13, y - 1, 26, 4, shadow)


def foothills(alive):
    canvas = Canvas(SIZE, STYLE)
    hill, shade, haze, grove, grove_light, roof, trim = (
        ("#7C9999", "#6F8F92", "#A9B2AB", "#667F85", "#789293", "#716573", "#BAA199")
        if alive
        else (
            "#85888B",
            "#787D81",
            "#A3A2A2",
            "#686D73",
            "#84888B",
            "#77747B",
            "#A7A2A1",
        )
    )
    ridge(
        canvas,
        [
            (0, 206),
            (45, 198),
            (77, 175),
            (100, 174),
            (124, 191),
            (168, 210),
            (206, 211),
            (240, 197),
            (269, 173),
            (298, 169),
            (322, 186),
            (357, 196),
            (404, 184),
            (442, 183),
            (480, 191),
        ],
        hill,
    )
    for x, y, w in [
        (1, 210, 82),
        (84, 192, 68),
        (167, 220, 110),
        (247, 197, 93),
        (349, 207, 100),
    ]:
        polygon(
            canvas,
            [(x, y), (x + w // 3, y - 11), (x + w, y + 9), (x + 13, y + 12)],
            shade,
        )
    shrine(canvas, 108, 191, (grove, grove_light, roof, trim))
    shrine(canvas, 306, 190, (grove, grove_light, roof, trim))
    rng = Random(82)
    for left, right, y in [
        (15, 73, 201),
        (133, 188, 213),
        (222, 271, 203),
        (326, 390, 202),
        (411, 479, 196),
    ]:
        for x in range(left, right, 4):
            tall = rng.randrange(3, 13)
            rest = y + rng.randrange(-4, 5)
            polygon(
                canvas,
                [(x - 4, rest), (x + 1, rest - tall), (x + 5, rest)],
                rng.choice((grove, grove_light)),
            )
    for x, y, w in [
        (0, 218, 172),
        (108, 199, 100),
        (196, 224, 166),
        (289, 208, 126),
        (415, 222, 65),
    ]:
        polygon(
            canvas, [(x, y), (x + w, y), (x + w - 18, y + 2), (x + 15, y + 3)], haze
        )
    return canvas


def terraces(alive):
    canvas = Canvas(SIZE, STYLE)
    field, rim, shade, pool, shimmer, scrub = (
        ("#527976", "#78958B", "#466969", "#809B99", "#A0B1A2", "#5C8279")
        if alive
        else ("#676D73", "#85898A", "#5D6268", "#8A8D8E", "#9FA09E", "#707677")
    )
    ridge(
        canvas,
        [
            (0, 239),
            (23, 236),
            (47, 222),
            (73, 216),
            (105, 220),
            (133, 228),
            (158, 241),
            (199, 241),
            (241, 229),
            (272, 217),
            (302, 217),
            (334, 223),
            (366, 236),
            (391, 239),
            (445, 222),
            (480, 221),
        ],
        field,
    )
    for x, y, w in [
        (27, 234, 93),
        (2, 250, 147),
        (69, 258, 123),
        (220, 238, 127),
        (227, 252, 157),
        (376, 251, 118),
        (426, 232, 72),
    ]:
        lip = [
            (x, y),
            (x + w // 5, y - 5),
            (x + w // 2, y - 7),
            (x + 3 * w // 4, y - 4),
            (x + w, y + 2),
        ]
        polygon(
            canvas,
            [*lip, (x + w - 10, y + 5), (x + w // 2, y + 3), (x + 12, y + 5)],
            shade,
        )
        polygon(
            canvas,
            [*lip, (x + w - 9, y + 1), (x + w // 2, y - 3), (x + 12, y + 1)],
            pool,
        )
        stroke(canvas, lip, [1.2] * len(lip), pigment(rim))
        box(canvas, x + w // 3, y - 3, w // 5, 1, shimmer)
    rng = Random(651)
    for _ in range(65):
        x, y = rng.randrange(480), rng.randrange(241, 270)
        box(canvas, x, y, rng.randrange(1, 5), 1, rng.choice((shade, scrub)))
    return canvas


def tree(alive):
    canvas = Canvas((128, 116), STYLE)
    bark = Material(
        ["#49303D", "#5D3C44", "#74504C", "#916354", "#A97C61"]
        if alive
        else ["#37343A", "#454047", "#565057", "#6C6264", "#807473"],
        dither=0.11,
        rim=False,
    )
    branches = [
        (
            [(64, 114), (62, 98), (65, 83), (56, 62), (51, 45), (34, 29)],
            [15, 12, 12, 8, 6, 1],
        ),
        ([(61, 71), (43, 62), (32, 48), (18, 45), (10, 34)], [9, 7, 4, 3, 1]),
        ([(45, 63), (36, 65), (25, 59), (18, 60)], [5, 4, 2, 1]),
        ([(51, 46), (53, 34), (45, 18), (46, 10)], [5, 4, 2, 1]),
        ([(39, 34), (28, 35), (24, 27), (18, 26)], [4, 3, 2, 1]),
        ([(65, 90), (75, 70), (82, 53), (89, 39), (110, 31)], [10, 8, 7, 5, 1]),
        ([(79, 60), (74, 43), (75, 29), (64, 19)], [6, 5, 3, 1]),
        ([(76, 35), (85, 24), (87, 12)], [4, 3, 1]),
        ([(81, 57), (96, 57), (106, 49), (118, 48)], [6, 5, 3, 1]),
        ([(97, 55), (101, 63), (111, 66)], [3, 2, 1]),
        ([(92, 37), (94, 29), (105, 21)], [4, 3, 1]),
        ([(62, 104), (54, 112), (44, 115)], [10, 5, 1]),
        ([(62, 105), (67, 111), (80, 115)], [9, 6, 1]),
    ]
    for points, widths in branches:
        stroke(canvas, points, widths, bark)
    scar = "#553945" if alive else "#413C44"
    for points in [
        [(61, 111), (64, 100), (62, 94), (63, 85)],
        [(60, 74), (53, 66), (52, 61), (49, 55)],
        [(69, 82), (75, 69), (77, 61)],
        [(41, 58), (35, 55), (32, 50)],
    ]:
        stroke(canvas, points, [1.4] * len(points), pigment(scar))
    if alive:
        rng = Random(2028)
        shade, mid, light, cream = "#9E506F", "#C87490", "#E797A6", "#F9B8B8"
        clusters = [
            (24, 45, 16, 9),
            (45, 35, 16, 10),
            (71, 33, 17, 10),
            (94, 39, 19, 10),
            (106, 51, 14, 8),
            (84, 53, 15, 8),
            (27, 29, 16, 8),
            (42, 18, 17, 9),
            (67, 18, 16, 9),
            (88, 16, 16, 8),
            (104, 26, 15, 8),
            (53, 43, 13, 7),
        ]
        for cx, cy, rx, ry in clusters:
            for _ in range(15):
                dx, dy = rng.randrange(-rx, rx + 1), rng.randrange(-ry, ry + 1)
                if (dx / rx) ** 2 + (dy / ry) ** 2 > 1:
                    continue
                x, y = cx + dx, cy + dy
                size = rng.randrange(3, 7)
                dot(canvas, (x, y + 1), (size + 1, max(2, size - 1)), shade)
                dot(
                    canvas,
                    (x - 1, y - 1),
                    (size, max(2, size - 2)),
                    rng.choice((mid, mid, light)),
                )
                if dy <= 2:
                    box(
                        canvas,
                        x - 2,
                        y - 3,
                        rng.randrange(1, 4),
                        1,
                        rng.choice((light, cream)),
                    )
        for x, y in [
            (9, 50),
            (23, 66),
            (116, 63),
            (98, 76),
            (33, 75),
            (111, 83),
            (83, 91),
            (41, 97),
        ]:
            box(canvas, x, y, 2, 1, rng.choice((mid, light)))
    return canvas


def lantern(alive):
    canvas = Canvas((40, 48), STYLE)
    dark, side, stone, edge, window, glow = (
        ("#423943", "#6B6568", "#929187", "#BEB5A1", "#C17C48", "#FFCA79")
        if alive
        else ("#323238", "#4C4A50", "#666369", "#8A8688", "#39383E", "#4C494D")
    )
    polygon(canvas, [(17, 0), (23, 0), (24, 5), (27, 9), (13, 9), (16, 4)], side)
    for x, y, w, h in [
        (13, 14, 14, 16),
        (11, 29, 18, 4),
        (16, 33, 8, 10),
        (11, 42, 19, 5),
    ]:
        box(canvas, x - 1, y, w + 2, h, dark)
        box(canvas, x, y, w, h - 1, side)
        box(canvas, x, y, w - 4, h - 1, stone)
        box(canvas, x, y, w - 4, 1, edge)
    polygon(
        canvas,
        [(5, 15), (8, 12), (16, 6), (24, 6), (32, 12), (35, 15), (31, 17), (8, 17)],
        dark,
    )
    polygon(canvas, [(6, 14), (15, 8), (25, 8), (32, 14), (26, 13), (11, 13)], stone)
    box(canvas, 16, 8, 7, 1, edge)
    box(canvas, 15, 19, 9, 9, dark)
    box(canvas, 16, 20, 7, 7, window)
    box(canvas, 17, 21, 4, 5, glow)
    box(canvas, 19, 20, 1, 7, dark)
    box(canvas, 16, 24, 7, 1, dark)
    if alive:
        for x, y, w in [(8, 14, 5), (25, 30, 5), (12, 43, 6), (18, 39, 2)]:
            box(canvas, x, y, w, 2, "#7D9459")
            box(canvas, x, y, w - 1, 1, "#A9AB68")
    else:
        stroke(canvas, [(13, 44), (15, 42), (16, 39)], [1] * 3, pigment(dark))
        stroke(canvas, [(25, 10), (23, 12), (25, 16)], [1] * 3, pigment(dark))
    return canvas


def soil(alive):
    canvas = Canvas((64, 64), STYLE)
    base, dark, clay, light, root, leaf = (
        ("#573A36", "#4A3332", "#63443B", "#805744", "#986C4E", "#6B7447")
        if alive
        else ("#353338", "#29282E", "#403D43", "#50494B", "#625954", "#555056")
    )
    box(canvas, 0, 0, 64, 64, base)
    rng = Random(188)
    for _ in range(125):
        x, y = rng.randrange(64), rng.randrange(64)
        w, h = rng.randrange(1, 7), rng.randrange(1, 4)
        color = rng.choice((dark, dark, clay, clay, light))
        for dx in (0, -64):
            for dy in (0, -64):
                box(canvas, x + dx, y + dy, w, h, color)
    for x, y in [(8, 13), (45, 26), (24, 46), (59, 54), (32, 9)]:
        polygon(
            canvas,
            [
                (x - 4, y),
                (x, y - 3),
                (x + 4, y - 2),
                (x + 5, y + 1),
                (x + 1, y + 3),
                (x - 4, y + 2),
            ],
            dark,
        )
        box(canvas, x - 1, y - 1, 4, 1, light)
    for x, y in [(7, 26), (35, 14), (47, 41), (14, 56), (25, 24)]:
        stroke(
            canvas,
            [(x - 5, y - 6), (x, y - 3), (x - 1, y), (x + 4, y + 5)],
            [1.5, 1, 1, 0.6],
            pigment(root if alive else dark),
        )
        stroke(
            canvas,
            [(x - 1, y), (x - 4, y + 4)],
            [1, 0.6],
            pigment(root if alive else dark),
        )
        box(canvas, x - 4, y - 6, 4, 1, leaf)
    return canvas


def turf(alive):
    canvas = Canvas((64, 12), STYLE)
    top, mid, root, leaf = (
        ("#B2AD61", "#708546", "#3B603C", "#96A658")
        if alive
        else ("#9C9188", "#70635E", "#4D4546", "#8B7C70")
    )
    box(canvas, 0, 0, 64, 2, top)
    box(canvas, 0, 2, 64, 2, mid)
    rng = Random(408)
    for x in range(0, 64, 2):
        y = rng.randrange(5, 10)
        width = rng.randrange(1, 4)
        for dx in (0, -64):
            n = x + dx
            polygon(
                canvas,
                [(n, 2), (n + width, 2), (n + width, y - 2), (n + 1, y), (n, y - 3)],
                rng.choice((mid, root, root)),
            )
            box(canvas, n, rng.randrange(3), width, 1, rng.choice((top, leaf, mid)))
    return canvas


def plant(petal, variant):
    canvas = Canvas((12, 16), STYLE)
    stem = "#34864E"
    polygon(canvas, [(5, 16), (5, 11), (2, 6), (7, 10), (7, 16)], stem)
    polygon(canvas, [(6, 16), (7, 11), (11, 8), (9, 13), (8, 16)], "#5AAD58")
    if petal is None:
        polygon(canvas, [(4, 16), (3, 10), (0, 9), (3, 13), (3, 16)], "#89C467")
    else:
        polygon(canvas, [(5, 16), (5, 6), (6 + variant, 5), (7, 16)], "#397B49")
        x = 5 + variant
        for dx, dy in [(-2, 0), (0, -2), (2, 0), (0, 2)]:
            dot(canvas, (x + dx, 5 + dy), (2, 2), petal)
        dot(canvas, (x, 5), (1, 1), "#F9E382" if variant else "#9D5B45")
    return canvas


def export(output):
    background = output / "background/bloom"
    plants = output / "props/bloom"
    surfaces = output / "surfaces/bloom"
    for folder in (background, plants, surfaces):
        folder.mkdir(parents=True, exist_ok=True)
    for alive, suffix in [(True, ""), (False, "_ash")]:
        sky(alive).render().save(background / f"sky{suffix}.png")
        distant(alive).render().save(background / f"far{suffix}.png")
        foothills(alive).render().save(background / f"middle{suffix}.png")
        terraces(alive).render().save(background / f"near{suffix}.png")
        tree(alive).render().save(plants / f"tree{suffix}.png")
        lantern(alive).render().save(plants / f"stone_lantern{suffix}.png")
        soil(alive).render().save(surfaces / f"soil{suffix}.png")
        turf(alive).render().save(surfaces / f"turf{suffix}.png")
    plant(None, 0).render().save(plants / "grass.png")
    for index, petal in enumerate(PETALS):
        plant(petal, index % 2).render().save(plants / f"flower_{index}.png")
