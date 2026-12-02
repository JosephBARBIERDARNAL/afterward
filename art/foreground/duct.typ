// A run of ventilation duct slung from rods, its sections joined by flanges,
// turning down at one end into a grille.
#import "../_pixel.typ": pixels-by
#import "_foreground.typ": palette, shaded

#let width = 208
#let height = 96
#let (top, bottom) = (22, 44)
#let inside(x, y) = {
  if x < 0 or y < 0 or x >= width or y >= height { return false }
  // The rods it hangs from, and the straps round it.
  for rod in (30, 92, 154) {
    if y < top and x >= rod and x < rod + 2 { return true }
    if y >= top - 2 and y < bottom + 2 and x >= rod - 2 and x < rod + 4 {
      return true
    }
  }
  // The straight run, from the left edge to the elbow, flanges every 40.
  let flange = calc.rem(x, 40) < 3
  let elbow = 176
  if x < elbow {
    if flange { return y >= top - 2 and y < bottom + 2 }
    return y >= top and y < bottom
  }
  // The elbow: a quarter turn down, outer edge round, inner edge tight.
  let (cx, cy) = (elbow, bottom)
  let (dx, dy) = (x - cx, y - cy)
  let reach = calc.sqrt(dx * dx + dy * dy)
  if y < cy { return reach < bottom - top + 2 + 4 and dx < 30 and y >= top }
  // The drop, ending in a flange and a grille of slats.
  if x >= elbow + 2 and x < elbow + 26 {
    if y < height - 12 { return true }
    if y < height - 9 { return x >= elbow and x < elbow + 28 }
    return (
      calc.rem(y - (height - 9), 3) == 0 or x < elbow + 4 or x >= elbow + 24
    )
  }
  if y >= height - 12 and y < height - 9 {
    return x >= elbow and x < elbow + 28
  }
  false
}

#pixels-by(width, height, palette, (x, y) => shaded(inside, x, y))
