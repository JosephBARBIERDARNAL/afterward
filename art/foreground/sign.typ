// A sign hanging crooked: one of its two chains has given, so it swings from
// the other by a corner, its letters long gone, their holes cut through it.
#import "../_pixel.typ": pixels-by
#import "_foreground.typ": chain, near-segment, palette, shaded

#let width = 104
#let height = 120
// The corner it hangs by, and how far it is turned.
#let pivot = (22, 46)
#let angle = 24deg
#let board = (84, 30)
#let inside(x, y) = {
  if x < 0 or y < 0 or x >= width or y >= height { return false }
  // The rail both chains hung from.
  if y < 3 { return x >= 10 and x < 94 }
  // The chain still holding, and the stub of the one that broke.
  if chain(x, y, pivot.at(0), 3, pivot.at(1) + 2) { return true }
  if chain(x, y, 86, 3, 19) { return true }
  // The board, turned about the pivot: its frame, then its face, with the
  // letters' holes cut through it.
  let (dx, dy) = (x + 0.5 - pivot.at(0), y + 0.5 - pivot.at(1))
  let (c, s) = (calc.cos(angle), calc.sin(angle))
  let u = dx * c + dy * s
  let v = -dx * s + dy * c
  let (w, h) = board
  if u < -2 or v < 0 or u >= w or v >= h { return false }
  if u < 2 or u >= w - 2 or v < 3 or v >= h - 3 { return true }
  // Three letters, blocky, 12 wide and 16 tall.
  let letter = calc.floor((u - 12) / 22)
  let lx = u - 12 - letter * 22
  let ly = v - 7
  if letter < 0 or letter > 2 or lx >= 14 or ly < 0 or ly >= 16 { return true }
  let hole = if letter == 0 {
    // An E.
    lx < 3 or ly < 3 or ly >= 13 or (ly >= 7 and ly < 10 and lx < 10)
  } else if letter == 1 {
    // An X.
    (
      near-segment(lx, ly, (1, 1), (12, 15), 1.6)
        or near-segment(lx, ly, (12, 1), (1, 15), 1.6)
    )
  } else {
    // An I with its serifs.
    (lx >= 5 and lx < 9) or ((ly < 3 or ly >= 13) and lx >= 1 and lx < 13)
  }
  not hole
}

#pixels-by(width, height, palette, (x, y) => shaded(inside, x, y))
