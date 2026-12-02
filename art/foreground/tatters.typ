// Strips of torn cloth hanging from a thin rod, at different lengths, their
// ends ragged.
#import "../_pixel.typ": pixels-by
#import "_foreground.typ": palette, shaded

#let width = 40
#let height = 52
// Each strip: its left edge, its width, how long it hangs, how far it leans.
#let strips = (
  (3, 5, 44, 0.04),
  (9, 4, 30, -0.03),
  (15, 6, 49, 0.05),
  (23, 4, 24, 0.02),
  (29, 5, 38, -0.05),
  (35, 3, 20, 0.03),
)
#let inside(x, y) = {
  if x < 0 or y < 0 or x >= width or y >= height { return false }
  // The rod, and the two wires it hangs from.
  if y >= 6 and y < 8 { return true }
  if y < 6 { return x == 2 or x == width - 3 }
  for (left, wide, length, lean) in strips {
    let at = left + calc.floor(lean * (y - 8))
    // A ragged end: each column stops a little apart from its neighbour.
    let ragged = length - calc.rem((x - at) * 5 + left, 7)
    if x >= at and x < at + wide and y < ragged { return true }
  }
  false
}

#pixels-by(width, height, palette, (x, y) => shaded(inside, x, y))
