// A dust orb, what a chapter's boss drops beside its shard: the hero's own
// dark-purple dust packed into a ball, so dense it holds together. Darker
// at its rim, a pale core showing through, specks of it loose about its
// edge. The merchant turns orbs into more dust held.
#import "../_pickups.typ": outlined

#let palette = (
  "#": rgb("#0d0618"), // rim
  "d": rgb("#2c1450"), // outer dust
  "m": rgb("#4a1c6b"), // dust
  "l": rgb("#7d4fd0"), // lit dust
  "h": rgb("#d4c2ff"), // core
)

#let cx = 11.5
#let cy = 12.5
#let radius = 7.5

// A speck, scattered the same way every time.
#let speck(x, y) = calc.rem(x * 7 + y * 13 + x * y, 11) == 0

// Loose specks just outside the ball.
#let loose = ((3, 6), (20, 8), (5, 19), (19, 18), (12, 2), (2, 13))

#outlined(palette, (x, y) => {
  let dx = x - cx
  let dy = y - cy
  let r = calc.sqrt(dx * dx + dy * dy)
  if loose.contains((x, y)) {
    "m"
  } else if r > radius {
    none
  } else if r < 2.2 {
    "h"
  } else if r < 3.6 and dx < 0.5 {
    "l"
  } else if r > radius - 1.6 {
    if speck(x, y) { "m" } else { "d" }
  } else if speck(x, y) {
    "l"
  } else if dx + dy < -2 {
    "l"
  } else {
    "m"
  }
})
