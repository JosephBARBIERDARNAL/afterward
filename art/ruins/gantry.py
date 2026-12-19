"""The Foreman's yard: a maintenance gantry left standing over the roof it
fights on, in Room 901.

Two lattice legs and the beam across them, the beam broken through near its
right end and sagging, its trolley stopped on the left with a chain and hook
let down, the operator's cab against the left leg. It is scenery, drawn in
the slate of the skyline's near rows and dissolving into the same street
mist toward its feet, so it frames the fight without taking the eye from the
Foreman's core, its wind-up or its blows on the floor. Nothing in it is
saturated enough to glow (`lighting.emissive`).

Drawn 32 px to the H as every prop, 20 H by 6 H, low enough that its beam
stays in the view of a hero on the floor, its feet on its bottom row.
"""

from __future__ import annotations

import math
import random

import numpy as np
from PIL import Image, ImageColor

from .tiles import MOSS

WIDTH, HEIGHT = 640, 192
SHADE = "#3F5560"
STEEL = "#4E6570"
LIT = "#647B83"
EDGE = "#768A8E"
RUST = "#64574F"
GLASS = "#33454F"
MIST = "#A3AFAD"
# The legs, their outer edges, and the beam's chords, in px from the top left.
LEGS = (28, 572)
LEG_WIDTH = 40
BEAM_TOP, BEAM_BOTTOM = 18, 46
BREAK = (470, 498)


class Picture:
    def __init__(self):
        self.rgba = np.zeros((HEIGHT, WIDTH, 4), np.uint8)

    def dot(self, x, y, colour):
        x, y = int(round(x)), int(round(y))
        if 0 <= x < WIDTH and 0 <= y < HEIGHT:
            self.rgba[y, x] = (*ImageColor.getrgb(colour), 255)

    def rect(self, x, y, width, height, colour):
        for row in range(int(y), int(y + height)):
            for column in range(int(x), int(x + width)):
                self.dot(column, row, colour)

    def line(self, a, b, colour, thickness=2):
        steps = max(abs(b[0] - a[0]), abs(b[1] - a[1]), 1)
        for step in range(math.ceil(steps) + 1):
            u = step / steps
            x, y = a[0] + (b[0] - a[0]) * u, a[1] + (b[1] - a[1]) * u
            self.rect(x, y, thickness, thickness, colour)


def sag(x):
    """How far the beam has dropped at `x`, the broken end hanging lowest."""
    if x < BREAK[0]:
        return max(0.0, (x - 300) / (BREAK[0] - 300)) ** 2 * 7
    return max(0.0, BREAK[1] + 40 - x) / 40 * 5


def leg(picture, left, top):
    """A lattice leg from `top` to the floor: two posts, braced in Xs."""
    right = left + LEG_WIDTH
    picture.rect(left, top, 5, HEIGHT - top, STEEL)
    picture.rect(left, top, 1, HEIGHT - top, EDGE)
    picture.rect(right - 5, top, 5, HEIGHT - top, SHADE)
    picture.rect(right - 5, top, 1, HEIGHT - top, LIT)
    y = top + 4
    while y < HEIGHT - 20:
        picture.rect(left, y, LEG_WIDTH, 3, STEEL)
        picture.rect(left, y, LEG_WIDTH, 1, LIT)
        picture.line((left + 4, y + 3), (right - 6, y + 30), SHADE)
        picture.line((right - 6, y + 3), (left + 4, y + 30), STEEL)
        y += 32
    # The foot plate it is bolted down with.
    picture.rect(left - 6, HEIGHT - 6, LEG_WIDTH + 12, 6, SHADE)
    picture.rect(left - 6, HEIGHT - 6, LEG_WIDTH + 12, 1, LIT)


def beam(picture):
    """The beam: a truss of two chords and diagonals, broken through."""
    for x in range(LEGS[0] - 8, LEGS[1] + LEG_WIDTH + 8):
        if BREAK[0] <= x < BREAK[1]:
            continue
        drop = sag(x)
        picture.rect(x, BEAM_TOP + drop, 1, 5, STEEL)
        picture.dot(x, BEAM_TOP + drop, EDGE)
        picture.rect(x, BEAM_BOTTOM + drop, 1, 4, SHADE)
        picture.dot(x, BEAM_BOTTOM + drop, LIT)
    x = LEGS[0] + 4
    up = True
    while x < LEGS[1] + LEG_WIDTH - 20:
        nxt = x + 22
        if not (x < BREAK[1] and nxt > BREAK[0]):
            top, bottom = BEAM_TOP + 5, BEAM_BOTTOM - 1
            a = (x, (top if up else bottom) + sag(x))
            b = (nxt, (bottom if up else top) + sag(nxt))
            picture.line(a, b, STEEL if up else SHADE)
        x, up = nxt, not up
    # The torn ends: chords bent down, a diagonal left hanging.
    for end, way in ((BREAK[0], -1), (BREAK[1], 1)):
        drop = sag(end - way)
        picture.line(
            (end, BEAM_TOP + drop), (end + 4 * way * -1, BEAM_TOP + drop + 9), STEEL
        )
        picture.line(
            (end, BEAM_BOTTOM + drop), (end - way * 3, BEAM_BOTTOM + drop + 12), SHADE
        )
    picture.line(
        (BREAK[0] - 2, BEAM_BOTTOM + sag(BREAK[0] - 2)), (BREAK[0] + 6, 86), SHADE, 1
    )
    picture.line((BREAK[1] + 1, BEAM_BOTTOM + 3), (BREAK[1] - 4, 78), SHADE, 1)


def trolley(picture, x):
    """The trolley stopped on the beam, its chain and hook let down."""
    y = BEAM_BOTTOM + 4
    picture.rect(x - 14, y, 28, 10, SHADE)
    picture.rect(x - 14, y, 28, 1, LIT)
    picture.rect(x - 10, y + 3, 6, 4, STEEL)
    picture.rect(x + 4, y + 3, 6, 4, STEEL)
    for link in range(y + 10, 86, 3):
        picture.rect(x - 1 + (link // 3) % 2, link, 2, 2, SHADE)
    # The hook, a block and a curl.
    picture.rect(x - 4, 86, 9, 7, STEEL)
    picture.rect(x - 4, 86, 9, 1, LIT)
    for step in range(12):
        angle = math.pi * step / 11
        picture.rect(x + 1 - 5 * math.cos(angle), 96 + 5 * math.sin(angle), 2, 2, SHADE)
    picture.rect(x - 5, 94, 2, 3, SHADE)


def cab(picture):
    """The operator's cab, hung off the left leg under the beam."""
    left, top = LEGS[0] + LEG_WIDTH, BEAM_BOTTOM + 4
    picture.rect(left, top, 34, 30, STEEL)
    picture.rect(left, top, 34, 1, EDGE)
    picture.rect(left + 33, top, 1, 30, SHADE)
    picture.rect(left + 5, top + 6, 22, 11, GLASS)
    picture.rect(left + 15, top + 6, 1, 11, SHADE)
    picture.rect(left, top + 30, 34, 3, SHADE)
    picture.rect(left + 4, top + 20, 26, 2, RUST)


def overgrow(picture):
    """Moss along the beam's top and ivy let down the left leg."""
    rng = random.Random(901)
    x = LEGS[0]
    while x < LEGS[1] + LEG_WIDTH:
        width = rng.randrange(6, 22)
        if rng.random() < 0.5:
            for column in range(x, x + width):
                if BREAK[0] - 2 <= column < BREAK[1] + 2:
                    continue
                top = BEAM_TOP + sag(column)
                picture.dot(column, top - 1, MOSS[1])
                if rng.random() < 0.5:
                    picture.dot(column, top - 2, MOSS[1])
        x += width + rng.randrange(10, 60)
    for strand in range(5):
        x = LEGS[0] + 6 + strand * 7
        for y in range(BEAM_BOTTOM, BEAM_BOTTOM + rng.randrange(30, 90)):
            if rng.random() < 0.2:
                x += rng.choice((-1, 1))
            picture.dot(x, y, MOSS[0])
            if y % 4 == strand % 4:
                picture.dot(x + 1, y, MOSS[1])
    for x, length in ((LEGS[1] + 8, 40), (LEGS[1] + 30, 26), (300, 18)):
        for y in range(length):
            picture.dot(x, BEAM_BOTTOM + 4 + sag(x) + y, RUST)


def gantry():
    picture = Picture()
    for left in LEGS:
        leg(picture, left, BEAM_TOP - 4)
    beam(picture)
    cab(picture)
    trolley(picture, 200)
    overgrow(picture)
    rgba = picture.rgba
    # Into the street mist toward its feet, as the skyline goes.
    rows = np.arange(HEIGHT)[:, None, None]
    amount = np.clip((rows - 70) / (HEIGHT - 70), 0, 1) * 0.42
    colours = rgba[..., :3].astype(float)
    colours += (np.array(ImageColor.getrgb(MIST), float) - colours) * amount
    rgba[..., :3] = colours.round().astype(np.uint8)
    return Image.fromarray(rgba)


def export(output):
    path = output / "props/ruins/gantry.png"
    path.parent.mkdir(parents=True, exist_ok=True)
    gantry().save(path, optimize=True)
