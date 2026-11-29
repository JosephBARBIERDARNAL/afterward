// Shared drawing for the bonus item candidates (`art/pickups/bonus_candidates/`):
// each is an idle loop of `frames` frames, `width` x `height` pixels each, laid
// in one row, drawn at 32 px per H like the props (64 px is 2 H, the
// obelisk's height). A source gives `body(frame, x, y)`, a palette key or
// none, and `strip` rims it in `#` so it reads over any background.
#import "../../_pixel.typ": pixels-by

#let width = 48
#let height = 64
#let frames = 12

// The phase of a frame round the loop, in radians.
#let turn(frame) = 2 * calc.pi * frame / frames

#let strip(palette, body) = pixels-by(width * frames, height, palette, (
  sx,
  y,
) => {
  let f = calc.quo(sx, width)
  let x = calc.rem(sx, width)
  let at(x, y) = if x < 0 or y < 0 or x >= width or y >= height {
    none
  } else { body(f, x, y) }
  let key = at(x, y)
  if key != none {
    key
  } else if (
    at(x - 1, y) not in (none, "s")
      or at(x + 1, y) not in (none, "s")
      or at(x, y - 1) not in (none, "s")
      or at(x, y + 1) not in (none, "s")
  ) {
    "#"
  } else {
    none
  }
})

// Which facet of a turning gem (an `n`-sided prism seen from the side, turned
// `angle`) the column at `u` (-1 to 1 across it) shows: the facet's brightness
// toward a light on the left (-1 to 1), and whether `u` sits on an edge.
#let facet(u, n, angle, edge-w) = {
  let step = 2 * calc.pi / n
  let reach = range(n).map(k => calc.sin(angle + k * step)).fold(0, calc.max)
  let v = u * reach
  let found = none
  for k in range(n) {
    let a = angle + k * step
    let normal = a + step / 2
    if calc.cos(normal) > 0 {
      let lo = calc.sin(a)
      let hi = calc.sin(a + step)
      if v >= lo and v <= hi {
        found = (
          -calc.sin(normal),
          v - lo < edge-w * reach or hi - v < edge-w * reach,
        )
      }
    }
  }
  if found == none { (0, false) } else { found }
}
