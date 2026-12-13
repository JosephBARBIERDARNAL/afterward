// Afterlife: a rebirth heart (`shop.rs`, `ui/shop/afterlife.png`), 16 x 16 px.
#import "../../_pixel.typ": pixels
#import "_shop.typ": palettes

#let rows = (
  "................",
  "...##....##.....",
  "..#ww#..#ww#....",
  ".#wwww##wwww#...",
  ".#wwwwwwwwww#...",
  ".#wwwwwwwwww#...",
  "..#wwwwwwww#....",
  "...#wwwwww#.....",
  "....#wwww#......",
  ".....#ww#.......",
  "......##........",
  "......##........",
  "......##........",
  ".......#........",
  "................",
  "................",
)

#pixels(rows, palettes.life)
