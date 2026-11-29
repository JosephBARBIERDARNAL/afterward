// Candidate B, the orb: a ball of gold light hovering over a steel plinth, a
// ring of three sparks circling it and a thin stream of light running up
// from the plinth into it.
#import "_candidate.typ": strip, turn
#import "../../_palettes.typ": steel

#let palette = (
  "#": rgb("#1a1008"),
  "d": steel.d,
  "m": steel.m,
  "l": steel.l,
  "r": steel.r,
  "1": rgb("#9a5c16"),
  "2": rgb("#d08a26"),
  "3": rgb("#f2b445"),
  "4": rgb("#ffd27a"),
  "5": rgb("#fff1c4"),
  "w": rgb("#ffffff"),
)

#let cx = 23.5

#let plinth(f, x, y) = {
  let dx = calc.abs(x - cx)
  if y >= 46 and y <= 48 and dx <= 13 {
    if y == 46 { "r" } else { "l" }
  } else if y >= 49 and y <= 63 and dx <= 10 {
    // a gold slit down the front, breathing
    if dx <= 1 and y >= 52 and y <= 60 {
      if calc.cos(turn(f)) > 0 { "4" } else { "3" }
    } else if dx >= 9 { "d" } else if x < cx { "l" } else { "m" }
  } else { none }
}

#strip(palette, (f, x, y) => {
  let bob = calc.round(1.5 * calc.sin(turn(f)))
  let cy = 24 + bob
  let r = 8.5
  let dx = x - cx
  let dy = y - cy
  let d = calc.sqrt(dx * dx + dy * dy)
  // the ring: an ellipse round the orb, its sparks going round
  let ring-at(behind) = {
    let hit = none
    for k in range(3) {
      let a = turn(f) / 3 + k * 2 * calc.pi / 3
      let sx = cx + 16 * calc.cos(a)
      let sy = cy + 4 * calc.sin(a)
      let front = calc.sin(a) > 0
      if front != behind and calc.abs(x - sx) < 1.5 and calc.abs(y - sy) < 1 {
        hit = if front { "w" } else { "3" }
      }
    }
    if hit == none {
      // the faint path they follow
      let e = calc.pow((x - cx) / 16, 2) + calc.pow((y - cy) / 4, 2)
      let lower = y > cy
      if lower != behind and calc.abs(e - 1) < 0.14 {
        hit = if behind { "1" } else { "2" }
      }
    }
    hit
  }
  let front = ring-at(false)
  if front != none { return front }
  let p = plinth(f, x, y)
  if p != none { return p }
  if d <= r {
    // lit from the upper left, its core pulsing
    let lit = -(dx + dy) / (2 * r)
    let core = calc.max(0, 1 - d / 4.5) * (1.5 + calc.sin(turn(f) * 2))
    let level = 2.6 + 1.6 * lit + core - if d > r - 1 { 0.8 } else { 0 }
    return if level > 5.3 { "w" } else {
      str(calc.clamp(calc.round(level), 1, 5))
    }
  }
  let back = ring-at(true)
  if back != none { return back }
  // the stream of light from the plinth up into the orb
  if calc.abs(dx) < 1 and y > cy + r and y < 46 {
    if calc.rem(y + f * 2, 6) < 2 { return "4" } else if (
      calc.rem(y + f * 2, 6) < 3
    ) { return "2" }
  }
  none
})
