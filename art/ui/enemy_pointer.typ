// The arrowhead on a marker's rim, aimed at the enemy out of view
// (`enemy_markers.rs`): 11 x 11 px, pointing right, turned by the game to its
// enemy's own direction. Drawn in grays and tinted with the ring it rides on.
#import "../_pixel.typ": pixels-by

#let side = 11
#let mid = 5

#let palette = (
  "#": rgb("#232323"), // outline
  "m": rgb("#c8c8c8"), // body
  "l": rgb("#ffffff"), // the lit side, above the point
)

// How far right the arrowhead reaches on row `y`: the full width across the
// middle, closing to nothing at the flat back's corners.
#let reach(y) = side - 1 - 2 * calc.abs(y - mid)

#pixels-by(side, side, palette, (x, y) => {
  let far = reach(y)
  if x > far { none } else if x >= far - 1 or x == 0 { "#" } else if y < mid {
    "l"
  } else { "m" }
})
