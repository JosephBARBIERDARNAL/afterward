// The bonus capsule, shared by its clips (`bonus_capsule.typ`, the idle loop,
// and `bonus_capsule_open.typ`, its taking): a glass tube capped in steel, a
// gold shard turning inside it in its own glow and a stream of bubbles, a
// beacon on its cap and six lights round its base. A clip says, frame by
// frame, how each of those stands (`body`'s `s`), and `sheet` lays its frames
// of 96 x 128 pixels in one row, rimmed in `#` so they read over any
// background.
#import "../_pixel.typ": pixels-by
#import "../_palettes.typ": steel

#let width = 96
#let height = 128
#let cx = 47.5

#let palette = (
  "#": rgb("#0d0c16"),
  "d": steel.d,
  "m": steel.m,
  "l": steel.l,
  "r": steel.r,
  "w": rgb("#c4c0dc"), // a bevel catching the light
  "a": rgb("#1c2232"), // the glass at its darkest, by the walls
  "g": rgb("#26304a"), // the glass
  "k": rgb("#3e3a40"), // the glass warmed by the shard's glow
  "K": rgb("#5a4a38"), // the glass nearest the shard
  "h": rgb("#9fb4cc"), // glass catching the light
  "H": rgb("#dce8f4"), // the brightest streak on the glass, a crack
  "1": rgb("#7a4410"),
  "2": rgb("#b86e1c"),
  "3": rgb("#e8a23a"),
  "4": rgb("#ffd27a"),
  "5": rgb("#fff1c4"),
  "6": rgb("#ffffff"),
  "o": rgb("#3a2a10"), // a light turned off
  "O": rgb("#7a5418"), // a light going out
)

// The facet of a turning prism (`n` sides, turned `angle`) that the column at
// `u` (-1 to 1 across it) shows: its brightness toward a light on the left
// (-1 to 1), and whether `u` lies on one of its edges.
#let facet(u, n, angle, edge-w) = {
  let step = 2 * calc.pi / n
  let reach = range(n).map(k => calc.sin(angle + k * step)).fold(0, calc.max)
  let v = u * reach
  let found = (0, false)
  for k in range(n) {
    let a = angle + k * step
    let normal = a + step / 2
    let lo = calc.sin(a)
    let hi = calc.sin(a + step)
    if calc.cos(normal) > 0 and v >= lo and v <= hi {
      found = (-calc.sin(normal), v - lo < edge-w or hi - v < edge-w)
    }
  }
  found
}

// Steel lit from the left: a bright bevel along the top, the lit and the
// shaded half, and a dark edge on either side.
#let steel-at(x, y, top, half) = {
  let dx = calc.abs(x - cx)
  if y == top { "w" } else if y == top + 1 { "r" } else if dx >= half - 1 {
    "d"
  } else if x < cx - half / 3 { "l" } else { "m" }
}

// The cracks spreading over the glass before it breaks, each a segment from
// (x0, y0) to (x1, y1) off the middle, drawn up to `cracks` of its length.
#let crack-lines = (
  (2, 50, -14, 34),
  (2, 50, 12, 30),
  (2, 50, 17, 62),
  (2, 50, -10, 72),
  (2, 50, 4, 88),
  (-14, 34, -19, 26),
  (12, 30, 19, 24),
  (-10, 72, -19, 80),
  (17, 62, 20, 76),
)

#let cracked(x, y, cracks) = {
  let u = x - cx
  crack-lines.any(((x0, y0, x1, y1)) => {
    let (vx, vy) = (x1 - x0, y1 - y0)
    let t = ((u - x0) * vx + (y - y0) * vy) / (vx * vx + vy * vy)
    if t < 0 or t > cracks { return false }
    let (px, py) = (x0 + t * vx, y0 + t * vy)
    calc.abs(u - px) < 0.6 and calc.abs(y - py) < 0.6
  })
}

// How a body stands in frame `s`:
//   angle, sy     the shard's turn and the height of its middle
//   shard, flare  whether it is there, and how far it burns toward white (0-1)
//   glint         the row of the glint running down it, or none
//   bubbles       how far the bubbles have risen, in pixels
//   breath        how wide the glow round the shard spreads
//   lights        the six base lights' palette keys, left to right
//   beacon        the beacon's key
//   cracks        how far the cracks have spread over the glass (0-1)
//   glass         whether the glass still stands
//   frags         the pieces flying off, as (x, y, w, h, key)
//   burst         the flare the shard goes in: (core radius, ray length), or none
#let body(s, x, y) = {
  let dx = calc.abs(x - cx)
  let u = x - cx
  // the beacon on top
  if y <= 5 and dx <= 1 {
    return if y <= 1 { s.beacon } else { "m" }
  }
  // the flare the shard goes in, over everything but the steel
  if s.burst != none {
    let (core, ray) = s.burst
    let v = y - s.sy
    let d = calc.sqrt(u * u + v * v)
    let on-ray = (
      (calc.abs(u) < 1 and calc.abs(v) < ray)
        or (calc.abs(v) < 1 and calc.abs(u) < ray * 0.8)
        or (calc.abs(calc.abs(u) - calc.abs(v)) < 0.8 and d < ray * 0.55)
    )
    if d < core { return "6" }
    if d < core + 2 { return "5" }
    if on-ray { return if d < ray * 0.5 { "5" } else { "4" } }
  }
  // the pieces of glass flying off
  for (fx, fy, fw, fh, key) in s.frags {
    if x >= fx and x < fx + fw and y >= fy and y < fy + fh { return key }
  }
  // the top cap: a plate, the cap itself with its rivets, a dark lip
  if y >= 6 and y <= 9 and dx <= 16 { return steel-at(x, y, 6, 17) }
  if y >= 10 and y <= 19 and dx <= 26 {
    if y == 15 and calc.rem(calc.abs(u + 0.5), 8) == 4 { return "d" }
    return steel-at(x, y, 10, 27)
  }
  if y >= 20 and y <= 21 and dx <= 24 { return "d" }
  // the base: a collar, the housing with its lights, vents, feet
  if y >= 98 and y <= 101 and dx <= 24 {
    return if y == 98 { "m" } else { "d" }
  }
  if y >= 102 and y <= 123 and dx <= 28 {
    if y >= 110 and y <= 113 and dx <= 22 {
      let c = calc.floor(u + 22.5)
      if calc.rem(c, 8) < 6 {
        let key = s.lights.at(calc.quo(c, 8))
        return if y == 110 and key == "4" { "5" } else { key }
      }
      return "d"
    }
    if y >= 117 and y <= 119 and dx <= 18 and calc.rem(y, 2) == 1 { return "d" }
    return steel-at(x, y, 102, 29)
  }
  if y >= 124 and y <= 127 and dx >= 18 and dx <= 28 {
    return if y == 124 { "l" } else { "d" }
  }
  if y < 22 or y > 97 or dx > 22 { return none }

  // broken: jagged stubs of glass left in the caps, the tube empty
  if not s.glass {
    let tooth = calc.quo(calc.floor(u + 30), 4)
    let jag = calc.rem(tooth * 5 + 2, 7)
    let low = calc.rem(tooth * 3 + 1, 5)
    if y <= 22 + jag or y >= 96 - low {
      return if dx >= 21.5 or jag == 0 { "h" } else { "g" }
    }
    return none
  }
  // the shard
  if s.shard {
    let top = s.sy - 22
    let mid = s.sy - 4
    let bottom = s.sy + 24
    let hw = if y < top or y > bottom { -1 } else if y <= mid {
      12 * (y - top) / (mid - top)
    } else { 12 * (bottom - y) / (bottom - mid) }
    if hw > 0.5 and dx <= hw {
      let (light, edge) = facet(u / hw, 8, s.angle, 0.07)
      let level = (
        2.7
          + 1.8 * light
          + (if y < mid { 0.7 } else { -0.4 })
          + (if edge { 1.1 } else { 0 })
          + 3 * s.flare
      )
      if s.glint != none and calc.abs(y - s.glint) < 2 and light > 0.4 {
        return "6"
      }
      return str(calc.clamp(calc.round(level), 1, 6))
    }
  }
  // cracks
  if s.cracks > 0 and cracked(x, y, s.cracks) { return "H" }
  // bubbles rising past it, two pixels wide, wobbling as they go
  for (bx, off) in ((-12, 0), (9, 23), (-5, 41), (14, 55), (-15, 62), (4, 11)) {
    let by = 96 - calc.rem(calc.floor(s.bubbles) + off, 72)
    let wob = calc.round(1.2 * calc.sin(by / 6 + off))
    let px = cx + bx + wob
    if (x >= px - 0.5 and x <= px + 1.5) and (y == by or y == by - 1) {
      return if y == by - 1 and x < px + 0.5 { "5" } else { "4" }
    }
  }
  // the glass walls and its streaks of light
  if dx >= 21.5 { return "h" }
  if x == cx - 17.5 or x == cx - 16.5 {
    return if calc.rem(y, 13) < 2 { "g" } else if x == cx - 17.5 { "H" } else {
      "h"
    }
  }
  if x == cx + 15.5 and calc.rem(y + 5, 11) > 3 { return "h" }
  if dx >= 19.5 { return "a" }
  // the glow round the shard
  let gx = u / 1.1
  let gy = (y - s.sy) / 1.9
  let d = calc.sqrt(gx * gx + gy * gy)
  if d < 15 * s.breath { return "K" }
  if d < 20 * s.breath { return "k" }
  "g"
}

// A clip: `states` lists how the body stands in each frame, laid in one row.
#let sheet(states) = pixels-by(width * states.len(), height, palette, (
  sx,
  y,
) => {
  let s = states.at(calc.quo(sx, width))
  let x = calc.rem(sx, width)
  let at(x, y) = if x < 0 or y < 0 or x >= width or y >= height {
    none
  } else { body(s, x, y) }
  let key = at(x, y)
  if key != none { key } else if (
    at(x - 1, y) != none
      or at(x + 1, y) != none
      or at(x, y - 1) != none
      or at(x, y + 1) != none
  ) { "#" } else { none }
})
