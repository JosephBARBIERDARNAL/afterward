// Candidate A, the gem: a gold crystal hovering over its shadow, turning on
// itself, a glint running down its edge now and then.
#import "_candidate.typ": facet, strip, turn

#let palette = (
  "#": rgb("#2a1606"),
  "s": rgb("#1a1020"), // shadow on the floor
  "1": rgb("#7a4a12"),
  "2": rgb("#b8761e"),
  "3": rgb("#e8a83a"),
  "4": rgb("#ffd27a"),
  "5": rgb("#fff1c4"),
  "w": rgb("#ffffff"),
)

#strip(palette, (f, x, y) => {
  let bob = calc.round(2.5 * calc.sin(turn(f)))
  let top = 8 + bob
  let mid = 24 + bob
  let bottom = 52 + bob
  let cx = 23.5
  let hw = if y < top or y > bottom { -1 } else if y <= mid {
    12 * (y - top) / (mid - top)
  } else { 12 * (bottom - y) / (bottom - mid) }
  if hw > 0.5 and calc.abs(x - cx) <= hw {
    let (light, edge) = facet((x - cx) / hw, 6, turn(f) / 6, 0.08)
    let level = 2.6 + 2 * light + if y < mid { 0.8 } else { -0.4 }
    // a glint sliding down the gem once a loop
    let glint = calc.abs(y - (top + calc.rem(f * 5, 60))) < 2 and light > 0.2
    if glint { "w" } else if edge {
      str(calc.clamp(calc.round(level + 1.2), 1, 5))
    } else { str(calc.clamp(calc.round(level), 1, 5)) }
  } else if (
    // a four-point twinkle beside the gem on a few frames
    f in (3, 4)
      and (
        (x == 37 and calc.abs(y - 14 - bob) <= 2)
          or (y == 14 + bob and calc.abs(x - 37) <= 2)
      )
  ) { if f == 3 { "4" } else { "5" } } else {
    let sw = 9 - bob
    if (
      y >= 59
        and y <= 60
        and calc.abs(x - cx) <= sw - (if y == 59 { 1 } else { 0 })
    ) { "s" } else { none }
  }
})
