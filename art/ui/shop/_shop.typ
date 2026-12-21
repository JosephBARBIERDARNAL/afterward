// Shared drawing for the merchant's icons (`shop.rs`), 16 x 16 px each,
// drawn at twice their size beside a ware's name: the palettes they are
// drawn in, and the badge an upgrade of a technique wears.
#import "../../_pixel.typ": pixels

// One palette for each kind of ware. Every one keeps "#" for its dark rim.
#let palettes = (
  // The techniques: the merchant's gold, as the shard is.
  gold: (
    "#": rgb("#2b2007"),
    "d": rgb("#8a6a12"),
    "m": rgb("#d8aa22"),
    "l": rgb("#f4d75f"),
    "w": rgb("#fff6c0"),
    "+": rgb("#ffffff"),
  ),
  // Vitality: a heart, in the red of the health bar.
  red: (
    "#": rgb("#2a0610"),
    "d": rgb("#8a1525"),
    "m": rgb("#d8303f"),
    "l": rgb("#ff6b78"),
    "w": rgb("#ffd0d4"),
  ),
  // The dust orb and the weapons made of it: the hero's dark-purple dust, a
  // pale core showing through.
  dust: (
    "#": rgb("#0d0618"),
    "d": rgb("#2c1450"),
    "m": rgb("#4a1c6b"),
    "l": rgb("#7d4fd0"),
    "h": rgb("#d4c2ff"),
  ),
  // Critical hits: the flare a critical hit lights the room with.
  crit: (
    "#": rgb("#2a0806"),
    "d": rgb("#a8261a"),
    "m": rgb("#ff5a40"),
    "l": rgb("#ffa070"),
    "w": rgb("#fff0d8"),
  ),
  // Second Look: the cool of the interface.
  teal: (
    "#": rgb("#06201e"),
    "m": rgb("#2f9f94"),
    "l": rgb("#7fe8d8"),
  ),
  // Afterlife: a heart in the colour of the return.
  life: (
    "#": rgb("#1a0c14"),
    "l": rgb("#d8c8d0"),
    "w": rgb("#f6eef2"),
    "e": rgb("#f05a70"),
  ),
)

// The badge of an upgrade: a white cross on the rim, 5 x 5 px.
#let badge = (
  ".###.",
  "##+##",
  "#+++#",
  "##+##",
  ".###.",
)

// Draws `rows` with the badge over their bottom right corner.
#let with-badge(rows, palette) = {
  let size = badge.len()
  let left = rows.first().len() - size
  let top = rows.len() - size
  pixels(
    rows
      .enumerate()
      .map(((y, row)) => {
        let cells = row.clusters()
        if y >= top {
          for (x, key) in badge.at(y - top).clusters().enumerate() {
            if key != "." { cells.at(left + x) = key }
          }
        }
        cells.join()
      }),
    palette,
  )
}
