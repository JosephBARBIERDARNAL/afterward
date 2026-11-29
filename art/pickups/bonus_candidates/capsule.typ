// Candidate C, the capsule: a glass tube capped in steel, a gold shard
// turning and bobbing inside it in a rising stream of bubbles, lights
// chasing round its base.
#import "_candidate.typ": facet, strip, turn
#import "../../_palettes.typ": steel

#let palette = (
  "#": rgb("#0d0c16"),
  "d": steel.d,
  "m": steel.m,
  "l": steel.l,
  "r": steel.r,
  "g": rgb("#2b3346"), // the glass, a cold tint over what is behind
  "h": rgb("#9fb4cc"), // glass catching the light
  "1": rgb("#9a5c16"),
  "2": rgb("#d08a26"),
  "3": rgb("#f2b445"),
  "4": rgb("#ffd27a"),
  "5": rgb("#fff1c4"),
  "o": rgb("#3a2a10"), // a light turned off
)

#let cx = 23.5

#strip(palette, (f, x, y) => {
  let dx = calc.abs(x - cx)
  // the caps
  if y >= 4 and y <= 10 and dx <= 13 - (if y == 4 { 2 } else { 0 }) {
    return if y == 10 { "d" } else if y <= 5 { "r" } else if x < cx {
      "l"
    } else { "m" }
  }
  if y >= 50 and y <= 63 and dx <= 14 - (if y == 50 { 1 } else { 0 }) {
    if y >= 56 and y <= 57 {
      // three lights chasing round the base
      for k in range(4) {
        let lx = 14 + k * 7
        if x >= lx and x <= lx + 1 {
          return if calc.rem(calc.quo(f, 3), 4) == k { "4" } else { "o" }
        }
      }
    }
    return if y == 50 { "r" } else if y == 63 or dx >= 13 { "d" } else if (
      x < cx
    ) { "l" } else { "m" }
  }
  if y > 10 and y < 50 and dx <= 11 {
    // the shard
    let bob = calc.round(2 * calc.sin(turn(f)))
    let top = 17 + bob
    let mid = 27 + bob
    let bottom = 42 + bob
    let hw = if y < top or y > bottom { -1 } else if y <= mid {
      6 * (y - top) / (mid - top)
    } else { 6 * (bottom - y) / (bottom - mid) }
    if hw > 0.5 and dx <= hw {
      let (light, edge) = facet((x - cx) / hw, 6, turn(f) / 6, 0.12)
      let level = (
        2.6
          + 1.5 * light
          + if y < mid { 0.7 } else { -0.3 }
          + if edge { 1 } else { 0 }
      )
      return str(calc.clamp(calc.round(level), 1, 5))
    }
    // bubbles rising past it, looping every 36 px
    for (bx, off) in ((17, 0), (29, 13), (21, 25), (27, 31)) {
      let by = 48 - calc.rem(f * 3 + off, 36)
      if x == bx and (y == by or y == by - 1) { return "4" }
    }
    // the glass walls and a streak of light down it
    return if dx >= 11 { "h" } else if (
      x == 15 or x == 16 and calc.rem(y, 7) != 0
    ) { "h" } else { "g" }
  }
  none
})
