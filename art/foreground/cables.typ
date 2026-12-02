// Cables sagging from above between two brackets, one hanging lower than the
// others, with a junction box slung from the lowest and a lamp from another.
#import "../_pixel.typ": pixels-by
#import "_foreground.typ": palette, sag, shaded

#let width = 224
#let height = 76
// Each cable: how deep it sags, how far below the brackets' top it leaves
// them, and how thick it is.
#let cables = ((34, 4, 3), (46, 6, 2), (58, 7, 2), (26, 3, 1))
#let low(x, cable) = {
  let (depth, from, _) = cable
  calc.round(sag(x - 6, width - 13, depth)) + from
}
#let inside(x, y) = {
  if x < 0 or y < 0 or x >= width or y >= height { return false }
  // The brackets the cables hang from: a plate, and an arm with a bolt hole.
  for left in (0, width - 8) {
    if x >= left and x < left + 8 {
      if y < 3 { return true }
      if y < 12 {
        let hole = y >= 6 and y < 8 and x >= left + 3 and x < left + 5
        return not hole
      }
    }
  }
  if x < 6 or x >= width - 7 { return false }
  for cable in cables {
    let top = low(x, cable)
    // A thick cable's lowest pixel joins the next column's, so it never
    // breaks into steps.
    let next = low(x + 1, cable)
    let bottom = calc.max(top, next) + cable.at(2) - 1
    if y >= top and y <= bottom { return true }
  }
  // A junction box slung from the lowest cable, on a short drop.
  let box = 132
  let hook = low(box, cables.at(2))
  if x == box and y > hook and y < hook + 4 { return true }
  if x >= box - 6 and x <= box + 6 and y >= hook + 4 and y < hook + 13 {
    // A slot across its face.
    return not (y == hook + 8 and x >= box - 3 and x <= box + 3)
  }
  // A small dead lamp on the second cable.
  let lamp = 78
  let lamp-top = low(lamp, cables.at(1))
  let down = y - lamp-top
  if down > 0 and down < 5 { return x == lamp }
  if down >= 5 and down < 10 {
    return calc.abs(x - lamp) <= 1 + calc.floor((down - 5) * 0.8)
  }
  false
}

#pixels-by(width, height, palette, (x, y) => shaded(inside, x, y))
