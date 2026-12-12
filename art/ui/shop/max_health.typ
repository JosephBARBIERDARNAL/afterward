// Vitality: a heart (`shop.rs`, `ui/shop/max_health.png`), 16 x 16 px.
#import "../../_pixel.typ": pixels
#import "_shop.typ": palettes

#let rows = (
  "................",
  "................",
  "...###....###...",
  "..#lll#..#lll#..",
  ".#lwllm##llllm#.",
  ".#lwlllmmllllm#.",
  ".#llllllmmmmmd#.",
  ".#lllllmmmmmmd#.",
  "..#llmmmmmmmd#..",
  "...#lmmmmmmd#...",
  "....#mmmmmd#....",
  ".....#mmmd#.....",
  "......#md#......",
  ".......##.......",
  "................",
  "................",
)

#pixels(rows, palettes.red)
