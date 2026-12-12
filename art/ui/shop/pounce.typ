// Pounce: a leap up and across (`shop.rs`, `ui/shop/pounce.png`), 16 x 16 px.
#import "../../_pixel.typ": pixels
#import "_shop.typ": palettes

#let rows = (
  "................",
  ".........######.",
  "..........#lll#.",
  ".........#lmmm#.",
  "........#lm#mm#.",
  ".......#lm#.#m#.",
  "......#lm#...##.",
  ".....#lm#.......",
  "....#lm#........",
  "...#lm#.........",
  "..#lm#..........",
  ".#lm#...........",
  ".#m#............",
  "..#.............",
  "##.###.###.###..",
  "................",
)

#pixels(rows, palettes.gold)
