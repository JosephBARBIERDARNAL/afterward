"""The hero's body: Lean (`w3_lean.py`) on Q's skeleton, so it plays every
move of `q_moves` (`q_preview.py` and `q_export.py` draw with it).

`draw(pose, t, fx, bare)` returns a frame of the Lean body in a pose of
`q_moves`: Q's pelvis, chest, head, ankles and fists place the joints (knees
and elbows solved the same way), and Lean's one smooth field of dust is laid
over them. The wind (`wind_rot`, `wind_len`) turns and stretches the trails.
A move's effects (fist streaks, bursts, dust, rings, motes) are Q's own.

`IDLE` is Lean's own stance, upright and at ease, in Q's terms, and the one
every move sets off from; `lean_idle(i)` breathes it over the 64-frame idle.
Every pose slouches (`slouched`).
"""

from __future__ import annotations

import math
from dataclasses import replace

import numpy as np

from art.motion import wave
from tinyworld import Style

from . import flow, q_rig
from .q_rig import (
    FORE,
    SHIN,
    THIGH,
    UPPER,
    Fx,
    Pose,
    ShedFrame,
    Torso,
    burst,
    cool,
    dust,
    head_at,
    ik,
    puff,
    ring,
    rint,
    streak,
)
from .space import space
from .w3_lean import (
    BARE_MOTES,
    BODY,
    MOTE,
    OUTLINE,
    RIM,
    _segment,
    body_field,
    dissolve,
    lean_parts,
    paint,
)

ARM_EDGE = BODY[5]

_YY, _XX = np.mgrid[0:128, 0:128].astype(np.float64) + 0.5

# Upright and at ease: the hands hanging at the sides, the weight settled.
IDLE = Pose(
    pelvis=(65.5, 100.0),
    chest=(67.0, 80.0),
    head=(71.0, 68.0),
    n_ankle=(58.0, 124.0),
    f_ankle=(72.0, 124.0),
    n_fist=(60.0, 102.0),
    f_fist=(74.0, 101.0),
    n_elbow=(-1.0, 0.2),
    f_elbow=(1.0, 0.2),
    n_knee=(1.0, -0.2),
    f_knee=(1.0, -0.2),
)


# Every pose slouches: the chest sunk forward, the head bowed below the
# shoulders' line.
SLOUCH_CHEST = (-2.0, 3.5)
SLOUCH_HEAD = (1.0, 6.5)


def slouched(pose: Pose) -> Pose:
    """`pose`, slouched."""
    return replace(
        pose,
        chest=(pose.chest[0] + SLOUCH_CHEST[0], pose.chest[1] + SLOUCH_CHEST[1]),
        head=(pose.head[0] + SLOUCH_HEAD[0], pose.head[1] + SLOUCH_HEAD[1]),
    )


def lean_idle(i):
    """Lean's stance on frame `i` of Q's 64-frame idle: it breathes twice a
    loop and its hands sway."""
    t = (i % 64) / 64
    sink = round((1 - math.cos(math.tau * t * 2)) / 2)
    p = IDLE.moved(upper_dy=sink)
    sway = lambda q, ph: (q[0] + round(0.6 * wave(t, 1, ph)), q[1])  # noqa: E731
    return replace(p, n_fist=sway(p.n_fist, 0.2), f_fist=sway(p.f_fist, 0.7))


def lerp(a, b, k):
    return (a[0] + (b[0] - a[0]) * k, a[1] + (b[1] - a[1]) * k)


def along(a, b, d):
    """`d` px past `b`, on the line from `a`."""
    dx, dy = b[0] - a[0], b[1] - a[1]
    n = math.hypot(dx, dy) or 1.0
    return (b[0] + dx / n * d, b[1] + dy / n * d)


def joints(pose: Pose):
    """Lean's joints from a pose of Q's."""
    pelvis, chest = rint(pose.pelvis), rint(pose.chest)
    tor = Torso(pelvis, chest)
    at = tor.at
    hx, hy = head_at(pose)
    skull = (hx + 1.5, hy - 0.5)
    ch = at((66.5, 80))
    nsho = q_rig.add(at((63.5, 80.5)), pose.n_shoulder)
    fsho = at((73.0, 79.5))
    nelb, nfist = ik(
        nsho, rint(pose.n_fist), UPPER * pose.n_reach, FORE * pose.n_reach, pose.n_elbow
    )
    felb, ffist = ik(fsho, rint(pose.f_fist), UPPER, FORE, pose.f_elbow)
    nhip, fhip = at((63.5, 99.5)), at((68.0, 99.5))
    nknee, nank = ik(
        nhip,
        rint(pose.n_ankle),
        THIGH * pose.n_leg_reach,
        SHIN * pose.n_leg_reach,
        pose.n_knee,
    )
    fknee, fank = ik(fhip, rint(pose.f_ankle), THIGH, SHIN, pose.f_knee)

    def toe(knee, ank, style):
        if style == "flat":
            return (ank[0] + 4.5, ank[1] + 1.7)
        return along(knee, ank, 4.0)  # pointed: on along the shin

    return {
        "skull": skull,
        "neck": lerp(skull, ch, 0.6),
        "nsho": nsho,
        "fsho": fsho,
        "chest": ch,
        "waist": lerp(ch, pelvis, 0.7),
        "pelvis": pelvis,
        "nelb": nelb,
        "nwri": lerp(nelb, nfist, 0.78),
        "nhand": nfist,
        "felb": felb,
        "fwri": lerp(felb, ffist, 0.78),
        "fhand": ffist,
        "nhip": nhip,
        "nknee": nknee,
        "nankle": nank,
        "ntoe": toe(nknee, nank, pose.n_foot),
        "fhip": fhip,
        "fknee": fknee,
        "fankle": fank,
        "ftoe": toe(fknee, fank, pose.f_foot),
    }


def mix(a, b, k):
    return a + (b - a) * k


def flow_motes(f, t, spots, phi, still, sdf, centre):
    """Lean's motes, carried on the flow: blown off the back edge, or, still,
    leaving the body every way (one in two of them)."""
    bx, by = flow.heading(phi)
    for n, (x0, y0, rc, trips, ph, wob) in enumerate(spots):
        if still > 0.5 and n % flow.MOTE_EVERY:
            continue
        u = (t * trips + ph) % 1.0
        sway = 1.5 * math.sin(math.tau * (u * 2 + wob))
        x = x0 + bx * u * rc - by * sway
        y = y0 + by * u * rc + bx * sway
        dx, dy = bx, by
        if still > 0:
            sx, sy, ox, oy = flow.surface(sdf, centre, (ph * 7.31 + n * 0.618) % 1.0)
            oy -= 0.35  # what leaves rises a little
            m = math.hypot(ox, oy)
            ox, oy = ox / m, oy / m
            d = u * rc * flow.MOTE_REACH
            ex, ey = sx + ox * d - oy * sway, sy + oy * d + ox * sway
            x, y = mix(x, ex, still), mix(y, ey, still)
            dx, dy = mix(dx, ox, still), mix(dy, oy, still)
        k = min(3, int(u * 4))
        for j in range(3 if u < 0.6 else 2):
            xi, yi = int(math.floor(x - j * dx)), int(math.floor(y - j * dy))
            if 0 <= xi < space.width and 0 <= yi < space.height and not f.alpha[yi, xi]:
                m_ = np.zeros((space.height, space.width), dtype=bool)
                m_[yi, xi] = True
                col = np.zeros((space.height, space.width, 3))
                col[yi, xi] = MOTE[min(3, k + j)]
                f.paint(m_, col, group="mote", outline=False, lines=False)


def draw(
    pose: Pose,
    t: float,
    fx: Fx | None = None,
    bare: bool = False,
) -> ShedFrame:
    """One frame of Lean in `pose`, slouched. `bare` draws the body alone
    (for afterimages)."""
    fx = fx or Fx()
    pose = slouched(pose)
    p = joints(pose)
    wr, wl = pose.wind_rot, pose.wind_len

    f = ShedFrame(
        size=space.size, style=Style(rim=RIM, rim_strength=0.35, outline=OUTLINE)
    )
    f.unravel = 0.0
    sk = p["skull"]
    cx = p["pelvis"][0]
    # the trails slope up the wind; rising turns them down, a run stretches them
    slope = max(-0.6, min(0.8, 0.25 - 0.6 * wr))
    reach = wl
    phi = math.atan(slope)
    still = pose.still
    centre = p["waist"]
    dens, light, sdf = body_field(lean_parts(p))

    for r in fx.rings:
        ring(f, *r, back=True)
    if not bare:
        for d in fx.dust:
            dust(f, *d)
    na, nb = flow.noise(t, phi, still, centre)
    g = flow.grain(t, math.atan(0.25), still, centre)
    core = dens.copy()
    behind = flow.trailing((cx - 1.5, centre[1]), 10.0, phi, still)
    dens = dens * (0.6 + 0.72 * g - 0.32 * behind * (1 - nb))
    ends = [p["nhand"], p["fhand"], p["ntoe"], p["ftoe"]]
    dens = dissolve(dens, g, nb, ends, 3.5)
    # looser dust inside shows as darker pits
    hole = (core > 0.97) & (g * (0.6 + 0.8 * nb) < 0.4)
    light = np.where(hole, light - 0.3, light)
    edge = (sdf > -2) & (sdf < 0.5)
    light = np.where(edge, light + 0.08, light)
    if not bare:
        tail = flow.smear(
            core * (0.5 + 0.7 * g),
            int(48 * reach),
            13.0 * reach,
            phi,
            still,
        )
        streaks_ = np.clip((g - 0.42) * 3.0, 0, 1) * np.clip((na - 0.2) * 2.0, 0, 1)
        halo = mix(1.0, flow.HALO, still)
        dens = np.maximum(dens, tail * streaks_ * 0.95 * halo)
        crown = np.clip(
            -_segment((sk[0] - 1, sk[1] - 1), (sk[0] - 1, sk[1] - 1), 4.5, 4.5)[0] / 3,
            0,
            1,
        )
        dens = np.maximum(
            dens,
            flow.smear(
                crown,
                int(28 * reach),
                9.0,
                phi + 0.14,
                still,
            )
            * np.clip((g - 0.38) * 2.5, 0, 1)
            * 0.75,
        )
        for hx, hy in (p["nhand"], p["fhand"]):
            hand = np.exp(
                -(((space.geometry.xx - hx) ** 2 + (space.geometry.yy - hy) ** 2) / 3.5)
            )
            dens = np.maximum(
                dens,
                flow.smear(hand, int(18 * reach), 5.5, phi - 0.1, still)
                * np.clip((g - 0.3) * 2.2, 0, 1)
                * 0.68,
            )
        # a haze round the feet while they are on the floor
        floor = max(p["nankle"][1], p["fankle"][1])
        steep = max(0.0, 1 - abs(phi) / 0.9)
        level = mix(steep, 1.0, still)
        if floor > 118 and level > 0:
            hgt = 127.5 - space.geometry.yy
            fx_ = (p["nankle"][0] + p["fankle"][0]) / 2
            haze = np.clip(1 - hgt / 7.0, 0, 1) * np.clip(
                1
                - np.abs(space.geometry.xx - fx_)
                / (22 + 14 * mix((space.geometry.xx < fx_).astype(float), 0.5, still)),
                0,
                1,
            )
            haze *= (0.3 + 0.75 * nb * g) * min(1.0, (floor - 118) / 5) * level
            dens = np.maximum(dens, haze * 0.62)
    light = light + 0.12 * (na - 0.5) + 0.1 * (g - 0.5)
    paint(f, dens, light, sdf, thr=0.18)
    # the near arm's edge, lit where it crosses the trunk, so the arm reads
    # against the body's dark instead of sinking into it
    arm = np.minimum.reduce(
        [
            _segment(p["nsho"], p["nelb"], 2.0, 1.6)[0],
            _segment(p["nelb"], p["nwri"], 1.6, 0.8)[0],
            _segment(p["nwri"], p["nhand"], 0.9, 0.4)[0],
        ]
    )
    trunk = np.minimum.reduce(
        [
            _segment(p["chest"], p["waist"], 4.4, 2.6)[0],
            _segment(p["waist"], p["pelvis"], 2.6, 3.5)[0],
            _segment(p["nhip"], p["nknee"], 3.1, 2.3)[0],
            _segment(p["fhip"], p["fknee"], 3.0, 2.2)[0],
        ]
    )
    shoulder = (
        np.hypot(space.geometry.xx - p["nsho"][0], space.geometry.yy - p["nsho"][1])
        > 3.0
    )
    edge = (arm > -1.1) & (arm <= 0.0) & (trunk < -0.8) & shoulder & (dens > 0.42)
    if edge.any():
        col = np.zeros((128, 128, 3))
        col[edge] = ARM_EDGE
        f.paint(edge, col, group="smoke", outline=False, lines=False)
    # The hood, the forward shoulder and the striking arm keep a harder rim,
    # so the hero's outline holds where it crosses a dark body in melee.
    xx, yy = space.geometry.xx, space.geometry.yy
    f.rim_boost = (
        (np.hypot(xx - sk[0], yy - sk[1]) < 7.5)
        | (np.hypot(xx - p["fsho"][0], yy - p["fsho"][1]) < 4.5)
        | (arm < 1.0)
    )
    if pose.f_hot > 0.2:
        f.rim_boost |= (
            np.minimum(
                _segment(p["felb"], p["fwri"], 1.5, 0.8)[0],
                _segment(p["fwri"], p["fhand"], 0.9, 0.4)[0],
            )
            < 1.0
        )
    if not bare:
        dx = cx - 64.5
        spots = BARE_MOTES
        flow_motes(
            f,
            t,
            [(x + dx, y, rc * reach, tr, ph, wb) for x, y, rc, tr, ph, wb in spots],
            math.atan(0.22),
            still,
            sdf,
            centre,
        )

        # knuckles burning on a blow
        for hand, hot in ((p["nhand"], pose.n_hot), (p["fhand"], pose.f_hot)):
            if hot > 0.2:
                hx, hy = hand
                pts = (
                    [(hx, hy), (hx + 1, hy), (hx, hy - 1)] if hot > 0.6 else [(hx, hy)]
                )
                f.pixels(pts, cool(0.6 - 0.6 * hot), group="knuckle", outline=False)
        for s in fx.streaks:
            streak(f, *s)

    for pf in fx.puffs:
        puff(f, *pf)
    for b in fx.bursts + fx.glows:
        burst(f, *b)
    for r in fx.rings:
        ring(f, *r, back=False)
    for at_, heat in fx.motes:
        f.pixels([at_], cool(1 - heat), group="motes")
    return f
