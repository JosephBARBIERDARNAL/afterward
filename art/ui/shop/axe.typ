// Axe: the hero's dust drawn into a broad blade (`shop.rs`, `ui/shop/axe.png`), 16 x 16 px.
#import "../../_pixel.typ": pixels
#import "_shop.typ": palettes

#let rows = (
  "................",
  ".....####.......",
  "....#hhll##.##..",
  "...#hhllmmm#lm#.",
  "...#hllmmmmmmd#.",
  "...#hllmmmmmd#..",
  "...#hlmm##mmd#..",
  "...#hlm#.#lmmd#.",
  "....#l#.#lm##d#.",
  ".....#.#lm#..#..",
  "......#lm#......",
  ".....#lm#.......",
  "....#lm#........",
  "...#lm#.........",
  "...#m#..........",
  "....#...........",
)

#pixels(rows, palettes.dust)
