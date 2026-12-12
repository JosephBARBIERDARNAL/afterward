// Afterlife: the mask, its one eye lit (`shop.rs`, `ui/shop/afterlife.png`), 16 x 16 px.
#import "../../_pixel.typ": pixels
#import "_shop.typ": palettes

#let rows = (
  "................",
  "....########....",
  "...#wwwwwwww#...",
  "..#wwwwwwwwwl#..",
  "..#wwwwwwwwwl#..",
  "..#w###ww###l#..",
  "..#w#e#ww#.#l#..",
  "..#ww##ww###l#..",
  "..#wwwwwwwwwl#..",
  "...#wwwwwwwl#...",
  "...#wwwwwwwl#...",
  "....#wwwwwl#....",
  ".....#wwwl#.....",
  "......####......",
  "................",
  "................",
)

#pixels(rows, palettes.mask)
