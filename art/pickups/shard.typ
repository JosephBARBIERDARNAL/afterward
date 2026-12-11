// A shard, what a chapter's boss drops and the merchant takes: an upright
// gold crystal, faceted so its left face catches the light from the upper
// left and its right face stands in shadow, with a glint near the tip.
#import "../_pickups.typ": outlined

#let palette = (
  "#": rgb("#2a1a05"), // rim
  "d": rgb("#a8661c"), // shadowed face
  "m": rgb("#e6a93a"), // middle
  "l": rgb("#ffd978"), // lit face
  "h": rgb("#fff6d8"), // glint
)

// The crystal's middle column, and its half width at each row: a long point
// above, a short one below.
#let middle = 12
#let top = 2
#let bottom = 21
#let widest = 15
#let half(y) = {
  if y < top or y > bottom {
    -1
  } else if y <= widest {
    calc.floor((y - top) * 5 / (widest - top))
  } else {
    calc.floor((bottom - y) * 5 / (bottom - widest))
  }
}

#outlined(palette, (x, y) => {
  let w = half(y)
  let d = x - middle
  if w < 0 or d < -w or d > w {
    none
  } else if x == middle - 1 and y >= 5 and y <= 6 {
    "h"
  } else if d < 0 {
    "l"
  } else if d == 0 {
    "m"
  } else {
    "d"
  }
})
