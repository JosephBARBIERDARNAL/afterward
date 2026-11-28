// Two cables sagging from above, one lower than the other.
#import "../_pixel.typ": pixels-by
#import "_foreground.typ": palette, shaded

#let width = 112
#let height = 34
// How far a cable hangs below its ends at `x`, as a catenary-like sag.
#let sag(x, span, depth) = {
  let t = (x / span) * 2 - 1
  depth * (1 - t * t)
}
#let inside(x, y) = {
  if x < 0 or y < 0 or x >= width or y >= height { return false }
  let first = calc.round(sag(x, width - 1, 24)) + 1
  let second = calc.round(sag(x, width - 1, 30)) + 2
  if y >= first and y < first + 2 { return true }
  if y >= second and y < second + 1 { return true }
  // A lamp hanging from the lower cable, dark.
  if x >= 54 and x < 58 and y >= second and y < second + 4 { return true }
  // The brackets the cables hang from.
  if (x < 3 or x >= width - 3) and y < 4 { return true }
  false
}

#pixels-by(width, height, palette, (x, y) => shaded(inside, x, y))
