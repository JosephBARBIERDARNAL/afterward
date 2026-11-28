// Loose wires hanging from above, at different lengths, one looping back up.
#import "../_pixel.typ": pixels-by
#import "_foreground.typ": palette, shaded

#let width = 40
#let height = 44
#let inside(x, y) = {
  if x < 0 or y < 0 or x >= width or y >= height { return false }
  // Each wire leans a little as it hangs, a pixel aside at a time, so it
  // stays one unbroken line.
  let wires = (
    (4, 30, 0.08),
    (11, 42, -0.1),
    (17, 22, 0.05),
    (29, 36, 0.12),
    (35, 18, -0.06),
  )
  for (start, length, lean) in wires {
    let at = start + calc.floor(lean * y)
    let above = start + calc.floor(lean * (y - 1))
    if y < length and (x == at or (y > 0 and x == above)) { return true }
    // A frayed end.
    if y >= length and y < length + 2 and (x == at - 1 or x == at + 1) {
      return true
    }
  }
  // A loop of cable between two of them.
  let t = (x - 17) / 12
  if (
    x >= 17
      and x <= 29
      and y == calc.round(14 + 7 * (1 - (2 * t - 1) * (2 * t - 1)))
  ) {
    return true
  }
  // The conduit they come out of.
  y < 3
}

#pixels-by(width, height, palette, (x, y) => shaded(inside, x, y))
