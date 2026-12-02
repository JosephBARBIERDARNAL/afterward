// The stub of a steel girder standing up from below, torn off at the top,
// with a length of railing bent back from it.
#import "../_pixel.typ": pixels-by
#import "_foreground.typ": near-segment, palette, shaded

#let width = 112
#let height = 136
#let inside(x, y) = {
  if x < 0 or y < 0 or x >= width or y >= height { return false }
  // The girder's two flanges and the lattice between them, torn off: the
  // flanges jagged at different heights, the lattice under them.
  let (left, right) = (14, 46)
  if x >= left and x < right {
    if x < left + 4 { return y >= 2 + calc.rem(x * 3, 5) }
    if x >= right - 4 { return y >= 14 + calc.rem(x * 5, 7) }
    if y < 18 { return false }
    let bay = calc.rem(y - 18, 28)
    if bay < 3 { return true }
    let (lx, ly) = (x - left - 4, bay - 3)
    let span = right - left - 8
    if near-segment(lx, ly, (0, 0), (span, 24), 1.3) { return true }
    if near-segment(lx, ly, (span, 0), (0, 24), 1.3) { return true }
    return y >= height - 6
  }
  // Its foot, wider, bolted down.
  if y >= height - 6 and x >= left - 6 and x < right + 6 { return true }
  // The railing: a top rail bent back off the girder, posts, a mid rail.
  if near-segment(x, y, (right, 40), (78, 52), 1.2) { return true }
  if near-segment(x, y, (78, 52), (108, 50), 1.2) { return true }
  if near-segment(x, y, (right, 70), (106, 72), 1.0) { return true }
  for post in (66, 88, 106) {
    let top = if post == 66 { 48 } else { 51 }
    if x >= post - 1 and x <= post and y >= top and y < height { return true }
  }
  false
}

#pixels-by(width, height, palette, (x, y) => shaded(inside, x, y))
