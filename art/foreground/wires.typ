// Loose wires spilling from a broken conduit, at different lengths, a loop
// slung between two of them, plugs and frayed ends where they stop.
#import "../_pixel.typ": pixels-by
#import "_foreground.typ": palette, sag, shaded

#let width = 80
#let height = 96
// Each wire: where it leaves the conduit, how long it hangs, how far it leans
// a pixel aside at a time, how thick it is, and how it ends.
#let wires = (
  (8, 62, 0.07, 1, "fray"),
  (20, 88, -0.06, 2, "plug"),
  (30, 44, 0.04, 1, "fray"),
  (47, 74, 0.09, 2, "plug"),
  (58, 36, -0.05, 1, "fray"),
  (69, 58, -0.08, 1, "fray"),
)
#let inside(x, y) = {
  if x < 0 or y < 0 or x >= width or y >= height { return false }
  // The conduit: a box with a lip, split where the wires spill out.
  if y < 5 { return true }
  if y < 8 { return x >= 3 and x < width - 3 }
  for (start, length, lean, thickness, end) in wires {
    let at = start + calc.floor(lean * y)
    let above = start + calc.floor(lean * (y - 1))
    let on = x >= at and x < at + thickness
    let joined = (
      x >= calc.min(at, above) and x < calc.max(at, above) + thickness
    )
    if y < length and (on or joined) { return true }
    if end == "plug" {
      // A plug: a block with two prongs under it.
      if (
        y >= length
          and y < length + 6
          and x >= at - 2
          and x < at + thickness + 2
      ) {
        return true
      }
      if (
        y >= length + 6
          and y < length + 9
          and (x == at - 1 or x == at + thickness)
      ) { return true }
    } else if y >= length and y < length + 4 {
      // A frayed end, its strands splaying apart.
      let spread = calc.floor((y - length) / 2) + 1
      if x == at - spread or x == at + spread or (x == at and y < length + 2) {
        return true
      }
    }
  }
  // A loop of cable slung between the second and fourth wires.
  let from = 21
  let to = 51
  if x >= from and x <= to {
    let low = calc.round(24 + sag(x - from, to - from, 14))
    if y >= low and y <= low + 1 { return true }
  }
  false
}

#pixels-by(width, height, palette, (x, y) => shaded(inside, x, y))
