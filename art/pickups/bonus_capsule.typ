// The bonus item a cleared room lays on its `bonus` spot: a glass tube capped
// in steel, a gold shard turning and bobbing inside it in its own glow and a
// rising stream of bubbles, a beacon blinking on its cap and lights chasing
// round its base. An idle loop of 24 frames of 96 x 128 pixels in one row
// (`room_flow.bonus_pickup` of `config/gameplay.yaml` says how tall it is
// drawn), rimmed in `#` so it reads over any background.
#import "../_pixel.typ": pixels-by
#import "../_palettes.typ": steel

#let width = 96
#let height = 128
#let frames = 24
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
  "H": rgb("#dce8f4"), // the brightest streak on the glass
  "1": rgb("#7a4410"),
  "2": rgb("#b86e1c"),
  "3": rgb("#e8a23a"),
  "4": rgb("#ffd27a"),
  "5": rgb("#fff1c4"),
  "6": rgb("#ffffff"),
  "o": rgb("#3a2a10"), // a light turned off
  "O": rgb("#7a5418"), // a light going out
)

// The phase of a frame round the loop, in radians.
#let turn(f) = 2 * calc.pi * f / frames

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

#let shard-center(f) = 58 + 3.5 * calc.sin(turn(f))

#let body(f, x, y) = {
  let dx = calc.abs(x - cx)
  // the beacon on top, blinking once a loop
  if y <= 5 and dx <= 1 {
    return if y <= 1 {
      if f < 3 { "6" } else if f < 6 { "4" } else { "o" }
    } else { "m" }
  }
  // the top cap: a plate, the cap itself with its rivets, a dark lip
  if y >= 6 and y <= 9 and dx <= 16 { return steel-at(x, y, 6, 17) }
  if y >= 10 and y <= 19 and dx <= 26 {
    if y == 15 and calc.rem(calc.abs(x - cx + 0.5), 8) == 4 { return "d" }
    return steel-at(x, y, 10, 27)
  }
  if y >= 20 and y <= 21 and dx <= 24 { return "d" }
  // the base: a collar, the housing with its chasing lights, vents, feet
  if y >= 98 and y <= 101 and dx <= 24 {
    return if y == 98 { "m" } else { "d" }
  }
  if y >= 102 and y <= 123 and dx <= 28 {
    if y >= 110 and y <= 113 and dx <= 22 {
      let k = calc.quo(calc.floor(x - cx + 22.5), 8)
      let lit = calc.rem(calc.quo(f, 4), 6)
      if calc.rem(calc.floor(x - cx + 22.5), 8) < 6 {
        return if k == lit { if y == 110 { "5" } else { "4" } } else if (
          calc.rem(k + 1, 6) == lit
        ) { "O" } else { "o" }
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

  // inside the glass: the shard
  let sy = shard-center(f)
  let top = sy - 22
  let mid = sy - 4
  let bottom = sy + 24
  let hw = if y < top or y > bottom { -1 } else if y <= mid {
    12 * (y - top) / (mid - top)
  } else { 12 * (bottom - y) / (bottom - mid) }
  if hw > 0.5 and dx <= hw {
    let (light, edge) = facet((x - cx) / hw, 8, turn(f) / 8, 0.07)
    let level = (
      2.7
        + 1.8 * light
        + (if y < mid { 0.7 } else { -0.4 })
        + (if edge { 1.1 } else { 0 })
    )
    // a glint sliding down the lit edge once a loop
    if (
      calc.abs(y - (top + calc.rem(f * 4, 96))) < 2 and light > 0.4
    ) { return "6" }
    return str(calc.clamp(calc.round(level), 1, 5))
  }
  // bubbles rising past it, two pixels wide, wobbling as they go
  for (bx, off) in ((-12, 0), (9, 23), (-5, 41), (14, 55), (-15, 62), (4, 11)) {
    let by = 96 - calc.rem(f * 3 + off, 72)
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
  // the glow round the shard, breathing
  let gx = (x - cx) / 1.1
  let gy = (y - sy) / 1.9
  let d = calc.sqrt(gx * gx + gy * gy)
  let breath = 1 + 0.12 * calc.sin(turn(f) * 2)
  if d < 15 * breath { return "K" }
  if d < 20 * breath { return "k" }
  "g"
}

#pixels-by(width * frames, height, palette, (sx, y) => {
  let f = calc.quo(sx, width)
  let x = calc.rem(sx, width)
  let at(x, y) = if x < 0 or y < 0 or x >= width or y >= height {
    none
  } else { body(f, x, y) }
  let key = at(x, y)
  if key != none { key } else if (
    at(x - 1, y) != none
      or at(x + 1, y) != none
      or at(x, y - 1) != none
      or at(x, y + 1) != none
  ) { "#" } else { none }
})
