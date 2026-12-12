// Slam: a blow driven straight down into the floor (`shop.rs`, `ui/shop/slam.png`), 16 x 16 px.
#import "../../_pixel.typ": pixels
#import "_shop.typ": palettes

#let rows = (
  "................",
  "......####......",
  "......#lm#......",
  "......#lm#......",
  "......#lm#......",
  "......#lm#......",
  "...####lm####...",
  "...#llllmmmd#...",
  "....#llmmmd#....",
  ".....#lmmd#.....",
  ".#....#md#....#.",
  "#l#....##....#l#",
  ".#............#.",
  "################",
  "#dmmmmmmmmmmmmd#",
  "################",
)

#pixels(rows, palettes.gold)
