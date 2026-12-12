// Grab: the hook on its chain (`shop.rs`, `ui/shop/grab.png`), 16 x 16 px.
#import "../../_pixel.typ": pixels
#import "_shop.typ": palettes

#let rows = (
  "........##......",
  ".......#ll#.....",
  ".......#lm#.....",
  "........##......",
  ".......#ll#.....",
  ".......#lm#.....",
  ".......#lm#.....",
  ".......#lm#.....",
  "...##..#lm#.....",
  "..#ll#.#lm#.....",
  "..#lm#.#lm#.....",
  "..#lmm##mm#.....",
  "...#lmmmmd#.....",
  "....#mmmd#......",
  ".....####.......",
  "................",
)

#pixels(rows, palettes.gold)
