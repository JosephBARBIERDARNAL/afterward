"""The hero's body: Lean (`w3_lean.py`) on Q's skeleton, so it plays every
move of `q_moves` (`q_preview.py` and `q_export.py` draw with it).

`draw(pose, t, fx, bare, masked, detached_mask)` takes the same arguments as
`q_rig.draw` and returns a frame of the Lean body in that pose: Q's pelvis,
chest, head, ankles and fists place the joints (knees and elbows solved the
same way), and Lean's one smooth field of smoke is laid over them. How much
of the bare form's dust it carries follows the mask: all of it bare-faced,
then less as the mask's light (`pose.power`) runs down the body, so putting
the mask on gathers the dust into the figure. The wind (`wind_rot`,
`wind_len`) turns and stretches the trails and threads. A move's effects
(fist streaks, bursts, dust, rings, motes) are Q's own.

`IDLE` is Lean's own stance, upright and at ease, in Q's terms, and the one
every move sets off from; `lean_idle(i)` breathes it over the 64-frame idle.
Bare-faced, every pose slouches (`slouched`).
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
    draw_mask,
    dust,
    head_at,
    ik,
    lit_line,
    puff,
    ring,
    rint,
    streak,
)
from .q_shedding import flare
from .space import space
from .w3_lean import (
    BARE_MOTES,
    BODY,
    MASK_MOTES,
    MOTE,
    OUTLINE,
    RIM,
    SPARK,
    _segment,
    back_edge,
    body_field,
    dissolve,
    lean_parts,
    paint,
    thread,
)

ARM_EDGE = BODY[5]

_YY, _XX = np.mgrid[0:128, 0:128].astype(np.float64) + 0.5
TAU = math.tau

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


# Bare-faced, every pose slouches: the chest sunk forward, the head bowed
# below the shoulders' line. It straightens as the mask's light runs down.
SLOUCH_CHEST = (-2.0, 3.5)
SLOUCH_HEAD = (1.0, 6.5)


def slouched(pose: Pose, k: float) -> Pose:
    """`pose` slouched by `1 - k` (k the mask's hold on the body)."""
    s = 1 - k
    if s <= 0:
        return pose
    return replace(
        pose,
        chest=(
            pose.chest[0] + SLOUCH_CHEST[0] * s,
            pose.chest[1] + SLOUCH_CHEST[1] * s,
        ),
        head=(pose.head[0] + SLOUCH_HEAD[0] * s, pose.head[1] + SLOUCH_HEAD[1] * s),
    )


def lean_idle(i):
    """Lean's stance on frame `i` of Q's 64-frame idle: it breathes twice a
    loop and its hands sway."""
    t = (i % 64) / 64
    sink = round((1 - math.cos(math.tau * t * 2)) / 2)
    p = IDLE.moved(upper_dy=sink)
    sway = lambda q, ph: (q[0] + round(0.6 * wave(t, 1, ph)), q[1])  # noqa: E731
    return replace(p, n_fist=sway(p.n_fist, 0.2), f_fist=sway(p.f_fist, 0.7))


def front_edge(sdf, x, y):
    """The first pixel of the body's front edge right of (x, y), on its row."""
    yi, xi = int(y), int(x)
    while xi < 126 and sdf[yi, xi + 1] < -0.6:
        xi += 1
    return (xi + 0.5, yi + 0.5)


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


def flow_motes(f, t, spots, phi, still, sdf, centre, grow=1.0):
    """Lean's motes, carried on the flow: blown off the back edge, or, still,
    leaving the body every way (one in two of them). Blown, they have gone
    only `grow` of their way yet."""
    bx, by = flow.heading(phi)
    for n, (x0, y0, rc, trips, ph, wob) in enumerate(spots):
        if still > 0.5 and n % flow.MOTE_EVERY:
            continue
        u = (t * trips + ph) % 1.0
        sway = 1.5 * math.sin(math.tau * (u * 2 + wob))
        x = x0 + bx * u * rc * grow - by * sway
        y = y0 + by * u * rc * grow + bx * sway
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
    masked: bool = True,
    detached_mask: bool = False,
) -> ShedFrame:
    """One frame of Lean in `pose`. `bare` draws the body alone (for
    afterimages); without `masked` the face is bare and the body is the bare
    form's dust; `detached_mask` leaves the mask to another layer."""
    fx = fx or Fx()
    k = pose.power if masked else 0.0  # 0 the bare form's dust, 1 the masked
    pose = slouched(pose, k)
    p = joints(pose)
    wr, wl = pose.wind_rot, pose.wind_len
    lit_to = lit_line(pose) if masked else -1.0

    def lit(q):
        return q[1] <= lit_to

    f = ShedFrame(
        size=space.size, style=Style(rim=RIM, rim_strength=0.35, outline=OUTLINE)
    )
    f.unravel = 0.0
    sk = p["skull"]
    head = (round(sk[0] - 1.5), round(sk[1] + 0.5))
    cx = p["pelvis"][0]
    # the trails slope up the wind; rising turns them down, a run stretches them
    slope = max(-0.6, min(0.8, mix(0.25, 0.22, k) - 0.6 * wr))
    reach = wl
    phi = math.atan(slope) + pose.lift
    still = pose.still
    grow = pose.grow
    # threads reach out as far as the blown dust has, and whole when still
    stretch = mix(grow, 1.0, still)
    centre = p["waist"]
    dens, light, sdf = body_field(lean_parts(p))

    for r in fx.rings:
        ring(f, *r, back=True)
    if not bare:
        for d in fx.dust:
            dust(f, *d)
        # threads off the far arm and leg, behind the body
        for root, ln, ph, ang in (
            ((p["felb"][0] - 1, p["felb"][1] + 1), 20, 0.55, 3.0),
            ((p["fwri"][0] - 1, p["fwri"][1] + 1), 22, 0.3, 3.2),
            ((p["fknee"][0] - 2, p["fknee"][1]), 18, 0.8, 3.0),
        ):
            if lit(root):
                a = flow.thread_angle(ang, wr, pose.lift, still, sdf, *root)
                thread(f, root, t, ln * reach * stretch, ph, a)
        if k > 0.5:
            roots = [
                p["nsho"],
                p["nelb"],
                (p["waist"][0] - 3, p["waist"][1]),
                (sk[0] - 4, sk[1]),
            ]
            for j in range(10):
                rx, ry = roots[j % len(roots)]
                if not lit((rx, ry)):
                    continue
                u = (t * (1 + j % 2) + j * 0.37) % 1.0
                x = rx - 3 - u * 46 * reach
                y = ry - u * 10 + 2.0 * math.sin(math.tau * (u * 2 + j * 0.3))
                f.pixels(
                    [(x, y)], SPARK[min(2, int(u * 3.2))], group="spark", outline=False
                )

    na, nb = flow.noise(t, phi, still, centre)
    g = flow.grain(t, math.atan(mix(0.25, 0.15, k)) + pose.lift, still, centre)
    core = dens.copy()
    behind = flow.trailing((cx - 1.5, centre[1]), mix(10.0, 8.0, k), phi, still)
    dens = dens * (
        mix(0.6, 0.78, k)
        + mix(0.72, 0.45, k) * g
        - mix(0.32, 0.22, k) * behind * (1 - nb)
    )
    ends = [p["nhand"], p["fhand"], p["ntoe"], p["ftoe"]]
    dens = dissolve(dens, g, nb, ends, mix(3.5, 3.0, k))
    if k < 0.5:  # bare, looser dust inside shows as darker pits
        hole = (core > 0.97) & (g * (0.6 + 0.8 * nb) < 0.4)
        light = np.where(hole, light - 0.3 * (1 - 2 * k), light)
        edge = (sdf > -2) & (sdf < 0.5)
        light = np.where(edge, light + 0.08, light)
    if not bare:
        tail = flow.smear(
            core * (mix(0.5, 0.45, k) + mix(0.7, 0.6, k) * g),
            int(mix(48, 34, k) * reach),
            mix(13.0, 9.0, k) * reach,
            phi,
            still,
            grow=grow,
        )
        streaks_ = np.clip((g - mix(0.42, 0.44, k)) * 3.0, 0, 1) * np.clip(
            (na - mix(0.2, 0.26, k)) * 2.0, 0, 1
        )
        halo = mix(1.0, flow.HALO, still)
        dens = np.maximum(dens, tail * streaks_ * mix(0.95, 0.9, k) * halo)
        crown = np.clip(
            -_segment((sk[0] - 1, sk[1] - 1), (sk[0] - 1, sk[1] - 1), 4.5, 4.5)[0] / 3,
            0,
            1,
        )
        dens = np.maximum(
            dens,
            flow.smear(
                crown,
                int(mix(28, 20, k) * reach),
                mix(9.0, 7.0, k),
                phi + 0.14,
                still,
                grow=grow,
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
                flow.smear(hand, int(18 * reach), 5.5, phi - 0.1, still, grow=grow)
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
            haze = np.clip(1 - hgt / mix(7.0, 5.0, k), 0, 1) * np.clip(
                1
                - np.abs(space.geometry.xx - fx_)
                / (
                    mix(22, 16, k)
                    + mix(14, 12, k)
                    * mix((space.geometry.xx < fx_).astype(float), 0.5, still)
                ),
                0,
                1,
            )
            haze *= (0.3 + 0.75 * nb * g) * min(1.0, (floor - 118) / 5) * level
            dens = np.maximum(dens, haze * mix(0.62, 0.55, k))
    light = light + mix(0.12, 0.08, k) * (na - 0.5) + mix(0.1, 0.06, k) * (g - 0.5)
    paint(f, dens, light, sdf, thr=mix(0.18, 0.2, k))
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
    if not bare:
        dx = cx - 64.5
        spots = MASK_MOTES if k > 0.5 else BARE_MOTES
        flow_motes(
            f,
            t,
            [(x + dx, y, rc * reach, tr, ph, wb) for x, y, rc, tr, ph, wb in spots],
            math.atan(0.22) + pose.lift,
            still,
            sdf,
            centre,
            grow,
        )

        # threads off the back edges, in front; none off the near arm, which
        # they would hide
        for (x, y), ln, ph, ang, bend in (
            ((sk[0], sk[1] - 3), 17, 0.2, 2.8, 0.5),
            ((sk[0], sk[1] + 2), 10, 0.7, 3.2, -0.3),
            ((p["neck"][0], p["neck"][1] + 3), 13, 0.45, 2.7, 0.6),
            ((p["nsho"][0] + 1, p["nsho"][1] + 1), 19, 0.4, 3.0, -0.6),
            ((p["waist"][0], p["waist"][1] - 1), 12, 0.35, 3.3, -0.5),
            ((p["nhip"][0], p["nhip"][1] + 4), 14, 0.15, 2.9, 0.5),
            ((p["nknee"][0], p["nknee"][1] + 2), 10, 0.5, 3.2, -0.6),
            ((p["nankle"][0] + 0.5, p["nankle"][1] - 3), 8, 0.75, 2.8, 0.2),
        ):
            if not (0 <= x < 127 and 0 <= y < 127) or not lit((x, y)):
                continue
            front = still > 0.5 and int(ph * 20) % 2
            rx, ry = front_edge(sdf, x, y) if front else back_edge(sdf, x, y)
            rx += (1 if front else -1) * (int(ph * 11) % 3)
            thread(
                f,
                (rx, ry),
                t,
                ln * reach * stretch,
                ph,
                flow.thread_angle(ang, wr, pose.lift, still, sdf, rx, ry),
                bend,
                trips=1 + int(ph * 7) % 2,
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

    if masked and not detached_mask:
        draw_mask(f, head, t, max(flare(t), pose.n_hot, pose.f_hot), eye=pose.eye)
    for pf in fx.puffs:
        puff(f, *pf)
    for b in fx.bursts + fx.glows:
        burst(f, *b)
    for r in fx.rings:
        ring(f, *r, back=False)
    for at_, heat in fx.motes:
        f.pixels([at_], cool(1 - heat), group="motes")
    return f
