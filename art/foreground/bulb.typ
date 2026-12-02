// A bare bulb on a thin cord, its socket and the round of its glass.
#import "../_pixel.typ": pixels-by
#import "_foreground.typ": palette, shaded

#let width = 11
#let height = 64
#let middle = 5
#let inside(x, y) = {
  if x < 0 or y < 0 or x >= width or y >= height { return false }
  let across = calc.abs(x - middle)
  // The ceiling rose, then the cord.
  if y < 2 { return across <= 2 }
  if y < 46 { return x == middle }
  // The socket, ribbed.
  if y < 52 { return across <= 2 and y != 49 or across <= 1 }
  // The glass, a round a little wider than the socket.
  let (rx, ry) = (across / 4.5, (y - 57.5) / 5.5)
  rx * rx + ry * ry <= 1
}

#pixels-by(width, height, palette, (x, y) => shaded(inside, x, y))
