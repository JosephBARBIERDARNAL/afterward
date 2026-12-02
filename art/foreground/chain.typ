// A heavy chain hanging from a pulley block, and the crane hook on its end.
#import "../_pixel.typ": pixels-by
#import "_foreground.typ": chain, palette, shaded

#let width = 33
#let height = 168
#let middle = 16
#let inside(x, y) = {
  if x < 0 or y < 0 or x >= width or y >= height { return false }
  let across = calc.abs(x - middle)
  // The pulley block it runs from, with a bolt through its cheek.
  if y < 3 { return across <= 7 }
  if y < 14 {
    let bolt = (x - middle) * (x - middle) + (y - 8) * (y - 8) <= 4
    return across <= 6 and not bolt
  }
  if y < 120 { return chain(x, y, middle, 14, 120) }
  // The hook's shackle and its swivel.
  if y < 124 { return across <= 3 }
  if y < 130 { return across <= 2 }
  if y < 135 { return across <= 4 }
  // The hook: a thick shank curling round to a point on the left.
  let (cx, cy) = (middle - 1, 150)
  let (dx, dy) = (x - cx, y - cy)
  let reach = calc.sqrt(dx * dx + dy * dy)
  if y < cy { return x >= middle - 1 and x <= middle + 6 and reach >= 6 }
  if reach >= 6 and reach <= 12 - calc.max(0, -dx) * 0.25 {
    // The curl stops at the point, just above its middle on the left.
    return not (dx < -4 and dy < 2)
  }
  false
}

#pixels-by(width, height, palette, (x, y) => shaded(inside, x, y))
