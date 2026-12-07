// The ring of a marker at the screen's edge pointing at an enemy out of view
// (`enemy_markers.rs`), as a sheet of 2 frames of 27 x 27 px, left to right.
// Frame 0 is the plain ring; frame 1 adds the outer band an armored body
// wears. Both are drawn in grays and tinted by the game, so the outline stays
// the darkest part of whatever color a chapter gives them. The hole in the
// middle is left transparent: the enemy's head and the disc behind it are
// drawn under the ring, narrower than the hole so their round edges tuck
// under the rim. The game draws a frame at twice its size, so the pixels stay
// square.
#import "../_pixel.typ": pixels-by

#let side = 27
#let frames = 2
// The middle of a frame, so that pixel (mid, mid) covers the frame's center.
#let mid = 13

#let palette = (
  "#": rgb("#232323"), // outline
  "d": rgb("#8c8c8c"), // the side away from the light
  "m": rgb("#c8c8c8"), // body
  "l": rgb("#ffffff"), // the lit side, top left
)

// The rim, and the band an armored body wears outside it.
#let rim-inner = 7.0
#let rim-outer = 10.5
#let band-inner = 11.2
#let band-outer = 12.9

// Body or lit side, by the way a pixel leans into the light.
#let shade(dx, dy, radius) = {
  // Lit from the top left: y runs down, so both offsets are negative there.
  let lean = if radius == 0 { 0 } else { -(dx + dy) / (radius * 1.4142) }
  if lean > 0.45 { "l" } else if lean < -0.45 { "d" } else { "m" }
}

#pixels-by(side * frames, side, palette, (x, y) => {
  let armored = calc.div-euclid(x, side) == 1
  let dx = calc.rem(x, side) - mid
  let dy = y - mid
  let radius = calc.sqrt(dx * dx + dy * dy)
  if radius >= rim-inner and radius < rim-outer {
    if radius >= rim-outer - 1 or radius < rim-inner + 1 { "#" } else {
      shade(dx, dy, radius)
    }
  } else if armored and radius >= band-inner and radius < band-outer {
    if radius >= band-outer - 1 { "#" } else { shade(dx, dy, radius) }
  } else {
    none
  }
})
