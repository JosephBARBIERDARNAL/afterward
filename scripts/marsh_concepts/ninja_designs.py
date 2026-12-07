"""Head and sword alternatives for the standalone Jade ninja study."""

import math

from forms import slab
from palette import CHALK, CRIMSON_FLAT, SHADE_THIN, VOID
from rig import capsule, ellipse, poly, ribbon

DESIGNS = {
    "sharp": "01 / SHARP NINJA",
    "haunted": "02 / HAUNTED MARSH WARRIOR",
    "executioner": "03 / SILENT EXECUTIONER",
}


def draw_head(f, head, design):
    x, y = head
    if design == "duelist":
        f.draw(
            poly(
                [
                    (x - 6, y - 7),
                    (x + 5, y - 7),
                    (x + 7, y - 2),
                    (x + 5, y + 6),
                    (x - 3, y + 5),
                    (x - 6, y + 1),
                ]
            ),
            SHADE_THIN,
            group="body",
            lines=False,
        )
        f.draw(
            poly([(x - 1, y - 2), (x + 6, y - 2), (x + 4, y + 4), (x, y + 4)]),
            VOID,
            group="mask",
            lines=False,
        )
        f.draw(
            capsule((x + 1, y - 1), (x + 5, y - 1), 0.8),
            CRIMSON_FLAT,
            group="eye",
            lines=False,
            outline=False,
        )
        return
    if design == "marsh_boss":
        f.draw(ellipse(head, 6, 7), SHADE_THIN, group="body", lines=False)
        f.draw(
            poly([(x - 1, y - 2), (x + 6, y - 2), (x + 5, y + 5), (x, y + 5)]),
            VOID,
            group="mask",
            lines=False,
        )
        f.draw(
            capsule((x + 1, y - 1), (x + 5, y - 1), 0.7),
            CHALK,
            group="eye",
            lines=False,
            outline=False,
        )
        f.draw(
            poly(
                [
                    (x - 6, y - 5),
                    (x - 13, y - 12),
                    (x - 7, y - 10),
                    (x - 5, y - 17),
                    (x - 1, y - 11),
                    (x + 3, y - 15),
                    (x + 3, y - 7),
                ]
            ),
            CHALK,
            group="crown",
            lines=False,
            outline=False,
        )
        return
    if design in ("sharp", "combined"):
        f.draw(
            poly(
                [
                    (x - 6, y + 4),
                    (x - 6, y - 4),
                    (x - 2, y - 8),
                    (x + 4, y - 6),
                    (x + 7, y - 2),
                    (x + 5, y + 5),
                    (x, y + 7),
                ]
            ),
            SHADE_THIN,
            group="body",
            lines=False,
        )
        f.draw(
            poly(
                [
                    (x - 1, y - 2),
                    (x + 7, y - 2),
                    (x + 5, y + 3),
                    (x + 1, y + 5),
                    (x - 2, y + 2),
                ]
            ),
            VOID,
            group="mask",
            lines=False,
        )
        f.draw(
            capsule((x + 1, y - 1), (x + 5, y - 1.5), 0.65),
            CHALK,
            group="eye",
            lines=False,
            outline=False,
        )
        for points in (
            [(x - 2, y - 6), (x - 11, y - 10), (x - 7, y - 5)],
            [(x + 1, y - 7), (x - 6, y - 14), (x - 3, y - 6)],
        ):
            f.draw(poly(points), CHALK, group="crest", lines=False, outline=False)
        return
    if design == "haunted":
        f.draw(
            poly(
                [
                    (x - 7, y + 8),
                    (x - 7, y - 4),
                    (x - 3, y - 10),
                    (x + 4, y - 9),
                    (x + 7, y - 4),
                    (x + 6, y + 10),
                    (x, y + 8),
                ]
            ),
            SHADE_THIN,
            group="body",
            lines=False,
        )
        f.draw(
            poly(
                [
                    (x, y - 7),
                    (x + 5, y - 6),
                    (x + 6, y + 3),
                    (x + 3, y + 8),
                    (x - 1, y + 4),
                    (x - 2, y - 3),
                ]
            ),
            CHALK,
            group="mask",
            lines=False,
            outline=False,
        )
        f.draw(
            capsule((x + 1, y - 1), (x + 4.5, y - 1), 0.8),
            VOID,
            group="eye",
            lines=False,
            outline=False,
        )
        f.draw(
            poly([(x - 2, y - 7), (x - 6, y - 16), (x - 9, y - 15), (x - 6, y - 7)]),
            CHALK,
            group="crest",
            lines=False,
            outline=False,
        )
        return
    if design == "executioner":
        f.draw(
            ellipse((x - 0.5, y - 1), 6.7, 7.3), SHADE_THIN, group="body", lines=False
        )
        f.draw(
            poly(
                [
                    (x, y - 3),
                    (x + 6, y - 3),
                    (x + 6, y + 3),
                    (x + 2, y + 6),
                    (x - 1, y + 4),
                ]
            ),
            VOID,
            group="mask",
            lines=False,
        )
        f.draw(
            capsule((x + 3, y + 0.5), (x + 3, y + 2), 0.7),
            CHALK,
            group="mark",
            lines=False,
            outline=False,
        )
        return

    # Original study retained for the existing idle/run/slash previews.
    f.draw(ellipse(head, 5.6, 6.5), SHADE_THIN, group="body", lines=False)
    f.draw(
        poly(
            [(x - 3, y), (x + 5, y - 1), (x + 5, y + 2), (x + 1, y + 4), (x - 2, y + 3)]
        ),
        VOID,
        group="mask",
    )
    f.draw(
        capsule((x + 1, y - 1), (x + 5, y - 1), 0.8),
        CHALK,
        group="eye",
        lines=False,
        outline=False,
    )
    f.draw(
        ribbon([(x - 3, y - 5), (x - 9, y - 9), (x - 15, y - 8)], [1.5, 1.5, 0.6]),
        CHALK,
        group="crest",
        lines=False,
        outline=False,
    )
    f.draw(
        ribbon([(x + 1, y - 6), (x - 3, y - 12), (x - 10, y - 13)], [1.4, 1.3, 0.6]),
        CHALK,
        group="crest",
        lines=False,
        outline=False,
    )


def blade_shape(base, angle, design):
    if design == "duelist":
        points = [
            (0, -6),
            (65, -10),
            (86, -9),
            (88, 1),
            (83, 11),
            (51, 12),
            (46, 7),
            (40, 11),
            (0, 6),
        ]
    elif design == "marsh_boss":
        points = [
            (0, -6),
            (67, -11),
            (88, -10),
            (86, -2),
            (88, 4),
            (82, 12),
            (47, 12),
            (42, 6),
            (36, 11),
            (0, 6),
        ]
    elif design == "sharp":
        points = [(0, -4), (18, -6), (68, -6), (59, 7), (18, 6), (0, 4)]
    elif design in ("haunted", "combined"):
        points = [
            (0, -6),
            (53, -8),
            (65, -6),
            (61, 0),
            (65, 2),
            (61, 9),
            (44, 9),
            (41, 3),
            (36, 9),
            (0, 6),
        ]
    elif design == "executioner":
        points = [(0, -3), (43, -10), (68, -10), (68, 11), (45, 11), (0, 4)]
    else:
        return slab(base, angle, 66, 7.5)
    ca, sa = math.cos(angle), math.sin(angle)
    return [(base[0] + ca * x - sa * y, base[1] + sa * x + ca * y) for x, y in points]
