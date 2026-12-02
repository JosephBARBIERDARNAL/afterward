// The dark shapes passing in front of a room: props marked `silhouette` in
// `props/props.yaml`, scattered by a chapter's mood (`lighting.*.foreground`
// of `config/gameplay.yaml`) or placed by a room. Near-black silhouettes, 32
// px to the H as every prop, with a faint rim on their upper edges where the
// sky catches them, a lighter line down their left and a darker one down
// their right. The game tints them in its chapter's mood.

#let palette = (
  "#": rgb("#0b0e18"),
  "-": rgb("#06080f"),
  "=": rgb("#161c30"),
  "+": rgb("#2a3452"),
  "*": rgb("#3c4870"),
)

// The key of a body pixel: the rim where the pixel above is empty (brighter
// where the one to its left is too), the shade on the left edge, the dark
// on the right edge, the body elsewhere.
#let shaded(inside, x, y) = {
  if not inside(x, y) { none } else if not inside(x, y - 1) {
    if not inside(x - 1, y) or not inside(x - 1, y - 1) { "*" } else { "+" }
  } else if not inside(x - 1, y) { "=" } else if not inside(x + 1, y) {
    "-"
  } else { "#" }
}

// Whether `(x, y)` lies within `half-width` of the segment from `a` to `b`.
#let near-segment(x, y, a, b, half-width) = {
  let (ax, ay) = a
  let (bx, by) = b
  let (dx, dy) = (bx - ax, by - ay)
  let length = dx * dx + dy * dy
  let t = if length == 0 { 0 } else {
    calc.clamp(((x - ax) * dx + (y - ay) * dy) / length, 0, 1)
  }
  let (px, py) = (ax + t * dx - x, ay + t * dy - y)
  px * px + py * py <= half-width * half-width
}

// How far a cable spanning `span` hangs below its ends at `x`: a parabola,
// `depth` deep in its middle.
#let sag(x, span, depth) = {
  let t = (x / span) * 2 - 1
  depth * (1 - t * t)
}

// A chain hanging straight down from `top` to `bottom`, `middle` across:
// links face on (an oval ring, 9 px wide) and edge on (a bar 3 px wide) by
// turns, each overlapping the next.
#let chain(x, y, middle, top, bottom) = {
  if y < top or y >= bottom or calc.abs(x - middle) > 4 { return false }
  let pitch = 9
  let length = 13
  let index = calc.floor((y - top) / pitch)
  for link in (index - 1, index) {
    let local = y - top - link * pitch
    if link < 0 or local < 0 or local >= length { continue }
    if calc.rem(link, 2) == 1 {
      if calc.abs(x - middle) <= 1 { return true }
    } else {
      let rx = (x - middle) / 4.5
      let ry = (local - (length - 1) / 2) / 6.5
      let reach = rx * rx + ry * ry
      if reach <= 1 and reach >= 0.25 { return true }
    }
  }
  false
}
