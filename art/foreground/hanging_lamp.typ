// A dead lamp hanging on its cord: a cap, a bell of a shade with a rolled
// rim, the cold bulb under it.
#import "../_pixel.typ": pixels-by
#import "_foreground.typ": palette, shaded

#let width = 37
#let height = 112
#let middle = 18
#let inside(x, y) = {
  if x < 0 or y < 0 or x >= width or y >= height { return false }
  let across = calc.abs(x - middle)
  // The cord, kinked once where it was knotted.
  if y < 62 { return x == middle }
  if y < 67 { return across <= 1 }
  if y < 70 { return x == middle }
  // The cap, rounded over, and the neck under it.
  if y < 72 { return across <= 2 }
  if y < 78 { return across <= 4 }
  if y < 82 { return across <= 3 }
  // The shade, swelling into a bell.
  if y < 102 {
    let t = (y - 82) / 20
    return across <= 4 + 13 * calc.pow(t, 1.6)
  }
  // Its rolled rim.
  if y < 104 { return across <= 18 }
  // The bulb, a round of glass under the shade.
  let (rx, ry) = (across / 5.5, (y - 104) / 6)
  rx * rx + ry * ry <= 1
}

#pixels-by(width, height, palette, (x, y) => shaded(inside, x, y))
