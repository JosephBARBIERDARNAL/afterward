// The pad's buttons as the descriptions show them beside the moves they name
// (`bonus_text.rs`): a DualSense face button, its symbol in its own colour on
// a dark round cap, or the d-pad with the arm pressed lit. 13 x 13 pixels.
#import "../_pixel.typ": pixels-by

#let size = 13
#let middle = 6

#let palette = (
  "c": rgb("#1e2230"),
  "r": rgb("#5a6070"),
  "x": rgb("#7fb0f0"),
  "o": rgb("#f07a7a"),
  "s": rgb("#e79bd0"),
  "t": rgb("#5fd3b0"),
  "d": rgb("#3a4050"),
  "w": rgb("#ffffff"),
)

// A face button: the cap, its rim, and `symbol(x, y)` (true where the symbol
// stands) drawn in `colour`.
#let face(colour, symbol) = pixels-by(size, size, palette, (x, y) => {
  let dx = x - middle
  let dy = y - middle
  let distance = calc.sqrt(dx * dx + dy * dy)
  if distance > 6.4 { none } else if symbol(dx, dy) { colour } else if (
    distance > 5.4
  ) { "r" } else { "c" }
})

// The d-pad: a cross of four arms, the one `arm` points to ("up", "down",
// "left" or "right") lit.
#let dpad(arm) = pixels-by(size, size, palette, (x, y) => {
  let dx = x - middle
  let dy = y - middle
  let on-cross = (
    (calc.abs(dx) <= 2 and calc.abs(dy) <= 6)
      or (
        calc.abs(dy) <= 2 and calc.abs(dx) <= 6
      )
  )
  if not on-cross { return none }
  let lit = (
    (arm == "up" and dy <= -3)
      or (arm == "down" and dy >= 3)
      or (arm == "left" and dx <= -3)
      or (arm == "right" and dx >= 3)
  )
  if lit { "w" } else if calc.abs(dx) == 2 or calc.abs(dy) == 2 { "r" } else {
    "d"
  }
})
