// Double Jump: a jump, and another in the air (`shop.rs`, `ui/shop/double_jump.png`), 16 x 16 px.
#import "../../_pixel.typ": pixels
#import "_shop.typ": palettes

#let rows = (
  ".......##.......",
  "......#ll#......",
  ".....#lmml#.....",
  "....#lm##ml#....",
  "...#lm#..#ml#...",
  "...#m#....#m#...",
  "....#......#....",
  ".......##.......",
  "......#ll#......",
  ".....#lmml#.....",
  "....#lm##ml#....",
  "...#lm#..#ml#...",
  "...#m#....#m#...",
  "....#......#....",
  "................",
  "................",
)

#pixels(rows, palettes.gold)
