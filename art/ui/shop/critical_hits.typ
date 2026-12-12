// Critical Hits: a burst of light (`shop.rs`, `ui/shop/critical_hits.png`), 16 x 16 px.
#import "../../_pixel.typ": pixels
#import "_shop.typ": palettes

#let rows = (
  ".......##.......",
  ".......#l#......",
  "......#llm#.....",
  "......#lwm#.....",
  ".#....#lwm#....#",
  ".##..#llwmm#..##",
  "..#l##lwwwm##m#.",
  "...#llwwwwwmm#..",
  "...#llwwwwwmd#..",
  "..#l##mmwmm##d#.",
  ".##..#mmwmd#..##",
  ".#....#mwd#....#",
  "......#mmd#.....",
  "......#mdd#.....",
  ".......#d#......",
  ".......##.......",
)

#pixels(rows, palettes.crit)
