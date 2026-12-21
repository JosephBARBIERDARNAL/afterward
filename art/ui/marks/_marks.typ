// Shared drawing for the marks of the build (`marks.rs`): what stands for a
// move, a weapon or a bonus's family on the bonus screen, in the build window
// and on the HUD. Each is a 10 x 10 px glyph in white and grey, which the game
// tints, inside a dark rim: 12 x 12 px, drawn at whole multiples of it.
#import "../../_pixel.typ": pixels-by

#let palette = (
  "#": rgb("#0d0b16"),
  "w": rgb("#ffffff"),
  "g": rgb("#a8a8b4"),
)

// Draws `rows` with the rim round every pixel of it.
#let mark(rows) = {
  let cells = rows.map(row => row.clusters())
  let at(x, y) = {
    if x < 1 or y < 1 or x > 10 or y > 10 { "." } else {
      cells.at(y - 1).at(x - 1)
    }
  }
  pixels-by(12, 12, palette, (x, y) => {
    let key = at(x, y)
    if key != "." { key } else if (
      (at(x - 1, y), at(x + 1, y), at(x, y - 1), at(x, y + 1)).any(near => (
        near != "."
      ))
    ) { "#" } else { none }
  })
}
